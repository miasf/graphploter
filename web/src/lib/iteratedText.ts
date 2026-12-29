// 道の反復積分 \int_{s<t}dX^1_s\,dX^2_t を、変換の前に字句の並びのまま計算エンジンの命令にする
// （productIntegral.ts と同じ所で、latex.ts の Converter が 1 回通す）。
//
//   \int_{s<t}dX^1_s\,dX^2_t・\int_{0<s<t<1}…・\iint_{t>s}…    → (@iterint(X,1,X,2))・(@iterintin(0,1,X,1,X,2))
//   \int_0^1\int_0^tdX^1_s\,dX^2_t・\int_0^1\left(\int_0^t…\right)…  → (@iterintin(0,1,X,1,X,2))
//   S^{12}=\int_{s<t}dX^1_s\,dX^2_t（肩の番号が、右辺の成分の番号と同じとき）         → S_12=(@iterint(X,1,X,2))
//   \int dX^1・\int_0^1dX^1_t                                       → (@iterint(X,1))・(@iterintin(0,1,X,1))
//
// 引数は、時刻の早い順の [道の名前, 成分の番号]（番号の無い道 dx_s は 0）。時刻の添字が範囲の文字と合わないときは触らない
// （今までの読みのまま）。道が何かは計算エンジンが決める

import { RAW } from './discreteText.ts'

type Token = string

const raw = (text: string) => RAW + text
const SPACES = new Set([' ', '\\,', '\\;', '\\:', '\\!', '\\ ', '~', '\\quad', '\\qquad', '\\limits'])
const INTS = new Map([['\\int', 1], ['\\iint', 2], ['\\iiint', 3]])
const LESS = new Set(['<', '\\lt', '\\le', '\\leq', '\\leqslant'])
const MORE = new Set(['>', '\\gt', '\\ge', '\\geq', '\\geqslant'])
const NAME = /^(?:[a-zA-Z]|\\(?:gamma|omega|xi|eta|alpha|beta|sigma|Gamma|phi|varphi))$/
const TIME = /^(?:[a-zA-Z]|\\(?:tau|sigma|theta|xi|eta|rho|phi|varphi|lambda))$/

const trimmed = (toks: Token[]) => toks.filter((t) => !SPACES.has(t))
const skip = (toks: Token[], k: number) => {
  while (SPACES.has(toks[k] ?? '')) k++
  return k
}

/** 位置 k の引数（`{…}` の中身か、字句 1 つ） */
function argument(toks: Token[], k: number): { arg: Token[]; next: number } | null {
  k = skip(toks, k)
  if (toks[k] === undefined || toks[k] === '}') return null
  if (toks[k] !== '{') return { arg: [toks[k]], next: k + 1 }
  let depth = 0
  for (let j = k; j < toks.length; j++) {
    if (toks[j] === '{') depth++
    else if (toks[j] === '}' && --depth === 0) return { arg: trimmed(toks.slice(k + 1, j)), next: j + 1 }
  }
  return null
}

function scripts(toks: Token[], k: number): { sub: Token[] | null; sup: Token[] | null; next: number } | null {
  let sub: Token[] | null = null
  let sup: Token[] | null = null
  for (;;) {
    const at = skip(toks, k)
    if (toks[at] !== '_' && toks[at] !== '^') return { sub, sup, next: k }
    const a = argument(toks, at + 1)
    if (!a || a.arg.length === 0 || (toks[at] === '_' ? sub : sup)) return null
    if (toks[at] === '_') sub = a.arg
    else sup = a.arg
    k = a.next
  }
}

/** 時刻の文字: `s`・`t_1`・`t_{12}`（括弧は落として、比べられる文にする） */
function timeName(toks: Token[]): string | null {
  const t = toks.filter((x) => x !== '{' && x !== '}')
  if (!TIME.test(t[0] ?? '')) return null
  if (t.length === 1) return t[0]
  return t[1] === '_' && t.length > 2 && t.slice(2).every((d) => /^\d+$/.test(d)) ? t.join('') : null
}

/** 成分の番号: `1`・`(2)`・`i` */
function component(toks: Token[]): Token[] | null {
  const t = toks[0] === '(' && toks[toks.length - 1] === ')' ? toks.slice(1, -1) : toks
  return t.length > 0 && (t.every((d) => /^\d+$/.test(d)) || (t.length === 1 && /^[a-zA-Z]$/.test(t[0]))) ? t : null
}

interface Step {
  name: Token
  part: Token[] | null
  time: string | null
  next: number
}

/** 位置 k の `dX^1_s`・`dX_1(s)`・`dX^1`・`dx_s`・`dx(s)` */
function differential(toks: Token[], k: number): Step | null {
  let at = -1
  if (toks[k] === 'd' || toks[k] === '\\differentialD') at = k + 1
  else if (toks[k] === '\\mathrm' && toks.slice(k + 1, k + 4).join('') === '{d}') at = k + 4
  if (at < 0) return null
  at = skip(toks, at)
  const name = toks[at]
  if (!NAME.test(name ?? '')) return null
  const s = scripts(toks, at + 1)
  if (!s) return null
  let next = s.next
  // 時刻を括弧で書いたもの
  let called: string | null = null
  const open = skip(toks, next)
  const from = toks[open] === '\\left' ? open + 1 : open
  if (toks[from] === '(') {
    const close = toks.indexOf(')', from)
    const inner = close < 0 ? null : trimmed(toks.slice(from + 1, close)).filter((t) => t !== '\\right')
    called = inner && timeName(inner)
    if (called === null) return null
    next = close + 1
  }
  if (called !== null) {
    if (s.sub && s.sup) return null
    const written = s.sub ?? s.sup
    const part = written && component(written)
    return written && !part ? null : { name, part, time: called, next }
  }
  const part = s.sup && component(s.sup)
  const time = s.sub && timeName(s.sub)
  if ((s.sup && !part) || (s.sub && !time)) return null
  return { name, part, time, next }
}

/** `s<t`・`0<s<t<1`・`1>t>s` を、小さい順の並びに */
function chain(sub: Token[]): Token[][] | null {
  const parts: Token[][] = [[]]
  let way = 0
  for (const t of sub) {
    const w = LESS.has(t) ? 1 : MORE.has(t) ? -1 : 0
    if (w === 0) parts[parts.length - 1].push(t)
    else {
      if (way !== 0 && way !== w) return null
      way = w
      parts.push([])
    }
  }
  if (way === 0 || parts.some((p) => p.length === 0)) return null
  return way > 0 ? parts : parts.reverse()
}

interface Range {
  /** 早い順の時刻の文字（条件に書いたとき） */
  times: string[] | null
  lo: Token[] | null
  hi: Token[] | null
}

/** 位置 k の \int の並びと、その後の dX の並び */
function iterated(toks: Token[], k: number): { out: Token[]; next: number; parts: string[] } | null {
  const signs: { count: number; sub: Token[] | null; sup: Token[] | null }[] = []
  let at = k
  let open = 0
  const steps: Step[] = []
  // 括弧は、中が積分と dX だけなら順を変えないので、数だけ合わせて外す
  const opens = (j: number) => (toks[j] === '\\left' && toks[j + 1] === '(' ? 2 : toks[j] === '(' ? 1 : 0)
  const closes = (j: number) => (toks[j] === '\\right' && toks[j + 1] === ')' ? 2 : toks[j] === ')' ? 1 : 0)
  for (;;) {
    at = skip(toks, at)
    const count = steps.length === 0 ? INTS.get(toks[at] ?? '') : undefined
    if (count !== undefined) {
      const s = scripts(toks, at + 1)
      if (!s) return null
      signs.push({ count, sub: s.sub, sup: s.sup })
      at = s.next
    } else if (steps.length === 0 && signs.length > 0 && opens(at) > 0) {
      open++
      at += opens(at)
    } else if (open > 0 && closes(at) > 0) {
      open--
      at += closes(at)
    } else {
      const d = differential(toks, at)
      if (!d) break
      steps.push(d)
      at = d.next
    }
  }
  if (open !== 0 || steps.length === 0) return null
  const next = steps[steps.length - 1].next > at ? steps[steps.length - 1].next : at
  const range = readRange(signs, steps)
  if (!range) return null
  let order = steps
  if (range.times) {
    if (range.times.length !== steps.length || new Set(range.times).size !== steps.length) return null
    const found = range.times.map((t) => steps.find((s) => s.time === t))
    if (found.some((s) => s === undefined)) return null
    order = found as Step[]
  }
  // 番号の無い道の 1 重の積分 ∫dW_t は、今までの読み（確率積分など）
  if (steps.length === 1 && steps[0].part === null) return null
  // 時刻も範囲も無い ∫dX^1 は、大文字の道だけ（∫dx^2 は、微分形式の書き方のまま）
  if (steps.some((s) => s.time === null) && !(steps.length === 1 && !range.lo && /^[A-Z]$/.test(steps[0].name))) return null
  const words = order.flatMap((s) => [raw(','), s.name, raw(','), ...(s.part ?? [raw('0')])]).slice(1)
  const head = range.lo && range.hi ? [raw(' (@iterintin('), ...range.lo, raw(','), ...range.hi, raw(',')] : [raw(' (@iterint(')]
  return { out: [...head, ...words, raw(')) ')], next, parts: order.map((s) => (s.part ?? []).join('')) }
}

const same = (a: Token[] | null, b: Token[] | null) => (a ?? []).join(' ') === (b ?? []).join(' ')

function readRange(signs: { count: number; sub: Token[] | null; sup: Token[] | null }[], steps: Step[]): Range | null {
  // 1 つの記号に条件を書いたもの
  if (signs.length === 1 && signs[0].sub && !signs[0].sup) {
    const parts = chain(signs[0].sub)
    if (!parts || (signs[0].count !== 1 && signs[0].count !== steps.length)) return null
    const names = parts.map(timeName)
    const first = steps.some((s) => s.time === names[0]) ? 0 : 1
    const last = steps.some((s) => s.time === names[names.length - 1]) ? names.length : names.length - 1
    // 端は、両方書くか、両方書かない
    if ((first === 0) !== (last === names.length)) return null
    const times = names.slice(first, last)
    if (times.some((t) => t === null)) return null
    return { times: times as string[], lo: first ? parts[0] : null, hi: first ? parts[parts.length - 1] : null }
  }
  if (signs.some((s) => s.count !== 1) || signs.length !== steps.length) return null
  if (signs.length === 1 && !signs[0].sub && !signs[0].sup) return { times: null, lo: null, hi: null }
  // 入れ子: 外から順に、上の端が次に遅い時刻
  if (signs.some((s) => !s.sub || !s.sup || !same(s.sub, signs[0].sub))) return null
  const times = steps.map((s) => s.time)
  for (let j = 1; j < signs.length; j++) {
    const upper = timeName(signs[j].sup!)
    if (upper === null || upper !== times[steps.length - j]) return null
  }
  return { times: null, lo: signs[0].sub, hi: signs[0].sup }
}

/** 行の頭 `S^{12}=` の後ろが、成分 1・2 の反復積分 1 つだけなら、肩の番号は名前の一部（`S_{12}=`） */
function shoulderName(toks: Token[]): Token[] {
  const at = skip(toks, 0)
  if (!/^[A-Z]$/.test(toks[at] ?? '')) return toks
  const s = scripts(toks, at + 1)
  const eq = s ? skip(toks, s.next) : -1
  if (!s || s.sub || !s.sup || !s.sup.every((d) => /^\d+$/.test(d)) || toks[eq] !== '=') return toks
  const start = skip(toks, eq + 1)
  const hit = INTS.has(toks[start] ?? '') ? iterated(toks, start) : null
  if (!hit || skip(toks, hit.next) < toks.length) return toks
  // 命令の引数は [端 2 つ,] 道, 番号, 道, 番号, …
  const word = hit.parts.join('')
  return word === s.sup.join('') ? [toks[at], '_', '{', ...s.sup, '}', ...toks.slice(eq)] : toks
}

/** 字句の並びの、道の反復積分を命令にする。無ければ、同じ並びをそのまま返す */
export function iteratedTokens(toks: Token[]): Token[] {
  if (!toks.some((t) => INTS.has(t))) return toks
  toks = shoulderName(toks)
  let out: Token[] | null = null
  for (let k = 0; k < toks.length; ) {
    const hit = INTS.has(toks[k]) ? iterated(toks, k) : null
    if (hit) {
      out ??= toks.slice(0, k)
      out.push(...hit.out)
      k = hit.next
    } else {
      out?.push(toks[k])
      k++
    }
  }
  return out ?? toks
}
