// 不等式を連ねた行（x² + y² + z² + w² ≤ 1, x > 0 など）の、影の 1 点の上にある値（ShadowCard.svelte。文書 44 の CN13）。
// 条件を 1 つずつ解き（fiber.ts）、解の共通部分を取る。端どうしが丸めの中で同じかどうか決められない所は、未確定として残す

import type { Fiber, FiberEnd, FiberPoint, Op } from './fiber.ts'
import { exactName } from './shadowWalk.ts'

/** 条件 1 つ: 左辺と右辺の差と、0 との関係。ℤ は「左の式が整数」（右は空） */
export interface Condition { left: string; right: string; op: Op | 'ℤ' }

/** 行を「かつ」でつないだ条件に分ける。a < b < c は 2 つ。「または」・否定・所属などがあれば null */
export function conditionsOf(source: string): Condition[] | null {
  let depth = 0
  const parts: string[] = ['']
  const signs: { part: number; at: number; op: Op; size: number }[] = []
  for (let i = 0; i < source.length; i++) {
    const c = source[i]
    if ('([{⦃⟦'.includes(c)) depth++
    else if (')]}⦄⟧'.includes(c)) depth--
    else if (depth === 0) {
      if (';∨¬⇒⇐⇔⊕⊼⊽∣≠∉≈≒:'.includes(c)) return null
      if (c === ',' || c === '∧') {
        parts.push('')
        continue
      }
      if ('=<>≤≥'.includes(c)) {
        const closed = '<>'.includes(c) && source[i + 1] === '='
        signs.push({ part: parts.length - 1, at: parts[parts.length - 1].length, op: closed ? (c === '<' ? '≤' : '≥') : (c as Op), size: closed ? 2 : 1 })
        if (closed) {
          parts[parts.length - 1] += '<='
          i++
          continue
        }
      }
    }
    parts[parts.length - 1] += c
  }
  const out: Condition[] = []
  for (let k = 0; k < parts.length; k++) {
    const own = signs.filter((s) => s.part === k)
    // 整数の条件 w ∈ ℤ。ほかの所属は読まない
    const [value, set, ...more] = parts[k].split('∈')
    if (set !== undefined) {
      if (more.length > 0 || own.length > 0 || set.trim() !== 'ℤ' || value.trim() === '') return null
      out.push({ left: value.trim(), right: '', op: 'ℤ' })
      continue
    }
    if (own.length === 0) return null
    const sides = [...own, null].map((s, j) => parts[k].slice(j === 0 ? 0 : own[j - 1].at + own[j - 1].size, s?.at).trim())
    if (sides.some((s) => s === '')) return null
    own.forEach((s, j) => out.push({ left: sides[j], right: sides[j + 1], op: s.op }))
  }
  return out
}

/** 2 つの値の前後。0: 同じ数と言える、null: 誤差の中で決められない */
function compare(a: { t: number; err: number }, b: { t: number; err: number }): number | null {
  const gap = a.t - b.t
  if (gap === 0 && a.err === 0 && b.err === 0) return 0
  if (Math.abs(gap) > 2 * (a.err + b.err)) return Math.sign(gap)
  const [p, q] = [a, b].map((v) => exactName(v.t, Math.max(2 * v.err, 1e-15 * Math.abs(v.t))))
  return p && q && p.value === q.value ? 0 : null
}

/** 2 つの解の共通部分 */
export function meet(a: Fiber, b: Fiber): Fiber {
  const points: FiberPoint[] = []
  const spans: Fiber['spans'] = []
  const unsure: [number, number][] = []
  const doubt = (...v: { t: number; err: number }[]) => unsure.push([Math.min(...v.map((e) => e.t - e.err)), Math.max(...v.map((e) => e.t + e.err))])
  /** 端 e と f のうち、共通部分の端になるほう（side = 1: 始まりの端、−1: 終わりの端） */
  const tighter = (e: FiberEnd, f: FiberEnd, side: 1 | -1): FiberEnd => {
    const c = compare(e, f)
    if (c === null || c === 0) {
      const [x, y] = [e.cut ? true : e.closed, f.cut ? true : f.closed]
      const closed = x === false || y === false ? false : x === null || y === null || c === null ? (x === true && y === true ? true : null) : true
      return { t: e.cut ? f.t : e.t, err: Math.max(e.err, f.err, c === null ? Math.abs(e.t - f.t) : 0), closed, cut: e.cut && f.cut }
    }
    return c * side > 0 ? e : f
  }
  const shut = (e: FiberEnd) => (e.cut ? true : e.closed)
  for (const s of a.spans)
    for (const u of b.spans) {
      const [from, to] = [tighter(s.from, u.from, 1), tighter(s.to, u.to, -1)]
      const c = compare(from, to)
      if (c === null) doubt(from, to)
      else if (c < 0) spans.push({ from, to })
      else if (c === 0) {
        const own = [shut(from), shut(to)]
        if (own.includes(false)) continue
        if (own.includes(null)) doubt(from, to)
        else points.push({ t: from.t, err: Math.max(from.err, to.err), order: 1 })
      }
    }
  const put = (p: FiberPoint, f: Fiber) => {
    for (const s of f.spans) {
      const [x, y] = [compare(p, s.from), compare(p, s.to)]
      if (x !== null && x < 0) continue
      if (y !== null && y > 0) continue
      const ends = [x === null ? null : x === 0 ? shut(s.from) : true, y === null ? null : y === 0 ? shut(s.to) : true]
      if (ends.includes(false)) continue
      if (ends.includes(null)) doubt(p)
      else points.push(p)
    }
  }
  a.points.forEach((p) => put(p, b))
  b.points.forEach((p) => put(p, a))
  for (const p of a.points)
    for (const q of b.points) {
      const c = compare(p, q)
      if (c === 0) points.push({ t: p.t, err: Math.max(p.err, q.err), order: Math.max(p.order, q.order) })
      else if (c === null) doubt(p, q)
    }
  // 片方で決められない所は、もう片方が外と言えなければ残す
  const blur = (u: readonly [number, number], f: Fiber) => {
    const add = (lo: number, hi: number) => { if (Math.max(lo, u[0]) <= Math.min(hi, u[1])) unsure.push([Math.max(lo, u[0]), Math.min(hi, u[1])]) }
    f.spans.forEach((s) => add(s.from.t - s.from.err, s.to.t + s.to.err))
    f.points.forEach((p) => add(p.t - p.err, p.t + p.err))
    f.unsure.forEach(([p, q]) => add(p, q))
  }
  a.unsure.forEach((u) => blur(u, b))
  b.unsure.forEach((u) => blur(u, a))
  const all = unsure.sort((p, q) => p[0] - q[0])
  const joined: [number, number][] = []
  for (const u of all) {
    const last = joined[joined.length - 1]
    if (last && u[0] <= last[1]) last[1] = Math.max(last[1], u[1])
    else joined.push([...u])
  }
  points.sort((p, q) => p.t - q.t)
  spans.sort((p, q) => p.from.t - q.from.t)
  const known = [a.none, b.none]
  const none = points.length + spans.length + joined.length > 0 ? null : known.includes('nowhere') ? 'nowhere' : known.includes('unseen') ? 'unseen' : 'range'
  return { points: points.filter((p, k) => k === 0 || compare(points[k - 1], p) !== 0), spans, unsure: joined, breaks: none ? [] : [...a.breaks, ...b.breaks].sort((p, q) => p.t - q.t), none }
}
