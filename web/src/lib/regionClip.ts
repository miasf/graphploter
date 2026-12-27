// 式で決めた表示範囲（core/src/clip_region.rs）で、画面の 3 座標のまま届く図（陰関数・陽関数の断面など）を切る。
// どこで切るかは計算エンジンが決め（点 a と b の内分）、ここでは頂点ごとの配列（法線・格子の値・色など）を同じ割合で混ぜるだけ。
// 計算担当（plot.worker.ts）が、図を画面へ送る前に呼ぶ。範囲は世界の回転の前の座標で決まるので、切った図はそのまま
// ndPlace.ts で世界に置ける（世界を回しても、切り直さない）

import type { CapData, MeshData } from './types.ts'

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
/** 点 points と、同じ数の点ごとの配列 more を切る。1 つの点あたりの幅は長さから決める */
function clipPoints(cut: Cutter, points: Float32Array, more: Arrays, dots: boolean, offset: readonly number[]): { points: Float32Array; more: Arrays } | null {
  const c = cut(points, NONE, dots, offset, false)
  if (!c) return null
  const n = points.length / 3
  return { points: mixed(points, 3, c, false), more: Object.fromEntries(Object.entries(more).map(([k, v]) => [k, v && v.length > 0 && v.length % n === 0 ? mixed(v, v.length / n, c, false) : v])) }
}

/** 図の添えの線・点と、一緒に切る配列 */
const LINES = [['outline', ['outlineValues', 'outlineTarget']], ['outlineDashed', ['outlineDashedTarget']], ['extra', ['extraTarget']], ['geodesic', []]] as const
const DOTS = [['holes', ['holesTarget']], ['marks', ['marksTarget']], ['limitPoint', ['limitPointTarget']]] as const

/**
 * 図を切ったもの。GPU の光線で描く材料・粗い版は、切った形では使えないので外す（切らなくてよかったときも、光線は範囲を知らないので外す）。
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
      const r = clipPoints(cut, p, Object.fromEntries(with_.map((k) => [k, now[k]])), dots, offset)
      if (r) Object.assign(out, { [name]: r.points }, Object.fromEntries(Object.entries(r.more).filter(([, v]) => v)))
    }
  }
  apply(LINES, false)
  apply(DOTS, true)
  const common = { ...mesh, ...out, gpu3d: undefined, gridSide: undefined }
  const n = mesh.positions.length / 3
  if (n === 0) return common
  const per = { normals: mesh.normals, gridCoords: mesh.gridCoords, complexValues: mesh.complexValues, target: mesh.target, ifsShade: mesh.ifsShade }
  if (mesh.curve || mesh.indices.length === 0) {
    const r = clipPoints(cut, mesh.positions, per, !mesh.curve, offset)
    return r ? ({ ...common, ...r.more, positions: r.points } as MeshData) : common
  }
  const c = cut(mesh.positions, mesh.indices, false, offset, mesh.transform != null)
  if (!c) return common
  const more = Object.fromEntries(Object.entries(per).map(([k, v]) => [k, v && v.length > 0 && v.length % n === 0 ? mixed(v, v.length / n, c, true) : v]))
  return { ...common, ...more, positions: mixed(mesh.positions, 3, c, true), indices: c.tris, lodIndices: new Uint32Array(0), lod: null, solid: false }
}

/** 切り口のふた */
export function clipCap(cut: Cutter, cap: CapData): CapData {
  const c = cap.indices.length > 0 ? cut(cap.positions, cap.indices, false, cap.origin ?? [0, 0, 0], false) : undefined
  if (!c) return cap
  const n = cap.positions.length / 3
  const extend = <T extends Float32Array | undefined>(v: T) => (v && v.length > 0 ? mixed(v, v.length / n, c, true) : v)
  return { ...cap, positions: mixed(cap.positions, 3, c, true), normals: extend(cap.normals)!, ...(cap.complexValues ? { complexValues: extend(cap.complexValues) } : {}), ...(cap.target ? { target: extend(cap.target) } : {}), indices: c.tris }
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
