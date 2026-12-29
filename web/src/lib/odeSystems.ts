// 別々の行に書いた連立の微分方程式 \dot x=v ／ \dot v=-x を、1 行に並べて書いたのと同じ連立として読む。
// 計算エンジンは 1 行の連立（`x'=v,v'=-x`。core/src/views/states.rs）を解くので、ここではどの行どうしが 1 つの連立かだけを決める。
// 番号の付いた連立 \dot x_i=… は計算エンジンが自分でまとめる（views/numberedOde.ts）

import { latexToText } from './latex.ts'

const GREEK = 'alpha|beta|gamma|delta|epsilon|varepsilon|zeta|eta|theta|vartheta|iota|kappa|lambda|mu|nu|xi|rho|sigma|tau|upsilon|phi|varphi|chi|psi|omega|Gamma|Delta|Theta|Lambda|Xi|Sigma|Phi|Psi|Omega'
/** 成分の添字になる座標の文字（p_x・v_y・p_\theta。番号の i・n などは入れない。core/src/views/states/momenta.rs と同じ） */
export const COORDINATES = 'x|y|z|r|q|rho|theta|vartheta|phi|varphi|psi'
// 太字・矢印の名前 {vec_r} はベクトルの未知関数（vectorOde.ts）
const NAME = `(\\{vec_[A-Za-z0-9]+\\}|\\{?(?:[A-Za-z]|${GREEK})\\}?(?:_\\(?\\{?(?:${COORDINATES})\\}?\\)?)?)`
/** 座標の文字を添字に持つ成分 p_x・p_{\theta}（LaTeX） */
const COMPONENT = new RegExp(`(?:\\\\(${GREEK})|([A-Za-z]))\\s*_\\s*(?:\\{\\s*)?(?:\\\\(${COORDINATES})|([xyzrq]))(?![A-Za-z])`, 'g')
const PRIMED = new RegExp(`^${NAME}('+)(?:\\(t\\))?$`)
const LEIBNIZ = new RegExp(`^@diff\\(t(?:,(\\d))?\\)${NAME}(?:\\(t\\))?$`)
const CONDITION = new RegExp(`^${NAME}'*\\(.+\\)$`)
const DEFINITION = new RegExp(`^${NAME}(?:\\(([A-Za-z](?:,[A-Za-z])*)\\))?=`)

/** 名前の波括弧と、添字の括弧を除く（{theta} → theta、p_(x) → p_x） */
export const bare = (name: string) => name.replace(/[{}()]/g, '')
/** 状態の成分の名前 x'' から、文字だけ */
export const baseOf = (label: string) => label.replace(/'+$/, '')

/** 太字・矢印のベクトルの名前（LaTeX） */
const BOLD = /\\(?:mathbf|boldsymbol|bm|vec|overrightarrow)\s*(?:\{\s*\\?([A-Za-z]+)\s*\}|\\([A-Za-z]+)|([A-Za-z]))(?:\s*_\s*(?:(\d)|\{\s*(\d+)\s*\}))?/g

/** 番号の付いた太字の名前 {vec_r}_1・{vec_r}_(1) を、1 つの名前 {vec_r1} に（空白を除いた文） */
export const numbered = (text: string) => text.replace(/\{vec_([A-Za-z]+)\}_(?:(\d+)|\((\d+)\))/g, (_, name: string, a: string | undefined, b: string | undefined) => `{vec_${name}${a ?? b}}`)

/** 太字の名前の微分の分数 ((d^(2){vec_r}(t))/(dt^(2))) を、1 文字の名前と同じ @diff(t,2){vec_r}(t) に（空白を除いた文） */
export const leibniz = (text: string) =>
  numbered(text).replace(/\(\(d(?:\^\((\d)\))?(\{vec_[A-Za-z0-9]+\}(?:\([A-Za-z]\))?)\)\/\(d([A-Za-z]|\{[a-z]+\})(?:\^\((\d)\))?\)\)/g, (all, n: string | undefined, name: string, v: string, m: string | undefined) => (n === m ? `@diff(${v}${n ? `,${n}` : ''})${name}` : all))

/** 微分方程式だけの行 */
export interface OdeLine {
  /** 未知関数の名前と階数 */
  unknowns: Map<string, number>
  /** 行が使う文字 */
  letters: Set<string>
  /** 時間の微分だと書いてある（\dot x・dx/dt・x'(t)）。y'=x-y は x の関数の方程式とも読める */
  timed: boolean
}

function topLevel(text: string): string[] {
  const out: string[] = []
  let depth = 0
  let from = 0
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

/** 行の文字（関数の名前・番号の付いた名前・\begin{…} の中は数えない） */
function lettersOf(latex: string): Set<string> {
  const plain = latex.replace(/\\(?:operatorname|mathrm|text|begin|end)\s*\*?\s*\{[^{}]*\}/g, ' ').replace(/\\?[A-Za-z]+_(?:\{[^{}]*\}|.)/g, ' ')
  const out = new Set<string>()
  for (const m of plain.replace(BOLD, ' ').matchAll(/\\([A-Za-z]+)|([A-Za-z])/g)) out.add(m[1] ?? m[2]!)
  for (const m of latex.matchAll(BOLD)) out.add(`vec_${m[1] ?? m[2] ?? m[3]}${m[4] ?? m[5] ?? ''}`)
  for (const m of latex.matchAll(COMPONENT)) out.add(`${m[1] ?? m[2]}_${m[3] ?? m[4]}`)
  return out
}

/** 微分方程式（と、その初めの条件）だけの行。ほかの部分が混ざれば null */
export function odeLine(latex: string): OdeLine | null {
  // 速い見分け
  if (!latex.includes('=') || !/['’]|\\d{1,3}ot(?!s)|\\prime|\\frac/.test(latex)) return null
  let known = READ.get(latex)
  if (known === undefined) {
    known = readLine(latex)
    if (READ.size > 500) READ.clear()
    READ.set(latex, known)
  }
  return known
}

/** 読んだ行（一覧の全部の行について何度も聞かれるので覚える） */
const READ = new Map<string, OdeLine | null>()

function readLine(latex: string): OdeLine | null {
  let text: string
  try {
    text = leibniz(latexToText(latex).replace(/\s+/g, '').replace(/′/g, "'"))
  } catch {
    return null
  }
  if (/[<>≤≥∈≠]/.test(text)) return null
  const unknowns = new Map<string, number>()
  for (const part of topLevel(text)) {
    const sides = part.split('=')
    if (sides.length !== 2 || sides[1] === '') return null
    const [a, b] = [PRIMED.exec(sides[0]!), LEIBNIZ.exec(sides[0]!)]
    const name = a ? bare(a[1]!) : b ? bare(b[2]!) : null
    if (name === null) {
      if (CONDITION.test(sides[0]!)) continue
      return null
    }
    if (name === 't' || unknowns.has(name)) return null
    unknowns.set(name, a ? a[2]!.length : Number(b![1] ?? 1))
  }
  if (unknowns.size === 0) return null
  return { unknowns, letters: lettersOf(latex), timed: /\\d{1,3}ot(?!s)|\\frac\s*\{\s*d|\(t\)/.test(latex.replace(/\\left|\\right|\s/g, '')) }
}

const VARIABLE = '[A-Za-z]|\\{(?:tau|theta|sigma|xi)\\}'
const LONE = new RegExp(`^${NAME}('+)(?:\\((?:${VARIABLE})\\))?$`)
const LONE_LEIBNIZ = new RegExp(`^@diff\\((?:${VARIABLE})(?:,(\\d))?\\)${NAME}(?:\\((?:${VARIABLE})\\))?$`)

/** 式が 1 本の微分方程式の行（$w'(t)=\\cdots$・$\\frac{dP}{dt}=\\cdots$・$f'(x)=\\cdots$）の、行に書いた名前での状態の成分（w・w'）。その形でなければ null */
export function loneStates(latex: string): string[] | null {
  if (!latex.includes('=') || !/['’]|\\d{1,3}ot(?!s)|\\prime|\\frac/.test(latex)) return null
  let text: string
  try {
    text = leibniz(latexToText(latex).replace(/\s+/g, '').replace(/′/g, "'"))
  } catch {
    return null
  }
  let own: string[] | null = null
  for (const part of topLevel(text)) {
    const sides = part.split('=')
    if (sides.length !== 2) return null
    const [a, b] = [LONE.exec(sides[0]!), LONE_LEIBNIZ.exec(sides[0]!)]
    if (!a && !b) {
      if (CONDITION.test(sides[0]!)) continue
      return null
    }
    if (own !== null) return null
    const [name, order] = a ? [bare(a[1]!), a[2]!.length] : [bare(b![2]!), Number(b![1] ?? 1)]
    own = Array.from({ length: order }, (_, i) => name + "'".repeat(i))
  }
  return own
}

/** 右辺の文字が、自分の名前・時間・スライダーだけの、数の微分方程式の行の状態の成分（計算エンジンの返事を待たずに分かるもの） */
export function plainStates(latex: string, sliders: ReadonlySet<string>): string[] | null {
  const own = loneStates(latex)
  if (own === null || /\\begin|\\mathbf|\\vec|\\boldsymbol|\\operatorname/.test(latex)) return null
  const known = new Set([own[0]!, 'd', 't', 'x', 'e', 'i', 'pi', ...sliders])
  const names = [...latex.replace(/\\(?:left|right|frac|dfrac|tfrac|sqrt|cdot|times|prime|dot|ddot|quad|qquad|sin|cos|tan|sinh|cosh|tanh|ln|log|exp|arctan|arcsin|arccos)(?![A-Za-z])/g, ' ').matchAll(/\\([A-Za-z]+)|([A-Za-z])/g)].map((m) => m[1] ?? m[2]!)
  // 組 (−sin t, cos t) はベクトルの方程式
  return names.every((n) => known.has(n)) && topLevel(latex.replace(/\\left|\\right/g, '')).every((p) => !/\([^()]*,/.test(p)) ? own : null
}

/**
 * 計算エンジンが返した状態の成分の名前を、行に書いた名前に直す。x, y, z でない未知関数 1 つの行は、計算エンジンが y と読み替えて解くので、
 * 返る名前は y・y'。別の行の条件 $w(0)=0$ は、行に書いた名前で探す
 */
export function writtenStates(latex: string, engine: string[] | undefined): string[] | undefined {
  if (!engine?.length) return engine
  const own = loneStates(latex)
  return own !== null && own.length === engine.length && !engine.includes(own[0]!) ? own : engine
}

/** 1 つの連立 */
export interface OdeSystem {
  /** 絵を描く行（いちばん上の式の行） */
  owner: number
  /** 残りの式の行 */
  members: number[]
  /** 状態の成分の名前（x・x'・v。上の行から） */
  states: string[]
}

/** 値・関数を決めた行 `f(x)=…`・`v=3` の名前 */
export function odeTakenNames(latexes: string[]): Set<string> {
  const out = new Set<string>()
  const heads: [name: string, args: string[]][] = []
  for (const l of latexes) {
    if (!l.includes('=')) continue
    try {
      const m = DEFINITION.exec(latexToText(l).replace(/\s+/g, ''))
      if (m && m[2] === undefined) out.add(bare(m[1]!))
      else if (m) heads.push([bare(m[1]!), m[2]!.split(',')])
    } catch {
      // 変換できない行は名前を決めない
    }
  }
  // a=1 の下の w(a)=… は、関数 w を決める行でなく、点 a での値
  // w(i)=… の i は虚数単位
  const values = new Set([...out, 'i'])
  for (const [name, args] of heads) if (!args.some((a) => values.has(a))) out.add(name)
  return out
}

/**
 * 互いの文字を使う式の行を 1 つの連立にまとめる。1 行だけで式が 2 本以上の行も、その行だけの連立として返す。
 * `taken` は、ほかの行が決めた名前（関数 f, g の $f'=g$ は等式の主張なので、まとめない）。
 * 同じ文字の式が 2 行あれば、近いほう（下を先に）を使う
 */
export function odeSystems(rows: { id: number; latex: string }[], taken: ReadonlySet<string> = new Set()): OdeSystem[] {
  const lines = rows.map((r) => {
    const l = odeLine(r.latex)
    return l && ![...l.unknowns.keys()].some((n) => taken.has(n)) ? l : null
  })
  if (!lines.some((l) => l !== null)) return []
  /** 行 k の式が使う文字 n を決める行 */
  const giver = (k: number, n: string) => {
    const has = (l: OdeLine | null, j: number) => j !== k && l !== null && l.unknowns.has(n)
    const below = lines.findIndex((l, j) => j > k && has(l, j))
    return below >= 0 ? below : lines.slice(0, k).findLastIndex(has)
  }
  const uses = lines.map((l, k) => (l === null ? [] : [...l.letters].filter((n) => !l.unknowns.has(n)).map((n) => [n, giver(k, n)] as const).filter(([, j]) => j >= 0)))
  const reaches = (from: number, to: number) => {
    const seen = new Set([from])
    const todo = [from]
    while (todo.length > 0) for (const [, j] of uses[todo.pop()!]!) if (!seen.has(j)) (seen.add(j), todo.push(j))
    return seen.has(to)
  }
  // y'=x-y の x は独立変数とも読めるので、時間の微分と書いてあるか、互いに使い合うときだけ
  const group = lines.map((_, k) => k)
  uses.forEach((list, k) => {
    for (const [n, j] of list) {
      if (n === 'x' && !lines[k]!.timed && !reaches(j, k)) continue
      const [a, b] = [group[k]!, group[j]!]
      if (a === b) continue
      const names = (g: number) => lines.flatMap((l, i) => (group[i] === g && l ? [...l.unknowns.keys()] : []))
      if (names(a).some((x) => names(b).includes(x))) continue
      for (let i = 0; i < group.length; i++) if (group[i] === Math.max(a, b)) group[i] = Math.min(a, b)
    }
  })
  return [...new Set(group)].flatMap((g) => {
    const own = group.flatMap((x, k) => (x === g && lines[k] ? [k] : []))
    const unknowns = own.flatMap((k) => [...lines[k]!.unknowns])
    if (unknowns.length < 2) return []
    return [{ owner: rows[own[0]!]!.id, members: own.slice(1).map((k) => rows[k]!.id), states: unknowns.flatMap(([n, order]) => Array.from({ length: order }, (_, i) => n + "'".repeat(i))) }]
  })
}
