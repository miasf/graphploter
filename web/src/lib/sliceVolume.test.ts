// sliceVolume.ts・sliceVolumeMaterial.ts のテスト（文書 10 の SL5。道 3 と、表示していない座標の速い道）。
// - 鍵（volumeKey）: 式・定義・パラメータ・設定の箱・表示する軸・隠れた座標の値・回転・見せ方のどれを変えても違う鍵。
//   位置・画面の範囲（計算する範囲）・細かさ・操作中の印・依頼の番号・2D の矢印の格子・平面の巡回では同じ鍵（頼み直さない）
// - 段（nextVolumeStage）: 32³ → 64³ → 96³。鍵が毎コマ変わる間は 32³ だけ。96³ の見積もりが 2 秒を超える式は 64³ で止める
// - 軸の対応（volumeAxes・volumeRect）: 平面 xy・yz・zx の画面の（横, 奥, 縦）が、巡回させない格子のどの軸か（flatSlice.ts の cycle と同じ）
// - 補間: GLSL の vTri（glslEval で計算）と JS の trilinear が同じ。1 次式は勾配まで正確に読める。定義されない点は除いて重みを正規化する
// - 速い道（hiddenOffsets）: 列から定数項の足し分
import * as THREE from 'three'
import { cycle, cycleDomain, type FlatPlane } from './flatSlice.ts'
import { glslProgram } from './glslEval.ts'
import {
  hiddenHas,
  hiddenOffsets,
  nextVolumeStage,
  packVolume,
  sampleVolume,
  trilinear,
  volumeAxes,
  volumeBoxOk,
  volumeBytes,
  volumeKey,
  volumeRect,
  volumeRequest,
  volumeSlabs,
  VOLUME_MISSING,
  type SliceVolumeData,
} from './sliceVolume.ts'
import { SLICE_VOLUME_SAMPLE, SLICE_VOLUME_TRI_GLSL, sliceVolumeChunks, sliceVolumeTexture } from './sliceVolumeMaterial.ts'
import type { Domain, PlotRequest } from './types'

function ok(cond: boolean, msg: string) {
  if (!cond) throw new Error(msg)
}

const near = (a: number, b: number, tol = 1e-9) => Math.abs(a - b) <= tol * Math.max(1, Math.abs(a), Math.abs(b))

// ---- 鍵 ----
const cube: Domain = { xmin: -3, xmax: 3, ymin: -2, ymax: 2, zmin: -1, zmax: 4 }
const base: PlotRequest = {
  requestId: 12,
  itemId: 5,
  source: '@int(t,0,1)(cos(t*(x^2+y^2+z^2)))',
  domain: { xmin: -1.25, xmax: 0.75, ymin: -5, ymax: 5, zmin: -3, zmax: 3 },
  resolution: 150,
  implicitResolution: 120,
  ranges: {},
  params: { a: { re: 1, im: 0, complex: false } },
  space: { dims: 3, axes: [1, 2, 0], slice: [0, 0, 0], ranges: [null, null, null], samples: 24, rotation: [0, 0, 0], center: [0, 0, 0], perspective: 2.5 },
  stacks: {},
  cut: null,
  complexMode: 'off',
  hidden: null,
  complexCoords: false,
  coord: null,
  definitions: '',
  flat: true,
  flatSlice: true,
  flatPos: 1.5,
  walls: false,
  layers: 1,
  flags: 4,
  arrows: { count: 0, unit: false, stream: 0, view: 3.2 },
  home: { ...cube },
}
const vreq = (b: PlotRequest, box = cube, axes: [number, number, number] = [0, 1, 2], persp = 0) => volumeRequest(b, box, axes, persp)
const req = vreq(base)
ok(req.flat && !req.flatSlice && req.flatPos === undefined, '2D・切り口の印なし・位置なし')
ok(req.domain.xmin === -3 && req.domain.zmax === 4 && req.home?.ymin === -2, '設定の箱（計算する範囲・止める箱とも）')
ok(req.space.axes.join() === '0,1,2', '巡回させない軸')
ok(req.flags === 0 && req.cut === null && req.arrows?.view === undefined, '操作中の印・切り口・2D の矢印の格子は入れない')
ok(req.volume === undefined, '格子の細かさは依頼に付けない（plotClient が層ごとに付ける）')
ok(base.flatPos === 1.5 && base.space.axes.join() === '1,2,0' && base.resolution === 150, '元の依頼は変えない')
const k0 = volumeKey(req)
// 変わらないもの: 位置・画面の範囲・細かさ・操作中の印・依頼の番号・矢印の格子・平面の巡回（軸）・止める箱・遠近法の元の値・層の頼み
const same: [string, PlotRequest][] = [
  ['位置', { ...base, flatPos: -2 }],
  ['画面の範囲', { ...base, domain: { ...base.domain, xmin: -9, xmax: 9 } }],
  ['細かさ', { ...base, resolution: 60, implicitResolution: 40 }],
  ['操作中の印', { ...base, flags: 1 | 2 | 8 }],
  ['依頼の番号', { ...base, requestId: 99 }],
  ['矢印の格子', { ...base, arrows: { count: 0, unit: false, stream: 0, view: 9 } }],
  ['平面の巡回', { ...base, space: { ...base.space, axes: [2, 0, 1] } }],
  ['止める箱', { ...base, home: { ...cube, xmin: -100 } }],
  ['遠近法（計算する範囲で決めたもの）', { ...base, space: { ...base.space, perspective: 7 } }],
  ['切り口・投影', { ...base, flatSlice: false }],
  ['層の頼み', { ...base, volume: { n: 64, z0: 0, z1: 8 } }],
]
for (const [what, b] of same) ok(volumeKey(vreq(b)) === k0, `${what}では鍵が変わらない`)
ok(volumeKey({ ...req, volume: { n: 96, z0: 3, z1: 9 } }) === k0, '格子の細かさ・層は鍵に入らない')
// 変わるもの: SL5 の 2 の全部
const differ: [string, string][] = [
  ['式', volumeKey(vreq({ ...base, source: 'x y z' }))],
  ['パラメータ', volumeKey(vreq({ ...base, params: { a: { re: 2, im: 0, complex: false } } }))],
  ['定義', volumeKey(vreq({ ...base, definitions: 'f(x)=x' }))],
  ['設定の箱', volumeKey(vreq(base, { ...cube, zmax: 5 }))],
  ['表示する軸', volumeKey(vreq(base, cube, [0, 2, 1]))],
  ['隠れた座標の値', volumeKey(vreq({ ...base, space: { ...base.space, dims: 4, slice: [0, 0, 0, 0.5] } }))],
  ['回転', volumeKey(vreq({ ...base, space: { ...base.space, rotation: [0.1, 0, 0] } }))],
  ['中心', volumeKey(vreq({ ...base, space: { ...base.space, center: [0, 0, 1] } }))],
  ['見せ方', volumeKey(vreq({ ...base, hidden: { mode: 5, count: 4 } }))],
  ['座標の範囲', volumeKey(vreq({ ...base, space: { ...base.space, ranges: [null, null, ['0', '1']] } }))],
  ['4 次元の遠近法（設定の箱で決めたもの）', volumeKey(vreq(base, cube, [0, 1, 2], 3))],
  ['複素数の色分け', volumeKey(vreq({ ...base, complexMode: 'arg' as PlotRequest['complexMode'] }))],
]
for (const [what, k] of differ) ok(k !== k0, `${what}を変えたら鍵が変わる`)
ok(new Set(differ.map(([, k]) => k)).size === differ.length, '違う変え方の鍵はどれも違う')

// ---- 段 ----
ok(nextVolumeStage(0, false) === 32 && nextVolumeStage(0, true) === 32, '最初は 32³')
ok(nextVolumeStage(32, false) === 64 && nextVolumeStage(32, true) === null, '止まっていれば 64³、鍵が毎コマ変わる間は 32³ だけ')
ok(nextVolumeStage(64, false, 100) === 96, '64³ が 100 ms なら 96³（見積もり 338 ms）')
ok(nextVolumeStage(64, false, 600) === null, '64³ が 600 ms なら 64³ で止める（96³ の見積もり 2025 ms > 2 秒）')
ok(nextVolumeStage(64, false, 590) === 96, '64³ が 590 ms なら 96³（見積もり 1991 ms）')
ok(nextVolumeStage(96, false) === null, '96³ で終わり')

// ---- 層の区切り ----
for (const [n, parts] of [
  [32, 3],
  [64, 9],
  [96, 12],
  [5, 8],
  [32, 1],
] as const) {
  const s = volumeSlabs(n, parts)
  ok(s.length === Math.min(n, parts), `${n} を ${parts} に分ける: ${s.length} 個`)
  ok(s[0][0] === 0 && s[s.length - 1][1] === n, `${n}: 0 から n まで`)
  for (let i = 1; i < s.length; i++) ok(s[i][0] === s[i - 1][1] && s[i][1] > s[i][0], `${n}: すき間・重なりなし`)
  const sizes = s.map(([a, b]) => b - a)
  ok(Math.max(...sizes) - Math.min(...sizes) <= 1, `${n}: 同じくらいの量`)
}

// ---- 大きさ（SL5 の完了の条件: 96³ の 1 チャンネルで 3.5 MB、2 チャンネルで 7 MB） ----
ok(volumeBytes(96, 1) === 96 ** 3 * 4 && Math.abs(volumeBytes(96, 1) / 1e6 - 3.54) < 0.01, '96³ の 1 チャンネルは 3.5 MB')
ok(Math.abs(volumeBytes(96, 2) / 1e6 - 7.08) < 0.01, '96³ の 2 チャンネルは 7 MB')
ok(volumeBoxOk(cube) && !volumeBoxOk({ ...cube, zmax: -1 }) && !volumeBoxOk({ ...cube, xmax: Infinity }), '箱の辺の長さが正のときだけ')

// ---- 軸の対応 ----
for (const plane of [0, 1, 2] as FlatPlane[]) {
  const a = volumeAxes(plane)
  // 画面の点 s = (横, 奥, 縦) → テクスチャの軸の座標 p = A s。巡回させると s に戻る（cycle(p, plane) = s）
  const s: [number, number, number] = [0.25, -1.5, 2]
  const p = [0, 1, 2].map((r) => a[3 * r] * s[0] + a[3 * r + 1] * s[1] + a[3 * r + 2] * s[2]) as [number, number, number]
  const back = cycle(p, plane)
  ok(back.every((v, k) => v === s[k]), `平面 ${plane}: (横, 奥, 縦) ${s} → 格子の軸 ${p}`)
  ok(a.filter((v) => v === 1).length === 3 && a.filter((v) => v === 0).length === 6, `平面 ${plane}: 並べ替え`)
  const r = volumeRect(cube, plane)
  const d = cycleDomain(cube, plane)
  ok(r.xmin === d.xmin && r.xmax === d.xmax && r.ymin === d.ymin && r.ymax === d.ymax, `平面 ${plane}: 貼る長方形は巡回させた箱の横・奥`)
}

// ---- 補間（GLSL と JS） ----
const tri = glslProgram(SLICE_VOLUME_TRI_GLSL)
let seed = 7
const rand = () => {
  seed = (seed * 1103515245 + 12345) % 2147483648
  return seed / 2147483648
}
for (let trial = 0; trial < 300; trial++) {
  const lo = [0, 1, 2, 3].map(() => rand() * 4 - 2)
  const hi = [0, 1, 2, 3].map(() => rand() * 4 - 2)
  // 3 回に 1 回は、いくつかの点を定義されない点にする
  if (trial % 3 === 0) for (const k of [0, 1, 2, 3]) if (rand() < 0.3) (rand() < 0.5 ? lo : hi)[k] = VOLUME_MISSING
  const f = [rand(), rand(), rand()]
  const js = trilinear(lo, hi, f)
  const gl = tri.call('vTri', lo, hi, f) as number[]
  if (!js) {
    ok(gl[0] >= 1e30, `試行 ${trial}: JS は定義されない、GLSL は ${gl[0]}`)
    continue
  }
  for (let k = 0; k < 4; k++) ok(near(js[k], gl[k], 1e-12), `試行 ${trial}: 成分 ${k} が JS ${js[k]}、GLSL ${gl[k]}`)
  // 勾配は値の差分と合う（どの点も定義されているとき）
  if ([...lo, ...hi].every((v) => v < 1e30)) {
    const h = 1e-6
    for (let a = 0; a < 3; a++) {
      const fp = [...f]
      fp[a] += h
      const fm = [...f]
      fm[a] -= h
      const d = (trilinear(lo, hi, fp)![0] - trilinear(lo, hi, fm)![0]) / (2 * h)
      ok(Math.abs(d - js[1 + a]) < 1e-5, `試行 ${trial}: 軸 ${a} の勾配 ${js[1 + a]}、差分 ${d}`)
    }
  }
}
// 定義される点が半分以上なら、定義される点だけの重みの平均。半分未満なら定義されない
{
  const M = VOLUME_MISSING
  const r = trilinear([1, M, 1, M], [1, M, 1, M], [0.25, 0.5, 0.5])
  ok(r !== null && near(r[0], 1), '定義される点が 1 のときは 1')
  ok(trilinear([1, M, 1, M], [1, M, 1, M], [0.75, 0.5, 0.5]) === null, '重みの半分より多くが定義されない点なら塗らない')
}

// ---- 格子を読む（1 次式は勾配まで正確） ----
{
  const n = 7
  const box: Domain = { xmin: -1, xmax: 2, ymin: 0, ymax: 4, zmin: -3, zmax: -1 }
  const lin = (x: number, y: number, z: number) => 0.5 + 2 * x - 3 * y + 0.75 * z
  const data = new Float32Array(n * n * n * 2)
  const at = (a: number, i: number) => [box.xmin, box.ymin, box.zmin][a] + (([box.xmax, box.ymax, box.zmax][a] - [box.xmin, box.ymin, box.zmin][a]) * i) / (n - 1)
  for (let z = 0; z < n; z++)
    for (let y = 0; y < n; y++)
      for (let x = 0; x < n; x++) {
        const k = ((z * n + y) * n + x) * 2
        data[k] = lin(at(0, x), at(1, y), at(2, z))
        data[k + 1] = x === 0 && y === 0 ? NaN : -1 // 隅の 1 点だけ定義されない
      }
  packVolume(data)
  ok(data[1] === Math.fround(VOLUME_MISSING), 'NaN は VOLUME_MISSING にする')
  const v: SliceVolumeData = { n, channels: 2, data, box }
  for (const p of [
    [0.3, 1.1, -2.2],
    [2, 4, -1],
    [-1, 0, -3],
    [1.999, 0.001, -1.5],
  ]) {
    const s = sampleVolume(v, p)
    ok(!!s && Math.abs(s.value - lin(p[0], p[1], p[2])) < 1e-5, `${p}: 値 ${s?.value}`)
    ok(!!s && near(s.grad[0], 2, 1e-5) && near(s.grad[1], -3, 1e-5) && near(s.grad[2], 0.75, 1e-5), `${p}: 勾配 ${s?.grad}`)
  }
  ok(sampleVolume(v, [2.01, 1, -2]) === null && sampleVolume(v, [0, 1, -0.9]) === null, '箱の外は読まない')
  ok(sampleVolume(v, [-1, 0, -3], 1) === null, '隅の定義されない点のすぐそばは塗らない')
  ok(sampleVolume(v, [0.5, 2, -2], 1)?.value === -1, '2 つ目のチャンネル')
  // テクスチャ: 1 チャンネルは R、2 チャンネルは RG の Float32（最も近い点。補間はシェーダー）
  const tex = sliceVolumeTexture(v)
  ok(tex.image.width === n && tex.image.height === n && tex.image.depth === n, 'テクスチャの大きさ')
  ok(tex.format === THREE.RGFormat && tex.type === THREE.FloatType && tex.magFilter === THREE.NearestFilter && tex.minFilter === THREE.NearestFilter, `テクスチャの形式 ${tex.format} ${tex.type}`)
  const tex1 = sliceVolumeTexture({ ...v, channels: 1, data: new Float32Array(n ** 3) })
  ok(tex1.format === THREE.RedFormat, 'テクスチャの形式（1 チャンネル）')
}

// ---- シェーダーの組み立て（式のメッシュの塗りと同じ差し込みに、格子から読む部分を足す） ----
{
  const c = sliceVolumeChunks()
  // メッシュの塗りの uniform（色の範囲・色の段・格子線）と、格子の uniform が揃っている
  for (const name of ['uValue', 'uValueRange', 'uColormap', 'uBandStep', 'uGridSpacing', 'uGridWidth', 'uFillOpacity', 'uQ0', 'uC', 'uDx', 'uDy', 'uVol', 'uN', 'uChannels', 'uBoxMin', 'uBoxMax', 'uAxes', 'uPos']) {
    ok(new RegExp(`uniform [\\w ]+ ${name};`).test(c.header), `uniform ${name}`)
  }
  // 頂点から来る値（varying）の代わりに、画素ごとに格子から読んだ値を入れる（頂点シェーダーは標準のまま）
  ok(!/varying vec3 vGridPos;/.test(c.header) && !/varying vec3 vComplex;/.test(c.header), 'vGridPos・vComplex は varying でない')
  ok(/\nvec3 vGridPos;/.test(c.header) && /\nvec3 vComplex;/.test(c.header), 'vGridPos・vComplex は画素ごとの変数')
  ok(c.header.indexOf('vec4 vTri(') < c.header.indexOf('void svSample()'), 'vTri は svSample の前')
  ok(!c.header.includes('void main()') && c.begin.includes('svSample()'), 'main の始めで格子から読む')
  ok(c.apply.includes('svCover') && c.apply.includes('gridLine('), '塗り（色・格子線）の後で領域の縁の割合を掛ける')
  ok(SLICE_VOLUME_SAMPLE.includes('texelFetch') && !SLICE_VOLUME_SAMPLE.includes('texture('), '格子は texelFetch で読む（Float32 の線形補間を使わない）')
}

// ---- 表示していない座標の速い道 ----
{
  // 4 次元・列は w（番号 3、作ったときの値 0.3、m_3k = (0.1, 0, 0, 0.9)）と u（番号 4 は無い次元なので dims = 4 の列は 1 つ）
  const hidden = [3, 0.3, 0.1, 0, 0, 0.9]
  const d = hiddenOffsets(hidden, [0, 0, 0, 1.3], 4)
  ok(near(d[0], 0.1) && d[1] === 0 && d[2] === 0 && near(d[3], 0.9), `足し分 ${d}`)
  ok(hiddenOffsets(hidden, [0, 0, 0, 0.3], 4).every((v) => v === 0), '作ったときの値なら 0')
  ok(hiddenOffsets([3, 0.3, 1, 0], [0, 0, 0, 1], 4).every((v) => v === 0), '長さが合わない列は使わない')
  ok(hiddenHas(hidden, 3, 4) && !hiddenHas(hidden, 2, 4) && !hiddenHas(undefined, 3, 4), '列に入っている座標か')
  // 2 つの座標（5 次元: w と v）
  const two = [3, 0, 0, 0, 0, 1, 0, 4, 1, 0.5, 0, 0, 0, 1]
  const e = hiddenOffsets(two, [0, 0, 0, 2, 3], 5)
  ok(near(e[0], 0.5 * 2) && near(e[3], 2) && near(e[4], 2), `2 つの座標の足し分 ${e}`)
}

console.log('sliceVolume.test.ts: ok')
