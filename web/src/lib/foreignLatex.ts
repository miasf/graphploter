// ほかの道具・教科書・日本語入力から来る書き方を、この道具の読める LaTeX にそろえる（担当 kb1）。
//
// 1. Unicode の記号と全角の字（x² ≤ ∫₀¹ ＝ ２ｘ 𝑥 √(x+1)）→ LaTeX
// 2. 古い TeX・パッケージの命令（\over \choose {\rm d} \mathop \phantom \underset{x\to0}{\lim} \dd{x} \pdv{f}{x} \abs \R）→ 標準の命令
// 3. 場合分け・行列のほかの囲み（\left\{\begin{array}{ll}…、\bigl(\begin{smallmatrix}…、\pmatrix{…\cr…}）→ cases・pmatrix
//
// どれも「字の形」だけを変える（式の意味で分けない）。\text{…} の中の日本語には触らない。
// 貼り付けたときだけの決まり（文末の . と式番号 (3) を外すなど）は pastedLatex。テストは pasteSources.test.ts
import { argument } from './latexDecor.ts'

// ---- 1. Unicode ----

const SYMBOLS: Record<string, string> = {
  '−': '-', '–': '-', '‐': '-', '‑': '-', '⁄': '/', '∕': '/', '·': '\\cdot', '⋅': '\\cdot', '∙': '\\cdot',
  '×': '\\times', '÷': '\\div', '±': '\\pm', '∓': '\\mp', '∘': '\\circ', '∗': '\\ast',
  '≤': '\\le', '≦': '\\le', '⩽': '\\le', '≥': '\\ge', '≧': '\\ge', '⩾': '\\ge', '≠': '\\ne', '≈': '\\approx', '≒': '\\fallingdotseq', '≡': '\\equiv',
  '∼': '\\sim', '≅': '\\cong', '≃': '\\simeq', '∝': '\\propto', '≪': '\\ll', '≫': '\\gg',
  '∞': '\\infty', '∂': '\\partial', '∇': '\\nabla', '∑': '\\sum', '∏': '\\prod', '∫': '\\int', '∬': '\\iint', '∭': '\\iiint', '∮': '\\oint', '∯': '\\oiint',
  '∈': '\\in', '∉': '\\notin', '∋': '\\ni', '∪': '\\cup', '∩': '\\cap', '∖': '\\setminus', '⊂': '\\subset', '⊃': '\\supset', '⊆': '\\subseteq', '⊇': '\\supseteq',
  '⊊': '\\subsetneq', '⊈': '\\nsubseteq', '∅': '\\varnothing', '⋃': '\\bigcup', '⋂': '\\bigcap', '⊔': '\\sqcup',
  '∀': '\\forall', '∃': '\\exists', '¬': '\\neg', '∧': '\\land', '∨': '\\lor', '⊕': '\\oplus', '⊗': '\\otimes', '⊥': '\\perp', '∥': '\\parallel', '∠': '\\angle',
  '⇒': '\\Rightarrow', '⟹': '\\Rightarrow', '⇔': '\\Leftrightarrow', '⟺': '\\Leftrightarrow', '→': '\\to', '⟶': '\\to', '↦': '\\mapsto', '⟼': '\\mapsto',
  '∣': '\\mid', '‖': '\\|', '⟨': '\\langle', '⟩': '\\rangle', '〈': '\\langle', '〉': '\\rangle', '⌊': '\\lfloor', '⌋': '\\rfloor', '⌈': '\\lceil', '⌉': '\\rceil',
  '…': '\\ldots', '⋯': '\\cdots', '′': "'", '’': "'", '″': "''", '°': '^{\\circ}',
  'ℝ': '\\mathbb{R}', 'ℤ': '\\mathbb{Z}', 'ℕ': '\\mathbb{N}', 'ℚ': '\\mathbb{Q}', 'ℂ': '\\mathbb{C}', 'ℍ': '\\mathbb{H}', 'ℓ': '\\ell', 'µ': '\\mu',
  '½': '\\frac{1}{2}', '⅓': '\\frac{1}{3}', '⅔': '\\frac{2}{3}', '¼': '\\frac{1}{4}', '¾': '\\frac{3}{4}', '⅕': '\\frac{1}{5}', '⅙': '\\frac{1}{6}', '⅛': '\\frac{1}{8}',
  '，': ',', '、': ',', '　': ' ', '\u00a0': ' ', '\u2002': ' ', '\u2003': ' ', '\u2009': ' ', '\u200a': ' ', '\u202f': ' ', '\u200b': '', '\u2060': '', '\ufeff': '', '\u2061': '', '\u2062': '',
  '｛': '\\{', '｝': '\\}', '～': '\\sim', '￥': '\\', '〔': '[', '〕': ']', '［': '[', '］': ']',
}
const GREEK = 'α alpha β beta γ gamma δ delta ε varepsilon ϵ epsilon ζ zeta η eta θ theta ϑ vartheta ι iota κ kappa λ lambda μ mu ν nu ξ xi π pi ρ rho σ sigma ς varsigma τ tau υ upsilon φ varphi ϕ phi χ chi ψ psi ω omega Γ Gamma Δ Delta Θ Theta Λ Lambda Ξ Xi Π Pi Σ Sigma Φ Phi Ψ Psi Ω Omega'.split(' ')
for (let k = 0; k < GREEK.length; k += 2) SYMBOLS[GREEK[k]] = `\\${GREEK[k + 1]}`

const digits = (from: string, to: string) => Object.fromEntries([...from].map((c, k) => [c, [...to][k]]))
const RAISED = digits('⁰¹²³⁴⁵⁶⁷⁸⁹⁺⁻⁼⁽⁾ⁿⁱᵀᵃᵇᶜᵈᵉᵏᵐᵖᵗˣʸᶻ', '0123456789+-=()niTabcdekmptxyz')
const LOWERED = digits('₀₁₂₃₄₅₆₇₈₉₊₋₌₍₎ₐₑₕᵢⱼₖₗₘₙₒₚᵣₛₜᵤᵥₓ', '0123456789+-=()aehijklmnoprstuvx')
const runs = (t: Record<string, string>) => new RegExp(`[${Object.keys(t).join('')}]+`, 'g')
const RAISED_RUN = runs(RAISED)
const LOWERED_RUN = runs(LOWERED)

/** 数学用の英字（𝑥 𝐱 𝔸 𝒜）の書体。始まりの番号から 52 字ずつ */
const FACES: readonly (readonly [number, string])[] = [
  [0x1d400, 'mathbf'], [0x1d434, ''], [0x1d468, 'mathbf'], [0x1d49c, 'mathcal'], [0x1d4d0, 'mathcal'], [0x1d504, 'mathfrak'], [0x1d538, 'mathbb'],
  [0x1d56c, 'mathfrak'], [0x1d5a0, ''], [0x1d5d4, 'mathbf'], [0x1d608, ''], [0x1d63c, 'mathbf'], [0x1d670, ''],
]
function styledLetter(c: string): string {
  const plain = c.normalize('NFKC')
  const face = FACES.findLast(([from]) => from <= c.codePointAt(0)!)?.[1] ?? ''
  if (!/^[A-Za-z]$/.test(plain)) return SYMBOLS[plain] ?? plain
  return face ? `\\${face}{${plain}}` : plain
}

/** `\text{…}` などの、普通の字の部分は変えない */
const WORDS = /\\(?:text(?:rm|it|bf|sf|tt|normal|up)?|mbox|operatorname\*?|label|tag\*?)\s*\{(?:[^{}\\]|\\.)*\}|"[^"]*"/g

function outsideWords(s: string, f: (part: string) => string): string {
  let out = ''
  let from = 0
  for (const m of s.matchAll(WORDS)) {
    out += f(s.slice(from, m.index)) + m[0]
    from = m.index + m[0].length
  }
  return out + f(s.slice(from))
}

/** 根号の記号 √x・√2・√(x+1) → \sqrt{…}（括弧が無ければ、すぐ後ろの数か文字 1 つ） */
function rootSigns(s: string): string {
  for (let k = s.search(/[√∛∜]/); k >= 0; k = s.search(/[√∛∜]/)) {
    const head = { '√': '\\sqrt', '∛': '\\sqrt[3]', '∜': '\\sqrt[4]' }[s[k]]!
    let j = k + 1
    while (s[j] === ' ') j++
    let body: string
    let end: number
    if (s[j] === '(' || s.startsWith('\\left(', j)) {
      const open = s.indexOf('(', j)
      let depth = 0
      end = open
      for (; end < s.length; end++) if (s[end] === '(') depth++
      else if (s[end] === ')' && --depth === 0) break
      body = s.slice(open + 1, end).replace(/\\right\s*$/, '')
      end++
    } else {
      const one = /^(?:\d+(?:\.\d+)?|\\[a-zA-Z]+|[A-Za-z])/.exec(s.slice(j))
      const braced = one ? null : argument(s, j)
      if (!one && !braced) return s.slice(0, k) + head + '{}' + s.slice(k + 1)
      body = one ? one[0] : braced![0]
      end = one ? j + one[0].length : braced![1]
    }
    s = `${s.slice(0, k)}${head}{${body}}${s.slice(end)}`
  }
  return s
}

const asciiSymbols = (s: string) => {
  if (!/[^\x00-\x7f]/.test(s)) return s
  s = s.replace(/[\uff01-\uff5e]/g, (c) => SYMBOLS[c] ?? String.fromCharCode(c.charCodeAt(0) - 0xfee0))
  s = s.replace(LOWERED_RUN, (run) => `_{${[...run].map((c) => LOWERED[c]).join('')}}`).replace(RAISED_RUN, (run) => `^{${[...run].map((c) => RAISED[c]).join('')}}`)
  // 和・積の記号の代わりに打った、ギリシャ文字の Σ・Π
  s = s.replace(/([ΣΠ])(?=\s*[_^])/g, (c) => (c === 'Σ' ? '∑' : '∏'))
  s = s.replace(/[\u{1d400}-\u{1d7ff}]/gu, styledLetter)
  s = s.replace(/[^\x00-\x7f]/g, (c, at: number, all: string) => {
    const to = SYMBOLS[c]
    if (to === undefined) return c
    return /[a-zA-Z]$/.test(to) && /[a-zA-Z]/.test(all[at + 1] ?? '') ? `${to} ` : to
  })
  return rootSigns(s)
}

// ---- 2. 命令 ----

/** 引数の中身をそのまま残す命令 */
const TRANSPARENT = new Set(['mathord', 'mathbin', 'mathopen', 'mathclose', 'mathpunct', 'mathinner', 'ensuremath', 'mathnormal', 'smash', 'mathsurround', 'qty', 'mathmakebox'])
/** 引数ごと消える命令 */
const INVISIBLE = new Set(['phantom', 'hphantom', 'vphantom', 'hspace', 'vspace', 'rule'])
/** それだけで消える命令 */
const NOTHING = new Set(['strut', 'mathstrut', 'hfill', 'hfil', 'noindent', 'null', 'relax', 'allowbreak', 'nobreak', 'break', 'newline', 'cr'])
/** 囲む命令（パッケージや、教科書の著者がよく決める名前） */
const FENCES: Record<string, readonly [string, string]> = {
  abs: ['\\left|', '\\right|'], norm: ['\\left\\Vert ', '\\right\\Vert '], floor: ['\\left\\lfloor ', '\\right\\rfloor '], ceil: ['\\left\\lceil ', '\\right\\rceil '],
  paren: ['\\left(', '\\right)'], set: ['\\left\\{', '\\right\\}'], Set: ['\\left\\{', '\\right\\}'],
}
const LETTERS: Record<string, string> = {
  R: 'R', N: 'N', Z: 'Z', Q: 'Q', C: 'C', RR: 'R', NN: 'N', ZZ: 'Z', QQ: 'Q', CC: 'C', reals: 'R', Reals: 'R', integers: 'Z', naturals: 'N', cnums: 'C', Complex: 'C',
}
/** 命令としては無いが、名前として読めるもの */
const NAMES = new Set([
  'sinc', 'arcsinh', 'arccosh', 'arctanh', 'arsinh', 'arcosh', 'artanh', 'sech', 'csch', 'cosec', 'sgn', 'sign', 'erf', 'erfc', 'lcm', 'rank', 'tr', 'Tr', 'diag', 'argmin', 'argmax',
  'supp', 'Var', 'Cov', 'Res', 'grad', 'rot', 'curl', 'Log', 'Arg', 'nullity', 'cl', 'conv',
])
/** 大文字で始める・略すなど、本ごとに違う名前 → この道具の名前 */
const SAME_NAMES: Record<string, string> = {
  Tr: '\\operatorname{tr}', trace: '\\operatorname{tr}', Ker: '\\ker', Det: '\\det', Dim: '\\dim', deg: '\\deg', rk: '\\operatorname{rank}',
  Grad: '\\operatorname{grad}', Div: '\\operatorname{div}', Curl: '\\operatorname{curl}', laplacian: '\\nabla^{2}',
}
/** 添字のある名前（体のトレース Tr_{K/ℚ}・部分トレース Tr_2）と、自分で決める行 `Det(x)=…` は変えない */
const NOT_THE_NAME = /^\s*(?:_|(?:\\left)?\(\s*(?:\\[a-z]+|[a-z])\s*(?:\\right)?\)\s*:?=)/
/** 下に条件・上に端を書ける作用素 */
const LIMITS = /^(?:\\(?:lim|limsup|liminf|varlimsup|varliminf|max|min|sup|inf|sum|prod|coprod|int|iint|iiint|bigcup|bigcap|bigvee|bigwedge|bigoplus|bigotimes|bigsqcup|argmin|argmax)|\\operatorname\{arg(?:min|max)\})$/
/** 「定義により等しい」の印が上に付いた等号 */
const DEFINED = /^(?:\\(?:text|mathrm|textrm|operatorname)\{\s*(?:def\.?|定義)\s*\}|def|\\triangle|\\Delta)$/

const wrap = (body: string, rest: string) => (/^\s*[_^']/.test(rest) && !/^(?:[a-zA-Z0-9]|\\[a-zA-Z]+)$/.test(body.trim()) ? `{${body}}` : body)

interface Reader {
  s: string
  at: number
}
/** 次の引数（無ければ null。位置は進めない） */
function take(r: Reader): string | null {
  const got = argument(r.s, r.at)
  if (!got) return null
  r.at = got[1]
  return got[0]
}
function option(r: Reader): string | null {
  const m = /^\s*\[([^\]]*)\]/.exec(r.s.slice(r.at))
  if (!m) return null
  r.at += m[0].length
  return m[1]
}
const star = (r: Reader) => {
  const m = /^\s*\*/.exec(r.s.slice(r.at))
  if (m) r.at += m[0].length
}
const braced = (r: Reader) => /^\s*\{/.test(r.s.slice(r.at))

/** 名前だけの作用素（\lim・\operatorname{arg\,min}・\mathrm{max}）を、命令 1 つに */
function operatorOf(base: string): string {
  const b = base.trim().replace(/\\(?:no)?limits(?![a-zA-Z])/g, '').trim()
  const inner = /^\\(?:operatorname\*?|mathrm|text|textrm|mathop)\s*\{([\s\S]*)\}$/.exec(b)?.[1] ?? b
  const word = inner.replace(/\\[,;:! ]|\\thinspace|[\s{}]/g, '').replace(/^\\(?=arg\\)/, '').replace(/^arg\\(min|max)$/, 'arg$1')
  if (/^arg(?:min|max)$/.test(word)) return `\\operatorname{${word}}`
  return /^(?:lim|limsup|liminf|max|min|sup|inf|det|gcd|sin|cos|tan|exp|ln|log)$/.test(word) ? `\\${word}` : b
}

/** 物理の記法の微分 \dv[n]{f}{x}・\pdv{f}{x}{y} */
function derivative(r: Reader, d: string): string | null {
  star(r)
  const order = option(r)
  const first = take(r)
  if (first === null) return null
  const parts = [first]
  while (parts.length < (d === 'd' ? 2 : 3) && braced(r)) parts.push(take(r)!)
  const [f, ...by] = parts.length === 1 ? ['', first] : parts
  const n = order ?? (by.length > 1 ? String(by.length) : '')
  const sup = n ? `^{${n}}` : ''
  const under = by.length > 1 ? by.map((x) => `${d} ${x}`).join('') : `${d} ${by[0]}${sup}`
  return `\\frac{${d}${sup} ${f}}{${under}}`
}

/** 命令 `\name` の書き換え。null なら、そのまま */
function command(name: string, r: Reader): string | null {
  const rest = () => r.s.slice(r.at)
  if (Object.hasOwn(LETTERS, name)) return `\\mathbb{${LETTERS[name]}}`
  if (NAMES.has(name)) return `\\operatorname{${name}}`
  if (NOTHING.has(name)) return ' '
  if (name === 'hskip' || name === 'kern' || name === 'mskip' || name === 'mkern') {
    const m = /^\s*-?[\d.]+\s*(?:pt|mm|cm|in|em|ex|mu|pc)/.exec(rest())
    if (!m) return null
    r.at += m[0].length
    return ' '
  }
  if (INVISIBLE.has(name)) {
    star(r)
    option(r)
    return take(r) === null ? null : name === 'rule' && take(r) === null ? null : ' '
  }
  if (TRANSPARENT.has(name)) {
    if (!braced(r)) return null
    const body = foreignCommands(take(r)!)
    return wrap(body, rest())
  }
  if (name === 'mathop') {
    if (!braced(r)) return null
    const body = foreignCommands(take(r)!)
    return body.trim() === '' ? '' : operatorOf(body)
  }
  if (name === 'operatorname') {
    const from = r.at
    star(r)
    const body = braced(r) ? take(r) : null
    if (body === null) return null
    if (/^\s*d\s*$/.test(body)) {
      // 立体の d（\operatorname{d}\!x）: 後ろが文字なら微分の d
      const next = /^(?:\\[,!;:]|\s)*(?=[a-zA-Z\\])(?!\\(?:left|big))/.exec(rest())
      if (next && !/^\\(?:left|big|in|to|le|ge|mid|cdot|times)/.test(rest().slice(next[0].length))) {
        r.at += next[0].length
        return 'd'
      }
    }
    if (Object.hasOwn(SAME_NAMES, body.trim()) && !NOT_THE_NAME.test(rest())) return SAME_NAMES[body.trim()]
    const to = /^\s*\\(?:sin|cos|tan|exp|ln|log|max|min|sup|inf|lim|det|gcd)\s*$/.test(body) ? body.trim() : operatorOf(`\\operatorname{${body}}`)
    const known = r.s.slice(from, r.at)
    return to === `\\operatorname${known}` || to === `\\operatorname{${body}}` ? `\\operatorname${known}` : to
  }
  if (name === 'arg') {
    const m = /^(?:\\[,!]|\s)*\\(min|max)(?![a-zA-Z])/.exec(rest())
    if (!m) return null
    r.at += m[0].length
    return `\\operatorname{arg${m[1]}}`
  }
  if (Object.hasOwn(FENCES, name)) {
    star(r)
    if (!braced(r)) return null
    const [open, close] = FENCES[name]
    let body = foreignCommands(take(r)!)
    if (name === 'Set') body = body.replace(/(?<!\\)\|/, '\\mid ')
    return open + body + close
  }
  if (name === 'dd') {
    const n = option(r)
    if (rest().trim() === '') return null
    const x = take(r)
    return x === null ? null : `\\,d${n ? `^{${n}}` : ''}${/^\\/.test(x) || x.length === 1 ? x : `{${x}}`}`
  }
  if (name === 'dv' || name === 'odv') return derivative(r, 'd')
  if (name === 'pdv') return derivative(r, '\\partial')
  if (name === 'laplacian') return '\\nabla^{2}'
  if (name === 'vb' || name === 'va' || name === 'vu' || name === 'pmb') {
    star(r)
    const x = take(r)
    return x === null ? null : `\\${name === 'va' ? 'vec' : name === 'vu' ? 'hat' : 'mathbf'}{${x}}`
  }
  if (name === 'mbox' || name === 'textnormal' || name === 'textup' || name === 'hbox') {
    if (!braced(r)) return null
    return wordsWithMath(take(r)!)
  }
  if (name === 'text' || name === 'textrm') {
    const body = braced(r) ? argument(r.s, r.at)?.[0] : undefined
    if (body === undefined || (!body.includes('$') && !(name === 'textrm' && /^ *(?:if|for|when|otherwise|else)(?![a-z])/i.test(body))) || body.includes('"')) return null
    return wordsWithMath(take(r)!)
  }
  if (name === 'underset' || name === 'overset' || name === 'stackrel') {
    const from = r.at
    const mark = take(r)
    const base = mark === null ? null : take(r)
    if (mark === null || base === null) return null
    const op = operatorOf(foreignCommands(base))
    const [, head, tail] = /^(\\[a-zA-Z]+(?:\{arg(?:min|max)\})?)((?:_\{[\s\S]*\}|\^\{[\s\S]*\})?)$/.exec(op) ?? []
    if (head && LIMITS.test(head)) return `${head}${tail}${name === 'underset' ? '_' : '^'}{${foreignCommands(mark)}}`
    if (op === '=' && DEFINED.test(mark.trim())) return '='
    r.at = from
    return null
  }
  if (name === 'pmatrix' || name === 'matrix' || name === 'bmatrix' || name === 'cases') {
    if (!braced(r)) return null
    const body = foreignCommands(take(r)!.replace(/\\cr(?![a-zA-Z])/g, '\\\\')).replace(/(?:\\\\\s*)+$/, '')
    return `\\begin{${name}}${body}\\end{${name}}`
  }
  if (/^[bB]igg?[lrm]?$/.test(name)) {
    // F(x)\Big|_{x=2}
    const m = /^\s*(?:\||\\[lr]?vert(?![a-zA-Z]))(?=\s*[_^])/.exec(rest())
    if (!m) return null
    r.at += m[0].length
    return '\\Big\\vert'
  }
  return null
}

/** 言葉の中の数式 `if $x>0$` → `\text{if }x>0` */
function wordsWithMath(body: string): string {
  return body.split(/(?<!\\)\$/).map((part, k) => (k % 2 ? foreignCommands(part) : part === '' ? '' : `\\text{${part}}`)).join('')
}

function foreignCommands(s: string): string {
  let out = ''
  const r: Reader = { s, at: 0 }
  while (r.at < s.length) {
    if (s[r.at] !== '\\') {
      out += s[r.at++]
      continue
    }
    const name = /^\\([a-zA-Z]+)/.exec(s.slice(r.at))?.[1]
    if (!name) {
      out += s.slice(r.at, r.at + 2)
      r.at += 2
      continue
    }
    const from = r.at
    r.at += name.length + 1
    const to = command(name, r)
    if (to === null) {
      r.at = from + name.length + 1
      out += `\\${name}`
      continue
    }
    out += to
    if (/\\[a-zA-Z]+$/.test(out) && /^[a-zA-Z]/.test(s.slice(r.at))) out += ' '
  }
  return out
}

/** `{` の位置から、対の `}` の位置 */
function closing(s: string, open: number): number {
  for (let j = open, depth = 0; j < s.length; j++) {
    if (s[j] === '\\') j++
    else if (s[j] === '{') depth++
    else if (s[j] === '}' && --depth === 0) return j
  }
  return -1
}
/** 位置 k を囲む、いちばん内側の `{`。無ければ -1 */
function opening(s: string, k: number): number {
  const open: number[] = []
  for (let j = 0; j < k; j++) {
    if (s[j] === '\\') j++
    else if (s[j] === '{') open.push(j)
    else if (s[j] === '}') open.pop()
  }
  return open.at(-1) ?? -1
}

const SWITCH = /\{\s*\\(rm|bf|it|sl|cal|sf|tt|em|bb|frak|mit)(?![a-zA-Z])\s*/
const SWITCH_TO: Record<string, string> = { rm: 'mathrm', bf: 'mathbf', cal: 'mathcal', bb: 'mathbb', frak: 'mathfrak' }
const INFIX = /\\(over|choose|atop|brace|brack)(?![a-zA-Z])/
const INFIX_TO: Record<string, (a: string, b: string) => string> = {
  over: (a, b) => `\\frac{${a}}{${b}}`,
  choose: (a, b) => `\\binom{${a}}{${b}}`,
}

/** 古い TeX の、括弧の中で効く命令 `{\rm d}`・`{a \over b}`・`{n \choose k}` */
function groupCommands(s: string): string {
  for (let m = SWITCH.exec(s); m; m = SWITCH.exec(s)) {
    const end = closing(s, m.index)
    if (end < 0) break
    const face = SWITCH_TO[m[1]]
    const body = s.slice(m.index + m[0].length, end).trim()
    const grouped = /(?:[_^]|\\[a-zA-Z]+|\})\s*$/.test(s.slice(0, m.index))
    const text = face ? `\\${face}{${body}}` : body
    s = s.slice(0, m.index) + (grouped ? `{${text}}` : text) + s.slice(end + 1)
  }
  for (let m = INFIX.exec(s); m && Object.hasOwn(INFIX_TO, m[1]); m = INFIX.exec(s)) {
    const open = opening(s, m.index)
    const end = open < 0 ? -1 : closing(s, open)
    if (end < 0) break
    const text = INFIX_TO[m[1]](s.slice(open + 1, m.index).trim(), s.slice(m.index + m[0].length, end).trim())
    const grouped = /(?:[_^]|\\(?!cdot|times|pm|mp|div|le|ge|in|quad)[a-zA-Z]+|\]|\})\s*$/.test(s.slice(0, open))
    s = s.slice(0, open) + (grouped ? `{${text}}` : text) + s.slice(end + 1)
  }
  return s
}

/** 値を入れる縦線・端の差の縦線 `F\Big|_{x=2}`・`F\big|_{0}^{1}` → `\left.F\right|_{…}`（F は、左の関係記号・カンマ・開いた括弧まで） */
function evaluationBars(s: string): string {
  const at = s.search(/\\Big\\vert\s*(?=_)/)
  if (at < 0) return s
  const sub = argument(s, at + /^\\Big\\vert\s*/.exec(s.slice(at))![0].length + 1)
  // 名前の付いた範囲への制限 f|_A・点での値 |_{(1,2)} は、今までの読みのまま
  if (!sub || !(sub[0].includes('=') || /^\s*\^/.test(s.slice(sub[1])))) return s
  let from = at
  let depth = 0
  const parts = [...s.slice(0, at).matchAll(/\\(?:left|right)\s*(?:\\?[^a-zA-Z\s]|\\[a-zA-Z]+)|\\(?:[a-zA-Z]+|[^])|[^]/g)]
  for (let k = parts.length - 1; k >= 0; k--) {
    const t = parts[k][0]
    if (/^(?:[)\]}]|\\right)/.test(t)) depth++
    else if (/^(?:[([{]|\\left)/.test(t)) {
      if (depth-- === 0) break
    } else if (depth === 0 && /^(?:[=<>,]|\\(?:le|ge|leq|geq|ne|neq|quad|qquad|Rightarrow|iff))$/.test(t)) break
    from = parts[k].index
  }
  const body = s.slice(from, at).trim()
  return body === '' ? s : `${s.slice(0, from)}\\left.${body}\\right|${s.slice(at).replace(/^\\Big\\vert\s*/, '')}`
}

/** 空きを詰めるための括弧 `x{\times}2`・`a{=}b`・桁の区切り `1{,}000`（3 桁ずつでなければ小数点 `1{,}5`） */
function loneOperators(s: string): string {
  s = s.replace(/(?<![\d}])\d{1,3}(?:\{,\}\d{3})+(?!\d)/g, (n) => n.replaceAll('{,}', '')).replace(/(\d)\{,\}(?=\d)/g, '$1.')
  return s.replace(/(?<![_^\\}\]]\s*|\\[a-zA-Z]+\s*)\{\s*([=<>+\-]|\\(?:times|cdot|pm|mp|div|le|ge|leq|geq|ne|neq|in|to|equiv|approx|cup|cap|land|lor|wedge|circ|mid)(?![a-zA-Z]))\s*\}/g, '$1 ')
}

// ---- 3. 囲み ----

const OTHERWISE = /^\s*(?:\\left)?\(?\s*(?:\\(?:text|textrm|mathrm)\s*\{\s*(?:otherwise|else|それ以外|その他|その他のとき|上記以外)[^{}]*\})\s*(?:\\right)?\)?\s*$/
const isCondition = (cell: string) => OTHERWISE.test(cell) || /[<>=]|\\(?:lt|gt|le|leq|leqslant|ge|geq|geqslant|ne|neq|in|notin|text|textrm|mid)(?![a-zA-Z])/.test(cell)

/** 行と欄に分ける（中の環境・括弧は 1 つのまとまり） */
function splitCells(body: string): string[][] {
  const rows: string[][] = [['']]
  let depth = 0
  for (let k = 0; k < body.length; ) {
    const cmd = /^\\(?:[a-zA-Z]+|[^])/.exec(body.slice(k))?.[0]
    const t = cmd ?? body[k]
    k += t.length
    if (t === '{' || t === '\\begin') depth++
    if (t === '}' || t === '\\end') depth--
    // \begin{…} の名前の括弧は、上の 1 段のほかに開いて閉じる
    if (depth === 0 && t === '\\\\') rows.push([''])
    else if (depth === 0 && t === '&') rows.at(-1)!.push('')
    else {
      const row = rows.at(-1)!
      row[row.length - 1] += t
    }
  }
  if (rows.length > 1 && rows.at(-1)!.every((c) => c.trim() === '')) rows.pop()
  return rows
}

const trailing = /(?:\\[,;:! ]|\\q?quad(?![a-zA-Z])|\s)*[,.;，．、。](?:\\[,;:! ]|\\q?quad(?![a-zA-Z])|\s)*$/
const FENCE_DOT = /\\(?:left|right)\s*\.$/
const cut = (cell: string) => (/\.\.$/.test(cell.trim()) || FENCE_DOT.test(cell.trim()) ? cell : cell.replace(trailing, ''))

/** 条件の欄の言葉 `(x>0\text{ のとき})`・`x>0\text{ のとき}` */
const condition = (cell: string) => cell.replace(/\\(?:text|textrm)\s*\{\s*(?:のとき|の時|の場合|とき)\s*\}(?=\s*(?:\\right\s*)?\)?\s*$)/, '')

/** 場合分けの環境の中身を整える（句読点・括弧・空の欄） */
function casesBody(rows: string[][]): string {
  return rows.map((row) => row.map((c, k) => (k === 0 ? cut(c) : condition(cut(c)))).join('&')).join('\\\\')
}

/** 値と条件の 2 つの欄の並びか（連立の「左辺 & = 右辺」ではない） */
function valueAndCondition(rows: string[][]): string[][] | null {
  const filled = rows.map((row) => row.filter((c, k) => c.trim() !== '' || k === 0))
  if (!filled.every((r) => r.length === 2 && r[0].trim() !== '')) return null
  if (!filled.every(([, c]) => isCondition(c) && !/^\s*(?:[=<>]|\\(?:lt|gt|le|leq|ge|geq|ne|neq|equiv|in)(?![a-zA-Z]))/.test(c))) return null
  return filled
}

const CASE_ENV = /\\begin\s*\{(cases|dcases|rcases)\}((?:(?!\\begin\s*\{|\\end\s*\{)[\s\S])*)\\end\s*\{\1\}/g
const BRACED = /\\left\s*\\(?:\{|lbrace)\s*\\begin\s*\{(aligned|array|matrix|gathered)\}((?:(?!\\begin\s*\{(?:array|aligned)\})[\s\S])*?)\\end\s*\{\1\}\s*\\right\s*\.(?!\d)/g
const SMALL = /\\begin\s*\{(small)?matrix\}/
/** 括弧で囲んだ matrix・smallmatrix */
const FENCED = /(\\(?:left|[bB]igg?l?)\s*|)([([|]|\\lbrack|\\lvert|\\vert)\s*\\begin\s*\{((?:small)?matrix)\}((?:(?!\\begin\s*\{)[\s\S])*?)\\end\s*\{\3\}\s*(\\(?:right|[bB]igg?r?)\s*|)([)\]|]|\\rbrack|\\rvert|\\vert)/g

function environments(s: string): string {
  if (!s.includes('\\begin')) return s
  s = s.replace(BRACED, (all, env: string, body: string, at: number) => {
    const inner = env === 'array' ? body.replace(/^\s*(?:\[[a-z]\]\s*)?\{[^{}]*\}/, '') : body
    const rows = valueAndCondition(splitCells(inner))
    if (rows) return `\\begin{cases}${casesBody(rows)}\\end{cases}`
    return at === 0 || env !== 'array' ? all : `\\begin{cases}${inner}\\end{cases}`
  })
  s = s.replace(CASE_ENV, (all, _env: string, body: string) => {
    const rows = splitCells(body)
    const two = rows.some((r) => r.length > 1)
    const out = two ? casesBody(rows) : rows.map((r) => cut(r[0])).join('\\\\')
    return out === body ? all : `\\begin{cases}${out}\\end{cases}`
  })
  s = s.replace(/\\begin\s*\{subarray\}\s*\{[lcr]\}([\s\S]*?)\\end\s*\{subarray\}/g, '\\substack{$1}')
  if (SMALL.test(s)) {
    s = s.replace(FENCED, (all, _l, open: string, _env, body: string, _r, close: string) => {
      const pair = open.replace('\\lbrack', '[').replace(/\\l?vert/, '|') + close.replace('\\rbrack', ']').replace(/\\r?vert/, '|')
      const env = { '()': 'pmatrix', '[]': 'bmatrix', '||': 'vmatrix' }[pair]
      return env ? `\\begin{${env}}${body}\\end{${env}}` : all
    })
  }
  return s
}

// ---- 入口 ----

const COMMANDS = [
  ...TRANSPARENT, ...INVISIBLE, ...NOTHING, ...Object.keys(FENCES), ...Object.keys(LETTERS), ...NAMES, 'hskip', 'kern', 'mskip', 'mkern', 'mathop', 'operatorname', 'arg', 'dd', 'dv', 'odv', 'pdv',
  'laplacian', 'textrm', 'vb', 'va', 'vu', 'pmb', 'mbox', 'hbox', 'textnormal', 'textup', 'underset', 'overset', 'stackrel', 'pmatrix', 'bmatrix', 'matrix', 'cases',
]
const HAS_COMMAND = new RegExp(String.raw`\\(?:${COMMANDS.join('|')}|[bB]igg?[lrm]?)(?![a-zA-Z])|\\(?:text|textrm)\s*\{[^{}]*\$`)
const HAS_GROUP = /\\(?:rm|bf|it|sl|cal|sf|tt|em|bb|frak|mit|over|choose)(?![a-zA-Z])/
const HAS_ENV = /\\begin\s*\{(?:cases|dcases|rcases|aligned|gathered|array|(?:small)?matrix|subarray)\}/

/** どの行にも効く書き換え（字の形だけ） */
export function foreignLatex(latex: string): string {
  if (/[^\x00-\x7f]/.test(latex)) latex = outsideWords(latex, asciiSymbols)
  if (/\{\s*(?:\\[a-z]+|[=<>+\-,])\s*\}/.test(latex)) latex = loneOperators(latex)
  if (!latex.includes('\\')) return latex
  if (HAS_GROUP.test(latex)) latex = groupCommands(latex)
  if (HAS_COMMAND.test(latex)) latex = evaluationBars(foreignCommands(latex))
  if (HAS_ENV.test(latex)) latex = environments(latex)
  return latex
}

const SPACE = String.raw`(?:\\[,;:! ]|\\q?quad(?![a-zA-Z])|\s)*`
const EQUATION_NUMBER = new RegExp(String.raw`(?:(?:\\q?quad(?![a-zA-Z])|\\hfill|[ \t]{2,}|\t)${SPACE}\(\s*\d+(?:\.\d+)*[a-z]?\s*\)|\\l?eqno\s*\(?[\w.*]*\)?)\s*$`)
const LEADING_NUMBER = /^\(\d+(?:\.\d+)*\)(?:\s+|\\q?quad(?![a-zA-Z])\s*)(?=[^=]*=)/

/** 貼り付けたときだけの決まり: 文の終わりの句読点・式番号は式ではない。\mid x\mid は絶対値、集合の立体の R は ℝ */
export function pastedLatex(latex: string): string {
  latex = latex.trim()
  // 改行しない空白 ~ は、ただの空き（Unicode の ~ は plainMath で ∼ に）
  if (latex.includes('\\') || /~\s*[+\-=]|[+\-=]\s*~/.test(latex)) latex = latex.replace(/(?<!\\)~/g, ' ')
  const relation = /[=<>≤≥]|\\(?:le|ge|leq|geq|in)(?![a-zA-Z])/.test(latex)
  if (relation) latex = latex.replace(EQUATION_NUMBER, '').replace(LEADING_NUMBER, '')
  latex = cut(latex)
  latex = latex.replace(/(^|[=(,+\-]|\\left\()(\s*)\\mid(?![a-zA-Z])((?:(?!\\mid(?![a-zA-Z]))[^=])+)\\mid(?![a-zA-Z])/g, '$1$2\\left|$3\\right|')
  return latex.replace(/(\\in(?![a-zA-Z])\s*)\\math(?:bf|rm)\s*\{?\s*([RNZQC])(?![a-zA-Z])\s*\}?/g, '$1\\mathbb{$2}')
}

/** Unicode の記号の入った、LaTeX の命令の無い文（ウェブの頁・PDF・チャットから）を LaTeX に。読めない文なら null */
export function plainMath(text: string, functions: Record<string, string>): string | null {
  if (/\\[a-zA-Z]/.test(text) || !/[^\x00-\x7f]/.test(text)) return null
  // 集合の波括弧（_{…}・^{…} の括弧と分ける）
  let out = ''
  const open: boolean[] = []
  for (let k = 0; k < text.length; k++) {
    const c = text[k]
    if (c === '{') {
      const group = /[_^]\s*$/.test(text.slice(0, k))
      open.push(group)
      out += group ? c : '\\{'
    } else if (c === '}') out += (open.pop() ?? false) ? c : '\\}'
    else out += c
  }
  const latex = foreignLatex(out)
  // 変えられる記号が無かった（ふつうの日本語など）なら、今までどおりに
  if (latex === out || /[\u3040-\u30ff\u4e00-\u9fff]/.test(latex)) return null
  return latex.replace(/(?<![\\a-zA-Z{])[a-zA-Z]{2,}(?![a-zA-Z}])/g, (w) => (Object.hasOwn(functions, w) && !functions[w].includes('#') ? `${functions[w]} ` : w)).trim()
}
