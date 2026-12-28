/**
 * 別々の行に書いた等式を、1 つの連立の行にまとめる（$u^2=x$・$v^2=y$・$z=u+v$ → 3 つとも成り立つ点の全部）。
 * 行ごとの図は、それぞれの等式の図形のままで、まとめた行がその共通部分になる。
 * 入口は、変数の宣言の行 $(x,y,z,u,v)\in\mathbb R^5$（その宣言を使う等式の行が 2 つ以上あるとき。App の systemOf）
 */

/** まとめる行の数の上限 */
const MOST = 8

/** 等式 1 本だけの行か（関係が = 1 つ。並び・場合分け・定義 f(x)=…・矢印・量化は除く） */
export function plainEquation(latex: string): boolean {
  const t = latex.replace(/\\(?:left|right|!|,|;|:|quad|qquad)(?![a-zA-Z])/g, '')
  if ((t.match(/=/g) ?? []).length !== 1 || /[<>]|\\(?:le|ge|lt|gt|leq|geq|ne|neq|in|to|mapsto|forall|exists|begin|sim|equiv|approx|iff|implies|colon|text)(?![a-zA-Z])|:/.test(t)) return false
  // 定義 f(x) = x²（右辺が引数の文字を使う）。P(z,w) = 0 は等式
  const head = /^\s*(?:[a-zA-Z]|\\[a-zA-Z]+)(?:_(?:\{[^}]*\}|\w))?\s*\(([^()=]*)\)\s*=(.*)$/s.exec(t)
  if (head && head[1].split(',').some((n) => n.trim() !== '' && head[2].includes(n.trim()))) return false
  let depth = 0
  for (const c of t) {
    if ('([{'.includes(c)) depth++
    else if (')]}'.includes(c)) depth--
    else if (c === ',' && depth === 0) return false
  }
  return true
}

export type RowSystem = {
  label: string
  /** まとめた行の式 */
  latex: string
  /** まとめる行の番号（渡した並びの中） */
  of: number[]
  /** もうある、まとめた行の番号（無ければ -1） */
  at: number
}

const plain = (latex: string) => latex.replace(/\s/g, '')

/** 行 rows のうち、`uses` の番号の行（同じ宣言を使う行）の等式をまとめる。2 つ無ければ null */
export function rowSystem(rows: readonly string[], uses: readonly number[]): RowSystem | null {
  const of = uses.filter((k) => rows[k] !== undefined && plainEquation(rows[k]))
  if (of.length < 2 || of.length > MOST) return null
  const latex = `\\begin{cases}${of.map((k) => rows[k].trim()).join('\\\\ ')}\\end{cases}`
  return { label: `${of.length} つの等式の共通部分を描く`, latex, of, at: rows.findIndex((r) => plain(r) === plain(latex)) }
}
