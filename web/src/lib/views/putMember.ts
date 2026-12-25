// 波括弧に並べた集まりの LaTeX に、元を書き足す（有限の位相の行のボタン「{1, 2} を T の行に足す」。文書 42 の ST6。core/src/views/finite_topology/draw.rs）

const CLOSE = /(?:\\right\s*)?\\\}(?=(?:\\right\s*)?\)?\s*$)/

/** 行の最後の波括弧の並び `\{…\}` の終わりに `member` を足す。並びで終わらない行・条件で書いた集合は null */
export function putMember(latex: string, member: string): string | null {
  const m = CLOSE.exec(latex)
  if (!m) return null
  // 対応する開き括弧を探し、空の並びかと、条件（\mid）で書いたかを見る
  let depth = 0
  for (let k = m.index - 1; k > 0; k--) {
    if (latex[k - 1] !== '\\') continue
    if (latex[k] === '}') depth++
    else if (latex[k] === '{' && depth-- === 0) {
      const inner = latex.slice(k + 1, m.index)
      if (hasCondition(inner)) return null
      return latex.slice(0, m.index) + (inner.trim() === '' ? '' : ',') + member + latex.slice(m.index)
    }
  }
  return null
}

/** 波括弧の外に \mid があるか */
function hasCondition(inner: string): boolean {
  let depth = 0
  for (const m of inner.matchAll(/\\\{|\\\}|\\mid(?![a-z])/g)) {
    if (m[0] === '\\{') depth++
    else if (m[0] === '\\}') depth--
    else if (depth === 0) return true
  }
  return false
}
