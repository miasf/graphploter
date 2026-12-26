// 成分の多い組・並びの値の表示（(1/√n, …, 1/√n) が 8192 成分など）。全部を数式にすると、MathLive の字句の上限で例外になり、横にも読めない

/** これより多い成分は、間を … にする */
export const MOST_PARTS = 60
const HEAD = 12
const TAIL = 2

/** 外側の括弧 1 組の中の、いちばん外のコンマで分けた成分。括弧 1 組の形でなければ null */
export function outerParts(latex: string): { open: string; parts: string[]; close: string } | null {
  const s = latex.trim()
  const open = /^(?:\\left\s*)?(?:\(|\[|\\\{|\\lbrace)/.exec(s)?.[0]
  const close = /(?:\\right\s*)?(?:\)|\]|\\\}|\\rbrace)$/.exec(s)?.[0]
  if (!open || !close || open.length + close.length > s.length) return null
  const body = s.slice(open.length, s.length - close.length)
  const parts: string[] = []
  let depth = 0
  let from = 0
  for (let i = 0; i < body.length; i++) {
    const c = body[i]
    if (c === '\\') {
      const word = /^\\(?:[a-zA-Z]+|.)/s.exec(body.slice(i, i + 24))?.[0] ?? c
      if (word === '\\{' || word === '\\lbrace') depth++
      else if (word === '\\}' || word === '\\rbrace') depth--
      i += word.length - 1
    } else if ('([{'.includes(c)) depth++
    else if (')]}'.includes(c)) depth--
    else if (c === ',' && depth === 0) {
      parts.push(body.slice(from, i))
      from = i + 1
    }
    // 途中で外側の括弧が閉じる: (a)(b) の形で、組ではない
    if (depth < 0) return null
  }
  if (depth !== 0) return null
  parts.push(body.slice(from))
  return { open, parts, close }
}

/** 成分が多すぎる組なら、始めの 12 個と終わりの 2 個だけにした式と、成分の数。そうでなければ null */
export function shortened(latex: string): { latex: string; count: number } | null {
  // ふつうの長さの式は調べない
  if (latex.length < 2 * MOST_PARTS) return null
  const p = outerParts(latex)
  if (!p || p.parts.length <= MOST_PARTS) return null
  return { latex: `${p.open}${[...p.parts.slice(0, HEAD), '\\ldots', ...p.parts.slice(-TAIL)].join(',')}${p.close}`, count: p.parts.length }
}
