// 文と集合の、字の順や記号だけが違う書き方を、latex.ts がもう読む書き方にそろえる（LaTeX → LaTeX。読む形が無ければ、そのまま返す）。
//
// | 書き方 | そろえた形 |
// |---|---|
// | 左肩の量化 {}^\forall x | \forall x |
// | \exists x\in S\text{ s.t. }P | \exists x\in S,\ P |
// | \operatorname{card}(A)・\operatorname{card}A | \#(A) |
// | \{x\in S;P\} | \{x\in S\mid P\} |
// | \{…\}\ni a | a\in\{…\} |
// | 文の中の x=\pm a | (x=a\lor x=-a) |
// | a\equiv b\ (\mathrm{mod}\ 5)・a\equiv b\ (5) | a\equiv b\pmod{5} |
// | {\rm d}x・\mathrm dx・{\bf a} | \mathrm{d}x・\mathbf{a} |
// | \vec{0} | 0（零ベクトル） |
// | \lim a_n・\lim\sup_{n\to\infty} | \lim_{n\to\infty}a_n・\limsup_{n\to\infty} |

const LOGIC = /\\(?:iff|(?:Long)?[Ll]eftrightarrow|(?:Long)?[Rr]ightarrow|implies|forall|exists)(?![A-Za-z])/

/** 開いた波括弧 `\{` の直後から、対応する `\}` までの長さ（`\right` を含めない）。無ければ −1 */
function braceBody(text: string, from: number): number {
  let depth = 1
  const token = /\\[{}]/g
  token.lastIndex = from
  for (let m = token.exec(text); m; m = token.exec(text)) {
    depth += m[0] === '\\{' ? 1 : -1
    if (depth === 0) return m.index - from
  }
  return -1
}

/** 内包の区切りの `;`: 頭が `x\in S` で、同じ深さに `,`・`\mid`・`:` が無いときだけ */
function semicolonSets(latex: string): string {
  let out = ''
  let from = 0
  for (let at = latex.indexOf('\\{'); at >= 0; at = latex.indexOf('\\{', from)) {
    out += latex.slice(from, at + 2)
    from = at + 2
    const size = braceBody(latex, from)
    if (size < 0) break
    const head = /^\s*(?:[A-Za-z]|\\[a-z]+(?![A-Za-z]))\s*\\in(?![A-Za-z])[^;,|:=<>]*(?<!\\);/.exec(latex.slice(from, from + size))
    if (head && !/\\mid|\\colon/.test(head[0])) {
      out += `${head[0].slice(0, -1)}\\mid `
      from += head[0].length
    }
  }
  return out + latex.slice(from)
}

/** 字体の古い書き方と、添字を略した極限 */
function fonts(latex: string): string {
  let out = latex
  if (/\\(?:rm|bf|it)(?![A-Za-z])/.test(out)) out = out.replace(/\{\s*\\(rm|bf|it)(?![A-Za-z])\s*([^{}\\]*)\}/g, (_, f, body) => `\\math${f}{${body.trim()}}`)
  return out
    .replace(/\\mathrm\s+([A-Za-z])/g, '\\mathrm{$1}')
    .replace(/\\(?:vec|overrightarrow)\s*(?:\{\s*0\s*\}|0)/g, ' 0 ')
    .replace(/\\lim\s*\\(sup|inf)(?![A-Za-z])/g, '\\lim$1')
    .replace(/\\(lim|limsup|liminf)(?![A-Za-z])(\s*)(?=[a-zA-Z]\s*_\s*(?:n|\{\s*n\s*\})(?![A-Za-z]))/g, '\\$1_{n\\to\\infty}$2')
}

const GAP = String.raw`(?:\s|~|\\[,;: ]|\\q?quad(?![A-Za-z]))`

/** 合同式の法を、括弧と \mathrm{mod} か、括弧と数だけで書いた形 */
function moduli(latex: string): string {
  return latex
    .replace(new RegExp(String.raw`${GAP}*(?:\\left)?\((?:\s|~)*\\(?:(?:mathrm|operatorname|text|textrm)\s*\{\s*mod\s*\}|bmod(?![A-Za-z])|mod(?![A-Za-z]))${GAP}*([^()]+?)(?:\\right)?\)`, 'g'), '\\pmod{$1}')
    .replace(new RegExp(String.raw`(\\equiv(?![A-Za-z])(?:(?!\\equiv|=|\\pmod).)*?)(?:${GAP}+|(?<=\d))(?:\\left)?\((\d+|[mnpqN])(?:\\right)?\)\s*$`), '$1\\pmod{$2}')
}

export function statementSpellings(latex: string): string {
  let out = fonts(latex)
  if (out.includes('\\equiv')) out = moduli(out)
  if (/\\(?:forall|exists)/.test(out)) {
    out = out
      .replace(/(?:\{\s*\}\s*)?\^\s*(?:\{\s*(\\(?:forall|exists))\s*\}|(\\(?:forall|exists))(?![A-Za-z]))/g, (_, a, b) => `${a ?? b} `)
      .replace(/(\\exists(?![A-Za-z])(?:(?!\\forall|\\exists).)*?)[\s,]*(?:\\[,;: ]\s*)*\\(?:text|mathrm|textrm|mbox|operatorname)\s*\{\s*(?:s\s*\.\s*t\s*\.?|such\s+that)\s*:?\s*\}/g, '$1,\\ ')
  }
  if (out.includes('card')) out = out.replace(/\\(?:operatorname|mathrm|text)\s*\{\s*card\s*\}\s*(?:(?=\\left\s*\(|\()|([A-Z])(?![A-Za-z]))/g, (_, name) => (name ? `\\#(${name})` : '\\#'))
  if (out.includes(';')) out = semicolonSets(out)
  if (out.includes('\\ni')) {
    const m = /^\s*((?:\\left\s*)?\\\{.*\\\})\s*\\ni(?![A-Za-z])\s*([^=<>]+)$/s.exec(out)
    if (m) out = `${m[2]}\\in ${m[1]}`
  }
  if (out.includes('\\pm') && LOGIC.test(out)) {
    out = out.replace(/(?<![A-Za-z0-9_^+\-)}])([a-z])\s*=\s*\\pm\s*(\d+|[a-z](?![A-Za-z])|\\sqrt\s*(?:\d|\{[^{}]*\})|\\frac\s*(?:\d\s*\d|\{[^{}]*\}\s*\{[^{}]*\}))(?=\s*(?:\)|\\right|$|\\[,;: ]|\\(?:iff|(?:Long)?[Ll]eftrightarrow|(?:Long)?[Rr]ightarrow|implies)))/g, (_, x, a) => `(${x}=${a}\\lor ${x}=-${a})`)
  }
  return out
}
