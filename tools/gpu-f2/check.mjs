// 文書 3 の F2: 2D の脱出時間の図を画素ごとに描く材質（web/src/lib/fractalMaterial.ts の FRACTAL_ESCAPE・FRACTAL_FRAGMENT）の検査。
// 計算エンジンが作った GLSL（fStart・fStep。cargo run --profile fasttest --example escape_fixture）を、ブラウザの WebGL2 で描き、
// 基準の実装（Rust の escape_raster）の画素ごとの値と比べる。ブラウザの選び方は G3 と同じ（tools/gpu-g3/browser.cjs）。
//
//   cd web && npm run test:gpu      （G3・F1・G4・G5・SL4 の検査の後に回る）
//   node --experimental-strip-types --no-warnings tools/gpu-f2/check.mjs [fixture.json]
//
// 確かめること:
// 1. 回数の突き合わせ: 式ごとに、GPU の整数の回数 n（脱出しない画素は −1）が基準の実装と同じ画素の割合。完了の条件は 99 % 以上
//    （違うのは境目の 32 ビットの丸めだけ）。n が同じ画素の ν の差の最大も出す
// 2. スライダーは uniform: 同じ GLSL の図（ジュリア集合の c を変えた 2 つ）は、組み立てたシェーダーを使い回して uniform だけを変える
//    （組み立ての回数を数え、GLSL の種類の数と同じこと）
// 3. 1 コマの時間: 1920 × 1080・N = 1000 のマンデルブロ集合を、画面の材質（色を付ける所まで）で描く時間。
//    画素の中の点 1 つ（動いている間）と 4 つ（止まっているとき）。完了の条件は 1 つで 30 ms 以内（timer query があればその値、無ければ gl.finish までの時間）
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
const { FRACTAL_ESCAPE, FRACTAL_FRAGMENT } = await import(pathToFileURL(path.join(root, 'web/src/lib/fractalMaterial.ts')).href)

let fixture = process.argv[2]
if (!fixture) {
  fixture = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'escape-')), 'fixture.json')
  execFileSync('cargo', ['run', '--profile', 'fasttest', '-q', '--example', 'escape_fixture', '--', fixture], { cwd: path.join(root, 'core'), stdio: 'inherit' })
}
const fx = JSON.parse(fs.readFileSync(fixture, 'utf8'))

/** ページの中で: 図を全部描き、画素ごとの (n, ν) と、組み立てたシェーダーの数を返す */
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
  // 同じ GLSL はシェーダーを使い回す（スライダーは uniform）
  const programs = new Map()
  let builds = 0
  const programOf = (glsl) => {
    if (programs.has(glsl)) return programs.get(glsl)
    const fs = `#version 300 es
precision highp float; precision highp int;
out vec4 o;
${glsl}
${escape}
uniform vec2 uQ0; uniform vec2 uC; uniform vec2 uDx; uniform vec2 uDy;
void main() {
  vec2 q = uQ0 + (gl_FragCoord.x - uC.x) * uDx + (gl_FragCoord.y - uC.y) * uDy;
  o = vec4(fEscape(q), 0.0, 1.0);
}`
    const prog = gl.createProgram()
    gl.attachShader(prog, sh(gl.VERTEX_SHADER, vs))
    gl.attachShader(prog, sh(gl.FRAGMENT_SHADER, fs))
    gl.linkProgram(prog)
    if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(prog))
    builds++
    programs.set(glsl, prog)
    return prog
  }
  const buf = gl.createBuffer()
  gl.bindBuffer(gl.ARRAY_BUFFER, buf)
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW)
  const out = []
  for (const c of cases) {
    let prog
    try {
      prog = programOf(c.glsl)
    } catch (e) {
      out.push({ error: String(e.message || e) })
      continue
    }
    gl.useProgram(prog)
    const u = (name) => gl.getUniformLocation(prog, name)
    const [x0, x1, y0, y1] = c.rect
    // 画素 → 座標: 画素 (i, j) の中心 gl_FragCoord = (i + 0.5, j + 0.5) が x₀ + (i + 0.5) Δx（基準の実装と同じ点）
    gl.uniform2f(u('uQ0'), (x0 + x1) / 2, (y0 + y1) / 2)
    gl.uniform2f(u('uC'), c.w / 2, c.h / 2)
    gl.uniform2f(u('uDx'), (x1 - x0) / c.w, 0)
    gl.uniform2f(u('uDy'), 0, (y1 - y0) / c.h)
    gl.uniform1i(u('uMaxIter'), c.maxIter)
    gl.uniform1f(u('uR'), c.radius)
    gl.uniform1f(u('uDegree'), c.degree)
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
    const n = new Array(c.w * c.h)
    const nu = new Array(c.w * c.h)
    for (let k = 0; k < c.w * c.h; k++) {
      n[k] = px[k * 4]
      nu[k] = px[k * 4 + 1]
    }
    out.push({ n, nu })
    gl.deleteFramebuffer(fb)
    gl.deleteTexture(tex)
  }
  return { renderer, out, builds }
}

/** ページの中で: 画面の材質（色まで）で w × h を描く 1 コマの時間（ms）。samples は画素の中の点の数 */
function timeFrame({ c, escape, fragment, samples }) {
  const canvas = document.createElement('canvas')
  canvas.width = c.w
  canvas.height = c.h
  const gl = canvas.getContext('webgl2', { antialias: false, preserveDrawingBuffer: false })
  const tq = gl.getExtension('EXT_disjoint_timer_query_webgl2')
  const vs = `#version 300 es
in vec2 aPos; void main() { gl_Position = vec4(aPos, 0.0, 1.0); }`
  const fs = `#version 300 es
precision highp float; precision highp int;
layout(location = 0) out highp vec4 pc_fragColor;
#define gl_FragColor pc_fragColor
${c.glsl}
${escape}
${fragment.replace('#include <colorspace_fragment>', '')}`
  const sh = (type, src) => {
    const s = gl.createShader(type)
    gl.shaderSource(s, src)
    gl.compileShader(s)
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s))
    return s
  }
  const prog = gl.createProgram()
  gl.attachShader(prog, sh(gl.VERTEX_SHADER, vs))
  gl.attachShader(prog, sh(gl.FRAGMENT_SHADER, fs))
  gl.linkProgram(prog)
  if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) return { error: gl.getProgramInfoLog(prog) }
  gl.useProgram(prog)
  const u = (name) => gl.getUniformLocation(prog, name)
  const [x0, x1, y0, y1] = c.rect
  gl.uniform2f(u('uQ0'), (x0 + x1) / 2, (y0 + y1) / 2)
  gl.uniform2f(u('uC'), c.w / 2, c.h / 2)
  gl.uniform2f(u('uDx'), (x1 - x0) / c.w, 0)
  gl.uniform2f(u('uDy'), 0, (y1 - y0) / c.h)
  gl.uniform1i(u('uMaxIter'), c.maxIter)
  gl.uniform1f(u('uR'), c.radius)
  gl.uniform1f(u('uDegree'), c.degree)
  if (c.values.length) gl.uniform1fv(u('uParam'), new Float32Array(c.values))
  gl.uniform1f(u('uPeriod'), 32)
  gl.uniform1f(u('uShift'), 0)
  gl.uniform3f(u('uInside'), 0, 0, 0)
  gl.uniform1i(u('uSamples'), samples)
  const buf = gl.createBuffer()
  gl.bindBuffer(gl.ARRAY_BUFFER, buf)
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW)
  const loc = gl.getAttribLocation(prog, 'aPos')
  gl.enableVertexAttribArray(loc)
  gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0)
  gl.viewport(0, 0, c.w, c.h)
  const one = new Uint8Array(4)
  const draw = () => {
    gl.drawArrays(gl.TRIANGLES, 0, 3)
    gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, one)
  }
  // 1 回目はドライバーの準備を含むので捨てる
  draw()
  draw()
  const wall = []
  for (let k = 0; k < 7; k++) {
    const t0 = performance.now()
    draw()
    wall.push(performance.now() - t0)
  }
  wall.sort((a, b) => a - b)
  let gpu = null
  if (tq) {
    const qs = []
    for (let k = 0; k < 7; k++) {
      const q = gl.createQuery()
      gl.beginQuery(tq.TIME_ELAPSED_EXT, q)
      gl.drawArrays(gl.TRIANGLES, 0, 3)
      gl.endQuery(tq.TIME_ELAPSED_EXT)
      qs.push(q)
    }
    gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, one)
    return new Promise((resolve) => {
      const poll = () => {
        if (!qs.every((q) => gl.getQueryParameter(q, gl.QUERY_RESULT_AVAILABLE))) return setTimeout(poll, 10)
        if (gl.getParameter(tq.GPU_DISJOINT_EXT)) return resolve({ wall: wall[3], gpu: null })
        const ms = qs.map((q) => gl.getQueryParameter(q, gl.QUERY_RESULT) / 1e6).sort((a, b) => a - b)
        resolve({ wall: wall[3], gpu: ms[3] })
      }
      poll()
    })
  }
  return { wall: wall[3], gpu }
}

const browser = await launchBrowser()
const page = await browser.newPage()
await page.setContent('<!doctype html><title>f2</title>')
const res = await page.evaluate(renderAll, { cases: fx.cases, escape: FRACTAL_ESCAPE })
if (res.error) {
  console.log(`✗ ${res.error}`)
  await browser.close()
  process.exit(1)
}
let failed = 0
console.log(`GPU: ${res.renderer}\n`)
console.log('| 式 | 画素 | n が同じ画素 | 脱出する・しないが違う | n が同じ画素の ν の差の最大 | 合格 |')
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
  let same = 0
  let inout = 0
  let dnu = 0
  for (let i = 0; i < total; i++) {
    const a = c.n[i]
    const b = r.n[i]
    if (a === b) {
      same++
      if (a >= 0) dnu = Math.max(dnu, Math.abs(c.nu[i] - r.nu[i]))
    }
    if (a < 0 !== b < 0) inout++
  }
  const rate = same / total
  const ok = !c.strict || rate >= 0.99
  if (!ok) failed++
  console.log(`| ${ok ? '' : '✗ '}${c.name}${c.strict ? '' : '（参考）'} | ${c.w} × ${c.h} | ${(rate * 100).toFixed(2)} % | ${inout} | ${dnu.toExponential(1)} | ${ok ? '○' : '✗'} |`)
}
const kinds = new Set(fx.cases.map((c) => c.glsl)).size
const reuse = res.builds === kinds
if (!reuse) failed++
console.log(`\nシェーダーの組み立て: ${res.builds} 回（GLSL の種類 ${kinds}。スライダーの値だけ違う図は uniform だけを変えた）${reuse ? '' : ' ✗'}`)

const t = fx.timing
for (const samples of [1, 4]) {
  const r = await page.evaluate(timeFrame, { c: t, escape: FRACTAL_ESCAPE, fragment: FRACTAL_FRAGMENT, samples })
  if (r.error) {
    console.log(`✗ 1 コマの時間（点 ${samples}）: ${r.error}`)
    failed++
    continue
  }
  const ms = r.gpu ?? r.wall
  const ok = samples > 1 || ms <= 30
  if (!ok) failed++
  console.log(`1 コマの時間（${t.name}・画素の中の点 ${samples}）: ${r.gpu !== null ? `GPU ${r.gpu.toFixed(1)} ms（timer query）・` : ''}gl.finish まで ${r.wall.toFixed(1)} ms${samples === 1 ? `（上限 30 ms${ok ? '' : ' ✗'}）` : ''}`)
}
await browser.close()
console.log(failed ? `\n${failed} 項目が失敗` : '\n全部の項目で合格')
process.exit(failed ? 1 : 0)
