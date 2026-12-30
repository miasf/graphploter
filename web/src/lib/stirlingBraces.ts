/**
 * 第 2 種スターリング数の記号 `\left\{{n\atop k}\right\}`・`{n\brace k}`・`\begin{Bmatrix}n\\k\end{Bmatrix}` を、関数 `\operatorname{stirling}\left(n,k\right)` に。
 * 読むのは、上下が整数の式（数字・番号の文字 i〜n・r・s と、その和・差・積）だけ。ほかの文字の入った縦 2 つの波括弧は、行列のまま
 */
const INDEX = String.raw`(?:\s|[0-9i-nNMKrs+\-()]|\\[,;! ])+`

const FORMS = [
  new RegExp(String.raw`\\left\s*\\(?:\{|lbrace)\s*\{?\s*(${INDEX})\\atop(?![A-Za-z])(${INDEX})\}?\s*\\right\s*\\(?:\}|rbrace)`, 'g'),
  new RegExp(String.raw`\\(?:\{|lbrace)\s*\{\s*(${INDEX})\\atop(?![A-Za-z])(${INDEX})\}\s*\\(?:\}|rbrace)`, 'g'),
  new RegExp(String.raw`\{\s*(${INDEX})\\brace(?![A-Za-z])(${INDEX})\}`, 'g'),
  new RegExp(String.raw`\\begin\{Bmatrix\}(${INDEX})\\\\(${INDEX})\\end\{Bmatrix\}`, 'g'),
]

export function stirlingBraces(latex: string): string {
  if (!/\\atop|\\brace(?![A-Za-z])|Bmatrix/.test(latex)) return latex
  return FORMS.reduce((s, form) => s.replace(form, (all, n: string, k: string) => {
    const [a, b] = [n.trim(), k.trim()]
    return /[0-9A-Za-z]/.test(a) && /[0-9A-Za-z]/.test(b) ? `\\operatorname{stirling}\\left(${a},${b}\\right)` : all
  }), latex)
}
