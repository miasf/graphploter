// 文書 3 の F6: 一般化ニュートン法（緩和係数 a・2 変数）と収束の図（converge）を画素ごとに描く材質
// （web/src/lib/fractalMaterial.ts の FRACTAL_ESCAPE の fNewton・FRACTAL_FRAGMENT）の検査。
// 計算エンジンが作った GLSL（fStart・fStep。cargo run --profile fasttest --example f6_fixture）と根（収束先の点）を、ブラウザの WebGL2 で描き、
// 基準の実装（Rust の newton_values・converge_values）の画素ごとの値と比べる。ブラウザの選び方は G3 と同じ（tools/gpu-g3/browser.cjs）。
//
//   cd web && npm run test:gpu      （F5 の検査の後に回る）
//   node --experimental-strip-types --no-warnings tools/gpu-f6/check.mjs [fixture.json]
//
// 確かめること:
// 1. 番号の突き合わせ: 式ごとに、GPU の根（収束先の点）の番号（着かない画素は −1）が基準の実装と同じ画素の割合。完了の条件は 99 % 以上。
//    回数 k が同じ画素の割合と、k が同じ画素の ν の差の最大も出す（参考）。点ごとの収束（converge の規則が座標を使う形）は uSelf = 1
// 2. 緩和係数のスライダーは uniform: 同じ GLSL の図（a = 1.7 と a = 0.7 + 0.9i）は、組み立てたシェーダーを使い回して uniform だけを変える
//    （組み立ての回数を数え、GLSL の種類の数と同じこと）
// 3. 1 コマの時間（参考）: 1920 × 1080 の Nova の converge を、画面の材質（色を付ける所まで）で描く時間。画素の中の点 1 つと 4 つ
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
  fixture = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'f6-')), 'fixture.json')
  execFileSync('cargo', ['run', '--profile', 'fasttest', '-q', '--example', 'f6_fixture', '--', fixture], { cwd: path.join(root, 'core'), stdio: 'inherit' })
}
const fx = JSON.parse(fs.readFileSync(fixture, 'utf8'))

/** uniform を入れる（両方のページの関数で同じ。page.evaluate に渡すので文字列にして中で組み立てる） */
const SET_UNIFORMS = `(gl, prog, c) => {
  const u = (name) => gl.getUniformLocation(prog, name)
  const [x0, x1, y0, y1] = c.rect
  gl.uniform2f(u('uQ0'), (x0 + x1) / 2, (y0 + y1) / 2)
  gl.uniform2f(u('uC'), c.w / 2, c.h / 2)
  gl.uniform2f(u('uDx'), (x1 - x0) / c.w, 0)
  gl.uniform2f(u('uDy'), 0, (y1 - y0) / c.h)
  gl.uniform1i(u('uMaxIter'), c.maxIter)
  gl.uniform1f(u('uEps'), c.eps)
  const roots = new Float32Array(32)
  roots.set(c.roots.slice(0, 32))
  gl.uniform2fv(u('uRoots'), roots)
  gl.uniform1i(u('uRootCount'), Math.min(16, c.roots.length / 2))
  gl.uniform1i(u('uSelf'), c.own ? 1 : 0)
  if (c.values.length) gl.uniform1fv(u('uParam'), new Float32Array(c.values))
  return u
}`

/** ページの中で: 図を全部描き、画素ごとの (根の番号, k, ν) と、組み立てたシェーダーの数を返す */
function renderAll({ cases, escape, setUniforms }) {
  const setU = (0, eval)(setUniforms)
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
  // 同じ GLSL はシェーダーを使い回す（スライダー・根は uniform）
  const programs = new Map()
  let builds = 0
  const programOf = (glsl) => {
    if (programs.has(glsl)) return programs.get(glsl)
    const fs = `#version 300 es
precision highp float; precision highp int;
#define F_NEWTON 1
out vec4 o;
${glsl}
${escape}
uniform vec2 uQ0; uniform vec2 uC; uniform vec2 uDx; uniform vec2 uDy;
void main() {
  vec2 q = uQ0 + (gl_FragCoord.x - uC.x) * uDx + (gl_FragCoord.y - uC.y) * uDy;
  o = vec4(fNewton(q), 1.0);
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
    setU(gl, prog, c)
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
    const rootIdx = new Array(c.w * c.h)
    const count = new Array(c.w * c.h)
    const nu = new Array(c.w * c.h)
    for (let k = 0; k < c.w * c.h; k++) {
      rootIdx[k] = px[k * 4]
      count[k] = px[k * 4 + 1]
      nu[k] = px[k * 4 + 2]
    }
    out.push({ root: rootIdx, count, nu })
    gl.deleteFramebuffer(fb)
    gl.deleteTexture(tex)
  }
  return { renderer, out, builds }
}

/** ページの中で: 画面の材質（色まで）で w × h を描く 1 コマの時間（ms）。samples は画素の中の点の数 */
function timeFrame({ c, escape, fragment, samples, setUniforms }) {
  const setU = (0, eval)(setUniforms)
  const canvas = document.createElement('canvas')
  canvas.width = c.w
  canvas.height = c.h
  const gl = canvas.getContext('webgl2', { antialias: false, preserveDrawingBuffer: false })
  const tq = gl.getExtension('EXT_disjoint_timer_query_webgl2')
  const vs = `#version 300 es
in vec2 aPos; void main() { gl_Position = vec4(aPos, 0.0, 1.0); }`
  const fs = `#version 300 es
precision highp float; precision highp int;
#define F_NEWTON 1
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
  const u = setU(gl, prog, c)
  gl.uniform1f(u('uShift'), 0)
  gl.uniform1f(u('uFade'), 8)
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
  return { wall: wall[3], gpu: null }
}

const browser = await launchBrowser()
const page = await browser.newPage()
await page.setContent('<!doctype html><title>f6</title>')
const res = await page.evaluate(renderAll, { cases: fx.cases, escape: FRACTAL_ESCAPE, setUniforms: SET_UNIFORMS })
if (res.error) {
  console.log(`✗ ${res.error}`)
  await browser.close()
  process.exit(1)
}
let failed = 0
console.log(`GPU: ${res.renderer}\n`)
console.log('| 式 | 画素 | 根の数 | 根の番号が同じ画素 | 着く・着かないが違う | 回数 k が同じ画素 | k が同じ画素の ν の差の最大 | 合格 |')
console.log('|---|---|---|---|---|---|---|---|')
for (let k = 0; k < fx.cases.length; k++) {
  const c = fx.cases[k]
  const r = res.out[k]
  if (r.error) {
    console.log(`| ✗ ${c.name} | 組み立ての誤り: ${r.error.split('\n')[0]} | | | | | | ✗ |`)
    failed++
    continue
  }
  const total = c.w * c.h
  let same = 0
  let sameK = 0
  let inout = 0
  let dnu = 0
  for (let i = 0; i < total; i++) {
    if (c.root[i] === r.root[i]) same++
    if (c.root[i] === r.root[i] && c.count[i] === r.count[i]) {
      sameK++
      if (c.root[i] >= 0) dnu = Math.max(dnu, Math.abs(c.nu[i] - r.nu[i]))
    }
    if (c.root[i] < 0 !== r.root[i] < 0) inout++
  }
  if (process.env.F6_DEBUG && c.root.some((v, i) => v !== r.root[i])) {
    const [x0, x1, y0, y1] = c.rect
    let shown = 0
    for (let i = 0; i < total && shown < 12; i++) {
      if (c.root[i] === r.root[i]) continue
      const x = x0 + ((i % c.w) + 0.5) * (x1 - x0) / c.w
      const y = y0 + (Math.floor(i / c.w) + 0.5) * (y1 - y0) / c.h
      console.log(`  (${x.toFixed(4)}, ${y.toFixed(4)}): CPU ${c.root[i]}/${c.count[i]}  GPU ${r.root[i]}/${r.count[i]}`)
      shown++
    }
  }
  const rate = same / total
  const ok = !c.strict || rate >= 0.99
  if (!ok) failed++
  console.log(
    `| ${ok ? '' : '✗ '}${c.name}${c.strict ? '' : '（参考）'} | ${c.w} × ${c.h} | ${c.roots.length / 2} | ${(rate * 100).toFixed(2)} % | ${inout} | ${((sameK / total) * 100).toFixed(2)} % | ${dnu.toExponential(1)} | ${ok ? '○' : '✗'} |`,
  )
}
const kinds = new Set(fx.cases.map((c) => c.glsl)).size
const reuse = res.builds === kinds
if (!reuse) failed++
console.log(`\nシェーダーの組み立て: ${res.builds} 回（GLSL の種類 ${kinds}。緩和係数のスライダー a の値・根だけ違う図は uniform だけを変えた）${reuse ? '' : ' ✗'}`)

const t = fx.timing
for (const samples of [1, 4]) {
  const r = await page.evaluate(timeFrame, { c: t, escape: FRACTAL_ESCAPE, fragment: FRACTAL_FRAGMENT, samples, setUniforms: SET_UNIFORMS })
  if (r.error) {
    console.log(`✗ 1 コマの時間（点 ${samples}）: ${r.error}`)
    failed++
    continue
  }
  console.log(`1 コマの時間（${t.name}・画素の中の点 ${samples}。参考）: ${r.gpu !== null ? `GPU ${r.gpu.toFixed(1)} ms（timer query）・` : ''}gl.finish まで ${r.wall.toFixed(1)} ms`)
}
await browser.close()
console.log(failed ? `\n${failed} 項目が失敗` : '\n全部の項目で合格')
process.exit(failed ? 1 : 0)
