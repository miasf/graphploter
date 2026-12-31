// 決めていない関数 f の条件の行 f''(x)=-f(x) を、公式の行 d/dx(f(x)^2+f'(x)^2)=0 に渡す（読む側は core/src/derivatives/any_function.rs の conditions）。
// 1 階の条件 F'(x)=f(x)・F(0)=1 は primitiveRows.ts が渡す。ここは 2 階以上と、偏微分・∇ の条件 f_t=f_{xx}・Δf=0

import { perText } from '../perText.ts'

const NAME = String.raw`(?:[fghuvFGH]|\{(?:phi|varphi|psi)\})`
const tight = perText((s) => s.replace(/\s+/g, ''))
const FIELD = String.raw`(?:[fghFGH]|\{(?:phi|varphi|psi)\}|\{vec_\w+\})`
/** f''(x)=…・f''(x)+p(x)f'(x)+q(x)f(x)=0・f''=…・@diff(x,2)f(x)=…・f_(t)=…・@diff(t)f=…・@lap f=… */
const CONDITIONS = [
  new RegExp(String.raw`^(${NAME})''+(?:\([xt]\))?=[^=<>≤≥≠∈]+$`),
  new RegExp(String.raw`^(${NAME})''+(?:\([xt]\))?[+-][^=<>≤≥≠∈]+=0$`),
  new RegExp(String.raw`^@diff\([xt],\d\)(${NAME})(?:\([xt]\))?=[^=<>≤≥≠∈]+$`),
  new RegExp(String.raw`^(${NAME})_\([xyzt]+\)(?:\([xyzt,]+\))?=[^=<>≤≥≠∈]+$`),
  new RegExp(String.raw`^@diff\([xyzt](?:,\d)?\)(${NAME})(?:\([xyzt](?:,[xyzt])+\))?=[^=<>≤≥≠∈]+$`),
  new RegExp(String.raw`^@(?:lap|grad|div|rot)\(?(${FIELD})\)?=[^=<>≤≥≠∈]+$`),
]
const condition = perText((source): Readonly<{ name: string }> | null => {
  const s = tight(source)
  for (const r of CONDITIONS) {
    const m = r.exec(s)
    if (m !== null) return { name: m[1] }
  }
  return null
})
const mentions = (s: string, name: string) => new RegExp(String.raw`(?<![A-Za-z{@_])${name.replace(/[{}]/g, '\\$&')}(?![\w}])`).test(s)

/** 決めていない関数の条件の行か */
export const formalCondition = (source: string | null) => source !== null && !source.includes('\n') && condition(source) !== null

/** 行 `at` に渡す条件の行の番号 */
export function formalRowsFor(rows: (string | null)[], at: number): number[] {
  const own = rows[at] ?? null
  // 条件の行そのものは、微分方程式の図のまま
  if (own === null || !own.includes('=') || !/'|@diff|@int|@lap|@grad|@div|@rot/.test(own) || condition(own) !== null) return []
  // 行の使う名前を決めた行 W=fg'-f'g の、右辺の中の関数も
  const written = rows.map((r, k) => (r === null || k === at || r.includes('\n') || condition(r) !== null ? null : /^([A-Za-z]|\{\w+\})(?:\([a-z]\))?=([^=<>≤≥≠∈]+)$/.exec(tight(r))))
  let text = tight(own)
  for (const m of written) if (m && mentions(text, m[1])) text += ` ${m[2]}`
  const defined = (name: string) => rows.some((r) => r !== null && new RegExp(String.raw`^${name.replace(/[{}]/g, '\\$&')}(?:\([^()=]*\))?=`).test(tight(r)))
  return rows.flatMap((r, k) => {
    const c = r === null || k === at || r.includes('\n') ? null : condition(r)
    return c !== null && mentions(text, c.name) && !defined(c.name) ? [k] : []
  })
}
