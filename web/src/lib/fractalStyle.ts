/**
 * 脱出時間の図の設定（文書 3 の F2・D3。式の ⚙）の既定と、保存データ・⚙ の値をそろえる関数。
 * 脱出半径は計算エンジンに渡す。色の周期・ずれ・内側の色は画面だけの値（fractalMaterial.ts の uniform。計算し直さない）。
 * ニュートン法の図（F3）の明るさの減り方 fade（何回で明るさが半分になるか）も画面だけの値。
 * ジュリア集合の小窓（F4）の入り切り julia と固定した点 juliaC も画面だけの値（保存・共有リンクに入れる）
 */
import type { FractalOptions } from './types'

/** 既定: 脱出半径 256（なめらかな色のむらが少ない）・色相の環を 32 回で 1 周・ずれ 0・内側は黒・ニュートン法は 8 回で明るさが半分 */
export const FRACTAL_DEFAULTS = { radius: 256, period: 32, shift: 0, inside: '#000000', fade: 8 } as const

/** 脱出半径の範囲（2 より小さいとマンデルブロ集合の外の点も脱出しない。大きすぎると 32 ビットの |z|² があふれる） */
export const FRACTAL_RADIUS_MIN = 2
export const FRACTAL_RADIUS_MAX = 1e6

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

/** 計算エンジンに渡す脱出半径（範囲の外は端に寄せる。無ければ既定） */
export function fractalRadius(o: FractalOptions | undefined): number {
  return num(o?.radius) ? Math.min(FRACTAL_RADIUS_MAX, Math.max(FRACTAL_RADIUS_MIN, o.radius)) : FRACTAL_DEFAULTS.radius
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
  return Object.keys(out).length > 0 ? out : undefined
}

/** 小窓の固定した点 c（有限の数 2 つ。使えなければ undefined） */
export function juliaPoint(v: unknown): [number, number] | undefined {
  return Array.isArray(v) && v.length === 2 && num(v[0]) && num(v[1]) ? [v[0], v[1]] : undefined
}
