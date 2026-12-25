// 定義の行のうち、右下に正確な値を出す行の見分け（文書 33 の「残りの組 1」の 7）。
// 定義の行は、書いたものがそのまま値なので、ふつうは何も出さない。右辺が計算の式（垂心・逆行列・面積の積分など）なら、値は書いた文からは分からない

import { ENGINE_NAMES } from './autoNames.ts'

const FUNCTIONS = new Set(ENGINE_NAMES)

/** 成分を書き並べた組か行列だけの文か（`(1, 2)`・`⟦1,2;3,4⟧`。コンマの無い括弧は、まとめただけ） */
function wrapped(text: string): boolean {
  const pairs: Record<string, string> = { '(': ')', '⟦': '⟧' }
  const close = pairs[text[0]]
  if (!close) return false
  let depth = 0
  let comma = text[0] === '⟦'
  for (let k = 0; k < text.length; k++) {
    if (text[k] === ',' && depth === 1) comma = true
    if (text[k] === text[0]) depth++
    else if (text[k] === close && --depth === 0) return comma && k === text.length - 1
  }
  return false
}

/** 計算エンジンの文が、値を計算する定義の行 `H= @orthocenter (P,Q,R)`・`B=A^(-1)`・`S= @intset(…)(1)` か */
export function computedDefinition(source: string): boolean {
  // 交点 P=@meet(x^2+y^2=4, y=x) の中の等式は、曲線
  const m = /^\s*(?:[A-Za-z]_?\d*|\{\w+\})\s*=([^=]+)$/s.exec(source.replace(/@meet\s*\((?:[^()]|\((?:[^()]|\([^()]*\))*\))*\)/g, '@meet(0)'))
  if (!m) return false
  const right = m[1].trim()
  // 成分を書き並べた点・行列は、書いたものが値
  if (wrapped(right)) return false
  // 集合・文の定義。積分する範囲の中の記号は数えない
  if (/[⦃⦄∣∪∩∖△∈∉⊂⊆∧∨¬⇒⇔<>≤≥≠"↦ℝℤℕℂℚ[\]]/.test(right.replace(/@intset\((?:[^()]|\((?:[^()]|\([^()]*\))*\))*\)/g, '0@area'))) return false
  if (/@[a-z]+|\{[a-z]+\}/.test(right)) return true
  // 名前 1 つ（A=B）は、その行に値がある。ほかの名前を使う計算の式だけ
  const names = [...right.matchAll(/[A-Za-z]+/g)].filter((w) => !FUNCTIONS.has(w[0]))
  return names.length > 0 && !/^[A-Za-z](?:_?\d+)?$/.test(right)
}
