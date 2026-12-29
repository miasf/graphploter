// 式で決めた表示範囲（core/src/clip_region.rs）で、画面の 3 座標のまま届く図（陰関数・陽関数の断面など）を切る。
// どこで切るかは計算エンジンが決め（点 a と b の内分）、ここでは頂点ごとの配列（法線・格子の値・色など）を同じ割合で混ぜるだけ。
// 計算担当（plot.worker.ts）が、図を画面へ送る前に呼ぶ。範囲は世界の回転の前の座標で決まるので、切った図はそのまま
// ndPlace.ts で世界に置ける（世界を回しても、切り直さない）

import type { MeshData } from './types.ts'

/** 切った結果: 足した点 k は、点 a[k]・b[k] を t[k] : 1 − t[k] に内分したもの（線は点の列の全部で、t が NaN なら切れ目） */
export interface Cut {
  a: Uint32Array
  b: Uint32Array
  t: Float64Array
  tris: Uint32Array
}
/** 点と三角形を切る口（計算エンジンの clip_region_cut）。全部が内側なら undefined。dots はばらばらの点、local は回す前の形の点（行の回転を掛けてから調べる） */
export type Cutter = (positions: Float32Array, indices: Uint32Array, dots: boolean, offset: readonly number[], local: boolean) => Cut | undefined

const NONE = new Uint32Array(0)

/** 値の配列（幅 wide）。keep なら元の後ろに足し、そうでなければ切った線・点だけにする */
export function mixed(data: Float32Array, wide: number, cut: Cut, keep: boolean): Float32Array {
  const base = keep ? data.length : 0
  const out = new Float32Array(base + cut.t.length * wide)
  if (keep) out.set(data)
  // 面で足した頂点は、先に足した頂点を元にすることがあるので、書いている配列から読む
  const from = keep ? out : data
  for (let k = 0; k < cut.t.length; k++) {
    const [a, b, t] = [cut.a[k] * wide, cut.b[k] * wide, cut.t[k]]
    for (let c = 0; c < wide; c++) out[base + k * wide + c] = t === 0 ? from[a + c] : from[a + c] + (from[b + c] - from[a + c]) * t
  }
  return out
}

type Arrays = Record<string, Float32Array | undefined>
/** 点 points と、同じ数の点ごとの配列 more を切る。1 つの点あたりの幅は長さから決める。at は、範囲を調べる位置（座標系で移した先。無ければ点そのもの） */
function clipPoints(cut: Cutter, points: Float32Array, more: Arrays, dots: boolean, offset: readonly number[], at?: Float32Array): { points: Float32Array; more: Arrays } | null {
  const c = cut(at && at.length === points.length ? at : points, NONE, dots, offset, false)
  if (!c) return null
  const n = points.length / 3
  return { points: mixed(points, 3, c, false), more: Object.fromEntries(Object.entries(more).map(([k, v]) => [k, v && v.length > 0 && v.length % n === 0 ? mixed(v, v.length / n, c, false) : v])) }
}

/** 図の添えの線・点と、一緒に切る配列 */
const LINES = [['outline', ['outlineValues', 'outlineTarget']], ['outlineDashed', ['outlineDashedTarget']], ['extra', ['extraTarget']], ['geodesic', []], ['limitSource', ['limitSourceTarget']], ['multiPaths', ['multiPathValues']]] as const
const DOTS = [['holes', ['holesTarget']], ['marks', ['marksTarget']], ['limitPoint', ['limitPointTarget']]] as const

/**
 * 図を切ったもの。座標系の行（行き先 target のある図）は、移した先の位置で範囲を調べる。GPU の光線・画素ごとに描く材料・粗い版は、切った形では使えないので外す（切らなくてよかったときも、光線は範囲を知らないので外す）。
 * 立体は、切り口の開いた面になる
 */
export function clipMesh(cut: Cutter, mesh: MeshData): MeshData {
  const offset = mesh.origin ?? [0, 0, 0]
  const now = mesh as unknown as Arrays
  const out: Arrays = {}
  const apply = (names: readonly (readonly [string, readonly string[]])[], dots: boolean) => {
    for (const [name, with_] of names) {
      const p = now[name]
      if (!p || p.length === 0) continue
      const r = clipPoints(cut, p, Object.fromEntries(with_.map((k) => [k, now[k]])), dots, offset, now[`${name}Target`])
      if (r) Object.assign(out, { [name]: r.points }, Object.fromEntries(Object.entries(r.more).filter(([, v]) => v)))
    }
  }
  apply(LINES, false)
  apply(DOTS, true)
  const common = { ...mesh, ...out, gpu3d: undefined, gpu2d: undefined, gridSide: undefined, ...(mesh.raster ? { raster: clipRaster(cut, mesh.raster) } : {}) }
  const n = mesh.positions.length / 3
  if (n === 0) return common
  const per = { normals: mesh.normals, gridCoords: mesh.gridCoords, complexValues: mesh.complexValues, target: mesh.target, ifsShade: mesh.ifsShade }
  if (mesh.curve || mesh.indices.length === 0) {
    const r = clipPoints(cut, mesh.positions, per, !mesh.curve, offset, mesh.target)
    return r ? ({ ...common, ...r.more, positions: r.points } as MeshData) : common
  }
  const c = cut(mesh.target?.length === mesh.positions.length ? mesh.target : mesh.positions, mesh.indices, false, offset, mesh.transform != null)
  if (!c) return common
  const more = Object.fromEntries(Object.entries(per).map(([k, v]) => [k, v && v.length > 0 && v.length % n === 0 ? mixed(v, v.length / n, c, true) : v]))
  return { ...common, ...more, positions: mixed(mesh.positions, 3, c, true), indices: c.tris, lodIndices: new Uint32Array(0), lod: null, solid: false }
}

/** 画像（流れの絵・吸引域など）を貼る長方形を、範囲の形に切った三角形にする（画素の段々にしない） */
function clipRaster(cut: Cutter, r: NonNullable<MeshData['raster']>): NonNullable<MeshData['raster']> {
  const [x0, x1, y0, y1] = r.rect
  const z = r.slice ?? 0
  // f32 で足りるように、画像の中心からの差で渡す
  const [cx, cy] = [(x0 + x1) / 2, (y0 + y1) / 2]
  const quad = new Float32Array([x0 - cx, y0 - cy, z, x1 - cx, y0 - cy, z, x1 - cx, y1 - cy, z, x0 - cx, y1 - cy, z])
  const c = cut(quad, new Uint32Array([0, 1, 2, 0, 2, 3]), false, [cx, cy, 0], false)
  return c ? { ...r, shape: { uv: mixed(new Float32Array([0, 0, 1, 0, 1, 1, 0, 1]), 2, c, true), indices: c.tris } } : r
}

/** 注目する点（1 点 6 個。はじめの 3 つが座標）の、範囲の中のものだけ */
export function clipPoi(cut: Cutter, poi: Float64Array<ArrayBuffer>): Float64Array<ArrayBuffer> {
  if (poi.length === 0) return poi
  const n = poi.length / 6
  const c = cut(Float32Array.from({ length: 3 * n }, (_, k) => poi[6 * Math.floor(k / 3) + (k % 3)] - poi[k % 3]), NONE, true, [poi[0], poi[1], poi[2]], false)
  return c ? Float64Array.from(Array.from(c.a).flatMap((k) => Array.from(poi.subarray(6 * k, 6 * k + 6)))) : poi
}

export interface Reach {
  /** 範囲の式が使う座標の番号 */
  coords: readonly number[]
  /** 計算エンジンが点の座標で切ったか（1）・切れない道を通ったか（2）の和 */
  marks: number
  /** 計算エンジンが世界の見方で写したか */
  placed: boolean
  axes: readonly number[]
  /** 範囲で重ねている座標の番号 */
  stacked: readonly number[]
  /** 隠れた座標の透視（今までの方式）が掛かっているか */
  perspective: boolean
}
/**
 * 画面の 3 座標から範囲を調べ直してよいか（again）と、範囲が効いていない所があるか（missed）。
 * 計算エンジンが切っていない図は、隠れた座標がその断面の値で決まるときだけ、ここで正しく切れる
 */
export function reach(r: Reach): { again: boolean; missed: boolean } {
  const hidden = r.coords.filter((k) => !r.axes.includes(k))
  const cutByEngine = (r.marks & 1) !== 0
  const again = !r.placed && (r.marks !== 0 ? hidden.length === 0 && !r.perspective : !hidden.some((k) => r.stacked.includes(k)))
  return { again, missed: !again && (!cutByEngine || (r.marks & 2) !== 0) }
}

/** 範囲の形が効いていない（か、一部だけ効いた）わけ。式の行に書く。効いていれば空 */
export function regionNote(mesh: MeshData, how: { missed: boolean; coord: boolean; log: boolean }): string {
  if (how.log) return '対数の軸では、表示範囲の形で切っていません'
  if (mesh.fractal || mesh.de) return '画素ごとに描くフラクタルは、表示範囲の形で切っていません'
  if (mesh.scene || mesh.linear) return 'この図の印・部品は、表示範囲の形で切っていません'
  if (how.coord && mesh.volume) return '座標系で曲げた霧は、表示範囲の形で切っていません'
  if (how.missed) return '隠れた座標をまとめた図・像の外側の境界なので、点ごとに範囲の中か決まりません。表示範囲の形で切っていません'
  return ''
}
