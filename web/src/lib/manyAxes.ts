// 11 本から 100 本までの軸を持つ空間から見るときの、画面に依らない中身（記録は docs/record-many-axes.md）。
//   - 式の空間（space。10 次元まで）は書き換えない。計算に渡す空間だけを、見る次元まで伸ばす（wideSpace）
//   - 回転は、使っている平面の角だけを持つ（NdView.turn）。計算エンジンにも [i, j, 角, …] の 3 個ずつで渡す
//   - 世界の回転は、画面の 3 行と奥行きの 1 行だけを作る（wideLens。n × n の行列を作らない）
//   - 超立方体は 2^n 個の頂点を作らない。個数は式で数え、描くのは 1 つの頂点に集まる辺か、選んだ 4 本の軸の部分だけ

import { givensAngles } from './flatTilt.ts'
import { equalAxes, projectSegment, type NdLens } from './ndFrame.ts'
import { mixRow } from './ndMix.ts'
import type { NdView } from './ndView.ts'
import type { Space } from './types.ts'

/** 回転角を組の順に全部並べる次元の上限（計算エンジンの many_axes::DENSE と同じ） */
export const DENSE_AXES = 10
/** 軸の数の上限（計算エンジンの many_axes::MOST と同じ） */
export const MOST_AXES = 100

/** 軸が多いときの見方。無い項目は初めの値 */
export interface ManyAxes {
  /** 画面の横・奥・縦にする座標（無ければ式の空間の設定） */
  axes?: [number, number, number]
  /** 奥行きにする座標（無ければ、画面に出していない座標の 1 つ目） */
  depth?: number
  /** 点・曲線の色にする座標 */
  color?: number
  /** 式の空間より先の座標の、断面の値（番号 → 値。0 は書かない） */
  at?: Record<string, number>
  /** 超立方体の描き方: 1 つの頂点に集まる辺（無ければ）・選んだ 4 本の軸の部分 */
  cube?: 'part'
  part?: [number, number, number, number]
  /** 2 次式を、断面でなく影で描く */
  quadric?: 'shadow'
}

type Shown = Pick<Space, 'axes'>
export const isMany = (view: Pick<NdView, 'n'> | undefined): boolean => !!view && view.n > DENSE_AXES

const DIGITS = '₀₁₂₃₄₅₆₇₈₉'
const lower = (k: number) => [...String(k)].map((c) => DIGITS[Number(c)]).join('')
const RAISED = '⁰¹²³⁴⁵⁶⁷⁸⁹'
const upper = (k: number) => [...String(k)].map((c) => (c === '-' ? '⁻' : RAISED[Number(c)])).join('')

/** 座標の番号（0 から）→ 番号で書いた名前 x₁₀₀ */
export const axisName = (k: number): string => `x${lower(k + 1)}`
export const planeName = (key: string): string => key.split('.').map((k) => axisName(Number(k))).join(' ')

/** 書いた名前 → 座標の番号: x_100・x₁₀₀・100・w97・w₉₇・x・y・z・w。無い・範囲の外なら null */
export function findAxis(text: string, n: number): number | null {
  const t = text.replace(/[₀-₉]/g, (d) => String(DIGITS.indexOf(d))).replace(/[\s_{}\\]/g, '').toLowerCase()
  const plain = ['x', 'y', 'z', 'w'].indexOf(t)
  const m = /^(x?|w)(\d{1,4})$/.exec(t)
  const k = plain >= 0 ? plain : !m ? -1 : m[1] !== 'w' ? Number(m[2]) - 1 : Number(m[2]) === 0 ? -1 : Math.max(3, Number(m[2]) + 2)
  return k >= 0 && k < n ? k : null
}

/** 書いた 2 つの名前 → 平面の鍵 '0.99'（i < j）。「x1 x100」「1,100」「x w97」「yz」。読めなければ null */
export function findPlane(text: string, n: number): string | null {
  const words = text.trim().split(/[\s,、・]+/).filter(Boolean)
  const names = words.length === 1 ? (words[0].match(/[xyzw][_{]*[\d₀-₉]*}?/gi) ?? []) : words
  if (names.length !== 2) return null
  const [a, b] = names.map((w) => findAxis(w, n))
  return a === null || b === null || a === b ? null : `${Math.min(a, b)}.${Math.max(a, b)}`
}

export const wideAxes = (space: Shown, view: NdView): [number, number, number] => {
  const a = view.many?.axes
  return a && isMany(view) ? [...a] : [...space.axes]
}
export function depthAxis(space: Shown, view: NdView): number {
  const shown = wideAxes(space, view)
  const d = view.many?.depth
  return d !== undefined && d < view.n && !shown.includes(d) ? d : [0, 1, 2, 3].find((k) => !shown.includes(k))!
}

/** 世界の回転のうち 0 でないもの（i, j, 度）。掛ける順（組の順）に並べる */
export function turnsOf(view: NdView): [number, number, number][] {
  return Object.entries(view.turn ?? {})
    .map(([k, a]): [number, number, number] => [Number(k.split('.')[0]), Number(k.split('.')[1]), a])
    .filter(([i, j, a]) => a !== 0 && i < j && j < view.n)
    .sort((p, q) => p[0] - q[0] || p[1] - q[1])
}

/** 軸・目盛りを描く座標: 画面の 3 本・奥行き・回した平面の 2 本ずつ（ほかの軸は 1 点に縮んで見えない） */
export function activeAxes(space: Shown, view: NdView): number[] {
  const out = [...wideAxes(space, view), depthAxis(space, view)]
  for (const [i, j] of turnsOf(view)) for (const k of [i, j]) if (!out.includes(k)) out.push(k)
  mixRow(view.n, depthAxis(space, view), wideAxes(space, view), view.mix).forEach((c, k) => { if (c !== 0 && !out.includes(k)) out.push(k) })
  return out
}

/** 世界の座標 → 画面。行は、使う 4 つだけ（ほかの行は空） */
export function wideLens(space: Shown, view: NdView, distance: number): NdLens {
  const axes = wideAxes(space, view)
  const depth = depthAxis(space, view)
  const turns = turnsOf(view).map(([i, j, a]) => [i, j, Math.cos((a * Math.PI) / 180), Math.sin((a * Math.PI) / 180)])
  const world: number[][] = Array.from({ length: view.n }, () => [])
  for (const a of [...axes, depth]) {
    // 奥行きの行は、向き（ndMix.ts）から始める
    const row = a === depth ? mixRow(view.n, depth, axes, view.mix) : Array.from({ length: view.n }, (_, k) => (k === a ? 1 : 0))
    // 行 eₐᵀ G_K … G_1 を、最後の回転から順に掛ける
    for (let k = turns.length - 1; k >= 0; k--) {
      const [i, j, c, s] = turns[k]
      const [p, q] = [row[i], row[j]]
      row[i] = c * p + s * q
      row[j] = c * q - s * p
    }
    world[a] = row
  }
  return { world, axes, depth, distance }
}

/** 計算エンジンに渡す世界の見方（使う 4 行だけ） */
export function wideWorld(l: NdLens, ranges: Record<number, readonly [number, number]> | null) {
  const rows = [...l.axes, l.depth]
  const end = (side: 0 | 1) => (ranges ? Float64Array.from({ length: l.world.length }, (_, k) => ranges[k]?.[side] ?? (side ? Infinity : -Infinity)) : new Float64Array(0))
  return { rows, turn: Float64Array.from(rows.flatMap((r) => [...l.world[r]])), depth: l.depth, distance: l.distance, lo: end(0), hi: end(1), at: new Float64Array(0) }
}

/** 計算に渡す空間。見る次元まで伸ばし、行の回転は 0 でない組だけを [i, j, 度, …] に並べる。space は書き換えない */
export function wideSpace(space: Space, view: NdView): Space {
  const n = view.n
  const old = Math.max(space.dims, 5)
  const rotation: number[] = []
  let k = 0
  for (let i = 0; i < old; i++) for (let j = i + 1; j < old; j++, k++) if (space.rotation[k]) rotation.push(i, j, space.rotation[k])
  const pad = <T,>(from: readonly T[], none: (k: number) => T) => Array.from({ length: n }, (_, k) => (k < space.dims ? (from[k] ?? none(k)) : none(k)))
  return {
    ...space,
    dims: n,
    axes: wideAxes(space, view),
    slice: pad(space.slice, (k) => (k < space.dims ? 0 : (view.many?.at?.[k] ?? 0))),
    ranges: pad(space.ranges, () => null),
    rotation,
    center: Array.from({ length: n }, (_, k) => space.center[k] ?? 0),
    perspective: 0,
  }
}

/** 依頼の回転角（度 → ラジアン）。軸が多いときの [i, j, 度, …] の番号はそのまま */
export const rotationRadians = (dims: number, rotation: readonly number[]): number[] =>
  rotation.map((v, k) => (dims > DENSE_AXES && k % 3 < 2 ? v : (v * Math.PI) / 180))

/** 行の見方（計算エンジンの ⚙ の文）に足す行: 色にする座標（範囲は ±half に決める）・2 次式の図形の射影 */
export function manySettings(view: NdView | undefined, half: number): string[] {
  if (!view || !isMany(view)) return []
  const m = view.many
  return [
    ...(m?.color !== undefined ? ['hiddenColor=true', `hiddenColorAxis=${m.color}`, `hiddenColorHalf=${half}`] : []),
    ...(m?.quadric === 'shadow' ? ['quadricShadow=true'] : []),
  ]
}

/** 今見えている軸（activeAxes）を、画面の中で同じ長さにする回転。小さい行列だけで解く */
export function equalTurn(space: Shown, view: NdView): Record<string, number> {
  const seen = activeAxes(space, view)
  const sorted = [...seen].sort((a, b) => a - b)
  const m = sorted.length
  const angles = givensAngles(equalAxes(seen.map((k) => sorted.indexOf(k)), m))
  const out: Record<string, number> = {}
  let k = 0
  for (let i = 0; i < m; i++) for (let j = i + 1; j < m; j++, k++) if (Math.abs(angles[k]) > 1e-12) out[`${sorted[i]}.${sorted[j]}`] = (angles[k] * 180) / Math.PI
  return out
}

// ---- 超立方体 ----

export interface CubeCount { vertices: bigint; edges: bigint }
/** n 次元の超立方体の頂点 2^n・辺 n 2^(n−1)（作らずに数える） */
export const cubeCount = (n: number): CubeCount => ({ vertices: 1n << BigInt(n), edges: BigInt(n) << BigInt(n - 1) })

/** 大きい整数の、初めの 3 桁と 10 のべき（「約」を付けるのは、書き切れないとき） */
export function bigText(v: bigint): string {
  const s = String(v)
  if (s.length <= 9) return s.replace(/\B(?=(\d{3})+$)/g, ',')
  const head = Math.round(Number(s.slice(0, 6)) / 1000)
  return head === 1000 ? `約 1.00×10${upper(s.length)}` : `約 ${(head / 100).toFixed(2)}×10${upper(s.length - 1)}`
}
/** 割合 a / b（b は大きくてよい） */
function shareText(a: number, b: bigint): string {
  const s = String(b)
  const v = a / Number(b)
  if (v === 1) return '全部'
  if (s.length <= 6) return `${+(100 * v).toPrecision(3)}%`
  const e = Math.floor(Math.log10(v))
  return `約 ${(v / 10 ** e).toFixed(1)}×10${upper(e)}`
}

/** 部分にする 4 本（無ければ、画面の 3 本と奥行き） */
export const cubePart = (space: Shown, view: NdView): number[] => view.many?.part ?? [...wideAxes(space, view), depthAxis(space, view)]

/** 描く辺の個数と全体の個数・割合の文 */
export function cubeText(space: Shown, view: NdView): string {
  const all = cubeCount(view.n)
  const [v, e, what] = view.many?.cube === 'part'
    ? [16, 32, `${cubePart(space, view).map(axisName).join('・')} の部分（ほかの座標は下の端）`]
    : [view.n + 1, view.n, '全部の座標が下の端の頂点に集まる辺']
  return `${view.n} 次元の超立方体は頂点 2${upper(view.n)} = ${bigText(all.vertices)} 個・辺 ${view.n}·2${upper(view.n - 1)} = ${bigText(all.edges)} 本。描いているのは、${what}: 頂点 ${v} 個・辺 ${e} 本（辺の ${shareText(e, all.edges)}）`
}

/** 描く辺（写した後の線分）。作るのは n 本か 32 本だけ */
export function cubeLines(l: NdLens, space: Shown, view: NdView, ranges: Record<number, readonly [number, number]>): number[] {
  const low = Array.from({ length: view.n }, (_, k) => ranges[k][0])
  const out: number[] = []
  const edge = (from: number[], k: number) => {
    const s = projectSegment(l, from, from.map((v, j) => (j === k ? ranges[k][1] : v)))
    // 画面で 1 点に縮む辺（回していない軸の向き）は、線にならない
    if (s && Math.hypot(s[3] - s[0], s[4] - s[1], s[5] - s[2]) > 1e-12) out.push(...s)
  }
  if (view.many?.cube !== 'part') {
    for (let k = 0; k < view.n; k++) edge(low, k)
    return out
  }
  const part = cubePart(space, view)
  for (let c = 0; c < 16; c++) {
    const corner = [...low]
    part.forEach((k, b) => { if ((c >> b) & 1) corner[k] = ranges[k][1] })
    part.forEach((k, b) => { if (!((c >> b) & 1)) edge(corner, k) })
  }
  return out
}

// ---- 保存データ ----

/** 保存した見方の、軸が多いときの項目。壊れた項目だけを外す */
export function parseMany(raw: unknown, n: number): ManyAxes | undefined {
  if (typeof raw !== 'object' || raw === null || n <= DENSE_AXES) return undefined
  const r = raw as Record<string, unknown>
  const axis = (v: unknown): v is number => typeof v === 'number' && Number.isInteger(v) && v >= 0 && v < n
  const list = (v: unknown, size: number) => (Array.isArray(v) && v.length === size && v.every(axis) && new Set(v).size === size ? v : undefined)
  const out: ManyAxes = {}
  const axes = list(r.axes, 3)
  const part = list(r.part, 4)
  if (axes) out.axes = axes as [number, number, number]
  if (axis(r.depth)) out.depth = r.depth
  if (axis(r.color)) out.color = r.color
  if (typeof r.at === 'object' && r.at !== null) {
    const at = Object.entries(r.at).filter(([k, v]) => /^\d+$/.test(k) && Number(k) < n && typeof v === 'number' && Number.isFinite(v) && v !== 0)
    if (at.length > 0) out.at = Object.fromEntries(at)
  }
  if (r.cube === 'part') out.cube = 'part'
  if (part) out.part = part as [number, number, number, number]
  if (r.quadric === 'shadow') out.quadric = 'shadow'
  return Object.keys(out).length > 0 ? out : undefined
}

/** 保存した平面の鍵: 10 次元までは今までの '0.3'、それより先は '0.99' も */
export function planeKey(key: string, n: number): boolean {
  if (n <= DENSE_AXES) return /^\d\.\d$/.test(key)
  const m = /^(\d{1,3})\.(\d{1,3})$/.exec(key)
  return !!m && Number(m[1]) < Number(m[2]) && Number(m[2]) < n
}

/** 次元を変えたときに、範囲の外になった項目を外す */
export const fitMany = (many: ManyAxes | undefined, n: number): ManyAxes | undefined => parseMany(many, n)
