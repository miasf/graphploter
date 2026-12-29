// 複素数の行の、枝を続けた値（文書 44 の CN7）と逆像（CN8）の、画面に依らない中身。
//
//   - 点を動かした道（trail）の作り方。続けた値は、図に描いた折れ線の道に沿った値（描いてある線と、値の道がいつも同じ）
//   - 計算エンジンへの頼み（core/src/views/complex_row.rs）と、道の途中までの答えの覚え（Follower）
//   - 続けた値・主値・周った回数・今の枝・続けられない理由・逆像の文
//
// 値はどれも計算エンジンの答えで、ここでは計算しない（周った回数だけは、描いた折れ線の角の和）。

import { complexText, type ComplexRow, type ComplexSource, type Point } from './complexRow.ts'

/** 動かした道。points の終わりから今の点までは、まっすぐ。near より枝分かれの点に近づいたら続けない */
export interface Trail {
  points: Point[]
  near: number
}

/** 道に点を足す間隔・分岐点に近づいてよい距離（どちらも、見えている幅との比） */
const GAP = 1 / 80
const NEAR = 1 / 500

const same = (a: Point, b: Point) => a[0] === b[0] && a[1] === b[1]
const far = (a: Point, b: Point) => Math.hypot(a[0] - b[0], a[1] - b[1])

/**
 * 点を p へ動かす。jump は「動かした」のでなく「そこに置いた」（道は p から始まり、値は主値から）。
 * every は、短い動きでも道に足す（▶ の小さい円）
 */
export function moveProbe(row: ComplexRow, p: Point, span: number, how: { jump?: boolean; every?: boolean } = {}) {
  const from = row.probe
  row.probe = p
  if (how.jump || !from) {
    row.trail = { points: [p], near: span * NEAR }
    return
  }
  const t = (row.trail ??= { points: [from], near: span * NEAR })
  t.near = Math.min(t.near, span * NEAR)
  const last = t.points[t.points.length - 1]
  if (how.every ? !same(last, p) : far(last, p) >= span * GAP) t.points.push(p)
}

/** 枝を主値に戻す: 道を、今の点から始め直す */
export function restartTrail(row: ComplexRow) {
  if (row.probe) row.trail = { points: [row.probe], near: row.trail?.near ?? 0 }
}

/** 道のすべての点（終わりは今の点） */
export function trailPoints(row: Pick<ComplexRow, 'trail' | 'probe'>): Point[] {
  const p = row.probe
  if (!p) return []
  const list = row.trail?.points ?? []
  return list.length === 0 ? [p] : same(list[list.length - 1], p) ? list : [...list, p]
}

/** 中心 o のまわりを、from から turn 周した点。ちょうど 1 周なら from そのもの */
export function circlePoint(o: Point, from: Point, turn: number, span: number): Point {
  if (Number.isInteger(turn)) return from
  const [x, y] = [from[0] - o[0], from[1] - o[1]]
  const [c, s] = [Math.cos(2 * Math.PI * turn), Math.sin(2 * Math.PI * turn)]
  // 保存する文が長くならない桁に
  const unit = 10 ** Math.floor(Math.log10(span * 1e-6))
  const trim = (v: number) => Number((Math.round(v / unit) * unit).toPrecision(12))
  return [trim(o[0] + c * x - s * y), trim(o[1] + s * x + c * y)]
}

// ---- 計算エンジンの答え ----

export interface Spot {
  /** root は p/q 乗（√ は 1/2）。ほかは関数の名前 */
  kind: string
  p?: number
  q?: number
}
export interface Stop {
  why: 'branch' | 'broken' | 'budget'
  spot: number
  /** 場所の中身の、枝分かれの値（∞ なら null） */
  value: Point | null
  at: Point
}
interface FollowAnswer {
  /** 枝を追えない関数の名前 */
  none?: string
  spots: Spot[]
  path: (Point | null)[]
  sheets: [number, number][]
  main: Point | null
  stop: Stop | null
}

/** 今の点までの、枝を続けた様子 */
export interface Followed {
  none?: string
  spots: Spot[]
  sheets: [number, number][]
  /** 道の点ごとの続けた値（trailPoints と同じ並び） */
  values: (Point | null)[]
  value: Point | null
  main: Point | null
  stop: Stop | null
}

/** 計算エンジンに頼む（準備待ち・誤りなら null） */
export type Ask = (args: string) => unknown

const flatten = (list: readonly (readonly number[])[]) => list.map((p) => p.join(',')).join(',')

/** 道の途中（道に足した点）までの答えを覚えておき、点が動くたびに、増えた所だけを頼む */
export class Follower {
  private key = ''
  private points: Point[] = []
  private values: (Point | null)[] = []
  private sheets: [number, number][] = []
  private stop: Stop | null = null
  private spots: Spot[] = []

  /** 多価の関数が無い行と分かっているか */
  get single(): boolean {
    return this.key !== '' && this.spots.length === 0
  }

  /** key は式・定義・スライダーの値（変わったら、始めから計算し直す） */
  run(key: string, row: Pick<ComplexRow, 'trail' | 'probe'>, ask: Ask): Followed | null {
    const all = trailPoints(row)
    if (all.length === 0) return null
    const near = row.trail?.near ?? 0
    const fixed = row.trail?.points.length ? row.trail.points : all
    const full = `${key}\n${near}`
    const n = this.points.length
    if (full !== this.key || n > fixed.length || n === 0 || !same(this.points[0], fixed[0]) || !same(this.points[n - 1], fixed[n - 1])) {
      this.key = ''
      const got = ask(`follow;${near};;${flatten(fixed)}`) as FollowAnswer | null
      if (!got) return null
      if (got.none !== undefined) return { none: got.none, spots: [], sheets: [], values: [], value: null, main: null, stop: null }
      this.values = got.path
      this.take(got)
      this.points = [...fixed]
      this.key = full
      this.spots = got.spots
      if (fixed.length === all.length) return this.answer(got.main)
    } else if (n < fixed.length) {
      const got = ask(`follow;${near};${flatten(this.sheets)};${flatten(fixed.slice(n - 1))}`) as FollowAnswer | null
      if (!got) return null
      if (this.stop) got.path = got.path.map(() => null)
      this.values = [...this.values, ...got.path.slice(1)]
      if (!this.stop) this.take(got)
      this.points = [...fixed]
      if (fixed.length === all.length) return this.answer(got.main)
    }
    // 道に足した最後の点から、今の点まで
    const last = this.points[this.points.length - 1]
    const got = ask(`follow;${near};${flatten(this.sheets)};${flatten([last, all[all.length - 1]])}`) as FollowAnswer | null
    if (!got) return null
    if (fixed.length === all.length) return this.answer(got.main)
    if (this.stop) return { ...this.answer(got.main), values: [...this.values, null] }
    const value = got.path[1]
    return { spots: this.spots, sheets: got.sheets, values: [...this.values, value], value, main: got.main, stop: got.stop }
  }

  private take(got: FollowAnswer) {
    this.sheets = got.sheets
    this.stop = got.stop
  }

  private answer(main: Point | null): Followed {
    return { spots: this.spots, sheets: this.sheets, values: this.values, value: this.values[this.values.length - 1], main, stop: this.stop }
  }
}

// ---- 文 ----

/** 主値と違う値か */
export function apart(f: Pick<Followed, 'value' | 'main'>): boolean {
  const [a, b] = [f.value, f.main]
  if (!a || !b) return a !== b
  return far(a, b) > 1e-9 * (1 + Math.hypot(b[0], b[1]))
}

/** 折れ線の、点 c のまわりの回った数（左回りが正） */
export function turnsAround(path: readonly Point[], c: Point): number {
  let sum = 0
  for (let i = 1; i < path.length; i++) {
    const [a, b] = [path[i - 1], path[i]].map((p) => [p[0] - c[0], p[1] - c[1]])
    sum += Math.atan2(a[0] * b[1] - a[1] * b[0], a[0] * b[0] + a[1] * b[1])
  }
  return sum / (2 * Math.PI)
}

/** 周った回数の文。1 周していない点は書かない */
export function turnsText(path: readonly Point[], around: readonly Point[]): string {
  const done = around.flatMap((c) => {
    const t = turnsAround(path, c)
    const n = Math.trunc(t + Math.sign(t) * 1e-6)
    return n ? [`${complexText(c)} のまわりを${n > 0 ? '左' : '右'}回りに ${Math.abs(n)} 周`] : []
  })
  return done.length ? done.join('、') : around.length ? 'まだ 1 周していません' : ''
}

const NAMES: Record<string, string> = { asin: 'arcsin', acos: 'arccos', atan: 'arctan', asinh: 'arsinh', acosh: 'arcosh', atanh: 'artanh' }
/** 場所の名前 */
export function spotName(s: Spot): string {
  if (s.kind === 'root') return s.p === 1 && s.q === 2 ? '√' : `${s.p === 1 ? '' : s.p}${s.p === 1 ? `1/${s.q}` : `/${s.q}`} 乗`
  return s.kind === 'power' ? '累乗' : (NAMES[s.kind] ?? s.kind)
}

/** 奇数倍 (2k + 1)π の文 */
const odd = (k: number, unit: string) => `${k < 0 ? '−' : ''}${Math.abs(2 * k + 1) === 1 ? '' : Math.abs(2 * k + 1)}${unit}`
const times = (k: number, unit: string) => `${k < 0 ? '−' : '+'} ${Math.abs(k) === 1 ? '' : Math.abs(k)}${unit}`
/** 今の枝の文（何枚目か、主値に何を足した値か） */
function sheetText(s: Spot, [k, j]: [number, number]): string {
  const name = spotName(s)
  if (s.kind === 'root') {
    const n = ((k % s.q!) + s.q!) % s.q!
    return `${name}: ${s.q} 枚のうち ${n + 1} 枚目${n === 0 ? '（主値）' : ''}`
  }
  if (k === 0 && j === 0) return `${name}: 主値の枝`
  switch (s.kind) {
    case 'ln':
      return `${name}: 主値 ${times(2 * k, 'πi')} の枝`
    case 'log':
      return `${name}: 主値 ${times(2 * k, 'πi/ln 10')} の枝`
    case 'atan':
      return `${name}: 主値 ${times(k, 'π')} の枝`
    case 'atanh':
      return `${name}: 主値 ${times(k, 'πi')} の枝`
    case 'asin':
      return j ? `${name}: ${odd(k, 'π')} − 主値 の枝` : `${name}: 主値 ${times(2 * k, 'π')} の枝`
    case 'asinh':
      return j ? `${name}: ${odd(k, 'πi')} − 主値 の枝` : `${name}: 主値 ${times(2 * k, 'πi')} の枝`
    case 'acos':
    case 'acosh':
      return `${name}: ${j ? '−主値' : '主値'}${k ? ` ${times(2 * k, s.kind === 'acos' ? 'π' : 'πi')}` : ''} の枝`
    default:
      return `${name}: 主値から ${k > 0 ? '+' : '−'}${Math.abs(k)} 番目の枝`
  }
}

export function sheetsText(f: Pick<Followed, 'spots' | 'sheets'>): string {
  return f.spots.map((s, k) => sheetText(s, f.sheets[k] ?? [0, 0])).join('、')
}

/** 続けられなかった理由 */
export function stopText(f: Pick<Followed, 'spots'>, stop: Stop): string {
  const name = f.spots[stop.spot] ? spotName(f.spots[stop.spot]) : ''
  const at = complexText(stop.at)
  if (stop.why === 'budget') return `${at} の近くで、細かく追っても値が決まりませんでした`
  if (stop.why === 'broken') return `${at} で ${name} の中の値が飛ぶ（または無い）ので、続けられません`
  const what = stop.value ? `${name} の中が ${complexText(stop.value)} になる点` : `${name} の中が限りなく大きくなる点`
  return `${what} ${at} の上か、すぐ近くを通ったので、続けられません`
}

export interface BranchLines {
  /** 続けた値 */
  going: string
  /** 主値 */
  main: string
  /** 周った回数・続けられない理由 */
  note: string
  /** 今の枝 */
  sheet: string
  /** 狭い窓に書く、短い文（値・理由か回数） */
  short: { going: string; main: string; note: string }
}

/** 札の文 */
export function branchLines(src: Pick<ComplexSource, 'name' | 'variable'>, f: Followed, path: readonly Point[], around: readonly Point[]): BranchLines {
  const letter = `${src.name ?? 'f'}(${src.variable === 'zeta' ? 'ζ' : src.variable})`
  if (f.none !== undefined) {
    const note = `${f.none}は、枝を続けて追えません。出しているのは主値です`
    return { going: '', main: '', note, sheet: '', short: { going: '', main: '', note } }
  }
  const value = (v: Point | null) => (v ? complexText(v) : '値がありません')
  const main = `主値: ${letter} = ${value(f.main)}`
  const plain = `主値: ${value(f.main)}`
  if (f.stop) {
    const going = '続けた値: ありません'
    return { going, main, note: stopText(f, f.stop), sheet: '［枝を主値に戻す］で、今の点から始めます', short: { going, main: plain, note: `${complexText(f.stop.at)} の近くを通ったので、続けられません` } }
  }
  const turns = turnsText(path, around)
  return { going: `続けた値: ${letter} = ${value(f.value)}`, main: `${main}（${apart(f) ? '続けた値と違います' : '続けた値と同じ'}）`, note: turns, sheet: sheetsText(f), short: { going: `続けた値: ${value(f.value)}`, main: plain, note: turns } }
}

/** 行の帯の読み取りの文に足す分（続けた値が主値と違うときだけ） */
export function readoutTail(f: Followed | null | undefined): string {
  if (!f || f.none !== undefined || f.spots.length === 0) return ''
  if (f.stop) return '（主値。続けた値は、ありません）'
  return apart(f) ? `（主値。続けた値は ${f.value ? complexText(f.value) : 'ありません'}）` : ''
}

// ---- 逆像 ----

/** 解 1 つ: [x, y, 重複度（0 は言えない）, 範囲の縁の上か] */
export type Solution = [number, number, number, number]
export interface Preimage {
  state: 'all' | 'some' | 'many' | 'everywhere' | 'curve'
  why?: 'holomorphic' | 'essential' | 'values' | 'mismatch'
  count?: number
  roots: Solution[]
}

/** 右の平面で押した点 w を、軸の近くなら軸の上に、0 の近くなら 0 に合わせる（close は合わせる距離） */
export function snapTarget([u, v]: Point, close: number): Point {
  const on = (t: number) => (Math.abs(t) <= close ? 0 : t)
  return [on(u), on(v)]
}

/** 逆像の、個数と確かさの文 */
export function preimageText(src: Pick<ComplexSource, 'name' | 'variable'>, w: Point, p: Preimage): { head: string; note: string } {
  const v = src.variable === 'zeta' ? 'ζ' : src.variable
  const eq = `${src.name ?? 'f'}(${v}) = ${complexText(w)}`
  const n = p.roots.length
  if (p.state === 'everywhere') return { head: `${eq} となる ${v}: どの点でも`, note: '値がいつもこの数です' }
  if (p.state === 'curve') return { head: `${eq} となる ${v}: 点の一覧にできません`, note: '孤立した点でなく、曲線などに並びます' }
  if (p.state === 'many') return { head: `${eq} となる ${v}: ${p.count} 個（重複度込み）`, note: '多すぎるので並べません。範囲を狭くしてください' }
  if (p.state === 'all') {
    const edge = p.roots.some((r) => r[3]) ? '縁の上も入れて、' : ''
    if (n === 0) return { head: `${eq} となる ${v}: 無い`, note: '見えている範囲で（個数は確かめ済み）' }
    const known = p.roots.every((r) => r[2] > 0)
    const total = p.roots.reduce((s, r) => s + r[2], 0)
    return { head: `${eq} となる ${v}: ${n} 点${known && total !== n ? `（重複度込みで ${total}）` : ''}`, note: `見えている範囲の全部（${edge}個数は確かめ済み）` }
  }
  const why = {
    holomorphic: '枝の切れ目などがあり',
    essential: '解の集まりうる点があり',
    values: '縁で値を計算できず',
    mismatch: '縁で数えた個数と合わず',
  }[p.why ?? 'mismatch']
  return { head: `${eq} となる ${v}: ${n === 0 ? '見つかりません' : `見つけたのは ${n} 点`}`, note: `${why}、全部かは確かめられません` }
}

/** 解 1 つの文 */
export function solutionText([x, y, order, edge]: Solution): string {
  const more = [order > 1 ? `${order} 重` : '', edge ? '縁の上' : ''].filter(Boolean).join('・')
  return `${complexText([x, y])}${more && `（${more}）`}`
}

// ---- 保存 ----

const isPoint = (p: unknown): p is Point => Array.isArray(p) && p.length === 2 && p.every((t) => typeof t === 'number' && Number.isFinite(t) && Math.abs(t) < 1e30)

/** 保存した道。点の形が 1 つでも違えば無し（途中を抜くと、別の枝になる） */
export function savedTrail(v: unknown): Trail | undefined {
  if (!v || typeof v !== 'object') return undefined
  const o = v as { points?: unknown; near?: unknown }
  if (!Array.isArray(o.points) || o.points.length === 0 || !o.points.every(isPoint)) return undefined
  return { points: o.points.map((p: Point) => [p[0], p[1]]), near: typeof o.near === 'number' && Number.isFinite(o.near) && o.near >= 0 ? o.near : 0 }
}
