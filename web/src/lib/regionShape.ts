// 表示範囲の形（直方体のほかに、球・円柱・トーラス・式）。欄の文字（LaTeX。スライダーの名前も書ける）から、計算エンジンの条件の文
// （core/src/clip_region.rs）を作る。球・円柱・トーラスでは、設定の箱も形がちょうど入る大きさになる

import { latexToText } from './latex.ts'
import { coordName } from './params.ts'

export const REGION_SHAPES = ['box', 'ball', 'cylinder', 'torus', 'formula'] as const
export type RegionShape = (typeof REGION_SHAPES)[number]
export const REGION_NAMES: Record<RegionShape, string> = { box: '直方体', ball: '球', cylinder: '円柱', torus: 'トーラス', formula: '式で書く' }

export interface RegionSpec {
  shape: RegionShape
  /** 半径。球・円柱の半径、トーラスは輪の半径（LaTeX） */
  radius: string
  /** トーラスの管の半径 */
  tube: string
  center: [string, string, string]
  /** 式で書くときの条件（LaTeX。x² + y² ≤ 4 など） */
  formula: string
}

export const BOX_REGION: RegionSpec = { shape: 'box', radius: '', tube: '', center: ['0', '0', '0'], formula: '' }

const tidy = (v: number) => String(Number(v.toPrecision(2)))

/** 形を選んだとき: 空の欄に、今の範囲（半幅 half）に収まる大きさを入れる。書いてある欄は残す */
export function withShape(spec: RegionSpec, shape: RegionShape, half: number): RegionSpec {
  const next = { ...spec, center: [...spec.center] as RegionSpec['center'], shape }
  if (shape === 'box') return next
  if (!next.radius.trim()) next.radius = tidy(half * 0.6)
  if (!next.tube.trim()) next.tube = tidy(half * 0.2)
  if (shape === 'formula' && !next.formula.trim()) next.formula = spec.shape === 'box' ? 'x^2+y^2+z^2\\le ' + tidy(half * half * 0.36) : regionLatex(spec)
  return next
}

/** 大きさの違う桁の欄をそのまま式に入れる。1 つの数・文字のほかは括弧で囲む */
const part = (latex: string) => (/^\s*(?:\d+(?:\.\d+)?|[A-Za-z])\s*$/.test(latex) ? latex.trim() : `\\left(${latex}\\right)`)
/** (x − a)²。a が 0 なら x² */
const square = (name: string, a: string) => (a.trim() === '0' || a.trim() === '' ? `${name}^2` : `\\left(${name}-${part(a)}\\right)^2`)

/** 形の条件の LaTeX（欄の下に見せる式。計算もこれを使う）。直方体なら空。n は見ている空間の次元（球は n 次元の球） */
export function regionLatex(spec: RegionSpec, n = 3): string {
  const [a, b, c] = spec.center
  const [r, s] = [part(spec.radius), part(spec.tube)]
  switch (spec.shape) {
    case 'box':
      return ''
    case 'ball':
      return `${['x', 'y', 'z'].map((v, k) => square(v, spec.center[k])).join('+')}${Array.from({ length: Math.max(0, n - 3) }, (_, k) => `+${coordLatex(k + 3)}^2`).join('')}\\le ${r}^2`
    case 'cylinder':
      return `${square('x', a)}+${square('y', b)}\\le ${r}^2`
    case 'torus':
      return `\\left(\\sqrt{${square('x', a)}+${square('y', b)}}-${r}\\right)^2+${square('z', c)}\\le ${s}^2`
    case 'formula':
      return spec.formula
  }
}

/** 1 つの数だけの欄なら、その数 */
const numeric = (latex: string) => (/^\s*-?\d+(?:\.\d+)?\s*$/.test(latex) ? Number(latex) : null)
/** 枠の線が箱の面に重ならないための余り */
const ROOM = 1.02
/** 球・円柱・トーラスで、形がちょうど入る箱の端の式（座標の番号 → [最小, 最大] の LaTeX）。端を形で決めない座標は無し */
export function regionEnds(spec: RegionSpec): Record<number, [string, string]> {
  const { shape, radius, tube, center } = spec
  if (shape === 'box' || shape === 'formula' || !radius.trim() || (shape === 'torus' && !tube.trim())) return {}
  const pair = (c: string, reach: string[]): [string, string] => {
    const [at, all] = [numeric(c || '0'), reach.map(numeric)]
    if (at !== null && all.every((v) => v !== null)) {
      const r = ROOM * all.reduce<number>((s, v) => s + v!, 0)
      return [at - r, at + r].map((v) => String(Number(v.toPrecision(10)))) as [string, string]
    }
    const r = `${ROOM}\\left(${reach.join('+')}\\right)`
    return [`${part(c || '0')}-${r}`, `${part(c || '0')}+${r}`]
  }
  const wide = shape === 'torus' ? [radius, tube] : [radius]
  const ends: Record<number, [string, string]> = { 0: pair(center[0], wide), 1: pair(center[1], wide) }
  if (shape !== 'cylinder') ends[2] = pair(center[2], shape === 'torus' ? [tube] : [radius])
  return ends
}

const coordLatex = (k: number) => coordName(k).replace(/_?(\d+)$/, '_{$1}')

export interface RegionText {
  /** 計算エンジンに渡す条件。効かせないときは空 */
  text: string
  /** 効かせないわけ */
  problem?: string
  /** 等号だけの式を、内側・外側の条件に替えた LaTeX */
  inside?: string
  outside?: string
}

/** 計算エンジンの条件の文 */
export function regionText(spec: RegionSpec, n = 3): RegionText {
  if (spec.shape === 'box') return { text: '' }
  const need = spec.shape === 'formula' ? [spec.formula] : [spec.radius, ...(spec.shape === 'torus' ? [spec.tube] : [])]
  if (need.some((f) => !f.trim())) return { text: '', problem: spec.shape === 'formula' ? '条件を書いてください（例: x² + y² ≤ 4）' : '半径を書いてください' }
  const latex = regionLatex(spec, n)
  let text: string
  try {
    text = latexToText(latex)
  } catch (e) {
    return { text: '', problem: e instanceof Error ? e.message : '式を読めません' }
  }
  if (/[<>≤≥∈]/.test(text)) return { text }
  const cut = latex.split('=')
  if (cut.length === 2) return { text: '', problem: '等号だけの式には、内側がありません', inside: `${cut[0]}\\le ${cut[1]}`, outside: `${cut[0]}\\ge ${cut[1]}` }
  return { text: '', problem: '≤ か ≥ を使った条件で書いてください（例: x² + y² ≤ 4）' }
}

/** 行の式を、そのまま表示範囲の条件にできるか（不等式か、等式の両辺が座標の式の行。定義 a = 2・f(x) = x² は除く） */
export function regionRow(latex: string): boolean {
  const s = latex.replace(/\\(?:left|right|,|;|!|quad)(?![A-Za-z])/g, '')
  if (/\\(?:in|to|mapsto|forall|exists|sum|int|prod|lim|begin|\{|mid)(?![A-Za-z])|:=/.test(s) || !/[xyz]/.test(s.replace(/\\[A-Za-z]+/g, ' '))) return false
  if (/<|>|\\(?:leq?|geq?|leqslant|geqslant|lt|gt)(?![A-Za-z])/.test(s)) return true
  const sides = s.split('=')
  return sides.length === 2 && !/^\s*(?:\\?[A-Za-z]+(?:_\{?\w+\}?)?)\s*(?:\(.*\))?\s*$/.test(sides[0])
}

/** 保存データ・共有リンクから。形の合わないものは直方体 */
export function savedRegion(v: unknown): RegionSpec {
  const s = v as Partial<RegionSpec> | null
  const words = (x: unknown): x is string => typeof x === 'string' && x.length <= 2000
  if (!s || typeof s !== 'object' || !REGION_SHAPES.includes(s.shape as RegionShape) || !words(s.radius) || !words(s.tube) || !words(s.formula)) return BOX_REGION
  if (!Array.isArray(s.center) || s.center.length !== 3 || !s.center.every(words)) return BOX_REGION
  return { shape: s.shape as RegionShape, radius: s.radius, tube: s.tube, center: [s.center[0], s.center[1], s.center[2]], formula: s.formula }
}
