// ⚙「複素数として評価」（#135）: i を書かずに、負の数の平方根・対数などを複素数の値として描く。
// 計算エンジン用の式に「+0i」を足すだけ（i を書いた式と同じ道。値・厳密値・複素平面の点の描き方が全部そのまま使える）。
// i のある行は複素数の式なので、n 乗根 \sqrt[3]{x} も主値になる（core/src/parser.rs）

import type { ShownValue } from './types'

/** 論理・集合の記号（core/src/parser.rs の LOGIC_CHARS と、関係の記号） */
const NOT_A_VALUE = /[=<>≤≥≠;|∧∨¬⇒⇐⇔⊕⊼⊽∩∪∖△∈∉∋⊤⊥∅ℝℤℕℂℚ⦃⦄ᶜ∁∂]/

/**
 * 計算エンジン用の式 `text` に +0i を足した式。足せない形（関係・不等式・論理式、括弧の外の `,` がある組や連立、
 * `@` で始まる命令の行）なら null（その行には ⚙ の効き目が無い）
 */
export function complexEvalSource(text: string): string | null {
  const t = text.trim()
  if (t === '' || t.startsWith('@') || NOT_A_VALUE.test(t)) return null
  let depth = 0
  for (const c of t) {
    if (c === '(' || c === '[' || c === '{' || c === '⟦') depth++
    else if (c === ')' || c === ']' || c === '}' || c === '⟧') depth--
    else if (c === ',' && depth === 0) return null
  }
  // 組 (a, b) の点は、そのまま（足すと点ではなくなる）
  if (/^\(.*\)$/s.test(t) && topLevelComma(t.slice(1, -1))) return null
  return `(${t})+0i`
}

function topLevelComma(t: string): boolean {
  let depth = 0
  for (const c of t) {
    if (c === '(' || c === '[' || c === '{' || c === '⟦') depth++
    else if (c === ')' || c === ']' || c === '}' || c === '⟧') depth--
    else if (c === ',' && depth === 0) return true
  }
  return false
}

/**
 * 定数の式の値に、実数でないもの（虚部が実部に比べて誤差でない）があるか。実数の式で途中の値が実数でないので値が無いもの
 * （√−1 · √−1。エンジンの (NaN, NaN)。文書 22 の D11）も含める（⚙ で複素数として評価すれば値が出る）
 */
export function hasNonReal(v: ShownValue | undefined): boolean {
  if (!v) return false
  return v.items.some((row) =>
    row.some(({ re, im }) => (Number.isNaN(re) && Number.isNaN(im)) || (Number.isFinite(im) && Math.abs(im) > 1e-9 * Math.max(1, Math.abs(re)))),
  )
}
