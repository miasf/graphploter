// 外積の図（文書 40 の EA5）の見せ方の名前と、つかんだ値の書き戻し先の鍵。どれを選べるかは、計算エンジン（core/src/views/exterior.rs の `draw`）が
// 絵の見出しの knobs に入れて知らせる（書き方は微分形式の図と同じ。鍵だけが違う）
import type { PlotItem } from '../types'

/** 見せ方の鍵（item.view） */
export const EXTERIOR_SHOW = 'extpic'

export const EXTERIOR_PICTURES: Record<string, string> = {
  area: '向きつきの平行四辺形',
  table: '展開の表（升ごとの写り先）',
  quotient: '間隔で割った平行四辺形',
  shadows: '3 つの座標平面への射影',
  solid: '平行六面体と高さ',
  terms: '残る 6 つの項',
  cards: '座標平面ごとの射影のカード',
  solids: '座標 3 つずつの射影の体積',
  world: '空間の中の形と、成分の棒',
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

/** 射影する座標平面の名前（見せ方が「空間の中の形」の行。ほかは空） */
export function exteriorShadows(item: Row): string[] {
  const names = item.scene?.feature === 'exterior' ? item.scene.knobs?.find((k) => k.key === 'extkeys')?.name : undefined
  return names ? names.split(',') : []
}

/** 図の置き場所と大きさ（拡大や、つかんでいる間に動かないように、初めに描いたときの値を行が覚える）の鍵 */
export const EXTERIOR_PLACE = ['extx', 'exty', 'extw', 'exth', 'exts', 'extp', 'extwall', 'extb'] as const

/** 見せ方を替えるとき: 置き場所は、図ごとに決め直す */
export function showPatch(show: string, first: string): Record<string, string | undefined> {
  return { ...Object.fromEntries(EXTERIOR_PLACE.map((k) => [k, undefined])), extpick: undefined, [EXTERIOR_SHOW]: show === first ? undefined : show }
}

/** 書き込む先が「名前の決まるほかの行の、k 番目の数」（`row:u:0`）なら、その名前と番号 */
export function rowNumber(key: string): { name: string; k: number } | null {
  const m = /^row:(.+):(\d+)$/.exec(key)
  return m && { name: m[1], k: Number(m[2]) }
}

/** 書き込む先が「行の中の k 番目の基本のベクトルの係数」（`basis:u:1`。名前が空なら、図の行そのもの）なら、その名前と番号 */
export function rowBasis(key: string): { name: string; k: number } | null {
  const m = /^basis:(.*):(\d+)$/.exec(key)
  return m && { name: m[1], k: Number(m[2]) }
}

/**
 * 行の LaTeX の、k 番目の基本のベクトル e_i（太字・矢印の e も）の係数を、符号ごと value に。書いていない 1（`3e_1+e_2` の e_2）なら書き足す。
 * 数でない係数（`ae_1`）なら null
 */
export function rewriteBasis(latex: string, k: number, value: number): string | null {
  if (!Number.isFinite(value)) return null
  const re = /\\(?:mathbf|boldsymbol|bm|vec|overrightarrow)\s*(?:\{\s*e\s*\}|e)\s*_\s*(?:\d|\{\s*\d+\s*\})|\\(?:text|mathrm|operatorname)\s*\{[^{}]*\}|\\[A-Za-z]+|e\s*_\s*(?:\d|\{\s*\d+\s*\})/g
  const found = [...latex.matchAll(re)].filter((m) => /e\s*\}?\s*_\s*(?:\d|\{\s*\d+\s*\})$/.test(m[0]))[k]
  if (!found) return null
  const tail = latex.slice(found.index)
  let head = latex.slice(0, found.index)
  // もう書いてある数（添字・べきの数は除く）
  const old = /(?:^|[^_^\d.])((?:\d+(?:\.\d+)?|\.\d+)\s*(?:\\[,;: ]|\\cdot(?![A-Za-z]))?\s*)$/.exec(head)
  if (old) head = head.slice(0, head.length - old[1].length)
  const sign = /([+\-−])\s*$/.exec(head)
  const open = sign ? head.slice(0, sign.index) : head
  if (!sign && !/(?:^|[([{=&]|\\wedge(?![A-Za-z])|\\land(?![A-Za-z]))\s*$/.test(head)) return null
  const first = /(?:^|[([{=&]|\\wedge(?![A-Za-z])|\\land(?![A-Za-z]))\s*$/.test(open)
  const digits = String(Math.abs(value)).includes('e') ? Math.abs(value).toFixed(12).replace(/\.?0+$/, '') : String(Math.abs(value))
  const negative = value < 0 && Number(digits) !== 0
  return `${open}${negative ? '-' : first ? '' : '+'}${digits}${tail}`
}
