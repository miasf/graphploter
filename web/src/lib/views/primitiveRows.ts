// 不定積分の行 F(x)=∫f dx・F'(x)=f と、その積分定数を決める条件の行 F(0)=1（読む側は core/src/antiderivatives.rs）。
//
// 条件の行には名前が付かないので、F を使う行にだけ渡す。条件の形の行（F(0)=1 の下の F(2)=3）には、**上にある条件だけ**を渡す:
// 上から見て初めの 1 つが定数を決め、下の行は確かめる主張になる

import { perText } from '../perText.ts'

/** 範囲の無い積分 `@int(x)(…)`・`@int({auto})(…)` */
const INDEFINITE = /@int\((?:[A-Za-z]\w*|\{\w+\})\)/
/** 端が文字の積分 + C も、同じ関数の集まり */
const RUNNING = /@int\([^()]*,[^()]*,\s*[A-Za-z]\s*\).*\+\s*[CcK]\b/
const NAME = String.raw`(?:[A-Za-z]\w*|\{\w+\})`
const HEAD = new RegExp(String.raw`^(${NAME})(?:\([^()=]*\))?(?:=|∈)(.*)$`)
/** F'(x)=f・@diff(x)F(x)=f・dF=f dx */
const SLOPES = [
  new RegExp(String.raw`^(${NAME})'(?:\([A-Za-z]\w*\)|\(\{\w+\}\))=(?!.*[=<>≤≥≠∈'])`),
  // 引数を書かないのは、関数の名前だけ（q'=∂H/∂p は、力学系の行）
  new RegExp(String.raw`^([A-Zfgh]|\{(?:phi|varphi|psi|Phi|Psi)\})'=(?!.*[=<>≤≥≠∈'])`),
  new RegExp(String.raw`^@diff\([A-Za-z]\w*\)(${NAME})\([A-Za-z]\w*\)=(?!.*[=<>≤≥≠∈'])`),
  new RegExp(String.raw`^@diff\([A-Za-z]\w*\)([A-Zfgh])=(?!.*[=<>≤≥≠∈'])`),
  /^d([A-Z])=(?!.*[=<>≤≥≠∈'])/,
]
/** 座標・未知関数の文字は、今までの微分方程式の行 */
const UNKNOWN = new Set(['x', 'y', 'z', 't', 'u', 'v', 'd'])

const NONE: ReadonlySet<string> = new Set()
const tight = perText((s) => s.replace(/\s+/g, ''))
const mentions = (s: string, name: string) => new RegExp(String.raw`(?<![A-Za-z{@_])${name.replace(/[{}]/g, '\\$&')}(?![\w}'])`).test(s)

/** 不定積分を決める行の名前（導関数で決める行なら slope） */
export const primitiveName = (source: string | null) => (source === null ? null : decided(source))
const decided = perText((source): Readonly<{ name: string; slope: boolean }> | null => {
  if (source.includes('\n')) return null
  const s = tight(source)
  const head = HEAD.exec(s)
  if (head !== null && !UNKNOWN.has(head[1]) && (INDEFINITE.test(head[2]) || RUNNING.test(head[2]) || /^⦃[A-Za-z]\w*(?::ℝ→ℝ)?∣/.test(head[2]) && head[2].includes("'"))) return { name: head[1], slope: false }
  for (const r of SLOPES) {
    const m = r.exec(s)
    if (m !== null && !UNKNOWN.has(m[1])) return { name: m[1], slope: true }
  }
  return null
})

/** 積分定数を決められる形の行か: 名前の値の等式 1 つ（関数を決める行 F(x)=… は違う） */
export function isConditionRow(source: string | null, name: string, params: ReadonlySet<string> = NONE): boolean {
  if (source === null || source.includes('\n')) return false
  const s = tight(source)
  if (!/^[^=<>≤≥≠∈⇒⇔∧∨¬∣]+=[^=<>≤≥≠∈⇒⇔∧∨¬∣]+$/.test(s) || primitiveName(source) !== null) return false
  // F(x)=… は F を決める行。a がスライダーの F(a)=b は、値の等式
  const head = new RegExp(String.raw`^${NAME}(?:\(((?:[A-Za-z]|\{\w+\})(?:,(?:[A-Za-z]|\{\w+\}))*)\))?=`).exec(s)
  if (head !== null && !head[1]?.split(',').some((a) => params.has(a.replace(/[{}]/g, '')))) return false
  return mentions(s, name)
}

/** 行ごとの、不定積分を決める名前。f(x)=x^2 と決めた f の f'(x)=2x は、確かめる等式なので入れない */
function primitiveNames(rows: (string | null)[], params: ReadonlySet<string>): ReturnType<typeof primitiveName>[] {
  const names = rows.map(primitiveName)
  if (!names.some((n) => n?.slope)) return names
  const written = new Set<string>()
  rows.forEach((r, k) => {
    const head = r === null || names[k] !== null ? null : /^([A-Za-z]\w*|\{\w+\})\(((?:[A-Za-z]|\{\w+\})(?:,(?:[A-Za-z]|\{\w+\}))*)\)=/.exec(tight(r))
    if (head !== null && !head[2].split(',').some((a) => params.has(a.replace(/[{}]/g, '')))) written.add(head[1])
  })
  return names.map((n) => (n !== null && n.slope && written.has(n.name) ? null : n))
}

/** 行 `at` に渡す、不定積分の条件の行・導関数で決める行の番号 */
export function primitiveRowsFor(rows: (string | null)[], at: number, params: ReadonlySet<string> = NONE): number[] {
  const own = rows[at] ?? null
  if (own === null) return []
  const names = primitiveNames(rows, params)
  if (names.every((n) => n === null)) return []
  // ほかの定義の行を通して使っている名前も
  const reached = new Set<string>()
  const todo = [tight(own)]
  const seen = new Set<number>([at])
  for (let text = todo.pop(); text !== undefined; text = todo.pop()) {
    rows.forEach((r, k) => {
      const n = names[k]
      if (n !== null && !reached.has(n.name) && mentions(text, n.name)) reached.add(n.name)
      const head = r === null || seen.has(k) ? null : HEAD.exec(tight(r))
      if (head !== null && mentions(text, head[1])) {
        seen.add(k)
        todo.push(head[2])
      }
    })
  }
  const mine = names[at]
  // F'(x)=f の行は、微分方程式の図のまま（dF=f dx は、関数の集まり）
  const drawn = mine !== null && (!mine.slope || /^\s*d\s*[A-Z]/.test(own))
  if (mine !== null && drawn) reached.add(mine.name)
  if (reached.size === 0 || (mine !== null && !drawn)) return []
  const claim = [...reached].some((n) => isConditionRow(own, n, params))
  const out: number[] = []
  rows.forEach((r, k) => {
    if (k === at) return
    const n = names[k]
    // ∫ で決めた行は、ふつうの定義として渡っている
    if (n !== null && n.slope && reached.has(n.name)) out.push(k)
    else if ((!claim || k < at) && [...reached].some((name) => isConditionRow(r, name, params))) out.push(k)
  })
  return out
}

/** 不定積分 F の値の等式の行（条件か、確かめる主張）の番号。図は無く、真偽と定数だけなので、非表示でも計算する */
export function valueRowsOf(rows: (string | null)[], params: ReadonlySet<string>): number[] {
  const names = primitiveNames(rows, params).filter((n) => n !== null).map((n) => n.name)
  return names.length === 0 ? [] : rows.flatMap((r, k) => (names.some((n) => isConditionRow(r, n, params)) ? [k] : []))
}

/** スライダーの点での条件 F(a)=b の行の番号（名前と文字だけを見ると F(a)=… は F の定義の形なので、定義として扱わない） */
export function sliderConditions(rows: (string | null)[], params: ReadonlySet<string>): number[] {
  const names = primitiveNames(rows, params).filter((n) => n !== null).map((n) => n.name)
  return names.length === 0 ? [] : rows.flatMap((r, k) => (names.some((n) => isConditionRow(r, n, params) && !isConditionRow(r, n)) ? [k] : []))
}
