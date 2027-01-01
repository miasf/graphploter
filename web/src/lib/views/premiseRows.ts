// 公式の行に、その前提の行を渡す（読む側は core/src/textbook/chance.rs と letter_rows.rs）。どちらも名前を決める行ではないので、定義としては渡らない
//
// | 行 | 渡す行 |
// |---|---|
// | P(A∪B)=P(A)+P(B)・V[X+Y]=V[X]+V[Y] | A∩B=∅・A⊂B・X⟂Y |
// | (a-m)^2+(b-m)^2=(a-b)^2/2 | m=(a+b)/2（a・b の値が決まっていない式） |

import { perText } from '../perText.ts'

const tight = perText((s) => s.replace(/\s+/g, ''))
/** 確率・期待値・分散・共分散を使う行か */
const chance = (s: string) => /(?<![A-Za-z{@_])P\(|@prob\(|(?<![A-Za-z{@_])[EV]\[|@mean\(|@var\(|\{(?:Var|Cov|Corr)\}\(|(?<![A-Za-z{@_])(?:Var|Cov|Corr)\(/.test(s)
/** 大文字の事象・確率変数だけの関係 A∩B=∅・A⊂B・X⟂Y */
const relation = (s: string) => /^(?:[A-Z](?:_\d|\d)?|[∩∪∅=⊆⊂⟂()]|\{Omega\})+$/.test(s) && (/[⟂⊆⊂]/.test(s) || /=∅$/.test(s)) && !/^[A-Z](?:_\d|\d)?=/.test(s)
const named = perText((source): Readonly<{ name: string; by: string }> | null => {
  const m = /^([a-wA-DF-HJ-Z]|[a-z]\d|conj\([a-v]\)|\{(?:bar_\w|hat_\w|mu|sigma|lambda|alpha|beta|gamma|delta|theta|rho|omega)\}|mu|sigma|theta|rho|phi)=([^=<>≤≥≠∈@⟦[{;,⦃]+)$/.exec(tight(source))
  return m === null || !/[a-z]/.test(m[2]) ? null : { name: m[1], by: m[2] }
})
const mentions = (s: string, name: string) => new RegExp(String.raw`(?<![A-Za-z{@_])${name.replace(/[{}()]/g, '\\$&')}(?![\w}])`).test(s)

/** ほかの行の前提になりうる行か */
export const isPremiseRow = (source: string | null) => source !== null && !source.includes('\n') && (relation(tight(source)) || named(source) !== null)

/** 行 `at` に渡す前提の行の番号。`values` は値の決まっている名前（スライダー） */
export function premiseRowsFor(rows: (string | null)[], at: number, values: ReadonlySet<string>): number[] {
  const own = rows[at] ?? null
  if (own === null || own.includes('\n') || !/[=<>≤≥≠]/.test(own)) return []
  let text = tight(own)
  const out: number[] = []
  if (chance(text)) rows.forEach((r, k) => r !== null && k !== at && !r.includes('\n') && relation(tight(r)) && out.push(k))
  if (named(own) !== null) return out
  // 使う名前の行と、その右辺が使う名前の行
  for (let grown = true; grown; ) {
    grown = false
    rows.forEach((r, k) => {
      const row = r === null || k === at || r.includes('\n') || out.includes(k) ? null : named(r)
      if (row === null || values.has(row.name) || !mentions(text, row.name) || mentions(row.by, row.name)) return
      out.push(k)
      text += ` ${row.by}`
      grown = true
    })
  }
  return out.sort((a, b) => a - b)
}
