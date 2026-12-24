// 確率積分の書き方（文書 41 の CG5）を、計算エンジンの命令にする。latex.ts の Converter が、\int を読む所で見る。
//
//   \int_0^T f\,dW_t       → @ito(t,W,0,T)(f)     左の端の値で足す（伊藤）
//   \int_0^T f\circ dW_t   → @strat(t,W,0,T)(f)   両端の平均で足す（ストラトノビッチ）
//
// d の後の文字に、時刻の添字が付いているものだけ。\int_0^T 2W\,dW は、W が決めた変数かもしれないので、ふつうの積分の文で送り、
// 計算エンジン（core/src/views/stochastic.rs）が式の一覧を見て決める。W_t が何の過程かも、そちらで決める

type Token = string

const SPACES = new Set([' ', '\\,', '\\;', '\\:', '\\!', '\\ ', '~', '\\quad', '\\qquad', '\\thinspace', '\\medspace', '\\thickspace', '\\enspace', '\\negthinspace'])
const OPEN = new Set(['{', '(', '[', '\\{', '\\lbrack', '\\begin'])
const CLOSE = new Set(['}', ')', ']', '\\}', '\\rbrack', '\\end'])
const INTEGRALS = new Set(['\\int', '\\intop', '\\smallint', '\\oint'])
const UPRIGHT = new Set(['\\mathrm', '\\operatorname'])

export interface StochasticIntegral {
  lo: Token[]
  hi: Token[]
  body: Token[]
  /** 積む過程の名前と、時刻の文字 */
  name: string
  time: string
  /** \circ が付いているか */
  middle: boolean
  /** 読み終わった位置 */
  end: number
}

/** 位置 p の「d + 文字」（\mathrm{d}W も）の、文字の位置 */
function differential(toks: Token[], p: number): number | null {
  const d = toks[p] === 'd' || toks[p] === '\\differentialD' ? p + 1 : UPRIGHT.has(toks[p]) && toks[p + 1] === '{' && toks[p + 2] === 'd' && toks[p + 3] === '}' ? p + 4 : null
  if (d === null) return null
  let k = d
  while (SPACES.has(toks[k] ?? '')) k++
  return /^[A-Za-z]$/.test(toks[k] ?? '') ? k : null
}

/** 文字の位置 k の後ろの、時刻の添字 `_t`・`_{t}` と、次の位置 */
function subscript(toks: Token[], k: number): { time: string; next: number } | null {
  if (toks[k + 1] !== '_') return null
  if (/^[a-z]$/.test(toks[k + 2] ?? '')) return { time: toks[k + 2], next: k + 3 }
  return toks[k + 2] === '{' && /^[a-z]$/.test(toks[k + 3] ?? '') && toks[k + 4] === '}' ? { time: toks[k + 3], next: k + 5 } : null
}

/** \int の後ろ（端は head に読んである）が確率積分なら、その部分 */
export function stochasticAt(toks: Token[], start: number, head: { sub: Token[] | null; sup: Token[] | null; k: number }): StochasticIntegral | null {
  if (!head.sub?.length || !head.sup?.length || head.k < start) return null
  let depth = 0
  let inner = 0
  for (let p = head.k; p < toks.length; p++) {
    const t = toks[p]
    if (OPEN.has(t) && !(UPRIGHT.has(toks[p - 1]) && toks[p + 1] === 'd')) depth++
    else if (CLOSE.has(t) && !(toks[p - 1] === 'd' && toks[p - 2] === '{' && UPRIGHT.has(toks[p - 3]))) {
      if (depth-- === 0) return null
    }
    if (depth !== 0) continue
    if (INTEGRALS.has(t)) inner++
    const at = differential(toks, p)
    if (at === null) continue
    if (inner > 0) {
      inner--
      p = at
      continue
    }
    const sub = subscript(toks, at)
    if (!sub) return null
    let end = p
    while (end > head.k && SPACES.has(toks[end - 1])) end--
    const middle = toks[end - 1] === '\\circ'
    if (middle) end--
    return { lo: head.sub, hi: head.sup, body: toks.slice(head.k, end), name: toks[at], time: sub.time, middle, end: sub.next }
  }
  return null
}

/** 計算エンジンの文 */
export function stochasticText(s: StochasticIntegral, text: (t: Token[]) => string): string {
  return ` @${s.middle ? 'strat' : 'ito'}(${s.time},${s.name},${text(s.lo)},${text(s.hi)})(${text(s.body) || '1'}) `
}
