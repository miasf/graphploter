/**
 * 3 つの断面（文書 30 の DF12）の、画面に依らない部分: 行の見分け・十字と座標の対応・小窓の配置・計算の頼みの作り方・点の値の文・3D の印。
 * 小窓は views/TripleSlices.svelte（3 つの枠・十字）と views/SlicePane.svelte（1 枚の断面）、⚙ は views/TripleSlicesSettings.svelte。
 *
 * - 十字の点は、表示中の座標（横, 奥, 縦）の値 3 つ。平面と画面の軸の対応は、1 枚の断面（flatSlice.ts）と同じ巡回
 *   （xy: 横 x・縦 y、yz: 横 y・縦 z、zx: 横 z・縦 x）なので、同じ位置の 1 枚の断面と同じ図になる
 * - ⚙ の値は画面だけの鍵（panel.…）。入れても・十字を動かしても、行の本体の図は計算し直さない
 * - 断面を出す行が 2 つ以上あれば、3 つの小窓に重ねて描き、十字は共通（crossWrites・changedCross）
 */
import type { Domain, PlotItem, PlotRequest } from './types'
import type { SceneData, SceneLayer } from './views/scene.ts'
import { PLOT_LOCAL, PLOT_NO_REFINE, PLOT_POI, PLOT_PREVIEW, PLOT_THOROUGH } from './types.ts'
import { cycle, cycleDomain, planeRange, uncycle, type FlatPlane } from './flatSlice.ts'
import { planeDomain, type Rect } from './flatView.ts'

export type P3 = [number, number, number]

/** ⚙ の鍵 */
export const TRIPLE_ON = 'panel.slices'
/** 十字の位置（表示中の座標の横・奥・縦。無ければ設定の箱の中心） */
export const TRIPLE_AT = ['panel.sliceX', 'panel.sliceY', 'panel.sliceZ'] as const
/** 小窓の大きさ（無ければ小） */
export const TRIPLE_SIZE = 'panel.sliceSize'
/** 1 つだけ大きく見る平面（無ければ 3 つ並べる）。狭い画面では、今見ている 1 枚 */
export const TRIPLE_BIG = 'panel.sliceBig'
/** 枠の置き場（空いている幅・高さの割合 0〜1。無ければ左下） */
export const TRIPLE_LEFT = 'panel.sliceLeft'
export const TRIPLE_TOP = 'panel.sliceTop'

export type TripleSize = 's' | 'm' | 'l'
export const TRIPLE_SIZES: readonly TripleSize[] = ['s', 'm', 'l']

/** 並べる順（xy・yz・zx） */
export const TRIPLE_PLANES: readonly FlatPlane[] = [2, 0, 1]
/** 平面の色（枠・十字・3D の面でそろえる。xy 青・yz 赤・zx 緑） */
export const PLANE_COLORS: Readonly<Record<FlatPlane, string>> = { 2: '#2d70b3', 0: '#c74440', 1: '#388c46' }

type Row = Pick<PlotItem, 'latex' | 'kind' | 'error' | 'param' | 'integralOf' | 'valuePaint' | 'value'> & { view?: PlotItem['view'] }

// ---- 行 ----

/** 3D 表示での種類の文: 3 変数の関数・w = f の値・陰関数の面・立体・陽関数の面 */
const SOLID_KIND = /^(?:陰関数(?!の曲線)|不等式の領域|範囲で重ねた|3 変数の関数|\S+ の値の伝達関数|\S+ の値で断面を塗り分け|複素数の陰関数の F|[xyz] = f\([xyz], [xyz]\))/
/** 2D 表示での種類の文（同じ行の断面） */
const FLAT_KIND = /^(?:陰関数|不等式の領域|範囲で重ねた|3 変数の関数|\S+ の値で塗り分け|\S+ = f\(.*\) の切り口)/
/** 座標 3 つの組の条件で書いた集合 */
const TRIPLE_SET = /\\\{\s*(?:\\left)?\([^()]*,[^()]*,[^()]*\)\s*(?:\\in[^|]*)?\\mid/
/** z の文字（命令の名前の中でない） */
const HAS_Z = /(?:^|[^A-Za-z\\])(?:\\(?:left|right|cdot|times|le|ge|lt|gt|pi)(?![A-Za-z]))*z(?![A-Za-z])|[xyw\d)}]z/

/** ⚙「3 つの断面」を出す行か（もう入れてある行には、いつも出す） */
export function canSlice(item: Row): boolean {
  if (item.param || item.integralOf !== undefined) return false
  if (item.view?.[TRIPLE_ON] === true) return true
  if (item.error || !item.kind || item.value) return false
  if (/ の定義/.test(item.kind)) return TRIPLE_SET.test(item.latex)
  if (item.valuePaint) return !/^z = f/.test(item.kind)
  // 2D 表示では、縦の座標を使わない円などの行には出さない
  if (/曲線|（2D）|切り口|断面の値|塗り分け/.test(item.kind) && !/断面を塗り分け/.test(item.kind)) return FLAT_KIND.test(item.kind) && HAS_Z.test(item.latex)
  return SOLID_KIND.test(item.kind)
}

/** 3 つの断面に描く行: 入れてあって、見えていて、誤りの無い行（上から順に重ねる） */
export function slicedRows<T extends Row & { visible: boolean }>(items: readonly T[]): T[] {
  return items.filter((it) => it.visible && !it.error && !it.param && it.integralOf === undefined && it.view?.[TRIPLE_ON] === true)
}

// ---- 十字の点と、小窓の座標 ----

const sides = (d: Domain): [number, number][] => [
  [d.xmin, d.xmax],
  [d.ymin, d.ymax],
  [d.zmin, d.zmax],
]

/** 設定の箱の中心 */
export function boxCenter(box: Domain): P3 {
  return sides(box).map(([a, b]) => (a + b) / 2) as P3
}

/** 行の十字の点（無い・壊れている座標は箱の中心） */
export function crossOf(view: PlotItem['view'], box: Domain): P3 {
  const mid = boxCenter(box)
  return TRIPLE_AT.map((key, k) => {
    const v = view?.[key]
    return typeof v === 'number' && Number.isFinite(v) ? v : mid[k]
  }) as P3
}

/** 点 at の、平面 plane の小窓での位置 [横, 縦] と、断面の位置（面に垂直な座標） */
export function inPlane(at: P3, plane: FlatPlane): { u: number; v: number; depth: number } {
  const [u, v, depth] = cycle(at, plane)
  return { u, v, depth }
}

/** 平面 plane の小窓で十字を [横, 縦] = (u, v) へ動かした点（面に垂直な座標はそのまま） */
export function movedInPlane(at: P3, plane: FlatPlane, u: number, v: number): P3 {
  return uncycle([u, v, cycle(at, plane)[2]], plane)
}

/** 小窓の画素（左上が 0）→ 平面の座標。r は小窓に映っている範囲 */
export function fromPixel(r: Rect, w: number, h: number, px: number, py: number): [number, number] {
  return [r.x0 + (px / w) * (r.x1 - r.x0), r.y1 - (py / h) * (r.y1 - r.y0)]
}

/** 平面の座標 → 小窓の画素 */
export function toPixel(r: Rect, w: number, h: number, u: number, v: number): [number, number] {
  return [((u - r.x0) / (r.x1 - r.x0)) * w, ((r.y1 - v) / (r.y1 - r.y0)) * h]
}

/** 座標の刻み: 範囲の幅の 1/500 より細かい、きりの良い数（10 のべき） */
export function crossStep(span: number): number {
  return span > 0 && Number.isFinite(span) ? 10 ** Math.floor(Math.log10(span / 500) + 1e-9) : 1e-3
}

/** 箱の中に収めて、刻みに丸めた点（小窓で動かしたとき。数の欄・スライダーで決めた値は丸めず、箱の外でもそのまま） */
export function snapCross(at: P3, box: Domain): P3 {
  return at.map((x, k) => {
    const [lo, hi] = sides(box)[k]
    const step = crossStep(hi - lo)
    const digits = Math.max(0, -Math.round(Math.log10(step)))
    const v = Number((Math.round(Math.min(hi, Math.max(lo, x)) / step) * step).toFixed(Math.min(digits, 12)))
    return v === 0 ? 0 : v
  }) as P3
}

/** 矢印キーで動かす量（範囲の幅の 1/100、Shift で 1/10）。動かないキーなら null */
export function keyMove(key: string, shift: boolean, box: Domain, plane: FlatPlane): [number, number] | null {
  const dir = ({ ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowDown: [0, -1], ArrowUp: [0, 1] } as Record<string, [number, number]>)[key]
  if (!dir) return null
  const [h, v] = cycle(sides(box) as [[number, number], [number, number], [number, number]], plane)
  const part = shift ? 0.1 : 0.01
  return [dir[0] * part * (h[1] - h[0]), dir[1] * part * (v[1] - v[0])]
}

// ---- 十字を書き込む ----

/**
 * 行の十字を at にするときの書き込み。欄の式がスライダーの名前ちょうど（`a`）なら、式は残してそのスライダーを動かす。
 * ほかの式（`2a` など）の欄は、数に替える（patch。書き込む側が式を外す。1 枚の断面の位置の欄と同じ）。変わらない座標は書かない
 */
export function crossWrites(
  row: Pick<PlotItem, 'view' | 'fieldExprs'>,
  at: P3,
  box: Domain,
  isSlider: (latex: string) => string | null,
): { patch: Record<string, number>; sliders: Record<string, number> } {
  const now = crossOf(row.view, box)
  const patch: Record<string, number> = {}
  const sliders: Record<string, number> = {}
  TRIPLE_AT.forEach((key, k) => {
    if (now[k] === at[k] && row.view?.[key] !== undefined) return
    const expr = row.fieldExprs?.[`view.${key}`]
    const name = expr === undefined ? null : isSlider(expr)
    if (name !== null) {
      if (now[k] !== at[k]) sliders[name] = at[k]
    } else patch[key] = at[k]
  })
  return { patch, sliders }
}

/**
 * 重ねている行の十字は共通: 前にそろえた点 last と違う行があれば、その点（⚙ の欄・スライダーで動いた行に、ほかの行を合わせる）。
 * 初めて（last が無い）なら、いちばん上の行の点
 */
export function changedCross(rows: readonly Pick<Row, 'view'>[], box: Domain, last: P3 | null): P3 {
  const all = rows.map((r) => crossOf(r.view, box))
  const same = (a: P3, b: P3) => a.every((v, k) => v === b[k])
  return (last && all.find((p) => !same(p, last))) ?? all[0] ?? boxCenter(box)
}

// ---- 配置 ----

const MARGIN = 8
const GAP = 4
/** 枠の上（題・ボタン）と、下（点の座標 1 行）の高さ。値は行ごとに 1 行 */
export const HEAD_PX = 28
/** 指の画面: 44 px のボタンの段と、ボタン 5 つが並ぶ枠の幅（1 枚ずつのとき） */
export const TOUCH_HEAD_PX = 48
export const TOUCH_MIN_W = 252
export const LINE_PX = 18
const SIDES: Record<TripleSize, number> = { s: 168, m: 232, l: 320 }

export function tripleSize(view: PlotItem['view']): TripleSize {
  const v = view?.[TRIPLE_SIZE]
  return v === 'm' || v === 'l' ? v : 's'
}

/** 大きく見ている平面（無ければ null） */
export function tripleBig(view: PlotItem['view']): FlatPlane | null {
  const v = view?.[TRIPLE_BIG]
  return v === 0 || v === 1 || v === 2 ? v : null
}

export interface TripleLayout {
  /** 枠の左上（グラフの見えている所の左上から。CSS px） */
  left: number
  top: number
  w: number
  h: number
  /** 小窓の 1 辺 */
  side: number
  /** 出す平面（1 つだけなら 1 個） */
  planes: FlatPlane[]
  /** 枠を動かせる幅・高さ */
  free: [number, number]
}

/**
 * 枠の大きさと場所。w・h はグラフの見えている所、lines は値の行の数。狭い画面では 1 枚ずつ（切り替え式）。
 * 図に収まらなければ小窓を小さくする（下限 96）
 */
export function tripleLayout(w: number, h: number, narrow: boolean, view: PlotItem['view'], lines: number, touch = false): TripleLayout {
  const size = tripleSize(view)
  const big = tripleBig(view)
  const planes: FlatPlane[] = narrow ? [big ?? 2] : big !== null ? [big] : [...TRIPLE_PLANES]
  const extra = (touch ? TOUCH_HEAD_PX : HEAD_PX) + (1 + lines) * LINE_PX + 6
  // 1 つだけ大きく見るときは、3 つ並べたときの幅まで
  const want = !narrow && big !== null ? 2 * SIDES[size] + GAP : SIDES[size]
  const n = planes.length
  const fit = Math.min((w - 2 * MARGIN - (n + 1) * GAP) / n, h - 2 * MARGIN - extra)
  const side = Math.round(Math.max(96, Math.min(want, fit)))
  const [fw, fh] = [Math.max(touch ? Math.min(TOUCH_MIN_W, w - 2 * MARGIN) : 0, n * side + (n + 1) * GAP), side + extra]
  const free: [number, number] = [Math.max(0, w - 2 * MARGIN - fw), Math.max(0, h - 2 * MARGIN - fh)]
  const share = (key: string, initial: number) => {
    const v = view?.[key]
    return typeof v === 'number' && Number.isFinite(v) ? Math.min(1, Math.max(0, v)) : initial
  }
  return { left: MARGIN + share(TRIPLE_LEFT, 0) * free[0], top: MARGIN + share(TRIPLE_TOP, 1) * free[1], w: fw, h: fh, side, planes, free }
}

/** 枠を (dx, dy) だけ引いた後の置き場の鍵の値（始めの場所 from は px） */
export function draggedPlace(from: { left: number; top: number }, dx: number, dy: number, free: readonly [number, number]): Record<string, number> {
  const share = (v: number, room: number) => (room > 0 ? Math.round((1000 * Math.min(room, Math.max(0, v - MARGIN))) / room) / 1000 : 0)
  return { [TRIPLE_LEFT]: share(from.left + dx, free[0]), [TRIPLE_TOP]: share(from.top + dy, free[1]) }
}

// ---- 計算の頼み ----

/** 小窓の頼みの式の番号（計算担当が式ごとに覚える形を、本体・隅の図の頼みと取り違えないように） */
export const SLICE_ID_BASE = 2 ** 28
export const sliceId = (itemId: number, plane: FlatPlane): number => SLICE_ID_BASE + 3 * itemId + plane

/** 小窓の細かさ（本体の 1/2。大きく見るときは本体と同じ） */
export function sliceSizes(res: number, ires: number, side: number): { res: number; ires: number } {
  return side >= 300 ? { res, ires } : { res: Math.max(20, Math.round(res / 2)), ires: Math.max(16, Math.round(ires / 2)) }
}

export interface SliceSpec {
  plane: FlatPlane
  /** 十字の点 */
  at: P3
  /** 設定の箱（表示中の座標の順。巡回させない） */
  box: Domain
  /** 小窓に映っている範囲（横・縦） */
  rect: Rect
  sizes: { res: number; ires: number }
  /** 動かしている間か（粗い計算） */
  moving: boolean
  /** 小さい成分も探すか（設定。本体の頼みと同じ） */
  thorough: boolean
}

/** 行の ⚙ のうち、本体の xy の図に重ねるだけのもの（周波数の図・直線の積分の図。文書 30 の DF9）を外す。残すと、xy の小窓で切り口の線が色の図に隠れる */
const sliceView = (view: string) => view.split('\n').filter((l) => !l.startsWith('pf')).join('\n')

/**
 * 平面 1 枚の頼み: 行の最後の頼み base（式・スライダー・定義・回転・4 次元の断面の値）を、1 枚の断面の頼み（flatSlice.ts の flatRequestSpace）と同じ形にする。
 * base の axes は巡回させない並び（App の sliceBase）。画面の画素で決まるもの・調べもの（関係の判定・重なりの回数など）は外す
 */
export function sliceRequest(base: PlotRequest, s: SliceSpec): PlotRequest {
  const {
    field: _f, strip: _s, poiOnly: _p, sliceArea: _a, volume: _v, inset: _i, flow: _w, aspect: _as, log: _l, surface: _su, knotGap: _k, flatPos: _c,
    relation: _r, relationCounts: _rc, boundary: _b, multiplicity: _m, branches: _br, convex: _co, classes: _cl, section: _se, skipVolumeGradient: _sk,
    ...rest
  } = base
  const box = cycleDomain(s.box, s.plane)
  const depth = inPlane(s.at, s.plane).depth
  const flags = base.flags & ~(PLOT_NO_REFINE | PLOT_PREVIEW | PLOT_LOCAL | PLOT_POI | PLOT_THOROUGH)
  return {
    ...rest,
    ...(base.view === undefined ? {} : { view: sliceView(base.view) }),
    itemId: sliceId(base.itemId, s.plane),
    domain: planeDomain(s.rect, box),
    home: box,
    resolution: s.sizes.res,
    implicitResolution: s.sizes.ires,
    space: { ...base.space, axes: cycle(base.space.axes as P3, s.plane) },
    cut: null,
    flat: true,
    flatSlice: true,
    ...(depth !== 0 ? { flatPos: depth } : {}),
    flags: flags | (s.moving ? PLOT_NO_REFINE : s.thorough ? PLOT_THOROUGH : 0),
  }
}

/** 行が使うスライダーだけの値（十字だけに結んだスライダーが動いても、図は同じ） */
const usedOnly = (params: PlotRequest['params'], used: readonly string[]) => Object.entries(params).filter(([name]) => used.includes(name))

/** 頼みの鍵: 位置・細かさ・動かしている間の印・行が使わないスライダー（used が使う名前）のほかの全部（位置だけが変わったかを見る） */
export function sliceKey(req: PlotRequest, used: readonly string[]): string {
  const { requestId: _r, flatPos: _c, resolution: _n, implicitResolution: _i, flags, params, ...rest } = req
  return JSON.stringify([flags & ~(PLOT_NO_REFINE | PLOT_THOROUGH), usedOnly(params, used), rest])
}

/** ためた格子（sliceVolume.ts）の印: 平面・位置・映っている範囲・細かさによらず、式・スライダー・空間・箱が同じなら同じ */
export function gridStamp(base: PlotRequest, box: Domain, used: readonly string[]): string {
  const s = base.space
  return JSON.stringify([base.source, usedOnly(base.params, used), base.definitions, base.view, base.hidden, base.coord, base.stacks, s.axes, s.slice, s.ranges, s.rotation, s.center, s.perspective, box])
}

/** 平面 plane の位置が、設定の箱の外か（断面は描くが、3D の面は出ない） */
export function outside(at: P3, box: Domain, plane: FlatPlane): boolean {
  const [lo, hi] = planeRange(box, plane)
  const d = inPlane(at, plane).depth
  return d < lo || d > hi
}

// ---- 点の値 ----

/** 計算エンジンの答え（core/src/views/slice_point.rs） */
export interface Reading {
  what: 'value' | 'sides' | 'region' | 'height'
  value: number | null
  inside: boolean | null
  edge: boolean
}

/** 値の頼みの引数（点・空間）。頼みの空間は、図と同じ回転・断面の値 */
export function readingArgs(at: P3, space: PlotRequest['space']): string {
  return [at, [space.dims], space.axes, space.slice.slice(0, space.dims), space.rotation, space.center].map((v) => v.join(',')).join(';')
}

/** 数の文（4 桁ほど。マイナスは −） */
export function numberText(v: number): string {
  const s = v === 0 ? '0' : Math.abs(v) >= 1e5 || Math.abs(v) < 1e-4 ? v.toExponential(3).replace(/\.?0+e/, 'e') : String(Number(v.toPrecision(5)))
  return s.replace(/-/g, '−')
}

export function readingText(r: Reading): string {
  if (r.what === 'region') return r.edge ? '境目の上' : r.inside === null ? '分かりません' : r.inside ? '中' : '外'
  if (r.value === null) return '値がありません'
  const v = numberText(r.value)
  if (r.what === 'value') return `値 ${v}`
  return r.what === 'sides' ? `左辺 − 右辺 = ${v}` : `面との差 ${v}`
}

/** 点の座標の文「(x, y, z) = (0.5, −1, 0)」 */
export function crossText(at: P3, names: readonly string[]): string {
  return `(${names.join(', ')}) = (${at.map(numberText).join(', ')})`
}

// ---- 本体の図の印 ----

const sceneOf = (parts: { lines?: number[][]; points?: number[]; fills?: number[] }): SceneData => {
  const data: number[] = []
  const layer = (p: readonly number[], role: SceneLayer['role']): SceneLayer => {
    const at = data.length
    data.push(...p)
    return { role, tone: 0, name: '', at, n: p.length, values: null, range: null, palette: 'value', pieces: [], tags: [], pick: '' }
  }
  const lines = (parts.lines ?? []).map((p) => layer(p, 'main'))
  const points = parts.points ? [layer(parts.points, 'result')] : []
  const fills = parts.fills ? [layer(parts.fills, 'main')] : []
  return {
    feature: 'tripleslices', over: true, notes: [], problem: null, lines, points, fills, arrows: { at: data.length, n: 0, items: [] },
    cells: null, labels: [], frames: null, graphs: [], handles: [], actions: [], keep: {}, data: new Float32Array(data),
  }
}

/** 本体（3D）に描く、平面 plane の面（箱で切った長方形と縁）。箱の外なら null */
export function planeScene(at: P3, box: Domain, plane: FlatPlane): SceneData | null {
  if (outside(at, box, plane)) return null
  const [h, v] = cycle(sides(box) as [[number, number], [number, number], [number, number]], plane)
  const p = ([a, b]: [number, number]) => movedInPlane(at, plane, a, b)
  const [a, b, c, d] = ([[h[0], v[0]], [h[1], v[0]], [h[1], v[1]], [h[0], v[1]]] as [number, number][]).map(p)
  return sceneOf({ fills: [a, b, c, a, c, d].flat(), lines: [[a, b, c, d, a].flat()] })
}

/** 本体（3D）に描く、十字の線（箱の端から端まで）と点 */
export function crossScene(at: P3, box: Domain): SceneData {
  const lines = sides(box).map(([lo, hi], k) => [lo, hi].flatMap((v) => at.map((x, j) => (j === k ? v : x))))
  return sceneOf({ lines, points: [...at] })
}

/** 本体が平面 main の 2D 表示のときの印: ほかの 2 枚の断面の線と、点（画面の座標） */
export function flatCross(at: P3, box: Domain, main: FlatPlane): SceneData {
  const { u, v } = inPlane(at, main)
  const [h, w] = cycle(sides(box) as [[number, number], [number, number], [number, number]], main)
  return sceneOf({ lines: [[u, w[0], 0, u, w[1], 0], [h[0], v, 0, h[1], v, 0]], points: [u, v, 0] })
}

/** 平面 plane の小窓の縦線（横の座標が一定の面）・横線（縦の座標が一定の面）が表す、もう 2 枚の平面 */
export function crossPlanes(plane: FlatPlane): { vertical: FlatPlane; horizontal: FlatPlane } {
  const [vertical, horizontal] = cycle<FlatPlane>([0, 1, 2], plane)
  return { vertical, horizontal }
}
