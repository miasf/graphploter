// 名前（1 文字）の付かない決め方の行を、使う行に渡す（premiseRows.ts から呼ぶ。読む側は core/src/complex_given/cross_ratio.rs・extrema の choice）
//
// | 行 | 渡す上の行 |
// |---|---|
// | (0,1;2,3)=4/3・[0,1,2,3]=4/3 | 4 点の記号を決める行 (z_1,z_2;z_3,z_4)=… |
// | max_x f(x)=1 | 動く範囲 x∈[0,1]・0≤x≤2（x は座標なので、linkedRows.ts ではつながらない） |

import { perText } from '../perText.ts'

const tight = perText((s) => s.replace(/\s+/g, ''))
/** 4 点の記号 (a,b;c,d)・[a,b,c,d] */
const quadruple = (s: string): 'semicolon' | 'square' | null => (/(?<![A-Za-z}\])@])\([^();]*(?:\([^()]*\)[^();]*)*;[^();]*(?:\([^()]*\)[^();]*)*\)/.test(s) ? 'semicolon' : /(?<![A-Za-z}\])@∈×])\[[^[\],]*(?:,[^[\],]*){3}\]/.test(s) ? 'square' : null)
/** 4 点の記号を、文字の点で決める行 */
const decides = perText((source): 'semicolon' | 'square' | null => {
  const m = /^(\([^()=]*;[^()=]*\)|\[[^[\]=]*\])=([^=]+)$/.exec(tight(source))
  return m === null || !/^[([](?:[a-zA-Z](?:_\d)?[,;]){3}[a-zA-Z](?:_\d)?[)\]]$/.test(m[1]) || quadruple(m[2]) !== null ? null : quadruple(m[1])
})
/** 文字 1 つの範囲だけの行 x∈[0,3]・0<=x<=2 の、その文字 */
const range = perText((source): string | null => /^([a-z])∈[[(][^=∣⦃]*[)\]]$/.exec(tight(source))?.[1] ?? /^[^=<>≤≥,]+(?:<=?|≤)([a-z])(?:<=?|≤)[^=<>≤≥,]+$/.exec(tight(source))?.[1] ?? null)

export const isSymbolRow = (source: string) => !source.includes('\n') && (decides(source) !== null || range(source) !== null)

/** 行 `at` に渡す、上の行の番号 */
export function symbolRowsFor(rows: readonly (string | null)[], at: number): number[] {
  const own = rows[at] ?? null
  if (own === null || own.includes('\n')) return []
  const s = tight(own)
  const kind = decides(own) === null || rows.slice(0, at).some((r) => r !== null && decides(r) !== null) ? quadruple(s) : null
  const chosen = new Set([...s.matchAll(/@choice(?:min|max)\(([a-z])\)/g)].map((m) => m[1]))
  return rows.slice(0, at).flatMap((r, k) => (r !== null && !r.includes('\n') && ((kind !== null && decides(r) === kind) || chosen.has(range(r) ?? '')) ? [k] : []))
}
