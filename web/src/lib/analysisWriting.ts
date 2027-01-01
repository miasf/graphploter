// 解析（フーリエ変換・畳み込み・関数空間）の書き方を、latex.ts がもう読める LaTeX に直す
//
// | 書き方 | 直した LaTeX |
// |---|---|
// | `\widehat{f*g}(\xi)`・`\widehat{f'}(\xi)`・`\widehat{fg}` | `\mathcal{F}[f\ast g](\xi)`（変換の約束は core の derivatives/transforms.rs が、定義の行から読む） |
// | `f*g`・`(f*g)*h`・`\hat f*\hat g`・`f*\delta` の、貼り付けた `*` | `\ast`（打った `*` は `\cdot` になるので、関数の文字の間に残った `*` は畳み込み） |
// | `1_{[-1,1]}(x)` | `\mathbf{1}_{[-1,1]}(x)` |
// | `\left(\int_0^1fg\right)^2\le\int_0^1f^2\int_0^1g^2` | 省いた `(x)` と `\,dx` を足す（中身が f・g・h だけの積分） |
// | `\int_0^1\int_0^1|x-y|=\frac13` | 後ろに `\,dx\,dy` を足す（範囲がどれも同じ数で、中身の文字が x, y のとき） |

/** 関数と読む文字 */
const FUNCTION = String.raw`(?:[fghuv](?![A-Za-z])|\\(?:phi|varphi|psi|delta)(?![A-Za-z]))`
const ACCENTED = String.raw`\\(?:wide)?hat\s*(?:\{\s*${FUNCTION}\s*\}|${FUNCTION})`

/** `{` の位置から、対の `}` の位置 */
function closing(s: string, at: number): number {
  let depth = 0
  for (let k = at; k < s.length; k++) {
    if (s[k] === '\\') k++
    else if (s[k] === '{') depth++
    else if (s[k] === '}' && --depth === 0) return k
  }
  return -1
}

/** 2 文字以上の式に付けた `\widehat{…}`。中身が関数の文字から始まる式（積・和・導関数・畳み込み）のときだけ */
function wideHats(latex: string): string {
  if (!latex.includes('\\widehat')) return latex
  let out = ''
  let from = 0
  for (const m of latex.matchAll(/\\widehat\s*(?=\{)/g)) {
    const open = m.index + m[0].length
    const end = closing(latex, open)
    if (m.index < from || end < 0) continue
    const inner = latex.slice(open + 1, end).trim()
    const rest = inner.replace(new RegExp(FUNCTION, 'g'), (c) => `${c} `)
    const starts = new RegExp(String.raw`^(?:\\left)?[(]?\s*[-\d]*\s*[a-z]?\s*(?:${FUNCTION}|[fghuv](?=[fghuv]))`).test(rest) || /^[fgh]{2,}$/.test(inner)
    if (!starts || new RegExp(`^${FUNCTION}$`).test(inner) || /[A-Z=,]/.test(inner.replace(/\\[A-Za-z]+/g, ''))) continue
    out += `${latex.slice(from, m.index)}\\mathcal{F}[${inner}]`
    from = end + 1
  }
  return out + latex.slice(from)
}

/** 関数の文字（と、その括弧・プライム）の間の `*` を畳み込みの `\ast` に */
function convolutions(latex: string): string {
  // 図の行 y=(f*g)(x) の * は、前から積
  if (!latex.includes('*') || /^\s*[yz]\s*=/.test(latex)) return latex
  const before = new RegExp(String.raw`(?:${ACCENTED}|(?<![A-Za-z\\])${FUNCTION}|\\(?:phi|varphi|psi|delta))(?:'|\^\{?\\prime\}?)*\s*$`)
  const after = new RegExp(String.raw`^\s*(?:${ACCENTED}|${FUNCTION})`)
  return latex.replace(/\*/g, (star, k: number) => {
    const [l, r] = [latex.slice(0, k), latex.slice(k + 1)]
    // 随伴 T^*・T^{*}
    if (/[\^_]\s*\{?\s*$/.test(l)) return star
    const [a, b] = [before.test(l), after.test(r)]
    const group = (s: string, side: RegExp) => side.test(s)
    if (a && b || a && group(r, /^\s*(?:\\left)?\(/) || b && group(l, /\)'*\s*$/)) return '\\ast '
    return star
  })
}

const LIMIT = String.raw`(?:\{[^{}]*\}|\\[A-Za-z]+|[^\s\\{}^_])`
const HEAD = String.raw`\\int(?![A-Za-z])\s*(?:\\limits\s*)?_\s*${LIMIT}\s*\^\s*${LIMIT}`

/** 変数を 1 つも書いていない行の積分に、変数を補う */
function missingDifferentials(latex: string): string {
  if (!latex.includes('\\int')) return latex
  // 変数が 1 つでも書いてあれば、そのまま
  const letters = latex.replace(/\\(?:left|right|mid)(?![A-Za-z])/g, ' ')
  if (/(?<!\\[A-Za-z]*)d\s*(?:[A-Za-z]|\\[a-z]|\{)|\\mathrm\s*\{?\s*d|\\differentialD/.test(letters)) return latex
  // ∫∫|x-y|
  const pair = new RegExp(String.raw`^\s*(\\int\s*_\s*(${LIMIT})\s*\^\s*(${LIMIT}))\s*\\int\s*_\s*(${LIMIT})\s*\^\s*(${LIMIT})((?:[^=<>\\]|\\(?!int|le|ge|ne|lt|gt)[A-Za-z]+|\\[^A-Za-z])+?)(?=\s*(?:[=<>]|\\(?:le|ge|ne|lt|gt)|$))`).exec(latex)
  if (pair) {
    const used = new Set((pair[6].replace(/\\[A-Za-z]+/g, ' ').match(/[a-z]/g) ?? []))
    const same = pair[2] === pair[4] && pair[3] === pair[5] && !/[a-z]/.test(pair[2] + pair[3])
    if (same && used.size === 2 && used.has('x') && used.has('y')) return `${latex.slice(0, pair[0].length)}\\,dx\\,dy${latex.slice(pair[0].length)}`
    return latex
  }
  // 中身が f・g・h だけの積分 2 つ以上か、式の中の積分
  const body = String.raw`((?:\s|\\left(?![A-Za-z])|\\right(?![A-Za-z])|\\[,;:! ]|\\overline\s*\{[fgh]\}|[fgh](?:'|\^\s*(?:\{\s*[2-9p-r]\s*\}|[2-9p-r]))*|\||\\[lr]?vert(?![A-Za-z]))+)(?=\s*(?:$|[=<>+\-,)\]}]|\\(?:int|le|leq|ge|geq|ne|neq|lt|gt|cdot|times|quad|right)(?![A-Za-z])))`
  const each = new RegExp(`(${HEAD})${body}`, 'g')
  if ((latex.match(/\\int(?![A-Za-z])/g) ?? []).length !== (latex.match(each) ?? []).length) return latex
  return latex.replace(each, (all, head: string, inner: string) => {
    if (!/[fgh]/.test(inner.replace(/\\[A-Za-z]+/g, ' '))) return all
    // 後ろの括弧は、外側のもの
    const tail = /(?:\s|\\right)*$/.exec(inner)![0]
    const own = inner.slice(0, inner.length - tail.length)
    return `${head} ${own.replace(/([fgh])('*)/g, '$1$2(x)').replace(/\(x\)\^\s*(\{[^{}]*\}|\w)/g, '(x)^$1')}\\,dx ${tail}`
  })
}

/** 太字にしない指示関数 `1_{[-1,1]}`・`1_A` のうち、区間の添字のもの */
const plainIndicators = (latex: string) => latex.replace(/(?<![\w.\\]|\\math\w+\s*)1_\{\s*(?=(?:\\left)?[[(])/g, '\\mathbf{1}_{')

export function analysisWriting(latex: string): string {
  return missingDifferentials(convolutions(wideHats(plainIndicators(latex))))
}
