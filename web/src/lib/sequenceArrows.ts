/**
 * 文の中の、略して書いた極限と級数を、もう読める書き方に（LaTeX → LaTeX）。
 *
 * | 書き方 | 読み |
 * |---|---|
 * | `a_n\to\alpha,\ b_n\to\beta\Rightarrow a_n+b_n\to\alpha+\beta`（`(n\to\infty)` はあってもなくても） | `\lim_{n\to\infty}a_n=\alpha,\ …\Rightarrow\lim_{n\to\infty}(a_n+b_n)=\alpha+\beta` |
 * | `0\le\frac{n!}{n^n}\le\frac1n\to0` | `0\le\frac{n!}{n^n}\le\frac1n\land\lim_{n\to\infty}\frac1n=0` |
 * | `f_n\rightrightarrows f\Rightarrow f_n\to f` | `f_n\text{ は }f\text{ に一様収束}\Rightarrow f_n\text{ は }f\text{ に各点収束}` |
 * | `\sum\frac1{n^2}<\infty`・`\sum a_n\text{ は収束}` | `\sum_{n=1}^{\infty}…` |
 * | `\sum_{n=1}^\infty a_n\text{ が収束}\Rightarrow…` の `\sum^\infty` でない `\sum_{n}` | そのまま |
 *
 * 矢印 1 つだけの行 `a_n\to\alpha` は、今までの読みのまま
 */

const LOGIC = /\\(?:iff|(?:Long)?[Ll]eftrightarrow|(?:Long)?Rightarrow|implies|land|wedge|lor|vee)(?![A-Za-z])/
const ARROW = /\\(?:to|rightarrow|longrightarrow)(?![A-Za-z])/
const SPACE = String.raw`(?:\\[,;:! ]|\\q?quad(?![A-Za-z])|~|\s)*`

/** 深さ 0 の所だけを見て、区切り（コンマと論理の記号）で分ける。区切りも返す */
function pieces(latex: string): { text: string; cut: string }[] {
  const out: { text: string; cut: string }[] = []
  let depth = 0
  let from = 0
  const token = /\\(?:[A-Za-z]+|.)|[^\\]/gs
  for (let m = token.exec(latex); m; m = token.exec(latex)) {
    const t = m[0]
    if ('({['.includes(t) || t === '\\{') depth++
    else if (')}]'.includes(t) || t === '\\}') depth--
    else if (depth === 0 && (t === ',' || LOGIC.test(t))) {
      out.push({ text: latex.slice(from, m.index), cut: t })
      from = m.index + t.length
    }
  }
  out.push({ text: latex.slice(from), cut: '' })
  return out
}

/** 深さ 0 での位置 */
function at(text: string, sign: RegExp): { index: number; size: number }[] {
  const out: { index: number; size: number }[] = []
  let depth = 0
  const token = /\\(?:[A-Za-z]+|.)|[^\\]/gs
  for (let m = token.exec(text); m; m = token.exec(text)) {
    const t = m[0]
    if ('({['.includes(t) || t === '\\{') depth++
    else if (')}]'.includes(t) || t === '\\}') depth--
    else if (depth === 0 && sign.test(t)) out.push({ index: m.index, size: t.length })
  }
  return out
}

/** 番号の文字: 添字 a_n・a_{n+1} か、式の中の n */
function indexOf(text: string): string | null {
  const sub = /_\s*(?:\{\s*(?:\d\s*)?([i-n])(?![A-Za-z])[^{},]*\}|([i-n])(?![A-Za-z]))/.exec(text)
  if (sub) return sub[1] ?? sub[2]
  return /(?<![A-Za-z\\])n(?![A-Za-z])/.test(text.replace(/\\[A-Za-z]+/g, ' ')) ? 'n' : null
}

const trim = (t: string) => t.replace(new RegExp(`^${SPACE}|${SPACE}$`, 'g'), '')

/** 矢印の付いた部分 1 つ。矢印が無ければ、そのまま。読めなければ null */
function limitPart(text: string): string | null {
  // 後ろの (n\to\infty)
  const body = trim(text).replace(new RegExp(String.raw`${SPACE}(?:\\left\s*)?\(\s*[i-n]\s*\\to\s*\\infty\s*(?:\\right\s*)?\)$`), '')
  if (/\\lim(?![A-Za-z])|\\(?:limsup|liminf|varlimsup|varliminf)(?![A-Za-z])/.test(body)) return text
  const uniform = at(body, /^\\rightrightarrows$/)
  const arrows = at(body, new RegExp(`^${ARROW.source}$`))
  if (uniform.length + arrows.length === 0) return text
  if (uniform.length + arrows.length > 1) return null
  const k = uniform[0] ?? arrows[0]
  const left = trim(body.slice(0, k.index))
  const right = trim(body.slice(k.index + k.size))
  if (left === '' || right === '') return null
  // 関数の列 f_n → f
  const list = /^[fghuF-H]\s*_\s*(?:\{\s*[i-n]\s*\}|[i-n])(?:\s*\(\s*x\s*\))?$/.test(left)
  if (list && (uniform.length > 0 || /^(?:[fghuF-H]|0)(?:\s*\(\s*x\s*\))?$/.test(right))) return `${left}\\text{ は }${right}\\text{ に${uniform.length > 0 ? '一様' : '各点'}収束}`
  if (uniform.length > 0) return null
  const n = indexOf(left)
  if (n === null) return null
  const signs = at(left, /^(?:[<>]|\\(?:le|ge|leq|geq|leqq|geqq|leqslant|geqslant|lt|gt))$/)
  if (signs.length === 0) return `\\lim_{${n}\\to\\infty}\\left(${left}\\right)=${right}`
  const last = signs[signs.length - 1]
  return `${left}\\land\\lim_{${n}\\to\\infty}\\left(${trim(left.slice(last.index + last.size))}\\right)=${right}`
}

/** 範囲を書かない \sum の、番号の範囲 */
function bareSums(latex: string): string {
  return latex.replace(/\\sum(?![A-Za-z])(?:\s*\\(?:no)?limits)?(?!\s*[_^])/g, (whole, from: number) => {
    const rest = latex.slice(from + whole.length)
    const n = indexOf(rest.split(/[<>=]|\\(?:text|infty|Rightarrow|iff|implies|le|ge|Leftrightarrow)(?![A-Za-z])/)[0])
    return n === null ? whole : `\\sum_{${n}=1}^{\\infty}`
  })
}

export function sequenceArrows(latex: string): string {
  // a_n\not\to\alpha は、a_n\to\alpha の否定
  let out = latex.replace(/((?:^|,|\()\s*)([a-z]_(?:\{[a-z]\}|[a-z]))\s*(?:\\not\s*\\(?:to|rightarrow)|\\nrightarrow)(?![A-Za-z])\s*(-?(?:\d+|[a-z](?![A-Za-z])|\\[a-z]+(?![A-Za-z])))/g, '$1\\neg(\\lim_{n\\to\\infty}$2=$3)')
  // 収束の文の中だけ（\sum だけの定義の行は、今までの読みのまま）
  if (/\\sum(?![A-Za-z])(?:\s*\\(?:no)?limits)?(?!\s*[_^])/.test(out) && /\\infty|収束|発散|converge|diverge/.test(out)) out = bareSums(out)
  if (!ARROW.test(out) && !out.includes('\\rightrightarrows')) return out
  if (/\\(?:colon|mapsto|xrightarrow|overset|underset|stackrel|forall|exists)(?![A-Za-z])|:/.test(out)) return out
  if (/unif|\\text\s*\{[^{}]*(?:一様|各点)/.test(out)) return out
  const logic = LOGIC.test(out)
  const all = pieces(out)
  const chained = all.length === 1 && at(out, /^(?:[<>]|\\(?:le|ge|leq|geq|leqq|geqq|leqslant|geqslant|lt|gt))$/).length > 0 && at(out, new RegExp(`^${ARROW.source}$`)).length === 1
  if (!logic && !chained) return out
  const read = all.map((p) => limitPart(p.text))
  if (read.some((r) => r === null)) return out
  return read.map((r, k) => `${r}${all[k].cut === '' ? '' : all[k].cut === ',' ? ',' : `${all[k].cut} `}`).join('')
}
