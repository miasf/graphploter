// 図・スライダーになる行に、上の条件の行を `@given(…)` で包んで渡す（読む側は core/src/row_groups.rs。kc47）
//
// | 行 | 渡す上の行 |
// |---|---|
// | a=2（スライダーになる行）・a+b=-3 | p(1)=0・p(2)=0（p(x)=x^3+ax+b の a を通してつながる条件）と、値を決めた行 |
// | x=3（直線） | 2x+3y=12・x-y=1（座標だけの条件） |
// | y=3e^(x^2)・N(t)=N_0e^(-kt) | y'=2xy・y(0)=3（その関数の微分方程式と、初期条件） |
// | x^2+y^2=16 | x=sqrt(5)+sqrt(3)・y=sqrt(5)-sqrt(3)、座標だけの条件 x/2=y/3=z/4 |
// | cos A=2/3・a=7（△ABC の行がある） | △ABC と、値を決めた行 |
// | @diff(u) z=@diff(x) f+@diff(y) f | x=u+v・y=u-v |
//
// 包んだ行は、ほかの段には見えない。並べて描いた曲線・値を動かすスライダーとしての読み方は、渡しても変わらない（説明の文が 1 つ増えるだけ）

import { perText } from '../perText.ts'
import { asEquality } from '../repeatedValue.ts'
import { coordinates, definitionHead, isLinkedRow, namesOf } from './linkedRows.ts'

const tight = perText((s) => s.replace(/\s+/g, ''))
const RELATION = /[=<>≤≥≠]/
const TRIANGLE = '△ABC'
/** 辺（か正弦）の比の行 a/5=b/7=c/8・a:b:c=5:7:8・sin A:sin B:sin C=5:7:8 */
const RATIO = /^(?:\(\((?:sin)?[aA]\)\/\([^=:]+\)\)=\(\((?:sin)?[bB]\)\/\([^=:]+\)\)=\(\((?:sin)?[cC]\)\/\([^=:]+\)\)|(?:a:b:c|sinA:sinB:sinC)=[^=:]+:[^=:]+:[^=:]+)$/
/** 上の行 P(x)=… で関数と決めた大文字 P・E・V も入れた、行の名前（決めていない P( は確率） */
const named = (r: string, above: readonly (string | null)[]): string[] => [
  ...namesOf(r), ...['P', 'E', 'V'].filter((n) => new RegExp(`(?<![A-Za-z{@_])${n}'*\\(`).test(tight(r)) && above.some((t) => t !== null && new RegExp(`^${n}\\([a-z]\\)=`).test(tight(t)))),
]

/** 座標だけの、グラフでない等式・不等式（x^2+y^2=16・((x)/(2))=((y)/(3))）か。z だけの式は複素数のことが多く、y(0)=3・cosh x=… は関数の行 */
const onCoordinates = perText((source) => {
  const s = tight(source)
  return RELATION.test(s) && !/[⦃⟦∈⇒⇔∧∨;,'_]/.test(s) && namesOf(source).size === 0 && !/^[xyzwr]=|^[a-z]+\s+x=|[xyz]'*\([-\d]|(?<![a-z])[iw](?![a-z])|@(?!logbase\()/.test(source.trim().replace(/\s*=\s*/g, '=')) && coordinates(source).some((c) => c !== 'z')
})
/** 座標の値を決めた行 x=sqrt(5)+1 の座標 */
const settledCoordinate = perText((source): string | null => {
  const m = /^([xyz])=([^=<>≤≥≠]+)$/.exec(tight(source))
  return m !== null && namesOf(m[2]).size === 0 && coordinates(m[2]).length === 0 && !/[@⦃⟦,]/.test(m[2]) ? m[1] : null
})
/** 関数を決める行 y=…・y(x)=…・N(t)=… の名前 */
const functionHead = perText((source): string | null => /^([A-Za-z]|\{\w+\}|theta|phi|psi|rho)(?:\((?:[a-z]|\{\w+\})\))?=[^=<>≤≥≠]+$/.exec(tight(source))?.[1] ?? null)
const escaped = (n: string) => n.replace(/[{}]/g, '\\$&')
/** 行が f の導関数 f'・@diff(t,2) f を使うか（数での値 f'(0) は除く） */
const differentiates = (s: string, f: string) =>
  new RegExp(String.raw`@diff\([^()]*\)${escaped(f)}(?![A-Za-z_])|(?<![{_])${escaped(f)}'+(?!'|\([^a-z]*\))`).test(s)
/** 行が f の数での値 f(0)・f'(0) の条件か */
const initial = (s: string, f: string) => new RegExp(String.raw`^${escaped(f)}'*\([^a-z()]*(?:pi[^a-z()]*)?\)=[^=<>≤≥≠]+$`).test(s)

/**
 * 行 `at` に包んで渡す上の行の番号。`rows` は一覧の全部の行（スライダーの行も）、`param` はスライダーの行か
 */
function numbersOf(rows: readonly (string | null)[], param: readonly boolean[], at: number): number[] {
  const own = rows[at] ?? null
  if (own === null || own.includes('\n') || at === 0 || !RELATION.test(own)) return []
  const s = tight(own)
  const above = rows.slice(0, at).map((r) => (r === null || r.includes('\n') ? null : r))
  const out = new Set<number>()
  const pick = (test: (source: string, k: number) => boolean) => above.forEach((r, k) => r !== null && test(r, k) && out.add(k))

  // 三角形
  if (above.some((r) => r !== null && tight(r) === TRIANGLE) && /[a-cA-CRSrs]/.test(s)) pick((r, k) => param[k] || tight(r) === TRIANGLE || RATIO.test(tight(r)))
  // 微分方程式の解の式
  const f = param[at] ? null : functionHead(own)
  if (f !== null && !differentiates(s, f) && above.some((r) => r !== null && differentiates(tight(r), f))) {
    pick((r) => differentiates(tight(r), f) || initial(tight(r), f))
    // 式の文字を決める行 ω=√(k/m) と、その文字の条件 ω²=k/m・k>0
    const reach = new Set(namesOf(own))
    reach.delete(f.replace(/[{}]/g, ''))
    for (let size = 0; size !== out.size; ) {
      size = out.size
      pick((r, k) => {
        const mine = [...namesOf(r)]
        const fits = !param[k] && !out.has(k) && functionHead(r) !== f && (definitionHead(r) !== null ? reach.has(definitionHead(r)!.name) : isLinkedRow(r) && mine.some((n) => reach.has(n)))
        if (fits) mine.forEach((n) => reach.add(n))
        return fits
      })
    }
  }
  // 座標の値の結論 x=3
  if (!param[at] && settledCoordinate(own) !== null) pick((r) => onCoordinates(r))
  // 座標の値と、座標だけの条件
  if (!param[at] && onCoordinates(own)) {
    const mine = new Set(coordinates(own))
    const settled = new Set(above.flatMap((r) => (r === null ? [] : (settledCoordinate(r) ?? []))))
    if ([...mine].every((c) => settled.has(c))) pick((r) => mine.has(settledCoordinate(r) ?? ''))
    else if (settled.size === 0) pick((r) => onCoordinates(r))
  }
  // 合成関数の偏微分
  if (/@diff\(|[a-z]_\([a-z]+\)/.test(s) && above.some((r) => r !== null && /^(?![xy]=)[a-z](?:\(x,y\))?=[^=<>≤≥≠]*(?<![a-z])[xy](?![a-z])/.test(tight(r)))) pick((r) => /^[xy]=[^=<>≤≥≠]+$/.test(tight(r)))
  // 値の結論 a=2 と、定義を通した条件の下の a+b=-3
  if (param[at] || throughDefinitions(above, own)) conclusion(above, param, own).forEach((k) => out.add(k))
  return [...out].sort((a, b) => a - b)
}

/** 行 `at` に包んで渡す上の行の文 */
export const groupRowsFor = (rows: readonly (string | null)[], param: readonly boolean[], at: number): string[] =>
  numbersOf(rows, param, at).map((k) => `@given(${tight(rows[k]!) === TRIANGLE ? TRIANGLE : rows[k]!.trim()})`)

/** 行 `at` の結論（a=2・a+b=-3）の条件になっている上の行の番号（値の決まっていない文字があっても、誤りではない行） */
export function groupPremisesFor(rows: readonly (string | null)[], param: readonly boolean[], at: number): number[] {
  const own = rows[at] ?? null
  if (own === null || own.includes('\n') || !(param[at] || throughDefinitions(rows.slice(0, at), own))) return []
  return numbersOf(rows, param, at).filter((k) => !param[k] && definitionHead(rows[k]!) === null)
}

/** 数の文字だけの等式・不等式 a+b=-3 で、その文字を使う定義 p(x)=x^2+ax+b・a_(n)=a+(n-1)d が上にあるか */
function throughDefinitions(above: readonly (string | null)[], own: string): boolean {
  const mine = [...namesOf(own)]
  if (mine.length === 0 || !mine.every((n) => /^(?:[a-z]|[a-z]{2,7})$/.test(n)) || coordinates(own).length > 0 || definitionHead(own) !== null || /[@⦃⟦⇒⇔∈,;']/.test(own)) return false
  return above.some((r) => r !== null && /^[^=]*\(/.test(r) && (definitionHead(r)?.uses ?? []).some((n) => mine.includes(n)))
}

/** 条件の行か。π r^2=9π（極座標の曲線とも読める）・文字の積 abc=6（1 つの名前とも読める）・ベクトルの平行も */
const conditions = (r: string) => isLinkedRow(r) || /^\{vec_\w\}[∥⟂]\{vec_\w\}$/.test(tight(r)) || (definitionHead(r) === null && RELATION.test(r) && coordinates(r).length === 0 && namesOf(r).size > 0 && !namesOf(r).has('theta') && (namesOf(r).has('r') || /^(?!alpha|beta|gamma|delta|theta|phi|mu|nu|rho|sigma|tau|lambda|omega|pi)[a-z]{2,4}=/.test(tight(r))))
/** 一般項の行 a_(n)=a+(n-1)d の、数列の名前と右辺の文字 */
const general = perText((r): Readonly<{ name: string; uses: readonly string[] }> | null => {
  const m = /^([a-z])_\(([a-z])\)=([^=<>≤≥≠]+)$/.exec(tight(r))
  return m === null || m[3].includes('_(') || m[3].includes('@') ? null : { name: m[1], uses: [...namesOf(m[3])].filter((n) => n !== m[2]) }
})

/** スライダーの行 a=2 の a（か、主張の文字）に、定義を通してつながる条件の行と、値を決めた行。条件が無ければ空 */
function conclusion(above: readonly (string | null)[], param: readonly boolean[], own: string): number[] {
  const claim = definitionHead(own) === null
  const mine = [...namesOf(claim ? own : own.slice(0, own.indexOf('=')))]
  if (mine.length === 0 || (!claim && asEquality(own) === own)) return []
  const valued = new Set(above.flatMap((r, k) => (r !== null && param[k] ? [...namesOf(r.slice(0, r.indexOf('=')))] : [])))
  if (mine.every((n) => valued.has(n))) return []
  const reach = new Set(mine)
  const out: number[] = []
  // a_n=a+(n-1)d の下の a_3=7 は、値でなく条件
  above.forEach((r) => {
    const g = r === null ? null : general(r)
    if (g === null || !g.uses.some((n) => reach.has(n))) return
    above.forEach((t, k) => t !== null && !out.includes(k) && new RegExp(`^${g.name}_\\(?\\d+\\)?=[^=<>≤≥≠]+$`).test(tight(t)) && out.push(k))
    g.uses.forEach((n) => reach.add(n))
  })
  const terms = out.length > 0
  for (let size = 0; size !== reach.size + out.length; ) {
    size = reach.size + out.length
    above.forEach((r, k) => {
      if (r === null || param[k] || out.includes(k) || general(r) !== null) return
      const head = definitionHead(r)
      if (head !== null) {
        // f(x)=ax+b の a を使う f の条件も、f を使う条件の a も
        if (reach.has(head.name) || head.uses.some((n) => reach.has(n) && !valued.has(n))) [head.name, ...head.uses].forEach((n) => !valued.has(n) && reach.add(n))
        return
      }
      const mine = named(r, above)
      if (!(conditions(r) || (mine.length > 0 && /^[PEV]'*\([^a-zA-Z]*\)=/.test(tight(r)))) || !mine.some((n) => reach.has(n))) return
      out.push(k)
      mine.forEach((n) => !valued.has(n) && reach.add(n))
    })
  }
  return out.length === 0 ? [] : [...out, ...above.flatMap((r, k) => (r !== null && (param[k] || (terms && general(r) !== null)) ? [k] : []))]
}
