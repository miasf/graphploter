// 複素数の関数のグラフ {(z, w) | w = f(z)} の札（ComplexSurface.svelte）を、本体の 4 次元以上の見方と同じ向き・同じ形で描く。
//   座標 … 札の (Re z, Im z, Re f, Im f) は、本体の座標 0・1・2・3（x・y・z・w）
//   変換 … 本体と同じ: 行の回転（中心つき）→ 世界の回転・透視（ndFrame.ts の NdLens）→ 本体の視点の右・上・手前の向き
//   縮尺 … z も w も、どの向きも同じ倍率（札だけの回転 turn4 は、z と f を別々に 1 へ縮めてから回すので、形が違う）
// 違うのは、大きさ・位置の平行移動・3 次元の遠近（札は平行に写す）と、範囲の境目（札は四角ごとに落とす）だけ

import { rotationMatrix } from './flatTilt.ts'
import { projectNd, projectSegment, type NdLens } from './ndFrame.ts'
import { observed, observedAxes, worldMatrix, type NdView } from './ndView.ts'
import { coordName, pairs, prettyName } from './params.ts'
import type { Cell, Vec4 } from './complexSurface.ts'
import type { Space } from './types.ts'

type Vec3 = [number, number, number]
type Range = readonly [number, number]
/** 本体の視点の、画面の右・上・手前の向き（Viewer の cameraLook） */
export interface Look { right: readonly number[]; up: readonly number[]; back: readonly number[] }

export interface BodyPose {
  lens: NdLens
  /** 行の回転と中心（回していなければ null） */
  row: { matrix: number[][]; center: readonly number[] } | null
  /** 見ている座標の番号 → 範囲 */
  ranges: Record<number, Range>
  /** 範囲の箱が画面に固定（写した後の 3 座標で切る） */
  fixed?: boolean
}

/** 本体の見方から。row は、その行の回転（度。座標の組の順）と中心 */
export function bodyView(space: Pick<Space, 'axes'>, view: NdView, v: { size: number; distance: number; second?: NdLens['second']; ranges: Record<number, Range>; row: { rotation: readonly number[]; center: readonly number[] }; fixed?: boolean }): BodyPose {
  const seen = observedAxes(space, view.n, view.depth)
  const n = Math.max(v.size, v.row.center.length)
  // 見ている座標の外の組の角は、本体と同じく使わない（ndView.ts の observed）
  const count = pairs(v.row.center.length)
  const angles = pairs(n).map(([i, j]) => (seen.includes(i) && seen.includes(j) ? ((v.row.rotation[count.findIndex(([a, b]) => a === i && b === j)] ?? 0) * Math.PI) / 180 : 0))
  return {
    lens: { world: worldMatrix(space, view, v.size), axes: space.axes, depth: seen[3], distance: v.distance, ...(v.second ? { second: v.second } : {}), at: Array.from({ length: v.size }, (_, k) => (seen.includes(k) ? (view.eye?.[k] ?? 0) : 0)) },
    row: angles.some((a) => a !== 0) ? { matrix: rotationMatrix(angles, n), center: v.row.center } : null,
    ranges: v.ranges,
    ...(v.fixed ? { fixed: true } : {}),
  }
}

/** グラフの点 → 行の回転の後の、世界の座標 */
function placed(b: BodyPose, p: Vec4): number[] {
  const q = Array.from({ length: Math.max(b.lens.world.length, b.row?.matrix.length ?? 0) }, (_, k) => p[k] ?? 0)
  if (!b.row) return q
  const { matrix, center } = b.row
  return matrix.map((r, i) => r.reduce((s, v, j) => s + v * (q[j] - (center[j] ?? 0)), center[i] ?? 0))
}
const inside = (v: number, r: Range | undefined) => !r || (v >= r[0] && v <= r[1])

/** グラフの点の、本体での 3 次元の位置。範囲の外・視点の後ろなら null */
export function bodyPoint(b: BodyPose, p: Vec4): Vec3 | null {
  const q = placed(b, p)
  if (!q.every(Number.isFinite) || (!b.fixed && !q.every((v, k) => inside(v, b.ranges[k])))) return null
  const y = projectNd(b.lens, q)
  return y && (!b.fixed || y.every((v, i) => inside(v, b.ranges[b.lens.axes[i]]))) ? y : null
}
/** 世界を回した後（写す前）の、原点からの距離 */
export const turnedNorm = (b: BodyPose, p: Vec4) => Math.hypot(...b.lens.world.map((r) => placed(b, p).reduce((s, v, k) => s + (r[k] ?? 0) * v, 0)))

/** 本体の 3 次元の点 → 札の画面（真ん中から。上が正）と手前への近さ */
export const onScreen = (y: readonly number[], look: Look, scale: number): Vec3 => [look.right, look.up, look.back].map((d) => scale * (d[0] * y[0] + d[1] * y[1] + d[2] * y[2])) as Vec3

/** 札の縮尺（1 が何画素か）。箱の角までの長さで決めるので、世界を回しても・視点を回しても変わらない */
export function bodyScale(b: BodyPose, width: number, height: number): number {
  const half = Object.values(b.ranges).map(([lo, hi]) => (hi - lo) / 2)
  return (0.85 * Math.min(width, height)) / Math.max(1e-300, Math.hypot(...half.slice(0, 4)))
}

/**
 * グラフが範囲の中に入る z の長方形 [x0, x1, y0, y1]（n × n マスの粗い値から。1 マスの余りを付ける）。どこも入らなければ元のまま。
 * 範囲の広い本体では、z² などは真ん中の少しだけが見えるので、そこだけを細かく計算する
 */
export function seenRect(b: BodyPose, rect: readonly [number, number, number, number], n: number, points: readonly (Vec4 | null)[]): [number, number, number, number] {
  const [w, h] = [(rect[1] - rect[0]) / n, (rect[3] - rect[2]) / n]
  const hit = points.filter((p) => p !== null && bodyPoint(b, p) !== null) as Vec4[]
  if (b.fixed || hit.length === 0) return [...rect]
  const of = (k: 0 | 1) => hit.map((p) => p[k])
  return [Math.max(rect[0], Math.min(...of(0)) - w), Math.min(rect[1], Math.max(...of(0)) + w), Math.max(rect[2], Math.min(...of(1)) - h), Math.min(rect[3], Math.max(...of(1)) + h)]
}

export interface BodyPicture {
  cells: { points: Vec3[]; color: string; depth: number }[]
  axes: { k: number; name: string; from: Vec3; to: Vec3; shown: boolean }[]
  /** 押した点 */
  spot: Vec3 | null
}
/** 札の図: 面の四角（奥から順）と軸。canvas の座標 */
export function bodyPicture(b: BodyPose, look: Look, v: { width: number; height: number; points: readonly (Vec4 | null)[]; cells: readonly Cell[]; color: (c: Cell) => string; spot?: Vec4 }): BodyPicture {
  const scale = bodyScale(b, v.width, v.height)
  const middle = Array.from({ length: b.lens.world.length }, (_, k) => (b.ranges[k] ? (b.ranges[k][0] + b.ranges[k][1]) / 2 : 0))
  // 範囲の真ん中を札の真ん中に置く（向きに関わらず 0 なら原点）
  const c = projectNd(b.lens, middle) ?? [0, 0, 0]
  const at = (y: readonly number[]): Vec3 => {
    const [x, up, near] = onScreen([y[0] - c[0], y[1] - c[1], y[2] - c[2]], look, scale)
    return [v.width / 2 + x, v.height / 2 - up, near]
  }
  const put = (p: Vec4 | null | undefined) => {
    const y = p && bodyPoint(b, p)
    return y ? at(y) : null
  }
  const flat = v.points.map(put)
  const cells = v.cells.flatMap((cell) => {
    const points = cell.at.map((k) => flat[k])
    return points.every((p) => p !== null) ? [{ points, color: v.color(cell), depth: points[0][2] + points[2][2] }] : []
  }).sort((p, q) => p.depth - q.depth)
  const axes = Object.keys(b.ranges).map(Number).filter((k) => k < 4).flatMap((k) => {
    // 原点を通る軸（範囲の外なら端に寄せる。ndFrame.ts と同じ）
    const end = (t: number) => middle.map((_, j) => (j === k ? t : b.ranges[j] ? Math.min(b.ranges[j][1], Math.max(b.ranges[j][0], 0)) : 0))
    const s = projectSegment(b.lens, end(b.ranges[k][0]), end(b.ranges[k][1]))
    if (!s) return []
    const [from, to] = [at(s.slice(0, 3)), at(s.slice(3))]
    return [{ k, name: prettyName(coordName(k)), from, to, shown: Math.hypot(to[0] - from[0], to[1] - from[1]) >= 14 }]
  })
  return { cells, axes, spot: put(v.spot) }
}
