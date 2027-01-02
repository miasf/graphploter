// 経路を決める行の書き方 `C:\vec r(t)=(t,t^2)\ (0\le t\le1)` を、計算エンジンがもう読める `C(t)=(t,t^2),\ 0\le t\le1` に（kc47）
//
// | 書き方 | 前の読み |
// |---|---|
// | C:\vec r(t)=(t,t^2),\ 0\le t\le1・後ろの括弧の範囲 | 「使えない文字 ':'」。括弧の範囲は落ちていた |
// | C:(x,y)=(t,t^2)\ (0\le t\le1) | 範囲が t^2 との積 |
// | C:x=t,\ y=t^2\ (0\le t\le1) | 同じ |
//
// 範囲の無い行・カンマで書いた x=t, y=t^2, 0≤t≤1（集合として読めている）は、そのまま

const GAP = String.raw`(?:\s|\\[ ,;:!]|\\q?quad(?![A-Za-z]))*`
const LE = String.raw`(?:<|\\leq?q?q?(?![A-Za-z])|\\leqslant(?![A-Za-z]))`
const NAME = String.raw`(?:[A-Z]|\\(?:gamma|Gamma)(?![A-Za-z]))(?:_(?:\w|\{\w+\}))?`
const HEAD = new RegExp(String.raw`^\s*(${NAME})${GAP}(?::|\\colon(?![A-Za-z]))${GAP}(.+)$`, 's')
/** 範囲 lo≤t≤hi と、その文字 */
const RANGE = new RegExp(String.raw`^${GAP}([^<>=,]+?)${LE}${GAP}([a-wA-Z]|\\(?:theta|phi|varphi|tau))${GAP}${LE}([^<>=,]+?)${GAP}$`, 's')
const VECTOR = String.raw`(?:\\(?:vec|mathbf|boldsymbol|bm)\s*(?:\{\s*r\s*\}|\s*r)|r)`

/** 深さ 0 のカンマで分ける */
function parts(s: string): string[] {
  const out = ['']
  let depth = 0
  for (const c of s) {
    if ('([{'.includes(c)) depth++
    else if (')]}'.includes(c)) depth--
    if (c === ',' && depth === 0) out.push('')
    else out[out.length - 1] += c
  }
  return out
}

/** 終わりの括弧 1 組 `… (0\le t\le1)` の、前と中身 */
function bracketed(s: string): [string, string] | null {
  const t = s.replace(new RegExp(`${GAP}$`), '')
  if (!t.endsWith(')')) return null
  let depth = 0
  for (let k = t.length - 1; k >= 0; k--) {
    if (t[k] === ')') depth++
    else if (t[k] === '(' && --depth === 0) return [t.slice(0, k).replace(/\\left\s*$/, ''), t.slice(k + 1, -1).replace(/\\right\s*$/, '')]
  }
  return null
}

const trimmed = (s: string) => s.replace(new RegExp(`^${GAP}|${GAP}$`, 'g'), '')

/** 経路を決める行なら、関数の形に書き直した行。ほかの行はそのまま */
export function pathRange(latex: string): string {
  if (!/:|\\colon/.test(latex)) return latex
  const m = HEAD.exec(latex)
  if (m === null) return latex
  const tail = bracketed(m[2])
  const listed = parts(m[2])
  const behind = tail !== null && RANGE.test(tail[1]) ? tail : null
  const [body, range] = behind ?? (listed.length > 1 ? [listed.slice(0, -1).join(','), listed[listed.length - 1]] : ['', ''])
  const letter = RANGE.exec(range)?.[2]
  if (letter === undefined) return latex
  const t = letter.replace(/\\/g, '\\\\')
  const row = (point: string) => `${m[1]}(${letter})=${trimmed(point)},\\ ${trimmed(range)}`
  const vector = new RegExp(String.raw`^${VECTOR}${GAP}\(${GAP}${t}${GAP}\)${GAP}=(.+)$`, 's').exec(body)
  if (vector !== null) return row(vector[1])
  if (behind === null) return latex
  const point = new RegExp(String.raw`^\(${GAP}x${GAP},${GAP}y${GAP}(?:,${GAP}z${GAP})?\)${GAP}=(.+)$`, 's').exec(body)
  if (point !== null) return row(point[1])
  const axes = parts(body).map((p) => /^([xyz])(?:\s*)=([^=<>]+)$/s.exec(trimmed(p)))
  return axes.length > 1 && axes.every((a, k) => a?.[1] === 'xyz'[k]) ? row(`(${axes.map((a) => trimmed(a![2])).join(',')})`) : latex
}
