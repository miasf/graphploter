// 行列の部分空間・最小二乗・直交化の ⚙（文書 30 の DF4）を、どの行に出すか。計算エンジンの側は core/src/views/subspaces.rs
import type { PlotItem } from './types'

/** ⚙「行列の見せ方」の値（`item.view.linalg`。無ければ、ふつうの図） */
export type MatrixView = 'four' | 'qr' | 'fit'

/** 見せ方の鍵 */
export const MATRIX_VIEW = 'linalg'

type Row = Pick<PlotItem, 'latex' | 'kind' | 'scene' | 'error' | 'param'>

const bare = (latex: string) => latex.replace(/\\lbrack\s*/g, '[').replace(/\\rbrack\s*/g, ']').replace(/\\(?:left|right|,|;|!|:)(?![a-zA-Z])/g, '').replace(/\s+/g, ' ').trim()
const NAME = String.raw`(?:(?:[A-Za-z]|\\[a-zA-Z]+|\\(?:vec|mathbf|mathbb)\{?[A-Za-z]\}?)(?:_\{?\w+\}?)?=)?`
const MATRIX = /\\begin\{[pb]matrix\}/
/** 成分が座標だけの縦の並び（方程式 A(x; y) = b の未知のベクトル） */
const UNKNOWN = /\\begin\{[pb]matrix\} ?x ?\\\\ ?y(?: ?\\\\ ?z)? ?\\end\{[pb]matrix\} ?=/

/** 行で選べる見せ方（無ければ空。⚙ の項目を出さない） */
export function matrixViews(item: Row): MatrixView[] {
  const text = bare(item.latex)
  const chosen = item.scene?.feature === 'subspaces'
  if (item.param !== undefined) return []
  if (UNKNOWN.test(text)) return ['fit']
  // 点の並び P = [(1,1),(2,0)]・グラム・シュミット
  if (new RegExp(`^${NAME}\\[\\(.*\\)\\]$`).test(text) || /^\\operatorname\{gramschmidt\}/.test(text)) return ['qr']
  // ほかの機能の行（商・表など）には出さない
  if (item.error || (item.scene && !chosen)) return []
  // 行列の定義・行列だけの行（種類の文は計算エンジンの「列ベクトル」。2・3 行でない行列の定義は、文に出ない）
  const matrix = /列ベクトル/.test(item.kind ?? '') && !/^det/.test(item.kind ?? '')
  const defined = new RegExp(`^${NAME}\\\\begin\\{[pb]matrix\\}`).test(text) && MATRIX.test(text) && /&/.test(text) && !/の集合|線形写像/.test(item.kind ?? '')
  const shown = chosen && !/x *= *b/.test(item.kind ?? '')
  return matrix || defined || shown ? ['four', 'qr'] : []
}

/** 今の図が方程式 Ax = b の図か */
export function isEquationFigure(item: Row): boolean {
  return item.scene?.feature === 'subspaces' && /x = b/.test(item.kind ?? '')
}
