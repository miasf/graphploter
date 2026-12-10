// 文書 3 の F8: 色の付け方（塗り方の記録と配色の表。web/src/lib/fractalColor.ts の FRACTAL_PAINT の fRecord・fShade）の検査。
// 計算エンジンが作った GLSL（fStart・fStep。cargo run --profile fasttest --example f8_fixture）と根・収束先を、ブラウザの WebGL2 で描き、
// 基準の実装（Rust の escape_colors・newton_colors）の画素ごとの記録と、それを同じ写し方（shadeRecord）で塗った色と比べる。
// ブラウザの選び方は G3 と同じ（tools/gpu-g3/browser.cjs）。
//
//   cd web && npm run test:gpu      （F7 の検査の後に回る）
//   node --experimental-strip-types --no-warnings tools/gpu-f8/check.mjs [fixture.json]
//
// 確かめること（文書 3 の F8 の完了の条件）:
// 1. 色: 図ごとに、GPU の色（線形の色を sRGB の 0〜255 にした値）と、基準の記録を shadeRecord で塗った色の差が、どの成分も 2/255 以内の画素が 99 % 以上
// 2. 記録: 領域が同じ画素の割合（参考）。周期の図は周期 p も同じ画素の割合
// 3. 軌道の罠（点 0）: 罠の距離の最小値の差が 10⁻⁵ 以内の画素が 99 % 以上（両方とも外側の画素）
// 4. 収束の回数（Nova）: ν₁ の差が 0.01 以内の画素が 99 % 以上（両方とも収束した画素）
// 5. 配色・写し方を変えても作り直さない: シェーダーの組み立ての回数が、(GLSL, 広げた塗り方か, ニュートン法か) の種類の数と同じ
import { execFileSync } from 'child_process'
import fs from 'fs'
import os from 'os'
import path from 'path'
import { fileURLToPath, pathToFileURL } from 'url'
import { createRequire } from 'module'

const here = path.dirname(fileURLToPath(import.meta.url))
const root = path.resolve(here, '../..')
const require = createRequire(import.meta.url)
const { launchBrowser } = require('../gpu-g3/browser.cjs')
const { FRACTAL_ESCAPE } = await import(pathToFileURL(path.join(root, 'web/src/lib/fractalMaterial.ts')).href)
const { FRACTAL_PAINT, lutData, paintLook, shadeRecord, linearToSrgb } = await import(pathToFileURL(path.join(root, 'web/src/lib/fractalColor.ts')).href)

let fixture = process.argv[2]
if (!fixture) {
  fixture = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'f8-')), 'fixture.json')
  execFileSync('cargo', ['run', '--profile', 'fasttest', '-q', '--example', 'f8_fixture', '--', fixture], { cwd: path.join(root, 'core'), stdio: 'inherit' })
}
const fx = JSON.parse(fs.readFileSync(fixture, 'utf8'))

// 図ごとの uniform の値（配色の表・写し方）。罠の点の既定は計算エンジンの trap0
for (const c of fx.cases) {
  const newton = c.kind === 'newton'
  c.lut = Array.from(lutData(c.look, newton ? 'newton' : 'escape'))
  c.pl = paintLook(c.look, c.trap0 ?? undefined)
}

/** ページの中で: 図を全部描き、画素ごとの記録と色（線形）を返す。同じ (GLSL, 広げた塗り方, ニュートン法) はシェーダーを使い回す */
function renderAll({ cases, escape, paint }) {
  const canvas = document.createElement('canvas')
  const gl = canvas.getContext('webgl2')
  if (!gl) return { error: 'WebGL2 が使えない' }
  if (!gl.getExtension('EXT_color_buffer_float')) return { error: 'EXT_color_buffer_float が無い' }
  const dbg = gl.getExtension('WEBGL_debug_renderer_info')
  const renderer = dbg ? gl.getParameter(dbg.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER)
  const vs = `#version 300 es
in vec2 aPos; void main() { gl_Position = vec4(aPos, 0.0, 1.0); }`
  const sh = (type, src) => {
    const s = gl.createShader(type)
    gl.shaderSource(s, src)
    gl.compileShader(s)
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s))
    return s
  }
  const programs = new Map()
  let builds = 0
  const programOf = (c) => {
    const key = `${c.kind}|${c.paint}|${c.glsl}`
    if (programs.has(key)) return programs.get(key)
    const fs = `#version 300 es
precision highp float; precision highp int;
${c.kind === 'newton' ? '#define F_NEWTON 1' : ''}
${c.paint ? '#define F_PAINT 1' : ''}
out vec4 o;
${c.glsl}
${escape}
${paint}
uniform vec2 uQ0; uniform vec2 uC; uniform vec2 uDx; uniform vec2 uDy;
uniform int uMode;
void main() {
  vec2 q = uQ0 + (gl_FragCoord.x - uC.x) * uDx + (gl_FragCoord.y - uC.y) * uDy;
  vec4 e = fRecord(q);
  o = uMode == 0 ? e : vec4(fShade(e), 1.0);
}`
    const prog = gl.createProgram()
    gl.attachShader(prog, sh(gl.VERTEX_SHADER, vs))
    gl.attachShader(prog, sh(gl.FRAGMENT_SHADER, fs))
    gl.linkProgram(prog)
    if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(prog))
    builds++
    programs.set(key, prog)
    return prog
  }
  const buf = gl.createBuffer()
  gl.bindBuffer(gl.ARRAY_BUFFER, buf)
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW)
  const lutTex = gl.createTexture()
  const out = []
  for (const c of cases) {
    let prog
    try {
      prog = programOf(c)
    } catch (e) {
      out.push({ error: String(e.message || e) })
      continue
    }
    gl.useProgram(prog)
    const u = (name) => gl.getUniformLocation(prog, name)
    const [x0, x1, y0, y1] = c.rect
    gl.uniform2f(u('uQ0'), (x0 + x1) / 2, (y0 + y1) / 2)
    gl.uniform2f(u('uC'), c.w / 2, c.h / 2)
    gl.uniform2f(u('uDx'), (x1 - x0) / c.w, 0)
    gl.uniform2f(u('uDy'), 0, (y1 - y0) / c.h)
    gl.uniform1i(u('uMaxIter'), c.maxIter)
    if (c.values.length) gl.uniform1fv(u('uParam'), new Float32Array(c.values))
    if (c.kind === 'newton') {
      gl.uniform1f(u('uEps'), c.eps)
      const roots = new Float32Array(32)
      roots.set(c.roots.slice(0, 32))
      gl.uniform2fv(u('uRoots'), roots)
      gl.uniform1i(u('uRootCount'), Math.min(16, c.roots.length / 2))
      const hues = new Float32Array(16)
      hues.set(c.hues.slice(0, 16))
      gl.uniform1fv(u('uRootHue'), hues)
      gl.uniform1i(u('uSelf'), c.own ? 1 : 0)
    } else {
      gl.uniform1f(u('uR'), c.radius)
      gl.uniform1f(u('uDegree'), c.degree)
    }
    const l = c.pl
    gl.uniform1i(u('uOuter'), l.outer)
    gl.uniform1i(u('uInner'), l.inner)
    gl.uniform1i(u('uSpeed'), l.speed)
    gl.uniform1i(u('uRegions'), l.regions)
    gl.uniform1i(u('uMapBits'), l.bits)
    gl.uniform1f(u('uLevels'), l.steps)
    gl.uniform1f(u('uOutline'), l.outline)
    gl.uniform3f(u('uRgb'), ...l.rgb)
    gl.uniform1i(u('uTrapShape'), l.trapShape)
    gl.uniform2f(u('uTrapPoint'), ...l.trapPoint)
    gl.uniform1f(u('uBands'), l.bands)
    gl.uniform1f(u('uStripe'), l.stripe)
    gl.uniform1f(u('uPeriod'), l.period)
    gl.uniform1f(u('uShift'), l.shift)
    gl.uniform1f(u('uFade'), l.fade)
    gl.activeTexture(gl.TEXTURE0)
    gl.bindTexture(gl.TEXTURE_2D, lutTex)
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, 256, 4, 0, gl.RGBA, gl.FLOAT, new Float32Array(c.lut))
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST)
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST)
    gl.uniform1i(u('uPalTex'), 0)
    const tex = gl.createTexture()
    gl.bindTexture(gl.TEXTURE_2D, tex)
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, c.w, c.h, 0, gl.RGBA, gl.FLOAT, null)
    const fb = gl.createFramebuffer()
    gl.bindFramebuffer(gl.FRAMEBUFFER, fb)
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0)
    gl.activeTexture(gl.TEXTURE0)
    gl.bindTexture(gl.TEXTURE_2D, lutTex)
    const loc = gl.getAttribLocation(prog, 'aPos')
    gl.enableVertexAttribArray(loc)
    gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0)
    gl.viewport(0, 0, c.w, c.h)
    const read = (mode) => {
      gl.uniform1i(u('uMode'), mode)
      gl.drawArrays(gl.TRIANGLES, 0, 3)
      const px = new Float32Array(c.w * c.h * 4)
      gl.readPixels(0, 0, c.w, c.h, gl.RGBA, gl.FLOAT, px)
      return Array.from(px)
    }
    out.push({ rec: read(0), col: read(1) })
    gl.deleteFramebuffer(fb)
    gl.deleteTexture(tex)
  }
  return { renderer, out, builds }
}

const browser = await launchBrowser()
const page = await browser.newPage()
await page.setContent('<!doctype html><title>f8</title>')
const res = await page.evaluate(renderAll, { cases: fx.cases, escape: FRACTAL_ESCAPE, paint: FRACTAL_PAINT })
await browser.close()
if (res.error) {
  console.log(`✗ ${res.error}`)
  process.exit(1)
}
let failed = 0
const to8 = (v) => Math.round(Math.min(1, Math.max(0, linearToSrgb(Math.max(0, v)))) * 255)
console.log(`GPU: ${res.renderer}\n`)
console.log('| 図 | 画素 | 色の差 ≤ 2/255 | 領域が同じ | 値の確かめ | 合格 |')
console.log('|---|---|---|---|---|---|')
for (let k = 0; k < fx.cases.length; k++) {
  const c = fx.cases[k]
  const r = res.out[k]
  if (r.error) {
    console.log(`| ✗ ${c.name} | 組み立ての誤り: ${r.error.split('\n')[0]} | | | | ✗ |`)
    failed++
    continue
  }
  const total = c.w * c.h
  const newton = c.kind === 'newton'
  const lut = new Float32Array(c.lut)
  let close = 0
  let sameRegion = 0
  let samePeriod = 0
  let periodPixels = 0
  let trapOk = 0
  let trapPixels = 0
  let nuOk = 0
  let nuPixels = 0
  for (let i = 0; i < total; i++) {
    const e = c.rec.slice(4 * i, 4 * i + 4)
    const g = r.rec.slice(4 * i, 4 * i + 4)
    const want = shadeRecord(e, c.pl, lut, newton, c.paint, c.hues ?? [])
    const got = r.col.slice(4 * i, 4 * i + 3)
    if (want.every((v, j) => Math.abs(to8(v) - to8(got[j])) <= 2)) close++
    if (Math.round(e[0]) === Math.round(g[0])) {
      sameRegion++
      if (!newton && c.pl.inner === 3 && Math.round(e[0]) === 1) {
        periodPixels++
        if (e[2] === g[2]) samePeriod++
      }
      if (!newton && c.pl.outer === 2 && Math.round(e[0]) === 0) {
        trapPixels++
        if (Math.abs(e[2] - g[2]) <= 1e-5) trapOk++
      }
      if (newton && c.pl.speed === 1 && Math.round(e[0]) === 2) {
        nuPixels++
        if (Math.abs(e[3] - g[3]) <= 0.01) nuOk++
      }
    }
  }
  const rate = close / total
  const checks = []
  let ok = rate >= 0.99
  if (periodPixels) checks.push(`周期が同じ ${((samePeriod / periodPixels) * 100).toFixed(2)} %（内側 ${periodPixels} 画素）`)
  if (trapPixels) {
    const t = trapOk / trapPixels
    checks.push(`罠の距離の差 ≤ 10⁻⁵ ${(t * 100).toFixed(2)} %（${trapPixels} 画素）`)
    if (c.pl.trapShape === 0 && !c.trap0) ok &&= t >= 0.99
  }
  if (nuPixels) {
    const t = nuOk / nuPixels
    checks.push(`ν₁ の差 ≤ 0.01 ${(t * 100).toFixed(2)} %（${nuPixels} 画素）`)
    ok &&= t >= 0.99
  }
  if (!ok) failed++
  console.log(
    `| ${ok ? '' : '✗ '}${c.name} | ${c.w} × ${c.h} | ${(rate * 100).toFixed(2)} % | ${((sameRegion / total) * 100).toFixed(2)} % | ${checks.join('・') || '—'} | ${ok ? '○' : '✗'} |`,
  )
}
const kinds = new Set(fx.cases.map((c) => `${c.kind}|${c.paint}|${c.glsl}`)).size
const reuse = res.builds === kinds
if (!reuse) failed++
console.log(
  `\nシェーダーの組み立て: ${res.builds} 回（${fx.cases.length} 図。(GLSL, 広げた塗り方, ニュートン法) の種類 ${kinds}。配色・写し方・塗り方の選択は uniform と配色の表だけを変えた）${reuse ? '' : ' ✗'}`,
)
console.log(failed ? `\n${failed} 項目が失敗` : '\n全部の項目で合格')
process.exit(failed ? 1 : 0)
