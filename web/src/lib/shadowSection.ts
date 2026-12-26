// 4 次元以上の行の、影と断面の並べ見（文書 44 の CN10・CN9。ShadowCard.svelte）の、画面に依らない中身。
//   影  { p | 隠れた座標 h をどう取っても、(p, h) が図形にある h がある }（つぶした形）
//   断面 { p | (p, c) が図形にある }（h = c で切った口）
// 切る向き n を変えると、h は n の向きの座標 n·p になる（計算エンジンから見ると、回転が増えただけ）。
// 点の座標で決まる図形（媒介変数）の断面は、影のメッシュの隠れた座標の値から切り出す。等式・不等式の断面は、計算エンジンに頼む

import { sampling } from './hiddenSets.ts'
import { givensAngles, rotationMatrix } from './flatTilt.ts'
import { coordName, prettyName } from './params.ts'
import { PLOT_NO_REFINE, type MeshData, type PlotRequest } from './types.ts'

export type P3 = readonly [number, number, number]
type Row = readonly number[]

/** 座標 1 つの今の扱い */
export interface CoordState {
  name: string
  /** axis: 見えている、fixed: 値で止めた、color: 影でつぶして色で見せる、shadow: 影でつぶした */
  state: 'axis' | 'fixed' | 'color' | 'shadow'
  text: string
}

const show = (v: number) => {
  const s = String(+v.toFixed(3))
  return (s === '-0' ? '0' : s).replace('-', '−')
}

/** 行の図の、座標ごとの扱いの一覧 */
export function coordStates(v: {
  dims: number
  axes: readonly number[]
  slice: readonly number[]
  /** 「範囲で重ねる」座標の番号 */
  ranged: readonly number[]
  /** 点の座標で決まる図形（影）か、等式・不等式（断面）か */
  placed: boolean
  /** 影の色にした座標の名前 */
  color?: string
  /** 札の影でつぶしている座標（5 次元以上の等式・不等式。無ければ本体の図のまま） */
  squashed?: readonly number[]
}): CoordState[] {
  return Array.from({ length: v.dims }, (_, k): CoordState => {
    const name = prettyName(coordName(k))
    const at = v.axes.indexOf(k)
    if (at >= 0) return { name, state: 'axis', text: ['横', '奥', '縦'][at] }
    if (v.placed && v.color === name) return { name, state: 'color', text: '色' }
    if (v.squashed && !v.placed) return v.squashed.includes(k) ? { name, state: 'shadow', text: 'つぶす' } : { name, state: 'fixed', text: `= ${show(v.slice[k] ?? 0)}` }
    if (v.placed || v.ranged.includes(k)) return { name, state: 'shadow', text: '影' }
    return { name, state: 'fixed', text: `= ${show(v.slice[k] ?? 0)}` }
  })
}

/** 等式・不等式の行を「左辺 − 右辺」と関係に分ける。1 本でなければ null */
export function relationOf(source: string): { left: string; right: string; op: '=' | '<' | '>' } | null {
  let depth = 0
  const cuts: number[] = []
  for (let i = 0; i < source.length; i++) {
    if ('([{⦃'.includes(source[i])) depth++
    else if (')]}⦄'.includes(source[i])) depth--
    else if (depth === 0) {
      if (',;∧∨¬⇒⇐⇔∣≠∈'.includes(source[i])) return null
      if ('=<>≤≥'.includes(source[i])) cuts.push(i)
    }
  }
  if (cuts.length === 2 && cuts[1] === cuts[0] + 1 && source[cuts[1]] === '=' && '<>'.includes(source[cuts[0]])) cuts.pop()
  if (cuts.length !== 1) return null
  const at = cuts[0]
  const op = source[at]
  const right = source.slice(at + 1).replace(/^=/, '').trim()
  const left = source.slice(0, at).trim()
  return left && right ? { left, right, op: op === '=' ? '=' : '<≤'.includes(op) ? '<' : '>' } : null
}

const length = (n: Row) => Math.hypot(...n)

/**
 * 回転 rotation（ラジアン。組の順）の後ろに、式の座標での向き n を隠れた座標 h に合わせる一番小さい回転を足す。
 * n が今の h の向きなら、そのまま
 */
export function turnTo(rotation: Row, n: Row, h: number): { rotation: number[]; matrix: number[][] } {
  const N = Math.round((1 + Math.sqrt(1 + 8 * rotation.length)) / 2)
  const R = rotationMatrix(rotation, N)
  const size = length(n)
  const a = R.map((row) => row.reduce((s, v, k) => s + v * (n[k] ?? 0), 0) / size)
  if (!(size > 0) || a[h] > 1 - 1e-12) return { rotation: [...rotation], matrix: R }
  // a → e_h。真逆のときは、h ともう 1 つの座標を半回転
  const flip = a[h] < -1 + 1e-9
  const other = h === 0 ? 1 : 0
  const T = R.map((_, i) =>
    R.map((_, j) => {
      const same = i === j ? 1 : 0
      if (flip) return i === h || i === other ? -same : same
      const e = (k: number) => (k === h ? 1 : 0)
      return same - ((a[i] + e(i)) * (a[j] + e(j))) / (1 + a[h]) + 2 * e(i) * a[j]
    }),
  )
  const matrix = T.map((row) => R.map((_, j) => row.reduce((s, v, k) => s + v * R[k][j], 0)))
  return { rotation: givensAngles(matrix), matrix }
}

/** 回した後の点 q → 式の座標の点 p = Rᵀ (q − c) + c */
export function unturn(matrix: readonly Row[], center: Row, q: Row): number[] {
  return matrix.map((_, j) => matrix.reduce((s, row, i) => s + row[j] * ((q[i] ?? 0) - (center[i] ?? 0)), 0) + (center[j] ?? 0))
}

/** 今の h の向き（回転を戻した、式の座標での向き） */
export function currentNormal(rotation: Row, h: number, dims: number): number[] {
  const N = Math.round((1 + Math.sqrt(1 + 8 * rotation.length)) / 2)
  return rotationMatrix(rotation, N)[h].slice(0, dims).map((v) => (Math.abs(v) < 1e-12 ? 0 : v))
}

/** 切る面の左辺 n·p の文（x + y + z + w、w、0.94w − 0.34x など） */
export function normalText(n: Row): string {
  const parts = n.flatMap((v, k) => {
    if (Math.abs(v) < 5e-4) return []
    const size = Math.abs(v)
    return [{ sign: v < 0 ? '−' : '+', text: `${Math.abs(size - 1) < 5e-4 ? '' : show(size)}${prettyName(coordName(k))}` }]
  })
  if (parts.length === 0) return '0'
  return parts.map((p, k) => (k === 0 ? (p.sign === '−' ? '−' : '') : ` ${p.sign} `) + p.text).join('')
}

export interface Shape {
  points: Float32Array
  /** 三角形の頂点の番号（曲線なら空） */
  triangles: Uint32Array
  curve: boolean
  /** 頂点ごとの、隠れた座標の値（影の色を頼んだ図形だけ） */
  hidden: Float32Array | null
  range: [number, number] | null
  /** 線でつながない点（有限集合） */
  dots?: true
  /** 頂点ごとの全部の座標（dims 個ずつ。5 次元以上の、点の座標で決まる図形） */
  full?: { at: Float32Array; dims: number }
}

/** 計算エンジンの返事のメッシュ → 小さな図の形。1 次式・基準点は掛けておく */
export function shapeOf(mesh: MeshData): Shape {
  const spots = mesh.positions.length === 0 ? mesh.scene?.points.find((p) => p.n > 0) : undefined
  if (spots) return { points: Float32Array.from(mesh.scene!.data.slice(spots.at, spots.at + spots.n)), triangles: new Uint32Array(), curve: true, hidden: null, range: null, dots: true }
  const n = mesh.positions.length / 3
  const points = new Float32Array(mesh.positions)
  const [t, o] = [mesh.transform, mesh.origin]
  for (let k = 0; k < n; k++) {
    const p = [0, 1, 2].map((d) => points[3 * k + d] + (o?.[d] ?? 0))
    for (let d = 0; d < 3; d++) points[3 * k + d] = t ? t[4 * d] * p[0] + t[4 * d + 1] * p[1] + t[4 * d + 2] * p[2] + t[4 * d + 3] : p[d]
  }
  const valued = mesh.valueRange !== null && mesh.complexValues.length === mesh.positions.length
  const hidden = valued ? Float32Array.from({ length: n }, (_, k) => mesh.complexValues[3 * k]) : null
  return { points, triangles: mesh.curve ? new Uint32Array() : mesh.indices, curve: mesh.curve, hidden, range: valued ? [mesh.valueRange![0], mesh.valueRange![1]] : null }
}

const at = (s: Shape, k: number): P3 => [s.points[3 * k], s.points[3 * k + 1], s.points[3 * k + 2]]
const mix = (a: P3, b: P3, t: number): P3 => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]

/**
 * 影のメッシュから、隠れた座標 = c の断面: 面なら線分の列、曲線なら点の列。
 * 値がちょうど c の頂点があると、片側から触れるだけの所（クラインの壺の w = 0 など）を落とすので、c のすぐ上とすぐ下の両方で切る
 */
export function cutShape(s: Shape, c: number): { segments: [P3, P3][]; points: P3[] } {
  const eps = s.range ? (s.range[1] - s.range[0]) * 1e-5 : 0
  if (!eps || !s.hidden?.some((w) => Math.abs(w - c) < eps)) return cutAt(s, c)
  const [a, b] = [cutAt(s, c - eps), cutAt(s, c + eps)]
  const near = (p: P3, q: P3) => Math.hypot(p[0] - q[0], p[1] - q[1], p[2] - q[2]) < 0.01 * Math.max(...s.points.slice(0, 3000).map(Math.abs), 1e-9)
  return { segments: [...a.segments, ...b.segments], points: [...a.points, ...b.points.filter((p) => !a.points.some((q) => near(p, q)))] }
}

function cutAt(s: Shape, c: number): { segments: [P3, P3][]; points: P3[] } {
  const segments: [P3, P3][] = []
  const points: P3[] = []
  const w = s.hidden
  if (!w) return { segments, points }
  const cross = (a: number, b: number): P3 | null => {
    const [u, v] = [w[a] - c, w[b] - c]
    // 片側だけに 0 を入れて、頂点をちょうど通るときに 2 重に数えない
    return u < 0 !== v < 0 && Number.isFinite(u - v) ? mix(at(s, a), at(s, b), u / (u - v)) : null
  }
  if (s.curve) {
    for (let k = 0; k + 1 < w.length; k++) {
      const p = cross(k, k + 1)
      if (p?.every(Number.isFinite)) points.push(p)
    }
    return { segments, points }
  }
  for (let k = 0; k + 2 < s.triangles.length; k += 3) {
    const [a, b, d] = [s.triangles[k], s.triangles[k + 1], s.triangles[k + 2]]
    const hit = [cross(a, b), cross(b, d), cross(d, a)].filter((p): p is P3 => p !== null)
    if (hit.length === 2) segments.push([hit[0], hit[1]])
  }
  return { segments, points }
}

export interface Hit {
  point: P3
  depth: number
  hidden: number | null
  /** 全部の座標 */
  full?: number[]
}

/** 画面の点 (u, v) を通る視線が図形と交わる所。手前から。project は点 → [横, 縦, 奥行き（大きいほど手前）] */
export function raysHit(s: Shape, project: (p: P3) => readonly [number, number, number], u: number, v: number, near: number): Hit[] {
  const n = s.points.length / 3
  const flat = Array.from({ length: n }, (_, k) => project(at(s, k)))
  const out: Hit[] = []
  const add = (ks: number[], ts: number[]) => {
    const sum = (f: (k: number) => number) => ks.reduce((r, k, i) => r + ts[i] * f(k), 0)
    const point = [0, 1, 2].map((d) => sum((k) => s.points[3 * k + d])) as unknown as P3
    if (point.every(Number.isFinite)) out.push({ point, depth: sum((k) => flat[k][2]), hidden: s.hidden ? sum((k) => s.hidden![k]) : null, ...(s.full ? { full: Array.from({ length: s.full.dims }, (_, d) => sum((k) => s.full!.at[k * s.full!.dims + d])) } : {}) })
  }
  if (s.dots) {
    const d = flat.map((p) => Math.hypot(p[0] - u, p[1] - v))
    const k = d.indexOf(Math.min(...d))
    if (d[k] < near) flat.forEach((_, m) => { if (d[m] < d[k] + 1e-6) add([m], [1]) })
  } else if (s.curve) {
    // 線: 押した所の近くを通る区間ごとに、一番近い点
    let best: { d: number; k: number; t: number } | null = null
    for (let k = 0; k <= n - 1; k++) {
      let here: { d: number; k: number; t: number } | null = null
      if (k < n - 1) {
        const [a, b] = [flat[k], flat[k + 1]]
        const [dx, dy] = [b[0] - a[0], b[1] - a[1]]
        const t = Math.min(1, Math.max(0, ((u - a[0]) * dx + (v - a[1]) * dy) / (dx * dx + dy * dy || 1)))
        const d = Math.hypot(a[0] + dx * t - u, a[1] + dy * t - v)
        if (d < near) here = { d, k, t }
      }
      if (here && (!best || here.d < best.d)) best = here
      if (!here && best) {
        add([best.k, best.k + 1], [1 - best.t, best.t])
        best = null
      }
    }
  } else {
    for (let k = 0; k + 2 < s.triangles.length; k += 3) {
      const [i, j, l] = [s.triangles[k], s.triangles[k + 1], s.triangles[k + 2]]
      const [a, b, c] = [flat[i], flat[j], flat[l]]
      const area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
      if (!(Math.abs(area) > 1e-14)) continue
      const t1 = ((u - a[0]) * (c[1] - a[1]) - (v - a[1]) * (c[0] - a[0])) / area
      const t2 = ((b[0] - a[0]) * (v - a[1]) - (b[1] - a[1]) * (u - a[0])) / area
      if (t1 < 0 || t2 < 0 || t1 + t2 > 1) continue
      add([i, j, l], [1 - t1 - t2, t1, t2])
    }
  }
  return out.sort((a, b) => b.depth - a.depth)
}

/** 並んだ値から、ほとんど同じものを 1 つにする */
export function distinct(values: readonly number[], eps: number): number[] {
  const out: number[] = []
  for (const v of [...values].sort((a, b) => a - b)) if (out.length === 0 || v - out[out.length - 1] > eps) out.push(v)
  return out
}

/** 影の点 p の上にある、隠れた座標の値（影のメッシュから。p から near 以内を通る面・線の分） */
export function valuesOver(hits: readonly Hit[], p: P3, near: number, eps: number): number[] {
  return distinct(hits.flatMap((h) => (h.hidden !== null && Math.hypot(h.point[0] - p[0], h.point[1] - p[1], h.point[2] - p[2]) <= near ? [h.hidden] : [])), eps)
}

/**
 * f(h) = 0 の解（等式）か、f(h) < 0 の区間（不等式。sign を掛けておく）。lo〜hi を n 等分して符号の変わる所を 2 分で詰める。
 * 触れるだけの解（符号の変わらない所）は、|f| の谷を詰めて 0 とみなせるときだけ。
 */
export function solveOver(f: (h: number) => number, lo: number, hi: number, n = 48): { roots: number[]; inside: [number, number][] } {
  const xs = Array.from({ length: n + 1 }, (_, k) => lo + ((hi - lo) * k) / n)
  const ys = xs.map(f)
  const top = Math.max(...ys.filter(Number.isFinite).map(Math.abs), 1e-300)
  const roots: number[] = []
  for (let k = 0; k <= n; k++) {
    if (ys[k] === 0) roots.push(xs[k])
    if (k < n && ys[k] * ys[k + 1] < 0) {
      let [a, b, ya] = [xs[k], xs[k + 1], ys[k]]
      for (let i = 0; i < 24; i++) {
        const m = (a + b) / 2
        const y = f(m)
        if (y === 0) a = b = m
        else if (y < 0 === ya < 0) [a, ya] = [m, y]
        else b = m
      }
      // 無限大をまたいだだけの所は解でない
      if (Math.abs(f((a + b) / 2)) < 1e-3 * top) roots.push((a + b) / 2)
    }
    if (k > 0 && k < n && ys[k - 1] * ys[k] > 0 && ys[k] * ys[k + 1] > 0 && Math.abs(ys[k]) <= Math.abs(ys[k - 1]) && Math.abs(ys[k]) <= Math.abs(ys[k + 1])) {
      let [a, b] = [xs[k - 1], xs[k + 1]]
      for (let i = 0; i < 30; i++) {
        const [p, q] = [a + (b - a) / 3, b - (b - a) / 3]
        if (Math.abs(f(p)) < Math.abs(f(q))) b = q
        else a = p
      }
      if (Math.abs(f((a + b) / 2)) < 1e-9 * top) roots.push((a + b) / 2)
    }
  }
  const found = distinct(roots, (hi - lo) * 1e-6)
  const ends = [lo, ...found.filter((r) => r > lo && r < hi), hi]
  const inside: [number, number][] = []
  for (let k = 0; k + 1 < ends.length; k++) {
    if (!(f((ends[k] + ends[k + 1]) / 2) < 0)) continue
    const last = inside[inside.length - 1]
    if (last && last[1] === ends[k]) last[1] = ends[k + 1]
    else inside.push([ends[k], ends[k + 1]])
  }
  return { roots: found, inside }
}

/** 同じ間隔の断面の値（両端は点につぶれることが多いので、1 段ずつ内側） */
export function evenCuts(lo: number, hi: number, n: number): number[] {
  return Array.from({ length: n }, (_, k) => lo + ((hi - lo) * (k + 1)) / (n + 1))
}

/** 小さな図の依頼の番号（本体・隅の図・3 つの断面の小窓とぶつからない所） */
export const SHADOW_ID_BASE = 2 ** 30 + 2 ** 29

/** 小さな図 1 枚の依頼。cut が null なら影、数なら隠れた座標 h = cut の断面（等式・不等式の行） */
export function shadowRequest(base: PlotRequest, v: { h: number; axes: readonly [number, number, number]; rotation: Row; cut: number | null; placed: boolean; range: readonly [number, number]; slot: number
  /** 影でつぶす座標と、その範囲（無ければ h だけ） */
  squash?: readonly { k: number; range: readonly [number, number] }[]
  /** そのほかの止める値 [座標, 値] */
  fixed?: readonly (readonly [number, number])[]
  resolution?: number }): PlotRequest {
  const { field: _f, strip: _s, poiOnly: _p, sliceArea: _a, flatPos: _c, home: _h, flow: _w, log: _l, aspect: _t, ...rest } = base
  const slice = [...base.space.slice]
  const ranges = base.space.ranges.map(() => null) as ([string, string] | null)[]
  if (!v.placed && v.cut !== null) slice[v.h] = v.cut
  if (!v.placed) for (const [k, c] of v.fixed ?? []) slice[k] = c
  const squash = v.placed || v.cut !== null ? [] : (v.squash ?? [{ k: v.h, range: v.range }])
  for (const s of squash) {
    ranges[s.k] = [String(s.range[0]), String(s.range[1])]
    slice[s.k] = 0
  }
  const quality = sampling(squash.length)
  // 不等式の影は、境目（等式）の影で描く（計算エンジンの「範囲で重ねる」は等式だけ）。中身のある領域なら、外側の形は同じ
  const r = !v.placed && v.cut === null ? relationOf(base.source) : null
  return {
    ...rest,
    ...(r && r.op !== '=' ? { source: `${r.left}=${r.right}` } : {}),
    itemId: SHADOW_ID_BASE + 128 * (base.itemId % 2 ** 21) + v.slot,
    resolution: 48,
    implicitResolution: v.resolution ?? quality.resolution,
    space: { ...base.space, axes: [...v.axes], slice, ranges, samples: quality.per, rotation: [...v.rotation], perspective: 0 },
    hidden: null,
    cut: null,
    flat: false,
    flatSlice: false,
    arrows: undefined,
    flags: PLOT_NO_REFINE,
    inset: true,
    ...(v.placed ? { view: `${base.view ? `${base.view}\n` : ''}hiddenColor=true` } : {}),
  }
}
