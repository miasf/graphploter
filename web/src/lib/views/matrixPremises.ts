// 行列・ベクトル・三角比と根号の文に、その上の行の条件を渡す（読む側は core/src/textbook/matrix_rules.rs・vector_rules.rs・dimension_rows.rs・above.rs）
//
// | 行 | 渡す上の行 |
// |---|---|
// | (E-A)^(2)=E-A・@tr A=@rank A | A^(2)=A |
// | A^(n){vec_v}={lambda}^(n){vec_v} | A{vec_v}={lambda}{vec_v} |
// | abs({vec_a}+{vec_b})=sqrt(15) | abs({vec_a})=2・{vec_a}*{vec_b}=1 |
// | S=((abc)/(4R)) | S=((1)/(2))bcsin A・a=2Rsin A |
// | @dim(U+V)=@dim U+@dim V | U∩V=⦃0⦄ |

import { perText } from '../perText.ts'
import { spelledMatrices, transposes } from './matrixNotations.ts'

const tight = perText((s) => s.replace(/\s+/g, ''))
const GREEK = /\{?(?:ell|alpha|beta|gamma|delta|lambda|theta|phi|mu|nu|rho|sigma|tau|omega)\}?(?![a-z])/g
const WORDS = /@(?:det|tr|rank|dim|norm)(?![a-z])|\{adj\}|(?<![A-Za-z])(?:abs|sqrt|sin|cos|tan|min|max)(?=[^a-z]|[a-z](?![a-z]))/g

/** 「A は対称行列」・`{invertible} (A)`・A≻0 のように、行列の性質を言葉か記号で書いた行の文字 */
const worded = perText((source): readonly string[] | null => {
  const m = /^\s*([A-Z](?:\s*[,、と]\s*[A-Z])*)\s*は/.exec(source) ?? /^\s*\{invertible\}\s*\(?\s*([A-Z])\s*\)?\s*$/.exec(source) ?? /^\s*([A-Z])\s*[≻≽]\s*[0O]\s*$/.exec(source)
  return m === null ? null : (m[1].match(/[A-Z]/g) ?? null)
})

/** 等式・不等式の行が使う文字。読まない記号があれば null */
const lettersOf = perText((source): readonly string[] | null => {
  const said = worded(source)
  if (said !== null) return said
  const s = spelledMatrices(source).replace(/\^\(\s*T\s*\)/g, ' ')
  if (source.includes('\n') || !/[=≠<>≤≥⟂∥⊂⊆]/.test(s) || /[@{](?!det|tr|rank|dim|norm|adj|vec_|ell|alpha|beta|gamma|delta|lambda|theta|phi|mu|nu|rho|sigma|tau|omega|Sigma|Lambda|Gamma|Delta|Phi|Psi|Theta|Omega)/.test(s.replace(/@fracpart\(0\)/g, '0'))) return null
  if (/[⦃⟦[;∈∉∣…'ʹ∀∃"|]/.test(s.replace(/⦃0⦄/g, '0'))) return null
  const out = new Set<string>()
  const keep = (re: RegExp, by: (m: string) => string) => (t: string) => t.replace(re, (m) => (out.add(by(m)), ' '))
  let rest = s.replace(/⦃0⦄|@fracpart\(0\)/g, '0')
  // ベクトル AB は、点 A・B の文字
  rest = rest.replace(/\{vec_([A-Z])([A-Z])\}/g, (_, a: string, b: string) => {
    for (const p of [a, b]) if (p !== 'O') out.add(`vec_${p}`)
    return ' '
  })
  rest = keep(/\{vec_[a-z]\}/g, (m) => m.slice(1, -1))(rest)
  rest = rest.replace(WORDS, ' ')
  rest = keep(GREEK, (m) => m.replace(/[{}]/g, ''))(rest)
  rest = keep(/\{(?:Sigma|Lambda|Gamma|Delta|Phi|Psi|Theta|Omega)\}/g, (m) => m.slice(1, -1))(rest)
  rest = rest.replace(/\{?pi\}?/g, ' ')
  rest = keep(/[A-Za-z]_?\d/g, (m) => m.replace('_', ''))(rest)
  if (/[a-z]{4,}/.test(rest) || /[{}@]/.test(rest)) return null
  // 関数の値 f(x)・f(1) のある行は読まない
  if (/(?<![A-Za-z])[fgh]\s*\(/.test(rest)) return null
  for (const c of rest.match(/[A-Za-z]/g) ?? []) if (!'eiIEO'.includes(c)) out.add(c)
  return out.size > 0 ? [...out] : null
})

/** 行列の文にしか書かない形（転置・単位行列・行列式・AB と BA・P⁻¹AP・行列とベクトルの積） */
function matrices(rows: readonly string[]): boolean {
  if (rows.some((r) => worded(r) !== null)) return true
  const all = rows.map((r) => tight(spelledMatrices(r)))
  if (all.some((s) => /\^\((?:T|\+)\)|@det|@tr|@rank|\{adj\}|(?<![A-Za-z{])[IEO](?![A-Za-z_({])|[A-DF-HJ-NP-Z](?:\^\([^()]*\))?\{vec_/.test(s) && /[A-DF-HJ-NP-SU-Z]/.test(s))) return true
  const pairs = new Set(all.flatMap((s) => [...s.matchAll(/(?<![A-Za-z_])(?=([A-Z])([A-Z])(?![A-Za-z_]))/g)].map((m) => m[1] + m[2])))
  if ([...pairs].some((p) => p[0] !== p[1] && pairs.has(p[1] + p[0]))) return true
  // A²=A の下の Aⁿ=A
  const capitals = new Set(all.flatMap((s) => s.match(/[A-Z]/g) ?? []))
  if (capitals.size === 1 && all.some((s) => /[A-Z]\^\(/.test(s) && s.split('=').every((t) => /[A-Z]/.test(t)))) return true
  // 大文字だけの文 A=BC・B²=B の BA=A（V=IR のように、どの行も文字を決めるだけなら数）
  if (pairs.size > 0 && all.every((s) => /^[A-Z\d()+\-*=^]+$/.test(s) && !s.includes('I')) && all.slice(0, -1).some((s) => !/^[A-Z]=/.test(s))) return true
  // P⁻¹AP・PDP⁻¹・Av=λv・Ax=b
  return all.some((s) => /([A-Z])\^\(-1\)[A-Z](?:\^\([^()]*\))?\1|([A-Z])[A-Z](?:\^\([^()]*\))?\2\^\(-1\)/.test(s) || /^([A-Z])([a-z])=\{?(?:lambda|mu|alpha|beta)\}?\2$/.test(s) || /^[A-Z](?:\^\(T\))?[A-Z]?[xyzuvw]=(?:[a-z]|0)$/.test(s))
}

/** 内積・大きさ・根号・三角比のある文 */
const measured = (s: string) => /\{vec_|abs\(|sqrt\(|@norm\(|(?<![a-z])(?:sin|cos|tan)(?![a-z])/.test(s)
/** S=rs の S のような、大文字の数（AB と並ぶ大文字は、行列かもしれない） */
const capital = (s: string) => /[A-Z]/.test(s) && !/[A-Z]\s*[A-Z]|[∩∪⊂⊆⟂∅]/.test(s)
/** 文字の範囲だけの行 a>0。a²=b² の下の a=b は、これが無いと偽になる */
const range = (s: string) => /^\{?[a-z]+\}?[<>≠](?:=)?0$/.test(tight(s))
const sized = (s: string) => s.includes('@dim')

/** `name=数` だけの行（スライダーになる行）か */
const value = (s: string) => /^[A-Za-z]_?\d?=-?[\d.]+$/.test(tight(s))

/** 写像の行 D:V→V, p↦p' が決める名前。下の D³=O の D は、どの行列でもの文字でない */
const mapped = perText((source): string | null => {
  const m = /^@arrow([A-Za-z])=|^([A-Za-z]):[^=]*→/.exec(tight(source))
  return m === null ? null : (m[1] ?? m[2])
})

/** 行 `at` の文に渡す、上の行の番号 */
export function conditionRowsFor(rows: readonly (string | null)[], at: number, values: ReadonlySet<string>): number[] {
  const own = rows[at] ?? null
  const mine = own === null ? null : lettersOf(own)
  // 単位行列・零行列の名前 E・I・O も、スライダーの値があれば数
  const numeric = (r: string) => ['E', 'I', 'O'].some((n) => values.has(n) && new RegExp(`(?<![A-Za-z{@_])${n}(?![a-z_(])`).test(r))
  if (own === null || mine === null || numeric(own) || worded(own) !== null || mine.some((n) => values.has(n) || rows.some((r) => r !== null && mapped(r) === n))) return []
  const letters = new Set(mine)
  const out: number[] = []
  for (let grown = true; grown; ) {
    grown = false
    for (let k = 0; k < at; k++) {
      const r = rows[k]
      const by = r === null || out.includes(k) || value(r) || numeric(r) ? null : lettersOf(r)
      if (by === null || !by.some((n) => letters.has(n)) || by.some((n) => values.has(n))) continue
      out.push(k)
      by.forEach((n) => letters.add(n))
      grown = true
    }
  }
  const all = [...out.map((k) => rows[k]!), own]
  // A'=-A の ' は、行列の印があるときだけ転置（無ければ微分方程式の行）
  if (all.some((r) => r.includes("'")) && !transposes(all)) return []
  // 座標の式 x²+y²=1 は図の行なので、行列・ベクトルの文のときだけ
  // x=r cos θ・y=r sin θ の行の下の x²+y²=r² は、x・y の値を決めた文（ほかの文字の無い x²+y²=1 は図形のまま）
  const moved = all.slice(0, -1).map((s) => /^([xyz])=([^xyz]+)$/.exec(tight(s))?.[1]).filter((n) => n !== undefined)
  const other = mine.some((n) => !'xyz'.includes(n))
  const coordinates = all.some((s) => (lettersOf(s) ?? []).some((n) => 'xyz'.includes(n) && !(other && moved.includes(n))) && !s.includes('{vec_')) && !/[xyz]_\d/.test(own)
  return out.length > 0 && out.length <= 8 && (matrices(all) || all.some(sized) || (!coordinates && (moved.length > 0 || all.some(measured) || all.slice(0, -1).some(range) || /[a-z]_\d/.test(own) || (capital(own) && all.slice(0, -1).some(capital))))) ? out.sort((a, b) => a - b) : []
}

/** ほかの行の条件になりうる、行列・ベクトルの行か */
export const isConditionRow = (source: string) => lettersOf(source) !== null && !value(source) && (matrices([source]) || measured(source) || /[∩⊂⊆⟂]/.test(source) || /(?<![A-Za-z])[A-Z][A-Z]/.test(source))
