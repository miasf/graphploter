// 文書 3 の I3: 3D のフラクタル（メンガーのスポンジ・マンデルバルブ）を距離の見積もりの光線で描く材質（web/src/lib/deGlsl.ts の DE_GLSL）の検査。
// 基準の実装（Rust の core/src/fractal3d.rs の march。cargo run --profile fasttest --example i3_fixture）が画素ごとに飛ばした光線と、
// ブラウザの WebGL2 で同じ光線を飛ばした結果を比べる。ブラウザの選び方は G3 と同じ（tools/gpu-g3/browser.cjs）。
//
//   cd web && npm run test:gpu      （ほかの検査の後に回る）
//   node --experimental-strip-types --no-warnings tools/gpu-i3/check.mjs [fixture.json]
//
// 確かめること:
// 1. 当たり・外れが基準の実装と同じ画素の割合（99 % 以上。違うのは輪郭をかすめる光線の 32 ビットの丸めだけ）。
//    両方とも当たった画素で、当たった距離の差が 1 画素の大きさ（その距離での）以内の割合と、歩数の差の中央
// 2. 1 コマの時間: 1920 × 1080 のメンガーのスポンジ（n = 5）・マンデルバルブ（p = 8・N = 10）を、法線と歩数の暗さまで描く時間。
//    完了の条件は 30 ms 以内（timer query があればその値、無ければ gl.finish までの時間）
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
const { DE_GLSL, DE_STILL } = await import(pathToFileURL(path.join(root, 'web/src/lib/deGlsl.ts')).href)

let fixture = process.argv[2]
if (!fixture) {
  fixture = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'i3-')), 'fixture.json')
  execFileSync('cargo', ['run', '--profile', 'fasttest', '-q', '--example', 'i3_fixture', '--', fixture], { cwd: path.join(root, 'core'), stdio: 'inherit' })
}
const fx = JSON.parse(fs.readFileSync(fixture, 'utf8'))

/** 画素ごとに光線を飛ばすシェーダー（mode 0: 当たりの距離と歩数、1: 法線と歩数の暗さまでの色） */
function fragment(kind, glsl) {
  return `#version 300 es
precision highp float; precision highp int;
#define DE_KIND ${kind}
${glsl}
uniform vec3 uEye;
uniform vec3 uF;
uniform vec3 uR;
uniform vec3 uU;
uniform vec2 uSize;
uniform float uHalf;
uniform int uMode;
out vec4 o;
void main() {
  vec2 p = gl_FragCoord.xy - 0.5 * uSize;
  vec3 d = normalize(uF + p.x * uPixel * uR + p.y * uPixel * uU);
  vec3 inv = 1.0 / d;
  vec3 a = (vec3(-uHalf) - uEye) * inv;
  vec3 b = (vec3(uHalf) - uEye) * inv;
  vec3 lo = min(a, b);
  vec3 hi = max(a, b);
  float t0 = max(max(lo.x, lo.y), max(lo.z, 0.0));
  float t1 = min(hi.x, min(hi.y, hi.z));
  float t = -1.0;
  int steps = -1;
  if (t0 < t1) {
    float th;
    int st;
    if (deMarch(uEye, d, t0, t1, th, st) == 1) {
      t = th;
      steps = st;
    }
  }
  if (uMode == 0) {
    o = vec4(t, float(steps), 0.0, 1.0);
    return;
  }
  if (t < 0.0) {
    o = vec4(0.0);
    return;
  }
  vec3 n = deNormal(uEye + t * d, max(0.5 * uPixel * t, 1e-6));
  float light = max(dot(n, normalize(vec3(1.0, -2.0, 3.0))), 0.0) * 0.8 + 0.2;
  o = vec4(vec3(light) * clamp(1.0 - float(steps) / 120.0, 0.25, 1.0), 1.0);
}`
}

/** ページの中で: 図ごとに光線を飛ばし、画素ごとの (t, 歩数) を返す。timing があれば 1 コマの時間も */
async function run({ cases, timing, kinds, still }) {
  const canvas = document.createElement('canvas')
  const gl = canvas.getContext('webgl2', { antialias: false })
  if (!gl) return { error: 'WebGL2 が使えない' }
  if (!gl.getExtension('EXT_color_buffer_float')) return { error: 'EXT_color_buffer_float が無い' }
  const tq = gl.getExtension('EXT_disjoint_timer_query_webgl2')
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
  const programs = kinds.map((src) => {
    const prog = gl.createProgram()
    gl.attachShader(prog, sh(gl.VERTEX_SHADER, vs))
    gl.attachShader(prog, sh(gl.FRAGMENT_SHADER, src))
    gl.linkProgram(prog)
    if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(prog))
    return prog
  })
  const buf = gl.createBuffer()
  gl.bindBuffer(gl.ARRAY_BUFFER, buf)
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW)
  const setup = (c, mode) => {
    const prog = programs[c.kind]
    gl.useProgram(prog)
    const u = (name) => gl.getUniformLocation(prog, name)
    gl.uniform3fv(u('uEye'), c.eye)
    gl.uniform3fv(u('uF'), c.f)
    gl.uniform3fv(u('uR'), c.r)
    gl.uniform3fv(u('uU'), c.u)
    gl.uniform2f(u('uSize'), c.w, c.h)
    gl.uniform1f(u('uHalf'), c.half)
    gl.uniform1i(u('uMode'), mode)
    gl.uniform1f(u('uPixel'), c.pixel)
    gl.uniform1i(u('uMaxSteps'), still.steps)
    gl.uniform1i(u('uWork'), still.work)
    gl.uniform1i(u('uDepth'), c.kind === 0 ? c.a : 0)
    gl.uniform1f(u('uPower'), c.kind === 1 ? c.a : 8)
    gl.uniform1i(u('uBulbIters'), c.kind === 1 ? c.b : 1)
    const loc = gl.getAttribLocation(prog, 'aPos')
    gl.enableVertexAttribArray(loc)
    gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0)
    gl.viewport(0, 0, c.w, c.h)
  }
  const out = []
  for (const c of cases) {
    const tex = gl.createTexture()
    gl.bindTexture(gl.TEXTURE_2D, tex)
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, c.w, c.h, 0, gl.RGBA, gl.FLOAT, null)
    const fb = gl.createFramebuffer()
    gl.bindFramebuffer(gl.FRAMEBUFFER, fb)
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0)
    setup(c, 0)
    gl.drawArrays(gl.TRIANGLES, 0, 3)
    const px = new Float32Array(c.w * c.h * 4)
    gl.readPixels(0, 0, c.w, c.h, gl.RGBA, gl.FLOAT, px)
    const t = []
    const steps = []
    for (let k = 0; k < c.w * c.h; k++) {
      t.push(px[4 * k])
      steps.push(px[4 * k + 1])
    }
    out.push({ t, steps })
    gl.deleteFramebuffer(fb)
    gl.deleteTexture(tex)
  }
  // 1 コマの時間（色まで。画面と同じ 8 ビットの描画先）
  const times = []
  for (const c of timing) {
    const tex = gl.createTexture()
    gl.bindTexture(gl.TEXTURE_2D, tex)
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, c.w, c.h, 0, gl.RGBA, gl.UNSIGNED_BYTE, null)
    const fb = gl.createFramebuffer()
    gl.bindFramebuffer(gl.FRAMEBUFFER, fb)
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0)
    setup(c, 1)
    const one = new Uint8Array(4)
    const draw = () => {
      gl.drawArrays(gl.TRIANGLES, 0, 3)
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
      gpu = await new Promise((resolve) => {
        const poll = () => {
          if (!qs.every((q) => gl.getQueryParameter(q, gl.QUERY_RESULT_AVAILABLE))) return setTimeout(poll, 10)
          if (gl.getParameter(tq.GPU_DISJOINT_EXT)) return resolve(null)
          resolve(qs.map((q) => gl.getQueryParameter(q, gl.QUERY_RESULT) / 1e6).sort((a, b) => a - b)[3])
        }
        poll()
      })
    }
    times.push({ wall: wall[3], gpu })
    gl.deleteFramebuffer(fb)
    gl.deleteTexture(tex)
  }
  return { renderer, out, times }
}

const browser = await launchBrowser()
const page = await browser.newPage()
await page.setContent('<!doctype html><title>i3</title>')
const res = await page.evaluate(run, { cases: fx.cases, timing: fx.timing, kinds: [fragment(0, DE_GLSL), fragment(1, DE_GLSL)], still: DE_STILL })
if (res.error) {
  console.log(`✗ ${res.error}`)
  await browser.close()
  process.exit(1)
}
let failed = 0
console.log(`GPU: ${res.renderer}\n`)
console.log('| 図 | 画素 | 当たり・外れが同じ | 当たりの画素 | 距離の差が 1 画素以内 | 歩数の差の中央 | 合格 |')
console.log('|---|---|---|---|---|---|---|')
for (let k = 0; k < fx.cases.length; k++) {
  const c = fx.cases[k]
  const r = res.out[k]
  const total = c.w * c.h
  let same = 0
  let hits = 0
  let near = 0
  const ds = []
  for (let i = 0; i < total; i++) {
    const a = c.t[i]
    const b = r.t[i]
    if (a < 0 === b < 0) same++
    if (a >= 0 && b >= 0) {
      hits++
      if (Math.abs(a - b) <= c.pixel * a) near++
      ds.push(Math.abs(c.steps[i] - r.steps[i]))
    }
  }
  ds.sort((x, y) => x - y)
  const rate = same / total
  const nearRate = hits ? near / hits : 1
  const ok = rate >= 0.99 && nearRate >= 0.99
  if (!ok) failed++
  console.log(
    `| ${ok ? '' : '✗ '}${c.name} | ${c.w} × ${c.h} | ${(rate * 100).toFixed(2)} % | ${hits} | ${(nearRate * 100).toFixed(2)} % | ${ds.length ? ds[ds.length >> 1] : '-'} | ${ok ? '○' : '✗'} |`,
  )
}
console.log('')
for (let k = 0; k < fx.timing.length; k++) {
  const c = fx.timing[k]
  const r = res.times[k]
  const ms = r.gpu ?? r.wall
  const ok = ms <= 30
  if (!ok) failed++
  console.log(`1 コマの時間（${c.name}・${c.w} × ${c.h}）: ${r.gpu !== null ? `GPU ${r.gpu.toFixed(1)} ms（timer query）・` : ''}gl.finish まで ${r.wall.toFixed(1)} ms（上限 30 ms${ok ? '' : ' ✗'}）`)
}
await browser.close()
console.log(failed ? `\n${failed} 項目が失敗` : '\n全部の項目で合格')
process.exit(failed ? 1 : 0)
