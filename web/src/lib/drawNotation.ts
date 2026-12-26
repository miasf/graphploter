// 独立な乱数と、その並びの最大・最小の書き方（`\overset{\mathrm{iid}}{\sim}`・`\perp\!\!\!\perp`）を、`latexToText` が前から読める `\sim`・`\perp` に。
// 宣言した乱数は、名前と番号が違えば独立（core/src/views/random.rs）なので、「独立に」の印は書いても書かなくても同じ意味になる。

/** 「独立同分布」「独立」の印の中の文字（字体の命令・点・空白を除いて比べる） */
const MARKS = new Set(['iid', 'ind', 'indep', 'independent', '独立', '独立同分布'])

/** 波括弧 1 組（中に 2 段まで） */
const GROUP = String.raw`\{((?:[^{}]|\{(?:[^{}]|\{[^{}]*\})*\})*)\}`
const SIM = String.raw`(?:\{\s*\\sim\s*\}|\\sim(?![A-Za-z]))`
const ABOVE = new RegExp(String.raw`\\(?:overset|stackrel|underset)\s*${GROUP}\s*${SIM}`, 'g')
const BESIDE = new RegExp(String.raw`(?:\{\s*\\sim\s*\}|\\sim(?![A-Za-z]))\s*[_^]\s*${GROUP}`, 'g')
/** 行の終わりに言葉で書いた印 `X_k\sim U(0,1)\ \text{i.i.d.}`・`\text{（独立）}` */
const AFTER = /(\\sim(?![A-Za-z]).*?)\s*(?:\\[,;:! ]|\\q?quad(?![A-Za-z])|,|\s)*\(?\s*\\(?:text|mathrm|textrm|operatorname)\s*(\{[^{}]*\})\s*\)?\s*$/s

function isMark(text: string): boolean {
  return MARKS.has(text.replace(/\\(?:mathrm|text|textrm|textit|mathit|rm|operatorname|scriptscriptstyle|scriptstyle|displaystyle)(?![A-Za-z])|\\[,;:! ]|[{}\s.()（）~]/g, ''))
}

const DOTS = String.raw`\\(?:ldots|cdots|dots|dotsc|hdots)(?![A-Za-z])|…`
const TERM = String.raw`([A-Za-z])\s*_\s*(\{[^{}]*\}|\w)`
/** 並びの最大・最小 `\max(X_1,\ldots,X_n)`・`\min\{X_1,X_2,\ldots,X_n\}` */
const PICKED = new RegExp(
  String.raw`\\(max|min)(?![A-Za-z])\s*(?:\\left\s*)?(?:\(|\\\{|\\lbrace(?![A-Za-z]))\s*${TERM}\s*,((?:\s*[A-Za-z]\s*_\s*(?:\{\s*\d+\s*\}|\d)\s*,)*)\s*(?:${DOTS})\s*,\s*${TERM}\s*(?:\\right\s*)?(?:\)|\\\}|\\rbrace(?![A-Za-z]))`,
  'g',
)

/** 番号の並びの最大・最小を、番号の範囲 `\max_{1\le i\le n}X_i` に（書いた番号が 1 つずつ増えていて、同じ文字のときだけ） */
function pickedRuns(latex: string): string {
  return latex.replace(PICKED, (all: string, op: string, name: string, first: string, middle: string, name2: string, last: string) => {
    const bare = (s: string) => s.replace(/^\{|\}$/g, '').trim()
    const from = Number(bare(first))
    const more = [...middle.matchAll(/([A-Za-z])\s*_\s*\{?\s*(\d+)/g)]
    if (!Number.isInteger(from) || name !== name2 || more.some((m, k) => m[1] !== name || Number(m[2]) !== from + k + 1)) return all
    // 番号の文字は、並びの文字・終わりの番号と重ならないもの
    const index = ['i', 'j', 'k', 'l'].find((c) => c !== name && !bare(last).includes(c)) ?? 'i'
    return `\\${op}_{${from}\\le ${index}\\le ${bare(last)}}${name}_{${index}}`
  })
}

/** 独立の印を外した行。印が無い行・ほかの字が載った記号は、そのまま */
export function drawNotation(latex: string): string {
  let out = latex
  if (out.includes('\\sim')) {
    const plain = (all: string, over: string) => (isMark(over) ? '\\sim ' : all)
    out = out.replace(ABOVE, plain).replace(BESIDE, plain)
    out = out.replace(AFTER, (all: string, row: string, mark: string) => (isMark(mark) ? row : all))
  }
  if (/\\(?:max|min)(?![A-Za-z])/.test(out)) out = pickedRuns(out)
  // 独立の記号 ⫫: \perp を 2 つ重ねて書く
  if (/\\perp|⫫|\\Perp|\\upmodels/.test(out)) {
    const thin = String.raw`(?:\\!|\\mspace\s*\{[^{}]*\}|\\mkern\s*-?\d+(?:\.\d+)?\s*mu|\\hspace\s*\{[^{}]*\}|\s)*`
    out = out
      .replace(new RegExp(String.raw`\\(?:mathrel|mathbin)\s*\{\s*\\perp${thin}\\perp\s*\}`, 'g'), '\\perp ')
      .replace(new RegExp(String.raw`\\perp${thin}\\perp(?![A-Za-z])`, 'g'), '\\perp ')
      .replace(/⫫|\\Perp(?![A-Za-z])|\\upmodels(?![A-Za-z])/g, '\\perp ')
  }
  return out
}
