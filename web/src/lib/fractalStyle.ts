/**
 * 脱出時間の図の設定（文書 3 の F2・D3。式の ⚙）の既定と、保存データ・⚙ の値をそろえる関数。
 * 脱出半径は計算エンジンに渡す。色の周期・ずれ・内側の色は画面だけの値（fractalMaterial.ts の uniform。計算し直さない）。
 * ニュートン法の図（F3）の明るさの減り方 fade（何回で明るさが半分になるか）も画面だけの値。
 * ジュリア集合の小窓（F4）の入り切り julia と固定した点 juliaC も画面だけの値（保存・共有リンクに入れる）。
 * 点の群を動かす見せ方（F5）の motion・回数 t・点の色 color は画面だけの値。始めの点の範囲 box と横・縦の数 grid は、
 * GPU の描き方では画面だけ（uniform）、GLSL に移せない式では計算エンジンに渡す（軌道を前もって計算する）。
 * 色の付け方（F8。塗り方・配色・写し方）も画面だけの値（fractalColor.ts）。配色は中身ごと保存する（共有リンクで相手の手元に無くても同じ色）
 */
import { PAINT_DEFAULTS, savedPalette } from './fractalColor.ts'
import type { FractalOptions, FractalZoom } from './types'

/** 既定: 脱出半径 256（なめらかな色のむらが少ない）・配色を 32 回で 1 周（脱出時間の図は紺と橙・ほかは色相の環）・ずれ 0・内側は黒・ニュートン法は 8 回で明るさが半分 */
export const FRACTAL_DEFAULTS = { radius: 256, period: 32, shift: 0, inside: '#000000', fade: 8 } as const

/** 脱出半径の下限（2 より小さいとマンデルブロ集合の外の点も脱出しない） */
export const FRACTAL_RADIUS_MIN = 2
/**
 * 脱出半径に上限は置かない（2026-12-11 に利用者が決めた。前は 10⁶）。これより大きいと、GPU の 32 ビットの数で次の |z|² ≈ R⁴ があふれ、
 * その点はなめらかにしない整数の回数で塗る（脱出の判定はできる）ので、⚙ に一言出す
 */
export const FRACTAL_RADIUS_SMOOTH = 1e9

export interface FractalLook {
  period: number
  shift: number
  inside: string
  fade: number
}

const num = (v: unknown): v is number => typeof v === 'number' && Number.isFinite(v)

/** 色の設定を、使える値にそろえる（無い・おかしい項目は既定。ずれは小数部） */
export function fractalLook(o: FractalOptions | undefined): FractalLook {
  return {
    period: num(o?.period) && o.period > 0 ? o.period : FRACTAL_DEFAULTS.period,
    shift: num(o?.shift) ? o.shift - Math.floor(o.shift) : FRACTAL_DEFAULTS.shift,
    inside: typeof o?.inside === 'string' && /^#[0-9a-fA-F]{6}$/.test(o.inside) ? o.inside.toLowerCase() : FRACTAL_DEFAULTS.inside,
    fade: num(o?.fade) && o.fade > 0 ? o.fade : FRACTAL_DEFAULTS.fade,
  }
}

/** 計算エンジンに渡す脱出半径（2 より小さければ 2。上限は無い。無ければ既定） */
export function fractalRadius(o: FractalOptions | undefined): number {
  return num(o?.radius) ? Math.max(FRACTAL_RADIUS_MIN, o.radius) : FRACTAL_DEFAULTS.radius
}

/** 保存データの設定を読む（使える項目だけ残す。既定と同じ値・使えない値は落とす。全部無ければ undefined） */
export function savedFractal(o: unknown): FractalOptions | undefined {
  if (!o || typeof o !== 'object') return undefined
  const s = o as FractalOptions
  const out: FractalOptions = {}
  if (num(s.radius) && s.radius !== FRACTAL_DEFAULTS.radius) out.radius = fractalRadius(s)
  const look = fractalLook(s)
  if (num(s.period) && look.period !== FRACTAL_DEFAULTS.period) out.period = look.period
  if (num(s.shift) && look.shift !== FRACTAL_DEFAULTS.shift) out.shift = look.shift
  if (typeof s.inside === 'string' && look.inside !== FRACTAL_DEFAULTS.inside) out.inside = look.inside
  if (num(s.fade) && look.fade !== FRACTAL_DEFAULTS.fade) out.fade = look.fade
  if (s.julia === true) out.julia = true
  const c = juliaPoint(s.juliaC)
  if (c) out.juliaC = c
  if (s.motion === true) out.motion = true
  if (num(s.t) && s.t > 0) out.t = s.t
  if (s.color === 'root') out.color = 'root'
  const box = iterateBox(s.box)
  if (box) out.box = box
  const grid = iterateGrid(s.grid)
  if (grid[0] !== ITERATE_DEFAULT_GRID || grid[1] !== ITERATE_DEFAULT_GRID) out.grid = grid
  if (s.curves === false) out.curves = false
  if (s.deepIter === false) out.deepIter = false
  const zoom = fractalZoom(s.zoom)
  if (zoom) out.zoom = zoom
  savedPaint(s, out)
  return Object.keys(out).length > 0 ? out : undefined
}

/** 色の付け方（文書 3 の F8）の項目を読む（使える値だけ。既定と同じ値は落とす。周期・段の数・帯の数などに上限は置かない） */
function savedPaint(s: FractalOptions, out: FractalOptions) {
  if (s.outer === 'rgb' || s.outer === 'trap' || s.outer === 'stripe' || s.outer === 'binary') out.outer = s.outer
  if (s.inner === 'modulus' || s.inner === 'arg' || s.inner === 'period') out.inner = s.inner
  if (s.speed === true) out.speed = true
  if (s.regions === true) out.regions = true
  const pal = savedPalette(s.palette)
  // 色相の環も残す（脱出時間の図の既定は紺と橙なので、選んだ色相の環を落とすと開き直したときに変わる。ほかの図の ⚙ は既定を選ぶと undefined にする）
  if (pal !== undefined) out.palette = pal
  const inPal = savedPalette(s.insidePalette)
  if (inPal !== undefined) out.insidePalette = inPal
  const divPal = savedPalette(s.divergePalette)
  if (divPal !== undefined) out.divergePalette = divPal
  if (s.reverse === true) out.reverse = true
  if (s.clamp === true) out.clamp = true
  if (s.log === true) out.log = true
  if (num(s.steps) && s.steps >= 1) out.steps = Math.round(s.steps)
  if (num(s.outline) && s.outline > 0) out.outline = Math.min(1, s.outline)
  if (Array.isArray(s.rgb) && s.rgb.length === 3 && s.rgb.every((v) => num(v) && v > 0) && s.rgb.some((v, k) => v !== PAINT_DEFAULTS.rgb[k])) out.rgb = [s.rgb[0], s.rgb[1], s.rgb[2]]
  if (s.trap === 'real' || s.trap === 'imag' || s.trap === 'cross') out.trap = s.trap
  const tp = juliaPoint(s.trapPoint)
  if (tp) out.trapPoint = tp
  if (num(s.bands) && s.bands > 0 && s.bands !== PAINT_DEFAULTS.bands) out.bands = s.bands
  if (num(s.stripe) && s.stripe !== PAINT_DEFAULTS.stripe) out.stripe = s.stripe
  if (s.ifsPaint === true) out.ifsPaint = true
  // 敷き詰め（文書 3 の Y1）: 塗り方・辺の太さ（0 も残す）・配色の周期（上限なし）
  if (s.tileFill === 'palette') out.tileFill = 'palette'
  if (num(s.edge) && s.edge >= 0 && s.edge !== 1.5) out.edge = s.edge
  if (num(s.tilePeriod) && s.tilePeriod > 0 && s.tilePeriod !== 6) out.tilePeriod = s.tilePeriod
  if (s.paint3d === 'steps' || s.paint3d === 'trap') out.paint3d = s.paint3d
}

/** 小窓の固定した点 c（有限の数 2 つ。使えなければ undefined） */
export function juliaPoint(v: unknown): [number, number] | undefined {
  return Array.isArray(v) && v.length === 2 && num(v[0]) && num(v[1]) ? [v[0], v[1]] : undefined
}

// ---- 点の群を動かす見せ方（文書 3 の F5） ----

/** 始めの点の横・縦の数の既定（1 辺 256。約 6.5 万点。計算エンジンの ITERATE_DEFAULT_GRID と同じ） */
export const ITERATE_DEFAULT_GRID = 256
/** 点の数がこれを超えたら「重くなることがあります」と一言出す（止めない。決めたこと 3） */
export const ITERATE_WARN_POINTS = 1_000_000
/** IFS のカオス・ゲームの点の数（文書 3 の I1）がこれを超えたら「重くなることがあります」と一言出す（上限は置かない。2026-12-11 に利用者が決めた） */
export const IFS_WARN_POINTS = 1_000_000
/** 中心の 10 進の文字列（指数の形は使わない。桁数に上限は付けない） */
const DECIMAL = /^[+-]?(\d+\.?\d*|\.\d+)$/

/** 拡大の再生（文書 3 の K4）の設定を読む（中心が 10 進の文字列 2 つ・スライダーの名前があるときだけ） */
export function fractalZoom(v: unknown): FractalZoom | undefined {
  if (!v || typeof v !== 'object') return undefined
  const z = v as Record<string, unknown>
  const dec = (s: unknown): s is string => typeof s === 'string' && DECIMAL.test(s)
  if (!dec(z.re) || !dec(z.im) || typeof z.param !== 'string' || !/^[A-Za-z][A-Za-z0-9_]*$/.test(z.param)) return undefined
  return { re: z.re, im: z.im, param: z.param }
}

/** 拡大の再生の速さ: スライダーの値（幅の指数の符号を変えた d。幅 = 10^{−d}）を 1 秒に 1.5 進める（幅 10⁰ → 10⁻³⁰ が 20 秒） */
export const ZOOM_PLAY_PER_SECOND = 1.5

/** 幅 10^{−d} を「仮数 × 10^指数」に（仮数は [1, 10)。d が大きくても f64 があふれない） */
export function zoomWidth(d: number): { mant: number; exp: number } {
  const exp = Math.floor(-d)
  let mant = 10 ** (-d - exp)
  // 10^(0.9999…) の丸めで 10 になったとき
  if (mant >= 10) return { mant: mant / 10, exp: exp + 1 }
  if (!(mant >= 1)) mant = 1
  return { mant, exp }
}

/** ▶ の既定の速さ: 1 回あたり 0.5 秒 */
export const ITERATE_SECONDS_PER_STEP = 0.5

/** 始めの点の範囲（有限の数 4 つで x₀ < x₁・y₀ < y₁。使えなければ undefined = 表示範囲に入る最大の正方形） */
export function iterateBox(v: unknown): [number, number, number, number] | undefined {
  if (!Array.isArray(v) || v.length !== 4 || !v.every(num)) return undefined
  const [x0, x1, y0, y1] = v as number[]
  return x1 > x0 && y1 > y0 ? [x0, x1, y0, y1] : undefined
}

/** 始めの点の横・縦の数（1 以上の整数 2 つ。上限は置かない。使えない値は既定の 256） */
export function iterateGrid(v: unknown): [number, number] {
  const ok = (n: unknown): n is number => num(n) && n >= 1 && Number.isInteger(n)
  return Array.isArray(v) && v.length === 2 && ok(v[0]) && ok(v[1]) ? [v[0], v[1]] : [ITERATE_DEFAULT_GRID, ITERATE_DEFAULT_GRID]
}

/** 表示範囲 [x₀, x₁, y₀, y₁] に入る最大の正方形（中心は同じ。計算エンジンの default_iterate_box と同じ） */
export function defaultIterateBox(view: [number, number, number, number]): [number, number, number, number] {
  const [x0, x1, y0, y1] = view
  const cx = (x0 + x1) / 2
  const cy = (y0 + y1) / 2
  const h = Math.min(Math.abs(x1 - x0), Math.abs(y1 - y0)) / 2
  return [cx - h, cx + h, cy - h, cy + h]
}

/** 回数 t（0〜max に寄せる） */
export function iterateT(o: FractalOptions | undefined, max: number): number {
  const t = num(o?.t) ? o.t : 0
  return Math.min(Math.max(0, max), Math.max(0, t))
}
