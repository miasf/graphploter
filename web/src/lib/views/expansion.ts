// 乱数の行の ⚙「展開」の選び方（ExpansionOptions.svelte）。鍵の意味は core/src/views/random/expansion.rs の頭の表と同じ
import type { PlotItem } from '../types'

export type ExpansionKey = 'kappa' | 'poly' | 'effects' | 'pairs'

/** 展開のしかた。most は項のスライダーの右の端（欄には、もっと大きい数も入れられる） */
export const EXPANSIONS: readonly { key: ExpansionKey; label: string; most: number }[] = [
  { key: 'kappa', label: 'キュムラント: ln E[e^(tX)]', most: 12 },
  { key: 'poly', label: '直交多項式（乱数 1 つの量）', most: 20 },
  { key: 'effects', label: '主効果と交互作用（独立な乱数の量）', most: 8 },
  { key: 'pairs', label: '積の平均の組み分け', most: 15 },
]

export const STAGES = [
  ['whole', '元の式'],
  ['term', '選んだ 1 項だけ'],
  ['sum', '足した所まで'],
  ['rest', '元との差'],
] as const

type Row = Pick<PlotItem, 'latex'> & { view?: PlotItem['view'] }

/** 選んである展開（無ければ null） */
export function expansionOf(item: Row): ExpansionKey | null {
  return EXPANSIONS.find((e) => e.key === item.view?.expand)?.key ?? null
}

export function stageOf(item: Row): string {
  const v = String(item.view?.exstage ?? 'sum')
  return STAGES.some((s) => s[0] === v) ? v : 'sum'
}

/** 行の全体が平均 E[…] 1 つか（E[X]E[Y]・E[X]=1 は違う） */
export function isMeanRow(latex: string): boolean {
  const text = latex.replace(/\\(?:left|right|,|;|!|:)(?![a-zA-Z])/g, '').replace(/\s+/g, '')
  const m = /^(?:E|\\mathbb\{?E\}?|\\mathrm\{E\}|\\operatorname\{E\})([[(])/.exec(text)
  if (!m) return false
  let depth = 0
  for (let k = m[0].length - 1; k < text.length; k++) {
    if ('[('.includes(text[k])) depth++
    else if ('])'.includes(text[k]) && --depth === 0) return k === text.length - 1 && !/\\mid(?![a-z])|\|/.test(text)
  }
  return false
}

/** 行に出す展開: 宣言・量だけの行と、平均だけの行 */
export function expansionsFor(item: Row): ExpansionKey[] {
  if (isMeanRow(item.latex)) return ['pairs']
  // 確率・平均などの値の行・座標の入った行には出さない
  if (/(?:^|[^A-Za-z\\])(?:P|E|V)\s*(?:\\left)?\s*[[(]|\\operatorname\{(?:Var|Cov|Corr)\}|\\mathbb|\\kappa|\\perp|\\leq?(?![a-z])|\\geq?(?![a-z])|[<>]/.test(item.latex)) return []
  // 組 (X, Y) の行・宣言は、数 1 つの量でない
  if (/^\s*(?:\\left)?\(/.test(item.latex) && (/\\sim(?![a-zA-Z])/.test(item.latex) || !/[^)\s]\s*$/.test(item.latex) && topComma(item.latex))) return []
  return /\\sim(?![a-zA-Z])/.test(item.latex) ? ['kappa', 'poly'] : ['kappa', 'poly', 'effects']
}

/** いちばん外の括弧の中に、カンマがあるか */
function topComma(latex: string): boolean {
  let depth = 0
  for (const c of latex.replace(/\\(?:left|right)/g, '')) {
    if ('([{'.includes(c)) depth++
    else if (')]}'.includes(c)) depth--
    else if (c === ',' && depth === 1) return true
  }
  return false
}

/** 項の数を決めていないときの、エンジンの既定（主効果は「平均 + 入力の数」、組み分けは「2 つずつの組すべて」。小さなグラフの長さからは分からないので、図の文から読む） */
export function startTerms(item: Row & { kind?: string | null }): number {
  const shown = /(\d+) (?:番目の項|項を足した|項の和)/.exec(item.kind ?? '')
  if (shown) return Number(shown[1])
  return { kappa: 3, poly: 4, effects: 3, pairs: 3 }[expansionOf(item) ?? 'kappa']
}
