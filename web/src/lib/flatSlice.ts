// 2D の断面の平面と位置（文書 10 の SL2。2.4・D5・D7・D14）。three.js にも Svelte にも依存しない関数だけを置く（flatSlice.test.ts）。
//
// 平面（flatPlane）は「画面のどの軸に垂直な平面か」: 2 = 縦（今までと同じ xy 平面）、0 = 横に垂直（yz 平面）、1 = 奥に垂直（zx 平面）。
// 計算エンジンには、依頼を作るときに軸と表示範囲を巡回させて渡すだけ（利用者の「次元」の設定 space.axes は書き換えない）:
// 0 なら（横, 奥, 縦）→（奥, 縦, 横）、1 なら（縦, 横, 奥）。座標ごとの範囲は座標に付いたまま動く。
// 位置（flatPos）は平面ごとに持つ（既定 0）。範囲は、その平面に垂直な座標の設定の箱の範囲

import type { Domain } from './types'

export type FlatPlane = 0 | 1 | 2

/** 断面の ▶ の速さ（D14。スライダーの横で切り替える） */
export const FLAT_SPEEDS = [0.5, 1, 2] as const
/** ▶ の片道の秒数（今のパラメータの ▶ と同じ。D14） */
export const FLAT_PLAY_SECONDS = 4

/** 保存データ・状態の平面（無い・壊れていれば 2 = xy） */
export function planeOf(s: { flatPlane?: unknown }): FlatPlane {
  const p = s.flatPlane
  return p === 0 || p === 1 || p === 2 ? p : 2
}

/** 保存データ・状態の、平面ごとの位置（無い・壊れていれば 0） */
export function positionsOf(s: { flatPos?: unknown }): [number, number, number] {
  const a = Array.isArray(s.flatPos) ? s.flatPos : []
  return [0, 1, 2].map((k) => (typeof a[k] === 'number' && Number.isFinite(a[k]) ? (a[k] as number) : 0)) as [number, number, number]
}

/** 今の平面の位置 */
export function positionOf(s: { flatPlane?: unknown; flatPos?: unknown }): number {
  return positionsOf(s)[planeOf(s)]
}

/** （横, 奥, 縦）の並びを、平面 plane の依頼の並びにする（2 はそのまま、0 は (奥, 縦, 横)、1 は (縦, 横, 奥)） */
export function cycle<T>(v: readonly [T, T, T], plane: FlatPlane): [T, T, T] {
  if (plane === 0) return [v[1], v[2], v[0]]
  if (plane === 1) return [v[2], v[0], v[1]]
  return [v[0], v[1], v[2]]
}

/** cycle の逆（依頼の並び → 設定の（横, 奥, 縦）の並び。カーソルの下の点の座標を、巡回を戻して表示するため） */
export function uncycle<T>(v: readonly [T, T, T], plane: FlatPlane): [T, T, T] {
  if (plane === 0) return [v[2], v[0], v[1]]
  if (plane === 1) return [v[1], v[2], v[0]]
  return [v[0], v[1], v[2]]
}

const sides = (d: Domain): [[number, number], [number, number], [number, number]] => [
  [d.xmin, d.xmax],
  [d.ymin, d.ymax],
  [d.zmin, d.zmax],
]

/** 表示範囲を平面 plane の並びにする（座標ごとの範囲は座標に付いたまま） */
export function cycleDomain(d: Domain, plane: FlatPlane): Domain {
  const [x, y, z] = cycle(sides(d), plane)
  return { xmin: x[0], xmax: x[1], ymin: y[0], ymax: y[1], zmin: z[0], zmax: z[1] }
}

/** 平面 plane の位置の範囲（その平面に垂直な座標の、設定の箱の範囲。2.4） */
export function planeRange(d: Domain, plane: FlatPlane): [number, number] {
  return sides(d)[plane]
}

/**
 * 依頼に渡す軸・表示範囲・位置（1 か所。6 章の 14）。2D でなければ今のまま、2D なら平面に合わせて巡回させる。
 * 位置は切り口のときだけ（投影は位置によらない）
 */
export function flatRequestSpace(
  axes: readonly [number, number, number],
  domain: Domain,
  state: { flatPlane?: unknown; flatPos?: unknown },
  flat: boolean,
  slice: boolean,
): { axes: [number, number, number]; domain: Domain; pos: number } {
  if (!flat) return { axes: [axes[0], axes[1], axes[2]], domain: { ...domain }, pos: 0 }
  const plane = planeOf(state)
  return { axes: cycle(axes, plane), domain: cycleDomain(domain, plane), pos: slice ? positionOf(state) : 0 }
}

/**
 * 平面のボタンの名前（今の軸の名前で「xy」「yz」「zx」。names は設定の（横, 奥, 縦）の座標の名前）。
 * 平面 plane の画面の横・縦の名前の順
 */
export function planeName(names: readonly [string, string, string], plane: FlatPlane): string {
  const [h, v] = cycle(names, plane)
  return `${h}${v}`
}

/**
 * 往復の再生の 1 コマ（D14）。位置 pos を向き dir（±1）に step だけ進め、端で反転する（端で跳ばない。変化はいつも step 以下）。
 * 範囲の外（書き込んだ値）から始めたときは、範囲の方へ進む
 */
export function bounceStep(pos: number, dir: number, min: number, max: number, step: number): { pos: number; dir: 1 | -1 } {
  let d: 1 | -1 = dir < 0 ? -1 : 1
  if (!(min < max) || !(step > 0) || !Number.isFinite(pos)) return { pos: Number.isFinite(pos) ? pos : min, dir: d }
  if (pos > max) d = -1
  else if (pos < min) d = 1
  const inside = pos >= min && pos <= max
  let v = pos + d * step
  if (inside) {
    if (v > max) {
      v = 2 * max - v
      d = -1
    } else if (v < min) {
      v = 2 * min - v
      d = 1
    }
    v = Math.min(max, Math.max(min, v))
  }
  return { pos: v, dir: d }
}

/** 1 コマで進む量（片道 FLAT_PLAY_SECONDS 秒、速さ speed 倍。dt は秒） */
export function playStep(min: number, max: number, dt: number, speed: number): number {
  return ((max - min) / FLAT_PLAY_SECONDS) * dt * speed
}
