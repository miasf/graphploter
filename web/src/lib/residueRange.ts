/**
 * 余りの環の上の和・積 `\sum_{x\in\mathbb F_5}x^2`・`\prod_{x\in\mathbb F_7^\times}x=-1`・`\sum_{x\in\mathbb Z/6\mathbb Z}x`。
 * 番号の条件は代表 0, …, n−1（`^\times` は法と互いに素なもの）に書き換え、値と等号は法 n で比べる。
 * 項が整数・分数でない和（ガウス和 `\sum_{x\in\mathbb F_5}e^{2\pi ix^2/5}`）は、計算エンジンがふつうの和に戻す
 */
const RING = String.raw`\\mathbb\s*(?:\{\s*Z\s*\}|Z)\s*\/\s*(?:\{\s*)?(\d+)\s*(?:\}\s*)?\\mathbb\s*(?:\{\s*Z\s*\}|Z)`
const UNITS = String.raw`\s*\^\s*(?:\{\s*)?(?:\\times|\\ast|\*)(?:\s*\})?`
const FIELD = String.raw`\\mathbb\s*(?:\{\s*F\s*\}|F)\s*_\s*(?:\{\s*(\d+)\s*\}|(\d))`
/** 0 を除いた `\setminus\{0\}` */
const NONZERO = String.raw`\s*(?:\\setminus|\\smallsetminus|\\backslash)\s*(?:\\left)?\\\{\s*0\s*(?:\\right)?\\\}`
const MEMBER = new RegExp(
  String.raw`([a-z](?:\s*,\s*[a-z])*)\s*\\in\s*(?:${FIELD}(?!\d|\s*(?:\\left)?\[)(${UNITS}|${NONZERO})?|(?:\\left)?\(\s*${RING}\s*(?:\\right)?\)(${UNITS})|${RING}(${NONZERO})?)`,
  'g',
)

const prime = (n: number) => n > 1 && Array.from({ length: Math.floor(Math.sqrt(n)) }, (_, k) => k + 1).every((d) => d === 1 || n % d !== 0)

/** 開き波括弧の位置から、対の閉じ括弧の位置。無ければ −1 */
function close(s: string, open: number): number {
  let depth = 0
  for (let k = open; k < s.length; k++) {
    if (s[k] === '\\') k++
    else if (s[k] === '{') depth++
    else if (s[k] === '}' && --depth === 0) return k
  }
  return -1
}

/** 括弧の外の `=` の位置 */
function equals(s: string): number[] {
  const at: number[] = []
  let depth = 0
  for (let k = 0; k < s.length; k++) {
    if ('{([|'.includes(s[k]) && s[k] !== '|') depth++
    else if ('})]'.includes(s[k])) depth--
    else if (s[k] === '=' && depth === 0) at.push(k)
  }
  return at
}

/** 書き換えた式と、法。余りの環の上の和・積が無いか、法が揃わなければ null */
export function residueSums(latex: string): { sides: string[]; modulus: number } | null {
  if (!latex.includes('\\in') || !/\\(?:sum|prod)(?![A-Za-z])/.test(latex) || !/\\mathbb\s*\{?\s*[FZ]/.test(latex)) return null
  const moduli = new Set<number>()
  let out = ''
  let from = 0
  const heads = /\\(?:sum|prod)(?:\\limits)?\s*_\s*\{/g
  for (let m = heads.exec(latex); m !== null; m = heads.exec(latex)) {
    const open = m.index + m[0].length - 1
    const end = close(latex, open)
    if (end < 0) return null
    const inside = latex.slice(open + 1, end).replace(MEMBER, (all, names: string, f1, f2, funits, z1, zunits, z2, znonzero) => {
      const n = Number(f1 ?? f2 ?? z1 ?? z2)
      const field = (f1 ?? f2) !== undefined
      if (!(n >= 2 && n <= 100000) || (field && !prime(n))) return all
      moduli.add(n)
      if ((funits ?? zunits ?? znonzero) === undefined) return `0\\le ${names}\\le ${n - 1}`
      if (znonzero !== undefined || prime(n)) return `1\\le ${names}\\le ${n - 1}`
      return [`1\\le ${names}\\le ${n}`, ...names.split(',').map((v) => `\\gcd(${v.trim()},${n})=1`)].join(',')
    })
    out += latex.slice(from, open + 1) + inside
    from = end
    heads.lastIndex = end
  }
  if (moduli.size !== 1) return null
  out += latex.slice(from)
  const at = equals(out)
  if (at.length > 1 || /\\(?:equiv|le|ge|lt|gt|ne|neq|leq|geq|iff|to|in|mid)(?![A-Za-z])|[<>]/.test(out.replace(/_\s*\{(?:[^{}]|\{[^{}]*\})*\}/g, ''))) return null
  return { sides: at.length === 1 ? [out.slice(0, at[0]), out.slice(at[0] + 1)] : [out], modulus: [...moduli][0] }
}
