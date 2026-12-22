// 動かして見るサンプル（文書 25 の FV18）で使う、スライダーの行と色
import type { SampleItem } from '../samples.ts'

/** スライダーの行 name = value（min〜max を step ずつ） */
export const knob = (name: string, value: number, min: number, max: number, step: number): SampleItem => ({
  latex: `${name}=${value}`,
  param: name,
  options: { slider: { min, max, step, stepExpr: String(step), complex: false, stack: false } },
})

/** 式だけを使い、絵は出さない行 */
export const hidden = { visible: false }

export const RED = '#c74440'
export const BLUE = '#2d70b3'
export const GREEN = '#388c46'
export const PURPLE = '#6042a6'
export const ORANGE = '#fa7e19'
export const GRAY = '#888888'
export const BLACK = '#000000'
