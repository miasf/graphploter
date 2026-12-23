// 「複素数として読む」のボタン（文書 26 の SN19）: 名前が z・w・ζ で ℂ を書いていない集合 \{z\mid z^4=1\} の、\mathbb{C} を足した書き方。
// 図は、押すまで今までどおり（実数の集合）。行の式を書き換えるだけなので、⚙ の値は増えない

/** 波括弧の対応: `at` の開き括弧から、対になる閉じ括弧の位置。無ければ −1 */
function closing(s: string, at: number): number {
  let depth = 0
  for (let i = at; i < s.length; i++) {
    if (s[i] === '\\' && (s[i + 1] === '{' || s[i + 1] === '}')) {
      depth += s[i + 1] === '{' ? 1 : -1
      if (depth === 0) return i
      i++
    }
  }
  return -1
}

/** `\left\{` か `\{` の後ろの位置と、中身の終わり。大きさの命令は、終わりの側も外す */
function sets(s: string): { from: number; to: number }[] {
  const out: { from: number; to: number }[] = []
  for (let i = s.indexOf('\\{'); i >= 0; i = s.indexOf('\\{', i + 2)) {
    const end = closing(s, i)
    if (end < 0) break
    const inner = s.slice(i + 2, end)
    out.push({ from: i + 2, to: i + 2 + inner.replace(/\\(?:right|bigr?|Bigr?)\s*$/, '').length })
  }
  return out
}

/** 括弧の外の区切り（\mid・\vert・:）の位置と長さ */
function bar(s: string): { at: number; size: number } | null {
  let depth = 0
  for (let i = 0; i < s.length; i++) {
    if (s[i] === '{' || s[i] === '(' || s[i] === '[') depth++
    else if (s[i] === '}' || s[i] === ')' || s[i] === ']') depth--
    else if (depth === 0) {
      const m = /^(?:\\middle\s*\||\\mid(?![a-zA-Z])|:)/.exec(s.slice(i))
      if (m) return { at: i, size: m[0].length }
    }
    if (s[i] === '\\') i += Math.max(1, /^\\([a-zA-Z]+)/.exec(s.slice(i))?.[1].length ?? 1)
  }
  return null
}

/** 命令の名前と文字列を除いた、変数の文字（\zeta は ζ） */
const letters = (s: string) =>
  new Set(
    s
      .replace(/\\zeta(?![a-zA-Z])/g, 'ζ')
      .replace(/\\(?:operatorname|mathrm|text)\s*\{[^{}]*\}/g, ' ')
      .replace(/\\[a-zA-Z]+/g, ' ')
      .match(/[a-zA-Zζ]/g) ?? [],
  )

/** 名前を実数（か、ほかの集合の要素）と決めている条件（z<1・0\le z・z\in[0,1]）。複素数には大小が無い */
function saysReal(name: string, cond: string): boolean {
  const n = name === 'ζ' ? '\\\\zeta' : name
  const less = '(?:<|>|\\\\(?:leqslant|geqslant|leq|geq|le|ge|lt|gt)(?![a-zA-Z]))'
  // 空白を消すと、命令と次の文字がつながって別の命令に見える（\in S → \inS）。そこだけ ~ を残す
  const text = cond
    .replace(/\\left(?![a-zA-Z])|\\right(?![a-zA-Z])|\\[,;:! ]|~/g, ' ')
    .replace(/(\\[a-zA-Z]+)\s+(?=[a-zA-Z])/g, '$1~')
    .replace(/\s+/g, '')
  const real = new RegExp(`^~?${n}(?:\\\\in(?![a-zA-Z])|${less})|${less}~?${n}(?:$|${less})`)
  return text.split(/,|\\land(?![a-zA-Z])|\\lor(?![a-zA-Z])/).some((part) => real.test(part))
}

const NAMES = ['z', 'w', 'ζ']
/** z と一緒に使うと、空間の座標などの別の意味になる文字 */
const OTHERS = ['x', 'y', 'z', 'w', 'ζ']

/** ℂ を書いていない z・w・ζ の集合があれば、それを複素数の集合にした LaTeX とボタンの文。無ければ null */
export function readAsComplex(latex: string): { label: string; latex: string } | null {
  if (!/\\(?:mid|middle)(?![a-zA-Z])|:/.test(latex) || /\\mathbb\s*\{?\s*C/.test(latex)) return null
  let out = latex
  let changed = latex.length
  // 後ろの集合から書き換える（前の位置がずれない）
  for (const { from, to } of sets(latex).reverse()) {
    // 中の集合を書き換えた外側は、そのまま
    if (to > changed) continue
    const inner = latex.slice(from, to)
    const cut = bar(inner)
    if (!cut) continue
    const [head, cond] = [inner.slice(0, cut.at), inner.slice(cut.at + cut.size)]
    if (cond.trim() === '' || /\\placeholder|\\in(?![a-zA-Z])/.test(head)) continue
    const used = letters(head)
    const name = NAMES.find((n) => used.has(n))
    if (!name || OTHERS.some((n) => n !== name && (used.has(n) || letters(cond).has(n)))) continue
    if (!letters(cond).has(name) || saysReal(name, cond) || /[=<>]|\\(?:le|ge)(?![a-zA-Z])/.test(head) || topComma(head)) continue
    const z = name === 'ζ' ? '\\zeta' : name
    const alone = head.replace(/\\[,;: ]/g, '').trim() === z
    const next = alone ? `${z}\\in\\mathbb{C}\\mid ${cond.trimStart()}` : `${head.trimEnd()}\\mid ${z}\\in\\mathbb{C},\\ ${cond.trimStart()}`
    out = out.slice(0, from) + next + out.slice(to)
    changed = from
  }
  return changed < latex.length ? { label: '複素数として読む', latex: out } : null
}

/** 要素が組 (z, t) か */
function topComma(head: string): boolean {
  return /^\s*(?:\\left)?\s*\(.*,.*\)\s*$/s.test(head)
}
