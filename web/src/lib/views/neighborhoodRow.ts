// ⚙「ε と δ」（文書 30 の DF3）を出す行の見分けと、ε の棒の目盛り。画面を使わない計算だけ（テストする）
import type { PlotItem } from '../types'

export type NeighborhoodKind =
  /** 1 変数・2 変数の極限の行 */
  | 'limit'
  /** 番号の列の点・数列の極限・数列の主張 */
  | 'sequence'
  /** y = f(x)・f(x) = … */
  | 'curve'
  /** z = f(x, y)・f(x, y) = … */
  | 'surface'
  /** 関数の列の収束 f_n ⇉ f・f_n → f */
  | 'family'

type Row = Pick<PlotItem, 'latex' | 'kind' | 'error' | 'param' | 'value'>

/** 行の形（ε と δ を出さない行は null）。式の文と種類の文だけで決めるので、⚙ を入れる前と後で変わらない */
export function neighborhoodKind(item: Row): NeighborhoodKind | null {
  if (item.param) return null
  if (item.error) return null
  const text = item.latex.replace(/\\(?:left|right)(?![a-z])|\s+/g, '')
  const kind = item.kind ?? ''
  if (/^\\lim(?![a-z])/.test(text)) {
    // 分割の幅 |Δ| → 0・式 → 0 の極限は、近づく点が無い
    const under = /^\\lim_\{((?:[^{}]|\{[^{}]*\})*)\}/.exec(text)?.[1] ?? ''
    const [from, to] = under.split(/\\(?:to|rightarrow)(?![a-z])/)
    if (to === undefined || !/^(?:[A-Za-z]|\\[a-z]+|\([A-Za-z],[A-Za-z]\))$/.test(from)) return null
    return from === 'n' ? 'sequence' : 'limit'
  }
  // 主張 f_n ⇉ f・a_n → a（f: A → B・x ↦ 式 は写像）
  if (/\\rightrightarrows/.test(text)) return 'family'
  if (/\\to(?![a-z])/.test(text) && !/\\lim|:|\\mapsto|\\colon/.test(text)) return /x/.test(text) || /_\{?n\}?\(/.test(text) ? 'family' : 'sequence'
  if (/（数列の点/.test(kind)) return 'sequence'
  if (/^(?:.* の定義（)?y = [^（）]*\(x\)/.test(kind)) return 'curve'
  // 値だけの行は、3D では高さが値の平面で、種類の文は同じ
  if (item.value) return null
  if (/^(?:.* の定義（)?z = [^（）]*\(x, ?y\)/.test(kind)) return 'surface'
  // 2D での f(x, y) = …（塗り分け・等高線）
  if (/^(?:z|[A-Za-z]\([A-Za-z],[A-Za-z]\))=/.test(text) && !/[<>]|\\[lg]e/.test(text)) return 'surface'
  return null
}

/** ε の棒の範囲（目盛りは対数） */
export const EPS_MIN = 0.001
export const EPS_MAX = 10
const DECADES = Math.log10(EPS_MAX / EPS_MIN)

/** 棒の位置（0〜1）→ ε（有効数字 3 桁） */
export function epsOf(slide: number): number {
  return Number((EPS_MIN * 10 ** (DECADES * Math.min(1, Math.max(0, slide)))).toPrecision(3))
}

/** ε → 棒の位置（範囲の外は端） */
export function slideOf(eps: number): number {
  return eps > 0 ? Math.min(1, Math.max(0, Math.log10(eps / EPS_MIN) / DECADES)) : 0
}

/** 調べる区間の形: 設定の値（左右の端。c 閉・o 開・i 無限。空は既定の閉区間）と名前 */
export const RANGE_ENDS: readonly (readonly [string, string])[] = [
  ['', '[p, q]'],
  ['oo', '(p, q)'],
  ['oc', '(p, q]'],
  ['co', '[p, q)'],
  ['ci', '[p, ∞)'],
  ['oi', '(p, ∞)'],
  ['ic', '(−∞, q]'],
  ['io', '(−∞, q)'],
  ['ii', '(−∞, ∞)'],
]
