// 文字の範囲だけの行 a > 0・0 < r < 1・Re s > 1 を、その文字を使うほかの行に渡す（core/src/high_rows/ranges.rs が条件として読む）。
//
//   - 範囲の行: 関係の並びで、辺は文字（か、その実部・虚部・絶対値）と数の式。a, b > 0・0 < a < b のように並べてもよい
//   - 座標の範囲 x > 0・r > 1 は領域なので渡さない。文字がスライダー・定義で決まっているかは、計算エンジンが見る（決まっていれば条件にしない）
//   - 範囲の行どうしには渡さない（行の答えが、ほかの範囲で変わらないように）

import { hasLetter } from './complexSpans.ts'

const NAME = String.raw`(?:[A-Za-z]|sigma|tau|mu|nu|psi|\{[A-Za-z]+\})(?:_(?:\d+|\(\d+\)))?`
const LETTER = new RegExp(`^${NAME}$`)
const SIDE = new RegExp(String.raw`^(?:Re|Im|abs)?\(?(${NAME})\)?$`)
/** 図の変数の名前（範囲は領域になる）と、数の名前 */
const PLOTTED = /^(?:[xyzwr]|w_\d+|theta|phi|rho|e|i)$/

/** 文字の無い辺（数の式）か */
const isNumber = (side: string) => !/[A-Za-z{∞]/.test(side.replace(/pi|sqrt|\be\b/g, ''))

/** 範囲だけの行の文字（違えば空） */
export function rangedLetters(text: string | null): string[] {
  if (text === null) return []
  const t = text.replace(/\s/g, '')
  if (!/[<>≤≥≠]/.test(t) || /[⦃⦄∣⇒⇔∨¬;@∉⟦]|∈(?!ℝ(?:$|[,∧]))/.test(t)) return []
  const names: string[] = []
  let waiting = false
  // a ∈ ℝ, a > 0 の a ∈ ℝ は、範囲を狭めない
  for (const part of t.split(/[,∧]/).filter((p) => !(p.endsWith('∈ℝ') && LETTER.test(p.slice(0, -2))))) {
    if (LETTER.test(part)) {
      names.push(part)
      waiting = true
      continue
    }
    const sides = part.split(/<=|>=|[<>≤≥≠]/)
    const letters = sides.filter((s) => !isNumber(s))
    const own = letters.map((s) => SIDE.exec(s)?.[1])
    // 0 < a < b は、文字だけの辺が 2 つ以上でもよい
    if (sides.length < 2 || sides.some((s) => s === '' || s.includes('=')) || own.length === 0 || own.some((n) => !n) || (own.length > 1 && letters.some((s) => !LETTER.test(s)))) return []
    names.push(...(own as string[]))
    waiting = false
  }
  return waiting || names.some((n) => PLOTTED.test(n)) ? [] : [...new Set(names)]
}

/** 行列の大きさ・四元数・列の直交の行 U ∈ ℝ^{4×2}・q ∈ ℍ・UᵀU = I の文字（値の決め方でなく条件だけの行。違えば空） */
function conditionedLetters(text: string | null): string[] {
  const t = (text ?? '').replace(/\s/g, '')
  // 四元数は p,q ∈ ℍ と並べても、|q| = 1 を添えても
  const several = new RegExp(String.raw`^(${NAME}(?:,${NAME})*)∈\{vec_H\}(?:,abs\(${NAME}\)=1)?$`).exec(t)?.[1]
  if (several) return several.split(',')
  const name = new RegExp(String.raw`^(${NAME})(?:∈(?:[ℝℂ]\^\(\d+×\d+\)|\{vec_H\})|\^\([T†∗]\)\1=I)$`).exec(t)?.[1]
  return name ? [name] : []
}

/** 行ごとの、渡す範囲の行（使う文字の無い行は空） */
export function rangeLines(texts: readonly (string | null)[]): string[][] {
  const ranges = texts.map(rangedLetters)
  const conditions = texts.map(conditionedLetters)
  if ([...ranges, ...conditions].every((n) => n.length === 0)) return texts.map(() => [])
  return texts.map((t, k) => (t === null ? [] : (texts.filter((_, j) => j !== k && ((ranges[k].length === 0 && ranges[j].some((n) => hasLetter(t, n))) || conditions[j].some((n) => hasLetter(t, n)))) as string[])))
}
