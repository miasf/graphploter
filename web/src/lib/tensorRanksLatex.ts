/**
 * テンソルの階数の書き方を、計算エンジンの名前に（core の `tensors/ranks/`）。今までの読みでは誤りになる形だけを受ける:
 *
 * | 書き方 | 計算エンジンの名前 |
 * |---|---|
 * | `\operatorname{rank}_{\mathbb R}`・`\operatorname{rank}_{\mathbb C}` | `{rankreal}`・`{rankcomplex}` |
 * | `\underline{\operatorname{rank}}`・`\underline{\operatorname{rank}}_{\mathbb C}` | `{borderrank}`・`{borderrankcomplex}` |
 * | `\min\{r\in\mathbb N\mid\exists a_i,\dots,\ T=\sum_{i=1}^{r}a_i\otimes b_i\otimes c_i\}` | `{leastterms…}(T,(2,2,2),a,b,c)` |
 */
const RANK = '\\\\(?:operatorname|mathrm|text|textrm)\\s*\\{\\s*rank\\s*\\}'
const FIELD = '\\s*_\\s*(?:\\{\\s*\\\\mathbb\\s*(?:\\{\\s*([RC])\\s*\\}|([RC]))\\s*\\}|\\\\mathbb\\s*(?:\\{\\s*([RC])\\s*\\}|([RC])))'
const BORDER = new RegExp(`\\\\underline\\s*\\{\\s*${RANK}\\s*\\}(?:${FIELD})?`, 'g')
const OVER = new RegExp(`${RANK}${FIELD}`, 'g')

const field = (letters: (string | undefined)[]) => ({ R: 'real', C: 'complex' })[letters.find((l) => l !== undefined) ?? ''] ?? ''

/** 階数の名前を書き直した LaTeX（無ければ、そのまま） */
export function tensorRankNames(latex: string): string {
  if (latex.includes('\\otimes') && latex.includes('\\min')) latex = leastTermSets(latex)
  if (!/rank\s*\}/.test(latex)) return latex
  return latex
    .replace(BORDER, (_, a, b, c, d) => `\\operatorname{borderrank${field([a, b, c, d])}}`)
    .replace(OVER, (_, a, b, c, d) => `\\operatorname{rank${field([a, b, c, d])}}`)
}

/** 波括弧 `\{` に対応する `\}` の後ろの場所（無ければ -1） */
function closing(latex: string, open: number): number {
  let depth = 0
  for (let k = open; k < latex.length; k++) {
    if (latex.startsWith('\\{', k) || latex.startsWith('\\lbrace', k)) depth++
    else if (latex.startsWith('\\}', k) || latex.startsWith('\\rbrace', k)) {
      depth--
      if (depth === 0) return k + (latex[k + 1] === '}' ? 2 : 7)
    }
    if (latex[k] === '\\') k++
  }
  return -1
}

const LETTER = '(?:\\\\[a-zA-Z]+|[a-zA-Z])'

/**
 * CP 階数の定義の式 `\min\{r\in\mathbb N\mid\exists a_i,b_i,c_i\in\mathbb R^2,\ T=\sum_{i=1}^{r}a_i\otimes b_i\otimes c_i\}` の中身を、
 * `\operatorname{leastterms…}(T,(2,2,2),a,b,c)` に。ベクトルが 1 度ずつ出てくる和で、∃ の付いた名前が右辺のベクトルとちょうど同じときだけ
 * （どれかが違えば null。形と動く所が合うかは core が見る）。∃ の中は、`a_i`・`a_1,\dots,a_r` のどちらでも
 */
function leastTerms(inside: string): string | null {
  const s = inside
    .replace(/\\(?:left|right|big|Big|bigl|bigr|quad|qquad|displaystyle)(?![a-zA-Z])/g, '')
    .replace(/\\[,;:! ]|~|\s+(?![a-zA-Z])/g, '')
    .replace(/(^|[^a-zA-Z])\s+/g, '$1')
    .replace(/\\text\{(?:s\.t\.|suchthat)\}/g, ',')
    .replace(/\\(?:lvert|vert|middle\|)/g, '\\mid')
    .replace(/_\{([a-zA-Z0-9])\}/g, '_$1')
    .replace(/\\mathbb\{([A-Z])\}/g, '\\mathbb $1')
    .replace(/\\mathbb([A-Z])/g, '\\mathbb $1')
  const head = new RegExp(`^(${LETTER})(?:\\\\in\\\\mathbb N)?(?:\\\\mid ?|\\||:|\\\\colon ?)(.*)$`).exec(s)
  if (!head) return null
  const [, r, rest] = head
  // 最後の等式 T=\sum_{i=1}^{r}a_i\otimes b_i\otimes c_i
  const sum = new RegExp(`^(.*?[,:]|)([^,:=]+)=\\\\sum\\\\?(?:limits)?_\\{(${LETTER})=1\\}\\^(?:\\{(${LETTER})\\}|(${LETTER})) ?(.*)$`).exec(rest)
  if (!sum || (sum[4] ?? sum[5]) !== r) return null
  const [, before, whole, i, , , body] = sum
  const names: string[] = []
  for (const part of body.split(/\\otimes ?/)) {
    const f = new RegExp(`^(${LETTER})_(${LETTER})$`).exec(part.trim())
    if (!f || f[2] !== i || names.includes(f[1])) return null
    names.push(f[1])
  }
  if (names.length < 2) return null
  const out = (field: string, sizes: number[]) => `\\operatorname{leastterms${field}}\\left(${whole},\\left(${sizes.join(',')}\\right),${names.join(',')}\\right)`
  const spaces = new Map<string, [string, number]>()
  let waiting: string[] = []
  const quantified = before.replace(/[,:]$/, '')
  // ∃ が無ければ、動く所は書いていない: 体は成分に合わせる
  if (quantified === '') return `\\operatorname{leastterms}\\left(${whole},0,${names.join(',')}\\right)`
  if (!quantified.startsWith('\\exists')) return null
  for (const item of quantified.replace(/\\exists ?/g, '').split(',')) {
    if (/^\\(?:dots|ldots|cdots|dotsc)$/.test(item.trim())) continue
    const f = new RegExp(`^(${LETTER})_(${LETTER}|\\d+)(?:\\\\in\\\\mathbb ([RC])\\^(?:(\\d)|\\{(\\d+)\\}))?$`).exec(item.trim())
    if (!f || !names.includes(f[1]) || !(f[2] === i || f[2] === r || /^\d+$/.test(f[2]))) return null
    waiting.push(f[1])
    if (f[3]) {
      for (const n of waiting) {
        const now: [string, number] = [f[3], Number(f[4] ?? f[5])]
        const old = spaces.get(n)
        if (old && (old[0] !== now[0] || old[1] !== now[1])) return null
        spaces.set(n, now)
      }
      waiting = []
    }
  }
  if (waiting.length > 0 || names.some((n) => !spaces.has(n))) return null
  const fields = new Set(names.map((n) => spaces.get(n)![0]))
  if (fields.size !== 1) return null
  return out(fields.has('R') ? 'real' : 'complex', names.map((n) => spaces.get(n)![1]))
}

/** 式の中の `\min\{…\}` のうち、CP 階数の定義の形のもの */
function leastTermSets(latex: string): string {
  let from = 0
  for (;;) {
    const at = latex.indexOf('\\min', from)
    if (at < 0) return latex
    const open = /^\\min\s*(?:\\left)?\s*(?=\\\{|\\lbrace)/.exec(latex.slice(at))
    const start = at + (open?.[0].length ?? 4)
    const end = open ? closing(latex, start) : -1
    from = start
    if (end < 0) continue
    const inside = latex.slice(start, end).replace(/^\\(?:\{|lbrace)/, '').replace(/(?:\\right)?\s*\\(?:\}|rbrace)$/, '')
    const read = inside.includes('\\otimes') ? leastTerms(inside) : null
    if (read !== null) latex = latex.slice(0, at) + read + latex.slice(end)
  }
}
