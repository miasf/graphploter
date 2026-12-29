// 式で決めた表示範囲（regionClip.ts・regionFrame.ts）: 頂点ごとの配列の混ぜ方、切り直してよいかの判断と、計算エンジンを通した断面の図
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { existsSync, readFileSync } from 'node:fs'
import { rotationMatrix } from './flatTilt.ts'
import { projectNd, type NdLens } from './ndFrame.ts'
import { placeInWorld, placement } from './ndPlace.ts'
import { pairs } from './params.ts'
import { clipMesh, clipPoi, mixed, reach, type Cutter } from './regionClip.ts'
import { regionBounds, regionLines } from './regionFrame.ts'
import type { MeshData } from './types.ts'

let bad = 0
const check = (name: string, ok: boolean, got?: unknown) => { if (!ok) { bad++; console.error('不合格:', name, got) } }
const near = (a: ArrayLike<number>, b: ArrayLike<number>, e = 1e-5) => a.length === b.length && Array.from(a).every((v, k) => Math.abs(v - b[k]) < e || (Number.isNaN(v) && Number.isNaN(b[k])))
const f32 = (...v: number[]) => new Float32Array(v)
const lens = (turn: Record<string, number>, distance: number): NdLens => ({
  world: rotationMatrix(pairs(5).map(([i, j]) => ((turn[`${i}.${j}`] ?? 0) * Math.PI) / 180), 5), axes: [0, 1, 2], depth: 3, distance,
})

// 1. 足した頂点を元に、また足す: 0 と 10 の真ん中 5、5 と 10 を 1 : 3 に分けた 6.25
const c = { a: new Uint32Array([0, 2]), b: new Uint32Array([1, 1]), t: new Float64Array([0.5, 0.25]), tris: new Uint32Array(0) }
check('足した頂点の値', near(mixed(f32(0, 10), 1, c, true), [0, 10, 5, 6.25]))
check('線の切れ目', near(mixed(f32(0, 10), 1, { ...c, a: new Uint32Array([0, 0]), b: new Uint32Array([0, 0]), t: new Float64Array([0, NaN]) }, false), [0, NaN]))

// 2. 画面の 3 座標から切り直してよいか
const base = { coords: [0, 1, 3], marks: 0, placed: false, axes: [0, 1, 2], stacked: [] as number[], perspective: false }
const says = (r: Partial<typeof base>) => { const v = reach({ ...base, ...r }); return `${v.again ? '切る' : 'そのまま'}${v.missed ? '・漏れ' : ''}` }
check('断面の図は、隠れた座標が断面の値', says({}) === '切る')
check('w を重ねた図は、w が決まらない', says({ stacked: [3] }) === 'そのまま・漏れ')
check('w を重ねても、範囲が w を使わなければ切れる', says({ stacked: [3], coords: [0, 1] }) === '切る')
check('点の座標で切った 4 次元の図', says({ marks: 1 }) === 'そのまま')
check('世界の見方で写した図', says({ marks: 1, placed: true }) === 'そのまま')
check('像集合を世界の見方で写した図', says({ marks: 2, placed: true }) === 'そのまま・漏れ')
check('3 次元の像集合', says({ marks: 2, coords: [0, 1] }) === '切る')
check('隠れた座標の透視が掛かった像集合', says({ marks: 2, coords: [0, 1], perspective: true }) === 'そのまま・漏れ')

// 3. 枠は、軸・グラフと同じ点に写る
const l = lens({ '0.3': 35, '1.2': 20 }, 12)
const lines = regionLines(l, [1, 0, 0, 2, 0, 1, 0, 2], 4)
check('枠の線分', near(lines, [...projectNd(l, [1, 0, 0, 2, 0])!, ...projectNd(l, [0, 1, 0, 2, 0])!]), lines)
const b = regionBounds({ 0: [-1, 2], 3: [-5, 5] }, 5)
check('見ていない座標は 0 だけ', near(b.lo, [-1, 0, 0, -5, 0]) && near(b.hi, [2, 0, 0, 5, 0]))

// 4. 計算エンジンを通す（WASM が無ければ飛ばす）
const wasm = new URL('../wasm-core/graph_core_bg.wasm', import.meta.url)
if (!existsSync(wasm)) console.log('regionClip: WASM が無いので、計算エンジンを通す分は飛ばした')
else {
  const api = await import('../wasm-core/graph_core.js')
  await api.default({ module_or_path: readFileSync(wasm) })
  const none = new Float64Array(0)
  const cutter = (axes: number[], slice: number[], transform?: number[]): Cutter => (p, i, dots, offset, local) => {
    const r = api.clip_region_cut(p, i, dots, new Float64Array(offset), local && transform ? new Float64Array(transform) : none, new Uint32Array(axes), new Float64Array(slice), 10)
    return r && { a: r.a(), b: r.b(), t: r.t(), tris: r.tris() }
  }
  const square = (more: Partial<MeshData> = {}): MeshData => ({
    positions: f32(-5, -5, 0, 5, -5, 0, 5, 5, 0, -5, 5, 0), normals: f32(0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1), indices: new Uint32Array([0, 1, 2, 0, 2, 3]), lodIndices: new Uint32Array([0, 1, 2]), lod: null,
    gridCoords: f32(-5, -5, 0, 5, -5, 0, 5, 5, 0, -5, 5, 0), complexValues: f32(), curve: false, solid: false, heat: false, params: [], paramSpan: [1, 1, 1] as never, transform: null, transformOnly: false, valueRange: null, ...more,
  })
  const area = (m: { positions: Float32Array; indices: Uint32Array }) => {
    let s = 0
    for (let t = 0; t < m.indices.length; t += 3) {
      const [p, q, r] = [0, 1, 2].map((k) => m.positions.subarray(3 * m.indices[t + k], 3 * m.indices[t + k] + 3))
      const [u, v] = [[0, 1, 2].map((k) => q[k] - p[k]), [0, 1, 2].map((k) => r[k] - p[k])]
      s += Math.hypot(u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]) / 2
    }
    return s
  }
  api.clip_region_set('(sqrt(x^2+y^2)-3)^2+z^2 <= 1', '', '', none)
  const ring = clipMesh(cutter([0, 1, 2], [0, 0, 0]), square({ outline: f32(-9, 0, 0, 9, 0, 0), holes: f32(0, 0, 0, 3, 0, 0) }))
  check('平面 z = 0 は円環（12π）', Math.abs(area(ring) - 12 * Math.PI) < 0.02, area(ring))
  check('頂点ごとの配列は点の数と合い、格子の値は位置と同じ', ring.normals.length === ring.positions.length && near(ring.gridCoords, ring.positions, 1e-4))
  check('粗い版は外す', ring.lodIndices.length === 0)
  check('縁の線は 2 本', near(ring.outline!, [-4, 0, 0, -2, 0, 0, NaN, NaN, NaN, 2, 0, 0, 4, 0, 0], 1e-4), ring.outline)
  check('外の白丸は消える', near(ring.holes!, [3, 0, 0]), ring.holes)
  const turned = clipMesh(cutter([0, 1, 2], [0, 0, 0], [1, 0, 0, 0, 0, 0, -1, 0, 0, 1, 0, 0]), square({ transform: new Float64Array([1, 0, 0, 0, 0, 0, -1, 0, 0, 1, 0, 0]) }))
  check('画面側で回す面（xz 平面になる）は、管の切り口の円板 2 つ（2π）', Math.abs(area(turned) - 2 * Math.PI) < 0.01, area(turned))
  // 注目する点は、範囲の中のものだけ（3 つ目より後の数は付いたまま）
  const poi = clipPoi(cutter([0, 1, 2], [0, 0, 0]), new Float64Array([0, 0, 0, 1, 0, -1, 3, 0, 0, 2, 1, 7]))
  check('注目する点', near(poi, [3, 0, 0, 2, 1, 7]), poi)
  // 座標系の行: 移した先（ここでは x を 10 倍に縮めたもの）で調べ、元の位置も同じ割合で切る
  const bent = clipMesh(cutter([0, 1, 2], [0, 0, 0]), square({ target: f32(-0.5, -5, 0, 0.5, -5, 0, 0.5, 5, 0, -0.5, 5, 0) }))
  check('座標系で移した先で切る', bent.target!.length === bent.positions.length && Array.from(new Set(bent.indices)).every((v) => Math.abs(Math.hypot(bent.target![3 * v], bent.target![3 * v + 1]) - 3) < 1.001 && Math.abs(bent.positions[3 * v] - 10 * bent.target![3 * v]) < 1e-4))
  // 2D: 画面に無い座標（どの番号とも合わない印）は断面の値。z = 0.6 では輪の幅が 2·0.8
  const flat = clipMesh(cutter([0, 1, 999], [0, 0, 0.6]), square())
  check('2D の切り口（π(3.8² − 2.2²)）', Math.abs(area(flat) - Math.PI * (3.8 ** 2 - 2.2 ** 2)) < 0.02, area(flat))
  // 画像は、貼る長方形を範囲の形に切る
  const pic = clipMesh(cutter([0, 1, 999], [0, 0, 0]), square({ raster: { kind: 1, w: 2, h: 2, rect: [-5, 5, -5, 5], channels: 1, data: f32(1, 2, 3, 4), labels: [] } as never })).raster!.shape!
  check('画像の三角形', Array.from(new Set(pic.indices)).every((v) => Math.abs(Math.hypot(10 * pic.uv[2 * v] - 5, 10 * pic.uv[2 * v + 1] - 5) - 3) < 1.001))

  // 断面 w = 1 の平面を 4 次元の球で切り、世界に置く: 全部の頂点が球の中の点の像
  api.clip_region_set('x^2+y^2+z^2+w^2 <= r^2', '', 'r', new Float64Array([2, 0]))
  const disc = clipMesh(cutter([0, 1, 2], [0, 0, 0, 1]), square())
  check('断面 w = 1 は半径 √3 の円板（3π）', Math.abs(area(disc) - 3 * Math.PI) < 0.01, area(disc))
  const placed = placeInWorld(placement(l, [0, 0, 0, 1, 0]), null, disc)
  const k = disc.indices[Math.floor(disc.indices.length / 2)]
  check('切った図を、同じ変換で世界に置ける', near(placed.positions.subarray(3 * k, 3 * k + 3), projectNd(l, [...disc.positions.subarray(3 * k, 3 * k + 3), 1, 0])!), k)
  const far = clipMesh(cutter([0, 1, 2], [0, 0, 0, 3]), square())
  check('断面 w = 3 は空', far.indices.length === 0)
  const box = api.clip_region_box(new Float64Array(4).fill(-9), new Float64Array(4).fill(9))
  check('詰めた箱', box.length === 9 && box[8] === 1 && box.subarray(0, 4).every((v) => v <= -2 && v > -2.05) && box.subarray(4, 8).every((v) => v >= 2 && v < 2.05), box)
  api.clip_region_set('', '', '', none)
  check('範囲が無ければ切らない', cutter([0, 1, 2], [0, 0, 0])(square().positions, square().indices, false, [0, 0, 0], false) === undefined)
}

if (bad > 0) throw new Error(`${bad} 件失敗`)
console.log('regionClip: 合格')
