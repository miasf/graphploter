// 情報理論の式の縦棒を、計算エンジンが読む形に（core/src/textbook/information.rs）
//
// | 書き方 | 直した形 |
// |---|---|
// | D(P\|Q)・D_{\mathrm{KL}}(P\,\|\,Q)・D(P||Q)・\operatorname{KL}(P\Vert Q) | D(P\parallel Q)（‖ はノルムの括弧ではない） |
// | H(X|Y)・I(X;Y|Z) | H(X\mid Y)・I(X;Y\mid Z)（| は絶対値ではない） |
// | X\to Y\to Z（マルコフ連鎖。行の全体のとき） | X\perp Z\mid Y |
// | \operatorname*{argmax}_\theta（範囲を略したギリシャ文字） | \operatorname*{argmax}_{\theta\in\mathbb R}（名前 argmax_theta ではない。略した範囲は実数の全体） |

const BAR = String.raw`(?:\\middle\s*)?(?:\\\||\\Vert(?![A-Za-z])|\\parallel(?![A-Za-z])|\\mid\s*\\mid(?![A-Za-z])|\|\s*\|)`
const SPACE = String.raw`(?:\s|\\[,;:! ])*`
const KL = String.raw`\\(?:mathrm|text|operatorname|mathsf)\s*\{\s*KL\s*\}`
const HEAD = String.raw`(?<![A-Za-z\\])D(?:\s*_\s*(?:\{\s*(?:KL|${KL})\s*\}|${KL}))?|${KL}`
/** 分布 1 つ: P・p_X・P_{XY}・P_XP_Y・p_\theta */
const LAW = String.raw`[A-Za-z](?:\s*_\s*(?:[A-Za-z\d]|\\[a-z]+|\{[^{}]*\}))?(?:\s*(?:\\otimes|\\times)?\s*[A-Za-z]\s*_\s*(?:[A-Za-z\d]|\{[^{}]*\}))?`
const DIVERGENCE = new RegExp(`(${HEAD})\\s*(?:\\\\left\\s*)?\\(${SPACE}(${LAW})${SPACE}${BAR}${SPACE}(${LAW})${SPACE}(?:\\\\right\\s*)?\\)`, 'g')

const VARIABLE = String.raw`[A-Z](?:\s*_\s*(?:\d|\{\d+\}))?`
const LIST = `${VARIABLE}(?:\\s*[,;]\\s*${VARIABLE})*`
const GIVEN = new RegExp(`(?<![A-Za-z\\\\])([HI])\\s*(\\\\left\\s*)?\\(\\s*(${LIST})\\s*(?:\\\\middle\\s*)?\\|\\s*(${LIST})\\s*(\\\\right\\s*)?\\)`, 'g')

const ARROW = String.raw`\s*\\(?:to|rightarrow|longrightarrow)(?![A-Za-z])\s*`
const CHAIN = new RegExp(`^\\s*([U-Z])${ARROW}([U-Z])${ARROW}([U-Z])\\s*$`)

const ARGUMENT = /(\\operatorname\*?\s*\{\s*arg\s*(?:\\,)?\s*(?:min|max)\s*\}(?:\s*\\limits)?|\\arg\s*\\(?:min|max)(?:\s*\\limits)?)\s*_\s*(?:\{\s*(\\[a-z]+)\s*\}|(\\[a-z]+))/g

export function informationBars(source: string): string {
  const latex = source.includes('arg') ? source.replace(ARGUMENT, (_, head, v, w) => String.raw`${head}_{${v ?? w}\in\mathbb R}`) : source
  if (!/\||\\(?:Vert|parallel|to|rightarrow|longrightarrow|mid)(?![A-Za-z])/.test(latex)) return latex
  const chain = CHAIN.exec(latex)
  if (chain !== null && new Set(chain.slice(1)).size === 3) return String.raw`${chain[1]}\perp ${chain[3]}\mid ${chain[2]}`
  return latex
    .replace(DIVERGENCE, (_, _head, p, q) => String.raw`D\left(${p}\parallel ${q}\right)`)
    .replace(GIVEN, (_, h, l, a, b, r) => String.raw`${h}${l ?? ''}(${a}\mid ${b}${r ?? ''})`)
}
