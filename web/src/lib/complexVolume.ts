// 複素数の範囲の積分を、計算エンジンの命令にする。latex.ts の Converter が、\int を読む所で見る。
//
//   \int_{\mathbb C} f\,dA・\int_{\mathbb C^2} f\,dV・\int_{|z|<1} f\,dA(z)・\int_{\mathbb C} f\,d^2z・… dx\,dy
//       → @cvol(範囲;文字)(f)（面積・体積の積分。core/src/textbook/complex_volumes.rs が実の積分に直す）
//       dz\wedge d\bar z は −2i\,dx\,dy（ℂ の範囲のときだけ）
//   \int_{\mathbb T^2} f\,dz\,dw・\int_{|z|=1,|w|=1} …・\oint_{|z|=1}\oint_{|w|=1} f\,dz\,dw（d の順は自由）
//       → 円ごとの周回積分の入れ子

type Token = string

const SPACES = new Set([' ', '\\,', '\\;', '\\:', '\\!', '\\ ', '~', '\\quad', '\\qquad', '\\thinspace', '\\medspace', '\\thickspace', '\\enspace', '\\negthinspace'])
const OPEN = new Set(['{', '(', '[', '\\{', '\\lbrack', '\\begin'])
const CLOSE = new Set(['}', ')', ']', '\\}', '\\rbrack', '\\end'])
const INTEGRALS = new Set(['\\int', '\\intop', '\\smallint', '\\oint', '\\iint', '\\iiint', '\\iiiint', '\\oiint'])
const LETTERS = ['z', 'w', 'u', 'v']
const GREEK = new Set(['\\zeta', '\\xi'])
const complexLetter = (t: Token | undefined) => t !== undefined && (LETTERS.includes(t) || GREEK.has(t))

export interface ComplexVolume {
  region: Token[]
  /** 積分する文字（書いてなければ空。計算エンジンが中身から決める） */
  letters: Token[][]
  body: Token[]
  /** 読み終わった位置 */
  end: number
}

export interface Torus {
  /** 外側から順の、円の条件と文字 */
  loops: { sub: Token[]; letter: Token }[]
  body: Token[]
  end: number
}

const tight = (toks: Token[]) => toks.filter((t) => !SPACES.has(t))
const skip = (toks: Token[], k: number) => {
  while (SPACES.has(toks[k] ?? '')) k++
  return k
}

/** 括弧の終わりの位置（open は開く括弧の位置）。無ければ -1 */
function closing(toks: Token[], open: number): number {
  let depth = 0
  for (let k = open; k < toks.length; k++) {
    if (toks[k] === '\\left' || toks[k] === '\\right') {
      depth += toks[k] === '\\left' ? 1 : -1
      k++
    } else if (OPEN.has(toks[k])) depth++
    else if (CLOSE.has(toks[k])) depth--
    if (depth === 0) return k
  }
  return -1
}

/** 位置 k の複素数の文字（番号付きも）と、次の位置 */
function letterAt(toks: Token[], k: number): { letter: Token[]; next: number } | null {
  if (!complexLetter(toks[k])) return null
  if (toks[k + 1] !== '_') return { letter: [toks[k]], next: k + 1 }
  const end = toks[k + 2] === '{' ? closing(toks, k + 2) : k + 2
  return end < 0 || end >= toks.length ? null : { letter: toks.slice(k, end + 1), next: end + 1 }
}

/** d の後ろの位置（\mathrm{d} も） */
function afterD(toks: Token[], k: number): number {
  if (toks[k] === 'd' || toks[k] === '\\differentialD') return skip(toks, k + 1)
  return (toks[k] === '\\mathrm' || toks[k] === '\\operatorname') && toks[k + 1] === '{' && toks[k + 2] === 'd' && toks[k + 3] === '}' ? skip(toks, k + 4) : -1
}

interface Measure {
  letters: Token[][]
  next: number
  /** dz\wedge d\bar z = −2i\,dx\,dy の係数 */
  factor?: Token[]
}

/** z・\bar z の位置と、共役か */
function barred(toks: Token[], k: number): { letter: Token[]; next: number; bar: boolean } | null {
  if (toks[k] !== '\\bar' && toks[k] !== '\\overline') {
    const plain = letterAt(toks, k)
    return plain && { ...plain, bar: false }
  }
  if (toks[k + 1] !== '{') {
    const one = letterAt(toks, k + 1)
    return one && { ...one, bar: true }
  }
  const end = closing(toks, k + 1)
  const inner = letterAt(toks, k + 2)
  return inner && inner.next === end ? { letter: inner.letter, next: end + 1, bar: true } : null
}

/** 面積の測度 1 つ: dA・dV・dA(z)・d^2z・d\lambda(z)・dx\,dy・dz\wedge d\bar z */
function measureAt(toks: Token[], at: number): Measure | null {
  let k = afterD(toks, at)
  if (k < 0) return null
  // dz\wedge d\bar z
  const first = barred(toks, k)
  if (first) {
    let p = skip(toks, first.next)
    if (toks[p] === '\\wedge' || toks[p] === '\\land') p = skip(toks, p + 1)
    const d = afterD(toks, p)
    const second = d < 0 ? null : barred(toks, d)
    if (!second || second.bar === first.bar || second.letter.join('') !== first.letter.join('')) return null
    return { letters: [first.letter], next: second.next, factor: ['(', ...(first.bar ? [] : ['-']), '2', 'i', ')'] }
  }
  // d^2z・d^{2n}z
  if (toks[k] === '^') {
    const end = toks[k + 1] === '{' ? closing(toks, k + 1) : k + 1
    const up = toks[k + 1] === '{' ? tight(toks.slice(k + 2, end)) : [toks[k + 1]]
    if (end < 0 || !/^[2468]/.test(up[0] ?? '')) return null
    const found = letterAt(toks, skip(toks, end + 1))
    return found && { letters: [found.letter], next: found.next }
  }
  if (toks[k] === 'x') {
    const y = afterD(toks, skip(toks, k + 1))
    return y >= 0 && toks[y] === 'y' ? { letters: [], next: y + 1 } : null
  }
  const plain = toks[k] === 'A' || toks[k] === 'V'
  if (!plain && !['m', '\\lambda', '\\mu', '\\sigma'].includes(toks[k])) return null
  k++
  // (z)・\left(z,w\right)
  const open = toks[k] === '\\left' && toks[k + 1] === '(' ? k + 2 : toks[k] === '(' ? k + 1 : -1
  if (open < 0) return plain ? { letters: [], next: k } : null
  const letters: Token[][] = []
  for (let p = skip(toks, open); ; p = skip(toks, p + 1)) {
    const found = letterAt(toks, p)
    if (!found) return plain ? { letters: [], next: k } : null
    letters.push(found.letter)
    p = skip(toks, found.next)
    if (toks[p] === ',') continue
    if (toks[p] === ')') return { letters, next: p + 1 }
    if (toks[p] === '\\right' && toks[p + 1] === ')') return { letters, next: p + 2 }
    return plain ? { letters: [], next: k } : null
  }
}

/** 文字 `from` を `to` に替える */
const renamed = (toks: Token[], from: Token[], to: Token) => {
  const out: Token[] = []
  for (let k = 0; k < toks.length; ) {
    const same = from.every((t, j) => toks[k + j] === t) && (from.length > 1 || toks[k + 1] !== '_')
    out.push(same ? to : toks[k])
    k += same ? from.length : 1
  }
  return out
}

/** 複素数の範囲か（ℂ・ℂ^n・{z∈ℂ | …}） */
function complexRegion(sub: Token[]): boolean {
  const s = tight(sub)
  const field = (k: number) => s[k] === '\\mathbb' && (s[k + 1] === 'C' || (s[k + 1] === '{' && s[k + 2] === 'C')) || s[k] === '\\Complex' || s[k] === '\\C'
  if (field(0)) return true
  const open = s[0] === '\\{' || (s[0] === '\\left' && s[1] === '\\{')
  return open && s.some((t, k) => t === '\\in' && field(k + 1))
}

/** |z|<1・1<|z|<2・|z|<1,|w|<1 のように、複素数の文字の大きさだけの不等式か */
function discs(sub: Token[]): boolean {
  const s = tight(sub)
  if (s.includes('=') || s.includes('\\{') || !s.some((t) => t === '|' || t === '\\vert' || t === '\\lvert') || !s.some((t) => ['<', '>', '\\le', '\\leq', '\\ge', '\\geq', '\\lt', '\\gt', '\\leqq', '\\leqslant'].includes(t))) return false
  return s.some((t) => complexLetter(t)) && !s.some((t) => ['x', 'y', '\\in', '\\wedge'].includes(t))
}

/** \int の後ろ（位置 start。下は sub）が、複素数の範囲の面積・体積の積分なら、その部分 */
export function complexVolumeAt(toks: Token[], start: number, sub: Token[]): ComplexVolume | null {
  const inC = complexRegion(sub)
  let depth = 0
  let nested = 0
  let found: { from: number; letters: Token[][]; next: number; factor: Token[] } | null = null
  for (let k = start; k < toks.length; k++) {
    const t = toks[k]
    if (t === '\\left' || t === '\\right') {
      if (t === '\\right' && depth === 0) break
      depth += t === '\\left' ? 1 : -1
      k++
      continue
    }
    if (OPEN.has(t)) depth++
    else if (CLOSE.has(t)) {
      if (depth === 0) break
      depth--
    }
    if (depth > 0) continue
    if (t === '=' || t === '&' || t === '\\\\') break
    if (INTEGRALS.has(t)) nested++
    const m = measureAt(toks, k)
    if (!m) continue
    if (nested > 0) {
      nested--
      k = m.next - 1
      continue
    }
    // dz\wedge d\bar z は、ℂ の範囲だけ（ほかの範囲は、微分形式の積分の道）
    if (m.factor && !inC) return null
    found = { from: k, letters: m.letters, next: m.next, factor: m.factor ?? [] }
    for (;;) {
      let p = skip(toks, found.next)
      if (m.factor && (toks[p] === '\\wedge' || toks[p] === '\\land')) p = skip(toks, p + 1)
      const more = measureAt(toks, p)
      if (!more || !more.factor !== !m.factor) break
      found = { from: found.from, letters: [...found.letters, ...more.letters], next: more.next, factor: [...found.factor, ...(more.factor ?? [])] }
    }
    break
  }
  if (found === null || !(inC || found.letters.length > 0 || discs(sub))) return null
  let [region, letters, body] = [sub, found.letters, toks.slice(start, found.from)]
  if (tight(body).length === 0) body = ['1']
  if (found.factor.length > 0) body = ['(', ...body, ')', ...found.factor]
  // ζ・ξ は積分の中だけの名前なので、使っていない文字に
  for (const g of GREEK) {
    if (![...region, ...body, ...letters.flat()].includes(g)) continue
    const free = LETTERS.find((l) => ![...region, ...body, ...letters.flat()].includes(l))
    if (!free) return null
    ;[region, body] = [renamed(region, [g], free), renamed(body, [g], free)]
    letters = letters.map((l) => renamed(l, [g], free))
  }
  return { region, letters, body, end: found.next }
}

/** 円の条件 |z|=1 を、文字ごとに（|z|=|w|=1 も）。円の条件でなければ null */
function circles(sub: Token[]): { letter: Token[]; radius: Token[] }[] | null {
  const out: { letter: Token[]; radius: Token[] }[] = []
  const conds: Token[][] = [[]]
  let depth = 0
  for (const t of tight(sub)) {
    if (OPEN.has(t)) depth++
    if (CLOSE.has(t)) depth--
    if (depth === 0 && t === ',') conds.push([])
    else conds[conds.length - 1].push(t)
  }
  for (const c of conds) {
    const sides: Token[][] = [[]]
    for (const t of c) t === '=' ? sides.push([]) : sides[sides.length - 1].push(t)
    if (sides.length < 2) return null
    const own: Token[][] = []
    const rest: Token[][] = []
    for (const s of sides) {
      const bars = s.filter((t) => t !== '\\left' && t !== '\\right')
      const found = ['|', '\\vert', '\\lvert'].includes(bars[0]) ? letterAt(bars, 1) : null
      if (found && found.next === bars.length - 1 && ['|', '\\vert', '\\rvert'].includes(bars[found.next])) own.push(found.letter)
      else rest.push(s)
    }
    if (own.length === 0 || rest.length !== 1 || rest[0].some((t) => complexLetter(t) || t === '|')) return null
    own.forEach((letter) => out.push({ letter, radius: rest[0] }))
  }
  return out
}

/** \mathbb T・\mathbb T^n の n */
function torusSize(sub: Token[]): number | null {
  const m = /^\\mathbb\{?T\}?(?:\^\{?([2-4])\}?)?$/.exec(tight(sub).join(''))
  return m ? Number(m[1] ?? 1) : null
}

/** \int の後ろが、2 つ以上の円の積の上の周回積分なら、その部分。`plain` は、今までの読みで通る形か（入れ子で d の順が合う）を見て null にするか */
export function torusAt(toks: Token[], start: number, sub: Token[]): Torus | null {
  const size = torusSize(sub)
  let loops = size === null ? circles(sub) : null
  if (size === null && loops === null) return null
  let k = skip(toks, start)
  let chained = false
  // \oint_{|z|=1}\oint_{|w|=1}
  while (loops && ['\\int', '\\oint'].includes(toks[k]) && toks[k + 1] === '_' && toks[k + 2] === '{') {
    const end = closing(toks, k + 2)
    const more = end < 0 ? null : circles(toks.slice(k + 3, end))
    if (!more || toks[end + 1] === '^') return null
    loops = [...loops, ...more]
    chained = true
    k = skip(toks, end + 1)
  }
  if (loops && loops.length < 2) return null
  // 中身と dz\,dw・dz\wedge dw
  let depth = 0
  const from = k
  for (; k < toks.length; k++) {
    const t = toks[k]
    if (t === '\\left' || t === '\\right') {
      if (t === '\\right' && depth === 0) return null
      depth += t === '\\left' ? 1 : -1
      k++
      continue
    }
    if (OPEN.has(t)) depth++
    else if (CLOSE.has(t) && --depth < 0) return null
    if (depth > 0) continue
    if (t === '=' || INTEGRALS.has(t)) return null
    const d = afterD(toks, k)
    if (d >= 0 && letterAt(toks, d)) break
  }
  let body = toks.slice(from, k)
  const order: Token[][] = []
  let end = k
  for (let p = k; ; ) {
    const d = afterD(toks, p)
    const found = d < 0 ? null : letterAt(toks, d)
    if (!found) break
    order.push(found.letter)
    end = found.next
    p = skip(toks, end)
    if (toks[p] === '\\wedge' || toks[p] === '\\land') p = skip(toks, p + 1)
  }
  const n = size ?? loops!.length
  const key = (l: Token[]) => l.filter((t) => t !== '{' && t !== '}').join('')
  if (order.length !== n || new Set(order.map(key)).size !== n || n > LETTERS.length) return null
  const all = loops ?? order.map((letter) => ({ letter, radius: ['1'] }))
  if (!all.every((l) => order.some((o) => key(o) === key(l.letter)))) return null
  // 内側の d が内側の円の文字なら、今までの読みのまま
  if (chained && order.every((o, j) => key(o) === key(all[n - 1 - j].letter)) && all.every((l) => l.letter.length === 1)) return null
  if (tight(body).length === 0) body = ['1']
  const names: Token[] = []
  for (const l of all) {
    const own = l.letter.length === 1 && LETTERS.includes(l.letter[0])
    const free = own ? l.letter[0] : LETTERS.find((v) => !names.includes(v) && !body.some((t, j) => t === v && body[j + 1] !== '_') && !all.some((o) => o.letter.length === 1 && o.letter[0] === v))
    if (!free) return null
    names.push(free)
    if (!own) body = renamed(body, l.letter, free)
  }
  return { loops: all.map((l, j) => ({ sub: ['|', names[j], '|', '=', ...l.radius], letter: names[j] })), body, end }
}
