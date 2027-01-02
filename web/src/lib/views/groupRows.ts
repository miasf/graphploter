// 図・スライダーになる行に、上の条件の行を `@given(…)` で包んで渡す（読む側は core/src/row_groups.rs。kc47）
//
// | 行 | 渡す上の行 |
// |---|---|
// | a=2（スライダーになる行） | p(1)=0・p(2)=0（p(x)=x^3+ax+b の a を通してつながる条件）と、値を決めた行 |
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

/** 座標だけの、グラフでない等式・不等式（x^2+y^2=16・((x)/(2))=((y)/(3))）か。z だけの式は複素数のことが多く、y(0)=3・cosh x=… は関数の行 */
const onCoordinates = perText((source) => {
  const s = tight(source)
  return RELATION.test(s) && !/[@⦃⟦∈⇒⇔∧∨;,'_]/.test(s) && namesOf(source).size === 0 && !/^[xyzwr]=|^[a-z]+\s+x=|[xyz]'*\([-\d]|(?<![a-z])[iw](?![a-z])|@/.test(source.trim().replace(/\s*=\s*/g, '=')) && coordinates(source).some((c) => c !== 'z')
})
/** 座標の値を決めた行 x=sqrt(5)+1 の座標 */
const settledCoordinate = perText((source): string | null => {
  const m = /^([xyz])=([^=<>≤≥≠]+)$/.exec(tight(source))
  return m !== null && namesOf(m[2]).size === 0 && coordinates(m[2]).length === 0 && !/[@⦃⟦,]/.test(m[2]) ? m[1] : null
})
/** 関数を決める行 y=…・y(x)=…・N(t)=… の名前 */
const functionHead = perText((source): string | null => /^([A-Za-z]|\{\w+\})(?:\((?:[a-z]|\{\w+\})\))?=[^=<>≤≥≠]+$/.exec(tight(source))?.[1] ?? null)
const escaped = (n: string) => n.replace(/[{}]/g, '\\$&')
/** 行が f の導関数 f'・@diff(t,2) f を使うか（数での値 f'(0) は除く） */
const differentiates = (s: string, f: string) =>
  new RegExp(String.raw`@diff\([^()]*\)${escaped(f)}(?![A-Za-z_])|(?<![{_])${escaped(f)}'+(?!'|\([^a-z]*\))`).test(s)
/** 行が f の数での値 f(0)・f'(0) の条件か */
const initial = (s: string, f: string) => new RegExp(String.raw`^${escaped(f)}'*\([^a-z()]*(?:pi[^a-z()]*)?\)=[^=<>≤≥≠]+$`).test(s)

/**
 * 行 `at` に包んで渡す上の行の文。`rows` は一覧の全部の行（スライダーの行も）、`param` はスライダーの行か
 */
export function groupRowsFor(rows: readonly (string | null)[], param: readonly boolean[], at: number): string[] {
  const own = rows[at] ?? null
  if (own === null || own.includes('\n') || at === 0 || !RELATION.test(own)) return []
  const s = tight(own)
  const above = rows.slice(0, at).map((r) => (r === null || r.includes('\n') ? null : r))
  const out = new Set<number>()
  const pick = (test: (source: string, k: number) => boolean) => above.forEach((r, k) => r !== null && test(r, k) && out.add(k))

  // 三角形
  if (above.some((r) => r !== null && tight(r) === TRIANGLE) && /[a-cA-CRSrs]/.test(s)) pick((r, k) => param[k] || tight(r) === TRIANGLE)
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
        const fits = !param[k] && !out.has(k) && functionHead(r) !== f && (definitionHead(r) !== null ? reach.has(definitionHead(r)!.name) : isLinkedRow(r) && mine.length > 0 && mine.every((n) => reach.has(n)))
        if (fits) mine.forEach((n) => reach.add(n))
        return fits
      })
    }
  }
  // 座標の値と、座標だけの条件
  if (!param[at] && onCoordinates(own)) {
    const mine = new Set(coordinates(own))
    const settled = new Set(above.flatMap((r) => (r === null ? [] : (settledCoordinate(r) ?? []))))
    if ([...mine].every((c) => settled.has(c))) pick((r) => mine.has(settledCoordinate(r) ?? ''))
    else if (settled.size === 0) pick((r) => onCoordinates(r))
  }
  // 合成関数の偏微分
  if (/@diff\(|[a-z]_\([a-z]+\)/.test(s) && above.some((r) => r !== null && /^[a-z]=[a-zA-Z]\(x,y\)$/.test(tight(r)))) pick((r) => /^[xy]=[^=<>≤≥≠]+$/.test(tight(r)))
  // 値の結論 a=2
  if (param[at]) conclusion(above, param, own).forEach((k) => out.add(k))
  return [...out].sort((a, b) => a - b).map((k) => `@given(${tight(above[k]!) === TRIANGLE ? TRIANGLE : above[k]!.trim()})`)
}

/** スライダーの行 a=2 の a に、定義を通してつながる条件の行と、値を決めた行。条件が無ければ空 */
function conclusion(above: readonly (string | null)[], param: readonly boolean[], own: string): number[] {
  const name = [...namesOf(own.slice(0, own.indexOf('=')))][0]
  if (name === undefined || asEquality(own) === own) return []
  const valued = new Set(above.flatMap((r, k) => (r !== null && param[k] ? [...namesOf(r.slice(0, r.indexOf('=')))] : [])))
  if (valued.has(name)) return []
  const reach = new Set([name])
  const out: number[] = []
  for (let size = 0; size !== reach.size + out.length; ) {
    size = reach.size + out.length
    above.forEach((r, k) => {
      if (r === null || param[k] || out.includes(k)) return
      const head = definitionHead(r)
      if (head !== null) {
        // f(x)=ax+b の a を使う f の条件も、f を使う条件の a も
        if (reach.has(head.name) || head.uses.some((n) => reach.has(n) && !valued.has(n))) [head.name, ...head.uses].forEach((n) => !valued.has(n) && reach.add(n))
        return
      }
      const mine = [...namesOf(r)]
      if (!isLinkedRow(r) || !mine.some((n) => reach.has(n))) return
      out.push(k)
      mine.forEach((n) => !valued.has(n) && reach.add(n))
    })
  }
  return out.length === 0 ? [] : [...out, ...above.flatMap((r, k) => (r !== null && param[k] ? [k] : []))]
}
