// 分野ごとの見方の絵（文書 25）の色と太さ: 役目（role）と色の番号（tone）→ 色・線の太さの倍率・点の直径・塗りの濃さ。
// 図（sceneLayer.ts）と、式の下の小さなグラフ・凡例（ViewPanel.svelte）が同じ色を使う。画面を使わない計算だけ（テストする）
import { CLASS_COLORS, OTHER_COLOR, rasterColor } from '../rasterColor.ts'
import { colormapColor } from '../valueColor.ts'
import type { SceneCells, ScenePalette, SceneRole } from './scene.ts'
import * as THREE from 'three'

/** sRGB の 0〜1 の 3 つの数 */
export type Rgb = [number, number, number]

/** 色の番号 1, 2, 3, … の候補（行の色に近いものは飛ばす）。式の色の並び（App.svelte の PALETTE）と同じ色に 2 つ足したもの */
const TONES: Rgb[] = ['#fa7e19', '#2d70b3', '#388c46', '#c74440', '#6042a6', '#1a9ea0', '#c2559a', '#8a6d1b'].map(rgbOf)
/** 結果の色の候補（行の色から遠いほう） */
const RESULTS: Rgb[] = ['#e8590c', '#0b7285'].map(rgbOf)
const WARN: Rgb = rgbOf('#e03131')

/** '#rrggbb'（'#rgb' も）→ sRGB の 3 つの数。読めなければ濃い灰色 */
export function rgbOf(css: string): Rgb {
  const m = /^#?([0-9a-f]{6}|[0-9a-f]{3})$/i.exec(css.trim())
  if (!m) return [0.13, 0.13, 0.13]
  const h = m[1].length === 3 ? [...m[1]].map((c) => c + c).join('') : m[1]
  return [0, 2, 4].map((k) => parseInt(h.slice(k, k + 2), 16) / 255) as Rgb
}

export const cssOf = (c: Rgb): string => `#${c.map((v) => Math.round(Math.min(1, Math.max(0, v)) * 255).toString(16).padStart(2, '0')).join('')}`
const distance = (a: Rgb, b: Rgb) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2])
const mix = (a: Rgb, b: Rgb, t: number): Rgb => [0, 1, 2].map((k) => a[k] + (b[k] - a[k]) * t) as Rgb

/** 色の番号の色。0 は行の色。1 からは、行の色に近いものを除いた候補を順に（足りなければ初めに戻る） */
export function toneColor(tone: number, row: Rgb): Rgb {
  if (tone <= 0) return row
  const rest = TONES.filter((c) => distance(c, row) > 0.28)
  return rest[(tone - 1) % rest.length]
}

/** 役目と色の番号の色（background は図の背景。補助・前の段は背景に寄せた薄い色） */
export function roleColor(role: SceneRole, tone: number, row: Rgb, background: Rgb): Rgb {
  switch (role) {
    case 'aux':
      return mix(toneColor(tone, row), background, 0.4)
    case 'faint':
      return mix(toneColor(tone, row), background, 0.72)
    case 'result':
      return tone > 0 ? toneColor(tone, row) : distance(RESULTS[0], row) > 0.45 ? RESULTS[0] : RESULTS[1]
    case 'warn':
      return WARN
    default:
      return toneColor(tone, row)
  }
}

/** 行の見た目のうち、絵の層が使うもの */
export interface SceneStyle {
  color: string
  lineWidth: number
  opacity: number
  visible?: boolean
}
/** 見た目の写し。渡されるのは行（item）そのもので、その場で書き換わる: 覚えたままだと、次に比べたときいつも同じになり、隠す・色が効かない */
export const copyStyle = ({ color, lineWidth, opacity, visible }: SceneStyle): SceneStyle => ({ color, lineWidth, opacity, visible })
export const sameStyle = (a: SceneStyle, b: SceneStyle): boolean =>
  a.color === b.color && a.lineWidth === b.lineWidth && a.opacity === b.opacity && (a.visible !== false) === (b.visible !== false)

/** 線の太さ（行の線の太さに掛ける） */
export const LINE_SCALE: Record<SceneRole, number> = { main: 1, aux: 0.55, faint: 0.6, result: 1.25, warn: 1, closed: 1, open: 1 }
/** 点の直径（CSS の画素。行の線の太さで決まる倍率を掛ける前） */
export const POINT_PX: Record<SceneRole, number> = { main: 8, aux: 6, faint: 5, result: 11, warn: 10, closed: 10, open: 10 }
/** 塗りの濃さ（2D）。値・番号で色を付けた塗りは COLORED_FILL */
export const FILL_ALPHA: Record<SceneRole, number> = { main: 0.3, aux: 0.14, faint: 0.08, result: 0.38, warn: 0.3, closed: 0.3, open: 0.3 }
export const COLORED_FILL = 0.6
/** 値で色を付けた塗りの、薄い役目（値域を刻む絵の横の帯。同じ色の柱が上に見えるように） */
export const PALE_FILL = 0.2
/** 3D の塗りで、重なる面が何枚かあるときの 1 枚の濃さ: 全部が重なっても、全体の濃さが STACKED ほどで止まる（1 枚の濃さ alpha は超えない） */
const STACKED = 0.6
export const sheetAlpha = (alpha: number, sheets: number): number => (sheets > 1 ? Math.min(alpha, 1 - (1 - STACKED) ** (1 / sheets)) : alpha)
/** 重なりの順（大きいほど手前） */
export const ROLE_ORDER: Record<SceneRole, number> = { faint: 0, aux: 1, main: 2, open: 3, closed: 3, result: 4, warn: 5 }

/** 矢印の矢じりの長さ（CSS の画素） */
export const ARROW_HEAD = 11

const srgb = (v: number) => (v <= 0.0031308 ? 12.92 * v : 1.055 * Math.pow(v, 1 / 2.4) - 0.055)

/**
 * 値の色の表（256 段。線形の色空間 = three.js の頂点の色）。lines は線・点の色か（0 を中心にした 2 色の真ん中を、白でなく灰色にする。
 * 白い背景で線が消えないように）
 */
export function paletteTable(palette: ScenePalette, lines: boolean): Float32Array {
  if (palette === 'class') {
    const out = new Float32Array(3 * CLASS_COLORS.length)
    CLASS_COLORS.forEach((c, k) => new THREE.Color().setRGB(c[0], c[1], c[2], THREE.SRGBColorSpace).toArray(out, 3 * k))
    return out
  }
  const out = new Float32Array(3 * 256)
  const c = new THREE.Color()
  // 偏角の色の輪: 0 が赤、1/3 が緑、2/3 が青（1 周して戻る）
  if (palette === 'phase') {
    for (let k = 0; k < 256; k++) c.setHSL(k / 256, 0.75, 0.52, THREE.SRGBColorSpace).toArray(out, 3 * k)
    return out
  }
  const base = new THREE.Color()
  for (let k = 0; k < 256; k++) colormapColor(k / 255, palette === 'value' ? 'viridis' : lines ? 'facing' : 'diverge', base, c).toArray(out, 3 * k)
  return out
}

/** 値 v の、色の表の中の番号（3 の倍数。値が無ければ −1） */
export function paletteIndex(palette: ScenePalette, table: Float32Array, range: readonly [number, number], v: number): number {
  if (!Number.isFinite(v)) return -1
  const n = table.length / 3
  if (palette === 'class') return 3 * (((Math.round(v) % n) + n) % n)
  if (palette === 'phase') return 3 * (((Math.floor(256 * v) % 256) + 256) % 256)
  const [lo, hi] = range
  const t = hi > lo ? (v - lo) / (hi - lo) : 0.5
  return 3 * Math.min(255, Math.max(0, Math.round(255 * t)))
}

/** 値の範囲: 決まっていればそれ、無ければ全部の数の最小〜最大（0 を中心にした 2 色なら、0 から遠いほうの両側） */
export function valueRange(fixed: readonly [number, number] | null, palette: ScenePalette, lists: Iterable<ArrayLike<number>>): [number, number] {
  if (fixed) return [fixed[0], fixed[1]]
  let lo = Infinity
  let hi = -Infinity
  for (const list of lists) {
    for (let k = 0; k < list.length; k++) {
      const v = list[k]
      if (v < lo && v > -Infinity) lo = v
      if (v > hi && v < Infinity) hi = v
    }
  }
  if (!(hi >= lo)) return [0, 1]
  if (palette !== 'diverging') return [lo, hi]
  const m = Math.max(Math.abs(lo), Math.abs(hi)) || 1
  return [-m, m]
}

/** 番号の色（凡例の見本） */
export const classCss = (k: number): string => cssOf(CLASS_COLORS[((k % CLASS_COLORS.length) + CLASS_COLORS.length) % CLASS_COLORS.length])

/** 番号 0 が「0」「入らない」のマス目か。地に近い薄い灰で塗り、0 でないマスを目立たせる */
export const paleZero = (c: Pick<SceneCells, 'kind' | 'labels'>): boolean => c.kind !== 'value' && (c.labels[0] === '0' || c.labels[0] === '入らない')
/** 薄い灰の番号（rasterColor の「その他」） */
export const PALE = -3
/** マス目の番号の色（凡例の見本） */
export const cellCss = (c: Pick<SceneCells, 'kind' | 'labels'>, k: number): string => (k === 0 && paleZero(c) ? cssOf(OTHER_COLOR) : classCss(k))

/** マスの色の上の字の色（黒か白） */
export function inkOn(kind: SceneCells['kind'], v: number, range: readonly [number, number]): Rgb {
  const c = rasterColor(kind === 'value' ? 1 : 0, v, NaN, { valueStyle: 'smooth', channel: 0, range: [range[0], range[1]], range2: [0, 1], mono: false, shade: false })
  if (c[3] === 0) return [0.35, 0.35, 0.4]
  const light = 0.2126 * srgb(c[0]) + 0.7152 * srgb(c[1]) + 0.0722 * srgb(c[2])
  return light > 0.55 ? [0.08, 0.08, 0.1] : [1, 1, 1]
}
