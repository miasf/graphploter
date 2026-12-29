// 確率の推移（マルコフ連鎖。文書 30 の DF11）の ⚙ を、どの行に出すかと、欄の値の読み書き。計算エンジンの側は core/src/views/chain.rs
import type { PlotItem } from './types'

type Row = Pick<PlotItem, 'latex' | 'kind' | 'scene' | 'error' | 'param'> & { view?: PlotItem['view'] }

const NAME = String.raw`(?:(?:[A-Za-z]|\\[a-zA-Z]+|\\(?:vec|mathbf|mathbb|mathcal)\{?[A-Za-z]\}?)(?:_\{?\w+\}?)?=)?`
const MATRIX = new RegExp(String.raw`^${NAME}\\begin\{([bp]?)matrix\}(.*)\\end\{\1matrix\}$`, 's')

/** 行の全体（定義なら右辺）が書いた行列なら、行と列の数。違えば null */
export function writtenMatrix(latex: string): [number, number] | null {
  const text = latex.replace(/\\(?:left|right|,|;|!|:)(?![a-zA-Z])/g, '').replace(/\s*=\s*/g, '=').trim()
  const m = MATRIX.exec(text)
  if (!m || /\\(?:begin|end)\{[bp]?matrix\}/.test(m[2])) return null
  const rows = m[2].split('\\\\').filter((r, k, all) => k < all.length - 1 || r.trim() !== '')
  const cols = rows.map((r) => r.split(/(?<!\\)&/).length)
  return cols.every((c) => c === cols[0]) ? [rows.length, cols[0]] : null
}

/** 見えない状態の列の命令の行か（⚙ は状態の名前だけ。core/src/views/chain/hidden.rs） */
export const isHiddenStates = (latex: string): boolean => /^\s*(?:[A-Za-z](?:_\{?\w+\}?)?\s*=\s*)?\\operatorname\{(?:viterbi|forward|posterior)\}/.test(latex)

/** 時刻ごとの推移 p_{t+1} = p_t P_t の行か（右辺が、左辺と同じ名前の 1 つ前の項から始まる積） */
export function isCourse(latex: string): boolean {
  const m = /^\s*([A-Za-z]|\\[a-z]+)_\{\s*([A-Za-z])\s*\+\s*1\s*\}\s*=\s*([A-Za-z]|\\[a-z]+)_(?:\{\s*([A-Za-z])\s*\}|([A-Za-z]))\s*(\S.*)$/.exec(latex)
  return !!m && m[1] === m[3] && m[2] === (m[4] ?? m[5]) && !/[+=<>-]/.test(m[6].replace(/\{[^{}]*\}/g, '')) && /^(?:[A-Z]|\\begin|\\left|\\cdot)/.test(m[6])
}

/** ⚙「推移の図」を出す行か: 正方行列の行・行列の積や累乗だけの行と、もう入れた行（誤りでも、戻せるように） */
export function isChainRow(item: Row): boolean {
  if (item.param !== undefined) return false
  if (item.view?.chain === true || isHiddenStates(item.latex) || isCourse(item.latex)) return true
  const size = writtenMatrix(item.latex)
  if (size) return size[0] === size[1] && size[0] > 1
  // ほかの行で決めた行列の P^2・AB。大きさは分からないので、正方でなければ計算エンジンが知らせる
  return !item.error && (!item.scene || item.scene.feature === 'subspaces') && /列ベクトル/.test(item.kind ?? '') && !/^det/.test(item.kind ?? '')
}

/** 状態の数（図か、書いた行列から。分からなければ 0） */
export function stateCount(item: Row): number {
  if (item.scene?.feature === 'chain') return item.scene.handles.length
  return writtenMatrix(item.latex)?.[0] ?? 0
}

/** 状態の名前（⚙ で書いたもの。無い分は番号。core/src/views/chain.rs の names と同じ） */
export function stateNames(item: Row): string[] {
  const own = String(item.view?.mcnames ?? '').split(/[,、，]/).map((s) => s.trim())
  return Array.from({ length: stateCount(item) }, (_, k) => own[k] || String(k + 1))
}

/** 初めの分布: 状態の番号（0 から）か、式（'expr'） */
export function startOf(item: Row): number | 'expr' {
  const v = String(item.view?.mcinit ?? '').trim()
  return v === '' ? 0 : /^\d+$/.test(v) ? Number(v) : 'expr'
}

/** どの状態も同じ割合の分布の LaTeX */
export const evenStart = (n: number) => `\\left(${Array.from({ length: Math.max(1, n) }, () => `\\frac{1}{${Math.max(1, n)}}`).join(',')}\\right)`

/** つまんで動かした丸の所を忘れる書き換え */
export function clearedPlaces(view: PlotItem['view']): Record<string, undefined> {
  return Object.fromEntries(Object.keys(view ?? {}).filter((k) => /^mc[xy]\d+$/.test(k)).map((k) => [k, undefined]))
}
