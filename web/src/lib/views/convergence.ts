// 誤差の図（文書 30 の DF5）の、部品を読み込まない計算: 出す行・目盛り・線・つまみの位置（テストからも使う）。
// 点・傾き・範囲は計算エンジンが決める（core/src/views/convergence.rs）
import type { PlotItem } from '../types'
import type { SceneErrors, SceneErrorCurve } from './scene'

/** この機能を使っている行か（⚙ を入れた後は、行の形によらず ⚙ を出す: 消せるように） */
export const ERR_ON = 'err'

type Row = Pick<PlotItem, 'latex' | 'kind' | 'error' | 'param'> & { view?: PlotItem['view']; scene?: PlotItem['scene'] }

/** 積分の近似の決まりを選べる行か（定積分・リーマン和） */
export function hasRules(item: Pick<Row, 'latex' | 'kind'>): boolean {
  return /^\s*(?:[^=]*=)?\s*\\int(?![a-z])/.test(item.latex) || /^(?:リーマン和|上の和|下の和)/.test(item.kind ?? '')
}

/** 乱数の図を描く機能（⚙ の誤差の図は、近づく先の決まった値だけが相手） */
const RANDOM_SCENES = new Set(['random', 'stochastic', 'sde'])
/** 近づく先の無い行の種類の文: 真か偽かの文・標本で描いた値や曲線・確率積分の道・無い極限 */
const NOT_APPROACHING = /^(?:成り立|真|偽|ほとんど|極限なし|決められません)|標本 [\d,]|標本で|積分の道（/

/**
 * 「誤差の図」の ⚙ を出す行か: 数列・極限・無限和・定積分・リーマン和・歩み、番号か刻みの文字の入った値の式と、分数の形の 1 変数の関数
 * （y = x² のような行には出さない）
 */
export function isApproximation(item: Row): boolean {
  if (item.param) return false
  if (item.view?.[ERR_ON] === true) return true
  if (item.error) return false
  const kind = item.kind ?? ''
  // 文の行・乱数の行（曲線 y = Xx の分数・∫₀ᵗ W dW の ∫ を、近似の式と見ていた）
  if (NOT_APPROACHING.test(kind) || RANDOM_SCENES.has(item.scene?.feature ?? '')) return false
  const latex = item.latex.replace(/\\left|\\right(?![a-z])/g, '')
  if (/（数列の点|^(?:リーマン和|上の和|下の和|極限)(?![^（]*集合)|^(?:反復|ニュートン法|勾配降下|慣性つき|座標ごと)の歩み/.test(kind)) return true
  // 定義の行は右辺
  const body = latex.replace(/^\s*(?:[A-Za-z]|\\[a-z]+)(?:_(?:\w|\{\w+\}))?(?:\([^()]*\))?\s*=/, '')
  if (/^積分の値/.test(kind) || /^\s*\\int(?![a-z])_/.test(body)) return /^\s*\\int(?![a-z])/.test(body)
  // 番号・刻みの文字（\sin などの命令の字と、\mathbb{N} の N は数えない）
  const letters = body.replace(/\\math(?:bb|cal|frak|scr)\s*(?:\{[^{}]*\}|[A-Za-z])/g, ' ').replace(/\\operatorname\{[A-Za-z]+\}|\\(?!delta|varepsilon|epsilon)[a-zA-Z]+/g, ' ')
  // 値だけの行。3D では「z = f(x, y)」（高さが値の平面）。A = 式 と名前を付けた行は、値がスライダーになるので出せない
  const value = /^z = 定数/.test(kind) || (/^z = f\(x, y\)/.test(kind) && !/[xyz=]/.test(letters.replace(/_\{[^{}]*\}/g, '')))
  if (value) return /[nNmMhd]|\\(?:delta|varepsilon|epsilon)/.test(letters) || /\\sum|\\prod/.test(body)
  if (/^(?:.* の定義（)?y = [^（）]*\(x\)/.test(kind)) return /^\s*[A-Za-z]\((?:[nNmMh]|\\delta|\\varepsilon)\)\s*=/.test(latex) || /\\frac/.test(body)
  return false
}

/** 図の中の寸法（画素） */
export interface Frame {
  width: number
  height: number
  left: number
  right: number
  top: number
  bottom: number
}
export const FRAME_HEIGHT = 190
export const frameOfWidth = (width: number): Frame => ({ width, height: FRAME_HEIGHT, left: 38, right: 10, top: 8, bottom: 20 })

export interface Tick {
  /** 画素 */
  at: number
  text: string
  /** 10 の肩の数（10⁻³ なら '−3'。無ければ text だけ） */
  power?: string
}

export interface ErrorScale {
  frame: Frame
  /** 横の値 → 画素（描けない値は null） */
  px: (x: number) => number | null
  /** 誤差の対数 → 画素 */
  py: (log: number) => number
  /** 画素 → 横の値 */
  value: (px: number) => number
  xTicks: Tick[]
  yTicks: Tick[]
}

/** 10 のべきの目盛り（1 と 10 はそのまま。肩の数は、小さくても読めるように別の大きさで書く） */
export function powerTick(k: number): { text: string; power?: string } {
  if (k === 0 || k === 1) return { text: String(10 ** k) }
  return { text: '10', power: String(k).replace('-', '−') }
}

/** 範囲 [lo, hi] の整数の目盛り（多くて most 個ほど） */
function whole(lo: number, hi: number, most: number): number[] {
  const steps = [1, 2, 3, 5, 10, 20, 50, 100, 200, 500, 1000]
  const step = steps.find((s) => (hi - lo) / s <= most) ?? Math.ceil((hi - lo) / most)
  const out: number[] = []
  for (let k = Math.ceil(lo / step) * step; k <= hi + 1e-9; k += step) out.push(k === 0 ? 0 : k)
  return out
}

/** 図の目盛り（描ける点が無ければ null） */
export function errorScale(e: SceneErrors, frame: Frame): ErrorScale | null {
  const across = (x: number) => (e.semi ? x : x > 0 ? Math.log10(x) : NaN)
  let [x0, x1, y0, y1] = [Infinity, -Infinity, Infinity, -Infinity]
  for (const c of e.curves) {
    c.xs.forEach((x, k) => {
      const [u, v] = [across(x), c.logs[k]]
      if (v === null || !Number.isFinite(u)) return
      x0 = Math.min(x0, u)
      x1 = Math.max(x1, u)
      y0 = Math.min(y0, v)
      y1 = Math.max(y1, v)
    })
  }
  if (!(x1 >= x0)) return null
  const pad = (a: number, b: number, least: number): [number, number] => {
    const p = Math.max(0.04 * (b - a), least)
    return [a - p, b + p]
  }
  ;[x0, x1] = pad(x0, x1, e.semi ? 0.5 : 0.1)
  ;[y0, y1] = pad(y0, y1, 0.25)
  const [w, h] = [frame.width - frame.left - frame.right, frame.height - frame.top - frame.bottom]
  const at = (u: number) => frame.left + ((u - x0) / (x1 - x0)) * w
  const py = (v: number) => frame.top + ((y1 - v) / (y1 - y0)) * h
  const value = (p: number) => {
    const u = x0 + ((p - frame.left) / w) * (x1 - x0)
    return e.semi ? u : 10 ** u
  }
  return {
    frame,
    px: (x) => (Number.isFinite(across(x)) ? at(across(x)) : null),
    py,
    value,
    xTicks: whole(x0, x1, Math.max(2, Math.floor(w / 46))).map((k) => ({ at: at(k), ...(e.semi ? { text: String(k).replace('-', '−') } : powerTick(k)) })),
    yTicks: whole(y0, y1, 5).map((k) => ({ at: py(k), ...powerTick(k) })),
  }
}

/** 点（描ける所だけ）: 画素の位置と見分け */
export function errorDots(c: SceneErrorCurve, s: ErrorScale): { x: number; y: number; level: number }[] {
  return c.xs.flatMap((x, k) => {
    const v = c.logs[k]
    const p = s.px(x)
    return v === null || p === null ? [] : [{ x: p, y: s.py(v), level: c.levels[k] }]
  })
}

type Segment = [number, number, number, number]

/** 当てはめた直線の、使った範囲の線分 */
export function fitSegment(e: SceneErrors, c: SceneErrorCurve, s: ErrorScale): Segment | null {
  if (!c.fit || !c.range) return null
  const [slope, base] = c.fit
  const at = (x: number) => s.py(base + slope * (e.semi ? x : Math.log10(x)))
  const [a, b] = c.range.map((x) => s.px(x))
  return a === null || b === null ? null : [a, at(c.range[0]), b, at(c.range[1])]
}

/** 基準の傾き p の線（両対数だけ）: 初めの線の当てはめた範囲の真ん中の、少し下を通る。図の端から端まで（はみ出しは図が切る） */
export function guideSegment(e: SceneErrors, p: number, s: ErrorScale): Segment | null {
  const c = e.curves[0]
  if (e.semi || !c?.fit || !c.range || !(c.range[0] > 0)) return null
  const mid = (Math.log10(c.range[0]) + Math.log10(c.range[1])) / 2
  const y = c.fit[1] + c.fit[0] * mid - 0.5
  const [l, r] = [s.frame.left, s.frame.width - s.frame.right]
  const at = (px: number) => s.py(y + (e.step ? p : -p) * (Math.log10(s.value(px)) - mid))
  return [l, at(l), r, at(r)]
}

/** つまみを画素 px へ動かしたとき: いちばん近い点の横の値（もう片方のつまみを越えない） */
export function snapped(c: SceneErrorCurve, s: ErrorScale, px: number, side: 0 | 1, other: number): number {
  let best = other
  let gap = Infinity
  for (const x of c.xs) {
    const p = s.px(x)
    if (p === null || (side === 0 ? x > other : x < other)) continue
    const d = Math.abs(p - px)
    if (d < gap) [best, gap] = [x, d]
  }
  return best
}

/** 矢印キーで、隣の点へ */
export function nextPoint(c: SceneErrorCurve, x: number, dir: 1 | -1): number {
  const sorted = [...c.xs].sort((a, b) => a - b)
  const beyond = dir > 0 ? sorted.find((v) => v > x) : sorted.reverse().find((v) => v < x)
  return beyond ?? x
}

/** コンマで並べた設定（`left,mid`）の 1 つを入れる・外す（順番は `order` のとおり。空なら undefined） */
export function toggled(list: string, key: string, on: boolean, order?: readonly string[]): string | undefined {
  const set = list.split(',').map((t) => t.trim()).filter((t) => t && t !== key)
  if (on) set.push(key)
  if (order) set.sort((a, b) => order.indexOf(a) - order.indexOf(b))
  return set.length > 0 ? set.join(',') : undefined
}
