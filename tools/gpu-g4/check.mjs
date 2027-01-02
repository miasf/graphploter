// 計画 12 章の G4: 2D 表示の画素ごとの描き方の画像の検査。計算エンジンが作った GLSL（cargo run --example gpu2d_fixture）と、
// 画面の材質の判定と塗り（web/src/lib/gpu2dMaterial.ts の GPU2D_FRAGMENT）を、ブラウザの WebGL2 で描いて調べる（ブラウザの選び方は tools/gpu-g3/browser.cjs）。
//
//   cd web && npm run test:gpu      （G3 の答え合わせの後に回る）
//
// 表示範囲 [−5, 5]²、400 × 400 画素（1 単位 40 画素）、線の太さ 3 画素。確かめること:
// - 1/x = y: 極（x = 0）に縦の線が出ない。双曲線は出る
// - floor(x) = y: 段差の縦の線が出ない。段は出る
// - (x² + y² − 1)² = 0: 符号の変わらない零点の円が出る（太さはふつうの線と同じくらい）
// - sin(1/x) = y: 落ちずに描ける。原点から離れた所の曲線は出る
// - 不等式の領域: 中は塗り、外は塗らない。≤ の境目は実線、< の境目は描かない（点線はメッシュの線のまま）
// - 2D の切り口の位置 c（uniform の uPos。文書 10 の SL1）: 球の z = 1 の切り口が半径 √3 の円
// - 外部の塗り（uniform の uOutside。文書 11 の PT0）: 単位円板の外の画素が灰色、中は式の色で、uOutside = 0 の絵と同じ画素
// - 「または」の領域（計算エンジンの道 graph_core::plot で作った GLSL。#368）: 中だけを塗り、平面全体を塗らない。境目の画素は途中の濃さ
import { execFileSync } from 'child_process'
import path from 'path'
import { fileURLToPath, pathToFileURL } from 'url'
import { createRequire } from 'module'
import { readFileSync } from 'fs'

const here = path.dirname(fileURLToPath(import.meta.url))
const root = path.resolve(here, '../..')
// ブラウザの選び方（手元の Chrome と本物の GPU・SwiftShader）は G3 と同じ（tools/gpu-g3/browser.cjs）
const require = createRequire(import.meta.url)
const { launchBrowser } = require('../gpu-g3/browser.cjs')
const { GPU2D_FRAGMENT, rimDefine } = await import(pathToFileURL(path.join(root, 'web/src/lib/gpu2dMaterial.ts')).href)

// GPU2D_FIXTURE に JSON のファイルを渡すと、組み立てずにそれを使う
const json = process.env.GPU2D_FIXTURE ? readFileSync(process.env.GPU2D_FIXTURE, 'utf8') : execFileSync('cargo', ['run', '--profile', 'fasttest', '-q', '--example', 'gpu2d_fixture'], { cwd: path.join(root, 'core'), encoding: 'utf8' })
const cases = JSON.parse(json)

const N = 400
const DOM = [-5, -5, 5, 5]

/** ページの中で 1 つの図形を描き、画素ごとの不透明度（0〜255、下の行から）と時間を返す */
function render({ glsl, frag, n, dom, width, affine, pos, color, outside, rgba }) {
  const canvas = document.createElement('canvas')
  canvas.width = n
  canvas.height = n
  const gl = canvas.getContext('webgl2', { premultipliedAlpha: false, antialias: false })
  const vs = `#version 300 es
in vec2 aPos;
void main() { gl_Position = vec4(aPos, 0.0, 1.0); }`
  const fs = `#version 300 es
precision highp float; precision highp int;
layout(location = 0) out highp vec4 pc_fragColor;
#define gl_FragColor pc_fragColor
${glsl}
${frag.replace('#include <colorspace_fragment>', '')}`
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
  // 画素 → 座標: 画面の中央の画素が表示範囲の中心
  gl.uniform2f(u('uQ0'), (dom[0] + dom[2]) / 2, (dom[1] + dom[3]) / 2)
  gl.uniform2f(u('uC'), n / 2, n / 2)
  gl.uniform2f(u('uDx'), (dom[2] - dom[0]) / n, 0)
  gl.uniform2f(u('uDy'), 0, (dom[3] - dom[1]) / n)
  gl.uniform1i(u('uIters'), 700)
  // 2D の切り口の平面の位置（文書 10 の SL1。GLSL には入れず uniform で渡す）
  gl.uniform1f(u('uPos'), pos ?? 0)
  // 1 次式で受け取る形: 式の座標は画素の座標そのまま（P = (q.x, q.y, 0)）
  if (affine) {
    gl.uniform3fv(u('uPA'), [1, 0, 0, 0, 1, 0, 0, 0, 1])
    gl.uniform1fv(u('uPb'), [0, 0, 0])
  }
  const c = color ?? [1, 1, 1]
  gl.uniform3f(u('uColor'), c[0], c[1], c[2])
  // 外部の塗り（PT0）。渡さなければ uniform の既定の 0（塗らない）
  if (outside) gl.uniform4f(u('uOutside'), outside[0], outside[1], outside[2], outside[3])
  gl.uniform1f(u('uWidth'), width)
  gl.uniform1f(u('uRatio'), 1)
  gl.uniform1f(u('uFill'), 0.5)
  gl.uniform2f(u('uGridSpacing'), 0, 0)
  gl.uniform1f(u('uGridWidth'), 1)
  const buf = gl.createBuffer()
  gl.bindBuffer(gl.ARRAY_BUFFER, buf)
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW)
  const loc = gl.getAttribLocation(prog, 'aPos')
  gl.enableVertexAttribArray(loc)
  gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0)
  gl.viewport(0, 0, n, n)
  gl.clearColor(0, 0, 0, 0)
  const px = new Uint8Array(n * n * 4)
  const t0 = performance.now()
  gl.clear(gl.COLOR_BUFFER_BIT)
  gl.drawArrays(gl.TRIANGLES, 0, 3)
  gl.readPixels(0, 0, n, n, gl.RGBA, gl.UNSIGNED_BYTE, px)
  const ms = performance.now() - t0
  const alpha = []
  for (let i = 0; i < n * n; i++) alpha.push(px[i * 4 + 3])
  return rgba ? { alpha, ms, rgba: Array.from(px) } : { alpha, ms }
}

/** 座標 (x, y) の画素の不透明度（0〜1） */
const at = (alpha, x, y) => {
  const i = Math.round(((x - DOM[0]) / (DOM[2] - DOM[0])) * N - 0.5)
  const j = Math.round(((y - DOM[1]) / (DOM[3] - DOM[1])) * N - 0.5)
  if (i < 0 || j < 0 || i >= N || j >= N) return 0
  return alpha[j * N + i] / 255
}

/** 長方形 [x0, x1] × [y0, y1] の中で、塗った（不透明度 0.5 以上の）画素の数 */
const painted = (alpha, x0, x1, y0, y1) => {
  let c = 0
  for (let j = 0; j < N; j++) {
    const y = DOM[1] + ((j + 0.5) / N) * (DOM[3] - DOM[1])
    if (y < y0 || y > y1) continue
    for (let i = 0; i < N; i++) {
      const x = DOM[0] + ((i + 0.5) / N) * (DOM[2] - DOM[0])
      if (x >= x0 && x <= x1 && alpha[j * N + i] >= 128) c++
    }
  }
  return c
}

/** 不透明度で画素を数える: 少しでも塗った画素と、塗りの途中（境目の画素。0 < 不透明度 < 120。中は uFill = 0.5 の 128） */
const coverage = (alpha) => {
  let any = 0
  let partial = 0
  for (const v of alpha) {
    if (v > 0) any++
    if (v > 0 && v < 120) partial++
  }
  return { any, partial }
}

/** 「または」の領域（#368）: 中の点を塗り、外の点は塗らず、塗った画素が領域の面積（画素）の 1.1 倍以下 */
const regionChecks = (a, inside, outside, area) => {
  const c = coverage(a)
  return [
    [`中 ${inside.map((p) => `(${p})`).join('・')} を塗る`, inside.every(([x, y]) => at(a, x, y) > 0.3)],
    [`外 ${outside.map((p) => `(${p})`).join('・')} は塗らない`, outside.every(([x, y]) => at(a, x, y) === 0)],
    [`塗った画素 ${c.any} が面積 ${Math.round(area)} 画素の 1.1 倍以下（平面全体を塗らない）`, c.any < 1.1 * area],
  ]
}
/** 1 単位の画素数 */
const UNIT = N / (DOM[2] - DOM[0])
const DISK = Math.PI * UNIT * UNIT

/** 曲線が通る所の近く（±2 画素）で、いちばん濃い画素 */
const near = (alpha, x, y) => {
  let m = 0
  const h = (DOM[2] - DOM[0]) / N
  for (let dx = -2; dx <= 2; dx++) for (let dy = -2; dy <= 2; dy++) m = Math.max(m, at(alpha, x + dx * h, y + dy * h))
  return m
}

/** 半径 r の円の上の 72 点 */
const turns = (r) => Array.from({ length: 72 }, (_, k) => [r * Math.cos((k + 0.3) / 11.46), r * Math.sin((k + 0.3) / 11.46)])

/** 式ごとの確かめ。[説明, 合格か] の列 */
const checks = {
  '1/x = y': (a) => [
    ['極 x = 0 の列（|x| < 0.05）に線が無い', painted(a, -0.05, 0.05, -4.5, 4.5) === 0],
    ['双曲線 (2, 0.5)・(−0.5, −2) が出る', near(a, 2, 0.5) > 0.5 && near(a, -0.5, -2) > 0.5],
  ],
  'floor(x) = y': (a) => {
    let wall = 0
    for (let k = -4; k <= 4; k++) wall += painted(a, k - 0.03, k + 0.03, k - 0.85, k - 0.15)
    return [
      ['段差の縦の線（x = k、k − 0.85 < y < k − 0.15）が無い', wall === 0],
      ['段 (k + 0.5, k) が出る', [-3, -1, 0, 2, 4].every((k) => near(a, k + 0.5, k) > 0.5)],
    ]
  },
  '(x^2+y^2-1)^2 = 0': (a) => {
    const on = [0, 1, 2, 3, 4, 5].every((k) => near(a, Math.cos(k), Math.sin(k)) > 0.5)
    // 太さ: 線の太さ 3 画素 + 1 画素くらいまで（半径 1 ± 0.1 の外は塗らない）
    let thick = 0
    for (let k = 0; k < 6; k++) thick += at(a, 0.88 * Math.cos(k), 0.88 * Math.sin(k)) + at(a, 1.12 * Math.cos(k), 1.12 * Math.sin(k))
    return [
      ['円が出る', on],
      ['太すぎない（半径 0.88・1.12 は塗らない）', thick === 0],
    ]
  },
  'sin(1/x) = y': (a) => [['原点から離れた所 (3, sin(1/3))・(−2, sin(−1/2)) が出る', near(a, 3, Math.sin(1 / 3)) > 0.5 && near(a, -2, Math.sin(-0.5)) > 0.5]],
  // 定数倍しても零点の集合（単位円）は同じ（#169。10⁻²⁰ 倍で画面全体を塗っていた）
  '10^(-20)*(x^2+y^2-1) = 0': (a) => [
    ['円が出る', [0, 1, 2, 3, 4, 5].every((k) => near(a, Math.cos(k), Math.sin(k)) > 0.5)],
    ['中心と画面の端は塗らない', at(a, 0, 0) === 0 && at(a, 4.5, 4.5) === 0 && painted(a, -5, 5, -5, 5) < 3000],
  ],
  '10^20*(x^2+y^2-1) = 0': (a) => [
    ['円が出る', [0, 1, 2, 3, 4, 5].every((k) => near(a, Math.cos(k), Math.sin(k)) > 0.5)],
    ['中心と画面の端は塗らない', at(a, 0, 0) === 0 && at(a, 4.5, 4.5) === 0 && painted(a, -5, 5, -5, 5) < 3000],
  ],
  // 2D の切り口の位置 c = 1（uPos。文書 10 の SL1）: 球の z = 1 の切り口は半径 √3 の円。位置 0 の円（半径 2）は出ない
  'x^2+y^2+z^2 = 4（z = 1）': (a) => [
    ['半径 √3 の円が出る', [0, 1, 2, 3, 4, 5].every((k) => near(a, Math.sqrt(3) * Math.cos(k), Math.sqrt(3) * Math.sin(k)) > 0.5)],
    ['半径 2 の円（位置 0）・中は塗らない', [0, 1, 2, 3].every((k) => at(a, 2.1 * Math.cos(k), 2.1 * Math.sin(k)) === 0) && at(a, 0, 0) === 0],
  ],
  // 座標系の座標面（文書 10 の SL12）: 写像と式の GLSL。画面の座標は座標系の座標
  '球 r = 2（横 φ・奥 θ）の z = 1': (a) => [
    ['θ = π/3 の横の線が出る', [-4, -1, 0.5, 2, 4].every((x) => near(a, x, Math.PI / 3) > 0.5)],
    ['θ = 2・θ = 0.5 は塗らない', at(a, 1, 2) === 0 && at(a, 1, 0.5) === 0],
  ],
  '円柱 r = 1（横 θ・奥 z）の z = x': (a) => [
    ['z = cos θ の曲線が出る', [-3, -1, 0, 2, 4].every((x) => near(a, x, Math.cos(x)) > 0.5)],
    ['曲線から離れた所は塗らない', at(a, 0, 0) === 0 && at(a, 3, 2) === 0],
  ],
  'トーラス a = 0.5（横 u・奥 v）の z = 0.25': (a) => [
    ['v = π/6・5π/6 の横の線が出る', [-3, 0, 2].every((x) => near(a, x, Math.PI / 6) > 0.5 && near(a, x, (5 * Math.PI) / 6) > 0.5)],
    ['v = π/2 は塗らない', at(a, 1, Math.PI / 2) === 0],
  ],
  'x^2+y^2 = 4': (a) => [
    ['円が出る', [0, 1, 2, 3, 4, 5].every((k) => near(a, 2 * Math.cos(k), 2 * Math.sin(k)) > 0.5)],
    ['中と外は塗らない', at(a, 0, 0) === 0 && at(a, 3, 3) === 0],
  ],
  'x^2+y^2 <= 4': (a) => [
    ['中を塗る', at(a, 0, 0) > 0.3 && at(a, 1, 1) > 0.3],
    ['外は塗らない', at(a, 3, 3) === 0 && at(a, -2.5, 0) === 0],
    ['≤ の境目は実線', near(a, 2, 0) > 0.9],
  ],
  'x^2+y^2 <= 1': (a) => [
    ['中を塗る', at(a, 0, 0) > 0.3],
    ['外は塗らない（uOutside = 0）', at(a, 2, 2) === 0 && at(a, -4, 0) === 0],
  ],
  'x^2+y^2 <= 9, y > x': (a) => [
    ['両方を満たす所 (−1, 1) を塗る', at(a, -1, 1) > 0.3],
    ['片方だけの所 (1, −1)・(−4, 4) は塗らない', at(a, 1, -1) === 0 && at(a, -4, 4) === 0],
    ['≤ の境目（y > x の側）は実線', near(a, -3, 0) > 0.9],
    ['< の境目 y = x は GPU では引かない（中の塗りと同じ濃さ）', at(a, -1, -1) < 0.6],
  ],
  // 空集合は、境目の線も塗りも出さない（#139。x = 0 の 1 列の 800 画素を塗っていた）
  'x > 0, x <= 0': (a) => [['何も塗らない', painted(a, -5, 5, -5, 5) === 0]],
  'x^2+y^2 < 0': (a) => [['何も塗らない', painted(a, -5, 5, -5, 5) === 0]],
  'y > x^2, y < x^2': (a) => [['何も塗らない', painted(a, -5, 5, -5, 5) === 0]],
  'x > 0.3, x <= 0.3': (a) => [['何も塗らない', painted(a, -5, 5, -5, 5) === 0]],
  // 対照: ≤ どうしは直線 x = 0
  'x >= 0, x <= 0': (a) => [
    ['直線 x = 0 が出る', [-3, -1, 0, 2, 4].every((y) => near(a, 0, y) > 0.5)],
    ['離れた所は塗らない', at(a, 1, 0) === 0 && at(a, -1, 0) === 0],
  ],
  'x^2+y^2 = 9, y >= 0': (a) => [
    ['y ≥ 0 の側の円が出る', near(a, 0, 3) > 0.5 && near(a, 3 * Math.cos(1), 3 * Math.sin(1)) > 0.5],
    ['y < 0 の側は出ない', near(a, 0, -3) === 0],
  ],
  // 境目の画素は塗る割合（2 × 2 の点）でなめらかに（#368: Windows の Chrome（Direct3D 11）で画素の判定がいつも「全部中」になり、
  // 境目の画素を全部塗っていて 0 画素だった。円周 2π × 80 ≈ 500 画素のうち、直した後は 300 ほど）
  'x^2+y^2 < 4': (a) => [
    ['中を塗る・外は塗らない', at(a, 0, 0) > 0.3 && at(a, 1.5, 0) > 0.3 && at(a, 3, 3) === 0 && at(a, -2.5, 0) === 0],
    [`境目の画素を途中の濃さで塗る（${coverage(a).partial} 画素）`, coverage(a).partial > 100],
  ],
  // 値が決まる所の端（半径 1）の 0.002 画素内側の円。切れ切れの線になっていた
  'sqrt(1-x^2-y^2) = 0.01': (a) => [
    [`円が 1 周つながって出る`, turns(1).every(([x, y]) => near(a, x, y) > 0.5)],
    ['中と外は塗らない', turns(0.85).every(([x, y]) => at(a, x, y) === 0) && turns(1.12).every(([x, y]) => at(a, x, y) === 0)],
  ],
  'sqrt(1-x^2-y^2) >= 0.01': (a) => [
    ['中を塗り、境目の線が 1 周つながって出る', at(a, 0, 0) > 0.3 && turns(1).every(([x, y]) => near(a, x, y) > 0.9)],
    ['外は塗らない', turns(1.12).every(([x, y]) => at(a, x, y) === 0)],
  ],
  'ln(x)+ln(y) = -3': (a) => [
    ['軸のすぐそばの枝 (x, e⁻³/x) も出る', [0.05, 0.22, 1, 2, 3, 4, 4.8].every((x) => near(a, x, Math.exp(-3) / x) > 0.5 && near(a, Math.exp(-3) / x, x) > 0.5)],
    ['x < 0・離れた所は塗らない', painted(a, -5, -0.1, -5, 5) === 0 && painted(a, 1, 5, 1, 5) === 0],
  ],
  'sqrt(y-x^2) = 0.05': (a) => [
    ['放物線 y = x² + 0.0025 がつながって出る', Array.from({ length: 81 }, (_, k) => -2 + k / 20).every((x) => near(a, x, x * x + 0.0025) > 0.5)],
    ['中と外は塗らない', at(a, 0, 1) === 0 && at(a, 0, -0.2) === 0 && at(a, 2, 1) === 0],
  ],
  // 画素の 0.4 倍の段: 縦の向きには連続なので、段の線が画素ごとにある
  'floor(100*x)/100+y = 0': (a) => [
    ['段の並び y ≈ −x が出る', Array.from({ length: 80 }, (_, k) => -3.95 + k / 10).every((x) => near(a, x, -Math.floor(100 * x) / 100) > 0.5)],
    ['離れた所は塗らない', at(a, 1, 1) === 0 && at(a, -2, 1) === 0],
  ],
  'sqrt(1-x^2-y^2) = -0.01': (a) => [['何も塗らない', painted(a, -5, 5, -5, 5) === 0]],
  'floor(x) = 0.5': (a) => [['何も塗らない（跳びだけ）', painted(a, -5, 5, -5, 5) === 0]],
  'floor(50*x)+floor(50*y) = 0.5': (a) => [['何も塗らない（跳びだけ）', painted(a, -5, 5, -5, 5) === 0]],
  '1/x = 0': (a) => [['何も塗らない（極だけ）', painted(a, -5, 5, -5, 5) === 0]],
  'abs(x)-sqrt(y) = x+y': (a) => [
    ['端の半直線 y = 0, x ≥ 0 が出る', Array.from({ length: 48 }, (_, k) => 0.1 + k / 10).every((x) => near(a, x, 0) > 0.5)],
    // x < 0 では −2x = √y + y
    ['x < 0 の枝が出る', [0.2, 1, 2, 3].every((y) => near(a, -(Math.sqrt(y) + y) / 2, y) > 0.5)],
    ['y = 0, x < 0 と、離れた所は塗らない', painted(a, -5, -0.2, -5, -0.01) === 0 && at(a, 2, 1) === 0 && at(a, -3, 0.5) === 0],
  ],
  'sqrt(x)+sqrt(y)+0.01 = 0': (a) => [['何も塗らない', painted(a, -5, 5, -5, 5) === 0]],
  'x*ln(x) = 0': (a) => [
    ['x = 1 の線だけ出る（x = 0 は解でない）', [-4, 0, 3].every((y) => near(a, 1, y) > 0.5) && painted(a, -0.1, 0.1, -5, 5) === 0],
  ],
  // 計算エンジンの道で作った「または」の領域（#368: 区間がどこでも全部の実数になり、Windows の Chrome で平面全体を塗っていた）
  'x^2+y^2<1∨(x-3)^2+y^2<1': (a) => [
    ...regionChecks(a, [[0, 0], [3, 0], [0.5, -0.5]], [[1.5, 0], [-3, 3], [4.5, -4.5], [0, 1.5]], 2 * DISK),
    [`境目の画素を途中の濃さで塗る（${coverage(a).partial} 画素）`, coverage(a).partial > 100],
  ],
  '(1<x<2)∨(3<x<4)': (a) => regionChecks(a, [[1.5, 0], [3.5, 4], [1.2, -4]], [[2.5, 0], [0, 0], [4.5, -3], [-3.5, 2]], 2 * UNIT * N),
  // サンプル「論理式で書いた領域」: 右半分
  '(x>0∧y>0)∨(x>0∧y<=0)': (a) => regionChecks(a, [[2, 2], [2, -2], [4, 0.5]], [[-2, 0], [-0.5, 3], [-4, -4]], (N * N) / 2),
  'x^2+y^2<1∨(x-3)^2+y^2<1∨(x+3)^2+y^2<1': (a) =>
    regionChecks(a, [[-3, 0], [0, 0], [3, 0]], [[1.5, 0], [-1.5, 0], [0, 3], [4.5, 4.5]], 3 * DISK),
  '⦃(x,y)∣x^2+y^2<1⦄∪⦃(x,y)∣(x-3)^2+y^2<1⦄': (a) => regionChecks(a, [[0, 0], [3, 0]], [[1.5, 0], [-3, 3], [0, -2]], 2 * DISK),
  // 値の無い条件（x < 0 の y ≤ √x）は外: x < 0 でも y ≥ 2 は塗る（文書 22 の D11）。
  // 面積は y ≥ 2 の 10 × 3 と、その下の y ≤ √x の ∫₀⁴ (√x + 5) dx + 1 × 7
  'y<=sqrt(x)∨y>=2': (a) =>
    regionChecks(a, [[-3, 3], [3, 1], [1, -4]], [[-3, 0], [-3, 1.9], [3, 1.9]], (30 + 16 / 3 + 20 + 7) * UNIT * UNIT),
}

/** 座標 (x, y) の画素の RGBA（0〜255） */
const rgbaAt = (px, x, y) => {
  const i = Math.round(((x - DOM[0]) / (DOM[2] - DOM[0])) * N - 0.5)
  const j = Math.round(((y - DOM[1]) / (DOM[3] - DOM[1])) * N - 0.5)
  return px.slice((j * N + i) * 4, (j * N + i) * 4 + 4)
}

/**
 * 外部の塗り（uOutside。文書 11 の PT0）: 単位円板を青で、外を灰色 (0.5, 0.5, 0.5)・濃さ 0.2 で描く。
 * uOutside を渡さない絵・濃さ 0 の絵と、中の画素が同じか。[説明, 合格か] の列
 */
async function outsideChecks(page, c) {
  const base = { glsl: rimDefine(c.glsl) + c.glsl, frag: GPU2D_FRAGMENT, n: N, dom: DOM, width: 3, affine: c.affine, pos: c.pos, color: [0, 0, 1], rgba: true }
  const plain = await page.evaluate(render, base)
  const zero = await page.evaluate(render, { ...base, outside: [0.5, 0.5, 0.5, 0] })
  const gray = await page.evaluate(render, { ...base, outside: [0.5, 0.5, 0.5, 0.2] })
  if (plain.error || zero.error || gray.error) return [['コンパイル', false]]
  const same = plain.rgba.length === zero.rgba.length && plain.rgba.every((v, i) => v === zero.rgba[i])
  const out = [[2.5, 2.5], [-4, 0], [0, -4.5]].every(([x, y]) => {
    const [r, g, b, al] = rgbaAt(gray.rgba, x, y)
    return Math.abs(al - 51) <= 2 && Math.abs(r - 128) <= 3 && Math.abs(g - 128) <= 3 && Math.abs(b - 128) <= 3
  })
  // 中（境目の線の外側）は濃さ 0 の絵と同じ画素
  let inside = true
  for (const [x, y] of [[0, 0], [0.5, 0.3], [-0.4, -0.6]]) {
    const a = rgbaAt(gray.rgba, x, y)
    const b = rgbaAt(zero.rgba, x, y)
    inside &&= a.every((v, i) => v === b[i]) && a[2] > a[0]
  }
  return [
    ['uOutside = 0 の絵が、渡さない絵と全部の画素で同じ', same],
    ['外部 (2.5, 2.5)・(−4, 0)・(0, −4.5) が灰色・濃さ 0.2', out],
    ['中 (0, 0) などは式の色のまま（濃さ 0 の絵と同じ画素）', inside],
    ['境目の線 (1, 0) は式の色', (() => {
      const [r, , b, al] = rgbaAt(gray.rgba, 1, 0)
      return al > 200 && b > 200 && r < 60
    })()],
  ]
}

const browser = await launchBrowser()
const page = await browser.newPage()
let failed = 0
console.log('| 式 | 確かめたこと | 結果 | 時間 ms（SwiftShader、参考） |')
console.log('|---|---|---|---|')
for (const c of cases) {
  const r = await page.evaluate(render, { glsl: rimDefine(c.glsl) + c.glsl, frag: GPU2D_FRAGMENT, n: N, dom: DOM, width: 3, affine: c.affine, pos: c.pos })
  if (r.error) {
    console.log(`| \`${c.src}\` | コンパイル | ✗ ${r.error.split('\n')[0]} | |`)
    failed++
    continue
  }
  const extra = c.src.replace('（1 次式）', '') === 'x^2+y^2 <= 1' ? await outsideChecks(page, c) : []
  for (const [what, ok] of [...(checks[c.src.replace('（1 次式）', '')] ?? (() => []))(r.alpha), ...extra]) {
    if (!ok) failed++
    console.log(`| \`${c.src}\` | ${what} | ${ok ? '○' : '✗'} | ${r.ms.toFixed(0)} |`)
  }
}
await browser.close()
console.log(failed ? `\n${failed} 項目が失敗` : '\n全部の項目で合格')
process.exit(failed ? 1 : 0)
