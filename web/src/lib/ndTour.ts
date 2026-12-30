// 世界の向きの巡回（4 次元以上の空間から見るとき）。元の点・式・行の回転は動かさず、世界の回転 W だけを変える。
//   向き … 見ている n 本の座標の並び（observedAxes: 画面の 3 本・奥行き・残り）で書いた n 次の回転の行列
//   1 区間 … 2 つの向き A・B の間の最短の回転 M(t) = exp(t log(B Aᵀ)) A。いくつかの直交する面の中を、それぞれ一定の割合で回る。
//            途中もいつも回転（直交・行列式 1）で、保存する角（度）に直しても、向きは跳ばない
//   選び方 … 軸を順に入れ替える（全部の 3 本の組）・種による巡り・点の標本で探す（広がり・重なり）
// 写すのは ndFrame.ts の projectNd だけで、変換の式はここには書かない

import { givensAngles } from './flatTilt.ts'
import { determinant, equalAxes, projectNd, type NdLens } from './ndFrame.ts'
import { mixWorld, type DepthMix } from './ndMix.ts'
import { observedAxes, worldMatrix, type NdView } from './ndView.ts'
import { pairs, rotDims } from './params.ts'
import type { TourKind, Turn } from './ndTourSave.ts'
import type { Space } from './types.ts'

export type Matrix = number[][]
type Axes = Pick<Space, 'axes'>

const unit = (n: number): Matrix => Array.from({ length: n }, (_, i) => Array.from({ length: n }, (_, j) => (i === j ? 1 : 0)))
const dot = (a: readonly number[], b: readonly number[]) => a.reduce((s, v, k) => s + v * b[k], 0)
const times = (a: Matrix, b: Matrix): Matrix => a.map((r) => b[0].map((_, j) => r.reduce((s, v, k) => s + v * b[k][j], 0)))
const flip = (m: Matrix): Matrix => m[0].map((_, j) => m.map((r) => r[j]))
/** v から、正規直交の向き base の成分を除く（丸めの分を 2 度目で落とす） */
function without(v: readonly number[], base: Matrix): number[] {
  let out = [...v]
  for (let twice = 0; twice < 2; twice++) for (const r of base) { const d = dot(r, out); out = out.map((c, k) => c - d * r[k]) }
  return out
}

// ---- 向き ⇔ 保存する角 ----

const sizeOf = (axes: readonly number[]) => rotDims(1 + Math.max(...axes))
/** 今の世界の回転を、見ている座標の並びで */
export function matrixOf(space: Axes, view: NdView): Matrix {
  const o = observedAxes(space, view.n, view.depth)
  const W = worldMatrix(space, view, sizeOf(o))
  return o.map((i) => o.map((j) => W[i][j]))
}
/** 向き → 保存する角（度）。0 の組は書かない。見ている座標だけを番号の順に並べて分ける（見ていない座標が間にあると、そこにも角が出るため） */
export function turnOf(m: Matrix, space: Axes, n: number, depth?: number): Turn {
  const o = observedAxes(space, n, depth)
  const sorted = o.map((_, k) => k).sort((a, b) => o[a] - o[b])
  const angles = givensAngles(sorted.map((a) => sorted.map((b) => m[a][b])))
  return Object.fromEntries(pairs(n).flatMap(([i, j], k) => (angles[k] === 0 ? [] : [[`${o[sorted[i]]}.${o[sorted[j]]}`, (angles[k] * 180) / Math.PI]])))
}

// ---- 1 区間 ----

/** 対称行列の固有ベクトル（ヤコビ法）。固有値の大きい順 */
function eigenvectors(s: Matrix): Matrix {
  const n = s.length
  const a = s.map((r) => [...r])
  const v = unit(n)
  for (let sweep = 0; sweep < 60; sweep++) {
    if (Math.max(...pairs(n).map(([p, q]) => Math.abs(a[p][q]))) < 1e-17) break
    for (const [p, q] of pairs(n)) {
      if (a[p][q] === 0) continue
      const w = (a[q][q] - a[p][p]) / (2 * a[p][q])
      const t = (w < 0 ? -1 : 1) / (Math.abs(w) + Math.hypot(w, 1))
      const c = 1 / Math.hypot(t, 1)
      const d = t * c
      for (const r of a) [r[p], r[q]] = [c * r[p] - d * r[q], d * r[p] + c * r[q]]
      for (const m of [a, v]) for (let k = 0; k < n; k++) [m[p][k], m[q][k]] = [c * m[p][k] - d * m[q][k], d * m[p][k] + c * m[q][k]]
    }
  }
  return unit(n).map((_, k) => k).sort((i, j) => a[j][j] - a[i][i]).map((k) => v[k])
}

export interface Leg {
  /** 回る面ごとの角（ラジアン。0 より大きく π まで）。動かなければ空 */
  angles: number[]
  at: (t: number) => Matrix
}
/** 向き a から b への最短の回転。180° の面があると最短は 1 つに決まらないので、そのうちの 1 つ（いつも同じもの） */
export function between(a: Matrix, b: Matrix): Leg {
  const n = a.length
  const Q = times(b, flip(a))
  const used: Matrix = []
  const planes: { u: number[]; v: number[]; angle: number }[] = []
  const back: Matrix = []
  // (Q + Qᵀ)/2 の固有ベクトル u と、Q u の中の u に垂直な向き v が、回る面を張る
  for (const e of eigenvectors(Q.map((r, i) => r.map((v, j) => (v + Q[j][i]) / 2)))) {
    const left = without(e, used)
    const long = Math.hypot(...left)
    if (long < 1e-4) continue // もう使った面の中
    const u = left.map((c) => c / long)
    used.push(u)
    const moved = Q.map((r) => dot(r, u))
    const side = without(moved, used)
    const sin = Math.hypot(...side)
    if (sin > 1e-9) {
      const v = side.map((c) => c / sin)
      used.push(v)
      planes.push({ u, v, angle: Math.atan2(sin, dot(u, moved)) })
    } else if (dot(u, moved) < 0) back.push(u) // 180°: 反対を向く向きどうしを 2 つずつ組にする
  }
  for (let k = 0; k + 1 < back.length; k += 2) planes.push({ u: back[k], v: back[k + 1], angle: Math.PI })
  return {
    angles: planes.map((p) => p.angle),
    at(t) {
      if (t >= 1) return b.map((r) => [...r])
      if (t <= 0 || planes.length === 0) return a.map((r) => [...r])
      const R = unit(n)
      for (const { u, v, angle } of planes) {
        const [c, s] = [Math.cos(t * angle) - 1, Math.sin(t * angle)]
        for (let i = 0; i < n; i++) for (let j = 0; j < n; j++) R[i][j] += c * (u[i] * u[j] + v[i] * v[j]) + s * (v[i] * u[j] - u[i] * v[j])
      }
      return times(R, a)
    },
  }
}
/** 1 区間の秒数: 一番大きい角が、平均で毎秒 20° */
export const seconds = (leg: Leg) => (Math.max(0, ...leg.angles) * 180) / Math.PI / 20
/** 区間の中の進み（時間の割合 → 回転の割合）。両端で止まり、つなぎ目で急に向きを変えない */
export const ease = (t: number) => t * t * (3 - 2 * t)

// ---- (ア) 軸を順に入れ替える ----

/** n 本から 3 本を選ぶ全部の組。隣どうし（最後と最初も）は、1 本だけの入れ替え */
export function choose3(n: number): number[][] {
  const list = (m: number, k: number): number[][] => {
    if (k === 0) return [[]]
    if (m === k) return [Array.from({ length: k }, (_, i) => i)]
    return [...list(m - 1, k), ...list(m - 1, k - 1).reverse().map((c) => [...c, m - 1])]
  }
  return list(n, 3)
}
const axisTurns = new Map<number, Matrix[]>()
/** k 番目の組の 3 本が画面に出る向き。1 つ前から、入れ替わる 2 本の面を 90° 回しただけ */
function axisTurn(k: number, n: number): Matrix {
  const made = axisTurns.get(n) ?? [unit(n)]
  axisTurns.set(n, made)
  const all = choose3(n)
  while (made.length <= k) {
    const before = made[made.length - 1]
    const [from, to] = [all[(made.length - 1) % all.length], all[made.length % all.length]]
    const rowOf = (j: number) => before.findIndex((r) => r[j] !== 0)
    const out = rowOf(from.find((j) => !to.includes(j))!)
    const into = rowOf(to.find((j) => !from.includes(j))!)
    made.push(before.map((r, i) => (i === out ? [...before[into]] : i === into ? before[out].map((v) => (v === 0 ? 0 : -v)) : [...r])))
  }
  return made[k]
}

// ---- (イ) 種による巡り ----

/** 鍵から決まる乱数（0 以上 1 未満）の列 */
function stream(...keys: number[]): () => number {
  const mix = (x: number) => {
    x = Math.imul(x ^ (x >>> 16), 0x85ebca6b)
    x = Math.imul(x ^ (x >>> 13), 0xc2b2ae35)
    return (x ^ (x >>> 16)) >>> 0
  }
  let s = 0x9e3779b9
  for (const k of keys) s = mix(s ^ mix((k + 0x6d2b79f5) | 0))
  return () => mix((s = (s + 0x6d2b79f5) | 0)) / 2 ** 32
}
/** 行を順に正規直交にして、行列式を 1 に（負なら最後の行を反対に） */
function straighten(rows: Matrix): Matrix {
  const out: Matrix = []
  for (const r of rows) {
    const v = without(r, out)
    const long = Math.hypot(...v)
    out.push(v.map((c) => c / long))
  }
  if (determinant(out) < 0) out[out.length - 1] = out[out.length - 1].map((c) => -c)
  return out
}
/** 種 seed の k 番目の向き。どの向きも同じ出やすさ（正規分布の行列を直交にしたもの） */
export function randomTurn(seed: number, k: number, n: number): Matrix {
  const next = stream(seed, k, n)
  return straighten(unit(n).map((r) => r.map(() => Math.sqrt(-2 * Math.log(1 - next())) * Math.cos(2 * Math.PI * next()))))
}

/** 巡りの k 番目の向き。k 番目の区間は、ここから k + 1 番目の向きまで */
export const target = (kind: TourKind, seed: number, k: number, n: number): Matrix => (kind === 'axes' ? axisTurn(k, n) : randomTurn(seed, k, n))

// ---- (ウ) 点の標本で探す ----

export type SearchKind = 'spread' | 'clear'
export interface Score {
  /** 像の点の、真ん中からの距離の 2 乗の平均 */
  spread: number
  /** 元の空間では離れている点の組のうち、像では近いものの割合（0〜1） */
  overlap: number
}
export interface Found extends Score {
  turn: Matrix
  /** 比べた向きの数（今の向きも入れる）と、標本の点の数 */
  tried: number
  points: number
  /** 始めの向きの数 */
  from: Score
}
/** 近い: 像の広がりの 8% より近い。離れている: 元の図形の広がりの 25% より遠い */
const CLOSE = 0.08
const APART = 0.25

/** 行ごとの点から、範囲の中の点を、行ごとに同じくらいの数だけ等間隔に選ぶ（合わせて max 個ほど） */
export function sampleRows(rows: readonly (readonly number[][])[], max: number, inside: (p: readonly number[]) => boolean): number[][] {
  const good = rows.map((r) => r.filter((p) => p.every(Number.isFinite) && inside(p))).filter((r) => r.length > 0)
  const each = Math.max(1, Math.floor(max / Math.max(1, good.length)))
  return good.flatMap((r) => (r.length <= each ? r : Array.from({ length: each }, (_, k) => r[Math.floor((k * r.length) / each)])))
}

/**
 * 点（見ている座標の並び）が一番広がって見える・一番重ならない向きを探す。比べるのは、今の向き・軸を入れ替えた向き・全部の軸が同じ長さの向き・
 * 広がりの大きい順に軸をとった向き（主成分）・種で決まる 300 の向きと、その中の一番よいもののまわり 160。
 * 数はどれも標本の上のもの。全部の向きを調べたわけではない。mix（奥行きの向き。ndMix.ts）の鍵は、見ている座標の並びの番号
 */
export function searchTurn(points: readonly (readonly number[])[], kind: SearchKind, o: { start: Matrix; distance: number; seed: number; second?: NdLens['second']; mix?: DepthMix }): Found {
  const n = o.start.length
  const m = points.length
  const order = unit(n).map((_, k) => k)
  const mean = order.map((j) => points.reduce((s, p) => s + p[j], 0) / m)
  const size2 = points.reduce((s, p) => s + p.reduce((t, v, j) => t + (v - mean[j]) ** 2, 0), 0) / m
  const far = pairs(m).filter(([i, j]) => points[i].reduce((s, v, k) => s + (v - points[j][k]) ** 2, 0) > APART ** 2 * size2)
  type Mark = Score & { lost: number }
  const score = (world: Matrix): Mark => {
    const lens: NdLens = { world: o.mix ? mixWorld(world, order.slice(3), o.mix) : world, axes: [0, 1, 2], depth: 3, distance: o.distance, ...(o.second ? { second: o.second } : {}) }
    const image = points.map((p) => projectNd(lens, p))
    const seen = image.filter((y) => y !== null)
    const many = Math.max(1, seen.length)
    const c = [0, 1, 2].map((d) => seen.reduce((s, y) => s + y[d], 0) / many)
    const spread = seen.reduce((s, y) => s + (y[0] - c[0]) ** 2 + (y[1] - c[1]) ** 2 + (y[2] - c[2]) ** 2, 0) / many
    const near = CLOSE ** 2 * spread
    let hit = 0
    for (const [i, j] of far) {
      const [a, b] = [image[i], image[j]]
      if (a && b && (a[0] - b[0]) ** 2 + (a[1] - b[1]) ** 2 + (a[2] - b[2]) ** 2 <= near) hit++
    }
    return { spread, overlap: far.length > 0 ? hit / far.length : 0, lost: m - seen.length }
  }
  // 視点の後ろに回って消える点の少ない方が先。重なりが同じなら、広がって見える方
  const better = (a: Mark, b: Mark) => {
    if (a.lost !== b.lost) return a.lost < b.lost
    if (kind === 'clear' && a.overlap !== b.overlap) return a.overlap < b.overlap
    return a.spread > b.spread * (1 + 1e-12)
  }
  const from = score(o.start)
  let best = { turn: o.start, mark: from }
  let tried = 1
  const attempt = (turn: Matrix) => {
    const mark = score(turn)
    tried++
    if (better(mark, best.mark)) best = { turn, mark }
  }
  for (let k = 0; k < choose3(n).length; k++) attempt(axisTurn(k, n))
  attempt(equalAxes(order, n))
  attempt(straighten(eigenvectors(order.map((i) => order.map((j) => points.reduce((s, p) => s + (p[i] - mean[i]) * (p[j] - mean[j]), 0) / m)))))
  for (let k = 0; k < 300; k++) attempt(randomTurn(o.seed, k, n))
  const next = stream(o.seed, -1, n)
  const planes = pairs(n)
  for (let k = 0; k < 160; k++) {
    const [i, j] = planes[Math.floor(next() * planes.length)]
    const angle = (next() < 0.5 ? -1 : 1) * (Math.PI / 6) * 0.98 ** k
    const [c, s] = [Math.cos(angle), Math.sin(angle)]
    const b = best.turn
    attempt(straighten(b.map((r, q) => (q === i ? r.map((v, x) => c * v - s * b[j][x]) : q === j ? r.map((v, x) => s * b[i][x] + c * v) : r))))
  }
  return { turn: best.turn, spread: best.mark.spread, overlap: best.mark.overlap, tried, points: m, from: { spread: from.spread, overlap: from.overlap } }
}
