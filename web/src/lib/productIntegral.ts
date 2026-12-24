// 積の積分 \prod_a^b(I+A(s)\,ds) と、順序のある指数関数 \mathcal P\exp\int_a^bA(s)\,ds（文書 41 の CG6）を、
// 変換の前に字句の並びのまま計算エンジンの命令にする（discreteText.ts と同じ所で、latex.ts の Converter が 1 回通す）。
//
//   \prod_0^1(I+A(s)\,ds)・\prod_{s=0}^{1}(1+s\,ds)・\prod_{s\in[0,1]}(…)・\prod_0^1e^{A(s)\,ds}   → (@prodint(s,0,1)(I+A(s){dstep}))
//   \operatorname{P}\exp\int_0^1A(s)\,ds・\mathcal T\exp\left(-i\int_0^tH(s)\,ds\right)・\mathcal Pe^{\int…}  → (@pexp(s,0,1)(A(s)))
//
// ds の無い \prod は触らない（番号の積のまま）。中身の順・どの文字で積むかだけを写し、中身が I + A ds の形かは計算エンジンが決める

import { RAW } from './discreteText.ts'

type Token = string

const raw = (text: string) => RAW + text
const SPACES = new Set([' ', '\\,', '\\;', '\\:', '\\!', '\\ ', '~', '\\quad', '\\qquad'])
const OPEN = new Set(['{', '(', '[', '\\{', '\\lbrack'])
const CLOSE = new Set(['}', ')', ']', '\\}', '\\rbrack'])
/** 順序を表す文字 P・T の書体 */
const FONTS = new Set(['\\mathcal', '\\mathrm', '\\operatorname', '\\mathscr', '\\mathbf', '\\text', '\\mathsf'])
const VARIABLE = /^(?:[a-zA-Z]|\\(?:tau|sigma|lambda|theta|xi|eta|rho|phi|varphi))$/

const skip = (toks: Token[], k: number) => {
  while (SPACES.has(toks[k] ?? '')) k++
  return k
}

/** 位置 k の開く括弧（\left も）に合う、閉じる括弧の次の位置。中身は inner */
function group(toks: Token[], k: number): { inner: Token[]; next: number } | null {
  const sized = toks[k] === '\\left'
  const from = sized ? k + 1 : k
  if (!OPEN.has(toks[from] ?? '')) return null
  let depth = 0
  for (let j = from; j < toks.length; j++) {
    if (OPEN.has(toks[j])) depth++
    else if (CLOSE.has(toks[j]) && --depth === 0) return { inner: toks.slice(from + 1, sized ? j - 1 : j), next: j + 1 }
  }
  return null
}

function argument(toks: Token[], k: number): { arg: Token[]; next: number } | null {
  k = skip(toks, k)
  if (toks[k] === undefined || CLOSE.has(toks[k])) return null
  if (toks[k] !== '{') return { arg: [toks[k]], next: k + 1 }
  const g = group(toks, k)
  return g && { arg: g.inner, next: g.next }
}

function scripts(toks: Token[], k: number): { sub: Token[] | null; sup: Token[] | null; next: number } {
  let sub: Token[] | null = null
  let sup: Token[] | null = null
  for (;;) {
    const at = skip(toks, toks[k] === '\\limits' ? k + 1 : k)
    const mark = toks[at]
    if ((mark !== '_' || sub) && (mark !== '^' || sup)) return { sub, sup, next: k }
    const a = argument(toks, at + 1)
    if (!a) return { sub, sup, next: k }
    if (mark === '_') sub = a.arg
    else sup = a.arg
    k = a.next
  }
}

/** 位置 k の d + 文字（`\mathrm{d}s`・`\differentialD s` も）なら、文字と次の位置 */
function differential(toks: Token[], k: number): { v: Token; next: number } | null {
  let at = -1
  if (toks[k] === 'd' || toks[k] === '\\differentialD') at = k + 1
  else if (toks[k] === '\\mathrm' && toks.slice(k + 1, k + 4).join('') === '{d}') at = k + 4
  if (at < 0) return null
  const v = skip(toks, at)
  return VARIABLE.test(toks[v] ?? '') ? { v: toks[v], next: v + 1 } : null
}

const FRACTIONS = new Set(['\\frac', '\\dfrac', '\\tfrac'])

/** 中身の d の文字（微分 `\frac{d}{ds}` の中は数えない。2 種類あれば null）と、d の所を置き替えた中身 */
function stepped(body: Token[], want: Token | null): { v: Token; body: Token[] } | null {
  let v = want
  const out: Token[] = []
  let found = false
  for (let k = 0; k < body.length; ) {
    // 積分・微分の d は、この積の刻みではない
    if (FRACTIONS.has(body[k])) {
      const a = argument(body, k + 1)
      const b = a && argument(body, a.next)
      const top = a && a.arg.find((t) => !SPACES.has(t))
      if (b && (top === 'd' || top === '\\differentialD' || top === '\\partial' || (top === '\\mathrm' && a.arg.join('').startsWith('\\mathrm{d}')))) {
        out.push(...body.slice(k, b.next))
        k = b.next
        continue
      }
    }
    if (body[k] === '\\int') {
      // 中の積分は、その d まで
      let depth = 0
      let j = k + 1
      for (; j < body.length; j++) {
        if (OPEN.has(body[j])) depth++
        else if (CLOSE.has(body[j])) depth--
        const d = depth === 0 ? differential(body, j) : null
        if (d) {
          j = d.next
          break
        }
      }
      out.push(...body.slice(k, j))
      k = j
      continue
    }
    const d = differential(body, k)
    if (d && (v === null || d.v === v)) {
      v = d.v
      found = true
      out.push(raw(' {dstep} '))
      k = d.next
      continue
    }
    out.push(body[k++])
  }
  return found && v !== null ? { v, body: out } : null
}

/** 下の `s=a`・`s\in[a,b]`・`a` と上から、文字と両端 */
function range(sub: Token[] | null, sup: Token[] | null): { v: Token | null; lo: Token[]; hi: Token[] } | null {
  if (!sub) return null
  const s = sub.filter((t) => !SPACES.has(t))
  if (sup) {
    if (s[1] === '=' && VARIABLE.test(s[0])) return s.length > 2 ? { v: s[0], lo: s.slice(2), hi: sup } : null
    return s.length > 0 && !s.some((t) => ['=', '<', '>', '\\le', '\\ge', '\\in', ',', '\\ne', '\\mid'].includes(t)) ? { v: null, lo: s, hi: sup } : null
  }
  const inside = s[1] === '\\in' && VARIABLE.test(s[0]) ? { v: s[0], set: s.slice(2) } : { v: null, set: s }
  const g = group(inside.set, 0)
  const opener = inside.set[0] === '\\left' ? inside.set[1] : inside.set[0]
  if (!g || g.next !== inside.set.length || (opener !== '[' && opener !== '\\lbrack')) return null
  let depth = 0
  const comma = g.inner.findIndex((t) => {
    if (OPEN.has(t)) depth++
    else if (CLOSE.has(t)) depth--
    return t === ',' && depth === 0
  })
  return comma > 0 ? { v: inside.v, lo: g.inner.slice(0, comma), hi: g.inner.slice(comma + 1) } : null
}

const command = (name: string, v: Token, lo: Token[], hi: Token[], body: Token[]): Token[] => [raw(` (@${name}(`), v, raw(','), ...lo, raw(','), ...hi, raw(')('), ...body, raw(')) ')]

/** 位置 k の `\prod` が積の積分なら、命令と次の位置 */
function product(toks: Token[], k: number): { out: Token[]; next: number } | null {
  const s = scripts(toks, k + 1)
  const r = range(s.sub, s.sup)
  if (!r) return null
  const at = skip(toks, s.next)
  let inner: Token[] | null = null
  let next = at
  const g = toks[at] === '(' || toks[at] === '[' || (toks[at] === '\\left' && (toks[at + 1] === '(' || toks[at + 1] === '[')) ? group(toks, at) : null
  if (g) {
    inner = g.inner
    next = g.next
  } else if (toks[at] === 'e' || toks[at] === '\\exponentialE' || toks[at] === '\\exp') {
    // e^{A(s) ds}・\exp(A(s) ds)
    const p = toks[at] === '\\exp' ? group(toks, skip(toks, at + 1)) : null
    const a = toks[at] === '\\exp' ? p && { arg: p.inner, next: p.next } : toks[skip(toks, at + 1)] === '^' ? argument(toks, skip(toks, at + 1) + 1) : null
    if (a) {
      inner = ['\\exp', '(', ...a.arg, ')']
      next = a.next
    }
  }
  if (!inner) return null
  const step = stepped(inner, r.v)
  return step && { out: command('prodint', step.v, r.lo, r.hi, step.body), next }
}

/** 位置 k からの順序の文字 `\mathcal P`・`\operatorname{T}`（後ろは exp か e^） */
function order(toks: Token[], k: number): { next: number; exp: boolean } | null {
  if (!FONTS.has(toks[k])) return null
  const a = argument(toks, k + 1)
  if (!a) return null
  const name = a.arg.filter((t) => !SPACES.has(t)).join('')
  if (name === 'Pexp' || name === 'Texp') return { next: a.next, exp: true }
  return name === 'P' || name === 'T' ? { next: skip(toks, a.next), exp: false } : null
}

/** 位置 k の \mathcal P\exp\int…・\mathcal Te^{…\int…} */
function ordered(toks: Token[], k: number): { out: Token[]; next: number } | null {
  const o = order(toks, k)
  if (!o) return null
  let at = o.next
  // \mathcal P\prod_a^b(…) の P は、同じ順の念押し
  if (!o.exp && toks[at] === '\\prod') return product(toks, at)
  let inner: Token[] | null = null
  let next = at
  if (o.exp || toks[at] === '\\exp') {
    if (!o.exp) at++
    at = skip(toks, at)
    const g = group(toks, at)
    if (g) {
      inner = g.inner
      next = g.next
    } else if (toks[at] === '\\int') {
      inner = toks.slice(at)
      next = -1
    }
  } else if ((toks[at] === 'e' || toks[at] === '\\exponentialE') && toks[skip(toks, at + 1)] === '^') {
    const a = argument(toks, skip(toks, at + 1) + 1)
    if (a) {
      inner = a.arg
      next = a.next
    }
  }
  if (!inner) return null
  const start = inner.indexOf('\\int')
  if (start < 0) return null
  const s = scripts(inner, start + 1)
  const r = range(s.sub, s.sup)
  if (!r) return null
  let depth = 0
  for (let j = s.next; j < inner.length; j++) {
    if (OPEN.has(inner[j])) depth++
    else if (CLOSE.has(inner[j])) {
      if (depth === 0) return null
      depth--
    }
    const d = depth === 0 ? differential(inner, j) : null
    if (!d) continue
    // 括弧の中なら、ds の後ろには何も無い
    if (next >= 0 && skip(inner, d.next) !== inner.length) return null
    const front = inner.slice(0, start)
    const body = [...(front.length ? [...front, '(', ...inner.slice(s.next, j), ')'] : inner.slice(s.next, j))]
    return { out: command('pexp', d.v, r.lo, r.hi, body), next: next >= 0 ? next : at + d.next }
  }
  return null
}

/** 字句の並びの、積の積分を命令にする。無ければ、同じ並びをそのまま返す */
export function productTokens(toks: Token[]): Token[] {
  if (!toks.some((t) => t === '\\prod' || t === '\\exp' || t === '\\int')) return toks
  if (!toks.some((t) => t === '\\prod' || FONTS.has(t))) return toks
  let out: Token[] | null = null
  for (let k = 0; k < toks.length; ) {
    const hit = toks[k - 1] === '^' ? null : toks[k] === '\\prod' ? product(toks, k) : FONTS.has(toks[k]) ? ordered(toks, k) : null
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
