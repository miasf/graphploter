// 2 変数のフーリエ変換・ラドン変換の小窓（文書 30 の DF9）の、画面を使わない計算（テストする）: 色を塗る・小窓の点とつまんだ所の値・通す所の形。
// 絵は core/src/views/plane_transform.rs が行の絵の images に入れる。描くのは PlaneTransformPanel.svelte
import { rasterColor } from '../rasterColor.ts'
import type { PlotItem } from '../types'
import { part, type SceneData, type SceneImage } from './scene.ts'

/** 通す周波数（⚙ の鍵 pfPass）と、その名前 */
export const PASSES = [
  ['', '全部（元に戻る）'],
  ['low', '円の中（低いほうだけ）'],
  ['high', '円の外（高いほうだけ）'],
  ['ring', '輪の中'],
  ['strip', '帯の中（1 つの向き）'],
  ['spot', '1 点のまわり（1 つの波）'],
] as const
export type PassKind = (typeof PASSES)[number][0]

/** 通す所の形（周波数の座標。角度は度） */
export interface PassShape {
  kind: PassKind
  /** 円・輪の外の半径（鍵 pfR）・1 点のまわりの半径（鍵 pfP） */
  r: number
  /** 輪の内の半径 */
  q: number
  /** 帯の向き（度）と、半分の幅 */
  a: number
  w: number
  u: number
  v: number
}

/** ⚙ の値（決めていない値は、計算エンジンが覚えさせる値 keep） */
export function passShape(item: Pick<PlotItem, 'view' | 'scene'>): PassShape {
  const value = (key: string) => Number(item.view?.[key] ?? item.scene?.keep[key] ?? 0) || 0
  const kind = String(item.view?.pfPass ?? '')
  return {
    kind: PASSES.find((p) => p[0] === kind)?.[0] ?? '',
    r: value(kind === 'spot' ? 'pfP' : 'pfR'), q: value('pfQ'), a: value('pfA'), w: value('pfW'), u: value('pfU'), v: value('pfV'),
  }
}

/** 数を、小窓の 1 マス（step）より少し細かい桁で丸める */
export function rounded(v: number, step: number): number {
  if (!(step > 0)) return v
  const digits = Math.min(12, Math.max(0, 1 - Math.floor(Math.log10(step))))
  return Number(v.toFixed(digits)) || 0
}

/** つまんだ所: どの ⚙ の値を動かすか（置いた所にいちばん近い縁。1 点のまわりの半径は pfR と書いて、書く先は pfP） */
export type Grab = 'pfR' | 'pfQ' | 'pfA' | 'pfW' | 'at'

export function grabOf(s: PassShape, u: number, v: number): Grab | null {
  const d = Math.hypot(u, v)
  switch (s.kind) {
    case '':
      return null
    case 'low':
    case 'high':
      return 'pfR'
    case 'ring':
      return Math.abs(d - s.q) < Math.abs(d - s.r) ? 'pfQ' : 'pfR'
    case 'strip': {
      // 帯の縁に近ければ幅、真ん中の線に近ければ向き
      const off = away(s.a, u, v)
      return Math.abs(off - s.w) < off ? 'pfW' : 'pfA'
    }
    case 'spot': {
      const near = Math.min(Math.hypot(u - s.u, v - s.v), Math.hypot(u + s.u, v + s.v))
      return near > 0.6 * s.r && near < 1.6 * s.r ? 'pfR' : 'at'
    }
  }
}

/** 向き a°の直線からの離れ */
const away = (a: number, u: number, v: number) => Math.abs(u * Math.sin((a * Math.PI) / 180) - v * Math.cos((a * Math.PI) / 180))

/** つまんだまま (u, v) へ動かしたときに書く ⚙ の値 */
export function dragged(s: PassShape, grab: Grab, u: number, v: number, step: number): Record<string, number> {
  const d = Math.hypot(u, v)
  switch (grab) {
    case 'pfR': {
      if (s.kind !== 'spot') return { pfR: rounded(s.kind === 'ring' ? Math.max(d, s.q) : d, step) }
      return { pfP: rounded(Math.min(Math.hypot(u - s.u, v - s.v), Math.hypot(u + s.u, v + s.v)), step) }
    }
    case 'pfQ':
      return { pfQ: rounded(Math.min(d, s.r), step) }
    case 'pfW':
      return { pfW: rounded(away(s.a, u, v), step) }
    case 'pfA': {
      // 直線の向きなので 0° 以上 180° 未満
      const a = Math.round((Math.atan2(v, u) * 180) / Math.PI)
      return d > 0 ? { pfA: ((a % 180) + 180) % 180 } : {}
    }
    case 'at':
      return { pfU: rounded(u, step), pfV: rounded(v, step) }
  }
}

/** 直線の角度（0〜360°）と距離 → 角度と距離の図の点（角度は 0〜180°。θ + 180° と −s は同じ直線） */
export function sinogramPoint(degrees: number, offset: number): [number, number] {
  const t = ((degrees % 360) + 360) % 360
  return t >= 180 ? [t - 180, -offset] : [t, offset]
}

type Rgb = readonly [number, number, number]
const srgb = (v: number) => (v <= 0.0031308 ? 12.92 * v : 1.055 * Math.pow(v, 1 / 2.4) - 0.055)

/** 値の色の表（256 段。本体の色の図と同じ色） */
let table: Uint8ClampedArray | null = null
function valueTable(): Uint8ClampedArray {
  if (table) return table
  table = new Uint8ClampedArray(3 * 256)
  for (let k = 0; k < 256; k++) {
    const c = rasterColor(1, k / 255, NaN, { valueStyle: 'smooth', channel: 0, range: [0, 1], range2: [0, 1], mono: false, shade: false })
    for (let j = 0; j < 3; j++) table[3 * k + j] = 255 * srgb(c[j])
  }
  return table
}

/** 位相の色（色相の輪。−π と π は同じ色）: 0 は赤、90° は黄緑、180° は水色、−90° は紫 */
export function phaseColor(angle: number): Rgb {
  const h = (((angle / (2 * Math.PI)) % 1) + 1) % 1
  return [0, 2, 1].map((k) => 0.5 + 0.42 * Math.cos(2 * Math.PI * (h + (k === 0 ? 0 : k === 2 ? -1 / 3 : 1 / 3)))) as unknown as Rgb
}

/** 図 1 枚を、画像（上の行から）の画素に。fade は、同じ大きさの図の値（範囲の下の端で背景、真ん中から上は元の色） */
export function paint(scene: SceneData, image: SceneImage, out: Uint8ClampedArray, background: Rgb, fade?: SceneImage): void {
  const { w, h, range } = image
  const data = part(scene, image)
  const pale = fade && part(scene, fade)
  const colors = valueTable()
  const back = background.map((c) => 255 * c)
  for (let j = 0; j < h; j++) {
    for (let i = 0; i < w; i++) {
      const k = (h - 1 - j) * w + i
      const o = 4 * (j * w + i)
      out[o + 3] = 255
      if (!Number.isFinite(data[k])) {
        for (let c = 0; c < 3; c++) out[o + c] = back[c]
      } else if (pale) {
        const t = Math.min(1, Math.max(0, (pale[k] - fade.range[0]) / (0.5 * (fade.range[1] - fade.range[0]))))
        const hue = phaseColor(data[k])
        for (let c = 0; c < 3; c++) out[o + c] = back[c] + (255 * hue[c] - back[c]) * t
      } else {
        const t = Math.round(255 * Math.min(1, Math.max(0, (data[k] - range[0]) / (range[1] - range[0]))))
        for (let c = 0; c < 3; c++) out[o + c] = colors[3 * t + c]
      }
    }
  }
}

/** 図の座標 (x, y) のマスの値と、マスの真ん中。外なら null */
export function valueAt(scene: SceneData, image: SceneImage, x: number, y: number): { value: number; at: [number, number] } | null {
  const [x0, x1, y0, y1] = image.rect
  const i = Math.floor(((x - x0) / (x1 - x0)) * image.w)
  const j = Math.floor(((y - y0) / (y1 - y0)) * image.h)
  if (i < 0 || j < 0 || i >= image.w || j >= image.h) return null
  return { value: part(scene, image)[j * image.w + i], at: [x0 + ((i + 0.5) * (x1 - x0)) / image.w, y0 + ((j + 0.5) * (y1 - y0)) / image.h] }
}
