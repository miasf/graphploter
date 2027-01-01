// 命題の文字だけの行の矢印: p\to q・p\leftrightarrow q・(p\to q)\equiv(\lnot p\lor q)。
//
// 計算エンジンの「ならば」「同値」（⇒・⇔）にする。極限 f(x)\to1・写像 f\colon A\to B・合同式 a\equiv b\pmod n とは、行が
// 「1 文字の名前（p_1 も）と論理の記号と括弧」だけかどうかで分ける。矢印しか無い行は、命題によく使う文字（p, q, r, s, P, Q, R, S）だけ。
// p\supset q は、集合かもしれないので、ほかの行の名前を知っている計算エンジンが決める（core の textbook/short_rows/propositions.rs）

import { statementArrows } from './statementArrows.ts'

const ARROWS: Record<string, string> = {
  '\\to': '\\Rightarrow', '\\rightarrow': '\\Rightarrow', '\\longrightarrow': '\\Rightarrow',
  '\\leftrightarrow': '\\Leftrightarrow', '\\longleftrightarrow': '\\Leftrightarrow',
}
/** 命題の文字に付く記号（これがあれば、名前は命題） */
const JOINS = new Set(['\\land', '\\wedge', '\\lor', '\\vee', '\\lnot', '\\neg', '\\oplus', '\\uparrow', '\\downarrow', '\\barwedge', '\\veebar', '\\top', '\\bot'])
const IMPLIES = new Set(['\\Rightarrow', '\\implies', '\\Longrightarrow', '\\Leftarrow', '\\impliedby', '\\iff', '\\Leftrightarrow', '\\Longleftrightarrow', '\\supset'])
const SPACES = new Set(['\\,', '\\;', '\\:', '\\!', '\\ ', '\\quad', '\\left', '\\right'])
const TOKEN = /\\(?:[A-Za-z]+|[^A-Za-z])|\s+|[\s\S]/g

/** 行の頭の ∀p,q・∀p,q∈{⊤,⊥} の並び */
const HEAD = /^(?:\s*\\(?:forall|exists)\s*[A-Za-z](?:\s*,\s*[A-Za-z])*(?:\s*\\in\s*(?:\\left)?\\\{\s*\\(?:top|bot)\s*,\s*\\(?:top|bot)\s*(?:\\right)?\\\})?(?:\s|\\[ ,;:!]|\\quad|[,:.])*)+/

/** 命題の行なら、矢印を ⇒・⇔ にした LaTeX。ほかの行は、そのまま */
export function propositionArrows(latex: string): string {
  const head = HEAD.exec(latex)?.[0] ?? ''
  const read = head === '' ? arrows(latex) : head + arrows(latex.slice(head.length))
  return read === latex ? statementArrows(latex) : read
}

function arrows(latex: string): string {
  if (!/\\(?:to|(?:long)?rightarrow|(?:long)?leftrightarrow|equiv)(?![A-Za-z])/.test(latex)) return latex
  const toks = latex.match(TOKEN) ?? []
  const names: string[] = []
  let [ways, joins, same] = [0, 0, 0]
  for (let k = 0; k < toks.length; k++) {
    const t = toks[k]
    if (/^\s+$/.test(t) || SPACES.has(t) || /^[()[\]{}]$/.test(t)) continue
    if (/^[A-Za-z]$/.test(t)) {
      names.push(t)
      // 文字が並ぶ pq は積
      const next = toks.slice(k + 1).find((s) => !/^\s+$/.test(s) && !SPACES.has(s))
      if (next !== undefined && /^[A-Za-z({[]$/.test(next)) return latex
      continue
    }
    if (t === '_' && names.length > 0) {
      const index = /^(?:\s*\{\s*\d+\s*\}|\s*\d)/.exec(toks.slice(k + 1).join(''))
      if (!index) return latex
      for (let left = index[0].length; left > 0; left -= toks[++k].length);
      continue
    }
    if (t in ARROWS) ways++
    else if (t === '\\equiv') same++
    else if (JOINS.has(t)) joins++
    else if (!IMPLIES.has(t)) return latex
  }
  if (ways + same === 0 || names.length === 0) return latex
  const usual = names.every((n) => /[pqrsPQRS]/.test(n))
  // ≡ だけの行は、合同・恒等かもしれない
  if (joins === 0 && (!usual || ways === 0)) return latex
  return toks.map((t) => (t in ARROWS ? `${ARROWS[t]} ` : t === '\\equiv' ? '\\Leftrightarrow ' : t)).join('')
}
