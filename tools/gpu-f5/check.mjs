// 文書 3 の F5: 反復の写像で点の群を動かす材質（web/src/lib/iterateMaterial.ts の ITERATE_CORE・ITERATE_VERTEX）の検査。
// 計算エンジンが作った GLSL（fStart・fStep。cargo run --profile fasttest --example iterate_fixture）で、点 i の回数 t の位置を
// ブラウザの WebGL2 で計算し（点 i を浮動小数点数の画像の画素 i に書く）、基準の実装（Rust の iterate_positions）の位置と比べる。
// ブラウザの選び方は G3 と同じ（tools/gpu-g3/browser.cjs）。
//
//   cd web && npm run test:gpu      （F4 の検査の後に回る）
//   node --experimental-strip-types --no-warnings tools/gpu-f5/check.mjs [fixture.json]
//
// 確かめること:
// 1. 位置の突き合わせ（完了の条件）: z³ − 1 のニュートン法・z² − 1・エノン写像で、t = 0, 1, 2, 5, 10 の点の位置の差が
//    表示範囲の幅の 10⁻⁴ 以内の点が 99 % 以上。描く・描かない（有限でない・表示範囲の 4 倍の外）が食い違った点は外れに数える
//    文書 3 の F7 の初項で書いた漸化式（2 項の漸化式の vec4・組 (u_n, v_n)）も同じ条件。割線法は参考（収束しない周期の軌道の近くで丸めの差が広がる）
// 2. t は uniform: 同じ GLSL の図は、組み立てたシェーダーを使い回して uniform だけを変える（組み立ての回数 = GLSL の種類の数）
// 3. 1 コマの時間（完了の条件 4 ms 以内）: 6.5 万点・N = 40・t = 40 を、画面の材質（ITERATE_VERTEX と色）で 1920 × 1080 に描く時間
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
const { ITERATE_CORE, ITERATE_VERTEX } = await import(pathToFileURL(path.join(root, 'web/src/lib/iterateMaterial.ts')).href)
const { FRACTAL_ESCAPE } = await import(pathToFileURL(path.join(root, 'web/src/lib/fractalMaterial.ts')).href)

let fixture = process.argv[2]
if (!fixture) {
  fixture = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'iterate-')), 'fixture.json')
  execFileSync('cargo', ['run', '--profile', 'fasttest', '-q', '--example', 'iterate_fixture', '--', fixture], { cwd: path.join(root, 'core'), stdio: 'inherit' })
}
const fx = JSON.parse(fs.readFileSync(fixture, 'utf8'))

/** ページの中で: 図ごと・t ごとに点の位置を計算して読み、組み立てたシェーダーの数を返す */
function renderAll({ cases, core }) {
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
  const fsrc = `#version 300 es
precision highp float;
in vec4 vOut; out vec4 o;
void main() { o = vOut; }`
  const programs = new Map()
  let builds = 0
  const programOf = (glsl) => {
    if (programs.has(glsl)) return programs.get(glsl)
    // 点 i を画像の画素 (i mod W, ⌊i / W⌋) に置き、位置と「描くか」を書く
    const vs = `#version 300 es
precision highp float; precision highp int;
${glsl}
${core}
uniform int uW; uniform int uH;
out vec4 vOut;
void main() {
  int i = gl_VertexID;
  bool ok;
  vec2 p = iPosition(i, uT, ok);
  vOut = vec4(p, ok ? 1.0 : 0.0, 1.0);
  int x = i - (i / uW) * uW;
  int y = i / uW;
  gl_Position = vec4((float(x) + 0.5) / float(uW) * 2.0 - 1.0, (float(y) + 0.5) / float(uH) * 2.0 - 1.0, 0.0, 1.0);
  gl_PointSize = 1.0;
}`
    const prog = gl.createProgram()
    gl.attachShader(prog, sh(gl.VERTEX_SHADER, vs))
    gl.attachShader(prog, sh(gl.FRAGMENT_SHADER, fsrc))
    gl.linkProgram(prog)
    if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(prog))
    builds++
    programs.set(glsl, prog)
    return prog
  }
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
    const n = c.nx * c.ny
    const w = Math.min(n, 1024)
    const h = Math.ceil(n / w)
    gl.uniform1i(u('uW'), w)
    gl.uniform1i(u('uH'), h)
    gl.uniform1i(u('uSteps'), c.steps)
    gl.uniform4f(u('uBox'), c.rect[0], c.rect[2], c.rect[1] - c.rect[0], c.rect[3] - c.rect[2])
    gl.uniform1i(u('uNx'), c.nx)
    gl.uniform1i(u('uNy'), c.ny)
    if (c.values.length) gl.uniform1fv(u('uParam'), new Float32Array(c.values))
    const tex = gl.createTexture()
    gl.bindTexture(gl.TEXTURE_2D, tex)
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, w, h, 0, gl.RGBA, gl.FLOAT, null)
    const fb = gl.createFramebuffer()
    gl.bindFramebuffer(gl.FRAMEBUFFER, fb)
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0)
    gl.viewport(0, 0, w, h)
    const perT = []
    for (const t of c.ts) {
      gl.uniform1f(u('uT'), t)
      gl.clearColor(0, 0, 0, 0)
      gl.clear(gl.COLOR_BUFFER_BIT)
      gl.drawArrays(gl.POINTS, 0, n)
      const px = new Float32Array(w * h * 4)
      gl.readPixels(0, 0, w, h, gl.RGBA, gl.FLOAT, px)
      const pos = new Array(2 * n)
      const ok = new Array(n)
      for (let i = 0; i < n; i++) {
        pos[2 * i] = px[4 * i]
        pos[2 * i + 1] = px[4 * i + 1]
        ok[i] = px[4 * i + 2] > 0.5
      }
      perT.push({ pos, ok })
    }
    out.push({ perT })
    gl.deleteFramebuffer(fb)
    gl.deleteTexture(tex)
  }
  return { renderer, out, builds }
}

/** ページの中で: 画面の材質（ITERATE_VERTEX と色）で 1920 × 1080 に点を描く 1 コマの時間（ms）。rootColor なら行き着く根の色 */
function timeFrame({ c, core, vertex, escape, rootColor }) {
  const canvas = document.createElement('canvas')
  canvas.width = 1920
  canvas.height = 1080
  const gl = canvas.getContext('webgl2', { antialias: false, preserveDrawingBuffer: false })
  const tq = gl.getExtension('EXT_disjoint_timer_query_webgl2')
  const vs = `#version 300 es
precision highp float; precision highp int;
#define varying out
#define F_NEWTON 1
uniform mat4 projectionMatrix; uniform mat4 modelViewMatrix;
${c.glsl}
${escape}
${core}
${vertex}`
  const fs = `#version 300 es
precision highp float;
in vec3 vColor; out vec4 o;
void main() { o = vec4(vColor, 1.0); }`
  const sh = (type, src) => {
    const s = gl.createShader(type)
    gl.shaderSource(s, src)
    gl.compileShader(s)
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s))
    return s
  }
  const prog = gl.createProgram()
  try {
    gl.attachShader(prog, sh(gl.VERTEX_SHADER, vs))
    gl.attachShader(prog, sh(gl.FRAGMENT_SHADER, fs))
  } catch (e) {
    return { error: String(e.message || e) }
  }
  gl.linkProgram(prog)
  if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) return { error: gl.getProgramInfoLog(prog) }
  gl.useProgram(prog)
  const u = (name) => gl.getUniformLocation(prog, name)
  // 表示範囲 view を画面いっぱいに（行列は x, y を 1 / 半分の幅 倍）
  const [x0, x1, y0, y1] = c.view
  const m = new Float32Array([2 / (x1 - x0), 0, 0, 0, 0, 2 / (y1 - y0), 0, 0, 0, 0, 1, 0, -(x0 + x1) / (x1 - x0), -(y0 + y1) / (y1 - y0), 0, 1])
  gl.uniformMatrix4fv(u('projectionMatrix'), false, new Float32Array([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]))
  gl.uniformMatrix4fv(u('modelViewMatrix'), false, m)
  gl.uniform1f(u('uT'), c.steps)
  gl.uniform1i(u('uSteps'), c.steps)
  gl.uniform1i(u('uMaxIter'), c.steps)
  gl.uniform4f(u('uBox'), c.rect[0], c.rect[2], c.rect[1] - c.rect[0], c.rect[3] - c.rect[2])
  gl.uniform1i(u('uNx'), c.nx)
  gl.uniform1i(u('uNy'), c.ny)
  gl.uniform4f(u('uView'), x0, y0, x1, y1)
  gl.uniform1f(u('uSize'), 3)
  gl.uniform1i(u('uColor'), rootColor ? 1 : 0)
  gl.uniform1f(u('uEps'), 1e-4)
  const w = Math.PI * 2 / 3
  gl.uniform2fv(u('uRoots'), new Float32Array([Math.cos(w), -Math.sin(w), 1, 0, Math.cos(w), Math.sin(w), ...new Array(26).fill(0)]))
  gl.uniform1i(u('uRootCount'), 3)
  if (c.values.length) gl.uniform1fv(u('uParam'), new Float32Array(c.values))
  gl.viewport(0, 0, 1920, 1080)
  const n = c.nx * c.ny
  const one = new Uint8Array(4)
  const draw = () => {
    gl.clear(gl.COLOR_BUFFER_BIT)
    gl.drawArrays(gl.POINTS, 0, n)
    gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, one)
  }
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
    gl.clear(gl.COLOR_BUFFER_BIT)
    gl.drawArrays(gl.POINTS, 0, n)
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
await page.setContent('<!doctype html><title>f5</title>')
const res = await page.evaluate(renderAll, { cases: fx.cases, core: ITERATE_CORE })
if (res.error) {
  console.log(`✗ ${res.error}`)
  await browser.close()
  process.exit(1)
}
let failed = 0
console.log(`GPU: ${res.renderer}\n`)
console.log('| 式 | 点 | t | 差が表示範囲の 10⁻⁴ 以内 | 描く・描かないの食い違い | 差の最大（表示範囲の幅に対して） | 合格 |')
console.log('|---|---|---|---|---|---|---|')
for (let k = 0; k < fx.cases.length; k++) {
  const c = fx.cases[k]
  const r = res.out[k]
  if (r.error) {
    console.log(`| ✗ ${c.name} | 組み立ての誤り: ${r.error.split('\n')[0]} | | | | | ✗ |`)
    failed++
    continue
  }
  const n = c.nx * c.ny
  const [x0, x1, y0, y1] = c.view
  const width = x1 - x0
  const cx = (x0 + x1) / 2
  const cy = (y0 + y1) / 2
  // 描くか（有限・表示範囲の 4 倍の中）。材質と同じ判定
  const shown = (x, y) => x !== null && y !== null && Math.abs(x - cx) <= 2 * (x1 - x0) && Math.abs(y - cy) <= 2 * (y1 - y0)
  c.ts.forEach((t, ti) => {
    const want = c.pos[ti]
    const got = r.perT[ti]
    let good = 0
    let mismatch = 0
    let worst = 0
    for (let i = 0; i < n; i++) {
      const a = shown(want[2 * i], want[2 * i + 1])
      const gx = got.pos[2 * i]
      const gy = got.pos[2 * i + 1]
      const b = got.ok[i] && shown(gx, gy)
      if (a !== b) {
        mismatch++
        continue
      }
      if (!a) {
        good++
        continue
      }
      const d = Math.hypot(gx - want[2 * i], gy - want[2 * i + 1]) / width
      worst = Math.max(worst, d)
      if (d <= 1e-4) good++
    }
    const rate = good / n
    // strict が false の式は参考（軌道がカオス的で、32 ビットの丸めの差が回を追って広がる。文書 3 の F7 の割線法）
    const ok = c.strict === false || rate >= 0.99
    if (!ok) failed++
    console.log(`| ${ok ? '' : '✗ '}${c.name}${c.strict === false ? '（参考）' : ''} | ${n} | ${t} | ${(rate * 100).toFixed(2)} % | ${mismatch} | ${worst.toExponential(1)} | ${ok ? '○' : '✗'} |`)
  })
}
const kinds = new Set(fx.cases.map((c) => c.glsl)).size
const reuse = res.builds === kinds
if (!reuse) failed++
console.log(`\nシェーダーの組み立て: ${res.builds} 回（GLSL の種類 ${kinds}。t・スライダーの値だけ違う図は uniform だけを変えた）${reuse ? '' : ' ✗'}`)

const tc = fx.timing
for (const rootColor of [false, true]) {
  const r = await page.evaluate(timeFrame, { c: tc, core: ITERATE_CORE, vertex: ITERATE_VERTEX, escape: FRACTAL_ESCAPE, rootColor })
  if (r.error) {
    console.log(`✗ 1 コマの時間: ${r.error}`)
    failed++
    continue
  }
  const ms = r.gpu ?? r.wall
  // 完了の条件は始めの位置の色（既定）で 4 ms 以内。根の色は参考
  const ok = rootColor || ms <= 4
  if (!ok) failed++
  console.log(
    `1 コマの時間（${tc.name}・${rootColor ? '行き着く根の色。参考' : '始めの位置の色'}）: ${r.gpu !== null ? `GPU ${r.gpu.toFixed(2)} ms（timer query）・` : ''}gl.readPixels まで ${r.wall.toFixed(2)} ms${ok ? '' : ' ✗（4 ms を超えた）'}`,
  )
}
await browser.close()
console.log(failed ? `\n${failed} 項目が失敗` : '\n全部の項目で合格')
process.exit(failed ? 1 : 0)
