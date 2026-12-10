// 文書 3 の F7: 組 (u_n, v_n, …) の漸化式と、前の 2 項を使う漸化式（z_{n−1}）を画素ごとに描く材質
// （web/src/lib/fractalMaterial.ts の FRACTAL_ESCAPE の fEscape・fNewton。2 レーンの状態は F_STATE4 で vec4）の検査。
// 計算エンジンが作った GLSL（cargo run --profile fasttest --example f7_fixture）を、ブラウザの WebGL2 で描き、
// 基準の実装（Rust の escape_raster・converge_values）の画素ごとの値と比べる。ブラウザの選び方は G3 と同じ（tools/gpu-g3/browser.cjs）。
//
//   cd web && npm run test:gpu      （F6 の検査の後に回る）
//   node --experimental-strip-types --no-warnings tools/gpu-f7/check.mjs [fixture.json]
//
// 確かめること:
// 1. 基準の実装との突き合わせ: 脱出時間なら整数の回数 n（脱出しない画素は −1）、収束の図なら根の番号（着かない画素は −1）が同じ画素の割合。
//    完了の条件は 99 % 以上。n（k）が同じ画素の ν の差の最大も出す（参考）
// 2. 組と 1 本の式: 組 u_{n+1} = −|u_n|u_n − v_n² + x・v_{n+1} = 2u_nv_n + y の GPU の回数が、実部・虚部で書き直した 1 本の式の GPU の回数と
//    画素ごとに同じ（100 %。計算の手順が同じなので丸めも同じになる）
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

let fixture = process.argv[2]
if (!fixture) {
  fixture = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'f7-')), 'fixture.json')
  execFileSync('cargo', ['run', '--profile', 'fasttest', '-q', '--example', 'f7_fixture', '--', fixture], { cwd: path.join(root, 'core'), stdio: 'inherit' })
}
const fx = JSON.parse(fs.readFileSync(fixture, 'utf8'))

/** ページの中で: 図を全部描き、画素ごとの値（脱出時間なら (n, ν)、収束の図なら (根の番号, k, ν)）を返す */
function renderAll({ cases, escape }) {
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
  const programOf = (c) => {
    const converge = c.kind === 'converge'
    const fs = `#version 300 es
precision highp float; precision highp int;
${converge ? '#define F_NEWTON 1' : ''}
out vec4 o;
${c.glsl}
${escape}
uniform vec2 uQ0; uniform vec2 uC; uniform vec2 uDx; uniform vec2 uDy;
void main() {
  vec2 q = uQ0 + (gl_FragCoord.x - uC.x) * uDx + (gl_FragCoord.y - uC.y) * uDy;
  ${converge ? 'o = vec4(fNewton(q), 1.0);' : 'o = vec4(fEscape(q), 0.0, 1.0);'}
}`
    const prog = gl.createProgram()
    gl.attachShader(prog, sh(gl.VERTEX_SHADER, vs))
    gl.attachShader(prog, sh(gl.FRAGMENT_SHADER, fs))
    gl.linkProgram(prog)
    if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(prog))
    return prog
  }
  const buf = gl.createBuffer()
  gl.bindBuffer(gl.ARRAY_BUFFER, buf)
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW)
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
    if (c.kind === 'converge') {
      gl.uniform1f(u('uEps'), c.eps)
      const roots = new Float32Array(32)
      roots.set(c.roots.slice(0, 32))
      gl.uniform2fv(u('uRoots'), roots)
      gl.uniform1i(u('uRootCount'), Math.min(16, c.roots.length / 2))
      gl.uniform1i(u('uSelf'), c.own ? 1 : 0)
    } else {
      gl.uniform1f(u('uR'), c.radius)
      gl.uniform1f(u('uDegree'), c.degree)
    }
    if (c.values.length) gl.uniform1fv(u('uParam'), new Float32Array(c.values))
    const tex = gl.createTexture()
    gl.bindTexture(gl.TEXTURE_2D, tex)
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, c.w, c.h, 0, gl.RGBA, gl.FLOAT, null)
    const fb = gl.createFramebuffer()
    gl.bindFramebuffer(gl.FRAMEBUFFER, fb)
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0)
    const loc = gl.getAttribLocation(prog, 'aPos')
    gl.enableVertexAttribArray(loc)
    gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0)
    gl.viewport(0, 0, c.w, c.h)
    gl.drawArrays(gl.TRIANGLES, 0, 3)
    const px = new Float32Array(c.w * c.h * 4)
    gl.readPixels(0, 0, c.w, c.h, gl.RGBA, gl.FLOAT, px)
    const a = new Array(c.w * c.h)
    const b = new Array(c.w * c.h)
    const nu = new Array(c.w * c.h)
    for (let k = 0; k < c.w * c.h; k++) {
      a[k] = px[k * 4]
      b[k] = px[k * 4 + 1]
      nu[k] = c.kind === 'converge' ? px[k * 4 + 2] : px[k * 4 + 1]
    }
    out.push({ a, b, nu })
    gl.deleteFramebuffer(fb)
    gl.deleteTexture(tex)
  }
  return { renderer, out }
}

const browser = await launchBrowser()
const page = await browser.newPage()
await page.setContent('<!doctype html><title>f7</title>')
const res = await page.evaluate(renderAll, { cases: fx.cases, escape: FRACTAL_ESCAPE })
await browser.close()
if (res.error) {
  console.log(`✗ ${res.error}`)
  process.exit(1)
}
let failed = 0
console.log(`GPU: ${res.renderer}\n`)
console.log('| 式 | 画素 | 状態 | 回数 n・根の番号が同じ画素 | 中・外（着く・着かない）が違う | n・k が同じ画素の ν の差の最大 | 合格 |')
console.log('|---|---|---|---|---|---|---|')
for (let k = 0; k < fx.cases.length; k++) {
  const c = fx.cases[k]
  const r = res.out[k]
  if (r.error) {
    console.log(`| ✗ ${c.name} | 組み立ての誤り: ${r.error.split('\n')[0]} | | | | | ✗ |`)
    failed++
    continue
  }
  const total = c.w * c.h
  const converge = c.kind === 'converge'
  // 基準の実装の値: 脱出時間は n（整数の回数。−1 は脱出しない）と ν、収束の図は根の番号と回数 k と ν
  const want = converge ? c.root : c.n
  let same = 0
  let inout = 0
  let dnu = 0
  for (let i = 0; i < total; i++) {
    const hit = want[i] === r.a[i] && (!converge || c.count[i] === r.b[i])
    if (want[i] === r.a[i]) same++
    if (want[i] < 0 !== r.a[i] < 0) inout++
    if (hit && want[i] >= 0) dnu = Math.max(dnu, Math.abs(c.nu[i] - r.nu[i]))
  }
  const rate = same / total
  const ok = !c.strict || rate >= 0.99
  if (!ok) failed++
  const state = c.glsl.includes('#define F_STATE4') ? 'vec4' : 'vec2'
  console.log(
    `| ${ok ? '' : '✗ '}${c.name}${c.strict ? '' : '（参考）'} | ${c.w} × ${c.h} | ${state} | ${(rate * 100).toFixed(2)} % | ${inout} | ${dnu.toExponential(1)} | ${ok ? '○' : '✗'} |`,
  )
}
console.log('')
for (let k = 0; k < fx.cases.length; k++) {
  const c = fx.cases[k]
  if (c.same < 0) continue
  const o = fx.cases[c.same]
  const [ra, rb] = [res.out[k], res.out[c.same]]
  if (ra.error || rb.error) continue
  let same = 0
  for (let i = 0; i < ra.a.length; i++) if (ra.a[i] === rb.a[i]) same++
  const ok = same === ra.a.length
  if (!ok) failed++
  console.log(`${ok ? '○' : '✗'} GPU の回数 n の一致（「${c.name}」と「${o.name}」）: ${same} / ${ra.a.length} 画素`)
}
console.log(failed ? `\n${failed} 項目が失敗` : '\n全部の項目で合格')
process.exit(failed ? 1 : 0)
