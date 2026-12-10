// 文書 3 の Y1: 敷き詰め {p, q} を画素ごとに描く材質（web/src/lib/tilingMaterial.ts の TILING_GLSL・TILING_FRAGMENT）の検査。
// 計算エンジンが求めた uniform の値（cargo run --profile fasttest --example tiling_fixture）で、ブラウザの WebGL2 に折り返しの記録 tRecord を描き、
// 基準の実装（Rust の TilingScene::pixel。f64）の画素ごとの値と比べる。ブラウザの選び方は G3 と同じ（tools/gpu-g3/browser.cjs）。
//
//   cd web && npm run test:gpu      （F8・K3 の検査の後に回る）
//   node --experimental-strip-types --no-warnings tools/gpu-y1/check.mjs [fixture.json]
//
// 確かめること:
// 1. 市松模様の突き合わせ: 図ごとに、比べる画素（双曲は円板の点が |z| < 0.95）のうち、GPU の三角形の偶奇が基準の実装と同じ画素の割合。
//    完了の条件は {7, 3} で 99 % 以上（ほかの図も 99 % を求める。参考の図は {3, 1000}）。上限の回数で止まった画素（灰色）の数と、
//    偶奇が同じ画素で多角形の中心の距離が 10⁻³ 以内で合う割合も出す
// 2. GLSL は 1 種類: p・q・a・模型は uniform だけで変わる（組み立ての回数が 1）
// 3. 1 コマの時間: 1920 × 1080 の {7, 3} を、画面の材質（色・辺の線まで）で描く時間。画素の中の点 1 つ（動いている間）と 4 つ（止まっているとき）。
//    完了の条件は 1 つで 30 ms 以内（timer query があればその値、無ければ gl.finish までの時間）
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
const { TILING_GLSL, TILING_FRAGMENT } = await import(pathToFileURL(path.join(root, 'web/src/lib/tilingMaterial.ts')).href)

let fixture = process.argv[2]
if (!fixture) {
  fixture = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'tiling-')), 'fixture.json')
  execFileSync('cargo', ['run', '--profile', 'fasttest', '-q', '--example', 'tiling_fixture', '--', fixture], { cwd: path.join(root, 'core'), stdio: 'inherit' })
}
const fx = JSON.parse(fs.readFileSync(fixture, 'utf8'))

/** ページの中で: 計算エンジンの並び（TilingScene::info）を uniform に入れる */
const SET_INFO = `(gl, prog, info) => {
  const u = (n) => gl.getUniformLocation(prog, n)
  gl.uniform1f(u('uG'), info[0])
  gl.uniform1f(u('uWp'), info[1])
  gl.uniform1f(u('uWq'), info[2])
  gl.uniform1f(u('uMc'), info[3])
  gl.uniform1f(u('uMr'), info[4])
  gl.uniform2f(u('uV'), info[5], info[6])
  gl.uniform1f(u('uVa'), info[7])
  gl.uniform1f(u('uVs'), info[8])
  gl.uniform2f(u('uA'), info[9], info[10])
  gl.uniform1i(u('uModel'), info[11])
  gl.uniform1i(u('uMaxFold'), info[12])
  gl.uniform1f(u('uInr'), info[13])
  gl.uniform2f(u('uL1'), info[14], info[15])
  gl.uniform2f(u('uL2'), info[16], info[17])
}`

/** ページの中で: 図を全部描き、画素ごとの記録 (状態, 偶奇, 中心の距離, 辺までの画素) と、組み立てたシェーダーの数を返す */
function renderAll({ cases, glsl, setInfoSrc }) {
  const setInfo = (0, eval)(setInfoSrc)
  const canvas = document.createElement('canvas')
  const gl = canvas.getContext('webgl2')
  if (!gl) return { error: 'WebGL2 が使えない' }
  if (!gl.getExtension('EXT_color_buffer_float')) return { error: 'EXT_color_buffer_float が無い' }
  const dbg = gl.getExtension('WEBGL_debug_renderer_info')
  const renderer = dbg ? gl.getParameter(dbg.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER)
  const sh = (type, src) => {
    const s = gl.createShader(type)
    gl.shaderSource(s, src)
    gl.compileShader(s)
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s))
    return s
  }
  const vs = `#version 300 es
in vec2 aPos; void main() { gl_Position = vec4(aPos, 0.0, 1.0); }`
  const fs = `#version 300 es
precision highp float; precision highp int;
out vec4 o;
${glsl}
uniform vec2 uQ0; uniform vec2 uC; uniform vec2 uDx; uniform vec2 uDy;
void main() {
  vec2 q = uQ0 + (gl_FragCoord.x - uC.x) * uDx + (gl_FragCoord.y - uC.y) * uDy;
  o = tRecord(q, length(uDx));
}`
  let prog
  let builds = 0
  try {
    prog = gl.createProgram()
    gl.attachShader(prog, sh(gl.VERTEX_SHADER, vs))
    gl.attachShader(prog, sh(gl.FRAGMENT_SHADER, fs))
    gl.linkProgram(prog)
    if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(prog))
    builds++
  } catch (e) {
    return { error: `組み立ての誤り: ${String(e.message || e)}` }
  }
  gl.useProgram(prog)
  const buf = gl.createBuffer()
  gl.bindBuffer(gl.ARRAY_BUFFER, buf)
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW)
  const loc = gl.getAttribLocation(prog, 'aPos')
  gl.enableVertexAttribArray(loc)
  gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0)
  const u = (name) => gl.getUniformLocation(prog, name)
  const out = []
  for (const c of cases) {
    const [x0, x1, y0, y1] = c.rect
    gl.uniform2f(u('uQ0'), (x0 + x1) / 2, (y0 + y1) / 2)
    gl.uniform2f(u('uC'), c.w / 2, c.h / 2)
    gl.uniform2f(u('uDx'), (x1 - x0) / c.w, 0)
    gl.uniform2f(u('uDy'), 0, (y1 - y0) / c.h)
    setInfo(gl, prog, c.info)
    const tex = gl.createTexture()
    gl.bindTexture(gl.TEXTURE_2D, tex)
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, c.w, c.h, 0, gl.RGBA, gl.FLOAT, null)
    const fb = gl.createFramebuffer()
    gl.bindFramebuffer(gl.FRAMEBUFFER, fb)
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0)
    gl.viewport(0, 0, c.w, c.h)
    gl.drawArrays(gl.TRIANGLES, 0, 3)
    const px = new Float32Array(c.w * c.h * 4)
    gl.readPixels(0, 0, c.w, c.h, gl.RGBA, gl.FLOAT, px)
    out.push(Array.from(px))
    gl.deleteFramebuffer(fb)
    gl.deleteTexture(tex)
  }
  return { renderer, out, builds }
}

/** ページの中で: 画面の材質（色・辺の線まで）で w × h を描く 1 コマの時間（ms）。samples は画素の中の点の数 */
function timeFrame({ c, glsl, fragment, samples, setInfoSrc }) {
  const setInfo = (0, eval)(setInfoSrc)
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
${glsl}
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
  setInfo(gl, prog, c.info)
  gl.uniform1f(u('uRatio'), 1)
  gl.uniform1i(u('uSamples'), samples)
  gl.uniform1i(u('uFill'), 0)
  gl.uniform3f(u('uColA'), 0.5, 0.6, 0.9)
  gl.uniform3f(u('uColB'), 0.9, 0.9, 1.0)
  gl.uniform3f(u('uEdgeCol'), 0.1, 0.2, 0.6)
  gl.uniform3f(u('uGray'), 0.3, 0.3, 0.3)
  gl.uniform1f(u('uEdge'), 1.5)
  gl.uniform1f(u('uTPeriod'), 6)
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
  if (!tq) return { wall: wall[3], gpu: null }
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

const browser = await launchBrowser()
const page = await browser.newPage()
await page.setContent('<!doctype html><title>y1</title>')
const res = await page.evaluate(renderAll, { cases: fx.cases, glsl: TILING_GLSL, setInfoSrc: SET_INFO })
if (res.error) {
  console.log(`✗ ${res.error}`)
  await browser.close()
  process.exit(1)
}
let failed = 0
console.log(`GPU: ${res.renderer}\n`)
console.log('| 図 | 画素（比べる画素） | 偶奇が同じ | GPU で止まった（灰色） | 基準で止まった | 中心の距離が 10⁻³ 以内 | 合格 |')
console.log('|---|---|---|---|---|---|---|')
for (let k = 0; k < fx.cases.length; k++) {
  const c = fx.cases[k]
  const px = res.out[k]
  let n = 0
  let same = 0
  let grayGpu = 0
  let grayCpu = 0
  let near = 0
  for (let i = 0; i < c.w * c.h; i++) {
    if (!c.count[i]) continue
    n++
    const s = px[4 * i]
    const gpu = s < -1.5 ? -2 : s < -0.5 ? -1 : px[4 * i + 1]
    const cpu = c.state[i]
    if (gpu === -1) grayGpu++
    if (cpu === -1) grayCpu++
    if (gpu === cpu && gpu >= 0) {
      same++
      const d = c.center[i]
      if (Math.abs(px[4 * i + 2] - d) <= 1e-3 * Math.max(1, d)) near++
    }
  }
  const rate = n > 0 ? same / n : 0
  const ok = !c.strict || rate >= 0.99
  if (!ok) failed++
  console.log(
    `| ${ok ? '' : '✗ '}${c.name}${c.strict ? '' : '（参考）'} | ${c.w} × ${c.h}（${n}） | ${(rate * 100).toFixed(2)} % | ${grayGpu} | ${grayCpu} | ${same > 0 ? ((near / same) * 100).toFixed(2) : '—'} % | ${ok ? '○' : '✗'} |`,
  )
}
const reuse = res.builds === 1
if (!reuse) failed++
console.log(`\nシェーダーの組み立て: ${res.builds} 回（p・q・a・模型は uniform だけを変えた。${fx.cases.length} 図）${reuse ? '' : ' ✗'}`)

const t = fx.timing
for (const samples of [1, 4]) {
  const r = await page.evaluate(timeFrame, { c: t, glsl: TILING_GLSL, fragment: TILING_FRAGMENT, samples, setInfoSrc: SET_INFO })
  if (r.error) {
    console.log(`✗ 1 コマの時間（点 ${samples}）: ${r.error}`)
    failed++
    continue
  }
  const ms = r.gpu ?? r.wall
  const ok = samples > 1 || ms <= 30
  if (!ok) failed++
  console.log(`1 コマの時間（${t.name}・${t.w} × ${t.h}・画素の中の点 ${samples}）: ${r.gpu !== null ? `GPU ${r.gpu.toFixed(1)} ms（timer query）・` : ''}gl.finish まで ${r.wall.toFixed(1)} ms${samples === 1 ? `（上限 30 ms${ok ? '' : ' ✗'}）` : ''}`)
}
await browser.close()
console.log(failed ? `\n${failed} 項目が失敗` : '\n全部の項目で合格')
process.exit(failed ? 1 : 0)
