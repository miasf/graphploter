// 1 行に並べた定義 `p=0.99, q=0.01`・`a=(1,2), b=(3,4)`・`f(x)=x^2, g(x)=x^3` の名前（計算エンジンの core/src/many_definitions.rs と同じ決まり）。
// 画面は、ほかの行に渡す定義と、変わったときに計算し直す行を決めるのに使う。座標の `x=1, y=2`・初期値 `y(0)=1`・漸化式は並べた定義でない

import { ENGINE_NAMES } from './autoNames.ts'

const ENGINE_NAME_SET = new Set(ENGINE_NAMES)

/** 名前にできない文字（座標・定数・媒介変数・角度。計算エンジンの definable） */
const NOT_DEFINABLE = /^(?:[xyzwei]|w\d+|[tuv]|t\d+|theta|phi|rho)$/
/** 関数なら名前にできる文字（計算エンジンの callable） */
const CALLABLE = /^(?:[uvwt]|theta|phi|rho)$/
/** 組み込みの記号と同じ字の関数（計算エンジンの own_letters.rs）→ 計算エンジンの名前 */
const OWN_LETTERS: Record<string, string> = { pi: 'pi', gamma: 'Gamma', zeta: 'zeta', dirac: 'delta', e: 'e', i: 'i' }

const HEAD = /^\s*(?:([A-Za-z])_?(\d*)|\{(\w+)\}_?(\d*)|(pi|gamma|zeta|dirac|sigma|tau|mu|nu|theta|phi|rho|psi))\s*(?:\(\s*((?:[A-Za-z]\w*|\{\w+\})(?:\s*,\s*(?:[A-Za-z]\w*|\{\w+\}))*)\s*\))?\s*=(.+)$/s

/** 括弧の外のコンマで分ける */
function pieces(text: string): string[] {
  const out: string[] = []
  let depth = 0
  let from = 0
  for (let k = 0; k < text.length; k++) {
    if ('([{⦃⟦⟪'.includes(text[k])) depth++
    else if (')]}⦄⟧⟫'.includes(text[k])) depth--
    else if (text[k] === ',' && depth === 0) {
      out.push(text.slice(from, k))
      from = k + 1
    }
  }
  out.push(text.slice(from))
  return out
}

/** 括弧の外の文字だけ */
function outside(text: string): string {
  let depth = 0
  return [...text].filter((c) => {
    if ('([{⦃⟦⟪'.includes(c)) depth++
    else if (')]}⦄⟧⟫'.includes(c)) depth--
    else return depth === 0
    return false
  }).join('')
}

/** 右辺が仮引数を 1 つでも使うか（exp の x は数えない） */
function uses(right: string, args: string[]): boolean {
  const words = right.replace(/[A-Za-z]{2,}/g, (w) => (ENGINE_NAME_SET.has(w) ? ' ' : w))
  return args.some((a) => words.includes(a.replace(/[{}]/g, '')))
}

/**
 * 組み込みの記号と同じ字の関数の定義 `pi (x,y)=x`・`gamma (t)=(…)` の、計算エンジンの名前。右辺が引数を使わない `pi (x)=3` と、
 * 自分自身を使う `gamma (x)=x gamma (x-1)` は方程式なので null
 */
export function ownLetterName(source: string): string | null {
  const m = /^\s*(pi|gamma|zeta|dirac)\s*\(\s*([A-Za-z]\w*(?:\s*,\s*[A-Za-z]\w*)*)\s*\)\s*=([^=<>]+)$/.exec(source)
  if (!m || !uses(m[3], m[2].split(',').map((a) => a.trim()))) return null
  if (m[1] !== 'pi' && new RegExp(`(?<![A-Za-z{])${m[1]}(?![A-Za-z}])`).test(m[3])) return null
  return OWN_LETTERS[m[1]]
}

/** 並べた定義の行の、名前の全部（並べた定義の行でなければ空） */
export function definedNames(source: string): string[] {
  if (!source.includes(',') || (source.match(/=/g)?.length ?? 0) < 2 || /^\s*@|["~:]/.test(source)) return []
  const parts = pieces(source)
  if (parts.length < 2) return []
  const names: string[] = []
  for (const part of parts) {
    const m = HEAD.exec(part)
    if (!m || /[=<>≤≥≠∈∉⇒⇔]/.test(outside(m[7])) || m[7].trim() === '') return []
    const word = m[5]
    const name = m[1] !== undefined ? m[1] + m[2] : m[3] !== undefined ? m[3] + m[4] : (OWN_LETTERS[word] ?? word)
    if (m[6] !== undefined) {
      const args = m[6].split(',').map((a) => a.trim())
      if (new Set(args).size !== args.length || args.includes(name)) return []
      const special = word !== undefined ? word in OWN_LETTERS : name in OWN_LETTERS && m[1] !== undefined
      if (special ? !uses(m[7], args) : NOT_DEFINABLE.test(name) && !CALLABLE.test(name)) return []
    } else {
      const vector = /^\s*\(/.test(m[7]) && pieces(m[7].trim().slice(1, -1)).length > 1 && outside(m[7]).trim() === ''
      // 引数の無い \pi=…・\Gamma=… は定義でない（{gamma} は γ）
      if (word !== undefined && word in OWN_LETTERS) return []
      if (NOT_DEFINABLE.test(name) && !(vector && CALLABLE.test(name))) return []
    }
    if (names.includes(name)) return []
    names.push(name)
  }
  return names
}
