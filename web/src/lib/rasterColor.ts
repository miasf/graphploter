/**
 * 画素ごとの値の画像（文書 4 `docs/plan-visual-extras.md` の B0・2.2・D17）の色の付け方。
 * シェーダー（rasterMaterial.ts）と同じ計算を JS でも持つ（テストと、凡例の目盛りの帯に使う）。
 *
 * 計算エンジンは数（画素ごとに 1〜2 チャンネル）だけを返し、色はここで決める。色の設定を変えても計算し直さない。
 * 返す色は線形の色空間（three.js の材質と同じ）
 */
import * as THREE from 'three'
import { colormapColor } from './surfaceMaterial.ts'

/** 画像の種類（計算エンジンの raster_info の 1 つ目と同じ番号） */
export const RASTER_CLASS = 0
export const RASTER_VALUE = 1
export const RASTER_STREAK = 2
/** 個数（文書 13 の MP0。チャンネル 1 は移ってくる点の個数 N、チャンネル 2 は向きを付けた数 = 写像度） */
export const RASTER_COUNT = 3
/** 類の値（文書 13 の QT0。同値類ごとの塗り分け）: 周期の形はチャンネル 1・2 が (cos 2πu, sin 2πu)、値の形はチャンネル 1 が 0〜1 の u・2 は NaN */
export const RASTER_QUOTIENT = 4
export type RasterKind = typeof RASTER_CLASS | typeof RASTER_VALUE | typeof RASTER_STREAK | typeof RASTER_COUNT | typeof RASTER_QUOTIENT

/** 計算エンジンが返した画像 */
export interface RasterInfo {
  kind: RasterKind
  w: number
  h: number
  /** [x0, x1, y0, y1]。画素 (i, j) の中心は x0 + (i + ½)(x1 − x0)/w */
  rect: [number, number, number, number]
  channels: number
  /** 画素ごとに channels 個（行ごと、下の行から）。求めなかった・外へ出た所は NaN */
  data: Float32Array
  /** 分類の番号ごとの説明 */
  labels: string[]
  /** 流した点のかたまり（FTLE。コマ × 点 × 2。コマの数は BLOB_FRAMES） */
  blobs?: Float32Array
  /** 点ごとの市松の組（0・1。B9 の「一面に」）。無い・空ならかたまり（すべての点が白） */
  blobClass?: Uint8Array
  /** 3 次元の流れの絵の断面（文書 10 の SL9）なら、断面の縦の座標。2 次元の絵は無し */
  slice?: number
  /**
   * 「写像か」の帯（文書 13 の RL8）なら真。個数の画像（種類 3）が n × 1（y ごとなら 1 × n）で、チャンネル 1 は列ごとの点の数
   * （−1 は無限、−2・−3 と NaN は塗らない）、チャンネル 2 は確かさ。重なりの回数（MP0）と違う色で、列の境を補間しない
   */
  fibres?: boolean
  /** 表示範囲の形で切ったとき、貼る三角形（uv は長方形の中の割合。無ければ長方形の全体。regionClip.ts） */
  shape?: { uv: Float32Array; indices: Uint32Array }
}

/** 点のかたまりのコマの数（計算エンジンの ftle::BLOB_FRAMES と同じ） */
export const BLOB_FRAMES = 61

/**
 * 「一面に」（B9）の市松の 2 色（sRGB。中の色。縁はかたまりと同じ #111111）。白 #ffffff と橙 #e69f00（Okabe・Ito の橙）。
 * 色相は viridis と分かれ目の線の赤・青で埋まっているので、明るさとあざやかさで分ける
 */
export const SHEET_WHITE: [number, number, number] = [1, 1, 1]
export const SHEET_ORANGE: [number, number, number] = [0.902, 0.624, 0.0]

/**
 * 「一面に」の点の数の目安: 表示範囲（横 ÷ 縦 = aspect）が画面（viewW × viewH。細かさの倍率を掛ける前）に占める大きさの面積 ÷ 100
 * （点の間隔 約 10 画素）。1,024〜4,096。値がおかしければ 1,024
 */
export function sheetCount(viewW: number, viewH: number, aspect: number): number {
  const [w, h] = viewW / viewH >= aspect ? [viewH * aspect, viewH] : [viewW, viewW / aspect]
  const n = Math.round((w * h) / 100)
  return Number.isFinite(n) ? Math.min(4096, Math.max(1024, n)) : 1024
}

/**
 * 設定の変更（patch）が、色の付け方の項目（colorKeys）だけか。そうなら計算し直さずに塗り直すだけでよい。
 * 空の変更は「だけ」に入れない（FTLE のチェックを入れたときは `{}` が来る。計算しないと何も描かれなかった）
 */
export function onlyColorKeys(patch: object, colorKeys: readonly string[]): boolean {
  const keys = Object.keys(patch)
  return keys.length > 0 && keys.every((k) => colorKeys.includes(k))
}

/** 色の設定 */
export interface RasterOptions {
  /** 値（FTLE）の塗り方（D17）: なめらかな色（viridis）か、分かれ目の線（前向きは赤、後ろ向きは青） */
  valueStyle: 'smooth' | 'ridge'
  /** なめらかな色で塗るチャンネル（0 前向き、1 後ろ向き） */
  channel: number
  /** チャンネル 1・2 の範囲 [下, 上]。値は範囲の下で 0、上で 1（分かれ目の線は、下より小さい所が透明） */
  range: [number, number]
  range2: [number, number]
  /** 筋（LIC）を白黒だけにするか */
  mono: boolean
  /** 分類（吸引域）で、落ち着くまでの時間を明るさにするか */
  shade: boolean
  /** 個数（MP0）を向きを付けて塗るか（写像度。0 は白っぽく、負は灰色） */
  signed?: boolean
  /** 個数を「写像か」の帯（RL8）の色で塗るか（RasterInfo.fibres） */
  fibres?: boolean
}

/**
 * 個数の層の濃さ（文書 13 の MP0・2.5）。式の塗りの上に、黒を半透明で重ねて式の色を暗くする（2 重 = 中、3 重以上 = 濃い）。
 * 式の色そのものはシェーダーが知らなくてよい（塗りの不透明度・色を変えても、重ねた段の見え方がそろう）
 */
export const COUNT_ALPHA = [0.3, 0.5] as const
/** 向きを付けたとき: 写像度 0（打ち消し合う）は白を重ねて薄く、負は灰色（線形 [色, 濃さ]。−1 と −2 以下） */
export const COUNT_ZERO: readonly [number, number] = [1, 0.55]
export const COUNT_NEG: readonly (readonly [number, number])[] = [
  [Math.pow(0.5, 2.2), 0.75],
  [Math.pow(0.3, 2.2), 0.8],
]

const clampUnit = (v: number) => Math.min(1, Math.max(0, v))

/**
 * 個数の画素の色 [r, g, b, a]（線形）。n は個数、d は写像度（どちらも双一次で補間した値。像の縁・段の境はなめらかになる）。
 * 向きなし: 1 重以下は透明、1〜2 で濃さ 0 → 0.3、2〜3 で 0.3 → 0.5、3 以上 0.5（黒）。
 * 向きあり: 写像度を丸めた段（2 は 0.3、3 以上は 0.5、1 は透明、0 は白、負は灰色）に、像の外で消えるよう min(n, 1) を掛ける
 */
export function countColor(n: number, d: number, signed: boolean): [number, number, number, number] {
  if (!(n > 0)) return [0, 0, 0, 0]
  const [mid, dark] = COUNT_ALPHA
  if (!signed) {
    const a = n <= 1 ? 0 : n <= 2 ? mid * (n - 1) : n <= 3 ? mid + (dark - mid) * (n - 2) : dark
    return [0, 0, 0, a]
  }
  const fade = clampUnit(n)
  const k = Math.round(d)
  if (k >= 2) return [0, 0, 0, (k === 2 ? mid : dark) * fade]
  if (k === 1) return [0, 0, 0, 0]
  const [g, a] = k === 0 ? COUNT_ZERO : COUNT_NEG[k === -1 ? 0 : 1]
  return [g, g, g, a * fade]
}

/**
 * 類の値の色 [r, g, b, a]（線形。文書 13 の QT0）。周期の形（b が数）は角度 atan2(b, a) を色相の輪（余弦の 3 色。両端がつながる）に、
 * 値の形（b が NaN）は a（0〜1）を viridis に。どちらも白と半々に混ぜた淡い色（ほかの図形の下に敷くので）。a が NaN なら透明
 */
export function quotientColor(a: number, b: number): [number, number, number, number] {
  if (Number.isNaN(a)) return [0, 0, 0, 0]
  if (Number.isNaN(b)) {
    const c = cmap(clamp01(a), 'viridis')
    return [(c[0] + 1) / 2, (c[1] + 1) / 2, (c[2] + 1) / 2, 1]
  }
  const t = Math.atan2(b, a) / (2 * Math.PI)
  const hue = (k: number) => lin(0.5 + 0.5 * (0.5 + 0.5 * Math.cos(2 * Math.PI * (t + k / 3))))
  return [hue(0), hue(2), hue(1), 1]
}

/**
 * 「写像か」の帯の色（文書 13 の RL8・D7。sRGB と濃さ）。0 個は灰色の薄い帯、1 個は塗らない、2 個以上は赤（分かれ目の線の赤）で
 * 個数ほど濃く（2・3・4 以上）、無限（区間）は赤の斜線（線の所の濃さと、線の間の濃さ）。式の塗りの上に半透明で重ねる（MP0 と同じ層）
 */
export const FIBRE_GRAY: [number, number, number] = [0.5, 0.5, 0.5]
export const FIBRE_ALPHA = { zero: 0.22, many: [0.16, 0.26, 0.36], stripe: 0.36, gap: 0.08 } as const
/** 触れる根を含む（確かでない）列は、濃さをこの倍にする */
export const FIBRE_UNSURE = 0.5
/** 斜線の間隔（画面の画素） */
export const FIBRE_STRIPE = 8

/**
 * 「写像か」の帯の 1 列の色 [r, g, b, a]（線形）。n は点の数（−1 は無限）、sure は確かさ（0・1）。
 * 無限は斜線の線の所の色を返す（線の間は FIBRE_ALPHA.gap。シェーダーは画面の位置で塗り分ける）
 */
export function fibreColor(n: number, sure: number): [number, number, number, number] {
  const f = sure >= 0.5 ? 1 : FIBRE_UNSURE
  if (n === 0) return [...linRgb(FIBRE_GRAY), FIBRE_ALPHA.zero * f]
  if (n === -1) return [...linRgb(RIDGE_RED), FIBRE_ALPHA.stripe * f]
  if (!(n >= 2)) return [0, 0, 0, 0]
  return [...linRgb(RIDGE_RED), FIBRE_ALPHA.many[Math.min(2, Math.round(n) - 2)] * f]
}

/**
 * 分類の 8 色（sRGB）。Okabe・Ito の色覚の型で見分けやすい 7 色に、Tol の wine を足したもの。
 * 黒（無限へ）・灰（打ち切り）とは別の色にする（Okabe・Ito の黒は使わない）
 */
export const CLASS_COLORS: [number, number, number][] = [
  [0.902, 0.624, 0.0], // 橙
  [0.337, 0.706, 0.914], // 空色
  [0.0, 0.62, 0.451], // 青緑
  [0.941, 0.894, 0.259], // 黄
  [0.0, 0.447, 0.698], // 青
  [0.835, 0.369, 0.0], // 朱
  [0.8, 0.475, 0.655], // 赤紫
  [0.533, 0.133, 0.333], // wine
]
/** 無限へ（−1）・打ち切り（−2）・値が無い（NaN）・その他（−3。9 つ目からの行き先・リストのどれにも着かない。文書 4 の B5）の色（sRGB） */
export const ESCAPE_COLOR: [number, number, number] = [0.0, 0.0, 0.0]
export const GRAY_COLOR: [number, number, number] = [0.6, 0.6, 0.6]
export const OTHER_COLOR: [number, number, number] = [0.86, 0.86, 0.86]
/** 分かれ目の線の色（sRGB。前向き = 赤・後ろ向き = 青。説明のページと同じ） */
export const RIDGE_RED: [number, number, number] = [0.831, 0.157, 0.184]
export const RIDGE_BLUE: [number, number, number] = [0.157, 0.337, 0.788]

const lin = (c: number) => Math.pow(Math.min(1, Math.max(0, c)), 2.2)
const linRgb = (c: [number, number, number]): [number, number, number] => [lin(c[0]), lin(c[1]), lin(c[2])]
const clamp01 = (v: number) => Math.min(1, Math.max(0, v))
const unit = (v: number, r: [number, number]) => (r[1] > r[0] ? (v - r[0]) / (r[1] - r[0]) : 0.5)

const tmpBase = new THREE.Color()
const tmpOut = new THREE.Color()
function cmap(t: number, which: 'viridis' | 'vivid'): [number, number, number] {
  const c = colormapColor(t, which, tmpBase, tmpOut)
  return [c.r, c.g, c.b]
}

/**
 * 1 画素の色 [r, g, b, a]（線形の色空間）。a・b はチャンネル 1・2 の値（1 チャンネルなら b は NaN）。
 * シェーダーの rasterColor と同じ計算
 */
export function rasterColor(kind: RasterKind, a: number, b: number, opt: RasterOptions): [number, number, number, number] {
  if (kind === RASTER_CLASS) {
    if (Number.isNaN(a)) return [0, 0, 0, 0]
    const k = Math.round(a)
    if (k === -1) return [...linRgb(ESCAPE_COLOR), 1]
    if (k === -3) return [...linRgb(OTHER_COLOR), 1]
    if (k < 0) return [...linRgb(GRAY_COLOR), 1]
    const c = linRgb(CLASS_COLORS[k % CLASS_COLORS.length])
    // 落ち着くまでの時間（0〜1）が長いほど暗く（半分まで）
    const f = opt.shade && Number.isFinite(b) ? 1 - 0.5 * clamp01(b) : 1
    return [c[0] * f, c[1] * f, c[2] * f, 1]
  }
  if (kind === RASTER_VALUE) {
    if (opt.valueStyle === 'smooth') {
      const v = opt.channel === 1 ? b : a
      const r = opt.channel === 1 ? opt.range2 : opt.range
      if (Number.isNaN(v)) return [...linRgb(GRAY_COLOR), 0.6]
      return [...cmap(clamp01(unit(v, r)), 'viridis'), 1]
    }
    // 分かれ目の線: 範囲の下より小さい所は透明（下の格子が見える）、上で濃さ 1、間は 2 乗。前向きの赤の上に後ろ向きの青を重ねる
    const fa = Number.isNaN(a) ? 0 : clamp01(unit(a, opt.range)) ** 2
    const fb = Number.isNaN(b) ? 0 : clamp01(unit(b, opt.range2)) ** 2
    if (Number.isNaN(a) && (Number.isNaN(b) || opt.range2[1] <= opt.range2[0])) return [...linRgb(GRAY_COLOR), 0.6]
    const alpha = 1 - (1 - fa) * (1 - fb)
    if (alpha <= 0) return [0, 0, 0, 0]
    const red = linRgb(RIDGE_RED)
    const blue = linRgb(RIDGE_BLUE)
    const wr = (fa * (1 - fb)) / alpha
    const wb = fb / alpha
    return [red[0] * wr + blue[0] * wb, red[1] * wr + blue[1] * wb, red[2] * wr + blue[2] * wb, alpha]
  }
  if (kind === RASTER_COUNT) return opt.fibres ? fibreColor(a, b) : countColor(a, b, !!opt.signed)
  if (kind === RASTER_QUOTIENT) return quotientColor(a, b)
  // 筋（LIC）: 濃さを範囲で 0〜1 に広げ、白黒か、‖F‖ のベクトル場の色（vivid）を白と半々に混ぜた淡い色に掛ける
  // （矢印と同じ濃い色のままだと、「LIC と矢印」で矢印が背景に埋もれた。B3）
  if (Number.isNaN(a)) return [0, 0, 0, 0]
  const g = clamp01(unit(a, opt.range))
  if (opt.mono || Number.isNaN(b)) {
    const v = lin(g)
    return [v, v, v, 1]
  }
  const c = cmap(clamp01(unit(b, opt.range2)), 'vivid').map((v) => (v + 1) / 2)
  const f = 0.15 + 0.85 * g
  return [c[0] * f, c[1] * f, c[2] * f, 1]
}

/** 値の列の q の割合の所（NaN は除く。全部 NaN なら NaN） */
export function quantile(values: ArrayLike<number>, q: number, stride = 1, offset = 0): number {
  const s: number[] = []
  for (let k = offset; k < values.length; k += stride) if (Number.isFinite(values[k])) s.push(values[k])
  if (s.length === 0) return NaN
  s.sort((x, y) => x - y)
  return s[Math.floor((s.length - 1) * q)]
}

/** 画像から決める既定の色の設定（2.2・D17）。値: なめらかな色は 1 %〜99 %、分かれ目の線は 50 %〜99 %。筋: 平均 ± 2.5σ と ‖F‖ の 0〜99 % */
export function rasterDefaults(info: RasterInfo, valueStyle: 'smooth' | 'ridge' = 'smooth'): RasterOptions {
  const { data, channels } = info
  const opt: RasterOptions = { valueStyle, channel: 0, range: [0, 1], range2: [0, 1], mono: false, shade: true }
  const fix = (r: [number, number]): [number, number] => (Number.isFinite(r[0]) && Number.isFinite(r[1]) && r[1] > r[0] ? r : [0, 1])
  if (info.kind === RASTER_VALUE) {
    const lo = valueStyle === 'smooth' ? 0.01 : 0.5
    opt.range = fix([quantile(data, lo, channels, 0), quantile(data, 0.99, channels, 0)])
    if (channels > 1) {
      opt.range2 = fix([quantile(data, lo, channels, 1), quantile(data, 0.99, channels, 1)])
      // 前向きを求めていなければ、なめらかな色は後ろ向きを塗る
      if (Number.isNaN(quantile(data, 0.5, channels, 0))) opt.channel = 1
    }
  } else if (info.kind === RASTER_STREAK) {
    let n = 0
    let sum = 0
    let sq = 0
    for (let k = 0; k < data.length; k += channels) {
      const v = data[k]
      if (!Number.isFinite(v)) continue
      n++
      sum += v
      sq += v * v
    }
    const m = n > 0 ? sum / n : 0.5
    const s = n > 0 ? Math.sqrt(Math.max(0, sq / n - m * m)) : 0.1
    opt.range = fix([m - 2.5 * s, m + 2.5 * s])
    if (channels > 1) opt.range2 = fix([0, quantile(data, 0.99, channels, 1)])
  }
  return opt
}
