// つかんだ点を動かしたとき、行の LaTeX の中の数を書き換える（文書 25 の 2.1・FV0b。取っ手の種類 text）。
// 計算エンジンは「式の文に出る k 番目の数」（core/src/views/mod.rs の `Row::numbers_in`）で書き込む先を知らせる。
// LaTeX の数の並びは、その文の並びと同じとは限らない（\sqrt[3]{8} は surd(8,3)）ので、数え方をまねず、
// LaTeX の数 1 つを目印の数に替えて変換し直し、k 番目が目印になる所を探す
import { ENGINE_NAMES } from '../autoNames.ts'
import { latexToText } from '../latex.ts'

/** LaTeX の中の数 1 つ: [from, to) と、書き換えるときに波括弧が要るか（x^2・\frac12 の 1 桁の引数） */
interface Literal {
  from: number
  to: number
  braces: boolean
}

/** 引数を波括弧なしの 1 字で取れる命令 */
const TAKES_DIGIT = /(?:\\(?:[dt]?frac|[dt]?binom|sqrt)|[\^_])\s*$/

/** LaTeX の中の数の並び（命令の名前の中の数は無い。\text{…} の中は除く） */
export function latexNumbers(latex: string): Literal[] {
  const out: Literal[] = []
  // 命令・\text{…} を読み飛ばしながら数を拾う
  const re = /\\(?:text|mathrm|operatorname)\s*\{[^{}]*\}|\\[A-Za-z]+|\d+(?:\.\d+)?|\.\d+/g
  let second = -1 // \frac12 の 2 つ目の引数が始まる所
  for (let m = re.exec(latex); m; m = re.exec(latex)) {
    if (!/^[.\d]/.test(m[0])) continue
    const from = m.index
    const single = TAKES_DIGIT.test(latex.slice(0, from)) || from === second
    if (single && /^\d/.test(m[0])) {
      // 波括弧の無い引数は 1 桁だけ。残りの桁は次の数（\frac の 2 つ目）か、続きの数
      out.push({ from, to: from + 1, braces: true })
      re.lastIndex = from + 1
      second = from !== second && /frac\s*$|binom\s*$/.test(latex.slice(0, from)) ? from + 1 : -1
    } else out.push({ from, to: from + m[0].length, braces: false })
  }
  return out
}

const WITH_DIGITS = ENGINE_NAMES.filter((n) => /\d/.test(n)).join('|')
/** 計算エンジンの字句（文字列・数字を含む名前・添字・数）。順に読む */
const TOKEN = new RegExp(`"[^"]*"|${WITH_DIGITS}|_\\d+|\\d[\\d.]*|\\.\\d[\\d.]*`, 'g')

/** 計算エンジンの式の文に出る数（parser.rs の tokenize の Num と同じ順） */
export function engineNumbers(text: string): number[] {
  return [...text.matchAll(TOKEN)].filter((m) => /^[.\d]/.test(m[0])).map((m) => parseFloat(m[0]))
}

/** ほかに出てこない目印の数 */
const MARK = 90817263

function numbersOf(latex: string): number[] | null {
  try {
    return engineNumbers(latexToText(latex))
  } catch {
    return null
  }
}

/** 数の前が「符号を付けてよい所」（括弧・コンマ・等号の後か、行の初め）か */
const OPENS = /(?:^|[([{,;=&|:]|\\(?:\{|\\|lbrack|langle|lvert|le|ge|leq|geq|to|mid|sim|in)|\\begin\{[a-z]*\})\s*$/
/** 符号の − だけがある所（その前は OPENS） */
const SIGN = /[-−]\s*$/

/** 数を LaTeX に書く形（余分な 0 の無い 10 進） */
function plain(value: number): string {
  const s = String(Math.abs(value))
  return s.includes('e') ? Math.abs(value).toFixed(12).replace(/\.?0+$/, '') : s
}

/** LaTeX の [from, to) の数を value に替えたもの。前に付いた符号の − も書き直す */
function replaceAt(latex: string, lit: Literal, value: number): string {
  let head = latex.slice(0, lit.from)
  const tail = latex.slice(lit.to)
  const digits = plain(value)
  const negative = value < 0 && Number(digits) !== 0
  const sign = SIGN.exec(head)
  if (sign && !lit.braces && OPENS.test(head.slice(0, sign.index))) {
    head = head.slice(0, sign.index)
    return `${head}${negative ? '-' : ''}${digits}${tail}`
  }
  if (lit.braces) return digits.length === 1 && !negative ? `${head}${digits}${tail}` : `${head}{${negative ? '-' : ''}${digits}}${tail}`
  if (!negative) return `${head}${digits}${tail}`
  return OPENS.test(head) ? `${head}-${digits}${tail}` : `${head}\\left(-${digits}\\right)${tail}`
}

/** 計算エンジンの k 番目の数の、LaTeX の中の場所（見つからなければ null） */
export function findNumber(latex: string, k: number): Literal | null {
  const before = numbersOf(latex)
  if (!before || k < 0 || k >= before.length) return null
  const all = latexNumbers(latex)
  // ふつうは同じ順なので、k 番目から先に試す
  const order = [...all.keys()].sort((a, b) => Math.abs(a - k) - Math.abs(b - k))
  for (const j of order) {
    const lit = all[j]
    if (Number(latex.slice(lit.from, lit.to)) !== before[k]) continue
    const mark = lit.braces ? `{${MARK}}` : String(MARK)
    const after = numbersOf(latex.slice(0, lit.from) + mark + latex.slice(lit.to))
    if (after && after.length === before.length && after[k] === MARK) return lit
  }
  return null
}

/** 行の LaTeX の、計算エンジンの式の文に出る順で k 番目の数を value に書き換えたもの（場所が決まらなければ null） */
export function rewriteNumber(latex: string, k: number, value: number): string | null {
  if (!Number.isFinite(value)) return null
  const lit = findNumber(latex, k)
  return lit && replaceAt(latex, lit, value)
}
