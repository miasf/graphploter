// 公理だけで決めた演算の行 (a⋆b)⋆c=a⋆(b⋆c)・a⋆e=a・a⋆a^(-1)=e（文書 43 の OP6）を、計算エンジン用の文の形だけで見分ける。
// 決めるのは計算エンジン（core/src/structure/theory.rs）。ここは、何行も集まって 1 つの演算を決めるので、
// - 隠した行・まだ計算していない行も、ほかの行へ渡す
// - 並びの順（初めの行・新しい定数の出る行が公理）が要るので、自分の行も入れて渡す
// ために、行の名前（演算の記号）を返す。形の決まりは theory.rs の読み手と同じにする

import { operationDefinition } from './operationText.ts'

const GREEK = 'alpha|beta|gamma|delta|varepsilon|epsilon|lambda|mu|sigma|tau|phi|psi'
/** 宣言が無くてもほかの意味のある記号（⊕・∘ など）と、代数の行の記号は入れない */
const SIGN = String.raw`(?:[⋆⋄⊞⊠⊘]|\{[A-Za-z]+\})(?:_\(\w+\))?`
const NAME = String.raw`(?:(?:${GREEK}|[a-z])(?:_\(?[A-Za-z0-9]+\)?)?|[01](?![\d.]))`
const TOKEN = new RegExp(String.raw`\s*(?:(\^\(\s*[-−]\s*1\s*\))|\^\(\s*(${SIGN})\s*(?:[1-9]|1[0-2])\s*\)|(${SIGN})|(${NAME})|([()=,]))\s*`, 'y')
const CONSTANT = /^(?:[01e]|e_.*|varepsilon|epsilon)$/
const COORDINATES = new Set(['x', 'y', 'z'])

interface Law {
  sign: string | null
  letters: Set<string>
  inverse: boolean
  strong: boolean
}

/** 行の頭の `@law(…)` と `@forall(…)` を外す */
function bare(source: string): string {
  let t = source.trim().replace(/^@law\((?:axiom|ask)\)/, '').trim()
  let bound = false
  for (let m = /^@forall\(([a-z](?:_\d+)?)\)[\s,]*/.exec(t); m; m = /^@forall\(([a-z](?:_\d+)?)\)[\s,]*/.exec(t)) {
    t = t.slice(m[0].length)
    bound = true
  }
  // ∀a,b,c (…) の最後の文字は、括弧の前に残って届く
  return bound ? t.replace(/^[a-z] (?=\()/, '') : t
}

/** 等式の行の、記号と文字。形が違えば null */
function read(source: string): Law | null {
  const text = bare(source)
  if (!text.includes('=')) return null
  const out: Law = { sign: null, letters: new Set(), inverse: false, strong: false }
  let operand = false
  let depth = 0
  let sides = 1
  let ops = 0
  let most = 0
  TOKEN.lastIndex = 0
  let at = 0
  while (at < text.length) {
    TOKEN.lastIndex = at
    const m = TOKEN.exec(text)
    if (!m) return null
    at = TOKEN.lastIndex
    const [, inverse, power, sign, name, mark] = m
    if (inverse !== undefined || power !== undefined) {
      if (!operand) return null
      if (inverse !== undefined) out.inverse = true
      else ops++
    } else if (name !== undefined) {
      if (operand) return null
      operand = true
      if (!CONSTANT.test(name)) out.letters.add(name)
    } else if (sign !== undefined || mark === '=' || mark === ',') {
      if (!operand || (mark !== undefined && depth !== 0)) return null
      operand = false
      if (sign !== undefined) ops++
      if (mark === '=' && ++sides > 2) return null
      if (mark === ',') {
        if (sides !== 2) return null
        most = Math.max(most, ops)
        ops = 0
        sides = 1
      }
    } else if (mark === '(') {
      if (operand) return null
      depth++
    } else {
      if (!operand || --depth < 0) return null
    }
    const own = power ?? sign
    if (own !== undefined) {
      if (out.sign !== null && out.sign !== own) return null
      out.sign = own
    }
  }
  if (!operand || depth !== 0 || sides !== 2) return null
  most = Math.max(most, ops)
  out.strong = out.sign !== null && out.letters.size > 0 && (most >= 3 || [...out.letters].some((n) => !COORDINATES.has(n)))
  return out.sign !== null || (out.inverse && out.letters.size > 0) ? out : null
}

const page = (sign: string) => {
  const m = /^(.*?)(?:_\((\w+)\))?$/.exec(sign)!
  return (m[2] ?? '') + m[1].replace(/[{}]/g, '')
}

/** 公理の行にできる形か（⚙ の「公理にする」の印 `@law(…)` を付けてよいか） */
export const isOperationLaw = (source: string) => read(source) !== null

/**
 * 行ごとの、公理だけの演算の記号（ちがう行は null）。`sources` は計算エンジン用の文（変換できない行は null）。
 * `taken` は、ほかの行かスライダーが決めた名前
 */
export function operationAxiomNames(sources: readonly (string | null)[], taken: ReadonlySet<string>): (string | null)[] {
  const laws = sources.map((s) => (s === null ? null : read(s)))
  if (!laws.some((l) => l?.strong)) return sources.map(() => null)
  // 式の無い宣言 @op(⋆;A×A;A) は、公理の行と一緒に使える
  const declared = new Set(sources.flatMap((s) => (s === null || /^@op\([^)]*(?:\(\w+\)[^)]*)?\)\s*$/.test(s.trim()) ? [] : [operationDefinition(s)])))
  const carriers = sources.filter((s): s is string => s !== null && /=\s*\(.*,/.test(s)).map((s) => s.replace(/ /g, ''))
  const free = (l: Law) => [...l.letters].every((n) => !taken.has(n.replace(/[_()]/g, '')) && !taken.has(n))
  const theories = new Map<string, boolean>()
  for (const l of laws) {
    if (l === null || l.sign === null || !l.strong || !free(l)) continue
    const sign = l.sign
    if (declared.has(page(sign)) || carriers.some((c) => c.includes(`,${sign}`) && !laws[sources.indexOf(c)])) continue
    theories.set(sign, laws.some((o) => o !== null && o.sign === sign && o.inverse))
  }
  const inverse = [...theories].find(([, inv]) => inv)?.[0]
  return laws.map((l) => {
    if (l === null || !free(l)) return null
    if (l.sign !== null) return theories.has(l.sign) ? page(l.sign) : null
    return inverse === undefined ? null : page(inverse)
  })
}
