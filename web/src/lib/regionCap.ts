// 中の詰まった立体を、表示範囲の形・箱・切り口で切ったときのふた（計算は core/src/clip_cap.rs）の受け渡しと、4 次元以上の空間への置き方

import type { CapSource } from '../wasm-core/graph_core.js'
import { placeInWorld, type Box3, type Placement } from './ndPlace.ts'
import type { CapData, CutRequest, MeshData } from './types.ts'

/** 画面の 3 座標と、範囲の式の座標の対応（画面の座標の番号と、座標ごとの断面の値） */
export interface RegionPlace {
  axes: readonly number[]
  slice: readonly number[]
}

/** 今の範囲（clip_region_set で決めたもの）で切ったふた。何も無ければ null。fine でなければ、動かしている間の粗い版 */
export function regionCap(source: CapSource, cut: CutRequest, at: RegionPlace, fine: boolean): CapData | null {
  const c = source.region_caps(cut?.axis ?? -1, cut?.pos ?? 0, cut?.keepBelow ?? false, new Uint32Array(at.axes), new Float64Array(at.slice), fine)
  const cap: CapData = { positions: c.take_positions(), normals: c.take_normals(), indices: c.take_indices(), edges: c.take_edges() }
  c.free()
  return cap.indices.length > 0 ? cap : null
}

/** ふたを、断面の図と同じ変換で世界の中に置く */
export function placeCap(m: Placement, box: Box3 | null, cap: CapData): CapData {
  const none = new Float32Array(0)
  const mesh = {
    positions: cap.positions, normals: cap.normals, indices: cap.indices, origin: cap.origin, outline: cap.edges, curve: false, transform: null,
    gridCoords: none, complexValues: none, lodIndices: new Uint32Array(0), lod: null, solid: false, params: [],
  } as unknown as MeshData
  const p = placeInWorld(m, box, mesh)
  return { positions: p.positions, normals: p.normals, indices: p.indices, ...(p.outline ? { edges: p.outline } : {}) }
}
