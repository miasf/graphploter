/**
 * 立体の名前の書き方をそろえる（kc35）。教科書から打った `\mathrm{rot}\boldsymbol{F}`・`\mathrm{div}(f\boldsymbol{A})` は、
 * `\operatorname{rot}` と書いた行だけが読めて、`\mathrm` では 3 つの文字の積になっていた。
 *
 * - `\mathrm{名前}` → `\operatorname{名前}`（[`WORDS`] の名前だけ。`\mathrm{d}x`・点の名前 `\mathrm{P}`・単位は変えない）
 * - 核の `\mathrm{Ker}`・`\operatorname{Ker}` → `\ker`
 * - 名前の真下に書いた範囲 `\underset{z=0}{\mathrm{Res}}`・`\mathop{\mathrm{Res}}\limits_{z=0}` → `\operatorname{Res}_{z=0}`
 */

/** `\operatorname` と書いたときだけ、1 つの名前・演算子として読まれる語。`\mathrm{deg}` は角度の単位のこともあるので、ここでは替えない（latexSpelling.ts が後ろの字で決める） */
const WORDS = new Set(
  ('div rot grad curl adj ord Hom Aut End diag Tr rk nullity codim Cov Var Corr Res supp conv argmax argmin sup inf limsup liminf ' +
    'diam dist vol area Gal char disc Spec Ann Inn Out Stab Orb Fix cof perm proj Proj Frac trdeg id').split(' '),
)

/** 下に範囲を書く名前（命令のままのもの） */
const COMMANDS = 'lim|limsup|liminf|max|min|sup|inf|sum|prod'

/** `\mathrm{div}` の後ろが、発散を取る相手か（`17\ \mathrm{div}\ 5` は整数の割り算） */
const FIELD = /^(?:\\[,;:! ]|\\quad|\s|~|\\left)*(?:\\(?:boldsymbol|bm|mathbf|vec|mathrm|operatorname|nabla|frac|dfrac)(?![A-Za-z])|\(|[A-Z])/

/** `{` の場所から、閉じる `}` の場所 */
function closing(text: string, open: number): number {
  let depth = 0
  for (let k = open; k < text.length; k++) {
    if (text[k] === '\\') k++
    else if (text[k] === '{') depth++
    else if (text[k] === '}' && --depth === 0) return k
  }
  return -1
}

/** `\underset{範囲}{名前}` を `名前_{範囲}` に。名前が演算子でなければ（`\underset{H_0}{\gtrless}` など）変えない */
function underset(latex: string): string {
  const at = latex.search(/\\underset\s*\{/)
  if (at < 0) return latex
  const open = latex.indexOf('{', at)
  const end = closing(latex, open)
  const body = end < 0 ? null : /^\s*\{/.exec(latex.slice(end + 1))
  if (!body) return latex
  const from = end + body[0].length
  const to = closing(latex, from)
  if (to < 0) return latex
  const inner = latex.slice(from + 1, to).trim()
  const named = new RegExp(`^(?:\\\\(?:mathrm|operatorname\\*?|text)\\s*\\{\\s*[A-Za-z]+\\s*\\}|\\\\(?:${COMMANDS}))$`).test(inner)
  const head = latex.slice(0, at)
  if (!named) return latex.slice(0, to + 1) + underset(latex.slice(to + 1))
  return `${head}${inner}_{${latex.slice(open + 1, end)}}${underset(latex.slice(to + 1))}`
}

export function uprightWords(latex: string): string {
  if (!/\\(?:mathrm|underset|mathop)|\{\s*Ker\s*\}/.test(latex)) return latex
  const named = underset(latex).replace(/\\mathop\s*\{\s*(\\(?:mathrm|operatorname)\s*\{\s*[A-Za-z]+\s*\})\s*\}\s*(?:\\limits(?![A-Za-z]))?/g, '$1')
  const kernels = named.replace(/\\(?:mathrm|operatorname)\s*\{\s*Ker\s*\}/g, '\\ker ')
  return kernels.replace(/\\mathrm\s*\{\s*([A-Za-z]+)\s*\}/g, (all, word: string, at: number) => {
    if (!WORDS.has(word)) return all
    if (word === 'div' && !FIELD.test(kernels.slice(at + all.length))) return all
    return `\\operatorname{${word}}`
  })
}
