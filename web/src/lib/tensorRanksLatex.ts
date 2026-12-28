/**
 * テンソルの階数の書き方を、計算エンジンの名前に（core の `tensors/ranks/`）。今までの読みでは誤りになる形だけを受ける:
 *
 * | 書き方 | 計算エンジンの名前 |
 * |---|---|
 * | `\operatorname{rank}_{\mathbb R}`・`\operatorname{rank}_{\mathbb C}` | `{rankreal}`・`{rankcomplex}` |
 * | `\underline{\operatorname{rank}}`・`\underline{\operatorname{rank}}_{\mathbb C}` | `{borderrank}`・`{borderrankcomplex}` |
 */
const RANK = '\\\\(?:operatorname|mathrm|text|textrm)\\s*\\{\\s*rank\\s*\\}'
const FIELD = '\\s*_\\s*(?:\\{\\s*\\\\mathbb\\s*(?:\\{\\s*([RC])\\s*\\}|([RC]))\\s*\\}|\\\\mathbb\\s*(?:\\{\\s*([RC])\\s*\\}|([RC])))'
const BORDER = new RegExp(`\\\\underline\\s*\\{\\s*${RANK}\\s*\\}(?:${FIELD})?`, 'g')
const OVER = new RegExp(`${RANK}${FIELD}`, 'g')

const field = (letters: (string | undefined)[]) => ({ R: 'real', C: 'complex' })[letters.find((l) => l !== undefined) ?? ''] ?? ''

/** 階数の名前を書き直した LaTeX（無ければ、そのまま） */
export function tensorRankNames(latex: string): string {
  if (!/rank\s*\}/.test(latex)) return latex
  return latex
    .replace(BORDER, (_, a, b, c, d) => `\\operatorname{borderrank${field([a, b, c, d])}}`)
    .replace(OVER, (_, a, b, c, d) => `\\operatorname{rank${field([a, b, c, d])}}`)
}
