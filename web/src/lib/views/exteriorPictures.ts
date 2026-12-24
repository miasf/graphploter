// 外積の図（文書 40 の EA5）の見せ方の名前と、つかんだ値の書き戻し先の鍵。どれを選べるかは、計算エンジン（core/src/views/exterior.rs の `draw`）が
// 絵の見出しの knobs に入れて知らせる（書き方は微分形式の図と同じ。鍵だけが違う）
import type { PlotItem } from '../types'

/** 見せ方の鍵（item.view） */
export const EXTERIOR_SHOW = 'extpic'

export const EXTERIOR_PICTURES: Record<string, string> = {
  area: '向きつきの平行四辺形',
  table: '展開の表（升ごとの行き先）',
  quotient: '間隔で割った平行四辺形',
  shadows: '3 枚の壁に落ちる影',
  solid: '平行六面体と高さ',
  terms: '残る 6 つの項',
  cards: '座標平面ごとの影のカード',
  minors: '小行列式が使う行と列',
  none: '図を出さない（値だけ）',
}

type Row = Pick<PlotItem, 'scene' | 'view'>

/** 選べる見せ方（1 つ目が既定）。外積の図の行でなければ空 */
export function exteriorChoices(item: Row): string[] {
  const names = item.scene?.feature === 'exterior' ? item.scene.knobs?.find((k) => k.key === 'extpics')?.name : undefined
  return names ? names.split(',').filter((n) => n in EXTERIOR_PICTURES) : []
}

/** 今の見せ方 */
export function exteriorShow(item: Row): string {
  const choices = exteriorChoices(item)
  const chosen = String(item.view?.[EXTERIOR_SHOW] ?? '')
  return choices.includes(chosen) ? chosen : (choices[0] ?? '')
}

/** 図の置き場所と大きさ（拡大や、つかんでいる間に動かないように、初めに描いたときの値を行が覚える）の鍵 */
export const EXTERIOR_PLACE = ['extx', 'exty', 'extw', 'exth', 'exts', 'extp', 'extwall'] as const

/** 見せ方を替えるとき: 置き場所は、図ごとに決め直す */
export function showPatch(show: string, first: string): Record<string, string | undefined> {
  return { ...Object.fromEntries(EXTERIOR_PLACE.map((k) => [k, undefined])), extpick: undefined, [EXTERIOR_SHOW]: show === first ? undefined : show }
}

/** 書き込む先が「名前の決まるほかの行の、k 番目の数」（`row:u:0`）なら、その名前と番号 */
export function rowNumber(key: string): { name: string; k: number } | null {
  const m = /^row:(.+):(\d+)$/.exec(key)
  return m && { name: m[1], k: Number(m[2]) }
}
