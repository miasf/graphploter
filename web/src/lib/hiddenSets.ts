// 5 次元以上の行の、影と断面の札（ShadowCard.svelte）の、画面に依らない中身（文書 44 の CN12）:
//   - 隠れた座標を 2 つ以上つぶす影の、標本の段の数
//   - 影の 1 点の上にある、隠れた座標の組の全体（点・曲線・曲面・中身のある領域）と、その範囲・例の点
//   - 点の全部の座標（2 座標ずつの図・2 つの座標で切った断面）
// 値は計算エンジンの答え

import type { P3 } from './shadowSection'

/** つぶす座標の数 → 1 座標の段の数と、図の細かさ。組の数は計算エンジンの上限 4096 まで。奇数なら範囲の真ん中を通る */
export function sampling(count: number): { per: number; resolution: number } {
  return { per: [24, 24, 25, 15, 7][count] ?? 5, resolution: count >= 3 ? 22 : 28 }
}

export type Batch = (points: number[][]) => (number | null)[] | null
export interface HiddenSet {
  kind: 'none' | 'point' | 'curve' | 'surface' | 'solid' | 'region'
  /** 座標ごとの範囲（格子の幅の 1/4 ほどの刻みに丸めた、およその値） */
  box: [number, number][]
  example: number[] | null
}

/**
 * f = 0（等式）か f ≤ 0（不等式）となる、k 個の座標の組の全体。格子の符号の変わる辺から範囲を、そのうち 1 つを詰めて例の点を出す。
 * 符号が変わらなければ、一番 0 に近い所のまわりを細かくして、触れるだけの点か小さな輪かを見る
 */
export function solveSet(f: Batch, ranges: readonly [number, number][], inequality: boolean): HiddenSet | null {
  const k = ranges.length
  const n = [0, 48, 40, 20, 8][k] ?? 6
  const side = n + 1
  const total = side ** k
  const step = ranges.map(([a, b]) => (b - a) / n)
  const digits = (m: number) => ranges.map((_, d) => Math.floor(m / side ** d) % side)
  const at = (m: number) => digits(m).map((c, d) => ranges[d][0] + step[d] * c)
  const got = f(Array.from({ length: total }, (_, m) => at(m)))
  if (!got) return null
  const v = got.map((y) => (y !== null && Number.isFinite(y) ? y : NaN))
  const top = v.reduce((m, y) => (Math.abs(y) > m ? Math.abs(y) : m), 1e-300)
  const shape = inequality ? 'region' : (['point', 'point', 'curve', 'surface'] as const)[k] ?? 'solid'
  const box = ranges.map((): [number, number] => [Infinity, -Infinity])
  const put = (p: number[]) => p.forEach((c, d) => (box[d] = [Math.min(box[d][0], c), Math.max(box[d][1], c)]))
  const rounded = () => box.map(([a, b], d): [number, number] => {
    const unit = 10 ** Math.ceil(Math.log10(step[d] / 4) - 1e-9)
    return [+(Math.round(a / unit) * unit).toPrecision(9), +(Math.round(b / unit) * unit).toPrecision(9)]
  })
  let best = -1
  let edge: { p: number[]; q: number[]; y: number; size: number } | null = null
  for (let m = 0; m < total; m++) {
    if (!Number.isFinite(v[m])) continue
    if (v[m] <= 0 && (inequality || v[m] === 0)) {
      put(at(m))
      if (best < 0 || v[m] < v[best]) best = m
    }
    const c = digits(m)
    for (let d = 0; d < k; d++) {
      if (c[d] === n) continue
      const w = v[m + side ** d]
      if (!(v[m] * w < 0)) continue
      const p = at(m)
      const q = [...p]
      q[d] += (step[d] * v[m]) / (v[m] - w)
      const size = Math.abs(v[m]) + Math.abs(w)
      // 極をまたいだ辺（両側とも大きい）は数えない
      if (size > 0.9 * top && size > 1e3 * median(v)) continue
      put(q)
      if (!edge || size < edge.size) edge = { p, q: p.map((t, e) => (e === d ? t + step[d] : t)), y: v[m], size }
    }
  }
  if (inequality && best >= 0) return { kind: shape, box: rounded(), example: at(best) }
  if (!inequality && edge) {
    let { p, q } = edge
    const start = edge.y
    for (let r = 0; r < 8; r++) {
      const line = Array.from({ length: 15 }, (_, i) => p.map((t, d) => t + ((q[d] - t) * (i + 1)) / 16))
      const ys = f(line)
      if (!ys) return null
      const all = [p, ...line, q]
      const i = ys.findIndex((y) => y !== null && (y === 0 || y < 0 !== start < 0))
      ;[p, q] = i < 0 ? [all[15], q] : [all[i], all[i + 1]]
    }
    const y = f([q])?.[0]
    if (y !== null && y !== undefined && Math.abs(y) < 1e-3 * top) return { kind: shape, box: rounded(), example: q }
  }
  if (!inequality && best >= 0) return { kind: shape, box: rounded(), example: at(best) }
  // 触れるだけの所
  let near = 0
  for (let m = 1; m < total; m++) if (!(Math.abs(v[near]) <= Math.abs(v[m]))) near = m
  if (!Number.isFinite(v[near])) return { kind: 'none', box: [], example: null }
  const sign = v[near] < 0 ? -1 : 1
  let p = at(near)
  let y = sign * v[near]
  const w = [...step]
  // 1 回に動かすのは 2 つの座標（どの座標も 34 回ほど）
  for (let r = 0; r < 17 * Math.max(2, k) && y > 0; r++) {
    const [a, b] = [r % k, (r + 1) % k]
    const ps = Array.from({ length: 25 }, (_, m) => p.map((t, d) => Math.min(ranges[d][1], Math.max(ranges[d][0], t + w[d] * (d === a ? (m % 5) / 2 - 1 : d === b ? Math.floor(m / 5) / 2 - 1 : 0)))))
    const ys = f(ps)
    if (!ys) return null
    const from = p
    ys.forEach((t, m) => { if (t !== null && sign * t < y) [y, p] = [sign * t, ps[m]] })
    // 動いた向きには、まだ先があるかもしれない
    for (const d of new Set([a, b])) if (Math.abs(p[d] - from[d]) < 0.9 * w[d]) w[d] *= 0.5
  }
  const tiny = p.map((t): [number, number] => [t, t])
  if (y < -1e-12 * top) return { kind: shape, box: tiny, example: p }
  return y < 1e-9 * top ? { kind: 'point', box: tiny, example: p } : { kind: 'none', box: [], example: null }
}

/** 点の並びを、変わる値の多い 2 つの座標 a・b の平面ごとの組に分ける。base は組の 1 つ目の点 */
export function planesOf(points: readonly number[][]): { a: number; b: number; base: number[]; members: number[] }[] {
  const k = points[0]?.length ?? 0
  const many = Array.from({ length: k }, (_, d) => ({ d, n: new Set(points.map((p) => p[d])).size })).sort((p, q) => q.n - p.n || p.d - q.d)
  const [a, b] = [many[0]?.d ?? 0, many[1]?.d ?? many[0]?.d ?? 0].sort((p, q) => p - q)
  const out = new Map<string, { a: number; b: number; base: number[]; members: number[] }>()
  points.forEach((p, m) => {
    const key = p.filter((_, d) => d !== a && d !== b).join()
    const known = out.get(key)
    if (known) known.members.push(m)
    else out.set(key, { a, b, base: [...p], members: [m] })
  })
  return [...out.values()]
}

function median(v: readonly number[]): number {
  const s = v.map(Math.abs).filter(Number.isFinite).sort((a, b) => a - b)
  return s[s.length >> 1] ?? 0
}

const show = (v: number) => {
  const s = String(+v.toPrecision(3))
  return (Math.abs(v) < 5e-9 || s === '-0' ? '0' : s).replace('-', '−')
}
export const tupleText = (p: readonly number[]) => `(${p.map(show).join(', ')})`

export function setText(s: HiddenSet, names: readonly string[]): { head: string; example: string; tail: string } {
  const who = `(${names.join(', ')})`
  if (s.kind === 'none' || !s.example) return { head: '見つからない', example: '', tail: '' }
  if (s.kind === 'point') return { head: `${who} は 1 点`, example: tupleText(s.example), tail: '' }
  const what = { curve: '曲線', surface: '曲面', solid: '3 次元以上の図形', region: '中身のある領域' }[s.kind]
  return { head: `${who} は${what}。例`, example: tupleText(s.example), tail: `およそ ${names.map((n, d) => `${n}: ${show(s.box[d][0])} 〜 ${show(s.box[d][1])}`).join('、')}` }
}

/** lo〜hi の中の n 個（奇数）の値。真ん中と間隔を、間隔の 1/3 ほどの刻みのきりのよい数にする */
export function roundCuts(lo: number, hi: number, n: number): number[] {
  const gap = (hi - lo) / (n + 1)
  if (!(gap > 0)) return Array(n).fill(lo)
  const unit = 10 ** Math.floor(Math.log10(gap))
  const [mid, step] = [Math.round((lo + hi) / 2 / unit) * unit, Math.max(1, Math.round(gap / unit)) * unit]
  const out = Array.from({ length: n }, (_, k) => +(mid + (k - (n - 1) / 2) * step).toPrecision(9))
  return out[0] > lo && out[n - 1] < hi ? out : Array.from({ length: n }, (_, k) => lo + gap * (k + 1))
}

/** 行が使う宣言 (z, w, v) ∈ ℂ³ の文字（次元がちょうど 2 倍のとき）。2 座標ずつの図が、その文字の平面になる */
export function complexLetters(defs: string, dims: number): string[] | null {
  for (const line of defs.split('\n')) {
    const m = /\(([^()]*)\)∈ℂ\^\(?(\d+)\)?$/.exec(line.replace(/[\s{}]/g, ''))
    const letters = m?.[1].split(',')
    if (m && letters && letters.length === Number(m[2]) && 2 * letters.length === dims) return letters
  }
  return null
}

/** 2 座標ずつの組 (x₁, x₂), (x₃, x₄), …。奇数の次元の最後は、1 つ前の座標と */
export function pairsOf(dims: number): [number, number][] {
  return Array.from({ length: Math.ceil(dims / 2) }, (_, k): [number, number] => (2 * k + 1 < dims ? [2 * k, 2 * k + 1] : [dims - 2, dims - 1]))
}

/** 座標を 3 つずつ出した同じ図形の頂点から、頂点ごとの全部の座標（dims 個ずつ）。頂点の数が合わなければ null */
export function fullPoints(parts: readonly { axes: readonly number[]; points: Float32Array }[], dims: number): Float32Array | null {
  const n = (parts[0]?.points.length ?? 0) / 3
  if (n === 0 || parts.some((p) => p.points.length !== 3 * n)) return null
  const out = new Float32Array(n * dims)
  for (const p of parts) for (let k = 0; k < n; k++) for (let d = 0; d < 3; d++) out[k * dims + p.axes[d]] = p.points[3 * k + d]
  return out
}

/** 面を、2 つの座標 a = c・b = d で切った点（見えている 3 つの座標 axes で） */
export function cutPair(full: Float32Array, dims: number, triangles: Uint32Array, a: number, b: number, c: number, d: number, axes: readonly number[]): P3[] {
  const out: P3[] = []
  for (let k = 0; k + 2 < triangles.length; k += 3) {
    const [i, j, l] = [triangles[k] * dims, triangles[k + 1] * dims, triangles[k + 2] * dims]
    const [ux, uy, vx, vy] = [full[j + a] - full[i + a], full[j + b] - full[i + b], full[l + a] - full[i + a], full[l + b] - full[i + b]]
    const area = ux * vy - uy * vx
    if (!(Math.abs(area) > 1e-14)) continue
    const [px, py] = [c - full[i + a], d - full[i + b]]
    const [s, t] = [(px * vy - py * vx) / area, (ux * py - uy * px) / area]
    // 辺の上の点を、隣の三角形と 2 重に数えない
    if (s < 0 || t < 0 || s + t >= 1) continue
    out.push(axes.map((e) => full[i + e] + s * (full[j + e] - full[i + e]) + t * (full[l + e] - full[i + e])) as unknown as P3)
  }
  return out
}
