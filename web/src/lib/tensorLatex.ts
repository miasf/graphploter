/**
 * テンソルの書き方のうち、今までの変換では読めない所をそろえる（計算エンジンの core/src/tensors.rs）。
 *
 * `\operatorname{einsum}("ij,jk\to ik",A,B)`: 数式の欄で -> を打つと \to になり、「lim の下に…」の誤りになっていた。1 つ目の引数の
 * 番号の付け方を、引用符つきの `"ij,jk->ik"` に直す（`\text{ij,jk->ik}`・引用符なしも同じ）
 */
export function tensorNotation(latex: string): string {
  if (!latex.includes('einsum')) return latex
  const head = /\\(?:operatorname|mathrm|text)\s*\{\s*einsum\s*\}(?:\s|\\[,;:! ])*(\\left)?\s*\(/g
  let out = ''
  let at = 0
  for (let m = head.exec(latex); m; m = head.exec(latex)) {
    const rule = indexRule(latex.slice(head.lastIndex))
    if (!rule) continue
    out += latex.slice(at, m.index) + `\\operatorname{einsum}${m[1] ?? ''}("${rule.text}"`
    at = head.lastIndex + rule.length
  }
  return out + latex.slice(at)
}

/** 引数の並びの頭にある番号の付け方と、その長さ。番号の付け方と読めなければ null */
function indexRule(rest: string): { text: string; length: number } | null {
  // 飾り（空白・引用符・\text{…}・波括弧）
  const dress = String.raw`(?:\s|\\[,;:! ]|\\(?:text|mathrm)\s*(?=\{)|[{}"“”]|'')*`
  const plain = (s: string) => s.replace(/\\(?:text|mathrm)|\\[,;:! ]|[^A-Za-z,]/g, '')
  const arrow = new RegExp(String.raw`^((?:${dress}[A-Za-z,])+${dress})(?:->|-\s*>|→|\\to(?![A-Za-z])|\\rightarrow(?![A-Za-z]))((?:${dress}[A-Za-z])*${dress})(?=,|\)|\\right)`).exec(rest)
  if (arrow) return { text: `${plain(arrow[1])}->${plain(arrow[2])}`, length: arrow[0].length }
  // 矢印の無い形は、引用符があるときだけ
  const quoted = /^(?:\s|\\text\s*\{)*["“]([A-Za-z,\s]+)["”](?:\s|\})*(?=,|\)|\\right)/.exec(rest)
  return quoted ? { text: plain(quoted[1]), length: quoted[0].length } : null
}
