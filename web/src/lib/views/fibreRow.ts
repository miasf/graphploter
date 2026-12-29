// 像の 1 点に来る元の点（core/src/views/fibres.rs）の、⚙ を出す行の見分けと、重みの式の読み書き。画面を使わない計算だけ（テストする）
import type { PlotItem } from '../types'
import type { ViewSettings } from './settings'

/** 計算エンジンへ送る鍵: 入り切り・たたいた点の番号・区間からの写像の y・重みの文。最後の 1 つは画面だけの鍵（書いた LaTeX） */
export const FIBRE = 'fibre'
export const FIBRE_PLACE = 'fiby'
export const FIBRE_WEIGHT = 'fibw'
export const FIBRE_LATEX = 'panel.fibw'

/** 元の点を見られる行か（計算エンジンがボタンを付けた行と、もう入れてある行） */
export function isFibreRow(item: Pick<PlotItem, 'scene' | 'param'> & { view?: ViewSettings }): boolean {
  if (item.param) return false
  return isOn(item.view) || !!item.scene?.actions?.some((a) => 'set' in a && a.set[0] === FIBRE)
}

export const isOn = (view: ViewSettings | undefined): boolean => String(view?.[FIBRE] ?? '') === 'true'

/** 欄に出す重みの式 */
export const weightLatex = (view: ViewSettings | undefined): string => String(view?.[FIBRE_LATEX] ?? view?.[FIBRE_WEIGHT] ?? '')

/** 重みの式を ⚙ の値に。読めない間は、前の重みを消して、書いた式だけを残す */
export function putWeight(latex: string, toText: (latex: string) => string): { patch: Record<string, string | undefined>; unread: boolean } {
  if (latex.trim() === '') return { patch: { [FIBRE_WEIGHT]: undefined, [FIBRE_LATEX]: undefined }, unread: false }
  try {
    return { patch: { [FIBRE_WEIGHT]: toText(latex).trim(), [FIBRE_LATEX]: latex }, unread: false }
  } catch {
    return { patch: { [FIBRE_WEIGHT]: undefined, [FIBRE_LATEX]: latex }, unread: true }
  }
}
