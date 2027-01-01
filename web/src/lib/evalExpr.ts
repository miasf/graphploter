// 画面側で式の値を計算する: スライダーの最小値・最大値（Desmos のように 0 ≤ c ≤ b、a ≤ c ≤ 2b など）や、
// 表示範囲・回転の中心の数値の欄（2π なども書ける）。ただの数値なら JS で読み、式なら WASM の計算エンジンを使う
// （WASM は式が初めて出てきたときに読み込む）。

import init, { clip_region_box, clip_region_frame, clip_region_segments, clip_region_set, clip_region_shell, converge_pick, de_ray, deep_format, deep_move, definitions, drag_handles, escape_pick, eval_range_now, knot_cut_rows, last_used_params, linear_keys_now, missing_names, newton_pick, pick_onto, pick_vars, plane_of, tiling_pick, view_ask, nd_fiber_values, nd_origins, nd_second, nd_world } from '../wasm-core/graph_core.js'
import { latexToText } from './latex'
import { missingParams } from './params'
import type { NdOrigins } from './ndFiber'
import type { ParamValue, PlotRequest } from './types'
import { engineModule } from './engineLoad'
import type { ImagePoint } from './imagePane'

let wasm: 'none' | 'loading' | 'ready' = 'none'
/** 読み込み中に値を頼んだ所（読み込み終わったら全部呼ぶ。前は最初の 1 つだけを呼んでいたので、ほかの欄は計算中のままになった） */
const waiting = new Set<() => void>()

/** WASM の準備ができているか（まだなら読み込みを始め、できたら onReady を呼ぶ） */
function ready(onReady: () => void): boolean {
  if (wasm === 'ready') return true
  waiting.add(onReady)
  if (wasm === 'none') {
    wasm = 'loading'
    init({ module_or_path: engineModule() }).then(() => {
      wasm = 'ready'
      const all = [...waiting]
      waiting.clear()
      for (const f of all) f()
    })
  }
  return false
}

/** 直前の evaluate（evalValue など）で値に使ったパラメータの名前（定義・Σ の範囲を通して使ったものも。数だけの式は空） */
let lastUsed: string[] = []

/** 直前に計算した値（evalValue など）が使ったパラメータの名前。条件の行と主張の行を分ける（文書 23 の ST2・D20） */
export function lastUsedParams(): string[] {
  return lastUsed
}

/** 数と π・√ だけの式。スライダー・定義によらないので、値を覚える（範囲の欄の 2π を、行ごと・コマごとに計算し直さない） */
const FIXED = /^(?:\d+\.?\d*|\.\d+|\bpi\b|\bsqrt\b|[-+*/^()\s])+$/
const fixedValues = new Map<string, number>()

/** 式の値。WASM の準備がまだなら null（準備ができたら onReady を呼ぶ） */
function evaluate(latex: string, params: Record<string, ParamValue>, onReady: () => void, defs = ''): number | null {
  lastUsed = []
  const text = latexToText(latex).trim()
  if (text === '') throw new Error('値を入れてください')
  if (/^[-+]?(\d+\.?\d*|\.\d+)(e[-+]?\d+)?$/i.test(text)) return Number(text)
  const known = fixedValues.get(text)
  if (known !== undefined) return known
  if (!ready(onReady)) return null
  const names = Object.keys(params).join(',')
  const values = new Float64Array(Object.values(params).flatMap((p) => [p.re, p.im]))
  if (defs !== '') definitions(defs)
  try {
    const v = eval_range_now(text, names, values)
    if (FIXED.test(text) && fixedValues.size < 1000) fixedValues.set(text, v)
    lastUsed = last_used_params().split(',').filter((n) => n !== '')
    return v
  } catch (e) {
    noteMissing(e instanceof Error ? e.message : String(e))
    throw e
  }
}

/** 欄の式で決めていない名前の全部（最初の名前 → 全部。最後に計算した欄の分。BF23） */
const missingByFirst = new Map<string, string[]>()

/** 誤りの式で決めていない名前を、計算エンジンが覚えているうちに聞いておく */
function noteMissing(error: string) {
  const first = /変数 '([^']+)' はここでは使えません/.exec(error)?.[1]
  if (first) missingByFirst.set(first, missing_names(first).split(','))
}

/**
 * 欄の誤り（スライダーの範囲・刻み・次元の範囲など、この画面のスレッドで計算した式の誤り）で決めていない名前のうち、
 * スライダーにできるものの全部（「a, b のスライダーを追加」。BF23）。無ければ空
 */
export function missingOf(error: string | undefined): string[] {
  return missingParams(error, (first) => missingByFirst.get(first) ?? [first])
}

/**
 * スライダーの範囲の式 [最小, 最大] を数値にする。params には自分自身を入れない（自分を使う式はエラーになる）。
 * 結果: 数値の範囲 / 誤りの説明 / WASM の準備待ち（null）
 */
export function evalBounds(
  exprs: [string, string],
  params: Record<string, ParamValue>,
  onReady: () => void,
  /** 定義の行（関数の定義を範囲に使う式のため。#191）。計算エンジンは定義を 1 回の計算で消費するので、両端ごとに渡す */
  defs = '',
): { min: number; max: number } | { error: string } | null {
  try {
    const min = evaluate(exprs[0], params, onReady, defs)
    const max = evaluate(exprs[1], params, onReady, defs)
    if (min === null || max === null) return null
    if (!Number.isFinite(min) || !Number.isFinite(max)) return { error: 'スライダーの範囲: 値が有限ではありません' }
    if (!(min < max)) return { error: 'スライダーの範囲: 最小値を最大値より小さくしてください' }
    return { min, max }
  } catch (e) {
    return { error: `スライダーの範囲: ${e instanceof Error ? e.message : String(e)}` }
  }
}

/**
 * 数値の欄に入れた式（パラメータは使わない。2π, 1/3 など）の値。
 * 結果: 数値 / 誤りの説明 / WASM の準備待ち（null）
 */
export function evalNumber(latex: string, onReady: () => void): { value: number } | { error: string } | null {
  try {
    const value = evaluate(latex, {}, onReady)
    if (value === null) return null
    if (!Number.isFinite(value)) return { error: '値が有限ではありません' }
    return { value }
  } catch (e) {
    return { error: e instanceof Error ? e.message : String(e) }
  }
}

/**
 * 式（パラメータを使ってよい）が計算できるか。誤りの説明 / 計算できるなら null / WASM の準備待ちなら undefined
 */
export function exprError(
  latex: string,
  params: Record<string, ParamValue>,
  onReady: () => void,
  /** 定義の行（範囲の式で関数を使うため。#208） */
  defs = '',
): string | null | undefined {
  try {
    const v = evaluate(latex, params, onReady, defs)
    if (v === null) return undefined
    return Number.isFinite(v) ? null : '値が有限ではありません'
  } catch (e) {
    return e instanceof Error ? e.message : String(e)
  }
}

/** パラメータを使ってよい式の値。結果: 数値 / 誤りの説明 / WASM の準備待ち（null） */
export function evalValue(
  latex: string,
  params: Record<string, ParamValue>,
  onReady: () => void,
  /** 定義の行（計算エンジン用の文字列を改行でつないだもの。関数・ベクトル場の定義を使う式のため） */
  defs = '',
): { value: number } | { error: string } | null {
  try {
    const value = evaluate(latex, params, onReady, defs)
    if (value === null) return null
    if (!Number.isFinite(value)) return { error: '値が有限ではありません' }
    return { value }
  } catch (e) {
    return { error: e instanceof Error ? e.message : String(e) }
  }
}

/**
 * 押した点・取っ手を計算するときの表示の設定（文書 6 の N4）。座標は全部「表示中の座標」。
 * ranges は媒介変数の範囲（数にしたもの）、size は表示範囲の対角線の長さ
 */
export interface PickView {
  source: string
  /** ほかの行の定義（計算エンジン用の文字列を改行でつないだもの） */
  defs: string
  params: Record<string, ParamValue>
  ranges: Record<string, [number, number]>
  dims: number
  axes: number[]
  slice: number[]
  rotation: number[]
  center: number[]
  perspective: number
  flat: boolean
  size: number
}

function pickArgs(v: PickView) {
  definitions(v.defs ? `${v.defs}\n${v.source}` : v.source)
  return [
    v.source,
    Object.keys(v.params).join(','),
    new Float64Array(Object.values(v.params).flatMap((p) => [p.re, p.im])),
    Object.keys(v.ranges).join(','),
    new Float64Array(Object.values(v.ranges).flat()),
    v.dims,
    new Uint32Array(v.axes),
    new Float64Array(v.slice),
    new Float64Array(v.rotation),
    new Float64Array(v.center),
    v.perspective,
    v.flat,
    v.size,
  ] as const
}

/**
 * 押した点 p を式（陰関数・媒介変数の曲線と曲面・軌跡）の上の正確な点に戻す（文書 6 の N4。画面のスレッドの WASM で 1 点だけ）。
 * 結果: 戻した点と媒介変数（名前と値。陰関数なら空）/ 戻せない（'none'）/ WASM の準備待ち（null）
 */
export function pickOnto(v: PickView, p: [number, number, number], tol: number, onReady: () => void): { point: [number, number, number]; vars: [string, number][] } | 'none' | null {
  if (!ready(onReady)) return null
  try {
    const out = pick_onto(...pickArgs(v), new Float64Array(p), tol)
    if (out.length < 4) return 'none'
    const names = pick_vars().split(',').filter((s) => s !== '')
    return { point: [out[0], out[1], out[2]], vars: names.map((n, k) => [n, out[4 + k]] as [string, number]) }
  } catch {
    return 'none'
  }
}

/**
 * 4 次元以上の空間から見た図の、押した画面の点 p に重なっている元の点（core/src/nd_fiber.rs。文は ndFiber.ts）。world は描く依頼と同じ変換。
 * 調べられない図形なら 'none'、WASM の準備待ちなら null
 */
export function ndOrigins(v: PickView, world: NonNullable<PlotRequest['space']['nd']>, p: [number, number, number], tol: number, onReady: () => void): NdOrigins | 'none' | null {
  if (!ready(onReady)) return null
  if (world.rows) return 'none'
  nd_world(world.turn, world.depth, world.distance, world.lo, world.hi, world.at)
  if (world.second) nd_second(world.second.depth, world.second.distance)
  try {
    const out = nd_origins(...pickArgs(v), new Float64Array(p), tol)
    return out === '' ? 'none' : (JSON.parse(out) as NdOrigins)
  } catch {
    return 'none'
  } finally {
    // この画面のほかの計算は、世界の見方を使わない
    nd_world(new Float64Array(0), 0, 0, new Float64Array(0), new Float64Array(0), new Float64Array(0))
  }
}
/** 直前の [ndOrigins] の式の値を、元の点の全体の上で（番号が古ければ空） */
export const ndFiberValues = (id: number, ts: Float64Array): Float64Array => nd_fiber_values(id, ts)

/**
 * 3D のフラクタル（文書 3 の I3）の光線 1 本（押した点。画面のスレッドの WASM で、基準の実装の球の追跡を 1 本だけ）。
 * info は計算エンジンの fractal3d_info、光線は o + t d（t ∈ [t0, t1]）、pixel は距離 1 での 1 画素の大きさ。
 * 結果: [t, 歩数, x, y, z, 法線 3 つ, マンデルバルブの脱出までの回数] / 当たらない・WASM の準備待ち（null。準備は始める）
 */
export function deRay(info: number[], o: number[], d: number[], t0: number, t1: number, pixel: number): Float64Array | null {
  if (!ready(() => {})) return null
  try {
    const out = de_ray(new Float64Array(info), new Float64Array(o), new Float64Array(d), t0, t1, pixel)
    return out.length >= 9 ? out : null
  } catch {
    return null
  }
}

/**
 * 脱出時間の図（文書 3 の F2）の点 (x, y) の回数（画面のスレッドの WASM で、基準の実装を 1 点だけ）。
 * 結果: 脱出した回数 n となめらかにした回数 ν（脱出しなければ n = −1）と上限 N / 計算できない（'none'）/ WASM の準備待ち（null）
 */
export function escapePick(v: PickView, x: number, y: number, radius: number, onReady: () => void): { n: number; nu: number; max: number } | 'none' | null {
  if (!ready(onReady)) return null
  try {
    definitions(v.defs ? `${v.defs}\n${v.source}` : v.source)
    const out = escape_pick(v.source, Object.keys(v.params).join(','), new Float64Array(Object.values(v.params).flatMap((p) => [p.re, p.im])), x, y, radius)
    if (out.length < 3) return 'none'
    return { n: out[0], nu: out[1], max: out[2] }
  } catch {
    return 'none'
  }
}

/**
 * 敷き詰め {p, q}（文書 3 の Y1）の点 (x, y) の値（画面のスレッドの WASM で、折り返しの基準の実装を 1 点だけ）。model は 0 円板・1 上半平面。
 * 結果: 双曲平面の外（outside）か、基本の三角形に入ったか・三角形の偶奇・多角形の中心と原点の多角形の中心の距離・内接円の半径・幾何（−1 双曲・0 平面・1 球）・
 * 折り返しの組の数 / 計算できない（'none'）/ WASM の準備待ち（null）
 */
export function tilingPick(
  v: PickView,
  x: number,
  y: number,
  model: number,
  onReady: () => void,
): { outside: true } | { outside: false; done: boolean; parity: number; dist: number; inradius: number; g: number; steps: number } | 'none' | null {
  if (!ready(onReady)) return null
  try {
    definitions(v.defs ? `${v.defs}\n${v.source}` : v.source)
    const out = tiling_pick(v.source, Object.keys(v.params).join(','), new Float64Array(Object.values(v.params).flatMap((p) => [p.re, p.im])), x, y, model)
    if (out.length === 1 && out[0] === -1) return { outside: true }
    if (out.length < 6) return 'none'
    return { outside: false, done: out[0] === 1, parity: out[1], dist: out[2], inradius: out[3], g: out[4], steps: out[5] }
  } catch {
    return 'none'
  }
}

/**
 * ニュートン法の図（文書 3 の F3）の点 (x, y) を始点にした行き先（画面のスレッドの WASM で、基準の実装を 1 点だけ）。
 * 結果: 着いた回数 k・なめらかにした回数 ν・着いた根 (re, im)（N 回までに着かなければ k = −1）と上限 N / 計算できない（'none'）/ WASM の準備待ち（null）
 */
export function newtonPick(v: PickView, x: number, y: number, onReady: () => void): { k: number; nu: number; max: number; re: number; im: number } | 'none' | null {
  if (!ready(onReady)) return null
  try {
    definitions(v.defs ? `${v.defs}\n${v.source}` : v.source)
    const out = newton_pick(v.source, Object.keys(v.params).join(','), new Float64Array(Object.values(v.params).flatMap((p) => [p.re, p.im])), x, y)
    if (out.length < 3) return 'none'
    return { k: out[0], nu: out[1], max: out[2], re: out[3] ?? NaN, im: out[4] ?? NaN }
  } catch {
    return 'none'
  }
}

/**
 * 収束の図（文書 3 の F6 の 3）の点 (x, y) を初項の点にした行き先（画面のスレッドの WASM で、基準の実装を 1 点だけ）。
 * 結果: 着いた回数 k・ν・上限 N・周期 p・収束先 (re, im)（周期軌道なら偏角の最も小さい点。着かなければ k = −1）/ 計算できない（'none'）/ WASM の準備待ち（null）
 */
export function convergePick(
  v: PickView,
  x: number,
  y: number,
  onReady: () => void,
): { k: number; nu: number; max: number; p: number; re: number; im: number } | 'none' | null {
  if (!ready(onReady)) return null
  try {
    definitions(v.defs ? `${v.defs}\n${v.source}` : v.source)
    const out = converge_pick(v.source, Object.keys(v.params).join(','), new Float64Array(Object.values(v.params).flatMap((p) => [p.re, p.im])), x, y)
    if (out.length < 3) return 'none'
    return { k: out[0], nu: out[1], max: out[2], p: out[3] ?? 1, re: out[4] ?? NaN, im: out[5] ?? NaN }
  } catch {
    return 'none'
  }
}

/**
 * 行のドラッグの取っ手（文書 6 の N4。計算エンジンの形のまま。dragPoints.ts の decodeHandles で読む）。
 * sliders はスライダーの名前と範囲。WASM の準備待ちなら null
 */
export function dragHandleData(v: PickView, sliders: { name: string; min: number; max: number }[], onReady: () => void): Float64Array | null {
  if (!ready(onReady)) return null
  try {
    const [source, pn, pv, ...rest] = pickArgs(v)
    return drag_handles(source, pn, pv, sliders.map((s) => s.name).join(','), new Float64Array(sliders.flatMap((s) => [s.min, s.max])), ...rest)
  } catch {
    return new Float64Array(0)
  }
}

/**
 * 商の類の点をつまんで動かしたときの、スライダーの新しい値（文書 27 の NQ4。core/src/views/quotient/moves.rs の answer）。
 * p はカーソルの下の点（3D の貼った形ではカメラの場所）、dir は視線の向き（2D は [0, 0, 0]）、held・start はつまみ始めの点の場所と値、seen はその点が
 * 手前に見えていたか（1 回目の答えの '@seen' を渡し続ける）。WASM の準備待ち・動かせないなら null
 */
export function quotientMove(
  v: PickView,
  h: { names: readonly (string | null)[]; glued: boolean },
  at: { p: readonly number[]; dir: readonly number[]; held: readonly number[]; start: readonly number[]; seen?: number },
): Record<string, number> | null {
  if (!ready(() => {})) return null
  const args = [h.names.map((n) => n ?? '').join(','), h.glued ? 'glued' : 'flat', at.p.join(','), at.dir.join(','), at.held.join(','), at.start.join(','), ...(at.seen === undefined ? [] : [at.seen])].join(';')
  try {
    definitions(v.defs ? `${v.defs}\n${v.source}` : v.source)
    const values = new Float64Array(Object.values(v.params).flatMap((p) => [p.re, p.im]))
    const answer = view_ask('quotient', args, v.source, Object.keys(v.params).join(','), values)
    try {
      return JSON.parse(answer.head()) as Record<string, number>
    } finally {
      answer.free()
    }
  } catch {
    return null
  }
}

/**
 * 写像の行で点を写した先（文書 25 の FV14b。core/src/views/image_pane.rs の points）。本体の点と同じコマで小窓に描くため、画面のスレッドで計算する。
 * 計算の準備待ち・写像でないなら null
 */
export function imagePoints(v: Pick<PickView, 'source' | 'defs' | 'params'>, points: readonly (readonly [number, number])[]): ImagePoint[] | null {
  return imageAnswer(v, points, false)?.ok ?? null
}

/** 点 1 つの、等角の破れの文（F_z・F_z̄・比。core/src/views/map_checks.rs） */
export function imageBend(v: Pick<PickView, 'source' | 'defs' | 'params'>, point: readonly [number, number]): string | null {
  return imageAnswer(v, [point], true)?.bends?.[0] ?? null
}

function imageAnswer(v: Pick<PickView, 'source' | 'defs' | 'params'>, points: readonly (readonly [number, number])[], bends: boolean): { ok: ImagePoint[]; bends?: string[] } | null {
  if (!ready(() => {})) return null
  try {
    definitions(v.defs ? `${v.defs}\n${v.source}` : v.source)
    const values = new Float64Array(Object.values(v.params).flatMap((p) => [p.re, p.im]))
    const answer = view_ask('imagepane', `points;${points.map((p) => p.join(',')).join(',')}${bends ? ';1' : ''}`, v.source, Object.keys(v.params).join(','), values)
    try {
      return JSON.parse(answer.head()) as { ok: ImagePoint[]; bends?: string[] }
    } finally {
      answer.free()
    }
  } catch {
    return null
  }
}

/**
 * 複素数の行（complexRow.ts の map の文 `f(z)=…`・`z↦f(z)`）の、点ごとの値。値の無い点（極など）は null。
 * 計算の準備待ちなら null（準備ができたら onReady を呼ぶ）
 */
export function planeValues(
  v: Pick<PickView, 'source' | 'defs' | 'params'>,
  points: readonly (readonly [number, number])[],
  onReady: () => void,
): { ok: ([number, number] | null)[] } | { error: string } | null {
  if (!ready(onReady)) return null
  if (points.length === 0) return { ok: [] }
  try {
    definitions(v.defs ? `${v.defs}\n${v.source}` : v.source)
    const values = new Float64Array(Object.values(v.params).flatMap((p) => [p.re, p.im]))
    const answer = view_ask('imagepane', `points;${points.map((p) => p.join(',')).join(',')}`, v.source, Object.keys(v.params).join(','), values)
    try {
      return { ok: (JSON.parse(answer.head()) as { ok: (number[] | null)[] }).ok.map((p) => p && [p[0], p[1]]) }
    } finally {
      answer.free()
    }
  } catch (e) {
    return { error: e instanceof Error ? e.message : String(e) }
  }
}

/** 複素数の行の、枝を続けた値・枝分かれの点・逆像（core/src/views/complex_row.rs）。準備待ち・計算できない行は null */
export function complexRowAsk(v: Pick<PickView, 'source' | 'defs' | 'params'>, args: string, onReady: () => void): unknown {
  if (!ready(onReady)) return null
  try {
    definitions(v.defs ? `${v.defs}\n${v.source}` : v.source)
    const values = new Float64Array(Object.values(v.params).flatMap((p) => [p.re, p.im]))
    const answer = view_ask('complexrow', args, v.source, Object.keys(v.params).join(','), values)
    try {
      return JSON.parse(answer.head())
    } finally {
      answer.free()
    }
  } catch {
    return null
  }
}

/**
 * 面の式の欄（文書 10 の SL10・D17）: 1 次式の面 a·p = d の係数 [a_1, a_2, a_3, d]（names は表示中の 3 つの座標の計算エンジンの名前。
 * 設定の軸の順）。書いた文字は LaTeX（\sqrt{3} など）でも、そのままの文字（sqrt(3)）でもよい。
 * 結果: 係数 / 誤りの説明 / WASM の準備待ち（null）
 */
export function evalPlane(text: string, names: readonly [string, string, string], onReady: () => void): { a: [number, number, number]; d: number } | { error: string } | null {
  const src = (text.includes('\\') ? latexToText(text) : text).trim()
  if (src === '') return { error: '1 次式で書いてください（例: x+y+z=0）' }
  if (!ready(onReady)) return null
  try {
    const v = plane_of(src, names.join(','))
    return { a: [v[0], v[1], v[2]], d: v[3] }
  } catch (e) {
    return { error: e instanceof Error ? e.message : String(e) }
  }
}

/** 画面のスレッドの WASM を読み込んでおく（深い拡大に入れる 2D になったとき。止まったときにすぐ中心を動かせるように。文書 3 の K1） */
/**
 * 行をまたぐ結び目の図（#369）: ⚙「結び目の図」の行の切る前の線をつないだもの・行ごとの数・切れ目の長さから、行ごとに切った線
 * （計算エンジンの knot_cut_rows。画面のスレッドの WASM で）。WASM の準備がまだなら null（準備ができたら onReady を呼ぶ）
 */
export function knotCutRows(lines: Float32Array, lens: Uint32Array, gaps: Float64Array, onReady: () => void): { positions: Float32Array; lens: Uint32Array } | null {
  if (!ready(onReady)) return null
  const cut = knot_cut_rows(lines, lens, gaps)
  try {
    return { positions: cut.take_positions(), lens: cut.lens }
  } finally {
    cut.free()
  }
}

export function warmWasm(onReady: () => void = () => {}) {
  if (ready(onReady)) onReady()
}

/**
 * 深い拡大の中心の文字列を動かす（文書 3 の K1。計算エンジンの deep_move。幅 = wm · 10^we を 1 とした (dx, dy)）。
 * WASM がまだなら読み込みを始めて空（そのときは動かさず、次に止まったときに動かす）
 */
export function deepMove(re: string, im: string, wm: number, we: number, dx: number, dy: number): string[] {
  if (!ready(() => {})) return []
  try {
    return deep_move(re, im, wm, we, dx, dy)
  } catch {
    return []
  }
}

/** 深い拡大の中心の文字列を、幅 wm · 10^we の画面に出す桁数（小数点以下 = 幅の位 + extra）に四捨五入（WASM がまだ・読めなければそのまま） */
export function deepFormat(s: string, wm: number, we: number, extra: number): string {
  if (wasm !== 'ready') return s
  try {
    return deep_format(s, wm, we, extra) || s
  } catch {
    return s
  }
}

/**
 * 線形写像の行（文書 14）の鍵だけを今のパラメータで作り直す（文書 18 の PP8。小窓の点を動かしている間、行の計算を頼まずに鍵を替える）。
 * source は計算エンジンの式（`@linear(…)`）、defs はほかの行の定義（行列の名前）、staged は「順に写す」。
 * 結果: 鍵の並び（計算エンジンの linear_keys と同じ）・回転として動かす道の数（linear_turns）・潰れる s（linear_collapse）。
 * WASM の準備がまだ・読めなければ null（呼んだ側が計算を頼む）
 */
export function linearKeysNow(source: string, params: Record<string, ParamValue>, defs: string, staged: boolean): { keys: Float64Array; turns: Float64Array; collapse: number[] } | null {
  if (!ready(() => {})) return null
  try {
    definitions(defs)
    const raw = linear_keys_now(source, Object.keys(params).join(','), new Float64Array(Object.values(params).flatMap((p) => [p.re, p.im])), staged)
    const parts: Float64Array[] = []
    let k = 0
    for (let j = 0; j < 3; j++) {
      const n = raw[k]
      if (!(n >= 0) || k + 1 + n > raw.length) return null
      parts.push(raw.slice(k + 1, k + 1 + n))
      k += 1 + n
    }
    return { keys: parts[0], turns: parts[1], collapse: Array.from(parts[2]) }
  } catch {
    return null
  }
}

/** 式で決めた表示範囲の外枠。点の座標は、下と上の並び（lo・hi）と同じ順 */
export interface RegionScene {
  /** 範囲を必ず含む小さい箱 */
  lo: number[]
  hi: number[]
  /** 境目の代表の線（線分ごとに 2 点） */
  frame: Float64Array
  /** 範囲を包む面（座標 axes の 3 つ。axes を渡したときだけ） */
  shell: { positions: Float32Array; indices: Uint32Array } | null
  /** ばらばらの線分の、範囲の中の部分 */
  cut: (ends: number[], size: number) => number[]
}
/** region は PlotRequest.region と同じ文。WASM の準備待ちなら null、読めない式ならそのわけ、範囲が無ければ空の文字 */
export function regionScene(region: string, defs: string, params: Record<string, ParamValue>, lo: Float64Array, hi: Float64Array, axes: readonly number[] | null, onReady: () => void): RegionScene | string | null {
  if (!ready(onReady)) return null
  const names = Object.keys(params).join(',')
  const values = new Float64Array(Object.values(params).flatMap((p) => [p.re, p.im]))
  const within = <T>(run: () => T): T => {
    try {
      clip_region_set(region, defs, names, values)
      return run()
    } finally {
      clip_region_set('', '', '', new Float64Array(0))
    }
  }
  try {
    return within(() => {
      const box = clip_region_box(lo, hi)
      if (box.length === 0) return ''
      const n = lo.length
      const raw = axes ? clip_region_shell(lo, hi, Uint32Array.from(axes)) : null
      const count = raw?.[0] ?? 0
      return {
        lo: Array.from(box.slice(0, n)),
        hi: Array.from(box.slice(n, 2 * n)),
        frame: clip_region_frame(lo, hi),
        shell: raw && count > 0 ? { positions: Float32Array.from(raw.subarray(1, 1 + 3 * count)), indices: Uint32Array.from(raw.subarray(1 + 3 * count)) } : null,
        cut: (ends: number[], size: number) => within(() => Array.from(clip_region_segments(Float64Array.from(ends), size))),
      }
    })
  } catch (e) {
    return e instanceof Error ? e.message : String(e)
  }
}
