// 同じ式の、LaTeX の書き方の違いを 1 つの形にそろえる（変換の入り口。文書 docs/fix-kc33.md の担当 kc33）。
// 教科書の原稿・数式入力の部品・ほかのソフト・文書からの写しで違う書き方を、表の行・サンプルと同じ書き方に直してから latex.ts に渡す。
// 意味の違う書き方は直さない: \mathrm e と文字の e、|a| と \|a\|、文字に使う d、\Bigl[x\Bigr]（大きな括弧）と [x]（ガウス記号）、
// 空きだけで離した 2 つの文（`x>0\quad y>0`）など。直せるか分からない形は、そのまま返す
type Tok = string

/** 中を式として読まない命令。中身ごと 1 つの字句にする */
const ATOMS = new Set(['\\text', '\\textrm', '\\textbf', '\\textit', '\\textsf', '\\textup', '\\textnormal', '\\mbox', '\\hbox', '\\operatorname', '\\operatorname*', '\\mathrm', '\\begin', '\\end', '\\tag', '\\label'])

const KEPT_GREEK = ['alpha', 'beta', 'gamma', 'delta', 'varepsilon', 'zeta', 'eta', 'theta', 'iota', 'kappa', 'lambda', 'mu', 'nu', 'xi', 'o', 'pi', 'rho', 'varsigma', 'sigma', 'tau', 'upsilon', 'varphi', 'chi', 'psi', 'omega']
const CAPITAL_GREEK: Record<string, string> = { Γ: 'Gamma', Δ: 'Delta', Θ: 'Theta', Λ: 'Lambda', Ξ: 'Xi', Π: 'Pi', Σ: 'Sigma', Φ: 'Phi', Ψ: 'Psi', Ω: 'Omega' }

/** 記号の字 → 命令（空白区切り。字と命令の組） */
const SIGNS: Record<string, string> = Object.fromEntries(
  `≤ le ≦ le ⩽ le ≥ ge ≧ ge ⩾ ge ≠ ne ∈ in ∉ notin ∋ ni ∀ forall ∃ exists ∄ nexists ∧ land ∨ lor ¬ lnot ⇒ Rightarrow ⟹ Rightarrow ⇐ Leftarrow ⇔ Leftrightarrow ⟺ Leftrightarrow → to ⟶ to ↦ mapsto ⟼ mapsto
  ∞ infty ∫ int ∬ iint ∭ iiint ∮ oint ∯ oiint ∑ sum ∏ prod ∐ coprod × times ⨯ times · cdot ⋅ cdot ∙ cdot ÷ div ± pm ∓ mp ∪ cup ∩ cap ⋃ bigcup ⋂ bigcap ⊂ subset ⊆ subseteq ⊊ subsetneq ⊃ supset ⊇ supseteq ⊋ supsetneq
  ⊄ not\\subset ⊈ nsubseteq ∖ setminus ∅ emptyset ∂ partial ∇ nabla ≡ equiv ≈ approx ≒ fallingdotseq ∤ nmid ∥ parallel ‖ | ∘ circ ⊕ oplus ⊗ otimes ⊙ odot ⟨ langle 〈 langle ⟩ rangle 〉 rangle ⌊ lfloor ⌋ rfloor ⌈ lceil ⌉ rceil
  ⊥ perp ∼ sim ≅ cong ≃ simeq … dots ⋯ cdots ⋮ vdots ⋱ ddots ℓ ell △ triangle ⊤ top ∁ complement ℵ aleph ≔ coloneqq ∠ angle ∴ therefore ∵ because ⊨ models ⊢ vdash ≺ prec ≻ succ ≼ preceq ≽ succeq ⊴ trianglelefteq † dagger ℜ Re ℑ Im ∗ ast ⋆ star ℏ hbar ∝ propto ≪ ll ≫ gg`
    .split(/\s+/)
    .reduce<[string, string][]>((all, t, k, list) => (k % 2 ? [...all, [list[k - 1], `\\${t}`]] : all), []),
)
const BOARD: Record<string, string> = { ℝ: 'R', ℕ: 'N', ℤ: 'Z', ℚ: 'Q', ℂ: 'C', ℙ: 'P', ℍ: 'H' }
const FRACTIONS: Record<string, [string, string]> = { '½': ['1', '2'], '⅓': ['1', '3'], '⅔': ['2', '3'], '¼': ['1', '4'], '¾': ['3', '4'], '⅕': ['1', '5'], '⅙': ['1', '6'], '⅛': ['1', '8'] }
const pairUp = (a: string, b: string) => Object.fromEntries([...a].map((c, k) => [c, [...b][k]]))
const RAISED: Record<string, string> = pairUp('⁰¹²³⁴⁵⁶⁷⁸⁹⁺⁻⁽⁾ⁿⁱˣᵀᵃᵇᶜᵏᵐ', '0123456789+-()nixTabckm')
const LOWERED: Record<string, string> = pairUp('₀₁₂₃₄₅₆₇₈₉₊₋₍₎ₙₓᵢⱼₖₘₐ', '0123456789+-()nxijkma')
/** 見えない字（幅の無い空白・関数の適用の印・向きの印） */
const INVISIBLE = /^[\u00ad\u200b-\u200f\u2060\u2061\u2062\u2064\ufe00-\ufe0f\ufeff]$/

/** 数学用の字体（U+1D400 から。文書の部品や PDF の写し）→ ふつうの字。太字・筆記体・黒板太字は、その書体の命令 */
function mathLetter(c: string): Tok[] | null {
  if (c === 'ℎ') return ['h']
  const at = c.codePointAt(0)!
  if (at < 0x1d400 || at > 0x1d7ff) return null
  if (at >= 0x1d7ce) {
    const n = at - 0x1d7ce
    return Math.floor(n / 10) === 1 ? ['\\mathbb', '{', String(n % 10), '}'] : [String(n % 10)]
  }
  if (at >= 0x1d6a8) {
    // ギリシャ文字: 58 字ずつ（大文字 25・∇・小文字 25・∂ と異体字）
    const style = Math.floor((at - 0x1d6a8) / 58)
    const n = (at - 0x1d6a8) % 58
    const capitals = [...'ΑΒΓΔΕΖΗΘΙΚΛΜΝΞΟΠΡϴΣΤΥΦΧΨΩ']
    const name = n < 25 ? (CAPITAL_GREEK[capitals[n]] ? `\\${CAPITAL_GREEK[capitals[n]]}` : null)
      : n === 25 ? '\\nabla' : n < 51 ? `\\${KEPT_GREEK[n - 26]}` : ['\\partial', '\\epsilon', '\\vartheta', '\\varkappa', '\\phi', '\\varrho', '\\varpi'][n - 51]
    if (!name) return null
    return style === 1 ? [name] : style === 0 || style === 2 ? ['\\boldsymbol', '{', name, '}'] : [name]
  }
  if (at >= 0x1d6a4) return null
  const style = Math.floor((at - 0x1d400) / 52)
  const n = (at - 0x1d400) % 52
  const letter = String.fromCharCode(n < 26 ? 65 + n : 97 + n - 26)
  const font = { 0: 'mathbf', 2: 'mathbf', 3: 'mathcal', 4: 'mathcal', 5: 'mathfrak', 6: 'mathbb', 7: 'mathfrak' }[style]
  return font ? [`\\${font}`, '{', letter, '}'] : [letter]
}

/** 1 字の書き方をそろえる。null はそのまま */
function signOf(c: string): Tok[] | null {
  const at = c.charCodeAt(0)
  if (at < 0x80) return null
  if (at >= 0xff01 && at <= 0xff5e) {
    const half = String.fromCharCode(at - 0xfee0)
    return '{}%&#$'.includes(half) ? [`\\${half}`] : half === '\\' ? null : half === '~' ? ['\\sim'] : [half]
  }
  if (Object.hasOwn(SIGNS, c)) return c === '⊄' ? ['\\nsubset'] : [SIGNS[c]]
  if (Object.hasOwn(BOARD, c)) return ['\\mathbb', '{', BOARD[c], '}']
  if (Object.hasOwn(FRACTIONS, c)) return ['\\frac', '{', FRACTIONS[c][0], '}', '{', FRACTIONS[c][1], '}']
  if (Object.hasOwn(CAPITAL_GREEK, c)) return [`\\${CAPITAL_GREEK[c]}`]
  if (INVISIBLE.test(c)) return []
  switch (c) {
    case '−': case '–': case '‐': case '‑': case '﹣': return ['-']
    case '′': case '’': return ["'"]
    case '″': return ["'", "'"]
    case '‴': return ["'", "'", "'"]
    case '、': case '\u2063': return [',']
    case '\u00b5': return ['\\mu']
    case '°': return ['^', '{', '\\circ', '}']
    case '\u00a0': case '\u3000': case '\u2002': case '\u2003': return ['\\ ']
    case '\u2009': case '\u200a': case '\u202f': case '\u2005': case '\u2006': case '\u205f': return ['\\,']
  }
  return mathLetter(c)
}

/** 字句に分ける。空白は捨てる（LaTeX の空白は意味を持たない）。\text{…} などは中身ごと 1 つ */
function split(src: string): Tok[] | null {
  const out: Tok[] = []
  for (let k = 0; k < src.length; ) {
    const c = src[k]
    if (/[ \t\r\n]/.test(c)) {
      k++
      continue
    }
    if (c !== '\\') {
      const whole = String.fromCodePoint(src.codePointAt(k)!)
      out.push(whole)
      k += whole.length
      continue
    }
    let name = /^\\(?:[a-zA-Z]+|[\s\S]|$)/.exec(src.slice(k))![0]
    k += name.length
    if (/^\\\s$/.test(name)) name = '\\ '
    if (name === '\\operatorname' && src[k] === '*') {
      name += '*'
      k++
    }
    if (!ATOMS.has(name)) {
      out.push(name)
      continue
    }
    while (/\s/.test(src[k] ?? '')) k++
    if (src[k] !== '{') {
      // \mathrm d・\operatorname d: 次の 1 字だけ
      const one = /^(?:\\[a-zA-Z]+|[a-zA-Z0-9])/.exec(src.slice(k))?.[0]
      if (one === undefined) out.push(name)
      else {
        out.push(`${name}{${one}}`)
        k += one.length
      }
      continue
    }
    let depth = 0
    let j = k
    for (; j < src.length; j++) {
      if (src[j] === '\\') j++
      else if (src[j] === '{') depth++
      else if (src[j] === '}' && --depth === 0) break
    }
    if (j >= src.length) return null // 打っている途中
    out.push(name + src.slice(k, j + 1))
    k = j + 1
  }
  return out
}

export function joinTokens(toks: readonly Tok[]): string {
  let s = ''
  for (const t of toks) s += /\\[a-zA-Z]+$/.test(s) && /^[a-zA-Z]/.test(t) ? ` ${t}` : t
  return s
}

/** toks[k] から始まるまとまり { … } か字句 1 つの [中身, 次の位置] */
function unit(toks: readonly Tok[], k: number): [Tok[], number] | null {
  if (k >= toks.length || toks[k] === '}') return null
  if (toks[k] !== '{') return [[toks[k]], k + 1]
  for (let j = k, depth = 0; j < toks.length; j++) {
    if (toks[j] === '{') depth++
    else if (toks[j] === '}' && --depth === 0) return [toks.slice(k + 1, j), j + 1]
  }
  return null
}

const SIMPLE: Record<string, Tok[]> = Object.fromEntries(
  Object.entries({
    '\\dfrac': '\\frac', '\\tfrac': '\\frac', '\\dbinom': '\\binom', '\\tbinom': '\\binom',
    '\\mleft': '\\left', '\\mright': '\\right', '\\lparen': '(', '\\rparen': ')',
    '\\leq': '\\le', '\\leqslant': '\\le', '\\leqq': '\\le', '\\geq': '\\ge', '\\geqslant': '\\ge', '\\geqq': '\\ge', '\\neq': '\\ne',
    '\\rightarrow': '\\to', '\\longrightarrow': '\\to', '\\longmapsto': '\\mapsto', '\\implies': '\\Rightarrow', '\\Longrightarrow': '\\Rightarrow', '\\Longleftrightarrow': '\\Leftrightarrow',
    '\\isin': '\\in', '\\smallsetminus': '\\setminus', '\\bm': '\\boldsymbol',
    '~': '\\ ', '\\thinspace': '\\,', '\\medspace': '\\:', '\\thickspace': '\\;', '\\space': '\\ ', '\\enspace': '\\ ', '\\enskip': '\\ ', '\\>': '\\:',
    '\\differentialD': '\\mathrm{d}', '\\dd': '\\mathrm{d}',
    '\\tg': '\\tan', '\\arctg': '\\arctan', '\\varlimsup': '\\limsup', '\\varliminf': '\\liminf',
    '\\cr': '\\\\', '\\tabularnewline': '\\\\', '\\newline': '\\\\',
    '\\Bbb': '\\mathbb', '\\mathds': '\\mathbb', '\\mathbbm': '\\mathbb', '\\doubleprime': '\\prime \\prime',
  }).map(([a, b]) => [a, b === '\\prime \\prime' ? ['\\prime', '\\prime'] : [b]]),
)
for (const [name, letter] of Object.entries({ R: 'R', N: 'N', Z: 'Z', Q: 'Q', C: 'C', reals: 'R', Reals: 'R', natnums: 'N', Complex: 'C', cnums: 'C' })) SIMPLE[`\\${name}`] = ['\\mathbb', '{', letter, '}']

/** 組み方だけの命令（中身を持たない） */
const LAYOUT = new Set(['\\!', '\\negthinspace', '\\displaystyle', '\\textstyle', '\\scriptstyle', '\\scriptscriptstyle', '\\nolimits', '\\limits', '\\displaylimits', '\\strut', '\\mathstrut', '\\null', '\\relax', '\\nobreak', '\\allowbreak', '\\break', '\\nonumber', '\\notag', '\\/', '\\rm', '\\mathstrut', '\\protect', '\\noindent', '\\centering'])
/** 中身を出さない命令 */
const GHOSTS = new Set(['\\phantom', '\\hphantom', '\\vphantom'])
/** 中身の種類（間隔の決め方）だけを変える命令 */
const CLASSES = new Set(['\\mathop', '\\mathrel', '\\mathbin', '\\mathord', '\\mathopen', '\\mathclose', '\\mathpunct', '\\mathinner', '\\smash', '\\ensuremath', '\\mathstrut'])
/** 古い書体の切り替え {\rm …} */
const SWITCHES: Record<string, string> = { '\\rm': '\\mathrm', '\\bf': '\\mathbf', '\\cal': '\\mathcal', '\\frak': '\\mathfrak', '\\sf': '\\mathsf', '\\it': '', '\\mathnormal': '' }

/** LaTeX に命令のある関数・演算の名前 */
const NAMED = new Set('sin cos tan cot sec csc sinh cosh tanh coth arcsin arccos arctan exp ln log max min sup inf lim limsup liminf gcd det dim ker deg arg'.split(' '))
/** 下に条件を書く名前（\underset{x\to0}{\lim}） */
const UNDER = new Set(['\\lim', '\\max', '\\min', '\\sup', '\\inf', '\\limsup', '\\liminf', '\\sum', '\\prod', '\\bigcup', '\\bigcap'])
/** 書体（\mathrm・\text）で書いても 1 つの名前と読むもの。ほかの名前は、括弧か添字が続くときだけ */
const TERMS = new Set('tr Tr rank rk span ord lcm adj id diag im Im Re Hom End Aut Ker Exp Bin Poisson Geom Beta Gamma LogNormal Res Arg Log sgn sign dom ran cl int conv hull Cov cov Var var Std std argmin argmax erf erfc sinc sech csch arsinh arcosh artanh Gal Stab Orb Spec Sym null nullity proj dist diam vol card supp curl div grad rot'.split(' '))
/** 名前でなく、文をつなぐ言葉 */
const WORDS = new Set('or and if for where with when then iff is in as on at of by let otherwise else so but not const otherwise such that def st all some any the to we have'.split(' '))

const RELATIONS = new Set(['=', '<', '>', '\\le', '\\ge', '\\ne', '\\lt', '\\gt', '\\in', '\\notin', '\\ni', '\\to', '\\Rightarrow', '\\Leftarrow', '\\Leftrightarrow', '\\iff', '\\impliedby', '\\land', '\\lor', '\\wedge', '\\vee', '\\subset', '\\subseteq', '\\subsetneq', '\\supset', '\\supseteq', '\\equiv', '\\sim', '\\approx', '\\cong', '\\simeq', '\\mapsto', '\\mid', '\\cup', '\\cap', '\\setminus', '\\times', '\\cdot', '\\coloneqq', '\\succ', '\\succeq', '\\prec', '\\preceq', '\\perp', '\\parallel', '\\models'])
const COMPARES = new Set(['=', '<', '>', '\\le', '\\ge', '\\ne', '\\in', '\\notin', '\\mid', '\\equiv', '\\subset', '\\subseteq'])
const SPACE = new Set(['\\,', '\\;', '\\:', '\\ ', '\\quad', '\\qquad'])
const SIZE = /^\\(?:big|Big|bigg|Bigg)[lrm]?$/
/** この後ろの波括弧は、集合（大きさを指定したときも） */
const BEFORE_SET = new Set(['\\ne', '\\subset', '\\subseteq', '\\subsetneq', '\\supset', '\\supseteq', '\\partial', '\\Leftrightarrow', '\\Rightarrow', '\\land', '\\lor'])

/** 1 つずつ置き換えられるものと、捨てるもの */
function single(toks: Tok[]): Tok[] {
  const out: Tok[] = []
  for (let k = 0; k < toks.length; k++) {
    const t = toks[k]
    if (Object.hasOwn(SIMPLE, t)) {
      out.push(...SIMPLE[t])
      continue
    }
    if (t === '\\cfrac') {
      // \cfrac[l]{a}{b}
      if (toks[k + 1] === '[' && /^[lcr]$/.test(toks[k + 2] ?? '') && toks[k + 3] === ']') k += 3
      out.push('\\frac')
      continue
    }
    if (t === '{' && Object.hasOwn(SWITCHES, toks[k + 1] ?? '')) {
      const inner = unit(toks, k)
      if (!inner) return toks
      const font = SWITCHES[toks[k + 1]]
      const body = inner[0].slice(1)
      if (font === '\\mathrm') out.push(...single([`\\mathrm{${joinTokens(body)}}`]))
      else out.push(...(font ? [font] : []), '{', ...single(body), '}')
      k = inner[1] - 1
      continue
    }
    if (LAYOUT.has(t)) continue
    if (GHOSTS.has(t) || t === '\\hspace' || t === '\\mspace') {
      let at = k + 1
      if (toks[at] === '*') at++
      const body = unit(toks, at)
      if (!body) return toks
      if (!GHOSTS.has(t) && !body[0].includes('-')) out.push('\\,')
      k = body[1] - 1
      continue
    }
    if (t === '\\mkern' || t === '\\kern' || t === '\\hskip' || t === '\\mskip') {
      // \mkern-3mu・\kern.5em
      let at = k + 1
      while (/^[-+\d.]$/.test(toks[at] ?? '')) at++
      const size = toks.slice(at, at + 2).join('')
      if (at === k + 1 || !/^(?:mu|pt|em|ex|mm|cm|in)$/.test(size)) return toks
      if (toks[k + 1] !== '-') out.push('\\,')
      k = at + 1
      continue
    }
    if (CLASSES.has(t)) {
      const body = unit(toks, k + 1)
      if (!body) return toks
      const inner = single(body[0])
      const named = t === '\\mathop' && inner.length === 1 ? /^\\(?:mathrm|operatorname\*?|text|textrm)(\{[^{}]+\})$/.exec(inner[0]) : null
      if (named) out.push(...single([`\\operatorname${named[1]}`]))
      else out.push(...inner)
      k = body[1] - 1
      continue
    }
    if (t === '\\not') {
      const next = toks[k + 1]
      const to = { '=': '\\ne', '\\in': '\\notin', '\\exists': '\\nexists', '\\subset': '\\nsubset', '\\subseteq': '\\nsubseteq', '\\mid': '\\nmid', '\\parallel': '\\nparallel' }[next ?? '']
      if (to) {
        out.push(to)
        k++
        continue
      }
    }
    // 字の記号（全角・Unicode）
    if (t[0] !== '\\' && Object.hasOwn(RAISED, t)) {
      let j = k
      let s = ''
      while (Object.hasOwn(RAISED, toks[j] ?? '')) s += RAISED[toks[j++]]
      out.push('^', '{', ...s, '}')
      k = j - 1
      continue
    }
    if (t[0] !== '\\' && Object.hasOwn(LOWERED, t)) {
      let j = k
      let s = ''
      while (Object.hasOwn(LOWERED, toks[j] ?? '')) s += LOWERED[toks[j++]]
      out.push('_', '{', ...s, '}')
      k = j - 1
      continue
    }
    if (t === '√' || t === '∛') {
      const body = rootBody(toks, k + 1)
      if (!body) return toks
      out.push('\\sqrt', ...(t === '∛' ? ['[', '3', ']'] : []), '{', ...single(body[0]), '}')
      k = body[1] - 1
      continue
    }
    if (t === '°' && (out.at(-1) === '^' || (/^[{(]$/.test(out.at(-1) ?? '') && out.at(-2) === '^'))) {
      out.push('\\circ')
      continue
    }
    const sign = t[0] === '\\' ? null : signOf(t)
    if (sign) {
      out.push(...sign)
      continue
    }
    // 書体で書いた名前
    const named = /^\\(mathrm|operatorname\*?|text|textrm|mbox|hbox|textnormal|textup)\{\s*([^{}]*?)\s*\}$/.exec(t)
    if (named) {
      const [, font, name] = named
      if (NAMED.has(name)) out.push(`\\${name}`)
      else if (font === 'operatorname*') out.push(`\\operatorname{${named[2]}}`)
      else if (name === 'd' && font !== 'mathrm') out.push('\\mathrm{d}')
      else if (font === 'mbox' || font === 'hbox' || font === 'textnormal') out.push(`\\text{${t.slice(t.indexOf('{') + 1, -1)}}`)
      else if (font !== 'operatorname' && /^[A-Za-z]{2,}\d*$/.test(name) && !/^d[a-z]$/.test(name) && !WORDS.has(name) && (TERMS.has(name) || (/^(?:[([_{]|\\left|\\\{)$/.test(toks[k + 1] ?? '') && !/^\\(?:triangle|angle|overline|vec|overrightarrow)$/.test(toks[k - 1] ?? '')))) out.push(`\\operatorname{${name}}`)
      else out.push(t)
      continue
    }
    out.push(t)
  }
  return out
}

/** √ の中身: 括弧の中・数・文字 1 つ（`√x+1` は √x + 1） */
function rootBody(toks: Tok[], k: number): [Tok[], number] | null {
  if (toks[k] === '{') return unit(toks, k)
  const open = toks[k] === '\\left' ? k + 1 : k
  if (toks[open] === '(' || toks[open] === '（') {
    for (let j = open, depth = 0; j < toks.length; j++) {
      if (toks[j] === '(' || toks[j] === '（') depth++
      else if ((toks[j] === ')' || toks[j] === '）') && --depth === 0) return [toks.slice(open + 1, toks[j - 1] === '\\right' ? j - 1 : j), j + 1]
    }
    return null
  }
  let j = k
  while (/^[\d.０-９]$/u.test(toks[j] ?? '')) j++
  return j > k ? [toks.slice(k, j), j] : unit(toks, k)
}

/** {a \over b}・{n \choose k}・\pmatrix{…}・\underset{x\to0}{\lim}・\overline{\lim}・^{\prime} */
function shapes(toks: Tok[]): Tok[] {
  const out: Tok[] = []
  for (let k = 0; k < toks.length; k++) {
    const t = toks[k]
    if (t === '{') {
      const body = unit(toks, k)
      if (!body) return toks
      const at = topLevel(body[0], (x) => x === '\\over' || x === '\\choose')
      if (at.length === 1) {
        const [a, b] = [body[0].slice(0, at[0]), body[0].slice(at[0] + 1)].map(shapes)
        out.push(body[0][at[0]] === '\\over' ? '\\frac' : '\\binom', '{', ...a, '}', '{', ...b, '}')
      } else if (body[0].length === 1 && body[0][0] === '\\mathrm{d}' && !/^(?:[_^}\]]|\\(?:frac|sqrt|overline|vec|hat|bar))$/.test(toks[k - 1] ?? '')) out.push(body[0][0])
      else out.push('{', ...shapes(body[0]), '}')
      k = body[1] - 1
      continue
    }
    if ((t === '\\pmatrix' || t === '\\matrix' || t === '\\cases') && toks[k + 1] === '{') {
      const body = unit(toks, k + 1)
      if (!body) return toks
      out.push(`\\begin{${t.slice(1)}}`, ...shapes(body[0]), `\\end{${t.slice(1)}}`)
      k = body[1] - 1
      continue
    }
    if (t === '\\underset') {
      const under = unit(toks, k + 1)
      const over = under && unit(toks, under[1])
      if (over && over[0].length === 1 && (UNDER.has(over[0][0]) || /^\\operatorname\{/.test(over[0][0]))) {
        out.push(over[0][0], '_', '{', ...shapes(under[0]), '}')
        k = over[1] - 1
        continue
      }
    }
    if (t === '\\overline' || t === '\\underline') {
      const body = unit(toks, k + 1)
      if (body && body[0].length === 1 && body[0][0] === '\\lim') {
        out.push(t === '\\overline' ? '\\limsup' : '\\liminf')
        k = body[1] - 1
        continue
      }
    }
    if (t === '^') {
      const body = unit(toks, k + 1)
      if (body && body[0].length && body[0].every((x) => x === '\\prime')) {
        out.push(...body[0].map(() => "'"))
        k = body[1] - 1
        continue
      }
    }
    out.push(t)
  }
  return out
}

/** 括弧・波括弧・環境の外にある字句のうち、合うものの位置 */
function topLevel(toks: readonly Tok[], is: (t: Tok) => boolean): number[] {
  const at: number[] = []
  let depth = 0
  toks.forEach((t, k) => {
    if (t === '{' || t.startsWith('\\begin{')) depth++
    else if (t === '}' || t.startsWith('\\end{')) depth--
    else if (depth === 0 && is(t)) at.push(k)
  })
  return at
}

/** 環境 \begin{…} の [名前, 中身, \end の次の位置] */
function environment(toks: readonly Tok[], k: number): { name: string; body: Tok[]; next: number } | null {
  const name = /^\\begin\{(\w+\*?)\}$/.exec(toks[k] ?? '')?.[1]
  if (!name) return null
  for (let j = k, depth = 0; j < toks.length; j++) {
    if (toks[j].startsWith('\\begin{')) depth++
    else if (toks[j].startsWith('\\end{') && --depth === 0) return toks[j] === `\\end{${name}}` ? { name, body: toks.slice(k + 1, j), next: j + 1 } : null
  }
  return null
}

const FENCED: Record<string, string> = { '()': 'pmatrix', '[]': 'bmatrix', '||': 'vmatrix', '\\{\\}': 'Bmatrix' }
const bare = (t: Tok | undefined) => (t === '\\lbrack' ? '[' : t === '\\rbrack' ? ']' : t === '\\lvert' || t === '\\rvert' || t === '\\vert' ? '|' : t === '\\lbrace' ? '\\{' : (t ?? ''))
const RELATION_CELL = new Set(['=', '<', '>', '\\le', '\\ge', '\\ne', '\\in', '\\notin', '\\equiv', '\\to', '\\lt', '\\gt'])

/** 行の後ろの余白 \\[4pt] と、終わりの改行を消す */
function tidyRows(body: Tok[]): Tok[] {
  const out: Tok[] = []
  for (let k = 0; k < body.length; k++) {
    out.push(body[k])
    if (body[k] !== '\\\\') continue
    if (body[k + 1] === '*') k++
    const gap = /^\[[+-]?[\d.]+(?:pt|mm|cm|in|em|ex|mu|pc|bp)\]/.exec(body.slice(k + 1, k + 14).join(''))
    if (gap) k += gap[0].length
  }
  while (out.at(-1) === '\\\\') out.pop()
  return out
}

/** 行列・場合分けの環境をそろえる */
function environments(toks: Tok[]): Tok[] {
  const out: Tok[] = []
  for (let k = 0; k < toks.length; k++) {
    const env = environment(toks, k)
    if (!env) {
      out.push(toks[k])
      continue
    }
    let { name } = env
    let body = env.body
    const starred = /^(\w*matrix|cases)\*$/.exec(name)
    if (starred) {
      name = starred[1]
      if (body[0] === '[' && body[2] === ']') body = body.slice(3)
    }
    if (name === 'dcases') name = 'cases'
    const small = /^([pbvBV]?)smallmatrix$/.exec(name)
    if (small) name = `${small[1]}matrix`
    body = environments(name === 'array' ? body : tidyRows(body))
    if (/^(?:aligned|align\*?|split|gathered|gather\*?|eqnarray\*?|multline\*?|flalign\*?)$/.test(name) && !topLevel(body, (t) => t === '\\\\').length && !(out.at(-1) === '\\{')) {
      // 1 行だけなら、そろえる位置 & を消した式
      const cells = cut(body, '&')
      if (cells.length === 1 || cells.slice(1).every((c, n) => !c.length || RELATION_CELL.has(c[0]) || RELATION_CELL.has(cells[n].at(-1) ?? ''))) {
        out.push(...cells.flat())
        k = env.next - 1
        continue
      }
    }
    // 枠の括弧
    const sized = /^\\(?:left|big|Big|bigg|Bigg)l?$/.test(out.at(-2) ?? '')
    const open = bare(out.at(-1))
    const closer = /^\\(?:right|big|Big|bigg|Bigg)r?$/.test(toks[env.next] ?? '') ? env.next + 1 : env.next
    const pair = open + bare(toks[closer])
    const columns = name === 'array' && body[0] === '{' ? unit(body, 0) : null
    const plain = columns !== null && columns[0].every((c) => /^[lcr]$/.test(c))
    if (Object.hasOwn(FENCED, pair) && sized === (closer > env.next) && (name === 'matrix' || plain)) {
      out.length -= sized ? 2 : 1
      const name2 = FENCED[pair]
      out.push(`\\begin{${name2}}`, ...(columns ? environments(tidyRows(env.body.slice(columns[1]))) : body), `\\end{${name2}}`)
      k = closer
      continue
    }
    if (Object.hasOwn(FENCED, pair) && sized === (closer > env.next) && columns && out.at(-2) !== '\\left') {
      // 区切り線のある配列の括弧は \left( … \right) に（latex.ts の行列の読みの形）
      out.length -= sized ? 2 : 1
      out.push('\\left', open, '\\begin{array}', ...body, '\\end{array}', '\\right', bare(toks[closer]))
      k = closer
      continue
    }
    if (open === '\\{' && sized && closer > env.next && toks[closer] === '.' && (plain || name === 'aligned' || name === 'gathered' || name === 'matrix')) {
      const rows = systemRows(columns ? environments(tidyRows(env.body.slice(columns[1]))) : body)
      if (rows) {
        out.length -= 2
        out.push('\\begin{cases}', ...rows, '\\end{cases}')
        k = closer
        continue
      }
    }
    out.push(`\\begin{${name}}`, ...body, `\\end{${name}}`)
    k = env.next - 1
  }
  return out
}

/** 左波括弧の配列の行: 関係の記号でそろえた連立は & を消し、「値 & 条件」の 2 列はそのまま */
function systemRows(body: Tok[]): Tok[] | null {
  const rows = cut(body, '\\\\').map((r) => cut(r, '&'))
  const aligned = rows.every((cells) => cells.length === 1 || (cells.slice(1).some((c) => RELATION_CELL.has(c.find((t) => !SPACE.has(t)) ?? ''))))
  if (aligned) return rows.flatMap((cells, k) => [...(k ? ['\\\\'] : []), ...cells.flat()])
  return rows.every((cells) => cells.length === 2) ? body : null
}

function cut(toks: readonly Tok[], by: Tok): Tok[][] {
  const at = topLevel(toks, (t) => t === by)
  return [...at, toks.length].map((end, k) => toks.slice(k ? at[k - 1] + 1 : 0, end))
}

const OPEN = new Set(['(', '[', '\\{', '\\lbrack', '\\lbrace'])
const CLOSE = new Set([')', ']', '\\}', '\\rbrack', '\\rbrace'])
const isFunction = (t: Tok | undefined) => t !== undefined && ((t[0] === '\\' && NAMED.has(t.slice(1))) || /^\\operatorname\{/.test(t))

/** 括弧の大きさ・空き・引数の波括弧・集合の縦線 */
function places(toks: Tok[]): Tok[] {
  let out: Tok[] = []
  // 大きさだけの指定を外す。角括弧・波括弧は、大きな括弧として使う読みがあるので latex.ts に任せる
  for (let k = 0; k < toks.length; k++) {
    if (SIZE.test(toks[k])) {
      const next = toks[k + 1]
      if (next === '(' || next === ')') continue
      if (next === '\\{' && !toks[k].endsWith('r')) {
        // 集合の波括弧なら、対になる \bigr\} の大きさも外す
        const end = closing(toks, k + 1)
        if (end > 0 && SIZE.test(toks[end - 1]) && isSet(toks.slice(k + 2, end - 1), out.findLast((t) => !SPACE.has(t)), toks[end + 1])) {
          out.push('\\{', ...places(toks.slice(k + 2, end - 1)), '\\}')
          k = end
          continue
        }
      }
      if (toks[k].endsWith('l') && /^(?:\||\\vert|\\lvert)$/.test(next ?? '')) {
        out.push('\\left', '|')
        k++
        continue
      }
      if (toks[k].endsWith('r') && /^(?:\||\\vert|\\rvert)$/.test(next ?? '') && lastOpen(out) === '|') {
        out.push('\\right', '|')
        k++
        continue
      }
      if (toks[k].endsWith('r') && next === '|' && lastOpen(out) === '.') {
        out.push('\\right', '|')
        k++
        continue
      }
      if (/^\\(?:\||Vert|lVert|rVert)$/.test(next ?? '')) continue
    }
    out.push(toks[k])
  }
  // 関係の記号の前後・開き括弧の後・閉じ括弧の前・カンマの後の空き
  const kept: Tok[] = []
  let inside = 0
  for (let k = 0; k < out.length; k++) {
    if (OPEN.has(out[k])) inside++
    else if (CLOSE.has(out[k])) inside--
    if (!SPACE.has(out[k])) {
      kept.push(out[k])
      continue
    }
    let j = k
    while (SPACE.has(out[j])) j++
    const before = kept.at(-1)
    const after = out[j]
    const atRight = after === '\\right' || CLOSE.has(after ?? '')
    const loose = (t: Tok | undefined) => t !== undefined && RELATIONS.has(t)
    // 行のカンマの後の空き（\;・\,）は `\ ` にそろえる
    if (inside <= 0 && before === ',' && j === k + 1 && out[k] !== '\\quad' && out[k] !== '\\qquad') {
      kept.push('\\ ')
      continue
    }
    if (before === undefined || after === undefined || loose(before) || loose(after) || OPEN.has(before) || atRight || (inside > 0 && before === ',')) {
      k = j - 1
      continue
    }
    kept.push(...out.slice(k, j))
    k = j - 1
  }
  out = []
  for (let k = 0; k < kept.length; k++) {
    // f{\left(x\right)}・\sin^{2}{\left(x\right)}・\sin{x}
    if (kept[k] === '{') {
      const body = unit(kept, k)
      const head = headBefore(out)
      if (body && head) {
        const next = kept[body[1]]
        if (wrapped(body[0]) || (head === 'function' && body[0].length === 1 && /^(?:[a-zA-Z\d]|\\[a-z]+)$/.test(body[0][0]) && (next === undefined || /^[-+=,)}<>&]$/.test(next) || next === '\\\\' || next === '\\right' || next === '\\ll' || next === '\\gg' || SPACE.has(next) || isFunction(next) || (next === '|' && out.filter((t) => t === '|').length % 2 === 1) || next.startsWith('\\end{') || RELATIONS.has(next)))) {
          out.push(...places(body[0]))
          k = body[1] - 1
          continue
        }
      }
    }
    out.push(kept[k])
  }
  return divides(setBars(out))
}

/** 波括弧 \{ の閉じの位置（無ければ −1） */
function closing(toks: readonly Tok[], k: number): number {
  for (let j = k, depth = 0; j < toks.length; j++) {
    if (toks[j] === '\\{') depth++
    else if (toks[j] === '\\}' && --depth === 0) return j
  }
  return -1
}

/** 大きさを指定した波括弧の中身が、集合か（式のまとめ `2\bigl\{a+b\bigr\}` でないか） */
function isSet(body: readonly Tok[], before: Tok | undefined, after: Tok | undefined): boolean {
  if (before !== undefined && BEFORE_SET.has(before)) return true
  let depth = 0
  for (const t of body) {
    if (OPEN.has(t) || t === '{') depth++
    else if (CLOSE.has(t) || t === '}') depth--
    else if (depth === 0 && (t === ',' || t === '|' || COMPARES.has(t))) return true
  }
  // f^{-1}(\{1\})・\{\emptyset,\{1\}\}
  const beside = (t: Tok | undefined) => t === undefined || RELATIONS.has(t) || t === '\\circ' || t === ';' || t.startsWith('\\text{')
  const alone = (beside(before) || /^[(,]$|^\\\{$/.test(before ?? '')) && (beside(after) || /^[),]$|^\\\}$/.test(after ?? ''))
  return alone && (body.length === 1 || (wrapped(body) && body.includes(',')))
}

/** 閉じていない、いちばん内の \left の括弧 */
function lastOpen(toks: readonly Tok[]): Tok | undefined {
  const open: Tok[] = []
  for (let k = 0; k < toks.length; k++) {
    if (toks[k] === '\\left') open.push(toks[k + 1])
    else if (toks[k] === '\\right') open.pop()
  }
  return open.at(-1)
}

/** 終わりが、引数を受ける名前か（\sin・\log^{2}・\operatorname{…} → function、文字 f → letter） */
function headBefore(toks: readonly Tok[]): 'function' | 'letter' | null {
  let k = toks.length - 1
  if (toks[k] === '}') {
    for (let depth = 0; k >= 0; k--) {
      if (toks[k] === '}') depth++
      else if (toks[k] === '{' && --depth === 0) break
    }
    k--
  } else if (toks[k - 1] === '^' || toks[k - 1] === '_') k--
  else {
    if (isFunction(toks[k])) return 'function'
    while (toks[k] === "'") k--
    if (/^\\(?:hat|bar|tilde|dot|vec|boldsymbol|mathbf|mathcal|phi|varphi|psi|Gamma|zeta|rho|gamma|sigma|chi|pi|theta|eta|mu)$/.test(toks[/^[a-zA-Z]$/.test(toks[k] ?? '') ? k - 1 : k] ?? '')) return 'letter'
    return /^[a-zA-Z]$/.test(toks[k] ?? '') && !/^(?:[_^]|\\(?:frac|sqrt|binom|math[a-z]+|boldsymbol|vec|bar|hat|tilde|overline|dot|ddot|pmod))$/.test(toks[k - 1] ?? '') ? 'letter' : null
  }
  if (toks[k] !== '^' && toks[k] !== '_') return null
  return isFunction(toks[k - 1]) ? 'function' : /^(?:[a-zA-Z]|\\(?:kappa|phi|varphi|psi|Gamma|gamma|sigma|chi|theta|eta|mu|lambda|pi))$/.test(toks[k - 1] ?? '') ? 'letter' : null
}

/** 全体が 1 組の括弧か */
function wrapped(toks: readonly Tok[]): boolean {
  const first = toks[0] === '\\left' ? 1 : 0
  if (toks[first] !== '(' || toks.at(-1) !== ')') return false
  for (let k = first, depth = 0; k < toks.length; k++) {
    if (toks[k] === '(') depth++
    else if (toks[k] === ')' && --depth === 0) return k === toks.length - 1
  }
  return false
}

/** 集合の波括弧の中の縦線 1 本 `\{k\in A| …\}` は、区切り \mid（絶対値の縦線は 2 本ずつ） */
function setBars(toks: Tok[]): Tok[] {
  const out = toks.slice()
  const isBar = (t: Tok) => t === '|' || t === '\\vert'
  for (let k = 0; k < out.length; k++) {
    if (out[k] !== '\\{' && out[k] !== '\\lbrace') continue
    let depth = 0
    const bars: number[] = []
    let j = k + 1
    for (; j < out.length; j++) {
      const t = out[j]
      if (OPEN.has(t) || t === '{') depth++
      else if (CLOSE.has(t) || t === '}') {
        if (depth-- === 0) break
      } else if (t === '\\mid' || t === '\\middle') {
        bars.length = 0
        break
      } else if (depth === 0 && isBar(t) && out[j - 1] !== '\\left' && out[j - 1] !== '\\right') bars.push(j)
    }
    if (out.slice(k + 1, j).some((t) => t === '\\mid' || t === '\\middle')) continue
    // 「文字」「文字 ∈ 集合」「組 ∈ 集合」のすぐ後
    const isHead = (end: number, inSet: boolean) => (inSet ? /^(?:[a-zA-Z]|(?:\\left)?\([^()]*\))\\in(?![A-Za-z])[^|=<>:]+$/ : /^(?:[a-zA-Z]|(?:\\left)?\([^()]*\))(?:\\in(?![A-Za-z])[^|=<>:]+)?$/).test(joinTokens(out.slice(k + 1, end)))
    const colon = out.findIndex((t, n) => n > k && n < j && t === ':')
    // \{x\in\mathbb R:|x|<1\}（写像の集合 \{f:A\to B\} は除く）
    if (colon > 0 && out[colon + 1] !== '=' && isHead(colon, false) && !out.slice(colon + 1, j).some((t) => t === '\\to' || t === ':')) out[colon] = '\\mid'
    else if (bars.length === 1 && bars[0] > k + 1) out[bars[0]] = '\\mid'
    // \{d\in\mathbb N|d|60\}: 区切りの後の、対にならない 1 本は「割り切る」
    else if (bars.length && isHead(bars[0], true)) {
      out[bars[0]] = '\\mid'
      singleBars(out, bars[0] + 1, j)
    }
  }
  return out
}

/** from〜to の中を関係・∧・∨・カンマで分け、縦線が 1 本だけの所は「割り切る」 */
function singleBars(out: Tok[], from: number, to: number) {
  let bars: number[] = []
  let depth = 0
  for (let k = from; k <= to; k++) {
    const t = out[k]
    if (k === to || (depth === 0 && (t === ',' || CLAUSE.has(t)))) {
      if (bars.length === 1) out[bars[0]] = '\\mid'
      bars = []
    } else if (OPEN.has(t) || t === '{') depth++
    else if (CLOSE.has(t) || t === '}') depth--
    else if (depth === 0 && (t === '|' || t === '\\vert') && out[k - 1] !== '\\left' && out[k - 1] !== '\\right') bars.push(k)
  }
}
const CLAUSE = new Set(['=', '<', '>', '\\le', '\\ge', '\\ne', '\\land', '\\lor', '\\wedge', '\\vee', '\\Rightarrow', '\\Leftrightarrow', '\\iff', '\\to'])

/** 数・集合のすぐ後の、対にならない 1 本の縦線 `5|(a-b)`・`\min\{…\}|6` は「割り切る」。P(A|B) などは latex.ts が読む */
function divides(toks: Tok[]): Tok[] {
  const out = toks.slice()
  for (let k = 1; k < out.length - 1; k++) {
    if ((out[k] !== '|' && out[k] !== '\\vert') || !/^(?:\d|\\\})$/.test(out[k - 1])) continue
    let [from, to] = [k, k]
    for (let depth = 0; from > 0; from--) {
      const t = out[from - 1]
      if (depth === 0 && (OPEN.has(t) || t === '{' || CLAUSE.has(t) || t === ',')) break
      depth += CLOSE.has(t) || t === '}' ? 1 : OPEN.has(t) || t === '{' ? -1 : 0
    }
    for (let depth = 0; to < out.length; to++) {
      const t = out[to]
      if (depth === 0 && (CLOSE.has(t) || t === '}' || CLAUSE.has(t) || t === ',')) break
      depth += OPEN.has(t) || t === '{' ? 1 : CLOSE.has(t) || t === '}' ? -1 : 0
    }
    // 式の全体を囲む縦線 |\{1,2\}|=|A| の片方でない
    if (out.slice(from, to).filter((t) => t === '|' || t === '\\vert').length === 1 && out[k + 1] !== '_' && to > k + 1) out[k] = '\\mid'
  }
  return out
}

/** `\in\mathbf R` の太字の R・N・Z・Q・C は、数の集合（ほかの所の太字はベクトル・行列の名前） */
function boldSets(toks: Tok[]): Tok[] {
  const sets = new Set<string>()
  const letter = (k: number) => (toks[k] === '\\mathbf' ? (/^[RNZQC]$/.test(toks[k + 1] ?? '') ? toks[k + 1] : toks[k + 1] === '{' && /^[RNZQC]$/.test(toks[k + 2] ?? '') && toks[k + 3] === '}' ? toks[k + 2] : null) : null)
  toks.forEach((t, k) => {
    // ∈ の後・写像の両側 f:\mathbf R\to\mathbf R・成分の体 M_n(\mathbf R)
    const map = t === ':' && toks.slice(k, k + 14).includes('\\to')
    const field = (t === '(' || t === ',') && /(?:M|GL|SL|O|SO)(?:_\w|_\{[^{}]*\})\((?:\w,)?$/.test(toks.slice(Math.max(0, k - 12), k + 1).join('').replace(/\\(?:left|operatorname|mathrm)|[{}](?=\(|_)/g, ''))
    const told = t.startsWith('\\text{') && /^\\text\{\s*(?:で|上|の|から)/.test(toks[letter(k + 1) !== null && toks[k + 2] === '{' ? k + 5 : k + 3] ?? '')
    const c = ['\\in', '\\notin', '\\subset', '\\subseteq'].includes(t) || map || field || told ? letter(k + 1) : null
    if (c) sets.add(c)
  })
  if (!sets.size) return toks
  return toks.map((t, k) => (t === '\\mathbf' && sets.has(letter(k) ?? '') ? '\\mathbb' : t))
}

/** 字の縦線 ∣（画面の数式の写しでは |x| もこの字）: 式の始まる所で開いて、同じ深さで閉じる 2 本は絶対値、ほかは「割り切る」・集合の区切り */
function signBars(toks: Tok[]): Tok[] {
  if (!toks.includes('∣')) return toks
  const out = toks.slice()
  const starts = (t: Tok | undefined) => t === undefined || OPEN.has(t) || t === '{' || t === '|' || t === '&' || /^[-+*/,:;]$/.test(t) || SPACE.has(t) || RELATIONS.has(t) || t === '\\left' || t === '∣'
  const ends = (t: Tok | undefined) => t === undefined || CLOSE.has(t) || /^[-+*/,;^_}&]$/.test(t) || SPACE.has(t) || RELATIONS.has(t) || t === '\\right' || t === '\\\\'
  const pair = (a: number, b: number) => {
    out[a] = '\uE000'
    out[b] = '\uE001'
  }
  const waiting: { at: number; depth: number }[] = []
  let depth = 0
  for (let k = 0; k < out.length; k++) {
    if (OPEN.has(out[k]) || out[k] === '{') depth++
    else if (CLOSE.has(out[k]) || out[k] === '}') {
      depth--
      while (waiting.length && waiting[waiting.length - 1].depth > depth) waiting.pop()
    }
    if (toks[k] !== '∣' || out[k] !== '∣') continue
    const top = waiting.at(-1)
    if (starts(toks[k - 1]) && (toks[k - 1] !== '∣' || top?.at === k - 1)) waiting.push({ at: k, depth })
    else if (top && top.depth === depth) {
      waiting.pop()
      pair(top.at, k)
    } else if (out[k + 1] !== '∣') {
      // 2∣E∣ は 2|E|、a∣b∣c は割り切るの並び
      for (let j = k + 1, inner = 0; j < out.length; j++) {
        if (OPEN.has(out[j]) || out[j] === '{') inner++
        else if (CLOSE.has(out[j]) || out[j] === '}') {
          if (inner-- === 0) break
        } else if (inner === 0 && out[j] === '∣') {
          if (ends(out[j + 1])) pair(k, j)
          break
        } else if (inner === 0 && (out[j] === ',' || CLAUSE.has(out[j]))) break
      }
    }
  }
  out.forEach((t, k) => {
    if (t === '∣') out[k] = out[k + 1] !== '_' ? '\\mid' : lastOpen(out.slice(0, k)) === '.' ? '\uE001' : '|'
  })
  return out.flatMap((t) => (t === '\uE000' ? ['\\left', '|'] : t === '\uE001' ? ['\\right', '|'] : [t]))
}

/** そろえない行: 文字列の中身を 1 字ずつ読む行と、% の注釈のある行（注釈は latexPaste.ts が先に消す） */
const QUOTED = /"|(?<!\\)%[^%\n]*\n|\\operatorname\s*\{(?:lsystem|surface)\}/
/** 書き替えるものがあるかもしれない行か（ほとんどの行はここで終わる） */
const MAYBE = /[^\x00-\x7f]|~|\\(?:[!>/]|[dtc]frac|[dt]binom|mleft|mright|[lr]paren|leqq?(?![a-z])|leqslant|geqq?(?![a-z])|geqslant|neq|(?:long|Long)?rightarrow|longmapsto|implies|Long(?:left)?rightarrow|isin|smallsetminus|bm(?![a-z])|(?:thin|med|thick|negthin|en|h|m)?space|enskip|differentialD|dd(?![a-z])|tg|arctg|varlim|cr(?![a-z])|tabularnewline|newline|Bbb|mathds|mathbbm|[RNZQC](?![a-zA-Z])|[rR]eals|natnums|cnums|Complex|doubleprime|(?:display|text|script|scriptscript)style|(?:no|display)?limits|strut|mathstrut|null|relax|nobreak|allowbreak|break|nonumber|notag|rm(?![a-z])|bf(?![a-z])|it(?![a-z])|cal(?![a-z])|sf(?![a-z])|frak|mathnormal|protect|noindent|centering|[hv]?phantom|m?kern|[hm]skip|math(?:op|rel|bin|ord|open|close|punct|inner)|smash|ensuremath|not(?![a-z])|mathrm|operatorname|text|textrm|mbox|hbox|textnormal|textup|over(?![a-z])|choose|p?matrix(?![a-z])|cases(?![a-z])|underset|overline|underline|prime|mathbf|begin|big|Big|[,;: ]|q?quad)|\{\s*\\left|\\(?:sin|cos|tan|cot|log|ln|exp|sinh|cosh|tanh)\s*(?:\^\s*(?:\d|\{[^{}]*\})\s*)?\{|\\(?:\{|lbrace)[^|:]*(?:[|:]|\\vert)/

const cache = new Map<string, string>()

/** 書き方をそろえた LaTeX。直す所が無ければ、同じ文字列をそのまま返す */
export function canonicalSpelling(latex: string): string {
  if (!MAYBE.test(latex) || QUOTED.test(latex)) return latex
  const hit = cache.get(latex)
  if (hit !== undefined) return hit
  const toks = split(latex)
  let out = latex
  if (toks) {
    const now = boldSets(places(environments(shapes(signBars(single(toks))))))
    if (now.length !== toks.length || now.some((t, k) => t !== toks[k])) out = joinTokens(now)
  }
  if (cache.size > 2000) cache.clear()
  cache.set(latex, out)
  return out
}

const WRAPS: [Tok, Tok][] = [['$', '$'], ['\\[', '\\]'], ['\\(', '\\)']]
const STOPS = new Set(['.', ',', ';', '。', '、', '，', '．', '；', '｡', '､'])

/** 行の全体の囲み（$…$・\[…\]・{…}・equation）と、文の終わりの「.」「,」「。」を外す。途中の式には使わない */
export function bareRow(latex: string): string {
  if (!/^\s*(?:\$|\\[[(]|\{|\\begin\s*\{(?:equation|displaymath|math)|\\(?:displaystyle|textstyle))|[.,;。、，．；｡､$\]})\s]\s*$|\\(?:[,;:! ]|q?quad|tag\s*\{[^{}]*\}|label\s*\{[^{}]*\})\s*$/.test(latex) || QUOTED.test(latex)) return latex
  const whole = split(latex)
  if (!whole) return latex
  let toks = whole
  const size = toks.length
  for (;;) {
    const last = toks.at(-1)
    const before = toks.at(-2)
    if (last === undefined) return latex
    if (toks.length > 1 && (SPACE.has(last) || last === '\\!' || /^\\(?:tag|label)\{/.test(last))) toks = toks.slice(0, -1)
    else if (toks.length > 1 && STOPS.has(last) && !STOPS.has(before!) && !SIZE.test(before!) && !['\\right', '\\left', '\\middle', '\\mright'].includes(before!)) toks = toks.slice(0, -1)
    else if (/^\\(?:tag|label)\{/.test(toks[0]) || /^\\(?:display|text)style$/.test(toks[0])) toks = toks.slice(1)
    else {
      const wrap = WRAPS.find(([a, b]) => toks.length > 2 && toks[0] === a && last === b && !toks.slice(1, -1).includes(a === '$' && toks[1] !== '$' ? '$' : a === '$' ? '' : a))
      const env = environment(toks, 0)
      if (wrap) toks = toks.slice(1, -1)
      else if (env && env.next === toks.length && /^(?:equation\*?|displaymath|math)$/.test(env.name)) toks = env.body
      else if (toks[0] === '{' && last === '}' && toks.length > 2 && unit(toks, 0)?.[1] === toks.length) toks = toks.slice(1, -1)
      else break
    }
  }
  return toks.length === size ? latex : joinTokens(toks)
}
