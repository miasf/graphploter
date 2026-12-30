// どの空間から見るか（2D・3D・4D・5D・nD。計画 ND の 2.1・NV2）の、画面に依らない中身。
//   space … 式の空間の設定（次元・断面の値・回転角・式付きの欄）。見方を替えるだけでは書き換えない
//   NdView … 見方。無ければ（undefined）今までの 2D・3D の表示そのまま
// 4D 以上で見る間は、計算の直前に observed() で依頼用の空間を作る。3D に戻れば、space がそのまま使われる

import { rotationMatrix } from './flatTilt.ts'
import { fitMany, isMany, MOST_AXES, parseMany, planeKey, wideSpace, type ManyAxes } from './manyAxes.ts'
import { pairs, resizeSpace, rotDims } from './params.ts'
import { mixWorld, savedMix, type DepthMix } from './ndMix.ts'
import { savedTourParts, type NamedTurn, type TourState } from './ndTourSave.ts'
import type { Space } from './types.ts'

/** 保存する見方の版。読めない版なら、今までの表示で開く */
const VERSION = 1
/** 見る次元の上限。式の空間の上限（10）より先は、軸が多いときの見方（manyAxes.ts） */
export const MAX_VIEW_DIMS = MOST_AXES

export interface NdView {
  v: typeof VERSION
  /** 見る空間の次元（4 以上） */
  n: number
  /** keep: 隠れた座標を落とすだけ（座標を保つ）・lens: 高い次元の透視 */
  look: 'keep' | 'lens'
  /** 透視の強さ（%）。無ければ標準（DEPTH_4D）。3D 表示の「4次元の遠近感」（space.perspective。標準は 0）とは別 */
  strength?: number
  /** 世界全体（全部の行・軸・格子・外枠）の回転。座標の組 '0.3' → 度。0 の組は書かない */
  turn?: Record<string, number>
  /** 視点の移動: 世界の座標の番号 → 動かした量。0 の座標は書かない */
  eye?: Record<string, number>
  /** 範囲の箱。無ければ、世界と一緒に回る n 次元の箱。screen なら、画面に固定した今までの直方体 */
  range?: 'screen'
  /** 奥行きにする座標（10 次元まで。無ければ、画面に出していない座標の 1 つ目。11 次元からは many.depth） */
  depth?: number
  /** 2 段目の透視の奥行きにする座標（5〜10 次元。無ければ 1 段だけ）と、その強さ（%。無ければ標準） */
  second?: number
  strength2?: number
  /** 奥行きの向き: 見えない座標の 1 次結合（ndMix.ts）。無ければ奥行きの座標そのもの */
  mix?: DepthMix
  /** 11 次元からの項目（manyAxes.ts） */
  many?: ManyAxes
  /** 名前を付けた世界の向きと、巡りの続き（ndTour.ts） */
  turns?: NamedTurn[]
  tour?: TourState
}
/** 4 次元の透視の標準の強さ（%） */
export const DEPTH_4D = 40
export const strengthOf = (view: NdView | undefined) => view?.strength ?? DEPTH_4D
export type NdMode = '2d' | '3d' | '4d' | '5d' | 'nd'

export const modeOf = (flat: boolean, view: NdView | undefined): NdMode => (flat ? '2d' : !view ? '3d' : view.n === 4 ? '4d' : view.n === 5 ? '5d' : 'nd')

/** n 次元で見始める。前に見ていたときの選び（透視か・座標を保つか）は引き継ぐ */
export function enter(n: number, before?: NdView): NdView {
  const dims = Math.min(MAX_VIEW_DIMS, Math.max(4, Math.round(n)))
  const many = fitMany(before?.many, dims)
  const mix = savedMix(before?.mix)
  const second = { ...(before?.second !== undefined && dims > 4 && before.second < dims ? { second: before.second } : {}), ...(before?.strength2 !== undefined ? { strength2: before.strength2 } : {}) }
  return { v: VERSION, n: dims, look: before?.look ?? 'lens', ...(before?.strength !== undefined ? { strength: before.strength } : {}), ...(before?.turn ? { turn: before.turn } : {}), ...(before?.eye ? { eye: before.eye } : {}), ...(before?.range ? { range: before.range } : {}), ...(before?.depth !== undefined && before.depth < dims ? { depth: before.depth } : {}), ...second, ...(mix ? { mix } : {}), ...(many ? { many } : {}), ...savedTourParts(before ?? {}) }
}

/** 見る n 本の座標（番号）: 画面の 3 本・奥行き（depth。無い・画面の座標なら番号の若い座標）・番号の若い順に残りの座標 */
export function observedAxes(space: Pick<Space, 'axes'>, n: number, depth?: number): number[] {
  const out: number[] = [...space.axes]
  for (let k = 0; out.length < n; k++) if (!out.includes(k)) out.push(k)
  const at = depth === undefined ? -1 : out.indexOf(depth)
  if (at > 3) out.splice(3, 0, ...out.splice(at, 1))
  return out
}

/** 2 段目の透視の奥行きにする座標。選んでいない・画面か 1 段目に使っている・4 次元か 11 次元以上なら undefined（1 段だけ） */
export function secondDepth(space: Pick<Space, 'axes'>, view: NdView): number | undefined {
  if (view.second === undefined || isMany(view)) return undefined
  return observedAxes(space, view.n, view.depth).indexOf(view.second) > 3 ? view.second : undefined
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
  if (isMany(view)) return wideSpace(space, view)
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

/** 世界の回転に、奥行きの向き（ndMix.ts）を合わせた行列。写すとき（NdLens の world）はこちら。向きを変えていなければ worldMatrix と同じ */
export function lensMatrix(space: Pick<Space, 'axes'>, view: NdView, size: number): number[][] {
  return mixWorld(worldMatrix(space, view, size), observedAxes(space, view.n, view.depth).slice(3), view.mix)
}

/** 保存データ・共有リンクの見方。無い・読めない・知らない版なら undefined（今までの表示） */
export function parseView(raw: unknown): NdView | undefined {
  if (typeof raw !== 'object' || raw === null) return undefined
  const { v, n, look } = raw as Record<string, unknown>
  if (v !== VERSION || typeof n !== 'number' || !Number.isInteger(n) || n < 4 || n > MAX_VIEW_DIMS) return undefined
  const turn: Record<string, number> = {}
  if (typeof raw === 'object' && 'turn' in raw && typeof raw.turn === 'object' && raw.turn !== null) {
    for (const [k, a] of Object.entries(raw.turn)) if (planeKey(k, n) && typeof a === 'number' && Number.isFinite(a) && a !== 0) turn[k] = a
  }
  const eye = 'eye' in raw && typeof raw.eye === 'object' && raw.eye !== null ? Object.fromEntries(Object.entries(raw.eye).filter(([k, a]) => /^\d$/.test(k) && typeof a === 'number' && Number.isFinite(a) && a !== 0)) : {}
  const many = 'many' in raw ? parseMany(raw.many, n) : undefined
  const mix = 'mix' in raw ? savedMix(raw.mix) : undefined
  return { v: VERSION, n, look: look === 'keep' ? 'keep' : 'lens', ...('strength' in raw && typeof raw.strength === 'number' && raw.strength >= 0 && raw.strength <= 100 ? { strength: raw.strength } : {}), ...(Object.keys(turn).length > 0 ? { turn } : {}), ...(Object.keys(eye).length > 0 ? { eye } : {}), ...('range' in raw && raw.range === 'screen' ? { range: 'screen' as const } : {}), ...('depth' in raw && typeof raw.depth === 'number' && Number.isInteger(raw.depth) && raw.depth >= 0 && raw.depth < n ? { depth: raw.depth } : {}), ...('second' in raw && typeof raw.second === 'number' && Number.isInteger(raw.second) && raw.second >= 0 && raw.second < n && n > 4 ? { second: raw.second } : {}), ...('strength2' in raw && typeof raw.strength2 === 'number' && raw.strength2 >= 0 && raw.strength2 <= 100 ? { strength2: raw.strength2 } : {}), ...(mix ? { mix } : {}), ...(many ? { many } : {}), ...savedTourParts(raw) }
}
