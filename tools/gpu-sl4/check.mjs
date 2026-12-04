// 文書 10 の SL4: 2D の値の塗りを画素ごとに描く材質（web/src/lib/value2dMaterial.ts）の画像の検査。計算エンジンが作った GLSL と、
// 同じ断面の上の Rust の値（cargo run --example value2d_fixture。2D の値の塗りのメッシュの頂点の値）を使い、ヘッドレスの Chromium の WebGL2 で描いて調べる。
//
//   cd web && npm run test:gpu      （G3・G4・G5 の検査の後に回る）
//
// 表示範囲 [−3, 3]²、画素の中心が格子の点（161 × 161）にちょうど来るように描く。確かめること:
// 1. 色の突き合わせ: 密度・sin(x) cos(y) z・ジャイロイドの F の値・3 重積分の図で、画素の色（sRGB 8 ビット）が、Rust の値を valueColor（JS）に
//    通した色と、99 % の画素で 2/255 以内（値が定義される格子の点の画素）
// 2. 3 重積分の図の縁: 領域の外（境目から 2 画素より外）は塗らず、中（2 画素より内）は不透明。縁の画素は半分くらいの濃さ（格子の階段が出ない）
// 3. 等値線の太さ: 密度の等値線（間隔 0.25・太さ 2 画素）を、横の線（y = 0）・縦の線（x = 0）に沿って足した太さが、
//    内側の円（勾配が小さい）でも外側の円（勾配が大きい）でも 2 ± 0.5 画素
import { execFileSync } from 'child_process'
import path from 'path'
import { fileURLToPath, pathToFileURL } from 'url'
import { createRequire } from 'module'

const here = path.dirname(fileURLToPath(import.meta.url))
const root = path.resolve(here, '../..')
// playwright の代わりに playwright-core を使うとき: PLAYWRIGHT_MODULE=playwright-core・PLAYWRIGHT_FROM（その node_modules のあるフォルダの package.json）・
// PLAYWRIGHT_CHANNEL=chrome（入っている Chrome を使う）。gpu-g5 と同じ
const require = createRequire(process.env.PLAYWRIGHT_FROM ?? path.join(root, 'web/package.json'))
const { chromium } = require(process.env.PLAYWRIGHT_MODULE ?? 'playwright')
const lib = (f) => import(pathToFileURL(path.join(root, 'web/src/lib', f)).href)
const { value2dFragment } = await lib('value2dMaterial.ts')
const { valueColor, COLORMAP_INDEX } = await lib('valueColor.ts')

const json = execFileSync('cargo', ['run', '--release', '-q', '--example', 'value2d_fixture'], { cwd: path.join(root, 'core'), encoding: 'utf8', maxBuffer: 1 << 28 })
const cases = JSON.parse(json)

/** 線形の色 → sRGB の 8 ビット（three.js の LinearTosRGB と同じ） */
const srgb8 = (c) => Math.round(255 * Math.min(1, Math.max(0, c < 0.0031308 ? c * 12.92 : 1.055 * Math.pow(c, 0.41666) - 0.055)))
const linear = (b) => {
  const c = b / 255
  return c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4)
}
const BASE = [0.05, 0.3, 0.9]

/** ページの中で 1 つの式を描き、画素ごとの RGBA（下の行から）を返す */
function render({ frag, n, lo, step, affine, values, pos, u }) {
  const canvas = document.createElement('canvas')
  canvas.width = n
  canvas.height = n
  const gl = canvas.getContext('webgl2', { premultipliedAlpha: false, antialias: false })
  const vs = `#version 300 es
in vec2 aPos;
void main() { gl_Position = vec4(aPos, 0.0, 1.0); }`
  const fs = `#version 300 es
precision highp float;
layout(location = 0) out highp vec4 pc_fragColor;
#define gl_FragColor pc_fragColor
${frag.replace(
  '#include <colorspace_fragment>',
  'gl_FragColor.rgb = mix(pow(gl_FragColor.rgb, vec3(0.41666)) * 1.055 - vec3(0.055), gl_FragColor.rgb * 12.92, vec3(lessThanEqual(gl_FragColor.rgb, vec3(0.0031308))));',
)}`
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
  const loc = (name) => gl.getUniformLocation(prog, name)
  // 画素 (i, j) の中心が格子の点 (lo + i step, lo + j step)
  gl.uniform2f(loc('uQ0'), lo, lo)
  gl.uniform2f(loc('uC'), 0.5, 0.5)
  gl.uniform2f(loc('uDx'), step, 0)
  gl.uniform2f(loc('uDy'), 0, step)
  gl.uniform1i(loc('uIters'), 400)
  gl.uniform1f(loc('uPos'), pos)
  gl.uniform1f(loc('uRatio'), 1)
  if (affine.length > 0) {
    const k = affine.length / 4
    const a = []
    const b = []
    for (let i = 0; i < k; i++) {
      a.push(affine[4 * i], affine[4 * i + 1], affine[4 * i + 2])
      b.push(affine[4 * i + 3])
    }
    gl.uniform3fv(loc('uPA'), a)
    gl.uniform1fv(loc('uPb'), b)
  }
  if (values.length > 0) gl.uniform1fv(loc('uParam'), values)
  gl.uniform2f(loc('uRange'), u.range[0], u.range[1])
  gl.uniform1f(loc('uColormap'), u.colormap)
  gl.uniform3f(loc('uBase'), ...u.base)
  gl.uniform1f(loc('uLevel'), u.level)
  gl.uniform1f(loc('uBandStep'), 0)
  gl.uniform2f(loc('uGridSpacing'), 0, 0)
  gl.uniform3f(loc('uGridColor'), 1, 1, 1)
  gl.uniform1f(loc('uGridStrength'), 1)
  gl.uniform1f(loc('uGridWidth'), u.width)
  gl.uniform1f(loc('uFill'), 1)
  const buf = gl.createBuffer()
  gl.bindBuffer(gl.ARRAY_BUFFER, buf)
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW)
  const a = gl.getAttribLocation(prog, 'aPos')
  gl.enableVertexAttribArray(a)
  gl.vertexAttribPointer(a, 2, gl.FLOAT, false, 0, 0)
  gl.viewport(0, 0, n, n)
  gl.clearColor(0, 0, 0, 0)
  gl.clear(gl.COLOR_BUFFER_BIT)
  const t0 = performance.now()
  gl.drawArrays(gl.TRIANGLES, 0, 3)
  const px = new Uint8Array(n * n * 4)
  gl.readPixels(0, 0, n, n, gl.RGBA, gl.UNSIGNED_BYTE, px)
  return { px: Array.from(px), ms: performance.now() - t0 }
}

const browser = await chromium.launch(process.env.PLAYWRIGHT_CHANNEL ? { channel: process.env.PLAYWRIGHT_CHANNEL } : {})
const page = await browser.newPage()
let failed = 0
const report = (label, what, good, detail) => {
  if (!good) failed++
  console.log(`| ${label} | ${what} | ${good ? '○' : '✗'} | ${detail} |`)
}
console.log('| 式 | 確かめたこと | 結果 | 数 |')
console.log('|---|---|---|---|')

for (const c of cases) {
  const n = c.n + 1
  const step = (c.hi - c.lo) / c.n
  const triple = c.info[1] > 0
  const colormap = triple ? 'turbo' : 'viridis'
  const u = { range: c.range, colormap: COLORMAP_INDEX[colormap], base: BASE, level: 0, width: 1 }
  const r = await page.evaluate(render, { frag: value2dFragment(c.glsl), n, lo: c.lo, step, affine: c.affine, values: c.values, pos: c.pos, u })
  if (r.error) {
    report(c.label, 'コンパイル', false, r.error.split('\n')[0])
    continue
  }
  // 1. 色の突き合わせ
  let total = 0
  let good = 0
  let worst = 0
  for (let j = 0; j < n; j++) {
    for (let i = 0; i < n; i++) {
      const v = c.grid[j * n + i]
      if (v === null) continue
      const want = valueColor(v, c.range, colormap, BASE).map(srgb8)
      const k = (j * n + i) * 4
      // 領域の縁の画素（塗る割合が 1 未満）は、色は同じでも不透明度が違うので色だけを比べる
      const d = Math.max(...[0, 1, 2].map((ch) => Math.abs(r.px[k + ch] - want[ch])))
      total++
      if (d <= 2) good++
      worst = Math.max(worst, d)
    }
  }
  report(c.label, '画素の色が Rust の値の色と 2/255 以内の割合（99 % 以上）', total > 0 && good / total >= 0.99, `${((100 * good) / total).toFixed(2)} %（${total} 画素、最大の差 ${worst}/255、${r.ms.toFixed(0)} ms）`)
  // 2. 3 重積分の図の縁（領域 x² + y² + c² ≤ 4 の断面の円）
  if (triple) {
    const R = Math.sqrt(4 - c.pos * c.pos)
    let outside = 0
    let inside = 0
    let edge = 0
    let edgeBad = 0
    for (let j = 0; j < n; j++) {
      for (let i = 0; i < n; i++) {
        const dist = (Math.hypot(c.lo + i * step, c.lo + j * step) - R) / step // 画素
        const a = r.px[(j * n + i) * 4 + 3]
        if (dist > 2 && a !== 0) outside++
        if (dist < -2 && a !== 255) inside++
        if (a > 0 && a < 255) {
          edge++
          if (Math.abs(dist) > 1.5) edgeBad++
        }
      }
    }
    report(c.label, '領域の外は塗らず、中は不透明', outside === 0 && inside === 0, `外で塗った ${outside}・中で透けた ${inside}`)
    report(c.label, '縁の画素は途中の濃さ（境目から 1.5 画素以内）', edge > 100 && edgeBad === 0, `途中の濃さの画素 ${edge}・離れた所 ${edgeBad}`)
  }
}

// 3. 等値線の太さ（密度、c = 0。色の範囲を値の外に置いて塗りを 1 色にし、線の白の割合を読む）
{
  const c = cases[0]
  const n = c.n + 1
  const step = (c.hi - c.lo) / c.n
  const width = 2
  const u = { range: [1e6, 2e6], colormap: COLORMAP_INDEX.viridis, base: BASE, level: 0.25, width }
  const r = await page.evaluate(render, { frag: value2dFragment(c.glsl), n, lo: c.lo, step, affine: c.affine, values: c.values, pos: 0, u })
  if (r.error) {
    report('等値線', 'コンパイル', false, r.error.split('\n')[0])
  } else {
    // 塗りの色（線の無い所。緑の成分は viridis の 0 でほぼ 0）と、線の白の割合 a = (線形の緑 − 塗りの緑) / (1 − 塗りの緑)
    const g0 = linear(srgb8(valueColor(-1e9, [1e6, 2e6], 'viridis', BASE)[1]))
    const cover = (i, j) => (linear(r.px[(j * n + i) * 4 + 1]) - g0) / (1 - g0)
    const mid = Math.round(-c.lo / step) // 座標 0 の画素
    const thick = []
    for (const level of [0.75, 0.5, 0.25, 0, -0.25, -0.5, -0.75]) {
      const rad = Math.sqrt(4 * (1 - level)) // 1 − r²/4 = level
      if (rad > 2.9) continue
      for (const sign of [1, -1]) {
        const at = Math.round((sign * rad - c.lo) / step)
        let row = 0
        let col = 0
        // 線の太さ 2 画素の線は中心から 1.5 画素まで。隣の等値線（外側の円では 5.5 画素ほど先）を数えないよう ±3 画素だけ足す
        for (let d = -3; d <= 3; d++) {
          row += cover(at + d, mid)
          col += cover(mid, at + d)
        }
        thick.push({ rad, row, col })
      }
    }
    const all = thick.flatMap((t) => [t.row, t.col])
    const okAll = all.every((t) => Math.abs(t - width) <= 0.5)
    report('密度の等値線（太さ 2 画素）', '太さが場所によらず 2 ± 0.5 画素（内側の円と外側の円）', okAll && thick.length >= 10, thick.map((t) => `r ${t.rad.toFixed(2)}: ${t.row.toFixed(2)}・${t.col.toFixed(2)}`).join('、'))
  }
}

await browser.close()
console.log(failed ? `\n${failed} 項目が失敗` : '\n全部の項目で合格')
process.exit(failed ? 1 : 0)
