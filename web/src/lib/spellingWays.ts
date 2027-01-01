// 同じ式の、ほかの LaTeX の書き方（教科書の原稿・数式入力の部品・ほかのソフトの出力）。意味を変えずに書き方だけを替える。
// 使うのは検査だけ: 表の行を書き替えて前後の答えを比べる道具（scripts/spelling-check.mjs）と、テスト（latexSpelling.test.ts）
const raw = String.raw

/** 名前・文・環境の名前など、書き替えない所 */
const KEPT = /\\(?:text|textrm|textbf|textit|operatorname\*?|mathrm|mathsf|mathbf|mathit|mathcal|mathscr|mathfrak|begin|end)\s*\{[^{}]*\}(?:\{[lcr|]+\})?/g

/** 書き替えない所を除いて f を掛ける */
function outside(latex: string, f: (part: string) => string): string {
  const kept: string[] = []
  const held = latex.replace(KEPT, (m) => `\uE100${String.fromCharCode(0xe200 + kept.push(m) - 1)}`)
  return f(held).replace(/\uE100([\uE200-\uF8FF])/g, (_, c: string) => kept[c.charCodeAt(0) - 0xe200])
}

/** 命令 a を b に（`\le` が `\left` に当たらないように、命令の終わりまで見る） */
const command = (a: string, b: string) => (s: string) =>
  outside(s, (p) => p.replace(new RegExp(raw`\\${a}(?![A-Za-z])(\s*)`, 'g'), (_, space: string, at: number, all: string) => b + (/[A-Za-z]$/.test(b) && /[A-Za-z]/.test(all[at + a.length + 1 + space.length] ?? '') ? ' ' : space)))
const swap = (from: RegExp, to: string | ((...m: string[]) => string)) => (s: string) => outside(s, (p) => p.replace(from, to as string))
const chain = (...fs: ((s: string) => string)[]) => (s: string) => fs.reduce((t, f) => f(t), s)

/** 対になる開き括弧・閉じ括弧の場所（`\left`・`\right` の付いていない、丸括弧だけ） */
function pairs(s: string): [number, number][] {
  const open: number[] = []
  const found: [number, number][] = []
  let brace = 0
  const depth: number[] = []
  for (let k = 0; k < s.length; k++) {
    if (s[k] === '\\') {
      k += (/^[A-Za-z]+/.exec(s.slice(k + 1))?.[0].length ?? 1)
      continue
    }
    if (s[k] === '{') brace++
    else if (s[k] === '}') brace--
    else if (s[k] === '(' && !/\\left\s*$/.test(s.slice(0, k))) {
      open.push(k)
      depth.push(brace)
    } else if (s[k] === ')' && !/\\right\s*$/.test(s.slice(0, k))) {
      const at = open.pop()
      if (at === undefined || depth.pop() !== brace || /[&]|\\\\/.test(s.slice(at, k))) return []
      found.push([at, k])
    }
  }
  return open.length ? [] : found
}
const sized = (l: string, r: string) => (s: string) => outside(s, (p) => {
  const marks = new Map(pairs(p).flatMap(([a, b]) => [[a, l], [b, r]] as [number, string][]))
  return p.split('').map((c, k) => (marks.get(k) ?? '') + c).join('')
})

const wide = (s: string) => s.replace(/[!-~]/g, (c) => String.fromCharCode(c.charCodeAt(0) + 0xfee0))
/** 積分と微分の d（`\,dx`・`\frac{d}{dx}`・`\frac{dy}{dx}`）。d を文字に使う行は替えない */
const differential = (d: string) => (s: string) => {
  if (!/\\i*nt(?![A-Za-z])|\\frac\s*\{?\s*d/.test(s)) return s
  return outside(s, (p) => p
    .replace(/(\\[,;]\s*)d(?=\s*(?:[a-z](?![a-z])|\\[a-z]+))/g, (_, a: string) => a + d)
    .replace(/\\frac\{d(\^\d|\^\{\d\})?([a-z]?)\}\{d([a-z])/g, (_, n: string | undefined, y: string, x: string) => `\\frac{${d.trimEnd()}${n ?? ''}${y && !n && /[a-z]$/.test(d.trimEnd()) ? ' ' : ''}${y}}{${d}${x}`))
}

const MATRIX = /\\begin\{([pbv])matrix\}([\s\S]*?)\\end\{\1matrix\}/g
const FENCE: Record<string, [string, string]> = { p: ['(', ')'], b: ['[', ']'], v: ['|', '|'] }
const columns = (body: string) => 'c'.repeat(body.split('\\\\')[0].split('&').length)
const matrix = (f: (kind: string, body: string) => string) => (s: string) => s.replace(MATRIX, (_, kind: string, body: string) => (body.includes('\\begin') ? _ : f(kind, body)))
const casesAs = (f: (body: string) => string) => (s: string) => s.replace(/\\begin\{cases\}([\s\S]*?)\\end\{cases\}/g, (_, body: string) => f(body))

const FUNCTIONS = 'sin|cos|tan|cot|sinh|cosh|tanh|log|ln|exp|arcsin|arccos|arctan|det|dim|ker|gcd|max|min|sup|inf|deg'
const SIGNS: Record<string, string> = {
  le: '≤', ge: '≥', ne: '≠', neq: '≠', leq: '≤', geq: '≥', in: '∈', notin: '∉', forall: '∀', exists: '∃', land: '∧', lor: '∨', lnot: '¬', neg: '¬', Rightarrow: '⇒', Leftrightarrow: '⇔', iff: '⇔',
  to: '→', infty: '∞', int: '∫', iint: '∬', oint: '∮', sum: '∑', prod: '∏', times: '×', cdot: '⋅', pm: '±', cup: '∪', cap: '∩', subset: '⊂', subseteq: '⊆', setminus: '∖', emptyset: '∅',
  partial: '∂', nabla: '∇', equiv: '≡', approx: '≈', mid: '∣', circ: '∘', oplus: '⊕', otimes: '⊗', langle: '⟨', rangle: '⟩', lfloor: '⌊', rfloor: '⌋', lceil: '⌈', rceil: '⌉', perp: '⊥', mapsto: '↦', sim: '∼', cong: '≅',
  dots: '…', cdots: '⋯', ell: 'ℓ', Delta: 'Δ', Omega: 'Ω', Gamma: 'Γ', Lambda: 'Λ', Sigma: 'Σ', Theta: 'Θ', triangle: '△', bigcup: '⋃', bigcap: '⋂', top: '⊤', nmid: '∤', complement: '∁', aleph: 'ℵ',
}
const LETTERS: Record<string, string> = { alpha: 'α', beta: 'β', gamma: 'γ', delta: 'δ', theta: 'θ', lambda: 'λ', mu: 'μ', pi: 'π', rho: 'ρ', sigma: 'σ', tau: 'τ', varphi: 'φ', phi: 'ϕ', omega: 'ω', xi: 'ξ', eta: 'η', kappa: 'κ', chi: 'χ', varepsilon: 'ε', psi: 'ψ', nu: 'ν', zeta: 'ζ' }
const unicode = (table: Record<string, string>) => swap(/\\([A-Za-z]+)(?![A-Za-z])\s*/g, (m, name) => (Object.hasOwn(table, name) ? table[name] : m))
const UPPER = '⁰¹²³⁴⁵⁶⁷⁸⁹'
const LOWER = '₀₁₂₃₄₅₆₇₈₉'
/** 数学用の斜体（文書の部品・PDF からの写し） */
const italic = (s: string) => outside(s, (p) => p.replace(/\\[A-Za-z]+|[A-Za-z]/g, (m) => (m.length > 1 ? m : m === 'h' ? 'ℎ' : String.fromCodePoint((m >= 'a' ? 0x1d44e - 97 : 0x1d434 - 65) + m.charCodeAt(0)))))
const doubled = (f: (c: string) => string) => (s: string) => s.replace(/\\mathbb\s*(?:\{([RNZQC])\}|([RNZQC])(?![A-Za-z]))/g, (_, a?: string, b?: string) => f((a ?? b)!))
const spaceBefore = (name: string) => name + (/[A-Za-z]$/.test(name) ? ' ' : '')
/** 波括弧の外の初めの = を、そろえる位置つきに */
const lined = (s: string, mark: string) => {
  let depth = 0
  for (let k = 0; k < s.length; k++) {
    if (s[k] === '{') depth++
    else if (s[k] === '}') depth--
    else if (s[k] === '=' && depth === 0) return s.slice(0, k) + mark + s.slice(k + 1)
  }
  return s
}
const wrap = (l: string, r: string) => (s: string) => l + s + r

/** 名前 → 書き替え。当てはまらない行はそのまま返す */
export const WAYS: Record<string, (latex: string) => string> = {
  // 分数・根・二項係数
  dfrac: command('frac', '\\dfrac'),
  tfrac: command('frac', '\\tfrac'),
  cfrac: command('frac', '\\cfrac'),
  'frac の波括弧': swap(/\\frac\s*(\d)\s*(\d)/g, '\\frac{$1}{$2}'),
  'frac の空き': swap(/\\frac\{(\d)\}\{(\d)\}/g, '\\frac $1 $2'),
  over: swap(/\\frac\{([^{}]*)\}\{([^{}]*)\}/g, '{$1 \\over $2}'),
  '分数を波括弧で囲む': swap(/(?<=^|[-+=(]|\\(?:sin|cos|log|lim_\{[^{}]*\}))\s*(\\frac\{[^{}]*\}\{[^{}]*\})(?!\s*[\^_'])/g, '{$1}'),
  '文字を波括弧で囲む': swap(/(?<=^|[-+=(,])([a-z])(?=\^|_)/g, '{$1}'),
  '行列を波括弧で囲む': (s) => s.replace(/(?<==|^|\\det)\s*(\\begin\{([pbv]matrix|cases)\}(?:(?!\\begin)[\s\S])*?\\end\{\2\})(?!\s*[\^_'])/g, '{$1}'),
  '集合の縦線の left.': swap(/\\left\\\{((?:(?!\\[{}]|\\left|\\right|\\mid)[\s\S])*)\\mid(?![A-Za-z])((?:(?!\\[{}]|\\left|\\right|\\mid)[\s\S])*)\\right\\\}/g, '\\left\\{\\left.$1\\right|$2\\right\\}'),
  '集合の縦線の right.': swap(/\\left\\\{((?:(?!\\[{}]|\\left|\\right|\\mid)[\s\S])*)\\mid(?![A-Za-z])((?:(?!\\[{}]|\\left|\\right|\\mid)[\s\S])*)\\right\\\}/g, '\\left\\{$1\\left|$2\\right.\\right\\}'),
  'abs・norm': chain(swap(/\\left\s*\|([^|\\]*)\\right\s*\|/g, '\\abs{$1}'), swap(/\\left\\\|([^|\\]*)\\right\\\|/g, '\\norm{$1}')),
  '式の番号 (1)': (s) => (/=/.test(s) ? `${s}\\quad\\cdots(1)` : s),
  '式の番号 ①': (s) => (/=/.test(s) ? `${s} …①` : s),
  'sqrt の波括弧': swap(/\\sqrt\s*(\d)/g, '\\sqrt{$1}'),
  dbinom: command('binom', '\\dbinom'),
  choose: swap(/\\binom\{([^{}]*)\}\{([^{}]*)\}/g, '{$1 \\choose $2}'),
  // 括弧の大きさ
  'left を外す': swap(/\\(?:left|right)(?=\s*[()[\]])\s*/g, ''),
  'left を付ける': sized('\\left', '\\right'),
  mleft: chain(sized('\\left', '\\right'), swap(/\\left(?![A-Za-z])/g, '\\mleft'), swap(/\\right(?![A-Za-z])/g, '\\mright')),
  bigl: sized('\\bigl', '\\bigr'),
  Big: sized('\\Big', '\\Big'),
  'bigl（left から）': chain(swap(/\\left(?=\s*(?:[([|]|\\\{|\\\|))\s*/g, '\\Bigl'), swap(/\\right(?=\s*(?:[)\]|]|\\\}|\\\|))\s*/g, '\\Bigr')),
  lparen: chain(swap(/\(/g, '\\lparen '), swap(/\)/g, '\\rparen ')),
  'lvert（絶対値）': chain(swap(/\\left\s*\|/g, '\\left\\lvert '), swap(/\\right\s*\|/g, '\\right\\rvert ')),
  'vert（絶対値）': chain(swap(/\\left\s*\|/g, '\\left\\vert '), swap(/\\right\s*\|/g, '\\right\\vert ')),
  '縦線（絶対値）': swap(/\\left\s*\|([^|\\]*)\\right\s*\|/g, '|$1|'),
  lVert: swap(/(\\left\s*)?\\\|((?:(?!\\\||\\right)[\s\S])+)(\\right\s*)?\\\|/g, (_, _l, body) => `\\lVert ${body}\\rVert `),
  'left lVert': swap(/(\\left\s*)?\\\|((?:(?!\\\||\\right)[\s\S])+)(\\right\s*)?\\\|/g, (_, _l, body) => `\\left\\lVert ${body}\\right\\rVert `),
  Vert: swap(/\\\|/g, '\\Vert '),
  lbrace: chain(swap(/\\\{/g, '\\lbrace '), swap(/\\\}/g, '\\rbrace ')),
  'left の波括弧': chain(swap(/(?<!\\left\s*)\\\{((?:(?!\\[{}]|\\left|\\right)[^&])*)\\\}/g, '\\left\\{$1\\right\\}')),
  'big の波括弧': chain(swap(/(?<!\\left\s*)\\\{((?:(?!\\[{}]|\\left|\\right)[^&])*)\\\}/g, '\\bigl\\{$1\\bigr\\}')),
  // 空き
  '関係の前後の空き': swap(/\\(?:le|ge|ne|in|to|Rightarrow|Leftrightarrow|land|lor|subset|subseteq|equiv|sim)(?![A-Za-z])|(?<![:&])=(?!&)/g, (m) => `\\;${spaceBefore(m)}\\;`),
  '関係の前後の細い空き': swap(/(?<![:&])=(?!&)/g, '\\,=\\,'),
  '負の空き': swap(/(?<![:&])=(?!&)/g, '\\!=\\!'),
  'かっこの内の空き': chain(swap(/\((?!\s*\\right)/g, '(\\,'), swap(/(?<!\\right\s*)\)/g, '\\,)')),
  '関数の後ろの負の空き': swap(/(\\(?:sin|cos|tan|log|ln|det|exp)(?![A-Za-z]))(\s*)(?=\\left|\()/g, '$1\\!'),
  '分数の後ろの細い空き': swap(/(\\frac\{[^{}]*\}\{[^{}]*\})(?=[a-z\\(])/g, '$1\\,'),
  'カンマの後ろの空き': swap(/,(?!\s*\\(?:dots|ldots|cdots))\s*(?:\\[ ,;])?/g, ',\\;'),
  'カンマの後ろの quad': swap(/(?<=\d|\))=([^,=]*),(?=[^,]*=)/g, '=$1,\\quad '),
  'dx の前の空きを消す': swap(/\\,\s*(?=d(?:[a-z](?![a-z])|\\))/g, ' '),
  'dx の前の ;': swap(/\\,\s*(?=d(?:[a-z](?![a-z])|\\))/g, '\\;'),
  'dx の前の !': swap(/\\,\s*(?=d(?:[a-z](?![a-z])|\\))/g, '\\!\\!'),
  '~': swap(/(?<!\\)\\[ ,]/g, '~'),
  mspace: swap(/\\,/g, '\\mspace{3mu}'),
  hspace: swap(/\\,/g, '\\hspace{0.2em}'),
  mkern: swap(/\\,/g, '\\mkern3mu '),
  thinspace: swap(/\\,/g, '\\thinspace '),
  'NBSP': swap(/(?<!\\)\\[ ,]|(?<=(?<!\\),)(?=[a-z])/g, '\u00a0'),
  // 微分の d・e・i
  'mathrm d': differential('\\mathrm d'),
  'mathrm{d}': differential('\\mathrm{d}'),
  'operatorname{d}': differential('\\operatorname{d}'),
  'operatorname d': differential('\\operatorname d'),
  differentialD: differential('{\\differentialD}'),
  'rm d': differential('{\\rm d}'),
  'mathop{} d': differential('\\mathop{}\\!\\mathrm{d}'),
  'textrm d': differential('\\textrm{d}'),
  'mathrm e': (s) => (/\\(?:ln|log|pi|int|lim|frac|sin|cos|sum)|\bi\b/.test(s) ? outside(s, (p) => p.replace(/(?<![A-Za-z\\_])e(?=\s*\^)/g, '\\mathrm e')) : s),
  exponentialE: (s) => (/\\(?:ln|log|pi|int|lim|frac|sin|cos|sum)|\bi\b/.test(s) ? outside(s, (p) => p.replace(/(?<![A-Za-z\\_])e(?=\s*\^)/g, '\\exponentialE ')) : s),
  'rm e': (s) => (/\\(?:ln|log|pi|int|lim|frac|sin|cos|sum)|\bi\b/.test(s) ? outside(s, (p) => p.replace(/(?<![A-Za-z\\_])e(?=\s*\^)/g, '{\\rm e}')) : s),
  imaginaryI: swap(/(?<=e\^\{)i(?=\\|[a-z])/g, '\\imaginaryI '),
  'mathrm i': swap(/(?<=e\^\{)i(?=\\|[a-z])/g, '\\mathrm{i}'),
  // 関数の名前
  'operatorname{sin}': swap(new RegExp(raw`\\(${FUNCTIONS})(?![A-Za-z])`, 'g'), '\\operatorname{$1}'),
  'mathrm{sin}': swap(new RegExp(raw`\\(${FUNCTIONS})(?![A-Za-z])`, 'g'), '\\mathrm{$1}'),
  'rm sin': swap(new RegExp(raw`\\(${FUNCTIONS})(?![A-Za-z])`, 'g'), '{\\rm $1}'),
  'operatorname*': (s) => s.replace(/\\(max|min|sup|inf|lim|limsup|liminf)(?![A-Za-z])/g, '\\operatorname*{$1}'),
  'operatorname{lim}': (s) => s.replace(/\\(lim|limsup|liminf)(?![A-Za-z])/g, '\\operatorname{$1}'),
  'mathop{rm}': (s) => s.replace(/\\(max|min|sup|inf|lim)(?![A-Za-z])/g, '\\mathop{\\mathrm{$1}}'),
  '名前の mathrm': (s) => s.replace(/\\operatorname\{/g, '\\mathrm{'),
  '名前の text': (s) => s.replace(/\\operatorname\{/g, '\\text{'),
  '名前の mathop': (s) => s.replace(/\\operatorname\{(\w+)\}/g, '\\mathop{\\mathrm{$1}}'),
  '名前の rm': (s) => s.replace(/\\operatorname\{(\w+)\}/g, '{\\rm $1}'),
  '関数の引数の波括弧': swap(/(\\(?:sin|cos|tan|log|ln|exp|sinh|cosh|tanh)(?![a-z]))\s*([a-z])(?![a-z(^_])/g, '$1{$2}'),
  '関数の引数の波括弧と括弧': swap(/(\\(?:sin|cos|tan|log|ln|exp|sinh|cosh|tanh)|(?<![A-Za-z\\])[fgh])\s*(?:\\left)?\(([^()]*?)(?:\\right)?\)/g, '$1{\\left($2 \\right)}'),
  // 記号
  leqslant: chain(command('le', '\\leqslant'), command('leq', '\\leqslant'), command('ge', '\\geqslant'), command('geq', '\\geqslant')),
  leq: chain(command('le', '\\leq'), command('ge', '\\geq')),
  leqq: chain(command('le', '\\leqq'), command('ge', '\\geqq')),
  'not=': chain(command('ne', '\\not='), command('neq', '\\not=')),
  neq: command('ne', '\\neq'),
  'not in': command('notin', '\\not\\in'),
  rightarrow: command('to', '\\rightarrow'),
  longrightarrow: command('to', '\\longrightarrow'),
  implies: chain(command('Rightarrow', '\\implies'), command('Leftrightarrow', '\\iff')),
  Longrightarrow: chain(command('Rightarrow', '\\Longrightarrow'), command('Leftrightarrow', '\\Longleftrightarrow'), command('iff', '\\Longleftrightarrow')),
  wedge: chain(command('land', '\\wedge'), command('lor', '\\vee')),
  neg: command('lnot', '\\neg'),
  smallsetminus: command('setminus', '\\smallsetminus'),
  backslash: command('setminus', '\\backslash'),
  varnothing: command('emptyset', '\\varnothing'),
  longmapsto: command('mapsto', '\\longmapsto'),
  'mid → |': (s) => (/\\\{/.test(s) ? command('mid', '|')(s) : s),
  'mid → middle|': swap(/\\left\\\{((?:(?!\\[{}]|\\left|\\right|\\mid)[\s\S])*)\\mid(?![A-Za-z])((?:(?!\\[{}]|\\left|\\right|\\mid)[\s\S])*)\\right\\\}/g, '\\left\\{$1\\middle|$2\\right\\}'),
  'mid → vert': (s) => (/\\\{/.test(s) ? command('mid', '\\vert')(s) : s),
  'mid → colon': (s) => s.replace(/(\\\{\s*[a-z](?:\s*\\in\s*\\mathbb\s*\{?[A-Z]\}?)?\s*)\\mid(?![A-Za-z])/g, '$1:'),
  'colon → :': command('colon', ':'),
  ': → colon': (s) => s.replace(/^(\s*[A-Za-z])\s*:(?!\s*=|\s*\\Left)/, '$1\\colon '),
  ldots: chain(command('dots', '\\ldots'), command('cdots', '\\dotsb')),
  dotsc: command('dots', '\\dotsc'),
  R: doubled((c) => `\\${c} `),
  'mathbb の波括弧': doubled((c) => `\\mathbb{${c}}`),
  'mathbf R': doubled((c) => `\\mathbf{${c}}`),
  'mathds R': doubled((c) => `\\mathds{${c}}`),
  'Bbb R': doubled((c) => `\\Bbb{${c}}`),
  ℝ: doubled((c) => ({ R: 'ℝ', N: 'ℕ', Z: 'ℤ', Q: 'ℚ', C: 'ℂ' })[c]!),
  // 上下の添字
  limits: swap(/\\(sum|prod|lim|max|min|sup|inf|bigcup|bigcap|int|oint|iint)(?![A-Za-z])(?=\s*[_^])/g, '\\$1\\limits'),
  nolimits: swap(/\\(sum|prod|lim|max|min|bigcup|bigcap|int)(?![A-Za-z])(?=\s*[_^])/g, '\\$1\\nolimits'),
  underset: swap(/\\(lim|max|min|sup|inf)_\{([^{}]*)\}/g, '\\underset{$2}{\\$1}'),
  '上を先に': swap(/(\\(?:sum|prod|int|oint|bigcup|bigcap)(?![A-Za-z])\s*)(_(?:\{[^{}]*\}|[A-Za-z0-9]))(\^(?:\{[^{}]*\}|[A-Za-z0-9]|\\infty(?![A-Za-z])))/g, (_, a, sub, sup) => `${a.trim()}${sup}${sub}`),
  '添字の波括弧': swap(/([_^])\s*([A-Za-z0-9])/g, '$1{$2}'),
  '添字の波括弧を外す': swap(/([_^])\{([A-Za-z0-9])\}/g, (_, a, b) => `${a}${b}`),
  prime: swap(/''/g, '^{\\prime\\prime}'),
  'prime 1': swap(/(?<!')'(?!')(?!\s*\^)/g, '^{\\prime}'),
  'prime の波括弧なし': swap(/(?<!')'(?!')(?!\s*\^)/g, '^\\prime '),
  '転置 ^T': swap(/\^\\top(?![A-Za-z])/g, '^{\\mathsf T}'),
  '転置 mathrm': swap(/\^\\top(?![A-Za-z])/g, '^{\\mathrm{T}}'),
  // 見た目の指定
  displaystyle: wrap('\\displaystyle ', ''),
  'displaystyle を分数に': swap(/\\(?=(?:frac|sum|int|lim)(?![A-Za-z]))/g, '\\displaystyle\\'),
  '全体の波括弧': wrap('{', '}'),
  // 行列・場合分け
  '行列の array': matrix((k, b) => `\\left${FENCE[k][0]}\\begin{array}{${columns(b)}}${b}\\end{array}\\right${FENCE[k][1]}`),
  '行列の matrix': matrix((k, b) => `\\left${FENCE[k][0]}\\begin{matrix}${b}\\end{matrix}\\right${FENCE[k][1]}`),
  '行列の matrix（bigl）': matrix((k, b) => `\\Bigl${FENCE[k][0]}\\begin{matrix}${b}\\end{matrix}\\Bigr${FENCE[k][1]}`),
  smallmatrix: matrix((k, b) => `\\left${FENCE[k][0]}\\begin{smallmatrix}${b}\\end{smallmatrix}\\right${FENCE[k][1]}`),
  bmatrix: matrix((k, b) => (k === 'p' ? `\\begin{bmatrix}${b}\\end{bmatrix}` : `\\begin{${k}matrix}${b}\\end{${k}matrix}`)),
  '行列の終わりの改行': matrix((k, b) => `\\begin{${k}matrix}${b}\\\\\\end{${k}matrix}`),
  '行列の行の間': matrix((k, b) => `\\begin{${k}matrix}${b.replace(/\\\\/g, '\\\\[4pt]')}\\end{${k}matrix}`),
  '行列の改行 cr': matrix((k, b) => `\\begin{${k}matrix}${b.replace(/\\\\/g, '\\cr ')}\\end{${k}matrix}`),
  '行列の空き': matrix((k, b) => `\\begin{${k}matrix} ${b.replace(/&/g, ' & ').replace(/\\\\/g, ' \\\\\n ')} \\end{${k}matrix}`),
  '行列の星つき': matrix((k, b) => `\\begin{${k}matrix*}[r]${b}\\end{${k}matrix*}`),
  dcases: casesAs((b) => `\\begin{dcases}${b}\\end{dcases}`),
  '場合分けの array': casesAs((b) => `\\left\\{\\begin{array}{ll}${b}\\end{array}\\right.`),
  '場合分けの aligned': casesAs((b) => `\\left\\{\\begin{aligned}${b}\\end{aligned}\\right.`),
  '場合分けの終わりの改行': casesAs((b) => `\\begin{cases}${b}\\\\\\end{cases}`),
  // 式の囲み・終わりの字
  '$': wrap('$', '$'),
  '$$': wrap('$$', '$$'),
  '\\[': wrap('\\[ ', ' \\]'),
  '\\(': wrap('\\(', '\\)'),
  equation: wrap('\\begin{equation}\n', '\n\\end{equation}'),
  'align の &=': (s) => (/^[^&=]*[^&=:<>!]=[^&=]*$/.test(s) && !s.includes('\\begin') ? `\\begin{align*}${lined(s, '&=')}\\end{align*}` : s),
  'aligned の &=': (s) => (/^[^&=]*[^&=:<>!]=[^&=]*$/.test(s) && !s.includes('\\begin') ? `\\begin{aligned}${lined(s, '&=')}\\end{aligned}` : s),
  'eqnarray': (s) => (/^[^&=]*[^&=:<>!]=[^&=]*$/.test(s) && !s.includes('\\begin') ? `\\begin{eqnarray*}${lined(s, '&=&')}\\end{eqnarray*}` : s),
  tag: wrap('\\begin{equation}', '\\tag{1}\\end{equation}'),
  'label': wrap('\\begin{equation}\\label{eq:a}', '\\end{equation}'),
  '終わりの .': wrap('', '.'),
  '終わりの ,': wrap('', ','),
  '終わりの \\,.': wrap('', '\\,.'),
  '終わりの 。': wrap('', '。'),
  '$ の中の .': wrap('$', '.$'),
  '$ の外の .': wrap('$', '$.'),
  '\\] の前の .': wrap('\\[', '.\\]'),
  // 字
  '全角の数字': swap(/\d/g, wide),
  '全角の記号': swap(/(?<!\\)[()+=<>,|]/g, wide),
  '全角の字': swap(/(?<!\\[A-Za-z]*)[a-zA-Z]/g, wide),
  'マイナス記号': swap(/-/g, '−'),
  'Unicode の記号': unicode(SIGNS),
  'Unicode の文字': unicode(LETTERS),
  'Unicode の上付き': swap(/\^(?:\{(-?\d+)\}|(\d))/g, (_, a, b) => [...(a ?? b)].map((c) => (c === '-' ? '⁻' : UPPER[Number(c)])).join('')),
  'Unicode の下付き': swap(/(?<=[a-zA-Z])_(?:\{(\d+)\}|(\d))/g, (_, a, b) => [...(a ?? b)].map((c) => LOWER[Number(c)]).join('')),
  'Unicode の根号': swap(/\\sqrt\s*(?:\{(\w)\}|(\d))/g, (_, a, b) => `√${a ?? b}`),
  'Unicode のプライム': swap(/'/g, '′'),
  'Unicode の縦線': chain(swap(/\\(?:left|right)\s*\|/g, '∣'), swap(/\\\|/g, '‖')),
  '数学用の斜体': italic,
}
