// 略した書き方の行の、画面の側の扱い（2026-12-08 の AB2b。調べた表は「略した書き方の調査」の Q1・Q2・Q6・Q8）:
// 1 行に 2 つ以上の定義を書いた行を分ける（Q1）・範囲の条件の行の名前（Q2）・log の底の説明（Q6）・dy/dx の案内（Q8）

import { isPointRow, latexToText, type ParamCondition } from './latex.ts'
import { isReserved } from './params.ts'

/** LaTeX の文字列を、括弧（{}・()・[]・\left…\right）の外にある文字 sep で分ける */
function splitTopLatex(s: string, sep: string): string[] {
  const out: string[] = []
  let depth = 0
  let start = 0
  /** s[i] から始まる命令・文字 1 つの、最後の文字の位置 */
  const tokenEnd = (i: number) => {
    if (s[i] !== '\\') return i
    if (!/[A-Za-z]/.test(s[i + 1] ?? '')) return i + 1
    let j = i + 1
    while (/[A-Za-z]/.test(s[j + 1] ?? '')) j++
    return j
  }
  for (let i = 0; i < s.length; i++) {
    const c = s[i]
    if (c === '\\') {
      const end = tokenEnd(i)
      const cmd = s.slice(i, end + 1)
      if (cmd === '\\left' || cmd === '\\right') {
        // 括弧そのもの（\left( ・\right\} ・\left.）は、括弧の深さに 2 度数えない
        depth += cmd === '\\left' ? 1 : -1
        let j = end + 1
        while (s[j] === ' ') j++
        i = tokenEnd(j)
      } else i = end // \{ \, などの 1 文字の命令・\alpha などの名前は、区切りにも括弧にも数えない
      continue
    }
    if (c === '{' || c === '(' || c === '[') depth++
    else if (c === '}' || c === ')' || c === ']') depth--
    else if (depth === 0 && c === sep) {
      out.push(s.slice(start, i))
      start = i + 1
    }
  }
  out.push(s.slice(start))
  return out.map((p) => p.replace(/^(?:\s|\\[,;: !]|\\q?quad(?![A-Za-z]))+|(?:\s|\\[,;: !]|\\q?quad(?![A-Za-z]))+$/g, ''))
}

/** 名前 1 つの LaTeX（a・c_1・c_{12}・\alpha・\hat{x}）なら、計算エンジンの名前。そうでなければ null */
export function latexNameOf(latex: string): string | null {
  let text: string
  try {
    text = latexToText(latex).trim()
  } catch {
    return null
  }
  const m = /^([A-Za-z])(?:_\(?(\d+)\)?)?$/.exec(text) ?? /^\{(\w+)\}$/.exec(text)
  if (m) return m[2] !== undefined ? m[1] + m[2] : m[1]
  return /^(theta|phi|rho|sigma|tau|mu|nu)$/.test(text) ? text : null
}

/** パラメータにできる名前の LaTeX か（座標 x・y・z・w と e・i は除く） */
const paramLatex = (s: string) => {
  const n = latexNameOf(s)
  return n !== null && !isReserved(n)
}

/** 関数の定義の左辺 f(x)・g(x, y)（引数は名前） */
function functionHead(s: string): boolean {
  const m = /^(.+?)\s*(?:\\left\s*)?\((.*?)(?:\\right\s*)?\)$/.exec(s)
  if (!m || !paramLatex(m[1])) return false
  return m[2].split(',').every((a) => latexNameOf(a.trim()) !== null)
}

/** 数列の定義の左辺 a_{n+1}・a_n・a_1（初項） */
function sequenceHead(s: string): boolean {
  const m = /^([A-Za-z]|\\[A-Za-z]+)\s*_\s*(\{.+\}|[A-Za-z0-9])$/.exec(s)
  if (!m) return false
  return /^[A-Za-z]$/.test(m[1]) ? !isReserved(m[1]) : latexNameOf(m[1]) !== null
}

/** 定義の左辺の種類 */
function headKind(s: string): 'param' | 'function' | 'sequence' | null {
  if (paramLatex(s)) return 'param'
  if (functionHead(s)) return 'function'
  if (sequenceHead(s)) return 'sequence'
  return null
}

/** 説明に出す形（\left・\right と空白の命令を落とす） */
const plain = (s: string) =>
  s
    .replace(/\\left|\\right/g, '')
    .replace(/\\[,;: !]|\\q?quad(?![A-Za-z])/g, ' ')
    .replace(/\s+/g, ' ')
    .replace(/\s*=\s*/, ' = ')
    .trim()

/** 1 行に 2 つ以上の定義を書いた行の、分けた行と誤りの文（Q1） */
export interface SplitRows {
  lines: string[]
  message: string
}

/**
 * 1 行に 2 つ以上の定義を書いた行（`a, b = 1`・`a = b = 1`・`(a, b) = (1, 2)`・`a = 1, b = 2`・`f(x) = x^2, g(x) = x^3`・
 * `f(x) = g(x) = x^2`・漸化式と初項 `a_{n+1} = 2a_n + 1, a_1 = 1`）を、1 行に 1 つの定義の行に分ける。当てはまらなければ null。
 * 画面は 1 行 = 1 つのスライダー（定義）なので、分けずに読むことはしない（2026-12-08 の Q1。押して分ける）。
 * 座標 x・y・z を左辺に並べた `x, y = 1`・`x = y = 1` は連立の式なので分けない
 */
export function splitDefinitions(latex: string): SplitRows | null {
  const s = latex.trim()
  let pairs: [string, string][] | null = null
  // 漸化式と初項: 連立の括弧 \begin{cases}a_1=2\\a_{n+1}=3a_n\end{cases} と、初項をまとめた a_1=a_2=1
  const braced = /^\\begin\s*\{cases\}(.*)\\end\s*\{cases\}$/s.exec(s)
  const parts = braced ? braced[1].split(/\\\\(?:\s*\[[^\]]*\])?|,/).map((p) => p.replace(/&/g, '').trim()).filter((p) => p !== '') : splitTopLatex(s, ',')
  const chains = parts.map((p) => splitTopLatex(p, '='))
  if ((braced || chains.some((c) => c.length > 2)) && parts.length >= 2 && chains.every((c) => c.length >= 2 && c.slice(0, -1).every(sequenceHead))) {
    pairs = chains.flatMap((c) => c.slice(0, -1).map((h): [string, string] => [h, c[c.length - 1]]))
    return splitInto(pairs, '漸化式と初項（数列の定義）')
  }
  const eqs = splitTopLatex(s, '=')
  const commas = splitTopLatex(s, ',')
  // 点の名前を並べた行 \mathrm{A}(1,2),\ \mathrm{B}(3,4)（2026-12-09 の AB2c の Q7）
  if (commas.length >= 2 && commas.every(isPointRow)) {
    const shown = commas.map((c) => plain(c.replace(/\\(?:mathrm|textrm|mathup|textup)\s*\{([^{}]*)\}/g, '$1')))
    return { lines: commas, message: `点の定義は、1 行に 1 つだけ書いてください（「${shown.join('」と「')}」の ${commas.length} 行に分けられます）` }
  }
  if (commas.length >= 2 && commas.every((c) => splitTopLatex(c, '=').length === 2)) {
    // a = 1, b = 2・f(x) = …, g(x) = …・a_{n+1} = …, a_1 = 1
    pairs = commas.map((c) => splitTopLatex(c, '=') as [string, string])
  } else if (eqs.length === 2) {
    const lhs = splitTopLatex(eqs[0], ',')
    const tl = /^(?:\\left\s*)?\((.*?)(?:\\right\s*)?\)$/.exec(eqs[0])
    const tr = /^(?:\\left\s*)?\((.*?)(?:\\right\s*)?\)$/.exec(eqs[1])
    if (lhs.length >= 2 && splitTopLatex(eqs[1], ',').length === 1) {
      // a, b = 1
      pairs = lhs.map((n) => [n, eqs[1]])
    } else if (tl && tr) {
      // (a, b) = (1, 2)
      const [ln, rn] = [splitTopLatex(tl[1], ','), splitTopLatex(tr[1], ',')]
      if (ln.length >= 2 && ln.length === rn.length) pairs = ln.map((n, k) => [n, rn[k]])
    }
  } else if (eqs.length >= 3 && splitTopLatex(s, ',').length === 1) {
    // a = b = 1・f(x) = g(x) = x^2
    const rhs = eqs[eqs.length - 1]
    pairs = eqs.slice(0, -1).map((n) => [n, rhs])
  }
  if (!pairs || pairs.some(([l, r]) => l === '' || r === '')) return null
  const kinds = pairs.map(([l]) => headKind(l))
  if (kinds.some((k) => k === null)) return null
  // 右辺に = が残る（a = 1 = 2）のは分けない
  if (pairs.some(([, r]) => splitTopLatex(r, '=').length > 1)) return null
  const what = kinds.includes('sequence') ? '漸化式と初項（数列の定義）' : kinds.every((k) => k === 'function') ? '関数の定義' : kinds.every((k) => k === 'param') ? 'パラメータの定義' : '定義'
  return splitInto(pairs, what)
}

/** 左辺と右辺の組を 1 行ずつにした行と、誤りの文 */
function splitInto(pairs: [string, string][], what: string): SplitRows {
  const lines = pairs.map(([l, r]) => `${l}=${r}`)
  return { lines, message: `${what}は、1 行に 1 つだけ書いてください（「${lines.map((l) => plain(l)).join('」と「')}」の ${lines.length} 行に分けられます）` }
}

/** 範囲の条件の行の名前ごとの範囲（Q2。`a \in [0, 2]`・`0 \le a \le 2`・`n \in \mathbb{N}`） */
export interface ConditionRange {
  /** 計算エンジンの名前 */
  name: string
  /** 下の端・上の端の式（LaTeX。無ければ無い）と、端を含まないか */
  lo?: string
  hi?: string
  loOpen?: boolean
  hiOpen?: boolean
  /** 整数だけ */
  integer?: boolean
}

/**
 * 条件の並びから、条件の中にそのまま出てくる名前（パラメータにできるもの）と、その範囲。
 * 1 つの名前が何度も出てきたら、後の条件の端で狭める（式の端は比べられないので、後の端にする）
 */
export function conditionRanges(conds: ParamCondition[]): ConditionRange[] {
  const out = new Map<string, ConditionRange>()
  for (const c of conds) {
    c.parts.forEach((p, k) => {
      const name = latexNameOf(p)
      if (name === null || isReserved(name)) return
      const r = out.get(name) ?? { name }
      const before = c.rels[k - 1]
      const after = c.rels[k]
      // 前の不等号: lo < a（小さい方から）か、hi > a
      if (before === '<' || before === '<=') Object.assign(r, { lo: c.parts[k - 1], loOpen: before === '<' })
      if (before === '>' || before === '>=') Object.assign(r, { hi: c.parts[k - 1], hiOpen: before === '>' })
      // 後ろの不等号: a < hi か、a > lo
      if (after === '<' || after === '<=') Object.assign(r, { hi: c.parts[k + 1], hiOpen: after === '<' })
      if (after === '>' || after === '>=') Object.assign(r, { lo: c.parts[k + 1], loOpen: after === '>' })
      if (c.integer === k) r.integer = true
      out.set(name, r)
    })
  }
  return [...out.values()]
}

/** 範囲つきで足すスライダー（Q2 の「スライダーを追加」） */
export interface RangeSlider {
  name: string
  min: number
  max: number
  /** 整数だけなら 1 */
  step?: number
  /** 足す行の値 */
  value: number
}

/**
 * 名前の範囲（端は数にしたもの。計算できない端は無い）から、足すスライダーの最小・最大・刻み・値。
 * 片側だけなら、もう片側は今の既定（−10〜10）の端か、端から 10 の所。値は 1 が範囲に入れば 1、入らなければ範囲の中の点
 */
export function rangeSlider(name: string, lo: number | undefined, hi: number | undefined, loOpen = false, hiOpen = false, integer = false): RangeSlider {
  let min = lo ?? (hi !== undefined && hi <= -10 ? hi - 10 : -10)
  let max = hi ?? (lo !== undefined && lo >= 10 ? lo + 10 : 10)
  if (integer) {
    min = Math.ceil(min)
    max = Math.floor(max)
    if (lo !== undefined && loOpen && min === lo) min++
    if (hi !== undefined && hiOpen && max === hi) max--
    if (max < min) max = min
  }
  const inside = (v: number) =>
    (lo === undefined || (loOpen ? v > lo : v >= lo)) && (hi === undefined || (hiOpen ? v < hi : v <= hi)) && (!integer || Number.isInteger(v))
  const value = [1, 0, integer ? Math.round((min + max) / 2) : (min + max) / 2, min, max].find(inside) ?? min
  return { name, min, max, ...(integer ? { step: 1 } : {}), value }
}

/** 足すボタンの範囲の書き方（0 〜 2・1, 2, 3, …・整数） */
export function rangeLabel(s: RangeSlider[], integer: boolean): string {
  if (s.length === 0) return ''
  const [a] = s
  if (!s.every((x) => x.min === a.min && x.max === a.max && x.step === a.step)) return ''
  const num = (v: number) => String(Number(v.toPrecision(6)))
  if (integer && a.min === 1 && a.max >= 10) return '1, 2, 3, …'
  return integer ? `整数 ${num(a.min)} 〜 ${num(a.max)}` : `${num(a.min)} 〜 ${num(a.max)}`
}

/** 底を書かない \log（底 10）を使っているか（Q6。\log_2 x・\ln x は使っていない） */
export function usesCommonLog(latex: string): boolean {
  return /\\log(?![A-Za-z])(?!\s*(?:\\limits\s*|\\nolimits\s*)?_)/.test(latex)
}

/**
 * y を x の関数とみなす dy/dx（値の行の \frac{dy}{dx}・\left.\frac{dy}{dx}\right|_{x=1}）の誤りの文（Q8）。
 * 計算エンジンは「常微分方程式は = で書いてください」と返す（= のある行は常微分方程式で、そのまま描ける）。当てはまらなければ null
 */
export function derivativeOfCoordinateMessage(latex: string, error: string): string | null {
  if (!error.startsWith('常微分方程式は = で書いてください')) return null
  const d = String.raw`(?:\\mathrm\{d\}|\\operatorname\{d\}|d)\s*`
  const m = new RegExp(String.raw`\\[dt]?frac\s*\{\s*${d}([A-Za-z])\s*\}\s*\{\s*${d}([A-Za-z])\s*\}`).exec(latex)
  if (!m) return null
  const [, y, x] = m
  return `${y} は座標で、${x} の関数ではありません。関数の微分は、f(${x}) を定義して f'(${x}) か d/d${x} (式) で書いてください（${y} を解く常微分方程式なら = で書きます）`
}
