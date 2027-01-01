// 文と集合の、字の順や記号だけが違う書き方を、latex.ts がもう読む書き方にそろえる（LaTeX → LaTeX。読む形が無ければ、そのまま返す）。
//
// | 書き方 | そろえた形 |
// |---|---|
// | 左肩の量化 {}^\forall x | \forall x |
// | \forall n\in\mathbb N\ (n\ge5),\ P・\forall n\ge5,n\in\mathbb N,\ P | \forall n\in\mathbb N,\ n\ge5\Rightarrow P |
// | a\equiv0,1\pmod4・a\equiv0\text{ または }1\pmod4・a\not\equiv2,3\pmod4 | (a\equiv0\pmod4\lor a\equiv1\pmod4)・(\neg(…)\land\neg(…)) |
// | p\equiv\pm1\pmod6 | (p\equiv1\pmod6\lor p\equiv-1\pmod6) |
// | \mathrm{B}(2,3)=…・\operatorname{LCM}・\operatorname{GCD} | \operatorname{beta}(2,3)・\operatorname{lcm}・\gcd |
// | P\therefore Q（∴） | P\Rightarrow Q |
// | 命題の上線 \overline{p\land q}\iff\bar p\lor\bar q | \neg(p\land q)\iff\neg p\lor\neg q |
// | 要素の数 n(A\cup B)=n(A)+n(B)-n(A\cap B) | \#(A\cup B)=\#(A)+\#(B)-\#(A\cap B) |
// | p\text{ が素数ならば }Q・a\text{ と }b\text{ は互いに素} | p\text{ は素数}\Rightarrow Q・\gcd(a,b)=1（whenPhrases.ts） |
// | 英語の性質の文 f\text{ is continuous at }x=0 | 日本語の文（propertyPhrases.ts） |
// | \exists_1x・\not\exists x | \exists!x・\nexists x |
// | \exists x\in S\text{ s.t. }P | \exists x\in S,\ P |
// | \operatorname{card}(A)・\operatorname{card}A | \#(A) |
// | \{x\in S;P\} | \{x\in S\mid P\} |
// | \{…\}\ni a | a\in\{…\} |
// | 文の中の \vec a\perp\vec b | \vec a\cdot\vec b=0 |
// | 文の中の x=\pm a | (x=a\lor x=-a) |
// | a\equiv b\ (\mathrm{mod}\ 5)・a\equiv b\ (5) | a\equiv b\pmod{5} |
// | {\rm d}x・\mathrm dx・{\bf a} | \mathrm{d}x・\mathbf{a} |
// | \vec{0} | 0（零ベクトル） |
// | \lim a_n・\lim\sup_{n\to\infty} | \lim_{n\to\infty}a_n・\limsup_{n\to\infty} |
// | \sum_{i<j}^{n}・\prod_{i\ne j}^n・\sum_{i,j}^n | \sum_{\substack{i,j=1\\i<j}}^{n}・\sum_{i,j=1}^n（1 から始まる） |
// | \begin{cases}x,&x\ge0,\\-x,&x<0.\end{cases} | 値と条件の後ろの , . ; を外す |
// | 場合分けの条件 x\text{ は有理数}・x\text{ is irrational} | x\in\mathbb Q・x\notin\mathbb Q |

import { propertyPhrases } from './propertyPhrases.ts'
import { whenPhrases } from './whenPhrases.ts'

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
    const head = /^\s*(?:[A-Za-z]|\\[a-z]+(?![A-Za-z]))\s*\\in(?![A-Za-z])(?:\\[,;:! ]|[^;,|:=<>])*?(?<!\\);/.exec(latex.slice(from, from + size))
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
    // 空白だけで区切った \forall n\in\mathbb Z\ a\equiv b は、範囲の後ろに区切りを入れる（合同式の始まりが分かるように）
    .replace(/(\\(?:forall|exists)(?![A-Za-z])(?:(?!\\(?:forall|exists|equiv))[^,()])*?\\in\s*\\mathbb\s*(?:\{\s*[A-Z]\s*\}|[A-Z])(?:\s*[_^]\s*(?:\{[^{}]*\}|[\d+*]))*)\s*(?:\\[;: ]|\\q?quad(?![A-Za-z]))\s*(?!\\(?:forall|exists|setminus|cap|cup)|\()/g, '$1,\\ ')
    .replace(new RegExp(String.raw`${GAP}*(?:\\left)?\((?:\s|~)*\\(?:(?:mathrm|operatorname|text|textrm)\s*\{\s*mod\s*\}|bmod(?![A-Za-z])|mod(?![A-Za-z]))${GAP}*([^()]+?)(?:\\right)?\)`, 'g'), '\\pmod{$1}')
    .replace(new RegExp(String.raw`(\\equiv(?![A-Za-z])(?:(?!\\equiv|=|\\pmod).)*?)(?:${GAP}+|(?<=\d))(?:\\left)?\((\d+|[mnpqN])(?:\\right)?\)\s*$`), '$1\\pmod{$2}')
}

const SPACE = String.raw`(?:\s|~|\\[,;: ]|\\q?quad(?![A-Za-z]))*`
const KINDS: [RegExp, string][] = [
  [/^(?:が|は|:)?\s*無理数(?:のとき|である|の時)?$|^(?:is\s+)?(?:an\s+)?irrational(?:\s+number)?$/, '\\notin\\mathbb Q '],
  [/^(?:が|は|:)?\s*有理数(?:のとき|である|の時)?$|^(?:is\s+)?(?:a\s+)?rational(?:\s+number)?$/, '\\in\\mathbb Q '],
  [/^(?:が|は|:)?\s*整数(?:のとき|である|の時)?$|^(?:is\s+)?(?:an\s+)?integer$/, '\\in\\mathbb Z '],
]

/** 場合分けの、値と条件の後ろの句読点と、数の種類を言葉で書いた条件 */
function piecewise(latex: string): string {
  return latex.replace(/\\begin\s*\{([dr]?cases)\}((?:(?!\\(?:begin|end)\s*\{[dr]?cases\})[\s\S])*)\\end\s*\{\1\}/g, (_, env: string, body: string) => {
    const words = body.replace(/\\(?:text|textrm|mathrm|mbox)\s*\{([^{}]*)\}/g, (whole, inner: string) => KINDS.find(([words]) => words.test(inner.trim()))?.[1] ?? whole)
    const plain = words.replace(new RegExp(`(?<!\\\\)[,.;]${SPACE}(?=&|\\\\\\\\|$)`, 'g'), ' ')
    return `\\begin{${env}}${plain}\\end{${env}}`
  })
}

/** 下に添字の大小だけを書いた 2 つの添字の Σ・Π */
function pairsBelow(latex: string): string {
  return latex.replace(
    /\\(sum|prod)((?:\s*\\(?:no)?limits)?)\s*_\s*\{\s*([a-z])\s*(<|>|,|\\(?:lt|gt|le|leq|leqq|leqslant|ge|geq|geqq|geqslant|ne|neq)(?![A-Za-z]))\s*([a-z])\s*\}(?=\s*\^)/g,
    (whole, op, limits, i, sign, j) => (i === j ? whole : `\\${op}${limits}_{${sign === ',' ? `${i},${j}=1` : `\\substack{${i},${j}=1\\\\${i}${sign} ${j}}`}}`),
  )
}

/** 変数の範囲と条件を分けて書いた ∀ の頭。教科書では「条件を満たすどの n でも」（「かつ」と読むと、n = 1 で偽になってしまう） */
const MEMBER = String.raw`\\in(?![A-Za-z])\s*\\mathbb\s*(?:\{\s*[NZQRP]\s*\}|[NZQRP])(?:\s*(?:\^|_)\s*(?:\{[^{}]*\}|\\ast|[+*\d]))?`
const BOUND = String.raw`(?:<|>|\\(?:lt|gt|le|leq|leqq|leqslant|ge|geq|geqq|geqslant|ne|neq)(?![A-Za-z]))\s*-?(?:\d+(?:\.\d+)?|[a-z](?![A-Za-z]))`
const OPEN = String.raw`(?:\\left\s*)?\(\s*`
const CLOSE = String.raw`\s*(?:\\right\s*)?\)`
const HEADS: RegExp[] = [
  // \forall n\in\mathbb N\ (n\ge5),\ P
  new RegExp(String.raw`^(\s*\\forall\s*([a-z])\s*(?<set>${MEMBER}))${SPACE},?${SPACE}${OPEN}(?<cond>\2\s*${BOUND})${CLOSE}${SPACE}[,:]${SPACE}(?<rest>.+)$`, 's'),
  // \forall n\ge5\ (n\in\mathbb N),\ P・\forall n\ge5,n\in\mathbb N,\ P
  new RegExp(String.raw`^(\s*\\forall\s*([a-z])\s*(?<bound>${BOUND}))${SPACE},?${SPACE}(?:${OPEN}\2\s*(?<set>${MEMBER})${CLOSE}|\2\s*(?<set2>${MEMBER}))${SPACE}[,:]${SPACE}(?<rest>.+)$`, 's'),
]

function conditionHeads(latex: string): string {
  for (const head of HEADS) {
    const m = head.exec(latex)
    if (!m?.groups) continue
    const { set, set2, cond, bound, rest } = m.groups
    // 中に矢印のある文は、括弧でくくって、条件の後ろにまとめる
    const body = LOGIC.test(rest) ? `(${rest})` : rest
    return `\\forall ${m[2]}${set ?? set2},\\ ${cond ?? `${m[2]}${bound}`}\\Rightarrow ${body}`
  }
  return latex
}

/** 余りを並べた合同式 a\equiv0,1\pmod4。右辺は数か 1 文字だけ */
function residueLists(latex: string): string {
  const OR = String.raw`\s*(?:,|\\lor(?![A-Za-z])|(?:\\[,;: ]|~|\s)*\\(?:text|textrm|mathrm|mbox)\s*\{\s*(?:or|または|か)\s*\})(?:\\[,;: ]|~|\s)*`
  const ONE = String.raw`-?(?:\d+|[a-z](?![A-Za-z]))`
  const STOP = String.raw`\\(?:equiv|not|pmod|land|lor|iff|implies|forall|exists|in|text|quad|qquad|Rightarrow|Leftrightarrow|rightarrow|neg)(?![A-Za-z])|\\[,;: ]|,|;`
  return latex.replace(
    new RegExp(String.raw`(?<![\\A-Za-z])((?!\s|${STOP})(?:(?!${STOP}).)+?)\s*(\\not\s*)?\\equiv\s*(${ONE}(?:${OR}${ONE})+)\s*(\\pmod\s*(?:\{[^{}]*\}|\d|[a-z]))`, 'g'),
    (_, side: string, not: string | undefined, list: string, mod: string) => {
      // 左辺より外で開いた括弧は、そのまま外に
      let depth = 0
      let from = 0
      for (let i = side.length - 1; i >= 0 && from === 0; i--) {
        if (side[i] === ')') depth++
        if (side[i] === '(' && --depth < 0) from = i + 1
      }
      const each = list.split(new RegExp(OR)).map((b) => `${side.slice(from).trim()}\\equiv ${b}${mod}`)
      return `${side.slice(0, from)}(${not ? each.map((e) => `\\neg(${e})`).join('\\land ') : each.join('\\lor ')})`
    },
  )
}

/** 命題 p・q・r・s だけの論理式の上線 `\overline{p\land q}`・`\bar p` は否定 */
function negatedPropositions(latex: string): string {
  const rest = latex.replace(/\\(?:overline|bar|land|lor|wedge|vee|lnot|neg|Rightarrow|Leftrightarrow|implies|iff|equiv|left|right|quad|qquad)(?![A-Za-z])|\\[,;:! ]/g, ' ')
  if (!/^[pqrs(){}\s]+$/.test(rest) || !/\\(?:land|lor|wedge|vee|Rightarrow|Leftrightarrow|implies|iff)(?![A-Za-z])/.test(latex)) return latex
  let out = latex.replace(/\\(?:overline|bar)\s*(?:\{\s*([pqrs])\s*\}|([pqrs])(?![A-Za-z]))/g, (_, a, b) => `\\neg ${a ?? b}`)
  // 内側から 1 つずつ（入れ子の上線）
  for (let before = ''; before !== out; ) {
    before = out
    out = out.replace(/\\(?:overline|bar)\s*\{([^{}]*)\}/g, '\\neg($1)')
  }
  return out
}

/** 集合の要素の数 `n(A\cup B)=n(A)+n(B)-n(A\cap B)`: 集合の演算が 1 つはあり、n( ) のほかは数と + − = だけの行 */
function countsOfSets(latex: string): string {
  const call = /(?<![A-Za-z\\])n\s*(?:\\left\s*)?\(((?:\s|[A-Z]|\\(?:cup|cap|setminus|times)(?![A-Za-z]))+)(?:\\right\s*)?\)/g
  const calls = [...latex.matchAll(call)]
  if (calls.length < 2 || !calls.some((m) => /\\(?:cup|cap|setminus|times)/.test(m[1])) || !/^(?:[\d+\-=<>\s]|\\(?:le|ge|leq|geq)(?![A-Za-z])|\\[,;:! ])+$/.test(latex.replace(call, ''))) return latex
  return latex.replace(call, (_, inner) => `\\#(${inner})`)
}

export function statementSpellings(latex: string): string {
  let out = propertyPhrases(whenPhrases(fonts(latex)))
  if (/\\(?:overline|bar)(?![A-Za-z])/.test(out)) out = negatedPropositions(out)
  if (/(?<![A-Za-z\\])n\s*(?:\\left\s*)?\(/.test(out) && /\\(?:cup|cap|setminus|times)/.test(out)) out = countsOfSets(out)
  // P\therefore Q は P\Rightarrow Q。行の頭の「ゆえに」は落とす
  if (/\\therefore(?![A-Za-z])|∴/.test(out)) out = out.replace(/^\s*(?:\\therefore(?![A-Za-z])|∴)\s*/, '').replace(/(?:\\[,;:! ]|\\q?quad(?![A-Za-z])|,|\s)*(?:\\therefore(?![A-Za-z])|∴)/g, '\\Rightarrow ')
  // a_n\longrightarrow1\quad\text{as }n\to\infty は a_n\to1\ (n\to\infty)（\overset・\underset・\xrightarrow の付いた矢印はそのまま）
  if (out.includes('\\longrightarrow') && !/\\(?:overset|underset|stackrel|xrightarrow)(?![A-Za-z])/.test(out)) out = out.replace(/\\longrightarrow(?![A-Za-z])/g, '\\to ')
  out = out.replace(/(\\to(?![A-Za-z])(?:(?!\\to(?![A-Za-z])).)+?)(?:\\[,;:! ]|\\q?quad(?![A-Za-z])|~|,|\s)*\\(?:text|mathrm|textrm)\s*\{\s*as\s*\}\s*(?:\\[,;:! ]\s*)*(n\s*\\to\s*\\infty)\s*$/, '$1\\ ($2)')
  if (out.includes('\\equiv')) out = residueLists(moduli(out))
  if (out.includes('\\forall')) out = conditionHeads(out)
  // p\equiv\pm1\pmod6 は、どちらかに合同
  if (/\\equiv\s*\\pm/.test(out)) {
    out = out.replace(/(?<![\\A-Za-z0-9^_+\-{}])([a-z0-9][A-Za-z0-9^_+\-{}]*)\s*\\equiv\s*\\pm\s*(\d+|[a-z](?![A-Za-z]))\s*(\\pmod\s*(?:\{[^{}]*\}|\d))/g, '($1\\equiv $2$3\\lor $1\\equiv-$2$3)')
  }
  // 大文字の最大公約数・最小公倍数。式の中の立体の B(p, q) はベータ関数（1 行に点だけなら、点 B の座標のまま）
  out = out.replace(/\\(?:operatorname|mathrm|text)\s*\{\s*(?:(L)\.?C\.?M|G\.?C\.?[DM])\.?\s*\}/g, (_, l) => (l ? '\\operatorname{lcm}' : '\\gcd'))
  if (out.includes('=')) out = out.replace(/\\(?:operatorname|mathrm)\s*(?:\{\s*B\s*\}|B)\s*(?=(?:\\left\s*)?\([^(),]+,[^(),]+\))/g, '\\operatorname{beta}')
  if (/\\(?:sum|prod)/.test(out)) out = pairsBelow(out)
  if (out.includes('cases}')) out = piecewise(out)
  out = out.replace(/\\exists\s*_\s*(?:\{\s*1\s*\}|1)/g, '\\exists!').replace(/\\not\s*\\exists(?![A-Za-z])/g, '\\nexists ')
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
  // 文の中の \vec a\perp\vec b は、内積が 0
  if (out.includes('\\perp') && LOGIC.test(out)) {
    const bold = String.raw`\\(?:vec|mathbf|boldsymbol|bm)\s*(?:\{\s*[a-z]\s*\}|[a-z](?![A-Za-z]))`
    out = out.replace(new RegExp(`(?<![0-9_^+\\-)}]|(?<!\\\\[A-Za-z]*)[A-Za-z])(${bold})\\s*\\\\perp\\s*(${bold})(?!\\s*[_^+\\-(\\\\][a-z0-9])`, 'g'), '$1\\cdot $2=0')
  }
  if (out.includes('\\pm') && LOGIC.test(out)) {
    out = out.replace(/(?<![A-Za-z0-9_^+\-)}])([a-z])\s*=\s*\\pm\s*(\d+|[a-z](?![A-Za-z])|\\sqrt\s*(?:\d|\{[^{}]*\})|\\frac\s*(?:\d\s*\d|\{[^{}]*\}\s*\{[^{}]*\}))(?=\s*(?:\)|\\right|$|\\[,;: ]|\\(?:iff|(?:Long)?[Ll]eftrightarrow|(?:Long)?[Rr]ightarrow|implies)))/g, (_, x, a) => `(${x}=${a}\\lor ${x}=-${a})`)
  }
  return out
}
