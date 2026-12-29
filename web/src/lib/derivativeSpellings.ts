// 微分の、字の順や位置だけが違う書き方を、latex.ts がもう読む書き方にそろえる（LaTeX → LaTeX。読む形が無ければ、そのまま返す）。
//
// | 書き方 | そろえた形 |
// |---|---|
// | 片側の \partial_+f(a) | f'_+(a) |
// | 導関数の片側の微分 (f')'_+(0)・(f')_+'(0) | D_+f'(0) |
// | プライムと文字の添字 f'_x(1,2)・f''_{xy}(1,2) | f_{x}(1,2)・f_{xy}(1,2) |
// | 引数の番号を続けた D_1D_2f(0,0) | \partial_1\partial_2f(0,0) |
// | 括弧の外の片側 \left(\frac{\partial f}{\partial x}\right)_+(0,3) | \frac{\partial^+f}{\partial x}(0,3) |
//
// | 演算子の累乗 \left(\frac{d}{dx}\right)^2 | \frac{d^2}{dx^2} |
// | \left. の無い縦棒 f'(x)|_{x=3}・\Big|_{x=3} | \left.f'(x)\right|_{x=3} |
// | 並べた積分記号 \int\!\!\int_{D} | \iint_{D} |
//
// 計算エンジンの側は core/src/derivatives/（spelled.rs・numbered.rs・sided.rs）

const FOUND = /\\partial\s*_\s*\{?\s*[+-]|\)\s*(?:\^\s*\{?\s*\\prime|'|_)|'\s*_|\^\s*\{\s*(?:\\prime\s*)+\}\s*_|D\s*_\s*\{?\s*\d\s*\}?\s*D/

/** 添字 `_x`・`_{xy}` の中身 */
const SUB = String.raw`_\s*(?:\{\s*([A-Za-z](?:\s*[A-Za-z])*)\s*\}|([A-Za-z]))`
const SIGN = String.raw`_\s*(?:\{\s*([+-])\s*\}|([+-]))`
const OPEN = String.raw`(?:\\left\s*)?\(`
const CLOSE = String.raw`(?:\\right\s*)?\)`

/** 縦棒 `|`・`\Big|`（前に \left・\right・\middle が無い）の後ろの添字に = がある所 */
const BAR = /(?<!\\(?:left|right|middle)\s*)(?:\\(?:big|Big|bigg|Bigg)[rl]?\s*)?(?:\||\\[rl]?vert(?![A-Za-z]))(?=\s*_\s*\{[^{}|]*=)/

/** 縦棒の前の、値を入れる式の始まり（かけ算でつながった 1 つの項） */
function termStart(text: string, end: number): number {
  let depth = 0
  let k = end - 1
  for (; k >= 0; k--) {
    const c = text[k]
    if (c === ')' || c === '}' || c === ']') depth++
    else if (c === '(' || c === '{' || c === '[') {
      if (--depth < 0) break
    } else if (depth === 0 && /[=+\-,;<>&]/.test(c)) break
    else if (depth === 0 && c === '\\' && /^\\(?:l?eq?|g?eq?|ne|neq|in|to|quad|qquad|land|lor|Rightarrow|Leftrightarrow|iff|colon|mid|approx|equiv)(?![A-Za-z])/.test(text.slice(k))) {
      const word = /^\\[A-Za-z]+/.exec(text.slice(k))![0]
      return k + word.length
    }
  }
  return k + 1
}

function barredValues(latex: string): string {
  const m = BAR.exec(latex)
  if (!m) return latex
  const start = termStart(latex, m.index)
  const body = latex.slice(start, m.index)
  // 中に縦棒があれば、絶対値の閉じかもしれない
  if (!body.trim() || body.includes('|')) return latex
  return `${latex.slice(0, start)}\\left.${body}\\right|${barredValues(latex.slice(m.index + m[0].length))}`
}

export function derivativeSpellings(source: string): string {
  const latex = barredValues(source)
    .replace(new RegExp(String.raw`${OPEN}\s*\\frac\s*\{\s*(d|\\partial)\s*\}\s*\{\s*\1\s*([A-Za-z])\s*\}\s*${CLOSE}\s*\^\s*(?:\{\s*(\w(?:\s*[+-]\s*\d)?)\s*\}|(\w))`, 'g'), (_, d, x, a, b) => {
      const gap = d === 'd' ? '' : ' '
      return `\\frac{${d}^{${a ?? b}}}{${d}${gap}${x}^{${a ?? b}}}`
    })
    .replace(/\\int(?:(?:\s|\\[!,;:])*\\int){1,2}(?=\s*_\s*(?:\{(?:[^{}]|\{[^{}]*\})*\}|[A-Z])\s*(?!\s*\^))/g, (run) => (run.match(/\\int/g)!.length === 2 ? '\\iint' : '\\iiint'))
  if (!FOUND.test(latex)) return latex
  return (
    latex
      .replace(new RegExp(String.raw`\\partial\s*${SIGN}\s*([A-Za-z])(?=\s*${OPEN})`, 'g'), (_, a, b, f) => `${f}'_{${a ?? b}}`)
      .replace(new RegExp(String.raw`${OPEN}\s*([A-Za-z])\s*'\s*${CLOSE}\s*(?:'\s*${SIGN}|${SIGN}\s*')`, 'g'), (_, f, a, b, c, d) => `D_{${a ?? b ?? c ?? d}}${f}'`)
      // プライムの数は、1 つか、添字の文字の数と同じ
      .replace(new RegExp(String.raw`(?<![A-Za-z\\])([A-Za-z])\s*('+)\s*${SUB}(?=\s*${OPEN})`, 'g'), (whole, f, primes, a, b) => {
        const by = (a ?? b).replace(/\s+/g, '')
        return primes.length === 1 || primes.length === by.length ? `${f}_{${by}}` : whole
      })
      .replace(/(?:D\s*_\s*(?:\{\s*[1-9]\s*\}|[1-9])\s*){2,}(?!D\s*_)(?=[A-Za-z](?![A-Za-z]))/g, (list) => list.replace(/D\s*_/g, '\\partial_'))
      .replace(
        new RegExp(String.raw`${OPEN}\s*\\frac\s*\{\s*(\\partial|d)\s*([A-Za-z])\s*\}\s*\{\s*(\\partial|d)\s*([A-Za-z])\s*\}\s*${CLOSE}\s*${SIGN}(?=\s*${OPEN})`, 'g'),
        (_, top, f, low, x, a, b) => `\\frac{${top}^{${a ?? b}}${f}}{${low} ${x}}`,
      )
  )
}
