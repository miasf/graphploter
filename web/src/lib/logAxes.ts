// 2D 表示の対数の軸（文書 25 の FV23b）。three.js にも Svelte にも依存しない関数だけを置く（logAxes.test.ts）。
//
// 画面（カメラ・方眼・計算する範囲・計算エンジンから届く図形）の座標は X = log₁₀ x・Y = log₁₀ y。範囲の欄・札・取っ手・注目する点は本当の値。
// 計算エンジンの側は core/src/log_axes.rs

import type { Domain } from './types'
import type { Rect } from './flatView.ts'
import { axisTickText } from './axisTicks.ts'
import { tickLines, viewTicks } from './flatView.ts'

/** 横・縦が対数の軸か */
export type LogAxes = readonly [boolean, boolean]
export const LINEAR: LogAxes = [false, false]

export const anyLog = (l: LogAxes): boolean => l[0] || l[1]
export const sameLog = (a: LogAxes, b: LogAxes): boolean => a[0] === b[0] && a[1] === b[1]

/** 保存データ・共有リンクの log2d（外から来る）。真偽値 2 つでなければ、どちらもふつうの軸 */
export function savedLog(x: unknown): LogAxes {
  return Array.isArray(x) && x.length === 2 && x.every((v) => typeof v === 'boolean') ? [x[0], x[1]] : LINEAR
}

/** 本当の値の点 → 画面の座標（対数の軸で 0 以下なら NaN） */
export function toLog(p: readonly number[], l: LogAxes): [number, number] {
  const to = (k: 0 | 1) => (l[k] ? (p[k] > 0 ? Math.log10(p[k]) : NaN) : p[k])
  return [to(0), to(1)]
}

/** 10^v。整数のまわりは、10 のべきちょうどに */
export function pow10(v: number): number {
  const k = Math.round(v)
  return Math.abs(v - k) < 1e-12 ? Number(`1e${k}`) : 10 ** v
}

/** 画面の座標 → 本当の値の点 */
export function fromLog(p: readonly number[], l: LogAxes): [number, number] {
  return [l[0] ? pow10(p[0]) : p[0], l[1] ? pow10(p[1]) : p[1]]
}

/** 画面の長方形 → 本当の値の長方形 */
export function realRect(r: Rect, l: LogAxes): Rect {
  const [x0, y0] = fromLog([r.x0, r.y0], l)
  const [x1, y1] = fromLog([r.x1, r.y1], l)
  return { x0, x1, y0, y1 }
}

/** 並び [横の最小, 最大, 縦の最小, 最大, …] の始めの 4 つを本当の値に（計算エンジンへ渡す画面 V） */
export function realView<T extends readonly number[]>(v: T, l: LogAxes): T {
  return v.map((x, i) => (i < 4 && l[i >> 1] ? pow10(x) : x)) as unknown as T
}

/** 対数の軸にできる範囲: 下の端が 0 以下なら、上の端から決め直す（0 〜 100 は 0.01 〜 100、-10 〜 10 は 0.01 〜 1000） */
export function positiveRange(lo: number, hi: number): [number, number] {
  if (lo > 0 && hi > lo) return [lo, hi]
  if (!(hi > 0)) return [0.01, 1000]
  return lo === 0 ? [Number((hi / 1e4).toPrecision(12)), hi] : [Number((hi / 1e3).toPrecision(12)), Number((hi * 1e2).toPrecision(12))]
}

/** 設定の箱（本当の値）→ 画面の箱 */
export function logDomain(d: Domain, l: LogAxes): Domain {
  if (!anyLog(l)) return d
  const side = (k: 0 | 1, lo: number, hi: number) => (l[k] ? positiveRange(lo, hi).map(Math.log10) : [lo, hi])
  const [xmin, xmax] = side(0, d.xmin, d.xmax)
  const [ymin, ymax] = side(1, d.ymin, d.ymax)
  return { ...d, xmin, xmax, ymin, ymax }
}

/** 範囲の端を、有効 4 桁に丸める（欄・「今の画面」に出す数） */
export function roundReal(v: number): number {
  return Number(v.toPrecision(4))
}

const SUPER = '⁰¹²³⁴⁵⁶⁷⁸⁹'
const superscript = (k: number) => (k < 0 ? '⁻' : '') + [...String(Math.abs(k))].map((c) => SUPER[Number(c)]).join('')

/** lead × 10^k の文字（指数が 4 桁を超えたら 10ᵏ の形） */
export function powerText(k: number, lead = 1): string {
  if (Math.abs(k) <= 4) return axisTickText(Number(`${lead}e${k}`), Number(`1e${k}`))
  return `${lead === 1 ? '' : `${lead}×`}10${superscript(k)}`
}

/** 対数の軸の目盛りの決め方（拡大しても key が同じなら、線を引き直さない） */
export interface LogTicks {
  key: string
  /** 数を書く桁の間隔（1: 1・10・100、2: 1・100・10⁴）。0 なら範囲が 1 桁より狭く、ふつうの数の間隔 step */
  every: number
  /** 間の細い線: nine は 2〜9、decades は桁ごと */
  minor: 'nine' | 'decades' | 'none'
  /** 2 と 5 にも数を書くか */
  half: boolean
  step: number
  divisions: number
}

/** 画面の範囲 [lo, hi]（log₁₀ の値）が px 画素のときの目盛り */
export function logTicks(lo: number, hi: number, px: number): LogTicks | null {
  const wide = hi - lo
  if (!(wide > 0) || !Number.isFinite(wide) || !(px > 0)) return null
  if (wide < 1) {
    const t = viewTicks(10 ** lo, 10 ** hi, px)
    if (!(t.step > 0)) return null
    return { key: `s${t.step}`, every: 0, minor: 'none', half: false, step: t.step, divisions: Math.round(t.step / t.minor) }
  }
  const decade = px / wide
  let every = 1
  for (let mag = 1; every * decade < 60; mag *= 10) {
    every = [2, 3, 5, 10].map((m) => m * mag).find((m) => m * decade >= 60) ?? 10 * mag
  }
  const minor = every === 1 ? (decade >= 40 ? 'nine' : 'none') : decade >= 6 ? 'decades' : 'none'
  const half = every === 1 && decade >= 160
  return { key: `d${every}${minor}${half}`, every, minor, half, step: 0, divisions: 1 }
}

/** 範囲 [lo, hi]（log₁₀ の値。画面より広くてよい）に引く線と、書く数（at は画面の座標） */
export function logLines(lo: number, hi: number, t: LogTicks): { major: number[]; minorLines: number[]; labels: { at: number; text: string }[] } {
  const major: number[] = []
  const minorLines: number[] = []
  const labels: { at: number; text: string }[] = []
  if (t.every === 0) {
    const from = tickLines(10 ** lo, 10 ** hi, t.step, t.divisions)
    const at = (vs: number[]) => vs.filter((v) => v > 0).map(Math.log10)
    for (const v of from.major) if (v > 0) labels.push({ at: Math.log10(v), text: axisTickText(v, t.step) })
    return { major: at(from.major), minorLines: at(from.minorLines), labels }
  }
  const eps = 1e-9
  for (let k = Math.floor(lo); k <= Math.ceil(hi); k++) {
    const inside = k >= lo - eps && k <= hi + eps
    if (k % t.every === 0) {
      if (inside) {
        major.push(k)
        labels.push({ at: k, text: powerText(k) })
      }
    } else if (inside && t.minor === 'decades') minorLines.push(k)
    for (let m = 2; m < 10; m++) {
      const at = k + Math.log10(m)
      if (at < lo - eps || at > hi + eps) continue
      if (t.minor === 'nine') minorLines.push(at)
      if (t.half && (m === 2 || m === 5)) labels.push({ at, text: powerText(k, m) })
    }
  }
  return { major, minorLines, labels }
}
