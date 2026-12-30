// 行列と流れの展開（core/src/views/expansion.rs）: どの行に「展開」の欄を出すかと、計算エンジンへ一緒に渡す行。
//
// - 欄を出すか（expansionKind）は、式の形と種類の文だけで決める。⚙ を入れると種類の文が替わるので、入れた後は式の形だけを見る
// - 一緒に渡す行（expansionRowsFor）: y''=f'f の行には y'=f(y) の行、Q の入った等式には QᵀQ=I・Q∈O(n)・Sᵀ=S の行。
//   定義と読まれない行なので、ここで渡す（complexRows.ts の complexRowsFor から呼ぶ）
import type { PlotItem } from '../types'
import { perText } from '../perText.ts'

export type ExpansionKind = 'symmetric' | 'product' | 'ordered' | 'tree' | 'flow'

type Row = Pick<PlotItem, 'latex' | 'kind' | 'error' | 'param'> & { view?: PlotItem['view'] }

/** 1 階の導関数の左辺 y'・y^{\prime}・\dot y・\frac{dy}{dx} */
const RATE = String.raw`(?:(?:[A-Za-z]|\\[a-z]+)\s*(?:'|\^\{\\prime\})(?!'|\\prime)|\\dot\{?\s*[A-Za-z]\}?|\\frac\{d\s*[A-Za-z]\}\{d\s*[A-Za-z]\})(?:\\left\([a-z]\\right\)|\([a-z]\))?`
const RATES = new RegExp(String.raw`^\s*${RATE}\s*=`)
/** U'=A(t)U: 左の文字が、右の終わりにもう一度出る */
const LINEAR = /^\s*([A-Z])(?:'|\^\{\\prime\})[^=]*=[^=,]*[^=,\s]\s*\1\s*(?:\\left\(t\\right\)|\(t\))?\s*(?:,.*)?$/
const plainRow = (latex: string) => !/[=<>]|\\(?:le|ge|in|ne|sim|forall|exists|mid)(?![a-z])/.test(latex)

/** 展開の欄を出す行の種類。出さない行なら null */
export function expansionKind(item: Row): ExpansionKind | null {
  if (item.param) return null
  const { latex } = item
  const kind = item.kind ?? ''
  const on = item.view?.exp === true
  if (item.error && !on) return null
  if (LINEAR.test(latex)) return 'ordered'
  if (plainRow(latex)) {
    if (/\\prod(?![a-z])/.test(latex) && /d\s*[a-z]\s*(?:\\right)?\)/.test(latex)) return 'ordered'
    if ((latex.match(/(?:^|[^A-Za-z\\])e\^|\\exp/g) ?? []).length > 1 && !/[+-]\s*e\^/.test(latex) && (on || /指数の積|e\^\(tA\)|行列の列ベクトル|^点$/.test(kind))) return 'product'
    // S^3・F(S)・e^S（行列の値の行）
    if ((on || /^行列の列ベクトル/.test(kind)) && /[A-Z]/.test(latex) && /\^|\(/.test(latex) && !/\\mathsf|\\top|\^\{?T\}?/.test(latex) && !/^\s*\\left\(?\s*[^A-Z]*,/.test(latex)) return 'symmetric'
  }
  if (RATES.test(latex) && (on || /^(?:常微分方程式の解曲線|.*系)/.test(kind))) return 'tree'
  if ((on || /ベクトル場/.test(kind)) && latex.includes(',') && !/[<>]|\\in(?![a-z])/.test(latex) && !RATES.test(latex)) return 'flow'
  return null
}

/** 行の下に欄を出すか（流れは、周期のある関数で書いた場だけ。ほかの場は ⚙ から） */
export function showsExpansion(item: Row): boolean {
  const kind = expansionKind(item)
  return kind !== null && (kind !== 'flow' || item.view?.exp === true || /\\(?:sin|cos)(?![a-z])/.test(item.latex))
}

export const SHOWS = [
  ['whole', '元の式'],
  ['term', '選んだ 1 項'],
  ['sum', '足した所まで'],
  ['rest', '元との差'],
] as const

/** 流れの選ぶ欄: [値, 文, ⚙ の値] */
export const FLOW_SHOWS = [
  ['whole', '元の流れ', { exshow: 'whole' }],
  ['term1', '渦の無い部分', { exshow: 'term', exk: 1 }],
  ['term2', '湧き出しの無い部分', { exshow: 'term', exk: 2 }],
  ['term3', '一定の流れ', { exshow: 'term', exk: 3 }],
] as const

// ---------------------------------------------------------------------------
// 木の図
// ---------------------------------------------------------------------------

export interface Drawn {
  nodes: { x: number; y: number }[]
  edges: [number, number][]
  width: number
  height: number
}

/** 木の文 f''(f, f'f) の、根からの枝 */
export function branches(text: string): unknown[] | null {
  let at = 0
  const skip = () => { while (text[at] === ' ') at++ }
  const tree = (): unknown[] | null => {
    skip()
    if (text[at++] !== 'f') return null
    let m = 0
    while (text[at] === "'") { m++; at++ }
    if (text[at] === '⁽') {
      const end = text.indexOf('⁾', at)
      m = Number([...text.slice(at + 1, end)].map((c) => '⁰¹²³⁴⁵⁶⁷⁸⁹'.indexOf(c)).join(''))
      at = end + 1
    }
    if (m === 0) return []
    if (text[at] !== '(') {
      const one = tree()
      return one && [one]
    }
    at++
    const all: unknown[] = []
    for (;;) {
      const one = tree()
      if (!one) return null
      all.push(one)
      skip()
      const c = text[at++]
      if (c === ')') return all.length === m ? all : null
      if (c !== ',') return null
    }
  }
  const out = tree()
  return out && at === text.length ? out : null
}

/** 木を、根を下にして並べる（葉を左から 1 ずつ、親は子の真ん中） */
export function drawTree(text: string): Drawn | null {
  const root = branches(text)
  if (!root) return null
  const nodes: Drawn['nodes'] = []
  const edges: Drawn['edges'] = []
  let leaves = 0
  let height = 0
  const put = (t: unknown[], depth: number): number => {
    height = Math.max(height, depth)
    const own = nodes.push({ x: 0, y: depth }) - 1
    const below = (t as unknown[][]).map((c) => put(c, depth + 1))
    nodes[own].x = below.length === 0 ? leaves++ : below.reduce((s, k) => s + nodes[k].x, 0) / below.length
    for (const k of below) edges.push([own, k])
    return own
  }
  put(root, 0)
  return { nodes, edges, width: Math.max(0, leaves - 1), height }
}

// ---------------------------------------------------------------------------
// 一緒に渡す行（計算エンジンの文）
// ---------------------------------------------------------------------------

const NAME = String.raw`(?:[A-Za-z]|\{\w+\})`
/** 2 階から上の導関数の左辺の文字 */
const HIGH = new RegExp(String.raw`^\s*(?:(${NAME})\s*(?:'{2,}|\^\(\(\d+\)\))|@diff\([a-z],\d+\)\s*(${NAME}))\s*=`)
/** 1 階の方程式 1 つの行の文字 */
const FIRST = new RegExp(String.raw`^\s*(?:(${NAME})\s*'(?!')|@diff\([a-z]\)\s*(${NAME}))\s*=[^=]*$`)
/** Q^(T)Q=I・QQ^(T)=I・S^(T)=S・S=S^(T)・Q∈O(3)・S∈{Sym} (3) の文字 */
const SPECIAL = [
  new RegExp(String.raw`^\s*(${NAME})\s*\^\(T\)\s*\1\s*=\s*I\s*$`),
  new RegExp(String.raw`^\s*(${NAME})\s*\1\s*\^\(T\)\s*=\s*I\s*$`),
  new RegExp(String.raw`^\s*(${NAME})\s*\^\(T\)\s*=\s*\1\s*$`),
  new RegExp(String.raw`^\s*(${NAME})\s*=\s*\1\s*\^\(T\)\s*$`),
  new RegExp(String.raw`^\s*(${NAME})\s*∈\s*\{?(?:SO|O|Sym)\}?\s*\(\d+\)\s*$`),
]
const special = perText((r) => SPECIAL.map((p) => p.exec(r)?.[1]).find((n) => n !== undefined))
const first = perText((r) => { const m = FIRST.exec(r); return m ? (m[1] ?? m[2]) : undefined })
const has = (r: string, name: string) => new RegExp(String.raw`(?<![A-Za-z{@])${name.replace(/[{}]/g, (b) => `\\${b}`)}|(?<=[A-Z])${name.replace(/[{}]/g, (b) => `\\${b}`)}`).test(r)

/** 行 `at` に渡す行の番号 */
export function expansionRowsFor(rows: readonly (string | null)[], at: number): number[] {
  const own = rows[at] ?? null
  if (own === null || own.includes('\n') || !own.includes('=')) return []
  const high = HIGH.exec(own)
  const name = high && (high[1] ?? high[2])
  const matrices = special(own) === undefined
  return rows.flatMap((r, k) => {
    if (r === null || k === at || r.includes('\n')) return []
    if (name && first(r) === name) return [k]
    const s = matrices ? special(r) : undefined
    return s !== undefined && has(own, s) ? [k] : []
  })
}

/** ほかの行の読み方を決める行か（変わったら、使う行を計算し直す） */
export function isExpansionRow(source: string | null): boolean {
  return source !== null && !source.includes('\n') && (first(source) !== undefined || special(source) !== undefined)
}
