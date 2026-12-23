// 分布の見せ方（文書 30 の DF1。core/src/views/spread.rs）の、⚙ の選択肢と、行どうしの段の並べ方。画面を使わない（テストする）
import type { ViewSettings } from './settings.ts'

/** 見せ方（⚙ の `show`）: 値・文。spread.rs の `asked` と同じ値 */
export const SPREAD_SHOWS: readonly (readonly [string, string])[] = [
  ['smooth', '滑らかな密度'],
  ['ecdf', '経験分布（階段）'],
  ['box', '箱ひげ'],
  ['violin', 'バイオリン'],
  ['rain', '点の雨'],
  ['qq', '分位を比べる（Q–Q）'],
]

/** 比べる理論の分布（⚙ の `versus`） */
export const SPREAD_VERSUS: readonly (readonly [string, string])[] = [
  ['normal', '正規分布'],
  ['uniform', '一様分布'],
  ['exp', '指数分布'],
]

/** 横軸の下の段に描く見せ方 */
const LANES = new Set(['box', 'violin', 'rain'])
export const inLane = (show: unknown) => LANES.has(String(show ?? ''))

/** この機能の見せ方を選んでいるか */
export const isSpreadShow = (show: unknown) => show === 'bars' || SPREAD_SHOWS.some(([v]) => v === show)

/** 組の行 `(X,Y,L)` の成分の数（組でなければ 1） */
export function laneCount(latex: string): number {
  const text = latex.replace(/\\left|\\right/g, '').trim()
  if (!text.startsWith('(') || !text.endsWith(')')) return 1
  let depth = 0
  let count = 1
  for (const c of text.slice(1, -1)) {
    if ('([{'.includes(c)) depth++
    else if (')]}'.includes(c)) depth--
    else if (c === ',' && depth === 0) count++
    // (a)+(b) のように、途中で括弧が閉じていれば組ではない
    if (depth < 0) return 1
  }
  return count
}

/**
 * 分布の相手になりうるデータの行か（書き方だけで見る）: 数の波括弧 `A={1,2,5}`・番号で並べた集合 `{a_n∣1≤n≤20}`・3 個以上の並び `[1,2,4]`・
 * 大文字の名前の組 `(L,M)`。元が有限個かは計算エンジンが調べて、違えば誤りの文で答える
 */
export function isDataLatex(latex: string): boolean {
  const text = latex.replace(/\\left|\\right|\\[,;! ]|\s/g, '')
  if (/^\((?:[A-Z](?:_\{?\d+\}?)?,)+[A-Z](?:_\{?\d+\}?)?\)$/.test(text)) return true
  const body = text.replace(/^[A-Za-z](?:_\{?\d+\}?)?=/, '')
  if (/^\[[^[\]]*,[^[\]]*,[^[\]]*\]$/.test(body)) return !/^\[\(/.test(body)
  const set = /^\\\{(.*)\\\}$/.exec(body)?.[1]
  if (set === undefined || set.startsWith('(') || /\\[{}]/.test(set.replace(/\\in\\\{[^{}]*\\\}/g, ''))) return false
  const [point, ...conditions] = set.split(/\\mid|\\vert|:/)
  if (conditions.length === 0) return set.includes(',') && !/[xyz=<>]/.test(set)
  return conditions.length === 1 && !/^[xyz]$/.test(point) && (/_/.test(point) || /\\mathbb\{?[ZN]|\\in\\\{/.test(conditions[0]))
}

export interface LaneRow {
  id: number
  latex: string
  view?: ViewSettings
}

/** 段に描く行 → 段の始まり（上の行の段の高さの合計）。隠した行の段も空けておく（隠す・出すで、ほかの行の絵が動かないように） */
export function laneStarts(rows: readonly LaneRow[]): Map<number, number> {
  const out = new Map<number, number>()
  let at = 0
  for (const r of rows) {
    if (!inLane(r.view?.show)) continue
    out.set(r.id, at)
    const tall = Number(r.view?.tall ?? 1)
    at += (tall > 0 ? tall : 1) * laneCount(r.latex)
  }
  return out
}
