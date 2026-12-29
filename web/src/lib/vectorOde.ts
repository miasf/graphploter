// ベクトルの微分方程式の行 \mathbf r''=-\mathbf r/|\mathbf r|^3 と、別の行の条件 \mathbf r(0)=(1,0)・解を使う行の、文からの見分け。
// 方程式を解くのは計算エンジン（core/src/vector_ode.rs）。ここは、どの条件・どの使う行を、どの方程式の行に付けるかに使う名前だけを決める
// （付ける決まりは、数の方程式と同じ odeConditions.ts）

import { latexToText } from './latex.ts'
import { bare, leibniz, loneStates } from './odeSystems.ts'

/** 太字・矢印のベクトルの名前（LaTeX） */
const BOLD = String.raw`\\(?:mathbf|boldsymbol|bm|vec|overrightarrow)\s*(?:\{\s*\\?([A-Za-z]+)\s*\}|\\([A-Za-z]+)|([A-Za-z]))(?:\s*_\s*(?:(\d)|\{\s*(\d+)\s*\}))?`
const NAME = String.raw`(\{vec_[A-Za-z0-9]+\})`
/** 導関数: {vec_r}'(t)・@diff(t)({vec_r}(t)) */
const DERIVED = new RegExp(`${NAME}('+)(\\([A-Za-z]\\)|(?!\\())|@diff\\((?:[A-Za-z]|\\{[a-z]+\\})(?:,(\\d))?\\)\\(*${NAME}('*)`, 'g')
const CONDITION = new RegExp(`^${NAME}'*\\(.+\\)$`)

function textOf(latex: string): string | null {
  try {
    return leibniz(latexToText(latex).replace(/\s+/g, '').replace(/′/g, "'"))
  } catch {
    return null
  }
}

/** 括弧の外の `,` で分ける */
function topLevel(text: string): string[] {
  const out: string[] = []
  let [depth, from] = [0, 0]
  for (let k = 0; k <= text.length; k++) {
    const c = text[k]
    if (c === undefined || (c === ',' && depth === 0)) {
      out.push(text.slice(from, k))
      from = k + 1
    } else if ('([{⟦⦃'.includes(c)) depth++
    else if (')]}⟧⦄'.includes(c)) depth--
  }
  return out
}

/** 値がベクトルの文か（組 (a,b)・縦の並び・太字の名前） */
export function isVectorValue(latex: string): boolean {
  const text = textOf(latex)
  if (text === null) return false
  if (text.includes('⟦') || text.includes('{vec_')) return true
  const inner = /^[-+]?[^()]*\((.*)\)$/.exec(text)?.[1]
  return inner !== undefined && topLevel(inner).length > 1 && /(?:^|[^A-Za-z}])\($|^\($/.test(text.slice(0, text.length - inner.length - 1))
}

const READ = new Map<string, string[] | null>()

/**
 * 太字の未知のベクトルの方程式の行なら、状態の名前（vec_r・vec_r'）。式が 1 本で、左辺が導関数 1 つ（係数が付いてもよい）か、右辺が 0 の行。
 * $\mathbf r\cdot\mathbf r'=0$・$\frac d{dt}(\mathbf r\times\mathbf r')=\mathbf 0$ は、解についての主張なので null
 */
export function vectorStates(latex: string): string[] | null {
  if (!latex.includes('=') || !/\\(?:mathbf|boldsymbol|bm|vec|overrightarrow)(?![A-Za-z])/.test(latex)) return null
  let known = READ.get(latex)
  if (known === undefined) {
    known = readStates(latex)
    if (READ.size > 500) READ.clear()
    READ.set(latex, known)
  }
  return known
}

function readStates(latex: string): string[] | null {
  const text = textOf(latex)
  if (text === null || /[<>≤≥∈≠⇒⇔∀∃∧∨]/.test(text.replace(/,[^,]*(?:<=?|≤)[^,]*$/, ''))) return null
  let own: string[] | null = null
  for (const part of topLevel(text)) {
    const sides = part.split('=')
    if (sides.length !== 2) {
      if (/[<≤]/.test(part)) continue
      return null
    }
    const [left, right] = sides as [string, string]
    if (CONDITION.test(left) && !/^[^(]*'+\([A-Za-z]\)$/.test(left)) continue
    if (own !== null || /×|\*|abs\(|@norm/.test(left)) return null
    const found = [...part.matchAll(DERIVED)].map((m) => (m[1] ? { name: bare(m[1]), order: m[2]!.length } : { name: bare(m[5]!), order: Number(m[4] ?? 1) + m[6]!.length }))
    const first = [...left.matchAll(new RegExp(DERIVED.source, 'g'))][0]
    if (!first) return null
    const name = bare(first[1] ?? first[5]!)
    if (right !== '0' && left.split(`{${name}}`).length !== 2) return null
    const order = Math.max(...found.filter((f) => f.name === name).map((f) => f.order))
    own = Array.from({ length: order }, (_, i) => name + "'".repeat(i))
  }
  return own
}

/** 計算エンジンの種類の文が、ベクトルの微分方程式の行か */
export const isVectorKind = (kind: string) => kind.startsWith('ベクトルの微分方程式') || kind.startsWith('連立の微分方程式の 1 つ')

/** 一覧の行 */
interface Row {
  id: number
  latex: string
}

/**
 * ほかの行が決めた名前 `taken` から、「方程式と条件より下に書いた解 $\mathbf r(t)=(\cos t,\sin t)$」の名前を除いたもの。
 * 数の方程式の下の $w(t)=\dots$ は、今までどおり関数の定義
 */
export function vectorTaken(rows: Row[], taken: ReadonlySet<string>): ReadonlySet<string> {
  const equations = rows.map((r) => (r.latex.includes('=') ? (vectorStates(r.latex) ?? loneStates(r.latex)) : null))
  const names = new Set(equations.flatMap((s) => (s ? [s[0]!] : [])).filter((n) => taken.has(n)))
  if (names.size === 0) return taken
  const out = new Set(taken)
  for (const n of names) {
    const written = n.startsWith('vec_') ? `{${n}}` : n
    const at = equations.findIndex((s) => s?.[0] === n)
    const texts = rows.map((r) => textOf(r.latex) ?? '')
    const heads = texts.flatMap((t, k) => (t.startsWith(`${written}(`) && /^\([A-Za-z]\)=/.test(t.slice(written.length)) ? [k] : []))
    const value = texts.some((t) => t.startsWith(`${written}=`))
    const given = texts.flatMap((t) => topLevel(t)).filter((p) => p.startsWith(written) && VALUED.test(p.slice(written.length)))
    const vector = n.startsWith('vec_') || given.some((p) => isTuple(p.slice(p.indexOf('=') + 1)))
    if (vector && given.length > 0 && !value && heads.length > 0 && heads.every((k) => k > at)) out.delete(n)
  }
  return out
}

/** エンジンの文の、値がベクトルか */
const isTuple = (text: string) => text.includes('⟦') || text.includes('{vec_') || /(?:^|[^A-Za-z}])\([^()]*(?:\([^()]*\)[^()]*)*,/.test(text)

/** 行に出てくる太字のベクトルの名前（vec_r。番号の付いた \mathbf r_0 は vec_r0） */
export function boldNames(latex: string): Set<string> {
  const out = new Set<string>()
  for (const m of latex.matchAll(new RegExp(BOLD, 'g'))) out.add(`vec_${m[1] ?? m[2] ?? m[3]}${m[4] ?? m[5] ?? ''}`)
  return out
}

/** 成分 r_1(t)・r_{2}'(t) のもとの文字（r） */
export function componentsIn(latex: string): string[] {
  return [...latex.matchAll(/(?<![A-Za-z\\])([A-Za-z])\s*_\s*(?:\{\s*\d\s*\}|\d)\s*(?:['’]|\^\{\\prime+\})*\s*(?:\\left\s*)?\(/g)].map((m) => m[1]!)
}

/**
 * 解についての主張になる、導関数の行の id: 条件のあるベクトルの方程式より下に書いた、同じ名前の $\mathbf r'(t)=\dots$
 * （$\mathbf r''=(0,-g)$ と条件の下の $\mathbf r'(t)=(1,2-gt)$）
 */
export function laterEquations(rows: Row[]): ReadonlySet<number> {
  const out = new Set<number>()
  const names = rows.map((r) => (r.latex.includes('=') ? (vectorStates(r.latex) ?? loneStates(r.latex))?.[0] : undefined))
  rows.forEach((r, k) => {
    const n = names[k]
    if (n === undefined || names.indexOf(n) === k) return
    const written = n.startsWith('vec_') ? `{${n}}` : n
    const given = rows.flatMap((x) => topLevel(textOf(x.latex) ?? '')).filter((p) => p.startsWith(written) && VALUED.test(p.slice(written.length)))
    if (given.length > 0 && (n.startsWith('vec_') || given.some((p) => isTuple(p.slice(p.indexOf('=') + 1))))) out.add(r.id)
  })
  return out
}

/** 決まった時刻の条件の、名前の後ろ */
const VALUED = /^'*\([^A-Za-z]*(?:pi)?[^A-Za-z]*\)=/

/** 値がベクトルの条件 $\mathbf x(0)=(1,0)$ を、計算エンジンが返した座標の成分（x・y）の条件に分けたときの、成分ごとの値の位置 */
export function componentSpans(value: string): [number, number][] | null {
  const open = /^\s*(?:\\left\s*)?\(/.exec(value)
  const close = /(?:\\right\s*)?\)\s*$/.exec(value)
  if (!open || !close || close.index < open[0].length) return null
  const out: [number, number][] = []
  let [depth, from] = [0, open[0].length]
  for (let k = from; k <= close.index; k++) {
    if (k === close.index || (value[k] === ',' && depth === 0)) {
      out.push([from, k])
      from = k + 1
    } else if ('([{'.includes(value[k]!)) depth++
    else if (')]}'.includes(value[k]!)) depth--
  }
  return out.length > 1 && out.every(([a, b]) => value.slice(a, b).trim() !== '') ? out : null
}

/** 行の状態の名前: 太字の方程式か、値がベクトルの条件・右辺を持つ文字の方程式 */
export function vectorRowStates(latex: string, kind: string | undefined): string[] | null {
  return vectorStates(latex) ?? (kind !== undefined && isVectorKind(kind) ? loneStates(latex) : null)
}
