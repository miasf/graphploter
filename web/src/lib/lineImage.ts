// 定義域に描いた線の像（行の ⚙「定義域に線を描く」。札は LineImageCard.svelte）の、画面に依らない中身。
//   線 … 指・マウスで描いた点の列（定義域の座標）。間引かずに全部を覚え、式の表示範囲には依らない
//   像 … 隣り合う 2 点の間ごとに、像が折れ線に見えなくなるまで中点を足す。値の無い点・跳びの所では線を分ける
//   分けて計算 … 1 回に頼む点の数を決めて、終わるまで何度も続ける（Tracer.step）。どこで区切っても、答えは同じ
// 値はどれも計算エンジンの答えで、ここでは計算しない。

export type Point = [number, number]
export interface Stroke {
  color: string
  /** 定義域の座標を x, y, x, y, … の順に */
  p: number[]
}
export interface Lines {
  /** 札を開いている */
  open?: true
  strokes: Stroke[]
}
/** 点ごとの、全部の成分の値。値の無い点は null */
export type Values = (readonly number[] | null)[]

/** 線の色（描いた順に回す。像も同じ色） */
export const LINE_COLORS = ['#c74440', '#2d70b3', '#388c46', '#6042a6', '#e8710a', '#0b8a8a', '#c2518a', '#7a6a00'] as const
export const nextColor = (strokes: readonly Stroke[]): string => {
  // まだ使っていない色を先に。全部使っていれば、使った数の少ない色
  const used = LINE_COLORS.map((c) => strokes.filter((s) => s.color === c).length)
  return LINE_COLORS[used.indexOf(Math.min(...used))]
}

/** 保存データ・共有リンクから。点が足りない線・数でない線は落とす */
export function savedLines(raw: unknown): Lines | undefined {
  if (typeof raw !== 'object' || raw === null) return undefined
  const { open, strokes } = raw as Record<string, unknown>
  const kept = (Array.isArray(strokes) ? strokes : []).flatMap((s: unknown): Stroke[] => {
    if (typeof s !== 'object' || s === null) return []
    const { color, p } = s as Record<string, unknown>
    if (!Array.isArray(p) || p.length < 2 || p.length % 2 !== 0 || !p.every((v) => typeof v === 'number' && Number.isFinite(v))) return []
    return [{ color: typeof color === 'string' && /^#[0-9a-f]{6}$/i.test(color) ? color : LINE_COLORS[0], p: p as number[] }]
  })
  return kept.length > 0 || open === true ? { ...(open === true ? { open } : {}), strokes: kept } : undefined
}

/** 幅 span の図でつかんだ座標を、画素より細かい桁に丸める（保存を短く） */
export function tidy(v: number, span: number): number {
  const step = 10 ** Math.floor(Math.log10(Math.max(span, 1e-300) / 4000))
  return Number((Math.round(v / step) * step).toPrecision(12))
}

// ---- 像 ----

/** 中点を足す深さの上限（区間の長さの 2⁻³⁶）。ここまで分けても離れたままなら、像はそこで跳んでいる */
const DEEP = 36
/** 折れ線と像の差: 弦の長さの 0.5 % か、区間の中での値の動きの 1/10000 まで */
const BEND = 0.005
const FINE = 1e-4
/** 計算の丸めの揺れ（値の大きさに対する割合と、桁落ちで残る分） */
const noise = (v: readonly number[], k: number) => 1e-13 + 1e-12 * Math.hypot(v[k], v[k + 1] ?? 0)
/** 1/x² の極をまたぐ区間でも、中点がたまたま弦の上に来ることがあるので、もう 1 点で確かめる */
const ASIDE = 0.309
/** 跳び: 12〜16 段前の区間と比べて、値の動きが半分より縮まない（√ や ∛ の枝分かれの点なら 1/16 より小さくなる。log は縮まない） */
const JUMP = 0.5
/** 極: 区間の中での値の動きの 100 万倍より遠くへ出た所は、像の図の外なので、細かくせずに線を切る */
const FAR = 1e6
/** 1 つの区間で、同時に分けている所の数。連続か切れ目なら 1 段に 2 つほどで、これを超えるのは果てしなく振動している所 */
const WILD = 2048

interface Node { t: number; v: readonly number[] | null }
/** sure: 中点では折れ線と合った区間を、もう 1 点（割合 ASIDE）で確かめる */
interface Gap { a: Node; b: Node; depth: number; up: Gap | null; m?: Node; sure?: true }
/** 隣り合う 2 点の間 */
interface Leg {
  from: Point
  to: Point
  nodes: Node[]
  /** 線を切る区間（始めの t → 終わりの t）。極のそばでは隣り合ういくつもが並ぶので、image でまとめて 1 か所にする */
  cuts: Map<number, number>
  open: Gap[]
  next: Gap[]
  /** 成分の組ごとの、値の動き */
  size: number[]
  wild: boolean
}
interface Track { ends: Node[]; points: Point[]; legs: Leg[]; asked: number; begun: number; made?: Image }

/** 像の線: つながった所ごとに、全部の成分を順に並べた点の列 */
export interface Image {
  parts: (readonly number[])[][]
  /** 線の上に、値の無い所か跳びがある（図のずっと外へ出る所も、そこで切ってある） */
  broken: boolean
  /** 細かく振動していて、描ききれない所がある（そこは線を切ってある） */
  wild: boolean
  done: boolean
}

const pairs = (n: number) => Array.from({ length: Math.ceil(n / 2) }, (_, k) => 2 * k)
/** 成分の組（像の図 1 枚分）の中の距離 */
const apart = (a: readonly number[], b: readonly number[], k: number) => Math.hypot(a[k] - b[k], k + 1 < a.length ? a[k + 1] - b[k + 1] : 0)
const at = (l: Leg, t: number): Point => [l.from[0] + (l.to[0] - l.from[0]) * t, l.from[1] + (l.to[1] - l.from[1]) * t]
const finite = (v: readonly number[] | null | undefined) => (v && v.every(Number.isFinite) ? v : null)

/**
 * 線の像を、続きから計算できる形で持つ。線の後ろに点を足す（append）と、足した所だけを計算する。
 * step(ask, most) は、most 個までの点の値を 1 回だけ頼む。続きがあれば true
 */
export class Tracer {
  private readonly tracks: Track[] = []

  /** 線を足す。番号を返す */
  add(p: readonly number[] = []): number {
    this.tracks.push({ ends: [], points: [], legs: [], asked: 0, begun: 0 })
    this.append(this.tracks.length - 1, p)
    return this.tracks.length - 1
  }

  append(k: number, p: readonly number[]) {
    const t = this.tracks[k]
    t.made = undefined
    for (let i = 0; i + 1 < p.length; i += 2) t.points.push([p[i], p[i + 1]])
  }

  /** まだ計算していない所があるか */
  get busy(): boolean {
    return this.tracks.some((t) => t.asked < t.points.length || t.begun < t.points.length - 1 || t.legs.some((l) => l.open.length > 0 || l.next.length > 0))
  }

  step(ask: (points: Point[]) => Values | null, most = 256): boolean {
    const points: Point[] = []
    const take: ((v: readonly number[] | null) => void)[] = []
    const room = () => points.length < most
    const want = (p: Point, f: (v: readonly number[] | null) => void) => { points.push(p); take.push(f) }
    const checks: (() => void)[] = []
    for (const t of this.tracks) {
      // 描いた点そのもの
      while (t.asked < t.points.length && room()) {
        const i = t.asked++
        want(t.points[i], (v) => (t.ends[i] = { t: 0, v }))
      }
      // 両端の値がそろった区間を始める（4 つに分けた点から）
      while (t.begun < t.points.length - 1 && t.ends[t.begun] && t.ends[t.begun + 1] && points.length + 3 <= Math.max(most, 3)) {
        const i = t.begun++
        const leg: Leg = { from: t.points[i], to: t.points[i + 1], nodes: [], cuts: new Map(), open: [], next: [], size: [], wild: false }
        t.legs[i] = leg
        const first: Node[] = [{ t: 0, v: t.ends[i].v }, ...[0.25, 0.5, 0.75].map((s): Node => ({ t: s, v: null })), { t: 1, v: t.ends[i + 1].v }]
        leg.nodes.push(...first)
        if (leg.from[0] === leg.to[0] && leg.from[1] === leg.to[1]) {
          for (const n of first) n.v = first[0].v
          continue
        }
        for (const n of first.slice(1, 4)) want(at(leg, n.t), (v) => (n.v = v))
        checks.push(() => {
          const known = first.filter((n) => n.v)
          leg.size = known.length === 0 ? [] : pairs(known[0].v!.length).map((k) => Math.max(...known.map((n) => apart(n.v!, known[0].v!, k))))
          leg.open = first.slice(1).map((b, k) => ({ a: first[k], b, depth: 2, up: null }))
        })
      }
      for (const leg of t.legs) {
        if (!leg) continue
        while (leg.open.length > 0 && room()) {
          const g = leg.open.pop()!
          const m = (g.m = { t: g.sure ? g.a.t + ASIDE * (g.b.t - g.a.t) : (g.a.t + g.b.t) / 2, v: null } as Node)
          want(at(leg, m.t), (v) => { m.v = v; judge(leg, g) })
        }
      }
    }
    if (points.length > 0) {
      const got = ask(points)
      if (!got) throw new NotReady()
      take.forEach((f, k) => f(finite(got[k])))
      checks.forEach((f) => f())
    }
    // 1 段が終わった区間は、次の段へ
    for (const t of this.tracks) for (const leg of t.legs) {
      if (!leg || leg.open.length > 0 || leg.next.length === 0) continue
      if (leg.next.length > WILD) {
        // 値の動きが値の大きさの 100 万分の 1 より小さければ、桁落ちの揺れ。線はそのままつなぐ
        const still = leg.size.every((s, k) => s <= 1e-6 * Math.max(...leg.nodes.map((n) => (n.v ? Math.hypot(n.v[2 * k], n.v[2 * k + 1] ?? 0) : 0))))
        if (!still) for (const g of leg.next) leg.cuts.set(g.a.t, g.b.t)
        leg.wild = !still
        leg.next = []
      }
      leg.open = leg.next
      leg.next = []
    }
    return this.busy
  }

  /** 今までに計算できた像。途中の区間は、分かっている点までの折れ線でつながずに、切っておく */
  image(k: number): Image {
    const t = this.tracks[k]
    if (t.made) return t.made
    const out: Image = { parts: [], broken: false, wild: false, done: t.asked === t.points.length && t.begun >= t.points.length - 1 }
    let now: (readonly number[])[] = []
    const flush = () => { if (now.length > 0) out.parts.push(now); now = [] }
    if (t.points.length === 1 && t.ends[0]?.v) now.push(t.ends[0].v)
    if (t.points.length === 1 && t.ends[0] && !t.ends[0].v) out.broken = true
    for (let i = 0; i < t.points.length - 1; i++) {
      const leg = t.legs[i] as Leg | undefined
      if (!leg || leg.open.length > 0 || leg.next.length > 0) {
        out.done = false
        flush()
        continue
      }
      if (leg.wild) out.wild = true
      const nodes = [...leg.nodes].sort((a, b) => a.t - b.t)
      const ended = new Set(leg.cuts.values())
      let hole = -1
      nodes.forEach((n, j) => {
        // 並んだ切れ目の中の点は、線にしない
        const inside = n.t < hole || (leg.cuts.has(n.t) && ended.has(n.t))
        hole = Math.max(hole, leg.cuts.get(n.t) ?? hole)
        if (inside) return
        if (!n.v) {
          out.broken = true
          return flush()
        }
        // 区間の始めの点は、前の区間の終わりの点と同じ
        if (!(j === 0 && now.length > 0)) now.push(n.v)
        if (leg.cuts.has(n.t) && j < nodes.length - 1) {
          out.broken = true
          flush()
        }
      })
    }
    flush()
    if (out.done) t.made = out
    return out
  }

  /** 線 k の上の、等しい割合で選んだ点（描いた点と、その間の 4 等分の点）の値。図の範囲を決めるため（極のそばに足した中点は入れない） */
  even(k: number): Values {
    const t = this.tracks[k]
    return [...t.ends.filter(Boolean).map((n) => n.v), ...t.legs.flatMap((l) => (l ? l.nodes.slice(1, 4).map((n) => n.v) : []))]
  }

  /** 線 k の、描いた最後の点の値（まだなら undefined、値が無ければ null） */
  last(k: number): readonly number[] | null | undefined {
    const t = this.tracks[k]
    return t.ends[t.points.length - 1]?.v
  }
}
/** 計算エンジンの準備待ち（step が投げる。頼んだ点は失われるので、Tracer を作り直す） */
export class NotReady extends Error {}

function judge(leg: Leg, g: Gap) {
  const m = g.m!
  leg.nodes.push(m)
  const [a, b, v] = [g.a.v, g.b.v, m.v]
  const split = (p: Node, q: Node) => leg.next.push({ a: p, b: q, depth: g.depth + 1, up: g })
  if (!a && !b && !v) return
  const [from, to] = [at(leg, g.a.t), at(leg, g.b.t)]
  const here = at(leg, m.t)
  const same = (p: Point, q: Point) => p[0] === q[0] && p[1] === q[1]
  const end = g.depth >= DEEP || same(here, from) || same(here, to)
  const ks = pairs(leg.size.length * 2)
  const base = leg.nodes.find((n) => n.v)!.v!
  const far = (p: readonly number[]) => ks.some((k) => (leg.size[k] ?? 0) > 0 && apart(p, base, k) > FAR * leg.size[k] + 1e3 * Math.hypot(base[k], base[k + 1] ?? 0))
  if (!a || !b || !v) {
    // 値の無い点のすぐそばで、もう図のずっと外（極）
    if (((a && far(a)) || !a) && ((b && far(b)) || !b) && (!v || far(v))) {
      leg.cuts.set(g.a.t, g.b.t)
      return
    }
    // 値のある所と無い所の境目を、分けて詰める（無い点では、線はもう切れている）
    if (end) return
    if (a || v) split(g.a, m)
    if (v || b) split(m, g.b)
    return
  }
  if (far(a) && far(b)) {
    leg.cuts.set(g.a.t, g.b.t)
    return
  }
  const straight = ks.every((k) => {
    const u = g.sure ? ASIDE : 0.5
    const gap = (j: number) => (j < v.length ? v[j] - a[j] * (1 - u) - b[j] * u : 0)
    return Math.hypot(gap(k), gap(k + 1)) <= Math.max(BEND * apart(a, b, k), FINE * (leg.size[k] ?? 0), noise(v, k))
  })
  if (straight) {
    if (!g.sure && !end) leg.next.push({ a: g.a, b: g.b, depth: g.depth, up: g.up, sure: true })
    return
  }
  if (!end) {
    split(g.a, m)
    split(m, g.b)
    return
  }
  // ここまで細かくしても曲がって見える所: 分けるほど値の動きが小さくなるなら続いた線、小さくならなければ跳び
  const moves = (q: Gap, k: number) => (q.a.v && q.b.v && q.m?.v ? Math.max(apart(q.a.v, q.b.v, k), apart(q.a.v, q.m.v, k), apart(q.m.v, q.b.v, k)) : Infinity)
  const before: Gap[] = []
  for (let q: Gap | null = g, k = 0; q && k <= 16; q = q.up, k++) if (k >= 12) before.push(q)
  if (ks.some((k) => moves(g, k) > FINE * (leg.size[k] ?? 0) && moves(g, k) > JUMP * Math.min(...before.map((q) => moves(q, k))))) leg.cuts.set(g.a.t, g.b.t)
}

// ---- 像の図の範囲 ----

export interface Window { x: [number, number]; y: [number, number] }

/** 値の並びの真ん中の部分。飛び抜けて遠い値（極のそば）は入れない */
function core(values: number[]): [number, number] | null {
  const v = values.filter(Number.isFinite).sort((a, b) => a - b)
  if (v.length === 0) return null
  const q = (s: number) => v[Math.min(v.length - 1, Math.max(0, Math.round(s * (v.length - 1))))]
  const [lo, hi] = [q(0.1), q(0.9)]
  const room = 2 * (hi - lo)
  return [Math.max(v[0], lo - room), Math.min(v[v.length - 1], hi + room)]
}
const nice = (v: number) => {
  const mag = 10 ** Math.floor(Math.log10(v))
  return [1, 2, 5, 10].map((k) => k * mag).find((s) => s >= v * (1 - 1e-9))!
}
/**
 * 像の図 1 枚（成分 k・k + 1）の範囲。縦横は同じ縮尺（ratio = 高さ ÷ 幅）で、きりのよい幅だけを使うので、
 * 線を描き足しても、はみ出すまでは範囲が変わらない。原点が近ければ、原点を真ん中にする
 */
export function imageWindow(ends: Values, k: number, ratio = 1): Window {
  const known = ends.filter((v) => v !== null)
  const xs = core(known.map((v) => v[k])) ?? [-1, 1]
  const ys = core(known.map((v) => v[k + 1] ?? 0)) ?? [-1, 1]
  const reach = Math.max(Math.abs(xs[0]), Math.abs(xs[1]), Math.abs(ys[0]) / ratio, Math.abs(ys[1]) / ratio)
  const wide = Math.max(xs[1] - xs[0], (ys[1] - ys[0]) / ratio) / 2
  if (known.length === 0 || !(reach > 0)) return { x: [-1, 1], y: [-ratio, ratio] }
  if (wide > reach / 8) {
    const h = nice(reach * 1.08)
    return { x: [-h, h], y: [-h * ratio, h * ratio] }
  }
  // 原点から遠い小さな像は、像のまわりだけ
  const h = nice(Math.max(wide * 1.5, reach * 1e-9))
  const snap = (v: number) => Math.round(v / (h / 2)) * (h / 2)
  const [cx, cy] = [snap((xs[0] + xs[1]) / 2), snap((ys[0] + ys[1]) / 2)]
  return { x: [cx - h, cx + h], y: [cy - h * ratio, cy + h * ratio] }
}

/** 線分を四角で切る（遠い点への線を、画面の座標があふれないように）。外なら null */
export function clipSegment(a: Point, b: Point, w: Window): [Point, Point] | null {
  let [t0, t1] = [0, 1]
  for (const [k, [lo, hi]] of [w.x, w.y].entries()) {
    const d = b[k] - a[k]
    if (d === 0) {
      if (a[k] < lo || a[k] > hi) return null
      continue
    }
    const [p, q] = [(lo - a[k]) / d, (hi - a[k]) / d]
    t0 = Math.max(t0, Math.min(p, q))
    t1 = Math.min(t1, Math.max(p, q))
  }
  if (!(t0 <= t1)) return null
  const on = (t: number): Point => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
  return [t0 === 0 ? a : on(t0), t1 === 1 ? b : on(t1)]
}
