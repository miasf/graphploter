// ⚙「上限の証拠」（文書 33 の TS1）を出す行の見分け。画面を使わない計算だけ（テストする）。
// 式の文だけで決めるので、⚙ を入れる前と後で変わらない。どの集合かを読むのは計算エンジン（core/src/views/supremum/read.rs）
import type { PlotItem } from '../types'

export type SupremumKind =
  /** 上の側（sup・max） */
  | 'up'
  /** 下の側（inf・min） */
  | 'down'
  /** 上限・下限の定義の文（どの ε > 0 にも、b − ε を超える元がある） */
  | 'statement'

type Row = Pick<PlotItem, 'latex' | 'error' | 'param'>

/** 波括弧・丸括弧の外にある文字だけ */
function outside(text: string): string {
  let depth = 0
  let out = ''
  for (let k = 0; k < text.length; k++) {
    const c = text[k]
    if ('{(['.includes(c)) depth++
    else if ('})]'.includes(c)) depth = Math.max(0, depth - 1)
    else if (depth === 0) out += c
  }
  return out
}

/** 行の形（出さない行は null） */
export function supremumKind(item: Row): SupremumKind | null {
  if (item.param || item.error) return null
  const text = item.latex.replace(/\\(?:left|right|[bB]ig+[lrm]?)(?![a-zA-Z])|\\[,;:! ]|\s+/g, '')
  // b = sup S の左の名前。座標の y = sup S は横の線、f(x) = … は関数
  const m = /^(?:((?:[A-Za-z]|\\[a-z]+)(?:_(?:[A-Za-z\d]|\{[A-Za-z\d]+\}))?)=)?\\(sup|inf|max|min)(?![a-z])(.*)$/.exec(text)
  if (!m) return isDefinition(text) ? 'statement' : null
  if (/^[xyz]$/.test(m[1] ?? '')) return null
  const body = m[3]
  // 上限 1 つだけの行（+ 1 や = 3 の付いた式は、数の計算・主張）
  const rest = outside(body.replace(/\\[{}]/g, (c) => (c === '\\{' ? '{' : '}')))
  if (body === '' || (!/^_/.test(body) && /[+\-=<>]|\\(?:le|ge|ne|to)(?![a-z])/.test(rest))) return null
  // 座標の入った最大 max(x, y) は、点ごとの値
  if (!/\\mid|\\in(?![a-z])|^_/.test(body) && /(?<![A-Za-z\\])[xyz](?![A-Za-z])/.test(body.replace(/\\[a-zA-Z]+/g, ' '))) return null
  return m[2] === 'sup' || m[2] === 'max' ? 'up' : 'down'
}

/** 上限の定義の文か: ∀ε>0 の後ろの ∃ の中で、ε を足すか引いている（極限の ε–δ は、絶対値の中） */
function isDefinition(text: string): boolean {
  const m = /\\forall(\\?[A-Za-z]+)>0/.exec(text)
  if (!m) return false
  const tail = text.slice(m.index + m[0].length)
  const inner = tail.slice(tail.indexOf('\\exists'))
  if (!tail.includes('\\exists') || /\\delta|[|]|\\[lr]?vert/.test(inner)) return false
  const eps = m[1].replace('\\', '\\\\')
  return new RegExp(`[+\\-]${eps}(?![a-zA-Z])|${eps}\\+`).test(inner)
}
