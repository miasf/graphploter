// 外部の LaTeX を、数式欄と計算エンジンで扱える形にそろえる。
import { parseMatrix } from './matrixEdit.ts'
import { plainLatex } from './latexDecor.ts'
import { foreignLatex, pastedLatex, plainMath } from './foreignLatex.ts'
import { FUNCTION_SHORTCUTS } from './autoNames.ts'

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

export function normalizeExternalLatex(source: string, clipboard?: 'latex' | 'plain'): string {
  let latex = plainLatex(source.trim())
  if (clipboard) latex = pastedLatex(latex)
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
  // 古い TeX・パッケージの命令、Unicode の記号（foreignLatex.ts）
  if (clipboard) latex = pastedLatex(latex)
  latex = foreignLatex(latex)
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
  const plainText = source && !latex ? plainMath(pastedLatex(source), FUNCTION_SHORTCUTS) : null
  if (plainText !== null) return plainText
  // 文から写した `y=x^2.` の句読点。関数の名前・/ のある文は、MathLive の読み方（字の並び → 式）に任せる
  if (source && !latex && !/\\|[a-zA-Z]{2,}|["/]/.test(source) && pastedLatex(source) !== source.trim()) return pastedLatex(source)
  if (!source || (!latex && !/\\[a-zA-Z()[\]{}|,;:!% ]|^\s*\$[\s\S]*\$\s*$|[_^]\s*\{|%%/.test(source))) return null
  return normalizeExternalLatex(source, latex ? 'latex' : 'plain') || null
}
