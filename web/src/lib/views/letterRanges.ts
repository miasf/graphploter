// 文字の範囲だけの行 a>0・n∈ℕ・m≠n・0<θ<π・|r|<1 を、下の積分・和・極限・関数の主張の条件として渡す（読む側は core/src/textbook/letter_conditions.rs）。
// 四則だけの主張の条件は premiseRows.ts の stated
import { perText } from '../perText.ts'

const tight = perText((s) => s.replace(/\s+/g, ''))
const GREEK = /\{?(?:alpha|beta|gamma|delta|epsilon|kappa|lambda|theta|phi|mu|nu|rho|sigma|tau|omega)\}?(?![a-z(])/g
/** 関数・命令の名前（字を 1 つずつ文字と数えないため） */
const WORDS = /@[a-z]+|\{[A-Za-z]\w+\}|(?:arc)?(?:sinh|cosh|tanh|sin|cos|tan|cot|sec|csc)|log|ln|exp|sqrt|surd|abs|max|min|gamma|zeta|beta|erfc?|floor|ceil|gcd|lcm|mod|sign|nCr|Re|Im|conj|pi/g
/** 式に出てくる文字（e・i は定数） */
const letters = perText((s): ReadonlySet<string> => {
  const greek = (s.match(GREEK) ?? []).map((g) => g.replace(/[{}]/g, ''))
  const rest = s.replace(GREEK, ' ').replace(WORDS, ' ')
  return new Set([...greek, ...(rest.match(/[A-Za-z]/g) ?? []).filter((c) => c !== 'e' && c !== 'i')])
})

/** 行が文字の範囲だけなら、その文字。座標 x・y・z・w の範囲は、図の範囲の行なので数えない */
export const rangeLetters = perText((source): ReadonlySet<string> | null => {
  const s = tight(source)
  if (!/[<>≤≥≠∈]/.test(s) || /=/.test(s.replace(/[<>]=/g, '<')) || !/^[\w{}()+\-*/^.,<>=≤≥≠∈ℕℤℚℝ₀]+$/.test(s)) return null
  // 集合は ℕ・ℤ・ℚ・ℝ だけ
  if (/∈(?!(?:ℕ(?:₀|_0|_\(0\))?|[ℤℚℝ])(?:,|$))/.test(s)) return null
  const free = letters(s.replace(/∈[ℕℤℚℝ](?:₀|_0|_\(0\))?/g, ''))
  if (free.size === 0 || [...free].some((n) => /^[xyzw]$/.test(n)) || /[A-Za-z]{3}/.test(s.replace(GREEK, ' ').replace(WORDS, ' '))) return null
  return free
})

/** 積分・和・極限・関数のある主張か（グラフ y=sin(ax) と、関数の定義 f(x)=… は主張でない） */
const deep = perText((s) => !/^(?:[xyzr]|[a-z]\([xyzt,]+\))=/.test(s) && /[=<>≤≥]/.test(s) && !/[⇒⇔⦃⟦;∧∨¬∣]/.test(s) && /@(?:int|sum|prod|lim|diff)\(|(?<![A-Za-z{@_])(?:sinh?|cosh?|tanh?|log|ln|exp|sqrt|surd|abs|max|min|gamma|zeta|beta|erf)(?![a-z])/.test(s))

/** 行 `at` の条件になる、上の行の番号。`values` は値の決まっている名前（スライダー） */
export function rangesFor(rows: readonly (string | null)[], at: number, values: ReadonlySet<string>): number[] {
  const own = rows[at] ?? null
  if (own === null || own.includes('\n') || rangeLetters(own) !== null || !deep(tight(own))) return []
  const all = new Set([...letters(tight(own))].filter((n) => !values.has(n)))
  const out: number[] = []
  for (let grown = true; grown; ) {
    grown = false
    rows.slice(0, at).forEach((r, k) => {
      const by = r === null || r.includes('\n') || out.includes(k) ? null : rangeLetters(r)
      if (by === null || ![...by].some((n) => all.has(n)) || [...by].every((n) => values.has(n))) return
      out.push(k)
      by.forEach((n) => !values.has(n) && all.add(n))
      grown = true
    })
  }
  return out.sort((a, b) => a - b)
}
