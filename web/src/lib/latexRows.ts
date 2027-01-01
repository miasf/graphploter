// 2 つ以上の式を 1 度に貼り付けた文を、1 つずつの式に分ける。
//
// | 貼り付けた文 | 読み |
// |---|---|
// | `$y=x^2$`・`\[…\]`・align などの囲みが 2 つ以上（間は改行・カンマ・「と」・and だけ） | 囲みごとに 1 つの式 |
// | 改行で区切った `y=x^2` と `y=2x+1`（どの行にも関係の記号がある。または、どの行にも無く、1 行ずつ読める） | 1 行に 1 つの式 |
// | 改行の後が `=…`・`+…`、行の終わりが `=`・`+`・カンマ、波括弧・環境の途中 | 1 つの式の続き（分けない） |
// | 囲みの間に文章がある | 分けない（文章を捨てると意味が変わる。latex.ts が案内を出す） |
import { latexToSetText } from './latex.ts'

const DISPLAY = 'equation|align|gather|multline|eqnarray|flalign|alignat|displaymath|math|aligned|gathered|split|cases'
const WRAPPED = new RegExp(String.raw`\$\$[\s\S]+?\$\$|\$(?:\\.|[^$\\])+\$|\\\[[\s\S]+?\\\]|\\\([\s\S]+?\\\)|\\begin\s*\{((?:${DISPLAY})\*?)\}[\s\S]+?\\end\s*\{\1\}`, 'g')
/** 囲みの間に書いてよい字（ほかの字があれば文章） */
const BETWEEN = /^(?:\s|[.,;:、。，．；：・]|and|および|及び|と|\\(?:[,;: ]|quad|qquad|newline|par|\\))*$/

const RELATION = /[=<>≤≥≠∈∼≡]|\\(?:lt|gt|leq?|geq?|leqslant|geqslant|leqq|geqq|neq?|in|notin|sim|equiv|approx|subset|subseteq|supset|supseteq|cong|simeq|to|rightarrow|mapsto|Rightarrow|Leftrightarrow|iff|implies|mid|perp|parallel)(?![A-Za-z])/
const GOES_ON = /^(?:[=<>≤≥≠≡+*/^_&,;)\]}×·]|\\(?:leq?|geq?|leqslant|geqslant|leqq|geqq|neq?|equiv|approx|cdot|times|pm|mp|cup|cap|land|lor|wedge|vee|Rightarrow|Leftrightarrow|iff|implies|to|rightarrow|in|right|end|quad|qquad|text|mid|limits)(?![A-Za-z])|\\[,;:\]})])/
const UNFINISHED = /(?:[=<>≤≥≠≡+\-−*/^_&,(\[{×·]|\\(?:leq?|geq?|neq?|equiv|approx|cdot|times|pm|mp|cup|cap|land|lor|wedge|vee|Rightarrow|Leftrightarrow|iff|implies|to|rightarrow|in|left|frac|sqrt|quad|qquad|mid)|\\\\)$/

/** 波括弧の中を除いた文（関係の記号が、式のいちばん外にあるかを見る） */
function outermost(latex: string): string {
  let s = latex.replace(/\\[{}]/g, ' ')
  for (let before = ''; before !== s; ) {
    before = s
    s = s.replace(/\{[^{}]*\}/g, ' ')
  }
  return s
}

/** 波括弧・環境・\left … \right が閉じているか */
function closed(latex: string): boolean {
  const count = (re: RegExp) => latex.match(re)?.length ?? 0
  const s = latex.replace(/\\[{}\\]/g, ' ')
  const braces = (s.match(/\{/g)?.length ?? 0) - (s.match(/\}/g)?.length ?? 0)
  return braces <= 0 && count(/\\begin\s*\{/g) <= count(/\\end\s*\{/g) && count(/\\left(?![A-Za-z])/g) <= count(/\\right(?![A-Za-z])/g) && count(/\\\[/g) <= count(/\\\]/g)
}

const readable = (latex: string) => {
  try {
    return latexToSetText(latex).trim() !== ''
  } catch {
    return false
  }
}

/** 2 つ以上の式に分けられれば、その並び（囲みは付いたまま）。1 つの式・分け方の決められない文なら null */
export function separateFormulas(source: string): string[] | null {
  const text = source.replace(/\r\n?/g, '\n').trim()
  if (!/\n|\$|\\[\](]|\\end/.test(text)) return null
  const wrapped = [...text.matchAll(WRAPPED)]
  if (wrapped.length > 1) {
    let from = 0
    for (const m of wrapped) {
      if (!BETWEEN.test(text.slice(from, m.index))) return null
      from = m.index + m[0].length
    }
    return BETWEEN.test(text.slice(from)) ? wrapped.map((m) => m[0]) : null
  }
  if (wrapped.length === 1 && wrapped[0][0].length === text.length) return null
  const rows: string[] = []
  for (const line of text.split('\n').map((l) => l.trim()).filter((l) => l !== '' && !l.startsWith('%'))) {
    const last = rows.at(-1)
    const signed = /^[-−]/.test(line) && !RELATION.test(outermost(line))
    if (last !== undefined && (signed || GOES_ON.test(line) || UNFINISHED.test(last) || !closed(last))) rows[rows.length - 1] = `${last}\n${line}`
    else rows.push(line)
  }
  if (rows.length < 2 || rows.some((r) => r.includes('$') || !closed(r))) return null
  const related = rows.filter((r) => RELATION.test(outermost(r))).length
  return related === rows.length || (related === 0 && rows.every(readable)) ? rows : null
}
