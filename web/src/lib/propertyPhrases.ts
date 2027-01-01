/**
 * 関数・数の性質を英語で書いた文を、計算エンジンが読む日本語の文に。
 *
 * | 英語 | 日本語 |
 * |---|---|
 * | `f\text{ has a local minimum at }x=1`・`x=1\text{ is a local minimum point of }f` | `f\text{ は }x=1\text{ で極小}` |
 * | `f\text{ is continuous at }x=0`・`f\text{ is not differentiable at }x=0` | `f\text{ は }x=0\text{ で連続}`・`f\text{ は }x=0\text{ で微分可能でない}` |
 * | `f\text{ is increasing on }(0,\infty)` | `f\text{ は }(0,\infty)\text{ で単調増加}` |
 * | `\pi\text{ is irrational}` | `\pi\text{ は無理数}` |
 *
 * 決まった言葉だけでできた文だけを直し、ほかはそのまま返す
 */

const BOX = String.raw`\\(?:text|textrm|textnormal|mbox|mathrm)\s*`
const GAP = String.raw`(?:\\[,;:! ]|\\quad|~|\s)*`

/** 範囲を付けられる性質 */
const SHAPES: [RegExp, string][] = [
  [/^strictly (?:monotone )?increasing$/, '狭義単調増加'],
  [/^strictly (?:monotone )?decreasing$/, '狭義単調減少'],
  [/^(?:monotone |monotonically )?(?:increasing|non-?decreasing)$/, '単調増加'],
  [/^(?:monotone |monotonically )?(?:decreasing|non-?increasing)$/, '単調減少'],
  [/^(?:concave up|convex)$/, '下に凸'],
  [/^concave(?: down)?$/, '上に凸'],
  [/^bounded$/, '有界'],
  [/^uniformly continuous$/, '一様連続'],
  [/^continuous$/, '連続'],
  [/^(?:an )?even function$/, '偶関数'],
  [/^(?:an )?odd function$/, '奇関数'],
  [/^(?:a )?periodic(?: function)?$/, '周期関数'],
]
const POINTS: Record<string, string> = { continuous: '連続', discontinuous: '不連続', differentiable: '微分可能' }
const KINDS: [RegExp, string][] = [
  [/^an? (?:local|relative) (?:minimum|min)$/, '極小'],
  [/^an? (?:local|relative) (?:maximum|max)$/, '極大'],
  [/^(?:an?|the|its) (?:(?:global|absolute) )?(?:minimum|min)$/, '最小'],
  [/^(?:an?|the|its) (?:(?:global|absolute) )?(?:maximum|max)$/, '最大'],
]
const NUMBERS: Record<string, string> = { irrational: '無理数', 'an irrational number': '無理数', rational: '有理数', 'a rational number': '有理数', composite: '合成数', 'a composite number': '合成数' }

const neat = (words: string) => words.replace(/~|\\[ ,;:]/g, ' ').replace(/\s+/g, ' ').trim().replace(/\.$/, '').toLowerCase()
const find = (table: [RegExp, string][], words: string) => table.find(([re]) => re.test(words))?.[1]

export function propertyPhrases(latex: string): string {
  if (!/\\(?:text|textrm|textnormal|mbox|mathrm)\s*\{[^{}]*(?:\bis\b|\bhas\b|\battains\b)/.test(latex)) return latex
  const m = new RegExp(String.raw`^(.+?)${GAP}${BOX}\{([^{}]*)\}${GAP}(.*)$`, 's').exec(latex.trim())
  if (m === null) return latex
  const subject = m[1].trim()
  const place = m[3].replace(new RegExp(`${GAP}$`), '').replace(/[.。]$/, '').trim()
  if (/\\(?:text|mathrm|textrm|mbox)(?![A-Za-z])|\\(?:forall|exists|Rightarrow|implies|iff)(?![A-Za-z])/.test(subject + place)) return latex
  const words = neat(m[2])
  // 主語が関数の名前 f・f(x) か
  const named = /^(?:[A-Za-z]|\\[a-z]+)(?:\s*_\s*(?:\w|\{\w+\}))?(?:\s*(?:\\left\s*)?\(\s*[a-z](?:\s*,\s*[a-z])*\s*(?:\\right\s*)?\))?$/.test(subject)
  const extremum = /^(?:has|attains) (.+) at$/.exec(words)
  if (extremum && named && place !== '') {
    const kind = find(KINDS, extremum[1])
    return kind ? `${subject}\\text{ は }${place}\\text{ で${kind}}` : latex
  }
  const point = /^is (.+?)(?: point)? of$/.exec(words)
  if (point && /^(?:[A-Za-z]|\\[a-z]+)$/.test(place)) {
    const kind = find(KINDS, point[1])
    return kind ? `${place}\\text{ は }${subject}\\text{ で${kind}}` : latex
  }
  const said = /^is (not )?(.+?)(?: (at|on|in|over))?$/.exec(words)
  if (said === null || (said[3] === undefined) !== (place === '')) return latex
  const no = said[1] ? 'でない' : ''
  if (said[3] === undefined) {
    const number = NUMBERS[said[2]]
    if (number) return `${subject}\\text{ は${number}${no}}`
    // 数の偶数・奇数 4\text{ is even} は、計算エンジンが読む
    const shape = named ? (find(SHAPES, said[2]) ?? { even: '偶関数', odd: '奇関数' }[said[2]]) : undefined
    return shape && /^(?:[fghFGH]|\\[a-z]+)/.test(subject) ? `${subject}\\text{ は${shape}${no}}` : latex
  }
  if (!named) return latex
  if (said[3] === 'at') return POINTS[said[2]] ? `${subject}\\text{ は }${place}\\text{ で${POINTS[said[2]]}${no}}` : latex
  const shape = find(SHAPES, said[2])
  return shape ? `${subject}\\text{ は }${place}\\text{ で${shape}${no}}` : latex
}
