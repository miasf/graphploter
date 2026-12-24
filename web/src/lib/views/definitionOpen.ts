// 「定義を開く」（文書 33 の TS7）の部品: 式の LaTeX から短い名前の命令を 1 つ見つけ、その引数を読み、書き替えた式をもとの所へ入れる。
// どの命令をどの定義に開くかは definitionPairs.ts（対の表）。
//
// - 引数は、かっこの深さを見てコンマで分ける（\operatorname{mid}((0,0),(4,2)) の中の点を割らない）
// - 式の一部だけを替えるときは、前後の記号を見て、要るときだけかっこを付ける。集合になる定義は、行にそれだけ書いたときだけ開く
// - 足す名前・動かす文字は、シートにも、その行にも出てこないものを選ぶ

/** 書き替えの相手のシート */
export interface Sheet {
  /** ほかの行の LaTeX（上から順） */
  rows: readonly string[]
  /** 使われている名前（`a`・`X1`・`gamma`） */
  taken: ReadonlySet<string>
}

/** 開いた結果。rows は、開いた行の上に足す行 */
export interface Opened {
  latex: string
  rows: string[]
  /** 同じ答えになる条件・読み方 */
  note: string
}

/** 式の中で見つけた命令 */
export interface Call {
  from: number
  to: number
  args: string[]
}

/** 開けない理由 */
export class CannotOpen extends Error {}
export function cannot(why: string): never {
  throw new CannotOpen(why)
}

/** 書き替えた式の形: 1 かたまり・分数（後ろの ^ で割れる）・右へ伸びる記号（Σ・max）・和・積・集合（式の一部には入れられない） */
export type Shape = 'atom' | 'big' | 'sum' | 'product' | 'set'
export interface Piece {
  latex: string
  shape: Shape
  rows?: string[]
  note?: string
}

const OPEN = '([{'
const CLOSE = ')]}'

/** at の字から始まるかっこの、閉じる所の次（無ければ -1）。かっこの種類は合わせない（[0,1) も 1 組） */
function closing(latex: string, at: number): number {
  let depth = 0
  for (let k = at; k < latex.length; k++) {
    if (OPEN.includes(latex[k])) depth++
    else if (CLOSE.includes(latex[k]) && --depth === 0) return k + 1
  }
  return -1
}

/** かっこの外の `sep` で分ける */
export function splitArgs(latex: string, sep = ','): string[] {
  const out = ['']
  let depth = 0
  for (const c of latex) {
    if (OPEN.includes(c)) depth++
    else if (CLOSE.includes(c)) depth--
    if (depth === 0 && c === sep) out.push('')
    else out[out.length - 1] += c
  }
  return out.map(tidy)
}

/** 端の空白・小さな間を除く */
export const tidy = (latex: string): string => latex.replace(/^(?:\s|\\[,;:! ])+/, '').replace(/(?:\s|\\[,;:!])+$/, '').trim()

/** `\left(…\right)`・`(…)` の中身（全体が 1 組のかっこでなければ null）。open は開くかっこの字 */
export function inside(latex: string, open: string): string | null {
  const t = tidy(latex)
  const m = /^(?:\\left\s*)?(\\?[([{])/.exec(t)
  if (!m || m[1] !== open) return null
  const start = m[0].length
  if (closing(t, start - 1) !== t.length) return null
  return tidy(t.slice(start, -1).replace(/(?:\\right\s*)?\\?$/, ''))
}

/** at からの引数: かっこの中か、かっこの無い 1 文字の名前（\operatorname{rank}A・\det A） */
export function readArgs(latex: string, at: number): { args: string[]; to: number } | null {
  const rest = latex.slice(at)
  const paren = /^(?:\s|\\[,;:! ])*(?:\\left\s*)?\(/.exec(rest)
  if (paren) {
    const to = closing(latex, at + paren[0].length - 1)
    if (to < 0) return null
    return { args: splitArgs(latex.slice(at + paren[0].length, to - 1).replace(/\\right\s*$/, '')), to }
  }
  const name = /^(?:\s|\\[,;:! ])*(\\(?:Delta|Sigma|Gamma|Lambda)(?![A-Za-z])|[A-Za-z])(?:_(?:\{\w+\}|\w))?/.exec(rest)
  return name && { args: [tidy(name[0])], to: at + name[0].length }
}

/** 命令 `\operatorname{name}`・`\name` の、初めの呼び出し（引数の読めるもの） */
export function findCall(latex: string, names: readonly string[]): Call | null {
  const re = new RegExp(String.raw`\\(?:operatorname|mathrm)\s*\{\s*(?:${names.join('|')})\s*\}|\\(?:${names.join('|')})(?![A-Za-z])`, 'g')
  for (let m = re.exec(latex); m; m = re.exec(latex)) {
    const got = readArgs(latex, re.lastIndex)
    if (got) return { from: m.index, to: got.to, args: got.args }
  }
  return null
}

/** 名前だけの式 A・A_1・\Delta か */
export const isName = (latex: string): boolean => /^(?:[A-Za-z]|\\[A-Za-z]+)(?:_(?:\{\w+\}|\w))?$/.test(latex)
const plainName = (latex: string) => latex.replace(/[{}\s]/g, '')

/** ほかの行の定義 `名前=…` の右辺 */
export function valueOf(name: string, sheet: Sheet): string | null {
  if (!isName(name)) return null
  for (const row of sheet.rows) {
    const eq = row.indexOf('=')
    if (eq > 0 && plainName(row.slice(0, eq)) === plainName(name)) return tidy(row.slice(eq + 1))
  }
  return null
}

/** ほかの行の関数 `f(x,y)=…` の、仮引数の名前。無ければ null */
export function formals(name: string, sheet: Sheet): string[] | null {
  for (const row of sheet.rows) {
    if (!row.replace(/^\s+/, '').startsWith(name)) continue
    const at = row.indexOf(name) + name.length
    const got = /^\s*(?:\\left\s*)?\(/.test(row.slice(at)) ? readArgs(row, at) : null
    if (got && /^\s*=/.test(row.slice(got.to))) return got.args
  }
  return null
}

/** スライダー `a=2` か（値の決まった数） */
export const isSlider = (name: string, sheet: Sheet): boolean => /^[-−]?[\d.]+$/.test(valueOf(name, sheet) ?? '')

/** 名前なら、その定義をたどった中身 */
export function follow(latex: string, sheet: Sheet): string {
  let now = tidy(latex)
  for (let k = 0; k < 8; k++) {
    const next = valueOf(now, sheet)
    if (next === null) return now
    now = next
  }
  return now
}

/** 並び [a, b, …] の要素（名前なら定義をたどる）。… で略した並び・並びでないものは null */
export function listItems(latex: string, sheet: Sheet): string[] | null {
  const body = inside(follow(latex, sheet), '[')
  if (body === null || body === '' || /\\(?:c|l)?dots|\\mid|…/.test(body)) return null
  return splitArgs(body)
}

/** 点 (x, y, …) の成分の数（名前なら定義をたどる）。分からなければ null */
export function pointSize(latex: string, sheet: Sheet): number | null {
  const body = inside(follow(latex, sheet), '(')
  if (body === null) return null
  const n = splitArgs(body).length
  return n > 1 ? n : null
}

/** 行列の [行, 列] の数（名前なら定義をたどる。A^{-1}・AB などの計算した行列は null） */
export function matrixSize(latex: string, sheet: Sheet): [number, number] | null {
  const m = /^\\begin\{[pbvBV]?matrix\}([\s\S]*)\\end\{[pbvBV]?matrix\}$/.exec(follow(latex, sheet))
  if (!m || m[1].includes('\\begin')) return null
  const rows = m[1].split('\\\\').map(tidy).filter((r) => r !== '')
  return [rows.length, rows[0].split('&').length]
}

/** LaTeX の中の 1 文字の名前（命令の名前の中の字は除く） */
const lettersOf = (latex: string) => new Set(latex.replace(/\\(?:operatorname|mathrm|mathbb|text)\s*\{[^{}]*\}|\\(?:begin|end)\s*\{[^{}]*\}/g, ' ').match(/\\[A-Za-z]+|[A-Za-z]/g) ?? [])

/** 使われていない文字を、候補の順に選ぶ。全部使われていれば添字を付ける */
export function fresh(sheet: Sheet, latex: string, candidates: readonly string[], also: readonly string[] = []): string {
  const used = lettersOf(latex)
  const free = (c: string) => !used.has(c) && !sheet.taken.has(c.replace(/^\\/, '').replace('_', '')) && !also.includes(c)
  const hit = candidates.find(free)
  if (hit) return hit
  for (let k = 1; ; k++) if (free(`${candidates[0]}_${k}`)) return `${candidates[0]}_${k}`
}

/** かっこの外に、＋・− があるか（差・積の相手にするとき、かっこが要る） */
function loose(latex: string): boolean {
  let depth = 0
  for (const c of latex) {
    if (OPEN.includes(c)) depth++
    else if (CLOSE.includes(c)) depth--
    else if (depth === 0 && '+-−=<>'.includes(c)) return true
  }
  return /\\(?:pm|mp|cdot|times)(?![A-Za-z])/.test(latex) && depth === 0
}

export const paren = (latex: string): string => String.raw`\left(${latex}\right)`
/** 差・積の相手（和なら、かっこを付ける） */
export const factor = (latex: string): string => (loose(latex) ? paren(latex) : latex)

const STARTS = /(?:^|[([{,=<>+;:&]|\\(?:left\s*(?:\\\{|.)|lbrack|mid|to|le|ge|leq|geq|ne|in|quad|,|;|\s))\s*$/
const ENDS = /^\s*(?:$|[)\]},=<>;&+\-−]|\\(?:right|rbrack|mid|le|ge|leq|geq|ne|land|lor|in|quad|text|,\s*$))/

/** 命令の所を、開いた式に替える */
export function putBack(latex: string, call: Call, piece: Piece): string {
  const [before, after] = [latex.slice(0, call.from), latex.slice(call.to)]
  const whole = /^(?:[^=]*=)?\s*$/.test(before) && tidy(after) === ''
  if (whole) return before + piece.latex
  if (piece.shape === 'set') cannot('この命令の定義は集合なので、行にこの命令だけを書いたときに開けます')
  const raised = /^\s*[_^!']/.test(after)
  const ends = ENDS.test(after)
  // 数のすぐ後の \frac13・数は、帯分数・続きの桁に読まれる（2\frac{1}{3} = 7/3）
  const joined = /\d\s*$/.test(before) && /^(?:\d|\\[dt]?frac\s*\{?\s*\d)/.test(piece.latex)
  const ok =
    joined ? false
    : piece.shape === 'atom' ? !raised
    : piece.shape === 'big' ? ends
    : piece.shape === 'product' ? !raised && !/^\s*(?:\\(?:cdot|times|div)|\/)/.test(after)
    : ends && STARTS.test(before)
  return before + (ok ? piece.latex : paren(piece.latex)) + after
}
