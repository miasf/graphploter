// どの空間から見るか（2D・3D・4D・5D・nD。計画 ND の 2.1・NV2）の、画面に依らない中身。
//   space … 式の空間の設定（次元・断面の値・回転角・式付きの欄）。見方を替えるだけでは書き換えない
//   NdView … 見方。無ければ（undefined）今までの 2D・3D の表示そのまま
// 4D 以上で見る間は、計算の直前に observed() で依頼用の空間を作る。3D に戻れば、space がそのまま使われる

import { givensAngles, rotationMatrix } from './flatTilt.ts'
import { pairs, resizeSpace, rotDims } from './params.ts'
import type { Space } from './types.ts'

/** 保存する見方の版。読めない版なら、今までの表示で開く */
const VERSION = 1
/** 見る次元の上限（式の空間の上限と同じ） */
export const MAX_VIEW_DIMS = 10

export interface NdView {
  v: typeof VERSION
  /** 見る空間の次元（4 以上） */
  n: number
  /** keep: 隠れた座標を落とすだけ（座標を保つ）・lens: 高い次元の透視 */
  look: 'keep' | 'lens'
  /** 世界全体（全部の行・軸・格子・外枠）の回転。座標の組 '0.3' → 度。0 の組は書かない */
  turn?: Record<string, number>
}
export type NdMode = '2d' | '3d' | '4d' | '5d' | 'nd'

export const modeOf = (flat: boolean, view: NdView | undefined): NdMode => (flat ? '2d' : !view ? '3d' : view.n === 4 ? '4d' : view.n === 5 ? '5d' : 'nd')

/** n 次元で見始める。前に見ていたときの選び（透視か・座標を保つか）は引き継ぐ */
export function enter(n: number, before?: NdView): NdView {
  const dims = Math.min(MAX_VIEW_DIMS, Math.max(4, Math.round(n)))
  return { v: VERSION, n: dims, look: before?.look ?? 'lens', ...(before?.turn ? { turn: before.turn } : {}) }
}

/** 見る n 本の座標（番号）: 画面の 3 本と、番号の若い順に残りの座標 */
export function observedAxes(space: Pick<Space, 'axes'>, n: number): number[] {
  const out: number[] = [...space.axes]
  for (let k = 0; out.length < n; k++) if (!out.includes(k)) out.push(k)
  return out
}

/** 見ている空間の中の、回せる座標平面（4D は 6 組、5D は 10 組、n 次元は n(n−1)/2 組） */
export function planesOf(space: Pick<Space, 'axes'>, n: number): [number, number][] {
  const axes = observedAxes(space, n).sort((a, b) => a - b)
  return pairs(n).map(([i, j]) => [axes[i], axes[j]])
}

/** 回転角のうち、見ている空間の外の座標が混ざる組で 0 でないもの（保存は残し、この見方では使わない） */
export function setAside(space: Pick<Space, 'axes' | 'dims'>, rotation: readonly number[], n: number): [number, number][] {
  const axes = observedAxes(space, n)
  return pairs(rotDims(space.dims)).filter(([i, j], k) => (rotation[k] ?? 0) !== 0 && !(axes.includes(i) && axes.includes(j)))
}

/**
 * 計算に渡す空間。space は書き換えない。見る次元のほうが高ければ、足りない座標は断面の値 0・角 0 で足す
 * （3 つの成分の点は 4 つ目が 0、x²+y²+z²=1 は w = 0 の断面のまま）。見ている空間の外の座標が混ざる回転は使わない
 */
export function observed(space: Space, view: NdView | undefined): Space {
  if (!view) return space
  const axes = observedAxes(space, view.n)
  const out = resizeSpace(space, Math.max(space.dims, view.n, 1 + Math.max(...axes)))
  const rotation = pairs(rotDims(out.dims)).map(([i, j], k) => (axes.includes(i) && axes.includes(j) ? out.rotation[k] : 0))
  return { ...out, rotation, perspective: view.look === 'keep' ? 0 : out.perspective }
}

/** 世界の回転の行列（size 次の正方行列）。見ている座標の組だけを使う */
export function worldMatrix(space: Pick<Space, 'axes'>, view: NdView, size: number): number[][] {
  const seen = observedAxes(space, view.n)
  return rotationMatrix(pairs(size).map(([i, j]) => (seen.includes(i) && seen.includes(j) ? ((view.turn?.[`${i}.${j}`] ?? 0) * Math.PI) / 180 : 0)), size)
}

/**
 * 行の回転（中心 c のまわりの R）の後に世界の回転 W（原点のまわり）を掛けた、1 つの回転 M = W R と中心 c'。
 * 点は c' + M (p − c') = W (c + R (p − c))。その中心が無い（ずれだけが残る）ときは null
 */
export function withWorld(rotation: readonly number[], center: readonly number[], W: readonly (readonly number[])[]): { rotation: number[]; center: number[] } | null {
  const n = W.length
  const R = rotationMatrix(rotation.map((d) => (d * Math.PI) / 180), n)
  const M = W.map((r) => Array.from({ length: n }, (_, j) => r.reduce((s, v, k) => s + v * R[k][j], 0)))
  const angles = givensAngles(M).map((a) => (a * 180) / Math.PI)
  const c = Array.from({ length: n }, (_, k) => center[k] ?? 0)
  if (c.every((v) => v === 0)) return { rotation: angles, center: c }
  // (I − M) c' = (W − M) c を解く。右辺が届かなければ null
  const a = M.map((r, i) => [...r.map((v, j) => (i === j ? 1 : 0) - v), r.reduce((s, v, j) => s + (W[i][j] - v) * c[j], 0)])
  const out = [...c].fill(0)
  const pivots: [number, number][] = []
  for (let col = 0, row = 0; col < n && row < n; col++) {
    const p = a.reduce((b, r, k) => (k >= row && Math.abs(r[col]) > Math.abs(a[b][col]) ? k : b), row)
    if (Math.abs(a[p][col]) < 1e-9) continue
    ;[a[p], a[row]] = [a[row], a[p]]
    for (let r = 0; r < n; r++) {
      if (r === row) continue
      const f = a[r][col] / a[row][col]
      for (let k = col; k <= n; k++) a[r][k] -= f * a[row][k]
    }
    pivots.push([row++, col])
  }
  if (a.slice(pivots.length).some((r) => Math.abs(r[n]) > 1e-7 * (1 + Math.hypot(...c)))) return null
  for (const [r, col] of pivots) out[col] = a[r][n] / a[r][col]
  return { rotation: angles, center: out }
}

/** 保存データ・共有リンクの見方。無い・読めない・知らない版なら undefined（今までの表示） */
export function parseView(raw: unknown): NdView | undefined {
  if (typeof raw !== 'object' || raw === null) return undefined
  const { v, n, look } = raw as Record<string, unknown>
  if (v !== VERSION || typeof n !== 'number' || !Number.isInteger(n) || n < 4 || n > MAX_VIEW_DIMS) return undefined
  const turn: Record<string, number> = {}
  if (typeof raw === 'object' && 'turn' in raw && typeof raw.turn === 'object' && raw.turn !== null) {
    for (const [k, a] of Object.entries(raw.turn)) if (/^\d\.\d$/.test(k) && typeof a === 'number' && Number.isFinite(a) && a !== 0) turn[k] = a
  }
  return { v: VERSION, n, look: look === 'keep' ? 'keep' : 'lens', ...(Object.keys(turn).length > 0 ? { turn } : {}) }
}
