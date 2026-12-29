// 微分形式の図（文書 39 の WF5）の見せ方の名前と、⚙ の細かさの範囲。どれを選べるかは、計算エンジン（core/src/views/form_pictures.rs の `offer`）が
// 絵の見出しの knobs に入れて知らせる
import type { PlotItem } from '../types'

/** 見せ方の鍵（item.view） */
export const FORM_SHOW = 'formpic'

export const FORM_PICTURES: Record<string, string> = {
  none: '図を出さない',
  arrows: '係数の矢印',
  lines: '平行線の束（横切った本数が値）',
  value: '係数の値',
  area: '2 本の矢印の平行四辺形',
  pull: '元の格子と写した格子',
  edge: '小さい四角の縁と、寄与の棒',
  cards: '縁の面のカード',
  chain: '片の向きと重み',
  rings: '長さ 1 の輪',
  axes: '主軸の十字と楕円（対称行列の場）',
}

type Row = Pick<PlotItem, 'scene' | 'view'>

/** 選べる見せ方（1 つ目が既定）。形式の図の行でなければ空 */
export function formChoices(item: Row): string[] {
  const names = item.scene?.feature === 'forms' ? item.scene.knobs?.find((k) => k.key === 'formpics')?.name : undefined
  return names ? names.split(',').filter((n) => n in FORM_PICTURES) : []
}

/** 今の見せ方 */
export function formShow(item: Row): string {
  const choices = formChoices(item)
  const chosen = String(item.view?.[FORM_SHOW] ?? '')
  return choices.includes(chosen) ? chosen : (choices[0] ?? '')
}

/** 細かさの欄（初めの値は計算エンジンの側と同じ）。使わない見せ方なら undefined */
export function fineness(show: string): { label: string; min: number; max: number; start: number } | undefined {
  switch (show) {
    case 'lines':
      return { label: '横に並べる数', min: 3, max: 25, start: 11 }
    case 'rings':
      return { label: '横に並べる数', min: 3, max: 25, start: 9 }
    case 'axes':
      return { label: '横に並べる数', min: 3, max: 25, start: 13 }
    case 'pull':
      return { label: '1 辺のマスの数', min: 1, max: 24, start: 8 }
    case 'edge':
      return { label: '1 辺の四角の数', min: 1, max: 16, start: 4 }
    default:
      return undefined
  }
}
