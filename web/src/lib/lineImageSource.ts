// 定義域に線を描ける写像の行（lineImage.ts）の読み方: ℂ → ℂⁿ と ℝ² → ℝⁿ（n ≥ 2）。
//   f(z) = …・f(z) = (…, …)・F(u, v) = (…, …)・縦ベクトル・f: ℂ → ℂ², f(z) = (…)・f: ℂ → ℂ², z ↦ (…)・z ↦ …・(u, v) ↦ (…)
// 像の図は、ℂⁿ なら成分 1 つに 1 枚（実部と虚部）、ℝⁿ なら成分 2 つずつに 1 枚。成分の数が奇数なら、最後の 1 枚は 1 つ目の成分と組にする。
// 計算エンジンには、図 1 枚ごとに平面から平面への写像 Q(z) = …・Q(u, v) = (…, …) を聞く（evalExpr.ts の planeValues）

import { complexText, complexSourceOf, type Point } from './complexRow.ts'
import { latexToText } from './latex.ts'
import { numberText } from './multiPoint.ts'
import type { Values } from './lineImage.ts'

export interface Frame {
  title: string
  across: string
  up: string
}
export interface LineMap {
  complex: boolean
  /** 変数の名前（計算エンジンの書き方。ℂ なら 1 つ、ℝ² なら 2 つ） */
  args: string[]
  /** 値の成分の数（ℂⁿ・ℝⁿ の n） */
  outs: number
  /** 定義域の図の題と、横・縦の軸の名前 */
  domain: string
  axes: [string, string]
  frames: Frame[]
  /** 図 1 枚ごとの、平面から平面への写像の文 */
  asks: string[]
  /** 聞くときに要る自分の定義（成分に分けて書けない式だけ） */
  own?: string
}

const OPEN = '([{⦃⟦'
const CLOSE = ')]}⦄⟧'
/** 一番外の mark で分ける。括弧が合わなければ null */
function split(s: string, mark: string): string[] | null {
  const out: string[] = []
  let [depth, from] = [0, 0]
  for (let i = 0; i < s.length; i++) {
    if (OPEN.includes(s[i])) depth++
    else if (CLOSE.includes(s[i])) depth--
    else if (s[i] === mark && depth === 0) {
      out.push(s.slice(from, i))
      from = i + 1
    }
    if (depth < 0) return null
  }
  return depth === 0 ? [...out, s.slice(from)].map((p) => p.trim()) : null
}
/** 始めの括弧が、最後の括弧で閉じるか */
function wraps(s: string): boolean {
  let depth = 0
  for (let i = 0; i < s.length; i++) {
    if (OPEN.includes(s[i])) depth++
    else if (CLOSE.includes(s[i]) && --depth === 0) return i === s.length - 1
  }
  return false
}
/** 組 (a, b, …)・縦ベクトル ⟦a; b; …⟧ の成分。ほかの形なら null */
export function componentsOf(body: string): string[] | null {
  const s = body.trim()
  if (!wraps(s)) return null
  const inner = s.slice(1, -1)
  if (s[0] === '(') {
    const parts = split(inner, ',')
    return parts && parts.length > 1 && parts.every((p) => p !== '') ? parts : parts?.length === 1 && wraps(inner.trim()) ? componentsOf(inner) : null
  }
  if (s[0] !== '⟦' || split(inner, ',')?.length !== 1) return null
  const parts = split(inner, ';')
  return parts && parts.length > 1 && parts.every((p) => p !== '') ? parts : null
}
/** 組の和・組の数倍 x(1, 2) + y(0, 1) の、成分の数。読めなければ 0 */
function sizeOf(written: string, args: readonly string[]): number {
  // 引数の文字のすぐ後ろの括弧は掛け算（x(1, 2)）
  const body = args.reduce((s, a) => s.replace(new RegExp(`(?<![A-Za-z])${a}\\s*(?=\\()`, 'g'), ' '), written)
  const sizes = new Set([...body.matchAll(/\((?:[^()]|\((?:[^()]|\([^()]*\))*\))*\)|⟦[^⟦⟧]*⟧/g)].map((m) => componentsOf(m[0])?.length ?? 0).filter((n) => n > 1))
  return sizes.size === 1 && !/[A-Za-z]\(/.test(body.replace(/\b(?:sin|cos|tan|exp|ln|log|sqrt|abs|sinh|cosh|tanh)\(/g, '')) ? [...sizes][0] : 0
}

const NOT_VALUE = /[=<>≤≥≠|∧∨¬⇒⇐⇔∪∩∖∈∉↦∀∃]/
const plain = (a: string) => a.trim().replace(/^\{(\w+)\}$/, '$1')
const written = (a: string) => (/^[A-Za-z]$|_|\d/.test(a) ? a : `{${a}}`)
const GREEK: Record<string, string> = { zeta: 'ζ', xi: 'ξ', eta: 'η', theta: 'θ', phi: 'φ', varphi: 'φ', alpha: 'α', beta: 'β', gamma: 'γ', sigma: 'σ', tau: 'τ', rho: 'ρ', lambda: 'λ', mu: 'μ', omega: 'ω', psi: 'ψ', Phi: 'Φ', Psi: 'Ψ' }
const sub = (n: number | string) => [...String(n)].map((c) => '₀₁₂₃₄₅₆₇₈₉'[Number(c)] ?? c).join('')
const shown = (a: string) => { const m = /^([A-Za-z]+?)_?(\d*)$/.exec(a); return m ? (GREEK[m[1]] ?? m[1]) + sub(m[2]) : a }

interface Read { name?: string; args: string[]; body: string; complex: boolean; def?: string }

const SPACE = { C: /^(?:ℂ|ℂ\^\(1\))$/, R2: /^(?:ℝ\^\(?2\)?|ℝ×ℝ)$/ }
/** 書いてある定義域。ℂ と ℝ² の全体だけ（一部だけの定義域は、外の点に値があるように見えるので読まない） */
const domainOf = (text: string): 'C' | 'R2' | null => {
  const t = text.replace(/\s/g, '')
  return SPACE.C.test(t) ? 'C' : SPACE.R2.test(t) ? 'R2' : null
}

function read(latex: string, isComplex: (letter: string) => boolean): Read | null {
  // f: A → B, x ↦ 式 は、計算エンジンの文では順序対の集合になるので、LaTeX のまま分ける
  const arrow = /^(?:\s*((?:\\(?!left|right|mathbb)[A-Za-z]+|[A-Za-z])(?:_(?:\{\w+\}|\w))?)\s*(?:\\colon|:)\s*(.+?)\\(?:to|rightarrow|longrightarrow)(?![A-Za-z])(.+?),(?:\\[ ,;:!]|\\quad|~|\s)*)?([^=]+?)\\(?:long)?mapsto(?![A-Za-z])(.+)$/s.exec(latex)
  if (arrow) {
    const [, name, from, , vars, right] = arrow
    const inner = latexToText(vars).trim()
    const args = (wraps(inner) ? split(inner.slice(1, -1), ',') : [inner])?.map(plain)
    if (!args) return null
    const domain = from === undefined ? null : domainOf(latexToText(from))
    if (from !== undefined && !domain) return null
    const complex = domain ? domain === 'C' : args.length === 1 && isComplex(args[0])
    return { ...(name ? { name: plain(latexToText(name)) } : {}), args, body: latexToText(right).trim(), complex }
  }
  const text = latexToText(latex).trim()
  const space = /^@spacemap\((.*)\)$/s.exec(text)
  if (space) {
    const parts = split(space[1], ';')
    if (parts?.length !== 5) return null
    const domain = domainOf(parts[1])
    return domain && { name: plain(parts[0]), args: split(parts[3], ',')!.map(plain), body: parts[4], complex: domain === 'C' }
  }
  const m = /^(\{\w+\}|[A-Za-z]\w*)\s*\(([^()=]*)\)\s*=([^=].*)$/s.exec(text)
  if (!m) return null
  const args = m[2].split(',').map(plain)
  return { name: plain(m[1]), args, body: m[3].trim(), complex: args.length === 1 && isComplex(args[0]), def: text }
}

const known = new Map<string, LineMap | null>()
/** 線を描ける写像の行なら、その読み方。declared は、ほかの行で複素数と決めた文字か */
export function lineMapOf(latex: string, declared: (letter: string) => boolean = () => false): LineMap | null {
  // 決めた文字で読みが変わるので、変数になりうる文字の答えも鍵に入れる
  const key = `${[...'abcdghkmnpqrstuvxyz'].filter(declared).join('')} ${latex}`
  const hit = known.get(key)
  if (hit !== undefined) return hit
  if (known.size > 300) known.clear()
  let out: LineMap | null = null
  try {
    out = make(latex, (a) => a === 'z' || a === 'w' || a === 'zeta' || declared(a))
  } catch {
    // 読めない書きかけの行
  }
  known.set(key, out)
  return out
}

function make(latex: string, isComplex: (letter: string) => boolean): LineMap | null {
  if (latex.trim() === '') return null
  const r = read(latex, isComplex)
  if (!r) {
    // z の式だけの行（z² + 1）
    const src = complexSourceOf(latex)
    return src ? complexMap(undefined, plain(src.variable.replace('\\', '')), 1, [src.map]) : null
  }
  if (r.args.length !== (r.complex ? 1 : 2) || new Set(r.args).size !== r.args.length || r.args.some((a) => !/^[A-Za-z]\w*$/.test(a)) || NOT_VALUE.test(r.body) || r.body === '') return null
  const parts = componentsOf(r.body)
  const taken = `${latexToText(latex)}`
  const q = [...'QHKJUVW'].find((c) => !new RegExp(`(?<![A-Za-z])${c}(?![A-Za-z])`).test(taken)) ?? 'Q'
  if (r.complex) {
    const [a] = r.args
    const direct = a === 'z' || a === 'w' || a === 'zeta'
    const ask = (p: string) => (direct ? `${q}(${written(a)})=${p}` : `${q}(z)=@at(${p},${written(a)},z)`)
    return complexMap(r.name, a, parts?.length ?? 1, (parts ?? [r.body]).map(ask))
  }
  const [a, b] = r.args.map(written)
  const outs = parts?.length ?? (r.def ? sizeOf(r.body, r.args) : 0)
  if (outs < 2) return null
  const unit = (k: number) => `(${Array.from({ length: outs }, (_, j) => (j === k ? 1 : 0)).join(',')})`
  const part = (k: number) => parts?.[k] ?? `${written(r.name!)}(${a},${b})*${unit(k)}`
  const groups = Array.from({ length: Math.ceil(outs / 2) }, (_, k) => (2 * k + 1 < outs ? [2 * k, 2 * k + 1] : [0, 2 * k]))
  const f = shown(r.name ?? 'F')
  const nameOf = (k: number) => (/[₀-₉]$/.test(f) ? `${f} の成分 ${k + 1}` : `${f}${sub(k + 1)}`)
  const [x, y] = r.args.map(shown)
  return {
    complex: false, args: r.args, outs, domain: `(${x}, ${y})`, axes: [x, y],
    frames: groups.map(([i, j]) => ({ title: `(${nameOf(i)}, ${nameOf(j)})`, across: nameOf(i), up: nameOf(j) })),
    asks: groups.map(([i, j]) => `${q}(${a},${b})=(${part(i)},${part(j)})`),
    ...(parts ? {} : { own: r.def }),
  }
}

function complexMap(name: string | undefined, a: string, outs: number, asks: string[]): LineMap {
  const f = shown(name ?? 'f')
  return {
    complex: true, args: [a], outs, domain: shown(a), axes: ['Re', 'Im'], asks,
    frames: asks.map((_, k) => ({ title: outs === 1 ? `${f}(${shown(a)})` : /[₀-₉]$/.test(f) ? `${f} の成分 ${k + 1}` : `${f}${sub(k + 1)}(${shown(a)})`, across: 'Re', up: 'Im' })),
  }
}

/** 図 1 枚ごとの答えを、点ごとに並べる。どれか 1 つでも値が無ければ、その点の値は無い */
export function joinValues(got: readonly (readonly (readonly number[] | null)[])[]): Values {
  return (got[0] ?? []).map((_, i) => {
    const v = got.map((g) => g[i])
    return v.every((p) => p !== null) ? v.flatMap((p) => [p![0], p![1]]) : null
  })
}

/** 点と、全部の成分の値の文 */
export function valueText(map: LineMap, p: Point, v: readonly number[] | null): string {
  if (map.complex) {
    const list = v && map.frames.map((_, k) => complexText([v[2 * k], v[2 * k + 1]]))
    return `${map.domain} = ${complexText(p)} ↦ ${!list ? '値がありません' : list.length === 1 ? list[0] : `(${list.join(', ')})`}`
  }
  const at = `(${numberText(p[0])}, ${numberText(p[1])})`
  if (!v) return `${at} ↦ 値がありません`
  // 奇数個のときの最後の図は、1 つ目の成分との組
  const list = Array.from({ length: map.outs }, (_, k) => (k === map.outs - 1 && map.outs % 2 === 1 ? v[k + 1] : v[k]))
  return `${at} ↦ (${list.map(numberText).join(', ')})`
}
