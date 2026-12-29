// 見る向きを探す（ndTour.ts の searchTurn）ための、図形の点の標本。描いてある図の頂点を、写す前の世界の座標で集める。
//   点の座標で決まる図（媒介変数・点）… 座標を 3 つずつ見せた図を計算エンジンに頼み、同じ番号の頂点を合わせる（射影と断面の札と同じ方法）
//   断面として計算した図（陰関数・等式）… 画面の 3 座標の図に、断面の値を入れる
// 頂点の並びは面積に比例しないので、広がり・重なりの数は目安（近似）

import { fullPoints } from './hiddenSets.ts'
import { rotDims } from './params.ts'
import { shadowRequest, shapeOf } from './shadowSection.ts'
import type { MeshData, PlotRequest } from './types.ts'

export interface SampleRow {
  /** 描いた依頼 */
  base?: PlotRequest
  /** 断面として計算した図 */
  section?: { mesh: MeshData; transform: Float64Array | null; slice: readonly number[] }
}
type Ask = (req: PlotRequest) => Promise<{ ok: boolean; mesh?: MeshData }>

/** 行ごとの点（見ている座標 observed の並び）。missing は、点を集められなかった行の数 */
export async function worldPoints(rows: readonly SampleRow[], observed: readonly number[], ask: Ask): Promise<{ rows: number[][][]; missing: number }> {
  const [x, y, z] = observed
  const got = await Promise.all(rows.map(async ({ base, section }): Promise<number[][] | null> => {
    if (section) {
      const { points } = shapeOf({ ...section.mesh, transform: section.transform })
      return Array.from({ length: points.length / 3 }, (_, k) => observed.map((c, i) => (i < 3 ? points[3 * k + i] : (section.slice[c] ?? 0))))
    }
    if (!base) return null
    const size = rotDims(Math.max(base.space.dims, 1 + Math.max(...observed)))
    // 回さず・透視なし・箱なしの世界。表示範囲から外れた頂点が、見せる座標ごとに違って落ちるのを防ぐ（落ちると番号が合わない）
    const nd = { turn: Float64Array.from({ length: size * size }, (_, k) => (k % (size + 1) === 0 ? 1 : 0)), depth: observed[3], distance: 0, lo: new Float64Array(size).fill(-Infinity), hi: new Float64Array(size).fill(Infinity), at: new Float64Array(0) }
    const space = { ...base.space, nd }
    const parts: { axes: [number, number, number]; points: Float32Array }[] = []
    for (let k = 0; k < observed.length; k += 3) {
      // 足りない分は、画面の座標で埋める
      const axes = [...observed.slice(k, k + 3), ...(k > 0 ? [x, y, z] : [])].slice(0, 3) as [number, number, number]
      const res = await ask(shadowRequest({ ...base, space }, { h: observed[3], axes, rotation: space.rotation, cut: null, placed: true, range: [0, 0], slot: 100 + k / 3 }))
      if (!res.ok || !res.mesh) return null
      parts.push({ axes, points: shapeOf(res.mesh).points })
    }
    const dims = Math.max(space.dims, 1 + Math.max(...observed))
    const all = fullPoints(parts, dims)
    return all && Array.from({ length: all.length / dims }, (_, k) => observed.map((c) => all[k * dims + c]))
  }))
  return { rows: got.filter((r) => r !== null), missing: got.filter((r) => r === null).length }
}
