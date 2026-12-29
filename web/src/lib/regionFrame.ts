// 式で決めた表示範囲の、境目の枠（計算エンジンの clip_region_frame の線分）を画面に写す。変換は軸・外枠・グラフと同じ NdLens

import { coordName } from './params.ts'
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

/**
 * 画面に固定した範囲: 条件の文の x・y・z… を、世界の見方で写した後の座標（画面の 3 座標は透視も掛けた値）の式に置き換える。
 * 計算エンジンは、いつもの世界の座標のまま、画面で止まって見える範囲で切れる
 */
export function screenText(text: string, l: NdLens): string {
  const num = (v: number) => `(${v})`
  const line = (k: number) => {
    const parts = l.world[k].flatMap((v, j) => (Math.abs(v) < 1e-15 ? [] : [`${num(v)}*(${coordName(j)}-${num(l.at?.[j] ?? 0)})`]))
    return parts.length > 0 ? `(${parts.join('+')})` : '0'
  }
  const names = new Map(l.world.map((_, k) => [coordName(k), k]))
  return text.replace(/(?<![A-Za-z_])[xyzw](?:_?\d+)?(?![A-Za-z0-9_(])/g, (name) => {
    const k = names.get(name)
    if (k === undefined) return name
    const stages = [...(l.distance > 0 ? [l] : []), ...(l.second ? [l.second] : [])]
    return stages.length > 0 && l.axes.includes(k) ? `(${line(k)}/(1${stages.map((s) => `-${line(s.depth)}/${num(s.distance)}`).join('')}))` : line(k)
  })
}

/** 座標ごとの範囲（見ていない座標は 0 だけ）を、計算エンジンに渡す下と上の並びに */
export function regionBounds(ranges: Record<number, readonly [number, number]>, size: number): { lo: Float64Array; hi: Float64Array } {
  const end = (s: 0 | 1) => Float64Array.from({ length: size }, (_, k) => ranges[k]?.[s] ?? 0)
  return { lo: end(0), hi: end(1) }
}
