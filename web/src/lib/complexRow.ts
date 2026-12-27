// 複素数の関数の行の「ℂ」（行の下の帯・グラフの上の札）の、画面に依らない中身。
//
//   - どの行に出すか（complexRowOf）と、計算エンジンに渡す文（色・高さの図、点ごとの値）
//   - 押す前の見た目と、複素の行での最後の見た目を別々に覚える（switchComplex）
//   - ［写像］の像・［断面］の線のつなぎ方（traceCurve）と、枠の範囲（fitWindow）
//
// 値はどれも計算エンジンの答え（evalExpr.ts の planeValues）で、ここでは計算しない。

import { savedMore, type ComplexMore } from './complexMore.ts'
import { savedTrail, type Trail } from './complexBranch.ts'
import { bareLettersOf, complexZLatex, hasIntegral, latexToText } from './latex.ts'
import type { ComplexMode, PlotItem } from './types'

export type Point = [number, number]
export type ComplexView = 'color' | 'height' | 'map' | 'section'
export type HeightKind = 'abs' | 're' | 'im' | 'arg'
export type MapShape = 'grid' | 'circle' | 'segment'
/** level は、押した点を通る横線（Im z = 一定） */
export type SectionLine = 'real' | 'imag' | 'level' | 'free'

/** グラフ (x, y, u, v)（z = x + iy、f(z) = u + iv）を 4 次元で回す面。both は xu と yv を同じ角度で同時に */
export const PLANES4 = ['uv', 'xu', 'yv', 'xv', 'yu', 'both'] as const
export interface Turn4 {
  plane: (typeof PLANES4)[number]
  /** 度 */
  angle: number
  /** 隠れた軸の手前ほど大きく描く（4 次元の遠近法） */
  near?: boolean
  /** 色を、偏角でなく隠れた軸の値にする */
  hidden?: boolean
  /** 本体の 4 次元の見方と同じ向き・同じ形で描く（complexBody.ts）。本体が 4 次元以上でなければ、plane・angle のまま */
  same?: boolean
}

/** 押したときに変わる見た目（押す前と、複素の行での最後を、別々に覚える分） */
export type ComplexLook = Partial<Pick<PlotItem, 'complexMode' | 'lift' | 'opacity' | 'riemannSurface' | 'walls'>>

export interface ComplexRow {
  view: ComplexView
  height: HeightKind
  /** 高さ |f| を log(1 + |f|/s) で描く */
  compress?: boolean
  /** 高さの 3D の小窓を、4 次元で回す図にする */
  turn4?: Turn4
  /** 押した点 */
  probe?: Point
  /** 点を動かした道（枝を続けて追う。complexBranch.ts） */
  trail?: Trail
  /** ［写像］の像の平面で押した点 w（逆像を出す） */
  target?: Point
  map: { shape: MapShape; center: Point; r: number; p: Point; q: Point; /** 格子の移行・線分の上の点の位置（0〜1） */ s: number; /** 像の平面の範囲 ±range（無ければ自動） */ range?: number }
  section: { line: SectionLine; p: Point; q: Point }
  /** 札の代わりに出している「ほかの見せ方」（complexMore.ts） */
  more?: ComplexMore
  /** ℂ を押す前の見た目 */
  plain?: ComplexLook
  /** ℂ を外したときの、複素の行での見た目 */
  look?: ComplexLook
}

/** 圧縮の s（|f| がこの大きさの所までは、ほぼそのままの高さ） */
export const COMPRESS_S = 1

// ---- どの行に出すか ----

export interface ComplexSource {
  /** 定義の行 f(z) = … の名前（式だけの行なら無し） */
  name?: string
  /** 変数の文字 */
  variable: string
  /** 色・高さの図の LaTeX（z = f(x + iy)） */
  plot: string
  /** 点ごとの値を聞く写像の行の文（計算エンジン用） */
  map: string
}

const VARIABLES: Record<string, string> = { z: 'z', w: 'w', ζ: '\\zeta', zeta: '\\zeta' }
/** 式の中身にあれば f(z) の形ではない記号（complexZLatex と同じ考え: 等式・不等式・論理・集合・写像） */
const NOT_VALUE = /[=<>≤≥≠;|∧∨¬⇒⇐⇔⊕⊼⊽∩∪∖△∈∉∋⊤⊥∅ℝℤℕℂℚ⦃⦄ᶜ∁∂↦{}[\]]/

/**
 * ℂ を出す行なら、その読み方。`=` の無い z の式（complexZLatex と同じ決まり）と、定義の行 f(z) = …（変数は z・w・ζ）。
 * i があるだけ・積分の変数 z・3 次元の z（z = x²、x² + y² + z²）では null
 */
export function complexRowOf(latex: string): ComplexSource | null {
  const plain = complexZLatex(latex)
  if (plain !== null) return { variable: 'z', plot: plain, map: latexToText(`z\\mapsto ${latex}`) }
  if (latex.trim() === '' || hasIntegral(latex)) return null
  let text: string
  try {
    text = latexToText(latex).trim()
  } catch {
    return null
  }
  // 名前 1 つの波括弧（{zeta}）は、読むのに要らない
  const m = /^([A-Za-z]\w*)\(\s*(z|w|ζ|zeta)\s*\)\s*=([^=].*)$/s.exec(text.replace(/\{(\w+)\}/g, '$1'))
  if (!m) return null
  const [, name, variable, body] = m
  if (NOT_VALUE.test(body) || /@(?!sum\b|prod\b)[A-Za-z]/.test(body) || topComma(body)) return null
  const at = latex.indexOf('=')
  // 座標の x・y も使う行は、3 変数の式のまま
  const used = bareLettersOf(latex.slice(at + 1))
  if (at < 0 || used.has('x') || used.has('y')) return null
  const head = latex.slice(0, at).replace(/\\(?:left|right)(?![A-Za-z])/g, '').trim()
  const fn = head.slice(0, head.indexOf('('))
  return { name, variable, plot: `z=${fn}\\left(x+iy\\right)`, map: text }
}

/** complexRowOf と同じ（同じ式を何度も聞かれるので、最近の答えを覚えておく） */
const known = new Map<string, ComplexSource | null>()
export function complexSourceOf(latex: string): ComplexSource | null {
  const hit = known.get(latex)
  if (hit !== undefined) return hit
  if (known.size > 300) known.clear()
  const src = complexRowOf(latex)
  known.set(latex, src)
  return src
}

/** 括弧の外（1 番外の括弧の中も）に , があるか（組の値） */
function topComma(s: string): boolean {
  const t = s.trim()
  const scan = (u: string) => {
    let depth = 0
    for (const c of u) {
      if (c === '(') depth++
      else if (c === ')') depth--
      else if (c === ',' && depth === 0) return true
    }
    return false
  }
  return scan(t) || (/^\(.*\)$/s.test(t) && scan(t.slice(1, -1)))
}

/** 一覧に「z ∈ ℂ」（同じ文字）の行があるか。あれば案内を出す（切り替えはしない） */
export function declaresComplex(latexes: readonly string[], variable: string): boolean {
  const name = VARIABLES[variable] ?? variable
  return latexes.some((l) => {
    const t = l.replace(/\\[,;:! ]|\s|\\(?:left|right)(?![A-Za-z])/g, '')
    const m = /^(.+?)\\in\\(?:mathbb\{?C\}?|Complex|C|complexes|doubleStruckCapitalC)(?![A-Za-z])$/.exec(t)
    return !!m && m[1].split(',').includes(name)
  })
}

// ---- 図の文 ----

/** 圧縮した高さの図の文: 大きさだけを log(1 + |f|/s) に替え、向き（色）は変えない。f = 0 の点は 0 のまま（1e-300 は計算エンジンでは e − 300 と読まれるので 10^(-300) と書く） */
export function compressedText(source: string): string {
  const f = `(${source.replace(/^\s*z\s*=/, '')})`
  return `z=${f}*(ln(1+abs(${f})/${COMPRESS_S})/(abs(${f})+10^(-300)))`
}

export const compress = (v: number) => Math.log1p(Math.abs(v) / COMPRESS_S)
export const expand = (h: number) => COMPRESS_S * Math.expm1(h)

/**
 * 圧縮した図の頂点の値 (Re w/|w|, Im w/|w|, log₂|w|) の 3 つ目を、元の大きさに戻す（明るさの縞が、圧縮しない図と同じになる）
 */
export function restoreMagnitudes(values: Float32Array) {
  for (let i = 2; i < values.length; i += 3) {
    if (Number.isFinite(values[i])) values[i] = Math.log2(expand(2 ** values[i]))
  }
}

/** 圧縮した縦の目盛りの文（高さ h の所の、元の値 |f|） */
export function expandedTick(h: number): string {
  if (h < 0) return ''
  const v = expand(h)
  if (v === 0) return '0'
  return v >= 1e5 ? v.toExponential(0).replace('e+', 'e') : String(Number(v.toPrecision(2)))
}

// ---- 設定 ----

export function newComplexRow(half = 4): ComplexRow {
  const r = tidy(half * 0.4)
  return {
    view: 'color',
    height: 'abs',
    map: { shape: 'grid', center: [0, 0], r, p: [-r, 0], q: [r, r], s: 1 },
    section: { line: 'real', p: [-r, -r], q: [r, r] },
  }
}

const LOOK = ['complexMode', 'lift', 'opacity', 'riemannSurface', 'walls'] as const

function lookOf(item: PlotItem): ComplexLook {
  const out: Record<string, unknown> = {}
  for (const k of LOOK) if (item[k] !== undefined) out[k] = item[k]
  return out as ComplexLook
}

function wear(item: PlotItem, look: ComplexLook) {
  for (const k of LOOK) (item as unknown as Record<string, unknown>)[k] = look[k]
  item.opacity = look.opacity ?? 1
}

/** 選んだ見方の、図の作り方（色・写像・断面は平らな色の図、高さは選んだ高さ）。平らな図の元の高さは arg f（|f| だと、縦の範囲の外の大きな値の所が欠ける） */
export function applyView(item: PlotItem) {
  const c = item.complexRow
  if (!c || !item.complexZ) return
  const flat = c.view !== 'height'
  item.complexMode = flat ? 'arg' : c.height
  item.lift = flat ? 0 : undefined
}

/** ℂ を押した: 押す前の見た目を覚えて複素の行にする。もう 1 回で、複素の行の見た目を覚えて元へ戻す */
export function switchComplex(item: PlotItem, on: boolean, half = 4) {
  if (on === !!item.complexZ) return
  if (on) {
    const c = (item.complexRow ??= newComplexRow(half))
    c.plain = lookOf(item)
    item.complexZ = true
    wear(item, c.look ?? { opacity: item.opacity })
    c.look = undefined
    applyView(item)
    return
  }
  const c = item.complexRow
  if (c) {
    c.look = lookOf(item)
    wear(item, c.plain ?? { opacity: item.opacity })
    c.plain = undefined
  } else item.complexMode = item.complexZFrom ?? 'off'
  item.complexZFrom = undefined
  item.complexZ = undefined
}

/** 今の見方（⚙ だけで複素数として読んだ古い行には complexRow が無い: 図は「高さ」の作り方） */
export const viewOf = (item: PlotItem): ComplexView | null => (item.complexZ ? (item.complexRow?.view ?? 'height') : null)

/** 見方・高さを選ぶ。古い行（complexRow が無い）では、ここで初めて作る */
export function chooseView(item: PlotItem, patch: { view?: ComplexView; height?: HeightKind; compress?: boolean }, half = 4) {
  if (!item.complexZ) return
  if (!item.complexRow) {
    const mode = item.complexMode
    item.complexRow = { ...newComplexRow(half), height: mode === 're' || mode === 'im' || mode === 'arg' ? mode : 'abs', plain: { opacity: item.opacity, complexMode: item.complexZFrom ?? 'off' } }
    item.complexZFrom = undefined
  }
  const c = item.complexRow
  if (patch.view) c.view = patch.view
  if (patch.height) c.height = patch.height
  if (patch.compress !== undefined) c.compress = patch.compress || undefined
  applyView(item)
}

/** 保存したもの・共有リンクから来たものを確かめる。形が違えば既定の値 */
export function savedComplexRow(v: unknown): ComplexRow | undefined {
  if (!v || typeof v !== 'object') return undefined
  const o = v as Record<string, any>
  const base = newComplexRow()
  const pick = <T extends string>(x: unknown, all: readonly T[], d: T): T => (all.includes(x as T) ? (x as T) : d)
  const num = (x: unknown, d: number) => (typeof x === 'number' && Number.isFinite(x) && Math.abs(x) < 1e30 ? x : d)
  const point = (x: unknown): Point | undefined => (Array.isArray(x) && x.length === 2 && x.every((t) => num(t, NaN) === t) ? [x[0], x[1]] : undefined)
  const look = (x: unknown): ComplexLook | undefined => {
    if (!x || typeof x !== 'object') return undefined
    const l = x as Record<string, unknown>
    const out: ComplexLook = {}
    if (['off', 'abs', 're', 'im', 'arg', 'param'].includes(l.complexMode as string)) out.complexMode = l.complexMode as ComplexMode
    if (typeof l.lift === 'number' && Number.isFinite(l.lift)) out.lift = Math.min(1, Math.max(0, l.lift))
    if (typeof l.opacity === 'number' && Number.isFinite(l.opacity)) out.opacity = Math.min(1, Math.max(0, l.opacity))
    if (l.riemannSurface === true) out.riemannSurface = true
    if (typeof l.walls === 'boolean') out.walls = l.walls
    return out
  }
  const m = o.map ?? {}
  const s = o.section ?? {}
  return {
    view: pick(o.view, ['color', 'height', 'map', 'section'] as const, 'color'),
    height: pick(o.height, ['abs', 're', 'im', 'arg'] as const, 'abs'),
    ...(o.compress === true ? { compress: true } : {}),
    ...(o.turn4 && typeof o.turn4 === 'object'
      ? {
          turn4: {
            plane: pick(o.turn4.plane, PLANES4, 'uv'),
            angle: ((num(o.turn4.angle, 0) % 360) + 360) % 360,
            ...(o.turn4.near === true ? { near: true } : {}),
            ...(o.turn4.hidden === true ? { hidden: true } : {}),
            ...(o.turn4.same === true ? { same: true } : {}),
          },
        }
      : {}),
    ...(point(o.probe) ? { probe: point(o.probe) } : {}),
    ...(point(o.probe) && savedTrail(o.trail) ? { trail: savedTrail(o.trail) } : {}),
    ...(point(o.target) ? { target: point(o.target) } : {}),
    map: {
      shape: pick(m.shape, ['grid', 'circle', 'segment'] as const, 'grid'),
      center: point(m.center) ?? base.map.center,
      r: Math.max(0, num(m.r, base.map.r)),
      p: point(m.p) ?? base.map.p,
      q: point(m.q) ?? base.map.q,
      s: Math.min(1, Math.max(0, num(m.s, 1))),
      ...(RANGES.includes(m.range) ? { range: m.range } : {}),
    },
    section: { line: pick(s.line, ['real', 'imag', 'level', 'free'] as const, 'real'), p: point(s.p) ?? base.section.p, q: point(s.q) ?? base.section.q },
    ...(savedMore(o.more) ? { more: savedMore(o.more) } : {}),
    ...(look(o.plain) ? { plain: look(o.plain) } : {}),
    ...(look(o.look) ? { look: look(o.look) } : {}),
  }
}

// ---- 文 ----

const num = (v: number) => {
  const a = Math.abs(v)
  if (a < 5e-13) return '0'
  const t = a >= 1e5 || a < 1e-3 ? v.toExponential(2).replace('e+', 'e') : String(Number(v.toPrecision(4)))
  return t.replace(/-/g, '−')
}

/** a + bi の文（有効数字 4 桁） */
export function complexText([re, im]: Point): string {
  // 片方に比べて丸めの誤差ほどしかない成分は 0 とする（e^{iπ} の虚部 1.2×10⁻¹⁶）
  const big = Math.max(Math.abs(re), Math.abs(im)) * 1e-13
  const a = Math.abs(re) <= big ? 0 : re
  const b = Math.abs(im) <= big ? 0 : im
  if (b === 0) return num(a)
  const i = Math.abs(b) === 1 ? (b < 0 ? '−i' : 'i') : `${num(b)}i`
  return a === 0 ? i : `${num(a)}${b < 0 ? '' : '+'}${i}`
}

/** 像の平面の範囲の選び */
export const RANGES: readonly number[] = [1, 2, 4, 8, 16, 32]

/** 偏角の文（π の何倍か） */
export function argText([re, im]: Point): string {
  if (re === 0 && im === 0) return '未定義'
  // 丸めの誤差ほどの虚部で、負の実数の偏角が −π にならないように
  const t = Number((Math.atan2(Math.abs(im) <= Math.abs(re) * 1e-13 ? 0 : im, re) / Math.PI).toPrecision(3))
  return t === 0 ? '0' : t === 1 ? 'π' : `${num(t)}π`
}

/** 押した点の横に書く、値の大きさと偏角 */
export function sizeText(src: Pick<ComplexSource, 'name'>, value: Point | null | undefined): string {
  const f = src.name ?? 'f'
  return value ? `|${f}| = ${num(Math.hypot(value[0], value[1]))}, arg ${f} = ${argText(value)}` : ''
}

/** 点の読み取りの文: z = … → f(z) = … */
export function readoutText(src: Pick<ComplexSource, 'name' | 'variable'>, at: Point, value: Point | null | undefined): string {
  const v = src.variable === 'zeta' ? 'ζ' : src.variable
  const f = value === undefined ? '…' : value === null ? '値がありません（極など）' : complexText(value)
  return `${v} = ${complexText(at)} → ${src.name ?? 'f'}(${v}) = ${f}`
}

// ---- 線のつなぎ方（像・断面） ----

export interface Window {
  center: Point
  half: Point
}

/** 1・2・5 × 10ⁿ のうち v 以上で一番小さい数 */
export function niceUp(v: number): number {
  if (!(v > 0) || !Number.isFinite(v)) return 1
  const e = 10 ** Math.floor(Math.log10(v))
  for (const k of [1, 2, 5, 10]) if (v <= k * e * (1 + 1e-9)) return k * e
  return 10 * e
}

/** 1・2・5 の刻みで v に近い数（既定の半径など） */
const tidy = (v: number) => niceUp(v * 0.8)

/** 並びの値の、割合 a〜b の範囲（極の近くの大きな値に引きずられない） */
function spread(values: number[], a = 0.08, b = 0.92): [number, number] | null {
  const s = values.filter(Number.isFinite).sort((p, q) => p - q)
  if (s.length === 0) return null
  return [s[Math.floor((s.length - 1) * a)], s[Math.ceil((s.length - 1) * b)]]
}

/** 1 つの向きの枠: 0 が近ければ 0 を真ん中に、遠ければその値の近くに */
function axisWindow(values: number[]): [number, number] {
  const s = spread(values)
  if (!s) return [0, 1]
  const [lo, hi] = s
  const far = Math.max(Math.abs(lo), Math.abs(hi))
  const wide = (hi - lo) / 2
  if (wide * 4 >= far || far === 0) return [0, niceUp(far * 1.1)]
  const half = niceUp(Math.max(wide * 1.2, far * 1e-3))
  return [Math.round((lo + hi) / 2 / half) * half, half]
}

/** 像の枠（縦横の倍率は同じ）。値の多くが入る広さを 1・2・5 の刻みで選ぶ（動かしている間に細かく揺れない） */
export function fitWindow(points: readonly (Point | null)[]): Window {
  const ok = points.filter((p): p is Point => p !== null)
  const [cx, hx] = axisWindow(ok.map((p) => p[0]))
  const [cy, hy] = axisWindow(ok.map((p) => p[1]))
  const half = Math.max(hx, hy)
  // 広いほうに合わせても 0 が入るなら、0 を真ん中に
  const c = (v: number) => (Math.abs(v) < half ? 0 : v)
  return { center: [c(cx), c(cy)], half: [half, half] }
}

/** 線のグラフの縦の枠 */
export function fitHeight(values: readonly number[]): [number, number] {
  const [c, h] = axisWindow([...values])
  return [c - h, c + h]
}

export interface Traced {
  /** つながった線ごとの、媒介変数と像 */
  parts: { s: number; at: number[] }[][]
}

/**
 * 曲線 s ∈ [0, 1] ↦ values(s) を、枠 win で滑らかに見えるまで細かくし、つながらない所（極・切れ目）で分ける。
 *
 * 隣の点が離れていれば間に点を足す。足しても離れたままなら、そこは値が飛んでいる: 線でつながない。
 * 「離れている」は、枠の 1/40 より遠く、かつ枠の中心から見た大きさの 0.3 倍より遠いこと（枠の外の遠い所は粗くてよい。
 * 極をまたぐ 2 点は反対の向きに遠いので、大きさの 2 倍ほど離れる）。値の無い点（極そのもの）でも切る
 */
export function traceCurve(values: (s: number[]) => (number[] | null)[] | null, win: Window, count = 96, start: readonly number[] = []): Traced | null {
  let ss = [...new Set([...Array.from({ length: count + 1 }, (_, k) => k / count), ...start])].sort((a, b) => a - b)
  const first = values(ss)
  if (!first) return null
  let vs = first
  const unit = Math.max(win.half[0], win.half[1])
  const size = (p: number[]) => Math.max(...p.map((v, k) => Math.abs(v - (win.center[k] ?? win.center[1])) / (win.half[k] ?? win.half[1])))
  const apart = (a: number[], b: number[]) => {
    const d = Math.max(...a.map((v, k) => Math.abs(v - b[k]) / (win.half[k] ?? win.half[1])))
    return d > 0.05 && d > 0.3 * Math.min(size(a), size(b))
  }
  const ok = (p: number[] | null): p is number[] => p !== null && p.every(Number.isFinite)
  for (let round = 0; round < 12 && unit > 0; round++) {
    const mids: number[] = []
    for (let i = 1; i < ss.length; i++) {
      const [a, b] = [vs[i - 1], vs[i]]
      if (ss[i] - ss[i - 1] < 1e-9) continue
      if (ok(a) && ok(b)) {
        // 両方とも枠のずっと外なら、その間は見えない
        if (apart(a, b) && Math.min(size(a), size(b)) < 6) mids.push((ss[i - 1] + ss[i]) / 2)
      } else if ((ok(a) && size(a) < 6) || (ok(b) && size(b) < 6)) mids.push((ss[i - 1] + ss[i]) / 2)
    }
    if (mids.length === 0) break
    const more = values(mids)
    if (!more) return null
    const all = ss.map((s, k) => ({ s, v: vs[k] })).concat(mids.map((s, k) => ({ s, v: more[k] })))
    all.sort((a, b) => a.s - b.s)
    ss = all.map((t) => t.s)
    vs = all.map((t) => t.v)
  }
  const parts: Traced['parts'] = []
  let now: { s: number; at: number[] }[] = []
  for (let i = 0; i < ss.length; i++) {
    const v = vs[i]
    if (!ok(v)) {
      if (now.length) parts.push(now)
      now = []
      continue
    }
    if (now.length && apart(now[now.length - 1].at, v)) {
      parts.push(now)
      now = []
    }
    now.push({ s: ss[i], at: v })
  }
  if (now.length) parts.push(now)
  return { parts: parts.filter((p) => p.length > 1) }
}

/** 曲線の向き: 折れ線の長さの割合 shares の所の、点と進む向き（単位ベクトル） */
export function arrowsAlong(line: readonly number[][], shares: readonly number[]): { at: Point; dir: Point }[] {
  const len: number[] = [0]
  for (let i = 1; i < line.length; i++) len.push(len[i - 1] + Math.hypot(line[i][0] - line[i - 1][0], line[i][1] - line[i - 1][1]))
  const total = len[len.length - 1]
  if (!(total > 0)) return []
  return shares.flatMap((t) => {
    const want = total * t
    let i = 1
    while (i < line.length - 1 && len[i] < want) i++
    const [a, b] = [line[i - 1], line[i]]
    const d = len[i] - len[i - 1]
    if (!(d > 0)) return []
    const u = (want - len[i - 1]) / d
    return [{ at: [a[0] + u * (b[0] - a[0]), a[1] + u * (b[1] - a[1])] as Point, dir: [(b[0] - a[0]) / d, (b[1] - a[1]) / d] as Point }]
  })
}

/** 断面の線と、横線の高さ */
export type Section = ComplexRow['section'] & { y?: number }

/** 今の断面の線（点を通る横線は、押した点の高さで） */
export const sectionOf = (row: ComplexRow): Section => ({ ...row.section, y: row.probe?.[1] ?? 0 })

/** 断面の線の上の点（s は 0〜1。実軸・虚軸は、見えている範囲の端から端まで） */
export function sectionPoint(c: Section, rect: readonly [number, number, number, number], s: number): Point {
  if (c.line === 'real') return [rect[0] + (rect[1] - rect[0]) * s, 0]
  if (c.line === 'imag') return [0, rect[2] + (rect[3] - rect[2]) * s]
  if (c.line === 'level') return [rect[0] + (rect[1] - rect[0]) * s, c.y ?? 0]
  return [c.p[0] + (c.q[0] - c.p[0]) * s, c.p[1] + (c.q[1] - c.p[1]) * s]
}

/** 断面のグラフの横の目盛り（実軸は x、虚軸は y、引いた線は始点からの長さ） */
export function sectionRange(c: Section, rect: readonly [number, number, number, number]): [number, number] {
  if (c.line === 'real' || c.line === 'level') return [rect[0], rect[1]]
  if (c.line === 'imag') return [rect[2], rect[3]]
  return [0, Math.hypot(c.q[0] - c.p[0], c.q[1] - c.p[1])]
}

/** 点 p に一番近い、断面の線の上の位置（0〜1） */
export function sectionShare(c: Section, rect: readonly [number, number, number, number], p: Point): number {
  const a = sectionPoint(c, rect, 0)
  const b = sectionPoint(c, rect, 1)
  const d = [b[0] - a[0], b[1] - a[1]]
  const L = d[0] * d[0] + d[1] * d[1]
  return L > 0 ? Math.min(1, Math.max(0, ((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / L)) : 0
}

/** 数 v を、幅 span の図の上でつかんだ数らしい桁に丸める（幅の 1/1000 ほど） */
export function roundTo(v: number, span: number): number {
  const step = 10 ** Math.floor(Math.log10(Math.max(span, 1e-300) / 400))
  return Number((Math.round(v / step) * step).toPrecision(12))
}
