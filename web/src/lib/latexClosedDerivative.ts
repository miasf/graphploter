/**
 * 関数の名前まで書いた微分 \frac{df}{dx}・\frac{\partial r}{\partial u} は、そこで閉じた 1 つの値。後ろに積が続くとき、
 * 計算エンジンの `@diff(x) f` は直後の積の全部に掛かる（\frac{d}{dx}f(x)g(x) の読み）ので、括弧で包んで掛かる所を f だけにする。
 *
 * | 式 | 前の読み | 今 |
 * |---|---|---|
 * | \frac{df}{dx}g(x) | (f g)'（か、f(g(x)) の微分） | f'(x) g(x) |
 * | \frac{\partial r}{\partial u}\times\frac{\partial r}{\partial v} | \partial_u(r\times r_v) | r_u\times r_v |
 *
 * 後ろに積が続かない微分の文は、今までと同じ（括弧を付けない）。後ろの括弧 `(…)` は、点での値か掛ける式かがここでは決まらないので、触らない。
 */

const SPACE = new Set([' ', '~', '\\,', '\\!', '\\;', '\\:', '\\ ', '\\quad', '\\>'])
const SIGNS = new Set(['\\cdot', '\\times', '*', '/', '^'])
/** 因子の始まりになる命令（関数・根号・分数・ほかの微分） */
const FACTORS = /^\\(?:frac|dfrac|tfrac|sqrt|sin|cos|tan|cot|sec|csc|sinh|cosh|tanh|arcsin|arccos|arctan|ln|log|exp|nabla|partial|Delta|operatorname|alpha|beta|gamma|lambda|mu|theta|phi|varphi|omega|rho|sigma|tau|kappa|pi|vec|mathbf|boldsymbol|dot|ddot)$/

const skip = (toks: string[], k: number) => {
  while (SPACE.has(toks[k] ?? '')) k++
  return k
}

/** k 番目から後ろに、掛ける式か割る式・肩が続くか */
export function productFollows(toks: string[], k: number): boolean {
  k = skip(toks, k)
  const t = toks[k] ?? ''
  if (SIGNS.has(t)) return true
  // 微分の dx が続く形（\frac{\partial f}{\partial x}\,dx）は、形式・積分の読みのまま
  if (t === 'd' && /^(?:[A-Za-z]|\\[a-z]+)$/.test(toks[skip(toks, k + 1)] ?? '')) return false
  return /^[A-Za-z0-9]$/.test(t) || FACTORS.test(t)
}

/** 微分の文 `@diff(u) r` を、後ろに積が続くときだけ閉じる。微分する式が座標の文字だけ（\frac{dy}{dx}）・式の無い \frac{d}{dx} は、そのまま */
export function closedDerivative(text: string | null, toks: string[], k: number): string | null {
  if (text === null) return null
  const m = /^\s*(?:@diff\([^()]*\)\s*)+(\{\w+\}|[A-Za-z]\w*)\s*(\([^()]*\))?\s*$/.exec(text)
  if (!m || (/^[xyzt]$/.test(m[1]) && !m[2]) || !productFollows(toks, k)) return text
  return ` (${text.trim()}) `
}

/**
 * \partial_ur\times\partial_vr・\partial_xf\,\partial_yg の、演算子を掛ける式の終わり: 名前（と引数の括弧）の後ろが × か、次の偏微分のとき、その番号。
 * ほか（\partial_xfg・\partial_xf\cdot g）は、今までどおり右の積の全部に掛かるので null
 */
export function partialOperandEnd(toks: string[], k: number): number | null {
  k = skip(toks, k)
  if (toks[k] === '{') return null
  if (!/^(?:[A-Za-z]|\\(?:gamma|phi|varphi|psi|sigma))$/.test(toks[k] ?? '')) return null
  let end = k + 1
  if (toks[end] === '(') {
    let depth = 0
    do {
      if (toks[end] === '(') depth++
      else if (toks[end] === ')') depth--
      end++
    } while (depth > 0 && end < toks.length)
    if (depth > 0) return null
  }
  let next = skip(toks, end)
  if (toks[next] === '\\times') return end
  if (toks[next] === '\\cdot') next = skip(toks, next + 1)
  return toks[next] === '\\partial' && toks[skip(toks, next + 1)] === '_' ? end : null
}
