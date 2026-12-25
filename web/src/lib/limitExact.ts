// 極限の行で、厳密な値と数値の判定が並ぶときの言い方（文書 42 の ST10）
import type { ExactState, LimitBehavior } from './types'

/** 数値の判定が見る桁（limit.rs の近づき方の見分けより粗く取る。これより離れていれば、食い違い） */
const CLOSE = 1e-4

export interface ShownSide {
  behavior: LimitBehavior
  /** 値は式の計算から（数値の判定では決まらなかった） */
  exact: boolean
  /** 数値の判定が、厳密な値と違うことを言っている */
  clash: boolean
}

/**
 * 片側の判定の出し方。厳密な値があり、数値では決まらなかったなら、その値を出す（「判定できません」を並べない）。
 * 数値の判定が違う答えを出しているときは、両方をそのまま見せて食い違いと言う
 */
export function limitSideShown(behavior: LimitBehavior, exact: ExactState | undefined): ShownSide {
  const plain = { behavior, exact: false, clash: false }
  if (exact?.kind !== 'found' || exact.equation) return plain
  const [re, im] = exact.approx
  if (Number.isNaN(re) || Number.isNaN(im) || im !== 0) return plain
  const value: LimitBehavior = Number.isFinite(re) ? { kind: 'finite', value: re } : { kind: 'infinite', value: re }
  if (behavior.kind === 'unknown') return { behavior: value, exact: true, clash: false }
  if (behavior.kind === 'oscillating') return { ...plain, clash: true }
  const same = behavior.kind === value.kind && (value.kind === 'infinite' ? behavior.value === value.value : Math.abs(behavior.value - re) <= CLOSE * (1 + Math.abs(re)))
  return { ...plain, clash: !same }
}
