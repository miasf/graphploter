/**
 * 方向微分の学習表示（文書 2 docs/plan-analysis.md の W2）の計算。計算エンジンが 1 回だけ返す標本
 * （`MeshResult::ddir_lesson()`: 点の周りの 72 本の切り口の曲線と、72 の向きの方向微分）から、
 * 今の向き θ の切り口の曲線・接線・傾きを作る。θ を動かしてもエンジンには頼まない（隣の θ_j の間で線形に補間する）。
 * 傾きが A cos θ + B sin θ の形（W1 で 1 次と確かめ、微分可能でない理由が無い）なら、傾きはその式で正確に求める。
 */
import type { DirectionalLessonData, DirectionalReport } from './types'

const TAU = 2 * Math.PI

/** エンジンの並び `[R, a₁, a₂, f(a), û₁, û₂, 形, A, B, 向きの数, 点の数, f の値 …, 両側の傾き …, 片側の傾き …]` を読む。空・形が合わなければ undefined */
export function lessonData(flat: ArrayLike<number>): DirectionalLessonData | undefined {
  if (flat.length < 11) return undefined
  const angles = flat[9]
  const steps = flat[10]
  if (!(angles >= 4 && steps >= 2) || flat.length !== 11 + angles * steps + 2 * angles) return undefined
  const at = 11 + angles * steps
  const all = Float64Array.from(flat)
  return {
    radius: flat[0],
    point: [flat[1], flat[2]],
    fa: flat[3],
    uHat: [flat[4], flat[5]],
    gradient: flat[6] === 1 ? [flat[7], flat[8]] : null,
    angles,
    steps,
    values: all.slice(11, at),
    slopes: all.slice(at, at + angles),
    right: all.slice(at + angles, at + 2 * angles),
  }
}

/**
 * 式に書いた向き û での値（W1 の確かめの結果）を標本に添える。両側の極限が有限ならその値、片側は右の極限
 * （記号の値を出した行でも、1 次の形でなければ標本は定義の極限なので、同じ定義の極限の値を使う）
 */
export function withReport(l: DirectionalLessonData, r: DirectionalReport | undefined): DirectionalLessonData {
  if (!r) return l
  const slope = r.twoSided === 'value' && Number.isFinite(r.limit) ? r.limit : NaN
  return { ...l, atU: { slope, right: r.right !== undefined && Number.isFinite(r.right) ? r.right : NaN } }
}

/** θ が式に書いた向き û か（丸め誤差の分だけ許す） */
export function atFormula(l: DirectionalLessonData, theta: number): boolean {
  const d = Math.abs(wrapAngle(theta) - initialTheta(l))
  return Math.min(d, TAU - d) < 1e-9
}

/** θ がちょうど標本の向き θ_j か */
export function atSample(l: DirectionalLessonData, theta: number): boolean {
  const s = (wrapAngle(theta) / TAU) * l.angles
  return Math.abs(s - Math.round(s)) < 1e-9
}

/** θ を [0, 2π) に */
export function wrapAngle(theta: number): number {
  const t = theta % TAU
  return t < 0 ? t + TAU : t
}

/** 式に書いた向き û の θ */
export function initialTheta(l: DirectionalLessonData): number {
  return wrapAngle(Math.atan2(l.uHat[1], l.uHat[0]))
}

/** θ の両隣の標本の番号 j0, j1 と、j1 の重み w */
function between(l: DirectionalLessonData, theta: number): { j0: number; j1: number; w: number } {
  const s = (wrapAngle(theta) / TAU) * l.angles
  const j0 = Math.min(l.angles - 1, Math.floor(s))
  return { j0, j1: (j0 + 1) % l.angles, w: s - j0 }
}

/** 標本の列 `a`（長さ angles）を θ で補間する（両隣のどちらかが NaN なら NaN。片方の重みが 0 ならその値） */
function interpolate(l: DirectionalLessonData, a: Float64Array, theta: number): number {
  const { j0, j1, w } = between(l, theta)
  if (w === 0) return a[j0]
  if (w === 1) return a[j1]
  return (1 - w) * a[j0] + w * a[j1]
}

/** 向き θ の両側の方向微分 D_û f(a)（無ければ NaN） */
export function slopeAt(l: DirectionalLessonData, theta: number): number {
  if (l.gradient) return l.gradient[0] * Math.cos(theta) + l.gradient[1] * Math.sin(theta)
  if (l.atU && atFormula(l, theta)) return l.atU.slope
  return interpolate(l, l.slopes, theta)
}

/** 向き θ の片側（h → 0⁺）の方向微分（無ければ NaN） */
export function rightSlopeAt(l: DirectionalLessonData, theta: number): number {
  if (l.gradient) return slopeAt(l, theta)
  if (l.atU && atFormula(l, theta)) return l.atU.right
  return interpolate(l, l.right, theta)
}

/** 切り口の曲線の点 k の r_k */
export function stepAt(l: DirectionalLessonData, k: number): number {
  return -l.radius + (2 * l.radius * k) / (l.steps - 1)
}

/**
 * 向き θ の切り口の曲線（点 a + r_k û の [x, y, z] を続けたもの。値の無い所は NaN）。
 * z は両隣の θ_j の標本の線形の補間（標本の θ_j ではちょうど曲面の上）
 */
export function sectionCurve(l: DirectionalLessonData, theta: number): number[] {
  const { j0, j1, w } = between(l, theta)
  const c = Math.cos(theta)
  const s = Math.sin(theta)
  const out: number[] = []
  for (let k = 0; k < l.steps; k++) {
    const r = stepAt(l, k)
    const z0 = l.values[j0 * l.steps + k]
    const z1 = l.values[j1 * l.steps + k]
    const z = w === 0 ? z0 : (1 - w) * z0 + w * z1
    out.push(l.point[0] + r * c, l.point[1] + r * s, Number.isFinite(z) ? z : NaN)
  }
  return out
}

/**
 * 接線（線分の両端を続けたもの。[x, y, z, x, y, z, …]）。両側の方向微分 g があれば z = f(a) + g r（r は −R〜R）の 1 本。
 * 無ければ片側ずつ: r ≥ 0 は h → 0⁺ の傾き D⁺(θ)、r ≤ 0 は反対の向きの D⁺(θ + π) で z = f(a) − D⁺(θ + π) r（切り口が点で折れている）
 */
export function tangentSegments(l: DirectionalLessonData, theta: number): number[] {
  const [ax, ay] = l.point
  const c = Math.cos(theta)
  const s = Math.sin(theta)
  const at = (r: number, slope: number) => [ax + r * c, ay + r * s, l.fa + slope * r]
  const g = slopeAt(l, theta)
  if (Number.isFinite(g)) return [...at(-l.radius, g), ...at(l.radius, g)]
  const out: number[] = []
  const forward = rightSlopeAt(l, theta)
  if (Number.isFinite(forward)) out.push(...at(0, forward), ...at(l.radius, forward))
  const backward = rightSlopeAt(l, theta + Math.PI)
  if (Number.isFinite(backward)) out.push(...at(0, -backward), ...at(-l.radius, -backward))
  return out
}

/** 縦の平面（切り口の平面）の 4 隅: a ± R û の 2 本の縦の辺を、高さ zmin〜zmax で */
export function sectionPlane(l: DirectionalLessonData, theta: number, zmin: number, zmax: number): number[] {
  const c = Math.cos(theta)
  const s = Math.sin(theta)
  const [ax, ay] = l.point
  const x0 = ax - l.radius * c
  const y0 = ay - l.radius * s
  const x1 = ax + l.radius * c
  const y1 = ay + l.radius * s
  return [x0, y0, zmin, x1, y1, zmin, x1, y1, zmax, x0, y0, zmax]
}

/** 傾きのグラフの目立つ所 */
export interface LessonFeatures {
  /** いちばん大きい・小さい傾きの向きと値（無ければ null） */
  max: { theta: number; value: number } | null
  min: { theta: number; value: number } | null
  /** 傾きが 0 になる向き（[0, 2π) の小さい順） */
  zeros: number[]
  /** 最大と同じ値（標本の誤差の幅で）になる、ほかの標本の向きの数（|x| + |y| の 45°・135°・… のように、いちばん大きい向きが 1 つに決まらないとき） */
  maxTies: number
  /** A cos θ + B sin θ の式から正確に求めた（勾配の向き・等高線の向き）か。false なら 5° ごとの標本から */
  exact: boolean
  /** 傾きのグラフに使った列: 両側の方向微分か、それが 1 つも無いので片側（h → 0⁺）か */
  oneSided: boolean
}

/**
 * 傾きのグラフの最大・最小・0 の所。A cos θ + B sin θ の形なら、最大は勾配の向き atan2(B, A)（値 ‖∇f‖）、
 * 最小はその反対、0 はそれと直角な 2 つ（等高線の向き）。勾配が 0 なら、どの向きでも 0（最大・最小・0 の所は出さない）。
 * そうでなければ 72 の標本（両側の方向微分。1 つも無ければ片側）の最大・最小と、符号の変わる所（線形の補間）
 */
export function lessonFeatures(l: DirectionalLessonData): LessonFeatures {
  if (l.gradient) {
    const [a, b] = l.gradient
    const norm = Math.hypot(a, b)
    if (!(norm > 0)) return { max: null, min: null, maxTies: 0, zeros: [], exact: true, oneSided: false }
    const top = wrapAngle(Math.atan2(b, a))
    return {
      max: { theta: top, value: norm },
      min: { theta: wrapAngle(top + Math.PI), value: -norm },
      maxTies: 0,
      zeros: [wrapAngle(top + Math.PI / 2), wrapAngle(top - Math.PI / 2)].sort((x, y) => x - y),
      exact: true,
      oneSided: false,
    }
  }
  const oneSided = !Array.from(l.slopes).some(Number.isFinite)
  const ys = oneSided ? l.right : l.slopes
  const theta = (j: number) => (TAU * j) / l.angles
  let max: { theta: number; value: number } | null = null
  let min: { theta: number; value: number } | null = null
  const zeros: number[] = []
  // 標本でほぼ 0（cos²θ sin θ の θ = π/2 のように、符号を変えずに 0 に触れる所も）。極限の確かさ（10⁻⁹）ほどの幅
  const scale = Array.from(ys).reduce((m, y) => (Number.isFinite(y) ? Math.max(m, Math.abs(y)) : m), 1)
  const zero = (y: number) => Math.abs(y) <= 1e-9 * scale
  for (let j = 0; j < l.angles; j++) {
    const y = ys[j]
    if (!Number.isFinite(y)) continue
    if (!max || y > max.value) max = { theta: theta(j), value: y }
    if (!min || y < min.value) min = { theta: theta(j), value: y }
    const next = ys[(j + 1) % l.angles]
    if (zero(y)) zeros.push(theta(j))
    else if (Number.isFinite(next) && !zero(next) && Math.sign(next) !== Math.sign(y)) zeros.push(wrapAngle(theta(j) + (TAU / l.angles) * (y / (y - next))))
  }
  // 最大と最小が同じ（どの向きでも同じ傾き）なら印を出さない
  if (max && min && zero(max.value - min.value)) {
    max = null
    min = null
  }
  const top = max?.value
  const maxTies = top === undefined ? 0 : Array.from(ys).filter((y) => Number.isFinite(y) && zero(y - top)).length - 1
  return { max, min, maxTies, zeros: zeros.sort((x, y) => x - y), exact: false, oneSided }
}

/** 傾きのグラフの点（[θ, 傾き] の列。[0, 2π] の両端を含む）。式があれば 360 等分、無ければ 72 の標本（片側の列なら片側） */
export function slopeGraph(l: DirectionalLessonData, oneSided: boolean): [number, number][] {
  if (l.gradient) return Array.from({ length: 361 }, (_, i) => [(TAU * i) / 360, slopeAt(l, (TAU * i) / 360)] as [number, number])
  const ys = oneSided ? l.right : l.slopes
  return Array.from({ length: l.angles + 1 }, (_, j) => [(TAU * j) / l.angles, ys[j % l.angles]] as [number, number])
}

/** 角の表示（ラジアンと度） */
export function angleText(theta: number): string {
  const t = wrapAngle(theta)
  const deg = (t * 180) / Math.PI
  return `${Number(t.toFixed(4))}（${Number(deg.toFixed(1))}°）`
}
