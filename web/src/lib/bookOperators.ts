// 本で使う演算子の書き方を、`latexToText` が前から読める LaTeX に書き直す（記号の並びだけを見る。決まらない形は、そのまま）。

import { drawNotation } from './drawNotation.ts'

/** 因子の並びを終える命令（関係・区切り） */
const ENDS = /^\\(?:le|leq|leqslant|ge|geq|geqslant|ne|neq|approx|sim|to|in|quad|qquad|text|iff|implies|Rightarrow|Leftrightarrow|right|\})$/

/** `from` から始まる因子の並びの終わり（括弧の外の + − = , と、関係・区切りの命令の前） */
function factorsEnd(s: string, from: number): number {
  let depth = 0
  for (let k = from; k < s.length; k++) {
    const c = s[k]
    if (c === '\\') {
      const word = /^\\(?:[A-Za-z]+|[\s\S])/.exec(s.slice(k))?.[0] ?? c
      if (depth === 0 && ENDS.test(word)) return k
      if (word === '\\left') depth++
      else if (word === '\\right') depth--
      // \left( と \right) の括弧は、ここで数えたので飛ばす
      k += word.length - 1 + (word === '\\left' || word === '\\right' ? 1 : 0)
      continue
    }
    if ('{(['.includes(c)) depth++
    else if ('})]'.includes(c)) {
      if (depth === 0) return k
      depth--
    } else if (depth === 0 && /[=<>+\-,;]/.test(c)) return k
  }
  return s.length
}

const BOARD = String.raw`\\mathbb\s*(?:\{\s*([CR])\s*\}|([CR]))`
const SPECTRUM = new RegExp(
  String.raw`\\(?:operatorname|mathrm)\s*\{\s*Spec\s*\}\s*(?:_\s*(?:\{\s*${BOARD}\s*\}|${BOARD}))?\s*((?:\\left)?\()?\s*([A-Z])(?![A-Za-z])\s*((?:\\right)?\))?(?=\s*(=\s*(?:\\left\s*)?(?:\\\{|\\varnothing|\\emptyset))?)`,
  'g',
)

/**
 * - `\det_{\mathbb R}Df` → `\det Df`（実数の線型写像としての行列式。複素数の関数の Df は、計算エンジンが 2×2 にする）
 * - `X\sim\operatorname{Unif}\{1,2\}` → `X\sim U\{1,2\}`
 * - 独立の印 `X,Z\overset{\mathrm{iid}}{\sim}U(0,1)`・`\perp\!\!\!\perp` → `\sim`・`\perp`（[`drawNotation`]）
 * - `\mathbb Ee^{itX}` → `\mathbb{E}\left[e^{itX}\right]`（括弧を省いた平均。後ろの積の終わりまで）
 * - `\operatorname{Spec}_{\mathbb C}A` → `\{\lambda\in\mathbb C\mid\det(\lambda I-A)=0\}`（固有値の集合。体が書いてあるか、集合との等式のとき。
 *   ほかの Spec(A) は、利用者の名前のまま）
 */
export function bookOperators(latex: string): string {
  let out = drawNotation(latex)
  if (out.includes('\\det')) out = out.replace(new RegExp(String.raw`\\det\s*_\s*(?:\{\s*\\mathbb\s*(?:\{\s*R\s*\}|R)\s*\}|\\mathbb\s*(?:\{\s*R\s*\}|R))`, 'g'), '\\det ')
  if (out.includes('Unif')) out = out.replace(/(\\sim\s*)\\(?:operatorname|mathrm|text)\s*\{\s*(?:Unif|Uniform)\s*\}/g, '$1 U')
  // 後ろに大文字の乱数があるときだけ（名前としての \mathbb E と区別する）
  const mean = /\\mathbb\s*(?:\{\s*E\s*\}|E)\s*(?=e\s*\^|\\exp(?![A-Za-z])|[A-Z]|\\left\s*[|\\]|\\lvert|\|)/.exec(out)
  if (mean) {
    const from = mean.index + mean[0].length
    const end = factorsEnd(out, from)
    const body = out.slice(from, end).trim()
    if (/[A-Z]/.test(body.replace(/\\[A-Za-z]+/g, ' '))) out = `${out.slice(0, mean.index)}\\mathbb{E}\\left[${body}\\right]${out.slice(end)}`
  }
  if (out.includes('Spec')) {
    out = out.replace(SPECTRUM, (all: string, a, b, c, d, open, name, close, set) => {
      const field = a ?? b ?? c ?? d
      if ((!field && !set) || (open === undefined) !== (close === undefined)) return all
      return `\\left\\{\\lambda\\in\\mathbb{${field ?? 'C'}}\\mid\\det\\left(\\lambda I-${name}\\right)=0\\right\\}`
    })
  }
  return out
}
