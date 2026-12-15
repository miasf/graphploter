// 「…」の略記の行を、計算エンジンが読んだ明示の形（Σ・Π・漸化式）に書き直す（文書 19 の EL9・D7・D6）。
// 計算エンジンは、片側の式がまるごと 1 つの … のときだけ明示の形を返す。ここでは、行の LaTeX のどの側を置き換えるかを決める。

/** … の書き方（LaTeX・貼り付けた文字） */
const DOTS = /\\(?:cdots|ldots|dots[a-z]*|ddots|mathellipsis)(?![a-zA-Z])|\.\.\.|…|⋯|⋱/

/** 波括弧の外の位置の文字の並び（深さ 0 の文字だけ残し、ほかは空白にして位置を保つ） */
function topLevel(latex: string): string {
  let depth = 0
  let out = ''
  for (const ch of latex) {
    if (ch === '{') depth++
    out += depth === 0 ? ch : ' '
    if (ch === '}') depth = Math.max(0, depth - 1)
  }
  return out
}

/** 書き直した行（before は、その行の前に足す行。漸化式の定義）。置き換えられない行は null */
export function rewriteRow(latex: string, rewritten: string): { before: string[]; row: string } | null {
  if (!rewritten) return null
  const lines = rewritten.split('\n')
  const last = lines.pop() ?? ''
  const top = topLevel(latex)
  // 連立・不等号・集合の条件の行には当てない
  if (/[,;<>]|\\(?:le|ge|leq|geq|ne|neq|mid)(?![a-zA-Z])|\\begin/.test(top)) return null
  const eq = [...top].reduce<number[]>((acc, ch, i) => (ch === '=' ? [...acc, i] : acc), [])
  if (eq.length === 0) return DOTS.test(latex) ? { before: lines, row: last } : null
  if (eq.length > 1) return null
  const lhs = latex.slice(0, eq[0])
  const rhs = latex.slice(eq[0] + 1)
  if (DOTS.test(rhs) && !DOTS.test(lhs)) return { before: lines, row: `${lhs}=${last}` }
  if (DOTS.test(lhs) && !DOTS.test(rhs)) return { before: lines, row: `${last}=${rhs}` }
  return null
}
