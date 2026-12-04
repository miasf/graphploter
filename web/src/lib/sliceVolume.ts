// ためた格子から切る（文書 10 の SL5。道 3）と、表示していない座標の速い道（SL5 の 5）の、three.js を使わない部分。
//
// GLSL に移せない重い値の塗り（積分・級数・特殊関数を含む 3 変数の関数など）は、設定の箱を各軸 n 点に分けた格子の値を先に計算して
// 3D テクスチャにため、断面の位置を動かしている間は、そこから今の断面を切り出して塗る（sliceVolumeMaterial.ts）。止まったら正確な 1 枚に戻す。
//
// - 格子は設定の箱・巡回させない軸（space.axes の順。x が最も速く変わり、次に y、z）で作る。平面（xy・yz・zx）を切り替えても作り直さず、
//   画面の（横, 奥, 縦）からテクスチャの 3 つの軸への対応（volumeAxes）だけを変える
// - 鍵（volumeKey）: 依頼から位置・画面の範囲・細かさ・操作中の印を抜いたもの（式・定義・パラメータ・設定の箱・表示する軸・隠れた座標の値・回転が入る）。
//   鍵が変わったら古い格子はすぐ捨てる（App.svelte）
// - 段（nextStage）: 32³ → 64³ → 96³。前の段が届いてから次を頼む。96³ の見積もりが 2 秒を超える式は 64³ で止める。
//   鍵が毎コマ変わる間（パラメータのスライダーを動かしている間）は 32³ だけ
// - 補間（sampleVolume）: シェーダーと同じ計算の JS 版（テスト用）。定義されない点は除いて重みを正規化する

import type { Domain, PlotRequest } from './types'
import { BUDGET_MS } from './budget.ts'

/** 格子の段（1 辺の点の数） */
export const VOLUME_STAGES = [32, 64, 96] as const
/** 96³ の見積もりがこれ（ms）を超える式は、64³ で止める */
export const VOLUME_MAX_MS = 2000
/** 格子を頼む式: 最後の 1 枚の計算の見積もりが、道 2 の持ち時間（12 ms）を超えた式 */
export const VOLUME_MIN_MS = BUDGET_MS
/** 定義されない点の値（NaN の代わりにテクスチャに入れる。GPU で NaN を比べない） */
export const VOLUME_MISSING = 3.0e38

type V3 = [number, number, number]
export type Plane = 0 | 1 | 2

/** ためた格子（届いた全部の層をつないだもの） */
export interface SliceVolumeData {
  /** 1 辺の点の数 */
  n: number
  /** 1: 値だけ、2: 値と領域の G（G ≤ 0 の所だけ塗る） */
  channels: number
  /** 点ごとに channels 個（x が最も速く変わり、次に y、z）。定義されない所は VOLUME_MISSING（packVolume の後） */
  data: Float32Array
  /** 設定の箱（巡回させない。テクスチャの軸の順） */
  box: Domain
}

/**
 * 格子の依頼（SL5 の 1）: 2D の本体の依頼 base から、設定の箱・巡回させない軸・切り口なしの 2D にした依頼を作る（格子の細かさ・層は volume で別に付ける）。
 * 位置・画面の範囲（計算する範囲 R）・2D の矢印の格子・止める箱・流れの絵・3D の切り口・細かさ・操作中の印は入れない（鍵に入らない）。
 * perspective は 4 次元の遠近法の距離（設定の箱で決めたもの。本体の依頼は計算する範囲で決めているので）
 */
export function volumeRequest(base: PlotRequest, box: Domain, axes: readonly [number, number, number], perspective: number): PlotRequest {
  const { field: _f, strip: _s, poiOnly: _p, sliceArea: _a, flatPos: _c, home: _h, flow: _w, inset: _i, volume: _v, ...rest } = base
  return {
    ...rest,
    domain: { ...box },
    home: { ...box },
    // 格子は volume の n で作る（値の塗りの細かさは使わない）。粗い依頼・細かい依頼で鍵が変わらないよう、決まった数にする
    resolution: VOLUME_STAGES[0],
    implicitResolution: VOLUME_STAGES[0],
    space: { ...base.space, axes: [axes[0], axes[1], axes[2]], perspective },
    arrows: base.arrows ? { ...base.arrows, view: undefined } : undefined,
    cut: null,
    flat: true,
    flatSlice: false,
    flags: 0,
  }
}

/** 格子の鍵（SL5 の 2）。依頼の番号と、格子の細かさ・層のほかは全部入れる（volumeRequest が位置・画面の範囲を抜いてある） */
export function volumeKey(req: PlotRequest): string {
  const { requestId: _r, volume: _v, ...rest } = req
  return JSON.stringify(rest)
}

/**
 * 次に頼む段（1 辺の点の数）。無ければ null。have は届いている段（無ければ 0）、moving は鍵が毎コマ変わる間（32³ だけ）、
 * ms64 は 64³ を作るのにかかった時間（ms。96³ はその 3.375 倍と見積もる）
 */
export function nextVolumeStage(have: number, moving: boolean, ms64?: number): number | null {
  if (have < VOLUME_STAGES[0]) return VOLUME_STAGES[0]
  if (moving) return null
  if (have < VOLUME_STAGES[1]) return VOLUME_STAGES[1]
  if (have < VOLUME_STAGES[2]) {
    const ratio = (VOLUME_STAGES[2] / VOLUME_STAGES[1]) ** 3
    return ms64 !== undefined && ms64 * ratio > VOLUME_MAX_MS ? null : VOLUME_STAGES[2]
  }
  return null
}

/** 格子の z の層を、いくつかの Worker に分ける区切り [z0, z1)（どの Worker も同じくらいの量。区切りの数は parts まで） */
export function volumeSlabs(n: number, parts: number): [number, number][] {
  const k = Math.max(1, Math.min(n, Math.floor(parts)))
  const out: [number, number][] = []
  for (let i = 0; i < k; i++) {
    const z0 = Math.round((i * n) / k)
    const z1 = Math.round(((i + 1) * n) / k)
    if (z1 > z0) out.push([z0, z1])
  }
  return out
}

/** 格子の大きさ（バイト。Float32 で点ごとに channels 個） */
export function volumeBytes(n: number, channels: number): number {
  return n * n * n * channels * 4
}

/** 定義されない値（NaN・無限大）を VOLUME_MISSING にする（その場で書き換えて返す） */
export function packVolume(data: Float32Array): Float32Array {
  for (let i = 0; i < data.length; i++) {
    const v = data[i]
    if (!Number.isFinite(v) || Math.abs(v) >= 1e30) data[i] = VOLUME_MISSING
  }
  return data
}

/** 画面の（横, 奥, 縦）の i 番目が、テクスチャの軸 perm[i]（flatSlice.ts の cycle と同じ並び） */
export function volumePerm(plane: Plane): V3 {
  if (plane === 0) return [1, 2, 0]
  if (plane === 1) return [2, 0, 1]
  return [0, 1, 2]
}

/**
 * 画面の座標 s = (横, 奥, 縦) からテクスチャの軸の座標 p = A s への行列 A（three.js の Matrix3.set と同じ行の順の 9 個）。
 * A は並べ替えなので、勾配は ∇_s = Aᵀ ∇_p
 */
export function volumeAxes(plane: Plane): number[] {
  const perm = volumePerm(plane)
  const a = new Array(9).fill(0)
  for (let i = 0; i < 3; i++) a[3 * perm[i] + i] = 1
  return a
}

const sides = (d: Domain): [[number, number], [number, number], [number, number]] => [
  [d.xmin, d.xmax],
  [d.ymin, d.ymax],
  [d.zmin, d.zmax],
]

/** 格子の層を貼る長方形（画面の横・奥。設定の箱を平面に合わせて巡回させたもの） */
export function volumeRect(box: Domain, plane: Plane): { xmin: number; xmax: number; ymin: number; ymax: number } {
  const s = sides(box)
  const [h, v] = volumePerm(plane)
  return { xmin: s[h][0], xmax: s[h][1], ymin: s[v][0], ymax: s[v][1] }
}

/** 格子を作れる箱か（3 つの辺の長さがどれも正の有限の数） */
export function volumeBoxOk(box: Domain): boolean {
  return sides(box).every(([a, b]) => Number.isFinite(a) && Number.isFinite(b) && b > a)
}

const ok = (v: number) => Math.abs(v) < 1e30

/**
 * 8 点の 3 重線形補間（sliceVolumeMaterial.ts の GLSL の vTri と同じ計算）。lo は下の層の (x0y0, x1y0, x0y1, x1y1)、hi は上の層、f は格子の中の位置（0〜1）。
 * 定義されない点（|v| ≥ 1e30）は除いて重みを正規化し、重みの合計が 0.5 未満なら定義されない（null）。
 * 勾配（f について）は、除いた点を補間した値に置き換えた 3 重線形の勾配
 */
export function trilinear(lo: readonly number[], hi: readonly number[], f: readonly number[]): [number, number, number, number] | null {
  const wxy = [(1 - f[0]) * (1 - f[1]), f[0] * (1 - f[1]), (1 - f[0]) * f[1], f[0] * f[1]]
  let w = 0
  let s = 0
  for (let k = 0; k < 4; k++) {
    if (ok(lo[k])) {
      w += wxy[k] * (1 - f[2])
      s += wxy[k] * (1 - f[2]) * lo[k]
    }
    if (ok(hi[k])) {
      w += wxy[k] * f[2]
      s += wxy[k] * f[2] * hi[k]
    }
  }
  if (w < 0.5) return null
  const m = s / w
  const a = lo.map((v) => (ok(v) ? v : m))
  const b = hi.map((v) => (ok(v) ? v : m))
  const mix = (x: number, y: number, t: number) => x * (1 - t) + y * t
  const a0 = mix(a[0], a[1], f[0])
  const a1 = mix(a[2], a[3], f[0])
  const b0 = mix(b[0], b[1], f[0])
  const b1 = mix(b[2], b[3], f[0])
  const dx = mix(mix(a[1] - a[0], a[3] - a[2], f[1]), mix(b[1] - b[0], b[3] - b[2], f[1]), f[2])
  const dy = mix(a1 - a0, b1 - b0, f[2])
  const dz = mix(b0, b1, f[1]) - mix(a0, a1, f[1])
  return [m, dx, dy, dz]
}

/**
 * 格子の値を、テクスチャの軸の座標 p（設定の座標）で読む（シェーダーと同じ: 箱の外は null、格子の点の番号は 0〜n − 2 に収める）。
 * 返すのは値と、p についての勾配
 */
export function sampleVolume(v: SliceVolumeData, p: readonly number[], channel = 0): { value: number; grad: V3 } | null {
  const s = sides(v.box)
  const n = v.n
  const i0: number[] = []
  const f: number[] = []
  for (let a = 0; a < 3; a++) {
    const u = (p[a] - s[a][0]) / (s[a][1] - s[a][0])
    if (!(u >= 0 && u <= 1)) return null
    const g = u * (n - 1)
    const i = Math.min(n - 2, Math.max(0, Math.floor(g)))
    i0.push(i)
    f.push(g - i)
  }
  const at = (x: number, y: number, z: number) => v.data[((i0[2] + z) * n * n + (i0[1] + y) * n + (i0[0] + x)) * v.channels + channel]
  const r = trilinear([at(0, 0, 0), at(1, 0, 0), at(0, 1, 0), at(1, 1, 0)], [at(0, 0, 1), at(1, 0, 1), at(0, 1, 1), at(1, 1, 1)], f)
  if (!r) return null
  const scale = (a: number) => (n - 1) / (s[a][1] - s[a][0])
  return { value: r[0], grad: [r[1] * scale(0), r[2] * scale(1), r[3] * scale(2)] }
}

/**
 * 表示していない座標の速い道（SL5 の 5）: 計算エンジンの列 hidden（座標ごとに [番号 j, 作ったときの値 σ_j, m_j0, …, m_j(dims−1)]）と、
 * 今の断面の値 slice（座標の番号ごと）から、1 次式の定数項に足す分 δ_k = Σ_j (slice_j − σ_j) m_jk（k = 0〜dims − 1）
 */
export function hiddenOffsets(hidden: readonly number[], slice: readonly number[], dims: number): number[] {
  const out = new Array(dims).fill(0)
  const stride = dims + 2
  if (dims <= 0 || hidden.length % stride !== 0) return out
  for (let o = 0; o < hidden.length; o += stride) {
    const j = hidden[o]
    const now = slice[j]
    if (!Number.isFinite(now)) continue
    const d = now - hidden[o + 1]
    if (d === 0) continue
    for (let k = 0; k < dims; k++) out[k] += d * hidden[o + 2 + k]
  }
  return out
}

/** 列 hidden（次元 dims）に、座標 j が入っているか（その座標のスライダーは、速い道で描き直せる） */
export function hiddenHas(hidden: readonly number[] | undefined, j: number, dims: number): boolean {
  if (!hidden || dims <= 0) return false
  for (let o = 0; o + dims + 2 <= hidden.length; o += dims + 2) if (hidden[o] === j) return true
  return false
}
