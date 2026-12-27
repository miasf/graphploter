// 式で決めた表示範囲の、境目の枠（計算エンジンの clip_region_frame の線分）を画面に写す。変換は軸・外枠・グラフと同じ NdLens

import { projectSegment, type NdLens } from './ndFrame.ts'

/** lines は線分ごとに両端の点（点は座標の番号の順に size 個ずつ）。戻り値は画面の線分（両端の 3 座標ずつ） */
export function regionLines(l: NdLens, lines: ArrayLike<number>, size: number): number[] {
  const out: number[] = []
  const point = (k: number) => Array.from({ length: l.world.length }, (_, c) => (c < size ? lines[k * size + c] : 0))
  for (let k = 0; (k + 2) * size <= lines.length; k += 2) {
    const s = projectSegment(l, point(k), point(k + 1))
    if (s) out.push(...s)
  }
  return out
}

/** 座標ごとの範囲（見ていない座標は 0 だけ）を、計算エンジンに渡す下と上の並びに */
export function regionBounds(ranges: Record<number, readonly [number, number]>, size: number): { lo: Float64Array; hi: Float64Array } {
  const end = (s: 0 | 1) => Float64Array.from({ length: size }, (_, k) => ranges[k]?.[s] ?? 0)
  return { lo: end(0), hi: end(1) }
}
