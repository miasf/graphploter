/**
 * 同値類 [a]_R の情報の行の文（文書 13 docs/plan-relations.md の QT0）。
 * 計算エンジンは数だけ返す（MeshResult.class_info）。文は画面側で組み立てる（branchText.ts と同じ形）。
 *
 * 並び: [状態, 成分の数 k, a × k, 範囲の下, 上, 点の数 n, 点 × n, 区間の数 m, (下, 上) × m, 塗り分け]。
 * 状態 1 同値類（証明できた）・2 同値関係でない（説明に「類ではありません」）・3 調べた範囲に反例は無いが証明できていない・4 調べ切れていない。点・区間は実数の台だけで、範囲（画面の横）の中のもの。
 * 塗り分け 0 できない・1 値（核の形 u(x) = u(y)）・2 周期（u(x) − u(y) ∈ ℤ）
 */
import { branchNum } from './branchText.ts'

/** 文に出す点の数の上限 */
export const SHOWN_POINTS = 8

export interface ClassInfo {
  status: number
  a: number[]
  range: [number, number]
  points: number[]
  intervals: [number, number][]
  paint: 0 | 1 | 2
}

/** 並びを読む（短すぎれば null） */
export function readClassInfo(r: ArrayLike<number> | undefined): ClassInfo | null {
  if (!r || r.length < 2) return null
  const v = Array.from(r)
  const k = v[1]
  let i = 2 + k
  if (v.length < i + 3) return null
  const a = v.slice(2, i)
  const range: [number, number] = [v[i], v[i + 1]]
  const n = v[i + 2]
  i += 3
  const points = v.slice(i, i + n)
  i += n
  const m = v[i] ?? 0
  const intervals: [number, number][] = []
  for (let j = 0; j < m; j++) intervals.push([v[i + 1 + 2 * j], v[i + 2 + 2 * j]])
  const p = v[i + 1 + 2 * m]
  if (points.length !== n || p === undefined) return null
  return { status: v[0], a, range, points, intervals, paint: p === 2 ? 2 : p === 1 ? 1 : 0 }
}

/** 同値類と言い切れないときに後ろへ付ける文 */
function doubt(status: number): string {
  if (status === 2) return '（同値関係でないので類ではありません）'
  if (status === 3) return '（同値関係とは証明できていないので、類とは限りません）'
  return status === 4 ? '（同値関係かを確かめ切れていないので、類とは限りません）' : ''
}

/** 点 a の書き方（平面は組） */
function pointText(a: number[]): string {
  return a.length === 1 ? branchNum(a[0]) : `(${a.map((v) => branchNum(v)).join(', ')})`
}

/**
 * 情報の行。実数の台: 「[0.3] = {…, −0.7, 0.3, 1.3, …}（画面の x の範囲 [−5, 5] の中に 10 個）」。点は a に近い順に 8 個まで選んで小さい順に並べ、
 * 選ばなかった点が左右にあれば「…」。区間は ∪ でつなぐ。同値関係でない・と言い切れないときは、後ろにそう書く（[`doubt`]）。平面の類は文を出さない（null）
 */
export function classText(r: ArrayLike<number> | undefined): string | null {
  const c = readClassInfo(r)
  if (!c || c.a.length !== 1) return null
  const [lo, hi] = c.range
  const span = hi - lo
  const a = c.a[0]
  const head = `[${branchNum(a, span)}]`
  const where = `画面の x の範囲 [${branchNum(lo, span)}, ${branchNum(hi, span)}] の中`
  const parts: string[] = []
  if (c.points.length > 0) {
    const sorted = [...c.points].sort((p, q) => p - q)
    const near = [...sorted].sort((p, q) => Math.abs(p - a) - Math.abs(q - a) || p - q).slice(0, SHOWN_POINTS)
    const shown = sorted.filter((p) => near.includes(p))
    const left = sorted.some((p) => p < shown[0])
    const right = sorted.some((p) => p > shown[shown.length - 1])
    const items = [...(left ? ['…'] : []), ...shown.map((p) => branchNum(p, span)), ...(right ? ['…'] : [])]
    parts.push(`{${items.join(', ')}}`)
  }
  for (const [p, q] of c.intervals) parts.push(`[${branchNum(p, span)}, ${branchNum(q, span)}]`)
  if (parts.length === 0) return `${head} は${where}に点がありません${doubt(c.status)}`
  const count = c.points.length > 0 && c.intervals.length === 0 ? `に ${c.points.length} 個` : ''
  return `${head} = ${parts.join(' ∪ ')}（${where}${count}）${doubt(c.status)}`
}

/** ⚙「類ごとに塗る」の説明（塗り分けの種類ごと） */
export function classPaintHint(paint: 0 | 1 | 2): string {
  if (paint === 2) return '関係が u(x) − u(y) ∈ ℤ の形なので、u の小数部分を色相の輪で塗ります（u が 1 違う所は同じ色。同じ色の所が 1 つの類）'
  if (paint === 1) return '関係が u(x) = u(y) の形なので、u の値で塗ります（画面の中の u の最小〜最大を色の帯に。同じ色の所が 1 つの類）'
  return ''
}
