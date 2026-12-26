// 条件を連ねた行の、影の 1 点の上にある値のうち、
//   - 等式が 2 本以上の図形（x + y + z = w と x² + y² + z² = 1 など）
//   - 整数の条件 w ∈ ℤ
// の分（ShadowCard.svelte。文書 44 の CN13）。1 本の直線の上の解は fiber.ts、共通部分は shadowConditions.ts。
//
// 等式が 2 本以上なら、押した所の画素の粗さのままでは、どの式も満たす点にならない。そこで
//   1. 押した所から 5 画素の中で、全部の等式が成り立つ点と値を探し（最小の動きのニュートン法）、近くのきりのよい点でも成り立てばそちらにする
//   2. その点の上で、1 本の等式の解の全部を候補にし、残りの等式が成り立つものだけを残す
// 候補が全部と言えない・成り立つかを決められないときは、null を返して断る。

import { type Fiber, type Op } from './fiber.ts'
import { meet } from './shadowConditions.ts'
import { along, apart, fiberAt, nicePoint, slope, termsAt, with4, type Field, type Spot } from './shadowWalk.ts'
import type { P3 } from './shadowSection'

/** 条件 1 つ。ℤ は、f が条件の左の式の値（左辺 − 右辺でなく）で、それが整数であること */
export interface Rule { f: Field; op: Op | 'ℤ' }

const EPS = 2 ** -52
/** 整数の点の数の上限（札に書くだけなので、これより多ければ断る） */
const MOST = 400
const STEPS = [0, 0.137, 0.291, 0.423, 0.5, 0.618, 0.767, 0.893, 1]
const NOWHERE: Fiber = { points: [], spans: [], unsure: [], breaks: [], none: 'nowhere' }
const everywhere = (lo: number, hi: number): Fiber => ({ points: [], spans: [{ from: { t: lo, err: 0, closed: true, cut: true }, to: { t: hi, err: 0, closed: true, cut: true } }], unsure: [], breaks: [], none: null })

const exact = (r: Rule) => r.op === '=' || r.op === 'ℤ'
/** 値だけで解く条件（等式 2 本以上・整数の条件）を含むか */
export const isSystem = (rules: readonly Rule[]) => rules.some((r) => r.op === 'ℤ') || rules.filter((r) => r.op === '=').length > 1

/** 条件が成り立つときに 0 になる値 */
const residual = (r: Rule, y: number) => (r.op === 'ℤ' ? y - Math.round(y) : y)

/** 点 p の上で、条件の式の値が t で変わらなければ、その値。変われば null */
function still(r: Rule, p: readonly number[], lo: number, hi: number, size: number): number | null {
  const y = along(r.f, p, STEPS.map((c) => lo + c * (hi - lo)))
  return y.every((v) => Math.abs(v - y[0]) <= 64 * EPS * size) ? y[0] : null
}

/** 式の値が t の 1 次式のときの、整数になる t の全部。1 次式でない・多すぎるなら null */
function integers(r: Rule, p: readonly number[], lo: number, hi: number, size: number): Fiber | null {
  const ts = STEPS.map((c) => lo + c * (hi - lo))
  const y = along(r.f, p, [...ts, 0, 1])
  const b = y[ts.length]
  const a = y[ts.length + 1] - b
  if (!(a !== 0) || !ts.every((t, k) => Math.abs(a * t + b - y[k]) <= 256 * EPS * (size + Math.abs(a * t)))) return null
  const near = (v: number) => (Math.abs(v - Math.round(v)) <= 64 * EPS * (size + Math.abs(v)) ? Math.round(v) : null)
  const [u, v] = [a * lo + b, a * hi + b].sort((s, t) => s - t)
  const [from, to] = [near(u) ?? Math.ceil(u), near(v) ?? Math.floor(v)]
  if (!(to - from < MOST)) return null
  const points = Array.from({ length: Math.max(0, to - from + 1) }, (_, k) => {
    const t = Math.min(hi, Math.max(lo, (from + k - b) / a)) || 0
    return { t, err: (8 * EPS * (size + Math.abs(from + k))) / Math.abs(a), order: 1 }
  }).sort((s, t) => s.t - t.t)
  return { points, spans: [], unsure: [], breaks: [], none: points.length > 0 ? null : 'range' }
}

/** 点 p の上の、等式と整数の条件の全部が成り立つ t（lo 〜 hi）。決められなければ null */
function solveExact(rules: readonly Rule[], p: readonly number[], lo: number, hi: number): Fiber | null {
  const moving: { r: Rule; terms: (t: number) => number }[] = []
  for (const r of rules) {
    const terms = termsAt(r.f, p, lo, hi)
    const size = Math.max(...[lo, (lo + hi) / 2, hi].map(terms), r.op === 'ℤ' ? 1 : 0)
    const y = still(r, p, lo, hi, size)
    if (y === null) {
      moving.push({ r, terms })
      continue
    }
    // t によらない条件: この点で成り立つか、成り立たないか
    const off = Math.abs(residual(r, y))
    if (off > 1e-9 * size) return NOWHERE
    if (!(off <= 1e-12 * size)) return null
  }
  if (moving.length === 0) return everywhere(lo, hi)
  // 候補の全部が分かる条件を 1 つ選ぶ（整数の点の列・重なりの無い根のものを先に）
  const lists = moving.flatMap((m, k) => {
    const all = m.r.op === 'ℤ' ? integers(m.r, p, lo, hi, Math.max(1, m.terms(lo), m.terms(hi))) : fiberAt(m.r.f, p, '=', lo, hi)
    return all && all.spans.length === 0 && all.unsure.length === 0 && all.none !== 'unseen' ? [{ k, all }] : []
  })
  if (lists.length === 0) return null
  const rank = (f: Fiber) => (f.points.some((q) => q.order > 1) ? 1e6 : 0) + f.points.length
  const { k: own, all } = lists.sort((a, b) => Number(moving[b.k].r.op === 'ℤ') - Number(moving[a.k].r.op === 'ℤ') || rank(a.all) - rank(b.all))[0]
  const points: Fiber['points'] = []
  const unsure: [number, number][] = []
  for (const q of all.points) {
    let sure = true
    let out = false
    for (const [k, { r, terms }] of moving.entries()) {
      if (k === own) continue
      const h = 1e-6 * (hi - lo)
      const [y, u, v] = along(r.f, p, [q.t, q.t - h, q.t + h])
      if (!Number.isFinite(y)) { out = true; break }
      const lean = Math.max(Math.abs(u - y), Math.abs(v - y)) / h
      const off = Math.abs(residual(r, y))
      const slack = (Number.isFinite(lean) ? lean : 0) * (4 * q.err + 1e-13 * (1 + Math.abs(q.t))) + 1e-12 * Math.max(terms(q.t), r.op === 'ℤ' ? 1 : 0)
      if (off > 1e3 * slack) { out = true; break }
      if (off > slack) sure = false
    }
    if (out) continue
    if (sure) points.push(q)
    else unsure.push([q.t - q.err, q.t + q.err])
  }
  return { points, spans: [], unsure, breaks: [], none: points.length + unsure.length > 0 ? null : all.none ?? 'range' }
}

/** 点 p の上の、条件の全部が成り立つ値（lo 〜 hi）。決められなければ null */
export function solveRules(rules: readonly Rule[], p: readonly number[], lo: number, hi: number): Fiber | null {
  const own = isSystem(rules)
  const first = own ? solveExact(rules.filter(exact), p, lo, hi) : null
  if (own && !first) return null
  const rest = rules.filter((r): r is { f: Field; op: Op } => !own || !exact(r)).map((r) => fiberAt(r.f, p, r.op, lo, hi))
  return (first ? [first, ...rest] : rest).reduce(meet)
}

/** 連立 1 次方程式 A x = b（小さい対称な行列。ほとんど潰れていれば、その向きは動かさない） */
function solve(A: number[][], b: number[]): number[] {
  const n = b.length
  const top = Math.max(...A.map((r, k) => Math.abs(r[k])))
  const M = A.map((r, k) => [...r.map((v, j) => v + (j === k ? 1e-13 * top : 0)), b[k]])
  for (let c = 0; c < n; c++) {
    const best = M.reduce((s, r, k) => (k >= c && Math.abs(r[c]) > Math.abs(M[s][c]) ? k : s), c)
    ;[M[c], M[best]] = [M[best], M[c]]
    if (M[c][c] === 0) continue
    for (let k = 0; k < n; k++) if (k !== c) { const m = M[k][c] / M[c][c]; for (let j = c; j <= n; j++) M[k][j] -= m * M[c][j] }
  }
  return M.map((r, k) => (r[k] === 0 ? 0 : r[n] / r[k]))
}

/** p の近くで、等式と整数の条件の全部が成り立つ点。now があれば、切る座標はその値のまま */
function onto(rules: readonly Rule[], p: P3, now: number | null, lo: number, hi: number, pixel: number): { point: P3; t: number } | null {
  const h = Math.max(pixel * 0.05, 1e-6)
  const starts = now !== null ? [now] : (() => {
    const n = 200
    const ts = Array.from({ length: n + 1 }, (_, k) => lo + ((hi - lo) * k) / n)
    const total = ts.map(() => 0)
    for (const r of rules) {
      const y = along(r.f, p, ts).map((v) => Math.abs(residual(r, v)))
      const size = r.op === 'ℤ' ? 1 : [...y].filter(Number.isFinite).sort((a, b) => a - b)[y.length >> 1] || 1
      y.forEach((v, k) => (total[k] += Number.isFinite(v) ? v / size : Infinity))
    }
    return ts.map((t, k) => ({ t, v: total[k], low: total[k] <= (total[k - 1] ?? Infinity) && total[k] <= (total[k + 1] ?? Infinity) }))
      .filter((s) => s.low && Number.isFinite(s.v)).sort((a, b) => a.v - b.v).slice(0, 6).map((s) => s.t)
  })()
  let best: { point: P3; t: number; far: number } | null = null
  // 影の点は動かしにくく、値は動かしやすく
  const W = [1, 1, 1, now === null ? 100 : 0]
  for (const start of starts) {
    let [q, t] = [[...p], start]
    let good = false
    for (let k = 0; k < 14; k++) {
      const y = rules.map((r) => residual(r, along(r.f, q, [t])[0]))
      const J = rules.map((r) => slope(r.f, with4(q, t), h))
      if (![...y, ...J.flat()].every(Number.isFinite)) break
      // 式ごとの大きさをそろえる
      const s = J.map((g) => Math.hypot(...g.map((v, d) => v * Math.sqrt(W[d]))) || 1)
      const A = J.map((g, i) => J.map((f, j) => g.reduce((sum, v, d) => sum + W[d] * v * f[d], 0) / (s[i] * s[j])))
      const x = solve(A, y.map((v, i) => v / s[i]))
      const move = [0, 1, 2, 3].map((d) => -W[d] * J.reduce((sum, g, i) => sum + (g[d] * x[i]) / s[i], 0))
      const next = q.map((v, d) => v + move[d])
      const size = Math.hypot(...move)
      if (apart(next, p) > 20 * pixel || !Number.isFinite(size)) break
      ;[q, t] = [next, t + move[3]]
      if (size <= 1e-15 * (1 + Math.hypot(...q, t)) || (k > 3 && size < 1e-13)) { good = true; break }
    }
    if (!good || t < lo - 1e-12 || t > hi + 1e-12) continue
    const far = apart(q, p)
    if (far <= 5 * pixel && (!best || far < best.far)) best = { point: q as unknown as P3, t: Math.min(hi, Math.max(lo, t)), far }
  }
  return best
}

/**
 * 押した所 p の近くの、等式と整数の条件の全部が成り立つ点と、その上の値の全部。
 * now は、断面の点を押したときの切る座標の値。keep なら、p をきりのよい点に寄せない（前に選んだ点）。決められなければ null
 */
export function systemSpot(rules: readonly Rule[], p: P3, now: number | null, lo: number, hi: number, pixel: number, step: number, keep = false): Spot | null {
  const own = rules.filter(exact)
  const has = (f: Fiber, t: number) => f.points.some((q) => Math.abs(q.t - t) <= 4 * q.err + 1e-9 * (hi - lo)) || f.spans.some((s) => t >= s.from.t - 1e-12 && t <= s.to.t + 1e-12)
  const at = (point: P3, t: number | null): Spot | null => {
    const first = solveExact(own, point, lo, hi)
    if (!first || first.none || (t !== null && !has(first, t))) return null
    const fiber = solveRules(rules, point, lo, hi)
    return fiber && { point, rim: first.points.some((q) => q.order % 2 === 0), fiber }
  }
  if (keep) {
    const s = at(p, now)
    if (s) return s
  }
  const near = onto(own, p, now, lo, hi, pixel)
  if (!near) return null
  const nice = nicePoint(near.point, step)
  return (!keep && apart(nice, near.point) <= 3 * pixel ? at(nice, now) : null) ?? at(near.point, near.t)
}

/** 調べた範囲の外（両側に 9 倍ずつ）にも、値があるか・あり得るか */
export function beyond(rules: readonly Rule[], p: readonly number[], lo: number, hi: number): boolean {
  const w = hi - lo
  return [[lo - 9 * w, lo - 1e-9 * w], [hi + 1e-9 * w, hi + 9 * w]].some(([a, b]) => {
    const s = solveRules(rules, p, a, b)
    return !s || s.points.length + s.spans.length > 0
  })
}
