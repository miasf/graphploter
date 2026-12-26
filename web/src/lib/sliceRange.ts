// 断面の値の範囲（隠れた座標のスライダーの両端・影の点の上で値を調べる範囲）
import type { FieldHost } from './fieldExprs'

/** 範囲の既定（サンプルの view.sliceRange で変わる） */
export const SLICE_RANGE: readonly [number, number] = [-5, 5]

/** 両端の欄（SliceEnds.svelte）に渡すもの */
export interface SliceEndsHost {
  range: readonly [number, number]
  /** 範囲にできなかったわけ（無ければ空） */
  note: string
  /** 欄に書いた式（鍵は sliceRange.0・sliceRange.1） */
  fields: FieldHost
  /** 端 k に数を書いた */
  onEnd: (k: 0 | 1, value: number) => void
  /** 欄から出た（打ちかけの数のわけを消す） */
  onDone: () => void
}

/** 範囲にできないわけ。できるなら空。大きさの上限は無い（幅が数にならない・両端の間に数が無いときだけ断る） */
export function sliceRangeError(lo: number, hi: number): string {
  if (!Number.isFinite(lo) || !Number.isFinite(hi)) return '数ではありません'
  if (lo === hi) return '同じ値です'
  if (lo > hi) return '左右が逆です'
  if (!Number.isFinite(20 * (hi - lo))) return '幅が大きすぎます'
  return hi - lo <= 1e-12 * Math.max(Math.abs(lo), Math.abs(hi)) ? '幅が狭すぎます' : ''
}

/** 保存データの範囲。無い・壊れているなら既定 */
export const savedSliceRange = (lo: unknown, hi: unknown): readonly [number, number] =>
  typeof lo === 'number' && typeof hi === 'number' && sliceRangeError(lo, hi) === '' ? [lo, hi] : SLICE_RANGE
