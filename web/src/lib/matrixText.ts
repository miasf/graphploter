// 行列の式の書き方（文書 37 の LN1）のうち、LaTeX の字句の並びだけで決まるもの。latex.ts が使う。行列かどうかの読み分けは、計算エンジン
// （core/src/views/matrix_language.rs）がする
type Token = string

const SPACE = /^(?:\s+|\\[,;:! ]|\\quad|\\qquad|~)$/
const LARGE = /^[A-Z]$/

/** `^` の位置 k から、転置 `^{\mathsf T}`・`^\top`・`^{\top}`・`^T` が続くか */
function transposed(toks: Token[], k: number): boolean {
  if (toks[k] !== '^') return false
  const inner: Token[] = []
  if (toks[k + 1] !== '{') inner.push(toks[k + 1] ?? '')
  else for (let j = k + 1, depth = 0; j < toks.length; j++) {
    if (toks[j] === '{') depth++
    else if (toks[j] === '}' && --depth === 0) break
    inner.push(toks[j])
  }
  return /^(?:T|\\top|\\intercal)$/.test(inner.filter((t) => !SPACE.test(t) && !/^(?:[{}]|\\(?:mathsf|mathrm|intop|operatorname|text))$/.test(t)).join(''))
}

/**
 * 成分が全部 1 のベクトル `A\mathbf 1`・`\mathbf 1^{\mathsf T}`（大きさは計算エンジンが周りから決める）→ 名前 `{ones}`。
 * 行のどこかで、大文字の名前（と、そのべき・転置）の直後に書いたか、転置が付いていれば、その行の添字の無い太字の 1 は全部ベクトル。
 * そうでなければ、数の 1 と、指示関数 `\mathbf 1_A` のまま
 */
export function onesVectors(toks: Token[]): Token[] {
  const at: number[] = []
  let vector = false
  for (let k = 0; k < toks.length; k++) {
    if (!/^\\(?:mathbf|boldsymbol|bm)$/.test(toks[k])) continue
    const braced = toks[k + 1] === '{'
    if (toks[braced ? k + 2 : k + 1] !== '1' || braced && toks[k + 3] !== '}') continue
    const end = k + (braced ? 4 : 2)
    if (toks[end] === '_') continue
    at.push(k)
    let before = k - 1
    while (before >= 0 && SPACE.test(toks[before])) before--
    // A^{2}・A^{\mathsf T} の後ろ
    if (toks[before] === '}') {
      let depth = 0
      while (before >= 0) {
        if (toks[before] === '}') depth++
        else if (toks[before] === '{' && --depth === 0) break
        before--
      }
      if (toks[before - 1] === '^' || toks[before - 1] === '_') before -= 2
    }
    vector ||= LARGE.test(toks[before] ?? '') || transposed(toks, end)
  }
  if (!vector) return toks
  const out: Token[] = []
  for (let k = 0; k < toks.length; k++) {
    if (!at.includes(k)) {
      out.push(toks[k])
      continue
    }
    out.push('\\operatorname', '{', ...'ones', '}')
    k += toks[k + 1] === '{' ? 3 : 1
  }
  return out
}

/**
 * 行列の後ろの添字の、行と列の書き方（コンマで分けた 2 つ）。番号 `1,2`・全部 `:`・選んだ番号 `\{1,3\}` を、`@submat` の引数
 * （番号の式・0・リスト）に。`plain` なら、番号だけの組 `A_{1,2}` も受ける（かっこの後ろ）。どちらでもなければ null
 */
export function matrixIndex(parts: Token[][], read: (toks: Token[]) => string, plain: boolean): string | null {
  if (parts.length !== 2) return null
  let special = plain
  const out: string[] = []
  for (const part of parts) {
    const p = part.filter((t) => !SPACE.test(t) && t !== '\\left' && t !== '\\right')
    if (p.length === 0) return null
    if (p.length === 1 && p[0] === ':') {
      out.push('0')
      special = true
    } else if (/^\\(?:\{|lbrace)$/.test(p[0]) && /^\\(?:\}|rbrace)$/.test(p[p.length - 1])) {
      const inner = p.slice(1, -1).join('')
      if (!/^\d+(?:,\d+)*$/.test(inner)) return null
      out.push(`[${inner}]`)
      special = true
    } else {
      if (p.some((t) => ['=', '<', '>', '\\in', '\\le', '\\leq', '\\ge', '\\geq', '\\ne', '\\neq', '\\mid', '|', ':', '\\hat'].includes(t))) return null
      const text = read(part).trim()
      if (!text || text.includes('∞')) return null
      out.push(text)
    }
  }
  return special ? out.join(',') : null
}
