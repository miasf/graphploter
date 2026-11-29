// 外部の LaTeX を、数式欄と計算エンジンで扱える形にそろえる。
const MATH_WRAPPERS = [
  ['$$', '$$'], ['\\[', '\\]'], ['\\(', '\\)'], ['$', '$'],
]

// TeX のコマンド単位で読むので、例えば \\tag の tag を \tag と取り違えない。
const LAYOUT = new RegExp([
  String.raw`(?<boundary>\\(?:begin|end))\s*\{(?<env>(?:align|eqnarray|flalign|gather|multline)\*?)\}`,
  String.raw`(?<alignat>\\begin)\s*\{(?:alignat\*?|alignedat)\}\s*\{\d+\}|(?<endAlignat>\\end)\s*\{(?:alignat\*?|alignedat)\}`,
  String.raw`(?<row>\\\\)\*?(?:\s*\[\s*[+-]?(?:\d+(?:\.\d*)?|\.\d+)\s*(?:pt|mm|cm|in|em|ex|mu|pc|bp|dd|cc|sp)\s*\])?`,
  String.raw`(?<decoration>\\(?:tag\*?|label)\s*\{(?:[^{}\\]|\\.)*\}|\\(?:notag|nonumber|allowbreak)(?![a-zA-Z]))`,
  String.raw`\\(?:[a-zA-Z]+|[^a-zA-Z])`,
].join('|'), 'g')

export function normalizeExternalLatex(source: string, clipboard?: 'latex' | 'plain'): string {
  let latex = source.trim()
  const wrapped = MATH_WRAPPERS.some(([open]) => latex.startsWith(open)) || /^\\begin\s*\{/.test(latex)
  if (clipboard || wrapped) {
    // 明示的な LaTeX では % はコメント。通常の式にはアプリで使える剰余 %% がある。
    const strict = clipboard === 'latex' || (clipboard === 'plain' && wrapped)
    latex = strict
      ? latex.replace(/\\(?:[a-zA-Z]+|[^a-zA-Z])|%[^\r\n]*/g, (t) => t.startsWith('%') ? '' : t).trim()
      : latex.replace(/\\(?:[a-zA-Z]+|[^a-zA-Z])|^[ \t]*%[^\r\n]*|%%(?!%)|%[^\r\n]*/gm, (t) => {
        if (t === '%%') return clipboard ? '\\bmod ' : t
        return t.trimStart().startsWith('%') ? '' : t
      }).trim()
  }
  for (;;) {
    const wrapper = MATH_WRAPPERS.find(([open, close]) => latex.startsWith(open) && latex.endsWith(close) && latex.length >= open.length + close.length)
    if (wrapper) {
      latex = latex.slice(wrapper[0].length, -wrapper[1].length).trim()
      continue
    }
    const display = /^\\begin\s*\{(equation\*?|subequations|displaymath|math)\}([\s\S]*)\\end\s*\{\1\}$/.exec(latex)
    if (!display) break
    latex = display[2].trim()
  }
  latex = latex.replace(LAYOUT, (token, boundary, env, alignat, endAlignat, row, decoration) => {
    if (boundary) {
      const inner = env.startsWith('gather') ? 'gathered' : env.startsWith('multline') ? 'split' : 'aligned'
      return boundary + '{' + inner + '}'
    }
    if (alignat || endAlignat) return (alignat ?? endAlignat) + '{aligned}'
    if (row) return row
    return decoration ? ' ' : token
  }).trim()
  // 古い教科書などで使われる「左波括弧 + 整列・配列」の連立。
  const system = /^\\left\s*\\(?:\{|lbrace)\s*\\begin\s*\{(aligned|gathered|array)\}([\s\S]+)\\end\s*\{\1\}\s*\\right\s*\.$/.exec(latex)
  // 入力欄では波括弧と配列を表示し、計算するときだけ連立に直す。
  if (system && !clipboard) {
    const [, env, body] = system
    latex = env === 'array'
      ? '\\begin{aligned}' + body.replace(/^\s*\{[lcr| ]+\}/, '') + '\\end{aligned}'
      : '\\begin{' + env + '}' + body + '\\end{' + env + '}'
  }
  // array を括弧で囲んだ行列と、縦線で囲んだ行列式。
  return latex.replace(
    /\\left\s*([([|]|\\lbrack|\\lvert)\s*\\begin\s*\{array\}\s*\{[lcr| ]+\}((?:(?!\\(?:begin|end)\s*\{array\})[\s\S])*)\\end\s*\{array\}\s*\\right\s*([)\]|]|\\rbrack|\\rvert)/g,
    (original, open, body, close) => {
      const pair = open.replace('\\lbrack', '[').replace('\\lvert', '|') + close.replace('\\rbrack', ']').replace('\\rvert', '|')
      const env = pair === '()' ? 'pmatrix' : pair === '[]' ? 'bmatrix' : pair === '||' ? 'vmatrix' : null
      return env ? '\\begin{' + env + '}' + body + '\\end{' + env + '}' : original
    },
  )
}

/** LaTeX と判断できる場合だけ MathLive の自動判定を上書きする。 */
export function clipboardLatex(data: DataTransfer | null, plain: string | null): string | null {
  if (data?.getData('application/json+mathlive')) return null
  const latex = data?.getData('application/x-latex') || data?.getData('text/x-latex') || data?.getData('text/latex')
  if (!latex && data?.getData('application/json')) return null
  const source = latex || data?.getData('text/plain') || plain
  if (!source || (!latex && !/\\[a-zA-Z()[\]{}|,;:!% ]|^\s*\$[\s\S]*\$\s*$|[_^]\s*\{|%%/.test(source))) return null
  return normalizeExternalLatex(source, latex ? 'latex' : 'plain') || null
}
