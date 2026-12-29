// 射影と断面の札（ShadowCard.svelte）の、行と一緒に保存する状態（PlotItem.shadow）。共有リンクは外から来るので、形を確かめる

import type { P3 } from './shadowSection'

export interface ShadowState {
  /** 札を開いているか（開くのは 1 つの行だけ） */
  open?: true
  /** 切る向き（「斜めに切る」の係数。式の座標） */
  normal?: number[]
  /** 本体のスライダーと別の、切る値 */
  cut?: number
  /** 影でつぶす座標の番号（5 次元以上で選んだとき） */
  squash?: number[]
  /** 選んだ点（見えている座標）と、選んだときの式・見えている座標の番号。どちらかが変わっていれば使わない */
  pick?: { point: P3; source: string; axes: [number, number, number] }
}

/** 正しい所だけを残す。何も無ければ undefined */
export function savedShadow(v: unknown): ShadowState | undefined {
  if (!v || typeof v !== 'object') return undefined
  const o = v as Record<string, any>
  const numbers = (x: unknown, lo: number, hi: number): x is number[] => Array.isArray(x) && x.length >= lo && x.length <= hi && x.every((t) => typeof t === 'number' && Number.isFinite(t) && Math.abs(t) < 1e15)
  const indices = (x: unknown, lo: number, hi: number): x is number[] => numbers(x, lo, hi) && x.every((k) => Number.isInteger(k) && k >= 0 && k < 10) && new Set(x).size === x.length
  const out: ShadowState = {
    ...(o.open === true ? { open: true as const } : {}),
    ...(numbers(o.normal, 4, 10) && o.normal.some((t) => t !== 0) ? { normal: [...o.normal] } : {}),
    ...(numbers([o.cut], 1, 1) ? { cut: o.cut } : {}),
    ...(indices(o.squash, 1, 10) ? { squash: [...o.squash] } : {}),
    ...(o.pick && typeof o.pick === 'object' && numbers(o.pick.point, 3, 3) && indices(o.pick.axes, 3, 3) && typeof o.pick.source === 'string'
      ? { pick: { point: [...o.pick.point] as unknown as P3, source: o.pick.source, axes: [...o.pick.axes] as [number, number, number] } }
      : {}),
  }
  return Object.keys(out).length > 0 ? out : undefined
}
