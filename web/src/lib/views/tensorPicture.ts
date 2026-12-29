// テンソルと行列の族の見せ方（core/src/views/tensor_picture.rs）の、画面に依らない部分: ⚙ を出す行の見分けと、⚙ の鍵。
import type { PlotItem } from '../types'

/** ⚙「スライダー 2 つの平面に描く」と、横・縦にするスライダー（plane.rs の SHOWN・KEYS） */
export const PLANE_ON = 'plane'
export const PLANE_KEYS = ['planeX', 'planeY'] as const
/** ⚙「成分の格子にする」（番号の付いた数の族の行。tensor_picture.rs の CELLS） */
export const CELLS_ON = 'tcells'

type Row = Pick<PlotItem, 'latex' | 'kind' | 'scene' | 'error' | 'param'> & Partial<Pick<PlotItem, 'usedParams' | 'params'>> & { view?: PlotItem['view'] }

/** 行が使うスライダーの名前（重なりなし。行を書いた順は計算エンジンが決める） */
export function slidersOf(item: Row): string[] {
  return [...new Set([...(item.usedParams ?? []), ...(item.params ?? [])])]
}

/** 等号・不等号が 1 つだけの行か（括弧の中・添字の中は数えない） */
function oneRelation(latex: string): boolean {
  let depth = 0
  let n = 0
  const text = latex.replace(/\\(?:left|right)(?![a-zA-Z])/g, '').replace(/\\(?:leq?|geq?|leqslant|geqslant)(?![a-zA-Z])/g, '<').replace(/\\(?:begin|end)\{[^}]*\}/g, (m) => (m.startsWith('\\begin') ? '{' : '}'))
  if (/\\(?:in|subset|subseteq|forall|exists|Rightarrow|Leftrightarrow|iff|implies|land|lor|mid|sim|to|mapsto)(?![a-zA-Z])/.test(text)) return false
  for (const c of text) {
    if ('([{'.includes(c)) depth++
    else if (')]}'.includes(c)) depth--
    else if (depth === 0 && (c === '=' || c === '<' || c === '>')) n++
    else if (depth === 0 && c === ',') return false
  }
  return n === 1
}

/** スライダーの平面の図の行か（もう入れてある行と、入れれば描ける見込みのある真偽の行） */
export function isPlaneRow(item: Row): boolean {
  if (item.param !== undefined) return false
  if (item.view?.[PLANE_ON] === true) return true
  // 座標の入った式・定義の行には、今までの図がある。真か偽かを答える行だけ
  return !item.error && /^(?:成り立|決められ|数値では決められ)/.test(item.kind ?? '') && slidersOf(item).length >= 2 && oneRelation(item.latex)
}

/** 機能 tensor_picture の ⚙ を出す行か */
export function isTensorPictureRow(item: Row): boolean {
  return isPlaneRow(item) || isFamilyRow(item)
}

/** 番号の付いた成分を足す行 Σ_k T_{ijk}w_k・S_{ij}=Σ_k …・einsum(…) か（足している項の内訳を出せる。core/src/tensors.rs の terms） */
export function isSumRow(latex: string): boolean {
  const text = latex.replace(/\\(?:left|right|limits|nolimits|displaystyle)(?![a-zA-Z])|\\[,;!: ]|\s/g, '')
  // 左辺は、名前か番号の付いた名前だけ
  const body = text.replace(/^[A-Za-z](?:_(?:[a-z]|\{[a-z,]+\}))?=/, '')
  if (/^\\operatorname\{einsum\}\(/.test(body)) return true
  const sum = /^-?(?:\d+|\\frac\{\w+\}\{\w+\}|[A-Za-z])?\\sum_(?:([a-z])|\{([a-z](?:,[a-z])*)(?:=1)?\})(\^)?/.exec(body)
  if (!sum || /[=<>]|\\(?:infty|leq?|geq?|neq?)(?![a-zA-Z])/.test(body.slice(sum[0].length))) return false
  const letters = (sum[1] ?? sum[2]).split(',')
  const names = [...body.slice(sum[0].length).matchAll(/[A-Za-z]_(?:([a-z])|\{([^{}]*)\})/g)].map((m) => m[1] ?? m[2])
  // 端の書いてある Σ_{k=1}^{n} a_k は数列の和。行列・テンソルの成分があるものだけ
  return names.some((n) => letters.some((v) => n.includes(v)) && (!sum[3] || n.replace(/[^a-z]/g, '').length > 1))
}

/** 成分の格子にできる行か: 番号 2 つ以上の数の族（T_{ijk} = …, 1 ≤ i ≤ 2, …）・テンソルの行・成分を足す行。もう入れてある行も */
export function isFamilyRow(item: Row): boolean {
  if (item.param !== undefined) return false
  if (item.view?.[CELLS_ON] === true) return true
  if (!item.error && isSumRow(item.latex)) return true
  // 軸 3 本からのテンソルの行（core/src/tensors.rs。形の宣言だけの行・真偽の行には出さない）
  if (item.scene?.feature === 'tensors') return !item.error && / のテンソル（軸 \d+ 本、成分/.test(item.kind ?? '')
  return !item.error && /の定義（番号の付いた数の族/.test(item.kind ?? '') && /^\s*[A-Za-z]_\{(?:\s*[a-z]\s*,?){2,}\}/.test(item.latex)
}

// ---- 成分の格子の軸（grid.rs の parts・knobs）----

/** 軸の役: 縦・横・番号を固定・足す */
export type AxisRole = 'down' | 'across' | 'fix' | 'sum'
export const ROLE_NAMES: Record<AxisRole, string> = { down: '縦に並べる', across: '横に並べる', fix: '番号を固定（断面）', sum: '足す（縮約）' }

export interface AxisView {
  size: number
  role: AxisRole
  /** 固定した番号（書いたまま。範囲の外のこともある） */
  index: number
}

/** 計算エンジンが読んだ軸の並び（軸ごとに taxis・tindex の 2 つの項目） */
export function axesOf(item: Pick<PlotItem, 'scene'>): AxisView[] {
  const knobs = item.scene?.knobs ?? []
  const at = knobs.filter((k) => k.key === 'tindex')
  return knobs.filter((k) => k.key === 'taxis').map((k, i) => ({ size: k.value, role: k.name as AxisRole, index: at[i]?.value ?? 1 }))
}

/** 軸 k の役を role にする ⚙ の値。縦・横は 1 つずつなので、もう持っている軸とは入れ替える。ほかの軸は今のまま（選んだものとして覚える） */
export function chooseRole(axes: readonly AxisView[], k: number, role: AxisRole): Record<string, string> {
  const roles = axes.map((a) => a.role)
  const other = role === 'down' || role === 'across' ? roles.indexOf(role) : -1
  if (other >= 0) roles[other] = roles[k]
  roles[k] = role
  return Object.fromEntries(roles.map((r, i) => [`tax${i + 1}`, r]))
}
