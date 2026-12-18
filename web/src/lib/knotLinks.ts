// 行をまたぐ結び目の図（#369）: 計算エンジンは行ごとに計算するので、⚙「結び目の図」の行は自分の行の中の交わりだけを切って返す。
// 絡み目の成分を別々の行（管・曲線）で書くと、行をまたぐ交わりが切れず、上下が見えない。そこで計算エンジンは切る前の線
// （mesh.knotLines。射影した表示の座標で、縦の座標は高さのまま）も返し、画面が同じ表示の行をまとめて切り直す（knot_cut_rows。
// 切り方は計算エンジンの diagram_cut と同じ関数。同じ行の中の切れ目は変わらない）。
import type { MeshData } from './types'

/** 結び目の図の 1 行 */
export interface KnotRow {
  /** 線を作った表示（次元・視点・基準点）。同じ鍵の行どうしだけをまとめて切る（視点を変えた直後に、古い視点の行と混ぜない） */
  key: string
  /** 計算エンジンが返したメッシュ（その行の中の交わりだけを切ったもの） */
  mesh: MeshData
  /** 切る前の線（mesh.knotLines） */
  lines: Float32Array
  /** 切れ目の長さ（表示の座標。knotGapFor） */
  gap: number
}

/** 行の線をまとめて切る関数（計算エンジンの knot_cut_rows）。WASM の準備がまだなら null */
export type KnotCutter = (lines: Float32Array, lens: Uint32Array, gaps: Float64Array) => { positions: Float32Array; lens: Uint32Array } | null

/** 線を作った表示の鍵（PlotRequest の space と、結果の基準点） */
export function knotKey(space: { dims: number; axes: number[]; rotation: number[]; center: number[]; perspective: number }, origin: [number, number, number] | undefined): string {
  return JSON.stringify([space.dims, space.axes, space.rotation, space.center, space.perspective, origin ?? null])
}

/** 計算エンジンが平面に置いた線の縦の座標（最初の有限の点の z。無ければ 0） */
function flatLevel(positions: Float32Array): number {
  for (let k = 0; k + 2 < positions.length; k += 3) {
    if (Number.isFinite(positions[k]) && Number.isFinite(positions[k + 1]) && Number.isFinite(positions[k + 2])) return positions[k + 2]
  }
  return 0
}

/**
 * 行 id → 描く点の列。同じ鍵の行が 2 つ以上あれば、まとめて切った線（縦の座標は、計算エンジンが平面に置いた mesh の高さに戻す）。
 * 同じ鍵の行が 1 つだけなら mesh.positions のまま（同じ配列）。cutter が null を返したら（WASM の準備がまだ）null
 */
export function cutAcrossRows(rows: Map<number, KnotRow>, cutter: KnotCutter): Map<number, Float32Array> | null {
  const groups = new Map<string, number[]>()
  for (const [id, row] of rows) {
    const g = groups.get(row.key)
    if (g) g.push(id)
    else groups.set(row.key, [id])
  }
  const out = new Map<number, Float32Array>()
  for (const ids of groups.values()) {
    if (ids.length < 2) {
      for (const id of ids) out.set(id, rows.get(id)!.mesh.positions)
      continue
    }
    const all = ids.map((id) => rows.get(id)!)
    const lens = Uint32Array.from(all.map((r) => r.lines.length))
    const lines = new Float32Array(lens.reduce((s, n) => s + n, 0))
    let at = 0
    for (const r of all) {
      lines.set(r.lines, at)
      at += r.lines.length
    }
    const cut = cutter(lines, lens, Float64Array.from(all.map((r) => r.gap)))
    if (!cut) return null
    at = 0
    ids.forEach((id, k) => {
      const p = cut.positions.slice(at, at + cut.lens[k])
      at += cut.lens[k]
      const z = flatLevel(all[k].mesh.positions)
      for (let i = 2; i < p.length; i += 3) if (Number.isFinite(p[i])) p[i] = z
      out.set(id, p)
    })
  }
  return out
}
