// 名前の種類だけを決める行を、その種類を使う主張の条件として渡す（premiseRows.ts の一覧から使う。読む側は core/src/declaration_rows.rs）
//
// | 行 | 渡す行 |
// |---|---|
// | V[X+Y]=V[X]+V[Y] | X,Y は独立 |
// | (ab)^(-1)=a^(-1)b^(-1) | G は群（a・b の所属は書いていなくてよい） |
// | T(u+v)=T(u)+T(v)・@dim V=@dim @ker T+@rank T | T:V→W は線型 |
// | d(x,z)<=d(x,y)+d(y,z) | (X,d) は距離空間 |
// | f(A∩B)=f(A)∩f(B) | f:X→Y は全単射 |
// | sin {theta}>0 | {theta}∈((0,{pi})) |
// | a^(2)>0 | a∈ℝ,a≠0 |
//
// どれも名前を決める行ではないので、定義としては渡らない

import { perText } from '../perText.ts'
import { chanceClaim } from './chanceRows.ts'

const tight = perText((s) => s.replace(/\s+/g, ''))

type Kind = Readonly<{ kind: 'apart' | 'group' | 'linear' | 'metric' | 'map' | 'range' | 'number'; names: readonly string[] }>
const PREDICATE = '(?:は(.+?)(?:である|です|とする|とおく)?|を(.+)(?:とする|とおく))。?'
const SUBJECT = new RegExp(`^([^はを]+)${PREDICATE}$`)
const GREEK = '(?:alpha|beta|gamma|delta|lambda|theta|phi|varphi|psi|omega)'
const INTERVAL = new RegExp(String.raw`^\{?(${GREEK})\}?∈\(?[[(][^∈∣⦃]*,[^∈∣⦃]*[\])]\)?$`)

/** 種類を決める行なら、その種類と名前 */
const declared = perText((source): Kind | null => {
  if (source.includes('\n')) return null
  const s = tight(source)
  const said = SUBJECT.exec(s)
  if (said !== null) {
    const [who, word] = [said[1], said[2] ?? said[3]]
    if (/^(?:互いに)?独立(?:な.*|で同.*|同分布.*)?$/.test(word) && /^[A-Z]\d?(?:[,、と][A-Z]\d?)+$/.test(who)) return { kind: 'apart', names: who.split(/[,、と]/) }
    if (/^(?:有限|アーベル|可換|有限アーベル|巡回)?群(?:,[a-z](?:,[a-z])*∈[A-Z])?$/.test(word) && /^(?:[A-Z]|\{Gamma\})$/.test(who)) return { kind: 'group', names: [who] }
    const map = /^(\{\w+\}|[A-Za-z])(?::(.+)→(.+))?$/.exec(who)
    if (map !== null && /線[型形]/.test(word)) return { kind: 'linear', names: [map[1], map[2] ?? '', map[3] ?? ''] }
    if (map !== null && map[2] !== undefined && /^(?:全?単射|全射|準同型)(?:な?写像)?$/.test(word)) return { kind: 'map', names: [map[1]] }
    const pair = /^\([^,()]+,([^,()]+)\)$/.exec(who)
    if (pair !== null && word.endsWith('距離空間')) return { kind: 'metric', names: [pair[1]] }
    return null
  }
  const range = INTERVAL.exec(s)
  if (range !== null) return { kind: 'range', names: [range[1]] }
  // a∈ℝ,a≠0
  const mixed = /^([a-df-hj-v])∈[ℝℚℤ],\1(?:≠|[<>]=?|[≤≥])-?[\d.]+$/.exec(s)
  return mixed === null ? null : { kind: 'number', names: [mixed[1]] }
})

/** 2 つ以上の文字の範囲 a>0,b>0 の文字 */
const several = perText((source): readonly string[] | null => {
  const s = tight(source)
  return /^[a-df-hj-v](?:≠|[<>]=?|[≤≥])-?[\d.]+(?:,[a-df-hj-v](?:≠|[<>]=?|[≤≥])-?[\d.]+)+$/.test(s) ? s.split(',').map((p) => p[0]) : null
})

/** 群の元の積だけの等式（数の係数・和・関数の名前は無い） */
const product = (s: string) => /^[a-z()^\-=\dnkm·]+$/.test(s) && s.includes('=') && !/(?:^|=)[xyz](?:=|$)/.test(s) && !/(?:^|[=(·])\d|[a-z]{4}/.test(s.replace(/\^\([^()]*\)/g, ''))
const has = (s: string, name: string, after = '') => new RegExp(String.raw`(?<![A-Za-z{@_])\{?${name.replace(/[{}]/g, '')}\}?${after}`).test(s)

/** 行 `s` が、種類 `k` の名前を使う主張か */
function uses(s: string, source: string, k: Kind): boolean {
  if (!/[=<>≤≥≠≅]/.test(s) || /は|→|∼/.test(s)) return false
  switch (k.kind) {
    case 'apart':
      return chanceClaim(source) && k.names.some((n) => s.includes(n))
    case 'group':
      return product(s)
    case 'linear':
      return has(s, k.names[0], String.raw`\(`) || (/@dim|@rank/.test(s) && (/@(?:ker|rank)|Im/.test(s) ? new RegExp(String.raw`(?:@ker|@rank|Im)\(?\{?${k.names[0].replace(/[{}]/g, '')}`).test(s) : k.names.slice(1).some((n) => n !== '' && s.includes(`@dim${n}`))))
    case 'metric':
      return has(s, k.names[0], String.raw`\([^()]*,`)
    case 'map':
      return has(s, k.names[0], String.raw`(?:\^\(-1\))?\(`) || new RegExp(String.raw`(?:@ker|Im)\(?\{?${k.names[0].replace(/[{}]/g, '')}`).test(s)
    case 'range':
    case 'number':
      return k.names.some((n) => has(s, n, n.length > 1 ? '(?![a-z(])' : '')) && !isDeclaredRow(source) && !/^(?:[xyzr]|[a-z]\([a-z,]+\))=/.test(s)
  }
}

/** ほかの行の条件になりうる、種類を決める行か */
export const isDeclaredRow = (source: string | null) => source !== null && (declared(source) !== null || several(source) !== null)

/** 行 `at` に渡す、上の宣言の行の番号。`values` は値の決まっている名前（スライダー） */
export function declaredRowsFor(rows: readonly (string | null)[], at: number, values: ReadonlySet<string>): number[] {
  const own = rows[at] ?? null
  if (own === null || own.includes('\n')) return []
  const s = tight(own)
  return rows.slice(0, at).flatMap((r, k) => {
    // 一部の文字にだけ値のある a>0,b>0 は、値の無い文字の条件
    const some = r === null ? null : several(r)
    const open = some !== null && some.some((n) => values.has(n)) ? some.filter((n) => !values.has(n)) : []
    const d = r === null ? null : open.length > 0 ? ({ kind: 'number', names: open } as const) : declared(r)
    return d !== null && uses(s, own, d) ? [k] : []
  })
}
