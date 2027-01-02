// 媒介変数の式 x=…t…・y=…t… を、導関数の主張の行に渡す（premiseRows.ts から呼ぶ。読む側は core の derivatives/parametric.rs）。
// x・y は座標なので、名前でつなぐ決まり（linkedRows.ts）ではつながらない
//
// | 行 | 渡す行 |
// |---|---|
// | dy/dx=sin t/(1−cos t)・∫√((dx/dt)²+(dy/dt)²)dt=8a | x=a(t−sin t)・y=a(1−cos t) |

import { perText } from '../perText.ts'

const tight = perText((s) => s.replace(/\s+/g, ''))

/** 媒介変数の行 x=…t…・y=…t… の座標 */
const parametric = perText((source): string | null => /^\s*([xyz])\s*=(?=.*(?<![A-Za-z{@])t(?![A-Za-z]))[^=<>≤≥≠∈@;]+$/.exec(source)?.[1] ?? null)

export const isParametricRow = (source: string) => !source.includes('\n') && parametric(source) !== null

/** 行 `at` に渡す、上の行の番号 */
export function parametricRowsFor(rows: readonly (string | null)[], at: number): number[] {
  const own = rows[at] ?? null
  if (own === null || own.includes('\n')) return []
  const s = tight(own)
  const found = rows.slice(0, at).flatMap((r, k) => {
    const axis = r === null || r.includes('\n') ? null : parametric(r)
    return axis === null ? [] : [{ k, axis }]
  })
  // dy/dx = (dy/dt)/(dx/dt) には、両方の行
  const both = s.includes('@diff(x)y') && ['x', 'y'].every((a) => found.some((f) => f.axis === a))
  return found.filter((f) => both || ['', ',2', ',3'].some((n) => s.includes(`@diff(t${n})${f.axis}`))).map((f) => f.k)
}
