// 外部の LaTeX を、数式欄と計算エンジンで扱える形にそろえる。
import { parseMatrix } from './matrixEdit.ts'
import { plainLatex } from './latexDecor.ts'
import { separateFormulas } from './latexRows.ts'
import { bareRow, canonicalSpelling, stackedRows } from './latexSpelling.ts'

const MATH_WRAPPERS = [
  ['$$', '$$'], ['\\[', '\\]'], ['\\(', '\\)'], ['$', '$'],
]

export const MAX_MATH_PASTE_LENGTH = 4096
// MathLive のコピーは数式のほかに要素ごとの属性を JSON に保存する。
const MAX_MATH_PASTE_JSON_LENGTH = 256 * 1024

export function isMathPasteTooLarge(data: DataTransfer | null, plain: string | null): boolean {
  if ((plain?.length ?? 0) > MAX_MATH_PASTE_LENGTH) return true
  if (!data) return false
  for (const type of ['text/plain', 'application/x-latex', 'text/x-latex', 'text/latex']) {
    if (data.getData(type).length > MAX_MATH_PASTE_LENGTH) return true
  }
  for (const type of ['application/json+mathlive', 'application/json']) {
    if (data.getData(type).length > MAX_MATH_PASTE_JSON_LENGTH) return true
  }
  return false
}

const BRACED_SYSTEM = /^\\left\s*\\(?:\{|lbrace)\s*\\begin\s*\{(aligned|gathered|array)\}([\s\S]+)\\end\s*\{\1\}\s*\\right\s*\.$/

/** 伝統的な rcl の連立は、左波括弧を残して関係記号の位置で揃える。 */
export function formatBracedArraySystem(latex: string): string {
  const system = BRACED_SYSTEM.exec(latex.trim())
  if (system?.[1] !== 'array') return latex
  const columns = /^\s*\{\s*r\s*c\s*l\s*\}/.exec(system[2])
  if (!columns) return latex
  const cells = parseMatrix('\\begin{matrix}' + system[2].slice(columns[0].length) + '\\end{matrix}')?.cells
  const relation = /^(?:[=<>≤≥≠∈∉]|\\(?:lt|gt|le|leq|leqq|leqslant|ge|geq|geqq|geqslant|ne|neq|equiv|in|notin))$/
  if (!cells?.every((row) => row.length === 3 && row[0] && relation.test(row[1]) && row[2])) return latex
  const rows = cells.map(([left, op, right]) => left + '&' + op + ' ' + right)
  return '\\left\\{\\begin{aligned}' + rows.join('\\\\') + '\\end{aligned}\\right.'
}

// TeX のコマンド単位で読むので、例えば \\tag の tag を \tag と取り違えない。
const LAYOUT = new RegExp([
  String.raw`(?<boundary>\\(?:begin|end))\s*\{(?<env>(?:align|eqnarray|flalign|gather|multline)\*?)\}`,
  String.raw`(?<alignat>\\begin)\s*\{(?:alignat\*?|alignedat)\}\s*\{\d+\}|(?<endAlignat>\\end)\s*\{(?:alignat\*?|alignedat)\}`,
  String.raw`(?<row>\\\\)\*?(?:\s*\[\s*[+-]?(?:\d+(?:\.\d*)?|\.\d+)\s*(?:pt|mm|cm|in|em|ex|mu|pc|bp|dd|cc|sp)\s*\])?`,
  String.raw`(?<decoration>\\(?:tag\*?|label)\s*\{(?:[^{}\\]|\\.)*\}|\\(?:notag|nonumber|allowbreak)(?![a-zA-Z]))`,
  String.raw`\\(?:[a-zA-Z]+|[^a-zA-Z])`,
].join('|'), 'g')

/** 貼り付けた行の頭の式の番号「(2) y=…」「2. y=…」（2y・2.y と読まない）。打っている LaTeX ソースの (2) は積かもしれないので、貼り付けのときだけ */
const NUMBERED = /^(?:[（(]\d{1,2}[)）]|\d{1,2}[.．])\s+(?=(?:[A-Za-z]|\\[A-Za-z]+|\$)[\s\S]*(?:[=<>≤≥]|\\(?:le|ge|ne|in)))(?!\\(?:times|cdot|pm|mp|le|ge|ne|in|to)(?![A-Za-z]))/
const unnumbered = (source: string) => source.trim().replace(NUMBERED, '')

/** 2 つ以上の式を貼り付けた文なら、行ごとの式（1 つずつ [`normalizeExternalLatex`] を通したもの）。1 つの式なら null */
export function pastedRows(source: string): string[] | null {
  const rows = separateFormulas(source)?.map((r) => normalizeExternalLatex(unnumbered(r), 'plain')).filter((r) => r !== '')
  return rows && rows.length > 1 ? rows : null
}

/** クリップボードの文が 2 つ以上の式なら、行ごとの式 */
export function clipboardRows(data: DataTransfer | null, plain: string | null): string[] | null {
  if (data?.getData('application/json+mathlive')) return null
  return pastedRows(data?.getData('application/x-latex') || data?.getData('text/x-latex') || data?.getData('text/latex') || data?.getData('text/plain') || plain || '')
}

export function normalizeExternalLatex(source: string, clipboard?: 'latex' | 'plain'): string {
  // 行に分けられない欄に 2 つ以上の式: つなげて 1 つの式にせず、連立（align と同じ）にする
  const several = pastedRows(source)
  if (several) return `\\begin{gathered}${several.map((r) => r.replace(/^\\begin\{(aligned|gathered|cases)\}([\s\S]*)\\end\{\1\}$/, '$2')).join('\\\\')}\\end{gathered}`
  let latex = plainLatex(source.trim())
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
  if (clipboard) {
    latex = formatBracedArraySystem(latex)
  } else {
    const system = BRACED_SYSTEM.exec(latex)
    if (system) {
      const [, env, body] = system
      latex = env === 'array'
        ? '\\begin{aligned}' + body.replace(/^\s*\{[lcr| ]+\}/, '') + '\\end{aligned}'
        : '\\begin{' + env + '}' + body + '\\end{' + env + '}'
    }
  }
  // array を括弧で囲んだ行列と、縦線で囲んだ行列式。
  latex = latex.replace(
    /\\left\s*([([|]|\\lbrack|\\lvert)\s*\\begin\s*\{array\}\s*\{[lcr| ]+\}((?:(?!\\(?:begin|end)\s*\{array\})[\s\S])*)\\end\s*\{array\}\s*\\right\s*([)\]|]|\\rbrack|\\rvert)/g,
    (original, open, body, close) => {
      const pair = open.replace('\\lbrack', '[').replace('\\lvert', '|') + close.replace('\\rbrack', ']').replace('\\rvert', '|')
      const env = pair === '()' ? 'pmatrix' : pair === '[]' ? 'bmatrix' : pair === '||' ? 'vmatrix' : null
      return env ? '\\begin{' + env + '}' + body + '\\end{' + env + '}' : original
    },
  )
  latex = stackedRows(FOREIGN.test(latex) ? canonicalSpelling(latex) : clipboard ? bareEnd(latex) : latex)
  // 改行の後の区間 `\\ [1,3]` を、MathLive は行の間隔 `\\[1.3pt]` と読んで捨てる
  return latex.replace(/\\\\\s*\[([^[\]()&\\]|\\[a-zA-Z]+|\{[^{}]*\})*,([^[\]()&\\]|\\[a-zA-Z]+|\{[^{}]*\})*[\])]/g, (row) => `\\\\\\left[${row.slice(row.indexOf('[') + 1, -1)}\\right${row.at(-1)}`)
}

/** 数式欄（MathLive）が別の字・別の命令に変えてしまう書き方。貼り付けるときに、先にそろえる（分数の大きさなどの見た目だけの違いは、貼ったまま残す） */
const FOREIGN = /[^\x00-\x7f]|\\(?:big|Big|bigg|Bigg)[lr]?\s*[()]|^\\begin\{aligned\}(?!(?:(?!\\end\{aligned\})[\s\S])*\\\\)|\\(?:mleft|mright|[lr]paren|over|choose|p?matrix|cases|mathop|operatorname\s*\*|abs|norm|p?dv|qty|underset|Bbb|mathds|mathbbm|phantom|hphantom|[hm]space|m?kern|cr)(?![A-Za-z])/
/** 式の全体を貼ったときの、文の終わりの「.」。途中に挿す部分式（関係の記号が無い）は、そのまま */
const bareEnd = (latex: string) => (/[=<>]|\\(?:le|ge|ne|in|to)(?![A-Za-z])/.test(latex) ? bareRow(latex) : latex)

/** LaTeX と判断できる場合だけ MathLive の自動判定を上書きする。 */
export function clipboardLatex(data: DataTransfer | null, plain: string | null): string | null {
  if (data?.getData('application/json+mathlive')) return null
  const latex = data?.getData('application/x-latex') || data?.getData('text/x-latex') || data?.getData('text/latex')
  if (!latex && data?.getData('application/json')) return null
  const source = latex || data?.getData('text/plain') || plain
  if (!source || (!latex && !NUMBERED.test(source.trim()) && !/[^\x00-\x7f]|\\[a-zA-Z()[\]{}|,;:!% ]|^\s*\$[\s\S]*\$\s*$|[_^]\s*\{|%%/.test(source))) return null
  return normalizeExternalLatex(unnumbered(source), latex ? 'latex' : 'plain') || null
}
