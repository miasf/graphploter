// 公式の行に、その前提の行を渡す（読む側は core/src/textbook/chance.rs と letter_rows.rs）。どちらも名前を決める行ではないので、定義としては渡らない
//
// | 行 | 渡す行 |
// |---|---|
// | P(A∪B)=P(A)+P(B)・V[X+Y]=V[X]+V[Y] | A∩B=∅・A⊂B・X⟂Y・{Omega}=A∪B |
// | P(abs(X-mu)>=k sigma)<=1/k^2・rho(X,Y)=0 | 上の行の、同じ確率変数の符号と平均などの名前 X>=0・E[X]=mu・V[X]=sigma^2・{Cov}(X,Y)=0（chanceRows.ts） |
// | (a-m)^2+(b-m)^2=(a-b)^2/2 | m=(a+b)/2（a・b の値が決まっていない式） |
// | {alpha}^(2)+{beta}^(2)=5 | {alpha}+{beta}=3・{alpha}{beta}=2（上の行の、値の決まっていない文字の等式。core/src/textbook/given_equations.rs） |
// | sin(A+B)=sin C | A+B+C=pi（core/src/textbook/angle_equations.rs） |

import { perText } from '../perText.ts'
import { chanceClaim, chancePremise, chancePremisesFor, isSourceRow, sourceRowsFor } from './chanceRows.ts'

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

const GREEK = 'alpha|beta|gamma|delta|lambda|theta|phi|mu|nu|rho|sigma|tau|omega'
const TRIG = /(?<![A-Za-z])(?:sin|cos|tan|cot|sec|csc)(?![a-z])/g
/** 座標でない文字の、四則と累乗（と三角関数）だけの等式なら、その文字。三角形の角 A+B+C=pi の大文字も */
const equated = perText((source): readonly string[] | null => {
  const s = tight(source)
  const trig = source.search(TRIG) >= 0
  const angles = trig || /^[A-Z\d+\-*/().]+=[\d*/().{}]*pi[\d*/().{}]*$/.test(s)
  if (!(trig ? /^[^=≠]+(?:=[^=≠]+)+$/ : /^[^=≠]+[=≠][^=≠]+$/).test(s) || !/^[\w{}()+\-*/^.=≠·]+$/.test(s) || s.includes('_') || /^\{?[a-z]+\}?=-?[\d.]+$/.test(s)) return null
  const greek = new RegExp(`\\{?(?:${GREEK})\\}?(?![a-z])`, 'g')
  const plain = angles ? source.replace(TRIG, ' ').replace(/sqrt|\{?pi\}?(?![a-z])/g, ' ') : s
  const capitals = angles ? (plain.match(/[A-DF-HK-Z]/g) ?? []) : []
  const rest = plain.replace(greek, ' ').replace(/[A-DF-HK-Z]/g, (c) => (angles ? ' ' : c))
  if (/[A-Zxyzei{}]|[a-z]\(.*,|[fghu]\(/.test(rest) || /[a-z]{4}/.test(rest)) return null
  const out = new Set([...(plain.match(greek) ?? []).map((g) => g.replace(/[{}]/g, '')), ...capitals, ...(rest.match(/[a-z]/g) ?? [])])
  return out.size > 0 ? [...out] : null
})

/** ほかの行の前提になりうる行か */
export const isPremiseRow = (source: string | null) => source !== null && !source.includes('\n') && (relation(tight(source)) || chancePremise(source) || isSourceRow(source) || named(source) !== null || equated(source) !== null)

/** 行 `at` に渡す前提の行の番号。`values` は値の決まっている名前（スライダー） */
export function premiseRowsFor(rows: (string | null)[], at: number, values: ReadonlySet<string>): number[] {
  const own = rows[at] ?? null
  if (own === null || own.includes('\n')) return []
  if (!/[=<>≤≥≠]/.test(own)) return sourceRowsFor(rows, at, values)
  let text = tight(own)
  const out: number[] = []
  if (chance(text) || chanceClaim(own)) rows.forEach((r, k) => r !== null && k !== at && !r.includes('\n') && relation(tight(r)) && out.push(k))
  out.push(...chancePremisesFor(rows, at, values).filter((k) => !out.includes(k)))
  out.push(...sourceRowsFor(rows, at, values).filter((k) => !out.includes(k)))
  // 上の行の等式のうち、文字でつながるもの
  const letters = new Set(equated(own) ?? [])
  if (letters.size > 0 && ![...letters].some((n) => values.has(n))) {
    for (let grown = true; grown; ) {
      grown = false
      rows.slice(0, at).forEach((r, k) => {
        const by = r === null || r.includes('\n') || out.includes(k) || named(r) !== null ? null : equated(r)
        if (by === null || !by.some((n) => letters.has(n)) || by.some((n) => values.has(n))) return
        out.push(k)
        by.forEach((n) => letters.add(n))
        grown = true
      })
    }
  }
  if (named(own) !== null) return out.sort((a, b) => a - b)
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
