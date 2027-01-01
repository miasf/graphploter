// 2 つ以上の記号にまたがる番号の（反）対称化 \partial_{[i}F_{jk]}=0・\nabla_{[i}R_{jk]lm}=0 を、括弧 1 つの番号に集める:
// \left(\partial_{i}F_{jk}\right)_{[ijk]}。括弧の番号がどれも中の式にあるとき、core の any_tensor/read.rs（mixed）が、番号の文字を並べ替えた和と読む

/** 番号の文字 1 つ: 英小文字かギリシャ文字の命令 */
const LETTER = String.raw`(?:\\(?:alpha|beta|gamma|delta|kappa|lambda|mu|nu|rho|sigma|tau)(?![A-Za-z])\s*|[a-z]\s*)`
/** 番号の付く頭: 演算 \partial・\nabla か名前 */
const HEAD = String.raw`(?:\\[A-Za-z]+|[A-Za-z])`
const MIXED = new RegExp(String.raw`(${HEAD})\s*_\s*\{\s*(?:\\left)?\[\s*(${LETTER}+)\}\s*((?:${HEAD}\s*_\s*(?:${LETTER}|\{\s*${LETTER}+\})\s*)*)(${HEAD})((?:\s*\^\s*(?:[a-z]|\{[^{}]*\}))?(?:\{\})?)\s*_\s*\{\s*(${LETTER}+?)(?:\\right)?\]\s*(${LETTER}*)\}`, 'g')
const letters = (s: string) => [...s.matchAll(new RegExp(LETTER, 'g'))].map((m) => m[0].trim())
const joined = (v: readonly string[]) => v.map((x) => (x.startsWith('\\') ? `${x} ` : x)).join('').trim()

/** 質量 × 4 元速度 mu_\mu（字のまま続けると、命令の無い mu は μ と読まれる） */
const MASS = /(?<![A-Za-z\\])mu(?=\s*(?:_|\^)\s*\{?\s*\\(?:alpha|beta|mu|nu|lambda|rho|sigma)(?![A-Za-z]))/g

export function gatherBrackets(latex: string): string {
  latex = latex.replace(MASS, 'm\\,u')
  if (!/_\s*\{\s*(?:\\left)?\[/.test(latex) || !latex.includes(']')) return latex
  return latex.replace(MIXED, (_all, op: string, first: string, between: string, name: string, raised: string, last: string, rest: string) => {
    // 間の記号の番号は動かさない
    const moved = [...letters(first), ...letters(last)]
    return `\\left(${op}_{${joined(letters(first))}}${between}${name}${raised}_{${joined([...letters(last), ...letters(rest)])}}\\right)_{[${joined(moved)}]}`
  })
}
