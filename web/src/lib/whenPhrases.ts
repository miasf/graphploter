/**
 * 数の種類を言葉で書いた条件を、計算エンジンが読む書き方に。
 *
 * | 書き方 | そろえた形 |
 * |---|---|
 * | `\text{$p$ は素数}` | `p\text{ は素数}` |
 * | `p\text{ が素数ならば }a^p\equiv a\pmod p`・`n\text{ が奇数のとき、}…` | `p\text{ は素数}\Rightarrow a^p\equiv a\pmod p` |
 * | `a\text{ と }b\text{ は互いに素}` | `\gcd(a,b)=1` |
 * | `p\text{ is an odd prime}` | `p\text{ は奇素数}` |
 *
 * 決まった言葉だけでできた文だけを直し、ほかはそのまま返す。場合分けの条件 `1&n\text{ が奇数のとき}` は主張の前置きではないので、表の中は変えない
 */

const TEXT = String.raw`\\(?:text|textrm|textnormal|mbox|mathrm)\s*`
const LETTER = String.raw`[A-Za-z](?:_(?:\d|\{\d+\}))?`
const KIND = '素数|奇素数|整数|自然数|奇数|偶数'
const IF = '(?:なら(?:ば)?|のとき(?:は)?|であるとき(?:は)?|であれば|とすると)'

const inner = new RegExp(String.raw`${TEXT}\{\s*\$([^$]+)\$\s*([^{}$]*)\}`, 'g')
const when = new RegExp(String.raw`(${LETTER})\s*${TEXT}\{\s*[がは]\s*(${KIND})\s*${IF}\s*[、,]?\s*\}\s*(?:\\[,;:! ]|,|、)*\s*(?=\S)`, 'g')
const apart = new RegExp(String.raw`(${LETTER})\s*(?:${TEXT}\{\s*[と、,]\s*\}|,)\s*(${LETTER})\s*${TEXT}\{\s*[がは]互いに素(?:な(?:整数|自然数))?\s*(${IF}\s*[、,]?)?\s*\}`, 'g')
const oddPrime = new RegExp(String.raw`(${LETTER}(?:\s*,\s*${LETTER})*)\s*${TEXT}\{\s*(?:is|are)\s+(?:an\s+)?odd\s+primes?\s*\}`, 'g')

export function whenPhrases(latex: string): string {
  if (!/\\(?:text|textrm|textnormal|mbox|mathrm)/.test(latex)) return latex
  let out = latex
  if (out.includes('$')) out = out.replace(inner, (_, x, words) => `${x}\\text{ ${words}}`)
  if (/素|数/.test(out) && !/\\begin\s*\{|&/.test(out)) {
    // ならばの左では、奇素数は「素数で 2 より大きい」
    out = out.replace(when, (_, n, kind) => (kind === '奇素数' ? `${n}\\text{ は素数}\\land ${n}>2\\Rightarrow ` : `${n}\\text{ は${kind}}\\Rightarrow `))
    out = out.replace(apart, (_, a, b, then) => `\\gcd(${a},${b})=1${then ? '\\Rightarrow ' : ''}`)
  }
  if (out.includes('odd')) out = out.replace(oddPrime, (_, n) => `${n}\\text{ は奇素数}`)
  return out
}
