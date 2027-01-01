// 公式の行に、上の行の条件を渡す決まりの続き（premiseRows.ts から呼ぶ）。名前を決める行でないので、定義としては渡らない
//
// | 行 | 渡す上の行 | 読む所（core/src/textbook/） |
// |---|---|---|
// | H(X,Y)=H(X)+H(Y)・I(X;Z)<=I(X;Y) | X⟂Y・X⟂Z∣Y・Y=f(X)・I(X;Y)=0 | information.rs |
// | @sum(i,1,n) p_(i) log … <= … | @sum(i,1,n) p_(i)=1・p_(i)>=0 | sum_inequalities.rs |
// | @sum(i,1,n) @sum(j,1,n) a_(ij)=… | a_(ij)=a_(ji) | symmetric_terms.rs |
// | f(n)=O(h(n)) | f(n)=O(g(n))・g(n)=O(h(n)) | growth_laws.rs |
// | E<=3V-6 | V-E+F=2・3F<=2E | written_graphs.rs |
// | @grad f(x)=Ax-b | A^(T)=A | quadratic_gradients.rs |
// | T(n)={Theta}(n log n) | T(n)=2T(n/2)+n・T(1)=0 | recurrence_claims.rs |

import { perText } from '../perText.ts'

const tight = perText((s) => s.replace(/\s+/g, ''))
const RELATION = /[=<>≤≥]/

/** エントロピー・相互情報量・KL の式 */
const information = (s: string) => /(?<![A-Za-z{@_\\])(?:H\([^()]*[A-Z]|I\([^()]*;|D\([^()]*∥)/.test(s)
/** 独立 X⟂Y・X⟂Y∣Z と、Y=f(X) */
const dependence = (s: string) => /^[A-Z](?:_\d)?(?:,[A-Z](?:_\d)?)*⟂[A-Z\d_,∣()]+$/.test(s) || /^[A-Z](?:_\d)?=[a-z]\([A-Z](?:_\d)?(?:,[A-Z](?:_\d)?)*\)$/.test(s)

/** 和が 1 の重みか、番号の付いた文字の範囲の行なら、その名前 */
const weight = (s: string): string | null =>
  /^@sum\(([a-z]),1,[a-z]\)(\{\w+\}|[a-z])_\(\1\)=1$/.exec(s)?.[2] ?? /^(\{\w+\}|[a-z])_\([a-z]\)(?:>=?0|≥0|∈[[(]0,1[\])])$/.exec(s)?.[1] ?? null
/** 対称・反対称の条件の名前 */
const symmetric = (s: string): string | null => {
  const m = /^([a-z])_\(([a-z]),?([a-z])\)=-?\1_\(([a-z]),?([a-z])\)$/.exec(s)
  return m !== null && m[2] === m[5] && m[3] === m[4] ? m[1] : null
}
/** 決めていない関数の漸近の主張 f(n)=O(g(n)) */
const growth = (s: string) => /^[a-zA-Z]\d?\([nx]\)[=∈](?:O|o|\{Omega\}|\{Theta\})\([a-zA-Z]\d?\([nx]\)\)$/.test(s)
/** 頂点・辺・面の数だけの 1 次式の関係 */
const faces = (s: string) => /^[\dVEF+\-*/().<>=≤≥]+$/.test(s) && RELATION.test(s) && /[VEF]/.test(s) && !/^[VEF]=[\d.]+$/.test(s)
const turned = (s: string): string | null => /^([A-Z])\^\(T\)=\1$/.exec(s)?.[1] ?? /^([A-Z])=\1\^\(T\)$/.exec(s)?.[1] ?? null
/** 自分を使う関数の漸化式 T(n)=…T(…)… の名前 */
const recursive = (s: string): string | null => {
  const m = /^([A-Za-z])\(([nkmN])\)=(.+)$/.exec(s)
  return m !== null && new RegExp(`(?<![A-Za-z{@_])${m[1]}\\(`).test(m[3]) ? m[1] : null
}

/** 条件・初めの項として、下の行に渡しうる行か */
export function isStatementPremise(source: string): boolean {
  const s = tight(source)
  return dependence(s) || (information(s) && RELATION.test(s)) || weight(s) !== null || symmetric(s) !== null || growth(s) || faces(s) || turned(s) !== null || recursive(s) !== null
}

/** 行 `at` に渡す、上の行の番号 */
export function statementRowsFor(rows: (string | null)[], at: number, values: ReadonlySet<string>): number[] {
  const own = rows[at] === null || rows[at] === undefined ? '' : tight(rows[at]!)
  if (own === '') return []
  const above = (test: (s: string) => boolean) => rows.slice(0, at).flatMap((r, k) => (r !== null && !r.includes('\n') && test(tight(r)) ? [k] : []))
  const uses = (name: string) => own.includes(`${name}_(`)
  const out = new Set<number>()
  const add = (v: number[]) => v.forEach((k) => out.add(k))
  if (information(own)) add(above((s) => dependence(s) || (information(s) && RELATION.test(s) && !s.includes('⇒') && !s.includes('⇔'))))
  if (own.includes('@sum(')) {
    add(above((s) => { const n = weight(s); return n !== null && uses(n) && weight(own) === null }))
    add(above((s) => { const n = symmetric(s); return n !== null && uses(n) }))
  }
  if (growth(own)) add(above(growth))
  if (faces(own) && !['V', 'E', 'F'].some((n) => own.includes(n) && values.has(n))) add(above(faces))
  if (own.startsWith('@grad') || own.startsWith('@bdiff(')) add(above((s) => { const n = turned(s); return n !== null }))
  // T(n) の漸化式と、T(1)=0。初めの項は下の行でもよい
  rows.forEach((r, k) => {
    const name = r === null ? null : recursive(tight(r))
    if (name === null || !new RegExp(`(?<![A-Za-z{@_])${name}\\(`).test(own)) return
    if (k !== at) out.add(k)
    rows.forEach((q, j) => q !== null && j !== at && new RegExp(`^${name}\\(\\d+\\)=`).test(tight(q)) && out.add(j))
  })
  return [...out].sort((a, b) => a - b)
}
