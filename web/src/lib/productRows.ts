/**
 * 構造定数で決めた積（計算エンジンの core/src/products.rs）の行のうち、ほかの行の読みを決めるもの: 行ごとの名前。
 * 何行も集まって 1 つの積を決めるので、同じ名前の行がいくつあってもよい（axiomRows.ts と同じ扱い）。どの行が本当に決まりかは
 * 計算エンジンが決めるので、ここでは字の形だけを見る。
 *
 * | 行 | 名前 |
 * |---|---|
 * | `e_1e_2=e_3,e_2e_1=-e_3`・`e_(i)e_(j)=@sumset(k; ⊤) C_(ij)^(k)e_(k)`・`e^(2)=s` | e |
 * | `[e_1,e_2]=e_3` | e |
 * | `E_(ij)E_(kl)=@cdiff(jk) E_(il)` | E |
 * | `C_11^(1)=1,C_12^(2)=1`・`C_(ij)^(k)=@cdiff(i+j,k)`（積の行が使う C だけ） | C |
 * | `u=2e_1+e_2`（積の行があるとき） | u |
 */

import { ENGINE_NAMES } from './autoNames.ts'

const WORDS = new RegExp(`(?<![A-Za-z])(?:${ENGINE_NAMES.filter((n) => n.length > 1).sort((a, b) => b.length - a.length).join('|')})(?![A-Za-z])`, 'g')
const INDEX = String.raw`(?:_\d+|_\((?:[^()]|\([^()]*\))*\))`
/** 基底の元どうしの積だけの左辺 `e_1e_2`・`{vec_e}_1 {vec_e}_2`・`e_1^(2)`。1 番目が基底の文字 */
const PRODUCT = new RegExp(String.raw`^\s*(?:\{vec_)?([A-Za-z])\}?${INDEX}(?:\^\(2\)|\s*(?:\{vec_)?\1\}?${INDEX})\s*=(.*)$`)
/** 係数 `C_11^(2)`・`C_(ij)^(k)` */
const COEFFICIENT = new RegExp(String.raw`(?:\{(\w+)\}|(?<![A-Za-z{@])([A-Za-z]))\s*(?:_\d\d|_\((?:[^()])*\))\^\([^()]*\)`, 'g')

/** 積を決めた行の、基底の文字。積どうしの決まり `e_1e_2=-e_2e_1`（クリフォード）は null */
function product(text: string): string | null {
  if (/^@|[⦃⟦∧⊗]/.test(text)) return null
  if (/^\s*e\^\(2\)\s*=(?!.*(?:e\^|e_|=|@))/.test(text)) return 'e'
  // 括弧積 `[e_1,e_2]=e_3` は、中の 2 つを並べて書いたものとして見る
  const m = PRODUCT.exec(text.replace(/^\s*\[([^\[\]=]*)\](?=\s*=)/, (_, t: string) => t.replace(/,(?![^()]*\))/, ' ')))
  if (!m || /^[xyzt]$/.test(m[1])) return null
  const [, basis, right] = m
  // 数の番号だけの行は、e のほかでは、名前の付いた数の等式 a_1a_2=a_3・行列単位の等式 E_12E_21=E_11 とも読める
  if (basis !== 'e' && /_\d/.test(text.slice(0, text.indexOf('=')))) return null
  const unit = String.raw`(?:\{vec_)?${basis}\}?${INDEX}`
  const first = right.split(/,(?![^()]*\))/)[0]
  if (new RegExp(`${unit}[\\s*]*(?:${unit}|\\^)`).test(first)) return null
  // 文字の番号の決まりか、e・E の番号つきの並び
  return new RegExp(unit).test(first) || (/^\s*0\s*$/.test(first) && /[eE]/.test(basis)) ? basis : null
}

/** 積の決め方の行をつないだ文（変わったら、積を使う行を計算し直す目印）。無ければ null */
export function productRules(sources: readonly (string | null)[]): string | null {
  const rows = sources.filter((s): s is string => s !== null)
  if (!rows.some((s) => product(s) !== null)) return null
  const names = productNames(sources, new Set())
  if (names.every((n) => n === null)) return null
  return sources.filter((_, k) => names[k] !== null).join('\n')
}

/** 行ごとの名前。`taken` はスライダーの名前。積の決め方の行が無ければ、全部 null */
export function productNames(sources: readonly (string | null)[], taken: ReadonlySet<string>): (string | null)[] {
  const bases = sources.map((s) => (s === null ? null : product(s)))
  // 基底の文字の違う積は、別々の表
  const all = [...new Set(bases)].filter((b): b is string => b !== null && !taken.has(b)).map((b) => namesOf(sources, bases, b, taken))
  return sources.map((_, k) => all.map((names) => names[k]).find((n) => n !== null) ?? null)
}

/** 基底 `basis` の積の表に関わる行の名前 */
function namesOf(sources: readonly (string | null)[], bases: readonly (string | null)[], basis: string, taken: ReadonlySet<string>): (string | null)[] {
  const coefficients = new Set<string>()
  sources.forEach((s, k) => {
    if (s !== null && bases[k] !== null) for (const m of s.matchAll(COEFFICIENT)) coefficients.add(m[1] ?? m[2])
  })
  // 名前の付いた字・命令・関数の名前（sec など）を除いた文。続けて書いた `be` は b と e の積
  const plain = (t: string) => t.replace(/\{\w+\}|@\w+/g, (w) => (w === '{vec_e}' ? 'e' : ' ')).replace(WORDS, ' ')
  // e の累乗は、指数が整数のときだけ元（e^x は数の e）
  const unit = basis === 'e' ? /e(?!\^\((?!\d+\)))/ : new RegExp(`${basis}_`)
  // $e^2=1$ だけの一覧の e は、数のまま（ほかの行か右辺が、e を元として使うときだけ文字。計算エンジンの `letter_used` と同じ）
  const squares = (t: string) => /^\s*e\^\(2\)\s*=/.test(t)
  const letter = (t: string) => unit.test(plain(t)) && !/[xyzt]/.test(plain(t))
  if (sources.every((s, k) => bases[k] !== basis || (s !== null && squares(s))) && !sources.some((s) => s !== null && letter(squares(s) ? s.slice(s.indexOf('=')) : s))) return sources.map(() => null)
  const named = new Set<string>()
  const left = (s: string) => /^\s*(?:([A-Za-z])|\{(\w+)\})\s*=([^=]*)$/.exec(s)
  for (let grew = true; grew; ) {
    grew = false
    for (const s of sources) {
      const m = s === null ? null : left(s)
      const name = m && (m[1] ?? m[2])
      if (!m || !name || named.has(name) || taken.has(name) || /^[xyztei]$/.test(name)) continue
      const right = plain(m[3])
      if (unit.test(right) || [...named].some((n) => n.length === 1 && right.includes(n))) {
        named.add(name)
        grew = true
      }
    }
  }
  return sources.map((s, k) => {
    if (s === null) return null
    if (bases[k] === basis) return basis
    const m = left(s)
    const name = m && (m[1] ?? m[2])
    if (name && named.has(name)) return name
    // 係数の行の左辺
    const [c] = s.matchAll(COEFFICIENT)
    return c && s.slice(0, c.index).trim() === '' && /^\s*=/.test(s.slice(c.index + c[0].length)) && coefficients.has(c[1] ?? c[2]) ? (c[1] ?? c[2]) : null
  })
}
