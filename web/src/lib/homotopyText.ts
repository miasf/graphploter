// 代数的位相・極限・弱収束の記号を、計算エンジンの文に（読むのは core/src/homotopy.rs・core/src/weak_limits.rs）。
// - 同相でない `\not\cong`・`\ncong` → `≇`、ホモトピー同値でない `\not\simeq` → `≄`
// - 連結和 `T^2\#T^2` → `T^(2)⋕T^(2)`（`\#A` は、今までどおり個数）
// - 貼り合わせ `D^2\cup_fS^1` → `D^(2)∪_(f)S^(1)`、ファイバー積 `A\times_CB` → `A×_(C)B`
// - 添字の範囲の無い `X\coprod Y` → `X⨿Y`
// - 弱収束 `x_n\rightharpoonup x` → `x_(n)⇀x`
// - 帰納極限 `\varinjlim_nX_n` → `@colim(n) X_(n)`
// - 写像の列 `0\to A\xrightarrow{2}B\to C\to0` → `@sequence(0;;A;2;B;;C;;0)`（後ろの言葉は、そのまま続ける）
// - 空間を書いた収束 `f_k\to0\text{ in }L^2([0,1])` → `@tends((f_(k)),(0 in L^(2)([0,1])))`
// 記号の無い行は null（ふつうの変換へ）。変換は、読める仮の記号に置き換えて 1 度だけ頼み、できた文の中の字を戻す

const R = String.raw
const SIGNS = /\\(?:not\s*\\?(?:cong|simeq)|ncong|rightharpoonup|varinjlim|xrightarrow)(?![A-Za-z])|\\#|\\(?:cup|times)\s*_|\\coprod(?!\s*[_^])(?![A-Za-z])|\\to(?![A-Za-z])/

/** `{…}` か 1 つの記号 `f`・`\varphi` の終わり */
function argument(t: string, from: number): [string, number] | null {
  let k = from
  while (t[k] === ' ') k++
  if (t[k] === '{') {
    let depth = 0
    for (let j = k; j < t.length; j++) {
      if (t[j] === '{' && t[j - 1] !== '\\') depth++
      if (t[j] === '}' && t[j - 1] !== '\\' && --depth === 0) return [t.slice(k + 1, j), j + 1]
    }
    return null
  }
  const m = /^(?:\\[A-Za-z]+|[A-Za-z0-9])/.exec(t.slice(k))
  return m ? [m[0], k + m[0].length] : null
}

/** 図形・群の話と分かる記号があるか（`\#`・`\cup_` は、これがあるときだけ） */
const SPACES = /\\(?:pi|chi|tilde\s*\{?\s*H|cong|simeq|ncong|vee|Sigma)(?![A-Za-z])|H\s*[_^]|[SDT]\s*\^|\\mathbb\s*\{?\s*[RC]\s*\}?\s*(?:P|\\mathrm)|\\mathbb\s*\{\s*[RC]P/

export function homotopyRow(latex: string, convert: (latex: string) => string): string | null {
  // 自明な群 \pi_1(X)=\{e\}・H_1(X)\cong\{0\} は 0 と同じ
  const trivial = /^(.*(?:\\pi|H\s*\}?)\s*_.*\)\s*(?:=|\\cong(?![A-Za-z])))\s*(?:\\left\s*)?\\\{\s*[e01]\s*(?:\\right\s*)?\\\}\s*$/s.exec(latex)
  if (trivial) return homotopyRow(`${trivial[1]} 0`, convert) ?? convert(`${trivial[1]} 0`)
  if (!SIGNS.test(latex)) return null
  // 空間を書いた収束 f_k\to0\text{ in }L^2([0,1])（番号の文字は何でもよい）
  const placed = /^\s*([a-z]\s*_\s*(?:[a-z]|\{\s*[a-z]\s*\}))\s*\\(?:to|rightarrow)(?![A-Za-z])(.+?)\\text(?:rm)?\s*\{\s*in\s*\}(.+)$/s.exec(latex)
  if (placed) return ` @tends((${convert(placed[1]).trim()}),(${convert(placed[2]).trim()} in ${convert(placed[3]).trim()})) `
  const chain = sequence(latex, convert)
  if (chain !== null) return chain
  let t = latex
  const back: ((s: string) => string)[] = []
  // 1 つだけの否定の記号
  for (const [from, plain, shown, not] of [
    [/\\not\s*\\?cong(?![A-Za-z])|\\ncong(?![A-Za-z])/g, R`\cong `, '≅', '≇'],
    [/\\not\s*\\?simeq(?![A-Za-z])/g, R`\simeq `, '≃', '≄'],
  ] as const) {
    if ((t.match(from) ?? []).length === 1 && !new RegExp(plain.trim().replace('\\', '\\\\') + '(?![A-Za-z])').test(t.replace(from, ''))) {
      t = t.replace(from, plain)
      back.push((s) => s.replace(shown, not))
    }
  }
  if ((t.match(/\\rightharpoonup(?![A-Za-z])/g) ?? []).length === 1 && !/\\cong(?![A-Za-z])/.test(t)) {
    t = t.replace(/\\rightharpoonup(?![A-Za-z])/, R`\cong `)
    back.push((s) => s.replace(/\s*≅/, '⇀'))
  }
  if (/\\varinjlim(?![A-Za-z])/.test(t)) {
    const row = colimit(t, convert)
    return row === null ? null : back.reduce((s, f) => f(s), row)
  }
  // 積の仮の記号 ⨿ を使うもの（もとから ⨿ があれば、混ざるので使わない）
  if (!/\\amalg(?![A-Za-z])/.test(t)) {
    if (SPACES.test(t) && /(?:[A-Z]|\^\s*(?:\d|\{[^{}]*\})|\)|_\s*(?:\d|\{[^{}]*\}))\s*\\#\s*(?=[A-Z\\(])/.test(t)) {
      t = t.replace(/((?:[A-Z]|\^\s*(?:\d|\{[^{}]*\})|\)|_\s*(?:\d|\{[^{}]*\}))\s*)\\#\s*(?=[A-Z\\(])/g, (_, a: string) => R`${a}\amalg `)
      back.push((s) => s.replaceAll('⨿', '⋕'))
    } else if (/\\(?:cup|times)\s*_/.test(t)) {
      const m = /\\(cup|times)\s*_/.exec(t)!
      const under = argument(t, m.index + m[0].length)
      if (!under || (m[1] === 'cup' && !SPACES.test(t)) || /\\(?:cup|times)\s*_/.test(t.slice(under[1]))) return null
      t = R`${t.slice(0, m.index)}\amalg(${under[0]})\amalg ${t.slice(under[1])}`
      back.push((s) => s.replace(/\s*⨿\s*\((.*)\)\s*⨿\s*/, (_, x: string) => `${m[1] === 'cup' ? '∪' : '×'}_(${x.trim()})`))
    } else if (/\\coprod(?!\s*[_^])(?![A-Za-z])/.test(t)) {
      t = t.replace(/\\coprod(?!\s*[_^])(?![A-Za-z])/g, R`\amalg `)
    }
  }
  return t === latex ? null : back.reduce((s, f) => f(s), convert(t))
}

/** `\varinjlim_nX_n`（右辺・左辺のどちらか片方にあるもの） */
function colimit(latex: string, convert: (latex: string) => string): string | null {
  const m = /^(.*?)\\varinjlim(?![A-Za-z])\s*(?:_\s*(?:\{\s*([a-z])[^{}]*(?:\{[^{}]*\}[^{}]*)?\}|([a-z])))?(.*)$/s.exec(latex)
  if (!m || /\\varinjlim(?![A-Za-z])/.test(m[4])) return null
  const letter = m[2] ?? m[3] ?? /^\s*[A-Z]\s*_\s*\{?\s*([a-z])\s*\}?/.exec(m[4])?.[1]
  if (!letter) return null
  const at = /=|\\(?:cong|subseteq|subset)(?![A-Za-z])/.exec(m[4])
  const body = convert(at ? m[4].slice(0, at.index) : m[4]).trim()
  const right = at ? `${at[0] === '=' ? '=' : at[0] === '\\cong' ? '≅' : '⊆'}${convert(m[4].slice(at.index + at[0].length)).trim()}` : ''
  const head = /^(.*?)(=|\\(?:in|notin|cong)(?![A-Za-z]))\s*$/s.exec(m[1])
  if (!head && m[1].trim() !== '') return null
  const sign: Record<string, string> = { '=': '=', '\\in': '∈', '\\notin': '∉', '\\cong': '≅' }
  return `${head ? convert(head[1]).trim() + sign[head[2]] : ''} @colim(${letter}) ${body}${right}`
}

/** 0 か … で始まるか、矢印の上に写像を書いた、矢印 2 本以上の列 */
function sequence(latex: string, convert: (latex: string) => string): string | null {
  const words = /^(.*?)(?:\\[ ,;:]|\\q?quad(?![A-Za-z])|\s)*(\\text(?:rm)?\s*\{[^{}]*\})\s*$/s.exec(latex)
  const row = words ? words[1] : latex
  const arrow = /\\(to|rightarrow|longrightarrow|xrightarrow|hookrightarrow|twoheadrightarrow)(?![A-Za-z])/g
  const parts: string[] = []
  let from = 0
  let written = false
  for (let m = arrow.exec(row); m; m = arrow.exec(row)) {
    parts.push(row.slice(from, m.index))
    let label = ''
    from = arrow.lastIndex
    if (m[1] === 'xrightarrow') {
      const over = argument(row, from)
      if (!over) return null
      ;[label, from] = over
      arrow.lastIndex = from
      written = true
    }
    parts.push(label)
  }
  parts.push(row.slice(from))
  if (parts.length < 5 || parts.some((p, k) => k % 2 === 0 && (p.trim() === '' || /[=<>:,&]|\\(?:in|lim|forall|exists|infty|quad|mapsto|mid)(?![A-Za-z])/.test(p)))) return null
  const ends = [parts[0], parts[parts.length - 1]].map((p) => p.trim())
  const open = (p: string) => /^(?:0|1|\\(?:cdots|dots|ldots))$/.test(p)
  if (!written && !(open(ends[0]) && open(ends[1]))) return null
  const list = parts.map((p) => (/^\s*\\(?:cdots|dots|ldots)\s*$/.test(p) ? '…' : p.trim() === '' ? '' : convert(p).trim()))
  return ` @sequence(${list.join(';')})${words ? convert(words[2]).replace(/^\s*/, ' ') : ''}`
}
