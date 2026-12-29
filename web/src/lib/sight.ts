/**
 * 体積の図（値を色で読む図・霧・不等式の重み）の、奥行きの読み方。画面に依らない部分:
 * 見せ方（視線の上の合計・一番大きい値・そのある深さ）の鍵と色の範囲・視線と箱の計算・頼みの文・札の文とグラフの形・図に重ねる印。
 * 描くのは sightMaterial.ts（画素ごと）、札は views/SightCard.svelte、⚙ は views/SightSettings.svelte、値の計算は core/src/views/ray_depth.rs。
 *
 * - 深さ 0 は、表示範囲の箱を囲む球の、視点の側の端（図でも札でも同じ。1 目盛りは軸の 1 と同じ実の長さ）。視点を回しても、0〜球の直径に入る
 * - 押した視線は「深さ 0 の点」と「向き」で覚える（item.view の panel.… なので、保存・共有リンク・元に戻すに入り、行は計算し直さない）
 */
import type { Domain, PlotItem, PlotRequest } from './types'
import type { SceneData, SceneLayer } from './views/scene.ts'

export type P3 = [number, number, number]
export type SightMode = 'sum' | 'max' | 'depth'

/** ⚙ の鍵: 見せ方（無ければ今までの見せ方） */
export const SIGHT = 'panel.sight'
/** 押した視線: 深さ 0 の点・向き・つまんだ深さ（つまむ前は無い） */
export const RAY_FROM = ['panel.rayX', 'panel.rayY', 'panel.rayZ'] as const
export const RAY_TO = ['panel.rayU', 'panel.rayV', 'panel.rayW'] as const
export const RAY_AT = 'panel.rayAt'

export const SIGHTS: { id: SightMode; label: string; bar: string }[] = [
  { id: 'sum', label: '視線の上の合計（値 × 長さ）', bar: '合計（値×長さ）' },
  { id: 'max', label: '一番大きい値', bar: '最大の値' },
  { id: 'depth', label: '一番大きい値のある深さ（長さ）', bar: '深さ（長さ）' },
]

type Row = Pick<PlotItem, 'kind' | 'error' | 'param'> & { view?: PlotItem['view'] }

/** 不等式の領域の霧か（値は、中で 1。一番大きい値の図は 1 色になるだけなので出さない） */
export const isFog = (kind: string | undefined) => /^不等式の領域.*霧/.test(kind ?? '')
/** 値の格子を描いている行か（値が複素数の行は、合計も大小も決まらないので除く） */
export function hasSight(item: Row): boolean {
  if (item.error || item.param) return false
  const kind = item.kind ?? ''
  return !/色は偏角/.test(kind) && (/の伝達関数（/.test(kind) || isFog(kind))
}

export function sightOf(view: PlotItem['view']): SightMode | null {
  const v = view?.[SIGHT]
  return v === 'sum' || v === 'max' || v === 'depth' ? v : null
}

/** 色の帯の題（まとめる見せ方のときだけ） */
export function sightName(item: Row): string | undefined {
  const mode = hasSight(item) ? sightOf(item.view) : null
  if (mode === 'sum' && isFog(item.kind)) return '通る長さ'
  return SIGHTS.find((s) => s.id === mode)?.bar
}

// ---- 視線 ----

export interface Ray {
  /** 深さ 0 の点 */
  from: P3
  /** 長さ 1 の向き（奥へ） */
  to: P3
}

export const pointAt = (r: Ray, depth: number): P3 => r.from.map((v, k) => v + depth * r.to[k]) as P3
const sides = (d: Domain): [number, number][] => [[d.xmin, d.xmax], [d.ymin, d.ymax], [d.zmin, d.zmax]]

/** 箱を囲む球の中心と半径 */
export function ballOf(box: Domain): { center: P3; radius: number } {
  const s = sides(box)
  return { center: s.map(([a, b]) => (a + b) / 2) as P3, radius: Math.hypot(...s.map(([a, b]) => (b - a) / 2)) }
}

/** 視点 eye から向き dir の視線を、深さ 0 の点から始まる形にする（視点からの長さが、球の手前の端と同じになる点） */
export function rayFrom(eye: readonly number[], dir: readonly number[], box: Domain): Ray {
  const { center, radius } = ballOf(box)
  const size = Math.hypot(...dir)
  const to = dir.map((v) => v / size) as P3
  const start = Math.hypot(...eye.map((v, k) => center[k] - v)) - radius
  return { from: eye.map((v, k) => v + start * to[k]) as P3, to }
}

/** 行に覚えた視線。無い・壊れているなら null */
export function rayOf(view: PlotItem['view']): Ray | null {
  const read = (keys: readonly string[]) => keys.map((k) => view?.[k])
  const [from, to] = [read(RAY_FROM), read(RAY_TO)]
  if (![...from, ...to].every((v) => typeof v === 'number' && Number.isFinite(v))) return null
  const size = Math.hypot(...(to as number[]))
  return size > 0 ? { from: from as P3, to: (to as number[]).map((v) => v / size) as P3 } : null
}

/** 視線を覚える書き込み（null なら忘れる）。つまんだ深さは決め直し */
export function rayPatch(r: Ray | null): Record<string, number | undefined> {
  // 10 桁: 共有リンクを長くしない（箱の大きさの 10⁻⁹ なので、値には効かない）
  const cut = (v: number) => Number(v.toPrecision(10))
  return Object.fromEntries([
    ...RAY_FROM.map((k, i) => [k, r ? cut(r.from[i]) : undefined] as const),
    ...RAY_TO.map((k, i) => [k, r ? cut(r.to[i]) : undefined] as const),
    [RAY_AT, undefined] as const,
  ])
}

/** 半空間 n·p + c ≥ 0（切り口で残した側） */
export type Half = readonly [number, number, number, number]

/** 視線が箱（と、切り口で残した側）の中にある間の深さ。通らなければ null */
export function spanIn(r: Ray, box: Domain, cut: Half | null = null): [number, number] | null {
  let [a, b] = [-Infinity, Infinity]
  const planes: Half[] = sides(box).flatMap(([lo, hi], k) => {
    const n = [0, 1, 2].map((i) => (i === k ? 1 : 0))
    return [[n[0], n[1], n[2], -lo], [-n[0], -n[1], -n[2], hi]] as Half[]
  })
  if (cut) planes.push(cut)
  for (const [x, y, z, c] of planes) {
    const on = x * r.from[0] + y * r.from[1] + z * r.from[2] + c
    const slope = x * r.to[0] + y * r.to[1] + z * r.to[2]
    if (Math.abs(slope) < 1e-14) {
      if (on < 0) return null
    } else if (slope > 0) a = Math.max(a, -on / slope)
    else b = Math.min(b, -on / slope)
  }
  return b - a > 1e-9 * ballOf(box).radius ? [a, b] : null
}

// ---- 計算の頼みと答え ----

/** 頼みの引数（core/src/views/ray_depth.rs）。span は箱の中の始めと終わり（3 つ目があれば、そこの値も）。hidden（w = f の値の図）なら、右辺 f の値を読む */
export function rayArgs(r: Ray, span: readonly number[], base: Pick<PlotRequest, 'space' | 'region'>, hidden: boolean): string {
  const s = base.space
  const numbers = [r.from, r.to, span, [s.dims], s.axes, s.slice.slice(0, s.dims), s.rotation, s.center].map((v) => v.join(',')).join(';')
  return `${numbers};${hidden ? 'w' : ''};${base.region ?? ''}`
}
/** 表示範囲の形の縁までの距離の格子の頼み（1 辺 n 点） */
export function maskArgs(n: number, box: Domain, base: Pick<PlotRequest, 'space' | 'region'>): string {
  const s = base.space
  return `${n};${sides(box).flat().join(',')};${s.axes.join(',')};${s.slice.slice(0, s.dims).join(',')};${base.region ?? ''}`
}

interface Weighed { mass: number; center: number }
/** 計算エンジンの答え */
export interface Profile {
  what: 'value' | 'sides' | 'region'
  total: number | null
  error: number
  trouble: '' | 'diverges' | 'unsure'
  max: { value: number; at: [number, number][] } | null
  unbounded: boolean
  plus: Weighed | null
  minus: Weighed | null
  pieces: [number, number][]
  sure: boolean
  /** グラフの点の値を割ってある数（ふつう 1） */
  unit: number
}

const dash = (s: string) => s.replace(/-/g, '−')
/** 数の文（有効 n 桁） */
export function short(v: number, n = 5): string {
  const s = Number(v.toPrecision(n))
  return dash(s === 0 ? '0' : Math.abs(s) >= 1e6 || Math.abs(s) < 1e-4 ? s.toExponential().replace('e+', 'e') : String(s))
}
/** 誤差つきの数「1.7724539 ± 2e−15」。桁は誤差の 1 つ上まで（8 桁まで） */
export function withError(v: number, error: number): string {
  // 数そのものが覚えている桁より小さい誤差は書かない
  const e = Math.max(error, 4e-16 * Math.abs(v))
  if (!(e > 0)) return short(v, 8)
  const digits = v === 0 ? 1 : Math.floor(Math.log10(Math.abs(v))) - Math.floor(Math.log10(e)) + 1
  return `${Math.abs(v) <= e ? '0' : short(v, Math.min(8, Math.max(1, digits)))} ± ${dash(e.toExponential(0).replace('e+', 'e'))}`
}

const between = ([a, b]: readonly [number, number]) => (b > a ? `${short(a, 4)}〜${short(b, 4)}` : short(a, 5))

/** 札の 3 行（いつも 3 行。値が無いときは理由を書く） */
export function readings(p: Profile): { name: string; text: string; title: string }[] {
  const none = p.pieces.length === 0
  const region = p.what === 'region'
  const total = none
    ? 'この視線の上に、値がありません'
    : p.trouble === 'diverges'
      ? '発散します（限りなく大きくなる点を通る）'
      : p.trouble === 'unsure' || p.total === null
        ? '収束するかを、計算では決められません'
        : withError(p.total, p.error)
  const at = p.max?.at ?? []
  const places = `深さ ${at.slice(0, 4).map(between).join('・')}${at.length > 4 ? ` など ${at.length} 所` : ''}${at.length > 1 ? '。同点' : ''}`
  const max = none ? '—' : p.unbounded ? '限りなく大きくなる（最大の値は無い）' : p.max ? `${short(p.max.value, 6)}（${places}）` : '—'
  const center = none
    ? '—'
    : p.total === null
      ? '合計が決まらないので、ありません'
      : !p.plus && !p.minus
        ? '値がありません（どこも 0）'
        : p.plus && p.minus
          ? `正 ${short(p.plus.center)}・負 ${short(p.minus.center)}`
          : p.plus
            ? short(p.plus.center)
            : `負 ${short(p.minus!.center)}`
  return [
    { name: region ? '通る長さ' : '合計', text: total, title: region ? '視線が領域の中を通る長さ' : '視線の上の ∫ 値 ds（値 × 長さ）。値のある所だけを足しています' },
    { name: '最大', text: max, title: `一番大きい値と、その深さ（同点は全部）${at.length > 4 ? `: ${at.map(between).join('・')}` : ''}` },
    { name: '重心の深さ', text: center, title: '値で重みを付けた深さの平均。正と負が両方あれば、別々に' },
  ]
}
/** 札の下の注（1 行。無ければ空の文） */
export function rayNote(p: Profile): string {
  if (p.pieces.length === 0) return ''
  if (!p.sure) return '細い山が無いことは、式から確かめられていません'
  return p.pieces.length > 1 ? `値のある所は ${p.pieces.length} つに分かれています` : ''
}

// ---- グラフ ----

export interface Chart {
  lo: number
  hi: number
  /** 値の線（途切れごとに M） */
  line: string
  /** 0 までの塗り（正・負） */
  areas: { up: string; down: string }
}
/** 値のグラフ。data は (始めからの長さ, 値 ÷ Profile.unit) の並び（切れ目は NaN）、start は始めの深さ、room は横の全体の長さ */
export function chartOf(data: ArrayLike<number>, start: number, room: number, w: number, h: number): Chart {
  const parts: [number, number][][] = [[]]
  for (let i = 0; i + 1 < data.length; i += 2) {
    if (Number.isFinite(data[i]) && Number.isFinite(data[i + 1])) parts[parts.length - 1].push([data[i] + start, data[i + 1]])
    else if (parts[parts.length - 1].length > 0) parts.push([])
  }
  const all = parts.flat().map((p) => p[1]).sort((a, b) => a - b)
  let [lo, hi] = all.length > 0 ? [Math.min(0, all[0]), Math.max(0, all[all.length - 1])] : [0, 1]
  // 極の近くの、桁の違う値は枠の外へ（ほかの所の形が見えるように）
  if (all.length > 20) {
    const q = (t: number) => all[Math.round(t * (all.length - 1))]
    const [a, b] = [Math.min(0, q(0.05)), Math.max(0, q(0.95))]
    const usual = Math.max(b, -a)
    if (usual > 0 && hi > 1e3 * usual) hi = 4 * usual
    if (usual > 0 && -lo > 1e3 * usual) lo = -4 * usual
  }
  if (!(hi > lo)) hi = lo + 1
  const pad = 0.06 * (hi - lo)
  if (lo < 0) lo -= pad
  hi += pad
  const x = (s: number) => ((s / room) * w).toFixed(2)
  const y = (v: number) => (((hi - Math.min(hi + pad, Math.max(lo - pad, v))) / (hi - lo)) * h).toFixed(2)
  const drawn = parts.filter((p) => p.length > 0)
  const line = drawn.map((p) => p.map(([s, v], i) => `${i ? 'L' : 'M'}${x(s)} ${y(v)}`).join('')).join('')
  const area = (clip: (v: number) => number) =>
    drawn.map((p) => `M${x(p[0][0])} ${y(0)}${p.map(([s, v]) => `L${x(s)} ${y(clip(v))}`).join('')}L${x(p[p.length - 1][0])} ${y(0)}Z`).join('')
  return { lo, hi, line, areas: { up: area((v) => Math.max(0, v)), down: lo < 0 ? area((v) => Math.min(0, v)) : '' } }
}
/** 横の目盛り（1・2・5 × 10ᵏ の間隔で 4〜8 本） */
export function ticks(room: number): number[] {
  const rough = room / 5
  const ten = 10 ** Math.floor(Math.log10(rough))
  const step = [1, 2, 5, 10].map((m) => m * ten).find((s) => s >= rough * 0.8) ?? 10 * ten
  return Array.from({ length: Math.floor(room / step + 1e-9) + 1 }, (_, k) => Number((k * step).toPrecision(12)))
}
/** つまんだ深さを、視線が箱の中にある間に収めて、きりの良い桁に丸める */
export function snapDepth(s: number, span: readonly [number, number]): number {
  const step = 10 ** Math.floor(Math.log10((span[1] - span[0]) / 400))
  return Number(Math.min(span[1], Math.max(span[0], Math.round(s / step) * step)).toPrecision(10))
}

// ---- 図の色の範囲 ----

/** 合計の図の色の範囲に使う向き（軸・面の対角線・箱の対角線）。どの向きから見ても、色と数の対応を同じにするため */
const LOOKS: P3[] = [[1, 0, 0], [0, 1, 0], [0, 0, 1], [1, 1, 0], [1, -1, 0], [1, 0, 1], [1, 0, -1], [0, 1, 1], [0, 1, -1], [1, 1, 1], [1, 1, -1], [1, -1, 1], [-1, 1, 1]]

/**
 * 合計・一番大きい値の図の色の範囲: 格子の値（at は格子の番号 → 値。無い所は NaN）を 13 の向きの視線でまとめた、一番小さい数と大きい数。
 * 極を通る視線だけが桁違いに大きいときは、98 % の視線が入る数まで（外は端の色）。正負の両方があれば 0 が真ん中で、無ければ 0 から。
 * coarse なら、動かしている間の粗い見積もり（手間は 8 分の 1）。
 * whole なら（一番大きい値が極でないと分かっている）、狭い山の頂上まで
 */
export function filmRanges(at: (i: number) => number, n: number, lo: readonly number[], hi: readonly number[], whole = false, coarse = false): { sum: [number, number]; max: [number, number] } {
  const size = lo.map((v, k) => hi[k] - v)
  const center = lo.map((v, k) => (v + hi[k]) / 2)
  const reach = Math.hypot(...size) / 2
  const m = coarse ? 16 : 32
  const step = (2 * reach) / (coarse ? 48 : 96)
  const sums: number[] = []
  const tops: number[] = []
  for (const look of LOOKS) {
    const len = Math.hypot(...look)
    const d = look.map((v) => v / len)
    // 視線に垂直な 2 つの向き
    const a = Math.abs(d[0]) < 0.7 ? [1, 0, 0] : [0, 1, 0]
    const along = a[0] * d[0] + a[1] * d[1]
    const e = a.map((v, k) => v - along * d[k])
    const el = Math.hypot(...e)
    const u = e.map((v) => v / el)
    const v = [d[1] * u[2] - d[2] * u[1], d[2] * u[0] - d[0] * u[2], d[0] * u[1] - d[1] * u[0]]
    for (let i = 0; i <= m; i++) for (let j = 0; j <= m; j++) {
      const [p, q] = [reach * ((2 * i) / m - 1), reach * ((2 * j) / m - 1)]
      let [sum, top] = [0, -Infinity]
      for (let t = -reach + step / 2; t < reach; t += step) {
        let index = 0
        let wide = 1
        for (let k = 0; k < 3; k++) {
          const g = Math.round(((center[k] + p * u[k] + q * v[k] + t * d[k] - lo[k]) / size[k]) * (n - 1))
          if (!(g >= 0 && g < n)) {
            index = -1
            break
          }
          index += g * wide
          wide *= n
        }
        const value = index < 0 ? NaN : at(index)
        if (!Number.isFinite(value)) continue
        sum += value * step
        top = Math.max(top, value)
      }
      if (top === -Infinity) continue
      sums.push(sum)
      tops.push(top)
    }
  }
  const ends = (list: number[]): [number, number] => {
    if (list.length === 0) return [0, 1]
    list.sort((a, b) => a - b)
    const q = (t: number) => list[Math.round(t * (list.length - 1))]
    const usual = Math.max(Math.abs(q(0.02)), Math.abs(q(0.98)))
    const far = (v: number) => !whole && usual > 0 && Math.abs(v) > 20 * usual
    const [low, high] = [far(q(0)) ? q(0.02) : q(0), far(q(1)) ? q(0.98) : q(1)]
    if (low < -1e-6 * Math.abs(high) && high > -1e-6 * low) return [-Math.max(-low, high), Math.max(-low, high)]
    return high > 0 ? [0, high] : low < 0 ? [low, 0] : [0, 1]
  }
  return { sum: ends(sums), max: ends(tops) }
}

// ---- 図に重ねる印 ----

/** 視線（箱の中の部分）と、深さ at の点 */
export function rayScene(r: Ray, span: readonly [number, number], at: number | null): SceneData {
  const line = [...pointAt(r, span[0]), ...pointAt(r, span[1])]
  const data = at === null ? line : [...line, ...pointAt(r, at)]
  const layer = (from: number, n: number, role: SceneLayer['role']): SceneLayer => ({ role, tone: 0, name: '', at: from, n, values: null, range: null, palette: 'value', pieces: [], tags: [], pick: '' })
  return {
    feature: 'sight', over: true, notes: [], problem: null, lines: [layer(0, 6, 'main')], points: at === null ? [] : [layer(6, 3, 'result')], fills: [],
    arrows: { at: data.length, n: 0, items: [] }, cells: null, labels: [], frames: null, graphs: [], handles: [], actions: [], keep: {}, data: new Float32Array(data),
  }
}
