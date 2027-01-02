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
// | @norm(b)<=@norm(A)@norm(x) | Ax=b | matrix_norms.rs |
// | S=((h)/(6))(f(0)+…) | 同じ名前の上の行 S=((2M+T)/(3)) と、それが使う M=…・T=… | open_letters.rs |
// | @choicemax(x) f(x)=4 | x∈[0,2]・0<=x<=2 | best_over.rs |
// | T(n)={Theta}(n log n) | T(n)=2T(n/2)+n・T(1)=0 | recurrence_claims.rs |

import { perText } from '../perText.ts'

const tight = perText((s) => s.replace(/\s+/g, ''))
const RELATION = /[=<>≤≥]/

/** エントロピー・相互情報量・KL の式 */
const information = (s: string) => /(?<![A-Za-z{@_\\])(?:H\([^()]*[A-Z]|I\([^()]*;|D\([^()]*∥)/.test(s)
/** 独立 X⟂Y・X⟂Y∣Z と、Y=f(X)・X=Y・X_1=X_2（G=S_3 は群を決める行） */
const dependence = (s: string) => /^[A-Z](?:=[A-Z]|_\d=[A-Z]_\d)$/.test(s) || /^[A-Z](?:_\d)?(?:,[A-Z](?:_\d)?)*⟂[A-Z\d_,∣()]+$/.test(s) || /^[A-Z](?:_\d)?=[a-z]\([A-Z](?:_\d)?(?:,[A-Z](?:_\d)?)*\)$/.test(s)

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
const faces = (s: string) => /^(?:[\dVEF+\-*/().<>=≤≥]+|[\dvef+\-*/().<>=≤≥]+)$/.test(s) && RELATION.test(s) && /[VEFvef]/.test(s) && !/^[VEFvef]=[\d.]+$/.test(s)
/** 行列とベクトルの 1 次方程式 Ax=b の文字 */
const linear = (s: string): string[] | null => (/^[A-Z][a-z]=[a-z]$/.test(s) || /^[a-z]=[A-Z][a-z]$/.test(s) ? s.match(/[A-Za-z]/g) : null)
/** 名前を決める行 S=… の、名前と右辺（集合・行列を決める行は、定義として渡る） */
const quantity = (s: string): { name: string; by: string } | null => {
  const m = /^([A-Za-z](?:_\d)?)=([^=<>≤≥≠∈]+)$/.exec(s)
  // y=x^2 と y=2x+1 は、並べて描いた 2 つのグラフ
  return m === null || /^[xyzw]$/.test(m[1]) || /[⦃⟦]/.test(m[2]) ? null : { name: m[1], by: m[2] }
}
const has = (s: string, name: string) => new RegExp(`(?<![A-Za-z{@_])${name}(?![A-Za-z}_])`).test(s.replace(/([a-zA-Z])(?=[a-zA-Z(])/g, '$1 '))
const turned = (s: string): string | null => /^([A-Z])\^\(T\)=\1$/.exec(s)?.[1] ?? /^([A-Z])=\1\^\(T\)$/.exec(s)?.[1] ?? null
/** 自分を使う関数の漸化式 T(n)=…T(…)… の名前 */
const recursive = (s: string): string | null => {
  const m = /^([A-Za-z])\(([nkmN])\)=(.+)$/.exec(s)
  return m !== null && new RegExp(`(?<![A-Za-z{@_])${m[1]}\\(`).test(m[3]) ? m[1] : null
}

/** 範囲の行 x∈[0,2]・0<=x<=2 の文字 */
const ranged = (s: string): string | null => /^([a-z])∈[[(][^\])]*,[^\])]*[\])]$/.exec(s)?.[1] ?? /^-?[\d./()]+<=?([a-z])<=?-?[\d./()]+$/.exec(s)?.[1] ?? null
/** 範囲を書いていない最大・最小 @choicemax(x) の文字 */
const unranged = (s: string): string[] => [...s.matchAll(/@choice(?:max|min|sup|inf)\(([a-z])\)/g)].map((m) => m[1])

/** 条件・初めの項として、下の行に渡しうる行か */
export function isStatementPremise(source: string): boolean {
  const s = tight(source)
  return dependence(s) || (information(s) && RELATION.test(s)) || weight(s) !== null || symmetric(s) !== null || growth(s) || faces(s) || turned(s) !== null || recursive(s) !== null || ranged(s) !== null || linear(s) !== null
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
  if (faces(own) && ![...'VEFvef'].some((n) => own.includes(n) && values.has(n))) {
    // 小文字は、v-e+f=2 の行があるときだけ（e は自然対数の底でもある）
    const small = /[vef]/.test(own)
    const given = above((s) => faces(s) && /[vef]/.test(s) === small)
    if (!small || given.some((k) => [...'vef'].every((n) => rows[k]!.includes(n)))) add(given)
  }
  if (own.includes('@norm(')) {
    const given = above((s) => linear(s)?.every((n) => own.includes(n) && !values.has(n)) ?? false)
    const settled = given.some((k) => linear(tight(rows[k]!))!.some((n) => rows.some((r, j) => j !== k && r !== null && tight(r).startsWith(`${n}=`))))
    if (!settled) add(given)
  }
  // 同じ名前の 2 つ目の式 S=…: 上の行の S=… と、それが使う量の行
  const again = quantity(own)
  if (again !== null && above((s) => quantity(s)?.name === again.name).length > 0) {
    let text = own
    for (let grown = true; grown; ) {
      grown = false
      for (const k of above((s) => { const q = quantity(s); return q !== null && !values.has(q.name) && has(text, q.name) })) {
        if (out.has(k)) continue
        out.add(k)
        text += ` ${quantity(tight(rows[k]!))!.by}`
        grown = true
      }
    }
  }
  if (own.startsWith('@grad') || own.startsWith('@bdiff(')) add(above((s) => { const n = turned(s); return n !== null }))
  for (const v of unranged(own)) add(above((s) => ranged(s) === v))
  // T(n) の漸化式と、T(1)=0。初めの項は下の行でもよい
  rows.forEach((r, k) => {
    const name = r === null ? null : recursive(tight(r))
    if (name === null || !new RegExp(`(?<![A-Za-z{@_])${name}\\(`).test(own)) return
    if (k !== at) out.add(k)
    rows.forEach((q, j) => q !== null && j !== at && new RegExp(`^${name}\\(\\d+\\)=`).test(tight(q)) && out.add(j))
  })
  return [...out].sort((a, b) => a - b)
}
