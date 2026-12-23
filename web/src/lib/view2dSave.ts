// 2D の画面の保存・共有と、設定の「表示範囲」の欄の「今の画面」（文書 10 の VW4。D11・D12）。
// three.js にも Svelte にも依存しない関数だけを置く（view2dSave.test.ts）。
//
// 保存するのは画面の中心と、映っている高さ（縦の幅）。横の幅は持たない: 開いた画面の縦横比が違っても、中心と縦の範囲は同じになる。
// 座標は 2D の画面の（横, 縦）＝ 断面の平面に合わせて巡回させた座標（平面も一緒に保存するので、開いたときも同じ並び）

import type { Domain } from './types'
import type { Rect } from './flatView.ts'
import { cycle, uncycle, type FlatPlane } from './flatSlice.ts'
import { fromLog, LINEAR, roundReal, type LogAxes } from './logAxes.ts'

/** 保存する 2D の画面（中心と、画面の縦に映っている高さ） */
export interface View2d {
  cx: number
  cy: number
  height: number
}

/** 画面の範囲 → 保存する形 */
export function view2dOf(r: Rect): View2d {
  return { cx: (r.x0 + r.x1) / 2, cy: (r.y0 + r.y1) / 2, height: r.y1 - r.y0 }
}

/** 保存データ・共有リンクの view2d（外から来る）。数が 3 つそろい、高さが正のときだけ。それ以外は無し（設定の箱の長方形で開く） */
export function savedView2d(x: unknown): View2d | undefined {
  if (!x || typeof x !== 'object') return undefined
  const v = x as Record<string, unknown>
  const num = (k: string) => typeof v[k] === 'number' && Number.isFinite(v[k])
  if (!num('cx') || !num('cy') || !num('height') || !((v.height as number) > 0)) return undefined
  return { cx: v.cx as number, cy: v.cy as number, height: v.height as number }
}

/**
 * 2 つの画面が同じか（中心の差が高さの tol 倍以内、高さの比が 1 ± tol）。
 * 開き直した画面を測り直すと最後の桁がずれることがあるので、そのずれでは保存し直さない（開いただけで「最近」にならないように）
 */
export function sameView2d(a: View2d, b: View2d, tol = 1e-9): boolean {
  const h = Math.max(a.height, b.height)
  return Math.abs(a.cx - b.cx) <= h * tol && Math.abs(a.cy - b.cy) <= h * tol && Math.abs(a.height - b.height) <= h * tol
}

/** 保存データ・共有リンクの aspect2d（縦の倍率。文書 25 の FV23a）。正の有限の数でなければ 1 */
export function savedAspect(x: unknown): number {
  return typeof x === 'number' && Number.isFinite(x) && x > 0 ? x : 1
}

/** 縦の倍率を 2 桁に丸める（切り捨て。図形が画面からはみ出さないように） */
export function niceAspect(a: number): number {
  if (!(a > 0) || !Number.isFinite(a)) return 1
  const mag = 10 ** (Math.floor(Math.log10(a)) - 1)
  return Number((Math.floor(a / mag + 1e-9) * mag).toPrecision(2))
}

/**
 * 横はそのままで、縦の範囲 [lo, hi] が画面の縦に収まる倍率と画面（上下に 1 割ずつ空ける）。view は今の画面、aspect は今の倍率。
 * 縦の幅が無ければ null（水平な線だけ）
 */
export function fitAspect(view: Rect, aspect: number, lo: number, hi: number): { aspect: number; view: Rect } | null {
  if (!(hi - lo > 1e-12 * Math.max(Math.abs(lo), Math.abs(hi)))) return null
  const long = (view.y1 - view.y0) * aspect // 画面の縦の長さ（横の単位で）
  const a = niceAspect(long / ((hi - lo) * 1.2))
  const half = long / a / 2
  const mid = (lo + hi) / 2
  return { aspect: a, view: { x0: view.x0, x1: view.x1, y0: mid - half, y1: mid + half } }
}

/** 2D のカメラの、注視点からの距離（画面の縦に height が映る。fov は縦の視野角（度）） */
export function flatCameraDistance(height: number, fovDeg: number): number {
  return height / 2 / Math.tan((fovDeg * Math.PI) / 360)
}

/** flatCameraDistance の逆: 距離 dist から、画面の縦に映っている高さ */
export function flatViewHeight(dist: number, fovDeg: number): number {
  return 2 * dist * Math.tan((fovDeg * Math.PI) / 360)
}

/** 幅 width の範囲の端を書く小数の桁数（幅の 1/1000 の位まで。丸めの差は幅の 1/2000 以下で、描く所の画素の半分より小さい） */
export function viewDecimals(width: number): number {
  if (!(width > 0) || !Number.isFinite(width)) return 0
  return Math.max(0, Math.min(20, Math.ceil(-Math.log10(width)) + 3))
}

/** 幅 width の範囲の端 v を、書く桁に丸める */
export function roundEnd(v: number, width: number): number {
  return Number(v.toFixed(viewDecimals(width)))
}

/** 端 v を、書く桁の文字にする（負の数は − ） */
export function endText(v: number, width: number): string {
  const s = roundEnd(v, width).toFixed(viewDecimals(width))
  return s.replace(/^-/, '−').replace(/^−(0\.?0*)$/, '$1') // −0.00 は 0.00
}

/** 「−3.214 ≤ x ≤ 4.073、−2.000 ≤ y ≤ 2.000」（h・v は画面の横・縦の座標の名前）。対数の軸 log（文書 25 の FV23b）は本当の値で */
export function viewText(r: Rect, h: string, v: string, log: LogAxes = LINEAR): string {
  const real = realEnds(r, log)
  const side = (k: 0 | 1, a: number, b: number, name: string) =>
    log[k] ? `${real[k][0]} ≤ ${name} ≤ ${real[k][1]}` : `${endText(a, b - a)} ≤ ${name} ≤ ${endText(b, b - a)}`
  return `${side(0, r.x0, r.x1, h)}、${side(1, r.y0, r.y1, v)}`
}

/** 画面の範囲の端の、本当の値（有効 4 桁） */
function realEnds(r: Rect, log: LogAxes): [[number, number], [number, number]] {
  const [x0, y0] = fromLog([r.x0, r.y0], log).map(roundReal)
  const [x1, y1] = fromLog([r.x1, r.y1], log).map(roundReal)
  return [[x0, x1], [y0, y1]]
}

const sides = (d: Domain): [[number, number], [number, number], [number, number]] => [
  [d.xmin, d.xmax],
  [d.ymin, d.ymax],
  [d.zmin, d.zmax],
]

/**
 * 「今の画面を表示範囲にする」（D12）: 設定の箱のうち、平面 plane の画面の横・縦の座標の範囲を画面の範囲 r にする（書く桁に丸める。viewText と同じ数）。
 * 平面に垂直な座標（断面を動かす範囲・色の範囲）はそのまま。対数の軸 log（文書 25 の FV23b）は本当の値にして入れる
 */
export function domainWithView(d: Domain, r: Rect, plane: FlatPlane, log: LogAxes = LINEAR): Domain {
  const s = cycle(sides(d), plane)
  const w = r.x1 - r.x0
  const t = r.y1 - r.y0
  s[0] = [roundEnd(r.x0, w), roundEnd(r.x1, w)]
  s[1] = [roundEnd(r.y0, t), roundEnd(r.y1, t)]
  const real = realEnds(r, log)
  for (const k of [0, 1] as const) if (log[k]) s[k] = real[k]
  const [x, y, z] = uncycle(s, plane)
  return { xmin: x[0], xmax: x[1], ymin: y[0], ymax: y[1], zmin: z[0], zmax: z[1] }
}

/** 設定の箱の座標（'x'・'y'・'z' の欄）のうち、平面 plane の画面の横・縦になるもの（欄を書き換えたら画面を合わせる。D12） */
export function screenAxes(plane: FlatPlane): ['x' | 'y' | 'z', 'x' | 'y' | 'z'] {
  const [h, v] = cycle(['x', 'y', 'z'] as const, plane)
  return [h, v]
}
