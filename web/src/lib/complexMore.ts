// 複素数の行の「ほかの見せ方」（文書 44 の CN4e）の、画面に依らない中身:
//   - 等偏角線と等絶対値線の地図（値の格子から線を引く。零点・極の印と位数）
//   - リーマン球（平面と球の行き来・球の上の値の格子・∞ での値の見積もり）
// 値はどれも計算エンジンの答え（App の complexValuesOf）。絵は ComplexMore.svelte

import type { Point } from './complexRow'

export type MoreKind = 'lines' | 'pair' | 'sphere'
export interface ComplexMore {
  kind: MoreKind
  /** 等偏角線の、1 周の本数（0 なら引かない） */
  arg: number
  /** 等絶対値線の、隣の線との大きさの比（0 なら引かない） */
  abs: number
  /** 実部と虚部を、立体でなく平らな図で */
  flat?: true
}
export const ARG_COUNTS: readonly number[] = [12, 8, 24, 0]
export const ABS_RATIOS: readonly number[] = [2, 1.25, 10, 0]
export const newMore = (): ComplexMore => ({ kind: 'lines', arg: 12, abs: 2 })

/** 保存したもの・共有リンクから来たものを確かめる */
export function savedMore(v: unknown): ComplexMore | undefined {
  if (!v || typeof v !== 'object') return undefined
  const o = v as Record<string, unknown>
  if (o.kind !== 'lines' && o.kind !== 'pair' && o.kind !== 'sphere') return undefined
  const base = newMore()
  return {
    kind: o.kind,
    arg: ARG_COUNTS.includes(o.arg as number) ? (o.arg as number) : base.arg,
    abs: ABS_RATIOS.includes(o.abs as number) ? (o.abs as number) : base.abs,
    ...(o.flat === true ? { flat: true as const } : {}),
  }
}

export type Values = (points: Point[]) => (Point | null)[] | null
export interface Square {
  center: Point
  half: number
}
/** 正方形の (n + 1) × (n + 1) の格子の、k 番目の点 */
export const gridPoint = ({ center, half }: Square, n: number, k: number): Point => [
  center[0] + half * ((2 * (k % (n + 1))) / n - 1),
  center[1] + half * ((2 * Math.floor(k / (n + 1))) / n - 1),
]

// ---- 線 ----

/** 線の切れ端の両端（格子の番号で数えた横・縦） */
export type Segment = [number, number, number, number]

/** cross(a, b) は、格子の点 a と b の間で線が通る割合（通らなければ null） */
function march(n: number, cross: (a: number, b: number) => number | null): Segment[] {
  const out: Segment[] = []
  for (let j = 0; j < n; j++) {
    for (let i = 0; i < n; i++) {
      const k = j * (n + 1) + i
      const p: number[] = []
      const low = cross(k, k + 1)
      if (low !== null) p.push(i + low, j)
      const right = cross(k + 1, k + n + 2)
      if (right !== null) p.push(i + 1, j + right)
      const high = cross(k + n + 1, k + n + 2)
      if (high !== null) p.push(i + high, j + 1)
      const left = cross(k, k + n + 1)
      if (left !== null) p.push(i, j + left)
      if (p.length === 4 || p.length === 8) out.push(p.slice(0, 4) as Segment)
      if (p.length === 8) out.push(p.slice(4) as Segment)
    }
  }
  return out
}

/** 高さ field(k) = level の線。broken(a, b) の辺（切れ目）は通らない */
export function contour(n: number, field: (k: number) => number, level: number, broken: (a: number, b: number) => boolean = () => false): Segment[] {
  return march(n, (a, b) => {
    const [p, q] = [field(a) - level, field(b) - level]
    if (!Number.isFinite(p) || !Number.isFinite(q) || p < 0 === q < 0 || broken(a, b)) return null
    return p / (p - q)
  })
}

/** 隣の値と、大きさの割に離れすぎているか（主値の切れ目。零点・極のすぐそばも） */
export function apart(a: Point | null, b: Point | null): boolean {
  if (!a || !b) return true
  return Math.hypot(a[0] - b[0], a[1] - b[1]) > 0.6 * (Math.hypot(...a) + Math.hypot(...b))
}

/** arg f = angle の線。大きい値の所は 1/f で割合を決める（極のまわりは 1/f がまっすぐに近い） */
export function argLines(values: readonly (Point | null)[], n: number, angle: number): Segment[] {
  const [c, s] = [Math.cos(angle), Math.sin(angle)]
  return march(n, (a, b) => {
    const [v, w] = [values[a], values[b]]
    if (!v || !w) return null
    let p = v[1] * c - v[0] * s
    let q = w[1] * c - w[0] * s
    if (p < 0 === q < 0) return null
    if (v[0] * c + v[1] * s <= 0 || w[0] * c + w[1] * s <= 0 || apart(v, w)) return null
    const [l, m] = [v[0] ** 2 + v[1] ** 2, w[0] ** 2 + w[1] ** 2]
    if (l * m > 1) [p, q] = [p / l, q / m]
    return p / (p - q)
  })
}

export interface Singular {
  /** 格子の番号 */
  k: number
  zero: boolean
  /** 位数（まわりを 1 周したときの、偏角の回る数） */
  order: number
}

/** 零点と極: |f| が回り 8 つより小さい（大きい）格子の点のうち、まわりで偏角が何周かする所 */
export function singularPoints(values: readonly (Point | null)[], n: number): Singular[] {
  const size = (k: number) => { const v = values[k]; return v ? Math.hypot(...v) : Infinity }
  const out: Singular[] = []
  /** (i, j) のまわりの、半径 r の正方形に沿った偏角の回る数。粗くて数えられなければ null */
  const winding = (i: number, j: number, r: number): number | null => {
    if (i < r || j < r || i > n - r || j > n - r) return null
    const loop: number[] = []
    for (let t = -r; t < r; t++) loop.push((j - r) * (n + 1) + i + t)
    for (let t = -r; t < r; t++) loop.push((j + t) * (n + 1) + i + r)
    for (let t = r; t > -r; t--) loop.push((j + r) * (n + 1) + i + t)
    for (let t = r; t > -r; t--) loop.push((j + t) * (n + 1) + i - r)
    let sum = 0
    for (let m = 0; m < loop.length; m++) {
      const [a, b] = [values[loop[m]], values[loop[(m + 1) % loop.length]]]
      if (!a || !b) return null
      const d = Math.atan2(a[0] * b[1] - a[1] * b[0], a[0] * b[0] + a[1] * b[1])
      if (Math.abs(d) > 2.4) return null
      sum += d
    }
    return Math.round(sum / (2 * Math.PI))
  }
  for (let j = 1; j < n; j++) {
    for (let i = 1; i < n; i++) {
      const k = j * (n + 1) + i
      const own = size(k)
      let [low, high] = [true, true]
      for (const d of [-n - 2, -n - 1, -n, -1, 1, n, n + 1, n + 2]) {
        const s = size(k + d)
        // 同じ大きさなら、番号の小さいほう
        if (d < 0 ? s <= own : s < own) low = false
        if (d < 0 ? s >= own : s > own) high = false
        if (!low && !high) break
      }
      if (!low && !high) continue
      const w = winding(i, j, 1) ?? winding(i, j, 2) ?? winding(i, j, 3)
      if (w) out.push({ k, zero: low, order: Math.abs(w) })
    }
  }
  return out
}

/** 零点・極の場所を、ニュートン法で細かくする（極は 1/f の零点として）。うまくいかなければ、もとの点 */
export function refine(values: Values, at: Point, { zero, order }: Pick<Singular, 'zero' | 'order'>, cell: number): Point {
  let z = at
  let h = cell * 0.05
  for (let k = 0; k < 6; k++) {
    const got = values([z, [z[0] + h, z[1]], [z[0] - h, z[1]], [z[0], z[1] + h], [z[0], z[1] - h]])
    if (!got) return at
    // 極の上では値が無い: 1/f は 0
    const g = got.map((v): Point => {
      if (zero) return v ?? [NaN, NaN]
      if (!v) return [0, 0]
      const l = Math.hypot(...v)
      return [v[0] / l / l, -v[1] / l / l]
    })
    const [f, a, b, c, d] = g
    if (Math.hypot(...f) === 0) break
    // 2 変数のヤコビ行列で解く（正則でない関数でも同じ）
    const [ux, vx, uy, vy] = [(a[0] - b[0]) / (2 * h), (a[1] - b[1]) / (2 * h), (c[0] - d[0]) / (2 * h), (c[1] - d[1]) / (2 * h)]
    const det = ux * vy - uy * vx
    const step: Point = [(-order * (vy * f[0] - uy * f[1])) / det, (-order * (ux * f[1] - vx * f[0])) / det]
    if (!step.every(Number.isFinite)) break
    z = [z[0] + step[0], z[1] + step[1]]
    if (Math.hypot(z[0] - at[0], z[1] - at[1]) > 1.5 * cell) return at
    h = Math.min(h, Math.max(Math.hypot(...step), cell * 1e-4))
  }
  return z
}

// ---- 球 ----

export type P3 = [number, number, number]

/** 平面の点 → 球の点（南極が 0、北極が ∞、赤道が単位円）。null は ∞ */
export function toSphere(z: Point | null): P3 {
  const r = z ? Math.hypot(z[0], z[1]) : Infinity
  if (!z || !(r < 1e150)) return [0, 0, 1]
  const d = r * r + 1
  return [(2 * z[0]) / d, (2 * z[1]) / d, (r * r - 1) / d]
}
export function fromSphere([x, y, t]: P3): Point {
  return [x / (1 - t), y / (1 - t)]
}

/** 球の上の値の格子: 緯度 SPHERE_ROWS 段 × 経度 2 SPHERE_ROWS。真ん中の点なので、0・∞・実軸・虚軸をちょうどは通らない */
export const SPHERE_ROWS = 48
export function sphereDirections(): Point[] {
  const [m, c] = [SPHERE_ROWS, 2 * SPHERE_ROWS]
  return Array.from({ length: m * c }, (_, k) => {
    // 緯度は北極からの角
    const r = 1 / Math.tan(((Math.floor(k / c) + 0.5) * Math.PI) / m / 2)
    const a = (((k % c) + 0.5) * 2 * Math.PI) / c
    return [r * Math.cos(a), r * Math.sin(a)]
  })
}

/** 球の点 p の値を、格子の値（球の点）から。まわりの 4 つが離れていれば（切れ目）、一番近い 1 つ。値の無い所は null */
export function blendAt(values: readonly (P3 | null)[], p: P3): P3 | null {
  const [m, c] = [SPHERE_ROWS, 2 * SPHERE_ROWS]
  const u = (Math.acos(Math.min(1, Math.max(-1, p[2]))) / Math.PI) * m - 0.5
  const v = ((Math.atan2(p[1], p[0]) / (2 * Math.PI) + 1) % 1) * c - 0.5
  const [i, j] = [Math.floor(u), Math.floor(v)]
  const [s, t] = [u - i, v - j]
  const get = (a: number, b: number) => {
    // 極の向こう側は、経度が半周ずれた所
    if (a < 0 || a >= m) [a, b] = [a < 0 ? 0 : m - 1, b + m]
    return values[a * c + (((b % c) + c) % c)]
  }
  const four = [get(i, j), get(i, j + 1), get(i + 1, j), get(i + 1, j + 1)]
  const near = four[(s < 0.5 ? 0 : 2) + (t < 0.5 ? 0 : 1)]
  if (!near) return null
  const w = [(1 - s) * (1 - t), (1 - s) * t, s * (1 - t), s * t]
  let [x, y, z] = [0, 0, 0]
  for (let k = 0; k < 4; k++) {
    const q = four[k]
    if (!q || q[0] * near[0] + q[1] * near[1] + q[2] * near[2] < 0.3) return near
    x += w[k] * q[0]
    y += w[k] * q[1]
    z += w[k] * q[2]
  }
  const l = Math.hypot(x, y, z)
  return [x / l, y / l, z / l]
}

/** ∞ に近づくときの値の見積もり: 8 つの向きで遠い点の値を比べる。決まらなければ null */
export function atInfinity(values: Values): Point | 'infinity' | null {
  const radii = [1e2, 1e3, 1e4, 1e6]
  const got = values(radii.flatMap((r) => Array.from({ length: 8 }, (_, k): Point => [r * Math.cos(0.3 + (k * Math.PI) / 4), r * Math.sin(0.3 + (k * Math.PI) / 4)])))
  if (!got) return null
  const rows = radii.map((_, k) => got.slice(8 * k, 8 * k + 8))
  // 桁があふれて値の無い、遠い段は見ない
  while (rows.length > 0 && rows[rows.length - 1].every((v) => !v)) rows.pop()
  if (rows.length === 0 || rows.some((r) => r.some((v) => !v))) return null
  const full = rows as Point[][]
  const least = full.map((r) => Math.min(...r.map((v) => Math.hypot(...v))))
  if (least[least.length - 1] > 10 && least.every((v, k) => k === 0 || v > least[k - 1] * 1.05)) return 'infinity'
  if (full.length < 2) return null
  const mean = full.map((r): Point => [r.reduce((s, v) => s + v[0], 0) / 8, r.reduce((s, v) => s + v[1], 0) / 8])
  const [last, before] = [mean[mean.length - 1], mean[mean.length - 2]]
  const eps = 1e-3 * (1 + Math.hypot(...last))
  const close = full[full.length - 1].every((v) => Math.hypot(v[0] - last[0], v[1] - last[1]) < eps)
  return close && Math.hypot(last[0] - before[0], last[1] - before[1]) < eps ? last : null
}
