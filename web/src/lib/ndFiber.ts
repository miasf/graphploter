// 4 次元以上の空間から見た図の、押した点に重なっている元の点（core/src/nd_fiber.rs）の、画面に依らない中身。
//   - 計算エンジンの答え（元の点の全体の式と、多項式・媒介変数で求めた点）を読む
//   - 多項式でない等式・不等式・隠れた座標が 2 つ以上のときは、元の点の全体の上で値を聞いて探す（fiber.ts・hiddenSets.ts）
//   - 札の文と、押すとその点を通る断面へ移るための値
// 分からないものを「無い」「1 つだけ」と言わない。見つけた数・探した範囲・確かめた方法を分けて書く

import { solveFiber, type Op } from './fiber.ts'
import { setText, solveSetSteps, type Batch, type HiddenSet } from './hiddenSets.ts'
import { coordName, pairs, prettyName, rotDims } from './params.ts'

export interface NdOrigins {
  id: number
  /** 図形の上へ寄せた画面の点 */
  y: [number, number, number]
  /** 元の点の全体: base + Σ t_k dirs_k（t_k は座標 free[k] の値） */
  base: number[]
  dirs: number[][]
  free: number[]
  /** 式の座標 → 行の回転をした後の座標（断面の値と比べるもの）の 1 次式 [定数, 係数…] */
  rows: number[][]
  /** rows の、次元より先の座標（行の回転だけが使う）まで（段ごとの像。ndStages.ts） */
  turned?: number[][]
  /** 2 段の透視の、段ごとの視点の手前の 1 次式（どれも 0 以上なら図に出る） */
  stages?: number[][]
  /** 奥行き ÷ 視点までの距離の 1 次式（透視なしなら null）と、図に出る下の限り 1 − 奥行き/距離 ≥ near */
  front: number[] | null
  near: number
  how: 'points' | 'grid' | 'roots' | 'whole' | 'single' | 'search'
  cells: number
  op: Op | ''
  /** 媒介変数の名前 */
  names: string[]
  found: { p: number[]; vars: number[][]; touch: boolean; outside: boolean }[]
}

type Range = readonly [number, number]
const linear = (r: readonly number[], p: readonly number[]) => r.slice(1).reduce((s, c, k) => s + c * p[k], r[0])

/** 元の点の全体の上の点 */
export const along = (o: NdOrigins, t: readonly number[]) => o.base.map((b, k) => b + o.dirs.reduce((s, d, i) => s + d[k] * t[i], 0))
/** 行の回転をした後の座標（断面のスライダーの座標） */
export const turnedOf = (o: NdOrigins, p: readonly number[]) => o.rows.map((r) => linear(r, p))
const inFront = (o: NdOrigins, p: readonly number[]) => (!o.front || 1 - linear(o.front, p) >= o.near) && (o.stages ?? []).every((r) => linear(r, p) >= 0)
/** 世界の座標（行の回転の後。世界の回転の前） */
export const worldOf = (o: NdOrigins, p: readonly number[]) => (o.turned ?? o.rows).map((r) => linear(r, p))

/** 描く依頼の空間（見る次元に足りない座標を 0 で足したもの）を、式の空間の次元だけに戻す。足した座標は、その行の点ではいつも 0 */
export function ownSpace<T extends { dims: number; slice: number[]; rotation: number[]; center: number[] }>(v: T, dims: number): T {
  if (dims >= v.dims) return v
  const at = new Map(pairs(rotDims(v.dims)).map(([i, j], k) => [`${i}.${j}`, v.rotation[k] ?? 0]))
  return { ...v, dims, slice: v.slice.slice(0, dims), rotation: pairs(rotDims(dims)).map(([i, j]) => at.get(`${i}.${j}`) ?? 0), center: v.center.slice(0, rotDims(dims)) }
}

export interface Item {
  /** 押すボタンの字（「w = 0.6」） */
  label: string
  /** 全部の座標と、媒介変数の値 */
  detail: string
  p: number[]
}
export interface Told {
  head: string
  items: Item[]
  /** 調べ方・範囲 */
  note: string
}

const plain = (v: number, digits: number) => {
  const s = String(+v.toPrecision(digits))
  return (Math.abs(v) < 5e-10 || s === '-0' ? '0' : s).replace('-', '−')
}
/** 短く書ける数ならその字、違えば「約 0.866」。digits は、並べた値の字が重ならない桁 */
const spell = (v: number, digits = 3) => (Math.abs(+v.toPrecision(digits) - v) <= 1e-9 * (1 + Math.abs(v)) || Math.abs(v) < 5e-10 ? plain(v, digits) : `約 ${plain(v, digits)}`)
const tuple = (p: readonly number[], digits = 3) => `(${p.map((v) => plain(v, digits)).join(', ')})`
const nameOf = (k: number) => prettyName(coordName(k))

/** 点の一覧に、区別の付く座標の名前を付ける: 隠れた座標で全部が分かれるならその座標、分かれなければ、元の点の全体を動く座標 */
function itemsOf(o: NdOrigins, axes: readonly number[], found: NdOrigins['found']): Item[] {
  const hidden = o.base.map((_, k) => k).filter((k) => !axes.includes(k))
  const apart = (ks: readonly number[]) => found.every((a, i) => found.every((b, j) => i <= j || ks.some((k) => Math.abs(a.p[k] - b.p[k]) > 1e-9)))
  const moved = hidden.filter((k) => found.some((a) => Math.abs(a.p[k] - found[0].p[k]) > 1e-9))
  const ks = found.length === 1 ? hidden : moved.length > 0 && apart(moved) ? moved : o.free
  let digits = 3
  const words = () => found.map((f) => ks.map((k) => plain(f.p[k], digits)).join())
  while (digits < 15 && ks.length > 0 && new Set(words()).size < found.length) digits++
  return found.map((f) => {
    const vars = o.names.length === 0 ? '' : `　${o.names.map(prettyName).join(', ')} = ${f.vars.slice(0, 4).map((v) => (v.length === 1 ? plain(v[0], 4) : tuple(v, 4))).join(' と ')}${f.vars.length > 4 ? ' など' : ''}`
    const own = ks.length === 0 ? tuple(f.p) : ks.length === 1 ? `${nameOf(ks[0])} = ${spell(f.p[ks[0]], digits)}` : `(${ks.map(nameOf).join(', ')}) = ${tuple(ks.map((k) => f.p[k]), digits)}`
    return { label: own, detail: `${tuple(f.p)}${vars}${f.touch ? '　触れるだけ' : ''}${f.outside ? '　箱の外' : ''}`, p: f.p }
  })
}

/** 計算エンジンが求め終えた答えの文。値を聞いて探す答え（how が search）なら null */
export function tell(o: NdOrigins, axes: readonly number[]): Told | null {
  if (o.how === 'search') return null
  const eye = o.front ? '。視点の後ろは除く' : ''
  if (o.how === 'whole') return { head: `${nameOf(o.free[0])} がどの値の点も、ここに重なる`, items: [], note: `元の点の全体（直線）が図形の中${eye}` }
  const items = itemsOf(o, axes, o.found)
  const n = items.length
  const sure = o.how !== 'grid'
  const note = {
    points: '点の座標を直接比べた',
    roots: `直線の上の多項式のすべての実根（数値計算）${eye}`,
    single: '元の点の候補は 1 点だけ',
    grid: `${o.names.map(prettyName).join(', ')} の範囲を ${o.cells} 等分した所から探した。もっと細かい所は見落とすことがある`,
  }[o.how]
  if (n === 0) return { head: sure ? '式の上の元の点を確かめられない' : '元の点は見つからなかった（無いとは限らない）', items, note }
  const twice = o.found.some((f) => f.vars.length > 1)
  return { head: n === 1 ? (sure ? '元の点は 1 つ' : `見つかった元の点は 1 つ${twice ? '（媒介変数の値は 2 つ以上）' : ''}`) : sure ? `重なっている元の点 ${n} つ` : `重なっている元の点を ${n} つ見つけた`, items, note }
}

/** 値を聞く。答えが古ければ null */
export type Values = (id: number, ts: Float64Array) => Float64Array

/**
 * 元の点の全体の上で探す（how が search のとき）。区切りごとに止まれる。ranges は座標の番号 → 探す範囲。
 * 隠れた座標が 1 つなら fiber.ts、2 つ以上なら hiddenSets.ts（全体の形は決めつけない）。slice は今の断面の値（座標の番号順）:
 * 押した点は断面の図の上なので、その断面の中の元の点は、探しても見つからなくても、ある
 */
export function* search(o: NdOrigins, axes: readonly number[], ranges: (k: number) => Range, values: Values, slice: readonly number[] = []): Generator<void, Told | null> {
  const window = o.free.map((k): [number, number] => [...ranges(k)])
  const names = o.free.map(nameOf)
  const size = (v: number) => plain(v, 4)
  const scope = window.map(([a, b], k) => `${names[k]} は ${size(a)} 〜 ${size(b)}`).join('、')
  const eye = o.front ? '。視点の後ろは除く' : ''
  const one = (p: number[], touch = false) => ({ p, vars: [], touch, outside: false })
  const batch: Batch = (points) => {
    const all = points.map((t) => along(o, t))
    const got = values(o.id, Float64Array.from(points.flat()))
    return got.length === points.length ? Array.from(got, (y, k) => (Number.isFinite(y) && inFront(o, all[k]) ? y : null)) : null
  }
  const pressed = along(o, o.free.map((k) => slice[k] ?? NaN))
  const sure = sectionOf(o, axes, pressed).every(({ k, v }) => Math.abs(v - (slice[k] ?? NaN)) < 1e-9 * (1 + Math.abs(v)))
  const onlyPressed = (note: string): Told => ({ head: '見つかった元の点は 1 つ（今の断面の点）', items: itemsOf(o, axes, [one(pressed)]), note: `ほかの点は見つからなかった（無いとは限らない）。${note}` })
  if (o.free.length === 1) {
    let [lo, hi] = window[0]
    if (o.front) {
      // 1 − (c + d t) ≥ near の範囲だけ
      const c = linear(o.front, o.base)
      const d = linear(o.front, along(o, [1])) - c
      const end = (1 - o.near - c) / d
      if (d > 0) hi = Math.min(hi, end)
      else if (d < 0) lo = Math.max(lo, end)
      else if (1 - c < o.near) return null
    }
    for (const r of o.stages ?? []) {
      const c = linear(r, o.base)
      const d = linear(r, along(o, [1])) - c
      if (d > 0) lo = Math.max(lo, -c / d)
      else if (d < 0) hi = Math.min(hi, -c / d)
      else if (c < 0) return null
    }
    if (!(lo < hi)) return null
    let lost = false
    const f = solveFiber((ts) => {
      const got = values(o.id, Float64Array.from(ts))
      if (got.length !== ts.length) lost = true
      return lost ? ts.map(() => NaN) : Array.from(got)
    }, lo, hi, o.op as Op)
    if (lost) return null
    const unsure = f.unsure.length > 0 ? `${names[0]} = 約 ${f.unsure.slice(0, 3).map(([a, b]) => plain((a + b) / 2, 3)).join('、')} の近くは決められない。` : ''
    const note = `${unsure}${names[0]} が ${size(lo)} 〜 ${size(hi)} の中で、値から探した（近似）`
    const inside = f.spans.map(({ from, to }) => one(along(o, [(from.t + to.t) / 2])))
    if (f.points.length + f.spans.length === 0) return sure ? onlyPressed(note) : { head: '元の点は見つからなかった（無いとは限らない）', items: [], note }
    if (f.spans.length > 0) {
      const sign = (closed: boolean | null) => (closed === null ? '≤?' : closed ? '≤' : '<')
      const parts = f.spans.map(({ from, to }) => `${from.cut ? '' : `${spell(from.t)} ${sign(from.closed)} `}${names[0]}${to.cut ? '' : ` ${sign(to.closed)} ${spell(to.t)}`}`)
      const whole = f.spans.some((s) => s.from.cut && s.to.cut)
      return { head: whole ? `${names[0]} は探した範囲の全体` : `重なっている元の点は ${parts.join('、')}${f.points.length > 0 ? ' と、離れた点' : ''}`, items: itemsOf(o, axes, [...inside, ...f.points.map((p) => one(along(o, [p.t])))].slice(0, 12)).map((i, k) => (k < inside.length ? { ...i, label: `${i.label}（中の例）` } : i)), note }
    }
    const items = itemsOf(o, axes, f.points.map((p) => one(along(o, [p.t]), p.order % 2 === 0)).reverse())
    return { head: `見つかった元の点は ${items.length} つ`, items, note }
  }
  // 式の項の大きさの目安: まわりに 1 目盛りずつ離れた点での値の大きさ（零点の近くの値そのものは、小さすぎて目安にならない）
  const reach = 1 + Math.max(...o.y.map(Math.abs))
  const terms = (t: number[]) => {
    const got = batch(t.flatMap((_, k) => [-1, 1].map((s) => t.map((v, j) => (j === k ? v + s * reach : v))))) ?? []
    const all = got.flatMap((v) => (v === null ? [] : [Math.abs(v)])).sort((a, b) => a - b)
    return 4 * (all[all.length >> 1] ?? 0)
  }
  const set: HiddenSet | null = yield* solveSetSteps(batch, window, o.op as Op, terms)
  if (!set) return null
  if (sure && (set.kind === 'none' || set.kind === 'unsure')) return onlyPressed(`${scope} の中で、値から探した（近似）${eye}`)
  const text = setText(set, names)
  const spots = set.found.length > 0 ? set.found.slice(0, 6) : set.example ? [set.example] : []
  const items = spots.map((t): Item => ({ label: `(${names.join(', ')}) = ${tuple(t)}`, detail: tuple(along(o, t)), p: along(o, t) }))
  const example = set.kind !== 'none' && set.kind !== 'unsure' && set.kind !== 'point' && set.kind !== 'points'
  return { head: `重なっている元の点: ${example ? text.head.replace(/。例$/, '') : text.head}`, items: example ? items.map((i) => ({ ...i, label: `例 ${i.label}` })) : items, note: `${text.tail ? `${text.tail}。` : ''}${scope} の中で、値から探した（近似）${eye}` }
}

/** 元の点 p を通る断面の、隠れた座標の値 */
export const sectionOf = (o: NdOrigins, axes: readonly number[], p: readonly number[]): { k: number; v: number }[] =>
  turnedOf(o, p).flatMap((v, k) => (axes.includes(k) ? [] : [{ k, v: Math.abs(v) < 1e-12 ? 0 : +v.toPrecision(12) }]))
