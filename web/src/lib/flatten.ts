// 面積分の曲面を (u, v) の長方形へ平らに広げる（文書 12 の IV8）。three.js にも Svelte にも依存しない関数だけを置く（flatten.test.ts）。
// 計算エンジンが頂点ごとの入力側の位置 (u, v, 0) を mesh.target に入れて返す（integral_view_style の keep_source）。
// 画面はそれを表示範囲の真ん中へ平行移動してから、位置と混ぜて描く（Viewer.setMorph。計算し直さない）
import type { IntegralValueKind } from './latex'

/**
 * 入力側の位置（3 つずつ。NaN の点はそのまま）を、長方形の真ん中（有限な点の (u, v) の範囲の真ん中）が center に来るよう平行移動し、
 * 高さを z0 にした新しい配列。拡大はしない（(u, v) の 1 が表示の 1）
 */
export function placeFlat(target: ArrayLike<number>, center: [number, number], z0: number): Float32Array {
  let [u0, u1, v0, v1] = [Infinity, -Infinity, Infinity, -Infinity]
  for (let k = 0; k + 2 < target.length; k += 3) {
    const u = target[k]
    const v = target[k + 1]
    if (!Number.isFinite(u) || !Number.isFinite(v)) continue
    if (u < u0) u0 = u
    if (u > u1) u1 = u
    if (v < v0) v0 = v
    if (v > v1) v1 = v
  }
  const out = new Float32Array(target.length)
  const du = u0 <= u1 ? center[0] - (u0 + u1) / 2 : 0
  const dv = v0 <= v1 ? center[1] - (v0 + v1) / 2 : 0
  for (let k = 0; k + 2 < target.length; k += 3) {
    out[k] = target[k] + du
    out[k + 1] = target[k + 1] + dv
    out[k + 2] = Number.isFinite(target[k]) ? z0 : NaN
  }
  return out
}

/** 面積の伸び J（0 以上）の色の範囲の最大: 頂点ごとの値（stride 個ずつの 1 つ目）の、有限な値の最大（無ければ 1） */
export function stretchMax(values: ArrayLike<number>, stride = 3): number {
  let m = 0
  for (let k = 0; k < values.length; k += stride) {
    const v = values[k]
    if (Number.isFinite(v) && v > m) m = v
  }
  return m > 0 ? m : 1
}

/**
 * 今の色の種類（D15）: 選んであればそれ。選んでいなければ f（今の値の色の見た目）で、平らに広げるを一度でも動かした後は f · J
 * （長方形の上で f · J を du dv について足すと面積分の値。初めて動かしたときは入力側の位置を頼むので、色もそのとき 1 回で変える）
 */
export function valueKindOf(kind: IntegralValueKind | undefined, flatten: number | undefined): IntegralValueKind {
  return kind ?? (flatten !== undefined ? 'both' : 'f')
}

/** 保存データの色の種類を読む（知らない値は無し = f） */
export function savedValueKind(v: unknown): IntegralValueKind | undefined {
  return v === 'f' || v === 'stretch' || v === 'both' ? v : undefined
}
