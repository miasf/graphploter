// 特異点のまわりを見る（core/src/views/singular/around.rs）の、行の見分けと ⚙ の値の読み書き。画面を使わない計算だけ（テストする）
import type { PlotItem } from '../types'
import type { ViewSettings } from './settings'
import type { SceneAction } from './scene'

/** 計算エンジンへ送る鍵: 入り切り・見せ方・球面の半径・ずらす値の大きさと偏角・そろえる偏角・開いた図・開く回 */
export const GERM = 'germ'
export const GERM_MODE = 'germv'
export const GERM_RADIUS = 'germr'
export const GERM_SIZE = 'germc'
export const GERM_TURN = 'germa'
export const GERM_ANGLE = 'germt'
export const GERM_CHART = 'germu'
export const GERM_STAGE = 'germk'

export const GERM_MODES = [
  ['link', '特異点の絡み目（球面との交わり）'],
  ['loops', '消滅サイクル（f = c）'],
  ['blow', 'ブローアップ（w = uz, z = vw）'],
  ['page', 'ミルナーファイバー（arg f = θ）'],
] as const
export type GermMode = (typeof GERM_MODES)[number][0]

export const isGermAction = (a: SceneAction): boolean => 'set' in a && a.set[0] === GERM

export const germOn = (view: ViewSettings | undefined): boolean => String(view?.[GERM] ?? '') === 'true'

/** 特異点のまわりを見られる行か（計算エンジンがボタンを付けた行と、もう入れてある行） */
export function isGermRow(item: Pick<PlotItem, 'scene' | 'param'> & { view?: ViewSettings }): boolean {
  if (item.param) return false
  return germOn(item.view) || !!item.scene?.actions?.some(isGermAction)
}

/** 計算エンジンが知らせる、今の見せ方と、見せ方を選べる行か（実数の曲線は開くだけ、球面も書いてある行は切るだけ） */
export function germMode(item: Pick<PlotItem, 'scene'> & { view?: ViewSettings }): { mode: GermMode; free: boolean } {
  const told = item.scene?.knobs?.find((k) => k.key === GERM)
  const name = String((told?.value === 0 ? told.name : item.view?.[GERM_MODE]) ?? 'link')
  return { mode: GERM_MODES.find((m) => m[0] === name)?.[0] ?? 'link', free: told?.value !== 0 }
}
