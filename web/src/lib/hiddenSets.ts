// 5 次元以上の行の、射影と断面の札（ShadowCard.svelte）の、画面に依らない中身（文書 44 の CN12）:
//   - 隠れた座標を 2 つ以上つぶす影の、標本の段の数
//   - 影の 1 点の上にある、隠れた座標の組の全体（点・曲線・曲面・中身のある領域）と、その範囲・例の点
//   - 点の全部の座標（2 座標ずつの図・2 つの座標で切った断面）
// 値は計算エンジンの答え

import { defaultGrain, solveFiber, type Op } from './fiber.ts'
import type { P3 } from './shadowSection'

/** 標本の組の数の上限（計算エンジンの sample_combos と同じ） */
export const MAX_COMBOS = 4096

/**
 * つぶす座標の数 → 1 座標の段の数（計算エンジンが本当に使う数）と、図の細かさ。奇数なら範囲の真ん中を通る。
 * 5 つより多い座標では 5 段を頼むが、組の数が上限を超えるので、計算エンジンが減らす（6 つで 4 段、7 つで 3 段）
 */
export function sampling(count: number): { asked: number; per: number; resolution: number } {
  const asked = [24, 24, 25, 15, 7][count] ?? 5
  return { asked, per: usedSamples(count, asked), resolution: count >= 3 ? 22 : 28 }
}
/** count 個の座標に asked 段ずつを頼んだとき、計算エンジンが本当に使う 1 座標の段の数（core の samples_per と同じ） */
export function usedSamples(count: number, asked: number): number {
  let per = Math.max(2, Math.floor(asked))
  while (per > 2 && per ** count > MAX_COMBOS) per--
  return per
}
/** 図の下に書く、標本の段の数。上限で減らしたときは、頼んだ数も */
export function samplingText(count: number, asked = sampling(count).asked): string {
  const per = usedSamples(count, asked)
  return `標本 1 座標 ${per} 段${per < asked ? `（${asked} 段から減らした。組は ${MAX_COMBOS} まで）` : ''}`
}

export type Batch = (points: number[][]) => (number | null)[] | null
type Range = [number, number]
export interface HiddenSet {
  /** points: 離れた点を 2 つ以上見つけた（全体の形は決まらない）・unsure: 触れるかどうかを、丸めの大きさで決められない */
  kind: 'none' | 'unsure' | 'point' | 'points' | 'curve' | 'surface' | 'solid' | 'region'
  /** 座標ごとの範囲（標本の間隔の 1/4 ほどの刻みに丸めた、およその値） */
  box: Range[]
  /** 式に入れ直して確かめた解。無ければ null */
  example: number[] | null
  /** 見つけて確かめた、離れた解の点（kind が point・points のとき） */
  found: number[][]
  /** もっとある（調べる数の上限で止めた） */
  more: boolean
  /** 形の根拠: sign は式の符号の変わり目・中身、touch は符号の変わらない零点（数えただけ）、none は無し */
  basis: 'sign' | 'touch' | 'none'
  /** 探した範囲と、標本の間隔（これより小さい離れた部分は、見落としうる） */
  window: Range[]
  step: number[]
}

/** 1 度に計算エンジンへ聞く点の数（この区切りごとに中断できる） */
const CHUNK = 4096
/** 触れるだけの所を詰める候補の数の上限 */
const SPOTS_MAX = 12

/** 1 座標の標本の数 − 1。組の数が増えすぎないように、座標が多いほど粗くする（偶数。範囲の真ん中を通る） */
function cellsFor(k: number): number {
  let n = [0, 48, 40, 20, 8][k] ?? 6
  while (n > 2 && (n + 1) ** k > 100_000) n -= 2
  return n
}

/**
 * f と 0 の関係 op（= < ≤）が成り立つ、k 個の座標の組の全体。格子の符号の変わる辺から範囲を、そのうち 1 つを詰めて例の点を出す。
 * 辺の上に本当に値があるか（無限大や飛びをまたいだだけでないか）は fiber.ts で確かめる。
 * 符号が変わらなければ、0 に近い所のまわりを細かくして、触れるだけの点（離れた 2 点も）か、格子の間に隠れた小さな輪かを見る。
 * 小さな輪なら、その大きさに合わせた細かい窓でもう一度探す。
 * termsAt は、その組での式の項の大きさ（計算の丸めは、その 2⁻⁵² 倍ほど）。f が値を返せなければ null
 */
export function solveSet(f: Batch, ranges: readonly Range[], op: Op, termsAt?: (p: number[]) => number): HiddenSet | null {
  const run = solveSetSteps(f, ranges, op, termsAt)
  for (;;) {
    const r = run.next()
    if (r.done) return r.value
  }
}

/** [`solveSet`] を、計算の区切りごとに止まれる形にしたもの（途中でやめるときは、続きを呼ばない） */
export function* solveSetSteps(f: Batch, ranges: readonly Range[], op: Op, termsAt?: (p: number[]) => number): Generator<void, HiddenSet | null> {
  const inequality = op !== '='
  const k = ranges.length
  const shape = inequality ? 'region' : (['point', 'point', 'curve', 'surface'] as const)[k] ?? 'solid'
  let failed = false
  const line = (p: number[], q: number[]) => (ts: readonly number[]) => {
    const ys = f(ts.map((t) => p.map((c, d) => c + (q[d] - c) * t)))
    if (!ys) failed = true
    return ys ? ys.map((y) => y ?? NaN) : ts.map(() => NaN)
  }
  const noiseAt = (p: number[]) => 2 ** -52 * (termsAt ? termsAt(p) : defaultGrain(line(p.map(() => 0), p))(1))
  /** 辺 p〜q の上の、値のある零点（無限大・飛びをまたいだだけなら無し） */
  const crossing = (p: number[], q: number[]) => {
    const t = solveFiber(line(p, q), 0, 1, '=').points[0]?.t
    return t === undefined ? null : p.map((c, d) => c + (q[d] - c) * t)
  }

  /** 窓の格子の値と、符号の変わり目 */
  function* scan(window: readonly Range[]) {
    const n = cellsFor(k)
    const side = n + 1
    const total = side ** k
    const step = window.map(([a, b]) => (b - a) / n)
    const digits = (m: number) => window.map((_, d) => Math.floor(m / side ** d) % side)
    const at = (m: number) => digits(m).map((c, d) => window[d][0] + step[d] * c)
    const v = new Float64Array(total).fill(NaN)
    for (let from = 0; from < total; from += CHUNK) {
      const got = f(Array.from({ length: Math.min(CHUNK, total - from) }, (_, m) => at(from + m)))
      if (!got) return null
      got.forEach((y, m) => { if (y !== null && Number.isFinite(y)) v[from + m] = y })
      yield
    }
    const box = window.map((): Range => [Infinity, -Infinity])
    const put = (p: number[]) => p.forEach((c, d) => (box[d] = [Math.min(box[d][0], c), Math.max(box[d][1], c)]))
    const edges: { p: number[]; q: number[]; size: number }[] = []
    /** 格子の点がちょうど零で、両側の符号が違う所 */
    const through: number[][] = []
    let best = -1
    for (let m = 0; m < total; m++) {
      if (!Number.isFinite(v[m])) continue
      if (inequality && (op === '<' ? v[m] < 0 : v[m] <= 0)) {
        put(at(m))
        if (best < 0 || v[m] < v[best]) best = m
      }
      const c = digits(m)
      for (let d = 0; d < k; d++) {
        const before = c[d] > 0 ? v[m - side ** d] : NaN
        if (c[d] === n) continue
        const w = v[m + side ** d]
        if (v[m] === 0 && before * w < 0) {
          put(at(m))
          through.push(at(m))
        }
        if (!(v[m] * w < 0)) continue
        const p = at(m)
        const q = [...p]
        q[d] += (step[d] * v[m]) / (v[m] - w)
        // 無限大をまたいだ辺（両側とも、離れるほど小さくなる）は数えない
        const after = c[d] + 1 < n ? v[m + 2 * side ** d] : NaN
        if (!(Math.abs(before) >= Math.abs(v[m]) || Math.abs(after) >= Math.abs(w)) && !(Number.isNaN(before) && Number.isNaN(after))) continue
        put(q)
        edges.push({ p, q: p.map((t, e) => (e === d ? t + step[d] : t)), size: Math.abs(v[m]) + Math.abs(w) })
      }
    }
    /** 0 に近い所: どの隣よりも遠くない格子の点を、近い順に */
    const near = () => {
      const out: number[] = []
      for (let m = 0; m < total; m++) {
        if (!Number.isFinite(v[m])) continue
        const c = digits(m)
        const lowest = c.every((x, d) => [x > 0 ? v[m - side ** d] : NaN, x < n ? v[m + side ** d] : NaN].every((w) => !(Math.abs(w) < Math.abs(v[m]))))
        if (lowest) out.push(m)
      }
      return out.sort((a, b) => Math.abs(v[a]) - Math.abs(v[b])).map((m) => ({ p: at(m), y: v[m] }))
    }
    const rounded = () => box.map(([a, b], d): Range => {
      const unit = 10 ** Math.ceil(Math.log10(step[d] / 4) - 1e-9)
      return [+(Math.round(a / unit) * unit).toPrecision(9), +(Math.round(b / unit) * unit).toPrecision(9)]
    })
    return { step, edges: edges.sort((a, b) => a.size - b.size), through, best: best < 0 ? null : { p: at(best), y: v[best] }, box, rounded, near }
  }
  type Scan = Exclude<ReturnType<typeof scan> extends Generator<void, infer T> ? T : never, null>

  /** 格子の符号から分かる解の全体。符号からは分からなければ null */
  const bySign = (g: Scan, window: readonly Range[]): HiddenSet | null => {
    const known = (example: number[]): HiddenSet => ({ kind: shape, box: g.rounded(), example, found: [], more: false, basis: 'sign', window: window.map((r) => [...r] as Range), step: g.step })
    // 丸めの大きさの値は、中身とは言わない（触れるだけの点かもしれない）
    if (inequality) return g.best && g.best.y < -8 * noiseAt(g.best.p) ? known(g.best.p) : null
    // 小さい順に、値のある辺が見つかるまで
    for (const { p, q } of g.edges.slice(0, 6)) {
      const e = crossing(p, q)
      if (failed) return null
      if (e) return known(e)
    }
    return g.through.length > 0 ? known(g.through[0]) : null
  }

  const whole = yield* scan(ranges)
  if (!whole) return null
  const direct = bySign(whole, ranges)
  if (failed) return null
  if (direct) return direct

  const rest = { window: ranges.map((r) => [...r] as Range), step: whole.step }
  const nothing = (kind: 'none' | 'unsure'): HiddenSet => ({ kind, box: [], example: null, found: [], more: false, basis: 'none', ...rest })
  const spots = whole.near()
  const found: number[][] = []
  /** 格子の間に見つけた、小さな輪・中身 */
  const pieces: HiddenSet[] = []
  let unsure = false
  for (const spot of spots.slice(0, SPOTS_MAX)) {
    const sign = spot.y < 0 ? -1 : 1
    // 負の側から触れるだけの所は、不等式では中身の中にある
    if (inequality && sign < 0) continue
    if (pieces.some((s) => s.box.every(([a, b], d) => spot.p[d] > a - whole.step[d] && spot.p[d] < b + whole.step[d]))) continue
    let p = spot.p
    let y = sign * spot.y
    const w = [...whole.step]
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
    yield
    const noise = noiseAt(p)
    if (y < -8 * noise) {
      // 0 の向こう側へ届いた: 格子の間に、輪か中身がある。境目までの距離から窓を決めて、細かい格子で探し直す
      const reach = p.map((c, d) => Math.max(...[-1, 1].map((s) => {
        const q = p.map((t, e) => (e === d ? t + s * whole.step[d] : t))
        const e = crossing(p, q)
        return e ? Math.abs(e[d] - c) : 0
      })))
      if (failed) return null
      const widest = Math.max(...reach.map((r, d) => r / whole.step[d]), 1e-12)
      let half = whole.step.map((s) => 2.5 * widest * s)
      for (let r = 0; r < 24; r++) {
        let window = p.map((c, d): Range => [Math.max(ranges[d][0], c - half[d]), Math.min(ranges[d][1], c + half[d])])
        let g = yield* scan(window)
        if (!g) return null
        let s = bySign(g, window)
        if (failed) return null
        // 窓の端まで届いていたら、窓を広げる（元の範囲の端は、そのまま）
        const cut = g.box.some(([a, b], d) => (a < window[d][0] + 1.5 * g!.step[d] && window[d][0] > ranges[d][0]) || (b > window[d][1] - 1.5 * g!.step[d] && window[d][1] < ranges[d][1]))
        if (s && (!cut || half.every((h, d) => h > 4 * whole.step[d]))) {
          // 細長い輪は、向きごとに窓を詰めて、短い向きの範囲も同じ細かさで出す
          for (let more = 0; more < 6 && g.box.some(([a, b], d) => b - a < 0.4 * (window[d][1] - window[d][0])); more++) {
            const closer: Range[] = g.box.map(([a, b], d): Range => [Math.max(window[d][0], a - 1.5 * g!.step[d]), Math.min(window[d][1], b + 1.5 * g!.step[d])])
            const next = yield* scan(closer)
            if (!next) return null
            const t = bySign(next, closer)
            if (failed) return null
            if (!t) break
            ;[window, g, s] = [closer, next, t]
          }
          pieces.push(s)
          break
        }
        half = half.map((h) => 2 * h)
        if (half.every((h, d) => h > 16 * whole.step[d])) break
      }
      // 向こう側に届いたのに、値のある境目が無い（無限大・飛び）
      continue
    }
    if (y <= 8 * noise) {
      if (op !== '<' && !found.some((o) => o.every((c, d) => Math.abs(c - p[d]) < 0.25 * whole.step[d]))) found.push(p)
    } else if (y <= 64 * noise) unsure = true
  }
  if (pieces.length > 0) {
    // 離れた輪が 2 つ以上・離れた点もあれば、全部を合わせた範囲
    const boxes = [...pieces.map((s) => s.box), ...found.map((p) => p.map((c): Range => [c, c]))]
    const box = ranges.map((_, d): Range => [Math.min(...boxes.map((b) => b[d][0])), Math.max(...boxes.map((b) => b[d][1]))])
    return { ...pieces[0], box, found, more: spots.length > SPOTS_MAX, ...rest }
  }
  if (found.length === 0) return nothing(unsure ? 'unsure' : 'none')
  found.sort((a, b) => a.map((c, d) => c - b[d]).find((c) => Math.abs(c) > 1e-9) ?? 0)
  const box = ranges.map((_, d): Range => [Math.min(...found.map((p) => p[d])), Math.max(...found.map((p) => p[d]))])
  return { kind: found.length === 1 ? 'point' : 'points', box, example: found[0], found, more: spots.length > SPOTS_MAX, basis: 'touch', ...rest }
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

const show = (v: number) => {
  const s = String(+v.toPrecision(3))
  return (Math.abs(v) < 5e-9 || s === '-0' ? '0' : s).replace('-', '−')
}
export const tupleText = (p: readonly number[]) => `(${p.map(show).join(', ')})`

export function setText(s: HiddenSet, names: readonly string[]): { head: string; example: string; tail: string } {
  const who = `(${names.join(', ')})`
  if (s.kind === 'unsure') return { head: '触れるかどうかは決められない', example: '', tail: '' }
  if (s.kind === 'none' || !s.example) return { head: '標本では見つからない', example: '', tail: s.step.length > 0 ? `間隔 ${show(+Math.max(...s.step).toPrecision(2))} より小さい部分は、見落とすことがある` : '' }
  // 符号の変わらない零点は、見つけた数だけを言う（標本の間に、ほかの点があるかもしれない）
  if (s.kind === 'point') return { head: `見つかった ${who} は 1 点`, example: tupleText(s.example), tail: '' }
  if (s.kind === 'points') return { head: `見つかった ${who} は ${s.found.length} 点${s.more ? '以上' : ''}`, example: s.found.slice(0, 4).map(tupleText).join('、') + (s.found.length > 4 ? ' など' : ''), tail: '全体の形は未確定' }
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
