// 媒介変数の範囲だけの行 0 ≤ u ≤ 2・(s,θ) ∈ [0,2] × [0,π] を、別の行の曲線・曲面 P(u,v) = (u,v,uv)・(u,v,t,u−v+t) に掛ける。
//
//   - 図の行の媒介変数（定義 P(u,v) = … の引数と、組だけの行の文字）と同じ名前の範囲の行だけを使う。スライダーの名前の行は、今までどおり条件の行
//   - まとまり（メモの行で分ける）の決まりは宣言（declarations.ts）と同じ: 自分のまとまり → 上の近いまとまり → 下の近いまとまり。
//     使っていた範囲の行が消えたら、ほかのまとまりの範囲へ黙って移さず、元の範囲に戻す（行が覚える。`SpanBound`）
//   - 1 つのまとまりに同じ名前の範囲の行がいくつもあれば、そのまとまりが範囲から書き始めていれば図のすぐ上の行、図から書き始めていればすぐ下の行
//   - 番号つきの名前 u₁, u₂ と、ベクトルの箱 u ∈ [−1,1]² は、空いた 1 文字に置き換えてから読む（spanIndices.ts）
//   - 端が別の媒介変数（0 ≤ v ≤ u）なら、v = 下の端 + (上の端 − 下の端) v′（0 ≤ v′ ≤ 1）と置き換えて、縁まで正しく描く。上の端が下の端より小さい所には点が無い
//
// 範囲の端の値はここでは計算しない（計算エンジンが、行の範囲の欄と同じ道で読む）。

import { latexToText, letterTokens, paramRangeRow, renameLetters, spanConditions } from './latex.ts'
import { functionDefinitionName, prettyName } from './params.ts'
import { withoutIndices } from './spanIndices.ts'

export interface SpanSource {
  id: number
  /** 式（LaTeX）。メモ・補助の行・スライダーの行は null */
  latex: string | null
  /** メモの行の文 */
  note?: string
  bound?: SpanBound
  /** 行に分けて書いた組を描く行の、合わせた図（lib/jointRows.ts。latex は null で渡す） */
  figure?: Figure
}

/** 前に使っていた範囲の行: 名前（LaTeX の文字）→ 行の文と、行の id（保存した覚えは文だけ） */
export type SpanBound = Record<string, string | { text: string; row?: number }>
const textOf = (b: SpanBound[string]) => (typeof b === 'string' ? b : b.text)

/** 名前 1 つの範囲（LaTeX） */
export interface Span {
  name: string
  lo: string
  hi: string
  strict: [boolean, boolean]
}

/** 図の行に掛ける範囲 */
export interface SpanUse {
  /** 範囲の欄の名前（t・u・v・t1…）→ [最小, 最大]（LaTeX） */
  ranges: Record<string, [string, string]>
  /** 計算エンジンに頼む文。行のままでよければ無い */
  source?: string
  /** source が定義の行の代わりなら、その名前と定義の文 */
  def?: { name: string; text: string }
  /** 端が別の媒介変数の欄があるか */
  bent: boolean
  /** 説明に足す文 */
  told: string
}

export interface SpanRows {
  uses: Map<number, SpanUse>
  /** 範囲の行 → 説明の文か、使えない理由 */
  rows: Map<number, { info?: string; error?: string }>
  bound: Map<number, SpanBound>
  /** 使っていた範囲の行が消えて、元の範囲に戻した図の行 → 説明に足す文 */
  lost: Map<number, string>
}

/** 媒介変数にできる文字（座標 x, y, z, w と e, i, d は除く） */
const LETTER = /^(?:[abcf-hj-vA-Z]|\\(?:theta|vartheta|varphi|phi|rho|sigma|tau|alpha|beta|psi|omega|lambda|mu|nu))$/
/** 組だけの行では極座標などの座標の名前なので、定義の引数に書いたときだけ媒介変数にする */
const POLAR = /^(?:r|\\(?:theta|vartheta|phi|varphi|rho))$/

const plainName = (s: string) => prettyName(s.replace(/^\\/, ''))

/** 範囲だけの行なら、名前ごとの範囲（0 ≤ v ≤ u ≤ 1 は 0 ≤ v ≤ u と 0 ≤ u ≤ 1）。違えば null */
export function spansIn(latex: string): Span[] | null {
  const conds = spanConditions(latex)
  if (!conds) return null
  const out: Span[] = []
  for (const c of conds) {
    if (c.integer !== undefined || c.parts.length < 3) return null
    const less = c.rels.every((r) => r === '<' || r === '<=')
    if (!less && !c.rels.every((r) => r === '>' || r === '>=')) return null
    const parts = (less ? c.parts : [...c.parts].reverse()).map((p) => p.trim())
    const strict = (less ? c.rels : [...c.rels].reverse()).map((r) => r === '<' || r === '>')
    for (let k = 1; k < parts.length - 1; k++) {
      if (!LETTER.test(parts[k]) || out.some((s) => s.name === parts[k])) return null
      out.push({ name: parts[k], lo: parts[0], hi: parts[k + 1], strict: [strict[0], strict[k]] })
    }
  }
  return out.length > 0 ? out : null
}

/** 媒介変数で動く図 */
export interface Figure {
  /** 名前（LaTeX の文字）→ 欄の名前 */
  fields: Map<string, string>
  /** 欄の名前に付け替えた本体（定義の行は呼び出し P(u,v)） */
  body: () => string
  /** 本体の文字を付け替えたか */
  renamed: boolean
  def?: { name: string; text: string }
  /** 「P(u, v)」・「組 (u, v)」 */
  label: string
}

const HEAD = /^\s*((?:\\(?!left|right)[A-Za-z]+(?:\{[^{}]*\})?|[A-Za-z])(?:_(?:\{\w+\}|\w))?)\s*(?:\\left)?\s*\(([^()=]*?)(?:\\right)?\s*\)\s*=/
/** 自分の行に範囲・条件・写像の矢印・集合のある行 */
const OWN = /[<>|']|\\(?:le|ge|lt|gt|leq|geq|leqslant|geqslant|in|mid|mapsto|to|ne|neq|exists|forall|prime|dot|ddot|frac\s*\{\s*d)(?![A-Za-z])|\\\{/

/** 積分・和の記号（中の文字は束縛されている） */
const INTEGRAL = new Set(['int', 'iint', 'iiint', 'oint', 'sum', 'prod'].map((n) => String.fromCharCode(92) + n))

/** 点が動く行（組 (…, …)・e^{it} の形・図の名前の呼び出し）か */
function moves(latex: string, toks: string[], figures: ReadonlySet<string>): boolean {
  if (/e\s*\^\s*(?:\{[^{}]*i|i)/.test(latex)) return true
  const ts = toks.filter((t) => t !== '\\left' && t !== '\\right' && !/^\s*$/.test(t))
  for (let k = 0; k < ts.length; k++) {
    if (ts[k] !== '(') continue
    let depth = 0
    for (let j = k; j < ts.length; j++) {
      if ('([{'.includes(ts[j])) depth++
      else if (')]}'.includes(ts[j])) depth--
      if (depth === 0) break
      if (depth !== 1 || ts[j] !== ',') continue
      const before = ts[k - 1] ?? ''
      if (!/^(?:[A-Za-z]|\\[A-Za-z]+|\})$/.test(before) || /^\\(?:cdot|times|pi)$/.test(before) || figures.has(before)) return true
    }
  }
  return ts.some((t, k) => figures.has(t) && ts[k + 1] === '(')
}

/** 媒介変数で動く図の行なら、その媒介変数。`ranged` は、一覧の範囲の行にある名前 */
function figureOf(latex: string, ranged: ReadonlySet<string>, taken: (name: string) => boolean, figures: ReadonlySet<string>): Figure | null {
  const head = HEAD.exec(latex)
  const toks = letterTokens(latex)
  const body = head ? latex.slice(head[0].length) : latex
  if (OWN.test(body)) return null
  let names: string[]
  if (head) names = head[2].split(',').map((a) => a.trim())
  else {
    const free = toks.filter((t) => /^[tuv]$/.test(t) || (ranged.has(t) && !POLAR.test(t)))
    names = [...new Set(free)].filter((n) => !taken(n))
    if (toks.some((t) => INTEGRAL.has(t)) || !moves(latex, toks, figures)) return null
  }
  if (names.length === 0 || !names.every((n) => LETTER.test(n)) || !names.some((n) => ranged.has(n))) return null
  // 同じ行の後ろに範囲を書いたときの読み（latex.ts）に聞く
  const row = paramRangeRow(`${latex}\\ (${names.map((n) => `0\\le ${n}\\le1`).join(',\\ ')})`)
  if (!row || (!head && row.body.includes('='))) return null
  const fields = new Map(Object.entries(row.written).map(([k, w]) => [w.trim(), k]))
  if (fields.size !== names.length) return null
  const shown = names.map(plainName).join(', ')
  if (!head) {
    const renamed = [...fields].some(([n, k]) => (/^t\d$/.test(k) ? false : n !== k))
    return { fields, body: () => latexToText(row.body), renamed, label: `組 (${shown} の式)` }
  }
  const text = latexToText(latex).trim()
  const name = functionDefinitionName(text)
  if (!name) return null
  const call = text.slice(0, text.indexOf('('))
  return { fields, body: () => `${call}(${names.map((n) => fields.get(n)!).join(',')})`, renamed: false, def: { name, text }, label: `${plainName(head[1].replace(/[{}\s]/g, ''))}(${shown})` }
}

/** 範囲を読める文に（端は LaTeX） */
function spanText(s: Span): string {
  const end = (l: string) => {
    try {
      return latexToText(l)
        .replace(/\{(\w+)\}/g, '$1')
        .replace(/[A-Za-z]{2,}/g, (w) => (w === 'pi' ? 'π' : prettyName(w)))
        .replace(/\^\(2\)/g, '²')
        .replace(/-/g, '−')
        .replace(/\s+/g, ' ')
        .replace(/ (?=[)*/^,]|$)|(?<=^|\() /g, '')
        // 1 つの数・文字だけの括弧（関数の引数は除く）
        .replace(/(?<![\p{L}\d])\(([\p{L}\d.]+)\)/gu, '$1')
        .replace(/^\(([^()]*)\)$/, '$1')
    } catch {
      return l
    }
  }
  return `${end(s.lo)} ${s.strict[0] ? '<' : '≤'} ${plainName(s.name)} ${s.strict[1] ? '<' : '≤'} ${end(s.hi)}`
}

/** メモの 1 行目 */
const title = (note: string | undefined) => (note ?? '').split('\n').map((l) => l.trim()).find((l) => l !== '') ?? ''

/** 図の行 1 つに掛ける範囲。端が互いを使って決まらなければ理由の文 */
function useOf(fig: Figure, spans: Span[]): SpanUse | string {
  const letters = Object.fromEntries(fig.fields)
  const of = new Map(spans.map((s) => [s.name, s]))
  const needs = new Map(spans.map((s) => [s.name, [...new Set([...letterTokens(s.lo), ...letterTokens(s.hi)])].filter((n) => fig.fields.has(n))]))
  // 端に使う名前が先に来る並び
  const order: string[] = []
  const visit = (n: string, path: string[]): boolean => {
    if (order.includes(n)) return true
    if (path.includes(n)) return false
    if (!(needs.get(n) ?? []).every((m) => visit(m, [...path, n]))) return false
    order.push(n)
    return true
  }
  if (!spans.every((s) => visit(s.name, []))) return `${spans.map(spanText).join('、')} は、端が互いを使っているので範囲が決まりません。どれか 1 つの端を、ほかの媒介変数を使わない式にしてください`
  const bent = order.filter((n) => of.has(n) && needs.get(n)!.length > 0)
  const ranges: SpanUse['ranges'] = {}
  for (const s of spans) ranges[fig.fields.get(s.name)!] = bent.includes(s.name) ? ['0', '1'] : [s.lo, s.hi]
  const told = `範囲の行 ${spans.map(spanText).join('、')} の中だけ`
  if (bent.length === 0) return { ranges, ...(fig.renamed ? { source: fig.body() } : {}), bent: false, told }
  let source = fig.body()
  // ほかの端に使われない名前から、内側に入れていく
  for (const n of [...bent].reverse()) {
    const s = of.get(n)!
    const [lo, hi] = [s.lo, s.hi].map((e) => latexToText(renameLetters(e, letters)))
    const f = fig.fields.get(n)!
    source = `@at(${source},${f},@cases((${lo})+((${hi})-(${lo}))*${f},(${lo})<=(${hi})))`
  }
  return { ranges, source, ...(fig.def ? { def: fig.def } : {}), bent: true, told }
}

/**
 * 一覧の行（上から）の、図の行ごとの範囲と、範囲の行の説明。`taken` はスライダーの名前（計算エンジンの書き方）か。
 * `skip` は、ほかの読みが先の範囲の行（宣言した座標の範囲・座標系を選んだ領域）
 */
export function resolveSpans(rows: readonly SpanSource[], taken: (name: string) => boolean, skip: (id: number) => boolean = () => false): SpanRows {
  const plain = withoutIndices(rows, taken)
  return plain ? plain.back(resolve(plain.rows, taken, skip)) : resolve(rows, taken, skip)
}

function resolve(rows: readonly SpanSource[], taken: (name: string) => boolean, skip: (id: number) => boolean): SpanRows {
  const out: SpanRows = { uses: new Map(), rows: new Map(), bound: new Map(), lost: new Map() }
  const engine = (n: string) => n.replace(/^\\/, '')
  const free = (n: string) => !taken(engine(n))
  const places = ['']
  const at: number[] = []
  let spanRows: { k: number; id: number; group: number; text: string; spans: Span[] }[] = []
  rows.forEach((row, k) => {
    if (row.note !== undefined) places.push(title(row.note) || `${places.length} つ目のメモ`)
    const group = places.length - 1
    at.push(group)
    if (row.latex === null || !/[<>]|\\(?:le|ge|lt|gt|leq|geq|leqslant|geqslant|in)(?![A-Za-z])/.test(row.latex) || skip(row.id)) return
    const spans = spansIn(row.latex)
    if (spans && spans.every((s) => free(s.name))) spanRows.push({ k, id: row.id, group, text: row.latex, spans })
  })
  const remembered = rows.some((r) => r.bound !== undefined)
  if (spanRows.length === 0 && !remembered) return out

  const ranged = new Set(spanRows.flatMap((r) => r.spans.map((s) => s.name)))
  for (const r of rows) for (const n of Object.keys(r.bound ?? {})) if (free(n)) ranged.add(n)
  // 1 文字の c ∈ [0, 2] は「元を 1 つ選ぶ」行で、(c, f(c)) はその点（views/choice.rs）。定義の引数と t・u・v だけに掛ける
  const loose = new Set(spanRows.filter((r) => r.spans.length > 1 || !r.text.includes('\\in') || /^[tuv]$/.test(r.spans[0].name)).flatMap((r) => r.spans.map((s) => s.name)))
  const figures: { k: number; id: number; group: number; fig: Figure }[] = []
  const heads = new Set<string>()
  // 定義の行を先に（呼び出しの行 P(u,v) は、P が図の行と分かってから）
  for (const defs of [true, false])
    rows.forEach((row, k) => {
      if (row.figure) {
        if (!defs) figures.push({ k, id: row.id, group: at[k], fig: row.figure })
        return
      }
      if (row.latex === null || row.latex.trim() === '' || spanRows.some((r) => r.k === k)) return
      const head = HEAD.exec(row.latex)
      if ((head !== null) !== defs) return
      let fig: Figure | null = null
      try {
        fig = figureOf(row.latex, defs ? ranged : loose, (n) => !free(n), heads)
      } catch {
        // 変換できない行には掛けない
      }
      if (!fig) return
      if (head) heads.add(head[1].trim())
      figures.push({ k, id: row.id, group: at[k], fig })
    })
  figures.sort((a, b) => a.k - b.k)
  // 名前のどれかを使う図の無い範囲の行は、今までどおり（スライダーの案内など）
  spanRows = spanRows.filter((r) => r.spans.every((s) => figures.some((f) => f.fig.fields.has(s.name))))

  const users = new Map<number, Map<string, string[]>>()
  const troubles = new Map<number, string>()
  for (const f of figures) {
    const chosen: { row: (typeof spanRows)[number]; span: Span }[] = []
    const now: SpanBound = {}
    const lost: string[] = []
    let elsewhere = ''
    for (const n of f.fig.fields.keys()) {
      const all = spanRows.filter((r) => r.spans.some((s) => s.name === n))
      const old = rows[f.k].bound?.[n]
      const groups = all.map((r) => r.group)
      let group: number | null = null
      if (groups.includes(f.group)) group = f.group
      else if (old && !all.some((r) => (typeof old !== 'string' && r.id === old.row) || r.text === textOf(old))) {
        now[n] = old
        if (all.length > 0) lost.push(plainName(n))
      } else if (groups.length > 0) {
        const above = groups.filter((g) => g < f.group)
        group = above.length > 0 ? Math.max(...above) : Math.min(...groups)
      }
      if (group === null) continue
      const near = all.filter((r) => r.group === group)
      const first = figures.find((g) => g.group === group && g.fig.fields.has(n))
      const rangesFirst = !first || near[0].k < first.k
      const above = near.filter((r) => r.k < f.k).at(-1)
      const below = near.find((r) => r.k > f.k)
      const row = (rangesFirst ? (above ?? below) : (below ?? above))!
      chosen.push({ row, span: row.spans.find((s) => s.name === n)! })
      now[n] = { text: row.text, row: row.id }
      if (group !== f.group) elsewhere = places[group] || '一覧の始め'
    }
    if (Object.keys(now).length > 0) out.bound.set(f.id, now)
    if (lost.length > 0) out.lost.set(f.id, `使っていた ${lost.join(', ')} の範囲の行が無くなったので、元の範囲に戻しました（ほかのまとまりの範囲の行は使っていません）`)
    if (chosen.length === 0) continue
    const use = useOf(f.fig, chosen.map((c) => c.span))
    if (typeof use === 'string') {
      for (const c of chosen) troubles.set(c.row.id, use)
      continue
    }
    if (elsewhere) use.told += `（「${elsewhere}」のまとまり）`
    out.uses.set(f.id, use)
    for (const c of chosen) {
      if (!users.has(c.row.id)) users.set(c.row.id, new Map())
      const of = users.get(c.row.id)!
      of.set(c.span.name, [...(of.get(c.span.name) ?? []), f.fig.label])
    }
  }
  for (const r of spanRows) {
    const names = r.spans.map((s) => plainName(s.name)).join(', ')
    const of = users.get(r.id)
    if (troubles.has(r.id) && !of) {
      out.rows.set(r.id, { error: troubles.get(r.id)! })
      continue
    }
    const owners = [...new Set([...(of?.values() ?? [])].flat())]
    // 同じ名前を使うのに、この行を使わない図
    const others = [...new Set(figures.filter((f) => r.spans.some((s) => f.fig.fields.has(s.name)) && !owners.includes(f.fig.label)).map((f) => f.fig.label))]
    const whom = owners.length === 0 ? '' : owners.length === 1 ? owners[0] : owners.length === 2 ? `${owners.join(' と ')} の両方` : `${owners.join('・')} の全部`
    const rest = others.length > 0 ? `。${others.join('・')} には掛けていません（近い範囲の行だけを使います）` : ''
    out.rows.set(r.id, { info: whom ? `${names} の範囲（${whom}${whom.endsWith(')') ? ' ' : ''}に掛けています${rest}）` : `${names} の範囲（${others.join('・')} は、もっと近い範囲の行を使っているので、この行はどこにも掛けていません）` })
  }
  return out
}

/** 覚えが同じか */
export const sameSpanBound = (a: SpanBound | undefined, b: SpanBound | undefined) => JSON.stringify(a ?? {}) === JSON.stringify(b ?? {})

/** 保存した覚え（行の番号は、開くたびに変わるので持たない） */
export function savedSpanBound(b: SpanBound | undefined): Record<string, string> | undefined {
  const all = Object.entries(b ?? {})
  return all.length > 0 ? Object.fromEntries(all.map(([n, v]) => [n, textOf(v)])) : undefined
}

/** 保存データの覚え（壊れていれば undefined） */
export function restoredSpanBound(v: unknown): SpanBound | undefined {
  if (!v || typeof v !== 'object' || Array.isArray(v)) return undefined
  const all = Object.entries(v).filter((e): e is [string, string] => LETTER.test(e[0]) && typeof e[1] === 'string' && (spansIn(e[1])?.some((s) => s.name === e[0]) ?? false))
  return all.length > 0 ? Object.fromEntries(all.map(([n, text]) => [n, text])) : undefined
}
