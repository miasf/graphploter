/**
 * 言葉と式の混ざった、教科書の文のままの主張を、記号の文の組み合わせに直す。
 *
 * | 書き方 | 直した形 |
 * |---|---|
 * | `x^2=1\text{ は }x=1\text{ であるための必要条件だが十分条件でない}` | ∀x(x=1⇒x²=1) かつ、∀x(x²=1⇒x=1) でない |
 * | `f(x)=\lvert x\rvert\text{ は }x=0\text{ で連続だが微分可能でない}` | 「f は x=0 で連続」かつ、「f は x=0 で微分可能」でない |
 * | `n\text{ が奇数ならば }n^2\text{ は奇数}` | ∀n∈ℤ(mod(n,2)=1⇒mod(n²,2)=1) |
 *
 * 1. 行を、言葉と式の並びに分ける（[`segment`]）
 * 2. 文の形（必要条件・ならば・すべての…について・かつ・〜でない）を外から順にほどく（`claim`）。残った「主語は述語」を、記号の式（[`predicate`]）に
 * 3. 閉じた文ごとに、今までの変換（`latexToSetText`）を通す。計算エンジンの `worded.rs` が、それぞれを今までの判定に渡し、真偽を組み合わせる
 *
 * **文の全部が分かったときだけ直す**。1 か所でも分からなければ null（今までの読み方のまま）
 */

import { quantifierWords } from './quantifierWords.ts'

/** 文の木。'm' は記号の文（LaTeX）、'say' は計算エンジンが言葉のまま読む文（`A\text{ は対称行列}`） */
type F =
  | { k: 'm'; tex: string; over?: string[] }
  /** `note` は、見せる文に足す断り（f: ℝ → ℝ と読んだこと） */
  | { k: 'say'; tex: string; alt?: string; note?: string }
  | { k: 'and' | 'or'; of: F[] }
  | { k: 'not'; of: F }
  | { k: 'imp' | 'iff'; a: F; b: F }
  | { k: 'all' | 'ex' | 'ex1'; vars: string[]; dom: string; cond: F | null; of: F }
  /** これだけで閉じた文（必要条件・同値・命題。中の文字は、ここで「すべての」が付く） */
  | { k: 'closed'; of: F; label: string }
  /** 「B のときに限り A」: A⇒B が偽なら偽。両方向が真なら真 */
  | { k: 'only'; strict: F; loose: F }
  /** 同じ意味の書き方。前から順に、真偽の決まったものを使う */
  | { k: 'try'; of: F[] }
  /** 文字に全部値があるときだけの文 */
  | { k: 'known'; of: F }
  /** 十分な条件。どれかが真なら真、ほかは決めない */
  | { k: 'enough'; of: F[] }

/** `always` は、いつも付く条件（「微分可能な関数 f について」） */
type Env = { types: Map<string, string>; defs: string[]; conds: F[]; always: F[]; made: boolean }

const WORD = '\\u3040-\\u30ff\\u4e00-\\u9fff'
const JA = new RegExp(`[${WORD}]`)
const RAW = new RegExp(`[${WORD}ー々、。「」]`)
/** 式 1 つの印 */
const X = '[\\uE100-\\uF8FF]'
const FIRST = 0xe100

const m = (tex: string, over?: string[]): F => ({ k: 'm', tex, over })
const say = (tex: string, alt?: string): F => ({ k: 'say', tex, alt })
const not = (of: F): F => {
  if (of.k === 'not') return of.of
  const other = of.k === 'm' ? denied(of.tex) : null
  return other === null ? { k: 'not', of } : m(other, (of as { over?: string[] }).over)
}
const and = (...all: F[]): F => {
  const of = all.filter((f, k) => all.findIndex((g) => JSON.stringify(g) === JSON.stringify(f)) === k)
  return of.length === 1 ? of[0] : { k: 'and', of }
}
const or = (...of: F[]): F => (of.length === 1 ? of[0] : { k: 'or', of })
const imp = (a: F, b: F): F => ({ k: 'imp', a, b })
const iff = (a: F, b: F): F => ({ k: 'iff', a, b })

const SPACE = /^(?:\s|~|\\[ ,;:!]|\\q?quad(?![A-Za-z])|\\thinspace)+|(?:\s|~|\\[ ,;:!]|\\q?quad(?![A-Za-z])|\\thinspace)+$/g

/** 波括弧の終わり */
function closing(s: string, open: number): number {
  let depth = 0
  for (let k = open; k < s.length; k++) {
    if (s[k] === '\\') k++
    else if (s[k] === '{') depth++
    else if (s[k] === '}' && --depth === 0) return k
  }
  return -1
}

/** 括弧の外の、カンマと空き `,\\ `・`,\\quad` で分けた式 */
function wide(t: string): string[] {
  const out: string[] = []
  let depth = 0
  let from = 0
  for (let k = 0; k < t.length; k++) {
    if (t[k] === '\\') {
      if (t[k + 1] === '{') depth++
      if (t[k + 1] === '}') depth--
      k++
    } else if ('{(['.includes(t[k])) depth++
    else if ('})]'.includes(t[k])) depth--
    else if (t[k] === ',' && depth === 0) {
      const gap = /^,(?:\s*\\[ ;:,]|\s*\\q?quad(?![A-Za-z]))+\s*/.exec(t.slice(k))
      if (!gap) continue
      out.push(t.slice(from, k))
      k += gap[0].length - 1
      from = k + 1
    }
  }
  out.push(t.slice(from))
  return out
}

/** 行を、言葉と式の並びに。式は [`X`] の 1 字になる */
function segment(written: string): { s: string; math: string[]; ja: boolean } | null {
  const latex = written.replace(/≧|≥/g, '\\ge ').replace(/≦|≤/g, '\\le ').replace(/≠/g, '\\ne ')
  const math: string[] = []
  const parts: { word: boolean; text: string }[] = []
  let buf = ''
  let bad = false
  const flush = () => {
    let t = buf.replace(SPACE, '')
    buf = ''
    // `x+y=1,\ x-y=3`・`n,\ n` は、別の式
    const cut = wide(t)
    if (cut.length > 1) {
      cut.forEach((c, k) => {
        if (k) parts.push({ word: true, text: '、' })
        buf = c
        flush()
      })
      return
    }
    const before = /^[,、]/.test(t)
    t = t.replace(/^[,、]/, '').replace(SPACE, '')
    const end = /([,、.。])$/.exec(t)?.[1]
    if (end) t = t.slice(0, -1).replace(SPACE, '')
    if (before) parts.push({ word: true, text: '、' })
    if (t !== '') {
      // 式の中に残った言葉は、集合・場合分けの中だけ
      if ((JA.test(t) || /\\(?:text|textrm|mbox)(?![A-Za-z])/.test(t)) && !/\\\{|\\begin|\\lbrace/.test(t)) bad = true
      if (/[⇒⇔⦃⟦;∀∃@]/.test(t)) bad = true
      if (/\\(?:forall|exists|nexists|Rightarrow|implies|iff|Leftrightarrow|therefore|because|Longrightarrow|Longleftrightarrow)(?![A-Za-z])/.test(t)) bad = true
      parts.push({ word: false, text: t })
    }
    if (end) parts.push({ word: true, text: end === ',' || end === '、' ? '、' : '。' })
  }
  const words = (t: string) => {
    flush()
    let from = 0
    for (const x of t.matchAll(/\$([^$]+)\$/g)) {
      parts.push({ word: true, text: t.slice(from, x.index) })
      buf = x[1]
      flush()
      from = x.index + x[0].length
    }
    parts.push({ word: true, text: t.slice(from) })
  }
  let depth = 0
  for (let k = 0; k < latex.length; k++) {
    const rest = latex.slice(k)
    const box = depth === 0 ? /^\\(text|textrm|textnormal|mbox|mathrm)\s*\{/.exec(rest) : null
    if (box) {
      const end = closing(latex, k + box[0].length - 1)
      if (end < 0) return null
      const inside = latex.slice(k + box[0].length, end)
      if (box[1] !== 'mathrm' || JA.test(inside)) {
        words(inside)
        k = end
        continue
      }
    }
    if (depth === 0 && RAW.test(latex[k])) {
      let end = k
      while (end < latex.length && RAW.test(latex[end])) end++
      words(latex.slice(k, end))
      k = end - 1
      continue
    }
    const c = latex[k]
    if (c === '\\') {
      const name = /^\\(?:[A-Za-z]+|[\s\S])/.exec(rest)![0]
      if (name === '\\{' || name === '\\begin' || name === '\\lbrace') depth++
      if (name === '\\}' || name === '\\end' || name === '\\rbrace') depth--
      buf += name
      k += name.length - 1
      continue
    }
    if ('{(['.includes(c)) depth++
    if ('})]'.includes(c)) depth--
    buf += c
  }
  flush()
  if (bad || depth !== 0 || !parts.some((p) => p.word && /[^\s、。]/.test(p.text))) return null
  const ja = parts.some((p) => p.word && JA.test(p.text))
  const put = (t: string) => {
    math.push(t)
    return String.fromCharCode(FIRST + math.length - 1)
  }
  let s = ''
  for (const p of parts) {
    if (!p.word) {
      s += put(p.text)
      continue
    }
    let t = p.text.replace(/~|\\[ ,;:!]/g, ' ').replace(/[０-９]/g, (d) => String.fromCharCode(d.charCodeAt(0) - 0xfee0))
    if (ja) {
      t = t.replace(/\s+/g, '').replace(/，|,/g, '、').replace(/．|\./g, '。')
      t = t.replace(/(?:1|一)次(独立|従属|結合)/g, '一次$1')
      if (/[A-Za-z]{2,}/.test(t)) return null
      t = t.replace(/[A-Za-z](?:_\w)?|\d+/g, put)
    } else t = ` ${t.toLowerCase()} `.replace(/(?<![a-z\d])(?:\d+|[b-hj-z])(?![a-z\d])/g, put)
    s += t
  }
  s = ja
    ? s.replace(new RegExp(`(${X})次(独立|従属|結合)`, 'g'), (all, x: string, w: string) => (math[x.charCodeAt(0) - FIRST] === '1' ? `一次${w}` : all)).replace(/、+/g, '、')
    : s.replace(/[.。]/g, ' . ').replace(/[,、]/g, ' , ').replace(/\s+/g, ' ').trim()
  return { s, math, ja }
}

const NUMBERS: [string, string, (v: string) => F | null][] = [
  ['0以上の整数|非負の?整数', '\\mathbb Z', (v) => m(`${v}\\ge0`)],
  ['正の整数|自然数', '\\mathbb N', () => null],
  ['負の整数', '\\mathbb Z', (v) => m(`${v}<0`)],
  ['正の奇数', '\\mathbb N', (v) => even(v, 1)],
  ['正の偶数', '\\mathbb N', (v) => even(v, 0)],
  ['整数', '\\mathbb Z', () => null],
  ['奇数', '\\mathbb Z', (v) => even(v, 1)],
  ['偶数', '\\mathbb Z', (v) => even(v, 0)],
  ['奇素数', '\\mathbb N', (v) => and(prime(v), m(`${v}>2`))],
  ['素数', '\\mathbb N', (v) => prime(v)],
  ['正の有理数', '\\mathbb Q', (v) => m(`${v}>0`)],
  ['有理数', '\\mathbb Q', () => null],
  ['無理数', '\\mathbb R', (v) => m(`${v}\\notin\\mathbb Q`)],
  ['正の(?:実)?数', '\\mathbb R', (v) => m(`${v}>0`)],
  ['負の(?:実)?数', '\\mathbb R', (v) => m(`${v}<0`)],
  ['非負の(?:実)?数|非負実数', '\\mathbb R', (v) => m(`${v}\\ge0`)],
  ['実数', '\\mathbb R', () => null],
  ['複素数', '\\mathbb C', () => null],
]
const TYPE = `(?:${NUMBERS.map((n) => n[0]).join('|')})`

/** 式の両端に括弧が要るか */
const wrap = (t: string) => (/^(?:-?\d+|[A-Za-z]|\\[a-zA-Z]+|[A-Za-z]\^(?:\w|\{[^{}]*\})|\\sqrt\s*(?:\d|\{[^{}]*\}))$/.test(t.trim()) ? t.trim() : `\\left(${t.trim()}\\right)`)
const even = (t: string, rest: 0 | 1): F => m(`\\operatorname{mod}(${t},2)=${rest}`)
const prime = (t: string): F => m(`\\operatorname{isprime}(${t})=1`)

const RELATION = /=|<|>|\\(?:leqq?|leqslant|le|lt|geqq?|geqslant|ge|gt|neq?|in|notin|ni|equiv|subset|subseteq|subsetneq|supset|supseteq|mid|nmid|parallel|perp)(?![A-Za-z])|∣|≤|≥|≠|∈/
/** 括弧の外に関係の記号があるか */
function relation(t: string): boolean {
  let out = ''
  let depth = 0
  for (let k = 0; k < t.length; k++) {
    const c = t[k]
    if (c === '\\') {
      const name = /^\\(?:[A-Za-z]+|[\s\S])/.exec(t.slice(k))![0]
      if (name === '\\{') depth++
      if (depth === 0) out += name + ' '
      if (name === '\\}') depth--
      k += name.length - 1
      continue
    }
    if ('{(['.includes(c)) depth++
    if (depth === 0) out += c
    if ('})]'.includes(c)) depth--
  }
  return RELATION.test(out)
}

/** 括弧の外のカンマで分けた並び */
function items(t: string): string[] {
  const out: string[] = []
  let depth = 0
  let from = 0
  for (let k = 0; k < t.length; k++) {
    if (t[k] === '\\') {
      if (t[k + 1] === '{') depth++
      if (t[k + 1] === '}') depth--
      k++
    } else if ('{(['.includes(t[k])) depth++
    else if ('})]'.includes(t[k])) depth--
    else if (t[k] === ',' && depth === 0) {
      out.push(t.slice(from, k))
      from = k + 1
    }
  }
  out.push(t.slice(from))
  return out.map((x) => x.replace(SPACE, '')).filter((x) => x !== '')
}

const LETTER = /^(?:[A-Za-z]|\\(?:alpha|beta|gamma|delta|varepsilon|epsilon|theta|lambda|mu|omega))(?:_(?:\w|\{\w+\}))?$/

/** 関数の名前の英字 */
const FUNCTIONS = /^[fgh]$/

/** 文の中の、値を決めていない文字（小文字）。束縛された文字（Σ の番号・積分と極限の変数）・関数の名前・e・i は数えない */
function letters(tex: string): string[] {
  const bound = new Set<string>()
  for (const x of tex.matchAll(/\\(?:sum|prod|lim|bigcup|bigcap)\s*_\s*(?:\{\s*([a-z])|([a-z]))/g)) bound.add(x[1] ?? x[2])
  if (/\\int/.test(tex)) for (const x of tex.matchAll(/(?<![A-Za-z\\])d\s*([a-z])(?![A-Za-z])/g)) bound.add(x[1]).add('d')
  for (const x of tex.matchAll(/\\\{\s*(?:\(\s*)?([a-z])(?:\s*,\s*([a-z])\s*\))?\s*(?:\\in[^|\\]*(?:\\mathbb\s*\{?[A-Z]\}?)?)?\s*[^|\\:]*(?:\\mid|\\vert|[|:])/g)) bound.add(x[1]).add(x[2] ?? x[1])
  for (const x of tex.matchAll(/\\operatorname\{(?:ord|Res)\}\s*_\s*\{\s*([a-z])\s*=/g)) bound.add(x[1])
  for (const x of tex.matchAll(/\\(?:forall|exists!?)\s*(?:\\,)?\s*([a-z])(?![A-Za-z])/g)) bound.add(x[1])
  if (/\\frac\s*\{?d\}?\s*\{?d\s*[a-z]/.test(tex)) bound.add('d')
  const plain = tex.replace(/\\(?:operatorname|mathrm|mathbb|mathcal|text|textrm)\s*(?:\{[^{}]*\}|[A-Za-z])/g, ' ').replace(/\\(?:begin|end)\s*\{[^{}]*\}/g, ' ')
  const out: string[] = []
  for (const x of plain.matchAll(/\\(alpha|beta|gamma|delta|varepsilon|epsilon|theta|lambda|mu|omega)(?![A-Za-z])|\\[A-Za-z]+|\\[\s\S]|([a-z])(?:_(?:(\w)|\{(\w+)\}))?/g)) {
    const name = x[1] ? `\\${x[1]}` : x[2] ? x[2] + (x[3] ?? x[4] ? `_{${x[3] ?? x[4]}}` : '') : null
    if (name === null || name === 'e' || name === 'i' || bound.has(x[2] ?? '')) continue
    // 数列の項 a_n・a_{n+1}
    if (/^[a-z]$/.test(x[3] ?? x[4] ?? '') || /^\s*_\s*\{/.test(plain.slice(x.index! + x[0].length))) continue
    const after = plain.slice(x.index! + x[0].length)
    if (FUNCTIONS.test(name) && /^\s*(?:'|\\left)*\s*[('\\]/.test(after) && !/^\s*\\(?!left|circ|prime)/.test(after)) continue
    if (!out.includes(name)) out.push(name)
  }
  return out
}

/** 1 つの文の、印の付いた文字 */
function free(f: F): string[] {
  const join = (v: string[][]) => [...new Set(v.flat())]
  switch (f.k) {
    case 'm':
      return [...letters(f.tex), ...(f.over ?? [])]
    case 'say':
      return []
    case 'and':
    case 'or':
      return join(f.of.map(free))
    case 'not':
      return free(f.of)
    case 'imp':
    case 'iff':
      return join([free(f.a), free(f.b)])
    case 'all':
    case 'ex':
    case 'ex1':
      return join([free(f.of), f.cond ? free(f.cond) : []]).filter((v) => !f.vars.includes(v))
    default:
      return []
  }
}

/** 中に、閉じた文があるか */
function hasClosed(f: F): boolean {
  switch (f.k) {
    case 'closed':
    case 'only':
    case 'try':
    case 'enough':
    case 'known':
      return true
    case 'and':
    case 'or':
      return f.of.some(hasClosed)
    case 'not':
      return hasClosed(f.of)
    case 'imp':
    case 'iff':
      return hasClosed(f.a) || hasClosed(f.b)
    case 'all':
    case 'ex':
    case 'ex1':
      return hasClosed(f.of)
    default:
      return false
  }
}

/** 記号の文に（閉じた文を中に含むものは null） */
function tex(f: F): string | null {
  const inner = (g: F) => {
    const t = tex(g)
    return t === null ? null : g.k === 'm' ? t : `\\left(${t}\\right)`
  }
  switch (f.k) {
    case 'm':
      return f.tex
    case 'say':
      return f.alt ?? f.tex
    case 'and':
    case 'or': {
      const v = f.of.map(inner)
      return v.includes(null) ? null : v.join(f.k === 'and' ? '\\land ' : '\\lor ')
    }
    case 'not': {
      const t = f.of.k === 'm' ? denied(f.of.tex) : null
      if (t !== null) return t
      const g = tex(f.of)
      return g === null ? null : `\\lnot\\left(${g}\\right)`
    }
    case 'imp':
    case 'iff': {
      const [a, b] = [inner(f.a), inner(f.b)]
      return a === null || b === null ? null : `${a}${f.k === 'imp' ? '\\Rightarrow ' : '\\Leftrightarrow '}${b}`
    }
    case 'all':
    case 'ex':
    case 'ex1': {
      const body = f.cond === null ? f.of : f.k === 'all' ? imp(f.cond, f.of) : and(f.cond, f.of)
      const t = tex(body)
      if (t === null) return null
      const sign = { all: '\\forall ', ex: '\\exists ', ex1: '\\exists!' }[f.k]
      if (f.k === 'ex1') return f.vars.length === 1 ? `\\exists!\\,${f.vars[0]}\\in ${f.dom}\\ \\left(${t}\\right)` : null
      return `${f.vars.map((v) => `${sign}${v}\\in ${f.dom}\\ `).join('')}\\left(${t}\\right)`
    }
    default:
      return null
  }
}

/** 等号 1 つの式の否定 */
function denied(t: string): string | null {
  const mod = /^(\\operatorname\{mod\}\(.*,2\))=([01])$/.exec(t)
  if (mod) return `${mod[1]}=${mod[2] === '1' ? 0 : 1}`
  const is = /^(\\operatorname\{isprime\}\(.*\))=1$/.exec(t)
  if (is) return `${is[1]}=0`
  const parts = t.split(/(\\notin(?![A-Za-z])|\\in(?![A-Za-z])|\\neq?(?![A-Za-z])|\\nmid(?![A-Za-z])|\\mid(?![A-Za-z]))/)
  const flip: Record<string, string> = { '\\notin': '\\in', '\\in': '\\notin', '\\ne': '=', '\\neq': '=', '\\nmid': '\\mid', '\\mid': '\\nmid' }
  if (parts.length === 3 && !/[=<>]|\\[{}]|\\(?:le|ge|equiv|lim|sum)/.test(parts[0] + parts[2])) return parts[0] + flip[parts[1]] + parts[2]
  return null
}

/** 「は区間 [0,1] で」の種類の言葉 */
const unlabelled = (s: string): string =>
  s
    // 意味の同じ言い方をそろえる
    .replace(/を(?:満たせ|みたせ)ば/g, 'を満たすならば')
    .replace(/(^|[、。「])もし(?:も)?、?/g, '$1')
    .replace(/。(?:このとき|すると|ここで)、?/g, '。')
    .replace(/となり、/g, 'であり、')
    .replace(/単調に(増加|減少)(?:する|している)?/g, '単調$1')
    .replace(new RegExp(`(?<=[はが、])(?:開|閉|半開)?区間(?=${X}(?:で|に|の範囲|において))`, 'g'), '')

/** つなぎの中の否定「〜でなく、」「〜せず、」「〜もたず、」を、「〜でないが、」の形に */
const denials = (s: string): string => s.replace(/(で(?:は|も)?)なく(?:て)?、?/g, '$1ないが、').replace(/(もた|とら|交わら|割り切れ|存在せ|せ)ず(?:に)?、?/g, (_, w: string) => `${w === 'せ' ? 'し' : w === '存在せ' ? '存在し' : w}ないが、`)

/** 述語の終わり */
const END = '(?:である|です|だ|となる|になる|であること|ということ|こと)?'

class Reader {
  math: string[]
  env: Env = { types: new Map(), defs: [], conds: [], always: [], made: false }
  steps = 0
  /** 「級数 …」「行列 …」の、種類の言葉を外したか */
  labelled = false
  /** ほかの文とつないだ文の、中の文か */
  get inner(): boolean {
    return this.depth > 1
  }
  depth = 0

  constructor(math: string[]) {
    this.math = math
  }

  at(c: string): string {
    return this.math[c.charCodeAt(0) - FIRST]
  }

  put(t: string): string {
    this.math.push(t)
    return String.fromCharCode(FIRST + this.math.length - 1)
  }

  /** 読めなければ、文字の種類・定義の記録を元に戻す */
  attempt<T>(f: () => T | null): T | null {
    if (this.steps > 4000) return null
    const saved: Env = { types: new Map(this.env.types), defs: [...this.env.defs], conds: [...this.env.conds], always: [...this.env.always], made: this.env.made }
    const out = f()
    if (out === null) this.env = saved
    return out
  }

  /** 名詞「3 以上の自然数」「4 の倍数」の、範囲と条件 */
  noun(t: string): { dom: string; cond: (v: string) => F | null } | null {
    let r: RegExpExecArray | null
    if ((r = new RegExp(`^(${X})(以上|以下|未満|より大きい|より小さい|でない)の?(.+)$`).exec(t))) {
      const rest = this.noun(r[3].replace(/^の/, ''))
      const sign = { 以上: '\\ge ', 以下: '\\le ', 未満: '<', より大きい: '>', より小さい: '<', でない: '\\ne ' }[r[2]]
      const n = this.at(r[1])
      return rest && { dom: rest.dom, cond: (v) => both(rest.cond(v), m(`${v}${sign}${n}`)) }
    }
    if ((r = new RegExp(`^(${X})の倍数(?:である(.+))?$`).exec(t))) {
      const rest = r[2] ? this.noun(r[2]) : { dom: '\\mathbb Z', cond: () => null }
      const n = this.at(r[1])
      return rest && { dom: rest.dom, cond: (v) => both(rest.cond(v), m(`${wrap(n)}\\mid ${wrap(v)}`)) }
    }
    if ((r = /^(偶数|奇数)の(.+)$/.exec(t))) {
      const [rest, rem] = [this.noun(r[2]), r[1] === '奇数' ? 1 : 0] as const
      return rest && { dom: rest.dom, cond: (v) => both(rest.cond(v), even(v, rem as 0 | 1)) }
    }
    for (const [w, dom, cond] of NUMBERS) if (new RegExp(`^(?:${w})$`).test(t)) return { dom, cond }
    return null
  }

  /** 文字の並び `a,b` */
  names(c: string): string[] | null {
    const v = items(this.at(c).replace(/^\((.*)\)$/, '$1')).map((x) => x.replace(/_\{(\w)\}$/, '_$1'))
    return v.length && v.every((x) => LETTER.test(x)) ? v : null
  }

  /** 「実数 x」「x∈ℝ」「x>0」の、文字・範囲・条件 */
  binding(noun: string, c: string): { vars: string[]; dom: string; conds: F[] } | null {
    if (noun !== '') {
      const n = this.noun(noun)
      const vars = this.names(c)
      const more = vars ? null : this.binding('', c)
      if (n && more && more.conds.length) return { vars: more.vars, dom: n.dom, conds: [...more.vars.map((v) => n.cond(v)).filter((x) => x !== null), ...more.conds] }
      return n && vars && { vars, dom: n.dom, conds: vars.map((v) => n.cond(v)).filter((x) => x !== null) }
    }
    const t = this.at(c)
    const r = /^([\s\S]+?)\\in(?![A-Za-z])\s*([\s\S]+)$/.exec(t)
    if (r) {
      const vars = items(r[1])
      return vars.length && vars.every((v) => LETTER.test(v)) && !relation(r[2]) ? { vars, dom: r[2].trim(), conds: [] } : null
    }
    const s = /^(\\[a-z]+|[a-z](?:_\w)?)\s*(?:<|>|\\[gl]eq?(?![A-Za-z])|\\ne)/.exec(t)
    const conds = s && LETTER.test(s[1]) ? this.relations(t) : null
    return conds ? { vars: [s![1]], dom: '\\mathbb R', conds: [conds] } : null
  }

  /** 束縛する文字を覚える */
  bind(noun: string, c: string): { vars: string[]; dom: string; conds: F[] } | null {
    const b = this.binding(noun, c)
    b?.vars.forEach((v) => this.env.types.set(v, b.dom))
    return b
  }

  quantified(k: 'all' | 'ex' | 'ex1', b: { vars: string[]; dom: string; conds: F[] }, cond: F | null, of: F): F {
    const all = [...b.conds, ...(cond ? [cond] : [])]
    return { k, vars: b.vars, dom: b.dom, cond: all.length ? and(...all) : null, of }
  }

  /** 文字の種類を覚える（いつも「すべての」で閉じる文字） */
  declare(noun: string, c: string): boolean {
    const b = this.bind(noun, c)
    b?.conds.forEach((f) => this.env.conds.push(f))
    return b !== null
  }

  /** 今まで出てきた文字に「すべての」を付けて閉じた文 */
  closed(f: F, label: string): F {
    const conds = [...this.env.conds.filter((c) => free(c).some((v) => free(f).includes(v))), ...this.env.always]
    return { k: 'closed', of: !conds.length ? f : f.k === 'imp' ? imp(and(...conds, f.a), f.b) : imp(and(...conds), f), label }
  }

  /** 文の全体を、閉じた文に（中に閉じた文があれば、その外側だけ） */
  shut(f: F): F {
    if (!hasClosed(f)) return this.closed(f, '')
    if (f.k === 'and' || f.k === 'or') return { k: f.k, of: f.of.map((g) => this.shut(g)) }
    return f.k === 'not' ? not(this.shut(f.of)) : f
  }

  /** 文 */
  claim(s: string): F | null {
    if (++this.steps > 4000) return null
    s = s.replace(/^、+|[、。]+$/g, '')
    if (s === '') return null
    this.depth++
    try {
      for (const rule of RULES) {
        const f = this.attempt(() => rule(this, s))
        if (f !== null) return f
      }
      return null
    } finally {
      this.depth--
    }
  }

  /** 述語を主語に。`where` は「x=0 で」の前置き */
  predicate(subject: string, pred: string): F | null {
    let word = pred.replace(/^、+|[、。]+$/g, '')
    let no = false
    const undo = (re: RegExp, put: string) => {
      if (re.test(word)) {
        word = word.replace(re, put)
        return true
      }
      return false
    }
    undo(/(?:こと|ということ)$/, '')
    if (undo(/(?<=[にと])等しくない$/, '等しい')) no = true
    undo(/(?:である|です|だ|となる|になる|と言える|が成り立つ|であった)$/, '')
    if (undo(/(?:では|で|とは|に)(?:ない|ありません|ならない)$/, '') || undo(/もたない$/, 'もつ') || undo(/とらない$/, 'とる') || undo(/(?:が|は)存在しない$/, 'が存在する') || undo(/割り切れない$/, '割り切れる') || undo(/しない$/, 'する')) no = true
    undo(/(?:を持つ|を有する)$/, 'をもつ')
    const f = this.attempt(() => this.word(subject, word))
    return f === null ? null : no ? not(f) : f
  }

  /** 行列の式 `A`・`AB`・`A^2`・`A+B`・`A^{-1}` の中の、行列の文字 */
  matrices(t: string): string[] | null {
    if (!/^(?:[A-Z]|[\s+\-(){}0-9^]|\\(?:left|right|top)(?![A-Za-z])|\\mathsf\{T\})+$/.test(t) || !/[A-Z]/.test(t)) return null
    const v = [...new Set(t.replace(/\^\s*(?:\{?\s*(?:\\mathsf\{T\}|\\top|T)\s*\}?)/g, '').replace(/\\[a-z]+/g, '').match(/[A-Z]/g) ?? [])]
    for (const n of v) if (!this.env.types.has(n)) this.env.types.set(n, 'M_n(\\mathbb R)')
    return v
  }

  /** 「主語 は 言葉」の、記号の文 */
  word(subject: string, word: string): F | null {
    const s = subject
    let r: RegExpExecArray | null
    const tests: [RegExp, (r: RegExpExecArray) => F | null][] = [
      ...MATRIX_WORDS.map(([re, make]): [RegExp, (r: RegExpExecArray) => F | null] => [re, () => {
        const v = this.matrices(s)
        return v && m(make(/^[A-Z]$/.test(s.trim()) ? s.trim() : `\\left(${s.trim()}\\right)`), v)
      }]),
      [/^偶数$/, () => this.integer(s, even(s, 0))],
      [/^奇数$/, () => this.integer(s, even(s, 1))],
      [/^素数$/, () => this.integer(s, prime(s))],
      [/^合成数$/, () => this.integer(s, and(m(`\\operatorname{isprime}(${s})=0`), m(`${s}>1`)))],
      [/^平方数$/, () => this.integer(s, { k: 'ex', vars: ['j'], dom: '\\mathbb Z', cond: null, of: m(`${s}=j^2`) })],
      [/^整数$/, () => m(`${s}\\in\\mathbb Z`)],
      [/^自然数$/, () => m(`${s}\\in\\mathbb N`)],
      [/^有理数$/, () => m(`${s}\\in\\mathbb Q`)],
      [/^無理数$/, () => and(m(`${s}\\notin\\mathbb Q`))],
      [/^実数$/, () => m(`${s}\\in\\mathbb R`)],
      [/^正(?:の数|の実数)?$/, () => m(`${s}>0`)],
      [/^負(?:の数|の実数)?$/, () => m(`${s}<0`)],
      [/^(?:非負|0以上)$/, () => m(`${s}\\ge0`)],
      [new RegExp(`^(${X})(以上|以下|未満|より大きい|より小さい)(?:の(.+))?$`), (r) => {
        const sign = { 以上: '\\ge ', 以下: '\\le ', 未満: '<', より大きい: '>', より小さい: '<' }[r[2]]
        const f = m(`${s}${sign}${this.at(r[1])}`)
        const rest = r[3] ? this.word(s, r[3]) : undefined
        return rest === null ? null : rest ? and(rest, f) : f
      }],
      [new RegExp(`^(${X})(以上|以下|未満|より大きい|より小さい|より大きく)(?:で|かつ)?、?(${X})(以上|以下|未満|より大きい|より小さい)(?:の(.+))?$`), (r) => {
        const sign: Record<string, string> = { 以上: '\\ge ', 以下: '\\le ', 未満: '<', より大きい: '>', より大きく: '>', より小さい: '<' }
        const rest = r[5] ? this.word(s, r[5]) : undefined
        const both = [m(`${s}${sign[r[2]]}${this.at(r[1])}`), m(`${s}${sign[r[4]]}${this.at(r[3])}`)]
        return rest === null ? null : and(...(rest ? [rest] : []), ...both)
      }],
      [new RegExp(`^(${X})で割(?:った余りが|ると余りが)(${X})$`), (r) => this.integer(s, m(`\\operatorname{mod}(${s},${this.at(r[1])})=${this.at(r[2])}`))],
      [new RegExp(`^(${X})(?:の倍数|で割り切れる)$`), (r) => this.integer(s, m(`${wrap(this.at(r[1]))}\\mid ${wrap(s)}`))],
      [new RegExp(`^(${X})の約数$`), (r) => this.integer(`${s},${this.at(r[1])}`, m(`${wrap(s)}\\mid ${wrap(this.at(r[1]))}`))],
      [new RegExp(`^(${X})(?:に等しい|と等しい)$`), (r) => m(`${s}=${this.at(r[1])}`)],
      [new RegExp(`^(${X})$`), (r) => (!relation(this.at(r[1])) ? m(`${s}=${this.at(r[1])}`) : LETTER.test(s) && letters(this.at(r[1])).includes(s) ? this.relations(this.at(r[1])) : null)],
      [new RegExp(`^(${X})(?:を満たす|をみたす)$`), (r) => (relation(this.at(r[1])) && LETTER.test(s) ? this.relations(this.at(r[1])) : null)],
    ]
    if (relation(s)) return null
    for (const [re, f] of tests) if ((r = re.exec(word))) return this.attempt(() => f(r!))
    return null
  }

  /** 整数についての言葉なら、中の文字も整数 */
  integer(t: string, f: F): F {
    const only = t.replace(/\\operatorname\{\w+\}/g, '')
    for (const v of letters(only)) if (!this.env.types.has(v)) this.env.types.set(v, '\\mathbb Z')
    return f
  }

  /** 関係の式（`x=1,y=2` は「かつ」） */
  relations(t: string): F | null {
    const v = items(t)
    // `a,b>0` は、どちらも
    if (v.length > 1 && v.slice(0, -1).every((x) => LETTER.test(x)) && relation(v.at(-1)!)) {
      const r = /^((?:[A-Za-z]|\\[a-z]+)(?:_\w)?)([\s\S]*)$/.exec(v.at(-1)!)
      return r && RELATION.test(r[2].slice(0, 6)) ? and(...[...v.slice(0, -1), r[1]].map((x) => m(x + r[2]))) : null
    }
    if (!v.length || !v.every(relation)) return null
    for (const x of v) if (/\\(?:n?mid|equiv|pmod|gcd)(?![A-Za-z])/.test(x)) this.integer(x, m(''))
    return and(...v.map((x) => m(x)))
  }
}

/** 行列の言葉の、定義の式 */
const MATRIX_WORDS: [RegExp, (s: string) => string][] = [
  [/^(?:正則(?:行列)?|可逆(?:行列)?)$/, (s) => `\\det ${s}\\ne0`],
  [/^逆行列(?:をもつ|が存在する)$/, (s) => `\\det ${s}\\ne0`],
  [/^対称(?:行列)?$/, (s) => `${s}^T=${s}`],
  [/^(?:交代|歪対称)(?:行列)?$/, (s) => `${s}^T=-${s}`],
  [/^直交行列$/, (s) => `${s}^T${s}=I`],
  [/^(?:冪等|べき等)(?:行列)?$/, (s) => `${s}^2=${s}`],
  [/^単位行列$/, (s) => `${s}=I`],
  [/^(?:零行列|ゼロ行列)$/, (s) => `${s}=O`],
]

const both = (a: F | null, b: F): F => (a ? and(a, b) : b)

/** 真ん中の言葉 `by` で 2 つに分けて読む。`last` なら右の切れ目から */
function splits(s: string, by: RegExp): [string, string][] {
  return [...s.matchAll(by)].map((x) => [s.slice(0, x.index), s.slice(x.index + x[0].length)] as [string, string]).filter(([a, b]) => a !== '' && b !== '')
}

/** 「であること」「であるため」などの、名詞にした文の終わりを外す */
const nominal = (s: string): string => {
  let t = s.replace(/^、+|[、。]+$/g, '')
  for (let before = ''; before !== t; ) {
    before = t
    t = t.replace(/(?:という)?こと(?:である|です)?$/, '')
  }
  return t.replace(/(?:が成り立つ|となる|である|を満たす)$/, (w, k: number, all: string) => (new RegExp(`${X}$`).test(all.slice(0, k)) ? '' : w))
}

/** 「必要条件だが十分条件でない」を、必要か・十分か */
function conditions(w: string): { nec?: boolean; suf?: boolean } | null {
  const t = w.replace(/[、。]/g, '')
  if (/^必要十分条件(?:である)?$/.test(t)) return { nec: true, suf: true }
  if (/^必要条件でも十分条件でもない$|^十分条件でも必要条件でもない$/.test(t)) return { nec: false, suf: false }
  if (/^(?:必要条件でも十分条件でもある|十分条件でも必要条件でもある|必要かつ十分条件(?:である)?|必要かつ十分な条件(?:である)?)$/.test(t)) return { nec: true, suf: true }
  const one = /^(必要|十分)条件(で(?:は)?ない|である)?$/.exec(t)
  if (one) return { [one[1] === '必要' ? 'nec' : 'suf']: !one[2]?.endsWith('ない') }
  const two = /^(必要|十分)条件(で(?:は)?ないが|ではなく|でなく|であるが|だが|であり|で|であって)(必要|十分)条件(で(?:は|も)?ない|で(?:も)?ある)?$/.exec(t)
  if (!two || two[1] === two[3]) return null
  const key = (k: string) => (k === '必要' ? 'nec' : 'suf')
  return { [key(two[1])]: !/な(?:い|く)/.test(two[2]), [key(two[3])]: !two[4]?.endsWith('ない') }
}

type Rule = (q: Reader, s: string) => F | null
const re = (t: string) => new RegExp(`^${t}$`)

const RULES: Rule[] = [
  // 「…とは限らない」「必ずしも…でない」「…わけではない」: 文の全体の否定
  (q, s) => {
    const r = re('(.+?)(?:である|が成り立つ|となる)?(?:とは限らない|とはかぎらない|とは言えない|とはいえない|わけではない)').exec(s)
    const w = r ? null : re('(.+?)、?必ずしも(.+?)(?:では|で|とは)?ない').exec(s)
    const v = re(`(.*${X})(?:は|が)、?必ずしも(?:成り立たない|正しくない|真ではない|成り立つとは限らない)`).exec(s)
    if (!r && !w && !v) return null
    const f = q.claim(r ? r[1].replace(/、?必ずしも/, '') : v ? v[1] : w![1] + w![2])
    return f && not(q.shut(f))
  },
  (q, s) => {
    const r = re(`(.*?)(${X})(?:となる|が成り立つ|を満たす)ことはない`).exec(s)
    const f = r && relation(q.at(r[2])) ? q.claim(r[1] + r[2]) : null
    return f && f.k === 'm' ? not(f) : null
  },
  // 「A であるためには、B であることが必要である」
  (q, s) => {
    const r = re('(.+?)(?:が成り立つ|である|となる)?ためには、?(.+?)が(必要十分|必要かつ十分|必要|十分)(?:である|だ)').exec(s)
    const [p, t] = r ? [q.claim(r[1]), q.claim(nominal(r[2]))] : [null, null]
    if (!r || !p || !t || hasClosed(p) || hasClosed(t)) return null
    return q.closed(r[3] === '必要' ? imp(p, t) : r[3] === '十分' ? imp(t, p) : iff(p, t), r[3])
  },
  // 「x=1 のとき最小値 2 をとる」は「x=1 で最小値 2 をとる」
  (q, s) => {
    const r = re(`(${X}(?:は|が))、?(${X})のとき、?((?:最大|最小|極大|極小).+)`).exec(s)
    return r ? q.claim(`${r[1]}${r[2]}で${r[3]}`) : null
  },
  // 「S は r>0 のとき W」は「r>0 ならば S は W」
  (q, s) => {
    const r = re(`([^、。「」]*${X})(?:は|が)(${X})(?:の|である)とき、?([^、。]+)`).exec(s)
    if (!r || !relation(q.at(r[2])) || /^(?:成り立つ|成立する|に?限)/.test(r[3]) || SEQUENCE.test(q.at(r[1].at(-1)!))) return null
    const [p, f] = [q.relations(q.at(r[2])), q.claim(`${r[1]}は${r[3]}`)]
    return p && f && !hasClosed(f) ? imp(p, f) : null
  },
  (q, s) => {
    const r = re(`(?:三角形|△)(${X})(?:において|で|について)(?:は)?、?(.+)`).exec(s)
    if (!r || q.at(r[1]).replace(/\s/g, '') !== 'ABC') return null
    const t = re(`(.+?)(?:である)?(?:ならば|なら|のとき|とき)、?(${X})(?:である|となる)?`).exec(r[2])
    const angle = t && /^\s*([ABC])\s*=\s*([^=<>]+)$/.exec(q.at(t[2]))
    const given = angle && q.claim(t[1])
    if (!angle || !given || !flat(given).every((f) => f.k === 'm' && /^\s*[abc]\s*=/.test(f.tex))) return null
    // 3 辺の長さと 1 つの角: 余弦定理（角は 0 と π の間）
    const [o, u, v] = { A: ['a', 'b', 'c'], B: ['b', 'c', 'a'], C: ['c', 'a', 'b'] }[angle[1] as 'A' | 'B' | 'C']
    const size = angle[2].replace(/(\d+)\s*\^\s*\{?\\circ\}?/, '\\frac{$1\\pi}{180}')
    return imp(given, and(m(`${u}^2+${v}^2-${o}^2=2${u}${v}\\cos\\left(${size}\\right)`), m(`0<${size}`), m(`${size}<\\pi`)))
  },
  (q, s) => {
    const r = re(`(.+?)な(?:実数値)?関数(${X})(?:について|に対して|において)(?:は)?、?(.+)`).exec(s)
    if (!r || !/^(?:連続|微分可能|有界)$/.test(r[1])) return null
    q.env.always.push(say(`${q.at(r[2])}\\text{ は${r[1]}}`))
    return q.claim(r[3])
  },
  // 「整数 n について、…」「n を整数とする。…」
  (q, s) => {
    const r = re(`([^${X.slice(1, -1)}]+)(${X}|${X}と${X})(?:について|に対して|に対し|において)(?:は|も)?、?(.+)`).exec(s)
    if (!r || !q.noun(r[1])) return null
    if (![...r[2]].filter((c) => c !== 'と').every((c) => q.declare(r[1], c))) return null
    q.env.made = true
    return q.claim(r[3])
  },
  (q, s) => {
    const r = re(`([^${X.slice(1, -1)}]+|${X}でない[^${X.slice(1, -1)}]+)(${X})と([^${X.slice(1, -1)}]+|${X}でない[^${X.slice(1, -1)}]+)(${X})(?:について|に対して|において)(?:は)?、?(.+)`).exec(s)
    if (!r || !q.declare(r[1], r[2]) || !q.declare(r[3], r[4])) return null
    q.env.made = true
    return q.claim(r[5])
  },
  (q, s) => {
    const r = re(`(${X})(?:を|は)(.+?)(?:とする|とし|とするとき|とすると|とき)[。、]+(.+)`).exec(s)
    return r && q.declare(r[2], r[1]) ? q.claim(r[3]) : null
  },
  // 「…」は成り立たない・命題「…」の逆は偽である
  (q, s) => {
    const r = re(`(?:命題|主張|文)?「(.+)」(?:という(?:命題|主張))?(?:の(逆|裏|対偶|否定))?(?:は|が)(真|偽|正しい|正しくない|成り立つ|成り立たない|誤り|誤りである)${END}`).exec(s)
    if (!r) return null
    let f = q.claim(r[1])
    if (f === null || (hasClosed(f) && r[2] && r[2] !== '否定')) return null
    if (r[2] && r[2] !== '否定') {
      if (f.k !== 'imp') return null
      f = r[2] === '逆' ? imp(f.b, f.a) : r[2] === '裏' ? imp(not(f.a), not(f.b)) : imp(not(f.b), not(f.a))
    }
    const no = (r[2] === '否定') !== /偽|ない|誤り/.test(r[3])
    const c = hasClosed(f) ? q.shut(f) : q.closed(f, r[2] && r[2] !== '否定' ? r[2] : '')
    return no ? not(c) : c
  },
  (q, s) => {
    const r = re('「([^「」]+)」(の否定)?(?:である(?:こと)?)?').exec(s)
    const f = r && q.claim(r[1])
    return f && !hasClosed(f) ? (r![2] ? opposite(f) : f) : null
  },
  // 「…であり、等号は…のときに限り成り立つ」
  (q, s) => {
    const r = re(`(.+?)(${X})(?:であり|が成り立ち|が成り立つ。|である。|で|となり)、?等号(?:は|成立は|が成り立つのは|が成立するのは)、?(.+?)の?とき(?:に限り成り立つ|に限って成り立つ|に限る|だけである|のみ成り立つ|のみである|に成り立つ|である)`).exec(`\u0000${s}`)
    if (!r) return null
    const t = q.at(r[2])
    const sides = /^([\s\S]*?)(?:\\(?:leqq?|leqslant|le|geqq?|geqslant|ge)(?![A-Za-z]))([\s\S]*)$/.exec(t)
    const when = q.claim(r[3])
    if (!sides || !when) return null
    const eq = and(m(t), iff(m(`${sides[1]}=${sides[2]}`), when))
    if (r[1] === '\u0000') return eq
    const head = /^\u0000(.+?)(?:ならば|なら|のとき|とき|であれば)、?$/.exec(r[1])
    const a = head && q.claim(head[1])
    return a ? imp(a, eq) : null
  },
  // 必要条件・十分条件
  (q, s) => {
    const r = re(`(.+?)(?:が成り立つため|であるため|となるため|するため|るため|ため|であること|こと|(?<=${X}))の((?:必要|十分)[^${X.slice(1, -1)}]*)`).exec(s)
    const c = r && conditions(r[2])
    if (r && c) {
      const whole = s.slice(0, s.length - r[2].length - 1).replace(/(?:が成り立つため|であるため|となるため|ため|であること|こと)$/, '')
      for (const [a, b] of splits(whole, /は、?/g)) {
        const f = q.attempt(() => {
          const [p, t] = [q.claim(nominal(a)), q.claim(b)]
          if (!p || !t || hasClosed(p) || hasClosed(t)) return null
          const parts: F[] = []
          if (c.nec !== undefined) parts.push(c.nec ? q.closed(imp(t, p), '必要条件') : not(q.closed(imp(t, p), '必要条件')))
          if (c.suf !== undefined) parts.push(c.suf ? q.closed(imp(p, t), '十分条件') : not(q.closed(imp(p, t), '十分条件')))
          return and(...parts)
        })
        if (f) return f
      }
      return null
    }
    const w = re(`(.+?)(?:が成り立つため|であるため|となるため|(?<=もつ|する|わる)ため|ため)の(必要十分条件|必要条件|十分条件|必要十分な条件|条件)は、?(.+)`).exec(s)
    if (!w) return null
    const [p, t] = [q.claim(w[1]), q.claim(nominal(w[3]))]
    if (!p || !t || hasClosed(p) || hasClosed(t)) return null
    const label = w[2]
    return q.closed(/必要十分|^条件/.test(label) ? iff(p, t) : label === '必要条件' ? imp(p, t) : imp(t, p), label)
  },
  // 同値
  (q, s) => {
    const r = re(`(.+)(?:は|が)(?:互いに)?同値(である|です|でない|ではない)?`).exec(s) ?? re(`(.+)と同値(である|です|でない|ではない)?`).exec(s)
    if (!r) return null
    const by = /同値/.test(s) && /と同値/.test(s) ? /は、?/g : /と、?/g
    for (const [a, b] of splits(r[1], by)) {
      const f = q.attempt(() => {
        const [p, t] = [q.claim(nominal(a)), q.claim(nominal(b))]
        return p && t && !hasClosed(p) && !hasClosed(t) ? q.closed(iff(p, t), '同値') : null
      })
      if (f) return r[2]?.endsWith('ない') ? not(f) : f
    }
    return null
  },
  // 「A となるのは B のときに限る」「B のときに限り A」
  (q, s) => {
    const r = re(`(.+?)(?:となる|が成り立つ|である)?のは、?(.+?)(?:の|である)?とき(、?かつそのとき)?(に限る|のみである|だけである|に限られる)`).exec(s)
    const w = r ? null : re(`(.+?)(?:の|である)?とき(、?かつそのとき)?(?:に限り|に限って|のみ|にのみ|だけ)、?(.+)`).exec(s)
    if (!r && !w) return null
    const [p, t] = r ? [q.claim(r[1]), q.claim(r[2])] : [q.claim(w![3]), q.claim(w![1])]
    if (!p || !t || hasClosed(p) || hasClosed(t)) return null
    if ((r ?? w)![r ? 3 : 2]) return q.closed(iff(p, t), '同値')
    return { k: 'only', strict: q.closed(imp(p, t), '限る'), loose: q.closed(imp(t, p), '限る') }
  },
  // 「偶数の素数は 2 に限る」
  (q, s) => {
    const r = re(`([^${X.slice(1, -1)}]+)は(${X})(?:に限る|のみである|だけである)`).exec(s)
    const n = r && q.noun(r[1])
    if (!n) return null
    const v = 'n'
    return { k: 'all', vars: [v], dom: n.dom, cond: null, of: iff(n.cond(v) ?? m(`${v}=${v}`), m(`${v}=${q.at(r[2])}`)) }
  },
  // すべての・任意の
  (q, s) => {
    const r = re(`(.*?)(?:すべての|全ての|任意の|どんな|どの|あらゆる|いかなる|各)(.*?)(${X})(?:について|に対して|に対し|において|で|をとっても)(?:は|も|常に|つねに)?、?(.+)`).exec(s)
    if (!r) return null
    let cond: F | null = null
    let noun = r[2]
    if (r[1]) {
      const pre = re(`(${X}(?:以上|以下|未満|より大きい|より小さい|でない)の?)`).exec(r[1])
      if (pre) noun = pre[1].replace(/の$/, '') + 'の' + noun
      else {
        const c = /^(.+?)(?:を満たす|をみたす|となる|である)(?:ような)?$/.exec(r[1])
        cond = c && q.claim(c[1])
        if (!cond) return null
      }
    }
    const b = q.bind(noun, r[3])
    const of = b && q.claim(r[4])
    if (!b || !of) return null
    // 「すべての x について、A は B の必要条件」は、中で x を閉じている
    if (hasClosed(of)) return b.conds.length || cond ? null : of
    return q.quantified('all', b, cond, of)
  },
  // ある…が存在して
  (q, s) => {
    const r = re(`ある(.*?)(${X})(?:が存在して|があって|が存在し|について|に対して|で)(?:は)?、?(.+?)`).exec(s)
    const b = r && q.bind(r[1], r[2])
    const of = b && q.claim(r[3].replace(new RegExp(`(${X})(?:を満たす|をみたす|となる|が成り立つ)$`), '$1'))
    return b && of && !hasClosed(of) ? q.quantified('ex', b, null, of) : null
  },
  // …を満たす実数 x が存在する・2 個ある
  (q, s) => {
    const count = `(?:ただ一つ|ただ${X}つ|(?:少なくとも|高々|ちょうど|全部で)?、?${X}(?:つ|個|組))(?:だけ)?`
    const r = re(`(.+?)(?:を満たす|をみたす|となる|である|が成り立つ)(?:ような)?、?([^${X.slice(1, -1)}]*?)(?:の組)?(${X})(?:が|は)(${count})?(存在する|存在しない|ある|ない)`).exec(s)
    if (!r) return null
    const b = q.bind(r[2], r[3])
    const of = b && q.claim(r[1])
    if (!b || !of || hasClosed(of)) return null
    const no = /ない$/.test(r[5])
    if (r[4]) {
      const d = [...r[4]].find((x) => new RegExp(X).test(x))
      const size = d ? q.at(d) : '1'
      if (!/^\d+$/.test(size) || no) return null
      if (!(size === '1' && /少なくとも/.test(r[4]))) {
        if (size === '1' && !/高々/.test(r[4]) && b.vars.length === 1) return q.quantified('ex1', b, null, of)
        const t = tex(and(...b.conds, of))
        return t === null || b.vars.length > 2 ? null : counted(b.vars, b.dom, t, /少なくとも/.test(r[4]) ? '\\ge ' : /高々/.test(r[4]) ? '\\le ' : '=', size)
      }
    }
    const f = q.quantified('ex', b, null, of)
    return no ? not(f) : f
  },
  (q, s) => {
    const r = re(`(?:等式|不等式|恒等式)?(${X})は、?(?:すべての|任意の|どんな)(.+?)(${X})(?:について|に対して|において|で)(?:も)?成り立つ`).exec(s)
    const b = r && relation(q.at(r[1])) ? q.bind(r[2], r[3]) : null
    const of = b && q.relations(q.at(r![1]))
    return b && of && q.quantified('all', b, null, of)
  },
  (q, s) => {
    const r = re(`(?:不等式|方程式|2次不等式|2次方程式)?(${X})の(?:実数)?解は(${X}|${X}または${X})(?:である|です|となる)?`).exec(s)
    if (!r || !relation(q.at(r[1]))) return null
    const v = letters(q.at(r[1]))
    if (v.length !== 1 || /'/.test(q.at(r[1]))) return null
    // x=2,3 は、どちらか
    const values = [...r[2]].filter((c) => new RegExp(X).test(c)).flatMap((c) => items(q.at(c)))
    const first = new RegExp(`^${v[0]}\\s*=`)
    const or_ = values.every((x, k) => (k === 0 ? first.test(x) : !relation(x) || first.test(x)))
    const of = or_ ? or(...values.map((x) => m(relation(x) ? x : `${v[0]}=${x}`))) : values.length === 1 && relation(values[0]) ? m(values[0]) : null
    if (!of || free(of).some((x) => x !== v[0])) return null
    q.env.made = true
    return { k: 'all', vars: v, dom: q.env.types.get(v[0]) ?? '\\mathbb R', cond: null, of: iff(m(q.at(r[1])), of) }
  },
  // 「x^2=2 を満たす実数は存在しない」「x^3=8 を満たす実数 x は 2 だけである」
  (q, s) => {
    const r = re(`(${X})(?:を満たす|をみたす|となる)([^${X.slice(1, -1)}]+?)は(存在する|存在しない)`).exec(s)
    const n = r && relation(q.at(r[1])) ? q.noun(r[2]) : null
    const v = n ? letters(q.at(r![1])) : []
    if (!r || !n || v.length !== 1) return null
    const f = q.quantified('ex', { vars: v, dom: n.dom, conds: [n.cond(v[0])].filter((c) => c !== null) }, null, m(q.at(r[1])))
    q.env.made = true
    return r[3] === '存在しない' ? not(f) : f
  },
  (q, s) => {
    const r = re(`(${X})(?:を満たす|をみたす|となる)([^${X.slice(1, -1)}]+?)(${X})は(${X}(?:と${X})*)(?:だけ|のみ)(?:である|です)?`).exec(s)
    const b = r && relation(q.at(r[1])) ? q.bind(r[2], r[3]) : null
    const values = r ? [...r[4]].filter((c) => c !== 'と').flatMap((c) => items(q.at(c))) : []
    if (!r || !b || b.vars.length !== 1 || values.some(relation)) return null
    return q.quantified('all', b, null, iff(m(q.at(r[1])), or(...values.map((x) => m(`${b.vars[0]}=${x}`)))))
  },
  // 方程式の解
  (q, s) => {
    const r = re(`(?:微分|${X}次)?方程式(${X})(?:は|の|が)(.+)`).exec(s)
    return r && !s.startsWith('微分') ? solutions(q, [q.at(r[1])], r[2]) : null
  },
  (q, s) => {
    const r = re(`連立(?:${X}次)?方程式(${X}(?:、${X})*)(?:は|の|が)(.+)`).exec(s)
    return r ? solutions(q, [...r[1]].filter((c) => c !== '、').flatMap((c) => items(q.at(c))), r[2]) : null
  },
  // ならば
  (q, s) => {
    for (const [a, b] of splits(s, /(?:である|となる)?(?:ならば|なら|であれば|とすると|とき|のとき)(?:は|には)?、?/g)) {
      const f = q.attempt(() => {
        const back = /^(.+?)(?:である|となる)?が、?(?:その)?逆は(成り立たない|成り立つ|偽である|真である|正しくない)$/.exec(b)
        const p = q.claim(a.replace(/の$/, ''))
        if (!p || hasClosed(p)) return null
        const t = q.claim(back ? back[1] : b)
        if (!t || hasClosed(t)) return null
        if (!back) return imp(p, t)
        const rev = q.closed(imp(t, p), '逆')
        return and(q.closed(imp(p, t), '逆'), /ない|偽/.test(back[2]) ? not(rev) : rev)
      })
      if (f) return f
    }
    return null
  },
  // 「A は B のとき成り立つ」
  (q, s) => {
    const r = re(`(.+?)(?:は|が)、?(.+?)(?:の|である)?とき(?:に)?(?:成り立つ|成立する)`).exec(s)
    const [t, p] = r ? [q.claim(r[1]), q.claim(r[2])] : [null, null]
    return t && p && !hasClosed(t) && !hasClosed(p) ? imp(p, t) : null
  },
  // 「W1 でも W2 でもない」「W1 も W2 もしない」
  (q, s) => {
    const r = re('(.+?)(は|が)(.+?)でも、?(.+?)でもない').exec(s)
    const w = r ? null : re('(.+?)(は|が)(.+?)も、?(.+?)もしない').exec(s)
    const g = r ?? w
    if (!g) return null
    const as = (t: string) => (w ? `${t}する` : t)
    const both = [as(g[3]), as(g[4])].map((t) => q.claim(`${g[1]}は${/^(?:平行)する$/.test(t) ? '平行' : t}`))
    return both.includes(null) ? null : and(...both.map((f) => not(f!)))
  },
  (q, s) => {
    const r = re(`(${X})(?:は|が)(${X})でも(${X})でも(割り切れる|割り切れない)`).exec(s)
    const both = r ? [q.claim(`${r[1]}は${r[2]}で${r[4]}`), q.claim(`${r[1]}は${r[3]}で${r[4]}`)] : [null]
    return both.includes(null) ? null : and(...(both as F[]))
  },
  // または・かつ・だが
  (q, s) => joined(q, s, /、?または、?|、?もしくは、?|、?あるいは、?/g, or),
  (q, s) => joined(q, s, /、?かつ、?|であり、?|であって、?|であるが、?|ですが、?|だが、?|が成り立ち、?|(?<=ない|する|もつ|とる)が、?|(?<=の倍数|集合|関数|行列|増加|減少|数|群|環)で、?/g, and),
  // 名詞どうしの文「2 つの奇数の積は奇数である」
  (q, s) => {
    const r = re(`([^${X.slice(1, -1)}]*(?:${X}つの)?[^${X.slice(1, -1)}は]+(?:${X}乗)?)は(.+)`).exec(s)
    return r ? nouns(q, r[1], r[2]) : null
  },
  (q, s) => {
    const r = re(`([^${X.slice(1, -1)}]+(?:${X}乗)?)を(${X})で割った(?:ときの)?余り(?:は|が)(${X})(?:である|です)?`).exec(s)
    return r ? nouns(q, r[1], `${r[2]}で割った余りが${r[3]}`) : null
  },
  // 余り
  (q, s) => {
    const r = re(`(${X})を(${X})で割った(?:ときの)?余り(?:は|が)(${X})${END}`).exec(s)
    return r ? q.integer(q.at(r[1]), m(`\\operatorname{mod}(${q.at(r[1])},${q.at(r[2])})=${q.at(r[3])}`)) : null
  },
  (q, s) => atom(q, s),
]

function counted(vars: string[], dom: string, t: string, sign: string, size: string): F {
  const point = vars.length === 1 ? vars[0] : `(${vars.join(',')})`
  const range = vars.length === 1 ? `${point}\\in${dom}` : `${point}\\in${dom}^{${vars.length}}`
  return m(`\\left|\\{${range}\\mid ${t}\\}\\right|${sign}${size}`)
}

/** `v` の、頭の係数が数の 2 次式か */
const quadratic = (e: string, v: string): boolean => new RegExp(`^\\s*\\d*\\s*${v}\\s*\\^\\s*(?:2|\\{2\\})`).test(e) && !new RegExp(`\\^\\s*\\{?\\s*(?:[3-9]|\\d\\d|[a-z])|\\\\(?:frac|sqrt|sin|cos|tan|log|ln|left\\|)|e\\s*\\^`).test(e) && (e.match(new RegExp(`${v}\\s*\\^`, 'g')) ?? []).length === 1

/** 「方程式 E は」の続き */
function solutions(q: Reader, eqs: string[], word: string): F | null {
  if (!eqs.every((e) => /=/.test(e) && relation(e)) || eqs.some((e) => /'|\\frac\{d/.test(e))) return null
  const all = [...new Set(eqs.flatMap(letters))]
  const vars = eqs.length > 1 ? all.filter((v) => /^[xyzuvw]$/.test(v)) : all.includes('x') ? ['x'] : all.length === 1 ? all : []
  if (!vars.length) return null
  q.env.made = true
  let t = word.replace(/[、。]/g, '').replace(/を持/g, 'をも').replace(/(?:である|です)$/, '')
  // 「0<x<1 の範囲に」「実数の範囲で」
  let where: string[] = []
  const range = re(`(${X})の範囲(?:に|で|において)(.+)`).exec(t)
  if (range) {
    if (!relation(q.at(range[1]))) return null
    where = [q.at(range[1])]
    t = range[2]
  }
  const inside = range ? null : re(`(${X})(?:の範囲)?(?:に|で|において)(.+)`).exec(t)
  if (inside) {
    const ends = /^\s*(?:\\left)?\s*([([])([^()[\],]*),([^()[\],]*?)(?:\\right)?\s*([)\]])\s*$/.exec(q.at(inside[1]))
    if (vars.length !== 1 || !ends || /infty/.test(ends[2] + ends[3])) return null
    where = [`${ends[2]}${ends[1] === '(' ? '<' : '\\le '}${vars[0]}${ends[4] === ')' ? '<' : '\\le '}${ends[3]}`]
    t = inside[2]
  }
  const body = [...eqs, ...where].join('\\land ')
  const kinds: [RegExp, string][] = [[/^(?:実数解|実根|実数の解)/, '\\mathbb R'], [/^(?:有理数解|有理数の解)/, '\\mathbb Q'], [/^(?:整数解|整数の解)/, '\\mathbb Z'], [/^(?:自然数解|正の整数解)/, '\\mathbb N'], [/^(?:解|根)/, '\\mathbb R']]
  for (const v of vars) q.env.types.set(v, '\\mathbb R')
  const ex = (dom: string, k: 'ex' | 'ex1' = 'ex'): F => ({ k, vars, dom, cond: null, of: and(...[...eqs, ...where].map((x) => m(x))) })
  const size = (dom: string, sign: string, n: string): F | null => {
    if (vars.length > 2) return null
    const f = counted(vars, dom, body, sign, n)
    // 2 次方程式の解は 2 つまでなので、「異なる 2 つの解をもつ」は「違う解が 2 つある」
    if (sign === '=' && n === '2' && vars.length === 1 && free(f).length && eqs.length === 1 && !where.length && !all.includes('u') && quadratic(eqs[0], vars[0])) {
      q.env.types.set('u', dom)
      const each = m(eqs[0])
      return { k: 'ex', vars: [vars[0], 'u'], dom, cond: null, of: and(m(`${vars[0]}\\ne u`), each, put(each, vars[0], 'u')!) }
    }
    if (sign === '=' && n === '1') {
      const other = vars.map((_, k) => ['u', 'v'][k])
      if (other.some((v) => all.includes(v))) return f
      for (const v of other) q.env.types.set(v, dom)
      const each: F = and(...[...eqs, ...where].map((x) => m(x)))
      const second = vars.reduce<F>((g, v, k) => put(g, v, other[k])!, each)
      return { k: 'try', of: [q.closed(f, ''), and(q.closed(ex(dom), ''), q.closed(imp(and(each, second), and(...vars.map((v, k) => m(`${v}=${other[k]}`)))), ''))] }
    }
    if (sign !== '\\le ' || vars.length > 1 || !/^[12]$/.test(n) || !free(f).length) return f
    // n+1 個の解をとると、どれか 2 つは等しい
    const names = ['x', 'y', 'z'].slice(0, Number(n) + 1)
    if (names.some((v) => v !== vars[0] && all.includes(v)) || vars[0] !== 'x') return f
    for (const v of names) q.env.types.set(v, dom)
    const each = and(...[...eqs, ...where].map((x) => m(x)))
    const pairs = names.flatMap((v, k) => names.slice(k + 1).map((w) => m(`${v}=${w}`)))
    return { k: 'try', of: [q.closed(f, ''), q.closed(imp(and(...names.map((v) => (v === 'x' ? each : put(each, 'x', v)!))), or(...pairs)), '')] }
  }
  let r = re(`重解(${X})をもつ`).exec(t)
  if (r) {
    const at = /^([a-z])=([\s\S]+)$/.exec(q.at(r[1]))
    const sides = eqs.length === 1 ? eqs[0].split('=') : []
    if (!at || at[1] !== vars[0] || sides.length !== 2) return null
    const f = sides[1].trim() === '0' ? sides[0] : `${sides[0]}-\\left(${sides[1]}\\right)`
    return and({ k: 'all', vars, dom: '\\mathbb R', cond: null, of: imp(m(q.at(r[1])), m(f + '=0')) }, m(`\\left.\\frac{d}{d${at[1]}}\\left(${f}\\right)\\right|_{${at[1]}=${at[2]}}=0`))
  }
  const count = `(?:(ただ一つ|ただ${X}(?:つ|組|個))|(異なる|相異なる|ちょうど|全部で|少なくとも|高々)?(${X})(?:つ|個|組))(?:だけ)?(?:の)?(?:異なる|相異なる)?(?:の)?`
  r = re(`${count}(.+?)をも(つ|たない)`).exec(t)
  const told = r ?? null
  if (told) {
    const dom = kinds.find(([k]) => k.test(told[4]) && told[4].replace(k, '') === '')?.[1]
    if (!dom || told[5] === 'たない') return null
    const n = told[1] ? ([...told[1]].map((c) => (new RegExp(X).test(c) ? q.at(c) : '')).join('') || '1') : q.at(told[3])
    if (told[1] && n === '1' && vars.length === 1) return ex(dom, 'ex1')
    if (told[2] === '少なくとも' && n === '1') return ex(dom)
    return size(dom, told[2] === '少なくとも' ? '\\ge ' : told[2] === '高々' ? '\\le ' : '=', n)
  }
  for (const [k, dom] of kinds) {
    if (!k.test(t)) continue
    const rest = t.replace(k, '')
    if (rest === 'をもつ' || rest === 'が存在する') return ex(dom)
    if (rest === 'をもたない' || rest === 'が存在しない' || rest === 'はない' || rest === 'は存在しない') return not(ex(dom))
    const n = re(`(?:の個数)?は(高々|少なくとも|ちょうど|全部で)?(${X})(?:個|つ)(?:だけ)?(?:ある|存在する)?`).exec(rest)
    if (n) return size(dom, n[1] === '高々' ? '\\le ' : n[1] === '少なくとも' ? '\\ge ' : '=', q.at(n[2]))
    const is = re(`は(${X}(?:(?:と|、)${X})*)(?:のみ|だけ)`).exec(rest)
    if (is && vars.length === 1) {
      const values = [...is[1]].filter((c) => new RegExp(X).test(c)).flatMap((c) => items(q.at(c))).map((v) => (relation(v) ? v : `${vars[0]}=${v}`))
      return { k: 'all', vars, dom, cond: null, of: iff(and(...[...eqs, ...where].map((x) => m(x))), or(...values.map((x) => m(x)))) }
    }
  }
  return null
}

/** 「2 つの奇数の積」「有理数と無理数の和」「奇数の 2 乗」「素数」の文 */
function nouns(q: Reader, who: string, pred: string): F | null {
  const signs: Record<string, string> = { 和: '+', 差: '-', 積: '\\cdot ' }
  who = who.replace(/のうち$/, '')
  let parts: string[]
  let value: (v: string[]) => string
  let r: RegExpExecArray | null
  if ((r = re(`(${X})つの(.+)の(和|差|積)`).exec(who))) {
    const n = Number(q.at(r[1]))
    if (!(n >= 2 && n <= 4)) return null
    parts = Array<string>(n).fill(r[2])
    const sign = signs[r[3]]
    value = (v) => v.join(sign)
  } else if ((r = re(`連続する(${X})つの(整数|自然数)の(和|積)`).exec(who))) {
    const n = Number(q.at(r[1]))
    if (!(n >= 2 && n <= 6)) return null
    parts = [r[2]]
    const sign = signs[r[3]]
    value = (v) => Array.from({ length: n }, (_, k) => (k ? `\\left(${v[0]}+${k}\\right)` : v[0])).join(sign)
  } else if ((r = /^(.+)と(.+)の(和|差|積)$/.exec(who))) {
    parts = [r[1], r[2]]
    const sign = signs[r[3]]
    value = (v) => v.join(sign)
  } else if ((r = re(`(.+)の(平方|${X}乗)`).exec(who))) {
    parts = [r[1]]
    const p = r[2] === '平方' ? '2' : q.at(r[2][0])
    value = (v) => `${v[0]}^{${p}}`
  } else {
    parts = [who]
    value = (v) => v[0]
  }
  const found = parts.map((p) => q.noun(p))
  if (found.some((n) => n === null)) return null
  const vars = ['a', 'b', 'c', 'd'].slice(0, parts.length)
  vars.forEach((v, k) => q.env.types.set(v, found[k]!.dom))
  const of = q.predicate(value(vars), pred)
  if (!of) return null
  q.env.made = true
  const conds = vars.map((v, k) => found[k]!.cond(v)).filter((c) => c !== null)
  return vars.reduceRight<F>((f, v, k) => ({ k: 'all', vars: [v], dom: found[k]!.dom, cond: null, of: f }), conds.length ? imp(and(...conds), of) : of)
}

/** `f(x)=…` の、名前・引数・右辺 */
const DEFINED = /^\s*([A-Za-z]|\\[a-z]+)\s*(?:\\left)?\(\s*([a-z])\s*(?:\\right)?\)\s*=(?!=)([\s\S]+)$/
const SEQUENCE = /^\s*([a-z])_(?:([nkmij])|\{([nkmij])\})\s*=(?!=)([\s\S]+)$/

/** 主語が関数 `f`・`f(x)`・`f(x)=…` なら、名前と引数（定義は上の行に） */
function functionOf(q: Reader, t: string): { name: string; x: string } | null {
  const d = DEFINED.exec(t)
  if (d && !relation(d[3])) {
    if (!q.env.defs.includes(t)) q.env.defs.push(t)
    return { name: d[1], x: d[2] }
  }
  const r = /^\s*([fghFG])\s*(?:(?:\\left)?\(\s*([a-z])\s*(?:\\right)?\))?\s*$/.exec(t)
  return r ? { name: r[1], x: r[2] ?? 'x' } : null
}

/** 円 `(x-a)^2+(y-b)^2=c` の、中心と半径の 2 乗 */
function circle(t: string): { x: string; y: string; r: string } | null {
  const part = (v: string) => String.raw`(?:${v}|(?:\\left)?\(\s*${v}\s*([+-])\s*([^()+]+?)\s*(?:\\right)?\))\s*\^\s*(?:2|\{2\})`
  const r = new RegExp(`^\\s*${part('x')}\\s*\\+\\s*${part('y')}\\s*=\\s*([^=]+)$`).exec(t)
  if (!r) return null
  const at = (sign: string | undefined, v: string | undefined) => (v === undefined ? '0' : sign === '-' ? v : `-${v}`)
  return { x: at(r[1], r[2]), y: at(r[3], r[4]), r: r[5] }
}

/** 決まった言い回しの文を、定義の式に */
const SPECIAL: Rule[] = [
  (q, s) => {
    const r = re(`関数(${X})((?:は|が|の).+)`).exec(s)
    const y = r && /^\s*y\s*=\s*([^=]+)$/.exec(q.at(r[1]))
    return y && !relation(y[1]) && letters(y[1]).join() === 'x' ? atom(q, `${q.put(`f(x)=${y[1]}`)}${r![2]}`) : null
  },
  (q, s) => {
    const r = re(`(${X})(?:は|が)(最大値|最小値)(${X})を(?:もつ|とる)`).exec(s)
    const f = r && functionOf(q, q.at(r[1]))
    return f && say(`${f.name}\\text{ の${r![2]}は }${q.at(r![3])}`)
  },
  // ほかの文とつないだ文の中でも、計算エンジンがそのまま読む言い方（1 つだけの行は、今までどおり）
  (q, s) => {
    if (!q.inner) return null
    const shapes = [`(?:${X})?直線${X}と(?:直線)?${X}は(?:平行|直交する|垂直)`, `点${X}は(?:円|直線|放物線|曲線)${X}の上にある`, `${X}は(?:微分方程式)?${X}の解`, `(?:集合)?${X}と(?:集合)?${X}は互いに素`]
    const r = re(`(${shapes.join('|')})(である|です|でない|ではない|上にない)?`).exec(s)
    if (!r) return null
    const own = [...r[1]].filter((c) => new RegExp(X).test(c)).map((c) => q.at(c))
    // 互いに素な集合（数の互いに素は、最大公約数で）。解は、関数の式と、導関数のある方程式だけ
    if (/互いに素/.test(r[1]) && !own.every((x) => /^\s*(?:[A-Z](?:_\w)?|\\\{[\s\S]*)$/.test(x))) return null
    if (/の解$/.test(r[1]) && !(/^\s*y\s*=/.test(own[0]) && /'|\\frac\s*\{?d/.test(own[1]))) return null
    const c = /互いに素/.test(r[1]) ? m(`${own[0]}\\cap ${own[1]}=\\emptyset`) : say(written(q, r[1]))
    return /ない$/.test(r[2] ?? '') ? not(c) : c
  },
  // 「f(x)=sin x の周期は 2π である」: いちばん小さい正の周期
  (q, s) => {
    const r = re(`(${X})の(?:基本)?周期は(${X})(である|です|でない|ではない)?`).exec(s)
    const f = r && functionOf(q, q.at(r[1]))
    if (!f) return null
    const p = q.at(r[2])
    // 恒等式として（tan x のように、値の無い点があってもよい）
    const again = (s: string): F => ({ k: 'try', of: [say(`${f.name}(x+${s})=${f.name}(x)`), m(`\\forall x\\in\\mathbb R\\ ${f.name}(x+${s})=${f.name}(x)`)] })
    const at = (x: string) => not(q.closed(m(`\\exists s\\in(0,${p})\\ ${f.name}(${x}+s)=${f.name}(${x})`), ''))
    const broken = /\\(?:tan|cot|sec|csc|frac)/.test(q.at(r[1]))
    const points = (broken ? ['0'] : ['0', `\\frac{${p}}{4}`, `\\frac{3\\left(${p}\\right)}{4}`, `\\frac{${p}}{8}`]).map(at)
    // もっと小さい周期がある: 半分・3 分の 1 が周期
    const smaller: F = { k: 'enough', of: [again(`\\frac{${p}}{2}`), again(`\\frac{${p}}{3}`)] }
    const c = and(again(p), { k: 'try', of: [not(smaller), { k: 'enough', of: points }] })
    return r[3]?.endsWith('ない') ? not(c) : c
  },
  // 全射・全単射: 始域と終域の行を足す
  (q, s) => {
    const r = re(`(${X})(?:は|が)(?:(${X})から(${X})への)?(全射|全単射)(である|です|でない|ではない)?`).exec(s)
    const t = r && q.at(r[1])
    const f = t && DEFINED.test(t) && functionOf(q, t)
    if (!r || !f) return null
    q.env.defs.push(`${f.name}:${r[2] ? q.at(r[2]) : '\\mathbb R'}\\to ${r[3] ? q.at(r[3]) : '\\mathbb R'}`)
    const c: F = { k: 'say', tex: `${f.name}\\text{ は${r[4]}}`, note: `${f.name}: ${plain(r[2] ? q.at(r[2]) : '\\mathbb R')} → ${plain(r[3] ? q.at(r[3]) : '\\mathbb R')}` }
    return r[5]?.endsWith('ない') ? not(c) : c
  },
  (q, s) => {
    const r = re(`(${X})と(${X})の偶奇は(一致する|等しい|一致しない|異なる)`).exec(s)
    if (!r) return null
    const t = `${q.at(r[1])}-\\left(${q.at(r[2])}\\right)`
    return q.integer(t, even(t, /ない|異/.test(r[3]) ? 1 : 0))
  },
  // 閉区間で連続なら積分可能
  (q, s) => {
    const r = re(`(${X})(?:は|が)(${X})で(?:リーマン)?積分可能(?:である|です)?`).exec(s)
    const f = r && /^\s*(?:\\left)?\[[^()]*\](?:\s*\\right\])?\s*$/.test(q.at(r[2])) && !/infty/.test(q.at(r[2])) ? functionOf(q, q.at(r[1])) : null
    return f && { k: 'enough', of: [say(`${f.name}\\text{ は }${q.at(r![2])}\\text{ で連続}`), say(`${f.name}\\text{ は連続}`)] }
  },
  (q, s) => {
    const r = re(`(${X})の(最小値|最大値)は(${X})(である|です|でない|ではない)?`).exec(s)
    const f = r && DEFINED.test(q.at(r[1])) ? functionOf(q, q.at(r[1])) : null
    const c = f && say(`${f.name}\\text{ の${r![2]}は }${q.at(r![3])}`)
    return c && (/ない$/.test(r![4] ?? '') ? not(c) : c)
  },
  (q, s) => {
    const r = /^(?:すべての|任意の)?(微分可能|連続)な(?:実数値)?関数は、?(?:すべて|必ず|いつも)?(微分可能|連続|積分可能)(である|です|でない|ではない)?$/.exec(s)
    if (!r || r[3]?.endsWith('ない') || r[2] === '積分可能') return null
    return q.closed(imp(say(`f\\text{ は${r[1]}}`), say(`f\\text{ は${r[2]}}`)), '')
  },
  // 変曲点
  (q, s) => {
    const r = re(`(?:点)?(${X})は(?:曲線)?(${X})の変曲点(である|です|でない|ではない)?`).exec(s)
    // 「(2,-16) は f の変曲点」は、そのまま読む
    if (!r || (!s.includes('曲線') && !s.startsWith('点') && !q.inner && !DEFINED.test(q.at(r[2])))) return null
    const g = /^\s*y\s*=\s*([\s\S]+)$/.exec(q.at(r[2]))
    const f = functionOf(q, g ? g[1] : q.at(r[2]))
    if (!f) return null
    const c = say(`${q.at(r[1])}\\text{ は }${f.name}\\text{ の変曲点}`)
    return r[3]?.endsWith('ない') ? not(c) : c
  },
  // 点で正則・極の位数（複素関数）
  (q, s) => {
    const r = re(`(${X})(?:は|が)(${X})(?:で(正則)(である|です|でない|ではない)?|[にで](${X})位の極を(もつ|もたない))`).exec(s)
    const t = r && q.at(r[1])
    const f = t && functionOf(q, t)
    const at = r && /^\s*([a-z])\s*=\s*([\s\S]+)$/.exec(q.at(r[2]))
    if (!r || !f || !at || (DEFINED.test(t!) && at[1] !== f.x) || !/^[zw]$/.test(at[1])) return null
    const order = `\\operatorname{ord}_{${at[1]}=${at[2]}}${f.name}(${at[1]})`
    const c = r[3] ? and(say(`${f.name}\\text{ は正則関数}`), m(`${order}\\ge0`)) : m(`${order}=-${q.at(r[5])}`)
    return /ない$/.test(r[4] ?? r[6]) ? not(c) : c
  },
  // 「数列 a_n=1/n は 0 に収束する」「{a_n} は発散する」
  (q, s) => {
    const r = re(`(${X})(?:は|が)(?:(${X})に)?(収束(?:する|しない)|発散(?:する|しない)|有界(?:である|でない|ではない)?)`).exec(s)
    const t = r && q.at(r[1])
    const d = t && SEQUENCE.exec(t)
    const named = t ? /^\s*(?:\\left)?\\\{\s*([a-z])_(?:([nkmij])|\{([nkmij])\})\s*(?:\\right)?\\\}\s*$/.exec(t) ?? /^\s*([a-z])_(?:([nkmij])|\{([nkmij])\})\s*$/.exec(t) : null
    // 一般項だけの {r^n}
    const bare = t && !d && !named && /^\s*(?:\\left)?\\\{\s*([^,|:]*[a-z0-9)}]\s*\^\s*\{?n\}?[^,|:]*)\s*(?:\\right)?\\\}\s*$/.exec(t)
    if (r && bare && r[2] && !/\\(?:mid|in)(?![a-z])/.test(bare[1])) {
      const c = m(`\\lim_{n\\to\\infty}${bare[1]}=${q.at(r[2])}`)
      return r[3] === '収束する' ? c : r[3] === '収束しない' ? not(c) : null
    }
    if (!r || (!d && !named) || (d && relation(d[4]))) return null
    const [, a, n1, n2] = (d ?? named)!
    const n = n1 ?? n2
    if (d) q.env.defs.push(t!)
    if (r[2]) {
      if (!r[3].startsWith('収束')) return null
      const c = m(`\\lim_{${n}\\to\\infty}${a}_${n}=${q.at(r[2])}`)
      return r[3] === '収束しない' ? not(c) : c
    }
    if (!d) return null
    const word = r[3].replace(/しない$/, 'する').replace(/で(?:は)?ない$|である$/, '')
    const c = say(`\\{${a}_${n}\\}\\text{ は${word}}`)
    return /ない$/.test(r[3]) ? not(c) : c
  },
  // 「…は収束し、その値は V である」
  (q, s) => {
    const r = re(`(${X})(?:は|が)収束し、?その(?:値|和|極限(?:値)?)は(${X})(?:である|です|となる)?`).exec(s)
    if (!r) return null
    const t = q.at(r[1])
    const d = SEQUENCE.exec(t)
    if (d) {
      q.env.defs.push(t)
      return m(`\\lim_{${d[2] ?? d[3]}\\to\\infty}${d[1]}_${d[2] ?? d[3]}=${q.at(r[2])}`)
    }
    return relation(t) ? null : and(say(`${t}\\text{ は収束する}`), m(`${t}=${q.at(r[2])}`))
  },
  // 数列の定理「有界な単調増加数列は収束する」
  (q, s) => {
    const r = /^((?:(?:上に|下に)?有界(?:な|で)|(?:広義|狭義)?単調(?:な|増加(?:な|で)?|減少(?:な|で)?)?|収束する|発散する)+)(?:実)?数列は、?(?:必ず|すべて)?(収束する|有界(?:である)?|発散する|収束しない|単調(?:増加|減少)(?:である)?)$/.exec(s)
    if (!r) return null
    const a = '\\{a_n\\}\\text{ は'
    const words = r[1].match(/(?:上に|下に)?有界|(?:広義|狭義)?単調(?:増加|減少)?|収束する|発散する/g)!
    const no = /ない$/.test(r[2])
    const end = m(`${a}${r[2].replace(/である$/, '').replace('しない', 'する')}}`)
    const then = (w: string[]): F => imp(and(...w.map((x) => m(`${a}${x}}`))), no ? not(end) : end)
    // 「単調」は、増加と減少のどちらでも
    return words.includes('単調') ? and(then(words.map((w) => (w === '単調' ? '単調増加' : w))), then(words.map((w) => (w === '単調' ? '単調減少' : w)))) : then(words)
  },
  (q, s) => {
    const r = re(`(${X})(?:は|が)位数(${X})の((?:有限|巡回|アーベル|可換)?群)(?:である|です)?`).exec(s)
    return r && and(say(`${q.at(r[1])}\\text{ は${r[3]}}`), m(`\\left|${q.at(r[1])}\\right|=${q.at(r[2])}`))
  },
  // グラフ・直線が点を通る
  (q, s) => {
    const r = re(`(?:関数|直線|曲線|放物線|円)?(${X})(?:のグラフ)?(?:は|が)(?:点(${X})|(原点))を(通る|通らない)`).exec(s)
    const t = r && q.at(r[1])
    const at = r && (r[3] ? ['0', '0'] : items(/^\s*(?:\\left)?\(([\s\S]*?)(?:\\right)?\)\s*$/.exec(q.at(r[2]))?.[1] ?? ''))
    if (!r || !t || !at || at.length !== 2 || !relation(t) || letters(t).some((v) => !/^[xy]$/.test(v))) return null
    const f = put(m(t), 'x', at[0])
    const g = f && put(f, 'y', at[1])
    return g && (r[4] === '通る' ? g : not(g))
  },
  // 同型・正規部分群
  (q, s) => {
    const r = re(`(${X})(?:は|が|と)(${X})(?:に|と|は)同型(である|です|でない|ではない)?`).exec(s)
    const c = r && m(`${q.at(r[1])}\\cong ${q.at(r[2])}`)
    return c && (/ない$/.test(r![3] ?? '') ? not(c) : c)
  },
  (q, s) => {
    const r = re(`(${X})(?:は|が)(?:群)?(${X})の正規部分群(である|です|でない|ではない)?`).exec(s)
    const c = r && m(`${q.at(r[1])}\\trianglelefteq ${q.at(r[2])}`)
    return c && (/ない$/.test(r![3] ?? '') ? not(c) : c)
  },
  // 直線が円に接する・交わる・交わらない（直線の式を入れた 2 次方程式の解の個数）
  (q, s) => {
    // x 軸は y=0
    s = s.replace(new RegExp(`(${X})軸`, 'g'), (all, c: string) => (q.at(c).trim() === 'x' ? `直線${q.put('y=0')}` : all))
    const r = re(`(直線|円|楕円|放物線)?(${X})(?:は|が|と)、?(直線|円|楕円|放物線)?(${X})(?:に|と|は|が)(?:(?:異なる|相異なる)?(${X})(?:点|つの点)で)?(接する|接しない|交わる|交わらない|共有点を(?:もつ|もたない))`).exec(s)
    if (!r || !/円|放物線/.test(`${r[1]}${r[3]}`)) return null
    const line = [r[2], r[4]].map((c) => /^\s*y\s*=\s*([^=]+)$/.exec(q.at(c))).findIndex((y, k) => y !== null && !/\^|円|放物線/.test(y[1] + ((k ? r[3] : r[1]) ?? '')))
    if (line < 0) return null
    const y = /^\s*y\s*=\s*([^=]+)$/.exec(q.at(line ? r[4] : r[2]))!
    const c = q.at(line ? r[2] : r[4])
    // 2 次の曲線だけ
    if (!/=/.test(c) || /\\/.test(c.replace(/\\(?:frac|sqrt|left|right)/g, '')) || !/y/.test(c) || /\^\s*\{?\s*(?:[3-9]|\d\d|[a-z])/.test(c)) return null
    const size = (sign: string) => m(`\\left|\\{x\\in\\mathbb R\\mid ${c.replace(/y/g, `\\left(${y[1]}\\right)`)}\\}\\right|${sign}`)
    if (r[5]) return r[6] === '交わる' ? size(`=${q.at(r[5])}`) : null
    return { 接する: size('=1'), 接しない: size('\\ne1'), 交わる: size('\\ge1'), 交わらない: size('=0'), 共有点をもつ: size('\\ge1'), 共有点をもたない: size('=0') }[r[6]] ?? null
  },
  // 2 つの円
  (q, s) => {
    const r = re(`(?:${X}つの)?円(${X})と(?:円)?(${X})は(外接|内接)(する|しない)`).exec(s)
    const [a, b] = r ? [circle(q.at(r[1])), circle(q.at(r[2]))] : [null, null]
    if (!r || !a || !b) return null
    const far = `\\sqrt{\\left(${a.x}-\\left(${b.x}\\right)\\right)^2+\\left(${a.y}-\\left(${b.y}\\right)\\right)^2}`
    const c = m(r[3] === '外接' ? `${far}=\\sqrt{${a.r}}+\\sqrt{${b.r}}` : `${far}=\\left|\\sqrt{${a.r}}-\\sqrt{${b.r}}\\right|`)
    return r[4] === 'しない' ? not(c) : c
  },
  // 関係「a≡b (mod 5)」の反射・対称・推移
  (q, s) => {
    const r = re(`(?:二項)?関係(${X})は、?(同値関係|反射的|対称的|推移的)(である|です|でない|ではない)?`).exec(s)
    const t = r && q.at(r[1])
    const v = t ? letters(t) : []
    if (!r || !t || !relation(t) || v.length !== 2 || !v.every((x) => /^[a-z]$/.test(x))) return null
    const dom = /\\equiv|\\mid|\\pmod/.test(t) ? '\\mathbb Z' : '\\mathbb R'
    const put = (a: string, b: string) => t.replace(/\\[A-Za-z]+|[a-z]/g, (w) => (w === v[0] ? a : w === v[1] ? b : w))
    for (const x of ['a', 'b', 'c']) q.env.types.set(x, dom)
    const parts: Record<string, F> = { 反射的: m(put('a', 'a')), 対称的: imp(m(put('a', 'b')), m(put('b', 'a'))), 推移的: imp(and(m(put('a', 'b')), m(put('b', 'c'))), m(put('a', 'c'))) }
    const c = r[2] === '同値関係' ? and(...Object.values(parts).map((f) => q.closed(f, ''))) : q.closed(parts[r[2]], '')
    return /ない$/.test(r[3] ?? '') ? not(c) : c
  },
  // 部分集合の個数・素数が無限にあること
  (q, s) => {
    const r = re(`(?:有限)?(?:集合)?(${X})の部分集合(?:の個数)?は(?:全部で|ちょうど)?(${X})個(?:ある|である|存在する)?`).exec(s)
    return r ? m(`\\left|\\mathcal P(${q.at(r[1])})\\right|=${q.at(r[2])}`) : null
  },
  (_, s) => {
    const set = say('\\{p\\in\\mathbb N\\mid p\\text{ は素数}\\}\\text{ は無限集合}')
    if (/^素数は、?無限(?:に(?:多く)?|個)(?:存在する|ある)$/.test(s)) return set
    return /^素数は、?有限個(?:しか(?:存在しない|ない)|である|だけ(?:存在する|ある))$/.test(s) ? not(set) : null
  },
  // 「n の正の約数の個数」「a と b の最大公約数」などの数を主語にした文
  (q, s) => {
    const r = re(`(.+?)(?:は|が)(.+)`).exec(s)
    const t = r && term(q, r[1])
    // 階数・行列式は、計算エンジンが言葉のまま読む
    return t && (/sigma|lcm|^\\left\|/.test(t) || q.inner) ? said(q, q.put(t), r![2]) : null
  },
]

/** 言葉で書いた数 */
function term(q: Reader, t: string): string | null {
  const forms: [string, (a: string, b: string) => string | null][] = [
    [`(${X})の(?:正の)?約数の(?:個数|数)`, (a) => (q.integer(a, m('')), `\\sigma_0(${a})`)],
    [`(${X})の(?:正の)?約数の(?:総和|和)`, (a) => (q.integer(a, m('')), `\\sigma_1(${a})`)],
    [`(${X})と(${X})の最大公約数`, (a, b) => (q.integer(`${a},${b}`, m('')), `\\gcd(${a},${b})`)],
    [`(${X})と(${X})の最小公倍数`, (a, b) => (q.integer(`${a},${b}`, m('')), `\\operatorname{lcm}(${a},${b})`)],
    [`(${X})と(${X})の和`, (a, b) => `${a}+${wrap(b)}`],
    [`(${X})と(${X})の積`, (a, b) => `${wrap(a)}\\cdot ${wrap(b)}`],
    [`(${X})と(${X})の差`, (a, b) => `${a}-${wrap(b)}`],
    [`(${X})の(?:平方|${X}乗)`, () => null],
    [`(?:群)?(${X})の位数`, (a) => (/^\s*(?:[A-Z]_|\\mathbb|\(|\\left\()/.test(a) ? `\\left|${a}\\right|` : null)],
    [`(?:集合)?(${X})の(?:要素|元)の(?:個数|数)`, (a) => `\\left|${a}\\right|`],
    [`(${X})の逆数`, (a) => `\\frac{1}{${a}}`],
    [`(${X})の絶対値`, (a) => `\\left|${a}\\right|`],
    [`(${X})の平方根`, (a) => `\\sqrt{${a}}`],
    [`(?:行列)?(${X})の行列式`, (a) => `\\det(${a})`],
    [`(?:行列)?(${X})の(?:階数|ランク)`, (a) => `\\operatorname{rank}(${a})`],
    [`(?:行列)?(${X})の(?:跡|トレース)`, (a) => `\\operatorname{tr}(${a})`],
  ]
  for (const [f, make] of forms) {
    const r = re(f).exec(t)
    if (!r) continue
    const v = r.slice(1).map((c) => q.at(c))
    return v.some(relation) ? null : make(v[0], v[1])
  }
  const power = re(`(${X})の(${X})乗`).exec(t)
  return power ? `${wrap(q.at(power[1]))}^{${q.at(power[2])}}` : null
}

/** 述語の前の「x=0 で」 */
const PLACE = new RegExp(`^(?:${X}(?:で|において|上で|上|の範囲で|全体で))`)
const AT_A_PLACE = /^(?:連続|微分可能|正則|極|最大|最小|不連続|有界|単調|狭義|既約|可約|一様連続|積分可能|極限|凸|下に凸|上に凸)/

/** つないだ文。右に主語が無ければ、左の主語で */
function joined(q: Reader, s: string, by: RegExp, join: (...f: F[]) => F): F | null {
  for (const [a, b] of splits(s, by)) {
    const f = q.attempt(() => {
      const left = q.claim(a)
      if (!left) return null
      const subject = /^(.+?)(?:は|が|も)(.+)$/.exec(a)
      const formula = re(`(${X})(?:である|が成り立つ|となる)?`).exec(b)
      // 右の主語を補う（述語だけの「微分可能でない」）
      if (subject && !(formula && relation(q.at(formula[1])))) {
        const place = PLACE.exec(subject[2])?.[0] ?? ''
        if (/^(?:固有値|階数|行列式|最大値|最小値|位数|極限|和)は/.test(b)) {
          const own = q.attempt(() => q.claim(`${subject[1]}の${b}`))
          if (own) return join(left, own)
        }
        const own = PLACE.test(b)
        const carried = !own && place && AT_A_PLACE.test(b) ? place + b : b
        const right = q.attempt(() => (/^[^はがも]*$/.test(b) || !new RegExp(`${X}(?:は|が|も)`).test(b) ? q.claim(`${subject[1]}は${carried}`) : null))
        if (right) return join(left, right)
      }
      const right = q.claim(b)
      return right && join(left, right)
    })
    if (f) return f
  }
  return null
}

/** 主語の前の種類の言葉 */
const LABEL = new RegExp(`^(?:${X}(?:つ|個)の(?:整数|自然数|実数|有理数|数)|連続する${X}つの(?:整数|自然数)の(?:積|和)|(?:実|複素|有理)?関数|写像|(?:${X}次)?(?:の)?(?:実)?(?:正方)?行列|集合|(?:実|等比|等差)?数列|(?:無限)?級数|広義積分|定積分|積分|(?:開|閉|半開)?区間|(?:列)?ベクトル|群|環|整数環|剰余環|(?:整数係数)?多項式|(?:${X}次)?対称群|極限値?|値|数|事象)(?=${X})`)

/** 「主語は述語」1 つ */
function atom(q: Reader, s: string): F | null {
  const bare = LABEL.exec(s)
  if (bare) {
    const f = q.attempt(() => atom(q, s.slice(bare[0].length)))
    if (f) {
      q.labelled = true
      if (bare[0].startsWith('連続')) q.env.made = true
      return f
    }
  }
  for (const special of SPECIAL) {
    const f = q.attempt(() => special(q, s))
    if (f) {
      q.env.made = true
      return f
    }
  }
  // 式 1 つの文
  let r = re(`(${X})(?:が成り立つ|が成立する|を満たす|をみたす|である|となる|だ|です|が成り立たない|が成立しない|でない|ではない)?`).exec(s)
  if (r && relation(q.at(r[1]))) {
    const f = q.relations(q.at(r[1]))
    return f && /ない$/.test(s) ? not(f) : f
  }
  // 「実数 x が x>0 を満たす」
  const label = re(`(${TYPE})(${X}(?:(?:と|、)${X})*)((?:は|が|も).+)`).exec(s)
  if (label) {
    const cs = [...label[2]].filter((c) => new RegExp(X).test(c))
    return cs.every((c) => q.declare(label[1], c)) ? q.claim(label[2] + label[3]) : null
  }
  // 「A の固有値は 2 と 3」は、計算エンジンが言葉のまま読む
  const values = re(`(${X})の固有値は(${X}(?:と${X})*)(?:である|です)?`).exec(s)
  if (values && q.inner) return say(`${q.at(values[1])}\\text{ の固有値は }${[...values[2]].map((c) => (c === 'と' ? '\\text{ と }' : q.at(c))).join('')}`)
  // 「a も b も 3 の倍数でない」
  const each = re(`(${X}(?:も${X})+)も(.+)`).exec(s)
  if (each) return said(q, each[1].replace(/も/g, 'と'), each[2])
  for (const [who, pred] of splits(s, /(?:は|が|も)、?/g)) {
    const f = q.attempt(() => {
      // 「f は x=0 で f'(0)=0」
      const own = re(`${PLACE.source.slice(1)}(${X})(?:である|となる|を満たす)?`).exec(pred)
      if (own && relation(q.at(own[1])) && re(X).test(who)) {
        functionOf(q, q.at(who))
        return q.relations(q.at(own[1]))
      }
      return said(q, who, pred)
    })
    if (f) return f
  }
  return null
}

function said(q: Reader, who: string, pred: string): F | null {
  // 主語の並び
  let list: string[] | null = null
  let way = ''
  let word = pred
  const subjects = (t: string): string[] | null => {
    const r = re(`${X}(?:(?:と|、|または|および)${X})*`).exec(t)
    if (!r) return null
    return [...t].filter((c) => new RegExp(X).test(c)).flatMap((c) => items(q.at(c)))
  }
  const some = re(`(.+?)の?(?:うち)?(?:の)?、?(少なくとも|いずれか|どちらか|ちょうど|高々)(一方|片方|一つ|${X}つ|)?`).exec(who)
  if (some) {
    list = subjects(some[1].replace(/のうち$/, ''))
    const n = some[3] ? [...some[3]].find((c) => new RegExp(X).test(c)) : undefined
    way = `${some[2]}:${n ? q.at(n) : 1}`
  } else {
    const every = /^(ともに|いずれも|すべて|どれも|どちらも|全て|みな)(.+)$/.exec(pred)
    const head = /^(.+?)の?(どちらも|いずれも|すべて|両方|いずれ)$/.exec(who)
    list = subjects(head ? head[1] : who)
    if (every) word = every[2]
    // 「ともに〜でない」「すべて〜でない」は、どれも〜でない・どれかが〜でない、のどちらにも読める
    if ((every && /^(?:ともに|すべて|全て|みな)$/.test(every[1]) || head && /^(?:すべて|両方)$/.test(head[2])) && list && list.length > 1 && /ない$|ません$/.test(word)) return null
  }
  if (!list || !list.length) return null
  // 互いに素
  if (/^互いに素/.test(word) && list.length === 2 && !way) {
    if (list.some((x) => /^[A-Z]/.test(x) || /\\\{/.test(x))) return null
    q.integer(list.join(','), m(''))
    const r = /^互いに素(である|です|でない|ではない)?$/.exec(word)
    return r ? m(`\\gcd(${list[0]},${list[1]})${r[1]?.endsWith('ない') ? '\\ne ' : '='}1`) : null
  }
  if (/^(?:互いに)?(?:独立|排反)(?:な事象)?(?:である|です|でない|ではない)?$/.test(word) && list.length === 2 && !way && list.every((x) => /^[A-Z](?:_\w)?$/.test(x))) {
    const [a, b] = list
    const f: F = /独立/.test(word)
      ? { k: 'try', of: [say(`${a}\\text{ と }${b}\\text{ は独立}`), m(`P(${a}\\cap ${b})=P(${a})P(${b})`)] }
      : { k: 'try', of: [say(`${a}\\text{ と }${b}\\text{ は互いに排反}`), m(`0=P(${a}\\cap ${b})`)] }
    return /ない$/.test(word) ? not(f) : f
  }
  const many = /^(有界|連続|微分可能|単調増加|単調減少)な(.*(?:関数|数列|写像))(である|です)?$/.exec(word)
  if (many && !way && list.length === 1) {
    const [a, b] = [spoken(q, list[0], many[1]), spoken(q, list[0], many[2])]
    return a && b && and(a, b)
  }
  const apart = /^(?:相)?異なる(.+)$/.exec(word)
  if (apart && !way && list.length > 1) {
    const each = list.map((x) => q.predicate(x, apart[1]))
    const pairs = list.flatMap((x, k) => list!.slice(k + 1).map((y) => m(`${x}\\ne ${y}`)))
    return each.includes(null) || /ない$/.test(word) ? null : and(...(each as F[]), ...pairs)
  }
  // 2 つのものの関係「a と b は直交する」は、並べたまま
  if (!way && list.length > 1 && /^(?:互いに)?(?:直交|平行|垂直|一次|線[形型]|相似|可換|合同|同型|基底)(?!行列|群|関数|変換)/.test(word) && !/または/.test(who)) return spoken(q, list.join(','), word)
  // 逆行列をもつ: 決まった行列についてだけ（決まっていない A の条件の行を、どの A でもと読まない）
  if (/^逆行列(?:をもつ|をもたない|が存在する|が存在しない)$/.test(word) && list.length === 1 && !way && q.depth <= 1) {
    const f = q.predicate(list[0], word)
    return f && { k: 'try', of: [{ k: 'known', of: f }] }
  }
  const one = (x: string): F | null => q.predicate(x, word) ?? spoken(q, x, word)
  if (way) {
    const all = list.map(one)
    if (all.includes(null)) return null
    const f = all as F[]
    const [kind, n] = [way.split(':')[0], Number(way.split(':')[1])]
    if (kind === '少なくとも' || kind === 'いずれか' || kind === 'どちらか') return n === 1 ? or(...f) : or(...choose(f, n).map((v) => and(...v)))
    if (kind === 'ちょうど') return n < f.length ? and(or(...choose(f, n).map((v) => and(...v))), not(or(...choose(f, n + 1).map((v) => and(...v))))) : n === f.length ? and(...f) : null
    if (kind === '高々') return n < f.length ? not(or(...choose(f, n + 1).map((v) => and(...v)))) : null
    return null
  }
  if (/または/.test(who)) {
    const all = list.map(one)
    return all.includes(null) ? null : or(...(all as F[]))
  }
  const all = list.map(one)
  return all.includes(null) ? null : and(...(all as F[]))
}

function choose(f: F[], n: number): F[][] {
  if (n === 0) return [[]]
  return f.flatMap((x, k) => choose(f.slice(k + 1), n - 1).map((v) => [x, ...v]))
}

/** 計算エンジン（`property_words.rs` など）が読む述語の言葉。ここに無い言葉が残る述語は、直さない */
const KNOWN = [
  '(?:一様|絶対|右|左)?連続(?:関数)?', '不連続', '(?:全)?微分可能(?:な関数)?', '積分可能', '極(?:大|小)(?:値)?', '極値', '最(?:大|小)(?:値)?', '変曲点', '(?:狭義)?単調(?:に)?(?:増加|減少)(?:関数|数列)?', '(?:上に|下に)?有界(?:な関数|数列)?', '(?:上|下)に凸(?:な関数)?',
  '(?:偶|奇|周期|定数|調和|正則|整)関数', '(?:全単|単|全)射', '正則(?:行列)?', '可逆(?:行列)?', '(?:対称|交代|歪対称|直交|ユニタリ|エルミート|正規|対角|上三角|下三角|単位|冪等|冪零|べき等|べき零|巡回|正方)(?:行列|群)?', '(?:半)?(?:正|負)定値(?:行列)?', '不定値', '対角化可能(?:な行列)?',
  '一次(?:独立|従属)', '線形(?:独立|従属|写像)', '線型(?:独立|従属|写像)', '直交する', '平行', '垂直', '相似', '可換', '合同', '基底', '部分空間', '固有値', '固有ベクトル',
  '(?:開|閉|有限|無限|可算|非可算|可算無限|空|凸|稠密)集合', '稠密', 'コンパクト(?:集合)?', '連結(?:集合)?', '弧状連結', '完備', '(?:真)?部分集合', '要素', '元', '内点', '境界点', '集積点', '孤立点', '等しい',
  '(?:アーベル|可換|巡回|有限|無限|単純|可解)?群', '(?:可換|整域|単位的)?環', '(?:有限|代数閉)?体', '整域', '(?:極大|素|単項|両側)?イデアル', '(?:正規)?部分群', '部分環', '部分体', '同型', '準同型(?:写像)?', '既約(?:多項式)?', '可約', '同値関係', '(?:全|半)?順序(?:関係)?', '反射的', '対称的', '推移的', '反対称的',
  '独立', '排反', '互いに', '(?:絶対|条件|一様)?収束(?:する)?', '発散(?:する)?', '解', '代数的数', '超越数', '完全数', '平方数', '約数', '倍数', '外接する', '内接する', '接する', '交わる', '根', '原始根', '位の極', '(?:除去可能|真性)特異点', '極', 'をもつ', 'をとる', '成り立つ',
]
const GLUE = ['複素平面', 'で', 'に', 'の', 'と', 'を', 'は', 'において', 'における', '上', '全体', '範囲', '点', '値', '、', 'から', 'への', 'な', 'に関して', '曲線', '関数', '行列', '集合', '群', '体', '微分方程式', '方程式', '円', '直線', 'ベクトル']
const SAID = new RegExp(`^(?:${X}|${[...KNOWN, ...GLUE].join('|')})+$`)

/** 述語を、言葉と式の並びの LaTeX に */
function written(q: Reader, t: string): string {
  return t.replace(new RegExp(`(${X})|([^${X.slice(1, -1)}]+)`, 'g'), (_, x: string | undefined, w: string) => (x ? q.at(x) : `\\text{ ${w} }`))
}

/** `x\\ge0`・`0<x<1` の、区間の書き方 */
function interval(t: string): string | null {
  const le = String.raw`(<|\\leq?(?![A-Za-z])|\\leqq(?![A-Za-z]))`
  const both = new RegExp(String.raw`^\s*([^<>\\]+?)\s*${le}\s*[a-z]\s*${le}\s*([^<>\\]+?)\s*$`).exec(t)
  if (both) return `${both[2] === '<' ? '(' : '['}${both[1]},${both[4]}${both[3] === '<' ? ')' : ']'}`
  const one = /^\s*[a-z]\s*(<|>|\\leq?q?(?![A-Za-z])|\\geq?q?(?![A-Za-z]))\s*([^<>\\]+?)\s*$/.exec(t)
  if (!one) return null
  return /^(?:>|\\g)/.test(one[1]) ? `${one[1] === '>' ? '(' : '['}${one[2]},\\infty)` : `(-\\infty,${one[2]}${one[1] === '<' ? ')' : ']'}`
}

/** 値を決めていない関数 f・g・g∘f・fg の性質の、定義の式（「ならば」でつないだ文の中で使う） */
function definition(who: string, word: string): string | undefined {
  const name = who.replace(/\s+/g, '')
  const composed = /^([fgh])\\circ([fgh])$/.exec(name)
  const at = (x: string): string | null => {
    if (composed) return `${composed[1]}(${composed[2]}(${x}))`
    return /^[fgh]{1,2}$/.test(name) ? [...name].map((c) => `${c}(${x})`).join('') : null
  }
  if (at('x') === null) return undefined
  if (word === '偶関数') return `\\forall x\\in\\mathbb R\\ ${at('-x')}=${at('x')}`
  if (word === '奇関数') return `\\forall x\\in\\mathbb R\\ ${at('-x')}=-${at('x')}`
  if (word === '単射') return `\\forall x,y\\in\\mathbb R\\ (${at('x')}=${at('y')}\\Rightarrow x=y)`
  return undefined
}

/** 計算エンジンが言葉のまま読む述語。主語の定義 `f(x)=…` は、上の行に分ける */
function spoken(q: Reader, subject: string, pred: string): F | null {
  let word = pred.replace(/^、+|[、。]+$/g, '').replace(/(?:という)?こと$/, '').replace(/(?:である|です|だ|となる|と言える)$/, '')
  let no = false
  const undo: [RegExp, string][] = [[/(?:では|で|とは|に)(?:ない|ありません|ならない)$/, ''], [/(?:もた|持た)ない$/, 'をもつ'], [/(?:とら|取ら)ない$/, 'とる'], [/しない$/, 'する'], [/交わらない$/, '交わる']]
  for (const [re, put] of undo) {
    if (!re.test(word)) continue
    word = word.replace(re, put).replace(/をを/, 'を')
    no = true
    break
  }
  const ranged = re(`(${X})の範囲(?:で|において)(.+)`).exec(word)
  const span = ranged && interval(q.at(ranged[1]))
  if (span) word = `${q.put(span)}で${ranged[2]}`
  if (!SAID.test(word) || re(`${X}+`).test(word)) return null
  let who = subject
  const head = /^\s*([A-Za-z]|\\[a-z]+)\s*(?:\\left)?\(\s*([a-z](?:\s*,\s*[a-z])*)\s*(?:\\right)?\)\s*=(?!=)([\s\S]+)$/.exec(subject)
  if (head) {
    if (relation(head[3])) return null
    if (!q.env.defs.includes(subject)) q.env.defs.push(subject)
    who = head[1]
  } else if (relation(subject)) return null
  // 複素関数の正則（行列の正則と読まれないように）
  if (/^(?:ℂ|複素平面)?(?:全体で|上で)?正則(?:関数)?$/.test(word.replace(new RegExp(`^${X}`), (c) => (/^\\mathbb\s*\{?C\}?$/.test(q.at(c).trim()) ? 'ℂ' : c))) && /^[a-z]$/.test(who)) {
    // ℂ の全体: 値の無い点のある式（分数・対数・根号）は、ここでは決めない
    const body = /=([\s\S]+)$/.exec(q.env.defs.find((d) => d.trim().startsWith(who)) ?? '')?.[1]
    if (word.startsWith('正則') || (body && !/\\(?:frac|log|ln|sqrt|tan|cot|sec|csc|arc)|\/|\^\s*\{?\s*-/.test(body))) return no ? not(say(`${who}\\text{ は正則関数}`)) : say(`${who}\\text{ は正則関数}`)
    return null
  }
  const f = say(`${who}${written(q, `は${word}`)}`, definition(who, word))
  return no ? not(f) : f
}

/** 画面に出す、短い書き方 */
function plain(t: string): string {
  const up: Record<string, string> = { 0: '⁰', 1: '¹', 2: '²', 3: '³', 4: '⁴', 5: '⁵', 6: '⁶', 7: '⁷', 8: '⁸', 9: '⁹', n: 'ⁿ' }
  const signs: Record<string, string> = {
    Rightarrow: ' ⇒ ', Leftrightarrow: ' ⇔ ', land: ' かつ ', lor: ' または ', lnot: '¬', forall: '∀', exists: '∃', in: ' ∈ ', notin: ' ∉ ', ne: ' ≠ ', neq: ' ≠ ', le: ' ≦ ', leq: ' ≦ ', ge: ' ≧ ', geq: ' ≧ ', lt: ' < ', gt: ' > ',
    mid: '∣', nmid: '∤', cdot: '·', times: '×', infty: '∞', pi: 'π', cap: '∩', cup: '∪', subset: ' ⊂ ', subseteq: ' ⊆ ', to: '→', equiv: ' ≡ ', lvert: '|', rvert: '|', lfloor: '⌊', rfloor: '⌋', left: '', right: '', int: '∫', sum: '∑', pmod: ' mod ', alpha: 'α', beta: 'β', gamma: 'γ', delta: 'δ', varepsilon: 'ε', epsilon: 'ε', theta: 'θ', lambda: 'λ', mu: 'μ', omega: 'ω', cong: ' ≅ ', circ: '∘', trianglelefteq: ' ⊴ ', lim: 'lim', log: 'log ', ln: 'ln ', det: 'det ', bar: '‾', sin: 'sin ', cos: 'cos ', tan: 'tan ', gcd: 'gcd', vec: '', prime: '′', setminus: '∖', perp: '⊥', parallel: '∥', top: 'T',
  }
  const sets: Record<string, string> = { R: 'ℝ', Q: 'ℚ', Z: 'ℤ', N: 'ℕ', C: 'ℂ' }
  let s = t.replace(/\\\{/g, '｛').replace(/\\\}/g, '｝')
  s = s.replace(/\\mathbb\s*\{?([A-Z])\}?/g, (_, c: string) => sets[c] ?? c).replace(/\\vec\s*(?:\{([a-zA-Z])\}|([a-zA-Z]))/g, '$1$2').replace(/\\mathcal\s*\{?([A-Z])\}?/g, '$1')
  s = s.replace(/\\text\s*\{([^{}]*)\}/g, '$1').replace(/\\operatorname\{isprime\}\(([^()]*)\)=1/g, '$1 は素数').replace(/\\operatorname\{isprime\}\(([^()]*)\)=0/g, '$1 は素数でない')
  s = s.replace(/\\operatorname\{mod\}\(((?:[^()]|\([^()]*\))*),2\)=1/g, '$1 は奇数').replace(/\\operatorname\{mod\}\(((?:[^()]|\([^()]*\))*),2\)=0/g, '$1 は偶数').replace(/\\(?:operatorname|mathrm)\{(\w+)\}/g, '$1')
  s = s.replace(/\\(sum|int|lim|prod)\s*_\s*(?:\{([^{}]*)\}|(\w))(?:\s*\^\s*(?:\{([^{}]*)\}|(\\infty|\w)))?/g, (_, w: string, a: string, b: string, c: string, d: string) => `\\${w}[${a ?? b}${c ?? d ? `, ${c ?? d}` : ''}] `)
  s = s.replace(/\^\s*(?:\{([0-9n])\}|([0-9n]))(?![0-9])/g, (_, c: string, d: string) => up[c ?? d])
  for (let k = 0; k < 4; k++) s = s.replace(/\\[dt]?frac\s*(?:\{([^{}]*)\}|(\w))\s*(?:\{([^{}]*)\}|(\w|\\pi))/g, (_, a: string, b: string, c: string, d: string) => `${side(a ?? b)}/${side(c ?? d)}`).replace(/\\sqrt\s*(?:\{([^{}]*)\}|(\w))/g, (_, a: string, b: string) => `√${side(a ?? b)}`)
  s = s.replace(/\\([A-Za-z]+)/g, (_, w: string) => signs[w] ?? ` ${w} `).replace(/\\([,;:! ])/g, ' ').replace(/\\/g, '')
  return s.replace(/[{}]/g, '').replace(/｛/g, '{').replace(/｝/g, '}').replace(/\s+/g, ' ').replace(/([（(|]) /g, '$1').replace(/ ([)）])/g, '$1').replace(/∣ /g, '∣').trim()
}
const side = (t: string) => (/^[\w√π²³ⁿ]*$/.test(t) ? t : `(${t})`)

/** 計算エンジンに渡す文の印（`core/src/worded.rs`） */
export const WORDED = '@worded'

/** `@worded…` の行の、今までの変換の文（無ければ、葉の文）。ほかの行は、そのまま。上の行とのつながりを見るのに使う */
export function withoutWords(text: string): string {
  if (!text.startsWith(WORDED)) return text
  const old = /^@worded⟪([^⟪⟫]*)⟫/.exec(text)?.[1] ?? ''
  return old !== '' ? old : [...text.matchAll(/L⟪[^␟]*␟([^␟]*)␟/g)].map((m) => m[1]).join('∧')
}

/** 木を、計算エンジンの読む文に。葉は「閉じる文字 ␟ 文 ␟ 見せる文」 */
function tree(q: Reader, f: F, convert: (latex: string) => string): string | null {
  const node = (k: string, v: F[]) => gather(k, v.map((x) => tree(q, x, convert)))
  switch (f.k) {
    case 'and':
      return node('A', f.of)
    case 'only':
      return node('W', [f.strict, f.loose])
    case 'try':
      return node('T', f.of)
    case 'enough':
      return node('X', f.of)
    case 'known':
      // 逆の逆（M は、文字に全部値があるときだけの否定）
      return gather('N', [gather('M', [leaf(q, f.of, false, convert)])])
    case 'closed':
      // 「f は x=0 で微分可能でない」は、部分の答えから
      if (f.label === '' && !free(f.of).length && (f.of.k === 'and' || (f.of.k === 'not' && f.of.of.k !== 'm'))) return tree(q, f.of, convert)
      // 文字を動かして読むのは、必要条件・同値・逆の文だけ（「『A は正則』は成り立たない」の A は、上の行の A）
      return leaves(q, f.of, f.label !== '', convert)
    case 'not':
      // 否定だけの言葉の文は、「〜である」の答えを逆にする
      if (hasClosed(f.of) || f.of.k === 'say' || (f.of.k === 'and' && free(f.of).length === 0)) return node('N', [f.of])
      break
    case 'or':
      if (hasClosed(f)) return free(f).length ? null : node('O', f.of)
      break
    case 'imp':
    case 'iff':
      if (hasClosed(f)) return free(f).length ? null : node(f.k === 'imp' ? 'I' : 'E', [f.a, f.b])
      break
    case 'all':
    case 'ex':
    case 'ex1':
      if (hasClosed(f)) return null
  }
  const c = q.closed(f, '')
  if (c.k !== 'closed') return null
  const out = leaves(q, c.of, false, convert)
  return f.k === 'not' && c.of === f && f.of.k === 'm' ? gather('T', [out, gather('M', [leaf(q, f.of, false, convert)])]) : out
}

function gather(k: string, v: (string | null)[]): string | null {
  return v.includes(null) ? null : `${k}⟪${v.join('')}⟫`
}

const IRRATIONAL = /\\notin\s*\\mathbb\s*\{?Q/
const RATIONAL = /\\(?:not)?in\s*\\mathbb\s*\{?Q/

/** 文字 `v` に値を入れた文（中で同じ文字を束縛していれば null） */
function put(f: F, v: string, value: string): F | null {
  const go = (g: F) => put(g, v, value)
  switch (f.k) {
    case 'm':
      return m(f.tex.replace(/\\[A-Za-z]+(?:\{[A-Za-z]+\})?|[a-z](?:_\w)?/g, (w) => (w === v ? `\\left(${value}\\right)` : w)), f.over)
    case 'and':
    case 'or': {
      const of = f.of.map(go)
      return of.includes(null) ? null : { k: f.k, of: of as F[] }
    }
    case 'not': {
      const of = go(f.of)
      return of && not(of)
    }
    case 'imp':
    case 'iff': {
      const [a, b] = [go(f.a), go(f.b)]
      return a && b && { k: f.k, a, b }
    }
    default:
      return null
  }
}

/** 閉じた文 1 つを、計算エンジンの答えられる書き方の候補に */
function leaves(q: Reader, f: F, varies: boolean, convert: (latex: string) => string): string | null {
  const first = leaf(q, f, varies, convert)
  if (first === null) return null
  const more: (string | null)[] = []
  let body = f
  const over: { v: string; dom: string }[] = free(f).map((v) => ({ v, dom: q.env.types.get(v) ?? '\\mathbb R' }))
  const some = body.k === 'ex'
  while (body.k === (some ? 'ex' : 'all')) {
    const g = body as Extract<F, { k: 'all' | 'ex' | 'ex1' }>
    g.vars.forEach((v) => over.push({ v, dom: g.dom }))
    body = g.cond === null ? g.of : some ? and(g.cond, g.of) : imp(g.cond, g.of)
  }
  const around = (g: F): F => over.reduceRight<F>((of, { v, dom }) => (free(of).includes(v) ? { k: 'all', vars: [v], dom, cond: null, of } : of), g)
  const inner = body.k === 'imp' && body.b.k === 'iff' ? body.b : body
  if (!some && inner.k === 'iff') {
    const from = (g: F) => around(inner === body ? g : imp((body as { a: F }).a, g))
    more.push(gather('A', [from(imp(inner.a, inner.b)), from(imp(inner.b, inner.a))].map((g) => leaves(q, g, false, convert))))
  }
  if (!some && body.k === 'imp' && body.a.k === 'ex' && body.a.of.k === 'm' && !body.a.cond) {
    const is = /^([a-z])=([^=<>]+)$/.exec(body.a.of.tex)
    const then = is && free(body.b).includes(is[1]) ? put(body.b, is[1], is[2]) : null
    const known = is && q.env.types.get(is[1])
    // n が自然数なら、0 の平方は入らない
    if (then && known && body.a.vars.length === 1) more.push(leaf(q, around({ k: 'all', vars: body.a.vars, dom: known, cond: null, of: then }), false, convert))
  }
  const identity = /^\\forall x\\in\\mathbb R\\ /
  const bareOf = (g: F): F | null => {
    if (g.k === 'say') return g.alt && identity.test(g.alt) ? m(g.alt.replace(identity, '')) : null
    if (g.k === 'm') return letters(g.tex).length ? null : g
    if (g.k !== 'and') return null
    const of = g.of.map(bareOf)
    return of.includes(null) ? null : and(...(of as F[]))
  }
  if (body.k === 'imp' && (body.a.k === 'say' || body.a.k === 'and')) {
    const [a, b] = [bareOf(body.a), bareOf(body.b)]
    const t = a && b && tex(imp(a, b))
    // 条件の等式は、計算エンジンが、どの x でもと読む
    if (t && /f|g|h/.test(t) && /x/.test(t)) more.push(`L⟪␟${convert(t).replace(/\s+/g, ' ').trim()}␟${plain(tex(body) ?? t)}⟫`)
  }
  const text = tex(body)
  // 「x が有理数ならば」は、有理数 x で
  if (text !== null && !some && body.k === 'imp') {
    const given = flat(body.a)
    const ranged = over.map(({ v, dom }) => {
      const at = given.findIndex((g) => g.k === 'm' && new RegExp(`^\\s*${v.replace('\\', '\\\\')}\\s*\\\\in\\s*\\\\mathbb\\s*\\{?[QZN]\\}?\\s*$`).test(g.tex))
      return { v, dom, at, own: at < 0 ? dom : (given[at] as { tex: string }).tex.split('\\in')[1].trim() }
    })
    if (ranged.some((r) => r.at >= 0)) {
      const rest = given.filter((_, k) => !ranged.some((r) => r.at === k))
      const inner = rest.length ? imp(and(...rest), body.b) : body.b
      more.push(leaf(q, ranged.reduceRight<F>((of, r) => (free(of).includes(r.v) ? { k: 'all', vars: [r.v], dom: r.own, cond: null, of } : of), inner), false, convert))
    }
  }
  if (text !== null && RATIONAL.test(text)) {
    // 対偶「無理数 ⇒ 無理数」は「有理数 ⇒ 有理数」
    if (!some && body.k === 'imp' && flat(body.a).length === 1 && body.b.k !== 'm') more.push(leaf(q, around(imp(opposite(body.b), opposite(body.a))), false, convert))
    if (!some && body.k === 'imp' && body.b.k === 'm' && IRRATIONAL.test(body.b.tex)) {
      const given = flat(body.a)
      const at = given.findIndex((g) => g.k === 'm' && IRRATIONAL.test(g.tex))
      const [x, y] = [at < 0 ? null : denied((given[at] as { tex: string }).tex), denied(body.b.tex)]
      if (x && y) more.push(leaf(q, around(imp(and(...given.filter((_, k) => k !== at), m(y)), m(x))), false, convert))
    }
    // 無理数を入れて調べる
    if (over.length > 0 && over.length <= 2) {
      const has = (v: string, sign: string) => flat(body.k === 'imp' ? body.a : body).some((g) => g.k === 'm' && new RegExp(`^\\s*${v}\\s*\\\\${sign}(?![a-z])`).test(g.tex))
      const values = ({ v, dom }: { v: string; dom: string }) => (has(v, 'notin') ? ['\\sqrt{2}', '-\\sqrt{2}', '\\frac{1}{\\sqrt{2}}'] : has(v, 'in') || !/R/.test(dom) ? ['0', '1'] : ['0', '1', '\\sqrt{2}'])
      let cases: (F | null)[] = [body]
      for (const o of over) cases = cases.flatMap((c) => values(o).map((x) => c && put(c, o.v, x)))
      more.push(gather(some ? 'X' : 'C', cases.map((c) => c && leaf(q, c, false, convert))))
    }
  }
  const ways = more.filter((x) => x !== null)
  return ways.length ? `T⟪${first}${ways.join('')}⟫` : first
}

/** 否定を、いちばん内側まで入れた文 */
const opposite = (f: F): F => (f.k === 'and' ? or(...f.of.map(opposite)) : f.k === 'or' ? and(...f.of.map(opposite)) : not(f))

const flat = (f: F): F[] => (f.k === 'and' ? f.of.flatMap(flat) : [f])

/** 言葉のまま読む文（f は x=a で微分可能）の中の文字。計算エンジンが、どの値でもと読む */
function spokenLetters(f: F): string[] {
  switch (f.k) {
    case 'say':
      return letters(f.tex)
    case 'and':
    case 'or':
      return f.of.flatMap(spokenLetters)
    case 'not':
      return spokenLetters(f.of)
    case 'imp':
    case 'iff':
      return [...spokenLetters(f.a), ...spokenLetters(f.b)]
    default:
      return []
  }
}

function leaf(q: Reader, f: F, varies: boolean, convert: (latex: string) => string): string | null {
  const t = f.k === 'say' ? f.tex : tex(f)
  if (t === null) return null
  // 集合の元 `x∈A` の文字は、集合の文として読む（計算エンジンが、どの元でもと読む）
  const member = /(\\[a-z]+|[a-z])\s*\\(?:not)?in\s*(?:[A-Z](?![A-Za-z])|\\left\()/.test(t) ? [...t.matchAll(/([a-z])\s*\\(?:not)?in\s*[A-Z(]/g)].map((x) => x[1]) : []
  const said = spokenLetters(f)
  const vars = free(f).filter((v) => !member.includes(v) && !said.includes(v))
  // 虚数を含む文の文字は、範囲が決まらない
  if (vars.length && /(?<![A-Za-z\\])i(?![A-Za-z])|\\(?:bar|overline)/.test(t) && vars.some((v) => !q.env.types.has(v))) return null
  const over = vars.map((v) => `${v}\\in ${q.env.types.get(v) ?? '\\mathbb R'}`)
  const of = (x: string) => convert(x).replace(/\s+/g, ' ').trim()
  const text = of(t)
  if (/[⟪⟫␟]/.test(text)) return null
  return `L⟪${varies ? '!' : ''}${over.map(of).join(';')}␟${text}␟${plain(t)}${f.k === 'say' && f.note ? `（${f.note}）` : ''}⟫`
}

/** 主張の文だけでできた、1 つの葉か */
const single = (f: F): boolean => f.k === 'm' || f.k === 'say' || (f.k === 'ex' && f.vars[0] === 'j') || (f.k === 'not' && single(f.of))

/** 「かつ」「または」「でない」だけの文か */
const open = (f: F): boolean => (f.k === 'and' || f.k === 'or' ? f.of.every(open) : f.k === 'not' ? open(f.of) : f.k === 'm')

/** 今までの読み方（quantifierWords.ts）が、言葉を 1 つも残さずに記号の文にした行か */
function symbolic(latex: string): boolean {
  const t = quantifierWords(latex)
  return t !== latex && !JA.test(t) && !/\\(?:text|textrm|textnormal|mbox)(?![A-Za-z])/.test(t) && /\\(?:forall|exists|nexists|Rightarrow|iff)(?![A-Za-z])/.test(t)
}

/** `y=…`・`f(x)=…` の左辺が、条件に出てこないか */
function drawn(t: string, given: F): boolean {
  const head = /^\s*(?:([yzwr])|([A-Za-z])\s*(?:\\left)?\([a-z\s,]*(?:\\right)?\))\s*=(?!=)/.exec(t)
  if (!head) return false
  const said = JSON.stringify(given)
  return head[1] ? !free(given).includes(head[1]) : !new RegExp(`(?<![A-Za-z\\\\])${head[2]}(?![A-Za-z])`).test(said)
}

let inside = false

/** 今までの変換の文（読めなければ空） */
function before(latex: string, convert: (latex: string) => string): string {
  try {
    const old = convert(latex).replace(/\s+/g, ' ').trim()
    return /[⟪⟫␟]/.test(old) ? '' : old
  } catch {
    return ''
  }
}

/** 名前を 2 つ以上並べて、種類だけを言う行 */
const DECLARED = /^\s*\\?[A-Za-z]+(?:\s*(?:,|\\text\s*\{\s*と\s*\})\s*\\?[A-Za-z]+)+\s*\\text\s*\{\s*は[^{}]*\}\s*$/

/**
 * 教科書の文の行を、計算エンジンの `@worded⟪今までの変換の文⟫⟪定義の行⟫木` に。文の全部が分からなければ null。
 * `convert` は今までの変換（`latexToSetText`）。葉の変換の間は、この段を通らない
 */
export function wordedText(latex: string, convert: (latex: string) => string): string | null {
  if (inside || !/\\(?:text|textrm|textnormal|mbox|mathrm)(?![A-Za-z])|[\u3040-\u30ff\u4e00-\u9fff]/.test(latex)) return null
  // 「X,Y は独立」「G,H は群」は、下の行で使う宣言（計算エンジンの declaration_rows.rs・meanings.rs が読む）
  if (DECLARED.test(latex) && !/である|です|ない|ならば|だが|かつ|または/.test(latex)) return null
  const got = symbolic(latex) ? null : segment(latex)
  if (!got) return null
  const q = new Reader(got.math)
  const f = got.ja ? q.claim(unlabelled(denials(got.s))) : english(q, got.s)
  if (f === null) return null
  // 文をつなぐ言葉のある行
  const linked = /だが|であり|(?<=ない|する)が|かつ|または/.test(got.s)
  // 「m,n は奇数」「p,q は異なる素数」は、下の行の条件。文字の残る、つないでいない文は、主張でない
  if (!q.env.made && !q.env.conds.length && !q.env.always.length && open(f) && free(f).some((v) => !linked || !/^[A-Z]$/.test(v))) return null
  // `y=x^2\text{ if }x>0`・「x>0 のとき f(x)=x^2」は、範囲の付いた図・定義
  if (f.k === 'imp' && f.b.k === 'm' && drawn(f.b.tex, f.a)) return null
  // 述語 1 つの文は、今までの読み方で真偽が決まれば、そのまま
  const alone = single(f) && !linked && !q.env.made && !q.env.defs.length && !q.env.conds.length && !q.env.always.length
  // 「\\text{…}」で書いた「A は対称行列」は、計算エンジンがそのまま読む。種類の言葉の付いた文・「である」で終わる文・群や体の否定・言葉をそのまま打った行だけを直す
  inside = true
  const old = before(latex, convert)
  // 英語の 1 文は、今までの変換に英語が残ったときだけ
  const own = alone && !got.ja ? tex(f) : null
  const left = own !== null && !JA.test(old) && before(own, convert).replace(/\s/g, '') !== old.replace(/\s/g, '')
  inside = false
  if (alone && (free(f).length || !(q.labelled || left || (f.k === 'm' && JA.test(old)) || (f.k === 'not' && /[群体環域]/.test(latex)) || (f.k === 'say' && /(?:である|です)\s*\}?[\s.。]*$/.test(latex)) || !/\\(?:text|textrm|textnormal|mbox|mathrm)(?![A-Za-z])/.test(latex)))) return null
  inside = true
  try {
    const t = tree(q, f, convert)
    if (t === null) return null
    const defs = q.env.defs.map((d) => convert(d).replace(/\s+/g, ' ').trim())
    return `${WORDED}⟪${old}⟫⟪${defs.join('␟')}⟫${alone ? `P⟪${t}⟫` : t}`
  } catch {
    return null
  } finally {
    inside = false
  }
}

/** 読んだ文の木（テスト・調べる用） */
export function wordedClaim(latex: string): F | null {
  const got = segment(latex)
  if (!got) return null
  const q = new Reader(got.math)
  return got.ja ? q.claim(unlabelled(denials(got.s))) : english(q, got.s)
}

/** 英語の述語 → 日本語の言葉 */
const ENGLISH: [RegExp, string][] = [
  [/^(?:an )?even(?: (?:number|integer))?$/, '偶数'], [/^(?:an )?odd(?: (?:number|integer))?$/, '奇数'], [/^(?:a )?prime(?: number)?$/, '素数'], [/^(?:a )?composite(?: number)?$/, '合成数'], [/^(?:a )?perfect square$/, '平方数'],
  [/^(?:an )?integer$/, '整数'], [/^(?:a )?rational(?: number)?$/, '有理数'], [/^(?:an )?irrational(?: number)?$/, '無理数'], [/^(?:a )?real(?: number)?$/, '実数'], [/^(?:a )?natural number$/, '自然数'],
  [/^(?:an )?algebraic(?: number)?$/, '代数的数'], [/^(?:a )?transcendental(?: number)?$/, '超越数'], [/^positive$/, '正'], [/^negative$/, '負'], [/^non-?negative$/, '非負'],
  [/^continuous$/, '連続'], [/^discontinuous$/, '不連続'], [/^differentiable$/, '微分可能'], [/^bounded$/, '有界'], [/^(?:monotonically |monotone )?increasing$/, '単調増加'], [/^(?:monotonically |monotone )?decreasing$/, '単調減少'], [/^(?:injective|one-to-one)$/, '単射'], [/^(?:surjective|onto)$/, '全射'], [/^bijective$/, '全単射'],
  [/^(?:an )?even function$/, '偶関数'], [/^(?:an )?odd function$/, '奇関数'], [/^periodic$/, '周期関数'], [/^convex$/, '下に凸'], [/^concave$/, '上に凸'], [/^uniformly continuous$/, '一様連続'],
  [/^(?:invertible|nonsingular|non-singular)$/, '正則'], [/^symmetric$/, '対称行列'], [/^orthogonal$/, '直交行列'], [/^positive definite$/, '正定値'], [/^diagonalizable$/, '対角化可能'],
  [/^(?:an )?open(?: set)?$/, '開集合'], [/^(?:a )?closed(?: set)?$/, '閉集合'], [/^compact$/, 'コンパクト'], [/^connected$/, '連結'], [/^countable$/, '可算集合'],
  [/^(?:an )?abelian(?: group)?$/, 'アーベル群'], [/^(?:a )?cyclic(?: group)?$/, '巡回群'], [/^(?:a )?group$/, '群'], [/^(?:a )?ring$/, '環'], [/^(?:a )?field$/, '体'], [/^linearly independent$/, '一次独立'], [/^linearly dependent$/, '一次従属'],
]
const ENGLISH_TYPES: [RegExp, string][] = [
  [/^(?:an? )?non-?negative integers?$/, '0以上の整数'], [/^(?:an? )?(?:positive integers?|natural numbers?)$/, '自然数'], [/^(?:an? )?integers?$/, '整数'], [/^(?:an? )?odd (?:integers?|numbers?)$/, '奇数'], [/^(?:an? )?even (?:integers?|numbers?)$/, '偶数'], [/^(?:an? )?(?:primes?|prime numbers?)$/, '素数'], [/^(?:an? )?odd primes?$/, '奇素数'],
  [/^(?:an? )?positive (?:real numbers?|reals?|numbers?)$/, '正の実数'], [/^(?:an? )?negative (?:real numbers?|reals?|numbers?)$/, '負の実数'], [/^(?:an? )?(?:real numbers?|reals?)$/, '実数'], [/^(?:an? )?irrational numbers?$/, '無理数'], [/^(?:an? )?(?:rational numbers?|rationals?)$/, '有理数'], [/^(?:an? )?complex numbers?$/, '複素数'], [/^$/, ''],
]

/** 英語の文 */
function english(q: Reader, text: string): F | null {
  const sentences = text.split(' . ').flatMap((s) => s.replace(/ \.$/, '').trim() || [])
  const given: F[] = []
  for (const [k, s] of sentences.entries()) {
    const last = k === sentences.length - 1
    if (!last) {
      if (!premise(q, s, given)) return null
      continue
    }
    const t = s.replace(/^then ,? ?/, '')
    // 「Let n be an integer , if …」と続けた文
    const f = said_in_english(q, t)
    return f === null ? null : given.length && !hasClosed(f) ? imp(and(...given), f) : given.length ? null : f
  }
  return null
}

function premise(q: Reader, s: string, given: F[]): boolean {
  const type = (w: string) => ENGLISH_TYPES.find(([r]) => r.test(w.trim()))?.[1]
  const be = new RegExp(`^(?:let|suppose|assume)(?: that)? (${X}(?: (?:,|and) ${X})*) (?:be|is|are) (.+?)(?: (?:with|such that|satisfying) (.+))?$`).exec(s)
  const noun = be && type(be[2])
  if (be && noun) {
    q.env.made = true
    if (![...be[1]].filter((c) => new RegExp(X).test(c)).every((c) => q.declare(noun, c))) return false
    if (!be[3]) return true
    const c = said_in_english(q, be[3])
    return c !== null && !hasClosed(c) && given.push(c) > 0
  }
  const of = /^(?:let|suppose|assume)(?: that)? (.+)$/.exec(s)
  const c = of && said_in_english(q, of[1])
  return !!c && !hasClosed(c) && given.push(c) > 0
}

function said_in_english(q: Reader, text: string): F | null {
  const s = text.trim().replace(/^,\s*|\s*,$/g, '').replace(/^the (?:number|function|set|matrix|group|ring|integer) /, '').replace(/^(?:we have|it holds that|then) /, '')
  if (s === '' || ++q.steps > 4000) return null
  const go = (t: string) => said_in_english(q, t)
  const denial = /^it is (?:not (?:true|the case)|false) that (.+)$/.exec(s)
  if (denial) {
    const f = go(denial[1])
    return f && not(q.shut(f))
  }
  const type = (w: string) => ENGLISH_TYPES.find(([r]) => r.test(w.trim()))?.[1]
  const open = (f: F | null): F | null => (f && !hasClosed(f) ? f : null)
  let r: RegExpExecArray | null
  const two = (by: string, make: (a: F, b: F) => F): F | null => {
    for (const [a, b] of splits(s, new RegExp(by, 'g'))) {
      const f = q.attempt(() => {
        const [p, t] = [open(go(a)), open(go(b))]
        return p && t && make(p, t)
      })
      if (f) return f
    }
    return null
  }
  // 量化
  if ((r = new RegExp(`^for (?:all|any|every|each) (.*?) ?(${X}(?: (?:,|and) ${X})*?) ?, (.+)$`).exec(s) ?? new RegExp(`^(?:for )?(?:all|any|every|each) ()(${X}) ,? ?(.+)$`).exec(s))) {
    const noun = type(r[1])
    const cs = [...r[2]].filter((c) => new RegExp(X).test(c))
    const f = noun === undefined ? null : q.attempt(() => {
      const b = cs.map((c) => q.bind(noun, c))
      const of = b.includes(null) ? null : open(go(r![3]))
      return of && b.reduceRight<F>((f, x) => q.quantified('all', x!, null, f), of)
    })
    if (f) return f
  }
  if ((r = new RegExp(`^(?:every|each|any|all) (.*?) ?(${X}) (?:satisf(?:y|ies)|has the property that) (.+)$`).exec(s))) {
    const noun = type(r[1])
    const b = noun === undefined ? null : q.bind(noun, r[2])
    const of = b && open(go(r[3]))
    if (b && of) return q.quantified('all', b, null, of)
  }
  if ((r = new RegExp(`^(.+?) for (?:all|any|every|each) (.*?) ?(${X})$`).exec(s))) {
    // 「there exists n such that n>x for every x」は、かかり方が 2 通りに読める
    if (/there (?:exists?|is|are)/.test(r[1])) return null
    const noun = type(r[2])
    const b = noun === undefined ? null : q.bind(noun, r[3])
    const of = b && open(go(r[1]))
    if (b && of) return q.quantified('all', b, null, of)
  }
  if ((r = new RegExp(`^there (?:exists?|is|are) (no|a unique|exactly one|an?|some)? ?(.*?) ?(${X}) (?:such that|with|satisfying|for which) (.+)$`).exec(s))) {
    const noun = type(r[2])
    const b = noun === undefined ? null : q.bind(noun, r[3])
    const of = b && open(go(r[4]))
    if (!b || !of) return null
    const f = q.quantified(/unique|one/.test(r[1] ?? '') ? 'ex1' : 'ex', b, null, of)
    return r[1] === 'no' ? not(f) : f
  }
  // 条件
  if ((r = /^(.+) is an? (necessary|sufficient)(?: and (necessary|sufficient)| but not (?:a )?(necessary|sufficient))?(?: condition)? for (.+)$/.exec(s)) && r[2] !== (r[3] ?? r[4])) {
    const [p, t] = [open(go(r[1])), open(go(r[5]))]
    if (!p || !t) return null
    const way = (w: string) => q.closed(w === 'necessary' ? imp(t, p) : imp(p, t), '')
    return and(way(r[2]), ...(r[3] ? [way(r[3])] : []), ...(r[4] ? [not(way(r[4]))] : []))
  }
  const same = two(' (?:if and only if|iff|is equivalent to) ', (a, b) => iff(a, b))
  if (same) return same
  if (s.startsWith('if ')) {
    for (const [a, b] of splits(s.slice(3), / ?, then ,? ?| then ,? ?| , /g)) {
      const f = q.attempt(() => {
        const [p, t] = [open(go(a)), open(go(b))]
        return p && t && imp(p, t)
      })
      if (f) return f
    }
    return null
  }
  const other = two(' implies (?:that )?', imp) ?? two(' only if ', imp) ?? two(' (?:if|whenever) ', (a, b) => imp(b, a)) ?? two(' or ', (a, b) => or(a, b))
  if (other) return other
  // 述語の「but not」「but」（後ろの「at x=0」は両方に）
  if ((r = new RegExp(`^(.+?) (is|are) (?:both )?(not )?(.+?) (but|and)( not)? (.+?)(?: (at|on|in) (${X}))?$`).exec(s))) {
    const [who, no1, w1, no2, w2, at, place] = [r[1], r[3], r[4], r[6], r[7], r[8], r[9]]
    const f = q.attempt(() => {
      const tail = (w: string) => (at && !(at === 'at' && /^(?:injective|surjective|bijective|one-to-one|onto|bounded|periodic|convex|(?:an )?(?:even|odd) function)$/.test(w)) ? ` ${at} ${place}` : '')
      const [a, b] = [go(`${who} is ${w1}${tail(w1)}`), go(`${who} is ${w2}${tail(w2)}`)]
      return a && b && and(no1 ? not(a) : a, no2 ? not(b) : b)
    })
    if (f) return f
  }
  const both = two(' ,? ?(?:and|but) ', (a, b) => and(a, b))
  if (both) return both
  // 1 つの文
  if (re(X).test(s)) return q.relations(q.at(s))
  if ((r = re(`(${X}) (divides|does not divide) (${X})`).exec(s))) {
    const f = q.integer(`${q.at(r[1])},${q.at(r[3])}`, m(`${wrap(q.at(r[1]))}\\mid ${wrap(q.at(r[3]))}`))
    return r[2] === 'divides' ? f : not(f)
  }
  if (!(r = re(`(${X}(?: (?:,|and) ${X})*) (?:is|are) (?:both )?(not )?(.+?)`).exec(s))) return null
  const list = [...r[1]].filter((c) => new RegExp(X).test(c)).flatMap((c) => items(q.at(c)))
  const no = !!r[2]
  const word = r[3]
  const japanese = ((): string | null => {
    let k: RegExpExecArray | null
    const of = (w: string) => ENGLISH.find(([e]) => e.test(w.trim()))?.[1]
    if ((k = re(`(?:divisible by|a multiple of) (${X})`).exec(word))) return `${k[1]}の倍数`
    if ((k = re(`a divisor of (${X})`).exec(word))) return `${k[1]}の約数`
    if ((k = re(`(?:coprime|relatively prime)`).exec(word))) return '互いに素'
    if ((k = re(`(.+) at (${X})`).exec(word)) && of(k[1]) && /^\s*(?:[a-z]|-?\d+)\s*$/.test(q.at(k[2]))) return `${q.put(`x=${q.at(k[2])}`)}で${of(k[1])}`
    if ((k = re(`(.+) (?:at|on|in) (${X})`).exec(word)) && of(k[1])) return `${k[2]}で${of(k[1])}`
    return of(word) ?? null
  })()
  if (japanese === null) return null
  if (japanese === '互いに素') {
    if (list.length !== 2) return null
    return q.integer(list.join(','), m(`\\gcd(${list[0]},${list[1]})${no ? '\\ne ' : '='}1`))
  }
  const each = list.map((x) => q.predicate(x, japanese) ?? spoken(q, x, japanese))
  if (each.includes(null)) return null
  const f = and(...(each as F[]))
  return no ? not(f) : f
}
