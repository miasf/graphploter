// 複素数の等式 F(z, w) = 0 を、実部と虚部に分けて見る（core/src/views/complex_zeros.rs）の、見せ方の並びに足すボタンと、画面に出す軸。
// 画面を使わない計算だけ（テストする）
import type { PlotItem } from '../types'
import type { ViewChoice, ViewGroup } from '../viewChoices'
import type { ViewSettings } from './settings'

/** 計算エンジンへ送る鍵: 見せ方・虚部の上限・点・向きの角・窓・接錐の拡大の ε */
export const ZEROS = 'cz'
export const ZEROS_LIMIT = 'czl'
export const ZEROS_POINT = ['czx', 'czy', 'czu', 'czv', 'czs', 'czt'] as const
export const ZEROS_ANGLE = 'cza'
export const ZEROS_WINDOW = 'czw'
export const ZEROS_SHRINK = 'cze'
/** 決まらない所だけを 2 倍の細かさで調べ直す */
export const ZEROS_AGAIN = 'czf'
/** 見せ方を選ぶ前に画面に出していた軸（「0,1,2」。画面だけが使うが、行と一緒に保存する） */
export const ZEROS_AXES = 'panel.czaxes'

const c = (id: string, label: string, title: string): ViewChoice => ({ id, label, title })
export const ZERO_VIEWS: readonly ViewChoice[] = [
  c('cut', '実の断面', '虚部を全部 0 にした点（z = x + iu, w = y + iv の u = v = 0）'),
  c('re', '実部の射影', '解の実部 (x, y) の全体。どこかの虚部で解になる点を塗る'),
  c('im', '虚部の射影', '解の虚部 (u, v) の全体。どこかの実部で解になる点を塗る'),
  c('size', '虚部の大きさ', '実部の点の上にある解のうち、虚部の一番小さいものの大きさを色で'),
  c('way', '接ベクトル', '点での接ベクトル t と、i を掛けた it。両方とも接するかを見る'),
  c('solve', '局所座標', 'w を z で書ける所と z を w で書ける所の色分けと、両方の座標の網'),
  c('far', '無限遠', '[z : w : 1] の別の座標の窓で、無限遠の点のまわりを見る'),
  c('parts', '既約な成分', 'ℂ の上の既約な因子ごとに色を変えて、因数分解した式といっしょに見る'),
  c('normal', '法線', '点での ∇Re F・∇Im F と、それが張る法平面・接平面'),
  c('cone', '接錐', '原点の近くを 1/ε 倍に拡大した面と、一番低い次数の部分 = 0 の面を重ねる'),
  c('tube', '管', '|F| = ε の集合を、F の偏角ごとの面に分けて、偏角の色で描く。ε → 0 で F = 0 の面に近づく'),
]
export type ZeroView = 'cut' | 're' | 'im' | 'size' | 'way' | 'solve' | 'far' | 'parts' | 'normal' | 'cone' | 'tube'

type Row = Pick<PlotItem, 'scene' | 'param'> & { view?: ViewSettings }

/** 計算エンジンが知らせる、文字の数と名前（この見方のできる行でなければ null） */
export function zerosOf(item: Row): { count: number; names: string[]; limit: number } | null {
  if (item.param) return null
  const knobs = item.scene?.knobs ?? []
  const [mode, limit] = [knobs.find((k) => k.key === ZEROS), knobs.find((k) => k.key === ZEROS_LIMIT)]
  return mode && limit ? { count: mode.value, names: limit.name.split(','), limit: limit.value } : null
}

/** |F| = ε（1）・|F| ≤ ε（2）と書いた集合の行か。初めから［管］の図で、[`ZEROS_PLAIN`] で今までの図に戻す */
export const tubeRow = (item: Row): 0 | 1 | 2 => (item.scene?.knobs ?? []).find((k) => k.key === 'czo')?.value === 2 ? 2 : (item.scene?.knobs ?? []).some((k) => k.key === 'czo') ? 1 : 0
export const ZEROS_PLAIN = 'plain'

export const zeroView = (view: ViewSettings | undefined): ZeroView | null => (ZERO_VIEWS.find((v) => v.id === view?.[ZEROS])?.id as ZeroView | undefined) ?? null
export const isZeroView = (id: string): boolean => ZERO_VIEWS.some((v) => v.id === id)

/** 見せ方の並びの id。ほかの見せ方の id（［断面＋範囲］の both など）とぶつからないように、頭を付ける */
const HEAD = 'zeros:'
/** 今ある見せ方の並び（［断面］［通過範囲］…）の後ろに足す */
export function withZeros(group: ViewGroup | null, item: Row): ViewGroup | null {
  if (!zerosOf(item)) return group
  const tube = tubeRow(item)
  const now = zeroView(item.view) ?? (tube && item.view?.[ZEROS] !== ZEROS_PLAIN ? 'tube' : null)
  const base = group ?? { name: '零点の集合の見せ方', value: 'plain', choices: [c('plain', '断面', '今の座標の値で止めた切り口')] }
  const views = tube === 2 ? ZERO_VIEWS.filter((v) => v.id === 'tube') : ZERO_VIEWS
  return { ...base, value: now ? HEAD + now : base.value, choices: [...base.choices, ...views.map((v) => ({ ...v, id: HEAD + v.id }))] }
}

/** 押したボタンの、⚙ の値の書き換え。自分のボタンでなければ、選んでいた見せ方を外す（外すものが無ければ null）。`tube` は [`tubeRow`] */
export function zerosPatch(id: string, view: ViewSettings | undefined, tube: 0 | 1 | 2 = 0): { patch: Record<string, string | undefined>; own: boolean } | null {
  if (id.startsWith(HEAD)) return { patch: { [ZEROS]: id.slice(HEAD.length) }, own: true }
  if (tube) return view?.[ZEROS] === ZEROS_PLAIN ? null : { patch: { [ZEROS]: ZEROS_PLAIN }, own: false }
  return view?.[ZEROS] === undefined ? null : { patch: { [ZEROS]: undefined }, own: false }
}

/**
 * 見せ方に要る座標が画面に出る軸。実部の図には Re z, Re w（座標 0, 2, …）、虚部の射影には Im z, Im w（1, 3, …）が要る。
 * 足りない座標だけを、要らない軸と入れ替える（出ていれば、そのまま）。2D の画面では、横と縦に出す
 */
export function zeroAxes(view: ZeroView, count: number, axes: readonly [number, number, number], flat: boolean): [number, number, number] {
  if (view === 'way' || view === 'solve' || view === 'parts' || view === 'normal' || view === 'cone' || view === 'tube') return [...axes]
  const wanted = Array.from({ length: count }, (_, k) => 2 * k + (view === 'im' ? 1 : 0))
  const out: number[] = [...axes]
  const slots = flat ? 2 : 3
  for (const k of wanted.slice(0, slots)) {
    const at = out.indexOf(k)
    if (at >= 0 && at < slots) continue
    // 同じ文字の、もう片方の部分の軸を先に替える
    const mate = out.findIndex((a, j) => j < slots && a === (k ^ 1) && !wanted.includes(a))
    const to = mate >= 0 ? mate : out.findIndex((a, j) => j < slots && !wanted.includes(a))
    if (to < 0) continue
    if (at >= 0) out[at] = out[to]
    out[to] = k
  }
  return [out[0], out[1], out[2]]
}

export const axesText = (axes: readonly number[]): string => axes.join(',')
/** 覚えた軸（壊れていれば null） */
export function savedAxes(text: unknown, dims: number): [number, number, number] | null {
  const v = String(text ?? '').split(',').map((s) => (s.trim() === '' ? NaN : Number(s)))
  return v.length === 3 && v.every((k) => Number.isInteger(k) && k >= 0 && k < dims) && new Set(v).size === 3 ? [v[0], v[1], v[2]] : null
}

/** 窓 k（0 から。文字の数なら、元の座標）の名前 */
export function windowName(names: readonly string[], k: number): string {
  const all = k === names.length ? [...names, '1'] : [...names.map((n, j) => (j === k ? '1' : `${n}/${names[k]}`)), `1/${names[k]}`]
  return `[${all.join(' : ')}]`
}
