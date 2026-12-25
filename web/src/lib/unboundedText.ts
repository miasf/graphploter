// 無限の側の、行の全体の形で決まる書き方（文書 42 の ST9）を、計算エンジンの文に。
// - `… \text{ in }\mathbb Q_2`・`…\quad(\mathbb Q_2)` → ` @padicin(2) …`（等号と収束を p 進の距離で読む）
// - `\varprojlim_{n}\mathbb Z/p^n\mathbb Z` → ` @invlim(n) ℤ/p^(n)ℤ`、`x\in\varprojlim…`・`(a_1,a_2,\dots)\in\varprojlim…` → `… ∈ @invlim(n) …`
// - `\exists f\colon A\to B`（全単射・単射・全射の言葉か矢印の形つき）→ ` @mapexists(bijective;A;B) `
// 当てはまらない行は null（ふつうの変換へ）

const R = String.raw
const GAP = R`(?:\s|~|\\[ ,;:!]|\\q?quad(?![A-Za-z]))*`
const RATIONALS = R`\\mathbb\s*(?:\{\s*Q\s*\}|Q)\s*_\s*(?:\{\s*(\d+|[a-z])\s*\}|(\d|[a-z]))`
const PLACE = new RegExp(R`^(.*[^\\\s])${GAP}(?:\\text(?:rm)?\s*\{\s*in\s*\}${GAP}${RATIONALS}|(?:\\left)?\(${GAP}(?:\\text(?:rm)?\s*\{\s*in\s*\})?${GAP}${RATIONALS}${GAP}(?:\\right)?\))${GAP}$`, 's')
const LIMIT = new RegExp(R`\\varprojlim\s*(?:_\s*(?:\{([^{}]*)\}|([a-z])))?${GAP}(?:\\left)?\(?${GAP}\\mathbb\s*(?:\{\s*Z\s*\}|Z)\s*/\s*(\d+|[a-z]|\{[^{}]*\})\s*\^\s*(?:\{\s*([a-z])\s*\}|([a-z]))\s*\\mathbb\s*(?:\{\s*Z\s*\}|Z)${GAP}(?:\\right)?\)?`)
const ARROWS: Record<string, string> = { to: 'any', rightarrow: 'any', longrightarrow: 'any', hookrightarrow: 'injective', rightarrowtail: 'injective', twoheadrightarrow: 'surjective' }
const KINDS: [RegExp, string][] = [[/全単射|bijecti/, 'bijective'], [/単射|injecti/, 'injective'], [/全射|surjecti/, 'surjective']]

export function unboundedRow(latex: string, convert: (latex: string) => string): string | null {
  if (latex.includes('\\mathbb') && /_/.test(latex)) {
    const m = PLACE.exec(latex)
    if (m) return ` @padicin(${m[2] ?? m[3] ?? m[4] ?? m[5]}) ${convert(m[1]).trim()}`
  }
  if (latex.includes('\\varprojlim')) {
    const m = LIMIT.exec(latex)
    if (!m) return null
    const [before, after] = [latex.slice(0, m.index), latex.slice(m.index + m[0].length)]
    if (after.trim() !== '') return null
    const text = `@invlim(${m[4] ?? m[5]}) ℤ/${m[3].replace(/[{}\s]/g, '')}^(${m[4] ?? m[5]})ℤ`
    if (before.trim() === '') return ` ${text}`
    const row = /^(.*?)\\(in|notin)(?![A-Za-z])\s*$/s.exec(before)
    if (!row) return null
    return `${sequence(row[1], convert)}${row[2] === 'in' ? '∈' : '∉'} ${text}`
  }
  // 全部の座標が同じ写像 f(x)=(x,x,\\dots)
  const same = /^\s*([a-zA-Z])\s*(?:\\left)?\(\s*([a-z])\s*(?:\\right)?\)\s*=\s*(?:\\left)?\((.*),\s*\\(?:dots|ldots|cdots)\s*(?:\\right)?\)\s*$/s.exec(latex)
  if (same) {
    const items = same[3].split(',').map((t) => t.trim())
    if (items.length > 1 && items.every((t) => t === same[2])) return `${same[1]}(${same[2]})= @seqof(n) (${same[2]})`
  }
  if (/^\s*\\exists/.test(latex)) {
    const m = new RegExp(R`^\s*\\exists\s*([a-zA-Z]|\\[a-z]+)\s*(?::|\\colon(?![A-Za-z]))(.*?)\\(to|rightarrow|longrightarrow|hookrightarrow|rightarrowtail|twoheadrightarrow|xrightarrow)(?![A-Za-z])(.*)$`, 's').exec(latex)
    if (!m) return null
    let kind = ARROWS[m[3]] ?? 'any'
    let to = m[4]
    if (m[3] === 'xrightarrow') {
      const over = /^\s*\{([^{}]*)\}(.*)$/s.exec(to)
      if (!over || !/\\(?:sim|cong)/.test(over[1])) return null
      kind = 'bijective'
      to = over[2]
    }
    const said = /^(.*?)(?:,|\\[ ,;:]|\\q?quad|\s|\\left\(|\()*\\text(?:rm)?\s*\{([^{}]*)\}\s*(?:\\right\)|\))?\s*$/s.exec(to)
    if (said) {
      const found = KINDS.find(([word]) => word.test(said[2]))
      if (!found) return null
      kind = found[1]
      to = said[1]
    }
    return ` @mapexists(${kind};${convert(m[2]).trim()};${convert(to).trim()}) `
  }
  return null
}

/** 逆極限の元: 列 `(1,3,3,11,\dots)`・式で決めた列 `(a_n)`・数 */
function sequence(latex: string, convert: (latex: string) => string): string {
  const listed = /^\s*(?:\\left)?\((.*),\s*\\(?:dots|ldots|cdots)\s*(?:\\right)?\)\s*$/s.exec(latex)
  return listed ? `(${convert(listed[1]).trim()},…)` : convert(latex).trim()
}
