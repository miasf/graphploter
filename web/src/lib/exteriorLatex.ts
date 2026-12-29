/**
 * 外積代数の教科書の書き方（文書 40 の EA2）を、計算エンジンの文に。
 *
 * どれも `latex.ts` の今までの読みでは誤りになる形だけを受ける。行の一部を仮の名前に置き換えて、残りは今までの変換に任せ、
 * 出てきた文の仮の名前を戻す（行の種類ごとの読みを、ここに書き写さないため）:
 *
 * | 書き方 | 計算エンジンの文 |
 * |---|---|
 * | `\langle v\otimes v\mid v\in V\rangle` | `{ideal}(v⊗v∣v∈V)` |
 * | `K\langle e_1,e_2\rangle/(e_i^2,\ e_ie_j+e_je_i)` | `{freealgebra}(e_1,e_2)/{ideal}(…)` |
 * | `\bigoplus_{r\ge0}V^{\otimes r}` | `@bigoplus(r,0,∞) V^(⊗r)` |
 * | `\forall z\in\Lambda^nV,\ …` | `@forall(z∈{Lambda}^(n)V) …` |
 * | `c\,\mathrm{id}_{\Lambda^2V}` | `c {id}` |
 */

/** `open` の位置の括弧に合う閉じ括弧の、次の位置（合わなければ -1） */
function closing(s: string, open: number, a: string, b: string): number {
  let depth = 0
  for (let i = open; i < s.length; i++) {
    if (s.startsWith(a, i)) depth++
    else if (s.startsWith(b, i) && --depth === 0) return i + b.length
  }
  return -1
}

const LAMBDA = '(?:\\\\Lambda|\\\\bigwedge(?:\\\\nolimits)?)'
/** 上付き `^2`・`^{n}` */
const RAISED = '\\s*\\^\\s*(?:\\{[^{}]*\\}|[A-Za-z0-9])'

/** 仮の名前（1 文字の大文字）を、式に出ていない字から選ぶ */
function spare(latex: string, count: number): string[] | null {
  const free = [...'QJHGFUWXYZRPNMLOKDCBEAS'].filter((c) => !new RegExp(`(?<![A-Za-z\\\\])${c}|${c}(?![A-Za-z])`).test(latex))
  return free.length >= count ? free.slice(0, count) : null
}

/** 外積代数の行なら、計算エンジンの文。ほかの行は null（`convert` は今までの変換） */
export function exteriorRow(latex: string, convert: (latex: string) => string): string | null {
  // パフィアン \mathrm{Pf}(A)（積分の前の Pf は、有限部分の印のまま）
  const named = latex.replace(/\\(?:mathrm|text|textrm|mathop)\s*\{\s*([Pp]f)\s*\}(?!\s*(?:\\left\s*)?\(?\s*\\int)/g, '\\operatorname{$1}')
  if (named !== latex) return convert(named)
  if (!/\\otimes|\\Lambda|\\bigwedge|\\langle/.test(latex)) return null
  let row = latex.replace(/\\left\s*\\langle/g, '\\langle').replace(/\\right\s*\\rangle/g, '\\rangle')
  const parts: string[] = []
  /** 後で文に戻す塊（仮の名前の番号） */
  const keep = (text: string) => `\u{e000}${parts.push(text) - 1}\u{e001}`

  // K⟨e_1,…,e_n⟩ / (関係, …)
  const free = /(?<![A-Za-z\\])(?:[A-Z]|\\mathbb\s*(?:\{\s*[RQC]\s*\}|[RQC]))\s*\\langle\s*(e_[^\\]*(?:\\(?:ldots|dots|cdots)[^\\]*)?)\\rangle\s*\/\s*/.exec(row)
  if (free) {
    const at = free.index + free[0].length
    const rest = row.slice(at).replace(/^\\left\s*/, '')
    const lead = row.slice(at).length - rest.length
    const angle = rest.startsWith('\\langle')
    const end = angle ? closing(rest, 0, '\\langle', '\\rangle') : rest.startsWith('(') ? closing(rest, 0, '(', ')') : -1
    if (end > 0) {
      const inner = rest.slice(angle ? '\\langle'.length : 1, end - (angle ? '\\rangle'.length : 1)).replace(/\\right\s*$/, '')
      row = row.slice(0, free.index) + keep(`{freealgebra}(${convert(free[1])})/{ideal}(${items(inner).map(convert).join(',')})`) + row.slice(at + lead + end)
    }
  }

  // 両側イデアル ⟨v⊗v ∣ v∈V⟩・⟨e_i⊗e_i, e_i⊗e_j+e_j⊗e_i⟩（内積 ⟨a, b⟩ と分けるため、⊗ のあるものだけ）
  for (let at = row.indexOf('\\langle'); at >= 0; at = row.indexOf('\\langle', at + 1)) {
    const end = closing(row, at, '\\langle', '\\rangle')
    if (end < 0) break
    const inner = row.slice(at + '\\langle'.length, end - '\\rangle'.length)
    if (!inner.includes('\\otimes')) continue
    const [gens, condition, ...more] = inner.split(/\\mid(?![A-Za-z])|\\vert(?![A-Za-z])|∣|\|/)
    if (more.length > 0) continue
    // テンソルの内積 ⟨T, u⊗v⊗w⟩: 2 つだけで条件が無く、割る所 …/⟨…⟩ でも、名前を付けた I=⟨a⊗b, b⊗a⟩ でもない
    const two = items(gens)
    if (condition === undefined && two.length === 2 && !/\/\s*$/.test(row.slice(0, at)) && (two.some((t) => !t.includes('\\otimes')) || !/^\s*[A-Z]\s*=\s*$/.test(row.slice(0, at))) && !/(?<![A-Za-z])e_/.test(gens)) continue
    const where = condition === undefined ? '' : `∣${items(condition).map(convert).join(',')}`
    row = row.slice(0, at) + keep(`{ideal}(${items(gens).map(convert).join(',')}${where})`) + row.slice(end)
  }

  // テンソル代数・外積代数の次数ごとの直和
  row = row.replace(/\\bigoplus\s*_\s*\{\s*([A-Za-z])\s*(?:\\geq?(?:slant)?\s*|≥\s*)0\s*\}(?=\s*(?:\\[,;! ]\s*)*(?:[A-Z]\s*\^\s*\{\s*\\otimes|\\Lambda|\\bigwedge))/g, '\\bigoplus_{$1=0}^{\\infty}')

  // 恒等写像 id_V・id。Λ の行だけ（ほかの行の \mathrm{id} は、今までの読み）
  if (/\\Lambda|\\bigwedge/.test(row)) {
    row = row.replace(new RegExp(`\\\\(?:mathrm|operatorname|text|textrm)\\s*\\{\\s*id\\s*\\}(?:\\s*_\\s*(?:\\{(?:[^{}]|\\{[^{}]*\\})*\\}|[A-Za-z]))?`, 'g'), '\\operatorname{id}')
  }

  // ∀・∃ の範囲 Λ^n V・Λ^n(ℝ^4)
  row = row.replace(new RegExp(`(\\\\(?:forall|exists|nexists)\\s*(?:\\\\(?:alpha|beta|gamma|eta|theta|zeta|xi|omega|varphi|phi|psi)|[^\\\\])*?\\\\in\\s*)(${LAMBDA}(?:${RAISED})?\\s*(?:(?:\\\\left\\s*)?\\(\\s*(?:[A-Z]|\\\\mathbb\\s*\\{?[A-Z]\\}?(?:${RAISED})?)\\s*(?:\\\\right\\s*)?\\)|[A-Z]|\\\\mathbb\\s*\\{?[A-Z]\\}?(?:${RAISED})?))`, 'g'), (_whole, head: string, space: string) => head + keep(convert(space).trim()))

  if (parts.length === 0) return row === latex.replace(/\\left\s*\\langle/g, '\\langle').replace(/\\right\s*\\rangle/g, '\\rangle') ? null : convert(row)
  const names = spare(latex, parts.length)
  if (!names) return null
  let text = convert(row.replace(/\u{e000}(\d+)\u{e001}/gu, (_w, k: string) => ` ${names[Number(k)]} `))
  names.forEach((n, k) => {
    text = text.replace(new RegExp(`(?<![A-Za-z{@_])${n}(?![A-Za-z}])`, 'g'), () => parts[k])
  })
  return text
}

/** 括弧の外の `,` で分ける（空白の命令は除く） */
function items(latex: string): string[] {
  const out = ['']
  let depth = 0
  for (const c of latex.replace(/\\[,;:! ]|\\q?quad(?![A-Za-z])/g, ' ')) {
    if ('({['.includes(c)) depth++
    else if (')}]'.includes(c)) depth--
    if (c === ',' && depth === 0) out.push('')
    else out[out.length - 1] += c
  }
  return out.map((s) => s.trim()).filter((s) => s !== '')
}
