/**
 * 写した先の小窓（文書 25 の FV14b）の、画面に依らない部分: 写像の行の見分け・計算エンジンへの頼みの文・答えの読み方・範囲の決め方。
 * 計算は core/src/views/image_pane.rs、頼んで描くのは views/ImagePaneLayer.svelte、⚙ は views/ImagePaneSettings.svelte。
 *
 * 写像の行の ⚙「写した先を小窓に出す」を入れると、本体の格子・図形・点を写した先が小窓（1 つだけ。paramPane.ts）に出る。
 * ⚙ の値は画面だけの鍵（panel.…）なので、入れても、行の本体の図は計算し直さない
 */
import type { SceneData } from './views/scene'
import type { ViewSettings } from './views/settings'
import type { Domain, PlotItem } from './types'

/** ⚙ の鍵（core/src/views/image_pane.rs の SHOWN と同じ） */
export const IMAGE_ON = 'panel.image'
export const IMAGE_AREA = 'panel.imageArea'
export const IMAGE_CIRCLES = 'panel.imageCircles'
/** 回った回数を数える曲線: 'auto'（既定。いちばん上の曲線）・'off'・行の LaTeX */
export const IMAGE_CURVE = 'panel.imageCurve'
/** 数える点（写した先の平面） */
export const IMAGE_ABOUT = ['panel.imageAboutX', 'panel.imageAboutY'] as const

/** 像の検査（core/src/views/map_checks.rs）の色: 無し（検査しない）・'sheets'（重なりの枚数）・'bends'（等角の破れ） */
export const IMAGE_CHECK = 'panel.imageCheck'
/** 検査する領域: 'auto'（既定。いちばん上の領域の行。無ければ見えている範囲）・'view'（見えている範囲）・行の LaTeX */
export const IMAGE_REGION = 'panel.imageRegion'
/** 検査の説明の行の数（計算エンジンの NOTES と同じ。届く前も、この数だけ場所を取る） */
export const CHECK_NOTES = 5

/** 小窓・本体に足す絵の id（行の id と重ならないように） */
export const IMAGE_ID = 2 ** 29
export const GRID_ID = IMAGE_ID - 1
export const CURSOR_ID = IMAGE_ID - 2
export const TURNS_ID = IMAGE_ID - 3
export const CHECK_ID = IMAGE_ID - 4

/** 写像の行の、写した先の答え（PlotItem.image。保存しない） */
export interface ImageInfo {
  /** カーソルの点 → 写した先 */
  cursor?: string
  /** 面積の倍率の範囲と向き */
  area?: string
  /** 回った回数の文 */
  turns?: string
  /** 偏角の移り変わりのグラフのある絵 */
  scene?: SceneData
  /** 像の検査の絵（説明の行と凡例） */
  checks?: SceneData
  /** 検査できないわけ */
  checksProblem?: string
  /** カーソルの点の F_z・F_z̄・比 */
  bend?: string
  /** 検査できる領域の行（⚙ の選択肢） */
  regions?: { latex: string; label: string }[]
  /** 数えられる曲線の行（⚙ の選択肢） */
  curves?: { latex: string; label: string }[]
  /** 描けないわけ */
  problem?: string
}

type Row = Pick<PlotItem, 'latex' | 'kind' | 'scene' | 'error' | 'param'>

const LETTER = String.raw`(?:[A-Za-z]|\\[A-Za-z]+)(?:_(?:\w|\{\w+\}))?`
const PAIR = new RegExp(String.raw`^\s*${LETTER}\s*(?:\\left)?\(\s*${LETTER}\s*,\s*${LETTER}\s*(?:\\right)?\)\s*=`)
const COMPLEX = new RegExp(String.raw`^\s*${LETTER}\s*(?:\\left)?\(\s*(?:z|w|\\zeta)\s*(?:\\right)?\)\s*=`)
const ARROW = /^\s*[A-Za-z]\s*(?:\\colon|:)[^]*\\(?:long)?mapsto/
/** 1 つの数だけを返す 2 変数の関数の種類の文（z = f(x, y)）。平面から平面への写像ではない */
const SCALAR = /[a-z]\d? = [^（）]*\([^()]*,[^()]*\)|の値で塗り分け/

/** ⚙「写した先を小窓に出す」を出す行か（値が組かは種類の文で分かる分だけ見る。分からない行は、入れたときに計算エンジンが理由を言う） */
export function isMapRow(item: Row): boolean {
  if (item.error || item.param) return false
  const kind = item.kind ?? ''
  if (item.scene?.feature === 'imagepane' || /^等角写像/.test(kind) || /^線形写像 .+（2×2）$/.test(kind)) return true
  if (COMPLEX.test(item.latex)) return true
  return (PAIR.test(item.latex) || ARROW.test(item.latex)) && !SCALAR.test(kind) && !/^(?:.* の定義（)?y = /.test(kind)
}

/** 小窓に写した先を出す行: ⚙ を入れてある、見えている写像の行のいちばん上 */
export function imageRow(items: readonly PlotItem[]): PlotItem | undefined {
  return items.find((it) => it.view?.[IMAGE_ON] === true && it.visible && isMapRow(it))
}

export type Rect4 = readonly [number, number, number, number]

/** 本体の格子を写す範囲: 設定の表示範囲が画面に全部入っていればその範囲、拡大・移動してはみ出していれば画面の範囲 */
export function sourceRect(d: Domain, seen: { x0: number; x1: number; y0: number; y1: number } | null): Rect4 {
  const home: Rect4 = [d.xmin, d.xmax, d.ymin, d.ymax]
  if (!seen) return home
  const slack = 1e-6 * Math.max(seen.x1 - seen.x0, seen.y1 - seen.y0)
  const inside = seen.x0 <= home[0] + slack && seen.x1 >= home[1] - slack && seen.y0 <= home[2] + slack && seen.y1 >= home[3] - slack
  // ずっと引いて見ているときは、画面の格子を写す（設定の範囲だけだと、格子が点のように小さくなる）
  const wide = (home[1] - home[0]) / (seen.x1 - seen.x0) < 0.2 && (home[3] - home[2]) / (seen.y1 - seen.y0) < 0.2
  return inside && !wide ? home : [seen.x0, seen.x1, seen.y0, seen.y1]
}

/** 小窓の範囲が変わって、写し直しが要るか（計算の外側の余白は半分の幅。細かさは幅で決まる） */
export function paneMoved(old: Rect4 | null, now: Rect4): boolean {
  if (!old) return true
  const [w, h] = [old[1] - old[0], old[3] - old[2]]
  const zoom = (now[1] - now[0]) / w
  return zoom < 0.6 || zoom > 1.7 || now[0] < old[0] - w / 2 || now[1] > old[1] + w / 2 || now[2] < old[2] - h / 2 || now[3] > old[3] + h / 2
}

/** 図形の行の媒介変数の範囲と文（頼みの 2 行目から） */
const shape = (ranges: Readonly<Record<string, readonly [string, string]>>, source: string) =>
  `\n${Object.entries(ranges).map(([n, [a, b]]) => `${n}=${a},${b}`).join(';')}\n${source}`

export const askGrid = (what: 'grid' | 'circles', from: Rect4, pane: Rect4, step: number, area: boolean, circles: boolean): string =>
  `${what};${from.join(',')};${pane.join(',')};${step};${area ? 1 : 0};${circles ? 1 : 0}`
export const askFigure = (from: Rect4, pane: Rect4, ranges: Readonly<Record<string, readonly [string, string]>>, source: string): string =>
  `figure;${from.join(',')};${pane.join(',')}${shape(ranges, source)}`
export const askTurns = (from: Rect4, pane: Rect4, about: readonly [number, number], ranges: Readonly<Record<string, readonly [string, string]>>, source: string): string =>
  `turns;${from.join(',')};${pane.join(',')};${about.join(',')}${shape(ranges, source)}`
/** 像の検査: 小窓の絵（checks）か本体の絵（checksfrom）。領域の行が無ければ、本体の見えている範囲 */
export const askChecks = (what: 'checks' | 'checksfrom', from: Rect4, pane: Rect4, about: readonly [number, number], bends: boolean, region: { ranges: Readonly<Record<string, readonly [string, string]>>; source: string } | null): string =>
  `${what};${from.join(',')};${pane.join(',')};${about.join(',')};${bends ? 1 : 0}${region ? shape(region.ranges, region.source) : ''}`

/** 点 1 つの写した先: u, v・面積の倍率・小さな円の行き先の長い軸と短い軸（値が無ければ null） */
export type ImagePoint = [number, number, number | null, number | null, number | null] | null

const num = (v: number) => (Math.abs(v) < 5e-7 ? '0' : Math.abs(v) >= 1e5 || Math.abs(v) < 1e-3 ? v.toExponential(2) : String(Number(v.toFixed(Math.abs(v) >= 100 ? 0 : Math.abs(v) >= 10 ? 1 : 3)))).replace('-', '−')

/** カーソルの文: (1, 2) → (−3, 4)・面積 ×20 */
export function cursorText(p: readonly [number, number], to: ImagePoint): string {
  const from = `(${num(p[0])}, ${num(p[1])})`
  if (!to) return `${from} → 値がありません`
  const [u, v, det, long, short] = to
  const where = `${from} → (${num(u)}, ${num(v)})`
  if (det === null || long === null || short === null) return where
  if (Math.abs(det) <= 1e-9 * long * long || long === 0) return `${where}・面積 ×0（つぶれる）`
  return `${where}・面積 ×${num(Math.abs(det))}${det < 0 ? '（裏返る）' : ''}・円の伸び ${num(long / short)} : 1`
}

/** 面積の倍率の文: どこでも同じ倍率なら「−1〜−1」でなく「−1」 */
export const areaText = (note: string | undefined): string | undefined => note?.replace(/ (\S+)〜\1（/, ' $1（')

/** 平面の点だけの絵（計算エンジンを通さず、その場で作る） */
export function dotScene(points: readonly (readonly [number, number])[], role: 'main' | 'result' = 'result'): SceneData {
  const data = new Float32Array(points.flatMap((p) => [p[0], p[1], 0]))
  const layer = { role, tone: 0, name: '', at: 0, n: data.length, values: null, range: null, palette: 'value' as const, pieces: [], tags: [], pick: '' }
  return {
    feature: 'imagepane', over: true, notes: [], problem: null, lines: [], points: [layer], fills: [], arrows: { at: data.length, n: 0, items: [] },
    cells: null, labels: [], frames: null, graphs: [], handles: [], actions: [], keep: {}, data,
  }
}

/** 回った回数を数える行: 選んだ式（書き換えて無くなっていれば自動）、自動ならいちばん上の曲線 */
export function turnsRow<T extends { latex: string }>(curves: readonly T[], view: ViewSettings | undefined): T | undefined {
  const own = view?.[IMAGE_CURVE] ?? 'auto'
  if (own === 'off') return undefined
  return curves.find((c) => c.latex === own) ?? curves[0]
}

/** 曲線として数えられる行の種類か（閉じているかは計算エンジンが見る） */
export function isCurveKind(kind: string | undefined): boolean {
  return /(媒介変数表示の曲線|陰関数の曲線|不等式の領域|極座標|r = )/.test(kind ?? '')
}

/** 像の検査の領域にできる行の種類か（塗られる形かは計算エンジンが見る） */
export function isRegionKind(kind: string | undefined): boolean {
  return /(領域|集合|直積|多角形|三角形)/.test(kind ?? '') && !/(有限集合|空集合|主張|成り立)/.test(kind ?? '')
}

/** 検査する領域の行（見えている範囲なら undefined） */
export function regionRow<T extends { latex: string }>(regions: readonly T[], view: ViewSettings | undefined): T | undefined {
  const own = view?.[IMAGE_REGION] ?? 'auto'
  if (own === 'view') return undefined
  return regions.find((r) => r.latex === own) ?? regions[0]
}

/** 点 1 つの行か（本体の点と同じコマで写すため、画面のスレッドで計算する） */
export function isPointKind(kind: string | undefined): boolean {
  return /^(?:.* の定義（)?点(?:$|[（）・ ])/.test(kind ?? '')
}
