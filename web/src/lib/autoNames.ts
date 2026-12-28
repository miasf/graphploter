// 打った文字の並びを、関数名（\sin・\operatorname{floor} など）や記号（\theta・\le など）に変える（入力の自動変換）。
// MathLive の inlineShortcuts は物理キーボードのキー入力でしか効かず、スマホの文字入力（IME。Android のキーボードなど）で
// 1 文字ずつ insertText が来るときは変わらない（sin が斜体の s·i·n のまま）。そこで入力のたびに、カーソルの直前の文字の並びを
// 調べて、こちらでも置き換える。物理キーボードでは MathLive が先に変えるので、ここでは何もしない（直前が 1 つの命令になっている）

import { TYPED_VIEW_NAMES } from './views/viewNames.ts'

/** \sin のように、MathLive・LaTeX に命令がある関数（立体で表示される） */
export const BUILTIN_FUNCTIONS = ['sin', 'cos', 'tan', 'sec', 'csc', 'cot', 'sinh', 'cosh', 'tanh', 'arcsin', 'arccos', 'arctan', 'exp', 'ln', 'log']

/**
 * \operatorname{…} で立体にする関数名（計算エンジンの関数 core/src/functions.rs のうち、変数の掛け算と紛れにくいもの）。
 * 2 文字の名前（Ci・Si・li など）と、ギリシャ文字と同じ名前（beta・zeta・psi）は、変数の掛け算・文字のつもりのことがあるので入れない
 */
export const OPERATOR_FUNCTIONS = [
  'sinc', 'asin', 'acos', 'atan', 'arcsinh', 'arccosh', 'arctanh', 'asinh', 'acosh', 'atanh',
  // 双曲線関数の仲間と、ISO・仏・露の長い別名（文書 21 の RD1・D4。短い sh・tg などは入れない）
  'sech', 'csch', 'coth', 'arsech', 'arcsch', 'arcoth', 'arsinh', 'arcosh', 'artanh', 'argsh', 'argch', 'argth', 'cosec',
  'cbrt', 'abs', 'floor', 'ceil', 'round', 'sign', 'mod', 'max', 'min', 'gcd', 'lcm', 'arg', 'conj', 'Re', 'Im',
  'nCr', 'nPr', 'binomial', 'pochhammer', 'totient', 'eulerphi', 'modinv', 'stirling', 'isprime', 'heaviside', 'unitstep', 'dirac',
  // 数論の関数（文書 36 の RG3）
  'moebius', 'mobius', 'mangoldt', 'divisorSigma', 'primeomega', 'primebigomega', 'primepi', 'cantor',
  'legendreSymbol', 'jacobiSymbol',
  'erf', 'erfc', 'erfi', 'dawson', 'fresnelC', 'fresnelS',
  'gammaP', 'gammaQ', 'loggamma', 'lngamma', 'digamma', 'polygamma', 'betaRegularized',
  'polylog', 'dirichletEta', 'lambertW', 'productLog',
  'expIntegralE', 'expIntegralEi', 'logIntegral', 'sinIntegral', 'cosIntegral', 'sinhIntegral', 'coshIntegral',
  'besselJ', 'besselY', 'besselI', 'besselK', 'hankelH1', 'hankelH2',
  'sphericalBesselJ', 'sphericalBesselY', 'sphericalJ', 'sphericalY', 'sphericalHarmonicY',
  'airyAi', 'airyBi', 'airyAiPrime', 'airyBiPrime',
  'legendreP', 'hermiteH', 'laguerreL', 'chebyshevT', 'chebyshevU', 'gegenbauerC', 'jacobiP',
  'hyp0F1', 'hyp1F1', 'hyp2F1', 'hypU',
  'ellipticK', 'ellipticE', 'ellipticF', 'ellipticPi', 'jacobiSN', 'jacobiCN', 'jacobiDN',
  // 張る空間 span（文書 23 の ST4。latex.ts が \operatorname{span}\{…\} を読む）
  'span',
  'det', 'rank', 'cobweb', 'orbit', 'orbitpoints', 'recurrence', 'bifurcation', 'lsystem',
  'escape', 'ifs', 'apollonius', 'newton', 'iterate', 'converge', 'menger', 'mandelbulb',
  'hline', 'hseg', 'hpolygon', 'hcircle', 'hdist', 'hangle', 'tiling',
  // 分野ごとの見方の命令（文書 25。views/viewNames.ts の 4 文字以上の名前）
  ...TYPED_VIEW_NAMES,
  // 記号と同じ意味の名前と、教科書の名前（担当 kb1）。続けて打つと文字の積になっていた。
  // 小文字の var・cov・ext・ind や、2 文字の tr・im・cl・rk は、変数の積のことがあるので入れない
  'grad', 'div', 'curl', 'rot', 'laplacian', 'Res', 'disc', 'Sing', 'Spec', 'ord', 'Taylor', 'crit',
  'supp', 'osc', 'conv', 'dist', 'diam', 'vol', 'area', 'Area', 'argmin', 'argmax', 'Var', 'Cov', 'sgn', 'Log', 'Arg', 'nullity', 'adj',
]

/**
 * 命令 1 つの記号になる名前（\dim・\forall・\alpha など）。beta・zeta・psi は計算エンジンの関数の名前、eta は e・t・a の積、
 * cup・cap は c・a・p の積とも読めるので入れない
 */
export const WORD_COMMANDS: Record<string, string> = {
  ...Object.fromEntries(['dim', 'ker', 'deg', 'sup', 'inf', 'limsup', 'liminf', 'forall', 'exists', 'partial', 'notin', 'subseteq', 'setminus', 'mapsto',
    'alpha', 'delta', 'epsilon', 'kappa', 'lambda', 'omega', 'Delta', 'Lambda', 'Sigma', 'Omega'].map((w) => [w, `\\${w}`])),
  emptyset: '\\varnothing',
}

/**
 * 計算エンジンが 1 つの名前として読む関数・定数の名前（core/src/functions.rs の TABLE と parser.rs の RECIPROCAL_NAMES・named_tokens。
 * core/tests/catalog_reading.rs が TABLE と同じかを確かめる）。`\operatorname{名前}` の名前がここに無ければ、latex.ts は
 * 文字の積に割らずに 1 つの名前 `{名前}` にする（文書 21 の RD1・D3）。近い名前の案内（params.ts の nearName）にも使う
 */
export const ENGINE_NAMES: readonly string[] = [
  'sin', 'cos', 'tan', 'sec', 'csc', 'cosec', 'cot', 'arcsin', 'asin', 'arccos', 'acos', 'arctan', 'atan',
  'sinh', 'cosh', 'tanh', 'arcsinh', 'asinh', 'arsinh', 'argsh', 'arccosh', 'acosh', 'arcosh', 'argch', 'arctanh', 'atanh', 'artanh', 'argth',
  'sech', 'csch', 'coth', 'arsech', 'arcsech', 'asech', 'arcsch', 'arccsch', 'acsch', 'arcoth', 'arccoth', 'acoth',
  'exp', 'ln', 'log', 'sqrt', 'surd', 'cbrt', 'abs', 'sinc', 'floor', 'ceil', 'round', 'sign', 'heaviside', 'unitstep', 'dirac', 'diracdelta',
  'mod', 'min', 'max', 'nCr', 'binomial', 'nPr', 'pochhammer', 'Re', 'Im', 'conj', 'arg',
  'gamma', 'loggamma', 'lngamma', 'gammaP', 'gammaQ', 'beta', 'gcd', 'lcm', 'totient', 'eulerphi', 'modinv', 'stirling', 'isprime',
  'moebius', 'mobius', 'mangoldt', 'divisorSigma', 'primeomega', 'primebigomega', 'primepi', 'cantor',
  'legendreSymbol', 'jacobiSymbol',
  'betaRegularized', 'digamma', 'psi', 'polygamma', 'zeta', 'polylog', 'Li', 'dirichletEta', 'erf', 'erfc', 'erfi', 'dawson',
  'fresnelS', 'fresnelC', 'Ei', 'expIntegralEi', 'En', 'expIntegralE', 'li', 'logIntegral', 'Si', 'sinIntegral', 'Ci', 'cosIntegral',
  'Shi', 'sinhIntegral', 'Chi', 'coshIntegral', 'besselJ', 'besselY', 'besselI', 'besselK', 'hankelH1', 'hankelH2',
  'sphericalJ', 'sphericalBesselJ', 'sphericalY', 'sphericalBesselY', 'airyAi', 'airyBi', 'airyAiPrime', 'airyBiPrime',
  'legendreP', 'hermiteH', 'laguerreL', 'chebyshevT', 'chebyshevU', 'gegenbauerC', 'jacobiP', 'sphericalHarmonicY',
  'hyp0F1', 'hyp1F1', 'hyp2F1', 'hypU', 'ellipticK', 'ellipticE', 'ellipticF', 'ellipticPi', 'jacobiSN', 'jacobiCN', 'jacobiDN',
  'lambertW', 'productLog',
  'pi', 'eulergamma', 'catalan', 'theta', 'phi', 'rho', 'sigma', 'tau', 'mu', 'nu',
]

/** 関数名の自動変換の表（名前 → 入れる LaTeX） */
export const FUNCTION_SHORTCUTS: Record<string, string> = {
  ...Object.fromEntries(OPERATOR_FUNCTIONS.map((f) => [f, `\\operatorname{${f}}`])),
  ...Object.fromEntries(BUILTIN_FUNCTIONS.map((f) => [f, `\\${f}`])),
  ...WORD_COMMANDS,
}

/**
 * 1 つの要素（カーソルの直前の 1 つ。MathLive の getValue(k − 1, k) の LaTeX）が表す文字の並び。
 * 文字（x）・記号（<）はそのまま、\sin・\operatorname{sinc} は名前、自動変換で入る \theta などは打った名前（`back`）。
 * それ以外（分数・括弧など）は null（そこで並びが切れる）
 */
export function atomText(latex: string, back: Record<string, string>): string | null {
  const t = latex.trim()
  if (/^[A-Za-z0-9]$/.test(t) || /^[<>=!]$/.test(t)) return t
  const op = t.match(/^\\operatorname\{(?:\\mathrm\{)?([A-Za-z0-9]+)\}?\}$/)
  if (op) return op[1]
  const cmd = t.match(/^\\([A-Za-z]+)$/)
  if (cmd) {
    if (t in back) return back[t]
    if (BUILTIN_FUNCTIONS.includes(cmd[1])) return cmd[1]
  }
  return null
}

/** 自動変換の表から、入れる LaTeX → 打った名前（\theta → theta。引数の無い命令だけ） */
export function reverseShortcuts(table: Record<string, string>): Record<string, string> {
  const out: Record<string, string> = {}
  for (const [k, v] of Object.entries(table)) if (/^\\[A-Za-z]+$/.test(v) && /^[A-Za-z]+$/.test(k)) out[v] = k
  return out
}

/**
 * カーソルの直前の要素の列 `atoms`（古い順。LaTeX）の後ろの部分で、表 `table` の名前になるものを探す（長いものを優先）。
 * 2 つ以上の要素をまとめるときだけ（1 つなら、もう変わっているか、1 文字の変数）。見つかれば、まとめる要素の数と入れる LaTeX
 */
export function findShortcut(atoms: string[], table: Record<string, string>, back = reverseShortcuts(table)): { count: number; latex: string } | null {
  const names: string[] = []
  for (let k = atoms.length - 1; k >= 0; k--) {
    const n = atomText(atoms[k], back)
    if (n === null) break
    names.unshift(n)
  }
  for (let count = names.length; count >= 2; count--) {
    const word = names.slice(names.length - count).join('')
    if (Object.hasOwn(table, word)) {
      const latex = table[word]
      // もう同じものになっている（\sin の後に何も足していない）なら変えない
      if (count === 1) return null
      return { count, latex }
    }
  }
  return null
}
