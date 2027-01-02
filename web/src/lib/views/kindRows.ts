// 値だけの行 |z|^2・sqrt(z^2) に、文字の種類（実数か複素数か）を決める上の行を渡す（premiseRows.ts の一覧から使う。読む側は core/src/letter_kinds.rs）
//
// | 行 | 渡す上の行 |
// |---|---|
// | abs(z)^(2) | Re z= Im z・conj(z) =-z・{arg} z=pi/4（複素数の記号） |
// | abs(z)^(2) | abs(z)=1・z^(n)=1・z^(2)+z+1=0（大きさと累乗根） |
// | sqrt(z^2)・cos 2 pi x | z>0（実数）・x∈ℤ |
// | abs(z)^(2) | z=x+iy・z=2e^(i theta)・w=((z-1)/(z+1))（名前を決める行。文字が残るので、定義としては渡らないことがある） |
//
// 宣言 z∈ℂ は、宣言として（declarations.ts）渡っている。
// 等式・不等式の行に渡す条件は、複素数の条件の決まり（complexPremises.ts）が選ぶ

import { perText } from '../perText.ts'

const tight = perText((s) => s.replace(/\s+/g, ''))
const WORDS = /@\w+|\{(?!omega|zeta|alpha|beta|gamma|lambda)\w+\}|(?<![A-Za-z{])(?:conj|abs|sqrt|arcsinh|arccosh|arctanh|arcsin|arccos|arctan|sinh?|cosh?|tanh?|cot|sec|csc|ln|log|exp|Re|Im|Arg|arg|pi)(?![a-z])/g
const NAME = /\{?(?<![A-Za-z])(?:alpha|beta|gamma|lambda|omega|zeta|xi|theta)\}?(?![a-z])|[a-z](?:_\d+)?/g

/** 行の中の文字（e・i を除く） */
const letters = perText((source): readonly string[] => [...new Set((source.replace(WORDS, ' ').match(NAME) ?? []).map((n) => n.replace(/[{}]/g, '')))].filter((n) => n !== 'e' && n !== 'i'))

/** 関係・集合・論理・演算の記号の無い、値だけの行か */
const valued = perText((source) => !source.includes('\n') && !/[=<>≤≥≠∈∉∣⇒⇔∧∨¬⦃⟦…∪∩⊂⊆∼→↦;,'はをが]|@/.test(source))

/** 文字の種類を決める、等式・不等式の行か */
const fixes = perText((source) => {
  const s = tight(source)
  // 座標の字の整数 x∈ℤ（宣言の図では使わないので、declarations.ts は渡さない）
  if (/^[xyzw](?:,[xyzw])*∈[ℤℕ]$/.test(s)) return true
  // 一部だけを除いた z∈ℂ∖{0} も
  if (/^[a-z](?:_\d+)?∈\(?[ℂℝ]∖⦃[^⦄]*⦄\)?$/.test(s)) return true
  if (source.includes('\n') || !/[=<>≤≥]/.test(s) || /[∈∣⇒⇔∧∨¬⦃⟦…;'→]|@|^[a-z]\([^()]*\)=/.test(s)) return false
  const sign = /conj\(|(?<![A-Za-z{])(?:Re|Im)[ (]|\{(?:Arg|arg)\}|(?<![A-Za-z{])[aA]rg[ (]/.test(source)
  const size = /^abs\((?:[zw](?:_\d+)?|\{?(?:omega|zeta)\}?)\)=[^xy]*$/.test(s)
  // 1 文字の多項式の等式 z^(3)=1。2 つ以上の文字の z=x^2+y^2 は座標の式
  const root = s.includes('^(') && /^(?:[zw](?:_\d+)?|\{?(?:omega|zeta)\}?|[\dnmk+\-*/^()=i])+$/.test(s) && !/^[zw]=/.test(s)
  const order = /^-?[\d.()/+\-]*(?:<=?|≤)?(?:[a-z](?:_\d+)?|\{\w+\})(?:(?:<=?|>=?|[≤≥])-?[\d.()/+\-]+)?$/.test(s) && /[<>≤≥]/.test(s)
  return sign || size || root || order
})

/** z=x+iy・z=2e^(i theta)・w=((z-1)/(z+1)) の左辺の名前。z=x^2+y^2 は空間のグラフなので読まない */
const plane = perText((source): string | null => {
  if (source.includes('\n')) return null
  const m = /^([zw](?:_\d+)?|\{?(?:omega|zeta)\}?)=([^=<>≤≥≠∈∣⇒⇔⦃⟦]+)$/.exec(tight(source))
  if (m === null || /@/.test(m[2])) return null
  const right = source.slice(source.indexOf('=') + 1).replace(WORDS, ' ')
  return /i/.test(right.replace(NAME, (n) => (n === 'i' ? n : ' '))) || letters(m[2]).some((n) => /^(?:[zw](?:_\d+)?|omega|zeta)$/.test(n)) ? m[1].replace(/[{}]/g, '') : null
})

/** ほかの行の文字の種類を決める行か */
export const isKindRow = (source: string) => fixes(source) || plane(source) !== null

/** 値だけの行 `at` に渡す、種類を決める上の行の番号。`values` は値の決まっている名前（スライダー） */
export function kindRowsFor(rows: readonly (string | null)[], at: number, values: ReadonlySet<string>): number[] {
  const own = rows[at] ?? null
  if (own === null || !valued(own)) return []
  const seen = new Set(letters(own).filter((n) => !values.has(n)))
  // w=(z-1)/(z+1) を通して使う z も
  for (let size = -1; size !== seen.size; ) {
    size = seen.size
    rows.forEach((r, k) => {
      const m = r === null || k === at ? null : /^([a-z](?:_\d+)?)=([^=<>]+)$/.exec(tight(r))
      if (m !== null && seen.has(m[1])) letters(m[2]).forEach((n) => !values.has(n) && seen.add(n))
    })
  }
  return rows.slice(0, at).flatMap((r, k) => (r !== null && ((fixes(r) && letters(r).some((n) => seen.has(n))) || seen.has(plane(r) ?? '')) ? [k] : []))
}
