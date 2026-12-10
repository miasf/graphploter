/**
 * 3D のフラクタル（メンガーのスポンジ・マンデルバルブ）を打っただけのときの表示範囲（文書 3 の I3 の 4・I2）。
 *
 * 図形は $[-h, h]^3$ に収まる（計算エンジンの box_range。メンガー 1.2、マンデルバルブ $p = 8$ で 1.215）が、既定の表示範囲
 * $[-10, 10]^2 \times [-6, 6]$ のままでは小さく見える。表示範囲がまだ既定のまま（または前にここで合わせたまま）で、
 * ほかに描く式が無いときだけ、$[-h', h']^3$（$h' = h$ を 0.1 の刻みに切り上げた値）にする。
 * 利用者が表示範囲を変えた後・ほかの式と一緒のときは変えない（ほかの式がはみ出さないように）
 */
import type { Domain } from './types'

/** アプリの既定の表示範囲（App.svelte の domain の初めの値） */
export const HOME_DOMAIN: Domain = { xmin: -10, xmax: 10, ymin: -10, ymax: 10, zmin: -6, zmax: 6 }

const KEYS = ['xmin', 'xmax', 'ymin', 'ymax', 'zmin', 'zmax'] as const

export function sameDomain(a: Domain, b: Domain): boolean {
  return KEYS.every((k) => a[k] === b[k])
}

/** 箱の半分の幅 h を 0.1 の刻みに切り上げる（1.2 → 1.2、1.215 → 1.3。目盛りが読みやすいように） */
export function deFitHalf(h: number): number {
  return Math.ceil(h * 10 - 1e-9) / 10
}

/**
 * 合わせた表示範囲（変えないなら null）。cur は今の表示範囲、half は図形の箱の半分の幅、last は前にここで合わせた表示範囲、
 * others はほかに描く式（定義・スライダー・3D のフラクタルを除く）があるか
 */
export function deFitDomain(cur: Domain, half: number, last: Domain | undefined, others: boolean): Domain | null {
  if (others || !(half > 0) || !Number.isFinite(half)) return null
  if (!sameDomain(cur, HOME_DOMAIN) && !(last && sameDomain(cur, last))) return null
  const h = deFitHalf(half)
  const next: Domain = { xmin: -h, xmax: h, ymin: -h, ymax: h, zmin: -h, zmax: h }
  return sameDomain(next, cur) ? null : next
}
