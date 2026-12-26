// 多変数関数の定義の行の、1 点での値・ヤコビ行列と、曲線の成分ごとのグラフ（文書 44 の CN11。画面は MultiCard.svelte）。画面に依らない中身。
//
// 値はどれも計算エンジンの答えで、ここでは聞く式を作るだけ:
//   成分 F(p)·e_i、ヤコビ行列の成分 (J_F(p) e_j)·e_i（1 つの値の関数は勾配、曲線は p'(t)）、式での偏微分 @diff(x) (成分)、
//   成分のグラフは、平面の写像 Q(x, y) = (p(x)·e_i, 0) にして何点もまとめて聞く

import { fitHeight } from './complexRow.ts'
import type { MultiSource } from './multiRow.ts'

const tuple = (parts: readonly (string | number)[]) => String.raw`\left(${parts.join(',')}\right)`
const unit = (n: number, k: number) => Array.from({ length: n }, (_, i) => (i === k ? 1 : 0))

/** 式の中に書く数（3e-8 のような指数の形は、式では e になる） */
export function decimal(v: number): string {
  const s = v.toFixed(12).replace(/\.?0+$/, '')
  return s === '-0' ? '0' : s
}

const call = (s: MultiSource, at: readonly number[]) => `${s.latexName}${tuple(at.map(decimal))}`

/** 成分ごとの値を聞く式 */
export function valueAsk(s: MultiSource, at: readonly number[]): string[] {
  if (s.outs === 1) return [call(s, at)]
  return Array.from({ length: s.outs }, (_, k) => String.raw`${call(s, at)}\cdot${tuple(unit(s.outs, k))}`)
}

const jacobian = (s: MultiSource, at: readonly number[]) => `J_{${s.latexName}}${tuple(at.map(decimal))}`

/** ヤコビ行列の成分を聞く式 [成分][引数] */
export function jacobianAsk(s: MultiSource, at: readonly number[]): string[][] {
  const n = s.args.length
  return Array.from({ length: s.outs }, (_, i) =>
    Array.from({ length: n }, (_, j) => {
      if (n === 1) return String.raw`${s.latexName}'${tuple(at.map(decimal))}\cdot${tuple(unit(s.outs, i))}`
      if (s.outs === 1) return String.raw`${jacobian(s, at)}\cdot${tuple(unit(n, j))}`
      return String.raw`\left(${jacobian(s, at)}${tuple(unit(n, j))}\right)\cdot${tuple(unit(s.outs, i))}`
    }))
}

/** 行列式を聞く式（正方行列のときだけ） */
export function detAsk(s: MultiSource, at: readonly number[]): string | null {
  return s.outs === s.args.length && s.outs > 1 ? String.raw`\det ${jacobian(s, at)}` : null
}

/** 式で微分できる文字（計算エンジンが、値の無いまま読む文字） */
const LETTERS = ['x', 'y', 'z', 'w', 't', 'u', 'v']
/** 仮引数の、式の表示での書き方 */
function shown(arg: string): string {
  const m = /^([A-Za-z])_?(\d+)$/.exec(arg)
  return m ? `${m[1]}_{${m[2]}}` : arg.length === 1 ? arg : `\\${arg}`
}

/** LaTeX の中の 1 文字の変数を替える（命令の名前と \operatorname{…} の中は替えない） */
export function renameLatex(latex: string, to: Readonly<Record<string, string>>): string {
  return latex.replace(/\\(?:operatorname|mathrm)\*?\{[^{}]*\}|\\[A-Za-z]+|[A-Za-z]/g, (all) => {
    const r = all.length === 1 ? to[all] : undefined
    return r === undefined ? all : /\\[A-Za-z]+$/.test(r) ? `${r} ` : r
  })
}

/**
 * 式での偏微分を頼む文 [成分][引数] と、答えの文字を元の引数に戻す写像。関数を座標の文字で呼んで微分する（右辺の文字を書き換えない）。
 * 右辺に、引数でない同じ文字（ほかの行のスライダーの t など）があると、区別できないので null
 */
export function symbolicAsk(s: MultiSource): { sources: string[][]; back: (latex: string) => string } | null {
  if (s.args.length > LETTERS.length) return null
  const letters = s.args.length === 1 ? ['t'] : LETTERS.slice(0, s.args.length)
  const other = letters.filter((l) => !s.args.includes(l))
  // 右辺は掛け算の記号を省いた文（2s、sin xy）なので、名前の中の文字まで見る。関数の名前（後ろが括弧で 2 文字以上）は除く
  const words = [...s.def.slice(s.def.indexOf('=') + 1).matchAll(/[A-Za-z]+(\()?/g)].filter((m) => !m[1] || m[0].length === 2)
  if (words.some((m) => other.some((l) => m[0].includes(l)) && !KNOWN.test(m[0]))) return null
  const from = Object.fromEntries(s.args.map((a, k) => [letters[k], shown(a)]))
  const f = `${s.name}(${letters.join(',')})`
  const parts = s.outs === 1 ? [f] : Array.from({ length: s.outs }, (_, k) => `${f}*(${unit(s.outs, k).join(',')})`)
  return { sources: parts.map((p) => letters.map((l) => `@diff(${l}) (${p})`)), back: (latex) => renameLatex(latex, from) }
}
/** 右辺に裸で出る、変数でない名前 */
const KNOWN = /^(?:(?:arc)?(?:sin|cos|tan|cot|sec|csc)h?|ln|log|exp|sqrt|alpha|beta|gamma|delta|epsilon|zeta|eta|theta|iota|kappa|lambda|mu|nu|xi|pi|rho|sigma|tau|upsilon|phi|chi|psi|omega)$/

export const matrixLatex = (rows: readonly (readonly string[])[]) => String.raw`\begin{pmatrix}${rows.map((r) => r.join('&')).join('\\\\')}\end{pmatrix}`

/** 数の書き方（有効数字 4 桁） */
export function numberText(v: number): string {
  if (!Number.isFinite(v)) return '—'
  const a = Math.abs(v)
  if (a < 1e-12) return '0'
  const s = a >= 1e6 || a < 1e-3 ? v.toExponential(3).replace(/\.?0+e/, 'e').replace('e+', 'e') : String(Number(v.toPrecision(4)))
  return s.replace(/-/g, '−')
}

/** 行の名前の、文の中での書き方（F_{1} → F_1） */
export const plainName = (s: MultiSource) => s.latexName.replace(/[\\{}]/g, '')

/** 押した点の横の札: F(1, 2, 3) = (2, 3) と、組なら大きさ */
export function pointText(s: MultiSource, at: readonly number[], values: readonly number[]): string {
  const f = plainName(s)
  const head = `${f}(${at.map(numberText).join(', ')}) = `
  if (s.outs === 1) return head + numberText(values[0])
  const size = Math.hypot(...values)
  return `${head}(${values.map(numberText).join(', ')})${Number.isFinite(size) ? `\n|${f}| = ${numberText(size)}` : ''}`
}

/** 曲線の成分ごと（最後は大きさ）のグラフの、点をまとめて聞く写像の行。点 (t, 0) の答えの 1 つ目が値 */
export function chartAsk(s: MultiSource, defs: string): string[] {
  const used = `${defs}\n${s.def}`
  const q = [...'QHKJUVW'].find((c) => !new RegExp(`(?<![A-Za-z])${c}(?![A-Za-z])`).test(used)) ?? 'Q'
  return [...Array.from({ length: s.outs }, (_, k) => `${s.name}(x)*(${unit(s.outs, k).join(',')})`), `abs(${s.name}(x))`].map((v) => `${q}(x,y)=(${v},0)`)
}

/** 成分のグラフの縦の枠: 全部の値が入る広さ。一部の値だけ飛び抜けて大きい（極）ときは、値の多くが入る広さ */
export function fitAll(values: readonly number[]): [number, number] {
  const v = values.filter(Number.isFinite)
  const [a, b] = [Math.min(...v), Math.max(...v)]
  const [lo, hi] = fitHeight(v)
  if (!(b - a < 4 * (hi - lo))) return [lo, hi]
  const pad = b - a > 1e-9 * Math.max(Math.abs(a), Math.abs(b), 1e-300) ? (b - a) * 0.06 : 1
  return [a - pad, b + pad]
}

/** まだ押していないときの点: どれも 1（範囲の外なら真ん中）。曲線は範囲の 6 分の 1 の所。4 つ目からの引数は、行のつまみの値なので入れない */
export function firstPoint(s: MultiSource, box: readonly (readonly [number, number])[], range: readonly [number, number]): number[] {
  if (s.args.length === 1) return [Number((range[0] + (range[1] - range[0]) / 6).toPrecision(3))]
  return s.args.slice(0, 3).map((_, k) => {
    const [lo, hi] = box[k] ?? [0, 2]
    return lo <= 1 && 1 <= hi ? 1 : (lo + hi) / 2
  })
}
