// 射影と断面を行き来する（ShadowCard.svelte）の、画面に依らない中身（文書 44 の CN13）:
//   - 影の 1 点の上にある、隠れた座標の値の全部（解くのは fiber.ts。ここは、押した所の画素の粗さの面倒を見る）
//   - 値の書き方（3/5・√3/2 など、ちょうどの数に合うときだけその字）
//   - 断面の形が変わる値（1 点につぶれて消える・つながり方が変わる）を探す
//   - 断面の値の再生の進め方
// 点は [横, 奥, 縦, 切る座標] の 4 つ。式の値は計算エンジンの答えで、平面の上の値を 1 度にまとめて聞く（1 回の頼みに 1〜2 ms かかり、点の数はほとんど効かない）

import { solveFiber, SPOTS, type Fiber, type Op } from './fiber.ts'
import type { P3, Shape } from './shadowSection'

/** 平面 p + s u + t v の上の「左辺 − 右辺」。値の無い点は NaN */
export type Field = (p: readonly number[], u: readonly number[], v: readonly number[], at: [number, number][]) => number[]

const NONE = [0, 0, 0, 0]
const unit = (d: number, size = 1) => NONE.map((_, k) => (k === d ? size : 0))
export const with4 = (p: readonly number[], t: number) => [p[0], p[1], p[2], t]
/** 切る座標の向きの直線の上の値 */
export const along = (f: Field, p: readonly number[], ts: readonly number[]) => f(with4(p, 0), unit(3), NONE, ts.map((t) => [t, 0]))

// ---- 値の書き方 ----

const SQUAREFREE = [1, 2, 3, 5, 6, 7, 10, 11, 13, 14, 15, 17, 19, 21, 22, 23, 26, 29, 30]

/** v が、誤差 eps の中でちょうどの数（整数・分母 12 までの分数・小数 4 桁まで・√ の入った分数）なら、その字と値。違えば null */
export function exactName(v: number, eps = 1e-12): { text: string; value: number } | null {
  const size = Math.abs(v)
  if (!(size < 1000)) return null
  const sign = v < 0 ? '−' : ''
  if (size <= eps) return { text: '0', value: 0 }
  const hit = (text: string, value: number) => (Math.abs(size - value) <= eps ? { text: sign + text, value: v < 0 ? -value : value } : null)
  for (let q = 1; q <= 12; q++) {
    const p = Math.round(size * q)
    const got = hit(q === 1 ? `${p}` : `${p}/${q}`, p / q)
    if (got) return got
  }
  const round = Math.round(size * 100) / 100
  const short = hit(String(round), round)
  if (short) return short
  // 細かい小数（0.3749）は、誤差がずっと小さいときだけ
  if (eps <= 1e-9) {
    const fine = Math.round(size * 1e4) / 1e4
    const got = hit(String(fine), fine)
    if (got) return got
  }
  if (size > 30) return null
  for (let q = 1; q <= 12; q++)
    for (const s of SQUAREFREE.slice(1)) {
      const k = Math.round((size * q) / Math.sqrt(s))
      if (k === 0) continue
      const got = hit(`${k === 1 ? '' : k}√${s}${q === 1 ? '' : `/${q}`}`, (k * Math.sqrt(s)) / q)
      if (got) return got
    }
  return null
}

/** v 以下で一番大きい 1・2・5 × 10ⁿ */
export function niceBelow(v: number): number {
  const m = 10 ** Math.floor(Math.log10(v))
  return +((v >= 5 * m ? 5 : v >= 2 * m ? 2 : 1) * m).toPrecision(6)
}

const plain = (v: number, digits = 3) => {
  const s = String(+v.toPrecision(digits))
  return (s === '-0' ? '0' : s).replace('-', '−')
}
/** ちょうどの数ならその字、違えば「約 0.714」 */
export const valueText = (v: number, eps?: number) => exactName(v, eps)?.text ?? `約 ${plain(v)}`
/** 図の下の「断面: w = …」: 3 桁で書き切れる小数はそのまま */
export const cutText = (v: number) => (+v.toPrecision(3) === v ? plain(v) : valueText(v))

// ---- 1 点の上の値 ----

function median(v: readonly number[]): number {
  const s = v.map(Math.abs).filter(Number.isFinite).sort((a, b) => a - b)
  return s[s.length >> 1] ?? 0
}

const spread = (a: number, b: number, n: number) => Array.from({ length: n + 1 }, (_, k) => (k === n ? b : a + ((b - a) * k) / n))

/**
 * 点 p の上の t での、式の項の大きさ（計算の丸めは、その 2⁻⁵² 倍ほど）。
 * 式の中身は読めないので、原点から点までの間の値の大きさで見積もる（縁では、値は 0 でも途中の項は 0 でない）
 */
export function termsAt(f: Field, p: readonly number[], lo: number, hi: number): (t: number) => number {
  const n = 32
  const part = SPOTS
  const size = (ts: readonly number[]) => {
    const y = f(NONE, with4(p, 0), unit(3), ts.flatMap((t) => part.map((c): [number, number] => [c, c * t])))
    return ts.map((_, k) => 4 * median(y.slice(5 * k, 5 * k + 5)))
  }
  const known = size(spread(lo, hi, n))
  return (t) => {
    const k = Math.floor(((t - lo) / (hi - lo)) * n)
    return k >= 0 && k < n ? Math.max(known[k], known[k + 1]) : t === hi ? known[n] : size([t])[0]
  }
}

/** 点 p の上で、式の値と 0 の関係 op が成り立つ t の全部（lo〜hi の中）。決め方は fiber.ts */
export const fiberAt = (f: Field, p: readonly number[], op: Op, lo: number, hi: number): Fiber => solveFiber((ts) => along(f, p, ts), lo, hi, op, termsAt(f, p, lo, hi))

/** 区間ごとの、sign·f の一番小さい所。まとめて詰める */
function refineValleys(f: Field, p: readonly number[], spans: readonly { a: number; b: number; sign: number }[]): { t: number; m: number }[] {
  if (spans.length === 0) return []
  const N = 16
  let now = spans.map((s) => ({ ...s, t: (s.a + s.b) / 2, m: Infinity }))
  for (let r = 0; r < 9; r++) {
    const lines = now.map(({ a, b }) => spread(a, b, N))
    const ys = along(f, p, lines.flat())
    now = now.map((s, i) => {
      // 同じ小ささの点が並んだら（底が平らに見える細かさ）、その真ん中
      const y = Array.from(lines[i], (_, j) => { const v = s.sign * ys[i * (N + 1) + j]; return Number.isFinite(v) ? v : Infinity })
      const low = Math.min(...y)
      const [first, last] = [y.indexOf(low), y.lastIndexOf(low)]
      const k = (first + last) / 2
      const [lo, hi] = [Math.max(0, Math.floor(k) - 1), Math.min(N, Math.ceil(k) + 1)]
      const ts = lines[i]
      return { ...s, a: ts[lo], b: ts[hi], t: ts[0] + ((ts[N] - ts[0]) * k) / N, m: s.sign * low }
    })
  }
  return now.map(({ t, m }) => ({ t, m }))
}

/** 点 p の上で、式の値が増えるか減るかの向きの替わる所（影の縁では、ここの値が 0） */
function turns(f: Field, p: readonly number[], lo: number, hi: number, n = 48): { t: number; m: number; sign: number }[] {
  const ts = spread(lo, hi, n)
  const ys = along(f, p, ts)
  const spans: { a: number; b: number; sign: number }[] = []
  for (let k = 1; k < n; k++) {
    const [up, down] = [ys[k] - ys[k - 1], ys[k + 1] - ys[k]]
    if (up * down < 0 || (up === 0) !== (down === 0)) spans.push({ a: ts[k - 1], b: ts[k + 1], sign: up < 0 || down > 0 ? 1 : -1 })
  }
  return refineValleys(f, p, spans).map((v, k) => ({ ...v, sign: spans[k].sign }))
}

/** f の傾き [横, 奥, 縦, 切る座標] */
export function slope(f: Field, q: readonly number[], h: number): number[] {
  const at: [number, number][] = [[h, 0], [-h, 0], [0, h], [0, -h]]
  const [a, b] = [f(q, unit(0), unit(1), at), f(q, unit(2), unit(3), at)]
  return [a[0] - a[1], a[2] - a[3], b[0] - b[1], b[2] - b[3]].map((d) => d / (2 * h))
}

export interface Spot {
  point: P3
  /** 影の縁の上か（値の 2 つが 1 つに重なる所） */
  rim: boolean
  fiber: Fiber
  /** 調べた範囲の外にも値がある（点を書くときに、範囲も書く） */
  beyond?: boolean
}
/** 偶数の重なりの根（符号が変わらず、触れるだけ） */
const touches = (s: Fiber) => s.points.some((r) => r.order % 2 === 0)
export const nicePoint = (q: readonly number[], step: number) => q.map((v) => +(Math.round(v / step) * step).toPrecision(12) || 0) as unknown as P3
export const apart = (p: readonly number[], q: readonly number[]) => Math.hypot(...p.map((v, d) => v - q[d]))

/**
 * 押した所 p の上の値。押した所には画素の粗さがあるので、
 *   - 影の縁から 2.5 画素の中なら、縁の上の点に寄せる（そこで本当に重根になると確かめられたときだけ）
 *   - ほかは、近くのきりのよい点（step の倍数）に寄せる
 * 動かすのは点だけで、値は動かした点で解き直す。pixel は 1 画素の長さ（式の座標で）。
 * edge が false なら縁には寄せない（断面の中身の点を押したとき。今の断面から外れないように）
 */
export function spotAt(f: Field, p: P3, op: Op, lo: number, hi: number, pixel: number, step: number, edge = true): Spot {
  const spot = (q: P3, equal: Fiber): Spot => ({ point: q, rim: touches(equal), fiber: op === '=' ? equal : fiberAt(f, q, op, lo, hi) })
  if (edge)
    for (const s of turns(f, p, lo, hi).sort((a, b) => Math.abs(a.m) - Math.abs(b.m)).slice(0, 4)) {
      const q = toRim(s)
      if (!q) continue
      const nice = nicePoint(q, step)
      for (const c of apart(nice, q) <= 1.5 * pixel ? [nice, q] : [q]) {
        const equal = fiberAt(f, c, '=', lo, hi)
        if (touches(equal)) return spot(c, equal)
      }
    }
  const here = fiberAt(f, p, '=', lo, hi)
  const nice = nicePoint(p, step)
  if (apart(nice, p) <= 3 * pixel) {
    const there = fiberAt(f, nice, '=', lo, hi)
    if (there.points.length === here.points.length || touches(there)) return spot(nice, there)
  }
  return spot(p, here)

  /** 向きの替わる所の値が 0 になるまで、見えている 3 つの向きへ動かす。遠ければ null */
  function toRim(s: { t: number; m: number; sign: number }): P3 | null {
    const h = Math.max(pixel * 0.05, 1e-6)
    const width = (hi - lo) / 40
    let [q, t, m] = [[...p], s.t, s.m]
    for (let k = 0; k < 7 && m !== 0; k++) {
      const g = slope(f, with4(q, t), h).slice(0, 3)
      const size = Math.hypot(...g)
      if (!(size > 0) || Math.abs(m) / size > (k === 0 ? 2.5 : 5) * pixel) return null
      const next = q.map((v, d) => v - (m * g[d]) / size ** 2)
      // もう丸めの大きさしか動かない
      if (k > 1 && apart(next, q) < 1e-15 * Math.max(1, Math.hypot(...q))) break
      q = next
      ;[{ t, m }] = refineValleys(f, q, [{ a: Math.max(lo, t - width), b: Math.min(hi, t + width), sign: s.sign }])
    }
    return apart(q, p) <= 5 * pixel ? (q as unknown as P3) : null
  }
}

/** p から 3 画素の中のきりのよい点。無ければ p のまま */
export function tidyPoint(p: P3, pixel: number, step: number): P3 {
  const nice = nicePoint(p, step)
  return apart(nice, p) <= 3 * pixel ? nice : p
}

/** 断面（切る座標 = t）の上の点 p を、近くのきりのよい点か、式がちょうど成り立つ点に寄せて、その上の値の全部（= 0） */
export function onSection(f: Field, p: P3, t: number, lo: number, hi: number, pixel: number, step: number): Spot {
  const noise = (q: readonly number[]) => 2 ** -49 * termsAt(f, q, lo, hi)(t)
  const value = (q: readonly number[]) => Math.abs(along(f, q, [t])[0])
  const nice = nicePoint(p, step)
  let q: readonly number[] = p
  if (apart(nice, p) <= 3 * pixel && value(nice) <= noise(nice)) q = nice
  else
    for (let k = 0; k < 6; k++) {
      const m = along(f, q, [t])[0]
      const g = slope(f, with4(q, t), Math.max(pixel * 0.05, 1e-6)).slice(0, 3)
      const size = Math.hypot(...g)
      if (m === 0 || !(size > 0) || Math.abs(m) / size > 4 * pixel) break
      q = q.map((v, d) => v - (m * g[d]) / size ** 2)
    }
  const fiber = fiberAt(f, q, '=', lo, hi)
  const point = q as unknown as P3
  if (!(value(q) <= noise(q))) return { point, rim: touches(fiber), fiber }
  // t は解。見つかった値のうち、t までの間の式の値がずっと丸めの大きさのものは、t と同じ値
  const same = fiber.points.filter((r) => along(f, q, spread(r.t, t, 8)).every((y) => Math.abs(y) <= noise(q)))
  const own = { t, err: Math.max(0, ...same.map((r) => Math.abs(r.t - t) + r.err)), order: same.reduce((s, r) => s + r.order, 0) || 1 }
  return { point, rim: own.order % 2 === 0, fiber: { ...fiber, points: [...fiber.points.filter((r) => !same.includes(r)), own].sort((a, b) => a.t - b.t), unsure: fiber.unsure.filter(([a, b]) => t < a || t > b), none: null } }
}

/** 今の値 t が、解の中にあるか */
export function within(s: Fiber, t: number, range: number): boolean {
  const at = (e: { t: number; err: number }) => Math.abs(e.t - t) <= Math.max(2 * e.err, 1e-12 * range)
  return s.points.some(at) || s.spans.some((v) => {
    if (at(v.from) || at(v.to)) return !![v.from, v.to].find(at)!.closed
    return t > v.from.t && t < v.to.t
  })
}

/** 札の 1 行の部品: 文か、押すと断面が動く値 */
export type Part = string | { v: number; text: string }

/** 解の全部の文。値は unit 倍して出す（斜めに切るときの、切る面の左辺の値） */
export function fiberParts({ fiber: s, rim, beyond }: Spot, op: Op | 'ℤ', name: string, unit: number, lo: number, hi: number): Part[] {
  const spell = (t: number, err: number): Part => {
    const v = t * unit
    const known = exactName(v, Math.max(2 * err, 1e-15 * Math.abs(t)) * unit)
    return { v: known?.value ?? v, text: known?.text ?? `約 ${plain(v, digits)}` }
  }
  // 近い 2 つの値が同じ字にならない桁まで書く（0.37 の近くの、10⁻⁵ しか離れていない 2 点など）
  const all = [...s.points.map((r) => r.t), ...s.spans.flatMap((v) => [v.from.t, v.to.t])].map((t) => t * unit)
  const apart = new Set(all).size
  let digits = 3
  while (digits < 15 && new Set(all.map((v) => plain(v, digits))).size < apart) digits++
  // 範囲の端は書いたとおりに（±2.000001 を ±2 と書かない）
  const side = (t: number) => (unit === 1 ? String(+t.toPrecision(12)).replace('-', '−') : plain(t * unit))
  const scope = `${side(lo)} 〜 ${side(hi)}`
  const out: Part[] = []
  const notes: string[] = []
  if (s.none === 'nowhere') out.push(`ここには重なっていない（空${rim && op !== '=' ? '。縁は含まない' : ''}）`)
  else if (s.none === 'range') out.push(`${scope} の中には無い`)
  else if (s.none) out.push('見つからなかった（無いとは限らない）')
  if (s.points.length > 0) {
    // 多ければ、両端だけ書く
    const each = s.points.map((r) => spell(r.t, r.err))
    out.push(`${name} =`, ...(each.length > 7 ? [...each.slice(0, 2), '…', ...each.slice(-2)] : each))
    notes.push(`${s.points.length} 点${rim && s.points.length === 1 ? '・縁で重なる' : ''}${beyond ? `。${scope} で調べた` : ''}`)
  }
  for (const { from, to } of s.spans) {
    if (out.length > 0) out.push('、')
    if (from.cut && to.cut) {
      out.push(`${name} は調べた範囲 ${scope} の全体`)
      continue
    }
    const sign = (closed: boolean | null) => (closed === null ? '≤?' : closed ? '≤' : '<')
    if (!from.cut) out.push(spell(from.t, from.err), sign(from.closed))
    out.push(name)
    if (!to.cut) out.push(sign(to.closed), spell(to.t, to.err))
  }
  const ends = s.spans.flatMap((v) => [v.from, v.to]).filter((e) => !e.cut)
  if (ends.length > 0) {
    const how = ends.some((e) => e.closed === null) ? '端は未確定' : ends.every((e) => e.closed) ? '端を含む' : ends.some((e) => e.closed) ? '含まない端もある' : '端を含まない'
    notes.push(`${s.spans.length > 1 ? `${s.spans.length} つの` : ''}区間・${how}${ends.length < 2 * s.spans.length ? `。${scope} で調べた` : ''}`)
  }
  if (notes.length > 0) out.push(`（${notes.join('と、')}）`)
  // 決められなかった所・値の無い所は、いつも言う
  const near = (t: number) => plain(t * unit)
  if (s.unsure.length > 0) out.push(`約 ${s.unsure.slice(0, 3).map(([a, b]) => near((a + b) / 2)).join('、')} の近くは決められない`)
  const poles = s.breaks.filter((b) => b.kind === 'pole')
  if (poles.length > 0) out.push(`${name} = ${poles.slice(0, 3).map((b) => exactName(b.t * unit, 1e-12 * (hi - lo) * unit)?.text ?? `約 ${near(b.t)}`).join('、')}${poles.length > 3 ? ' など' : ''} では値が無い（無限大）`)
  return out
}
export const partsText = (v: readonly Part[]) => v.map((p) => (typeof p === 'string' ? p : p.text)).join(' ').replace(/ (?=[（、])|(?<=、) /g, '')

// ---- 形の変わる値 ----

export interface Change {
  /** 切る値 */
  t: number
  /** ちょうどの値に詰められたか（だめなら格子と二分法のおよその値） */
  sharp: boolean
  /** point: 1 点になって消える、end: つぶれて消える、join: つながり方が変わる */
  kind: 'point' | 'end' | 'join'
  /** すべての点を含む断面と、空の断面が入れ替わる */
  whole?: boolean
  /** t のすぐ下・すぐ上の、つながっている部分の数（空なら 0） */
  pieces: [number, number]
  /** 変わる所の点 */
  at?: P3
}
/** 断面の形の目印: つながっている部分の数と、穴の数で変わる数。空なら null */
export type Sign = { pieces: number; euler: number } | null
/** すべての点を含む断面（w だけの不等式など） */
export const WHOLE: Sign = { pieces: 1, euler: -1e9 }
export const sameSign = (a: Sign, b: Sign) => a?.pieces === b?.pieces && a?.euler === b?.euler

/** 頂点を場所でまとめる（同じ所に重なった頂点を 1 つに） */
function weld(n: number, key: (k: number) => string): Int32Array {
  const known = new Map<string, number>()
  const out = new Int32Array(n)
  for (let k = 0; k < n; k++) {
    const s = key(k)
    const m = known.get(s)
    if (m === undefined) known.set(s, k)
    out[k] = m ?? k
  }
  return out
}
class Groups {
  private up = new Map<number, number>()
  find(k: number): number {
    if (!this.up.has(k)) this.up.set(k, k)
    let r = k
    while (this.up.get(r) !== r) r = this.up.get(r)!
    for (let c = k; c !== r; ) [c] = [this.up.get(c)!, this.up.set(c, r)]
    return r
  }
  join(a: number, b: number) {
    this.up.set(this.find(a), this.find(b))
  }
  get count() {
    let n = 0
    for (const [k, r] of this.up) if (k === r) n++
    return n
  }
}

/** 断面の面のメッシュの目印。size は図の大きさ */
export function meshSign(s: Shape | null, size: number): Sign {
  if (!s || s.points.length === 0) return null
  if (s.dots || s.triangles.length === 0) return { pieces: s.points.length / 3, euler: s.points.length / 3 }
  const g = size * 1e-5
  const id = weld(s.points.length / 3, (k) => `${Math.round(s.points[3 * k] / g)},${Math.round(s.points[3 * k + 1] / g)},${Math.round(s.points[3 * k + 2] / g)}`)
  const groups = new Groups()
  const edges = new Set<string>()
  let faces = 0
  for (let k = 0; k + 2 < s.triangles.length; k += 3) {
    const [a, b, c] = [id[s.triangles[k]], id[s.triangles[k + 1]], id[s.triangles[k + 2]]]
    if (a === b || b === c || c === a) continue
    faces++
    groups.join(a, b)
    groups.join(b, c)
    for (const [i, j] of [[a, b], [b, c], [c, a]]) edges.add(i < j ? `${i},${j}` : `${j},${i}`)
  }
  if (faces === 0) return null
  const used = new Set([...edges].flatMap((e) => e.split(',')))
  return { pieces: groups.count, euler: used.size - edges.size + faces }
}

/** 影のメッシュ（頂点に隠れた値）を t で切った口の目印。何度も切るので、頂点をまとめるのは初めに 1 度だけ */
export function levelSigns(s: Shape): (t: number) => Sign {
  const w = s.hidden!
  const n = w.length
  if (s.curve)
    return (t) => {
      let pieces = 0
      for (let k = 0; k + 1 < n; k++) if (w[k] < t !== w[k + 1] < t && Number.isFinite(w[k] - w[k + 1])) pieces++
      return pieces > 0 ? { pieces, euler: 0 } : null
    }
  const size = s.points.reduce((m, v) => (Math.abs(v) > m ? Math.abs(v) : m), 1e-9) * 1e-5
  const id = weld(n, (k) => [s.points[3 * k], s.points[3 * k + 1], s.points[3 * k + 2], w[k]].map((v) => Math.round(v / size)).join())
  return (t) => {
    const groups = new Groups()
    const tag = (a: number, b: number) => (a < b ? a * n + b : b * n + a)
    for (let k = 0; k + 2 < s.triangles.length; k += 3) {
      const v = [id[s.triangles[k]], id[s.triangles[k + 1]], id[s.triangles[k + 2]]]
      const hit = [0, 1, 2].filter((i) => w[v[i]] < t !== w[v[(i + 1) % 3]] < t && Number.isFinite(w[v[i]] - w[v[(i + 1) % 3]]))
      if (hit.length === 2) groups.join(tag(v[hit[0]], v[(hit[0] + 1) % 3]), tag(v[hit[1]], v[(hit[1] + 1) % 3]))
    }
    return groups.count > 0 ? { pieces: groups.count, euler: 0 } : null
  }
}

/** 4 元の 1 次方程式 (JᵀJ + λ) d = −Jᵀ r（足りない向きには動かない） */
function solve4(J: number[][], r: number[]): number[] {
  const A = NONE.map((_, i) => NONE.map((_, j) => J.reduce((s, row) => s + row[i] * row[j], 0)))
  const b = NONE.map((_, i) => -J.reduce((s, row, k) => s + row[i] * r[k], 0))
  const lambda = 1e-6 * (A[0][0] + A[1][1] + A[2][2] + A[3][3]) + 1e-300
  for (let i = 0; i < 4; i++) A[i][i] += lambda
  for (let i = 0; i < 4; i++) {
    let m = i
    for (let k = i + 1; k < 4; k++) if (Math.abs(A[k][i]) > Math.abs(A[m][i])) m = k
    ;[A[i], A[m], b[i], b[m]] = [A[m], A[i], b[m], b[i]]
    for (let k = i + 1; k < 4; k++) {
      const c = A[k][i] / A[i][i]
      for (let j = i; j < 4; j++) A[k][j] -= c * A[i][j]
      b[k] -= c * b[i]
    }
  }
  const d = [0, 0, 0, 0]
  for (let i = 3; i >= 0; i--) d[i] = (b[i] - A[i].reduce((s, v, j) => (j > i ? s + v * d[j] : s), 0)) / A[i][i]
  return d
}

interface Tight {
  point: P3
  t: number
  /** 見えているどの向きに離れても、式の値の符号が同じ（この断面は、近くではこの 1 点だけ） */
  lone: boolean
}
/** 2 階の傾きの行列が、正か負に定まっているか（輪のように続く所では、続く向きの傾きが 0） */
function definite(H: number[][]): boolean {
  const s = Math.sign(H[0][0])
  const [[a, b, c], [, d, e], [, , f]] = H.slice(0, 3).map((r) => r.slice(0, 3).map((v) => s * v))
  const det = a * (d * f - e * e) - b * (b * f - c * e) + c * (b * e - c * d)
  return a > 0 && a * d - b * b > 0 && det > 1e-4 * ((a + d + f) / 3) ** 3
}

/** 式の値も、見えている 3 つの向きの傾きも 0 になる点（断面の形はここで変わる）を、start から詰める */
export async function critical(f: Field, start: readonly number[], size: number, reach: number, scale: number, rest: () => Promise<void>): Promise<Tight | null> {
  const U = [size, size, size, reach].map((v, d) => unit(d, v))
  const h = 1e-3
  let q = [...start]
  let moved = Infinity
  for (let k = 0; k < 25; k++) {
    // 2 つの向きの組ごとの 3×3 の値から、傾きと 2 階の傾き
    const g = [0, 0, 0, 0]
    const H = NONE.map(() => [0, 0, 0, 0])
    let value = NaN
    for (const [a, b] of [[0, 1], [2, 3], [0, 2], [0, 3], [1, 2], [1, 3]]) {
      const y = f(q, U[a], U[b], [[0, 0], [h, 0], [-h, 0], [0, h], [0, -h], [h, h], [-h, -h], [h, -h], [-h, h]]).map((v) => v / scale)
      if (!y.every(Number.isFinite)) return null
      value = y[0]
      g[a] = (y[1] - y[2]) / (2 * h)
      g[b] = (y[3] - y[4]) / (2 * h)
      H[a][a] = (y[1] + y[2] - 2 * y[0]) / h ** 2
      H[b][b] = (y[3] + y[4] - 2 * y[0]) / h ** 2
      H[a][b] = H[b][a] = (y[5] + y[6] - y[7] - y[8]) / (4 * h ** 2)
    }
    if (moved < 1e-12 && Math.abs(value) < 1e-12 && Math.hypot(g[0], g[1], g[2]) < 1e-5) return { point: q.slice(0, 3) as unknown as P3, t: q[3], lone: definite(H) }
    let d = solve4([g, H[0], H[1], H[2]], [value, g[0], g[1], g[2]])
    const long = Math.hypot(...d)
    if (!Number.isFinite(long)) return null
    if (long > 0.3) d = d.map((v) => (v * 0.3) / long)
    // 輪のように続く所では、輪に沿ってずれ続けるので、切る値だけを見る
    moved = Math.abs(d[3])
    q = q.map((v, i) => v + d[i] * U[i][i])
    await rest()
  }
  return null
}

/** 切る座標 = t の断面の箱の中で、傾きが小さい所（critical の始める点）。式の値が 0 に近い順に 4 つまで */
async function calmSpots(f: Field, center: P3, half: number, t: number, rest: () => Promise<void>): Promise<{ spots: number[][]; scale: number }> {
  const n = 13
  const line = spread(-1, 1, n - 1)
  const y: number[] = []
  for (const c of line) {
    y.push(...f([center[0], center[1], center[2] + half * c, t], unit(0, half), unit(1, half), line.flatMap((b) => line.map((a): [number, number] => [a, b]))))
    await rest()
  }
  const at = (i: number, j: number, k: number) => y[(k * n + j) * n + i]
  const steep = (i: number, j: number, k: number) => Math.hypot(at(i + 1, j, k) - at(i - 1, j, k), at(i, j + 1, k) - at(i, j - 1, k), at(i, j, k + 1) - at(i, j, k - 1))
  const inner = Array.from({ length: n - 2 }, (_, i) => i + 1)
  const g = new Map(inner.flatMap((k) => inner.flatMap((j) => inner.map((i) => [`${i},${j},${k}`, steep(i, j, k)] as const))))
  const spots: { p: number[]; v: number }[] = []
  for (const k of inner) for (const j of inner) for (const i of inner) {
    const own = g.get(`${i},${j},${k}`)!
    if (!Number.isFinite(own)) continue
    let low = true
    for (let d = 0; d < 27 && low; d++) if (d !== 13) low = !(g.get(`${i + (d % 3) - 1},${j + (Math.floor(d / 3) % 3) - 1},${k + Math.floor(d / 9) - 1}`)! < own)
    if (low) spots.push({ p: [center[0] + half * line[i], center[1] + half * line[j], center[2] + half * line[k], t], v: Math.abs(at(i, j, k)) })
  }
  return { spots: spots.sort((a, b) => a.v - b.v).slice(0, 4).map((s) => s.p), scale: median(y) || 1 }
}

export interface Walk {
  changes: Change[]
  /** 図形の見つかった範囲。無ければ null */
  extent: [number, number] | null
  /** 多すぎて、途中でやめたか */
  cut: boolean
}

const MANY = 8

/**
 * 切る値を lo〜hi で動かして、断面の目印が変わる所を探す。sign(t) は断面 1 枚の目印と、空でなければその真ん中の点。
 * 二分法で詰め、式があれば「値も傾きも 0」の点で確かめる。確かめられない「つながり方」の変わり目（表示範囲で切れただけの所など）は数えない
 */
export async function findChanges(v: {
  lo: number
  hi: number
  /** 図形のあるおよその範囲（ここを細かく） */
  dense: readonly [number, number]
  sign: (t: number) => Promise<{ sign: Sign; middle?: P3; dot?: P3 } | null>
  /** 等式・不等式の式。点の座標で決まる図形なら null（およその値だけ） */
  field: Field | null
  /** 端を含まない不等式（<）か。1 点に縮んだ所は空 */
  open?: boolean
  center: P3
  half: number
  rest: () => Promise<void>
  onProgress?: (done: number, all: number) => void
}): Promise<Walk | null> {
  const { lo, hi, sign, field: f, rest } = v
  const [a0, b0] = v.dense
  const pad = (b0 - a0) / 12
  const inner = spread(Math.max(lo, a0 - pad), Math.min(hi, b0 + pad), 28)
  const ts = [...new Set([...spread(lo, hi, 16), ...inner])].sort((a, b) => a - b).filter((t, k, all) => k === 0 || t - all[k - 1] > (hi - lo) * 1e-6)
  const got: { t: number; sign: Sign; middle?: P3 }[] = []
  for (const t of ts) {
    const s = await sign(t)
    if (!s) return null
    got.push({ t, sign: s.sign, middle: s.middle })
    v.onProgress?.(got.length, ts.length)
  }
  const some = got.filter((g) => g.sign)
  const extent: [number, number] | null = some.length > 0 ? [some[0].t, some[some.length - 1].t] : null
  const changes: Change[] = []
  let cut = false
  const wide = extent ? Math.max(extent[1] - extent[0], (hi - lo) / 100) : hi - lo
  type Sample = (typeof got)[number]
  /** a と b の間の変わり目を 1 つ詰める。途中でやめたら false */
  async function examine(a0: Sample, b0: Sample, depth: number): Promise<boolean> {
    if (sameSign(a0.sign, b0.sign)) return true
    if (changes.length >= MANY) return (cut = true)
    // 空になる所があれば、まずそこ（消える間際の細い図形は、メッシュがちぎれて数が揺れる）
    const gone = !a0.sign || !b0.sign
    let [a, b] = [a0, b0]
    const halve = async (steps: number) => {
      for (let r = 0; r < steps; r++) {
        const t = (a.t + b.t) / 2
        const s = await sign(t)
        if (!s) return false
        const m = { t, sign: s.sign, middle: s.middle }
        if (gone ? !m.sign === !a.sign : sameSign(m.sign, a.sign)) a = m
        else b = m
      }
      return true
    }
    if (!(await halve(f ? 5 : 16))) return false
    const mid = (a.t + b.t) / 2
    let best: Tight | null = null
    if (f) {
      const { spots, scale } = await calmSpots(f, v.center, v.half, mid, rest)
      const middle = (a.sign ? a : b).middle
      for (const s of [...(gone && middle ? [[...middle, mid]] : []), ...spots]) {
        const c = await critical(f, s, v.half, wide / 2, scale, rest)
        if (!c || c.t < lo - 1e-9 || c.t > hi + 1e-9 || Math.abs(c.t - mid) > Math.max(2 * (b.t - a.t), wide * 0.02) || c.point.some((x, d) => Math.abs(x - v.center[d]) > v.half * 1.02)) continue
        if (!best || Math.abs(c.t - mid) < Math.abs(best.t - mid) - 1e-9) best = c
        if (gone) break
      }
      // 確かめられない端は、二分法をもう少し
      if (!best && gone && !(await halve(7))) return false
    }
    if (best || gone || !f) {
      const t = best ? (exactName(best.t, 1e-11 * wide)?.value ?? best.t) : (a.t + b.t) / 2
      // 同じ所を 2 度見つけたもの（標本がちょうど変わり目に当たったとき・ちぎれたメッシュ）は 1 つに
      const same = changes.find((c) => Math.abs(c.t - t) <= (best && c.sharp ? 1e-7 : 0.004) * wide)
      if (same) {
        if (gone && same.kind === 'join') same.kind = 'end'
      } else {
        const dot = best ? (await sign(t))?.dot : undefined
        const point = dot ?? best?.point
        changes.push({ t, sharp: !!best, kind: dot || (gone && best?.lone && !v.open) ? 'point' : gone ? 'end' : 'join', pieces: [a.sign?.pieces ?? 0, b.sign?.pieces ?? 0], ...(point ? { at: point } : {}), ...(gone && [a, b].some((s) => sameSign(s.sign, WHOLE)) ? { whole: true } : {}) })
      }
    }
    if (depth >= 2) return true
    return gone ? (a.sign ? examine(a0, a, depth + 1) : examine(b, b0, depth + 1)) : examine(b, b0, depth + 1)
  }
  for (let k = 0; k + 1 < got.length && !cut; k++) if (!(await examine(got[k], got[k + 1], 0))) return null
  changes.sort((a, b) => a.t - b.t)
  // 部分の数は、変わり目から少し離れた標本で数える（近くにほかの変わり目があれば、詰めた所のまま）
  changes.forEach((c, i) => {
    const near = (from: number, to: number) => got.filter((g) => g.t > from && g.t < to)
    const below = near(changes[i - 1]?.t ?? -Infinity, c.t - wide * 1e-3).at(-1)
    const above = near(c.t + wide * 1e-3, changes[i + 1]?.t ?? Infinity)[0]
    if (below) c.pieces[0] = below.sign?.pieces ?? 0
    if (above) c.pieces[1] = above.sign?.pieces ?? 0
  })
  return { changes, extent, cut }
}

/** 変わり目の文（t を増やす向き）。open: 端を含まない不等式（ちょうどその値の断面は空） */
export function changeText(c: Change, open = false): string {
  if (c.whole) return `${c.sharp ? 'ここ' : 'この辺り'}で、${c.pieces[0] > 0 ? '全部の点から空' : '空から全部の点'}に変わる`
  if (c.kind === 'point') return 'ここで 1 点になる'
  if (c.kind === 'end') return !c.sharp ? 'この辺りで消える' : open ? 'つぶれて、ここでは空になる' : 'ここでつぶれて消える'
  return `つながり方が変わる${c.pieces[0] !== c.pieces[1] ? `（${c.pieces[0]} 個 → ${c.pieces[1]} 個）` : ''}`
}

// ---- 再生 ----

/** 図形のある範囲を通る秒数・外の空の範囲を通る秒数（片側）・変わり目で止まる秒数 */
export const INSIDE_SECONDS = 6
export const EMPTY_SECONDS = 1.2
export const STOP_SECONDS = 1

/** t から dt 秒進める。途中に変わり目があれば、そこで止まる（stop はその番号） */
export function walkOn(t: number, dt: number, v: { lo: number; hi: number; extent: readonly [number, number] | null; stops: readonly number[] }): { t: number; stop: number; end: boolean } {
  const [a, b] = v.extent ?? [v.lo, v.hi]
  const inside = Math.max(b - a, (v.hi - v.lo) / 50) / INSIDE_SECONDS
  let left = dt
  let now = t
  while (left > 0 && now < v.hi) {
    // 空の所は飛ばさず、速めに通る
    const [to, speed] = now < a ? [a, Math.max(inside, (a - v.lo) / EMPTY_SECONDS)] : now < b ? [b, inside] : [v.hi, Math.max(inside, (v.hi - b) / EMPTY_SECONDS)]
    const next = Math.min(to, now + speed * left)
    const k = v.stops.findIndex((s) => s > now && s <= next)
    if (k >= 0) return { t: v.stops[k], stop: k, end: false }
    left -= (next - now) / speed
    now = next
    if (next < to) break
  }
  return { t: now, stop: -1, end: now >= v.hi }
}

/** 動きを減らす設定のとき: 続けて動かす代わりに、順に出す値 */
export function stations(v: { lo: number; hi: number; extent: readonly [number, number] | null; stops: readonly number[] }): number[] {
  const [a, b] = v.extent ?? [v.lo, v.hi]
  const all = [v.lo, ...spread(a, b, 8), ...v.stops, v.hi].sort((p, q) => p - q)
  return all.filter((t, k) => v.stops.includes(t) ? all.indexOf(t) === k : !v.stops.some((s) => Math.abs(s - t) < (b - a) / 20) && (k === 0 || t > all[k - 1]))
}
