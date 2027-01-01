/**
 * 等式・不等式の後ろに丸括弧で書いた番号の範囲を、前に置いた ∀ に。
 *
 * | 書き方 | 読み |
 * |---|---|
 * | `\sum_{k=1}^nk=\frac{n(n+1)}2\quad(n=1,2,\dots)`・`(n\in\mathbb N)` | `\forall n\in\mathbb N,\ \sum_{k=1}^nk=\frac{n(n+1)}2` |
 * | `(1+x)^n\ge1+nx\ (x\ge-1,\ n\in\mathbb N)`・`(\forall x\ge-1,\ \forall n\in\mathbb N)` | `\forall x\ge-1,\ \forall n\in\mathbb N,\ (1+x)^n\ge1+nx` |
 *
 * 番号（i〜n・N）が自然数・整数を動く範囲を 1 つも含まない括弧 `x^2\ge0\ (x\in\mathbb R)` は、図の範囲なのでそのまま。
 * `a_n=\frac1n\ (n\in\mathbb N)`・`a_{n+1}=2a_n\ (n\in\mathbb N)` のような定義と漸化式も、そのまま
 */

const GAP = String.raw`(?:\\[,;:! ]|\\q?quad(?![A-Za-z])|~|,|\s)*`
const INDEX = String.raw`[i-nN](?:\s*,\s*[i-nN])*`
const WHOLE = String.raw`(?:\\mathbb\s*(?:\{\s*[NZ]\s*\}|[NZ])|\\(?:N|Z)(?![A-Za-z]))(?:\s*[_^]\s*(?:\{[^{}]*\}|\+|\*|\\ast(?![A-Za-z])|\w))*`

/** 括弧の外のコンマで分ける */
function items(text: string): string[] {
  const out = ['']
  let depth = 0
  for (const c of text) {
    if ('({['.includes(c)) depth++
    if (')}]'.includes(c)) depth--
    if (c === ',' && depth === 0) out.push('')
    else out[out.length - 1] += c
  }
  return out.map((t) => t.trim())
}

/** 終わりの丸括弧の中身と、その前 */
function split(latex: string): [string, string] | null {
  const end = /(?:\\right\s*)?\)\s*[.。]?\s*$/.exec(latex)
  if (end === null) return null
  let depth = 0
  for (let k = end.index - 1; k >= 0; k--) {
    if (latex[k] === ')') depth++
    if (latex[k] !== '(') continue
    if (depth-- > 0) continue
    return [latex.slice(0, k).replace(/\\left\s*$/, ''), latex.slice(k + 1, end.index)]
  }
  return null
}

/** `n=1,2,\dots`・`n=0,1,2,\ldots` の始まり。`k=1,\dots,n` の終わりも */
function listed(text: string): string | null {
  const m = new RegExp(String.raw`^([i-nN])\s*=\s*(\d+)\s*,\s*(?:(\d+)\s*,\s*)?(?:(\d+)\s*,\s*)?\\(?:l|c)?dots[cbmio]?(?![A-Za-z])(?:\s*,\s*([^,=<>\\]+))?$`).exec(text.replace(/\\[,;! ]/g, ' ').trim())
  if (m === null) return null
  const from = Number(m[2])
  if ([m[3], m[4]].some((t, k) => t !== undefined && Number(t) !== from + k + 1)) return null
  const last = m[5]?.trim()
  return last === undefined ? `\\forall ${m[1]}\\in\\mathbb{Z}_{\\ge ${from}}` : `\\forall ${m[1]}\\in\\{${from},\\ldots,${last}\\}`
}

/** 前に ∀n を書き、残りの文字の範囲を後ろに書いた `\forall n\in\mathbb N\ (1+x)^n\ge1+nx\ (x\ge-1)` */
function afterForall(latex: string): string | null {
  const head = new RegExp(String.raw`^\s*(\\forall\s*${INDEX}\s*\\in\s*${WHOLE})((?:\\[,;:! ]|\\q?quad(?![A-Za-z])|~|,|\s)+)`).exec(latex)
  const parts = head === null ? null : split(latex)
  if (head === null || parts === null) return null
  const inside = parts[1].replace(/^(?:\\[,;! ]|\s)+|(?:\\[,;! ]|\s)+$/g, '')
  const gap = new RegExp(`${GAP}$`).exec(parts[0])
  const body = parts[0].slice(head[0].length, gap?.index ?? parts[0].length).trim()
  const one = /^([a-z])\s*(?:\\(?:[lg]eq?|neq?|[lg]t)(?![A-Za-z])|[<>])\s*-?[\d.]+$/.exec(inside)
  if (one === null || gap === null || gap[0] === '' || /\\(?:forall|exists|Rightarrow|implies|iff|lim|text)(?![A-Za-z])/.test(body) || !/[=<>]|\\[lg]eq?(?![A-Za-z])/.test(body) || !new RegExp(`(?<![A-Za-z\\\\])${one[1]}(?![A-Za-z])`).test(body)) return null
  return `${head[1]},\\ \\forall ${inside},\\ ${body}`
}

export function trailingRange(latex: string): string {
  if (!/\)\s*[.。]?\s*$/.test(latex) || !/\\(?:mathbb|N|Z|l?dots|cdots)(?![a-z])/.test(latex)) return latex
  const moved = afterForall(latex)
  if (moved !== null) return moved
  const parts = split(latex)
  if (parts === null) return latex
  const inside = parts[1]
  const gap = new RegExp(`${GAP}$`).exec(parts[0])
  const body = parts[0].slice(0, gap?.index ?? parts[0].length).trim()
  // 引数の括弧 f(n)・積 2(n+1) と区別する: 前に空白か区切りがある
  if (gap === null || gap[0] === '' || !/[=<>]|\\(?:[lg]eq?|neq?|mid|equiv)(?![A-Za-z])/.test(body)) return latex
  if (/\\(?:forall|exists|nexists|lim|to|text|mapsto|Rightarrow|implies|iff|Leftrightarrow|colon|mathbb)(?![A-Za-z])|[:;]/.test(body)) return latex
  // 定義・漸化式
  if (/^\s*[A-Za-z](?:\s*_\s*(?:\{[^{}]*\}|\w))?\s*(?:\((?:[^()]*)\))?\s*=/.test(body) || (/=/.test(body) && /_\s*\{\s*[i-nN]\s*[+-]/.test(body))) return latex
  const list = listed(inside)
  if (list !== null) return `${list},\\ ${body}`
  const range = /^(?:\\forall(?![A-Za-z])\s*)?((?:[A-Za-z]|\\[a-z]+)(?:_\w)?\s*(?:\\in(?![A-Za-z])|\\(?:[lg]eq?|neq?)(?![A-Za-z])|[<>]).+)$/s
  // 条件と並べた n=1,2,\dots は、1 つの範囲に
  const whole = inside.replace(/([i-nN])\s*=\s*(\d+)(?:\s*(?:\\[,;! ])*\s*,\s*(?:\\[,;! ])*\s*\d+)+\s*,\s*(?:\\[,;! ])*\s*\\(?:l|c)?dots[cbmio]?(?![A-Za-z])/g, '$1\\in\\mathbb{Z}_{\\ge $2}')
  const all = items(whole.replace(/^(?:\\[,;! ]|\s)+/, ''))
  // n,m\in\mathbb N の n は、次の範囲と同じ
  const heads: string[] = []
  let waiting: string[] = []
  for (const raw of all) {
    const t = raw.replace(/^(?:\\[,;! ]|\s)+|(?:\\[,;! ]|\s)+$/g, '')
    if (/^(?:\\forall\s*)?[A-Za-z]$/.test(t)) {
      waiting.push(t.replace(/^\\forall\s*/, ''))
      continue
    }
    const m = range.exec(t)
    if (m === null) return latex
    heads.push(`\\forall ${[...waiting, m[1]].join(',')}`)
    waiting = []
  }
  if (waiting.length > 0 || !heads.some((h) => new RegExp(String.raw`^\\forall ${INDEX}\s*\\in\s*${WHOLE}\s*$`).test(h))) return latex
  return `${heads.join(',\\ ')},\\ ${body}`
}
