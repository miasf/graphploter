/**
 * フラクタルの色の付け方（文書 3 docs/plan-fractal-hyperbolic.md の F8）。全部のフラクタルの行（脱出時間・ニュートン法・収束・F5 の点の群）で共通の部品。
 *
 * 色は 2 段で付ける（2.2 と同じ分け方: 計算は数を、色は画面が）:
 * 1. 画素ごとの「記録」vec4(領域, a, b, c)。GLSL の fRecord（下の FRACTAL_PAINT）が作る。基準の実装は計算エンジンの escape_colors・newton_colors（core/src/fractal.rs の F8）
 *    - 領域 0 外側（脱出・発散）: (0, ν, v, 0)。v は外側の塗り方の値（罠の距離・縞の平均・偏角の 2 色の 0/1）。ニュートン法・収束では発散した回数 k
 *    - 領域 1 内側: (1, −1, w, 0)。w は内側の塗り方の値（|z_N|・arg z_N・周期 p）。ニュートン法・収束では、ほかの吸引的な軌道に着いた点（w = 周期 p）
 *    - 領域 2 根・収束先に着いた点: (2, ν, 番号, ν₁)。ν は F3 の 2 次の収束のなめらかな回数、ν₁ は 1 次の収束でも続く回数
 *    - 領域 3 決まらない点（周期が見つからない・着かない）
 * 2. 記録 → 色: 領域ごとの配色の表（256 色 × 4 行の浮動小数点数のテクスチャ uPalTex。線形の色）と写し方（周期・ずれ・逆・端で止める・対数・段・輪郭）。
 *    配色・写し方を変えても GLSL を作り直さない（テクスチャと uniform だけ）。作り直すのは「広げた塗り方（#define F_PAINT）」の入り切りだけ
 *
 * 配色の表の行: 0 = 外側（脱出時間の主の配色。ニュートン法・収束では発散）、1 = 内側（ニュートン法・収束ではほかの軌道）、
 * 2 = 根・収束先（ニュートン法・収束の主の配色）、3 = 決まらない点（単色）。
 * この写し方は GLSL（fShade）と TS（shadeRecord。tools/gpu-f8 の検査が使う）で同じ式にする
 */
import * as THREE from 'three'

import type { FractalOptions, PaletteSpec, PaletteStop } from './types.ts'

// ---- 用意した配色（F8 の 7） ----

/** 配色の種類: 大きさ（明るさが一方向に変わる）・正負（真ん中が中間の色）・一周（両端がつながる）・多色 */
export type PaletteKind = 'size' | 'sign' | 'cycle' | 'many'
export const PALETTE_KINDS: { kind: PaletteKind; name: string; hint: string }[] = [
  { kind: 'size', name: '大きさ', hint: '明るさが一方向に変わる。大小の順が、白黒の印刷や色の見え方の違いによらず読める' },
  { kind: 'sign', name: '正負', hint: '真ん中が中間の色。0 を真ん中に置くと、正と負・0 からの離れ方が読める' },
  { kind: 'cycle', name: '一周', hint: '両端が同じ色。角度のように、一周して元に戻る値に' },
  { kind: 'many', name: '多色', hint: '細かい違いを見分けやすい。大小の順は帯の数字で読む' },
]
/** 等間隔の色の止まり */
const even = (...c: string[]): PaletteStop[] => c.map((v, k) => [k / (c.length - 1), v])

export interface PalettePreset {
  id: string
  name: string
  /** 何を読む配色か（並べる欄。無ければ「多色」） */
  kind?: PaletteKind
  /** 色の止まり（位置 0〜1・sRGB の色）。色相の環は式で作る（今までの色と同じ） */
  stops: PaletteStop[]
}

/** 色相の環（今まで。複素数の色分けと同じ作り方: 0 で赤、1/3 で緑、2/3 で青。白を 15 % 混ぜる）。値は線形の色 */
export function hueRing(t: number): [number, number, number] {
  const f = (o: number) => {
    const m = (((t * 6 + o) % 6) + 6) % 6
    const c = Math.min(1, Math.max(0, Math.abs(m - 3) - 1))
    return 0.15 + 0.85 * c
  }
  return [f(0), f(4), f(2)]
}

/** 用意した配色（色見本の帯で選ぶ。名前の一覧にはしない） */
export const PALETTE_PRESETS: PalettePreset[] = [
  // 色相の環の止まり（自分で作るときの出発点。表は hueRing の式で作る）
  { id: 'hue', name: '色相の環', kind: 'cycle', stops: [[0, '#ff6060'], [1 / 6, '#ffff60'], [2 / 6, '#60ff60'], [3 / 6, '#60ffff'], [4 / 6, '#6060ff'], [5 / 6, '#ff60ff'], [1, '#ff6060']] },
  // 紺 → 青 → 白 → 橙 → 黒 → 紺（循環する）。2D の脱出時間の図の既定（2026-12-11 に利用者が決めた）: 遠くの点（ν が小さい）は紺のなめらかな濃淡、縁は明るい白と橙（青・白・橙の位置を後ろに寄せ、R = 256 の遠くの点（t ≈ 0.1〜0.15）が青でなく紺になるように）
  { id: 'classic', name: '紺と橙', kind: 'cycle', stops: [[0, '#000764'], [0.3, '#206bcb'], [0.5, '#edffff'], [0.7, '#ffaa00'], [0.88, '#000200'], [1, '#000764']] },
  // Nova の図（108hassium「ニュートンフラクタルと仲間たち」）の銀世界のような塗り
  { id: 'paleblue', name: '淡い青', stops: [[0, '#1f3366'], [1 / 3, '#5aa8e0'], [2 / 3, '#ffffff'], [1, '#f4f7a8']] },
  { id: 'fire', name: '炎', kind: 'size', stops: [[0, '#000000'], [0.25, '#8b0a00'], [0.5, '#e8400a'], [0.7, '#ffa01c'], [0.87, '#ffe85a'], [1, '#ffffff']] },
  { id: 'sea', name: '海', kind: 'size', stops: [[0, '#06163a'], [0.3, '#0b4f8a'], [0.6, '#1aa39a'], [0.82, '#94e0cc'], [1, '#ffffff']] },
  { id: 'forest', name: '森', kind: 'size', stops: [[0, '#0b2e13'], [0.35, '#2f6b2a'], [0.7, '#86ba3c'], [1, '#f3f1ab']] },
  { id: 'sunset', name: '夕焼け', kind: 'size', stops: [[0, '#2d0b4e'], [0.3, '#8a1d5c'], [0.55, '#d7302a'], [0.78, '#f5871f'], [1, '#fde9a0']] },
  { id: 'metal', name: '金属', stops: [[0, '#050505'], [0.35, '#6b7078'], [0.65, '#f4f6f8'], [1, '#8a9098']] },
  { id: 'neon', name: 'ネオン', kind: 'cycle', stops: [[0, '#07020f'], [0.25, '#9d2bff'], [0.5, '#1de9ff'], [0.75, '#ff3fa4'], [1, '#07020f']] },
  { id: 'pastel', name: 'パステル', kind: 'cycle', stops: [[0, '#ffc8d6'], [1 / 6, '#ffe2b4'], [2 / 6, '#fff6c2'], [3 / 6, '#c6f0c6'], [4 / 6, '#bde4ff'], [5 / 6, '#e2cbff'], [1, '#ffc8d6']] },
  { id: 'gray', name: '白黒', kind: 'size', stops: [[0, '#000000'], [1, '#ffffff']] },
  { id: 'rainbow', name: '虹', stops: [[0, '#e40303'], [0.2, '#ff8c00'], [0.4, '#ffed00'], [0.6, '#008026'], [0.8, '#24408e'], [1, '#732982']] },
  // 知覚の均一な配色（明るさが単調に増える。色覚の多様性に配慮）
  { id: 'viridis', name: 'viridis', kind: 'size', stops: [[0, '#440154'], [1 / 9, '#482878'], [2 / 9, '#3e4989'], [3 / 9, '#31688e'], [4 / 9, '#26828e'], [5 / 9, '#1f9e89'], [6 / 9, '#35b779'], [7 / 9, '#6ece58'], [8 / 9, '#b5de2b'], [1, '#fde725']] },
  { id: 'magma', name: 'magma', kind: 'size', stops: [[0, '#000004'], [1 / 9, '#180f3d'], [2 / 9, '#440f76'], [3 / 9, '#721f81'], [4 / 9, '#9e2f7f'], [5 / 9, '#cd4071'], [6 / 9, '#f1605d'], [7 / 9, '#fd9668'], [8 / 9, '#feca8d'], [1, '#fcfdbf']] },
  { id: 'inferno', name: 'inferno', kind: 'size', stops: even('#000004', '#1b0c41', '#4a0c6b', '#781c6d', '#a52c60', '#cf4446', '#ed6925', '#fb9b06', '#f7d13d', '#fcffa4') },
  { id: 'plasma', name: 'plasma', kind: 'size', stops: even('#0d0887', '#46039f', '#7201a8', '#9c179e', '#bd3786', '#d8576b', '#ed7953', '#fb9f3a', '#fdca26', '#f0f921') },
  { id: 'cividis', name: 'cividis（青と黄だけ）', kind: 'size', stops: even('#00224e', '#123570', '#3b496c', '#575d6d', '#707173', '#8a8678', '#a59c74', '#c3b369', '#e1cc55', '#fee838') },
  { id: 'blues', name: '青の濃淡', kind: 'size', stops: even('#f7fbff', '#deebf7', '#c6dbef', '#9ecae1', '#6baed6', '#4292c6', '#2171b5', '#08519c', '#08306b') },
  { id: 'greens', name: '緑の濃淡', kind: 'size', stops: even('#f7fcf5', '#e5f5e0', '#c7e9c0', '#a1d99b', '#74c476', '#41ab5d', '#238b45', '#006d2c', '#00441b') },
  { id: 'oranges', name: '橙の濃淡', kind: 'size', stops: even('#fff5eb', '#fee6ce', '#fdd0a2', '#fdae6b', '#fd8d3c', '#f16913', '#d94801', '#a63603', '#7f2704') },
  { id: 'bluered', name: '青・白・赤', kind: 'sign', stops: even('#1b306b', '#276ac3', '#80c1ef', '#f8f6f0', '#fbb47a', '#e15236', '#880e26') },
  { id: 'purpleorange', name: '紫・白・橙', kind: 'sign', stops: even('#2d004b', '#542788', '#8073ac', '#b2abd2', '#d8daeb', '#f7f7f7', '#fee0b6', '#fdb863', '#e08214', '#b35806', '#7f3b08') },
  { id: 'tealbrown', name: '緑青・白・茶', kind: 'sign', stops: even('#003c30', '#01665e', '#35978f', '#80cdc1', '#c7eae5', '#f5f5f5', '#f6e8c3', '#dfc27d', '#bf812d', '#8c510a', '#543005') },
  { id: 'greenpurple', name: '緑・白・紫', kind: 'sign', stops: even('#00441b', '#1b7837', '#5aae61', '#a6dba0', '#d9f0d3', '#f7f7f7', '#e7d4e8', '#c2a5cf', '#9970ab', '#762a83', '#40004b') },
  { id: 'bluedarkred', name: '青・黒・赤', kind: 'sign', stops: even('#9ecbff', '#3f86e0', '#1d4a94', '#101014', '#8f2a24', '#e0523f', '#ffc0a8') },
  { id: 'twilight', name: '薄明', kind: 'cycle', stops: even('#e2d9e2', '#9ebbc9', '#6785be', '#5e43a5', '#2f1436', '#8e2c50', '#c0755e', '#d6bdab', '#e2d9e2') },
  { id: 'turbo', name: 'turbo', kind: 'many', stops: even('#30123b', '#4662d7', '#36aaf9', '#1ae4b6', '#72fe5e', '#c8ef34', '#faba39', '#f66b19', '#ca2a04', '#7a0403') },
]

const PRESET_BY_ID = new Map(PALETTE_PRESETS.map((p) => [p.id, p]))

const HEX = /^#[0-9a-fA-F]{6}$/
const num = (v: unknown): v is number => typeof v === 'number' && Number.isFinite(v)

/** 色の止まりの並びを、使える形にそろえる（位置は 0〜1 に寄せて並べ替え、色は #rrggbb。2 個未満なら undefined。数の上限は置かない） */
export function paletteStops(v: unknown): PaletteStop[] | undefined {
  if (!Array.isArray(v)) return undefined
  const out: PaletteStop[] = []
  for (const s of v) {
    if (Array.isArray(s) && s.length === 2 && num(s[0]) && typeof s[1] === 'string' && HEX.test(s[1])) out.push([Math.min(1, Math.max(0, s[0])), s[1].toLowerCase()])
  }
  out.sort((a, b) => a[0] - b[0])
  return out.length >= 2 ? out : undefined
}

/** 保存データの配色（用意した配色の名前か、自分で作った配色の中身）。使えなければ undefined */
export function savedPalette(v: unknown): PaletteSpec | undefined {
  if (typeof v === 'string') return PRESET_BY_ID.has(v) ? v : undefined
  if (!v || typeof v !== 'object') return undefined
  const o = v as { name?: unknown; stops?: unknown }
  const stops = paletteStops(o.stops)
  if (!stops) return undefined
  return typeof o.name === 'string' && o.name.trim() ? { name: o.name.trim().slice(0, 40), stops } : { stops }
}

/** 配色の止まり（用意した配色は表の止まり） */
export function specStops(spec: PaletteSpec): PaletteStop[] {
  if (typeof spec === 'string') return (PRESET_BY_ID.get(spec) ?? PALETTE_PRESETS[0]).stops
  return spec.stops
}

/** 配色の名前（色見本の札・画面の読み上げ） */
export function specName(spec: PaletteSpec): string {
  if (typeof spec === 'string') return PRESET_BY_ID.get(spec)?.name ?? spec
  return spec.name ?? '自分の配色'
}

/** 2 つの配色が同じか */
export function sameSpec(a: PaletteSpec | undefined, b: PaletteSpec | undefined): boolean {
  if (a === undefined || b === undefined) return a === b
  if (typeof a === 'string' || typeof b === 'string') return a === b
  return JSON.stringify(a.stops) === JSON.stringify(b.stops)
}

/** 色見本の帯の CSS（linear-gradient） */
export function specGradient(spec: PaletteSpec): string {
  if (spec === 'hue') {
    const parts = Array.from({ length: 13 }, (_, k) => {
      const c = hueRing(k / 12).map(linearToSrgb)
      return `rgb(${c.map((v) => Math.round(v * 255)).join(',')}) ${((k / 12) * 100).toFixed(1)}%`
    })
    return `linear-gradient(to right, ${parts.join(', ')})`
  }
  return `linear-gradient(to right, ${specStops(spec).map(([p, c]) => `${c} ${(p * 100).toFixed(1)}%`).join(', ')})`
}

// ---- 色の変換（three.js の色の管理と同じ式） ----

/** sRGB（0〜1）→ 線形 */
export function srgbToLinear(c: number): number {
  return c < 0.04045 ? c * 0.0773993808 : Math.pow(c * 0.9478672986 + 0.0521327014, 2.4)
}

/** 線形 → sRGB（0〜1。three.js の sRGBTransferOETF と同じ） */
export function linearToSrgb(c: number): number {
  return c <= 0.0031308 ? c * 12.92 : Math.pow(c, 0.41666) * 1.055 - 0.055
}

function hexRgb(hex: string): [number, number, number] {
  const n = parseInt(hex.slice(1), 16)
  return [((n >> 16) & 255) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255]
}

/** 止まりの間を sRGB で直線につないだ色（t は 0〜1。止まりの外は端の色） */
export function stopsColor(stops: PaletteStop[], t: number): [number, number, number] {
  if (t <= stops[0][0]) return hexRgb(stops[0][1])
  for (let k = 1; k < stops.length; k++) {
    const [p1, c1] = stops[k]
    if (t <= p1) {
      const [p0, c0] = stops[k - 1]
      const f = p1 > p0 ? (t - p0) / (p1 - p0) : 1
      const a = hexRgb(c0)
      const b = hexRgb(c1)
      return [a[0] + f * (b[0] - a[0]), a[1] + f * (b[1] - a[1]), a[2] + f * (b[2] - a[2])]
    }
  }
  return hexRgb(stops[stops.length - 1][1])
}

// ---- 配色の表（256 色 × 4 行。線形の RGBA の 32 ビットの浮動小数点数） ----

export const LUT_SIZE = 256
export const LUT_ROWS = 4

/** 1 行の中身: 配色（用意した名前・自分で作った止まり）か単色（#rrggbb） */
export type LutFill = { spec: PaletteSpec } | { solid: string }

/** 表の 1 行を書く（行 row の 256 色。entry i は t = i / 255 の色） */
function writeRow(data: Float32Array, row: number, fill: LutFill) {
  for (let i = 0; i < LUT_SIZE; i++) {
    const t = i / (LUT_SIZE - 1)
    let rgb: [number, number, number]
    if ('solid' in fill) rgb = hexRgb(HEX.test(fill.solid) ? fill.solid : '#000000').map(srgbToLinear) as [number, number, number]
    else if (fill.spec === 'hue') rgb = hueRing(t)
    else rgb = stopsColor(specStops(fill.spec), t).map(srgbToLinear) as [number, number, number]
    const o = (row * LUT_SIZE + i) * 4
    data[o] = rgb[0]
    data[o + 1] = rgb[1]
    data[o + 2] = rgb[2]
    data[o + 3] = 1
  }
}

/** 配色の n 色（t = i/(n − 1) の色。線形） */
export function specColors(spec: PaletteSpec, n: number): [number, number, number][] {
  const stops = specStops(spec)
  return Array.from({ length: n }, (_, i) => (spec === 'hue' ? hueRing(i / (n - 1)) : (stopsColor(stops, i / (n - 1)).map(srgbToLinear) as [number, number, number])))
}

/** 図の種類（色の行の既定が違う） */
export type PaintKind = 'escape' | 'newton'

/**
 * 2D の脱出時間の図（fractalMaterial.ts）の既定の配色（2026-12-11 に利用者が決めた。前は色相の環で、マンデルブロ集合の外側がほぼ黄色の 1 色だった）。
 * 3D のフラクタル・敷き詰め・IFS・点の群・ニュートン法の図の既定は色相の環のまま
 */
export const ESCAPE_PALETTE: PaletteSpec = 'classic'

/** 4 行の中身（F8 の 7 の「領域ごとに別の配色」。無い項目は既定。main0 は配色を指定していないときの主の配色） */
export function lutFills(o: FractalOptions | undefined, kind: PaintKind, main0: PaletteSpec = 'hue'): [LutFill, LutFill, LutFill, LutFill] {
  const inside = typeof o?.inside === 'string' && HEX.test(o.inside) ? o.inside.toLowerCase() : '#000000'
  const main = savedPalette(o?.palette) ?? main0
  const inner = savedPalette(o?.insidePalette)
  if (kind === 'escape') {
    const inFill: LutFill = paintInner(o) ? { spec: inner ?? main } : { solid: inside }
    return [{ spec: main }, inFill, { spec: main }, { solid: inside }]
  }
  return [{ spec: savedPalette(o?.divergePalette) ?? 'rainbow' }, { spec: inner ?? 'gray' }, { spec: main }, { solid: inside }]
}

/** 配色の表の中身（4 行） */
export function lutData(o: FractalOptions | undefined, kind: PaintKind, main0: PaletteSpec = 'hue'): Float32Array {
  const data = new Float32Array(LUT_SIZE * LUT_ROWS * 4)
  lutFills(o, kind, main0).forEach((f, row) => writeRow(data, row, f))
  return data
}

/** 配色の表のテクスチャ（補間しない。材質が texelFetch で 2 つを読んでつなぐ） */
export function lutTexture(data: Float32Array): THREE.DataTexture {
  const tex = new THREE.DataTexture(data, LUT_SIZE, LUT_ROWS, THREE.RGBAFormat, THREE.FloatType)
  tex.minFilter = THREE.NearestFilter
  tex.magFilter = THREE.NearestFilter
  tex.generateMipmaps = false
  tex.needsUpdate = true
  return tex
}

// ---- 塗り方と写し方（uniform の値） ----

const OUTER = { rgb: 1, trap: 2, stripe: 3, binary: 4 } as const
const INNER = { modulus: 1, arg: 2, period: 3 } as const
const TRAP = { real: 1, imag: 2, cross: 3 } as const

/** 既定: RGB の周期の倍率（記事の cr(k)・cr(2k)・cr(3k)）・罠の帯の数（距離 1 あたり）・縞の密度 s */
export const PAINT_DEFAULTS = { rgb: [1, 2, 3] as [number, number, number], bands: 4, stripe: 5, outline: 0 } as const

/** 内側を値で塗るか（脱出時間で、内側の塗り方が単色でない） */
export function paintInner(o: FractalOptions | undefined): boolean {
  return !!o?.inner && o.inner in INNER
}

/** 広げた塗り方（#define F_PAINT。反復のループで罠・縞・最後の点・周期・1 次の収束の回数を数える）が要るか。要らなければ今までのループ */
export function needsPaint(o: FractalOptions | undefined, kind: PaintKind): boolean {
  if (kind === 'escape') return o?.outer === 'trap' || o?.outer === 'stripe' || o?.outer === 'binary' || paintInner(o)
  return o?.speed === true || o?.regions === true || (num(o?.outline) && o.outline > 0)
}

/** uniform に入れる塗り方・写し方の値（GLSL の fShade と TS の shadeRecord で同じものを読む） */
export interface PaintLook {
  outer: number
  inner: number
  speed: number
  regions: number
  /** 1 逆・2 端で止める・4 対数 */
  bits: number
  period: number
  shift: number
  steps: number
  outline: number
  fade: number
  rgb: [number, number, number]
  trapShape: number
  trapPoint: [number, number]
  bands: number
  stripe: number
}

/** ⚙ の値（と計算エンジンが返した罠の点の既定 trap0）を uniform の値にする。使えない値は既定。周期・段の数・帯の数などに上限は置かない */
export function paintLook(o: FractalOptions | undefined, trap0?: [number, number]): PaintLook {
  const pos = (v: unknown, d: number) => (num(v) && v > 0 ? v : d)
  const rgb = Array.isArray(o?.rgb) && o.rgb.length === 3 && o.rgb.every((v) => num(v) && v > 0) ? (o.rgb.slice() as [number, number, number]) : ([...PAINT_DEFAULTS.rgb] as [number, number, number])
  const tp = Array.isArray(o?.trapPoint) && o.trapPoint.length === 2 && o.trapPoint.every(num) ? (o.trapPoint as [number, number]) : (trap0 ?? [0, 0])
  return {
    outer: o?.outer && o.outer in OUTER ? OUTER[o.outer] : 0,
    inner: o?.inner && o.inner in INNER ? INNER[o.inner] : 0,
    speed: o?.speed === true ? 1 : 0,
    regions: o?.regions === true ? 1 : 0,
    bits: (o?.reverse ? 1 : 0) | (o?.clamp ? 2 : 0) | (o?.log ? 4 : 0),
    period: pos(o?.period, 32),
    shift: num(o?.shift) ? o.shift - Math.floor(o.shift) : 0,
    steps: num(o?.steps) && o.steps >= 1 ? Math.round(o.steps) : 0,
    outline: num(o?.outline) ? Math.min(1, Math.max(0, o.outline)) : 0,
    fade: pos(o?.fade, 8),
    rgb,
    trapShape: o?.trap && o.trap in TRAP ? TRAP[o.trap] : 0,
    trapPoint: [tp[0], tp[1]],
    bands: pos(o?.bands, PAINT_DEFAULTS.bands),
    stripe: num(o?.stripe) ? o.stripe : PAINT_DEFAULTS.stripe,
  }
}

/** 材質の色の uniform（fractalMaterial.ts の FractalUniforms・iterateMaterial.ts の IterateUniforms が持つ） */
export interface PaintUniforms {
  [k: string]: THREE.IUniform
  uPalTex: { value: THREE.DataTexture | null }
  uOuter: { value: number }
  uInner: { value: number }
  uSpeed: { value: number }
  uRegions: { value: number }
  uMapBits: { value: number }
  uLevels: { value: number }
  uOutline: { value: number }
  uRgb: { value: THREE.Vector3 }
  uTrapShape: { value: number }
  uTrapPoint: { value: THREE.Vector2 }
  uBands: { value: number }
  uStripe: { value: number }
}

/** 色の uniform の初めの値（配色の表は既定の main0（ふつうは色相の環。2D の脱出時間の図は紺と橙）。withTable が偽なら表を作らない（ジュリア集合の小窓は元の行の表を写す）） */
export function paintUniforms(kind: PaintKind, withTable = true, main0: PaletteSpec = 'hue'): PaintUniforms {
  return {
    uPalTex: { value: withTable ? lutTexture(lutData(undefined, kind, main0)) : null },
    uOuter: { value: 0 },
    uInner: { value: 0 },
    uSpeed: { value: 0 },
    uRegions: { value: 0 },
    uMapBits: { value: 0 },
    uLevels: { value: 0 },
    uOutline: { value: 0 },
    uRgb: { value: new THREE.Vector3(1, 2, 3) },
    uTrapShape: { value: 0 },
    uTrapPoint: { value: new THREE.Vector2() },
    uBands: { value: PAINT_DEFAULTS.bands },
    uStripe: { value: PAINT_DEFAULTS.stripe },
  }
}

/** ⚙ の値を色の uniform と配色の表に入れる（GLSL は作り直さない。表は中身が変わったときだけ書き換える） */
export function setPaintUniforms(u: PaintUniforms, o: FractalOptions | undefined, kind: PaintKind, trap0?: [number, number], main0: PaletteSpec = 'hue') {
  const l = paintLook(o, trap0)
  u.uOuter.value = l.outer
  u.uInner.value = l.inner
  u.uSpeed.value = l.speed
  u.uRegions.value = l.regions
  u.uMapBits.value = l.bits
  u.uLevels.value = l.steps
  u.uOutline.value = l.outline
  u.uRgb.value.set(...l.rgb)
  u.uTrapShape.value = l.trapShape
  u.uTrapPoint.value.set(...l.trapPoint)
  u.uBands.value = l.bands
  u.uStripe.value = l.stripe
  const data = lutData(o, kind, main0)
  const tex = u.uPalTex.value
  if (!tex) {
    u.uPalTex.value = lutTexture(data)
    return
  }
  const old = tex.image.data as Float32Array
  if (old.length === data.length && old.every((v, k) => v === data[k])) return
  old.set(data)
  tex.needsUpdate = true
}

// ---- GLSL（記録 → 色。広げた塗り方の反復のループ） ----

/**
 * 色の部品（fractalMaterial.ts の FRACTAL_FRAGMENT の頭に入る。FRACTAL_ESCAPE の後）。
 * fRecord(q) は画素の点 q の記録、fShade(e) はその色（線形）。uPeriod・uShift・uFade は FRACTAL_FRAGMENT が宣言する
 */
export const FRACTAL_PAINT = /* glsl */ `
uniform sampler2D uPalTex;
uniform int uOuter;
uniform int uInner;
uniform int uSpeed;
uniform int uRegions;
uniform int uMapBits;
uniform float uLevels;
uniform float uOutline;
uniform vec3 uRgb;
uniform int uTrapShape;
uniform vec2 uTrapPoint;
uniform float uBands;
uniform float uStripe;
uniform float uPeriod;
uniform float uShift;
uniform float uFade;

// 偏角（原点は 0。GLSL の atan(0, 0) は決まらないため）
float fArg(vec2 z) {
  return (z.x == 0.0 && z.y == 0.0) ? 0.0 : atan(z.y, z.x);
}

#if defined(F_PAINT) && !defined(F_TEXTURE)
// 罠との距離（0 点 uTrapPoint・1 実軸・2 虚軸・3 十字）
float fTrapDist(vec2 z) {
  if (uTrapShape == 1) return abs(z.y);
  if (uTrapShape == 2) return abs(z.x);
  if (uTrapShape == 3) return min(abs(z.x), abs(z.y));
  return length(z - uTrapPoint);
}
#ifndef F_NEWTON
// 脱出時間の記録（計算エンジンの escape_colors と同じ数え方）。罠・縞は z₁, z₂, … のうち脱出していない点で数える
vec4 fEscapeP(vec2 q) {
#ifdef F_JULIA
  vec2 z = q;
  vec2 qs = uJulia;
#else
  F_STATE z = F_BEGIN(q);
  vec2 qs = q;
#endif
  float r2max = uR * uR;
  float trap = 1e30;
  float ssum = 0.0;
  float slast = 0.0;
  float scount = 0.0;
  for (int n = 0; n <= 2147483646; n++) {
    float r2 = dot(z, z);
    if (r2 > r2max || isnan(r2) || isinf(r2)) {
      float fn = float(n);
      float nu = fn;
      bool ok = uDegree >= 2.0 && uR > 1.0 && !isinf(r2) && !isnan(r2);
      if (ok) nu = fn + 1.0 - log(0.5 * log(r2) / log(uR)) / log(uDegree);
      float v = 0.0;
      if (uOuter == 2) v = trap;
      else if (uOuter == 3) {
        float f = ok ? nu - fn : 1.0;
        float a = scount > 0.0 ? ssum / scount : 0.0;
        float a0 = scount > 1.0 ? (ssum - slast) / (scount - 1.0) : a;
        v = a0 + f * (a - a0);
      } else if (uOuter == 4) v = z.y >= 0.0 ? 1.0 : 0.0;
      return vec4(0.0, nu, v, 0.0);
    }
    if (n >= 1) {
      if (uOuter == 2) trap = min(trap, fTrapDist(z.xy));
      else if (uOuter == 3) {
        float t = 0.5 + 0.5 * sin(uStripe * fArg(z.xy));
        ssum += t;
        slast = t;
        scount += 1.0;
      }
    }
    if (n >= uMaxIter) break;
    z = F_NEXT(z, qs);
  }
  // 脱出しない点（z_N）。周期は 1〜64 回進めて |z_{N+p} − z_N| < 10⁻³ max(1, |z_N|) となる最小の p
  vec2 w = z.xy;
  if (uInner == 3) {
    float tol = 1e-3 * max(1.0, length(w));
    for (int p = 1; p <= 64; p++) {
      z = F_NEXT(z, qs);
      float r2 = dot(z, z);
      if (r2 > r2max || isnan(r2) || isinf(r2)) break;
      if (length(z.xy - w) < tol) return vec4(1.0, -1.0, float(p), 0.0);
    }
    return vec4(3.0, -1.0, 0.0, 0.0);
  }
  return vec4(1.0, -1.0, uInner == 1 ? length(w) : (uInner == 2 ? fArg(w) : 0.0), 0.0);
}
#else
// 1 次の収束でも続く回数 ν₁ = k − 1 + (ln d_{k−1} − ln ε) / (ln d_{k−1} − ln d_k)（[k − 1, k] に収める。引数は距離の 2 乗で、
// 10⁻¹²（距離 10⁻⁶）より小さい値はそこで止める。2 次の収束の d_k は 32 ビットでは表せない小ささになるため。計算エンジンの linear_smooth と同じ）
float fLinearNu(int k, float p2, float d2) {
  if (k == 0) return 0.0;
  float lp = 0.5 * log(max(p2, 1e-12));
  float lk = 0.5 * log(max(d2, 1e-12));
  float fk = float(k);
  float nu = lp > lk ? fk - 1.0 + (lp - log(uEps)) / (lp - lk) : fk;
  return clamp(nu, fk - 1.0, fk);
}
// ニュートン法・収束の記録（計算エンジンの newton_colors と同じ数え方）。発散の半径は 10⁶
vec4 fNewtonP(vec2 q) {
  F_STATE z = F_BEGIN(q);
  float eps2 = uEps * uEps;
  float div2 = 1e12;
  if (uSelf == 0) {
    vec2 prev = vec2(0.0);
    for (int k = 0; k <= 2147483646; k++) {
      float best = 1e38;
      int bi = -1;
      for (int r = 0; r < 16; r++) {
        if (r >= uRootCount) break;
        vec2 d = z.xy - uRoots[r];
        float d2 = dot(d, d);
        if (d2 < best) {
          best = d2;
          bi = r;
        }
      }
      if (best < eps2) {
        float fk = float(k);
        float nu = clamp(fk - log2(0.5 * log(max(best, 1e-30)) / log(uEps)), max(fk - 1.0, 0.0), fk);
        vec2 dp = prev - uRoots[bi];
        return vec4(2.0, nu, float(bi), fLinearNu(k, dot(dp, dp), best));
      }
      if (isnan(z.x) || isnan(z.y) || isinf(z.x) || isinf(z.y)) return vec4(3.0, -1.0, 0.0, 0.0);
      if (uRegions == 1 && dot(z.xy, z.xy) > div2) return vec4(0.0, float(k), 0.0, 0.0);
      prev = z.xy;
      if (k >= uMaxIter) break;
      z = F_NEXT(z, q);
    }
  } else {
    float prevStep = 1e38;
    for (int k = 0; k <= 2147483646; k++) {
      if (k >= uMaxIter) break;
      if (isnan(z.x) || isnan(z.y) || isinf(z.x) || isinf(z.y)) return vec4(3.0, -1.0, 0.0, 0.0);
      if (uRegions == 1 && dot(z.xy, z.xy) > div2) return vec4(0.0, float(k), 0.0, 0.0);
      F_STATE zn = F_NEXT(z, q);
      vec2 dz = zn.xy - z.xy;
      float s2 = dot(dz, dz);
      if (s2 < eps2) {
        float fk = float(k);
        float nu = clamp(fk - log2(0.5 * log(max(s2, 1e-30)) / log(uEps)), max(fk - 1.0, 0.0), fk);
        return vec4(2.0, nu, 0.0, fLinearNu(k, prevStep, s2));
      }
      prevStep = s2;
      z = zn;
    }
    if (isnan(z.x) || isnan(z.y) || isinf(z.x) || isinf(z.y)) return vec4(3.0, -1.0, 0.0, 0.0);
    if (uRegions == 1 && dot(z.xy, z.xy) > div2) return vec4(0.0, float(uMaxIter), 0.0, 0.0);
  }
  if (uRegions == 0) return vec4(3.0, -1.0, 0.0, 0.0);
  // N 回で収束しない点: 続く 64 回で周期を調べ、ほかの吸引的な軌道か（周期 1 で根の近くの点は、遅く近づいている途中として決まらない）
  vec2 w = z.xy;
  float tol = 1e-3 * max(1.0, length(w));
  int per = 0;
  for (int p = 1; p <= 64; p++) {
    z = F_NEXT(z, q);
    float r2 = dot(z, z);
    if (!(r2 <= div2)) break;
    if (length(z.xy - w) < tol) {
      per = p;
      break;
    }
  }
  bool nearRoot = false;
  for (int r = 0; r < 16; r++) {
    if (r >= uRootCount) break;
    if (length(w - uRoots[r]) < 1e-2 * max(1.0, length(uRoots[r]))) nearRoot = true;
  }
  bool other = per > 0 && (uSelf == 1 ? per >= 2 : (per >= 2 || !nearRoot));
  return other ? vec4(1.0, -1.0, float(per), 0.0) : vec4(3.0, -1.0, 0.0, 0.0);
}
#endif
#endif

// 画素の点 q の記録（領域, a, b, c）。予備の画像の外は (−2, …)（塗らない）
vec4 fRecord(vec2 q) {
#ifdef F_NEWTON
#if defined(F_PAINT) && !defined(F_TEXTURE)
  return fNewtonP(q);
#else
  vec3 e = fNewton(q);
  if (e.x < -1.5) return vec4(-2.0);
  return e.x < 0.0 ? vec4(3.0, -1.0, 0.0, 0.0) : vec4(2.0, e.z, e.x, e.z);
#endif
#else
#if defined(F_PAINT) && !defined(F_TEXTURE)
  return fEscapeP(q);
#elif defined(F_TEXTURE)
  vec3 s = fSampleEscape(q);
  if (s.x < -1.5) return vec4(-2.0);
  if (s.x >= 0.0) return vec4(0.0, s.x, 0.0, 0.0);
  if (s.x == -1.0 && uHasFinal && (uInner == 1 || uInner == 2))
    return vec4(1.0, -1.0, uInner == 1 ? length(s.yz) : fArg(s.yz), 1.0);
  return vec4(1.0, -1.0, 0.0, 0.0);
#else
  vec2 e = fEscape(q);
  if (e.x < -1.5) return vec4(-2.0);
  return e.x < 0.0 ? vec4(1.0, -1.0, 0.0, 0.0) : vec4(0.0, e.y, 0.0, 0.0);
#endif
#endif
}

// 配色の表の行 row の t（0〜1）の色（隣り合う 2 色を線形の色でつなぐ）
vec3 fLut(int row, float t) {
  float x = clamp(t, 0.0, 1.0) * 255.0;
  float i = min(floor(x), 254.0);
  vec3 a = texelFetch(uPalTex, ivec2(int(i), row), 0).rgb;
  vec3 b = texelFetch(uPalTex, ivec2(int(i) + 1, row), 0).rgb;
  return mix(a, b, x - i);
}

// 回数の値 → 配色の位置の元（周期で割る。対数の目盛りなら ln(1 + ν) / ln(1 + 周期)）にずれを足す
float fCountT(float nu) {
  float x = (uMapBits & 4) != 0 ? log(1.0 + max(nu, 0.0)) / log(1.0 + uPeriod) : nu / uPeriod;
  return x + uShift;
}

// 回数・距離の写し方: 繰り返し（小数部）か端で止める、段（段の数）、逆
float fWrap(float t) {
  bool stop = (uMapBits & 2) != 0;
  t = stop ? clamp(t, 0.0, 1.0) : t - floor(t);
  if (uLevels >= 1.0) t = stop ? (uLevels >= 2.0 ? min(floor(t * uLevels), uLevels - 1.0) / (uLevels - 1.0) : 0.0) : floor(t * uLevels) / uLevels;
  return (uMapBits & 1) != 0 ? 1.0 - t : t;
}

// 0〜1 の値（縞・偏角・周期・根の色相）の写し方: 小数部と逆
float fUnit(float t) {
  t = t - floor(t);
  return (uMapBits & 1) != 0 ? 1.0 - t : t;
}

// 段の輪郭（回数 ν の整数の所を暗くする。1 なら暗くしない）
float fEdge(float nu) {
  if (uOutline <= 0.0) return 1.0;
  float f = nu - floor(nu);
  return 1.0 - uOutline * (1.0 - smoothstep(0.0, 0.08, min(f, 1.0 - f)));
}

vec3 fSrgbToLinear(vec3 c) {
  return mix(c * 0.0773993808, pow(c * 0.9478672986 + 0.0521327014, vec3(2.4)), step(0.04045, c));
}

// 記録の色（線形）
vec3 fShade(vec4 e) {
  int region = int(e.x + 0.5);
#ifdef F_PAINT
  int outer = uOuter;
  int inner = uInner;
#else
  int outer = uOuter == 1 ? 1 : 0;
  // テクスチャから復元した内側の記録のみ w = 1（最終値あり）。
  int inner = e.w == 1.0 ? uInner : 0;
#endif
  if (region == 0) {
#ifdef F_NEWTON
    return fLut(0, fWrap(fCountT(e.y))) * fEdge(e.y);
#else
    if (outer == 1) {
      // RGB の周期（3 つの成分に別の周期。記事の cr(t) = (t mod 256)(256 − t mod 256) / 65 の形を 0〜1 にしたもの）
      vec3 u = fCountT(e.y) * uRgb - uShift * (uRgb - 1.0);
      u = u - floor(u);
      return fSrgbToLinear(4.0 * u * (1.0 - u)) * fEdge(e.y);
    }
    if (outer == 2) return fLut(0, fWrap(e.z * uBands + uShift));
    if (outer == 3) return fLut(0, fUnit(e.z + uShift));
    if (outer == 4) return fLut(0, fUnit(e.z * 0.5 + 0.25 + uShift));
    return fLut(0, fWrap(fCountT(e.y))) * fEdge(e.y);
#endif
  }
  if (region == 1) {
#ifdef F_NEWTON
    return fLut(1, fUnit(0.381966 * e.z + uShift));
#else
    // 単色と最終値がない画素には内側の色の行を使う。
    if (inner == 0) return fLut(3, 0.0);
    float t = 0.0;
    if (inner == 1) t = e.z * 0.5;
    else if (inner == 2) t = e.z / 6.28318530718 + 0.5;
    else if (inner == 3) t = 0.381966 * e.z;
    return fLut(1, fUnit(t + uShift));
#endif
  }
  if (region == 2) {
#ifdef F_NEWTON
    if (uSpeed == 1) return fLut(2, fWrap(fCountT(e.w))) * fEdge(e.w);
    return fLut(2, fUnit(uRootHue[int(e.z + 0.5)] + uShift)) * (0.25 + 0.75 * exp2(-e.y / uFade)) * fEdge(e.w);
#else
    return fLut(2, 0.0);
#endif
  }
  return fLut(3, 0.0);
}
`

// ---- TS の写し方（GLSL の fShade と同じ式。tools/gpu-f8 の検査とテストが使う） ----

const fract = (t: number) => t - Math.floor(t)

function lutAt(data: Float32Array, row: number, t: number): [number, number, number] {
  const x = Math.min(1, Math.max(0, t)) * 255
  const i = Math.min(Math.floor(x), 254)
  const f = x - i
  const a = (row * LUT_SIZE + i) * 4
  const b = a + 4
  return [data[a] + f * (data[b] - data[a]), data[a + 1] + f * (data[b + 1] - data[a + 1]), data[a + 2] + f * (data[b + 2] - data[a + 2])]
}

function countT(l: PaintLook, nu: number): number {
  return ((l.bits & 4) !== 0 ? Math.log(1 + Math.max(nu, 0)) / Math.log(1 + l.period) : nu / l.period) + l.shift
}

function wrapT(l: PaintLook, t: number): number {
  const stop = (l.bits & 2) !== 0
  t = stop ? Math.min(1, Math.max(0, t)) : fract(t)
  if (l.steps >= 1) t = stop ? (l.steps >= 2 ? Math.min(Math.floor(t * l.steps), l.steps - 1) / (l.steps - 1) : 0) : Math.floor(t * l.steps) / l.steps
  return (l.bits & 1) !== 0 ? 1 - t : t
}

function unitT(l: PaintLook, t: number): number {
  t = fract(t)
  return (l.bits & 1) !== 0 ? 1 - t : t
}

function edge(l: PaintLook, nu: number): number {
  if (l.outline <= 0) return 1
  const f = fract(nu)
  const d = Math.min(f, 1 - f)
  const x = Math.min(1, Math.max(0, d / 0.08))
  return 1 - l.outline * (1 - x * x * (3 - 2 * x))
}

const scale = (c: [number, number, number], s: number): [number, number, number] => [c[0] * s, c[1] * s, c[2] * s]

/**
 * 記録 → 色（線形。GLSL の fShade と同じ）。newton はニュートン法・収束の図、paint は広げた塗り方の材質か、hues は根ごとの色相
 */
export function shadeRecord(e: ArrayLike<number>, l: PaintLook, data: Float32Array, newton: boolean, paint: boolean, hues: number[] = []): [number, number, number] {
  const region = Math.floor(e[0] + 0.5)
  const outer = paint ? l.outer : l.outer === 1 ? 1 : 0
  const inner = paint || e[3] === 1 ? l.inner : 0
  if (region === 0) {
    if (newton) return scale(lutAt(data, 0, wrapT(l, countT(l, e[1]))), edge(l, e[1]))
    if (outer === 1) {
      const base = countT(l, e[1])
      const c = l.rgb.map((m) => {
        const u = fract(base * m - l.shift * (m - 1))
        return srgbToLinear(4 * u * (1 - u))
      }) as [number, number, number]
      return scale(c, edge(l, e[1]))
    }
    if (outer === 2) return lutAt(data, 0, wrapT(l, e[2] * l.bands + l.shift))
    if (outer === 3) return lutAt(data, 0, unitT(l, e[2] + l.shift))
    if (outer === 4) return lutAt(data, 0, unitT(l, e[2] * 0.5 + 0.25 + l.shift))
    return scale(lutAt(data, 0, wrapT(l, countT(l, e[1]))), edge(l, e[1]))
  }
  if (region === 1) {
    if (newton) return lutAt(data, 1, unitT(l, 0.381966 * e[2] + l.shift))
    if (inner === 0) return lutAt(data, 3, 0)
    const t = inner === 1 ? e[2] * 0.5 : inner === 2 ? e[2] / 6.28318530718 + 0.5 : inner === 3 ? 0.381966 * e[2] : 0
    return lutAt(data, 1, unitT(l, t + l.shift))
  }
  if (region === 2) {
    if (!newton) return lutAt(data, 2, 0)
    if (l.speed === 1) return scale(lutAt(data, 2, wrapT(l, countT(l, e[3]))), edge(l, e[3]))
    const h = hues[Math.floor(e[2] + 0.5)] ?? 0
    return scale(lutAt(data, 2, unitT(l, h + l.shift)), (0.25 + 0.75 * Math.pow(2, -e[1] / l.fade)) * edge(l, e[3]))
  }
  return lutAt(data, 3, 0)
}

// ---- IFS の点の色（文書 3 の F8。計算エンジンの ifs_shades の色の位置 0〜1 を主の配色に写す） ----

/**
 * IFS の点ごとの色（sRGB の 0〜1 を 3 つずつ）。色の位置 s（写像の番号の並び）を主の配色（無ければ色相の環）の表で読み、
 * 向きを逆にするなら 1 − s。点の群（F5）と同じ配色の表を使う
 */
export function pointColors(shade: ArrayLike<number>, o: FractalOptions | undefined): Float32Array {
  const data = lutData(o, 'escape')
  const out = new Float32Array(shade.length * 3)
  for (let i = 0; i < shade.length; i++) {
    const s = Math.min(1, Math.max(0, Number.isFinite(shade[i]) ? shade[i] : 0))
    const c = lutAt(data, 0, o?.reverse ? 1 - s : s)
    out[3 * i] = linearToSrgb(c[0])
    out[3 * i + 1] = linearToSrgb(c[1])
    out[3 * i + 2] = linearToSrgb(c[2])
  }
  return out
}

// ---- 自分で作った配色の棚（ブラウザに保存。グラフの保存とは別。文書 17 の自分のサンプルの棚と同じ考え） ----

/** localStorage の鍵（文書 17 の graphploter:samples とぶつからない） */
export const PALETTE_STORE_KEY = 'graphploter:palettes'

export interface SavedPalette {
  name: string
  stops: PaletteStop[]
}

/** 保存した自分の配色（読めない・壊れたものは飛ばす） */
export function loadPalettes(storage: Pick<Storage, 'getItem'> | undefined = globalThis.localStorage): SavedPalette[] {
  try {
    const raw = storage?.getItem(PALETTE_STORE_KEY)
    if (!raw) return []
    const list = JSON.parse(raw)
    if (!Array.isArray(list)) return []
    const out: SavedPalette[] = []
    for (const v of list) {
      const s = savedPalette(v)
      if (s && typeof s === 'object') out.push({ name: s.name ?? `自分の配色 ${out.length + 1}`, stops: s.stops })
    }
    return out
  } catch {
    return []
  }
}

/** 自分の配色を棚に足す（同じ名前は置き換える）。書けなければ誤りの文を返す */
export function savePalette(p: SavedPalette, storage: Pick<Storage, 'getItem' | 'setItem'> | undefined = globalThis.localStorage): string | undefined {
  const stops = paletteStops(p.stops)
  if (!stops) return '色の止まりが 2 個以上要ります'
  const name = p.name.trim().slice(0, 40) || '自分の配色'
  const list = loadPalettes(storage).filter((x) => x.name !== name)
  list.push({ name, stops })
  try {
    storage?.setItem(PALETTE_STORE_KEY, JSON.stringify(list))
    paletteListeners.forEach((f) => f())
    return undefined
  } catch (e) {
    return `ブラウザに保存できませんでした（${e instanceof Error ? e.message : String(e)}）`
  }
}

/** 棚から消す */
export function removePalette(name: string, storage: Pick<Storage, 'getItem' | 'setItem'> | undefined = globalThis.localStorage) {
  const list = loadPalettes(storage).filter((x) => x.name !== name)
  try {
    storage?.setItem(PALETTE_STORE_KEY, JSON.stringify(list))
  } catch {
    // 書けなくても画面は止めない
  }
  paletteListeners.forEach((f) => f())
}

const paletteListeners = new Set<() => void>()

/** 棚が変わったら呼ぶ（⚙ の色見本の帯を全部の行で描き直す）。外す関数を返す */
export function onPalettesChange(f: () => void): () => void {
  paletteListeners.add(f)
  return () => paletteListeners.delete(f)
}
