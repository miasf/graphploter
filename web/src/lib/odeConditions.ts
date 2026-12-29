// 常微分方程式の行の条件 y(0) = 0.5・y'(0) = 0 を、行の LaTeX から読み書きする（#168。docs/plan-ode-conditions.md）。
// 計算エンジンは行の条件を初期値・初期時刻の欄より優先して解く（core/src/equation.rs の ode_line）。ここでは欄と行を同じ値にそろえる

import { latexToText } from './latex.ts'
import { bare, baseOf, COORDINATES, loneStates, numbered, odeSystems, type OdeSystem } from './odeSystems.ts'
import { boldNames, componentsIn, componentSpans, isVectorValue } from './vectorOde.ts'

/** 状態の名前になるギリシャ文字 */
const GREEK = /^\\(?:alpha|beta|gamma|delta|epsilon|varepsilon|zeta|eta|theta|vartheta|iota|kappa|lambda|mu|nu|xi|rho|sigma|tau|upsilon|phi|varphi|chi|psi|omega|Gamma|Delta|Theta|Lambda|Xi|Sigma|Phi|Psi|Omega)$/

/** 座標の文字を添字に持つ成分の名前 p_x・p_theta */
const COMPONENT = new RegExp(`^[A-Za-z]+_(?:${COORDINATES})'*$`)

/** 行の中の条件 1 つ */
export interface OdeCondition {
  /** 状態の成分の名前（y・y'。計算エンジンの odeStates と同じ書き方） */
  label: string
  /** 点の LaTeX（y(0) の 0） */
  at: string
  /** 値の LaTeX */
  value: string
  /** 行の中の位置: 前の区切りの , から部分の終わりまで（消すときの範囲。最初の部分なら次の , まで） */
  cut: [number, number]
  /** 行の中の位置: 点・値 */
  atSpan: [number, number]
  valueSpan: [number, number]
  /** ベクトルの条件 $\mathbf x(0)=(1,0)$ の成分 1 つか */
  spread?: boolean
}

interface Token {
  t: string
  at: number
}

/** LaTeX を字句に分ける（\ と英字の命令、\ と 1 文字の命令、ほかは 1 文字ずつ） */
function tokenize(latex: string): Token[] {
  const out: Token[] = []
  for (let i = 0; i < latex.length; ) {
    if (latex[i] === '\\') {
      const m = /^\\([A-Za-z]+|.)/s.exec(latex.slice(i))
      const t = m ? m[0] : '\\'
      out.push({ t, at: i })
      i += t.length
    } else {
      out.push({ t: latex[i], at: i })
      i++
    }
  }
  return out
}

const OPEN = new Set(['{', '(', '[', '\\{', '\\lbrace', '\\lbrack', '\\langle', '\\begin'])
const CLOSE = new Set(['}', ')', ']', '\\}', '\\rbrace', '\\rbrack', '\\rangle', '\\end'])
/** 部分の前後に付く空白の命令 */
const SPACE = new Set([' ', '\t', '\n', '~', '\\ ', '\\,', '\\;', '\\:', '\\!', '\\quad', '\\qquad'])

/**
 * 字句ごとの深さ（その字句を読む前の深さ）。\left と \right は次の区切りの記号と組で 1 段
 */
function depths(toks: Token[]): number[] {
  const out: number[] = []
  let depth = 0
  for (let k = 0; k < toks.length; k++) {
    const t = toks[k].t
    out.push(depth)
    if (t === '\\left' || t === '\\right') {
      // 区切りの記号（\{ や ( など）は数えない
      if (k + 1 < toks.length) out.push(depth)
      k++
      depth += t === '\\left' ? 1 : -1
    } else if (OPEN.has(t)) depth++
    else if (CLOSE.has(t)) depth--
  }
  return out
}

/** 括弧の外の , で区切った部分（字句の番号の範囲 [from, to)。前後の空白の命令は除く）と、前の区切りの , の番号 */
function parts(toks: Token[], depth: number[]): { from: number; to: number; comma: number }[] {
  const out: { from: number; to: number; comma: number }[] = []
  let start = 0
  let comma = -1
  const push = (end: number) => {
    let a = start
    let b = end
    while (a < b && SPACE.has(toks[a].t)) a++
    while (b > a && SPACE.has(toks[b - 1].t)) b--
    out.push({ from: a, to: b, comma })
  }
  for (let k = 0; k < toks.length; k++) {
    if (toks[k].t === ',' && depth[k] === 0) {
      push(k)
      start = k + 1
      comma = k
    }
  }
  push(toks.length)
  return out
}

/** 行の条件（u(a) = v・u'(a) = v の形の部分）。条件でない部分は入れない */
export function odeConditions(latex: string): OdeCondition[] {
  const toks = tokenize(latex)
  const depth = depths(toks)
  const end = (k: number) => (k < toks.length ? toks[k].at : latex.length)
  const list = parts(toks, depth)
  const out: OdeCondition[] = []
  list.forEach((p, n) => {
    // 最上位の = が 1 つ
    const eqs: number[] = []
    for (let k = p.from; k < p.to; k++) if (toks[k].t === '=' && depth[k] === 0) eqs.push(k)
    if (eqs.length !== 1) return
    const eq = eqs[0]
    // 左辺は 名前・プライム・括弧の組（最後の字句が組を閉じる）
    let open = -1
    let inner = -1
    let close = -1
    for (let k = p.from; k < eq; k++) {
      const t = toks[k].t
      // 開き括弧は深さ 0 で、閉じ括弧は中（深さ 1）で読む
      if (depth[k] === 0 && (t === '(' || (t === '\\left' && toks[k + 1]?.t === '('))) {
        open = k
        inner = t === '(' ? k + 1 : k + 2
      } else if (depth[k] === 1 && (t === ')' || (t === '\\right' && toks[k + 1]?.t === ')'))) {
        close = k
      }
      if (t === '\\left' || t === '\\right') k++
    }
    let last = eq
    while (last > p.from && SPACE.has(toks[last - 1].t)) last--
    const closeEnd = close >= 0 ? close + (toks[close].t === '\\right' ? 2 : 1) : -1
    if (open < 0 || close < open || closeEnd !== last || open === p.from) return
    let name = ''
    try {
      name = numbered(latexToText(latex.slice(toks[p.from].at, toks[open].at)).replace(/\s+/g, ''))
    } catch {
      return
    }
    name = bare(name)
    if (!/^(?:vec_[A-Za-z]+\d*|[A-Za-z])'*$/.test(name) && !COMPONENT.test(name) && !(GREEK.test(toks[p.from].t) && `\\${baseOf(name)}` === toks[p.from].t)) return
    let v = eq + 1
    while (v < p.to && SPACE.has(toks[v].t)) v++
    if (v >= p.to) return
    const atSpan: [number, number] = [toks[inner].at, toks[close].at]
    const at = latex.slice(...atSpan).trim()
    if (at === '') return
    // 値の後ろの、解く時間の括弧 y(0)=1\ (0\le t\le5) は値に入れない
    let stop = p.to
    if (/^[)]$/.test(toks[stop - 1].t)) {
      let k = stop - 1
      while (k > v && !(depth[k] === 0 && (toks[k].t === '(' || toks[k].t === '\\left'))) k--
      if (k > v && toks.slice(k, stop).some((t) => /^(?:<|>|\\(?:lt|gt|leq?|geq?|leqq|geqq|leqslant|geqslant|in))$/.test(t.t))) stop = k
      while (stop < p.to && SPACE.has(toks[stop - 1].t)) stop--
    }
    const valueSpan: [number, number] = [toks[v].at, end(stop)]
    // 消す範囲: 前の , から（最初の部分なら、次の , まで）
    const next = list[n + 1]
    const cut: [number, number] = p.comma >= 0 ? [toks[p.comma].at, end(p.to)] : [toks[p.from].at, next ? end(next.from) : end(p.to)]
    out.push({ label: name, at, value: latex.slice(...valueSpan), cut, atSpan, valueSpan })
  })
  return out
}

/** `states` の成分の条件。計算エンジンが座標 x・y で返した 1 階のベクトルの方程式 $\mathbf x'=A\mathbf x$ では、$\mathbf x(0)=(1,0)$ を x・y の条件に分ける */
function conditionsOf(latex: string, states: readonly string[]): OdeCondition[] {
  const own = loneStates(latex)
  const plane = own?.length === 1 && states.length > 1 && states.every((s, k) => s === 'xyz'[k])
  return odeConditions(latex)
    .flatMap((c) => {
      const spans = plane && c.label === own[0] ? componentSpans(c.value) : null
      if (spans?.length !== states.length) return [c]
      return spans.map(([a, b], k) => ({ ...c, label: states[k]!, value: c.value.slice(a, b).trim(), valueSpan: [c.valueSpan[0] + a, c.valueSpan[0] + b] as [number, number], spread: true }))
    })
    .filter((c) => states.includes(c.label))
}

/** 点の LaTeX を比べるための形（数なら数、そうでなければ空白を除いた計算エンジン用の式） */
function pointKey(at: string): string {
  let text = at
  try {
    text = latexToText(at)
  } catch {
    // 変換できなければ LaTeX のまま比べる
  }
  text = text.replace(/\s+/g, '')
  const n = Number(text)
  return text !== '' && Number.isFinite(n) ? String(n) : text
}

/** 条件が全部同じ点（初期値問題）なら、その点の LaTeX（最初の条件の書き方）。条件が無い・点が 2 つ以上なら null */
function commonPoint(conds: OdeCondition[]): string | null {
  if (conds.length === 0) return null
  const key = pointKey(conds[0].at)
  return conds.every((c) => pointKey(c.at) === key) ? conds[0].at : null
}

type OdeFields = { init: string[]; t0?: string }

/**
 * 計算が通った後に、行の条件を欄に写す（条件のある成分の初期値の欄 = 値、初期時刻の欄 = 点）。
 * `states` は計算エンジンが返した状態の成分の名前。行に条件が無い・点が 2 つ以上・欄が今と同じなら null
 */
export function fieldsFromRow(latex: string, states: string[], ode: OdeFields | undefined): OdeFields | null {
  const conds = conditionsOf(latex, states)
  const point = commonPoint(conds)
  if (point === null) return null
  const init = [...(ode?.init ?? [])]
  for (const c of conds) {
    const k = states.indexOf(c.label)
    while (init.length <= k) init.push('')
    init[k] = c.value
  }
  const same = init.length === (ode?.init ?? []).length && init.every((s, k) => s === ode?.init[k]) && point === ode?.t0
  return same ? null : { init, t0: point }
}

/**
 * 初期値の欄 k を `value` にしたときの行。行に（同じ点の）条件があれば、その成分の条件の値を書き換える
 * （無ければ同じ点の条件を足す。空にしたら条件を消す）。行に条件が無い・変わらないなら null（行は変えない）
 */
export function rowWithInit(latex: string, states: string[], k: number, value: string): string | null {
  const conds = conditionsOf(latex, states)
  const point = commonPoint(conds)
  const label = states[k]
  if (point === null || label === undefined) return null
  const cond = conds.find((c) => c.label === label)
  let out: string
  if (value.trim() === '') {
    if (!cond) return null
    // ベクトルの成分は消せないので、空欄の既定の値に
    if (cond.spread) return rowWithInit(latex, states, k, '1')
    out = latex.slice(0, cond.cut[0]) + latex.slice(cond.cut[1])
  } else if (cond) {
    out = latex.slice(0, cond.valueSpan[0]) + value + latex.slice(cond.valueSpan[1])
  } else {
    out = `${latex.trimEnd()},\\ ${label}\\left(${point}\\right)=${value}`
  }
  return out === latex ? null : out
}

/** 初期時刻の欄を `at` にしたときの行（全部の条件の点を書き換える。空なら 0）。行に（同じ点の）条件が無い・変わらないなら null */
export function rowWithStart(latex: string, at: string): string | null {
  const conds = odeConditions(latex)
  if (commonPoint(conds) === null) return null
  const point = at.trim() === '' ? '0' : at
  let out = latex
  for (const c of [...conds].reverse()) out = out.slice(0, c.atSpan[0]) + point + out.slice(c.atSpan[1])
  return out === latex ? null : out
}

/**
 * 厳密値の道（文書 8 の OD0・OD1）に送る行。計算エンジンの厳密値の道は行の条件だけを読むので、今の道（数値解）と同じ初期値問題にする:
 * - 行に同じ点の条件があれば、条件の無い成分を欄の値（空欄は既定の値: 状態は 1、導関数は 0）で同じ点に足す
 * - 行に条件が無く、初期値の欄が 1 つでも埋まっていれば、全部の成分を欄の値（空欄は既定の値）で `y(t0)=値` として足す
 * - そのほか（条件の点が 2 つ以上の境界値問題・欄が全部空）は `source` のまま（欄が全部空なら一般解だけ）
 */
export function exactOdeSource(source: string, latex: string, states: string[] | undefined, ode: OdeFields | undefined): string {
  if (!states || states.length === 0) return source
  const conds = conditionsOf(latex, states)
  const field = (k: number) => (ode?.init?.[k] ?? '').trim()
  const fallback = (label: string) => (label.endsWith("'") ? '0' : '1')
  let point: string
  let missing: number[]
  try {
    if (conds.length > 0) {
      const common = commonPoint(conds)
      if (common === null) return source
      point = latexToText(common)
      missing = states.map((_, k) => k).filter((k) => !conds.some((c) => c.label === states[k]))
    } else {
      if (states.every((_, k) => field(k) === '')) return source
      const t0 = (ode?.t0 ?? '').trim()
      point = t0 === '' ? '0' : latexToText(t0)
      missing = states.map((_, k) => k)
    }
    if (missing.length === 0) return source
    const added = missing.map((k) => `${states[k]}(${point})=${field(k) === '' ? fallback(states[k]) : latexToText(field(k))}`)
    return `${source}, ${added.join(', ')}`
  } catch {
    return source
  }
}

/** 式の中の、添字の付かない 1 文字の名前（$x_0$ の x と、添字の中は数えない） */
function lettersIn(latex: string): Set<string> {
  const toks = tokenize(latex)
  const out = new Set<string>()
  for (let k = 0; k < toks.length; k++) {
    if (toks[k].t === '_') {
      if (toks[++k]?.t === '{') while (k < toks.length && toks[k].t !== '}') k++
    } else if ((/^[A-Za-z]$/.test(toks[k].t) || GREEK.test(toks[k].t)) && toks[k + 1]?.t !== '_') out.add(toks[k].t.replace('\\', ''))
  }
  return out
}

/**
 * 点 a が決まった値の条件 u(a) = v か。a が未知関数や変数を含む $y(1-y)=h$（積 $y\cdot(1-y)$）・$y(x)=e^{2x}$（関数）・
 * $y'(x)=2x$（方程式）は、初期条件ではない（文書 33 の TI12。前は別の行のこれを方程式の行に足して、解曲線が誤りになった）
 */
function fixedPoint(c: OdeCondition, states: readonly string[] = []): boolean {
  const used = lettersIn(c.at)
  // 点が文字 1 つで、値もその文字の式の h(s)=(1+3s)e^{3s} は、関数の定義
  const written = lettersIn(c.value)
  if (used.size === 1 && [...used].every((n) => written.has(n))) return false
  return ![baseOf(c.label), 'x', 'y', 'z', 't', ...states.map(baseOf)].some((n) => used.has(n))
}

/** 行の全部が条件（`y(0)=2`・`y(0)=2,\ y'(0)=1`）なら、その条件。ほかの部分が混ざれば null */
export function initialRow(latex: string): OdeCondition[] | null {
  // 速い見分け: 1 文字の名前で始まり = がある行だけを細かく読む
  if (!/^[\s\\,;:!~]*(?:[A-Za-z]|\\[A-Za-z]+)\s*(?:['’^{(_\\]|[A-Za-z]\s*['’^(_\\]|$)/.test(latex) || !latex.includes('=')) return null
  const toks = tokenize(latex)
  const conds = odeConditions(latex)
  const all = parts(toks, depths(toks)).filter((p) => p.to > p.from)
  return conds.length > 0 && conds.length === all.length && conds.every((c) => fixedPoint(c)) ? conds : null
}

/**
 * 方程式が無ければ意味の無い条件の行（`y(0)=2`・`y'(1)=3`）の成分の名前。`y(0)` は積 $y\cdot0$ とも読めるが、図形にならない。
 * 座標の名前で、導関数か 0 での値だけのときに限る（`y(2)=4` は今までどおり $2y=4$）。そうでなければ null
 */
export function looseCondition(latex: string): string[] | null {
  const conds = initialRow(latex)
  if (!conds?.every((c) => /^[xyz]/.test(c.label) && (c.label.endsWith("'") || pointKey(c.at) === '0'))) return null
  return [...new Set(conds.map((c) => c.label[0]))]
}

/** 一覧の行。`states` は計算エンジンが返した状態の成分の名前 */
export interface OdeRow {
  id: number
  latex: string
  states?: string[]
  /** 未知関数がベクトルの行（引数の無い r も、解を使っている） */
  vector?: boolean
}

/** 連立の行は、文から読んだ状態の名前と、残りの行もつないだ式に。残りの式の行は状態を持たない */
function joinedRows(rows: OdeRow[], systems: OdeSystem[]): OdeRow[] {
  if (systems.length === 0) return rows
  const latexOf = (id: number) => rows.find((r) => r.id === id)!.latex.trim()
  return rows.map((r) => {
    const own = systems.find((s) => s.owner === r.id)
    if (own) return { id: r.id, latex: [r.id, ...own.members].map(latexOf).join(',\\ '), states: own.states }
    return systems.some((s) => s.members.includes(r.id)) ? { id: r.id, latex: r.latex } : r
  })
}

/** 方程式の行に付く、別の行の条件（と、連立の残りの式の行） */
export interface GivenConditions {
  /** `,` でつないだ条件（方程式の後ろに足す） */
  latex: string
  /** 条件の行の id（上から順） */
  rows: number[]
}

/**
 * 条件だけの行を、常微分方程式の行に割り当てる（文書 33 の TI7）。同じ行に並べて書いたのと同じ意味にする。
 * 条件の文字を全部未知関数に持つ、最も近い上の方程式に付ける（上に無ければ、最も近い下）。
 * 方程式の行が自分で同じ成分の条件を持っていれば、そちらを使い、別の行の条件は付けない。
 * 解が 1 つに決まる数（成分の数）だけそろったら、それより下の $y(2)=2$ は条件でなく、解の値の主張（[`solutionUses`]）。`states` は計算エンジンが返した状態の名前。
 * 別々の行に書いた連立（odeSystems.ts）は、残りの式の行も条件と同じように、いちばん上の式の行に付ける
 */
export function givenConditions(given: OdeRow[], taken?: ReadonlySet<string>): Map<number, GivenConditions> {
  const out = new Map<number, GivenConditions>()
  const systems = odeSystems(given, taken)
  const rows = joinedRows(given, systems)
  for (const s of systems) {
    if (s.members.length > 0) out.set(s.owner, { latex: s.members.map((id) => given.find((r) => r.id === id)!.latex.trim()).join(',\\ '), rows: [...s.members] })
  }
  if (!rows.some((r) => r.states?.length)) return out
  const count = new Map<number, number>()
  rows.forEach((row, k) => {
    if (row.states?.length) return
    const conds = initialRow(row.latex)
    if (!conds) return
    const fits = (r: (typeof rows)[number]) => {
      if (!r.states?.length) return false
      const own = odeConditions(r.latex).filter((c) => r.states!.includes(c.label))
      if (own.length + (count.get(r.id) ?? 0) + conds.length > r.states.length) return false
      return conds.every((c) => r.states!.includes(c.label) && fixedPoint(c, r.states) && !own.some((o) => o.label === c.label && pointKey(o.at) === pointKey(c.at)))
    }
    const owner = rows.slice(0, k).findLast(fits) ?? rows.slice(k + 1).find(fits)
    if (!owner) return
    count.set(owner.id, (count.get(owner.id) ?? 0) + conds.length)
    const had = out.get(owner.id)
    const text = row.latex.trim()
    out.set(owner.id, had ? { latex: `${had.latex},\\ ${text}`, rows: [...had.rows, row.id] } : { latex: text, rows: [row.id] })
  })
  return out
}

/** 使う方程式が 2 行以上のときの区切り（[`solutionUses`]） */
export const NEXT_ROW = '\u0001'

/** 解の量の名前を決める行 `E(t)=…`・`\mathbf L=…` の名前（点での値 r(1)=…・導関数の行は決めない） */
function quantityName(latex: string): string | null {
  try {
    const m = /^(\{vec_[A-Za-z]+\}|\{?[A-Za-z]+\}?)(?:\(([A-Za-z])\))?=/.exec(latexToText(latex).replace(/\s+/g, ''))
    return m ? bare(m[1]!) : null
  } catch {
    return null
  }
}

/**
 * 解の値 $y(2)$・$x'(0)$ を使う行に、その解を決める方程式の行（条件を付けた LaTeX）を割り当てる。行の id → LaTeX。
 * 条件がそろって解が 1 つに決まる方程式だけ。最も近い上、無ければ最も近い下
 */
export function solutionUses(list: OdeRow[], given: Map<number, GivenConditions>, taken?: ReadonlySet<string>): Map<number, string> {
  const out = new Map<number, string>()
  const rows = joinedRows(list, odeSystems(list, taken)).map((r, k) => ({ ...r, latex: list[k]!.latex }))
  const whole = (r: (typeof rows)[number]) => (given.has(r.id) ? `${r.latex},\\ ${given.get(r.id)!.latex}` : r.latex)
  const settled = rows.map((r) => {
    if (!r.states?.length) return false
    const labels = new Set(odeConditions(whole(r)).map((c) => c.label))
    // 座標で返った x'=Ax の、ベクトルの条件 x(0)=(1,0)
    const own = loneStates(r.latex)
    if (own && own.length < r.states.length && own.every((s) => odeConditions(whole(r)).some((c) => c.label === s && isVectorValue(c.value)))) return true
    return r.states.every((s) => labels.has(s)) || odeConditions(whole(r)).filter((c) => r.states!.includes(c.label)).length >= r.states.length
  })
  if (!settled.includes(true) && !rows.some((r) => r.vector && r.states?.length)) return out
  const conditions = new Set([...given.values()].flatMap((g) => g.rows))
  rows.forEach((row, k) => {
    if (row.states?.length || conditions.has(row.id)) return
    const toks = tokenize(row.latex).filter((t) => !SPACE.has(t.t))
    const called = new Set<string>()
    toks.forEach((t, i) => {
      if (!/^[A-Za-z]$/.test(t.t) && !GREEK.test(t.t)) return
      let j = i + 1
      let name = t.t.replace('\\', '')
      // 成分 p_x(1)・p_{\theta}(1)
      if (toks[j]?.t === '_') {
        const braced = toks[j + 1]?.t === '{' && toks[j + 3]?.t === '}'
        name += `_${toks[j + (braced ? 2 : 1)]?.t.replace('\\', '')}`
        if (!COMPONENT.test(name)) return
        j += braced ? 4 : 2
      }
      while (toks[j]?.t === "'" || toks[j]?.t === '’') j++
      if (toks[j]?.t === '\\left') j++
      if (toks[j]?.t === '(') called.add(name)
    })
    // 太字のベクトルは、引数が無くても解のこと（|\mathbf r|・\frac d{dt}(\mathbf r\times\mathbf r')）
    for (const n of boldNames(row.latex)) called.add(n)
    const letters = rows.some((r) => r.vector) ? lettersIn(row.latex.replace(/\\(?:begin|end)\s*\{[^{}]*\}/g, ' ')) : new Set<string>()
    // 成分 r_1(t)
    if (rows.some((r) => r.vector)) for (const n of componentsIn(row.latex)) for (const v of [n, `vec_${n}`]) called.add(v)
    const fits = (_: unknown, n: number) => settled[n] && rows[n].states!.some((s) => called.has(baseOf(s)) || (rows[n].vector && letters.has(baseOf(s))))
    // 条件の足りないベクトルの方程式でも、保存則は答えられる（core/src/vector_ode/claims.rs）
    const loose = (r: (typeof rows)[number]) => r.vector === true && r.states!.some((s) => called.has(baseOf(s)) || letters.has(baseOf(s)))
    const nearest = (f: (r: (typeof rows)[number], n: number) => boolean | undefined) => {
      const near = rows.slice(0, k).findLastIndex(f)
      return near >= 0 ? near : rows.findIndex((r, n) => n > k && f(r, n))
    }
    const exact = nearest(fits)
    const at = exact >= 0 ? exact : nearest((r) => !!r.states?.length && loose(r))
    if (at >= 0) out.set(row.id, whole(rows[at]))
    // 2 つのベクトルの方程式の解を使う行 \mathbf r(1)=\mathbf p(1) には、両方
    if (at >= 0 && rows[at]!.vector) {
      const others = rows.filter((r, n) => n !== at && r.vector && settled[n] && !r.states!.some((s) => rows[at]!.states!.includes(s)) && r.states!.some((s) => called.has(baseOf(s))))
      if (others.length > 0) out.set(row.id, [rows[at]!, ...others].map(whole).join(NEXT_ROW))
    }
  })
  // 解の量 E(t)=½|r'(t)|² の行を使う行 E'(t)=0 にも、同じ方程式を
  if (out.size > 0) {
    const heads = rows.map((r) => (r.states?.length || !r.latex.includes('=') ? null : quantityName(r.latex)))
    for (let changed = true; changed; ) {
      changed = false
      rows.forEach((row) => {
        if (row.states?.length || conditions.has(row.id) || out.has(row.id)) return
        const names = new Set([...lettersIn(row.latex), ...boldNames(row.latex)])
        const from = rows.findIndex((r, j) => r.id !== row.id && heads[j] !== null && names.has(heads[j]!) && out.has(r.id))
        if (from < 0) return
        out.set(row.id, out.get(rows[from]!.id)!)
        changed = true
      })
    }
  }
  return out
}
