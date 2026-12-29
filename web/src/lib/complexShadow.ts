// 複素数まで広げた関係式の「影」と、影の 1 点の上にある解。計算は計算エンジン（core/src/complex_shadow.rs。頼みの名前 complexshadow）で、
// ここは答えの読み方・塗りの依頼の文・解の図形を線と点に直すところだけ。画面の部品は ComplexShadowCard.svelte。
//
// Z = p + iq と置く。実部への射影 = {p | ある q で R(p + iq)}、虚部への射影 = {q | ある p で R(p + iq)}、点の上の解 = {q | R(p + iq)}（虚部への射影なら {p | …}）

import type { Vec3 } from './dragPoints'

export type ShadowSide = 're' | 'im'

/** 行の設定（保存する） */
export interface ComplexShadow {
  /** どちらの影か */
  side: ShadowSide
  /** 押した点（影の側の座標。文字の数だけ） */
  at: number[]
}

/** 計算エンジンの図形 1 つ（complex_shadow.rs の part_json） */
export interface Figure {
  kind: string
  dim: number | null
  count?: number
  points?: number[][]
  samples?: number[][]
  directions?: number[][]
  center?: number[]
  radius?: number
  axes?: { direction: number[]; semi: number; real: boolean }[]
  side?: 'inside' | 'outside'
  words: string
}
export interface Figures {
  state: 'found' | 'empty' | 'undecided'
  exact?: boolean
  parts?: Figure[]
  words?: string
  why?: string
}
export interface ShadowSet {
  state: 'formula' | 'empty' | 'points only' | 'pointwise' | 'undecided'
  parts?: (Figure & { text?: string; latex?: string })[]
  words?: string
  why?: string
}
export interface ShadowSummary {
  vars: string[]
  slice: Figures
  re: ShadowSet
  im: ShadowSet
}

/** 影を塗る依頼の文（不等式の和集合）。塗る条件の無い影（全体・点だけ・式にできない）は null */
export function shadeText(s: ShadowSet): string | null {
  if (s.state !== 'formula') return null
  const all = (s.parts ?? []).filter((p) => p.kind !== 'whole').map((p) => p.text?.trim() ?? '')
  if (all.length === 0 || (s.parts ?? []).length !== all.length || all.some((t) => t === '')) return null
  return all.length === 1 ? all[0] : all.map((t) => `(${t})`).join('∨')
}

/** 影の全体か（どの点の上にも解がある） */
export const isWhole = (s: ShadowSet) => s.state === 'formula' && (s.parts ?? []).some((p) => p.kind === 'whole')

const RAISED = '⁰¹²³⁴⁵⁶⁷⁸⁹'
/** 計算エンジンの式の書き方を、読む文の書き方に（`<=` → ≤、`^2` → ²、∧ → かつ） */
export const readable = (t: string) =>
  t.replace(/\^\(?(\d+)\)?/g, (_, d: string) => [...d].map((c) => RAISED[+c]).join('')).replace(/\s*<=\s*/g, ' ≤ ').replace(/\s*>=\s*/g, ' ≥ ').replace(/\s*([<>])\s*/g, ' $1 ')
    .replace(/\s*∧\s*/g, ' かつ ').replace(/\s*∨\s*/g, ' または ')

/** 影の 1 行の文 */
export function shadowWords(s: ShadowSet, side: ShadowSide): string {
  const what = side === 're' ? '実部' : '虚部'
  if (s.state === 'empty') return `空（解が 1 つも無い）`
  if (isWhole(s)) return `全体（どの${what}の上にも解がある）`
  return readable((s.words ?? '').replace(/^[実虚]部への射影: /, '')) || s.why || '点ごとに決める形です（図の点を動かすと、その上の解が出ます）'
}

/** 解の図形を描く線（折れ線の組）と点。`reach` は、端の無い線を描く長さ */
export interface Drawn {
  lines: number[][][]
  dots: number[][]
  /** 絵にしない図形があるか（文だけ） */
  partial: boolean
}
const add = (a: readonly number[], b: readonly number[], k: number) => a.map((v, i) => v + k * b[i])
const STEPS = 96

export function drawFigures(f: Figures, reach: number): Drawn {
  const out: Drawn = { lines: [], dots: [], partial: false }
  for (const p of f.parts ?? []) {
    const [c, axes] = [p.center, p.axes ?? []]
    if (p.kind === 'point' || (p.dim === 0 && p.points)) out.dots.push(...(p.points ?? []))
    else if (p.kind === 'line' && p.points && p.directions?.[0]) {
      const d = p.directions[0]
      for (const at of p.points) {
        // 原点に最も近い所を真ん中にして、両側へ同じ長さ
        const mid = add(at, d, -at.reduce((s, v, i) => s + v * d[i], 0) / Math.max(1e-300, d.reduce((s, v) => s + v * v, 0)))
        out.lines.push([add(mid, d, -reach), add(mid, d, reach)])
      }
    } else if (c && axes.length >= 2 && axes.every((a) => a.real) && (p.dim === 1 || p.dim === 2)) {
      // 円・楕円（面なら縁）・球面・楕円面（主軸の面での切り口を 1 本ずつ）
      const pairs = axes.length === 2 ? [[0, 1]] : [[0, 1], [1, 2], [2, 0]]
      for (const [i, j] of pairs) {
        const [a, b] = [axes[i], axes[j]]
        out.lines.push(Array.from({ length: STEPS + 1 }, (_, k) => {
          const t = (2 * Math.PI * k) / STEPS
          return add(add(c, a.direction, a.semi * Math.cos(t)), b.direction, b.semi * Math.sin(t))
        }))
      }
    } else if (c && axes.length === 2 && axes.some((a) => a.real)) {
      // 双曲線: 実の軸の向きに開く 2 本
      const [a, b] = axes[0].real ? axes : [axes[1], axes[0]]
      const top = Math.asinh(reach / Math.max(b.semi, 1e-9))
      for (const s of [1, -1])
        out.lines.push(Array.from({ length: STEPS + 1 }, (_, k) => {
          const t = top * ((2 * k) / STEPS - 1)
          return add(add(c, a.direction, s * a.semi * Math.cosh(t)), b.direction, b.semi * Math.sinh(t))
        }))
    } else {
      out.partial = true
      out.dots.push(...(p.samples ?? []))
    }
  }
  return out
}

/** 影の文字の並びが、画面の x, y, z か（違えば、図に重ねられない） */
export function shadeAxes(vars: readonly string[]): number[] | null {
  const at = vars.map((v) => ['x', 'y', 'z'].indexOf(v))
  return at.length <= 3 && at.every((k) => k >= 0) ? at : null
}
/** 影の側の点を画面の点に（使わない座標は rest の値） */
export function onScreen(p: readonly number[], axes: readonly number[], rest: Vec3): Vec3 {
  const out: Vec3 = [...rest]
  axes.forEach((k, i) => (out[k] = p[i]))
  return out
}

/**
 * 初めの点の候補（近い順に試し、解のある最初の点を使う）。軸の上だと対称すぎて解が重なるので、少しずらす。
 * 1 桁の数にすると、解の値も読みやすい（±10 の表示なら (4, 2, 1)）。影が狭いときのために、内側と、2 つ目の座標の符号を替えた点も
 */
export function shadeStarts(n: number, half: number): number[][] {
  const at = (r: number, sign: number) => Array.from({ length: n }, (_, k) => Number((r * half * (k === 0 ? 1 : k === 1 ? 0.5 * sign : 0.25)).toPrecision(1)))
  return [0.4, 0.1, 0.04, 0.8].flatMap((r) => (n > 1 ? [at(r, 1), at(r, -1)] : [at(r, 1), at(-r, 1)]))
}

/** 保存データから（形が合わなければ無し） */
export function readShadow(v: unknown): ComplexShadow | undefined {
  const s = v as Partial<ComplexShadow> | null | undefined
  if (!s || (s.side !== 're' && s.side !== 'im') || !Array.isArray(s.at)) return undefined
  if (s.at.length > 3 || !s.at.every((x) => typeof x === 'number' && Number.isFinite(x))) return undefined
  return { side: s.side, at: [...s.at] }
}
