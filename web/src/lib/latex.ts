// 数式入力欄（MathLive）の LaTeX を、計算エンジン（Rust）が読める式の文字列に変換する。
//
// 例) \frac{x^{2}+1}{y}            → ((x^(2)+1)/(y))
//     \sin\left(x\right)\cdot y     → sin (x)*y
//     \operatorname{nCr}\left(5,2\right) → nCr(5,2)
//     \left|x\right|                → abs(x)
//
// 文字が続けて書かれた部分（例: "floor"）はそのまま残し、エンジン側の「関数名の最長一致」で読ませる。

import { plainDeclaration } from './declarationWords.ts'
import { scalesVector } from './vectorMultiples.ts'
import { analysisWriting } from './analysisWriting.ts'
import { informationBars } from './views/informationRows.ts'
import { gatherBrackets } from './indexBrackets.ts'
import { digitAfterIndex } from './digitAfterIndex.ts'
import { stirlingBraces } from './stirlingBraces.ts'
import { propositionArrows } from './propositionArrows.ts'
import { singleSet } from './statementArrows.ts'
import { closedDerivative, partialOperandEnd } from './latexClosedDerivative.ts'
import { derivativeSpellings } from './derivativeSpellings.ts'
import { sequenceArrows } from './sequenceArrows.ts'
import { statementSpellings } from './statementSpellings.ts'
import { trailingRange } from './trailingRange.ts'
import { numberedOdeNames } from './views/numberedOde.ts'
import { bookOperators } from './bookOperators.ts'
import { keepsBraces, unboundedRow } from './unboundedText.ts'
import { homotopyRow } from './homotopyText.ts'
import { RAW, discreteTokens } from './discreteText.ts'
import { productTokens } from './productIntegral.ts'
import { iteratedTokens } from './iteratedText.ts'
import { complexVolumeAt, planeIntegral, torusAt } from './complexVolume.ts'
import { stochasticAt, stochasticText } from './stochasticText.ts'
import { matrixIndex, onesVectors } from './matrixText.ts'
import { spaceNotation, spaceRow, vectorMap } from './spaceText.ts'
import { groupMapRow } from './groupText.ts'
import { alikeRow, projective, quotientMapRow, quotientNotation } from './numberQuotients.ts'
import { exteriorRow } from './exteriorLatex.ts'
import { tensorRankNames } from './tensorRanksLatex.ts'
import { tensorNotation } from './tensorLatex.ts'
import { engineNameOf, isAccentCommand, isNameCommand } from './names.ts'
import { parityConditions } from './parityWords.ts'
import { ENGINE_NAMES } from './autoNames.ts'
import { normalizeExternalLatex } from './latexPaste.ts'
import { bracedModulus, congruenceModulus, plainLatex, turningGroup } from './latexDecor.ts'
import { bareRow, canonicalSpelling, hasLooseWrapper, stackedRows } from './latexSpelling.ts'
import { bracedLetters, pathRegions } from './pathRegions.ts'
import { numberWords, quantifierWords, sharedConditions } from './quantifierWords.ts'
import { residueSums } from './residueRange.ts'
import { uprightWords } from './uprightWords.ts'
import { wordedText } from './wordedClaims.ts'
import { perText } from './perText.ts'

/** 変換できない書き方があったときのエラー */
export class LatexError extends Error {}

/** そのまま関数名として出力するコマンド */
const FUNCTIONS = new Set([
  'sin', 'cos', 'tan', 'sinh', 'cosh', 'tanh', 'arcsin', 'arccos', 'arctan', 'exp', 'ln', 'log',
  // ふつうの LaTeX で関数として書かれるもの（\max{…} ではなく \max\left(…\right) の形で使う）
  'max', 'min', 'arg', 'Re', 'Im', 'sec', 'csc', 'cot', 'coth',
])

/**
 * `\operatorname{…}`・`\mathrm{…}` の中だけで読む短い別名（文書 21 の RD1・D4）。文字で打った sh・tg は s·h・t·g のまま
 * （長い別名 sech・arsinh・cosec などは計算エンジンの関数の表にあり、文字で打っても読む）
 */
const OPERATOR_ONLY_ALIASES: Record<string, string> = {
  sh: 'sinh', ch: 'cosh', th: 'tanh', cth: 'coth', tg: 'tan', ctg: 'cot', cotg: 'cot', arctg: 'atan', sgn: 'sign',
  Log: '{Log}', Arg: '{Arg}', Arcsin: 'asin', Arccos: 'acos', Arctan: 'atan', Ai: 'airyAi', Bi: 'airyBi',
  FresnelC: 'fresnelC', FresnelS: 'fresnelS', sn: 'jacobiSN', cn: 'jacobiCN', dn: 'jacobiDN', lg: 'log',
}

/** `base` 進法で書いた数（小数も）を、10 進の文にする。整数は桁を失わない */
function inBase(digits: string, base: number): string {
  if (!(base >= 2 && base <= 10)) throw new LatexError('n 進法の数 1011_{(2)} の n は、2 から 10 の整数にしてください')
  if ([...digits].some((d) => d !== '.' && Number(d) >= base)) throw new LatexError(`${base} 進法の数に使える数字は 0〜${base - 1} です`)
  const [whole, part = ''] = digits.split('.')
  const top = [...(whole + part)].reduce((v, d) => v * BigInt(base) + BigInt(d), 0n)
  return part ? `((${top})/(${BigInt(base) ** BigInt(part.length)}))` : `${top}`
}

/**
 * 丸括弧で囲んだ n 進法の数 (1011)_2・(17)_8・(1F)_{16} の、10 進の文。違えば null。
 * 下降階乗 (10)_3 と同じ書き方なので、コンピュータで使う 2・8・10・16 進法で、2 桁以上（16 進法は文字の数字 1 桁も）、どの桁も n より小さいときだけ
 */
function bracketedRadix(inner: Token[], sub: Token[] | null): string | null {
  const word = (ts: Token[]) => ts.filter((t) => !SPACES.has(t)).join('')
  const base = Number(/^\(?(2|8|10|16)\)?$/.exec(sub ? word(sub) : '')?.[1])
  const digits = word(inner).replace(/^\\(?:mathrm|text|mathtt)\{(\w+)\}$/, '$1')
  if (!base || !/^[0-9A-F]+(?:\.[0-9A-F]+)?$/.test(digits) || /^\d$/.test(digits)) return null
  const value = (d: string) => parseInt(d, 16)
  const [whole, part = ''] = digits.split('.')
  if ([...whole, ...part].some((d) => value(d) >= base)) return null
  const top = [...whole, ...part].reduce((v, d) => v * BigInt(base) + BigInt(value(d)), 0n)
  return part ? `(${top})/(${BigInt(base) ** BigInt(part.length)})` : `${top}`
}

/** 計算エンジンが 1 つの名前として読む名前（`\operatorname{名前}` の知らない名前を見分ける。D3） */
const ENGINE_NAME_SET = new Set(ENGINE_NAMES)

/** \sin^{-1} のように -1 乗で書いた逆関数の、計算エンジンの名前（#164） */
const INVERSE_FUNCTIONS: Record<string, string> = {
  sin: 'arcsin', cos: 'arccos', tan: 'arctan', sinh: 'arcsinh', cosh: 'arccosh', tanh: 'arctanh', coth: 'arcoth',
}

/** 単純に置き換えるコマンド */
/** 図形の関数の名前（\operatorname{mid} → @mid。計算エンジンの core/src/expand/geometry.rs の NAMES と同じ） */
const GEOMETRY_FUNCTIONS = ['mid', 'divide', 'centroid', 'dist', 'foot', 'reflect', 'rotate', 'meet', 'circumcenter', 'incenter', 'orthocenter']
/** 双曲幾何の名前（\operatorname{hline} → @hline。文書 3 の Y0、敷き詰め tiling は Y1。計算エンジンの core/src/hyperbolic.rs の LINE_NAMES・VALUE_NAMES と同じ） */
const HYPERBOLIC_FUNCTIONS = ['hline', 'hseg', 'hpolygon', 'hcircle', 'hdist', 'hangle', 'tiling']

const SYMBOLS: Record<string, string> = {
  pi: ' pi ',
  Gamma: ' gamma ',
  zeta: ' zeta ',
  // 座標の名前（座標系。計画 S38）。計算エンジンは theta・phi・rho を 1 つの変数として読む
  theta: ' theta ',
  vartheta: ' theta ',
  phi: ' phi ',
  varphi: ' phi ',
  rho: ' rho ',
  varrho: ' rho ',
  sigma: ' sigma ',
  varsigma: ' sigma ',
  tau: ' tau ',
  mu: ' mu ',
  nu: ' nu ',
  psi: ' psi ',
  exponentialE: 'e',
  imaginaryI: 'i',
  cdot: '*',
  // 外積（スカラーどうしなら、計算エンジンが掛け算にする）
  times: '×',
  // 両側が関数の名前なら畳み込み、ほかは積（計算エンジンの解析器が読み分ける。文書 25 の D6）。上付きの ^{\ast} は共役（superscript）
  ast: ' ⊛ ',
  // 数の並びの、巡回のたたみ込み（core の textbook/short_rows/number_lists.rs）
  circledast: ' @cyclic ',
  div: '/',
  ',': ' ',
  ';': ' ',
  ':': ' ',
  '!': '',
  ' ': ' ',
  quad: ' ',
  qquad: ' ',
  thinspace: ' ',
  medspace: ' ',
  thickspace: ' ',
  enspace: ' ',
  negthinspace: '',
  // 不等号（連立方程式・不等式。計算エンジンは <=・>= を ≤・≥ として読む）
  le: '<=',
  leq: '<=',
  leqslant: '<=',
  leqq: '<=',
  ge: '>=',
  geq: '>=',
  geqslant: '>=',
  geqq: '>=',
  lt: '<',
  gt: '>',
  // 否定つきの不等号は、逆の不等号（計画 M13）
  nless: '>=',
  ngtr: '<=',
  nleq: '>',
  nleqslant: '>',
  nleqq: '>',
  ngeq: '<',
  ngeqslant: '<',
  ngeqq: '<',
  lneq: '<',
  lneqq: '<',
  lvertneqq: '<',
  gneq: '>',
  gneqq: '>',
  gvertneqq: '>',
  // 小さな記号（計画 M13）
  equiv: '=',
  bmod: '%%',
  divides: '∣',
  perp: '⟂',
  parallel: '∥',
  nparallel: '∦',
  degree: '*(pi/180)',
  '%': '/100',
  // ⋆ は、演算の定義の行 x⋆y=… が無ければ積（計算エンジンの `algebra` が決める。文書 32 の BA2）
  star: '⋆',
  // 微分形式の挿入 X⌟α と、計量で添字を上げ下げする X^♭・α^♯（文書 39 の WF4）
  lrcorner: '⌟',
  intprod: '⌟',
  flat: '♭',
  sharp: '♯',
  // 妥当・帰結 K⊨φ・φ⊨_K ψ と、束の演算
  models: '⊨',
  vDash: '⊨',
  nvDash: '⊭',
  sqcap: '⊓',
  sqcup: '⊔',
  // 集合の非交和 A⨿B（計算エンジンの textbook/coproducts.rs）
  amalg: '⨿',
  // 演算の行 x⊞y=… で決める記号（文書 32 の BA12）
  boxplus: '⊞',
  boxtimes: '⊠',
  // • は、演算の行 x•y=… が無ければ積（計算エンジンの `operations`。文書 43）。⋄・⊘ は、宣言があるときだけ
  bullet: '•',
  diamond: '⋄',
  oslash: '⊘',
  centerdot: '*',
  Re: ' Re ',
  Im: ' Im ',
  angle: ' @angle ',
  gcd: ' gcd ',
  // 数学の記法（計画 docs/plan-math-notation.md）。計算エンジンが読む文字に置き換える
  pm: '±',
  mp: '∓',
  ldots: '…',
  cdots: '…',
  dots: '…',
  dotsc: '…',
  dotsb: '…',
  circ: '∘',
  // 論理・集合（計画 M11）。XOR・NAND・NOR・対称差も
  land: '∧',
  wedge: '∧',
  And: '∧',
  lor: '∨',
  vee: '∨',
  neg: '¬',
  lnot: '¬',
  implies: '⇒',
  Rightarrow: '⇒',
  Longrightarrow: '⇒',
  impliedby: '⇐',
  Leftarrow: '⇐',
  Longleftarrow: '⇐',
  iff: '⇔',
  Leftrightarrow: '⇔',
  Longleftrightarrow: '⇔',
  biconditional: '⇔',
  oplus: '⊕',
  // XNOR（一致。文書 9 の BL1）
  odot: '⊙',
  veebar: '⊕',
  nleftrightarrow: '⊕',
  nLeftrightarrow: '⊕',
  barwedge: '⊼',
  uparrow: '⊼',
  downarrow: '⊽',
  nor: '⊽',
  cap: '∩',
  cup: '∪',
  setminus: '∖',
  smallsetminus: '∖',
  backslash: '∖',
  triangle: '△',
  bigtriangleup: '△',
  vartriangle: '△',
  // 集合の ⊖ は、演算の行 x⊖y=… が無ければ、平行移動して入る点 {t ∣ t+B ⊆ A}（core の set_writings/erosion.rs）
  ominus: '⊖',
  in: '∈',
  notin: '∉',
  ni: '∋',
  owns: '∋',
  ne: '≠',
  neq: '≠',
  // 近似の主張 π ≈ 3.14（計算エンジンの主張の行。許す差は書いた小数の最後の桁の半分。文書 21 の RD8・D9）
  approx: '≈',
  // ≒（日本の近似の記号）は ≈ と同じ。定義の記号 ≔・≜ は定義の =（文書 21 の RD7。\stackrel{\mathrm{def}}{=}・:= は limitEvalNotations）
  fallingdotseq: '≈',
  risingdotseq: '≈',
  coloneqq: '=',
  coloneq: '=',
  colonequals: '=',
  triangleq: '=',
  eqdef: '=',
  emptyset: '∅',
  varnothing: '∅',
  top: '⊤',
  intercal: '⊺',
  bot: '⊥',
  complement: '∁',
  mid: '∣',
  nmid: '∤',
  // 記号の関係 x ∼ y・x ≼ y（文書 13 の RL1。x ∼ y ⇔ … の行で定義して使う。\succeq・\succ は \preceq・\prec の左右を入れ替えて読める）
  sim: '∼',
  cong: '≅',
  simeq: '≃',
  preceq: '≼',
  prec: '≺',
  succeq: '≽',
  succ: '≻',
  // 集合の包含（文書 21 の RD14・D20。⊂ は ⊆ と同じで等しくてもよい。行の全体の主張は計算エンジンの claim::sets が確かめる）
  subset: '⊂',
  subseteq: '⊆',
  subseteqq: '⊆',
  subsetneq: '⊊',
  subsetneqq: '⊊',
  varsubsetneq: '⊊',
  varsubsetneqq: '⊊',
  supset: '⊃',
  supseteq: '⊇',
  supseteqq: '⊇',
  supsetneq: '⊋',
  supsetneqq: '⊋',
  varsupsetneq: '⊋',
  nsubset: '⊄',
  nsubseteq: '⊈',
  nsupset: '⊅',
  nsupseteq: '⊉',
  // 正規部分群・イデアル I ⊴ R と、群の作用（文書 42 の ST5・ST8。core/src/groups.rs・rings.rs）
  trianglelefteq: '⊴',
  unlhd: '⊴',
  triangleleft: '⊴',
  vartriangleleft: '⊴',
  lhd: '⊴',
  ntrianglelefteq: '⋬',
  ntriangleleft: '⋬',
  curvearrowright: '↷',
  // 行列のクロネッカー積 A ⊗ B（文書 21 の RD14・D21。数どうしは計算エンジンが誤りにする）
  otimes: '⊗',
  // 微分（\frac{d}{dx} などの部品。単独では計算エンジンが読めない）とプライム
  partial: '∂',
  infty: '∞',
  differentialD: 'd',
  // 共役転置 A^{\dagger}（転置 ^{\top}・^{\intercal} は ^ の所で T にする）
  dagger: '†',
  dag: '†',
  // 行列の演算子（括弧なしで直後の 1 つに掛かる。計算エンジンの解析器が決める）
  det: ' @det ',
  ker: ' @ker ',
  dim: ' @dim ',
  // 多項式の全次数 \deg p・\deg(…)（文書 21 の RD14。括弧が無ければ直後の 1 つ）と、ダランベール演算子 \Box u（直後の項に掛かる。
  // \square はグラフの直積の記号でもあるので読まない）
  deg: ' @deg ',
  Box: ' @dalembert ',
  // 様相 \Diamond_R P・\Box_R P（文書 32 の BA10。添字の付いた \Box は algebraIndex が □ にする。添字の無い \Box P は計算エンジンが P の種類で決める）
  Diamond: '◇',
  // 指示関数の値の印（indicatorValues が引数のある \mathbf{1}_S(x) の場合分けの前に置く。文書 23 の ST1）。計算エンジンが読み方の行を出す
  gpindicator: ' @indicator',
  // アイバーソンの括弧 [φ]（Converter.iversonBracket。同じ場合分けで、読み方の行だけ違う）
  gpiverson: ' @iverson',
  prime: "'",
  doubleprime: "''",
  limits: '',
  nolimits: '',
  displaylimits: '',
  lfloor: ' floor(',
  rfloor: ')',
  lceil: ' ceil(',
  rceil: ')',
}

/** \left / \right の後に来る括弧 → 開き側の出力 */
const OPENERS: Record<string, string> = {
  '(': '(',
  '[': '[',
  '\\lbrack': '[', // キーボードで [ を打つと、MathLive は \left\lbrack … \right\rbrack と書く（リスト）
  '\\{': '(',
  '|': ' abs(',
  '\\vert': ' abs(',
  '\\lvert': ' abs(',
  '\\lfloor': ' floor(',
  '\\lceil': ' ceil(',
  '.': '(',
}

type Token = string // "\\name"（コマンド）か 1 文字
const LIMIT_SCRIPTS = new Set(['_', '^', '\\limits', '\\nolimits', '\\displaylimits'])

/** 直接打った（貼り付けた）ギリシャ文字 τ は、\tau と同じ文字。文の中（\text{…}）はそのまま */
const TYPED_GREEK = new Map(Object.entries({
  α: 'alpha', β: 'beta', γ: 'gamma', δ: 'delta', ε: 'varepsilon', ϵ: 'epsilon', ζ: 'zeta', η: 'eta', θ: 'theta', ϑ: 'vartheta', ι: 'iota', κ: 'kappa', λ: 'lambda',
  ν: 'nu', μ: 'mu', ξ: 'xi', π: 'pi', ρ: 'rho', σ: 'sigma', τ: 'tau', υ: 'upsilon', φ: 'varphi', ϕ: 'phi', χ: 'chi', ψ: 'psi', ω: 'omega',
}).map(([sign, name]) => [sign, `\\${name}`]))
function greekCommands(toks: Token[]): Token[] {
  if (!toks.some((t) => TYPED_GREEK.has(t))) return toks
  let depth = 0
  return toks.map((t, k) => {
    if (depth > 0) depth += t === '{' ? 1 : t === '}' ? -1 : 0
    else if (t === '{' && /^\\(?:text|textrm|textbf|textit|mbox|mathrm|operatorname)$/.test(toks[k - 1] ?? '')) depth = 1
    return depth > 0 ? t : (TYPED_GREEK.get(t) ?? t)
  })
}

function tokenize(src: string): Token[] {
  const toks = markPrincipalValue(repairSetBraces(normalizeSetTokens(sizedGroupings(boldCoordinates(bracedLetters(normalizeStyles(normalizeEllipsis(lsystemStrings(quotedTexts(outwardBrackets(parityConditions(greekCommands(letterProducts(rawTokenize(congruenceModulus(bracedModulus(turningGroup(stirlingBraces(canonicalSpelling(plainLatex(src)))))))))))))))))))))
  const plain = rangeScripts(fillUnitIntegrands(normalizeLeadingDifferentials(dividedDifferentials(fractionDifferentials(limitEvalNotations(indicatorValues(onesVectors(symbolNotations(outerIntegrals(iteratedTokens(toks)))))))))))
  return pathRegions(headedArguments(plain), { span: (t, k) => integrandSpan(t, k, 1), name: regionNameOf, spaces: SPACES, split: splitTop })
}

/** 座標・角・媒介変数の文字（計算エンジンの parser.rs の is_coordinate_letter と同じ） */
const BARE_COORDINATES = new Set([
  'x', 'y', 'z', 'w', 't', 'u', 'v', 's', 'r', 'X', 'Y', 'Z',
  '\\theta', '\\vartheta', '\\phi', '\\varphi', '\\rho', '\\varrho', '\\tau', '\\psi',
])

/** L システムの文字列の中で、MathLive が文字の代わりに書き出す命令（文書 3 の I0） */
const LSYSTEM_CHARS: Record<string, string> = {
  '\\textbar': '|', '\\vert': '|', '\\mid': '|', '\\lvert': '|', '\\rvert': '|', '\\lbrack': '[', '\\rbrack': ']',
  '\\textendash': '--', '\\textemdash': '---', '\\textminus': '-', '−': '-', '\\textasciicircum': '^', '\\&': '&',
}
/**
 * 引用符の文字列 `\text{"}F\text{"}`・`\text{"F"}`（文書 21 の RD5）: `\operatorname{lsystem}` の後は `\text{F}`（L システムの文字列の道）、
 * `\operatorname{surface}` の後は中身そのまま（辺の文字の並び）、ほかは文字列の字句 `"…"`（中の `a^{-1}` なども、そのまま文字に）
 */
function quotedTexts(toks: Token[]): Token[] {
  const isText = (k: number) => (toks[k] === '\\text' || toks[k] === '\\textrm') && toks[k + 1] === '{'
  /** 位置 k が `\text{"}` なら true */
  const mark = (k: number) => isText(k) && toks[k + 2] === '"' && toks[k + 3] === '}'
  if (!toks.includes('"')) return toks
  const out: Token[] = []
  const after = (name: string, k: number) => toks.slice(0, k).join('').includes(`\\operatorname{${name}}`)
  const emit = (inner: Token[], k: number) => {
    if (after('lsystem', k)) out.push('\\text', '{', ...inner, '}')
    else if (after('surface', k)) out.push(...inner)
    else out.push(`"${inner.join('')}"`)
  }
  for (let k = 0; k < toks.length; k++) {
    if (mark(k)) {
      let j = k + 4
      while (j < toks.length && !mark(j)) j++
      if (j >= toks.length) throw new LatexError('引用符 \\text{"} が閉じていません')
      emit(toks.slice(k + 4, j), k)
      k = j + 3
      continue
    }
    // \text{"F"}: 1 つの \text の中の両端の引用符
    if (isText(k) && toks[k + 2] === '"') {
      let depth = 0
      let j = k + 1
      for (; j < toks.length; j++) {
        if (toks[j] === '{') depth++
        else if (toks[j] === '}' && --depth === 0) break
      }
      if (j < toks.length && j - 1 > k + 2 && toks[j - 1] === '"') {
        emit(toks.slice(k + 3, j - 1), k)
        k = j
        continue
      }
    }
    out.push(toks[k])
  }
  return out
}

/** L システムの文字列の中で読み飛ばす空白の命令 */
const LSYSTEM_SPACES = new Set(['\\ ', '\\,', '\\;', '\\:', '\\!', '\\quad', '\\qquad', '~'])

/**
 * `\operatorname{lsystem}` より後の `\text{…}`（`\textrm{…}` も）を、文字列の字句 `"…"` 1 つにする（文書 3 の I0。D4）。
 * 計算エンジンは `"…"` を文字列（`Expr::Text`）と読む。ほかの所の `\text{…}` は、今までどおり名前・言葉（`\text{かつ}` など）
 */
function lsystemStrings(toks: Token[]): Token[] {
  const at = toks.findIndex((t, k) => t === '\\operatorname' && toks.slice(k + 1, k + 10).join('') === '{lsystem}')
  if (at < 0) return toks
  const out = toks.slice(0, at + 10)
  for (let k = at + 10; k < toks.length; k++) {
    const t = toks[k]
    if (!((t === '\\text' || t === '\\textrm') && toks[k + 1] === '{')) {
      out.push(t)
      continue
    }
    let depth = 0
    let s = ''
    let j = k + 1
    for (; j < toks.length; j++) {
      const c = toks[j]
      if (c === '{' && depth++ === 0) continue
      if (c === '}' && --depth === 0) break
      if (c === '{' || c === '}' || LSYSTEM_SPACES.has(c)) continue
      const mapped = Object.hasOwn(LSYSTEM_CHARS, c) ? LSYSTEM_CHARS[c] : c
      if (mapped.startsWith('\\') || mapped === '"') throw new LatexError(`L システムの文字列に使えない文字があります（${c}）`)
      s += mapped
    }
    if (j >= toks.length) throw new LatexError('\\text{ の閉じ括弧 } がありません')
    out.push(`"${s}"`)
    k = j
  }
  return out
}

/** 点の書き方の揺れ（文書 19 の D1）で、\cdots と同じに読むもの（\ldots・\dots・\dotsc・\dotsb は記号の表で … になる） */
const DOT_SPELLINGS = new Set(['\\dotsm', '\\dotso', '\\dotsi', '\\ddots', '\\mathellipsis', '⋯', '⋱', '…'])

/**
 * 点の書き方の揺れをそろえる（文書 19 の EL1・D1）。意味は置き場所で決まり（計算エンジンの `ellipsis.rs`）、点の高さは見た目だけ。
 * - \dotsm・\dotso・\dotsi・\ddots・\mathellipsis・貼り付けた ⋯（U+22EF）・⋱（U+22F1）・…・点 3 つ `...` を \cdots に
 * - 積の \cdot のすぐ後の点（`\frac21\cdot\frac23\cdot\cdots`）は、\cdot の無い形（`\frac21\cdot\frac23\cdots`）と同じにする（\cdot を落とす。
 *   計算エンジンは並べた積として読む）
 * - \vdots（縦）は、行列の欄 1 つに書いたときだけ（[`Converter.environment`]）。\ldotp・\cdotp（点 1 つ）は今までどおり「まだ使えません」
 * L システムの文字列（`\text{…}` を 1 つにした字句）の中は変えない
 */
function normalizeEllipsis(toks: Token[]): Token[] {
  const out: Token[] = []
  for (let k = 0; k < toks.length; k++) {
    let t = toks[k]
    if (t === '.' && toks[k + 1] === '.' && toks[k + 2] === '.') {
      t = '\\cdots'
      k += 2
    } else if (DOT_SPELLINGS.has(t)) t = '\\cdots'
    if (ELLIPSIS.has(t)) {
      let j = out.length
      while (j > 0 && SPACES.has(out[j - 1])) j--
      if (j > 0 && out[j - 1] === '\\cdot') out.length = j - 1
    }
    out.push(t)
  }
  return out
}

const INDEX_WORDS = /^(?:alpha|beta|gamma|delta|kappa|lambda|mu|nu|rho|sigma|tau)$/
/** テンソルの番号に使うギリシャ文字 1 つの添字なら、その文（core の字句で 1 つの名前になる形） */
const indexWord = (sub: string): string | null => {
  const word = sub.trim().replace(/^\{(\w+)\}$/, '$1')
  return INDEX_WORDS.test(word) ? sub.trim() : null
}
/** ベクトル場の大文字の式 [X,Y]・X+Y・fX+gY か */
const alongFields = (sub: string): boolean => /^\[\s*[U-Z]\s*,\s*[U-Z]\s*\]$/.test(sub.trim()) || /^[a-z0-9]?\s*[U-Z](?:\s*[+-]\s*[a-z0-9]?\s*[U-Z])+$/.test(sub.trim())

/** 添字の付いた名前のギリシャ文字の添字になる名前（\theta などは座標の名前の表 SYMBOLS の名前） */
const GREEK_SYMBOL_NAMES = new Set(['theta', 'phi', 'rho', 'sigma', 'tau', 'mu', 'nu', 'psi'])

/** ギリシャ文字の命令の計算エンジンの名前（\alpha → alpha、\varphi → phi、\delta → delta、\infty → infty）。ギリシャ文字でなければ null */
function greekEngineName(t: Token): string | null {
  if (!t.startsWith('\\')) return null
  const n = t.slice(1)
  if (isNameCommand(n) || n === 'delta' || n === 'zeta' || n === 'infty') return n
  const s = Object.hasOwn(SYMBOLS, n) ? SYMBOLS[n].trim() : ''
  return GREEK_SYMBOL_NAMES.has(s) ? s : null
}

/**
 * 添字の付いた名前の添字（文書 21 の RD3）: 数字の並び（digits）か、大文字 1 字・ギリシャ文字・\infty（name。計算エンジンの名前）。ほかは null
 * （小文字の添字は数列の項・行列の成分なので、ここでは名前にしない）
 */
function nameSubscript(raw: Token[]): { kind: 'digits' | 'name'; text: string } | null {
  const ts = raw.filter((t) => !SPACES.has(t) && t !== '{' && t !== '}')
  if (ts.length > 0 && ts.every((t) => /^\d$/.test(t))) return { kind: 'digits', text: ts.join('') }
  if (ts.length !== 1) return null
  if (/^[A-Z]$/.test(ts[0])) return { kind: 'name', text: ts[0] }
  const g = greekEngineName(ts[0])
  return g ? { kind: 'name', text: g } : null
}

/** 一覧の行 `\\sigma_x=…` で決めた、座標の字の添字つきの名前（`sigma x`。[`namedSubscripts`]）。この名前の添字は偏微分と読まない */
let NAMED_SUBSCRIPTS: ReadonlySet<string> = new Set()
/** 座標の字の添字つきの名前（namedSubscripts.ts の `\\sigma x` の形）を知らせる */
export function setNamedSubscripts(names: readonly string[]) {
  if (names.length === NAMED_SUBSCRIPTS.size && names.every((n) => NAMED_SUBSCRIPTS.has(enginePair(n)))) return
  NAMED_SUBSCRIPTS = new Set(names.map(enginePair))
  forgetTexts()
}
function enginePair(name: string): string {
  const [base, sub] = name.split(' ')
  return `${greekEngineName(base) ?? base} ${sub}`
}
/** 添字の字の並び（`xx`・`theta`）。座標の字だけのとき */
function coordinateLetters(raw: Token[]): string | null {
  const ts = raw.filter((t) => !SPACES.has(t) && t !== '{' && t !== '}').map((t) => (/^[xyzrt]$/.test(t) ? t : greekEngineName(t)))
  return ts.length > 0 && ts.every((t) => t !== null) ? ts.join('') : null
}
/** 添字の字・語（`env`・`\text{env}`・`a`）。一覧の行で名前と決めたもの（[`NAMED_SUBSCRIPTS`]）とだけ比べる */
function wordLetters(raw: Token[]): string | null {
  const word = raw.filter((t) => !SPACES.has(t) && !['{', '}', '\\mathrm', '\\text', '\\textrm', '\\rm'].includes(t)).join('')
  return /^[A-Za-z]{1,8}$/.test(word) ? word : null
}
/** 1 つの名前にする、文字の並びの添字: 最大・最小 \tau_{\max}・\tau_{\text{max}} と、応力・ひずみの成分 \tau_{xy}（座標の文字 1〜2 個）。ほかは null */
function wordSubscript(raw: Token[]): string | null {
  const word = raw.filter((t) => !SPACES.has(t) && !['{', '}', '\\mathrm', '\\text'].includes(t)).join('').replace('\\', '')
  return /^(?:max|min|[xyz]{1,2})$/.test(word) ? word : null
}

/** toks[open] の '{' に対応する '}' の位置（無ければ −1） */
function closingBrace(toks: Token[], open: number): number {
  let depth = 0
  for (let k = open; k < toks.length; k++) {
    if (toks[k] === '{') depth++
    else if (toks[k] === '}' && --depth === 0) return k
  }
  return -1
}

/** 括弧を付けない 1 字の分母 \frac{dz}z・\frac{dx}2 に括弧を付ける（MathLive も手書きの LaTeX も、この形を書く） */
function bracedDenominators(toks: Token[]): Token[] {
  const out: Token[] = []
  for (let k = 0; k < toks.length; k++) {
    out.push(toks[k])
    if (!['\\frac', '\\dfrac', '\\tfrac'].includes(toks[k]) || toks[k + 1] !== '{') continue
    const end = closingBrace(toks, k + 1)
    const den = end > 0 ? toks[end + 1] : undefined
    if (den === undefined || !(/^[A-Za-z0-9]$/.test(den) || BARE_COORDINATES.has(den) || den === '\\pi')) continue
    out.push(...bracedDenominators(toks.slice(k + 1, end + 1)), '{', den, '}')
    k = end + 1
  }
  return out
}

/**
 * 積分の中の分子に d の文字がある分数 \frac{dz}{z}・\frac{e^z\,dz}{z-1} を、\frac{1}{z}\,dz・\frac{e^z}{z-1}\,dz にする（文書 6 の Z1）。
 * 2 つ並べた \frac{dz\,dw}{zw}・\frac{|dz||dw|}{|w|} も同じ。
 * 分母が d で始まる分数（微分 \frac{dy}{dx}）は変えない。積分記号より後の分数だけ
 */
function fractionDifferentials(row: Token[]): Token[] {
  if (!row.some((t) => INTEGRALS.has(t))) return row
  const toks = bracedDenominators(row)
  const out: Token[] = []
  let seen = false
  for (let k = 0; k < toks.length; k++) {
    const t = toks[k]
    if (INTEGRALS.has(t)) seen = true
    if (seen && (t === '\\frac' || t === '\\dfrac' || t === '\\tfrac') && toks[k + 1] === '{') {
      const numEnd = closingBrace(toks, k + 1)
      const denEnd = numEnd > 0 && toks[numEnd + 1] === '{' ? closingBrace(toks, numEnd + 1) : -1
      if (denEnd > 0) {
        const num = toks.slice(k + 2, numEnd)
        const den = toks.slice(numEnd + 2, denEnd)
        let q = num.length
        while (q > 0 && SPACES.has(num[q - 1])) q--
        const at = [q - 2, q - 3, q - 5].find((p) => {
          if (p < 0) return false
          if (num[p] === 'd' && num[p + 1] === '\\zeta' && p + 2 === q) return true
          // dz̄（後ろは conjugateDifferential が読む）
          if (num[p] === 'd' && ['\\bar', '\\overline'].includes(num[p + 1]) && ['z', '{z}'].includes(num.slice(p + 2, q).join(''))) return !num.includes('\\wedge')
          const d = differentialAt(num, p)
          return d !== null && !d.vector && p + d.len + 1 === q
        }) ?? [q - 4, q - 6].find((p) => p >= 0 && p + (arcDifferentialAt(num, p)?.len ?? 0) === q) // \frac{|dz|}{|z-1|^2}
        const form = formOver(num, den, t)
        if (form !== null) {
          out.push(...form)
          k = denEnd
          continue
        }
        const first = den.find((x) => !SPACES.has(x))
        const derivative = first === 'd' || first === '\\partial' || first === '\\mathrm' || first === '\\operatorname'
        if (at !== undefined && !derivative) {
          let from = at
          let r = at
          for (;;) {
            while (r > 0 && SPACES.has(num[r - 1])) r--
            // 続けて書いた d の文字 \frac{dz\,dw}{zw}・\frac{|dz||dw|}{|w|} は、全部を後ろへ
            const before = [r - 2, r - 5, r - 4, r - 6].find((p) => {
              if (p < 0) return false
              const d = num[p] === 'd' || num[p] === '\\mathrm' ? differentialAt(num, p) : null
              return (d !== null && !d.vector && p + d.len + 1 === r) || p + (arcDifferentialAt(num, p)?.len ?? 0) === r
            })
            if (before === undefined) break
            from = r = before
          }
          const rest = num.slice(0, r)
          // 分子が ∧ でつないだ形式 \frac{\bar\partial f\wedge dz}{z-a} なら、分母だけを前に出す（文書 39 の WF6）
          if (rest.includes('\\wedge')) {
            out.push(t, '{', '1', '}', '{', ...den, '}', '\\left', '(', ...num.slice(0, q), '\\right', ')')
            k = denEnd
            continue
          }
          out.push(t, '{', ...(rest.length > 0 ? rest : ['1']), '}', '{', ...den, '}', '\\,', ...num.slice(from, q))
          k = denEnd
          continue
        }
      }
    }
    out.push(t)
  }
  return out
}

/** 微分形式 `P\,dx+Q\,dy`（座標の d が 2 つ以上、重ならない）の項: 符号・係数・d の字句。そうでなければ null */
function formParts(toks: Token[]): { sign: '+' | '-'; coef: Token[]; d: Token[] }[] | null {
  const seen = new Set<string>()
  const parts = []
  for (const term of signedTerms(toks.filter((t) => t !== ' '))) {
    let q = term.toks.length
    while (q > 0 && SPACES.has(term.toks[q - 1])) q--
    const at = [q - 2, q - 5].find((p) => {
      const d = p < 0 ? null : differentialAt(term.toks, p)
      return d !== null && d !== undefined && !d.vector && COORD_LETTERS.has(d.v) && p + d.len + 1 === q
    })
    const v = at === undefined ? undefined : differentialAt(term.toks, at)?.v
    if (at === undefined || v === undefined || seen.has(v)) return null
    seen.add(v)
    let r = at
    while (r > 0 && SPACES.has(term.toks[r - 1])) r--
    const coef = term.toks.slice(0, r)
    // 係数の中に別の d・積分があれば、項の形でない
    let depth = 0
    for (let k = 0; k < coef.length; k++) {
      if (coef[k] === '{' || coef[k] === '(') depth++
      else if (coef[k] === '}' || coef[k] === ')') depth--
      if (INTEGRALS.has(coef[k]) || (depth === 0 && differentialAt(coef, k))) return null
    }
    parts.push({ sign: term.sign, coef, d: term.toks.slice(at, q) })
  }
  return parts.length >= 2 ? parts : null
}

/** 分子に `-y\,dx+x\,dy` のある分数を、項ごとの分数 `\left(-\frac{y}{D}\,dx+\frac{x}{D}\,dy\right)` に（文書 36 の RG2）。微分形式でなければ null */
function formOver(num: Token[], den: Token[], frac: Token): Token[] | null {
  const parts = formParts(num)
  if (parts === null) return null
  return spreadForm(parts, (coef) => [frac, '{', ...(coef.length > 0 ? coef : ['1']), '}', '{', ...den, '}'])
}

/** 項ごとに係数を書き直した、括弧つきの微分形式 */
function spreadForm(parts: { sign: '+' | '-'; coef: Token[]; d: Token[] }[], over: (coef: Token[]) => Token[]): Token[] {
  const terms = parts.flatMap((p, k) => [...(k === 0 && p.sign === '+' ? [] : [p.sign]), ...over(p.coef), '\\,', ...p.d])
  return ['\\left', '(', ...terms, '\\right', ')']
}

/** 表示の大きさだけを変える指定（#187。計算には関係ないので読み飛ばす） */
const MATH_STYLES = new Set(['\\displaystyle', '\\textstyle', '\\scriptstyle', '\\scriptscriptstyle'])

/**
 * 書体だけが違う書き方をそろえる。
 * - `\displaystyle` などの数式スタイルの指定を消す（#187）
 * - 積分の微分記号: `\mathrm{dt}`・`\operatorname{dt}` は `\mathrm{d}t`、`\text{d}`・`\textrm{d}`・`\mathit{d}`・`\mathsf{d}` は `\mathrm{d}`（#181。
 *   教材の LaTeX から貼り付けた形）。中身が「d と文字 1 つ」のときだけで、`\mathrm{dim}` のような名前は変えない
 */
function normalizeStyles(toks: Token[]): Token[] {
  const out: Token[] = []
  const fonts = new Set(['\\mathrm', '\\operatorname', '\\text', '\\textrm', '\\mathit', '\\mathsf', '\\textup'])
  for (let k = 0; k < toks.length; k++) {
    const t = toks[k]
    if (MATH_STYLES.has(t)) continue
    // 立体の点の名前に添字 \mathrm{P}_1・\mathrm{P_1} は、名前 P_1（点の定義 \mathrm{P}_1(3,4) の名前。2026-12-09 の AB2c）
    if ((t === '\\mathrm' || t === '\\textrm') && toks[k + 1] === '{' && /^[A-Z]$/.test(toks[k + 2] ?? '')) {
      if (toks[k + 3] === '}' && toks[k + 4] === '_') {
        out.push(toks[k + 2])
        k += 3
        continue
      }
      if (toks[k + 3] === '_' && /^\d$/.test(toks[k + 4] ?? '') && toks[k + 5] === '}') {
        out.push(toks[k + 2], '_', toks[k + 4])
        k += 5
        continue
      }
    }
    if (fonts.has(t) && toks[k + 1] === '{' && toks[k + 2] === 'd') {
      if (toks[k + 3] === '}') {
        out.push('\\mathrm', '{', 'd', '}')
        k += 3
        continue
      }
      const variable = toks[k + 3] ?? ''
      // 括弧の続く \operatorname{dn}(u, m) はヤコビの楕円関数 dn（文書 21 の RD1）で、微分記号 d n ではない
      // 引数を括弧で囲まない \operatorname{dn}u・\operatorname{dn}'u も。微分記号の d n の後ろに、文字が続くことは無い
      const after = toks[k + 5] ?? ''
      const jacobiDn = variable === 'n' && (after === '(' || after === '\\left' || after === '^' || (t === '\\operatorname' && /^(?:[A-Za-z0-9']|\\(?:alpha|beta|theta|phi|xi|tau|prime))$/.test(after)))
      if ((/^[A-Za-z]$/.test(variable) || DIFF_GREEK.has(variable)) && toks[k + 4] === '}' && t !== '\\text' && t !== '\\textrm' && t !== '\\textup' && !jacobiDn) {
        out.push('\\mathrm', '{', 'd', '}', variable)
        k += 4
        continue
      }
    }
    out.push(t)
  }
  return out
}

/**
 * 集合の書き方の `\bm{x} \in \mathbb{R}^3`（文書 21 の RD3）: 行に「太字の文字 ∈ ℝ^n」（n = 2, 3。太字は \boldsymbol・\bm・\mathbf・\vec）があれば、
 * その太字の文字を全部、座標の組 (x, y, z)（n = 2 なら (x, y)）に、太字の 0 を同じ大きさの 0 の組にする（`\|\bm{x}\|` はそのノルム）。
 * 無ければ何も変えない（太字の文字はベクトルの名前 {vec_x}）。∀・∃ の文に太字の文字が 2 つ以上あるときと、行の全体がベクトルの宣言 `\vec{u}, \vec{v} \in \mathbb{R}^3` なら、名前のまま渡す
 * （ほかの行の \vec{u} と同じベクトル。計算エンジンの matrix_letters/vectors.rs）
 */
function boldCoordinates(toks: Token[]): Token[] {
  const BOLD = new Set(['\\boldsymbol', '\\mathbf', '\\vec'])
  /** 位置 k が太字の 1 文字（\bm{x}・\bm x・\bm{0}）なら、その文字と次の位置 */
  const bold = (k: number): { c: string; next: number } | null => {
    if (!BOLD.has(toks[k])) return null
    if (toks[k + 1] === '{' && toks[k + 3] === '}' && /^[A-Za-z0-9]$/.test(toks[k + 2] ?? '')) return { c: toks[k + 2], next: k + 4 }
    if (/^[A-Za-z0-9]$/.test(toks[k + 1] ?? '')) return { c: toks[k + 1], next: k + 2 }
    return null
  }
  // 宣言だけの行
  for (let k = 0; ; ) {
    const b = bold(k)
    if (!b || !/^[A-Za-z]$/.test(b.c)) break
    k = b.next
    if (toks[k] === '\\in') {
      while (k < toks.length && toks[k] !== ',') k += 1
      if (k >= toks.length) return toks
    } else if (toks[k] !== ',') break
    k += 1
    while (SPACES.has(toks[k])) k += 1
  }
  let letter = ''
  let n = 0
  for (let k = 0; k < toks.length && !letter; k++) {
    const b = bold(k)
    if (!b || !/^[A-Za-z]$/.test(b.c) || toks[b.next] !== '\\in' || toks[b.next + 1] !== '\\mathbb') continue
    // \mathbb{R}^3・\mathbb R^{3}
    let j = b.next + 2
    if (toks[j] === '{' && toks[j + 1] === 'R' && toks[j + 2] === '}') j += 3
    else if (toks[j] === 'R') j += 1
    else continue
    if (toks[j] !== '^') continue
    const d = toks[j + 1] === '{' && toks[j + 3] === '}' ? toks[j + 2] : toks[j + 1]
    if (d === '2' || d === '3') {
      letter = b.c
      n = Number(d)
    }
  }
  if (!letter) return toks
  // ∀・∃ で動く太字の文字が 2 つ以上ある文 ∀\mathbf u,\mathbf v∈ℝ^3 は、ベクトルの名前のまま（1 つだけ座標にすると、ほかと区別がつかない）
  const letters = new Set(toks.flatMap((_, k) => bold(k)?.c ?? []).filter((c) => /[A-Za-z]/.test(c)))
  if (letters.size > 1 && toks.some((t) => t === '\\forall' || t === '\\exists' || t === '\\nexists')) return toks
  const tuple = (items: string[]) => ['\\left', '(', ...items.flatMap((c, i) => (i ? [',', c] : [c])), '\\right', ')']
  const out: Token[] = []
  for (let k = 0; k < toks.length; k++) {
    const b = bold(k)
    if (b && (b.c === letter || b.c === '0')) {
      out.push(...tuple(b.c === '0' ? Array<string>(n).fill('0') : ['x', 'y', 'z'].slice(0, n)))
      k = b.next - 1
      continue
    }
    out.push(toks[k])
  }
  return out
}

/** コーシーの主値の印（\operatorname{PV}・\mathrm{p.v.}・PV など）の名前 */
const PV_NAMES = new Set(['PV', 'P.V.', 'pv', 'p.v.', 'Pv', 'v.p.', 'V.P.', 'vp'])
/** アダマールの有限部分の印（\mathrm{f.p.}・\operatorname{FP} など）の名前（文書 41 の CG3） */
const FP_NAMES = new Set(['FP', 'F.P.', 'fp', 'f.p.', 'Fp', 'Pf', 'Pf.', 'p.f.'])
/** 積分の前に付ける約束の印（主値・有限部分）の字句か */
const isWayMark = (t: Token | undefined) => t === '\\PV' || t === '\\FP'
/** 約束の印を、LaTeX に戻す（印が無ければ空） */
const wayLatex = (t: Token | undefined) => (t === '\\PV' ? '\\operatorname{PV}' : t === '\\FP' ? '\\operatorname{f.p.}' : '')

/**
 * 定積分の前のコーシーの主値の印を、1 つの字句 `\PV` にする（計画 stage2b。決めたこと 1）。
 * `\operatorname{PV}\int …`・`\mathrm{p.v.}\int …`・`PV\int …`（打った文字のまま）・`PV\left(\int … \right)`。
 * 有限部分 `\mathrm{f.p.}\int …`・`\operatorname{FP}\int …` は `\FP` に。
 * 後ろに積分記号が無ければ、そのまま（P と V の掛け算・名前のまま）
 */
function markPrincipalValue(toks: Token[]): Token[] {
  const out: Token[] = []
  for (let k = 0; k < toks.length; k++) {
    let end = -1
    let mark = '\\PV'
    if (['\\operatorname', '\\mathrm', '\\text', '\\mathit', '\\mathbf'].includes(toks[k]) && toks[k + 1] === '{') {
      const close = toks.indexOf('}', k + 2)
      const word = toks.slice(k + 2, close).join('')
      if (close > 0 && (PV_NAMES.has(word) || FP_NAMES.has(word))) end = close + 1
      if (FP_NAMES.has(word)) mark = '\\FP'
    } else if (toks[k] === 'P' && toks[k + 1] === 'V') {
      end = k + 2
    } else if (toks[k + 1] === '.' && toks[k + 3] === '.' && ['PV', 'pv', 'fp', 'FP'].includes(`${toks[k]}${toks[k + 2]}`)) {
      end = k + 4
      if (toks[k].toLowerCase() === 'f') mark = '\\FP'
    }
    if (end > 0) {
      let j = end
      while (SPACES.has(toks[j] ?? '')) j++
      if (toks[j] === '\\left' && toks[j + 1] === '(') j += 2
      else if (toks[j] === '(') j++
      // 重積分・線積分の前でも印にする（変換のときに「1 重の定積分だけ」と知らせる）
      if (INTEGRALS.has(toks[j] ?? '')) {
        out.push(mark)
        k = end - 1
        continue
      }
    }
    out.push(toks[k])
  }
  return out
}

/**
 * 入力の途中で崩れた集合の括弧を直す（MathLive で } を消してから打ち直したときなど）。
 * - `\left\{ … \right.` の後に、同じ深さで単独の `\}` があれば、`\right.` を消して `\}` を `\right\}` にする
 *   （} を消すと MathLive は閉じ括弧を見えない `\right.` にし、打ち直した } は別の `\rbrace` になる）
 * - 対応する開き括弧の無い単独の `\}` は、その深さのかたまりの始まり（区切り `=`・`\in` などの後）に `\{` を補う
 *   （積分記号の下で打った { が添字の括弧になり、集合の { が消えた形 `_{(x,y)\mid … \}}`）
 */
export function repairSetBraces(toks: Token[]): Token[] {
  type Frame = { kind: 'group' | 'left' | 'brace'; start: number; open?: Token; pending?: number }
  const stack: Frame[] = [{ kind: 'group', start: 0 }]
  const drop = new Set<number>()
  const replace = new Map<number, Token[]>()
  const insertBefore = new Map<number, Token[]>()
  const SEPS = new Set(['=', '\\in', '\\notin', '\\cap', '\\cup', '\\setminus', ',', '\\times', '\\ni'])
  let changed = false
  for (let k = 0; k < toks.length; k++) {
    const t = toks[k]
    const top = stack[stack.length - 1]
    if (t === '{') stack.push({ kind: 'group', start: k + 1 })
    else if (t === '}') {
      if (stack.length > 1 && top.kind === 'group') stack.pop()
    } else if (t === '\\left') {
      stack.push({ kind: 'left', start: k + 2, open: toks[k + 1] })
      k++
    } else if (t === '\\right') {
      // 対応する \left まで戻る（途中の単独の \{ は閉じていないまま捨てる）
      while (stack.length > 1 && stack[stack.length - 1].kind === 'brace') stack.pop()
      const f = stack[stack.length - 1]
      if (stack.length > 1 && f.kind === 'left') {
        stack.pop()
        // 見えない閉じ括弧の集合: 後で単独の \} が来たら、そこまでを集合にする
        if (f.open === '\\{' && toks[k + 1] === '.') stack[stack.length - 1].pending = k
      }
      k++
    } else if (t === '\\{') {
      stack.push({ kind: 'brace', start: k + 1 })
    } else if (t === '\\}') {
      if (top.kind === 'brace') {
        stack.pop()
      } else if (top.pending !== undefined) {
        drop.add(top.pending)
        drop.add(top.pending + 1)
        replace.set(k, ['\\right', '\\}'])
        top.pending = undefined
        changed = true
      } else {
        // 開き括弧の無い \}: かたまりの始まり（\mid より前の、最後の区切りの後）に \{ を補う
        let depth = 0
        let at = top.start
        for (let j = top.start; j < k; j++) {
          const u = toks[j]
          // \\left を付けない ( ) も深さに数える（点 (x, y) の中のカンマを区切りにしない）
          if (u === '{' || u === '\\left' || u === '(') depth++
          else if (u === '}' || u === '\\right' || u === ')') depth = Math.max(0, depth - 1)
          else if (depth === 0 && u === '\\mid') break
          else if (depth === 0 && SEPS.has(u)) at = j + 1
        }
        insertBefore.set(at, [...(insertBefore.get(at) ?? []), '\\{'])
        changed = true
      }
    }
  }
  if (!changed) return toks
  const out: Token[] = []
  for (let k = 0; k <= toks.length; k++) {
    if (insertBefore.has(k)) out.push(...insertBefore.get(k)!)
    if (k === toks.length) break
    if (drop.has(k)) continue
    if (replace.has(k)) out.push(...replace.get(k)!)
    else out.push(toks[k])
  }
  return out
}

const LEFT_BRACKET = new Set(['[', '\\lbrack'])
const RIGHT_BRACKET = new Set([']', '\\rbrack'])
/** 外向きの括弧で閉じた区間 [a,b[ の、すぐ後に来るもの（値の始まりは来ない。来るなら、2 つ目の [ は中の並びの始まり） */
const AFTER_INTERVAL = new Set([
  ',', ';', ')', '}', '\\}', '\\rbrace', '\\right', '\\middle', '|', '\\vert', '\\rvert', '\\mid', '^', '=', '&', '\\\\', '<', '>', '+', '.',
  '\\cup', '\\cap', '\\setminus', '\\smallsetminus', '\\triangle', '\\bigtriangleup', '\\times', '\\in', '\\notin', '\\ne', '\\neq', '\\subseteq', '\\subset', '\\subsetneq', '\\supseteq',
  '\\supset', '\\supsetneq', '\\nsubseteq', '\\land', '\\lor', '\\wedge', '\\vee', '\\implies', '\\Rightarrow', '\\iff', '\\Leftrightarrow', '\\oplus', '\\le', '\\ge', '\\leq', '\\geq',
])
/** 区間のとなりにあれば、丸括弧の組 (a,b) が区間と読まれるもの */
const INTERVAL_NEIGHBOUR = new Set([
  '\\in', '\\notin', '\\cup', '\\cap', '\\setminus', '\\smallsetminus', '\\triangle', '\\bigtriangleup', '\\subseteq', '\\subset', '\\subsetneq', '\\supseteq', '\\supset', '\\supsetneq', '\\nsubseteq',
])

/**
 * 端を含まない側を外向きの角括弧で書いた区間 `[a,b[`・`]a,b]`・`]a,b[`（`\left`・`\right`・`\bigl`・`\mathopen` つきも）を、`[a,b)`・`(a,b]`・`(a,b)` に直す。
 * 両端とも開いた区間は、集合の演算・∈ のとなりでなければ点 (a,b) と読まれるので、`\{x\mid x\in(a,b)\}` にする
 */
export function outwardBrackets(src: Token[]): Token[] {
  const bracket = (t: Token | undefined) => t !== undefined && (LEFT_BRACKET.has(t) || RIGHT_BRACKET.has(t))
  if (!src.some(bracket)) return src
  // \mathopen{]}・\mathopen] は、括弧の大きさの指定と同じで、形だけ
  const toks: Token[] = []
  for (let k = 0; k < src.length; k++) {
    if ((src[k] === '\\mathopen' || src[k] === '\\mathclose') && (bracket(src[k + 1]) || (src[k + 1] === '{' && bracket(src[k + 2]) && src[k + 3] === '}'))) {
      const braced = src[k + 1] === '{'
      toks.push(src[k] === '\\mathopen' ? '\\bigl' : '\\bigr', src[k + (braced ? 2 : 1)])
      k += braced ? 3 : 1
    } else toks.push(src[k])
  }
  const sized = (t: Token | undefined, side: string) => t !== undefined && SIZED.test(t) && t.endsWith(side)
  const skip = (k: number, step: number) => {
    while (isSpaceTok(toks[k])) k += step
    return k
  }
  /** 位置 k の角括弧から始まる区間の、閉じる角括弧の位置（区間でなければ -1） */
  const closing = (k: number): number => {
    const left = toks[k - 1] === '\\left'
    let depth = 0
    let commas = 0
    for (let j = k + 1; j < toks.length; j++) {
      const t = toks[j]
      if (t === '\\left') {
        depth++
        j++
      } else if (t === '\\right') {
        if (depth === 0) return left && commas === 1 && bracket(toks[j + 1]) ? j + 1 : -1
        depth--
        j++
      } else if (t === '(' || t === '{' || t === '\\{' || t === '\\lbrace') depth++
      else if (t === ')' || t === '}' || t === '\\}' || t === '\\rbrace') {
        if (--depth < 0) return -1
      } else if (depth > 0) continue
      else if (t === ',') commas++
      else if (t === '=' || t === '\\mid' || t === '\\in') return -1
      else if (RIGHT_BRACKET.has(t)) return !left && commas === 1 ? j : -1
      else if (LEFT_BRACKET.has(t)) {
        const next = toks[skip(j + 1, 1)]
        return !left && commas === 1 && (sized(toks[j - 1], 'r') || next === undefined || AFTER_INTERVAL.has(next)) ? j : -1
      }
    }
    return -1
  }
  const out: Token[] = []
  // 開いている括弧（ふつうの ] が、どの [ を閉じるか）
  const open: Token[] = []
  for (let k = 0; k < toks.length; k++) {
    const t = toks[k]
    const inward = RIGHT_BRACKET.has(t) && (open.length > 0 && open[open.length - 1] === '[' || toks[k - 1] === '\\right' || sized(toks[k - 1], 'r'))
    const end = bracket(t) && !inward ? closing(k) : -1
    if (end >= 0 && (RIGHT_BRACKET.has(t) || LEFT_BRACKET.has(toks[end]))) {
      const both = RIGHT_BRACKET.has(t) && LEFT_BRACKET.has(toks[end])
      const left = toks[k - 1] === '\\left'
      const styled = left || SIZED.test(toks[k - 1] ?? '')
      if (styled) out.pop()
      const inner = toks.slice(k + 1, end - (toks[end - 1] === '\\right' || SIZED.test(toks[end - 1]) ? 1 : 0))
      const pair = ['\\left', RIGHT_BRACKET.has(t) ? '(' : '[', ...inner, '\\right', LEFT_BRACKET.has(toks[end]) ? ')' : ']']
      const beside = (u: Token | undefined) => u !== undefined && INTERVAL_NEIGHBOUR.has(u)
      const placed = beside(toks[skip(k - (styled ? 2 : 1), -1)]) || beside(toks[skip(end + 1, 1)])
      const times = toks[skip(k - (styled ? 2 : 1), -1)] === '\\times' || toks[skip(end + 1, 1)] === '\\times'
      const name = ['x', 's', 'q', 'y'].find((n) => !inner.includes(n)) ?? 'x'
      out.push(...(both && !placed && !times ? ['\\left', '\\{', name, '\\mid', name, '\\in', ...pair, '\\right', '\\}'] : pair))
      k = end
      continue
    }
    if (LEFT_BRACKET.has(t)) open.push('[')
    else if (t === '(' || t === '{' || t === '\\{' || t === '\\lbrace') open.push(t)
    else if (t === ')' || t === '}' || t === '\\}' || t === '\\rbrace' || RIGHT_BRACKET.has(t)) open.pop()
    out.push(t)
  }
  return out
}

/** 空白の命令（\, など）か */
const isSpaceTok = (t: Token | undefined) => t === '\\,' || t === '\\;' || t === '\\:' || t === '\\ ' || t === '\\!' || t === '\\quad' || t === '\\qquad'

const SIZED = /^\\(?:big|Big|bigg|Bigg)[lr]?$/
const SIZED_SET_PLACE = new Set(['\\in', '\\notin', '\\cup', '\\cap', '\\setminus', '\\times', '\\triangle', '='])

/**
 * 大きさを指定した括弧（\bigl[ … \bigr]・\Bigl\{ … \Bigr\}）は、手で大きさを合わせた括弧の重ね（文書 21 の RD5）。
 * ガウス記号 [x]・小数部分 \{x\}（D6）と読まないよう、中身に区切り（カンマ・; ・縦棒・:）が無ければ丸括弧 ( … ) にする。
 * 角括弧の後に下付きが続くもの（評価 \Bigl[F\Bigr]_a^b）・∈ や集合の演算・= の後の波括弧（有限集合・集合の定義）は今のまま
 */
function sizedGroupings(toks: Token[]): Token[] {
  const out = toks.slice()
  const opens = new Set(['(', '[', '\\lbrack', '\\{', '\\lbrace'])
  const closes = new Set([')', ']', '\\rbrack', '\\}', '\\rbrace'])
  for (let k = 0; k + 1 < out.length; k++) {
    const kind = out[k + 1]
    if (!SIZED.test(out[k]) || out[k].endsWith('r') || !['[', '\\lbrack', '\\{', '\\lbrace'].includes(kind)) continue
    const square = kind === '[' || kind === '\\lbrack'
    let depth = 0
    let close = -1
    for (let j = k + 2; j < out.length; j++) {
      const t = out[j]
      if (SIZED.test(t)) continue
      if (t === '\\left') {
        depth++
        j++
      } else if (t === '\\right') {
        depth--
        j++
      } else if (opens.has(t)) depth++
      else if (closes.has(t)) {
        if (depth === 0) {
          if (SIZED.test(out[j - 1]) && (square ? t === ']' || t === '\\rbrack' : t === '\\}' || t === '\\rbrace')) close = j
          break
        }
        depth--
      } else if (depth === 0 && [',', ';', '|', '\\vert', '\\mid', ':', '\\colon'].includes(t)) break
    }
    if (close < 0) continue
    let next = close + 1
    while (out[next] === '^' || isSpaceTok(out[next])) next += out[next] === '^' ? (out[next + 1] === '{' ? closeBraceAt(out, next + 1) - next + 1 : 2) : 1
    if (square && out[next] === '_') continue
    let prev = k - 1
    while (prev >= 0 && isSpaceTok(out[prev])) prev--
    if (!square && SIZED_SET_PLACE.has(out[prev])) continue
    out[k + 1] = '('
    out[close] = ')'
  }
  return out
}

/** toks[at] の { に対応する } の位置（無ければ末尾） */
function closeBraceAt(toks: Token[], at: number): number {
  let depth = 0
  for (let j = at; j < toks.length; j++) {
    if (toks[j] === '{') depth++
    else if (toks[j] === '}' && --depth === 0) return j
  }
  return toks.length - 1
}

/**
 * 集合の書き方の揺れをそろえる。MathLive のキーボードで { を打つと \left\lbrace … \right\rbrace、集合の中で | を打つと
 * \,\middle\vert\,（\middle{\vert}・\middle| も）になるので、\left\{ … \right\} と \mid に直す。
 * \mid の両側の空白（\,）も消す（点と条件の区切りの判定・括弧の外し方が、空白で崩れないように）
 */
function normalizeSetTokens(toks: Token[]): Token[] {
  const out: Token[] = []
  const bar = (t: Token | undefined) => t === '|' || t === '∣' || t === '│' || t === '\\vert' || t === '\\mid' || t === '\\lvert' || t === '\\rvert'
  // 開いている \left … \right の組（と、\left の無い \{ … \}）。集合の括弧なら set、点と条件の区切りをもう読んだなら sep、
  // その中で開いている裸の括弧 ( [ の深さが paren。
  // MathLive は集合の括弧の中で打った | を全部 \middle\vert に、続けて打った || を \Vert にする（絶対値の | も）。
  // 区切りは最初の 1 本だけで、後の縦線は条件の中の絶対値 |x| の縦線に戻す
  const groups: { set: boolean; sep: boolean; paren: number }[] = []
  const isOpen = (t: Token | undefined) => t === '\\{' || t === '\\lbrace'
  const isClose = (t: Token | undefined) => t === '\\}' || t === '\\rbrace'
  const isNorm = (t: Token | undefined) => t === '\\Vert' || t === '\\|'
  // 点の側のノルム \|v\|・\Vert v\Vert の閉じの位置（次の縦線が、\left の付かないノルムの縦線のとき）。区切りの || なら -1
  const normEnd = (k: number) => {
    const j = toks.findIndex((t, i) => i > k && (isNorm(t) || bar(t) || isClose(t)))
    return j > k + 1 && isNorm(toks[j]) && !['\\left', '\\right'].includes(toks[j - 1]) ? j : -1
  }
  let normUntil = -1
  for (let k = 0; k < toks.length; k++) {
    const t = toks[k]
    const top = groups[groups.length - 1]
    if (t === '\\left') groups.push({ set: isOpen(toks[k + 1]), sep: false, paren: 0 })
    else if (t === '\\right') groups.pop()
    else if (isOpen(t) && toks[k - 1] !== '\\left') groups.push({ set: true, sep: false, paren: 0 })
    else if (isClose(t) && toks[k - 1] !== '\\right' && top?.set) groups.pop()
    else if (top && (t === '(' || t === '[')) top.paren++
    else if (top && (t === ')' || t === ']')) top.paren = Math.max(0, top.paren - 1)
    else if (isNorm(t) && top?.set && !top.sep && top.paren === 0 && k > normUntil && toks[k - 1] !== '\\right' && (normUntil = normEnd(k)) < 0) {
      // {(x,y) || x | < 1} の || は、区切りと絶対値の開きの縦線
      while (isSpaceTok(out[out.length - 1])) out.pop()
      out.push('\\mid', '|')
      top.sep = true
      continue
    }
    // 区間・実数全体の累乗 [0,1]^2・\mathbb{R}^3 は直積 [0,1]×[0,1]（∈ の右・× の隣・積分記号の下の先頭だけ。リストの累乗と取り違えない）
    const power = boxPower(toks, k, out)
    if (power) {
      out.push(...power.toks)
      k = power.next - 1
      continue
    }
    if (t === '\\lbrace') {
      out.push('\\{')
      continue
    }
    if (t === '\\rbrace') {
      out.push('\\}')
      continue
    }
    if (/^\\(?:big|Big|bigg|Bigg)[lrm]?$/.test(t)) {
      const next = toks[k + 1]
      if (t.endsWith('l') && (next === '\\{' || next === '\\lbrace')) out.push('\\left')
      else if (t.endsWith('r') && (next === '\\}' || next === '\\rbrace')) out.push('\\right')
      else if (t.endsWith('m') && bar(next)) {
        out.push('\\mid')
        k++
      }
      continue
    }
    if (t === '\\middle') {
      if (bar(toks[k + 1])) {
        k += 1
      } else if (toks[k + 1] === '{' && bar(toks[k + 2]) && toks[k + 3] === '}') {
        k += 3
      } else {
        continue // そのほかの \middle（\middle/ など）は、区切りの形だけ残す
      }
      while (isSpaceTok(out[out.length - 1])) out.pop()
      // 集合の区切りを読んだ後の縦線は、絶対値の縦線
      out.push(top?.set && top.sep ? '|' : '\\mid')
      if (top) top.sep = true
      while (isSpaceTok(toks[k + 1]) || (toks[k + 1] === '{' && toks[k + 2] === '}')) {
        k += toks[k + 1] === '{' ? 2 : 1
      }
      continue
    }
    if (t === '\\text' && toks[k + 1] === '{') {
      const end = toks.indexOf('}', k + 2)
      const words = end < 0 ? '' : toks.slice(k + 2, end).join('').toLowerCase()
      const phrases: Record<string, Token> = { suchthat: '\\mid', 'ただし': '\\mid', and: '\\land', or: '\\lor', 'かつ': '\\land', 'または': '\\lor' }
      const word = Object.hasOwn(phrases, words) ? phrases[words] : undefined
      if (word) {
        out.push(word)
        k = end
        continue
      }
    }
    if (t === '\\mid') {
      if (top) top.sep = true
      while (isSpaceTok(out[out.length - 1])) out.pop()
      out.push(t)
      while (isSpaceTok(toks[k + 1])) k++
      continue
    }
    out.push(t)
  }
  return out
}

/** toks[k] から始まる「区間^n」「\\mathbb{R}^n」を直積に開いたトークンと、読み終わった位置。当てはまらなければ null */
function boxPower(toks: Token[], k: number, before: Token[]): { toks: Token[]; next: number } | null {
  const prev = before[before.length - 1]
  const atSetPlace = prev === '\\in' || prev === '∈' || prev === '\\times' || prev === '_' || (prev === '{' && before[before.length - 2] === '_')
  if (!atSetPlace) return null
  let box: Token[]
  let j: number
  const realArgLength = toks[k + 1] === 'R' ? 1 :
    (toks[k + 1] === '{' && toks[k + 2] === 'R' && toks[k + 3] === '}' ? 3 : 0)
  if (toks[k] === '\\mathbb' && realArgLength > 0) {
    box = ['\\left', '[', '-', '\\infty', ',', '\\infty', '\\right', ']']
    j = k + 1 + realArgLength
  } else if (toks[k] === '\\left' && (toks[k + 1] === '[' || toks[k + 1] === '\\lbrack' || toks[k + 1] === '(')) {
    let depth = 0
    j = k
    for (; j < toks.length; j++) {
      if (toks[j] === '\\left') depth++
      else if (toks[j] === '\\right' && --depth === 0) break
    }
    if (j >= toks.length) return null
    j += 2
    box = toks.slice(k, j)
    if (!box.includes(',')) return null
  } else if (toks[k] === '[' || toks[k] === '(') {
    let depth = 1
    let comma = false
    j = k + 1
    for (; j < toks.length && depth > 0; j++) {
      const t = toks[j]
      if (t === '\\left' || t === '\\right') {
        depth += t === '\\left' ? 1 : -1
        j++ // 括弧そのものも読み飛ばす
      } else if (t === '(' || t === '[' || t === '{') depth++
      else if (t === ')' || t === ']' || t === '}') depth--
      else if (depth === 1 && t === ',') comma = true
    }
    if (depth !== 0 || !comma || ![')', ']'].includes(toks[j - 1])) return null
    box = toks.slice(k, j)
  } else return null
  if (toks[j] !== '^') return null
  const braced = toks[j + 1] === '{' && toks[j + 3] === '}'
  const n = Number(braced ? toks[j + 2] : toks[j + 1])
  if (!(n === 2 || n === 3)) return null
  const outToks: Token[] = []
  for (let i = 0; i < n; i++) outToks.push(...(i > 0 ? ['\\times'] : []), ...box)
  return { toks: outToks, next: j + (braced ? 4 : 2) }
}

/** 中身の無い集合の括弧 `\\{\\}`・`\\left\\{\\right\\}` は空集合 */
function emptyBraces(toks: Token[]): Token[] {
  const out: Token[] = []
  for (let k = 0; k < toks.length; k++) {
    const sized = toks[k] === '\\left'
    let j = sized ? k + 1 : k
    if (toks[j] === '\\{' || toks[j] === '\\lbrace') {
      do j++
      while (SPACES.has(toks[j]))
      if (sized && toks[j] === '\\right') j++
      if (toks[j] === '\\}' || toks[j] === '\\rbrace') {
        out.push('\\emptyset')
        k = j
        continue
      }
    }
    out.push(toks[k])
  }
  return out
}

/** つなげると、計算エンジンの別の文字の名前になる 2 文字（m と u の積は μ でない） */
const PAIR_NAMES = new Set(['mu', 'nu', 'pi', 'xi'])
/** 積の 2 文字の間に入れる印。文では空白になる（`\,` は関数の引数を切るので、使わない: $\sin mu$ は $\sin(mu)$） */
const APART = '\uE000'

/**
 * `\` の無い 2 文字の並び `mu`・`nu`・`pi`・`xi` は、どちらかがその行の ∀・∃・Σ・Π・∫ の文字なら、2 つの文字の積（$\int_0^vmu\,du$・$\sum_{i=1}^npi$）。
 * 間に印を入れて、計算エンジンの μ・π と分ける。どちらも行の外の文字なら、打ちかけの名前（`2pi`）のまま
 */
function boundPairs(toks: Token[]): Token[] {
  const letter = (t: Token | undefined) => /^[a-zA-Z]$/.test(t ?? '')
  // 2 文字だけの並び（後ろの微分 du は、並びに入れない）
  const pair = (k: number) => {
    if (!PAIR_NAMES.has((toks[k] ?? '') + (toks[k + 1] ?? '')) || (letter(toks[k - 1]) && !['^', '_', '\\mathrm'].includes(toks[k - 2] ?? ''))) return false
    return !letter(toks[k + 2]) || (toks[k + 2] === 'd' && letter(toks[k + 3]) && !letter(toks[k + 4]))
  }
  if (!toks.some((_, k) => pair(k))) return toks
  const bound = new Set<Token>()
  const integral = toks.some((t) => /^\\(?:|i|ii|o)int$/.test(t))
  toks.forEach((t, k) => {
    if (t === '\\forall' || t === '\\exists') {
      for (let j = k + 1; letter(toks[j]) || toks[j] === ',' || toks[j] === '!'; j++) if (letter(toks[j])) bound.add(toks[j])
    } else if ((t === '\\sum' || t === '\\prod') && toks[k + 1] === '_' && toks[k + 2] === '{' && letter(toks[k + 3])) bound.add(toks[k + 3])
    else if (integral && t === 'd') {
      // dx・\\mathrm{d}x
      const at = toks[k + 1] === '}' ? k + 2 : k + 1
      if (letter(toks[at]) && !letter(toks[at + 1])) bound.add(toks[at])
    }
  })
  const open: Token[] = []
  return toks.flatMap((t, k) => {
    if (t === '{') open.push(toks[k - 1] ?? '')
    else if (t === '}') open.pop()
    const named = open.some((o) => o === '_' || /^\\(?:operatorname|mathrm|text|textrm|mathbf|mathit)$/.test(o))
    return pair(k) && !named && (bound.has(t) || bound.has(toks[k + 1])) ? [t, APART] : [t]
  })
}

/**
 * `\` の無い `l` と `n` の並びは、番号の積 $l\cdot n$（$e^{-2\pi i(km+ln)/N}$）。計算エンジンの文では `ln` が対数の名前なので、間に · を入れる。
 * 対数の打ちかけ（後ろに引数がある `ln(x)`・`ln x`）と、立体の名前・添字の中（`\operatorname{ln}`・`a_{ln}`）は、そのまま
 */
function letterProducts(src: Token[]): Token[] {
  const toks = boundPairs(emptyBraces(src))
  if (!toks.some((t, k) => t === 'l' && toks[k + 1] === 'n')) return toks
  const open: Token[] = []
  return toks.flatMap((t, k) => {
    if (t === '{') open.push(toks[k - 1] ?? '')
    else if (t === '}') open.pop()
    const next = toks[k + 2]
    const ends = next === undefined ? open.length > 0 : [')', '\\right', '}', '+', '-', ',', '/'].includes(next)
    const named = open.some((o) => o === '_' || /^\\(?:operatorname|mathrm|text|textrm|mathbf|mathit)$/.test(o))
    // 括弧も波括弧も無い所の `ln` だけは、打ちかけの対数
    const inside = open.length > 0 || toks.slice(0, k).some((o) => o === '(' || o === '[')
    return t === 'l' && toks[k + 1] === 'n' && ends && inside && !named ? [t, '\\cdot'] : [t]
  })
}

function rawTokenize(src: string): Token[] {
  const out: Token[] = []
  let i = 0
  while (i < src.length) {
    const c = src[i]
    if (c === '\\') {
      let j = i + 1
      if (j < src.length && /[a-zA-Z]/.test(src[j])) {
        while (j < src.length && /[a-zA-Z]/.test(src[j])) j++
      } else {
        j++ // \, \; \{ など1文字のコマンド
      }
      // 太字 \bm{F} は \boldsymbol{F} と同じ（bm パッケージの書き方。文書 21 の RD3）
      out.push(src.slice(i, j) === '\\bm' ? '\\boldsymbol' : src.slice(i, j))
      i = j
    } else if (/\s/.test(c)) {
      i++ // LaTeX の空白は意味を持たない
    } else {
      out.push(c)
      i++
    }
  }
  return out
}

/**
 * 波括弧の並びを有限集合 ⦃…⦄ と読む所: ∈・∉ のすぐ後、集合の演算 ∖・∪・∩・△ のすぐ後（A∖\{(1,1)\}。文書 11 の PT5）と、
 * 有限集合の直積の × の後、像・逆像の角括弧のすぐ後（f[\{1, 2\}]・f^{-1}[\{1\}]。要素 1 つでも集合。文書 13 の RL4）、包含の記号 ⊂・⊆ などの後（文書 21 の RD14）
 * （変換した後の文字列の終わり）
 */
const FINITE_SET_PLACE = /(?:[∈∉∖∪∩△⊂⊆⊊⊃⊇⊋⊄⊈⊅⊉]|⦄\s*×|∼\s*U|[A-Za-z]\s*(?:\^\(-1\)\s*)?\[)$/

/** 新しく打った行か（波括弧の並びをいつも集合と読む。文書 26 の D2。[`latexToSetText`] だけが立てる） */
let bracesAreSets = false
/** ⋃・⋂ の頭のすぐ後 */
const GATHERED = /@big(?:cup|cap)\([^()]*\)\s*$/

/** 位相の演算の前置きの後（∂\{1,2\}・int_Y\{2\}。文書 26 の SN22）と、⋃・⋂ の番号の後 */
const TOPOLOGY_PLACE = /(?:∂|@(?:cl|interior|ext)|@(?:rel(?:cl|int|bd|ext)|bigcup|bigcap)\((?:[^()]|\((?:[^()]|\([^()]*\))*\))*\))\(?$/
/** 部分空間の中での演算の名前 */
const RELATIVE: Record<string, string> = { '∂': '@relbd', '@cl': '@relcl', '@interior': '@relint', '@ext': '@relext' }
/** 部分空間の下付きに書いた集合の式か（区間・波括弧・ℝ・単位円周 S^1・集合の演算） */
const isSpaceText = (t: string) => isIntervalText(t) || /^[ℝℤℕℚ]$|^[SD]\^\([1-3]\)$|[⦃∪∩∖△]/.test(t)
/** 集合の集合の行か（文書 26 の SN21。波括弧を、入れ子でも 1 要素でも全部 ⦃…⦄ にする。[`nestsSets`]） */
let setsOfSets = false

const POWER_SET = /^(?:mathcal|mathscr|mathfrak)$/
const opensBrace = (toks: Token[], k: number) => toks[k] === '\\{' || toks[k] === '\\lbrace' || (toks[k] === '\\left' && (toks[k + 1] === '\\{' || toks[k + 1] === '\\lbrace'))
/** `k` から始まる波括弧の並び `\\{…\\}` の、閉じの次の位置（波括弧で始まらなければ undefined） */
function braceEnd(toks: Token[], k: number): number | undefined {
  if (!opensBrace(toks, k)) return undefined
  let depth = 0
  for (let j = toks[k] === '\\left' ? k + 1 : k; j < toks.length; j++) {
    if (toks[j] === '\\{' || toks[j] === '\\lbrace') depth++
    else if ((toks[j] === '\\}' || toks[j] === '\\rbrace') && --depth === 0) return j + 1
  }
  return undefined
}
const isEmptySet = (t: Token | undefined) => t === '\\emptyset' || t === '\\varnothing' || t === '∅'

/**
 * 集合の集合の行か: 冪集合 \mathcal{P}(集合)・∅ を要素に並べた波括弧・頭が部分集合の \{X\subseteq A\mid…\}（どれも前は読めなかった形）と、
 * 新しい行では、波括弧を要素に並べた波括弧 \{\{1,2\},\{3\}\}
 */
function nestsSets(latex: string): boolean {
  if (!/\\(?:mathcal|mathscr|mathfrak|wp)|\\(?:\{|lbrace)/.test(latex)) return false
  let toks: Token[]
  try {
    toks = tokenize(latex).filter((t) => !isSpaceTok(t))
  } catch {
    return false
  }
  for (let k = 0; k < toks.length; k++) {
    const styled = POWER_SET.test(toks[k].slice(1)) ? (toks[k + 1] === '{' && toks[k + 2] === 'P' && toks[k + 3] === '}' ? k + 4 : toks[k + 1] === 'P' ? k + 2 : -1) : toks[k] === '\\wp' ? k + 1 : -1
    if (styled > 0) {
      const at = toks[styled] === '\\left' && toks[styled + 1] === '(' ? styled + 2 : toks[styled] === '(' ? styled + 1 : -1
      // 確率 \mathcal{P}(x) と間違えない: 中が集合の形・大文字の名前で始まるときだけ
      if (at > 0 && (opensBrace(toks, at) || isEmptySet(toks[at]) || /^[A-Z[]$/.test(toks[at] ?? '') || /^\\(?:left|lbrack|math(?:bb|cal|scr|frak)|wp)$/.test(toks[at] ?? ''))) return true
    }
    if (!opensBrace(toks, k)) continue
    // この波括弧の要素の始まり
    let depth = 0
    let start = true
    for (let j = toks[k] === '\\left' ? k + 2 : k + 1; j < toks.length; j++) {
      const t = toks[j]
      if (start && depth === 0) {
        if (isEmptySet(t) && (toks[j + 1] === ',' || toks[j + 1] === '\\}' || toks[j + 1] === '\\rbrace' || toks[j + 1] === '\\right')) return true
        if (bracesAreSets && opensBrace(toks, j)) return true
        if (/^[A-Z]$/.test(t) && toks[j + 1] === '\\subseteq') return true
      }
      if (t === '\\left') {
        depth++
        j++
      } else if (t === '\\right') {
        if (--depth < 0) break
        j++
      } else if (t === '\\{' || t === '\\lbrace' || t === '{' || t === '(' || t === '[') depth++
      else if (t === '\\}' || t === '\\rbrace' || t === '}' || t === ')' || t === ']') {
        if (--depth < 0) break
      } else if (depth === 0 && (t === '\\mid' || t === '|' || t === '\\vert' || t === ':')) break
      start = depth === 0 && t === ','
    }
  }
  return false
}

/** 集合の集合の行の印を付けて変換する */
function convertRow(latex: string): string {
  const inside = inclusionRow(latex)
  if (inside !== null) return inside
  // 同相でない ≇・連結和・貼り合わせ・帰納極限・写像の列（homotopyText.ts）
  const own = homotopyRow(latex, convertRow) ?? unboundedRow(latex, convertRow)
  if (own !== null) return own
  // 数の集合の商の間の写像（numberQuotients.ts）
  latex = projective(latex)
  const divided = quotientMapRow(latex, convertRow) ?? (/\\cong(?![A-Za-z])/.test(latex) ? alikeRow(latex, convertRow) : null)
  if (divided !== null) return divided
  const before = setsOfSets
  setsOfSets = nestsSets(latex) || usesAlgebra(latex) || comparesSets(latex)
  try {
    return (vectorMap(latex) ? spaceRow(latex, convertLatex) : null) ?? convertLatex(spaceNotation(latex))
  } catch (e) {
    // 空間の間の写像と、空間を動く文（文書 37 の LN5）は、ほかの読み方ができなかったときだけ
    let own: string | null = null
    try {
      own = e instanceof LatexError ? (spaceRow(latex, convertLatex) ?? setDeclaration(latex)) : null
    } catch {
      // 初めの誤りの文の方が、何が読めないかを言っている
    }
    if (own === null && e instanceof LatexError) {
      try {
        own = quotientNotation(latex, convertRow)
      } catch {
        // 同じく、初めの誤りの文を出す
      }
    }
    if (own === null) throw e
    return own
  } finally {
    setsOfSets = before
  }
}

/**
 * 集合どうしの等式・包含で、片側が波括弧の並びだけのもの: もう片側が集合の演算 `(A\setminus B)\cup(B\setminus A)=\{1,3\}` か、集合を渡した関数
 * `h(\{1,3\})=\{1\}`（文書 32 の BA6）。保存した行では、`\{1,3\}` が開いた区間 (1,3) と同じ字になって、黙って違う答えになっていた
 */
function comparesSets(latex: string): boolean {
  // 劣微分 \partial f(0)=\{0\}（文書 41 の CG2）
  if (/\\partial\s*(?:_\s*\{?\s*C\s*\}?|_\s*\{\s*(?:\\mathrm|\\operatorname)\s*\{\s*conv\s*\}\s*\}|\^\s*\{?\s*\\circ\s*\}?)?\s*[a-z]\s*(?:\\left\s*)?\(/.test(latex) && /\\(?:\{|lbrace)/.test(latex)) return true
  // 直積の片側の、数を並べた波括弧 \{0\}\times[-1,1]・\mathbb R\times\{0\}（小数部分との積は \{x\}\cdot2 か \{x\}\times2）
  if (/\\(?:\{|lbrace)[\s\d.-]+(?:\\right)?\s*\\(?:\}|rbrace)\s*\\times\s*(?:\\left\s*)?(?:\[|\\\{|\\lbrack|\\lbrace|\\mathbb)/.test(latex) || /(?:\]|\\\}|\\rbrack|\\rbrace|\\mathbb\s*(?:\{\s*[A-Z]\s*\}|[A-Z]))\s*\\times\s*(?:\\left\s*)?\\(?:\{|lbrace)[\s\d.-]+(?:\\right)?\s*\\(?:\}|rbrace)/.test(latex)) return true
  // ∀X\subseteq\{1,2\}（[`subsetsAsMembers`]）
  if (/\\(?:forall|exists)\s*[A-Za-z](?:\s*,\s*[A-Za-z])*\s*\\subseteq\s*(?:\\left\s*)?\\(?:\{|lbrace)/.test(latex)) return true
  // 商 D/{\sim}・K/I と並べた波括弧（\{1,3\}\in D/{\sim}・K/\{1,2\}）
  if (/\\(?:\{|lbrace)/.test(latex) && /\/\s*\{?\s*\\sim(?![A-Za-z])|[A-Z]\s*\/\s*(?:[A-Z]|\\(?:\{|lbrace)\s*(?:\d|\\(?:varnothing|emptyset|\{)))/.test(latex)) return true
  // 条件で決めた集合と並べた集合の等式・包含 \{y\in X\mid y<a\}=\{1,2\}（どちらの向きも）
  if (/\\mid(?:(?!\\\}).)*\\\}\s*(?:=|\\(?:neq?|(?:sub|sup)set[a-z]*)(?![A-Za-z]))\s*(?:\\left\s*)?\\\{/s.test(latex)) return true
  if (/\\\}\s*(?:=|\\(?:neq?|(?:sub|sup)set[a-z]*)(?![A-Za-z]))\s*(?:\\left\s*)?\\\{(?:(?!\\\}).)*\\mid/s.test(latex)) return true
  if (!/\\(?:\{|lbrace)/.test(latex) || !/=|\\(?:ne|sub|sup)/.test(latex) || /\\(?:mid|vert)|\|/.test(latex)) return false
  let toks: Token[]
  try {
    toks = tokenize(latex).filter((t) => !SPACES.has(t))
  } catch {
    return false
  }
  const sides = splitTop(toks, (t) => t === '=' || t === '\\ne' || t === '\\neq' || (SUBSET_COMMANDS.has(t)))
  if (sides.length !== 2) return false
  const whole = (s: Token[]) => braceEnd(s, 0) === s.length && !outsideTokens(s.slice(s[0] === '\\left' ? 2 : 1, s[0] === '\\left' ? -2 : -1)).some((t) => BRACE_CONDITION.has(t))
  const image = (s: Token[]) => /^[A-Za-z]$/.test(s[0] ?? '') && ['(', '\\left'].includes(s[1] ?? '') && (opensBrace(s, s[1] === '(' ? 2 : 3) || isEmptySet(s[s[1] === '(' ? 2 : 3]))
  const terms = (s: Token[]) => splitTop(s, (t) => ['\\cup', '\\cap', '\\setminus', '\\triangle'].includes(t))
  const made = (s: Token[]) => image(s) || terms(s).length > 1
  return (whole(sides[0]) && made(sides[1])) || (whole(sides[1]) && made(sides[0])) || sides.some((s) => terms(s).length > 1 && terms(s).some(image))
}

/** 代数の名前を添字に付ける記号（`\\land_K`・`\\le_K`・`\\models_K`） */
const ALGEBRA_SIGN = /(?:\\(?:cdot|times|star|otimes)|\+)\s*_\s*(?:[A-Z]|\{\s*[A-Z](?:_\{?\w+\}?)?\s*\})(?!\s*C)|\\(?:land|wedge|lor|vee|lnot|neg|Rightarrow|implies|oplus|le|leq|leqslant|ge|geq|geqslant|models|vDash|nvDash|sqcap|sqcup)\s*_/
/** 演算 1 つだけの成分（`\\min`・`\\cap`・`T`・`x\\mapsto…`） */
const OPERATION = /^(?:\\(?:land|wedge|lor|vee|cap|cup|min|max|gcd|oplus|triangle|star|otimes|boxplus|boxtimes|sqcap|sqcup|cdot|times|sim|preceq|succeq|prec|succ|mid|le|ge|leq|geq|approx|equiv|subseteq|subset)|\\operatorname\{\w+\}|[+*<>|-]|[A-Za-z](?:_\{?\w+\}?)?|.*\\(?:long)?mapsto(?![A-Za-z]).*)$/s

/**
 * 代数の行 `K=(\{0,1\},\land,\lor,\lnot,0,1;\{1\})` と、代数の演算を使う行（文書 32 の BA2）か。この行の波括弧は、保存した行でも、
 * 1 要素でも、どれも集合（`(0,1)` や小数部分 `@fracpart(1)` にしない）
 */
function usesAlgebra(latex: string): boolean {
  if (ALGEBRA_SIGN.test(latex) || /\\(?:models|vDash|nvDash)(?![A-Za-z])/.test(latex)) return true
  const m = /^\s*[A-Za-z](?:_\{?\w+\}?)?\s*=\s*(?:\\left\s*)?\((.*?)(?:\\right\s*)?\)\s*$/s.exec(latex)
  if (!m) return false
  const parts = splitTop(tokenize(m[1]), (t) => t === ',' || t === ';').map((c) => joinToks(c.filter((t) => !SPACES.has(t))).trim())
  return parts.length > 1 && /^(?:\\left\s*)?(?:\\\{|\\lbrace|\[|\\mathcal|\\mathscr|[A-Z]|\()/.test(parts[0]) && OPERATION.test(parts[1])
}

/** 集合の包含・所属の記号（新しい行の頭の \{0\}\subseteq A） */
const SET_CLAIM = new Set(['\\trianglelefteq', '\\subseteq', '\\subset', '\\subsetneq', '\\supseteq', '\\supset', '\\supsetneq', '\\nsubseteq', '\\not', '\\in', '\\notin'])

/** 1 要素の集合 \{2\} の右に来てよいもの（行の終わりか、集合の演算・直積） */
const afterSingleSet = (t: Token | undefined) => t === undefined || t === ')' || t === '\\times' || WEAK_SET_OPS.has(t)
/** 集合 1 つだけの前: 行の頭・定義の `A=`・集合の演算・直積の後 */
const BEFORE_SINGLE_SET = /^$|^(?![xyzwrteiuv]=)(?:[A-Za-z](?:_\(?\d+\)?)?|\{\w+\})=$|[∖∪∩△×]$/
/**
 * 1 要素の波括弧が、中に座標の文字があっても集合になる前（文書 42 の D2）: 添字かダッシュの付いた大文字の名前の定義 `A_(n)=`・`A'=`、
 * 逆像 `f^(-1)(`。小文字の数列 a_n=\\{n√2\\} は小数部分のまま
 */
const ALWAYS_SINGLE_SET = /^(?:[A-Z]|\{\w+\})(?:'+|_\([^()=]+\)'*)=$|\w\^\(-1\)\($/
/** 個数の縦棒 |\\{5\\}|。整数の小数部分は 0 なので、整数だけの波括弧は集合 */
const COUNTED_SINGLE_SET = /(?:^|[^A-Za-z@])abs\($/
/** 集合についてだけ言う言葉の文の、主語の後ろ */
const SET_WORDS = /^\s*\\text\s*\{\s*は[^⇒]*?(?:集合|コンパクト|連結|部分群|部分空間|稠密)/
/** 集合の記号で始まる左辺の `=` の後（[0,1]=\{a+1\}・⦃0⦄∪(1,2)=\{0\}。文書 26 の SN12） */
const AFTER_SET_EQUAL = /^(?:[⦃[∅]|[ℝℤℕℚ][∪∩∖△]).*[⦄\])∅ℝℤℕℚ][=≠]$/s
/** 括弧の外の字句 */
function outsideTokens(toks: Token[]): Token[] {
  let depth = 0
  return toks.filter((t) => {
    if (t === '\\{' || t === '\\lbrace' || t === '{' || t === '(' || t === '[' || t === '\\left') depth++
    else if (t === '\\}' || t === '\\rbrace' || t === '}' || t === ')' || t === ']' || t === '\\right') depth--
    else return depth === 0
    return false
  })
}
/** 波括弧の並びを集合にしない前: 関数の名前・引数の途中（\max\{a,b\}・`{hull}(`）。1 つの数の関数（f(\{1,2\})・\sin\{1,2\}・絶対値）は、要素ごとの像 */
const BRACE_ARGUMENT = /[A-Za-z]{2,}\d*\(?$|\}(?:_\w+)?\(?$|[,;[]$/
const EACH_ARGUMENT = /(?:^|[^A-Za-z@])(?:a?(?:rc)?(?:sin|cos|tan|cot|sec|csc)h?|exp|ln|log|sqrt|abs|floor|ceil)\(?$/
/** 利用者が名前を付けた文・関数の引数 `\operatorname{Max}(\{1,2,5\},5)`（文書 31 の LF4）。小文字で始まる名前（`hull`・`conv` など元からある命令）は今までどおり */
const NAMED_ARGUMENT = {
  test(before: string): boolean {
    const m = /(?:\{([\p{L}\d]+)\}|(?:^|[^\p{L}@])(\p{Lu}\p{L}+))\((?:[^()]*,)?$/u.exec(before)
    const name = m?.[1] ?? m?.[2]
    // 直径 diam(\{1,4,9\}) は、集合だけを受ける
    if (name === 'diam') return true
    return name !== undefined && !/^[a-z]/.test(name) && !ENGINE_NAME_SET.has(name)
  },
}
/** 引数の並び `I(⦃1,2⦄,` の途中なら、その括弧までの文（2 つ目からの引数も、1 つ目と同じに読む） */
function argumentHead(before: string): string {
  if (!before.endsWith(',')) return before
  let depth = 0
  for (let k = before.length - 1; k >= 0; k--) {
    if (')]⦄⟧}'.includes(before[k])) depth++
    else if ('([⦃⟦{'.includes(before[k]) && depth-- === 0) return before[k] === '(' && /[\w}]$/.test(before.slice(0, k)) ? before.slice(0, k + 1) : before
  }
  return before
}
/** 大文字 1 つの名前の引数の始まり `M(`・`P_1(` */
const SET_ARGUMENT = /(?:^|[^A-Za-z@{_])[A-Z](?:_\(?\w+\)?)?\($/
const newSetPlace = (text: string) => setPlaceAt(text) || setPlaceAt(argumentHead(text))
const setPlaceAt = (before: string) => TOPOLOGY_PLACE.test(before) || NAMED_ARGUMENT.test(before) || !BRACE_ARGUMENT.test(before) || EACH_ARGUMENT.test(before)
/** 波括弧の中の関係・条件（Desmos の範囲・場合分け）: 集合の並びではない */
/** 分割の名前 Δ・点の重み δ_a の後に来てよいもの（掛かる相手の無い所）。| と ‖ は [`Converter.endsName`] */
const NAME_ENDS = new Set([
  ')', ']', '}', '\\}', '\\rbrace', '\\rbrack', '\\right', ',', ';', ':', '\\colon', '=', '<', '>', '\\lt', '\\gt', '\\le', '\\leq', '\\ge', '\\geq',
  '\\ne', '\\neq', '\\to', '\\rightarrow', '\\longrightarrow', '\\mid', '&', '\\\\', '\\end', '\\coloneqq',
])
const BRACE_CONDITION = new Set(['<', '>', '=', ':', '\\lt', '\\gt', '\\le', '\\ge', '\\leq', '\\geq', '\\leqslant', '\\geqslant', '\\ne', '\\neq', '\\in', '\\colon'])

class Converter {
  private i = 0
  private out = ''
  /** \left なしの | で開いている絶対値の数 */
  private bars = 0
  /** \left なしの ‖ で開いているノルムの数 */
  private norms = 0
  /** 直前にコーシーの主値・有限部分の印 \PV があったか（次の積分を主値にする） */
  private pv: 'pvint' | 'fpint' | null = null
  /** 直前に読んだ関数の名前（\sin・\log_2・\operatorname{sinc}）の次の字句の位置（[`endsBareArgument`]） */
  private bareFrom = -1
  /** 直前の ⋃・⋂ の添字（\bigcup_{r>0}\bigcap_{r<t} の内側で動く文字を決める） */
  private outerIndex: string | undefined
  /** 前の Σ・Π の添字（入れ子の内側の条件 a² + b² = n の a が、外の添字かを見る） */
  private readonly sumIndices = new Set<string>()

  private toks: Token[]

  constructor(toks: Token[]) {
    // 条件の並びの省略形 a ≤ x, y ≤ b（関係の連立・集合・場合分け・Σ の下、どこに書いても同じに読む）
    const listed = toks.length > 4 && toks.includes(',') ? expandListedRanges(toks) : toks
    // 差分・q 解析・分数階・時間尺度の書き方（文書 41 の CG4）
    this.toks = discreteTokens(productTokens(listed))
  }

  run(): string {
    this.seq(null)
    if (this.i < this.toks.length) throw new LatexError(`余分な "${this.toks[this.i]}" があります`)
    return totalMark(this.out.replace(/\s+/g, ' ').trim())
  }

  private peek(): Token | undefined {
    return this.toks[this.i]
  }

  /** 直前に出力したものが「値の終わり」か（| が開きか閉じかの判定に使う） */
  private afterValue(): boolean {
    const t = this.out.trimEnd()
    return /[\w)!.]$/.test(t) || (this.bars > 0 && t.endsWith("'")) || (this.bars > 0 ? /(?:[\]⦄ℝℤℕℚℂ∅ᶜ]|\{[A-Za-z]\w*\})$/.test(t) : bracesAreSets && t.endsWith('⦄')) || t.endsWith('{Delta}') || t.endsWith('_infty}')
  }

  /**
   * 今読んだ間隔 `\,`・`\ ` が、括弧の無い関数の引数を区切っているか: 関数の名前と間隔の間が文字のある積（`\cos a\,v`・`\sin x\,y`・`\sin^2 a_n\,x`）で、
   * 後ろも文字のとき。計算エンジンは cos av・sin xy を cos(av)・sin(xy) と読むが、書き手が間を空けたものは cos(a)·v のまま `*` で分ける。
   * 文字の無い `\sin 2\,t`・`\sin 2\pi\,x` は sin(2t)・sin(2πx)、微分の `\sin x\,dx` はそのまま
   */
  private endsBareArgument(): boolean {
    if (this.bareFrom < 0) return false
    let next = this.i
    while (SPACES.has(this.toks[next] ?? '') || this.toks[next] === '~') next++
    if (!isBareLetter(this.toks, next)) return false
    const run = bareRun(this.toks, this.bareFrom)
    return run.end === this.i - 1 && run.letters > 0
  }

  /** end のトークン（'}' や '\right'）が来るまで変換する */
  private seq(end: Token | null) {
    while (this.i < this.toks.length) {
      const t = this.toks[this.i]
      if (t === end) return
      if (t === '}' || t === '\\right') return
      this.i++
      this.token(t)
    }
    if (end !== null) throw new LatexError('括弧が閉じていません')
  }

  /** 範囲を書かない \min_{a,b}・\inf_{a,b}・\min_{a}: どの文字も実数全体を動く（\inf_{R} は順序の関係の名前なので、1 文字は \min・\max だけ） */
  private freeExtreme(name: string): boolean {
    if (this.peek() !== '_') return false
    const save = this.i
    this.i++
    const names = this.rawTokens().filter((t) => !SPACES.has(t)).join('').split(',')
    if (names.every((v) => /^[a-z](?:_\d|_\{\d+\})?$/.test(v)) && new Set(names).size === names.length && (names.length > 1 || name === 'min' || name === 'max')) {
      for (const v of names) this.out += ` @${name}(${v.replace(/[{}]/g, '')}∈ℝ) `
      return true
    }
    this.i = save
    return false
  }

  /** 引数1つ分（{…} か 1 トークン）を変換した文字列を返す */
  private arg(): string {
    const saved = this.out
    this.out = ''
    const t = this.toks[this.i++]
    if (t === undefined) throw new LatexError('式が途中で終わっています')
    if (t === '{') {
      this.seq('}')
      this.i++ // '}'
    } else if (t === '\\delta') {
      // B_\delta(0,0) の \delta は、後ろに括弧が続いても文字（デルタ関数 \delta(0,0) ではない）
      this.out += ' {delta} '
    } else {
      this.token(t)
    }
    const r = this.out
    this.out = saved
    return r.trim()
  }

  /**
   * Σ・Π・⋃・⋂ の下付き（`_` は読んだ後）を変換する。素数と \substack の書き方（文書 19 の EL14）は、今の条件の書き方に写してから
   * 同じ道で変換する（[`indexConditionTokens`]）
   */
  private indexSubscript(): string {
    const start = this.i
    const raw = this.rawTokens()
    const end = this.i
    const toks = indexConditionTokens(raw)
    this.i = start
    if (toks !== null) this.toks = [...this.toks.slice(0, start), '{', ...toks, '}', ...this.toks.slice(end)]
    return this.arg()
  }

  /**
   * 順序の下付き `_{\preceq}`・`_{R}`（関係の記号・比較・1 文字の名前。文書 13 の PO0）を読む。下付きが無ければ null。
   * 関係でない下付きは誤り（\sup_{t\in[a,b]} は呼ぶ前に分ける）
   */
  private orderRelation(what: string): string | null {
    if (this.peek() !== '_') return null
    const save = this.i
    this.i++
    const sub = this.rawTokens()
    const rel = classRelation(sub)
    if (rel === null) {
      this.i = save
      throw new LatexError(`${what} の下付きには、順序の関係の記号（\preceq など）か名前を書いてください`)
    }
    return rel
  }

  /**
   * 順序の演算の引数（文書 13 の PO0）: 括弧 1 組 `(S)`・`\left(S\right)`・`\left\{…\right\}`、か名前 1 つ（`S`・`S_1`）。
   * 波括弧の並び `\{1,2,3\}` は有限集合 ⦃1,2,3⦄。読めなければ null（何も読まない）
   */
  private orderArgument(): string | null {
    while (SPACES.has(this.toks[this.i] ?? '')) this.i++
    // 縦線のある内包表記はそのまま変換、縦線の無い並び \{1,2,3\} は有限集合 ⦃1,2,3⦄
    const braceSet = (inner: Token[]) => {
      const text = new Converter(['\\{', ...inner, '\\}']).run()
      return /^\(.*\)$/s.test(text) ? `⦃${text.slice(1, -1)}⦄` : text
    }
    const brace = braceSpan(this.toks, this.i)
    if (brace) {
      this.i = brace.next
      return braceSet(brace.inner)
    }
    // 区間 \sup[0,1)・\sup(0,1)、数の集合 \sup\mathbb{Z}、\min\operatorname{ub}(S)（文書 33 の TS1）
    const whole = (next: number) => {
      const text = new Converter(this.toks.slice(this.i, next)).run().trim()
      this.i = next
      return text
    }
    const square = bracketSpan(this.toks, this.i, ['['])
    if (square) return whole(square.next)
    if (this.toks[this.i] === '\\mathbb') return whole(this.i + (this.toks[this.i + 1] === '{' ? 4 : 2))
    const bounds = boundsSpan(this.toks, this.i)
    if (bounds) return whole(bounds)
    const paren = bracketSpan(this.toks, this.i, ['('])
    if (paren) {
      let depth = 0
      const commas = paren.inner.filter((x) => (depth += '([{'.includes(x) ? 1 : ')]}'.includes(x) ? -1 : 0) === 0 && x === ',')
      if (commas.length === 1) return whole(paren.next)
      this.i = paren.next
      const b = braceSpan(paren.inner, 0)
      if (b && b.next === paren.inner.length) return braceSet(b.inner)
      return new Converter(paren.inner).run()
    }
    const t = this.toks[this.i]
    if (t !== undefined && /^[A-Za-z]$/.test(t)) {
      let j = this.i + 1
      if (this.toks[j] === '_') {
        j++
        if (this.toks[j] === '{') {
          let depth = 1
          for (j++; j < this.toks.length && depth > 0; j++) {
            if (this.toks[j] === '{') depth++
            else if (this.toks[j] === '}') depth--
          }
        } else j++
      }
      const text = new Converter(this.toks.slice(this.i, j)).run()
      this.i = j
      return text
    }
    return null
  }

  /**
   * 上と下に端を書いた \max_{k=1}^{n} は、\sum_{k=1}^{n} と同じく整数の k を動く: @max(k∈ℤ∩[1,n])（\max_{1\le k\le n} と同じ形）。
   * その形でなければ何も読まない
   */
  private countedExtreme(name: string): boolean {
    const { sub, sup, k } = limitsAt(this.toks, this.i - 1)
    const text = (toks: Token[]) => new Converter(toks).run().trim()
    const head = sub?.filter((t) => !isSpaceTok(t) && t.trim() !== '')
    if (!head || !sup || sup.length === 0 || !/^[A-Za-z]$/.test(head[0] ?? '') || head[1] !== '=' || head.length < 3 || topCommas(head.join('')).length > 1) return false
    const [lo, hi] = [text(head.slice(2)), text(sup)]
    this.i = k
    this.out += ` @${name}(${head[0]}∈ℤ∩${lo === '-∞' ? '(' : '['}${lo},${hi}${/^\+?∞$/.test(hi) ? ')' : ']'}) `
    return true
  }

  /**
   * 条件を下付きにした \sup_{\lVert v\rVert=1}・\max_{0\le t\le2}・\max_{x^2+y^2=1}（文書 33 の TI4）。∈ だけ・順序の記号・名前だけの
   * 下付きなら null（何も読まない）。1 つの名前を数で挟んだ範囲は、区間を書いたときと同じ形（@max(t,0,2)・@sup(t∈(0,∞))。番号の文字
   * i〜n は整数）、ほかは、動く名前を並べた @sup(v; 条件)
   */
  private conditionExtreme(name: string): string | null {
    if (this.peek() !== '_') return null
    const save = this.i
    this.i++
    const sub = this.rawTokens().filter((x) => !SPACES.has(x) && x !== '~')
    const relation = (t: Token) => t === '=' || COMPARISONS[t] !== undefined
    const clauses = splitTop(sub, (t) => t === ',' || t === '\\land' || t === '\\wedge').filter((c) => c.length > 0)
    // 分割の幅 \max_{1\le k\le n}\Delta x_k は、今までの道
    if (name === 'max' && this.toks[this.skipSpaces()] === '\\Delta') {
      this.i = save
      return null
    }
    // \min_{(a,b)\in\mathbb R^2} は、組の成分を動かす（文書 33 の TI10）
    const flat = sub.filter((t) => t !== '\\left' && t !== '\\right')
    const tuple = flat.slice(0, flat.indexOf('\\in') + 1).join('').match(/^\(([A-Za-z](?:,[A-Za-z])+)\)\\in$/)
    if (tuple && new Set(tuple[1].split(',')).size === tuple[1].split(',').length) return ` @${name}(${tuple[1]}; ${new Converter(sub).run().trim()}) `
    // v\in\mathbb R^2 のような直積の点を動かすものも、ここで受ける
    const plane = clauses.length === 1 && /^[A-Za-z]$/.test(sub[0]) && sub[1] === '\\in' && new Converter(sub).run().includes('×')
    if (!plane && !clauses.some((c) => splitTop(c, relation).length > 1)) {
      this.i = save
      return null
    }
    const names = new Set<string>()
    for (const c of clauses) for (const n of subjectNames(c, relation)) names.add(n)
    // 座標があれば、動くのは座標だけ（ax + by = 1 の a・b はスライダー）
    const coords = [...names].filter((n) => ['x', 'y', 'z'].includes(n))
    const moving = coords.length > 0 ? coords : [...names]
    // 角度の文字を数で挟んだ範囲 0\le\theta\le2\pi（θ・φ は極座標の名前なので、動く名前の並びには入らない）
    const sides = clauses.length === 1 ? splitTop(clauses[0], relation) : []
    if (moving.length === 0 && sides.length === 3 && sides[1].length === 1 && /^\\(?:theta|phi)$/.test(sides[1][0])) moving.push(new Converter(sides[1]).run().trim())
    if (moving.length === 0) throw new LatexError(`\\${name} の下の条件に、動かす文字がありません（\\${name}_{0\\le t\\le1} のように書いてください）`)
    const range = clauses.length === 1 && moving.length === 1 ? comparedInterval(clauses[0], relation, moving[0]) : null
    if (range === null) return ` @${name}(${moving.join(',')}; ${new Converter(sub).run().trim()}) `
    const [open, lo, hi, close] = range
    const v = moving[0]
    const text = `${open}${lo},${hi}${close}`
    if (/^[i-nN]$/.test(v)) return ` @${name}(${v}∈ℤ∩${text}) `
    if (open === '[' && close === ']') return ` @${name === 'sup' ? 'max' : name === 'inf' ? 'min' : name}(${v},${lo},${hi}) `
    return ` @${name}(${v}∈${text}) `
  }

  /**
   * \sup S・\inf S・\max S・\min S（集合の上限など。文書 13 の PO0）なら @supof(S) などの文字。当てはまらなければ null（何も読まない）。
   * \sup・\inf は下付きが無いか順序の関係のとき、\max・\min は下付きが無く、引数が名前 1 つ（括弧の中も名前 1 つ）のとき
   */
  private orderValue(name: string): string | null {
    const save = this.i
    const op = name === 'sup' ? 'supof' : name === 'inf' ? 'infof' : name === 'max' ? 'maxof' : 'minof'
    let rel: string | null = null
    if (this.peek() === '_') {
      if (name === 'max' || name === 'min') return null
      // \sup_{t\in[a,b]} は添字つきの最大（今のまま）
      this.i++
      const sub = this.rawTokens()
      this.i = save
      if (sub.includes('\\in')) return null
      rel = this.orderRelation(`\\${name}`)
    }
    if (name === 'max' || name === 'min') {
      // 名前 1 つか、括弧の中が名前 1 つのときだけ（\max(a,b) は 2 つの数の大きいほう）
      let k = this.i
      while (SPACES.has(this.toks[k] ?? '')) k++
      const paren = bracketSpan(this.toks, k, ['('])
      const inner = paren ? paren.inner.filter((x) => !SPACES.has(x)) : null
      // 上界の集合の最小 \min\operatorname{ub}(S)（文書 33 の TS1）
      const bounds = boundsSpan(this.toks, k) !== null || (inner !== null && boundsSpan(inner, 0) === inner.length)
      const single = (ts: Token[]) => ts.length >= 1 && /^[A-Za-z]$/.test(ts[0]) && (ts.length === 1 || (ts[1] === '_' && (ts.length === 3 || (ts[2] === '{' && ts[ts.length - 1] === '}' && !ts.includes(',')))))
      if (!bounds && inner !== null && !single(inner)) return null
      if (!bounds && inner === null && !(this.toks[k] !== undefined && /^[A-Za-z]$/.test(this.toks[k]))) return null
    }
    const arg = this.orderArgument()
    if (arg === null) {
      this.i = save
      if (name === 'sup' || name === 'inf') throw new LatexError(`\\${name} の後には、\\${name} S のように集合の名前を書いてください（範囲の上の最大なら \\${name}_{t\\in[0,1]} の形）`)
      return null
    }
    return ` @${op}(${arg}${rel === null ? '' : `,${rel}`}) `
  }

  /**
   * {…} の中身を変換せずに文字列として返す（\operatorname{nCr} など）。
   * lettersOnly なら、中の命令（\mathrm など）と {} を除いた文字だけを返す
   */
  private rawGroup(lettersOnly = false): string {
    const keep = (t: string) => !lettersOnly || !(t.startsWith('\\') || t === '{' || t === '}')
    if (this.toks[this.i] !== '{') {
      const t = this.toks[this.i++] ?? ''
      return keep(t) ? t : ''
    }
    this.i++
    let depth = 1
    let s = ''
    while (this.i < this.toks.length) {
      const t = this.toks[this.i++]
      if (t === '{') depth++
      if (t === '}' && --depth === 0) break
      if (keep(t)) s += t
    }
    return s
  }

  /** 太字・矢印の中身がギリシャ文字 1 つ（\boldsymbol\omega・\vec{\omega}）なら、その名前（読み終えた所まで進む）。ほかは null（動かない） */
  private greekGroup(): string | null {
    const braced = this.peek() === '{'
    const at = this.i + (braced ? 1 : 0)
    if (!VECTOR_GREEK.test(this.toks[at] ?? '') || (braced && this.toks[at + 1] !== '}')) return null
    this.i = at + (braced ? 2 : 1)
    return this.toks[at]!.slice(1).replace(/^var(?=theta|phi|rho|epsilon|sigma)/, '')
  }

  /** 太字の中に書いた時間の導関数 \mathbf{\dot r}・\vec{\ddot r} の点の数（\dot{\mathbf r} と同じ。点を落とすと、別の式になる） */
  private insideDots(): number {
    if (this.peek() !== '{') return 0
    return ['\\dot', '\\ddot', '\\dddot'].indexOf(this.toks[this.i + 1] ?? '') + 1
  }

  /**
   * 番号の付いた・ギリシャ文字の時間の導関数 \dot x_i・\dot{x}_i・\dot{x_i}・\ddot\theta_{i+1} の名前（`x_(i)`。印 ' は名前の後ろに付けるので、
   * 添字を先に読む）。`start` は \dot の引数の始まり。英字 1 つだけ・読めない中身なら null（読む所は動かさない）
   */
  private dotted(start: number): string | null {
    const group = (k: number): number => {
      if (this.toks[k] !== '{') return k + 1
      let depth = 0
      for (; k < this.toks.length; k++) {
        if (this.toks[k] === '{') depth++
        else if (this.toks[k] === '}' && --depth === 0) return k + 1
      }
      return -1
    }
    let end = group(start)
    if (end < 0) return null
    const inside = this.toks[start] === '{' ? this.toks.slice(start + 1, end - 1) : this.toks.slice(start, end)
    const toks = inside.filter((t) => !SPACES.has(t))
    let after = end
    while (SPACES.has(this.toks[after] ?? '')) after++
    if (!toks.includes('_') && this.toks[after] === '_') {
      const stop = group(after + 1)
      if (stop < 0) return null
      toks.push(...this.toks.slice(after, stop))
      end = stop
    }
    if (toks.length === 0 || (toks.length === 1 && /^[A-Za-z]$/.test(toks[0])) || !/^(?:[A-Za-z]|\\[A-Za-z]+)$/.test(toks[0])) return null
    if (toks.length > 1 && toks[1] !== '_') return null
    const text = new Converter(toks).run().trim()
    if (!/^(?:[A-Za-z]|\{\w+\}|theta|phi|rho|sigma|tau|mu|nu|psi)(?:_(?:\d+|\([^()]*\)))?$/.test(text)) return null
    this.i = end
    return ` ${text}`
  }

  /**
   * \mathcal{L} の直後の [f]・\{f\}・\left[f\right]（前に ^{-1} があれば逆変換）を @laplace(t)(f)・@ilaplace(s)(F) にする。
   * 括弧が続かなければ null（何も読まない）
   */
  private laplace(): string | null {
    let k = this.i
    let inverse = false
    const tk = (n: number) => this.toks[k + n]
    if (tk(0) === '^' && tk(1) === '{' && tk(2) === '-' && tk(3) === '1' && tk(4) === '}') {
      inverse = true
      k += 5
    } else if (tk(0) === '^' && tk(1) === '-' && tk(2) === '1') {
      inverse = true
      k += 3
    }
    while (SPACES.has(this.toks[k])) k++
    const left = this.toks[k] === '\\left'
    if (left) k++
    if (!LAPLACE_OPEN.has(this.toks[k] ?? '')) return null
    let depth = 0
    let end = -1
    for (let j = k + 1; j < this.toks.length; j++) {
      const t = this.toks[j]
      const opens = left ? t === '\\left' : LAPLACE_OPEN.has(t)
      const closes = left ? t === '\\right' : LAPLACE_CLOSE.has(t)
      if (opens) depth++
      else if (closes && depth-- === 0) {
        end = j
        break
      }
    }
    if (end < 0) throw new LatexError('括弧が閉じていません')
    const inner = new Converter(this.toks.slice(k + 1, end)).run()
    if (!inner) throw new LatexError(inverse ? '逆ラプラス変換の括弧の中に式を書いてください' : 'ラプラス変換の括弧の中に式を書いてください')
    this.i = end + (left ? 2 : 1)
    const transform = inverse ? `@ilaplace(s)(${inner})` : `@laplace(t)(${inner})`
    // 後ろの丸括弧 \mathcal{L}\{f\}(s) は「s での値」（文書 21 の RD11）。変換の答えは x の関数なので、x にその値を入れる（掛け算にしない）
    let p = this.i
    while (SPACES.has(this.toks[p])) p++
    const sized = this.toks[p] === '\\left'
    if (this.toks[p + (sized ? 1 : 0)] === '(') {
      const open = p + (sized ? 1 : 0)
      let depth = 0
      let close = -1
      for (let j = open + 1; j < this.toks.length; j++) {
        const t = this.toks[j]
        if (sized ? t === '\\left' : t === '(') depth++
        else if ((sized ? t === '\\right' : t === ')') && depth-- === 0) {
          close = j
          break
        }
      }
      if (close < 0) throw new LatexError('括弧が閉じていません')
      const at = new Converter(this.toks.slice(open + 1, close)).run()
      if (at.trim()) {
        this.i = close + (sized ? 2 : 1)
        return ` @at(${transform},x,${at}) `
      }
    }
    return ` ${transform} `
  }

  /** surface の括弧の中の辺の文字の並び（a・b^{-1}・b'）を、文字コード（逆向きは負）にする */
  private surfaceWord(): number[] {
    const usage = 'surface の中は aba^{-1}b^{-1} のような、辺の文字（逆向きは ^{-1}）の並びで書いてください'
    const skip = () => {
      while (['\\,', '\\ ', '\\;', '\\:', '\\!', '~', ' '].includes(this.toks[this.i] ?? '')) this.i++
    }
    skip()
    if (this.toks[this.i] === '\\left') this.i++
    if (this.toks[this.i] !== '(') throw new LatexError(usage)
    this.i++
    const out: number[] = []
    for (;;) {
      skip()
      const t = this.toks[this.i]
      if (t === undefined) throw new LatexError('括弧が閉じていません')
      if (t === '\\right' || t === ')') {
        this.i += t === '\\right' ? 2 : 1
        break
      }
      if (!/^[A-Za-z]$/.test(t)) throw new LatexError(usage)
      this.i++
      let inverse = false
      const k = this.i
      const tk = (n: number) => this.toks[k + n]
      if (tk(0) === '^' && tk(1) === '{' && tk(2) === '-' && tk(3) === '1' && tk(4) === '}') {
        inverse = true
        this.i += 5
      } else if (tk(0) === '^' && tk(1) === '-' && tk(2) === '1') {
        inverse = true
        this.i += 3
      } else if (tk(0) === "'" || (tk(0) === '^' && tk(1) === '{' && tk(2) === '\\prime' && tk(3) === '}')) {
        inverse = true
        this.i += tk(0) === "'" ? 1 : 4
      }
      out.push(inverse ? -t.charCodeAt(0) : t.charCodeAt(0))
    }
    if (out.length === 0) throw new LatexError(usage)
    return out
  }

  /**
   * 数の集合の略記（2026-12-08 の AB2a）: `\mathbb R_{>0}`・`\mathbb R^+`・`\mathbb Z_{\ge0}`・`\mathbb N_0`・`\mathbb Z^2`。
   * 実数は区間 (0, ∞)、整数・有理数は区間との共通部分 (ℤ∩[0, ∞))、累乗 2・3 は直積。当てはまらなければ何も読まずに null
   */
  private restrictedSet(c: string, set: string): string | null {
    const start = this.i
    const script = this.peek()
    if (script !== '_' && script !== '^') return null
    this.i++
    let sub: Token[]
    try {
      sub = this.rawTokens().filter((t) => !SPACES.has(t))
    } catch {
      this.i = start
      return null
    }
    const real = c === 'R'
    const range = (open: string, lo: string, hi: string, close: string) => (real ? `${open}${lo},${hi}${close}` : `(${set}∩${open}${lo},${hi}${close})`)
    if (script === '_') {
      // ℕ₀（0 から始まる自然数。ℕ は 1 からなので、整数と [0, ∞) の共通部分）
      if (c === 'N' && sub.length === 1 && sub[0] === '0') return '(ℤ∩[0,∞))'
      // ℝ_+・ℤ_+ は、上付きの ℝ⁺ と同じ正の数
      if (c !== 'C' && sub.length === 1 && sub[0] === '+') return range('(', '0', '∞', ')')
      if (c !== 'C' && sub.length === 1 && sub[0] === '-') return range('(', '-∞', '0', ')')
      const rel = SYMBOLS[sub[0]?.slice(1) ?? ''] ?? sub[0]
      const rest = sub.length > 1 && c !== 'C' ? new Converter(sub.slice(1)).run() : ''
      if (rest !== '' && ['<', '>', '<=', '>='].includes(rel)) {
        if (rel === '>') return range('(', rest, '∞', ')')
        if (rel === '>=') return range('[', rest, '∞', ')')
        if (rel === '<') return range('(', '-∞', rest, ')')
        return range('(', '-∞', rest, ']')
      }
    } else if (c !== 'C') {
      // ℝ⁺・ℤ⁺（正の数）・ℝ⁻（負の数）
      if (sub.length === 1 && sub[0] === '+') return range('(', '0', '∞', ')')
      if (sub.length === 1 && sub[0] === '-') return range('(', '-∞', '0', ')')
      // ℤ²・ℕ³（実数・区間の累乗は normalizeSetTokens の boxPower）
      // 係数の付いた 2ℤ² は 2(ℤ×ℤ)（2ℤ×ℤ と区別する。文書 27 の NQ5）
      if (!real && sub.length === 1 && (sub[0] === '2' || sub[0] === '3')) {
        const power = Array(Number(sub[0])).fill(set).join('×')
        return /[\p{L}\d)}]$/u.test(this.out.trimEnd()) ? `(${power})` : power
      }
    }
    this.i = start
    return null
  }

  /**
   * 文字の前の添字（this.i は _ か ^。2026-12-08 の AB2a）: 日本式の組合せ・順列・重複組合せ {}_n\mathrm{C}_r → nCr(n,r)・
   * {}_nP_r → nPr(n,r)・{}_nH_r → nCr(n+r−1,r)、転置 {}^t\!A → (A)^(T)。当てはまらなければ null（読んだ位置は呼ぶ側が戻す）
   */
  private prescript(): string | null {
    const script = this.toks[this.i++]
    const skip = () => {
      while (SPACES.has(this.peek() ?? '')) this.i++
    }
    let pre: string
    try {
      pre = this.arg().trim()
    } catch {
      return null
    }
    skip()
    if (script === '_') {
      let letter = this.toks[this.i++]
      if (['\\mathrm', '\\text', '\\textrm', '\\operatorname', '\\mathit'].includes(letter ?? '')) letter = this.rawGroup(true)
      if (letter === 'F') return this.hypergeometric(pre)
      if (letter !== 'C' && letter !== 'P' && letter !== 'H') return null
      if (this.peek() !== '_') return null
      this.i++
      let r: string
      try {
        r = this.arg().trim()
      } catch {
        return null
      }
      if (pre === '' || r === '') throw new LatexError(`{}_n\\mathrm{${letter}}_r の n と r を書いてください`)
      if (letter === 'C') return ` nCr(${pre},${r}) `
      if (letter === 'P') return ` nPr(${pre},${r}) `
      return ` nCr((${pre})+(${r})-1,${r}) `
    }
    if (!/^[tT⊤⊺]$/.test(pre)) return null
    // 括弧の式の転置 {}^t(AB)
    const group = bracketSpan(this.toks, this.i, ['('])
    if (group) {
      this.i = group.next
      return ` (${new Converter(group.inner).run().trim()})^(T) `
    }
    const saved = this.out
    this.out = ''
    try {
      const t = this.toks[this.i++]
      if (t === undefined) throw new LatexError('')
      this.token(t)
    } catch {
      this.out = saved
      return null
    }
    const operand = this.out.trim()
    this.out = saved
    return operand === '' ? null : ` (${operand})^(T) `
  }

  /**
   * 超幾何関数 {}_pF_q(a, b; c; x) → hyp2F1(a,b,c,x)（文書 21 の RD2。p・q は計算エンジンの表にある 0F1・1F1・2F1 だけ）。
   * prescript が F まで読んだ後に呼ぶ。括弧の中は「上の引数 p 個 ; 下の引数 q 個 ; 変数」。形が合わなければ null（今の誤りのまま）
   */
  private hypergeometric(p: string): string | null {
    if (this.peek() !== '_') return null
    this.i++
    let q: string
    try {
      q = this.arg().trim()
    } catch {
      return null
    }
    if (!['0F1', '1F1', '2F1'].includes(`${p}F${q}`)) return null
    while (SPACES.has(this.peek() ?? '')) this.i++
    const paren = bracketSpan(this.toks, this.i, ['('])
    if (!paren) return null
    const groups = splitTop(paren.inner, (t) => t === ';')
    if (groups.length !== 3) throw new LatexError(`{}_${p}F_${q}(…) の括弧の中は、上の引数 ; 下の引数 ; 変数 の 3 つに ; で区切ってください`)
    const parts = (ts: Token[]) => (ts.every((t) => SPACES.has(t)) ? [] : splitTop(ts, (t) => t === ',').map((g) => new Converter(g).run().trim()))
    const [upper, lower, x] = groups.map(parts)
    if (upper.length !== Number(p) || lower.length !== Number(q) || x.length !== 1 || [...upper, ...lower, ...x].some((s) => s === '')) {
      throw new LatexError(`{}_${p}F_${q} の引数は、上に ${p} 個・下に ${q} 個・変数 1 個です`)
    }
    this.i = paren.next
    return ` hyp${p}F${q}(${[...upper, ...lower, ...x].join(',')}) `
  }

  /** 直前の ')' でくくった中（いちばん外の深さ）に、集合の演算 ∪∩∖△ があるか */
  private closesSet(): boolean {
    const s = this.out.trimEnd()
    if (!s.endsWith(')')) return false
    let depth = 0
    for (let k = s.length - 1; k >= 0; k--) {
      if (s[k] === ')') depth++
      else if (s[k] === '(' && --depth === 0) return false
      else if (depth === 1 && /[∪∩∖△]/.test(s[k])) return true
    }
    return false
  }

  private superscript(): string {
    // 度・内部: x^{\circ} → x^(°)（底が数なら x·π/180、集合なら内部 A°。計算エンジンが底で読み分ける。文書 11 の BD3）
    if (this.peek() === '\\circ' || (this.peek() === '{' && this.toks[this.i + 1] === '\\circ' && this.toks[this.i + 2] === '}')) {
      this.i += this.peek() === '{' ? 3 : 1
      return '^(°)'
    }
    const exp = this.arg()
    // 共役・補集合・転置・導関数の上付き記号
    if (exp === '*' || exp === '∗' || exp.trim() === '⊛') return '^(∗)'
    if (exp === '∁') return 'ᶜ'
    if (exp === '⊤' || exp === '⊺' || exp.trim() === '{sf_T}') return '^(T)'
    // 逆の転置 A^{-\mathsf T}（文書 37 の LN1）
    if (/^\s*-\s*(?:⊤|⊺|\{sf_T\})\s*$/.test(exp)) return '^(-T)'
    const primes = exp.replace(/\s+/g, '')
    if (/^'+$/.test(primes)) return primes
    // 入力欄は y'^2 を、プライムと指数を 1 つにまとめて y^{\prime2} と書き直す
    const both = /^\s*('[\s']*)([^\s'].*)$/s.exec(exp)
    return both === null ? `^(${exp})` : `${both[1].replace(/\s+/g, '')}^(${both[2].trim()})`
  }

  /**
   * 方向微分 D_{向き}（D の直後の _ を見る）。向きが太字・矢印の名前 {vec_u} か組 (1, 2) でなければ何もせず false（数列の項 D_n）。
   * 直後が「1 文字の名前 + 括弧の引数 2〜3 個」（f\left(1,2\right)）なら、関数の点での値 @at(@ddir(U) f, x, 1, y, 2)（f'(2) と同じ読み方。
   * \frac{\partial f}{\partial x}(1,2) が関数 × 組になる落とし穴を繰り返さない）。それ以外は @ddir(U) を前に置き、直後の項に掛ける（d/dx と同じ）
   */
  private directional(): boolean {
    const start = this.i
    this.i++ // '_'
    let dir: string
    try {
      dir = this.arg().replace(/\s+/g, '')
    } catch {
      this.i = start
      return false
    }
    if (!/^\{vec_[A-Za-z]\}$/.test(dir) && !isTupleText(dir)) {
      this.i = start
      return false
    }
    let k = this.i
    while (SPACES.has(this.toks[k] ?? '') || this.toks[k] === '~') k++
    const name = this.toks[k]
    if (name !== undefined && /^[A-Za-z]$/.test(name)) {
      const args = bracketSpan(this.toks, k + 1, ['('])
      const parts = args ? splitTop(args.inner, (t) => t === ',') : []
      if (args && (parts.length === 2 || parts.length === 3) && parts.every((p) => p.length > 0)) {
        const point = parts.map((p, j) => `${'xyz'[j]},${new Converter(p).run()}`).join(',')
        this.out += ` @at(@ddir(${dir}) ${name},${point}) `
        this.i = args.next
        return true
      }
    }
    this.out += ` @ddir(${dir}) `
    return true
  }

  /** 今の位置（空白は飛ばす）に、引数の括弧 (…) があるか */
  private argumentsFollow(): boolean {
    let k = this.i
    while (SPACES.has(this.toks[k] ?? '') || this.toks[k] === '~') k++
    return bracketSpan(this.toks, k, ['(']) !== null
  }

  /**
   * 関数の名前を分子に書いた微分の、点での値 \frac{df}{dx}(3)・\frac{\partial f}{\partial u}(1,2) → @argat(@diff(u) f,1,2)・@at(@diff(x) f(x),x,3)（#389。前は f(3) を微分して 0 だった）。
   * 分子が座標の文字（dy/dx）・後ろに括弧が無いときは何も読まずに null
   */
  private derivativeAt(a: string, b: string): string | null {
    const name = /^(?:d|∂)(?:\^\(\d+\))?([A-Za-z]\w*)$/.exec(a.replace(/\s+/g, ''))?.[1]
    // 向きのベクトルで割る形 ∂f/∂**v** は、方向微分（v が決めたベクトルなら。計算エンジンの derivatives/direction.rs）
    const along = /^∂(\{vec_[A-Za-z]\})$/.exec(b.replace(/\s+/g, ''))?.[1]
    if (name && along && a.replace(/\s+/g, '').startsWith('∂')) return ` @diff(${along}) ${name} `
    const of = [...b.replace(/\s+/g, '').matchAll(/(?:d|∂)([A-Za-z]\w*?)(?:\^\(\d+\))?(?=d|∂|$)/g)].map((m) => m[1])
    if (!name || of.length === 0 || /^[eidxyzt]$/.test(name)) return null
    let k = this.i
    while (SPACES.has(this.toks[k] ?? '') || this.toks[k] === '~') k++
    const args = bracketSpan(this.toks, k, ['('])
    const parts = args ? splitTop(args.inner, (t) => t === ',') : []
    if (!args || parts.length === 0 || parts.length > 3 || parts.some((p) => p.length === 0)) return null
    const d = derivative(a, b)
    if (d === null) return null
    this.i = args.next
    if (parts.length === 1) return ` @at(${d.trim().replace(new RegExp(`${name}$`), '')}${name}(${of[0]}),${of[0]},${new Converter(parts[0]).run()}) `
    // どの引数かは、f の行の引数の名前で計算エンジンが決める（core/src/derivatives/named.rs）
    return ` @argat(${d.trim()},${parts.map((p) => new Converter(p).run().trim()).join(',')}) `
  }

  /**
   * 測度の密度 \frac{d\nu}{d\mu} → @rnd(nu,mu)、点での値 \frac{d\nu}{d\mu}(2) → @rnd(nu,mu,2)（文書 41 の CG1）。分子と分母がどちらも測度の名前になる文字か、
   * それを足した括弧のときだけ。測度でない μ・ν なら、計算エンジンが今までの微分に戻す
   */
  private measureDensity(a: string, b: string): string | null {
    const name = String.raw`(?:mu|nu|\{(?:lambda|mu_\w+|nu_\w+|delta)\}|[PQ])(?:_\w+|_\(\w+\))?`
    const of = (t: string) => {
      const s = t.trim().replace(/^d\s*/, '')
      if (s === t.trim()) return null
      return new RegExp(`^${name}$`).test(s) || (/^\(.*\)$/s.test(s) && /(?:^|[^\w])(?:mu|nu|\{lambda\}|\{delta\})/.test(s)) ? s : null
    }
    const [nu, mu] = [of(a), of(b)]
    if (nu === null || mu === null) return null
    const args = bracketSpan(this.toks, this.skipSpaces(), ['('])
    const parts = args ? splitTop(args.inner, (t) => t === ',') : []
    if (!args || parts.length !== 1 || parts[0].length === 0) return ` @rnd(${nu},${mu}) `
    this.i = args.next
    return ` @rnd(${nu},${mu},${new Converter(parts[0]).run().trim()}) `
  }

  /** ハウスドルフ測度 \mathcal H^1(C)・\mathcal H^0(A)・\mathcal H^2(D)・\mathcal H^3(K) → {length}(C)・{count}(A)・{area}(D)・{volume}(K)（文書 41 の CG1）。括弧が続かなければ null */
  private hausdorff(): string | null {
    const { sub, sup, k } = limitsAt(this.toks, this.i - 1)
    const digit = sup?.filter((t) => !SPACES.has(t)) ?? []
    const word = digit.length === 1 && !sub ? ({ 0: 'count', 1: 'length', 2: 'area', 3: 'volume' } as Record<string, string>)[digit[0]] : undefined
    const args = word ? bracketSpan(this.toks, this.skipSpaces(k), ['(']) : null
    if (!word || !args) return null
    this.i = args.next
    return ` {${word}}(${setText(args.inner)}) `
  }

  /**
   * 引数の番号の偏微分 D_k f → @pdiff(k) f、D_k f(a, b) → @at(@pdiff(k) f,x,a,y,b)（文書 21 の RD4。点の書き方は方向微分 D_u f と同じ）。
   * k は 1〜3 の数字 1 つ、名前は文字 1 つ（e・i・d を除く）。ほかは何も読まずに false（D_n・D_{u} は数列の項のまま）。
   * 名前 D_k を利用者が定義していれば、計算エンジンが書いたとおりの掛け算にする（2.2）
   */
  private argumentPartial(): boolean {
    const { sub, sup, k: after } = limitsAt(this.toks, this.i - 1)
    if (sup) return false
    const digit = sub?.filter((t) => !SPACES.has(t)) ?? []
    if (digit.length !== 1 || !/^[1-3]$/.test(digit[0])) return false
    let k = after
    while (SPACES.has(this.toks[k] ?? '') || this.toks[k] === '~') k++
    const name = this.toks[k]
    if (name === undefined || !/^[A-Za-z]$/.test(name) || 'eid'.includes(name)) return false
    // D_1D_2=0・D_2D_2^{\mathsf T}: 後ろに関数の無い D_k の並びは、行列の名前どうしの積
    if (name === 'D' && this.toks[k + 1] === '_') {
      let next = k
      while (this.toks[next] === 'D' && this.toks[next + 1] === '_') {
        next = limitsAt(this.toks, next).k
        while (SPACES.has(this.toks[next] ?? '')) next++
      }
      if (!/^[A-Za-z(]$/.test(this.toks[next] ?? '')) return false
    }
    const args = bracketSpan(this.toks, k + 1, ['('])
    const parts = args ? splitTop(args.inner, (t) => t === ',') : []
    if (args && parts.length >= 1 && parts.length <= 3 && parts.every((p) => p.length > 0)) {
      const point = parts.map((p, j) => `${'xyz'[j]},${new Converter(p).run()}`).join(',')
      this.out += ` @at(@pdiff(${digit[0]}) ${name},${point}) `
      this.i = args.next
      return true
    }
    this.out += ` @pdiff(${digit[0]}) ${name} `
    this.i = k + 1
    return true
  }

  /** 演算・関係の記号か 0・1 に付いた添字（`_` の後を見ている）。付けたら true */
  private algebraIndex(): boolean {
    if (/(?:^|[^\w.)\]}])[01]\s*$/.test(this.out)) {
      // 0_K・1_K は、大文字 1 つの名前だけ（1_A(x) は指示関数の書き方なので、そのまま）
      const save = this.i
      const raw = this.rawTokens().filter((t) => !SPACES.has(t))
      if (raw.length === 1 && /^[A-Z]$/.test(raw[0]) && this.peek() !== '(' && this.peek() !== '\\left') {
        this.out = `${this.out.trimEnd()}_(${raw[0]})`
        return true
      }
      this.i = save
      return false
    }
    if (!/(?:[∧∨¬⇒⇐⇔⊕⊓⊔⋆⊞⊠⊨⊭∘=<>◇]|@dalembert)\s*$/.test(this.out) && !this.structureIndex()) return false
    const before = this.out.trimEnd().replace(/\s*@dalembert$/, '□')
    const sub = this.arg().trim()
    if (sub === '') throw new LatexError('記号の添字には、代数の名前を書いてください（例: x ∧_K y）')
    this.out = `${before}_(${sub})`
    return true
  }

  /** 構造の名前の添字 a +_G b・a \cdot_R b・a \times_G b（文書 31 の LF6）か。大文字の名前だけ（1+_5C_2・1+_{n}C_r は組合せ） */
  private structureIndex(): boolean {
    if (!/[+*×⊗]\s*$/.test(this.out)) return false
    let k = this.i
    while (SPACES.has(this.toks[k] ?? '')) k++
    const rest = this.toks.slice(k).join('')
    return /^(?:[A-Z]|\{\s*[A-Z](?:_\{?\w+\}?)?\s*\})(?!\s*[CPH](?:_|\{))/.test(rest)
  }

  /** 値 \llbracket φ\rrbracket_K（文書 32 の BA2）→ `[\![φ]\!]_K` と同じ `@class([φ],K)` */
  private doubleBracket() {
    let depth = 1
    let k = this.i
    for (; k < this.toks.length; k++) {
      if (this.toks[k] === '\\llbracket') depth++
      else if (this.toks[k] === '\\rrbracket' && --depth === 0) break
    }
    if (k >= this.toks.length) throw new LatexError('⟦ が閉じていません（⟧ を書いてください）')
    const body = new Converter(this.toks.slice(this.i, k)).run().trim()
    this.i = k + 1
    if (this.peek() !== '_') throw new LatexError('⟦φ⟧ には、どの代数で読むかを ⟦φ⟧_K のように書いてください')
    this.i++
    this.out += ` @class([${body}],${this.arg().trim()}) `
  }

  /** 見出しつきの演算表（文書 32 の BA2）→ `@optable(列の見出し;行の見出し,値,…;…)`。左上の欄は記号なので使わない。
   *  名前の無い表だけの行で、左上が決めた演算の記号 ⋆・∘ などなら、その演算の表 `⋆=@optable(…)`（文書 43 の OP3） */
  private operationTable(rows: string[][]) {
    const cell = (c: string | undefined) => (c ?? '').trim()
    const [head, ...body] = rows.filter((r) => r.some((c) => cell(c) !== ''))
    if (!head || head.length < 2 || body.length === 0) throw new LatexError('演算表は、1 行目と 1 列目に見出しを書いてください')
    const lines = body.map((r) => head.map((_, k) => cell(r[k])).join(','))
    const corner = cell(head[0])
    if (this.out.trim() === '' && this.i >= this.toks.length && /^[⋆⊞⊠⋄⊖⊗⊓⊔•⊛⊕⊙∘⊘](?:_\(\w+\))?$/.test(corner)) this.out = `${corner}=`
    this.out += ` @optable(${[head.slice(1).map(cell).join(','), ...lines].join(';')}) `
  }

  /** [F]_a^b・\left[F\right]_{x=a}^{x=b} → @evaldiff(F,a,b[,x]) */
  private evaluationBracket(scalable: boolean): boolean {
    const start = this.i
    let depth = 1
    for (let k = start; k < this.toks.length; k++) {
      const t = this.toks[k]
      if (t === '\\left' || t === '\\right') {
        depth += t === '\\left' ? 1 : -1
        if (depth > 0) {
          k++ // \left / \right の直後の括弧は二重に数えない
          continue
        }
        if (!scalable || ![']', '\\rbrack'].includes(this.toks[k + 1])) return false
      } else if (!scalable) {
        if (['{', '(', '[', '\\lbrack'].includes(t)) depth++
        else if (['}', ')', ']', '\\rbrack'].includes(t)) depth--
        if (depth > 0) continue
        if (t !== ']' && t !== '\\rbrack') return false
      } else {
        continue
      }

      let end = k + Number(scalable)
      while (SPACES.has(this.toks[end + 1])) end++
      const { sub, sup, k: next } = limitsAt(this.toks, end)
      if (!sub) return false
      // 成分で決めた行列 [a_{ij}]_{i,j=1}^{n}・[a_{ij}]_{1\le i,j\le n}（文書 35 の DT1）
      const ranges = entryRanges(sub, sup) ?? (sup ? null : sizedRanges(this.toks.slice(start, k), sub))
      if (ranges) {
        this.out += ` @matrixof(${ranges})(${entryText(this.toks.slice(start, k))}) `
        this.i = next
        return true
      }
      // 同値類 [a]_{\sim}・\left[a\right]_{R}（下付きが関係の記号・1 文字の名前で、上付きが無い。文書 13 の QT0）
      const rel = !sup?.length ? classRelation(sub) : null
      if (rel) {
        const body = new Converter(this.toks.slice(start, k)).run().trim()
        if (!body) throw new LatexError('同値類の角括弧の中に点を書いてください（例: [a]_{\\sim}）')
        this.out += ` @class(${body},${rel}) `
        this.i = next
        return true
      }
      // 2 次変分 [W]_1・[W,B]_2（文書 41 の CG5。[W]_T は上の同値類と同じ文になる。何かは計算エンジンが決める）
      const inside = this.toks.slice(start, k).filter((t) => !SPACES.has(t)).join('')
      if (!sup?.length && /^[A-Z](,[A-Z])?$/.test(inside) && /^[0-9.]+$/.test(sub.join(''))) {
        this.out += ` @class(${inside},${sub.join('')}) `
        this.i = next
        return true
      }
      // 下だけの \left[F\right]_{x=a}・[F]_{x=a} は、点での値 \left.F\right|_{x=a} と同じ（文書 21 の RD7）
      if (!sup?.length && sub.length && splitTop(sub, (token) => token === '=').length === 2) {
        const body = new Converter(this.toks.slice(start, k)).run().trim()
        if (!body) throw new LatexError('角括弧の中に評価する式を書いてください')
        // \frac{d}{dt}[F]_{t=1} は、微分してから t = 1（先に値を入れると、微分はいつも 0）
        const before = /^(.*?)((?:@diff\([^()]*\)\s*)+)$/s.exec(this.out)
        this.out = before ? `${before[1]} @at(${before[2].trim()} (${body}),${pointPairs(sub)}) ` : `${this.out} @at(${body},${pointPairs(sub)}) `
        this.i = next
        return true
      }
      if (!sup?.length || !sub.length) throw new LatexError('評価の角括弧に下端と上端を付けてください（例: [x^2]_0^1）')
      const body = new Converter(this.toks.slice(start, k)).run()
      if (!body) throw new LatexError('角括弧の中に評価する式を書いてください')
      this.out += evaluationText(body, sub, sup)
      this.i = next
      return true
    }
    return false
  }

  /**
   * q-ポッホハマー記号 (a;q)_n・\left(a;q\right)_{n}・(q;q)_\infty → @qpoch(a,q,n)（文書 19 の EL16・D27）。
   * 計算エンジンが Π_{j=0}^{n-1}(1 − a q^j) に書き直し、読み方の文を出す。括弧の中が「a ; q」の 2 つで、閉じ括弧の後ろに添字だけが付くときだけ
   * （条件の区切り・行列の行の区切り・連分数の [a_0; a_1] の `;` は今のまま。ほかの形は今の誤りのまま）。
   * `start` は開き括弧の次の位置。使ったら位置を進めて true
   */
  private qPochhammer(start: number): boolean {
    let depth = 1
    let k = start
    for (; k < this.toks.length; k++) {
      const t = this.toks[k]
      if (t === '\\left' || t === '\\right') {
        depth += t === '\\left' ? 1 : -1
        if (depth === 0) break
        k++
      } else if (t === '(' || t === '[' || t === '{' || t === '\\{' || t === '\\begin') depth++
      else if (t === ')' || t === ']' || t === '}' || t === '\\}' || t === '\\end') {
        depth--
        if (depth === 0) break
      }
    }
    if (depth !== 0) return false
    // 閉じは ')' か \right ')'
    const closeAt = this.toks[k] === '\\right' ? k + 1 : k
    if (this.toks[closeAt] !== ')') return false
    const parts = splitTop(this.toks.slice(start, k), (t) => t === ';')
    if (this.toks[closeAt + 1] !== '_') return false
    if (parts.length === 1) return this.fallingFactorial(start, k, closeAt)
    if (parts.length !== 2 || parts.some((p) => p.every((t) => SPACES.has(t)))) return false
    const { sub, sup, k: next } = limitsAt(this.toks, closeAt)
    if (!sub || sup || !sub.length) return false
    const [a, q, n] = [parts[0], parts[1], sub].map((p) => new Converter(p).run().trim())
    if (!a || !q || !n) return false
    this.out += ` @qpoch(${a},${q},${n}) `
    this.i = next
    return true
  }

  /** 行列の後ろの添字（`_` の次の位置から）の、行と列の書き方（[`matrixIndex`]）。使わなければ、位置を戻して null */
  private matrixPlace(plain: boolean): string | null {
    const save = this.i
    const place = matrixIndex(splitTop(this.rawTokens(), (t) => t === ','), (p) => new Converter(p).run(), plain)
    if (!place) this.i = save
    return place
  }

  /**
   * 下降階乗 (n)_r・\left(x\right)_{3} → @falling(n,r)（文書 21 の RD4・D15）。計算エンジンが pochhammer(n − r + 1, r) にして読み方の行を出す。
   * 括弧の中が 1 つの式（深さ 0 のカンマ・関係の記号が無い）で、閉じ括弧の後ろに添字だけが付き、添字が式（数・名前・n+1 など）のときだけ。
   * 正の部分 (x)_+・数列の (a_n)_{n=1}^∞・(a_n)_{n\in\mathbb N}・(q)_∞ は今のまま。`start` は開き括弧の次、`end` は閉じ括弧（か \right）の位置
   */
  private fallingFactorial(start: number, end: number, closeAt: number): boolean {
    const inner = this.toks.slice(start, end)
    if (inner.every((t) => SPACES.has(t))) return false
    // 成分で決めた行列 (x_i^{j-1})_{1\le i,j\le n}・(a_{ij})_{i,j=1}^{n}（文書 35 の DT1）
    const limits = limitsAt(this.toks, closeAt)
    const ranges = limits.sub && (entryRanges(limits.sub, limits.sup) ?? (limits.sup ? null : sizedRanges(inner, limits.sub)))
    if (ranges) {
      this.out += ` @matrixof(${ranges})(${entryText(inner)}) `
      this.i = limits.k
      return true
    }
    // 番号で並べた組 (x_{i+1}-x_i)_{i=1}^{n-1}・(x_i)_{1\le i\le n} → @tupleof(i,1,n-1)(…)。終わりの無い (a_n)_{n=1}^{\infty} は数列
    const run = limits.sub && tupleRange(limits.sub, limits.sup)
    if (run) {
      this.out += ` @tupleof(${run})(${entryText(inner)}) `
      this.i = limits.k
      return true
    }
    const rel = (t: Token) => [',', '=', '<', '>', '\\in', '\\le', '\\leq', '\\ge', '\\geq', '\\ne', '\\neq', '\\mid', '|', ':'].includes(t)
    if (splitTop(inner, rel).length !== 1) return false
    // 丸括弧で囲んだ n 進法の数 (1011)_2・(0.101)_2・(1F)_{16}
    const radix = bracketedRadix(inner, limits.sup ? null : limits.sub)
    if (radix) {
      this.out += `(${radix})`
      this.i = limits.k
      return true
    }
    // 行列の式の成分・部分 (AB)_{1,2}・(A)_{:,2}（文書 37 の LN1）
    const before = this.i
    this.i = closeAt + 2
    const place = this.matrixPlace(true)
    if (place) {
      this.out += ` @submat(${new Converter(inner).run().trim()},${place}) `
      return true
    }
    this.i = before
    const { sub, sup, k: next } = limitsAt(this.toks, closeAt)
    if (!sub || sup || !sub.length || splitTop(sub, rel).length !== 1) return false
    // 点での形式 (F^*(dx\wedge dy))_{(a,b)}・(x\,dx+y\,dy)_p（文書 39 の WF1）
    const operated = inner.some((t) => t === '\\star' || t === '\\lrcorner' || t === '\\flat') || inner.some((t, k) => t === '^' && (inner[k + 1] === '*' || inner[k + 1] === '{' && inner[k + 2] === '*' && inner[k + 3] === '}')) || (inner.includes('\\mathcal') && inner.some((t) => FORM_LETTERS.has(t)))
    if (operated || inner.some((_, k) => differentialAt(inner, k) !== null)) {
      this.out += `(${new Converter(inner).run().trim()})_(${new Converter(sub).run().trim()})`
      this.i = next
      return true
    }
    const [n, r] = [inner, sub].map((p) => new Converter(p).run().trim())
    // (q)_\infty は q-ポッホハマーの略記（文書 19 の EL16。今の誤りのまま）
    if (!n || !r || /^[+\-−*]$/.test(r) || r.includes('∞')) return false
    // \operatorname{adj}(L)_{ii} は、L の成分でなく、余因子行列の成分
    const named = /\{(?:adj|cof)\}\s*$/.exec(this.out)
    if (named) {
      this.out = `${this.out.slice(0, named.index)} @falling(${named[0].trim()} (${n}),${r}) `
      this.i = next
      return true
    }
    this.out += ` @falling(${n},${r}) `
    this.i = next
    return true
  }

  /**
   * 添字の付いた名前（文書 21 の RD3。`_` は読んだ後）。名前にしたら true、ほかは何も読まずに false。
   * - ギリシャ文字 + 数字 `\omega_0`・`\varphi_1` → `{omega}_0`・`{phi}_1`（計算エンジンの字句が 1 つの名前 omega0・phi1 にする。a_1 → a1 と同じ）
   * - 名前 + 大文字 1 字・ギリシャ文字の添字 `k_B`・`\omega_\varepsilon` → 1 つの名前 `{k_B}`・`{omega_varepsilon}`
   * - 一覧の行で決めた、座標の字の添字つきの名前 `\\sigma_x`・`v_x` → `{sigma_x}`・`{v_x}`（namedSubscripts.ts）
   * 文字 1 つ + 数字（a_1）・小文字の添字（数列の項 a_n・行列の成分）・文字 1 つ + 括弧の続く添字（特殊関数 J_\nu(x)。RD2）は、今までどおり
   */
  private subscriptName(): boolean {
    const g = / \{(\w+)\} *$/.exec(this.out) ?? / (theta|phi|rho|sigma|tau|mu|nu|psi) $/.exec(this.out)
    const greek = g && /^[A-Za-z]+$/.test(g[1]) ? g : null
    const latin = greek ? null : /(?:^|[^A-Za-z{\\])([A-Za-z])$/.exec(this.out)
    if (!greek && !latin) return false
    const save = this.i
    const raw = this.rawTokens()
    const letters = NAMED_SUBSCRIPTS.size > 0 ? (coordinateLetters(raw) ?? wordLetters(raw)) : null
    const own = letters !== null && NAMED_SUBSCRIPTS.has(`${(greek ?? latin)![1]} ${letters}`)
    const word = own ? null : wordSubscript(raw)
    const sub = own ? { kind: 'name' as const, text: letters } : word !== null ? { kind: 'name' as const, text: word } : nameSubscript(raw)
    let k = this.i
    while (SPACES.has(this.toks[k] ?? '')) k++
    const call = this.toks[k] === '(' || this.toks[k] === '\\left'
    // 挿入 i_X(dx\wedge dy)（文書 39 の WF4）だけは、括弧が続いても名前 {i_X}
    if (word !== null) {
      // \tau_{\max} は、後ろに何も掛かっていないときだけ（\lambda_{\max}(A) は固有値）。\sigma_x・\tau_{xy} は応力・ひずみの文字だけ
      // （関数 σ(x,y) の行があれば、計算エンジンが偏微分に戻す）。ほかの文字の座標の添字は、偏微分か番号
      const next = this.toks[k]
      const alone = next === undefined || /^(?:[=+\-*/<>,;)\]}^&]|\\(?:le|ge|leq|geq|ne|approx|cdot|times|right|\\|[,;! ])|\\q?quad)$/.test(next)
      const axis = greek !== null && !call && ['sigma', 'tau', 'varepsilon', 'epsilon', 'gamma'].includes(greek[1])
      if (!(/^m/.test(word) ? alone : axis)) {
        this.i = save
        return false
      }
    }
    if (!sub || (latin && (sub.kind === 'digits' || (call && latin[1] !== 'i' && !own)))) {
      this.i = save
      return false
    }
    if (greek) {
      this.out = this.out.slice(0, greek.index) + (sub.kind === 'digits' ? ` {${greek[1]}}_${sub.text}` : ` {${greek[1]}_${sub.text}} `)
    } else if (latin) {
      this.out = `${this.out.slice(0, -1)} {${latin[1]}_${sub.text}} `
    }
    this.skipDefinitionArgs()
    return true
  }

  /** 実射影空間 `\mathbb{RP}^2`・`\mathbb{R}P^2`: 球面の向かい合う点を同じ点にした商 $S^2/(x\sim-x)$ */
  private projectiveSpace(c: string): boolean {
    let k = this.i
    while (SPACES.has(this.toks[k] ?? '')) k++
    if (c === 'R' && this.toks[k] === 'P') k++
    else if (c !== 'RP') return false
    const n = this.toks[k] !== '^' ? '' : this.toks[k + 1] === '{' && this.toks[k + 3] === '}' ? this.toks[k + 2] : this.toks[k + 1]
    if (!/^(?:[1-9]|[a-z])$/.test(n ?? '')) return false
    this.i = k + (this.toks[k + 1] === '{' ? 4 : 2)
    // 次元が文字の \mathbb{RP}^n は、公式の行（core/src/homotopy/families.rs）が読む名前で
    this.out += /^[a-z]$/.test(n!) ? `ℝP^(${n})` : `S^(${n})/(x∼-x)`
    return true
  }

  /**
   * 確率 `P(X\le1)`・`\Pr(X\le1,Y\le1)`（文書 25 の FV0。名前は読んだ後）→ `@prob(@cases(1,X<=1;0))`（関係は引数にできないので、条件の指示関数にして渡す）。
   * 条件のカンマは「かつ」、`\mid` の後ろは条件つき確率の条件（2 つ目の引数）。`any` でなければ、括弧の中が乱数の条件（[`isEvent`]）のときだけ
   */
  private probability(any: boolean): boolean {
    let k = this.i
    while (SPACES.has(this.toks[k] ?? '')) k++
    const paren = bracketSpan(this.toks, k, ['('])
    if (!paren) return false
    const sides = splitTop(paren.inner, (t) => t === '\\mid')
    if (!any && !isEvent(sides[0])) return false
    this.i = paren.next
    const args = sides.map((side) => {
      const parts = splitTop(side, (t) => t === ',').map((p) => new Converter(p).run().trim())
      const cond = parts.length === 1 ? parts[0] : parts.map((p) => `(${p})`).join('∧')
      return topTokens(side).some(isRelationTok) ? `@cases(1,${cond};0)` : cond
    })
    this.out += ` @prob(${args.join(',')}) `
    return true
  }

  /**
   * 縦棒 1 本で書いた条件 `E[X|X>0]`・`P(X>0|Y>0)`・`\operatorname{Var}(X|Y)` の縦棒を、`\mid` と同じに読む（位置 k から括弧。文書 36 の RG1）。
   * 絶対値は縦棒が 2 本なので、いちばん外に 1 本だけのときに限る
   */
  private conditionBar(k: number): void {
    const open = this.skipSpaces(k)
    const span = bracketSpan(this.toks, open)
    if (!span) return
    const bar = (t: Token) => t === '|' || t === '\\vert'
    const sides = splitTop(span.inner, bar)
    if (sides.length !== 2 || sides.some((s) => s.every((t) => SPACES.has(t)))) return
    const start = open + (this.toks[open] === '\\left' ? 2 : 1)
    this.toks[start + sides[0].length] = '\\mid'
  }

  /** 条件つきの密度・分布関数 `f_{Y|X}(y|x)`・`F_{X|X>1}(x)` の、添字と括弧の縦棒 1 本を `\mid` と同じに読む（f・F・p は読んだ後） */
  private densityBars(): void {
    const at = this.skipSpaces()
    if (this.toks[at] !== '_' || this.toks[at + 1] !== '{') return
    const sub = bracketSpan(this.toks, at + 1, ['{'])
    const bar = (t: Token) => t === '|' || t === '\\vert'
    if (!sub || !/^[A-Z]/.test(sub.inner.join('').trim()) || splitTop(sub.inner, (t) => bar(t) || t === '\\mid').length !== 2) return
    const k = sub.inner.findIndex(bar)
    if (k >= 0) this.toks[at + 2 + k] = '\\mid'
    this.conditionBar(sub.next)
  }

  // ---- 分割と測度（文書 28 の RL0）。どの文にするかの表は docs/plan-integration-theory.md の記録「RL0」----

  /** 次の、空白でない字句の位置 */
  private skipSpaces(k = this.i): number {
    while (SPACES.has(this.toks[k] ?? '') || this.toks[k] === '~') k++
    return k
  }

  /** 位置 k の字句が、掛かる相手の無い所（括弧・式・項の終わり、関係の記号）か。| と ‖ は、開いているものを閉じるときだけ */
  private endsName(k: number): boolean {
    const t = this.toks[this.skipSpaces(k)]
    if (t === '|' || t === '\\vert' || t === '\\rvert') return this.bars > 0
    if (t === '\\|' || t === '\\Vert' || t === '\\rVert') return this.norms > 0
    return t === undefined || NAME_ENDS.has(t)
  }

  /**
   * 分割の名前 `\Delta`・`\Delta_1`・`\Delta_n`（`\Delta` は読んだ後）→ `{Delta}`・`{Delta}_1`・`{Delta}_(n)`。後ろに掛かる相手があれば
   * 何も読まずに false（ラプラシアン `\Delta u`・差分 `\Delta_x f`・幅 `\Delta x_k` は今までの `@lap`・`@fdiff`。幅は計算エンジンが分割の点かを見る）。
   * 相手の無い所の `\Delta` は、今までどの式でも誤りだった。Δ を決める行が無ければ、計算エンジンが誤りにする
   */
  private partitionName(): boolean {
    let k = this.i
    let sub = ''
    if (this.toks[k] === '_') {
      const save = this.i
      this.i++
      const raw = this.rawTokens().filter((t) => !SPACES.has(t))
      k = this.i
      this.i = save
      const text = raw.join('')
      if (/^\d+$/.test(text)) sub = `_${text}`
      else if (/^[A-Za-z]$/.test(text)) sub = `_(${text})`
      else return false
    }
    // 分割の直積 \Delta_1\times\Delta_2 の × の前も、名前（文書 28 の RL9。前は誤り）
    if (!this.endsName(k) && this.toks[this.skipSpaces(k)] !== '\\times') return false
    this.i = k
    this.out += sub === '' ? ' {Delta} ' : ` {Delta}${sub} `
    return true
  }

  /**
   * 点 a の重み `\delta_a`・`\delta_{1/n}`・`\delta_{(0,1)}`（`\delta` は読んだ後）→ `@pointmass(a)`。
   * 後ろに掛かる相手のある `\delta_x f`（中心差分）・2 文字の添字 `\delta_{ij}`・名前の添字 `\delta_1`・`\delta_\varepsilon` は、何も読まずに false
   */
  private pointMass(): boolean {
    if (this.peek() !== '_') return false
    const save = this.i
    this.i++
    const raw = this.rawTokens().filter((t) => !SPACES.has(t))
    const next = this.i
    this.i = save
    if (raw.length === 0 || nameSubscript(raw)) return false
    // 番号と数の \delta_{k0}・\delta_{0n} は、クロネッカーの δ
    if (raw.length === 2 && ((/^[i-n]$/.test(raw[0]) && /^\d$/.test(raw[1])) || (/^\d$/.test(raw[0]) && /^[i-n]$/.test(raw[1])))) {
      this.out += ` @cdiff(${raw[0]}*${raw[1]}) `
      this.i = next
      return true
    }
    // かっこの外の「,」は 2 つの番号のクロネッカー \delta_{i+1,j}・\delta_{i+j,n+1}（平面の点の重みは \delta_{(0,1)}）
    let depth = 0
    for (const t of raw) {
      if (/^(?:[([{]|\\\{)$/.test(t)) depth++
      else if (/^(?:[)\]}]|\\\})$/.test(t)) depth--
      else if (t === ',' && depth === 0) {
        // 1 つ目が文字だけなら、差分 \delta_{x,h} と同じ道（読み分けは計算エンジン）
        if (/^[A-Za-z]$/.test(raw[0]) && raw[1] === ',') return false
        this.out += ` @cdiff(${new Converter(raw).run()}) `
        this.i = next
        return true
      }
    }
    const after = this.skipSpaces(next)
    const letter = raw.length === 1 && /^[a-z]$/.test(raw[0])
    // 幅の付いた差分 \delta_{x,h}・クロネッカーの \delta_{ij}
    if (!letter && /^[A-Za-z]$/.test(raw[0]) && raw.every((t, k) => /^[A-Za-z]$/.test(t) || k > 0) && (raw[1] === ',' || raw.every((t) => /^[A-Za-z]$/.test(t)))) return false
    const paren = bracketSpan(this.toks, after, ['('])
    const applied = paren !== null && lineSetText(paren.inner, false) !== null
    if (letter && !applied && !this.endsName(after) && this.toks[after] !== '+' && this.toks[after] !== '-') return false
    this.out += ` @pointmass(${new Converter(raw).run()}) `
    this.i = next
    return true
  }

  /** 縦棒と下付き `\mu|_A`（`|` は読んだ後）→ 直前の名前の制限 `@restrict(mu,A)`。直前が名前でない・下付きに = があれば false */
  private restriction(): boolean {
    const m = /(?:^|[^\w}])((?:\{\w+\}|[A-Za-z]|mu|nu)(?:_(?:\d+|\(\w+\)))?)\s*$/.exec(this.out)
    if (!m) return false
    const save = this.i
    this.i++
    const sub = this.rawTokens()
    if (sub.includes('=')) {
      this.i = save
      return false
    }
    this.out = `${this.out.slice(0, m.index + m[0].indexOf(m[1]))} @restrict(${m[1]},${setText(sub)}) `
    return true
  }

  /** 閉じたノルム `‖f‖` の文。下付き `_p`・`_{L^p}`・`_{L^p(\mu)}`・`_{L^2([0,1])}` があれば `@lpnorm(f,p)`・`@lpnorm(f,p,{mu})`・`@lpnormon(f,p,集合)` */
  private normText(inner: string): string {
    if (this.peek() !== '_') return ` @norm(${inner}) `
    this.i++
    const sub = this.rawTokens().filter((t) => !SPACES.has(t))
    if (sub[0] !== 'L') return ` @lpnorm(${inner},${new Converter(sub).run()}) `
    const { p, set, measure } = this.lebesgueSpace(sub)
    return set !== null ? ` @lpnormon(${inner},${p},${set}) ` : ` @lpnorm(${inner},${p}${measure === null ? '' : `,${measure}`}) `
  }

  /** 下付きの L^p・L^p(\mu)・L^2([0,1])（`sub` は L から）の、p の文と、集合か測度の文 */
  private lebesgueSpace(sub: Token[]): { p: string; set: string | null; measure: string | null } {
    const { sup, k } = limitsAt(sub, 0)
    if (!sup) throw new LatexError('ノルムの下付きは、L^p・L^p(\\mu) か p の形で書いてください')
    const p = new Converter(sup).run()
    const over = bracketSpan(sub, k, ['('])
    // 丸括弧を省いた L^2[0,1]
    const range = over ? null : bracketSpan(sub, k, ['['])
    if (range && range.next >= sub.length) return { p, set: lineSetText(sub.slice(k), false), measure: null }
    if (!over) return { p, set: null, measure: null }
    // 2 つ組だけの L^2(0,1) は、測度ではなく開いた区間
    const pair = splitTop(over.inner, (t) => t === ',')
    if (pair.length === 2) return { p, set: `(${pair.map((t) => new Converter(t).run()).join(',')})`, measure: null }
    // 平面の L^2([0,1]×[0,1]) は、区間の直積
    const set = lineSetText(over.inner, false) ?? (over.inner.includes('\\times') && over.inner.includes('[') ? setText(over.inner) : null)
    return { p, set, measure: set === null ? new Converter(over.inner).run() : null }
  }

  /** 番号で並べた波括弧 `\{x_k\}_{k=0}^{n}`（`open` は開きの括弧の位置）→ `@nodes(x_(k),k,0,n)`。下付きが k=… でなければ false */
  private indexedBraces(open: number): boolean {
    const brace = braceSpan(this.toks, open)
    if (!brace || this.toks[brace.next] !== '_') return false
    const { sub, sup, k } = limitsAt(this.toks, brace.next - 1)
    const parts = sub ? splitTop(sub, (t) => t === '=') : []
    const v = parts.length === 2 ? parts[0].filter((t) => !SPACES.has(t)) : []
    if (!sup || v.length !== 1 || !/^[A-Za-z]$/.test(v[0])) return false
    this.out += ` @nodes(${[brace.inner, v, parts[1], sup].map((p) => new Converter(p).run()).join(',')}) `
    this.i = k
    return true
  }

  /** 位置 k から始まる項の終わり（括弧の外の +・−・関係・カンマ・閉じ括弧の手前） */
  private termEnd(k: number): number {
    const open = new Set(['{', '(', '[', '\\{', '\\lfloor', '\\lceil', '\\lvert', '\\lVert', '\\langle'])
    const close = new Set(['}', ')', ']', '\\}', '\\rfloor', '\\rceil', '\\rvert', '\\rVert', '\\rangle'])
    const stop = new Set(['+', '-', '=', '<', '>', ',', ';', '&', '\\\\', '\\le', '\\leq', '\\ge', '\\geq', '\\lt', '\\gt', '\\ne', '\\neq', '\\pm', '\\mp', '\\to', '\\in', '\\quad', '\\qquad'])
    let depth = 0
    let bars = 0
    let j = k
    for (; j < this.toks.length; j++) {
      const t = this.toks[j]
      if (t === '\\left') {
        depth++
        j++
      } else if (t === '\\right') {
        if (depth === 0) break
        depth--
        j++
      } else if (open.has(t)) depth++
      else if (close.has(t)) {
        if (depth === 0) break
        depth--
      } else if (depth === 0 && t === '|') {
        // 中で始まった |f| の終わりでなければ、外の | の閉じ
        if (bars === 0 && j > k) break
        bars = 1 - bars
      } else if (depth === 0 && bars === 0 && stop.has(t) && !(t === '-' && j === k)) break
    }
    return j
  }

  /** 本質的な上限・下限（名前は読んだ後）→ `@esssup(f)`・`@esssup(f,集合)` */
  private essential(op: string) {
    let set = ''
    if (this.peek() === '_') {
      this.i++
      const sub = this.rawTokens()
      const parts = splitTop(sub, (t) => t === '\\in')
      set = `,${setText(parts.length === 2 ? parts[1] : sub)}`
    }
    // 関数は、後ろの 1 つの項（ess sup x²・ess sup ⌊x⌋ sin x。+ と関係の手前まで）。(f) だけなら括弧の中
    const k = this.skipSpaces()
    const end = this.termEnd(k)
    const paren = bracketSpan(this.toks, k, ['('])
    const alone = paren !== null && this.skipSpaces(paren.next) >= end
    const f = new Converter(alone ? paren.inner : this.toks.slice(k, end)).run()
    this.i = Math.max(end, k)
    if (f.trim() === '') throw new LatexError(`${op === 'esssup' ? 'ess sup' : 'ess inf'} の後には、関数を書いてください`)
    this.out += ` @${op}(${f.trim()}${set}) `
  }

  /** `at` の開き波括弧に対応する閉じ波括弧の位置（無ければ終わり） */
  private closingBrace(at: number): number {
    let depth = 0
    for (let k = at; k < this.toks.length; k++) {
      if (this.toks[k] === '{') depth++
      else if (this.toks[k] === '}' && --depth === 0) return k
    }
    return this.toks.length
  }

  /**
   * 選んだ元の上限・下限・最大・最小（文書 28 の 2.3a）: `\sup_\zeta E`・`\max_c E`・`\sup_{\zeta_k\in[x_{k-1},x_k]}E`・`\inf_{c\in A}E` →
   * `@choicesup({zeta}) E`・`@choicesup({zeta}_(k)∈[…]) E`・`@choiceinf(c∈A) E`。どれも今までは誤りだった形だけ。区間 1 つか ℝ の `\sup_{t\in[0,1]}` と、
   * 順序の関係を付けた `\sup_R S`（後ろに R が出てこない）は今までの道。当てはまらなければ何も読まずに false
   */
  private choiceExtreme(t: Token): boolean {
    if (!['\\sup', '\\inf', '\\max', '\\min'].includes(t)) return false
    if (this.countedExtreme(t.slice(1))) return true
    if (this.peek() !== '_') return false
    const over = this.conditionExtreme(t.slice(1))
    if (over !== null) {
      this.out += over
      return true
    }
    const save = this.i
    this.i++
    const sub = this.rawTokens().filter((x) => !SPACES.has(x))
    const inAt = sub.indexOf('\\in')
    const head = inAt < 0 ? sub : sub.slice(0, inAt)
    const greek = /^\\(?:alpha|beta|gamma|delta|(?:var)?epsilon|zeta|eta|kappa|lambda|mu|nu|xi|sigma|tau|chi|psi|omega|theta|phi)$/.test(head[0] ?? '')
    const latin = /^[A-Za-z]$/.test(head[0] ?? '')
    const numbered = head[1] === '_'
    const read = () => {
      if (!(greek || latin) || !(head.length === 1 || numbered)) return null
      if (inAt < 0) {
        // \max_k Δx_k は幅。\sup_R S の R は順序の関係
        if (t === '\\max' && this.toks[this.skipSpaces()] === '\\Delta') return null
        if (latin && (t === '\\sup' || t === '\\inf') && !this.toks.slice(this.i).includes(head[0])) return null
        return new Converter([head[0]]).run().trim()
      }
      const set = new Converter(['k', '\\in', ...sub.slice(inAt + 1)]).run()
      const text = set.slice(set.indexOf('∈') + 1).trim()
      // 直積に開けない箱 [-1,1]^n は、定義の行 D=[-1,1]^n と同じ点の集合の形で
      const box = numbered ? null : wideBox(text)
      if (box !== null) return `${new Converter(head).run().trim()}∈${box}`
      if (!numbered && (text === 'ℝ' || (/^[[(].*[\])]$/.test(text) && !/[∪∩∖⦃ℚℤℕ]/.test(text)))) return null
      return `${new Converter(head).run().trim()}∈${text}`
    }
    const of = read()
    if (of === null) {
      this.i = save
      return false
    }
    this.out += ` @choice${t.slice(1)}(${of}) `
    return true
  }

  /**
   * 測度・分割の、名前と括弧の書き方。当てはまらなければ何も読まずに false:
   * - 数える測度 `\#` → `{count}`、`\#A`・`\#\{1,2,5\}` → `{count}(⦃1,2,5⦄)`
   * - 測度の引数の波括弧 `\mu(\{0\})`・`\mu^*(\{1,2\})` は有限集合 `mu (⦃0⦄)`
   * - `\inf_\Delta U(f,\Delta)` → `@infpart U(f,{Delta})`（`\sup` は `@suppart`）、`\max_k\Delta x_k` → `@mesh(x)`
   */
  private measureNotation(t: Token): boolean {
    if (this.choiceExtreme(t)) return true
    if ((t === '\\inf' || t === '\\sup' || t === '\\max') && this.peek() === '_') {
      const save = this.i
      this.i++
      const sub = this.rawTokens().filter((x) => !SPACES.has(x))
      const next = this.skipSpaces()
      if (t !== '\\max' && sub[0] === '\\Delta') {
        this.out += ` @${t === '\\inf' ? 'infpart' : 'suppart'} `
        return true
      }
      const node = t === '\\max' && this.toks[next] === '\\Delta' && /^[A-Za-z]$/.test(this.toks[next + 1] ?? '') ? limitsAt(this.toks, next + 1) : null
      if (node?.sub?.length === 1 && !node.sup && sub.includes(node.sub[0]) && !sub.includes('\\in')) {
        this.out += ` @mesh(${this.toks[next + 1]}) `
        this.i = node.k
        return true
      }
      this.i = save
      return false
    }
    if (t === '\\#') {
      this.out += ' {count} '
      const k = this.skipSpaces()
      const end = setAtomEnd(this.toks, k)
      if (end !== null && bracketSpan(this.toks, k, ['(']) === null) {
        this.out += `(${setText(this.toks.slice(k, end))}) `
        this.i = end
        return true
      }
    } else if (!['\\mu', '\\nu', '\\lambda'].includes(t)) return false
    // 後ろの添字・∗ の次の括弧
    const { k } = limitsAt(this.toks, this.i - 1)
    const paren = bracketSpan(this.toks, this.skipSpaces(k), ['('])
    if (!paren || !paren.inner.some((x) => x === '\\{' || x === '\\lbrace')) return t === '\\#'
    const set = lineSetText(paren.inner, false)
    if (set === null) return t === '\\#'
    const from = this.skipSpaces(k)
    // 括弧の中だけを先に変換し、名前と添字は今までの道で読む
    const head = new Converter(this.toks.slice(t === '\\#' ? this.i : this.i - 1, from)).run()
    this.out += `${head} (${set}) `
    this.i = paren.next
    return true
  }

  /**
   * 積分の d の後が 1 文字でないもの（`\int` は読んだ後。1 重の積分だけ）。当てはまらなければ何も読まずに false（`∫ … dx` は 1 文字も変えない）:
   * - 測度 `\int_A f\,d\mu`・`d\mu(x)`・`d\lambda`・`d\#`・`d(f_*\mu)` → `@lebint(集合; 測度)(中身)`・`@lebint(集合; 測度; x)(中身)`
   *   （範囲が無ければ ℝ、上下の端なら閉区間）。範囲が平面の集合・名前の `d\mu` は、今までの `{d_A}`（[`isMeasureRange`]）
   * - スティルチェス `\int_a^b f\,dg(x)`・`d(x^2)`・`d\lfloor x\rfloor` → `@stieltjes(x,a,b)(f,g(x))`
   * - 全変動 `\int_a^b|df|` → `@variation(f,a,b)`
   */
  private measureIntegral(): boolean {
    const { sub, sup, k: start } = limitsAt(this.toks, this.i - 1)
    const d = measureDifferentialAfter(this.toks, start)
    if (!d) return false
    const run = (ts: Token[]) => new Converter(ts).run().trim()
    const inside = this.toks.slice(start, d.at)
    // 引数を略した指示関数 \int_{[0,1]}\mathbf 1_{\mathbb Q}\,d\mu は、点 x での値 \mathbf 1_{\mathbb Q}(x)
    const pointed = d.kind === 'function' || d.kind === 'variation' || d.v ? null : pointedIndicators(inside)
    if (pointed) d.v = 'x'
    const body = run(pointed ?? inside)
    if (d.kind === 'variation') {
      if (!sub || !sup || (body !== '' && body !== '1')) return false
      this.out += ` @variation(${run(d.of)},${run(sub)},${run(sup)}) `
      this.i = d.next
      return true
    }
    const f = body === '' ? '1' : body
    if (d.kind === 'function') {
      if (!sub && !sup) {
        // 端の無い ∫ f dg は、1 次形式 f dg の不定積分
        this.out += ` @int({auto})(${f === '1' ? '' : `(${f}) `}d(${run(d.of)})) `
        this.i = d.next
        return true
      }
      if (!sub) throw new LatexError('∫ f dg は、∫_a^b の形で下と上の端を書くか、∫_{(0,4]} のように下に集合を書いてください')
      if (!sup) {
        // 集合の上の ∫_A f dF(x)・d⌊x⌋: 関数の増分の測度で積む（文書 41 の CG1）
        this.out += ` @lebint(${this.measuredSet(sub)}; @increment(${d.v})(${run(d.of)}); ${d.v})(${f}) `
        this.i = d.next
        return true
      }
      this.out += ` @stieltjes(${d.v},${run(sub)},${run(sup)})(${f},${run(d.of)}) `
      this.i = d.next
      return true
    }
    let set = 'ℝ'
    if (sub && sup) {
      const [lo, hi] = [run(sub), run(sup)]
      set = `${/^-\s*∞$/.test(lo) ? '(' : '['}${lo},${hi}${/^\+?\s*∞$/.test(hi) ? ')' : ']'}`
    } else if (sub) set = this.measuredSet(sub)
    this.out += ` @lebint(${set}; ${run(d.of)}${d.v ? `; ${d.v}` : ''})(${f}) `
    this.i = d.next
    return true
  }

  /** 測度の積分の下に書いた集合の文（範囲の欄のある名前なら、その欄の中身） */
  private measuredSet(sub: Token[]): string {
    const name = regionNameOf(sub)
    const field = name === null ? '' : (REGIONS[name] ?? '')
    return setText(regionFieldEmpty(field) ? sub : tokenize(field))
  }

  /** 上積分・下積分 `\overline{\int_a^b}f\,dx`（字句の段で `\upperint_a^b` にしてある）→ `@upint(x,a,b)(f)`、`dg` なら `@upint(x,a,b)(f,g(x))` */
  private outerIntegral(op: string) {
    const { sub, sup, k } = limitsAt(this.toks, this.i - 1)
    if (!sub || !sup) throw new LatexError('上積分・下積分は、\\overline{\\int_a^b} f dx の形で、下と上の端を書いてください')
    const run = (ts: Token[]) => new Converter(ts).run().trim()
    const g = measureDifferentialAfter(this.toks, k)
    if (g?.kind === 'function') {
      this.out += ` @${op}(${g.v},${run(sub)},${run(sup)})(${run(this.toks.slice(k, g.at)) || '1'},${run(g.of)}) `
      this.i = g.next
      return
    }
    this.i = k
    const { body, vars, vector } = this.integrand(1)
    if (vector || vars.length !== 1) throw new LatexError('上積分・下積分は、1 変数で書いてください')
    this.out += ` @${op}(${engineVar(vars[0])},${run(sub)},${run(sup)})(${body}) `
  }

  /** 添字の付いた飾りの名前 `\overline{B}_2`・`\bar{B}_\infty` → `{bar_B2}`・`{bar_B_infty}`（閉球の名前など。文書 21 の RD3）。名前にしたら true */
  private barName(): boolean {
    const save = this.i
    const inner = this.rawTokens().filter((t) => !SPACES.has(t))
    if (inner.length === 1 && /^[A-Za-z]$/.test(inner[0]) && this.peek() === '_') {
      this.i++
      const raw = this.rawTokens()
      const sub = nameSubscript(raw) ?? (raw.length === 1 && /^[a-z]$/.test(raw[0]) ? { kind: 'name', text: raw[0] } : null)
      if (sub) {
        this.out += ` {bar_${inner[0]}${sub.kind === 'digits' ? sub.text : `_${sub.text}`}} `
        this.skipDefinitionArgs()
        return true
      }
    }
    this.i = save
    return false
  }

  /**
   * 添字の付いた太字の 1（指示関数 `\mathbf{1}_A(x)`・`\mathbf{1}_{[a,b]}(x)`。`_` を見た所）→ 名前 `{one_A}`（添字が名前でなければ、
   * 添字の英数字をつないだ名前 `{one_ab}`。文書 21 の RD3）
   */
  private indicatorName() {
    this.i++
    const raw = this.rawTokens()
    const sub = nameSubscript(raw)
    const text = sub ? sub.text : raw.length === 1 && /^[a-z]$/.test(raw[0]) ? raw[0] : raw.filter((t) => /^[A-Za-z0-9]$/.test(t)).join('')
    // 区間 1_{[0,2]} の名前は {one_i02}: 端の数だけをつなぐと、成分が全部 1 のベクトル 1_{12} の名前と同じになる
    const interval = !sub && /\d/.test(text) && raw.some((t) => ['[', '(', '\\lbrack'].includes(t))
    this.out += text ? ` {one${sub?.kind === 'digits' ? '' : '_'}${interval ? 'i' : ''}${text}} ` : ' {one} '
    this.skipDefinitionArgs()
  }

  /**
   * 行の頭の名前（添字・飾りの付いた名前）の後ろの、名前でない引数 `\overline{B}_2(\bm 0) = \{…\}`（中心・半径）を、定義の行なら読み飛ばす
   * （左辺は名前として受け取る。文書 21 の RD3）。引数が名前だけ `\varphi_1(x) = …` なら関数の定義なので、そのまま
   */
  private skipDefinitionArgs() {
    if (!/^(\{\w+\}(_\d+)?|[A-Za-z]_\d+)$/.test(this.out.trim())) return
    const paren = bracketSpan(this.toks, this.i, ['('])
    if (!paren) return
    let k = paren.next
    while (SPACES.has(this.toks[k] ?? '')) k++
    if (this.toks[k] !== '=') return
    // 素数で割れる回数 v_2(12) = 2 は、引数を読み飛ばさない（文書 42 の ST9）
    if (/^(?:v_\d+|\{(?:nu|ord)\}_\d+)$/.test(this.out.trim()) && paren.inner.some((t) => /[1-9]/.test(t)) && paren.inner.every((t) => /^[\d.{}+\-/^]$/.test(t) || SPACES.has(t) || ['\\frac', '\\cdot', '\\times', '!'].includes(t))) return
    if (/^(?:v_\d+|\{(?:nu|ord)\}_\d+)$/.test(this.out.trim()) && this.toks.slice(k + 1).find((t) => !SPACES.has(t)) === '\\infty') return
    // 付値の決まり v_3(xy) = v_3(x) + v_3(y)
    if (/^(?:v_\d+|\{(?:nu|ord)\}_\d+)$/.test(this.out.trim()) && /(?:v|\\nu|ord\})_/.test(this.toks.slice(k + 1).filter((t) => !SPACES.has(t)).join(''))) return
    // 測度の値の等式 \mu_F([0,3]) = 4・\nu_1((0,1]) = 2 の集合は、読み飛ばさない（文書 41 の CG1）
    if (/^\{(?:mu|nu|lambda|delta|P)(?:_\w+)?\}/.test(this.out.trim()) && lineSetText(paren.inner, false) !== null) return
    const names = splitTop(paren.inner, (t) => t === ',').every((p) => {
      const q = p.filter((t) => !SPACES.has(t))
      return q.length === 1 && (/^[A-Za-z]$/.test(q[0]) || greekEngineName(q[0]) !== null)
    })
    if (!names && this.setOnRight(k + 1)) this.i = paren.next
  }

  /**
   * `=` の後ろ（k から）が集合か: 波括弧・集合の記号か、大文字の名前 `U_1(0)=(-1,1)` の区間。値の等式 `P_2(1)=1`・`f_3(2)=8` は集合でないので、
   * 引数を読み飛ばさない（前は黙って `f_3=8` になっていた）
   */
  private setOnRight(k: number): boolean {
    const right = this.toks.slice(k)
    if (right.some((t) => ['\\{', '\\lbrace', '\\cup', '\\cap', '\\setminus', '\\oplus'].includes(t))) return true
    return /^(?:[A-Z]|\{\w*_[A-Z]\})/.test(this.out.trim()) && lineSetText(right, false) !== null
  }

  /** 閉じた絶対値の下付き `|x|_p` → ` @padicabs(p,x) `（p 進の絶対値。文書 42 の ST9。前は誤り）。p が素数かは計算エンジンが見る */
  private padicBar() {
    if (this.peek() !== '_') return
    const save = this.i
    this.i++
    const sub = this.rawTokens().filter((t) => !SPACES.has(t))
    // 対になる abs( の位置
    let depth = 0
    let from = this.out.length - 1
    for (; from >= 0; from--) {
      depth += ')]⦄⟧}'.includes(this.out[from]) ? 1 : '([⦃⟦{'.includes(this.out[from]) ? -1 : 0
      if (depth === 0) break
    }
    const head = ' abs('.length - 1
    if (sub.length === 0 || sub.includes('=') || sub.includes(',') || this.out.slice(from - head, from + 1) !== ' abs(') {
      this.i = save
      return
    }
    const p = sub.length === 1 && sub[0] === '\\infty' ? '∞' : new Converter(sub).run().trim()
    this.out = `${this.out.slice(0, from - head)} @padicabs(${p},${this.out.slice(from + 1, -1).trim()}) `
  }

  private token(t: Token) {
    // 計算エンジンの文をそのまま（discreteText.ts が作る）
    if (t.startsWith(RAW)) {
      this.out += t.slice(RAW.length)
      return
    }
    // 文字列 "F+F--F+F"（lsystemStrings が作る。文書 3 の I0）は、そのまま
    if (t.length >= 2 && t.startsWith('"') && t.endsWith('"')) {
      this.out += t
      return
    }
    // ---- 1文字のもの ----
    if (t === '(' && this.qPochhammer(this.i)) return
    if (t === '{') {
      // 空の {} の前付きの添字 {}_5\mathrm{C}_2・{}^t\!A（2026-12-08 の AB2a）
      if (this.peek() === '}' && (this.toks[this.i + 1] === '_' || this.toks[this.i + 1] === '^')) {
        const save = this.i
        this.i++
        const pre = this.prescript()
        if (pre !== null) {
          this.out += pre
          return
        }
        this.i = save
      }
      if (this.setBuilder('}')) return
      this.out += '(' + this.argFromOpenBrace() + ')'
      return
    }
    if (t === '^') {
      const sup = this.superscript()
      // (A∪B)^c: 中に集合の演算のある括弧の肩の c は補集合（集合の c 乗は無い。A^c・(A+B)^c は計算エンジンが名前を見て決める）
      const exp = sup === '^(c)' && this.closesSet() ? 'ᶜ' : sup
      // MathLive の入力順にかかわらず、a^{2}_{n+1} は添字付きの項を 2 乗する。
      if (this.peek() === '_') {
        this.i++
        this.token('_')
      }
      this.out += exp
      return
    }
    if (t === '_') {
      // 代数の名前の添字 x\land_K y・x\le_K y・\models_K・1_K（文書 32 の BA2）→ `∧_(K)`・`<=_(K)`・`1_(K)`
      if (this.algebraIndex()) return
      // 構造の単位元 e_{G_1}（文書 31 の LF6）。e だけの字は自然対数の底なので、名前の形にする
      if (/(?:^|[^\w}])e\s*$/.test(this.out) && /^\{\s*[A-Z]_\{?\w+\}?\s*\}/.test(this.toks.slice(this.i).join(''))) {
        this.out = `${this.out.trimEnd().slice(0, -1)}{e}_(${this.arg().trim()})`
        return
      }
      // 文字の前の添字 _5C_2（{} を書かない形）は、日本式の組合せ・順列
      if (!/[a-zA-Z}]\s*$/.test(this.out)) {
        const save = this.i
        this.i--
        const pre = this.prescript()
        if (pre !== null) {
          this.out += pre
          return
        }
        this.i = save
      }
      // 行列の部分 A_{2,:}・A_{\{1,3\},\{1,2\}}（文書 37 の LN1）
      const part = /(?:^|[^A-Za-z{\\])([A-Z])$/.exec(this.out)
      const place = part && this.matrixPlace(false)
      if (place) {
        this.out = `${this.out.slice(0, -1)} @submat(${part[1]},${place}) `
        return
      }
      // 射影 \pi_1・\pi_X は、円周率でなく名前（前は誤り）
      this.out = this.out.replace(/(^| )pi $/, ' {pi} ')
      // 添字の付いた名前 \omega_0・\varphi_1・k_B・\omega_\varepsilon（文書 21 の RD3）
      if (this.subscriptName()) return
      // 添字: w_{2} → w_2、t_1 → t_1（文字の後ろに数字だけを付けられる）
      const sub = this.arg()
      // 名前で書くギリシャ文字の添字 \psi_t・\rho_{xx}・\sigma_n: 座標の名前 psi には添字を付けられないので、名前の形 {psi}_(t) にする（文書 25 の FV0）
      const greek = / (theta|phi|rho|sigma|tau|mu|nu|psi) $/.exec(this.out)
      if (greek) this.out = `${this.out.slice(0, greek.index)} {${greek[1]}}`
      // \vec{v}_{2}: 名前 {vec_v} の後の空白を詰める
      if (/\}\s+$/.test(this.out)) this.out = this.out.trimEnd()
      // 片側の微分 f'_+(a)・f'_-(a)（文書 41 の CG2）→ f_(+)'(a)
      const primes = /^[+-]$/.test(sub.trim()) ? /([A-Za-z}])\s*('+)$/.exec(this.out) : null
      if (primes) {
        this.out = `${this.out.slice(0, primes.index)}${primes[1]}_(${sub.trim()})${primes[2]}`
        return
      }
      // 計量つきの勾配 \operatorname{grad}_g f（文書 41 の CG2）は、\nabla_g f と同じ文に（g が行列の行なら計算エンジンが g⁻¹∇f と読む）
      if (/ @grad $/.test(this.out)) {
        this.out = `${this.out.slice(0, -' @grad '.length)} @bdiff(${sub.trim()}) `
        return
      }
      // 番号で並べた列 (\frac1n)_{n\in\mathbb N}（文書 42 の ST9）→ @seqof(n) (…)
      // 番号の範囲だけの (a_n)_{n\ge1}・\{a_n\}_{n\ge0}・\{a_n\}_{n=1,2,\ldots} も、一般項があるときは同じ
      const listed = /^([a-z])(?:∈ℕ|(>=[01]|>0|=\[?[01],(?:[12],)?…\]?))$/.exec(sub.replace(/\s+/g, ''))
      if (listed && /\)\s*$/.test(this.out)) {
        const text = this.out.trimEnd()
        let from = text.length - 1
        for (let depth = 0; from >= 0; from--) {
          depth += ')]⦄⟧}'.includes(text[from]) ? 1 : '([⦃⟦{'.includes(text[from]) ? -1 : 0
          if (depth === 0) break
        }
        if (from >= 0) {
          // 番号の入った一般項は、丸括弧で囲った数列 (a_n) と同じ
          const used = new RegExp(`(?<![A-Za-z{\\\\])${listed[1]}(?![A-Za-z])`).test(text.slice(from))
          if (used || !listed[2]) {
            this.out = used ? text : `${text.slice(0, from)} @seqof(${listed[1]}) ${text.slice(from)}`
            return
          }
        }
      }
      // p 進の整数・数 \mathbb Z_p・\mathbb Q_p（文書 42 の ST9）
      const adic = /\s*([ℤℚ])\s*$/.exec(this.out)
      if (adic && /^(?:\d+|[a-z])$/.test(sub.trim())) {
        this.out = `${this.out.slice(0, adic.index)} @adic(${adic[1]},${sub.trim()}) `
        return
      }
      // 上下の添字の並びをずらす空の { }: \Gamma^{r}{}_{\theta\theta}・R^{k}{}_{lij} は \Gamma^r_{\theta\theta} と同じ
      if (/(?:[A-Za-z]|\}) *\^\([^()]*\)(?:\(\))?$/.test(this.out) && emptyGroupBefore(this.toks, this.i)) {
        this.out = `${this.out.replace(/\(\)$/, '')}_(${sub})`
        return
      }
      // 全体の集合を添えた補集合 \complement_X A（core の set_writings/complements.rs）
      if (/∁\s*$/.test(this.out)) {
        this.out = `${this.out.trimEnd()}_(${sub})`
        return
      }
      // n 進法で書いた数 1011_{(2)}・0.11_{(2)}・1011_2
      const based = /(?:^|[^A-Za-z0-9_.}])(\d+(?:\.\d+)?)$/.exec(this.out)
      const radix = /^\s*(?:\(\s*(\d+)\s*\)|(\d+))\s*$/.exec(sub)
      if (based && radix) {
        const value = inBase(based[1], Number(radix[1] ?? radix[2]))
        this.out = this.out.slice(0, this.out.length - based[1].length) + value
        return
      }
      // 計量の名前つきの X^{\flat_h}・\omega^{\sharp_h}（文書 39）
      // 変換した後の成分 T'_{ij}・g'_{\mu\nu}（2 つ以上の番号）
      const primed = /(?:[A-Za-z]|\})'\s*$/.test(this.out) && /^\s*(?:[a-z]|\{\w+\}|[a-z]{2,7}(?=\s|$))(?:\s*'?\s*(?:[a-z]|\{\w+\}))+\s*'?\s*$/.test(sub)
      if (!primed && !/[a-zA-Z}♭♯]$/.test(this.out)) throw new LatexError('添字は文字の後ろに付けてください（例: w₂）')
      // 数字でない添字（行列の成分 A_{1,2}・数列の項 a_{n+1}）は _( ) の形
      this.out += /^\d+$/.test(sub) ? `_${sub}` : `_(${sub})`
      // 行の頭の B_1(\bm 0, 1) = \{…\}（名前でない引数の定義の左辺は、名前だけ。文書 21 の RD3）
      if (/^\d+$/.test(sub)) this.skipDefinitionArgs()
      return
    }
    // [ ] はリスト（媒介変数表示の中で、要素ごとに図形をまとめて描く）
    if (t === '[' || t === '\\lbrack') {
      if (this.evaluationBracket(false)) return
      if (this.iversonBracket(false)) return
      // ガウス記号 [x]（D6）
      if (this.gaussBracket(false)) return
      this.out += '['
      return
    }
    if (t === ']' || t === '\\rbrack') {
      this.out += ']'
      return
    }
    if (t === '|' || t === '\\vert' || t === '\\lvert' || t === '\\rvert') {
      if (this.bars === 0 && this.peek() === '_' && this.restriction()) return
      // \lvert はいつも開き、\rvert はいつも閉じ
      if (this.bars > 0 && t !== '\\lvert' && (t === '\\rvert' || this.afterValue() || /\/\s*∼\s*$/.test(this.out))) {
        this.out += ')'
        this.bars--
        this.padicBar()
      } else {
        this.out += ' abs('
        this.bars++
      }
      return
    }
    // 方向微分 D_{\mathbf u} f・D_{\vec u} f・D_{(1, 2)} f（下付きが太字・矢印・組のときだけ。D_n・D_{u} は数列の項のまま。文書 2 の W0・D5）
    if (t === 'D' && this.peek() === '_' && this.directional()) return
    // 引数の番号の偏微分 D_1 f・D_2 f(x, y)（下付きが 1〜3 の数字で、直後が文字 1 つの名前のときだけ。文書 21 の RD4）
    if (t === 'D' && this.peek() === '_' && /(^|[^A-Za-z{\\])$/.test(this.out) && this.argumentPartial()) return
    // 分割と測度（文書 28 の RL0）
    if (this.measureNotation(t)) return
    // 確率 P(X\le1)（括弧の中が乱数の条件のときだけ。P(x)・P(1,2) は今までどおり。文書 25 の FV0）
    if (t === 'P' || t === 'E' || t === 'V') this.conditionBar(this.i)
    if (t === 'f' || t === 'F' || t === 'p') this.densityBars()
    if (t === 'P' && this.probability(false)) return
    // 半径 R の円 Re^{it}: 文字の R と e。続けて書くと実部 Re と読む
    if (t === 'R' && this.peek() === 'e' && this.toks[this.i + 1] === '^') {
      this.out += 'R '
      return
    }
    // 貼り付けた LaTeX の (f*g)(x) は、教科書では畳み込み（掛け算は f(x)g(x)・(fg)(x) と書く）。打った * は \\cdot になる
    if (t === APART) {
      this.out += ' '
      return
    }
    if (t === '*' && /^[A-Za-z]$/.test(this.toks[this.i - 2] ?? '') && this.toks[this.i - 3] === '(' && /^[A-Za-z]$/.test(this.peek() ?? '') && this.toks[this.i + 1] === ')' && this.toks[this.i + 2] === '(') {
      this.out += ' ⊛ '
      return
    }
    if (t === '*' && STAR_OPERATION && this.peek() !== undefined && this.i > 1 && this.toks[this.i - 2] !== '^') {
      this.out += ' ⊛ '
      return
    }
    if (!t.startsWith('\\')) {
      this.out += t
      return
    }

    // ---- コマンド ----
    if (SPACES.has(t) && this.endsBareArgument()) {
      this.out += '*'
      return
    }
    const name = t.slice(1)
    // 集合の上限・下限・最大・最小（順序。文書 13 の PO0）: \sup S・\inf\left(S\right)・\sup_{\preceq}S → @supof(S)・@infof(S)・@supof(S,≼)。
    // \max・\min は、引数が名前 1 つ（\max S・\max(S)）のときだけ（\max(a,b) は今までどおり 2 つの数の大きいほう）
    if (['max', 'min', 'sup', 'inf'].includes(name)) {
      if (this.freeExtreme(name)) return
      if (this.countedExtreme(name)) return
      const order = this.orderValue(name)
      if (order !== null) {
        this.out += order
        return
      }
    }
    // 添字つきの最大・最小 \max_{t\in[a,b]} 項 → @max(t,a,b) 項（等分点での近似。計画 M12）
    if (['max', 'min', 'sup', 'inf'].includes(name) && this.peek() === '_') {
      this.i++
      const sub = this.arg().replace(/\s+/g, '')
      // 名前を並べた \max_{s,t\in[0,1]} は、名前ごとの入れ子 @max(s,0,1) @max(t,0,1)（2026-12-08 の AB2a）
      const m = sub.match(/^((?:[A-Za-z]\w*|\{\w+\})(?:,(?:[A-Za-z]\w*|\{\w+\}))*)∈(?:([[(])(.+),(.+)([\])])|ℝ)$/)
      const names = m ? m[1].split(',').map((v) => v.replace(/[{}]/g, '')) : []
      if (!m || new Set(names).size !== names.length) throw new LatexError(`\\${name} の下には、t ∈ [0, 1] の形で変数と範囲を書いてください`)
      // 端が開いているか無限なら、範囲を集合で書いた頭 @min(t∈(0,1])。取られない最小・最大は無く、\inf・\sup は別の名前のまま渡す
      // （文書 26 の SN13）。閉じた有限の範囲は今までの @min(t,0,1)
      const [open, lo, hi, close] = [m[2], m[3], m[4], m[5]]
      const infinite = lo === undefined ? [true, true] : [/^-∞$/.test(lo), /^\+?∞$/.test(hi)]
      const ends = [infinite[0] || open === '(', infinite[1] || close === ')']
      if (ends[0] || ends[1]) {
        const range = infinite[0] && infinite[1] ? 'ℝ' : `${ends[0] ? '(' : '['}${lo},${hi}${ends[1] ? ')' : ']'}`
        for (const v of names) this.out += ` @${name}(${v}∈${range}) `
        return
      }
      const op = name === 'sup' ? 'max' : name === 'inf' ? 'min' : name
      for (const v of names) this.out += ` @${op}(${v},${lo},${hi}) `
      return
    }
    if (name === 'exists' || name === 'forall' || name === 'nexists') {
      this.toks = polynomialHead(this.toks, this.i)
      this.toks = matrixGroupHead(this.toks, this.i, name)
      // 行列の全体を動く頭の中身の A\in SL_2(\mathbb R) も
      if (MATRIX_SPACE.test(this.toks.join(''))) this.toks = [...this.toks.slice(0, this.i), ...matrixGroupMembers(this.toks.slice(this.i))]
      if (!matrixStatement && MATRIX_SPACE.test(this.toks.join(''))) {
        // この頭から後ろを、行列を動く文として読む（中の括弧は、別の Converter が読む）
        matrixStatement = true
        try {
          this.token(t)
        } finally {
          matrixStatement = false
        }
        return
      }
      // ∃a∈[0,1], 中身 → @exists(a,0,1) 中身（作用域は、囲む括弧の終わりか行の終わりまで。条件の途中・入れ子も。文書 13 の RL3）。
      // ∄a∈[0,1], 中身（\nexists）は ¬∃: ¬ @exists(a,0,1) 中身（作用域は ∃ と同じ。決めたこと 7）
      // 頭は「変数 → \in → 括弧 1 組 → 区切り」の順に読む（文書 13 の RL0。#145）。括弧は [ ]・( )・\lbrack \rbrack・\left[ \right] など
      // どれでもよく、中の深さを数えるので、[0,1] の中のカンマで切らない。有限の端が開いていれば、範囲を集合で書いた頭 @exists(a∈(0,1]) にする
      // （文書 26 の SN2）。閉じた端・無限の端だけなら今までの @exists(a,0,1)・@exists(a,0,∞)、両端とも無限なら ℝ と同じ @exists(a)
      // ただ 1 つ存在する ∃!x∈S は @unique（文書 31 の LF1）
      const unique = name === 'exists' && this.toks[this.i] === '!'
      if (unique) this.i++
      const sym = unique ? '∃!' : name === 'exists' ? '∃' : name === 'nexists' ? '∄' : '∀'
      const quant = unique ? 'unique' : name === 'nexists' ? 'exists' : name
      const not = name === 'nexists' ? ' ¬' : ''
      // 範囲がほかの集合（{0, 1, 2}・[0, 1] ∪ [2, 3]・ℤ・A）なら、集合を書いた頭 @exists(k∈⦃0,1,2⦄) にする（文書 26 の SN7）
      const usage = () => new LatexError(`${sym} の後には、${sym}a ∈ [0, 1], 中身 の形で変数と範囲と区切りを書いてください（範囲は [0, 1]・(0, 1] のような区間か、{0, 1, 2}・ℤ・A のような集合、区切りは「,」か「:」）`)
      // 条件の後ろに書いた、範囲の無い x^\top Ax \ge 0\ \forall x（core の set_writings/quadratic.rs）
      if (name === 'forall' && /[=<>≤≥≠]/.test(this.out)) {
        const rest = /^(?:[a-z]|\\(?:mathbf|bm|boldsymbol|vec)\{?[a-z]\}?)$/.test(this.toks.slice(this.i).join('')) ? new Converter(this.toks.slice(this.i)).run().trim() : ''
        if (rest !== '') {
          this.out += ` @forall(${rest}) `
          this.i = this.toks.length
          return
        }
      }
      // 大小を続けた ∀a>b>0 は、∀b>0 ∀a>b
      if (name !== 'nexists' && !unique) {
        this.toks = chainedHead(this.toks, this.i, t, (v) => [`(${v})`, `(${v}∈`, `(${v},`, `({${v}})`, `({${v}}∈`, `({${v}},`].some((h) => this.out.includes(`@forall${h}`) || this.out.includes(`@exists${h}`)))
      }
      // 部分集合を動く ∀s ⊆ X は、冪集合の要素を動く ∀s ∈ 𝒫(X)（文書 31 の LF7・文書 32 の BA10）
      const chosen = subsetsAsMembers(this.toks, this.i)
      // 並べた波括弧を、組 (0,1) にしない（convertRow が元に戻す）
      if (chosen !== this.toks) setsOfSets = true
      this.toks = chosen
      // 範囲を書かない ∀x, P(x)・∃y (…) は実数の全体（文書 33 の TI14）
      const bare = bareHead(this.toks, this.i)
      const compared = bare !== null ? null : comparedRange(this.toks, this.i)
      const inAt = bare ?? (compared ? compared.at : this.toks.indexOf('\\in', this.i))
      if (inAt < 0) throw usage()
      // 名前を並べた ∃a,b∈[0,1] は、名前ごとの入れ子 @exists(a,0,1) @exists(b,0,1)（2026-12-08 の AB2a。入れ子は文書 13 の RL3 で描ける）
      const head = new Converter(this.toks.slice(this.i, inAt)).run().replace(/\s+/g, '')
      // 組の変数 ∃(a,b)∈S は、組のまま渡す（計算エンジンが名前ごとに分ける）
      const pair = /^\(.*\)$/.test(head)
      const vs = (pair ? head.slice(1, -1) : head).split(',')
      if (!vs.every((v) => /^([A-Za-z]\w*|\{\w+\})$/.test(v)) || new Set(vs).size !== vs.length) throw usage()
      // 範囲の無い ∃a∈\mathbb R（\mathbb{R}）は @exists(a)（計算エンジンは、代入で消すか表示範囲で探す。文書 13 の RL3・D10）
      const realsLength = this.toks[inAt + 1] !== '\\mathbb' ? 0 : this.toks[inAt + 2] === 'R' ? 2 :
        (this.toks[inAt + 2] === '{' && this.toks[inAt + 3] === 'R' && this.toks[inAt + 4] === '}' ? 4 : 0)
      let span = ''
      const heads = () => not + (pair ? ` @${quant}((${vs.join(',')})${span}) ` : vs.map((v) => ` @${quant}(${v}${narrowed.get(v) ?? span}) `).join(''))
      // 同じ文字に重ねた条件 ∀a>0, a≠1 は、範囲を狭める
      const narrowed = new Map<string, string>()
      const setEnd = compared || bare !== null ? null : setRangeEnd(this.toks, inAt + 1, pair)
      if (bare !== null) {
        // n・k などの番号の文字は整数（∀n≥1 と同じ決まり）。∃k \vec b=k\vec a の k は実数の倍率
        // 数列の番号 ∀n a_n>0 は、範囲を書かずに渡す（計算エンジンが、数列の初めの番号から読む）
        if (vs.every((v) => /^[i-nN]$/.test(v)) && !(name === 'exists' && vs.every((v) => scalesVector(this.toks.slice(bare), v)))) span = vs.length === 1 && inSubscript(this.toks.slice(bare), vs[0]) ? '' : '∈ℤ'
        this.i = bare
      } else if (compared) {
        // 範囲を不等式で書いた ∀ε>0・∃N≥1・∀h≠0（文書 31 の LF1）
        if (pair && compared.rel !== '≠') throw usage()
        const edge = new Converter(this.toks.slice(inAt + 1, compared.end)).run().trim()
        // 「正の数 k があって DE = k AB」の k は、番号でなく比例の定数（∃k≠0 と同じく実数）
        const constant = name !== 'forall' && edge === '0' && vs.every((v) => /^[klm]$/.test(v) && !countsWith(this.toks.slice(compared.end), v))
        const whole = vs.every((v) => /^[i-nN]$/.test(v)) && !constant ? 'ℤ∩' : ''
        span = pair ? `∈${vs.map(() => '[-∞,∞]').join('×')}∖⦃${edge}⦄` : compared.rel === '≠' ? `∈ℝ∖⦃${edge}⦄` : `∈${whole}${{ '>': `(${edge},∞)`, '≥': `[${edge},∞)`, '<': `(-∞,${edge})`, '≤': `(-∞,${edge}]` }[compared.rel]}`
        this.i = compared.end
      } else if (setEnd !== null) {
        // 項ごとに、所属 k ∈ S の右と同じ書き方で（× の右の {0, 1} を組 (0, 1) と読まない）
        const text = (part: Token[]) => {
          const set = new Converter(['k', '\\in', ...part]).run()
          // 終わりが文字の並び \{1,\dots,p-1\} は、整数の範囲 ℤ∩[1,p-1]
          const run = /^\s*\(k∈ℤ\)∧\((.+?)<=k<=(.+)\)\s*$/.exec(set)
          if (run) return `(ℤ∩[${run[1]},${run[2]}])`
          return set.slice(set.indexOf('∈') + 1).trim()
        }
        let from = inAt + 1
        span = '∈'
        for (const at of setEnd.operators) {
          span += text(this.toks.slice(from, at)) + new Converter([this.toks[at]]).run().trim()
          from = at + 1
        }
        span += text(this.toks.slice(from, setEnd.end))
        this.i = setEnd.end
      } else if (realsLength > 0) {
        // 行列を動く文の中の大文字は、範囲を書かなければ行列とも読むので、実数と書いてあることを残す（文書 35 の DT2）
        if (matrixStatement && vs.every((v) => /^[A-Z]$/.test(v))) span = '∈ℝ'
        this.i = inAt + 1 + realsLength
      } else {
        const range = bracketSpan(this.toks, inAt + 1)
        if (!range) throw usage()
        const ends = splitTop(range.inner, (t) => t === ',')
        if (ends.length !== 2 || ends.some((e) => e.length === 0)) throw new LatexError(`${sym} の範囲は、[0, 1] のように下の端と上の端をカンマで区切って書いてください`)
        const [lo, hi] = ends.map((e) => new Converter(e).run().trim())
        const infinite = [/^-\s*∞$/.test(lo), /^(\+\s*)?∞$/.test(hi)]
        // 開きの括弧（\left の次）と、閉じの括弧
        const brackets = [this.toks[inAt + 1] === '\\left' ? this.toks[inAt + 2] : this.toks[inAt + 1], this.toks[range.next - 1]]
        const [below, above] = brackets.map((t, k) => !infinite[k] && (t === '(' || t === ')'))
        if (infinite[0] && infinite[1]) span = ''
        else if (below || above) span = `∈${below || infinite[0] ? '(' : '['}${lo},${hi}${above || infinite[1] ? ')' : ']'}`
        else span = `,${lo},${hi}`
        this.i = range.next
      }
      for (let more = pair || unique || name === 'nexists' ? null : sameLetterRange(this.toks, this.i, vs); more; more = sameLetterRange(this.toks, this.i, vs)) {
        const now = narrowed.get(more.name) ?? span
        const base = now === '' ? 'ℝ' : now.startsWith(',') ? `[${now.slice(1)}]` : now.slice(1)
        const simple = /^(?:[ℝℤℕ]|[[(][^∩∪∖×]*[\])])(?:∖⦃[^⦃⦄]*⦄)*$/.test(base)
        // 片側だけの区間に反対側の端を足せば、1 つの区間
        const half = /^([[(][^,]*),∞\)$/.exec(base)
        const closed = half && (more.rel === '<' || more.rel === '≤') ? `∈${half[1]},${more.edge}${more.rel === '≤' ? ']' : ')'}` : null
        narrowed.set(more.name, closed ?? (more.rel === '≠' ? `∈${simple ? base : `(${base})`}∖⦃${more.edge}⦄` : `∈(${base})∩${{ '>': `(${more.edge},∞)`, '≥': `[${more.edge},∞)`, '<': `(-∞,${more.edge})`, '≤': `(-∞,${more.edge}]` }[more.rel]}`))
        this.i = more.end
      }
      const spaced = SPACES.has(this.toks[this.i] ?? '') || this.toks[this.i] === '~'
      while (SPACES.has(this.toks[this.i] ?? '') || this.toks[this.i] === '~') this.i++
      const sep = this.toks[this.i]
      // ∃x∈ℝ ∣ x²=2 の縦棒は「…となる」
      if (sep === ',' || sep === ':' || sep === '\\colon' || (sep === '\\mid' && name !== 'forall')) {
        this.i++
        // コンマで並べた範囲 ∀a>0,b>0 は、∀a>0 ∀b>0
        if (sep === ',' && name !== 'nexists' && !unique && furtherHead(this.toks, this.i, vs)) this.toks = [...this.toks.slice(0, this.i), t, ...this.toks.slice(this.i)]
      } else if (this.i < this.toks.length) {
        // 区切りの無い形 ∃a∈[0,1] \left( 中身 \right)（括弧が行の終わりまでなら、括弧を外す）。空白 \, \quad だけの区切りも認める
        const body = bracketSpan(this.toks, this.i, ['('])
        if (!body && !spaced && !compared && !QUANTIFIERS.has(sep) && !NAMED_AFTER_RANGE.test(sep)) throw usage()
        if (body && body.next === this.toks.length) {
          this.out += `${heads()}${new Converter(body.inner).run()} `
          this.i = body.next
          return
        }
      }
      this.out += heads()
      return
    }
    // 確率 \Pr(X\le1)（文書 25 の FV0）
    if (name === 'Pr') {
      this.conditionBar(this.i)
      if (this.probability(true)) return
      throw new LatexError('\\Pr の後には、\\Pr(X\\le1) のように条件を括弧に入れて書いてください')
    }
    // 名前に使える文字（ギリシャ文字・文字の形の記号。計画 M13）。計算エンジンでは {alpha} の形
    if (isNameCommand(name)) {
      // 挿入 \iota_XA・\iota_X(dx\wedge dy)（文書 39 の WF2）は、後ろに相手があるときだけ演算 {iota}_(X)
      if (name === 'iota' && this.insertion()) return
      this.out += ` {${name}} `
      return
    }
    // アクセントを付けた 1 文字 \hat{x}（元の文字とは別の名前）
    if (isAccentCommand(name)) {
      // 太字・矢印のベクトルに付けた \hat{\mathbf x} は \hat x と同じ名前。点の無い \hat\imath は \hat i
      const inner = this.rawGroup().trim().replace(/^\\(?:mathbf|boldsymbol|bm|vec)(?:\{([A-Za-z])\}|([A-Za-z]))$/, '$1$2').replace(/^\\([ij])math$/, '$1')
      // 除く行・列の番号 A_{\hat1\hat j}（文書 35 の DT1）
      if (name === 'hat' && /^\d$/.test(inner)) {
        this.out += ` {hat_${inner}} `
        return
      }
      const n = engineNameOf(name, inner)
      if (!n) throw new LatexError(`\\${name}{ } の中には、文字を 1 つ書いてください`)
      this.out += ` {${n}} `
      return
    }
    // 常用対数 \lg x = log₁₀ x（文書 21 の RD1。計算エンジンの log は常用対数）
    if (name === 'lg') {
      this.out += ' log '
      this.bareFrom = this.i
      return
    }
    if (FUNCTIONS.has(name)) {
      // 教科書の逆関数の書き方 \sin^{-1} x は arcsin x（逆数 1/sin x ではない。#164）。逆数は (\sin x)^{-1}・\frac{1}{\sin x} と書く
      const inverse = this.peek() === '^' && ((this.toks[this.i + 1] === '{' && this.toks[this.i + 2] === '-' && this.toks[this.i + 3] === '1' && this.toks[this.i + 4] === '}') || (this.toks[this.i + 1] === '-' && this.toks[this.i + 2] === '1'))
      if (inverse) {
        const arc = INVERSE_FUNCTIONS[name]
        if (!arc) throw new LatexError(`\\${name}^{-1} はまだ使えません（逆関数なら、${name === 'sec' ? '\\arccos\\left(\\frac{1}{x}\\right)' : name === 'csc' ? '\\arcsin\\left(\\frac{1}{x}\\right)' : name === 'cot' ? '\\arctan\\left(\\frac{1}{x}\\right)' : '逆関数の名前'} のように書いてください）`)
        this.i += this.toks[this.i + 1] === '{' ? 5 : 3
        this.out += ` ${arc} `
        this.bareFrom = this.i
        return
      }
      // 底のある対数 \log_{b} x = ln x / ln b（#164）
      if (name === 'log' && this.peek() === '_') {
        this.i++
        const base = this.arg()
        this.out += ` @logbase(${base}) `
        this.bareFrom = this.i
        return
      }
      this.out += ` ${name} `
      this.bareFrom = this.i
      return
    }
    // 3 つの点の角 \angle APB（点の名前が大文字 1 文字ずつ）→ @angle(A,P,B)（軌跡の L3。∠APB = π/2 は内積 0 に直して描く）
    if (name === 'angle' && [0, 1, 2].every((k) => /^[A-Z]$/.test(this.toks[this.i + k] ?? ''))) {
      this.out += ` @angle(${this.toks[this.i]},${this.toks[this.i + 1]},${this.toks[this.i + 2]}) `
      this.i += 3
      return
    }
    // 偏微分 \partial_x f → @diff(x) f（分数の形 \frac{\partial}{\partial x} は derivative。ほかの \partial は集合の境界 ∂。文書 11 の D1）
    if (name === 'partial' && this.peek() === '_') {
      this.i++
      const v = this.arg().replace(/\s+/g, '')
      // 部分空間の中での境界 \partial_{[0,2)}A（文書 26 の SN22）。名前の \partial_YA は、Y が集合なら計算エンジンがそう読む
      if (isSpaceText(v)) {
        this.out += ` @relbd(${v}) `
        return
      }
      // 複素数の \partial_{\bar z}f（文書 39 の WF6・文書 41 の CG2）
      const bar = barredLetter(v)
      if (bar) {
        this.out += ` @diff(${bar}) `
        return
      }
      // 引数の番号で書いた \partial_1f・\partial_{12}f（計算エンジンが、f の行の引数の名前にする）
      if (/^[1-9]{1,8}$/.test(v)) {
        this.out += [...v].map((n) => ` @diff(${n}) `).join('')
        return
      }
      // 凸関数の劣微分 \partial_{\mathrm{conv}}f は、\partial f と同じ
      if (v === 'conv' || v === '{conv}') {
        this.out += ' ∂'
        return
      }
      if (!/^([A-Za-z]\w*|\{\w+\})$/.test(v)) throw new LatexError('\\partial_ の下には、偏微分する変数を書いてください（例: \\partial_x f）')
      // 2 階の \partial_x^2u → @diff(x,2) u
      let order = ''
      if (this.peek() === '^') {
        const save = this.i
        this.i++
        const n = this.arg().replace(/\s+/g, '')
        if (/^(?:[1-9]|[a-z](?:[+-]\d)?)$/.test(n)) order = `,${n}`
        else this.i = save
      }
      const end = partialOperandEnd(this.toks, this.i)
      if (end !== null) {
        const body = new Converter(this.toks.slice(this.i, end)).run()
        this.out += ` (@diff(${v.replace(/[{}]/g, '')}${order}) ${body}) `
        this.i = end
        return
      }
      this.out += ` @diff(${v.replace(/[{}]/g, '')}${order}) `
      return
    }
    // 括弧の続かない \Gamma は変数 Γ（渦の循環 Γ など。文書 21 の D2）。括弧・累乗・' が続けばガンマ関数（\Gamma'(x) は Γ の導関数。計算エンジンが読む）
    // \zeta も同じ: 括弧の続かない \zeta は変数 ζ（減衰比 2\zeta\omega_0 など。文書 21 の RD3）、ζ(s) はゼータ関数
    if (name === 'Gamma' || name === 'zeta') {
      let k = this.i
      while (SPACES.has(this.toks[k] ?? '')) k++
      // 累乗 \zeta^3 は、後ろに括弧が続けば関数の累乗 ζ³(s)、続かなければ変数（文書 26 の SN19）
      if (this.toks[k] === '^') {
        k = this.toks[k + 1] === '{' ? this.closingBrace(k + 1) + 1 : k + 2
        while (SPACES.has(this.toks[k] ?? '')) k++
      }
      if (!['(', '\\left', '\\bigl', '\\Bigl', '\\big', '\\Big', '^', "'", '\\prime'].includes(this.toks[k] ?? '')) {
        this.out += ` {${name}} `
        return
      }
    }
    if (name in SYMBOLS) {
      this.out += SYMBOLS[name]
      return
    }
    switch (name) {
      case 'PV':
        // コーシーの主値 PV ∫_a^b f dt（印は markPrincipalValue が、積分記号の前にだけ付ける）
        this.pv = 'pvint'
        return
      case 'FP':
        this.pv = 'fpint'
        return
      case 'frac':
      case 'dfrac':
      case 'tfrac':
      case 'cfrac': {
        const a = this.arg()
        const b = this.arg()
        const d = this.measureDensity(a, b) ?? jacobian(a, b) ?? this.derivativeAt(a, b) ?? barDerivative(a, b, this.argumentsFollow()) ?? closedDerivative(derivative(a, b), this.toks, this.i)
        // 帯分数 2\frac{1}{3}（整数のすぐ後ろの、整数どうしの分数。D6）→ @mixed(2,1,3)。計算エンジンが 7/3 にして読み方の行を出す
        const whole = /(?:^|[^\w.^_)\]}'])(\d+)\s*$/.exec(this.out)
        if (d === null && whole && /^\d+$/.test(a) && /^\d+$/.test(b)) {
          this.out = `${this.out.slice(0, this.out.length - whole[0].length + whole[0].indexOf(whole[1]))} @mixed(${whole[1]},${a},${b}) `
          return
        }
        this.out += d ?? `((${a})/(${b}))`
        return
      }
      case 'sqrt': {
        let n: string | null = null
        if (this.peek() === '[') {
          // \sqrt[n]{x}: [ ] の中を変換
          this.i++
          const saved = this.out
          this.out = ''
          while (this.i < this.toks.length && this.toks[this.i] !== ']') this.token(this.toks[this.i++])
          this.i++ // ']'
          n = this.out.trim()
          this.out = saved
        }
        const x = this.arg()
        // \sqrt[n]{x} は n 乗根 surd(x, n)（#165）: n が奇数で中身が実数なら実数の根（\sqrt[3]{-8} = −2）、
        // i のある行・ほかの n は主値 x^(1/n)（計算エンジンの functions.rs）。x^{1/3} は今までどおり主値
        this.out += n === null ? ` sqrt(${x})` : ` surd(${x},${n})`
        return
      }
      case 'left': {
        const d = this.toks[this.i++] ?? ''
        if (d === '(' && this.qPochhammer(this.i)) return
        if (OPENERS[d] === '[' && this.evaluationBracket(true)) return
        // ガウス記号 \left[x\right]（D6）
        if (OPENERS[d] === '[' && this.iversonBracket(true)) return
        if (OPENERS[d] === '[' && this.gaussBracket(true)) return
        // 内積 ⟨a, b⟩ と、ノルム ‖a‖
        if (d === '\\langle' || d === '<') {
          this.angleBrackets(true)
          return
        }
        if (d === '\\Vert' || d === '\\|' || d === '\\lVert') {
          const saved = this.out
          this.out = ''
          this.seq('\\right')
          if (this.toks[this.i] !== '\\right') throw new LatexError('括弧が閉じていません')
          this.i += 2
          const inner = this.out.trim()
          this.out = saved + this.normText(inner)
          return
        }
        // 点での値 \left. 式 \right|_{x=a, y=b} → @at(式, x, a, y, b)
        if (d === '.') {
          const saved = this.out
          this.out = ''
          this.seq('\\right')
          if (this.toks[this.i] !== '\\right') throw new LatexError('括弧が閉じていません')
          const close = this.toks[this.i + 1] ?? ''
          const bar = close === '|' || close === '\\vert' || close === '\\rvert'
          // 縦棒の評価 \left.F\right|_a^b・\left.F\right\vert_{x=a}^{x=b} は、評価の角括弧 \Bigl[F\Bigr]_a^b と同じ（文書 21 の RD7）
          const ends = bar ? limitsAt(this.toks, this.i + 1) : null
          if (ends?.sub?.length && ends.sup?.length) {
            const inner = this.out.trim()
            if (!inner) throw new LatexError('縦棒の前に評価する式を書いてください')
            this.i = ends.k
            this.out = saved + evaluationText(inner, ends.sub, ends.sup)
            return
          }
          if (bar && this.toks[this.i + 2] === '_') {
            const inner = this.out.trim()
            this.i += 3
            const sub = this.rawTokens()
            // = の無い \left.\mu\right|_{A} は、集合への制限（文書 28 の 2.6）
            this.out = sub.includes('=') ? `${saved} @at(${inner},${pointPairs(sub)}) ` : `${saved} @restrict(${inner},${setText(sub)}) `
            return
          }
          this.out = `${saved}(${this.out})`
          this.i += 2
          return
        }
        if (!(d in OPENERS)) throw new LatexError(`括弧 ${d} は使えません`)
        // 番号で並べた \left\{x_k\right\}_{k=0}^{n}（文書 28 の 2.2）
        if (d === '\\{' && this.indexedBraces(this.i - 2)) return
        // 集合の括弧 \left\{ 点 \mid 条件 \right\}
        if (d === '\\{' && this.setBuilder('\\right')) return
        // 波括弧の並び \left\{1,2,3\right\}（文書 13 の FN0）
        if (d === '\\{' && this.braceList('\\right')) return
        // ∈ のすぐ後の \left\{1,4,9\right\} は有限集合（有限集合の直積 \{1,2\}\times\{1,2\} の 2 つ目も。2026-12-08 の AB2a）
        if (d === '\\{' && FINITE_SET_PLACE.test(this.out.trimEnd())) {
          const saved = this.out
          this.out = ''
          this.seq('\\right')
          if (this.toks[this.i] !== '\\right') throw new LatexError('括弧が閉じていません')
          this.i += 2
          const inner = this.out.trim()
          this.out = `${saved}⦃${inner}⦄`
          return
        }
        // 小数部分 \left\{x\right\}（D6）
        if (d === '\\{' && this.fractionalPart('\\right')) return
        this.out += OPENERS[d]
        this.seq('\\right')
        if (this.toks[this.i] !== '\\right') throw new LatexError('括弧が閉じていません')
        const close = this.toks[this.i + 1] ?? ''
        this.i += 2 // \right と閉じ括弧
        // 半開区間 (0, 1]・[0, 1) は、閉じ括弧の形を残す（∈ の右で区間になる）
        this.out += close === ']' || close === '\\rbrack' ? ']' : OPENERS[d] === '[' && close !== ')' ? ']' : ')'
        if (OPENERS[d] === ' abs(') this.padicBar()
        return
      }
      case '{':
      case 'lbrace':
        if (this.indexedBraces(this.i - 1)) return
        // \{ 点 \mid 条件 \}（\left の無い集合の括弧）
        if (this.setBuilder(null)) return
        // 波括弧の並び \{1,2,3\}（文書 13 の FN0）
        if (this.braceList('\\}')) return
        // 条件が無ければ、\left\{ と同じく有限集合または引数の括弧。
        const finiteSet = FINITE_SET_PLACE.test(this.out.trimEnd())
        // 小数部分 \{x\}（D6。中身が 1 つの項のときだけ）
        if (!finiteSet && this.fractionalPart('\\}')) return
        this.out += finiteSet ? '⦃' : '('
        this.seq('\\}')
        if (this.peek() !== '\\}') throw new LatexError('括弧が閉じていません')
        this.i++
        this.out += finiteSet ? '⦄' : ')'
        return
      case 'mathbb': {
        const c = this.rawGroup(true)
        if (this.projectiveSpace(c)) return
        const sets: Record<string, string> = { R: 'ℝ', Z: 'ℤ', N: 'ℕ', C: 'ℂ', Q: 'ℚ' }
        if (c in sets) {
          this.out += this.restrictedSet(c, sets[c]) ?? sets[c]
          return
        }
        // 平均 \mathbb{E}[X]・分散 \mathbb{V}[X]・確率 \mathbb{P}(X\le1)（文書 25 の FV0）
        if (c === 'P' || c === 'E' || c === 'V') this.conditionBar(this.i)
        if (c === 'P' && this.probability(false)) return
        if (c === 'E' || c === 'V') {
          let k = this.i
          while (SPACES.has(this.toks[k] ?? '')) k++
          const span = bracketSpan(this.toks, k, ['[', '\\lbrack'])
          if (span) {
            this.i = span.next
            this.out += ` @${c === 'E' ? 'mean' : 'var'}(${new Converter(span.inner).run().trim()}) `
            return
          }
        }
        // そのほかの 1 文字は、ベクトルの名前（\vec{F}・\mathbf{F} と同じ名前。黒板太字は、手書きの太字の書き方）
        if (/^[A-Za-z]$/.test(c)) {
          this.out += ` {vec_${c}} `
          return
        }
        const n = engineNameOf('mathbb', c)
        if (c === 'RP') throw new LatexError('射影空間は \\mathbb{RP}^2 のように、次元を右上に書いてください')
        if (!n) throw new LatexError(`\\mathbb{${c}} はまだ使えません`)
        this.out += ` {${n}} `
        return
      }
      case 'mathbin': {
        // \mathbin{\lrcorner} は、間の取り方だけの指定
        this.out += ` ${this.arg()} `
        return
      }
      // リー微分の \pounds_X は \mathscr L_X と同じ
      case 'pounds':
        this.out += ' {scr_L}'
        return
      case 'mathcal':
      case 'mathscr':
      case 'mathfrak':
      case 'mathsf':
      case 'mathtt': {
        const c = this.rawGroup(true)
        // ラプラス変換 \mathcal{L}\left[f\right] → @laplace(t)(f)、逆変換 \mathcal{L}^{-1}\left[F\right] → @ilaplace(s)(F)（文書 8 の OD1）。
        // 括弧が続かない \mathcal{L} は、今までどおり名前
        if (name === 'mathcal' && c === 'L') {
          const lap = this.laplace()
          if (lap !== null) {
            this.out += lap
            return
          }
        }
        if (name === 'mathcal' && c === 'H') {
          const size = this.hausdorff()
          if (size !== null) {
            this.out += size
            return
          }
        }
        const n = engineNameOf(name, c)
        if (!n) throw new LatexError(`\\${name}{ } の中には、英字を 1 つ書いてください`)
        this.out += ` {${n}} `
        return
      }
      case 'bar':
      case 'overline': {
        // 共役（計画 M13）。中に集合の記号があれば閉包 @cl(…)（文書 11 の BD3）。名前だけの \overline{A} は conj(A) のまま、
        // 計算エンジンが「A が集合なら閉包」と読み分ける
        if (this.barName()) return
        const written = this.arg().trim()
        // 標本平均の名前 \bar x（barredMeans.ts）
        if (NAMED_SUBSCRIPTS.has(`bar ${written}`)) {
          this.out += ` {bar_${written}} `
          return
        }
        // 1 要素の集合の閉包 \overline{\{y\}}（小数部分の共役を書く人はいない。文書 42 の D2）
        const single = bracesAreSets ? singleBrace(written) : undefined
        // 条件の集合の閉包 \overline{\{x^2+y^2<1\}}（括弧の中が関係なら、数の式の共役でない）
        const condition = bracesAreSets && single === undefined && /^\((?=[^()]*(?:\([^()]*\)[^()]*)*[<>≤≥=]).*\)$/.test(written) && splitOutside(written, (c) => c === ',')?.length === 1 ? written.slice(1, -1).trim() : undefined
        const inner = condition !== undefined ? `⦃${condition}⦄` : single === undefined ? written : `⦃${single}⦄`
        // 片方だけ丸い括弧 [0,1) は、いつも区間。[0,1] は、保存した行では数の並び（文書 26 の SN22）
        const interval = isIntervalText(inner) && (bracesAreSets || inner[0] === '(' !== inner.endsWith(')'))
        this.out += interval || /[⦃∣∪∩∖△∂∁ᶜ∅]|@(cl|interior|ext|rel\w+)\b|^[ℝℤℕℚ]$/.test(inner) ? ` @cl(${inner}) ` : ` conj(${inner}) `
        return
      }
      case 'langle':
        // \left の無い ⟨a, b⟩（D16）
        this.angleBrackets(false)
        return
      case 'binom':
      case 'dbinom':
      case 'tbinom': {
        const n = this.arg()
        const k = this.arg()
        this.out += ` nCr(${n},${k}) `
        return
      }
      case 'boxed':
        this.out += `(${this.arg()})`
        return
      case 'underline': {
        // 下の和 \underline{S}(f,Δ)・内容積 \underline{J}(A)（文書 28）: 名前 {under_S}
        const inner = this.rawTokens().filter((x) => !SPACES.has(x))
        if (inner.length !== 1 || !/^[A-Za-z]$/.test(inner[0])) throw new LatexError('\\underline は、\\underline{S} のように文字 1 つか、\\underline{\\int_a^b} の形で書いてください')
        this.out += ` {under_${inner[0]}} `
        return
      }
      case 'upperint':
      case 'lowerint':
        this.outerIntegral(name === 'upperint' ? 'upint' : 'lowint')
        return
      case 'underbrace':
      case 'overbrace': {
        // 中身だけ読む（下・上の注釈は捨てる）。同じ項を並べた 1+1+⋯+1・x⋅x⋯x・11⋯1 は、注釈の個数だけ
        const body = this.arg()
        let copies: string | null = null
        if (this.peek() === '_' || this.peek() === '^') {
          this.i++
          copies = repeatedCopies(body, this.rawTokens())
        }
        this.out += copies ?? `(${body})`
        return
      }
      case 'operatorname':
      case 'mathrm':
      case 'text':
      case 'mathit':
      case 'mathbf': {
        // \operatorname*{ess\,sup} の * は、下付きの置き場所の指定
        if (name === 'operatorname' && this.peek() === '*') this.i++
        const dots = this.insideDots()
        // 中身は名前の文字だけを取り出す。数式キーボードから入れると
        // \operatorname{\mathrm{Im}} のように命令が入れ子になることがあるため、命令名と {} を取り除く
        const s = this.rawGroup(true)
        // 太字の 1 文字 \mathbf{F} はベクトルの名前（\vec{F} と同じ名前。F とは別）
        if (name === 'mathbf' && /^[A-Za-z]$/.test(s)) {
          this.out += ` {vec_${s}} ${"'".repeat(dots)}`
          return
        }
        // k 次元の体積 \operatorname{Vol}_2(P) は、\mathcal H^2(P) と同じ
        if ((s === 'vol' || s === 'Vol') && this.peek() === '_') {
          const { sub, sup, k } = limitsAt(this.toks, this.i - 1)
          const digit = sub?.filter((t) => !SPACES.has(t)).join('') ?? ''
          const args = !sup && /^[2-9]$/.test(digit) ? bracketSpan(this.toks, this.skipSpaces(k), ['(']) : null
          if (args) {
            this.i = args.next
            this.out += ` {${({ 2: 'area', 3: 'volume' } as Record<string, string>)[digit] ?? `Vol_${digit}`}}(${setText(args.inner)}) `
            return
          }
        }
        // 体積の形式 \mathrm{vol}・\mathrm{vol}_g（文書 39 の WF4。集合の体積 \mathrm{vol}(V) は今までどおり）
        if (s === 'vol' && !['(', '\\left'].includes(this.peek() ?? '')) {
          this.out += ' {vol}'
          return
        }
        // リッチ・リーマンの曲率 \mathrm{Ric}_{ij} は、\operatorname{Ric}_{ij} と同じ
        if (name === 'mathrm' && (s === 'Ric' || s === 'Riem')) {
          this.out += ` {${s}}`
          return
        }
        // 縦棒 1 本の条件 \operatorname{Var}(X|Y)（文書 36 の RG1）
        if (s === 'Var') this.conditionBar(this.i)
        // 指示関数 \mathbf{1}_A(x)（文書 21 の RD3）
        if (name === 'mathbf' && s === '1' && this.peek() === '_') {
          this.indicatorName()
          return
        }
        // 欠測 \mathrm{NA}・\text{NA}（NA と続けて打った文字は N·A のまま。計算エンジンの missing.rs）
        if (s === 'NA' && name !== 'mathbf' && name !== 'mathit') {
          this.out += ' {NA} '
          return
        }
        // 角の単位 \mathrm{rad}・\text{rad} は 1（\frac{\pi}{2}\,\mathrm{rad} = π/2。文書 21 の RD5）
        if (s === 'rad' && name !== 'mathbf') {
          this.out += this.afterValue() ? ' ' : ' 1 '
          return
        }
        // 本質的な上限・下限 ess sup f・ess sup_{[0,1]} f（文書 28 の 2.7a）
        if ((name === 'operatorname' || name === 'mathrm') && (s === 'esssup' || s === 'essinf')) {
          this.essential(s)
          return
        }
        // 多重対数 \operatorname{Li}_s(z) → polylog(s,z)（文書 21 の RD2。添字が次数。添字の無い Li(s, z) は今のまま）
        if ((name === 'operatorname' || name === 'mathrm') && s === 'Li' && this.peek() === '_') {
          this.i++
          const order = this.arg().trim()
          while (SPACES.has(this.peek() ?? '')) this.i++
          const paren = bracketSpan(this.toks, this.i, ['('])
          const z = paren && new Converter(paren.inner).run().trim()
          if (!paren || !order || !z) throw new LatexError('\\operatorname{Li}_s の後には (z) を書いてください（例: \\operatorname{Li}_2(x)）')
          this.i = paren.next
          this.out += ` polylog(${order},${z}) `
          return
        }
        // 集合の境界・閉包・内部・外部 bd A・cl A・int A・ext A（文書 11 の BD3。int は積分 \int とは別の内部）
        if (name === 'operatorname' || name === 'mathrm') {
          const topology: Record<string, string> = { bd: '∂', Bd: '∂', cl: '@cl', Cl: '@cl', int: '@interior', Int: '@interior', ext: '@ext', Ext: '@ext' }
          if (s in topology) {
            // 部分空間 Y の中での閉包・内部・境界・外部 \operatorname{int}_{Y}A（文書 26 の SN22）
            if (this.peek() === '_') {
              this.i++
              const space = this.arg().trim()
              if (!/^([A-Za-z]\w*|\{\w+\})$/.test(space) && !isSpaceText(space)) throw new LatexError(`\\operatorname{${s}} の下付きには、部分空間を集合の名前か区間で書いてください（例: \\operatorname{${s}}_{Y}A）`)
              this.out += ` ${RELATIVE[topology[s]]}(${space}) `
              return
            }
            this.out += ` ${topology[s]} `
            return
          }
        }
        // 順序の集合（文書 13 の PO0）: 上界・下界の集合 ub(S)・lb(S)、極大元・極小元 maximal(S)・minimal(S)。下付きは順序の関係（ub_{R}(S)）
        if ((name === 'operatorname' || name === 'mathrm') && ['ub', 'lb', 'maximal', 'minimal'].includes(s)) {
          const rel = this.orderRelation(`${s}`)
          // lb は ISO の二進対数 log₂ でもある（D5）。括弧も名前も続かない \operatorname{lb}8 は log₂ 8。
          // 括弧・名前の引数は、計算エンジンが引数で分ける（集合なら下界、数の式なら ln x / ln 2）
          const save = this.i
          const arg = this.orderArgument()
          if (arg === null && s === 'lb' && rel === null) {
            this.i = save
            this.out += ' @logbase(2) '
            return
          }
          if (arg === null) throw new LatexError(`${s} の後には、${s}(S) のように集合を括弧に入れて書いてください`)
          this.out += ` @${s}(${arg}${rel === null ? '' : `,${rel}`}) `
          return
        }
        // エピグラフ・ハイポグラフ（文書 13 の PO1・D16）: epi f → {(x, y) ∣ y ≥ f(x)}、hypo f → ≤ に開くだけ。引数は 1 変数の関数の名前
        if ((name === 'operatorname' || name === 'mathrm') && (s === 'epi' || s === 'hypo')) {
          const f = this.orderArgument()?.trim() ?? null
          if (f === null || !/^[\p{L}][\p{L}\d_]*$/u.test(f)) throw new LatexError(`${s} の後には、${s} f のように関数の名前を書いてください`)
          this.out += ` ⦃(x,y)∣y${s === 'epi' ? '>=' : '<='}${f}(x)⦄ `
          return
        }
        // 最小公倍数・最大公約数（計画 M13）
        if (s === 'lcm' || s === 'gcd') {
          this.out += ` ${s} `
          return
        }
        // 張る空間 span{v₁, …, v_k} → @span(v₁, …, v_k)（文書 23 の ST4・D11）。列が v_i の行列の像と同じ図・説明（1 本でも直線。虚部と読まない）。
        // 中身は組・ベクトルの名前・スライダーの文字を含む成分。dim span{…} は階数
        if ((name === 'operatorname' || name === 'mathrm') && (s === 'span' || s === 'Span')) {
          while (SPACES.has(this.peek() ?? '')) this.i++
          // 丸括弧の span(1, x)（関数の並び）も。数だけの span(1, 2) は、1 本のベクトルとも読めるので受けない
          const round = bracketSpan(this.toks, this.i, ['('])
          const brace = braceSpan(this.toks, this.i) ?? (round && round.inner.some((t) => /^[A-Za-z(]$|^\\(?:left|sin|cos|exp|ln|sqrt|sinh|cosh)$/.test(t)) ? round : null)
          if (!brace) throw new LatexError('span の後には、span\\{v_1, v_2\\} のように、ベクトルを波括弧に入れて並べてください')
          const parts = splitTop(brace.inner, (t) => t === ',').map((p) => new Converter(p).run().trim())
          if (parts.some((p) => p === '')) throw new LatexError('span\\{…\\} の中に、ベクトルをカンマで区切って書いてください')
          this.i = brace.next
          this.out += ` @span(${parts.join(',')}) `
          return
        }
        // 像 im A・Image A・range A（Im A と同じ。引数がスカラーなら虚部）
        if (['im', 'Image', 'image', 'Ran', 'ran', 'range'].includes(s)) {
          this.out += ' Im '
          return
        }
        // 固有値・固有空間 eig A（Eig・Eigen も）
        if (['eig', 'Eig', 'eigen', 'Eigen'].includes(s)) {
          this.out += ' @eig '
          return
        }
        // テイラー多項式 Taylor(f, x, a, n)・Taylor(f, (x, y), (a, b), n)
        if (s === 'Taylor' || s === 'taylor') {
          this.out += ' @taylor '
          return
        }
        // Res(f, a)・Res(f(z); z = a) も同じ（文字は f の中の z・w・s）
        if (s === 'Res' || s === 'res') {
          const paren = bracketSpan(this.toks, this.skipSpaces(this.i), ['(', '['])
          const parts = paren === null ? [] : splitTop(paren.inner, (t) => t === ',' || t === ';')
          // 文字を 3 つ目に書いた終結式 Res(f, g, x)
          if (paren !== null && parts.length === 3 && parts.every((p) => p.length > 0) && /^[A-Za-z]$/.test(parts[2].filter((t) => !SPACES.has(t)).join(''))) {
            this.i = paren.next
            this.out += ` @resultant(${parts.map((p) => new Converter(p).run().trim()).join(';')}) `
            return
          }
          if (paren !== null && parts.length === 2 && parts.every((p) => p.length > 0)) {
            const eq = splitTop(parts[1], (t) => t === '=')
            if (eq.length === 1 && isResultant(parts[0], parts[1])) {
              this.i = paren.next
              this.out += ` @resultant(${new Converter(parts[0]).run().trim()};${new Converter(parts[1]).run().trim()}) `
              return
            }
            const v = eq.length === 2 ? new Converter(eq[0]).run().trim() : (['z', 'w', 's'].find((c) => parts[0].includes(c)) ?? 'z')
            this.i = paren.next
            this.out += ` (@res(${v},${new Converter(eq[eq.length - 1]).run().trim()}) (${new Converter(parts[0]).run().trim()})) `
            return
          }
        }
        // 留数 Res_{z=a} f → @res(z,a) f（文書 6 の Z3。中身は直後の項）
        if ((s === 'Res' || s === 'res') && this.peek() === '_') {
          this.i++
          const eq = splitTop(this.rawTokens(), (t) => t === '=')
          // 文字を書いた終結式 Res_x(f, g)
          const paren = bracketSpan(this.toks, this.skipSpaces(this.i), ['(', '['])
          const pair = paren === null ? [] : splitTop(paren.inner, (t) => t === ',')
          if (paren !== null && eq.length === 1 && eq[0].length === 1 && /^[A-Za-z]$/.test(eq[0][0]) && pair.length === 2 && pair.every((p) => p.length > 0)) {
            this.i = paren.next
            this.out += ` @resultant(${pair.map((p) => new Converter(p).run().trim()).join(';')};${eq[0][0]}) `
            return
          }
          // 点だけの Res_{i} f・Res_∞ f の文字は z
          const v = eq.length === 2 ? new Converter(eq[0]).run().trim() : 'z'
          const a = eq.length <= 2 ? new Converter(eq[eq.length - 1]).run().trim() : ''
          if (!/^[A-Za-z]$/.test(v) || a === '') throw new LatexError('留数は Res_{z=a} f の形で、下に z = a を書いてください')
          this.out += ` @res(${v},${a}) `
          return
        }
        // 回転数 ind_γ(a) → @ind(経路; a)（文書 6 の Z3。経路は複素積分の経路と同じ書き方: |z| = 1・{e^{it} | 0 ≤ t ≤ 2π}・0 → 1 → i → 0・名前）
        if ((s === 'ind' || s === 'Ind') && this.peek() === '_') {
          this.i++
          const sub = this.rawTokens()
          const arg = bracketSpan(this.toks, this.i, ['('])
          if (arg === null) throw new LatexError('回転数は ind_γ(a) の形で、点 a を括弧に入れて書いてください')
          this.i = arg.next
          const path = complexPathOf(sub)
          let p: string
          if (path !== null && 'points' in path) p = `[${path.points.map((t) => new Converter(t).run().trim()).join(',')}]`
          else if (path !== null) p = new Converter(sub).run().trim()
          else {
            const regions = regionsOf(sub, ['z'], 1)
            if (regions.length !== 1) throw new LatexError('回転数の経路は、1 つの閉じた曲線にしてください')
            p = regions[0]
          }
          this.out += ` @ind(${p}; ${new Converter(arg.inner).run().trim()}) `
          return
        }
        // 経路の名前を括弧に入れた \operatorname{ind}(c,0) は ind_c(0) と同じ（経路 c は、名前の 1 文字か番号つき）
        if (name === 'operatorname' && (s === 'ind' || s === 'Ind') && this.peek() !== '_') {
          const arg = bracketSpan(this.toks, this.i, ['('])
          const parts = arg === null ? [] : splitTop(arg.inner, (t) => t === ',')
          const path = parts.length === 2 ? new Converter(parts[0]).run().trim() : ''
          if (arg !== null && /^(?:[A-Za-z]|\{\w+\})(?:_\(?\w+\)?)?$/.test(path)) {
            this.i = arg.next
            this.out += ` @ind(${path}; ${new Converter(parts[1]).run().trim()}) `
            return
          }
        }
        // 対角化・ジョルダン標準形・グラム・シュミット（文書 8 の LA1。1 行にそれだけ。今の道では固有値・固有空間・正規直交にしたベクトルを描く）
        // 内積を添字に書いた gramschmidt_H(…) は、ほかの命令と同じ {gramschmidt_H}(…)（文書 37 の LN6）
        if (name === 'operatorname' && ['diagonalize', 'jordan', 'gramschmidt'].includes(s) && !(s === 'gramschmidt' && this.peek() === '_')) {
          this.out += ` @${s} `
          return
        }
        // 辺の貼り合わせ \operatorname{surface}\left(aba^{-1}b^{-1}\right) → @surface(97,98,-97,-98)（文書 1 の U1。文字コード、逆向きは負）
        if (name === 'operatorname' && s === 'surface') {
          this.out += ` @surface(${this.surfaceWord().join(',')}) `
          return
        }
        // 論理回路の記法の最小項・最大項・ドントケアの番号（文書 9 の BL1。booleanLatex が作る）
        if (name === 'operatorname' && ['minterms', 'maxterms', 'dontcare', 'fsm'].includes(s)) {
          this.out += ` @${s} `
          return
        }
                // 形を指定する命令（文書 8 の SC2）: factor(…)・expand(…)・apart(…)。グラフは中身そのもの、厳密値の道が形を変えて出す
        if (name === 'operatorname' && ['factor', 'expand', 'apart'].includes(s)) {
          this.out += ` @${s} `
          return
        }
        // 停留点（∇f = 0 の点）を求めて分類する crit f
        if (s === 'crit' || s === 'Crit') {
          this.out += ' @crit '
          return
        }
        // 管 \operatorname{tube}(γ, r)・絡み数 \operatorname{lk}(γ₁, γ₂)（文書 1 の U3。1 行にそれだけ）
        if (name === 'operatorname' && ['cobweb', 'orbit', 'orbitpoints', 'escape', 'newton', 'iterate', 'converge', 'lsystem', 'ifs', 'recurrence', 'bifurcation', 'apollonius', 'menger', 'mandelbulb', 'weierstrass', 'fourier', 'epicycles', 'locus', 'envelope', 'tube', 'lk'].includes(s)) {
          this.out += ` @${s} `
          return
        }
        // 図形の関数（軌跡の L1）: 中点・内分・重心・距離・垂線の足・対称点・回転・2 直線の交点・外心・内心・垂心
        // 双曲幾何（文書 3 の Y0）: 測地線・線分・多角形・円（1 行にそれだけ）と、距離・角（式の中で使える）
        if (name === 'operatorname' && HYPERBOLIC_FUNCTIONS.includes(s)) {
          this.out += ` @${s} `
          return
        }
        if (name === 'operatorname' && GEOMETRY_FUNCTIONS.includes(s)) {
          this.out += ` @${s} `
          return
        }
        // 行列の演算子の名前
        if (['tr', 'rank', 'det', 'ker', 'dim'].includes(s)) {
          this.out += ` @${s} `
          return
        }
        // ベクトル場の演算子の名前
        if (name === 'operatorname' && ['grad', 'div', 'rot', 'curl'].includes(s)) {
          this.out += ` @${s === 'curl' ? 'rot' : s} `
          return
        }
        // ヘヴィサイド関数 \operatorname{H}(t)（文書 8 の OD1 の続き）。斜体の H(t) は文字 H と括弧の積のまま
        if ((name === 'operatorname' || name === 'mathrm') && s === 'H') {
          this.out += ' heaviside '
          return
        }
        // 短い別名（D4）: \operatorname{sh}・\mathrm{tg}・\operatorname{Arg}・\operatorname{Ai} など
        if ((name === 'operatorname' || name === 'mathrm') && Object.hasOwn(OPERATOR_ONLY_ALIASES, s)) {
          this.out += ` ${OPERATOR_ONLY_ALIASES[s]} `
          this.bareFrom = this.i
          return
        }
        // 知らない名前（D3）: 2 文字以上で計算エンジンの表に無い \operatorname{名前} は、文字の積に割らずに 1 つの名前 {名前}
        // （\operatorname{sech} が sec·h になっていた）。定義していなければ「名前(x) の定義を追加」と近い名前の案内（params.ts）
        if (name === 'operatorname' && /^[A-Za-z][A-Za-z0-9]+$/.test(s) && !ENGINE_NAME_SET.has(s)) {
          this.out += ` {${s}} `
          return
        }
        this.out += s === 'e' || s === 'i' ? s : ` ${s} `
        if (s.length > 1 && ENGINE_NAME_SET.has(s)) this.bareFrom = this.i
        return
      }
      case 'lim': {
        const { sub, sup, k } = limitsAt(this.toks, this.i - 1)
        // 多変数の極限 \lim_{(x,y)\to(a,b)}（文書 2 の X0。D8）
        const multi = multiLimitApproach(sub, sup)
        if (multi?.condition) {
          this.i = k
          this.out += ` @mlimon((${multi.variables.join(',')}),(${multi.targets.join(',')});${multi.condition}) `
          return
        }
        if (multi) {
          this.i = k
          this.out += ` @mlim((${multi.variables.join(',')}),(${multi.targets.join(',')})) `
          return
        }
        const { variable, target, side, sequence, condition } = limitApproach(sub, sup, true)
        this.i = k
        // 近づき方の条件 h ∈ E・h ∈ ℂ・x ≠ a（計算エンジンの derivatives/along.rs）
        if (condition) {
          if (side || !LIMIT_VARIABLE.test(variable)) throw new LatexError('近づき方の条件（x ∈ E など）は、x → a の形の極限に書いてください')
          this.out += ` @limon(${variable},${target};${condition}) `
          return
        }
        // → の左が式 \lim_{2x\to1}・\lim_{x^2\to0^+}（文書 2 の X5。D12）: 左の式が近づく先に近づく近づき方すべて。
        // 変数（左の式の文字のうち、定義・パラメータでないもの）は計算エンジンが決める
        if (!LIMIT_VARIABLE.test(variable)) {
          if (sequence) throw new LatexError('→ の左が式の極限には、n ∈ ℕ の条件は付けられません')
          this.out += ` @mlim((${variable}),(${target})${side ? ',' + side : ''}) `
          return
        }
        // ベクトルの名前の変数 \lim_{\mathbf x\to\mathbf a}（文書 2 の X6。D13）: 多変数の極限。成分の数は、計算エンジンが近づく先
        // （組・ベクトルの名前。\mathbf 0 なら中身の f(\mathbf x) の引数の数）から決める
        if (/^\{vec_[A-Za-z]\}$/.test(variable)) {
          if (side || sequence) throw new LatexError('多変数の極限には、片側の向き（⁺・⁻）は付けられません')
          this.out += ` @mlim(${variable},${target}) `
          return
        }
        this.out +=` @${sequence ? 'seqlim' : 'lim'}(${variable},${target}${side ? ',' + side : ''}) `
        return
      }
      case 'limsup':
      case 'liminf': {
        // 上極限・下極限 \limsup_{n\to\infty} a_n → @limsup(n,∞) a_n（\lim と同じ下付き。\overline{\lim}・\varlimsup も。文書 21 の RD14・D22）
        const { sub, sup, k } = limitsAt(this.toks, this.i - 1)
        // 下を省いた \limsup A_n は、中身の初めの添字の文字で n → ∞（文書 42 の ST2）
        const index = sub === null && sup === null ? firstIndex(this.toks.slice(k)) : null
        const { variable, target, side } = index !== null ? { variable: index, target: '∞', side: 0 } : limitApproach(sub, sup)
        if (!LIMIT_VARIABLE.test(variable)) throw new LatexError(`${name === 'limsup' ? '上極限' : '下極限'}の下には、n → ∞・x → a の形で 1 つの変数を書いてください`)
        this.i = k
        this.out += ` @${name}(${variable},${target}${side ? ',' + side : ''}) `
        return
      }
      case 'sum':
      case 'prod':
      case 'bigcup':
      case 'bigcap':
      case 'bigvee':
      case 'bigwedge': {
        // \sum_{n=1}^{10} → @sum(n,1,10)。中身は直後の項（計算エンジンの解析器が決める）。
        // 上が無ければ集合の上: \sum_{n\in S}・\sum_{1\le n\le10,\ …}・\sum_{d\mid12} → @sumset(n; 条件)。
        // \bigcup・\bigcap（\bigvee・\bigwedge）は、どちらの形も @bigcup(k; 条件)
        let lo: string | null = null
        let hi: string | null = null
        while (LIMIT_SCRIPTS.has(this.peek() ?? '')) {
          const t2 = this.toks[this.i++]
          if (t2 === '_') lo = this.indexSubscript()
          else if (t2 === '^') hi = this.arg()
        }
        const big = name.startsWith('big')
        // 下付きの無い \sum x_i は、中身の番号の文字で（範囲は、計算エンジンが x の成分の数から決める）
        if (!big && lo === null && hi === null) lo = firstIndex(this.toks.slice(this.i))
        const sym = name === 'sum' ? 'Σ' : name === 'prod' ? 'Π' : name === 'bigcup' ? '⋃' : name === 'bigcap' ? '⋂' : name === 'bigvee' ? '⋁' : '⋀'
        // 下付きの無い \bigcup F・\bigcap\{I\mid …\} は、集合の集まりの要素のすべての和・共通部分（文書 34 の NS5）
        if (big && lo === null && hi === null && (name === 'bigcup' || name === 'bigcap')) {
          this.out += name === 'bigcup' ? ' @cupof ' : ' @capof '
          return
        }
        // 添字は 1 つか、カンマで並べた複数（\sum_{x,y,z=0}^{n} は x・y・z それぞれ 0〜n の 3 重の和）
        // 多重指数の和 \sum_{|\alpha|\le N}・\sum_{|\alpha|=k}・\sum_{|\alpha|=0}^{N}（ギリシャ文字だけ。core/src/derivatives/repeated.rs）
        const multi = name === 'sum' ? lo?.match(/^\s*abs\s*\(\s*(\{(?:alpha|beta|gamma|kappa)\}|mu|nu)\s*\)\s*(<=|<|=)\s*(.+?)\s*$/) : null
        if (multi && !/[<>=]/.test(multi[3]) && (hi === null || multi[2] === '=')) {
          const top = multi[2] === '<' ? `(${multi[3]})-1` : multi[3]
          this.out += ` @multisum(${multi[1]},${multi[2] === '=' ? multi[3] : 0},${hi ?? top}) `
          return
        }
        // ギリシャ文字の番号 \sum_{\alpha=1}^{2} は {alpha}
        const m = lo?.match(/^\s*((?:[A-Za-z]\w*'*|\{\w+\}(?:_\d+)?)(?:\s*,\s*(?:[A-Za-z]\w*'*|\{\w+\}(?:_\d+)?))*)\s*=(.+)$/)
        const idx = m ? m[1].split(',').map((v) => v.trim()) : []
        if (lo !== null && (hi === null || big) && !(m && hi !== null)) {
          // 集合の上: 添字は「n ∈ …」「(m,n) ∈ …」「d ∣ …」の左、または連鎖 a ≤ n ≤ b の真ん中
          const plain = indexConditions(big ? lo.trim() : fibreIndex(colonIndex(lo.trim())), sym, big)
          const several = rangedIndices(plain)
          const solved = big || several.length > 0 ? null : solvedIndices(plain)
          const cond = solved?.cond ?? plain
          const inner = solved?.names.filter((n) => !this.sumIndices.has(n)) ?? []
          if (solved && inner.length > 0) solved.names = inner
          // 名前を並べた \sum_{i,j\in S} は、組の添字 @sumset((i,j); i,j∈S)（名前ごとの ∈ は計算エンジンが開く。2026-12-08 の AB2a）
          const listed = cond.match(/^\s*([A-Za-z]\w*(?:\s*,\s*[A-Za-z]\w*)+)\s*[∈∉]/)?.[1].split(',').map((n) => n.trim())
          const op = big ? (name === 'bigcup' || name === 'bigvee' ? 'bigcup' : 'bigcap') : name === 'sum' ? 'sumset' : 'prodset'
          // 添字の文字だけ（\prod_p・\sum_p）は、条件の無い ⊤（文書 19 の EL14。p を素数と読む慣習（D22）は計算エンジンが決める）
          if (hi === null && /^[A-Za-z]'*$/.test(cond)) {
            this.out += ` @${op}(${cond}; ⊤) `
            return
          }
          // 範囲の無い \sum_{i,j,k}\varepsilon_{ijk}…（文書 35 の DT1。番号の範囲は、計算エンジンが行列の大きさから決める）
          if (hi === null && !big && /^[A-Za-z]'*(?:\s*,\s*[A-Za-z]'*)+$/.test(cond)) {
            this.out += ` @${op}((${cond.replace(/\s+/g, '')}); ⊤) `
            return
          }
          // 続けて書いた番号 \sum_{ijk}・ギリシャ文字の \sum_{\alpha,\beta}・\sum_{i_1,i_2}（範囲は、計算エンジンが行列・テンソルの大きさから決める）
          const letters = hi === null && !big ? indexLetters(cond) : null
          if (letters !== null) {
            this.out += ` @${op}(${letters.length > 1 ? `(${letters.join(',')})` : letters[0]}; ⊤) `
            return
          }
          // \bigcup_{r>0}\bigcap_{r<t} の内側で動くのは、外の r でないほう
          const pair = big ? /^\s*([A-Za-z]\w*|\{\w+\})\s*(?:<=|<|>=|>)\s*([A-Za-z]\w*|\{\w+\})\s*$/.exec(cond) : null
          const v =
            (pair && pair[1] === this.outerIndex && pair[2] !== this.outerIndex ? pair[2] : undefined) ??
            (listed && new Set(listed).size === listed.length ? `(${listed.join(',')})` : undefined) ??
            (several.length > 0 ? `(${several.join(',')})` : undefined) ??
            (solved ? (solved.names.length > 1 ? `(${solved.names.join(',')})` : solved.names[0]) : undefined) ??
            cond.match(/^\s*(\([^)]*\)|[A-Za-z]\w*)\s*[∈∉∣⊆⊂⊊]/)?.[1] ??
            // 平方の約数 \sum_{d^2\mid n}
            (big ? undefined : cond.match(/^\s*([A-Za-z])\s*\^\(\d+\)\s*∣/)?.[1]) ??
            // 空でない部分集合を動く和 \sum_{\emptyset\ne J\subseteq S}（文書 21 の RD14。計算エンジンが部分集合を並べる）
            cond.match(/^\s*∅\s*≠\s*([A-Za-z]\w*)\s*[⊆⊂⊊]/)?.[1] ??
            cond.match(/^[^,]*?(?:<=|<|>=|>)\s*([A-Za-z]\w*)\s*(?:<=|<|>=|>)/)?.[1] ??
            cond.match(/^\s*([A-Za-z]\w*)\s*(?:<=|<|>=|>)/)?.[1] ??
            // 近づく先のまわり \bigcup_{0<|t-a|<r}・\bigcup_{|t|<r}（集合の極限の定義。文書 34）
            (big ? cond.match(/^\s*(?:0\s*<\s*)?abs\(\s*([A-Za-z]\w*|\{\w+\})\s*(?:[-+][^()]*)?\)\s*(?:<=|<)/)?.[1] : undefined) ??
            // ギリシャ文字の \bigcap_{\varepsilon>0}
            (big ? (cond.match(/^\s*(\{\w+\})\s*(?:∈|<=|<|>=|>)/) ?? cond.match(/^[^,]*?(?:<=|<|>=|>)\s*(\{\w+\})\s*(?:<=|<|>=|>)/))?.[1] : undefined) ??
            // 格子の上の和 \sum_{\omega\in\Lambda\setminus\{0\}}（core の complex_rows/elliptic.rs）
            (big ? undefined : cond.match(/^\s*(\{\w+\})\s*∈/)?.[1]) ??
            // 範囲を外の添字に任せた \prod_{j\ne i}（計算エンジンが、外の i と同じ範囲と読む。文書 33 の TI10）
            cond.match(/^\s*([A-Za-z]\w*)\s*≠\s*[A-Za-z]\w*\s*$/)?.[1] ??
            // 方程式の根を動く \sum_{z^3=8}・\sum_{\zeta^3=1}
            (big ? undefined : rootIndex(cond)) ??
            // 1 の n 乗根を動く \sum_{z^n=1}（文書 44）
            (big ? undefined : cond.match(/^\s*([A-Za-z])\^\([^=]*\)\s*=\s*1\s*$/)?.[1]) ??
            // 0 を除く整数の全体 \sum_{n\ne0}・\sum_{(m,n)\ne(0,0)}（下で「整数を動く」を足す）
            (big ? undefined : cond.match(/^\s*(\([A-Za-z]\s*,\s*[A-Za-z]\)|[A-Za-z])\s*≠\s*(?:-?\d+|\(\s*-?\d+\s*,\s*-?\d+\s*\))\s*$/)?.[1]) ??
            // 名前を並べた \sum_{m,n\ge1}
            (big ? undefined : cond.match(/^\s*([A-Za-z](?:\s*,\s*[A-Za-z])+)\s*(?:>=|>)[^<>=≠]+$/)?.[1].replace(/^(.*)$/, '($1)')) ??
            // 素数の条件が先の \prod_{p\ \text{素数}}（indexSubscript が isprime(p)=1 にしたもの）
            cond.match(/^\s*isprime\s*\(\s*([A-Za-z]\w*)\s*\)/)?.[1] ??
            // 偶数・奇数が先の \sum_{k\text{ even},\,k\ge0}
            cond.match(/^\s*mod\s*\(\s*([A-Za-z]\w*)\s*,2\)=[01]\s*,/)?.[1]
          if (!v) throw new LatexError(`${sym} の下に、n ∈ S や 1 ≤ n ≤ 10 のように添字を書いてください`)
          const names = v.replace(/[()\s]/g, '').split(',')
          const many = names.length > 1 && !big
          const range = many ? /^\s*[A-Za-z](?:\s*,\s*[A-Za-z])+\s*((?:>=|>)[^<>=≠]+)$/.exec(cond)?.[1] : undefined
          const free = !big && /^\s*(?:\([A-Za-z]\s*,\s*[A-Za-z]\)|[A-Za-z])\s*≠\s*(?:-?\d+|\(\s*-?\d+\s*,\s*-?\d+\s*\))\s*$/.test(cond)
          const full = range !== undefined ? names.map((x) => `${x}∈ℤ,${x}${range}`).join(',') : free ? `${names.map((x) => `${x}∈ℤ`).join(',')},${cond.trim()}` : cond
          this.out += ` @${op}(${v}; ${full}) `
          this.outerIndex = big ? v : undefined
          if (!big) for (const n of v.replace(/[()\s]/g, '').split(',')) this.sumIndices.add(n)
          return
        }
        // 添字の無い \bigwedge V は、外積代数の全体（文書 40）。右が空間かどうかは、計算エンジンが見る
        if (name === 'bigwedge' && lo === null && hi === null) {
          this.out += ' {Lambda} '
          return
        }
        // 外冪 \bigwedge^{p} V（下付きなし。文書 21 の RD14）: 抽象の記号なので、計算エンジンが「計算できません」と言う
        if (name === 'bigwedge' && lo === null && hi !== null) {
          this.out += ` @wedgepow(${hi.trim()}) `
          return
        }
        if (big) {
          // \bigcup_{k=1}^{3} → @bigcup(k; 1<=k<=3)
          if (!m || hi === null || hi.trim() === '') throw new LatexError(`${sym} の下と上に、k=1 と 3 のように添字の範囲を書いてください`)
          const op = name === 'bigcup' || name === 'bigvee' ? 'bigcup' : 'bigcap'
          const [first, ...rest] = topCommas(m[2])
          const from = first.trim()
          const top = hi.trim()
          // 下の端が −∞ なら整数の全部か、上の端まで
          const range = (v: string) => (from === '-∞' ? `${v}∈ℤ${/^\+?∞$/.test(top) ? '' : `,${v}<=${top}`}` : `${from}<=${v}<=${top}`)
          for (const v of idx) this.out += ` @${op}(${v}; ${[range(v), ...rest.map((c) => c.trim())].join(',')}) `
          return
        }
        if (!m) throw new LatexError(`${sym} の下に n=1 の形で書いてください`)
        if (hi === null || hi.trim() === '') throw new LatexError(`${sym} の上に終わりの値を書いてください`)
        // 下の行に条件を足した \sum_{\substack{j=1\\j\ne i}}^{n}・\sum_{k=1,\,k\text{ 奇数}}^{n} は、条件の付いた添字の集合（文書 33 の TI10）
        const [from, ...more] = topCommas(m[2])
        if (more.length > 0) {
          const op = name === 'sum' ? 'sumset' : 'prodset'
          const top = /^\s*\+?∞\s*$/.test(hi) ? '' : `<=${hi.trim()}`
          const range = (v: string) => (from.trim() === '-∞' ? `${v}∈ℤ${top && `,${v}${top}`}` : `${from.trim()}<=${v}${top}`)
          this.out += ` @${op}(${idx.length === 1 ? idx[0] : `(${idx.join(',')})`}; ${idx.map(range).join(',')},${more.join(',').trim()}) `
          return
        }
        for (const v of idx) this.out += ` @${name}(${v},${m[2].trim()},${hi.trim()}) `
        return
      }
      case 'coprod':
      case 'bigsqcup': {
        // 非交和 \coprod_{i=1}^{3}A_i・\bigsqcup_{i\in I}A_i → @coprod(i; 条件) A_(i)。添字の読み方は \bigcup と同じ（文書 44）
        const saved = this.out
        this.out = ''
        this.token('\\bigcup')
        const text = this.out
        this.out = saved
        if (!text.includes('@bigcup(')) throw new LatexError('∐ の下と上に、i=1 と 3 のように添字の範囲を書いてください')
        this.out += text.replaceAll('@bigcup(', '@coprod(')
        return
      }
      case 'bigoplus':
      case 'bigotimes': {
        // 添字で重ねた行列の直和・クロネッカー積 \bigoplus_{i=1}^{3} A_i → @bigoplus(i,1,3) A_i（文書 21 の RD14・D21）
        const sym = name === 'bigoplus' ? '⨁' : '⨂'
        let lo: string | null = null
        let hi: string | null = null
        while (LIMIT_SCRIPTS.has(this.peek() ?? '')) {
          const t2 = this.toks[this.i++]
          if (t2 === '_') lo = this.indexSubscript()
          else if (t2 === '^') hi = this.arg()
        }
        const m = lo?.match(/^\s*([A-Za-z]\w*)\s*=(.+)$/)
        // 値の XOR を集合の上で足す \bigoplus_{b\in\{0,1\}^2}・\bigoplus_{S\subseteq A}（文書 32 の BA1）→ @bigoplus(b; 条件)
        const over = name === 'bigoplus' && !m && hi === null ? lo?.match(/^\s*(\([^)]*\)|[A-Za-z]\w*)\s*[∈⊆⊂⊊]/) ?? lo?.match(/^\s*∅\s*≠\s*([A-Za-z]\w*)\s*[⊆⊂⊊]/) : null
        if (over && lo !== null) {
          this.out += ` @bigoplus(${over[1]}; ${lo.trim()}) `
          return
        }
        // 点の集合を番号にした \bigotimes_{x\in I}e_j（core/src/views/shared_index/read.rs）→ @bigotimes(x; x∈I)
        const each = name === 'bigotimes' && hi === null ? lo?.match(/^\s*([A-Za-z])\s*∈/) : null
        if (each && lo !== null) {
          this.out += ` @bigotimes(${each[1]}; ${lo.trim()}) `
          return
        }
        if (!m || hi === null || hi.trim() === '') throw new LatexError(`${sym} の下と上に、i=1 と 3 のように添字の範囲を書いてください`)
        this.out += ` @${name}(${m[1]},${m[2].trim()},${hi.trim()}) `
        return
      }
      case 'Delta':
      case 'nabla':
      case 'delta': {
        // 分割の名前 Δ・点 a の重み δ_a（文書 28 の 2.2・2.6）は、演算子として掛かる相手が後ろに無い所だけ
        if (name === 'Delta' && this.partitionName()) return
        if (name === 'delta' && this.pointMass()) return
        // 差分（下付きがあるときだけ）: \Delta_{x} f → @fdiff(x) f、\nabla_{x,h} → @bdiff(x,h)、\delta_{x}^{2} → @cdiff(x,1,2)。
        // 下付きの無い \nabla・\Delta は、勾配・ラプラシアン（まだ使えない）、\delta は文字の名前（まだ使えない）
        // 添字が数字・大文字・ギリシャ文字の \delta_\varepsilon・\delta_1 は名前 {delta_varepsilon}・delta1（文書 21 の RD3。
        // \delta_\varepsilon(x) は関数の名前）。小文字の添字 \delta_x は差分のまま
        if (name === 'delta' && this.peek() === '_') {
          const save = this.i
          this.i++
          const named = nameSubscript(this.rawTokens())
          if (named) {
            this.out += named.kind === 'digits' ? ` {delta}_${named.text}` : ` {delta_${named.text}} `
            this.skipDefinitionArgs()
            return
          }
          this.i = save
        }
        // 向きのベクトルを下に書いた \nabla_{\mathbf v}f(1,2)・\nabla_{(1,2)}f は、D_{\mathbf v}f の、長さで割らない方向微分（定義の極限のまま）
        if (name === 'nabla' && this.peek() === '_') {
          const from = this.out.length
          if (this.directional()) {
            this.out = this.out.slice(0, from) + this.out.slice(from).replace('@ddir(', '@dirv(')
            return
          }
        }
        let sub: string | null = null
        let sup: string | null = null
        while (this.peek() === '_' || this.peek() === '^') {
          if (this.toks[this.i++] === '_') sub = this.arg()
          else sup = this.arg()
        }
        // クロネッカーの \delta^i_j（文書 39 の WF1）は \delta_{ij} と同じ。\delta^i{}_j も
        if (name === 'delta' && sub === null && sup !== null && this.peek() === '{' && this.toks[this.i + 1] === '}' && this.toks[this.i + 2] === '_') {
          this.i += 3
          sub = this.arg()
        }
        if (name === 'delta' && sub !== null && sup !== null && /^[a-z]$/.test(sub.trim()) && /^[a-z]$/.test(sup.trim())) {
          this.out += ` @cdiff(${sup.trim()}${sub.trim()}) `
          return
        }
        if (sub === null) {
          // 下付きが無ければ、ベクトル場の演算子: ∇f（勾配）・∇·F（発散）・∇×F（回転）・∇²f と Δf（ラプラシアン）
          if (name === 'nabla' && (sup === null || sup.trim() === '2')) {
            if (sup !== null) this.out += ' @lap '
            else if (this.peek() === '\\cdot') {
              this.i++
              this.out += ' @div '
            } else if (this.peek() === '\\times') {
              this.i++
              this.out += ' @rot '
            } else this.out += ' @grad '
            return
          }
          if (name === 'Delta' && sup === null) {
            this.out += ' @lap '
            return
          }
          // すぐ後に括弧の続く \delta(t)・\delta\left(t\right) は、ディラックのデルタ関数（文書 8 の OD1 の続き。
          // 文字 δ と括弧の積は \delta\cdot(t) と書く）
          if (name === 'delta' && sup === null && (this.peek() === '(' || this.peek() === '\\left')) {
            this.out += ' dirac '
            return
          }
          // 下付きの無い \delta は、名前（計画 M13）
          if (name === 'delta' && sup === null) {
            this.out += ' {delta} '
            return
          }
          // 文字 δ のべき \delta^2（近さの条件 x^2+y^2<\delta^2）
          if (name === 'delta' && sup !== null) {
            this.out += ` {delta} ^(${sup.trim()}) `
            return
          }
          // 上付きの番号 \nabla^\mu（\nabla^i は discreteText.ts）
          const raised = name === 'nabla' && sup !== null ? indexWord(sup) : null
          if (raised) {
            this.out += ` @backdiff(${raised}) `
            return
          }
          throw new LatexError(`${t} はまだ使えません（差分なら ${t}_{x} のように変数を下に書いてください）`)
        }
        const op = name === 'Delta' ? 'fdiff' : name === 'nabla' ? 'bdiff' : 'cdiff'
        // 下付きは「変数」か「変数, 幅」。幅の中のカンマ（括弧の中）では分けない
        let depth = 0
        let cut = -1
        for (let k = 0; k < sub.length; k++) {
          const c = sub[k]
          if (c === '(' || c === '[') depth++
          else if (c === ')' || c === ']') depth--
          else if (c === ',' && depth === 0) {
            cut = k
            break
          }
        }
        const v = (cut < 0 ? sub : sub.slice(0, cut)).trim()
        const h = cut < 0 ? '' : sub.slice(cut + 1).trim()
        // 曲線の速度に沿った共変微分 \nabla_{\dot\gamma}\dot\gamma・\nabla_{c'}c'
        // 番号と座標の微分に沿った共変微分 \nabla_1V^2・\nabla_{\partial_r}V
        const basis = name === 'nabla' && cut < 0 && sup === null ? /^@diff\((\w+)\)$/.exec(v)?.[1] : undefined
        if (basis || (name === 'nabla' && cut < 0 && sup === null && /^[1-9]$/.test(v))) {
          this.out += ` @bdiff(${basis ?? v}) `
          return
        }
        // 番号のギリシャ文字 \nabla_\lambda と、場の式に沿った \nabla_{[X,Y]}・\nabla_{X+Y}（core/src/any_tensor.rs）
        if (name === 'nabla' && sup === null && (indexWord(sub) || alongFields(sub))) {
          this.out += ` @bdiff(${sub.trim()}) `
          return
        }
        const speed = name === 'nabla' && cut < 0 && sup === null && /^(?:\{\w+\}|[A-Za-z])\s*'(?:\(\w\))?$/.test(v)
        if (!speed && !/^[A-Za-z]\w*$/.test(v)) throw new LatexError(`${t} の下には、差分をとる変数を書いてください（例: ${t}_{x}、幅を変えるなら ${t}_{x, h}）`)
        const order = sup?.trim() ?? ''
        if (order !== '' && !/^\d+$/.test(order)) throw new LatexError(`${t} の右上には、階数（整数）を書いてください`)
        const parts = [v, ...(h !== '' || order !== '' ? [h === '' ? '1' : h] : []), ...(order !== '' ? [order] : [])]
        this.out += ` @${op}(${parts.join(',')}) `
        return
      }
      case 'int':
      case 'intop':
      case 'smallint':
      case 'oint':
      case 'iint':
      case 'oiint':
      case 'iiint':
      case 'iiiint': {
        // 定積分 \int_{a}^{b} … dt → @int(t,a,b)(…)、不定積分 \int … dx → @int(x)(…)、
        // 領域の上の積分 \iint_{\{(x,y)\mid …\}} … dA・\int_{[0,1]\times[0,2]} … dx\,dy → @intset((x,y),条件…)(…)
        const multi = foldsOf(t)
        // 確率積分 ∫_0^T f dW_t・∫_0^T f∘dW_t（文書 41 の CG5。stochasticText.ts）
        if (multi === 1 && name !== 'oint' && !this.pv) {
          const s = stochasticAt(this.toks, this.i, limitsAt(this.toks, this.i - 1))
          if (s) {
            const text = (t: Token[]) => new Converter(t).run().trim()
            this.i = s.end
            this.out += stochasticText(s, text)
            return
          }
        }
        // 測度で積む ∫_A f dμ・スティルチェス積分 ∫_a^b f dg(x)（文書 28 の 2.5・2.7）。∫ … dx は当てはまらない
        if (multi === 1 && name !== 'oint' && !this.pv && !exteriorAt(this.toks, limitsAt(this.toks, this.i - 1)) && this.measureIntegral()) return
        const pv = this.pv
        this.pv = null
        let subToks: Token[] | null = null
        let hi: string | null = null
        while (LIMIT_SCRIPTS.has(this.peek() ?? '')) {
          const t2 = this.toks[this.i++]
          if (t2 === '_') subToks = this.rawTokens()
          else if (t2 === '^') hi = this.arg()
        }
        if (subToks !== null && hi === null) this.unwrapForm(multi)
        // 範囲の向き（−C・−S と、範囲の欄の「向きを逆にする」。文書 11 の BD6）は、計算エンジンの印 {rev}
        let rev = ''
        if (subToks !== null && hi === null) {
          const o = regionOrientation(subToks)
          subToks = o.sub
          if (o.rev) rev = ',{rev}'
        }
        // 複素数の範囲 ℂ・ℂ^n・|z|<1 の面積分と、円の積の上の周回積分（complexVolume.ts）
        if (subToks !== null && hi === null && !pv) {
          const torus = torusAt(this.toks, this.i, subToks)
          if (torus !== null) {
            const body = new Converter(torus.body).run().trim()
            this.i = torus.end
            this.out += ` ${torus.loops.reduceRight((out, l) => `@intset((${l.letter}),${new Converter(l.sub).run().trim()}; {d_${l.letter}})(${out})`, body)} `
            return
          }
          const volume = complexVolumeAt(this.toks, this.i, subToks)
          if (volume !== null) {
            const text = (t: Token[]) => new Converter(t).run().trim()
            this.i = volume.end
            this.out += ` @cvol(${text(volume.region)};${volume.letters.map(text).join(',')})(${text(volume.body)}) `
            return
          }
        }
        // 複素積分の文字 ζ ∮_{|ζ|=1} dζ/ζ（文書 36 の RG9）は、積分の中だけの名前なので w に替えて読む
        if (subToks !== null && hi === null && multi === 1 && !pv) {
          const own = zetaIntegral(subToks, this.toks.slice(this.i))
          if (own !== null) {
            subToks = own.sub
            this.toks = [...this.toks.slice(0, this.i), ...own.rest]
          }
        }
        // ∮ f dz̄ = 共役(∮ f̄ dz)（どの経路でも）
        if (subToks !== null && hi === null && multi === 1 && !pv) {
          const bar = conjugateDifferential(this.toks, this.i)
          if (bar !== null) {
            const f = this.toks.slice(this.i, bar.end)
            const body = f.some((t) => !SPACES.has(t)) ? ['\\overline', '{', ...f, '}'] : ['1']
            this.i = bar.next
            this.out += ` conj(${new Converter(['\\int', '_', '{', ...subToks, '}', ...body, 'd', 'z']).run()}) `
            return
          }
        }
        // 微分形式の積分 ∮_{∂D} ω・∫_D dω・∬_S x dy∧dz（文書 36 の RG2）: 中身の全部を渡し、計算エンジンが係数の積分に開く
        if (subToks !== null && hi === null && !pv) {
          const end = formIntegrandEnd(this.toks, this.i)
          if (end !== null) {
            const body = new Converter(this.toks.slice(this.i, end)).run()
            this.i = end
            this.out += formIntegral(subToks, multi, rev, body)
            return
          }
        }
        // d の無い中身 \oint_CA・\int_0^1x（文書 39 の D2）: 形式の名前か、どの文字で積むかは、式の一覧を知っている計算エンジンが決める
        const bare = pv ? null : bareIntegrandEnd(this.toks, this.i)
        if (bare !== null && (multi === 1 || (subToks !== null && hi === null)) && (hi === null || subToks !== null)) {
          const body = new Converter(this.toks.slice(this.i, bare)).run()
          this.i = bare
          if (subToks === null) this.out += ` @int({auto})(${body}) `
          else if (hi !== null) this.out += ` @int({auto},${new Converter(subToks).run()},${hi.trim()})(${body}) `
          else this.out += formIntegral(subToks, multi, rev, body)
          return
        }
        // 2 つの複素数の経路の上の ∬ f |dz||dw|: 経路ごとの 1 重の積分の入れ子に
        if (subToks !== null && hi === null && multi === 2 && !pv) {
          const arcs = doubleArcs(this.toks, this.i)
          if (arcs !== null) {
            const inside = this.toks.slice(this.i, arcs.end)
            const body = inside.some((t) => !SPACES.has(t)) ? new Converter(inside).run().trim() : '1'
            this.i = arcs.next
            const names = arcs.vars.map(engineVar)
            const over = curvePair(subToks, arcs.vars)?.map((r, k) => `(${names[k]}),${new Converter(r).run().trim()}`)
            this.out += over
              ? ` @intset(${over[0]}; {absd_${names[0].replace(/[{}]/g, '')}})(@intset(${over[1]}; {absd_${names[1].replace(/[{}]/g, '')}})(${body})) `
              : ` @intset(${new Converter(subToks).run().trim()}; ${names.map((v) => `{absd_${v.replace(/[{}]/g, '')}}`).join(',')})(${body}) `
            return
          }
        }
        const integrand = this.integrand(multi)
        const { body, vector } = integrand
        const vars = integrand.vars.map(engineVar)
        // ∬_{|z|=1, |w|=2} f dz dw も、経路ごとの積分の入れ子
        if (multi === 2 && !integrand.arc && !vector && !pv && subToks !== null && hi === null && integrand.vars.length === 2 && integrand.vars.every((v) => COMPLEX_PATH_LETTERS.has(v))) {
          const over = curvePair(subToks, integrand.vars as [string, string])?.map((r, k) => `(${vars[k]}),${new Converter(r).run().trim()}`)
          if (over) {
            this.out += ` @intset(${over[0]}; {d_${vars[0].replace(/[{}]/g, '')}})(@intset(${over[1]}; {d_${vars[1].replace(/[{}]/g, '')}})(${body})) `
            return
          }
        }
        if (pv && (subToks === null || hi === null || multi > 1 || vars.length !== 1 || vector)) {
          throw new LatexError(`${pv === 'fpint' ? '有限部分（f.p.）' : '主値（PV）'}は、∫_a^b … dt の形の 1 重の定積分に付けてください`)
        }
        // 複素積分（文書 6 の Z1）: 弧長 |dz|・折れ線 0 → 1 → 1 + i・名前で定義した経路 ∮_γ（γ(t) = … の行）
        const arc = integrand.arc
        // ∫_a^b f |dx|: 実数の区間の長さ（向きによらない）
        if (arc && multi === 1 && !pv && subToks !== null && hi !== null && /^[xyts]$/.test(vars[0])) {
          const [a, b] = [new Converter(subToks).run().trim(), hi.trim()]
          const known = [a, b].map((s) => (s === '∞' ? Infinity : s === '-∞' ? -Infinity : Number(s)))
          const [from, to] = known[0] <= known[1] ? [a, b] : known[0] > known[1] ? [b, a] : [`min(${a},${b})`, `max(${a},${b})`]
          this.out += ` @int(${vars[0]},${from},${to})(${body}) `
          return
        }
        const complexOnly = '複素数の経路の上の 1 重の積分（∮_{|z|=1} f(z) dz など）'
        if (arc && (multi > 1 || vars.length !== 1 || !/^\{?(?:z|w|zeta|xi)\}?$/.test(vars[0]) || pv)) throw new LatexError(`弧長 |dz| は、${complexOnly}で使えます`)
        if (arc && subToks === null) throw new LatexError('|dz| の積分には、経路を下に書いてください（例: ∮_{|z|=1} f |dz|）')
        /** 積分の d の後の文字（計算エンジンが、範囲の次元と合うかを確かめる。ds の範囲が曲面なら誤り）。|dz| は {absd_z} */
        const marks = (vs: string[]) => (arc ? `{absd_${vs[0]}}` : vs.map((v) => `{d_${v}}`).join(','))
        // 端の点だけの線積分 ∫_{(0,0)}^{(1,1)} P dx + Q dy・F · dr: 線分に沿って積む。経路で値が変わらないかは、計算エンジンが確かめる（{free}）
        const from = subToks !== null && hi !== null && multi === 1 && !pv && !arc ? pointParts(new Converter(subToks).run()) : null
        const to = from === null ? null : pointParts(hi!)
        if (from !== null && to !== null && from.length === to.length && (vector || COORD_LETTERS.has(vars[0]))) {
          const parts = new Map([[vars[0], body.trim()]])
          if (!vector) {
            const more = formTerms(this.toks, this.i, vars[0])
            for (const t of more.terms) {
              const term = new Converter(this.toks.slice(t.from, t.end)).run().trim() || '1'
              parts.set(t.v, t.sign === '-' ? `-(${term})` : term)
            }
            this.i = more.next
          }
          const field = vector ? body : `(${['x', 'y', 'z'].slice(0, from.length).map((v) => parts.get(v) ?? '0').join(',')})`
          this.out += ` @intset((${from.map((a, k) => `(${a})+t*((${to[k]})-(${a}))`).join(',')}),0<=t<=1; {vec},{d_r},{free})(${field}) `
          return
        }
        if (arc && subToks !== null && hi !== null) {
          // ∫_a^b f |dz|: a から b への線分
          this.out += ` @intset([${new Converter(subToks).run()},${hi.trim()}]; ${marks(vars)})(${body}) `
          return
        }
        const path = subToks !== null && hi === null && multi === 1 && !vector ? complexPathOf(subToks) : null
        // 座標の点を結んだ折れ線 ∫_{(0,0) → (1,1)} x dy: 線分ごとの媒介変数の曲線の和
        const corners = path !== null && 'points' in path && !arc && vars.length === 1 && !/^[zwuv]$/.test(vars[0]) ? tuplePoints(path.points) : null
        if (corners !== null) {
          const legs = corners.slice(1).map((q, k) => `(${q.map((c, j) => `(${corners[k][j]})+t*((${c})-(${corners[k][j]}))`).join(',')}),0<=t<=1`)
          const over = (b: string, vs: string[]) => legs.map((r) => `@intset(${r}; ${marks(vs)}${rev})(${b})`).join(' + ')
          let sum = over(body, vars)
          if (COORD_LETTERS.has(vars[0])) {
            const more = formTerms(this.toks, this.i, vars[0])
            for (const t of more.terms) sum += ` ${t.sign} (${over(new Converter(this.toks.slice(t.from, t.end)).run().trim() || '1', [t.v])})`
            this.i = more.next
          }
          this.out += ` (${sum}) `
          return
        }
        if (path !== null && 'points' in path) {
          if (vars.length !== 1 || !/^[zwuv]$/.test(vars[0])) throw new LatexError(`折れ線の経路（0 → 1 → 1 + i）は、${complexOnly}で使えます（d の文字は z・w・ζ など）`)
          const pts = path.points.map((p) => new Converter(p).run().trim())
          if (pts.some((p) => p === '')) throw new LatexError('折れ線の経路の点を書いてください（例: 0 → 1 → 1 + i）')
          this.out += ` @intset([${pts.join(',')}]; ${marks(vars)}${rev})(${body}) `
          return
        }
        if (path !== null && vars.length === 1 && (vars[0] === 'z' || (vars[0] === 'w' && /^(?:\\[a-z]+|[a-z]|[CLKΓ])$/.test(subToks!.join(''))))) {
          // 範囲の欄が空の名前 ∮_γ … dz: 計算エンジンが定義 γ(t) = … を引く（範囲は 0 ≤ t ≤ 2π）
          this.out += ` @intset(${new Converter(subToks!).run().trim()}; ${marks(vars)}${rev})(${body}) `
          return
        }
        if (vector) {
          // ベクトル場の線積分 ∫_C F · dr・ベクトル場の面積分 ∬_S F · dS: 曲線・曲面を集合で書く
          if (subToks === null || hi !== null) throw new LatexError('F · dr・F · dS の積分は、下に曲線・曲面を {(cos t, sin t) | 0 ≤ t ≤ 2π} の形で書いてください')
          const pieces = regionsOf(subToks, [], multi, tupleSize(body)).map((r) => ` @intset(${r}; {vec},${marks(vars)}${rev})(${body}) `)
          this.out += pieces.length === 1 ? pieces[0] : ` (${pieces.join('+')}) `
          return
        }
        if (subToks === null && hi === null) {
          if (multi > 1 || vars.length !== 1) throw new LatexError('不定積分は 1 変数で、∫ … dx の形で書いてください')
          this.out += ` @int(${vars[0]})(${body}) `
          return
        }
        if (subToks !== null && hi !== null) {
          if (multi > 1) throw new LatexError('重積分は、∬ の下に領域を書いてください（{(x,y) | …} か [0,1]×[0,2]）')
          const lo = new Converter(subToks).run()
          if (lo === '') throw new LatexError('積分の範囲を書いてください（∫ の下と上）')
          if (hi.trim() === '') throw new LatexError('∫ の上の端を書いてください。範囲を下だけに書くなら、[0,1]・0≤x≤1・D のように')
          if (/^[A-Za-z]\w*\s*=/.test(lo.trim())) throw new LatexError(`∫ の下の文字（${lo.split('=')[0].trim()}）と、d の後の文字（${vars[0]}）をそろえてください`)
          this.out += ` @${pv ?? 'int'}(${vars[0]},${lo},${hi.trim()})(${body}) `
          return
        }
        if (subToks === null) throw new LatexError('積分の範囲を書いてください（∫ の下と上）')
        // 1 つの文字の、箱の上の積分 ∫_{[0,1]^n} f(x) dx（x = (x_1, …, x_n)）
        const box = multi === 1 && vars.length === 1 && !arc ? letterBox(subToks, vars[0], this.toks, this.i) : null
        if (box !== null) {
          this.i = box.next
          this.out += ` @boxint(${box.name};${box.lo};${box.hi};${box.size})(${body}) `
          return
        }
        // 範囲が曲線・曲面の和（∪）なら、範囲ごとの積分の和
        let regions: string[]
        try {
          regions = regionsOf(subToks, pointOrder(vars), multi)
        } catch (e) {
          // 区間の和 [0,1]∪[2,3]・ℝ・有限集合の上の ∫ … dx（今までは誤り。文書 28 の 2.7）
          const set = multi === 1 && vars.length === 1 && !arc ? lineSetText(subToks) : null
          if (set === null) throw e
          // ∫_ℝ [φ] dw・∫_ℝ 1_{φ} dw（φ は大小の条件）は、端が ±∞ の定積分（ほかの文字が残っていても、その文字の関数になる）
          if (set === 'ℝ' && /@(?:indicator|iverson)\(/.test(body) && !/[∈∉∃∀]/.test(body)) {
            this.out += ` @int(${vars[0]},-∞,∞)(${body}) `
            return
          }
          this.out += ` @lebint(${set}; {dx}; ${vars[0]})(${body}) `
          return
        }
        const over = (b: string, vs: string[]) => regions.map((r) => `@intset(${r}; ${marks(vs)}${rev})(${b})`).join(' + ')
        let sum = ` ${over(body, vars)} `
        let terms = regions.length
        // 曲線の上の P dx + Q dy (+ R dz): 続く「± 中身 d座標」も、同じ曲線の上の積分にして足す
        if (!arc && vars.length === 1 && COORD_LETTERS.has(vars[0]) && isCurveRegion(subToks)) {
          const more = formTerms(this.toks, this.i, vars[0])
          // 等式をじかに書いた曲線の上の P dx + Q dy は、1 つの積分 ∫ (P, Q) · dr に（別々に足すと、打ち消し合って 0 になる値に丸めの端数が残る）
          const at = regions.length === 1 && more.terms.length > 0 ? manifoldPoint(subToks, vars, multi) : null
          if (at !== null && more.terms.every((t) => at.includes(t.v))) {
            const parts = new Map([[vars[0], body.trim()]])
            for (const t of more.terms) {
              const term = new Converter(this.toks.slice(t.from, t.end)).run().trim() || '1'
              parts.set(t.v, t.sign === '-' ? `-(${term})` : term)
            }
            this.i = more.next
            this.out += ` @intset(${regions[0]}; {vec},{d_r}${rev})((${at.map((v) => parts.get(v) ?? '0').join(',')})) `
            return
          }
          for (const t of more.terms) {
            const term = new Converter(this.toks.slice(t.from, t.end)).run().trim() || '1'
            sum += `${t.sign} ${regions.length > 1 ? `(${over(term, [t.v])})` : over(term, [t.v])} `
            terms++
          }
          this.i = more.next
        }
        this.out += terms > 1 ? ` (${sum}) ` : sum
        return
      }
      case 'begin': {
        const env = this.rawGroup(true)
        if (env === 'aligned' || env === 'gathered' || env === 'split') {
          const lines = this.environment(env, true).map(([line]) => line)
          // split は一つの式の折り返し。同じ左辺の続きは連鎖として読む。
          const joined = lines.reduce((all, line) => {
            const continued = /^[=<>≠]/.test(line) || /^[+\-−][^=<>≠]*$/.test(line)
            if (all === '' || env === 'split' || continued) return all + line
            if (all.endsWith(',')) return all + line.replace(/^,/, '')
            return all + (line.startsWith(',') ? line : ',' + line)
          }, '')
          this.out += env === 'split' ? joined : joined.replace(/,$/, '')
          return
        }
        if (env === 'array') {
          // 列のそろえ方 {c|cc}
          const columns = this.rawGroup(true)
          if (!columns.includes('|')) throw new LatexError('array は、見出しを | で分けた演算表だけ使えます（例: {c|cc}。ふつうの行列は pmatrix）')
          this.operationTable(this.environment(env))
          return
        }
        const rows = this.environment(env)
        // 左上に演算の記号のある行列は、見出しつきの演算表
        if (/^[pb]matrix$/.test(env) && rows.length > 1 && /^[∧∨¬⇒⊓⊔⋆⊞⊠⊕∘]$/.test((rows[0][0] ?? '').trim())) {
          this.operationTable(rows)
          return
        }
        if (env === 'cases' || env === 'dcases' || env === 'rcases') {
          if (rows.length > 1 && rows.every(([left = '', right = '', ...extra]) =>
            extra.length === 0 && (right === '' ? /[=<>≠]/.test(left) : /^(?:=|[<>]|≠)/.test(right)))) {
            this.out += rows.map((cells) => cells.join('')).join(',')
            return
          }
          // 1 行だけで & の無い \begin{cases} 1<x^2+y^2<4 \end{cases} は、中身そのまま（文書 21 の RD5）
          if (rows.length === 1 && rows[0].length === 1 && rows[0][0] !== '') {
            this.out += ` ${rows[0][0]} `
            return
          }
          // 場合分け: 行ごとに「値 & 条件」。条件が空・otherwise・それ以外 なら、それ以外の場合（最後に書く）
          const parts = rows.map((cells) => {
            const value = cells[0] ?? ''
            const cond = (cells[1] ?? '').replace(/^(?:(?:if|when|for)(?=\s)|もし)/i, '').trim()
            if (value === '') throw new LatexError('場合分けの値を書いてください')
            // 括弧でくくった (\text{otherwise}) も（文書 21 の RD3 の 308）
            const bare = cond.replace(/^\(\s*([^()]*?)\s*\)$/, '$1')
            return /^(|otherwise[.,]?|else[.,]?|それ以外|その他)$/i.test(bare) ? value : `${value}, ${cond}`
          })
          this.out += ` @cases(${parts.join('; ')}) `
          return
        }
        if (/^(p|b|B|v|V|small)?matrix\*?$/.test(env)) {
          // 行列: 空欄は 0 として読む（大きさを変えている途中でも、エラーにしない）
          if (rows.length === 0) throw new LatexError('行列の成分を書いてください')
          const cols = Math.max(...rows.map((r) => r.length))
          const body = rows.map((r) => Array.from({ length: cols }, (_, k) => (r[k] ?? '') || '0').join(',')).join(';')
          // Vmatrix の縦の並び（列 1 つ）はノルム ‖v‖（文書 21 の RD5。行列のノルムは種類が分かれるので今のまま）
          if (env.startsWith('Vmatrix') && cols === 1) {
            this.out += ` @norm(⟦${body}⟧) `
            return
          }
          this.out += env.startsWith('v') ? ` @det(⟦${body}⟧) ` : ` ⟦${body}⟧ `
          return
        }
        throw new LatexError(`${env} はまだ使えません`)
      }
      case 'dot':
      case 'ddot':
      case 'dddot': {
        // 時間の導関数 \dot{x} → x'、\ddot{x} → x''（常微分方程式。計画 M9）
        const start = this.i
        const v = this.rawGroup(true)
        // 循環小数の点 0.\dot{3}・0.\dot{1}4\dot{2}（点はくり返しの最初と最後の数字。文書 21 の RD5）は、上線の形 0.\overline{142} と同じ
        // 0. conj(142)（計算エンジンの EL7 の道が分数にする）
        if (name === 'dot' && /^\d$/.test(v) && /(?:\d+\.\d*|\.\d+)$/.test(this.out)) {
          this.i = start
          this.out += ` conj(${this.repeatingDots()}) `
          return
        }
        // ベクトルの名前 \dot{\vec x}・\dot{\mathbf x} は、矢印・太字の名前のまま
        const arrow = this.toks.slice(start, this.i).some((t) => ['\\vec', '\\overrightarrow', '\\mathbf', '\\boldsymbol', '\\bm'].includes(t))
        const named = this.dotted(start) ?? (/^[A-Za-z]$/.test(v) ? (arrow ? ` {vec_${v}} ` : v) : null)
        if (named === null) throw new LatexError(`\\${name}{ } の中には、文字を 1 つ書いてください`)
        this.out += named + "'".repeat(name === 'dot' ? 1 : name === 'ddot' ? 2 : 3)
        return
      }
      case 'vec':
      case 'overrightarrow':
      case 'boldsymbol': {
        // \vec{v} は、v とは別の名前 {vec_v}（ベクトルの名前）。太字 \boldsymbol{v}（と \mathbf{v}）も同じ名前
        const dots = this.insideDots()
        const greek = this.greekGroup()
        if (greek !== null) {
          this.out += ` {vec_${greek}} `
          return
        }
        const v = this.rawGroup(true)
        // 指示関数 \bm{1}_A(x)（\mathbf{1}_A(x) と同じ。文書 21 の RD3）
        if (name === 'boldsymbol' && v === '1' && this.peek() === '_') {
          this.indicatorName()
          return
        }
        // 太字の数字 \bm{0}（行に \bm{x} \in \mathbb{R}^n が無く、大きさが分からないもの）は、その数（\mathbf{0} と同じ。文書 21 の RD3）
        if (name === 'boldsymbol' && /^\d$/.test(v)) {
          this.out += ` ${v} `
          return
        }
        if (!/^[A-Za-z]\w*$/.test(v)) throw new LatexError(`\\${name}{ } の中には、名前を 1 つ書いてください`)
        this.out += ` {vec_${v}} ${"'".repeat(dots)}`
        return
      }
      case 'lVert':
      case 'Vert':
      case '|': {
        // \lVert a \rVert・\| a \|（\left の無いノルム）
        const saved = this.out
        this.out = ''
        this.norms++
        while (this.i < this.toks.length && !['\\rVert', '\\Vert', '\\|'].includes(this.toks[this.i])) this.token(this.toks[this.i++])
        this.norms--
        if (this.i >= this.toks.length) throw new LatexError('ノルムの ‖ が閉じていません')
        this.i++
        const inner = this.out.trim()
        this.out = saved + this.normText(inner)
        return
      }
      case 'llbracket':
        this.doubleBracket()
        return
      case 'placeholder':
        this.rawGroup()
        if (this.peek() === '{') this.rawGroup()
        return
      case 'mleft':
        this.token('\\left')
        return
      case 'mapsto':
      case 'longmapsto': {
        // 名前の無い関数 T(x\mapsto x+1,3) は、一般の定義に渡す引数（文書 29）。行の全部の写像は convertLatex が先に読む
        const before = this.toks.slice(0, this.i - 1)
        if (before.filter((s) => s === '(').length > before.filter((s) => s === ')').length) {
          this.out += '↦'
          return
        }
      }
    }
    if (t === '\\to') throw new LatexError('→ の後ろに、何がどこへ近づくときかを書いてください（例: f(x) \\to 1 \\quad (x \\to 0)）')
    throw new LatexError(`${t} はまだ使えません`)
  }

  /**
   * \\begin{env}{…} の中身を、\\end{env} まで読み、行（\\\\ で区切る）ごとの欄（& で区切る）を変換した文字列の表にする。
   * 入れ子の \\begin … \\end の中の & と \\\\ は区切りにしない
   */
  private environment(env: string, joinCells = false): string[][] {
    const keepEmpty = /matrix\*?$/.test(env)
    const rows: Token[][][] = [[[]]]
    let depth = 0
    let braces = 0
    // pmatrix* などの列のそろえ方 [r]・[l]・[c] は、値ではないので読み飛ばす
    if (env.endsWith('*')) this.skipBracket(/^[lcr]$/)
    while (this.i < this.toks.length) {
      const t = this.toks[this.i++]
      if (t === '\\hline') continue
      if (t === '\\end' && depth === 0) {
        if (this.rawGroup() !== env) throw new LatexError(`\\end{${env}} がありません`)
        // 最後の行の後の \\（\\ \end{pmatrix}）で、空の行を足さない
        const last = rows[rows.length - 1]
        if (rows.length > 1 && last.length === 1 && last[0].length === 0) rows.pop()
        const out = rows
          .map((cells) => {
            // 行列の欄 1 つの \vdots は、ほかの点と同じ（行を … で書いた印。計算エンジンが上と下の行から読む）
            const dots = (c: Token[]) => (keepEmpty && c.filter((x) => !SPACES.has(x)).join('') === '\\vdots' ? ['\\cdots'] : c)
            if (!joinCells) return cells.map((c) => new Converter(dots(c)).run())
            const line = cells.flatMap((cell, k) => {
              // aligned では x &= 1 & y &= 2 のように、1 行に複数の整列組を書ける。
              const next = cells[k + 1]?.find((token) => !SPACES.has(token))
              const separator = env === 'aligned' && k > 0 && k % 2 === 0
                && (next === '=' || next === '\\neq' || RELATIONS.has(next ?? ''))
                && cells[k - 1].findLast((token) => !SPACES.has(token)) !== ','
                && cell.find((token) => !SPACES.has(token)) !== ','
              return separator ? [',', ...cell] : cell
            })
            return [new Converter(line).run()]
          })
          .filter((cells) => keepEmpty || cells.some((c) => c !== ''))
        return out
      }
      if (t === '\\begin') depth++
      if (t === '\\end') depth--
      // 欄の中の \sum_{\substack{d\mid n\\d<n}} の \\ は、この表の行の終わりではない
      if (t === '{') braces++
      if (t === '}') braces--
      const row = rows[rows.length - 1]
      if (depth === 0 && braces <= 0 && t === '&') row.push([])
      else if (depth === 0 && braces <= 0 && t === '\\\\') {
        rows.push([[]])
        // 行の間の空き \\[2pt] は、値ではないので読み飛ばす
        this.skipBracket(/^-?[\d.]+\s*(pt|em|ex|mm|cm|in|mu|bp|pc|dd|cc|sp)$/)
      } else row[row.length - 1].push(t)
    }
    throw new LatexError(`\\end{${env}} がありません`)
  }

  /** 次が [ … ] で、中身が pattern に合えば読み飛ばす（行の間の空き・列のそろえ方など） */
  private skipBracket(pattern: RegExp) {
    if (this.toks[this.i] !== '[') return
    const close = this.toks.indexOf(']', this.i + 1)
    if (close < 0 || close - this.i > 12) return
    const inner = this.toks.slice(this.i + 1, close).join('').trim()
    if (pattern.test(inner)) this.i = close + 1
  }

  /**
   * 今の位置から `close` までの波括弧が、条件だけを書いた集合 \{f=0\}・\{f=0,\ g>0\} か: どの並びにも関係の記号があり、隣が集合の記号
   * （⊂・∩・\bigcap の番号・`\{…\}=\varnothing` など）。点と引数は計算エンジンが補う（textbook/condition_sets.rs）
   */
  private conditionSet(close: number, after: number): boolean {
    const inner = this.toks.slice(this.i, close)
    const parts: Token[][] = [[]]
    for (const t of outsideTokens(inner)) t === ',' ? parts.push([]) : parts[parts.length - 1].push(t)
    if (!parts.every((p) => p.some((t) => RANGE_SIGNS.has(t) || t === '=' || t === '\\ne' || t === '\\neq')) || inner.some((t) => t === ':' || t === '\\colon' || t === '\\in' || ELLIPSIS.has(t))) return false
    const before = this.out.replace(/\s+/g, '')
    if (FINITE_SET_PLACE.test(before) || TOPOLOGY_PLACE.test(before) || AFTER_SET_EQUAL.test(before) || /[⦄∅][=≠]$/.test(before)) return true
    const next = this.toks[this.skipSpaces(after)]
    // 名前を付ける行 Z=\{f=0\}（座標の文字だけの条件 A=\{x>0\} は今までの読み方）
    if (next === undefined && /^[A-Z](?:_\(?\w+\)?)?=$/.test(before)) return !inner.some((t) => /^[xyzwtuv]$/.test(t))
    if (before !== '' && !/[⇒⇔∧∨¬(]$|@(?:forall|exists)\((?:[^()]|\((?:[^()]|\([^()]*\))*\))*\)$/.test(before)) return false
    if (next === undefined) return false
    if (WEAK_SET_OPS.has(next) || (SET_CLAIM.has(next) && next !== '\\in' && next !== '\\notin')) return true
    const right = this.toks[this.skipSpaces(this.skipSpaces(after) + 1)]
    return ['=', '\\ne', '\\neq'].includes(next) && ['\\{', '\\lbrace', '\\left', '\\varnothing', '\\emptyset', '\\mathbb', '[', '('].includes(right ?? '')
  }

  /**
   * 波括弧の並び（縦線が無く、深さ 0 にカンマがある `\{1,2,3\}`。文書 13 の FN0・D2）。中身（`{` の後）を見て、次のときだけ出力して true:
   * - `\dots`・`\ldots`・`\cdots` がある: 前の 2 つの差で等差に広げる（`\{1,\dots,12\}` は差 1、`\{1,3,\dots,11\}` は差 2）。終わりに届かなければ誤り
   * - 定義の行の右辺全体 `A=\{1,2,3\}`、または ∪・∩・∖・△ の左: 有限集合の印 ⦃…⦄ を付ける（計算エンジンが、式の位置ではベクトル、
   *   集合の位置では有限集合と読み分ける）
   *
   * ∈・∉ の後などの今までの有限集合の位置（[`FINITE_SET_PLACE`]）は ⦃…⦄、ほかは今までどおり丸括弧（ベクトル）。
   * `\times` の左は印を付けない（`\{1,2,3\}\times\{4,5,6\}` は今までどおり外積。∈ の後の直積は 2 つとも有限集合）。
   * カンマの無い `\{x+1\}` は何もせず false（今までどおり丸括弧）
   */
  private braceList(end: '\\right' | '\\}'): boolean {
    let depth = 0
    let close = -1
    const commas: number[] = []
    for (let k = this.i; k < this.toks.length; k++) {
      const t = this.toks[k]
      if (t === '{' || t === '\\{' || t === '(' || t === '[' || t === '\\lbrack') depth++
      else if (t === '\\left') {
        depth++
        k++
      } else if (t === '}' || t === '\\right' || t === '\\}' || t === ')' || t === ']' || t === '\\rbrack') {
        if (depth === 0 && t === end) {
          close = k
          break
        }
        depth--
        if (t === '\\right') k++
      } else if (depth === 0 && t === ',') commas.push(k)
    }
    if (close < 0) return false
    const after = close + (end === '\\right' ? 2 : 1)
    // 集合の集合の行（文書 26 の SN21）: 中に波括弧があってもなくても、波括弧はどれも集合
    if (setsOfSets && !outsideTokens(this.toks.slice(this.i, close)).some((t) => BRACE_CONDITION.has(t) || ELLIPSIS.has(t))) {
      const saved = this.out
      this.out = ''
      this.seq(end)
      this.i = after
      this.out = `${saved}⦃${this.out.trim()}⦄`
      return true
    }
    // 点を書かない、条件だけの集合 \{f=0\}\subset\{|f|\le0.3\}
    if (bracesAreSets && this.conditionSet(close, after)) {
      const saved = this.out
      this.out = ''
      this.seq(end)
      this.i = after
      this.out = `${saved}⦃${this.out.trim()}⦄`
      return true
    }
    // ⋃・⋂ の中身 \bigcup_{i=1}^4\{i,i+2\} は、保存した行でも集合（組 (i, i+2) は開いた区間と読まれ、違う個数になっていた）
    const newSet = (bracesAreSets || (commas.length > 0 && GATHERED.test(this.out))) && !this.toks.slice(this.i, close).some((t) => BRACE_CONDITION.has(t))
    if (commas.length === 0) {
      // 1 要素の集合 \{2\}・\{(0,0)\}（新しい行だけ。文書 26 の SN5）。2\{x\} のような括弧の代わり・小数部分は今までどおり
      let next = after
      while (next < this.toks.length && SPACES.has(this.toks[next])) next++
      const inner = this.toks.slice(this.i, close).filter((t) => !SPACES.has(t))
      // 新しい行の頭の 1 要素の集合 \{0\}\subseteq A・\{0\}\in F（∈ は、文字の入る \{x\} なら小数部分のまま。文書 26 の SN21）
      const claim = SET_CLAIM.has(this.toks[next] ?? '') && (this.toks[next] !== '\\in' && this.toks[next] !== '\\notin' ? inner.length > 0 : inner.length > 0 && inner.every((t) => /^[\d.\-−]$/.test(t)))
      // 波括弧どうしの等式・≠（\{1\}\ne\{2\}。\{2.5\}=0.5 は小数部分のまま）
      const against = ['=', '\\ne', '\\neq'].includes(this.toks[next] ?? '') && opensBrace(this.toks, this.skipSpaces(next + 1)) && inner.length > 0 && inner.every((t) => /^[\d.\-−]$/.test(t))
      if (bracesAreSets && (claim || against) && this.out.trim() === '') {
        this.seq(end)
        this.i = after
        this.out = `⦃${this.out.trim()}⦄`
        return true
      }
      // 大文字の名前の引数 M(\{3\})・S(\{1,2\},\{4\}) も
      const argument = SET_ARGUMENT.test(argumentHead(this.out.replace(/\s+/g, ''))) && [',', ')', '\\right'].includes(this.toks[next] ?? '')
      if (argument && newSet && inner.length > 0 && !inner.some((t) => /^[xyzwtuv]$/.test(t))) {
        const saved = this.out
        this.out = ''
        this.seq(end)
        this.i = after
        this.out = `${saved}⦃${this.out.trim()}⦄`
        return true
      }
      const written = this.out.replace(/\s+/g, '')
      if (newSet && inner.length > 0 && (ALWAYS_SINGLE_SET.test(written) || (COUNTED_SINGLE_SET.test(written) && inner.every((t) => /^\d$/.test(t))))) {
        const saved = this.out
        this.out = ''
        this.seq(end)
        this.i = after
        this.out = `${saved}⦃${this.out.trim()}⦄`
        return true
      }
      // 座標の入る \{x\} は小数部分・括弧の代わり
      if (!newSet || inner.length === 0 || inner.some((t) => /^[xyzwtuv]$/.test(t)) || !(BEFORE_SINGLE_SET.test(this.out.replace(/\s+/g, '')) || TOPOLOGY_PLACE.test(this.out.replace(/\s+/g, '')) || AFTER_SET_EQUAL.test(this.out.replace(/\s+/g, '')) || NAMED_ARGUMENT.test(this.out.replace(/\s+/g, ''))) || !(afterSingleSet(this.toks[next]) || (this.toks[next] === ',' || this.toks[next] === '\\right') && NAMED_ARGUMENT.test(this.out.replace(/\s+/g, '')))) return false
      const saved = this.out
      this.out = ''
      this.seq(end)
      this.i = after
      this.out = `${saved}⦃${this.out.trim()}⦄`
      return true
    }
    const items: Token[][] = []
    let start = this.i
    for (const c of [...commas, close]) {
      items.push(this.toks.slice(start, c).filter((t) => !SPACES.has(t)))
      start = c + 1
    }
    const isDots = (item: Token[]) => item.length > 0 && item.every((t) => ELLIPSIS.has(t))
    const dots = items.some(isDots)
    const before = this.out.replace(/\s+/g, '')
    let next = after
    while (next < this.toks.length && SPACES.has(this.toks[next])) next++
    const rest = this.toks[next]
    const definition = /^(?:[A-Za-z](?:_\(?\d+\)?)?|\{\w+\})=$/.test(before) && next >= this.toks.length
    const finite = FINITE_SET_PLACE.test(this.out.trimEnd()) || definition || (rest !== undefined && WEAK_SET_OPS.has(rest)) || (newSet && newSetPlace(before))
    if (!dots && !(finite && !FINITE_SET_PLACE.test(this.out.trimEnd()))) return false
    const [open, shut] = finite || setsOfSets ? ['⦃', '⦄'] : ['(', ')']
    if (!dots) {
      const saved = this.out
      this.out = ''
      this.seq(end)
      if (this.toks[this.i] !== end) throw new LatexError('括弧が閉じていません')
      this.i = after
      this.out = `${saved}${open}${this.out.trim()}${shut}`
      return true
    }
    // 終わりの無い列挙 \{1,2,3,\dots\}・\{\dots,-1,0,1,\dots\}・\{0,\pm1,\pm2,\dots\} は、いつも集合。規則を読むのは計算エンジン（textbook/endless.rs。文書 34 の NS7）
    if (isDots(items[0]) || isDots(items[items.length - 1])) {
      if (items.some((it) => it.length === 0)) throw new LatexError('… の並びの要素が空です')
      const one = (it: Token[]) => (isDots(it) ? '…' : it[0] === '\\pm' ? `±${new Converter(it.slice(1)).run().trim()}` : new Converter(it).run().trim())
      this.out += `⦃${items.map(one).join(',')}⦄`
      this.i = after
      return true
    }
    // 終わりが文字の式の番号の並び k\in\{0,\dots,n-1\} は、整数の範囲の条件 (k∈ℤ)∧(0<=k<=n-1)（文書 25 の FV0。n はスライダーでよい）
    // i,j\in\{1,\dots,n\} は、並べた全部の文字の条件。前の文字は、条件の先頭（区切り・量化子・括弧の後）から文字だけが並ぶときに限る
    const index = /(?:(?<=^|[∣,;∧∨∀∃(⦃]\s*)((?:(?:[A-Za-z]|\{\w+\})\s*,\s*)+))?([A-Za-z]|\{\w+\})\s*∈\s*$/.exec(this.out)
    const range = index && integerRange(items, isDots)
    if (index && range) {
      const names = [...(index[1] ?? '').split(',').map((v) => v.trim()).filter((v) => v), index[2]]
      this.out = this.out.slice(0, index.index)
      this.out += names.map((v) => `(${v}∈ℤ)∧(${range[0]}<=${v}<=${range[1]})`).join('∧')
      this.i = after
      return true
    }
    // 終わりが文字の式の並びだけの集合 A_n=\{1,2,\dots,n\} は、整数の範囲の集合
    const letters = integerRange(items, isDots)
    if (letters && Number.isFinite(Number(letters[0]))) {
      const j = ['j', 'k', 'm', 'l', 'q'].find((c) => !this.toks.includes(c)) ?? 'j'
      this.out += `⦃${j}∣(${j}∈ℤ)∧(${letters[0]}<=${j}<=${letters[1]})⦄`
      this.i = after
      return true
    }
    // 始まりも文字の式の I_k=\{kn,\dots,kn+n-1\} は、始まりに 0, 1, …, n-1 を足した集合（kn が整数でなくても 1 ずつ）
    if (letters && letters[1].startsWith(`${letters[0]}+`)) {
      const j = ['j', 'k', 'm', 'l', 'q'].find((c) => !this.toks.includes(c)) ?? 'j'
      this.out += `⦃${j}∣(${j}-(${letters[0]})∈ℤ)∧(${letters[0]}<=${j}<=${letters[1]})⦄`
      this.i = after
      return true
    }
    this.out += `${open}${(numberedItems(items, isDots) ?? expandEllipsis(items, isDots)).join(',')}${shut}`
    this.i = after
    return true
  }

  /**
   * 集合の括弧の中身（`{` の後）が「点 \mid 条件」なら、⦃点∣条件⦄ を出力して true。区切り（\mid・:・\colon）が無ければ、何もせず false。
   * `end` が '\right' なら \right\} まで、null なら \} か \rbrace まで
   */
  private setBuilder(end: '\\right' | '}' | null): boolean {
    let depth = 0
    let sep = -1
    let close = -1
    /** 括弧の外にある裸の縦線（| ・\\vert）の位置。縦線を消して打ち直すと \\mid ではなくこれになる */
    const bars: number[] = []
    /** 括弧の外のセミコロンの位置 */
    const semis: number[] = []
    for (let k = this.i; k < this.toks.length; k++) {
      const t = this.toks[k]
      if (t === '{' || t === '\\{' || t === '(' || t === '[' || t === '\\lbrack') depth++
      else if (t === '\\left') {
        depth++
        k++ // 括弧の形（\\left| の | など）は区切りに数えない
      } else if (t === '}' || t === '\\right' || t === '\\}' || t === ')' || t === ']' || t === '\\rbrack') {
        if (depth === 0 && (t === end || (end === null && t === '\\}'))) {
          close = k
          break
        }
        depth--
        if (t === '\\right') k++
      } else if (depth === 0 && sep < 0 && (t === '\\mid' || t === '∣' || t === '│' || t === ':' || t === '\\colon')) sep = k
      else if (depth === 0 && (t === '|' || t === '\\vert')) bars.push(k)
      else if (depth === 0 && t === ';') semis.push(k)
    }
    // \{x ; x>0\}（セミコロンの区切り。文書 21 の RD5）は、左が変数 1 つか変数の組のときだけ \{x \mid x>0\} と同じ
    if (sep < 0 && bars.length === 0 && semis.length === 1) {
      const head = this.toks.slice(this.i, semis[0]).filter((t) => !isSpaceTok(t))
      const letter = (t: Token | undefined) => t !== undefined && (/^[A-Za-z]$/.test(t) || PARAM_GREEK.has(t))
      const tuple = head.length >= 3 && (head[0] === '(' || head[0] === '\\left') &&
        head.filter((t) => !['(', ')', ',', '\\left', '\\right'].includes(t)).every(letter)
      if ((head.length === 1 && letter(head[0])) || tuple) sep = semis[0]
    }
    // 裸の縦線が奇数本なら、奇数番目のうち要素と条件を区切れるものを探す。
    if (sep < 0 && bars.length % 2 === 1) {
      sep = bars.find((at, k) => {
        if (k % 2 !== 0 || at <= this.i || at >= close - 1) return false
        const prev = this.toks.slice(this.i, at).findLast((t) => !isSpaceTok(t))
        return prev !== undefined && !['+', '-', '*', '/', '^', '_', ',', '='].includes(prev)
      }) ?? -1
    }
    if (sep < 0 || close < 0) return false
    // 点に √−2 があれば複素数の集合: 中の √−2 を √2 i に（実数の式の √ は負の数で値なしなので、条件がいつも偽になり「0 個」と誤った）
    const minusRoot = (ts: Token[], k: number) => ts[k] === '\\sqrt' && ts[k + 1] === '{' && ts[k + 2] === '-' && ts[ts.indexOf('}', k)] === '}' && /^\d+$/.test(ts.slice(k + 3, ts.indexOf('}', k)).join(''))
    if (this.toks.slice(this.i, sep).some((_, k) => minusRoot(this.toks, this.i + k))) {
      const out: Token[] = []
      for (let k = this.i; k < close; k++) {
        if (minusRoot(this.toks, k)) {
          const last = this.toks.indexOf('}', k)
          out.push('\\sqrt', '{', ...this.toks.slice(k + 3, last), '}', 'i')
          k = last
        } else out.push(this.toks[k])
      }
      this.toks = [...this.toks.slice(0, this.i), ...out, ...this.toks.slice(close)]
      return this.setBuilder(end)
    }
    const head = this.toks.slice(this.i, sep)
    // 写像の集まり {f \mid f:X\to Y, 条件}（文書 42 の ST3）
    const maps = mapCollection(head, this.toks.slice(sep + 1, close), this.toks[sep] === ':' || this.toks[sep] === '\\colon')
    if (maps !== null) {
      this.out += ` ⦃${maps.value ? new Converter(maps.value).run().trim() : maps.name}∣(${maps.value ? `${maps.name}∈${/^(?:[\w{}]+|⦃[^⦃⦄]*⦄)$/.test(maps.to) ? maps.to : `(${maps.to})`}^(${maps.from})` : `${maps.name}:${maps.from}→${maps.to}`})${maps.rest.length > 0 ? `∧(${new Converter(maps.rest).run().trim()})` : ''}⦄`
      this.i = close + (end === '\\right' ? 2 : 1)
      return true
    }
    // {δ>0 | P(δ)} の左の不等式も、条件の一部にする（文書 33 の TS2）
    const ranged = comparedElement(head, this.toks.slice(sep + 1, close))
    // 教科書の {x ∈ A | P(x)} は、所属を条件の一部にする。
    const domain = splitTop(head, (t) => t === '\\in' || t === '∈')
    const point = new Converter(ranged ? ranged.name : domain[0]).run()
    const condToks = expandListedMembers(this.toks.slice(sep + 1, close))
    // 条件の値の並び n=1,2,3,…  は所属（2026-12-08 の Q11）
    const cond = condToks.length === 0 ? '' : new Converter(expandListedRanges(listedValues(condToks, true))).run()
    if (point === '' || cond === '') throw new LatexError('集合は {(x, y) | 条件} の形で、点と条件を書いてください')
    if (domain.length > 2 || (domain.length === 2 && domain[1].length === 0)) {
      throw new LatexError('所属付きの集合は {x∈A | 条件} の形で書いてください')
    }
    // 複素平面の格子の点の集合 {z∈ℤ[i] | 条件} は、{a+bi | a,b∈ℤ, 条件} と同じ（文書 44）
    const lattice = domain.length === 2 && ranged === null ? latticeElement(domain[0], domain[1], condToks) : null
    if (lattice !== null) {
      this.out += ` ⦃${new Converter(lattice.point).run().trim()}∣${lattice.letters.join(',')}∈ℤ, ${new Converter(lattice.cond).run().trim()}⦄`
      this.i = close + (end === '\\right' ? 2 : 1)
      return true
    }
    // 所属の右の波括弧の並びは、保存した行でも集合（(x,y)\in\{0,1\}^2 を、開いた区間の冪 (0,1)^(2) と読まない。文書 32 の BA1）
    const member = () => new Converter(['\\in', ...domain[1]]).run().replace(/^∈\s*/, '')
    const bounds = () => `${ranged!.whole ? `(${point.trim()}∈ℤ)∧` : ''}(${new Converter(head).run().trim()})∧(${cond})`
    const predicate = ranged ? bounds() : domain.length === 1 ? cond : `(${point}∈${member()})∧(${cond})`
    this.out += ` ⦃${point}∣${predicate}⦄`
    this.i = close + (end === '\\right' ? 2 : 1)
    // 補集合 {…}^{c}・{…}^{\complement}
    if (this.toks[this.i] === '^') {
      const save = this.i
      this.i++
      const sup = this.rawTokens().filter((t) => t !== '\\mathrm' && t !== '\\mathsf' && t !== '{' && t !== '}')
      if (sup.length === 1 && (sup[0] === 'c' || sup[0] === 'C' || sup[0] === '\\complement')) this.out += 'ᶜ'
      else this.i = save
    }
    this.out += ' '
    return true
  }

  /**
   * 角括弧 ⟨…⟩（\langle … \rangle・\left\langle … \right\rangle。this.i は開き括弧の次。D16）:
   * 2 つ（以上）なら内積 @dot(a,b)、1 つ ⟨X⟩ は誤り。行の全体の V(⟨f₁, f₂, …⟩)（多様体）は、連立 f₁=0,f₂=0,…
   */
  private angleBrackets(scalable: boolean): void {
    let depth = 0
    let close = -1
    const commas: number[] = []
    for (let k = this.i; k < this.toks.length; k++) {
      const t = this.toks[k]
      if (t === '\\right') {
        if (depth === 0) {
          if (scalable && (this.toks[k + 1] === '\\rangle' || this.toks[k + 1] === '>')) close = k
          break
        }
        depth--
        k++
      } else if (t === '\\left') {
        depth++
        k++
      } else if (t === '\\rangle') {
        if (depth === 0) {
          if (!scalable) close = k
          break
        }
        depth--
      } else if (['{', '(', '[', '\\lbrack', '\\{', '\\langle'].includes(t)) depth++
      else if (['}', ')', ']', '\\rbrack', '\\}'].includes(t)) depth--
      else if (depth === 0 && t === ',') commas.push(k)
    }
    if (close < 0) throw new LatexError('⟨ の閉じ括弧 ⟩ がありません')
    const items: string[] = []
    let start = this.i
    for (const c of [...commas, close]) {
      items.push(new Converter(this.toks.slice(start, c)).run())
      start = c + 1
    }
    this.i = close + (scalable ? 2 : 1)
    if (items.some((x) => x === '')) throw new LatexError('⟨ ⟩ の中の項を書いてください')
    // V(⟨f₁, …⟩): 行の全体のときだけ（V( の後ろに何も無く、⟩ の後が ) で行が終わる）
    const rest = this.toks.slice(this.i).filter((t) => !isSpaceTok(t))
    if (this.out.replace(/\s+/g, '') === 'V(' && rest.length === 1 && rest[0] === ')') {
      this.i = this.toks.length
      this.out = items.map((x) => `${x}=0`).join(',')
      return
    }
    // 1 つの元の作る部分群 ⟨a⟩_G（文書 31 の LF6）→ {gen_G}(a)
    if (items.length === 1 && this.peek() === '_') {
      this.i++
      const k = this.arg().trim()
      this.out += /^[A-Za-z]$/.test(k) ? ` {gen_${k}}(${items[0]}) ` : ` {gen}_(${k})(${items[0]}) `
      return
    }
    // 1 つの ⟨a⟩ は、生成する部分群（文書 42 の ST5。群の行が無ければ、計算エンジンが読み方を言う）
    if (items.length === 1) {
      this.out += ` @gen(${items[0]}) `
      return
    }
    // 関数の内積 ⟨f, g⟩_{L^2([0,1])}（文書 36 の RG4）→ {inneron}(f,g,[0,1])・{innerin}(f,g)・{innerin}(f,g,測度)。積分にするのは計算エンジン（textbook/quantities.rs）
    if (items.length === 2 && this.peek() === '_') {
      const from = this.i++
      const sub = this.rawTokens().filter((t) => !SPACES.has(t))
      if (sub[0] === 'L') {
        const { p, set, measure } = this.lebesgueSpace(sub)
        if (p.trim() !== '2') throw new LatexError('関数の内積は L^2 だけにあります（L^p のノルムは p = 2 のときだけ内積から決まります）')
        this.out += set !== null ? ` {inneron}(${items.join(',')},${set}) ` : ` {innerin}(${items.join(',')}${measure === null ? '' : `,${measure}`}) `
        return
      }
      this.i = from
      // 計量の名前つきの内積 ⟨α, β⟩_h（文書 39）→ @dot(α,β)_(h)
      if (sub.length === 1 && /^(?:[A-Za-z]|\\[a-z]+)$/.test(sub[0])) {
        this.i++
        this.rawTokens()
        this.out += ` @dot(${items.join(',')})_(${new Converter(sub).run().trim()}) `
        return
      }
    }
    this.out += ` @dot(${items.join(',')}) `
  }

  /**
   * アイバーソンの括弧 [φ]・\left[φ\right]（this.i は開き括弧の次）: 中が条件 1 つ（大小・等号・所属・∧ ∨ ¬ でつないだもの、割り切る 3 \mid k、
   * 「k は 3 の倍数」）なら、成り立てば 1・成り立たなければ 0 の @iverson(…) を出して true。リスト・区間 [1,2]・ガウス記号 [x]・
   * 拡大係数行列 [A \mid b]・確率 P[X \le 1]・論理の文や集合の条件の中のかっこ [x>0 \lor y>0] \Rightarrow … は、今までの読み
   */
  private iversonBracket(scalable: boolean): boolean {
    const open = this.i - (scalable ? 2 : 1)
    const span = bracketSpan(this.toks, open, ['[', '\\lbrack'])
    if (span === null || ![']', '\\rbrack'].includes(this.toks[span.next - 1])) return false
    const blank = (t: Token) => SPACES.has(t) || isSpaceTok(t)
    const inner = span.inner.filter((t) => !blank(t))
    const before = this.toks.slice(0, open).filter((t) => !blank(t))
    const rest = this.toks.slice(span.next).filter((t) => !blank(t))
    if (rest[0] === '_' || rest[0] === "'" || /(?:[A-Z}∈∉]|\^\(-1\))\s*$/.test(this.out)) return false
    const logic = (t: Token | undefined) => t !== undefined && (LOGIC_NEIGHBORS.has(t) || QUANTIFIERS.has(t))
    const last = before[before.length - 1]
    if (logic(last) || logic(rest[0]) || before.some((t) => QUANTIFIERS.has(t))) return false
    // 集合・場合分けの条件の全体のかっこ
    if (['\\mid', '|', ':', '&', ','].includes(last) && (rest[0] === undefined || ['\\right', '\\}', '}', ',', '\\\\', '\\end'].includes(rest[0]))) return false
    const cond = iversonCondition(inner)
    if (cond === null) return false
    const text = new Converter(['\\gpiverson', '\\left', '(', '\\begin', '{', ...'cases', '}', '1', '&', ...cond, '\\\\', '0', '\\end', '{', ...'cases', '}', '\\right', ')']).run()
    this.out += text
    this.i = span.next
    return true
  }

  /**
   * ガウス記号 [x]・\left[x\right]（D6。this.i は開き括弧の次）: 要素が 1 つだけの角括弧を、式の中（四則・関係の間）に置いたものなら
   * @gauss(x) を出して true。行の全体の [x]（リスト）・名前の直後の f[A]・f^{-1}[B]（像・逆像）・∈ の後・添字の続く [a]_{\sim}・
   * 括弧で始まる和の [(x+1)^2+1]（括弧の重ねの外側）は今のまま
   */
  private gaussBracket(scalable: boolean): boolean {
    const open = this.i - (scalable ? 2 : 1)
    let depth = 0
    let close = -1
    for (let k = this.i; k < this.toks.length; k++) {
      const t = this.toks[k]
      if (t === '\\left') {
        depth++
        k++
      } else if (t === '\\right') {
        if (depth === 0) {
          if (scalable && [']', '\\rbrack'].includes(this.toks[k + 1])) close = k
          break
        }
        depth--
        k++
      } else if (['{', '(', '[', '\\lbrack', '\\{'].includes(t)) depth++
      else if (['}', ')', ']', '\\rbrack', '\\}'].includes(t)) {
        if (depth === 0) {
          if (!scalable && (t === ']' || t === '\\rbrack')) close = k
          break
        }
        depth--
      } else if (depth === 0 && [',', ';', '|', '\\mid', ':', '=', '<', '>', '\\le', '\\leq', '\\ge', '\\geq', '\\in', '\\to'].includes(t)) return false
      else if (ELLIPSIS.has(t)) return false
    }
    if (close < 0) return false
    const after = close + (scalable ? 2 : 1)
    const inner = this.toks.slice(this.i, close).filter((t) => !isSpaceTok(t))
    if (inner.length === 0) return false
    // 微分の記号の後ろの \frac{d}{dx}[x^4]・\nabla[x^2+y^2] は、微分する範囲の括弧（切り捨てにすると、いつも 0 になる）
    if (/(?:@diff\([^()]*\)|@(?:grad|div|rot|curl|lap))\s*$/.test(this.out)) {
      const body = new Converter(this.toks.slice(this.i, close)).run().trim()
      this.i = after
      this.out += ` (${body}) `
      return true
    }
    const rest = this.toks.slice(after).filter((t) => !isSpaceTok(t))
    const before = this.toks.slice(0, open).filter((t) => !isSpaceTok(t))
    if (before.length === 0 && rest.length === 0) return false
    if (rest[0] === '_') return false
    if (/(?:[A-Za-z}]|\^\(-1\))\s*$/.test(this.out) || /[∈∉]\s*$/.test(this.out)) return false
    const taken = coefficientOf(inner, rest)
    if (taken !== null) {
      this.i = after
      this.out += taken.map(({ v, n }) => ` @coef(${v},${new Converter(n).run().trim()}) `).join('')
      return true
    }
    // 括弧として使った角括弧 2\left[3+4\right]・\sum_k[a_k+b_k]。L=\left[a+1\right] は、数 1 つのリストのまま
    const group = () => {
      if (rest.length === 0 && before.at(-1) === '=' || rest[0] === '=' && before.length === 0) return false
      const body = new Converter(this.toks.slice(this.i, close)).run().trim()
      this.i = after
      this.out += `(${body})`
      return true
    }
    // 大きさを合わせた \left[x+1\right]^2 の、括弧の外の + − のある中身は、括弧の重ね。[x+0.5] はガウス記号（和・極限の記号の直後は括弧）
    if (scalable || /@(?:sum|prod|lim|seqlim)\((?:[^()]|\((?:[^()]|\([^()]*\))*\))*\)\s*$/.test(this.out)) {
      let d = 0
      for (const t of inner) {
        if (t === '(' || t === '\\left' || t === '{' || t === '[') d++
        else if (t === ')' || t === '\\right' || t === '}' || t === ']') d--
        else if (d === 0 && (t === '+' || t === '-' || t === '−')) return group()
      }
    }
    if ((inner[0] === '(' || inner[0] === '\\left') && inner.some((t, k) => k > 0 && (t === '+' || t === '-'))) {
      // 括弧で始まる和 [(x+1)^2+1] は、括弧の外の + − があるときだけ外側の括弧（中の括弧の中の + − は数えない）
      let d = 0
      for (const t of inner) {
        if (t === '(' || t === '\\left') d++
        else if (t === ')' || t === '\\right') d--
        else if (d === 0 && (t === '+' || t === '-')) return group()
      }
    }
    const x = new Converter(this.toks.slice(this.i, close)).run().trim()
    this.i = after
    this.out += ` @gauss(${x}) `
    return true
  }

  /**
   * 小数部分 \{x\}（D6。this.i は開き括弧の次）: 中身が 1 つの項（括弧の外に + − ± カンマ 縦棒 ; : が無い）なら @fracpart(x) を出して true。
   * 中身が括弧で始まるもの（\{(x+1)(x+2)\}^2 のような、括弧の重ねの外側）と、1 文字の大文字の名前の定義 A = \{5\} は、今までどおり括弧・集合。
   * 中に + − のある \{x+1\}=\{x\}・\{-1.2\}=0.8 は、波括弧が 1 つの項の全体で、式の括弧としては意味の無いときだけ（[wholeTerm]）。
   * `end` が '\right' なら \right\} まで、'\}' なら \} まで
   */
  private fractionalPart(end: '\\right' | '\\}'): boolean {
    let depth = 0
    let close = -1
    let signed = false
    for (let k = this.i; k < this.toks.length; k++) {
      const t = this.toks[k]
      if (t === '{' || t === '\\{' || t === '(' || t === '[' || t === '\\lbrack') depth++
      else if (t === '\\left') {
        depth++
        k++
      } else if (t === '}' || t === '\\right' || t === '\\}' || t === ')' || t === ']' || t === '\\rbrack') {
        if (depth === 0) {
          if (t === end) close = k
          break
        }
        depth--
        if (t === '\\right') k++
      } else if (depth === 0 && (t === '+' || t === '-' || t === '−')) signed = true
      else if (depth === 0 && ['\\pm', '\\mp', ',', '|', '\\vert', '\\mid', ';', ':', '\\colon', '\\in', '=', '<', '>', '\\le', '\\leq', '\\ge', '\\geq', '\\lt', '\\gt', '\\ne', '\\neq'].includes(t)) return false
    }
    const inner = this.toks.slice(this.i, close).filter((t) => !isSpaceTok(t))
    // 新しい行の \{(0,0,0)\} は、点 1 つの集合（点の小数部分は無い）。関数のすぐ後は引数の括弧
    if (bracesAreSets && close >= 0 && onePoint(inner) && !/[A-Za-z}]\s*(?:\^\([^()]*\))?\s*$/.test(this.out)) {
      const saved = this.out
      this.out = ''
      this.seq(end)
      this.i = close + (end === '\\right' ? 2 : 1)
      this.out = `${saved}⦃${this.out.trim()}⦄`
      return true
    }
    if (signed && !this.wholeTerm(close + (end === '\\right' ? 2 : 1), inner)) return false
    if (close < 0 || inner.length === 0 || ['(', '\\left', '[', '\\lbrack', '\\{'].includes(inner[0])) return false
    // 中に丸括弧のある波括弧の累乗・微分 \left\{\frac12n(n+1)\right\}^2・\{f(x)\}^2・\{f(x)g(x)\}' は、括弧の重ねの外側
    const after = this.toks.slice(close + (end === '\\right' ? 2 : 1)).find((t) => !isSpaceTok(t))
    if (inner.includes('(') && (after === '^' || after === "'" || after === '\\prime')) return false
    if (/^\s*[A-Z]\s*=\s*$/.test(this.out)) return false
    // 後ろが集合の演算 {1} ∪ A・{0} ∩ B なら、1 要素の集合（数との ∪ は無い）
    const next = this.toks.slice(close + (end === '\\right' ? 2 : 1)).find((t) => !isSpaceTok(t))
    const joined = next !== undefined && ['\\cup', '\\cap', '\\setminus', '\\smallsetminus', '\\triangle', '\\bigtriangleup', '∪', '∩', '∖', '△'].includes(next)
    // ⋃・⋂ の中身 \bigcup_n\{n\} も集合（文書 42 の D2）
    const gathered = bracesAreSets && GATHERED.test(this.out)
    // 「\{2\} は T の閉集合」のように、集合の言葉が続けば 1 要素の集合（数の言葉「\{2.7\} は有理数」は小数部分のまま）
    const worded = bracesAreSets && SET_WORDS.test(joinToks(this.toks.slice(close + (end === '\\right' ? 2 : 1))))
    // 関数・名前のすぐ後の波括弧は引数の括弧（\sin^{2}\left\lbrace x\right\rbrace・f^{p+1}\{x\}）
    if (/[A-Za-z}]\s*(?:\^\([^()]*\))?\s*$/.test(this.out)) return false
    const saved = this.out
    this.out = ''
    this.seq(end)
    this.i = close + (end === '\\right' ? 2 : 1)
    const x = this.out.trim()
    this.out = joined || gathered || worded ? `${saved}⦃${x}⦄` : `${saved} @fracpart(${x}) `
    return true
  }

  /**
   * 符号のある中身 `inner` の波括弧（閉じの次は `after`）が、小数部分 \{x+1\}・\{-1.2\} か: 新しく打った行の等式・不等式で、前は行の頭・関係・+・∀ の範囲、
   * 後ろは関係・+・−・行の終わり。中が負の数 1 つのほかは、行のほかの所に \{x\}・⌊x⌋ があるときだけ（y=\{x+1\} は式の括弧）
   */
  private wholeTerm(after: number, inner: string[]): boolean {
    if (!bracesAreSets) return false
    const before = this.out.trim()
    if (before !== '' && !/(?:[=<>≤≥≠+⇒⇔∧∨]|@(?:forall|exists)\([^()]*\))$/.test(before)) return false
    const rest = this.toks.slice(after).filter((t) => !isSpaceTok(t))
    const ends = ['=', '<', '>', '\\le', '\\leq', '\\ge', '\\geq', '\\lt', '\\gt', '\\ne', '\\neq', '+', '-', '−', '\\Rightarrow', '\\iff', '\\land', '\\lor', ')', '\\right']
    if (rest.length > 0 && !ends.includes(rest[0])) return false
    const others = `${joinToks(this.toks.slice(0, this.i - 1))} ${joinToks(rest)}`
    if (!/[=<>]|\\(?:le|ge|lt|gt|ne)/.test(others)) return false
    return /^[-−]\s*[\d.]+$/.test(joinToks(inner)) || /\\\{|\\lfloor/.test(others)
  }

  /**
   * 循環小数の点（this.i は最初の \dot の引数）: \dot{1}4\dot{2} → "142"、\dot{3} → "3"。点の間は数字だけ。
   * 2 つ目の点の後に数字が続けば誤り（点はくり返しの最初と最後の数字に付ける。文書 21 の RD5）
   */
  private repeatingDots(): string {
    let digits = this.rawGroup(true)
    let k = this.i
    let middle = ''
    while (/^\d$/.test(this.toks[k] ?? '')) middle += this.toks[k++]
    if (this.toks[k] === '\\dot') {
      this.i = k + 1
      const last = this.rawGroup(true)
      if (!/^\d$/.test(last)) throw new LatexError('循環小数の \\dot{ } の中には、数字を 1 つ書いてください')
      digits += middle + last
    } else if (middle !== '') {
      throw new LatexError('循環小数の点は、くり返す桁の最初と最後の数字に付けてください（0.\\dot{1}4\\dot{2}）')
    }
    if (/^\d$/.test(this.toks[this.i] ?? '')) {
      throw new LatexError('循環小数の点は、くり返す桁の最初と最後の数字に付けてください（0.\\dot{1}4\\dot{2}）')
    }
    return digits
  }

  /** 挿入 \iota_X の添字を読み、` {iota}_(X)` と書く。添字が無い・後ろに働く相手が無い（\iota_X=…・\iota_X+1）なら読まない */
  private insertion(): boolean {
    if (this.peek() !== '_') return false
    const save = this.i++
    const sub = this.rawTokens()
    let k = this.i
    while (SPACES.has(this.toks[k] ?? '')) k++
    const next = this.toks[k] ?? ''
    const operand = /^[A-Za-z]$/.test(next) || ['(', '\\left', '\\frac', '\\mathrm', '\\iota', '\\star', '\\mathcal'].includes(next) || FORM_LETTERS.has(next)
    const field = sub.some((t) => /^[A-Za-z]$/.test(t))
    if (!operand || !field) {
      this.i = save
      return false
    }
    this.out += ` {iota}_(${new Converter(sub).run().trim()})`
    return true
  }

  /** 引数 1 つ分（{…} か 1 トークン）を、変換せずにトークンのまま返す */
  private rawTokens(): Token[] {
    const t = this.toks[this.i++]
    if (t === undefined) throw new LatexError('式が途中で終わっています')
    if (t !== '{') return [t]
    const out: Token[] = []
    let depth = 1
    while (this.i < this.toks.length) {
      const u = this.toks[this.i++]
      if (u === '{') depth++
      if (u === '}' && --depth === 0) return out
      out.push(u)
    }
    throw new LatexError('括弧が閉じていません')
  }

  /**
   * 積分の中身が、括弧で囲んだ微分形式 \left(P\,dx + Q\,dy\right) だけなら、括弧を外す（∮_C (P dx + Q dy) と書ける）。
   * 括弧の外に d の文字があれば（∫ (x + 1) dx）、何もしない
   */
  private unwrapForm(multi: number) {
    this.toks = unwrapFormTokens(this.toks, this.i, multi)
  }

  /**
   * 積分の中身と、その後の「d + 文字」の並び（dx\,dy など）を読む。中身は、同じ深さで最初に出てくる「d + 文字」の手前まで。
   * 中身の中の積分（入れ子）の「d + 文字」は、その積分のものとして飛ばす（∫∫ … dy dx の内側の dy を、外側の物と取り違えない）
   */
  private integrand(multi: number): { body: string; vars: string[]; vector: boolean; arc: boolean } {
    const span = integrandSpan(this.toks, this.i, multi)
    const tokens = this.toks.slice(this.i, span.end)
    const first = tokens.findIndex((t) => !SPACES.has(t))
    const square = ['[', '\\lbrack'].includes(tokens[first + (tokens[first] === '\\left' ? 1 : 0)])
    const nested = square ? nestedBoundedIntegral(tokens) : null
    let body = new Converter(nested?.tokens ?? tokens).run()
    // 中身の全体を角括弧で囲んだ \int_0^1[f(x)+g(x)]dx は括弧、\int_0^2[x]dx はガウス記号
    const whole = square && !nested ? /^\s*\[([^[\],;…]*)\]\s*$/.exec(body)?.[1] : undefined
    if (whole !== undefined) body = splitOutside(whole.trim().replace(/^[+-]/, ''), (c) => c === '+' || c === '-' || c === '−')?.[1] !== undefined ? `(${whole})` : ` @gauss(${whole}) `
    // ∮ |dz| だけ（経路の長さ）は、中身 1
    if (body.trim() === '' && span.arc) body = '1'
    if (body === '') throw new LatexError('積分する式を書いてください')
    this.i = span.next
    return { body, vars: span.vars, vector: span.vector, arc: span.arc === true }
  }

  /** '{' を読んだ直後から、対応する '}' までを変換して返す */
  private argFromOpenBrace(): string {
    const saved = this.out
    this.out = ''
    this.seq('}')
    this.i++
    const r = this.out
    this.out = saved
    return r
  }
}

/**
 * ヤコビアンの分数（変換した後の分子 a・分母 b。文書 30 の DF14）。そうでなければ null。
 * ∂(x,y)/∂(u,v) → 行列式 "@det(@jacobianof((x,y),u,v))"、∂F/∂(u,v) → 行列 "@jacobianof(F,u,v)"
 */
function jacobian(a: string, b: string): string | null {
  const vars = /^∂\(([^()]+,[^()]+)\)$/.exec(b.replace(/\s+/g, ''))?.[1]
  const top = a.trim()
  if (!vars || !top.startsWith('∂')) return null
  const inside = top.slice(1).trim()
  if (!inside) throw new LatexError('∂(u, v) で割る分子には、∂F か ∂(x, y) を書いてください')
  if (!inside.startsWith('(')) return ` @jacobianof(${inside},${vars}) `
  const parts = splitOutside(inside.slice(1, -1), (c) => c === ',') ?? []
  if (parts.length !== vars.split(',').length) throw new LatexError('∂(x, y)/∂(u, v) の分子と分母は、同じ個数にしてください')
  return ` @det(@jacobianof(${inside},${vars})) `
}

/**
 * 分数の形の微分（変換した後の分子 a・分母 b）を、計算エンジンの @diff にする。微分の形でなければ null。
 * d/dx → "@diff(x) "、d²/dx² → "@diff(x,2) "、∂²/∂x∂y → "@diff(x) @diff(y) "、df/dx → "@diff(x) f"
 */
function derivative(a: string, b: string): string | null {
  const lettered = letteredDerivative(a, b)
  if (lettered !== null) return lettered
  // 引数を書いた \frac{\partial f(x,y)}{\partial x} も（文書 32 の BA1）
  const num = a.replace(/\s+/g, '').match(/^(d|∂)(?:\^\((\d+)\))?([A-Za-z]\w*(?:\([^()=]*\))?)?$/) ?? derivedGroup(a) ?? a.replace(/\s+/g, '').match(/^(d)(?:\^\((\d+)\))?((?:[A-Za-z]|\{\w+\})_(?:\d+|\([^()]*\))(?:\(t\))?)$/) ?? bracedGreek(a, b)
  if (!num) return null
  const den = b.replace(/\s+/g, '')
  const parts = [...den.matchAll(/(d|∂)([A-Za-z]\w*?|\{[A-Za-z]+\})(?:\^\((\d+)\))?(?=d|∂|$)/g)]
  // dμ/dλ は測度の密度（@diff にしない）
  if (num[1] === 'd' && /\{/.test(den) && (/^(?:mu|nu|\{\w+\})$/.test(num[3] ?? '') || (den === 'd{lambda}' && /^[A-Z]$/.test(num[3] ?? '')))) return null
  if (parts.length === 0 || parts.map((m) => m[0]).join('') !== den) return null
  if (parts.some((m) => m[1] !== num[1])) return null
  const order = Number(num[2] ?? 1)
  const total = parts.reduce((s, m) => s + Number(m[3] ?? 1), 0)
  if (order !== total) throw new LatexError('微分の分子と分母の階数をそろえてください')
  // d の微分は、掛かる式に x 以外の座標の文字があれば、∂ と分けて印（空白）を付ける（totalMark）
  const mark = num[1] === 'd' && !num[3] && parts.length === 1 && /^[xyt]$/.test(parts[0][2]) ? TOTAL : ''
  const ops = parts.map((m) => (m[3] && m[3] !== '1' ? `@diff(${mark}${m[2]},${m[3]}) ` : `@diff(${mark}${m[2]}) `)).join('')
  return ` ${ops}${num[3] ?? ''} `
}

/**
 * 階数が文字の微分 \frac{d^n}{dx^n}・\frac{d^{n+1}f}{dx^{n+1}}・\frac{\partial^{m+n}}{\partial x^m\partial y^n}（ロドリゲスの公式など）→ "@diff(x,n) "。
 * 分子の階数が、分母の階数の和と同じ字のときだけ（違えば、ただの分数）
 */
function letteredDerivative(a: string, b: string): string | null {
  const num = /^(d|∂)\^\(([\w+-]+)\)((?:[A-Za-z]|\{\w+\})(?:_(?:\d+|\([^()]*\)))?(?:\([^()=]*\))?)?$/.exec(a.replace(/\s+/g, ''))
  if (!num || !/[a-z]/.test(num[2])) return null
  const den = b.replace(/\s+/g, '')
  const parts = [...den.matchAll(/(d|∂)([A-Za-z]\w*?|\{[A-Za-z]+\})(?:\^\(([\w+-]+)\))?(?=d|∂|$)/g)]
  if (parts.length === 0 || parts.map((m) => m[0]).join('') !== den || parts.some((m) => m[1] !== num[1])) return null
  const terms = (t: string) => t.split('+').sort().join('+')
  if (terms(num[2]) !== terms(parts.map((m) => m[3] ?? '1').join('+'))) return null
  return ` ${parts.map((m) => `@diff(${m[2]}${m[3] ? `,${m[3]}` : ''}) `).join('')}${num[3] ?? ''} `
}

/** 波括弧で写すギリシャ文字の \frac{d\omega}{dt}・\frac{\partial\omega}{\partial x}（分母が英字の変数のとき。dλ/dμ は測度の密度） */
function bracedGreek(a: string, b: string): RegExpMatchArray | null {
  return /^(?:(?:d|∂)[a-z](?:\^\(\d+\))?)+$/.test(b.replace(/\s+/g, '')) ? a.replace(/\s+/g, '').match(/^(d|∂)(?:\^\((\d+)\))?(\{[A-Za-z]+\}(?:\([^()=]*\))?)$/) : null
}

/** 常微分 \frac{d}{dx}(…) の仮の印。行の文が決まったところで totalMark が、空白か無しにする */
const TOTAL = '\uE0D0'

/**
 * 常微分の印 `@diff( x) (y^(2))`: 掛かる式に、x でない座標の文字（y・z。t の微分なら x・y・z）があるときだけ空白を残す
 * （\frac{\partial}{\partial x} は印なし。計算エンジンの derivatives/total.rs が、y を x の関数と読むか、関係しない文字と読むかを決める）
 */
function totalMark(text: string): string {
  if (!text.includes(TOTAL)) return text
  return text.replace(new RegExp(`${TOTAL}([xyt])((?:,\\d+)?\\)\\s*)`, 'g'), (_, by: string, rest: string, at: number, whole: string) => {
    let depth = 0
    let body = ''
    for (const c of whole.slice(at + 1 + by.length + rest.length)) {
      if ('([⟦'.includes(c)) depth++
      else if (')]⟧'.includes(c) && --depth < 0) break
      else if (depth === 0 && body.trim() !== '' && /[-+=<>≤≥≠,;⇔⇒∧∨]/.test(c)) break
      body += c
    }
    const others = by === 'x' ? 'yz' : by === 'y' ? 'xz' : 'xyz'
    // \frac{d}{dx}y だけは \frac{dy}{dx} と同じ
    const alone = new RegExp(`^\\s*\\(?\\s*[${others}]\\s*\\)?\\s*$`).test(body)
    const used = new RegExp(`(?<![A-Za-z_@{])[xyzt]*[${others}][xyzt]*(?![A-Za-z_}])`).test(body)
    return `${used && !alone && !/[∈⦃@]/.test(body) ? ' ' : ''}${by}${rest}`
  })
}

/** \bar z・\bar z_1・\overline{z_1} を写した文なら、その文字の名前 `{bar_z}`・`{bar_z1}`（文書 39 の WF6） */
function barredLetter(text: string): string | null {
  const m = /^(?:conj\(([a-z]|\{zeta\})(?:_(\d+))?\)|\{bar_([a-z])(\d*)\})$/.exec(text.replace(/\s+/g, ''))
  return m && `{bar_${(m[1] ?? m[3]).replace(/[{}]/g, '')}${m[2] ?? m[4] ?? ''}}`
}

/**
 * 分母に \bar z のある微分 \frac{\partial f}{\partial\bar z}・\frac{\partial^2f}{\partial z\partial\bar z}（文書 39 の WF6）→ `(@diff(z) @diff({bar_z}) f)`。
 * 分子に関数があれば括弧でくくる（後ろに続く因子まで微分しない）。\bar z が無ければ null（[`derivative`] が読む）
 */
function barDerivative(a: string, b: string, called = false): string | null {
  const den = b.replace(/\s+/g, '')
  if (!/∂(?:conj\(|\{bar_)/.test(den)) return null
  const num = /^∂(?:\^\((\d+)\))?(.*)$/s.exec(a.trim())
  const parts = [...den.matchAll(/∂(conj\([^()]*\)|\{bar_[a-z]\d*\}|[a-z](?:_\d+)?|\{zeta\}(?:_\d+)?)(?:\^\((\d+)\))?/g)]
  if (!num || parts.map((m) => m[0]).join('') !== den) return null
  const names = parts.map((m) => barredLetter(m[1]) ?? m[1])
  if (names.some((v) => v.startsWith('conj'))) return null
  const total = parts.reduce((s, m) => s + Number(m[2] ?? 1), 0)
  if (Number(num[1] ?? 1) !== total) throw new LatexError('微分の分子と分母の階数をそろえてください')
  const ops = parts.map((m, k) => `@diff(${names[k]}${m[2] && m[2] !== '1' ? `,${m[2]}` : ''}) `).join('')
  const f = num[2].trim()
  // 関数の名前だけで、すぐ後ろに引数があれば、点での値 \frac{\partial f}{\partial\bar z}(1+i)（括弧でくくると、(1+i) が掛け算になる）
  if (called && /^[A-Za-z]$/.test(f)) return ` ${ops}${f}`
  return f ? ` (${ops}${f}) ` : ` ${ops}`
}

/** 分子が、括弧でくくった式の微分 `∂(x^(2)y)`・`d(sin x)` なら、[全体, 記号, 階数, 式]（∂(x,y) はヤコビアン） */
function derivedGroup(a: string): string[] | null {
  const m = /^(d|∂)\s*(\(.*\))$/s.exec(a.trim())
  if (!m) return null
  let depth = 0
  for (let k = 0; k < m[2].length; k++) {
    if (m[2][k] === '(') depth++
    else if (m[2][k] === ')' && --depth === 0 && k < m[2].length - 1) return null
  }
  if (splitOutside(m[2].slice(1, -1), (c) => c === ',')?.length !== 1) return null
  return [a, m[1], undefined as unknown as string, m[2]]
}

/** 間に入ってよい空白の命令 */
/** ラプラス変換の括弧（\mathcal{L}[f]・\mathcal{L}\{f\}） */
const LAPLACE_OPEN = new Set(['[', '\\lbrack', '\\{', '\\lbrace'])
const LAPLACE_CLOSE = new Set([']', '\\rbrack', '\\}', '\\rbrace'])

/** 太字・矢印でベクトルの名前にするギリシャ文字（\Sigma・\sigma などの、行列・測度によく使う字は今までどおり） */
const VECTOR_GREEK = /^\\(?:omega|Omega|theta|vartheta|tau|mu|alpha|beta|gamma|xi|eta|rho|varrho|phi|varphi|psi|lambda|nu|zeta|kappa|delta|epsilon|varepsilon)$/

const SPACES = new Set(['\\,', '\\;', '\\:', '\\ ', '\\!', '\\quad', '\\qquad', '\\thinspace', '\\medspace', '\\thickspace', '\\enspace', '\\negthinspace'])

/** 積分の d の後に書けるギリシャ文字（極座標の dθ、面積要素の dσ など） */
const DIFF_GREEK = new Set(['\\theta', '\\vartheta', '\\phi', '\\varphi', '\\rho', '\\varrho', '\\sigma', '\\tau'])

/** 積分の d の後の文字を、計算エンジンの名前にする（\\theta → theta、\\varphi → phi） */
const engineVar = (v: string) => (v.startsWith('\\') ? v.slice(1).replace(/^var/, '') : v)

/** 位置 p から「d + 文字 1 つ」（\mathrm{d}x・\differentialD x も）なら、変数と、d の部分のトークンの数（変数の手前まで） */
function differentialAt(toks: Token[], p: number): { v: string; len: number; vector?: boolean } | null {
  const letter = (k: number) => (/^[A-Za-z]$/.test(toks[k] ?? '') || DIFF_GREEK.has(toks[k] ?? '') ? toks[k] : null)
  const t = toks[p]
  // 番号の付いた変数 dx_1・dx_{12}（v は x_1。len は、v の最後の字句の手前まで）
  const at = t === 'd' || t === '\\differentialD' ? p + 1 : (t === '\\mathrm' || t === '\\operatorname') && toks[p + 1] === '{' && toks[p + 2] === 'd' && toks[p + 3] === '}' ? p + 4 : -1
  if (at > 0 && /^[a-z]$/.test(toks[at] ?? '') && toks[at + 1] === '_') {
    const close = toks[at + 2] === '{' ? closeBraceAt(toks, at + 2) : at + 2
    const number = (toks[at + 2] === '{' ? toks.slice(at + 3, close) : [toks[at + 2] ?? '']).join('')
    if (/^\d+$/.test(number)) return { v: `${toks[at]}_${number}`, len: close - p }
  }
  // ベクトルの微分 d\mathbf{r}・d\vec{S}（len は文字の手前まで。文字の後の } も読み飛ばすので、文字の位置に 1 足して返す）
  if ((t === 'd' || t === '\\differentialD') && ['\\mathbf', '\\vec', '\\boldsymbol', '\\overrightarrow', '\\mathbb'].includes(toks[p + 1] ?? '') && toks[p + 2] === '{' && letter(p + 3) && toks[p + 4] === '}') {
    return { v: toks[p + 3], len: 4, vector: true }
  }
  if ((t === 'd' || t === '\\differentialD') && letter(p + 1)) return { v: toks[p + 1], len: 1 }
  // \mathrm{d}\mathbf{r}
  if ((t === '\\mathrm' || t === '\\operatorname') && toks[p + 1] === '{' && toks[p + 2] === 'd' && toks[p + 3] === '}') {
    const inner = differentialAt(['d', ...toks.slice(p + 4)], 0)
    if (inner?.vector) return { ...inner, len: inner.len + 3 }
  }
  if ((t === '\\mathrm' || t === '\\operatorname') && toks[p + 1] === '{' && toks[p + 2] === 'd' && toks[p + 3] === '}' && letter(p + 4)) {
    return { v: toks[p + 4], len: 4 }
  }
  return null
}

/** 積分する式を書かない ∮_C ds の、d の文字の並びの後に来てよいもの（項の終わり。ここで終わらなければ 1 を補わない） */
const UNIT_INTEGRAND_STOPS = new Set(['+', '-', '−', '=', ',', ';', ':', '&', '\\\\', ')', ']', '}', '\\}', '\\rbrack', '\\right', '\\end', '\\ne', '\\neq', '\\approx', '\\pm', '\\mp'])

/**
 * 積分する式を書かない積分 ∮_C ds・∫_C ds・∬_D dA・∭_V dV・∫_0^1 dx を、被積分関数 1 を書いた ∮_C 1\,ds などにする
 * （2026-12-09 の AB4。debug-log の「区切りの質問の決定」の (6)。前は「積分する式を書いてください」）。字句の段階で補うので、
 * 値・厳密値の道・「∫ 積分を描く」の図・積分の分類が、1 を書いたときと同じになる。
 * d の文字の並びの後が項の終わり（式の終わり・+・−・関係・閉じ括弧・外側の積分の d）のときだけ。後ろに式が続く ∬ dx\,dy\,f は、
 * 何を積分するかが分からないので補わない（∫_a^b dx\,f の形は、先に normalizeLeadingDifferentials が ∫_a^b f\,dx にしている）。
 * ベクトルの d\mathbf{r}（1 を掛けるとベクトルの積分にならない）・弧長 |dz|（前から中身 1）も補わない
 */
function fillUnitIntegrands(toks: Token[]): Token[] {
  if (!toks.some((t) => INTEGRALS.has(t))) return toks
  let out = toks
  // 後ろの積分から（前に 1 を入れても、まだ見ていない前の積分の位置は変わらない）
  for (let i = out.length - 1; i >= 0; i--) {
    if (!INTEGRALS.has(out[i])) continue
    const multi = foldsOf(out[i])
    const head = limitsAt(out, i)
    let span
    try {
      span = integrandSpan(out, head.k, multi)
    } catch {
      continue
    }
    if (span.vector || span.arc || out.slice(head.k, span.end).some((t) => !SPACES.has(t))) continue
    let n = span.next
    while (SPACES.has(out[n] ?? '')) n++
    const next = out[n]
    if (next !== undefined && !UNIT_INTEGRAND_STOPS.has(next) && !RELATIONS.has(next) && differentialAt(out, n) === null) continue
    out = [...out.slice(0, head.k), '1', '\\,', ...out.slice(head.k)]
  }
  return out
}

/** 分母の 1 つの因子（文字・数・括弧・\sqrt と、その添字・肩）の終わり。読めなければ start */
function factorEnd(toks: Token[], start: number): number {
  const pair = (k: number, open: Token, close: Token) => {
    let depth = 0
    for (; k < toks.length; k++) {
      if (toks[k] === open) depth++
      else if (toks[k] === close && --depth === 0) return k + 1
    }
    return -1
  }
  const t = toks[start] ?? ''
  let end = start
  if (t === '(' || t === '{') end = pair(start, t, t === '(' ? ')' : '}')
  else if (t === '\\left') end = pair(start, '\\left', '\\right') + 1
  else if (t === '|') end = toks.indexOf('|', start + 1) + 1
  else if (t === '\\sqrt' && toks[start + 1] === '{') end = pair(start + 1, '{', '}')
  else if (/^\d$/.test(t)) while (/^[\d.]$/.test(toks[end] ?? '')) end++
  else if (/^[A-Za-z]$/.test(t) || FORM_LETTERS.has(t) || t === '\\pi') end = start + 1
  if (end <= start) return start
  while (toks[end] === '^' || toks[end] === '_') {
    const to = toks[end + 1] === '{' ? pair(end + 1, '{', '}') : end + 2
    if (to <= end || to > toks.length) return start
    end = to
  }
  return end
}

/**
 * 微分を分子に書いて割る積分 \int_1^2 dx/x・\oint_C dz/z・\int f(x)\,dx/x を、\int_1^2\frac{1}{x}dx と同じ並びに。
 * 分母は 1 つの因子（dx/(1+x^2)・dz/z^2）で、その後が項の終わりのときだけ（dx/x\ln x は、どこまで分母か決まらない）
 */
function dividedDifferentials(toks: Token[]): Token[] {
  if (!toks.includes('/') || !toks.some((t) => INTEGRALS.has(t))) return toks
  let out = toks
  for (let i = out.length - 1; i >= 0; i--) {
    if (!INTEGRALS.has(out[i])) continue
    const head = limitsAt(out, i)
    let span
    try {
      span = integrandSpan(out, head.k, foldsOf(out[i]))
    } catch {
      continue
    }
    if (span.vector) continue
    let n = span.next
    while (SPACES.has(out[n] ?? '')) n++
    if (out[n] !== '/') continue
    let from = n + 1
    while (SPACES.has(out[from] ?? '')) from++
    const end = factorEnd(out, from)
    let after = end
    while (SPACES.has(out[after] ?? '')) after++
    const next = out[after]
    if (end === from || next !== undefined && !UNIT_INTEGRAND_STOPS.has(next) && !RELATIONS.has(next) && differentialAt(out, after) === null) continue
    const body = out.slice(head.k, span.end)
    const top = body.some((t) => !SPACES.has(t)) ? body : ['1']
    out = [...out.slice(0, head.k), '\\frac', '{', ...top, '}', '{', ...out.slice(from, end), '}', ...out.slice(span.end, span.next), ...out.slice(end)]
  }
  return out
}

/** ∫_a^b dx ∫_c^d dy f を、同じ計算になる ∫_a^b ∫_c^d f dy dx にそろえる。 */
function normalizeLeadingDifferentials(toks: Token[]): Token[] {
  if (!toks.some((t) => SINGLE_INTEGRALS.has(t))) return toks
  const out: Token[] = []
  for (let start = 0; start < toks.length;) {
    let k = start
    const heads: Token[] = []
    const diffs: Token[][] = []
    while (SINGLE_INTEGRALS.has(toks[k])) {
      const head = limitsAt(toks, k)
      if (!head.sub?.length || !head.sup?.length) break
      let p = head.k
      while (SPACES.has(toks[p])) p++
      const d = differentialAt(toks, p)
      // ∫_0^1 dW_t は、時刻の付いた過程の微分（文書 41 の CG5）
      if (!d || d.vector || toks[p + d.len + 1] === '_') break
      const end = p + d.len + 1
      heads.push(...toks.slice(k, head.k))
      diffs.push(toks.slice(p, end))
      k = end
      while (SPACES.has(toks[k])) k++
    }
    if (diffs.length) {
      const end = leadingIntegralBodyEnd(toks, k)
      if (end > k) {
        out.push(...heads, ...normalizeLeadingDifferentials(toks.slice(k, end)), ...diffs.reverse().flat())
        start = end
        continue
      }
      // 中身が無い（∫_0^1 dx ∫_0^1 dy で終わる・+ が続く）なら、被積分関数 1 の累次積分にする（AB4 の ∫ dx を 1 と読むのと同じ）
      if (diffs.length > 1 && (k >= toks.length || UNIT_INTEGRAND_STOPS.has(toks[k]) || RELATIONS.has(toks[k]))) {
        out.push(...heads, '1', '\\,', ...diffs.reverse().flat())
        start = k
        continue
      }
    }
    out.push(toks[start++])
  }
  return out
}

/**
 * 先に d の文字を書いた積分（∫_a^b dφ …）の中身の終わり。中身は右の全部（文書 21 の D10。物理の書き方 ∫_0^{2π} dφ ∫_0^π sin θ dθ ∫_0^R r² f dr）。
 * 右の積分（上下の端のある 1 重の積分）は、その d まで丸ごと中身に入れて先へ進む（前は右の積分 1 つだけを包んだ。計算エンジンは続けて書いた積も
 * 中身に入れるので値は同じだったが、「∫ 積分を描く」の図・積分の選び（∫₁ ∫₂）は ∫_0^R … dr を φ の積分の外と見ていた）。
 * 中身は括弧の外の + −・関係の記号・カンマ・閉じ括弧の手前で終わる（和全体を積分するときは括弧で囲む）
 */
function leadingIntegralBodyEnd(toks: Token[], start: number): number {
  let depth = 0
  let end = start
  for (; end < toks.length; end++) {
    const t = toks[end]
    if (t === '\\left' || t === '\\right') {
      if (t === '\\right' && depth === 0) break
      depth += t === '\\left' ? 1 : -1
      end++
    } else if (t === '(' || t === '[' || t === '{' || t === '\\{' || t === '\\begin') depth++
    else if (t === ')' || t === ']' || t === '}' || t === '\\}' || t === '\\end') {
      if (depth === 0) break
      depth--
    } else if (depth === 0) {
      // 右の積分は、その d まで丸ごと中身に入れる（上下の端のある 1 重の積分だけ。ほかの積分があれば今までどおり何もしない）
      if (SINGLE_INTEGRALS.has(t)) {
        const head = limitsAt(toks, end)
        if (!head.sub?.length || !head.sup?.length) return start
        try {
          const span = integrandSpan(toks, head.k, 1)
          if (span.vars.length !== 1 || span.vector || span.end <= head.k) return start
          end = span.next - 1
          continue
        } catch {
          return start
        }
      }
      if (differentialAt(toks, end) || INTEGRALS.has(t)) return start
      // 先頭の + は中身に入れない（∫_0^2 dx+1 は ∫_0^2 dx（= 2）に 1 を足す。AB4 で ∫ dx を 1 と読むので揃える。2026-12-09 に決定）。
      // 先頭の − は今までどおり中身（∫ dx (−x) の意味で書く人がいる）
      if (t === '+' && end === start) return start
      const signed = t === '+' || t === '-' || t === '−'
      if ((signed && end > start) || t === ',' || t === ';' || t === '=' || t === '&' || t === '\\\\' || RELATIONS.has(t)) break
    }
  }
  return depth === 0 && !['+', '-', '−'].includes(toks[end - 1]) ? end : start
}

/**
 * 中身の終わり（end の手前）が「\\cdot 単位ベクトル」（\\mathbf{T}・\\vec{n}・\\hat{n}・\\boldsymbol{N} など）なら、その文字と \\cdot の位置
 */
function unitVectorBefore(toks: Token[], start: number, end: number): { letter: string; at: number } | null {
  const wraps = ['\\mathbf', '\\vec', '\\hat', '\\boldsymbol', '\\mathbb', '\\overrightarrow']
  let k = end
  let letter: string | null = null
  if (toks[k - 1] === '}' && /^[A-Za-z]$/.test(toks[k - 2] ?? '') && toks[k - 3] === '{') {
    // \hat{\mathbf{n}} も
    if (wraps.includes(toks[k - 4])) {
      letter = toks[k - 2]
      k -= 4
    }
  } else if (/* \\hat{\\mathbf{n}} */ toks[k - 1] === '}' && toks[k - 2] === '}' && /^[A-Za-z]$/.test(toks[k - 3] ?? '') && toks[k - 4] === '{' && wraps.includes(toks[k - 5]) && toks[k - 6] === '{' && wraps.includes(toks[k - 7])) {
    letter = toks[k - 3]
    k -= 7
  } else if (toks[k - 1] === 'n') {
    // 太字にしない F \cdot n\,dS: \cdot の前がベクトル場の名前か、その値 F(x,y,z) のとき
    let j = k - 1
    while (j > start && SPACES.has(toks[j - 1])) j--
    const before = toks.slice(start, j - 1).filter((t) => !SPACES.has(t)).join('')
    if (toks[j - 1] !== '\\cdot' || !/^(?:[A-Z]|\\(?:mathbf|vec|boldsymbol)\{[A-Za-z]\})(?:(?:\\left)?\([^()]*\))?$/.test(before)) return null
    letter = 'n'
    k--
  }
  if (letter === null) return null
  while (k > start && SPACES.has(toks[k - 1])) k--
  if (toks[k - 1] !== '\\cdot' || k - 1 <= start) return null
  return { letter, at: k - 1 }
}

/** toks[p] から弧長の要素 |dz|・\left|dz\right|・\lvert dz\rvert（文字と、読む字句の数）。無ければ null */
function arcDifferentialAt(toks: Token[], p: number): { v: string; len: number } | null {
  const left = toks[p] === '\\left' ? 1 : 0
  if (!['|', '\\vert', '\\lvert'].includes(toks[p + left])) return null
  const d = differentialAt(toks, p + left + 1)
  if (!d || d.vector) return null
  const after = p + left + 1 + d.len + 1
  const right = left ? (toks[after] === '\\right' ? 1 : -1) : 0
  if (right < 0 || !['|', '\\vert', '\\rvert'].includes(toks[after + right])) return null
  return { v: d.v, len: after + right + 1 - p }
}

/** 複素数の経路の上を動く、積分の文字 */
const COMPLEX_PATH_LETTERS = new Set(['z', 'w', '\\zeta', '\\xi'])

/** 位置 from からの中身と、続けて書いた 2 つの弧長 |dz||dw|。中に別の積分があれば null（内側の積分の |dw| と、外側の |dz|） */
function doubleArcs(toks: Token[], from: number): { end: number; vars: [string, string]; next: number } | null {
  let depth = 0
  for (let p = from; p < toks.length; p++) {
    const t = toks[p]
    if (INTEGRALS.has(t)) return null
    const first = depth === 0 ? arcDifferentialAt(toks, p) : null
    if (first) {
      let q = p + first.len
      while (SPACES.has(toks[q] ?? '')) q++
      const second = arcDifferentialAt(toks, q)
      if (!second || second.v === first.v || ![first.v, second.v].every((v) => COMPLEX_PATH_LETTERS.has(v))) return null
      return { end: p, vars: [first.v, second.v], next: q + second.len }
    }
    if (['{', '(', '[', '\\{', '\\begin', '\\left'].includes(t)) depth++
    else if (['}', ')', ']', '\\}', '\\end', '\\right'].includes(t)) {
      depth--
      if (depth < 0) return null
    }
    // \left( の ( と \right) の ) は、\left・\right で数えた
    if (t === '\\left' || t === '\\right') p++
  }
  return null
}

/** 積分の下に並べた条件 `|z|=1,|w|=2`・`|z|=|w|=1` を、文字ごとの条件に。どちらの文字にも等式があるときだけ */
function curvePair(sub: Token[], vars: readonly string[]): [Token[], Token[]] | null {
  const uses = (part: Token[]) => vars.filter((v) => part.includes(v))
  const out: [Token[], Token[]] = [[], []]
  for (const cond of splitTop(sub, (t) => t === ',' || t === '\\land' || t === '\\wedge')) {
    const sides = splitTop(cond, (t) => t === '=')
    // |z| = |w| = 1 は、文字の無い辺とそれぞれ等しい
    const plain = sides.filter((s) => uses(s).length === 0)
    const parts = sides.length > 2 && plain.length === 1 ? sides.filter((s) => s !== plain[0]).map((s) => [...s, '=', ...plain[0]]) : [cond]
    for (const part of parts) {
      const own = uses(part)
      if (own.length !== 1) return null
      const at = out[vars.indexOf(own[0])]
      at.push(...(at.length > 0 ? [','] : []), ...part)
    }
  }
  return out.every((c) => c.includes('=')) ? out : null
}

// ---- 分割と測度の字句の道具（文書 28 の RL0）----

/** 上積分・下積分 `\overline{\int}_a^b`・`\overline{\int_a^b}`（`\underline` も）を、1 つの字句 `\upperint`・`\lowerint` と端にする。中身まで上線の下にある ∫ は共役のまま */
function outerIntegrals(toks: Token[]): Token[] {
  if (!toks.some((t, k) => (t === '\\overline' || t === '\\underline') && toks[k + 1] === '{' && SINGLE_INTEGRALS.has(toks[k + 2]))) return toks
  const out: Token[] = []
  for (let k = 0; k < toks.length; k++) {
    const t = toks[k]
    if ((t === '\\overline' || t === '\\underline') && toks[k + 1] === '{' && SINGLE_INTEGRALS.has(toks[k + 2])) {
      const end = closingBrace(toks, k + 1)
      if (end > 0 && limitsAt(toks, k + 2).k >= end) {
        out.push(t === '\\overline' ? '\\upperint' : '\\lowerint', ...toks.slice(k + 3, end))
        k = end
        continue
      }
    }
    out.push(t)
  }
  return out
}

/** 集合の位置に置いたときの文（∈ の右と同じ読み方。`\{0\}` も集合 ⦃0⦄） */
function setText(toks: Token[]): string {
  const text = new Converter(['k', '\\in', ...stripWhole(toks)]).run()
  return text.slice(text.indexOf('∈') + 1).trim()
}

/** 全体を包む丸括弧だけを外す（区間 (0,1) は、括弧の中にカンマがあるので外さない） */
function stripWhole(toks: Token[]): Token[] {
  const inner = stripParens(toks)
  return inner !== toks && splitTop(inner, (t) => t === ',').length === 1 ? inner : toks
}

/**
 * 数直線の集合の書き方（区間・ℝ・ℤ・波括弧と、その ∪・∩・∖）なら、その文。平面の集合 {(x,y) | …}・直積・読めないものは null。
 * `named` でなければ、名前だけの集合 `A` も null（呼び出しと区別が付かない）
 */
function lineSetText(toks: Token[], names = true): string | null {
  let text: string
  try {
    text = setText(toks)
  } catch {
    return null
  }
  const terms = splitOutside(text, (c) => SET_SIGNS.includes(c))?.map((t) => t.trim())
  if (!terms || terms.some((t) => t === '')) return null
  const line = (t: string): 'set' | 'name' | null => {
    if (/^[ℝℤℕℚ∅]$/.test(t)) return 'set'
    if (/^⦃[^⦃⦄]*⦄$/s.test(t) || /^⦃.*⦄$/s.test(t)) return /^⦃\s*\(/.test(t) ? null : 'set'
    if (/^[[(].*[\])]$/s.test(t)) {
      const parts = splitOutside(t.slice(1, -1), (c) => c === ',')
      if (parts?.length === 2 && parts.every((p) => p.trim() !== '')) return 'set'
      // 丸括弧が外れたときだけ中を見る（[a] は外れない。同じ字のまま呼ぶと終わらない）
      const inner = stripParens(toks)
      const wrapped = parts?.length === 1 && terms.length === 1 && inner.length < toks.length && lineSetText(inner, names) !== null
      return wrapped || /[∪∩∖]/.test(t) ? 'set' : null
    }
    if (/^[A-Za-z]\s*\^\(-1\)\s*[([].*[\])]$/s.test(t)) return 'set'
    return /^(?:[A-Z](?:_\(?\w+\)?)?|\{\w+\})$/.test(t) ? 'name' : null
  }
  const kinds = terms.map(line)
  if (kinds.includes(null) || /×/.test(outsideText(text))) return null
  return names || kinds.includes('set') || terms.length > 1 ? text : null
}

/** toks[k] から始まる集合 1 つ（波括弧・区間・名前と添字）の終わりの位置。集合でなければ null */
function setAtomEnd(toks: Token[], k: number): number | null {
  const span = braceSpan(toks, k) ?? bracketSpan(toks, k)
  if (span) return span.next
  if (!/^[A-Z]$/.test(toks[k] ?? '')) return null
  return toks[k + 1] === '_' ? limitsAt(toks, k).k : k + 1
}

/** `d\mu` の範囲と後ろが、測度の積分（[`Converter.measureIntegral`]）のものか: 数直線の集合の上か、`d\mu(x)`。平面の集合・名前の上の `d\mu` は今までどおり面積 */
function isMeasureRange(sub: Token[], after: Token[]): boolean {
  if (after[0] === '(' && /^[a-z]$/.test(after[1] ?? '') && after[2] === ')') return true
  if (after[0] === '\\left' && after[1] === '(' && /^[a-z]$/.test(after[2] ?? '') && after[3] === '\\right') return true
  return lineSetText(sub, false) !== null
}

/** 積分の d の後が 1 文字でないもの（測度・関数・全変動の |df|）。`at` は d の位置（中身の終わり）、`v` は動く文字、`next` は読み終わり */
type MeasureDifferential = { kind: 'measure' | 'function' | 'variation'; at: number; of: Token[]; v: string; next: number }

/** 関数の名前になる文字（`dg(x)`・`dF(x)`・`|df|`。変数の文字 dx(…)・dt(…) は今までどおり） */
const FUNCTION_LETTER = /^[f-hF-HΦ]$/
const MEASURE_LETTERS = new Set(['\\mu', '\\nu', '\\lambda', '\\#', '\\delta'])

/** 測度の後ろに (dx) を書いた `\mu(dx)`・`P(dx)`・`(\lambda+3\delta_2)(dt)`（文書 41 の CG1）。x(dx) のような小文字との積は読まない */
function kernelAt(toks: Token[], p: number): { of: Token[]; v: string; next: number } | null {
  const t = toks[p] ?? ''
  const group = bracketSpan(toks, p, ['('])
  const named = MEASURE_LETTERS.has(t) || t === '\\rho' || /^[A-Z]$/.test(t)
  if (!named && !group?.inner.some((x) => MEASURE_LETTERS.has(x))) return null
  const after = group ? group.next : limitsAt(toks, p).k
  let k = after
  while (SPACES.has(toks[k] ?? '')) k++
  const span = bracketSpan(toks, k, ['('])
  const inner = span?.inner.filter((x) => !SPACES.has(x)) ?? []
  const d = inner[0] === '\\mathrm' || inner[0] === '\\operatorname' ? inner.splice(0, 4).slice(2, 3)[0] : inner.shift()
  if (!span || (d !== 'd' && d !== '\\differentialD') || inner.length !== 1 || !/^[a-z]$/.test(inner[0])) return null
  return { of: group ? group.inner : toks.slice(p, after), v: inner[0], next: span.next }
}

/**
 * 積分の中身 `start` から、同じ深さで最初に出てくる d が 1 文字の変数でなければ、その読み方。ふつうの dx なら null。
 * くり返しの積分 `\int_B\int_Af\,d\mu(x)\,d\nu(y)`（文書 41 の CG9）では、内側の ∫ の d を 1 つずつ飛ばす
 */
function measureDifferentialAfter(toks: Token[], start: number): MeasureDifferential | null {
  let depth = 0
  let pending = 0
  for (let p = start; p < toks.length; p++) {
    const t = toks[p]
    if (INTEGRALS.has(t)) {
      if (depth > 0) continue
      if (t !== '\\int') return null
      pending++
      continue
    }
    if (pending > 0 && depth === 0) {
      // 内側の積分の d（測度でも、ふつうの dx でも）
      const own = measureDifferentialAfter(toks, p)
      if (own && own.at === p) {
        pending--
        p = own.next - 1
        continue
      }
      const d = differentialAt(toks, p)
      if (d && !d.vector) {
        pending--
        p += d.len
        continue
      }
    }
    const kernel = depth === 0 ? kernelAt(toks, p) : null
    if (kernel) return { kind: 'measure', at: p, ...kernel }
    if (depth === 0 && ['|', '\\vert', '\\lvert', '\\left'].includes(t)) {
      const arc = arcDifferentialAt(toks, p)
      if (arc) return FUNCTION_LETTER.test(arc.v) ? { kind: 'variation', at: p, of: [arc.v], v: '', next: p + arc.len } : null
    }
    if (t === '\\left' || t === '\\right') {
      if (t === '\\right' && depth === 0) return null
      depth += t === '\\left' ? 1 : -1
      p++
      continue
    }
    if (['{', '(', '[', '\\lbrack', '\\{', '\\begin'].includes(t)) depth++
    else if (['}', ')', ']', '\\rbrack', '\\}', '\\end'].includes(t)) {
      if (depth === 0) return null
      depth--
    }
    if (depth !== 0) continue
    const upright = (t === '\\mathrm' || t === '\\operatorname') && toks[p + 1] === '{' && toks[p + 2] === 'd' && toks[p + 3] === '}'
    if (t !== 'd' && t !== '\\differentialD' && !upright) continue
    let q = p + (upright ? 4 : 1)
    while (SPACES.has(toks[q] ?? '')) q++
    const head = toks[q] ?? ''
    /** 動く文字: 括弧の中の 1 文字 */
    const single = (span: { inner: Token[] } | null) => {
      const inner = span?.inner.filter((x) => !SPACES.has(x)) ?? []
      return inner.length === 1 && (/^[a-z]$/.test(inner[0]) || DIFF_GREEK.has(inner[0])) ? inner[0] : null
    }
    // 乱数の分布 dP_X も
    if (MEASURE_LETTERS.has(head) || (head === 'P' && toks[q + 1] === '_')) {
      const after = head === '\\#' ? q + 1 : limitsAt(toks, q).k
      const span = bracketSpan(toks, after, ['('])
      const v = single(span)
      return { kind: 'measure', at: p, of: toks.slice(q, after), v: v ?? '', next: v ? span!.next : after }
    }
    const paren = bracketSpan(toks, q, ['('])
    if (paren) {
      const inner = paren.inner
      // d(x,y) は面積（重積分）
      if (splitTop(inner, (x) => x === ',').length > 1) return null
      if (inner.some((x) => MEASURE_LETTERS.has(x)) || inner.includes('*')) {
        const span = bracketSpan(toks, paren.next, ['('])
        const v = single(span)
        return { kind: 'measure', at: p, of: inner, v: v ?? '', next: v ? span!.next : paren.next }
      }
      const v = movingLetter(inner)
      return v ? { kind: 'function', at: p, of: inner, v, next: paren.next } : null
    }
    if (head === '\\lfloor' || head === '\\lceil' || (head === '\\left' && ['\\lfloor', '\\lceil', '|'].includes(toks[q + 1]))) {
      const lr = head === '\\left'
      const close = toks.findIndex((x, k) => k > q && (lr ? x === '\\right' : x === (head === '\\lfloor' ? '\\rfloor' : '\\rceil')))
      if (close < 0) return null
      const of = toks.slice(q, close + (lr ? 2 : 1))
      const v = movingLetter(of)
      return v ? { kind: 'function', at: p, of, v, next: close + (lr ? 2 : 1) } : null
    }
    if (FUNCTION_LETTER.test(head)) {
      const span = bracketSpan(toks, q + 1, ['('])
      const v = single(span)
      if (v) return { kind: 'function', at: p, of: toks.slice(q, span!.next), v, next: span!.next }
    }
    return null
  }
  return null
}


/** 式の中の動く文字（座標・媒介変数の文字 1 つだけなら、それ） */
function movingLetter(toks: Token[]): string | null {
  const letters = [...new Set(toks.filter((t, k) => /^[r-z]$/.test(t) && toks[k + 1] !== '_'))]
  return letters.length === 1 ? letters[0] : letters.includes('x') ? 'x' : null
}

/** 読み終えた下付き（`_` と、その後の 1 文字か { }。次の番号が i）のすぐ前が、空の { } か */
function emptyGroupBefore(toks: Token[], i: number): boolean {
  let k = i - 1
  if (toks[k] === '}') {
    for (let depth = 0; k >= 0; k--) {
      if (toks[k] === '}') depth++
      else if (toks[k] === '{' && --depth === 0) break
    }
  }
  return toks[k - 1] === '_' && toks[k - 2] === '}' && toks[k - 3] === '{'
}

/**
 * 積分の中身の範囲。toks[start..end) が中身、vars はその後の「d + 文字」の変数、next は読み終わった位置。
 * 中身は、同じ深さで最初に出てくる「d + 文字」の手前まで。中身の中の積分（入れ子）の「d + 文字」は、その積分のものとして飛ばす
 */
function integrandSpan(toks: Token[], start: number, multi: number): { end: number; vars: string[]; vector: boolean; next: number; arc?: boolean } {
  let depth = 0
  let pending = 0
  for (let p = start; p < toks.length; p++) {
    const t2 = toks[p]
    // 弧長 |dz|（複素数の経路の上。文書 6 の Z1）
    const arc = depth === 0 ? arcDifferentialAt(toks, p) : null
    if (arc) {
      if (pending > 0) {
        pending--
        p += arc.len - 1
        continue
      }
      let end = p
      while (end > start && SPACES.has(toks[end - 1])) end--
      return { end, vars: [arc.v], vector: false, next: p + arc.len, arc: true }
    }
    if (t2 === '\\left' || t2 === '\\right') {
      if (t2 === '\\right' && depth === 0) break
      depth += t2 === '\\left' ? 1 : -1
      p++
      continue
    }
    // 内積 ⟨da, β⟩ の中の d a は、積分の dx ではない
    if (['{', '(', '[', '\\lbrack', '\\{', '\\begin', '\\langle'].includes(t2)) depth++
    else if (['}', ')', ']', '\\rbrack', '\\}', '\\end', '\\rangle'].includes(t2)) {
      if (depth === 0) break
      depth--
    }
    if (depth !== 0) continue
    if (t2 === '\\int' || t2 === '\\intop' || t2 === '\\smallint' || t2 === '\\oint') pending += 1
    else if (t2 === '\\iint' || t2 === '\\oiint') pending += 2
    else if (t2 === '\\iiint' || t2 === '\\iiiint') pending += foldsOf(t2)
    const d = differentialAt(toks, p)
    // 内側の積分の dμ(x)・μ(dx)（文書 41 の CG9）
    if (!d && pending > 0 && !INTEGRALS.has(t2)) {
      const own = measureDifferentialAfter(toks, p)
      if (own && own.at === p) {
        pending--
        p = own.next - 1
        continue
      }
    }
    if (!d) continue
    if (pending > 0) {
      pending--
      p += d.len
      continue
    }
    // F · dr の形なら、中身の最後の · は内積の印（中身に入れない）
    let end = p
    while (end > start && SPACES.has(toks[end - 1])) end--
    // F · T ds（単位接線）は F · dr、F · n dS（単位法線）は F · dS
    if (!d.vector && pending === 0) {
      const unit = unitVectorBefore(toks, start, end)
      // 平面の曲線を横切る F · n ds（{d_n}）
      if (unit && d.v === 's' && 'nN'.includes(unit.letter) && multi === 1) return { end: unit.at, vars: ['n'], vector: true, next: p + d.len + 1 }
      if (unit && ((d.v === 's' && 'Tt'.includes(unit.letter)) || (['S', 'A', '\\sigma'].includes(d.v) && 'nN'.includes(unit.letter)))) {
        return { end: unit.at, vars: [d.v === 's' ? 'r' : 'S'], vector: true, next: p + d.len + 1 }
      }
    }
    // 太字にしない F · dS・F · dr（· の後に d があるので、内積）
    if (!d.vector && toks[end - 1] === '\\cdot' && end - 1 > start && (d.v === 'S' || (d.v === 'r' && multi === 1))) {
      return { end: end - 1, vars: [d.v], vector: true, next: p + d.len + 1 }
    }
    if (d.vector) {
      if (toks[end - 1] !== '\\cdot') throw new LatexError('ベクトル場の積分は F \\cdot d\\mathbf{r} の形で書いてください')
      return { end: end - 1, vars: [d.v], vector: true, next: p + d.len + 1 }
    }
    // 続く「d + 文字」をまとめて読む（間の \, などの空白は飛ばす）
    const vars: string[] = []
    let q = p
    for (;;) {
      while (SPACES.has(toks[q] ?? '')) q++
      // dx_1 \cdots dx_n: 間の番号の変数
      let r = q
      if (vars.length > 0 && ELLIPSIS.has(toks[r] ?? '')) do r++
      while (SPACES.has(toks[r] ?? ''))
      const e = differentialAt(toks, r)
      if (!e || e.vector) break
      if (r > q) {
        const [a, b] = [vars[vars.length - 1], e.v].map((v) => /^([a-z])_(\d+)$/.exec(v))
        if (!a || !b || a[1] !== b[1] || Number(b[2]) <= Number(a[2])) break
        for (let k = Number(a[2]) + 1; k < Number(b[2]); k++) vars.push(`${a[1]}_${k}`)
      }
      vars.push(e.v)
      q = r + e.len + 1
    }
    return { end, vars, vector: false, next: q }
  }
  throw new LatexError('積分の変数を dx のように書いてください')
}

/** 下だけに範囲のある積分の中身が、外微分 `d(…)` で始まるか（∫_D d(x\\,dy)。上下の端のある ∫_a^b f\\,d(x^2) はスティルチェス積分のまま） */
function exteriorAt(toks: Token[], head: { sub: Token[] | null; sup: Token[] | null; k: number }): boolean {
  let k = head.k
  while (SPACES.has(toks[k] ?? '')) k++
  return head.sub !== null && head.sup === null && toks[k] === 'd' && (toks[k + 1] === '(' || (toks[k + 1] === '\\left' && toks[k + 2] === '('))
}

/** 微分形式の積分の文。範囲が区間の直積なら、その形のまま渡す（座標の文字は、形式から計算エンジンが決める） */
function formIntegral(sub: Token[], multi: number, rev: string, body: string): string {
  const box = boxText(sub)
  if (box !== null) return ` @intset(${box}; {form}${rev})(${body}) `
  // 点を結んだ折れ線 ∫_{(0,0) → (1,1)} ω
  const path = multi === 1 ? complexPathOf(sub) : null
  const corners = path !== null && 'points' in path ? tuplePoints(path.points) : null
  if (corners !== null) {
    const legs = corners.slice(1).map((q, k) => ` @intset((${q.map((c, j) => `(${corners[k][j]})+t*((${c})-(${corners[k][j]}))`).join(',')}),0<=t<=1; {form}${rev})(${body}) `)
    return legs.length === 1 ? legs[0] : ` (${legs.join('+')}) `
  }
  // 平面・空間の点の並び ∫_{{(1,2),(3,4)}} f（値の和。core/src/forms/volume.rs）
  const spots = multi === 1 ? pointListText(sub) : null
  if (spots !== null) return ` @intset((x,y),(x,y)∈${spots}; {form}${rev})(${body}) `
  const line = multi === 1 && regionNameOf(sub) === null && boundaryTokens(sub) === null ? lineSetText(sub, false) : null
  if (line !== null) return ` @lebint(${line}; {dx}; {auto})(${body}) `
  const pieces = regionsOf(sub, [], boundaryTokens(sub) === null ? Math.max(multi, 2) : multi).map((r) => ` @intset(${r}; {form}${rev})(${body}) `)
  return pieces.length === 1 ? pieces[0] : ` (${pieces.join('+')}) `
}

/** 点の並び {(1,2),(3,4)} の文。条件のある集合・数の並びは null */
function pointListText(sub: Token[]): string | null {
  const flat = sub.filter((t) => !SPACES.has(t) && t !== '\\left' && t !== '\\right')
  if (flat[0] !== '\\{' || flat.at(-1) !== '\\}' || flat.some((t) => t === '\\mid' || t === '|')) return null
  const points = splitTop(flat.slice(1, -1), (t) => t === ',')
  if (points.length === 0 || !points.every((p) => p[0] === '(' && p.at(-1) === ')' && splitTop(p.slice(1, -1), (t) => t === ',').length > 1)) return null
  return `⦃${points.map((p) => new Converter(p).run().replace(/\s+/g, ' ').trim()).join(',')}⦄`
}

/** 閉区間の直積 [0,1]\times[0,2]・[0,1]^4 の文。ほかの範囲は null */
function boxText(sub: Token[]): string | null {
  if (sub[0] !== '[' && !(sub[0] === '\\left' && sub[1] === '[') && sub[0] !== '\\lbrack') return null
  const text = new Converter(sub).run().trim()
  const factors = splitOutside(text, (c) => c === '×' || c === '*')?.map((f) => f.trim())
  const interval = (f: string) => {
    const m = /^\[(.*)\](?:\s*\^\(\d+\))?$/s.exec(f)
    return m !== null && splitOutside(m[1], (c) => c === ',')?.length === 2
  }
  return factors && factors.every(interval) ? factors.join('×') : null
}

/**
 * 同じ区間の冪 `[0,1]^n`・`(0,1)^3`・`\mathbb R^n` を、1 つの文字 `dx`（か `dx_1\cdots dx_n`）で積む積分の、文字・端・次元。
 * `next` は、`\cdots dx_n` まで読んだ位置（toks[at] は `dx_1` の後ろ）。ほかの範囲・`dA` は null
 */
function letterBox(sub: Token[], variable: string, toks: Token[], at: number): { name: string; lo: string; hi: string; size: string; next: number } | null {
  const own = /^([a-z])(_1)?$/.exec(variable)
  if (!own) return null
  const flat = sub.filter((t) => !SPACES.has(t) && t !== '\\left' && t !== '\\right')
  // 数の冪は、もう直積 [0,1]\times[0,1] に開いてある
  const same = splitTop(flat, (t) => t === '\\times').map((f) => joinToks(f))
  const copies = same.length > 1 && !own[2] && same.every((f) => f === same[0]) ? String(same.length) : null
  let k = flat.length - 1
  if (copies === null && flat[k] === '}') for (let depth = 0; k >= 0; k--) if ((depth += flat[k] === '}' ? 1 : flat[k] === '{' ? -1 : 0) === 0) break
  if (copies === null && flat[k - 1] !== '^') return null
  const size = copies ?? new Converter(flat.slice(k)).run().trim()
  const base = copies !== null ? splitTop(flat, (t) => t === '\\times')[0] : flat.slice(0, k - 1)
  if (size === '' || size === '1') return null
  let ends: string[]
  if (/^\\mathbb\{?R\}?$/.test(joinToks(base).replace(/\s/g, ''))) ends = ['-∞', '∞']
  else {
    if (!'[('.includes(base[0] ?? '?') || !'])'.includes(base.at(-1) ?? '?')) return null
    const parts = splitTop(base.slice(1, -1), (t) => t === ',')
    if (parts.length !== 2) return null
    ends = parts.map((p) => new Converter(p).run().trim())
  }
  if (ends.includes('')) return null
  // dx_1 \cdots dx_n: 終わりの番号が次元
  let next = at
  if (own[2]) {
    let q = at
    while (SPACES.has(toks[q] ?? '') || ELLIPSIS.has(toks[q] ?? '')) q++
    const last = q > at ? differentialAt(toks, q) : null
    // 番号が文字の dx_n・dx_{2n}（番号が数なら、d の文字の並びを読む所が全部の変数にしている）
    const mark = last && !last.vector && last.v === own[1] ? q + last.len + 1 : -1
    if (mark < 0 || toks[mark] !== '_') return null
    const close = toks[mark + 1] === '{' ? closeBraceAt(toks, mark + 1) : mark + 1
    if (new Converter(toks.slice(mark + 1, close + 1)).run().trim() !== size) return null
    next = close + 1
  }
  return { name: own[1], lo: ends[0], hi: ends[1], size: /^\((.*)\)$/.exec(size)?.[1] ?? size, next }
}

/** 積分の中身に、同じ深さの d の文字が無ければ、最初の項の終わり（\oint_CA+1 は A まで）。後ろの項に d があれば（\int x+y\,dx）ふつうの積分なので null */
function bareIntegrandEnd(toks: Token[], start: number): number | null {
  let first: number | null = null
  for (let from = start; ; ) {
    let depth = 0
    let k = from
    if (toks[k] === '-' || toks[k] === '+') k++
    for (; k < toks.length; k++) {
      const t = toks[k]
      if (depth === 0 && arcDifferentialAt(toks, k)) return null
      if (t === '\\left' || t === '\\right') {
        if (t === '\\right' && depth === 0) break
        depth += t === '\\left' ? 1 : -1
        k++
        continue
      }
      if (depth === 0 && (['+', '-', '=', ',', ';', '&', '\\\\', '\\ne', '\\neq', '\\approx'].includes(t) || RELATIONS.has(t) || INTEGRALS.has(t))) break
      if (['{', '(', '[', '\\{', '\\begin'].includes(t)) depth++
      else if (['}', ')', ']', '\\}', '\\end'].includes(t)) {
        if (depth === 0) break
        depth--
      }
      if (depth === 0 && differentialAt(toks, k)) return null
    }
    if (first === null) {
      // 入れ子の積分の中身は、今までの道で
      if (toks.slice(from, k).every((t) => SPACES.has(t) || t === '-' || t === '+') || INTEGRALS.has(toks[k] ?? '')) return null
      first = k
    }
    if (toks[k] !== '+' && toks[k] !== '-') return first
    from = k
  }
}

/** 微分形式の名前に使うギリシャ文字 */
const FORM_LETTERS = new Set(['\\omega', '\\Omega', '\\alpha', '\\beta', '\\gamma', '\\eta', '\\theta', '\\vartheta', '\\sigma', '\\tau', '\\varphi', '\\phi', '\\psi', '\\xi', '\\zeta', '\\chi', '\\kappa', '\\lambda', '\\mu', '\\nu', '\\rho'])

/**
 * 積分の中身が、名前の付いた微分形式 \omega・2\omega・d\omega・d(x\,dy) か、∧ でつないだ形式 x\,dy\wedge dz + … なら、その終わり（文書 36 の RG2）。
 * ふつうの積分（同じ深さに dx があって ∧ が無い）なら null。名前だけの形式は 1 つの項まで、∧ の形式は、∧ のある項が続くところまで
 */
function formIntegrandEnd(toks: Token[], start: number): number | null {
  /** 項の終わり・∧ があるか・同じ深さに d の文字があるか・形式の名前か d(…) があるか */
  const term = (from: number) => {
    let depth = 0
    let [wedge, plain, any, named] = [false, false, false, false]
    // 大きさ |σ_s∧σ_t|・‖σ_s∧σ_t‖ の中か（中の ∧ はベクトルの外積で、値は数。形式の ∧ ではない）
    let sized = 0
    const BARS = ['|', '\\|', '\\vert', '\\Vert', '\\lvert', '\\lVert', '\\rvert', '\\rVert']
    let k = from
    if (toks[k] === '-' || toks[k] === '+') k++
    for (; k < toks.length; k++) {
      const t = toks[k]
      if (t === '\\left' || t === '\\right') {
        if (t === '\\right' && depth === 0) break
        depth += t === '\\left' ? 1 : -1
        k++
        if (BARS.includes(toks[k])) sized += t === '\\left' ? 1 : -1
        continue
      }
      if (BARS.includes(t)) sized += t.startsWith('\\l') || (!t.startsWith('\\r') && sized === 0) ? 1 : -1
      if (depth === 0 && (['+', '-', '=', ',', ';', '&', '\\\\', '\\ne', '\\approx'].includes(t) || RELATIONS.has(t) || INTEGRALS.has(t))) break
      if (['{', '(', '[', '\\{', '\\begin'].includes(t)) depth++
      else if (['}', ')', ']', '\\}', '\\end'].includes(t)) {
        if (depth === 0) break
        depth--
      }
      if ((t === '\\wedge' || t === '\\land') && sized <= 0) wedge = true
      const d = differentialAt(toks, k)
      if (d) {
        any = true
        if (depth === 0) plain = true
      }
      const name = t === '_' ? null : t
      if (name !== null && (FORM_LETTERS.has(name) || name === '\\flat')) named = true
      if (t === 'd' && (toks[k + 1] === '(' || (toks[k + 1] === '\\left' && toks[k + 2] === '('))) named = true
    }
    return { end: k, wedge: wedge && (any || named), plain, named }
  }
  const first = term(start)
  if (first.end <= start) return null
  if (first.wedge) {
    let end = first.end
    while (toks[end] === '+' || toks[end] === '-') {
      const next = term(end)
      if (!next.wedge) break
      end = next.end
    }
    return end
  }
  return !first.plain && first.named ? first.end : null
}

/**
 * 積分する領域（∬ の下）を、計算エンジンの @intset の引数「(x,y),条件,…」にする。
 * 集合 \{(x,y) \mid 条件\}（\mid・|・: で区切る）と、区間の直積 [0,1]\times[0,2]（変数は dx\,dy の順）を読む
 */
function regionOf(toks: Token[], vars: string[]): string {
  // 名前で書いた範囲（∬_D の D）は、その範囲の欄の中身に置き換える
  const name = regionNameOf(toks)
  if (name !== null) {
    const def = (REGIONS[name] ?? '').trim()
    toks = def === '' || def.includes('\\placeholder') ? namedSetTokens(toks, vars, 1) : tokenize(def)
  }
  // 集合の括弧を外す
  let inner = toks
  const strip = (open: Token[], close: Token[]) => {
    if (open.every((t, k) => inner[k] === t) && close.every((t, k) => inner[inner.length - close.length + k] === t)) {
      inner = inner.slice(open.length, inner.length - close.length)
      return true
    }
    return false
  }
  const isSet = strip(['\\left', '\\{'], ['\\right', '\\}']) || strip(['\\{'], ['\\}']) || strip(['\\lbrace'], ['\\rbrace'])
  if (isSet) {
    let depth = 0
    for (let k = 0; k < inner.length; k++) {
      const t = inner[k]
      if (t === '{' || t === '\\left') depth++
      else if (t === '}' || t === '\\right') depth--
      if (depth === 0 && (t === '\\mid' || t === '|' || t === ':' || t === '\\vert')) {
        // {z ∈ ℂ | …} の ∈ ℂ は、点の種類を言っているだけ
        const head = inner.slice(0, k)
        const belongs = head.findIndex((h) => h === '\\in')
        const plane = belongs > 0 && /^\\mathbb\{?C\}?$/.test(joinToks(head.slice(belongs + 1)).replace(/\s/g, ''))
        const point = new Converter(plane ? head.slice(0, belongs) : head).run()
        const condToks = inner.slice(k + 1)
        const cond = condToks.length === 0 ? '' : new Converter(expandListedRanges(condToks)).run()
        if (point === '' || cond === '') break
        return `${point},${cond}`
      }
    }
    throw new LatexError('積分する領域の集合は {(x,y) | 条件} の形で書いてください')
  }
  // 区間の直積 [a,b]×[c,d]
  const text = new Converter(toks).run()
  // 同じ区間のくり返し [0,1]^4・空間の全部 ℝ^4 は、区間の直積に開く
  const boxes = text.split(/[*×]/).flatMap((p) => {
    const m = /^(\[.+\]|ℝ)\s*\^\((\d+)\)$/.exec(p.trim())
    const one = m ? (m[1] === 'ℝ' ? '[-∞,∞]' : m[1]) : p.trim()
    return Array.from({ length: m ? Number(m[2]) : 1 }, () => one)
  })
  const ranges = boxes.map((b) => b.match(/^\[(.+),(.+)\]$/))
  if (ranges.every((m) => m) && ranges.length > 0) {
    // dA・dV（大文字 1 つ）なら、変数は x, y, z
    const names = vars.length === 1 && /^[A-Z]$|^sigma$/.test(vars[0]) ? ['x', 'y', 'z'].slice(0, ranges.length) : vars
    if (ranges.length !== names.length) throw new LatexError(`区間が ${ranges.length} 個あるので、dx\\,dy のように変数を ${ranges.length} 個書いてください`)
    const conds = ranges.map((m, k) => `${m![1].trim()}<=${names[k]}<=${m![2].trim()}`)
    const point = names.length === 1 ? names[0] : `(${names.join(',')})`
    return `${point},${conds.join(',')}`
  }
  throw new LatexError('積分する領域は、{(x,y) | 条件} か [0,1]×[0,2] の形で書いてください')
}

/**
 * 曲線の上の P dx に続く「± Q dy」「± R dz」（座標の d が 1 つずつで、重ならないもの）。toks[start] から読み、
 * 項ごとの符号・中身の範囲・d の文字と、読み終わった位置を返す（続かなければ terms は空、next は start）
 */
function formTerms(toks: Token[], start: number, first: string): { terms: { sign: string; from: number; end: number; next: number; v: string }[]; next: number } {
  const used = new Set([first])
  const terms: { sign: string; from: number; end: number; next: number; v: string }[] = []
  let next = start
  for (;;) {
    let k = next
    while (SPACES.has(toks[k] ?? '')) k++
    const sign = toks[k]
    if (sign !== '+' && sign !== '-') break
    let span
    try {
      span = integrandSpan(toks, k + 1, 1)
    } catch {
      break
    }
    if (span.vector || span.vars.length !== 1 || !COORD_LETTERS.has(span.vars[0]) || used.has(span.vars[0])) break
    if (toks.slice(k + 1, span.end).some((t) => INTEGRALS.has(t))) break // 別の積分の項
    used.add(span.vars[0])
    terms.push({ sign, from: k + 1, end: span.end, next: span.next, v: span.vars[0] })
    next = span.next
  }
  return { terms, next }
}

/**
 * 字句の並び。字句の段で誤りになる式（L システムの文字列の使えない文字など）は空（画面の欄の計算から投げない。
 * 誤りは式の行の変換が出す。文書 21 の RD5 の 224: 前は捕まえていない例外になった）
 */
function tokensOrEmpty(latex: string): Token[] {
  try {
    return tokenize(latex)
  } catch (e) {
    if (e instanceof LatexError) return []
    throw e
  }
}

/**
 * 式の中の、積分記号の下に直接書いた範囲（集合・区間の直積。名前で書いた範囲と、上下の端のある積分は除く）。出てきた順
 */
export function inlineRegions(latex: string): string[] {
  const toks = tokensOrEmpty(latex)
  const out: string[] = []
  for (let i = 0; i < toks.length; i++) {
    if (!INTEGRALS.has(toks[i])) continue
    const { sub: raw, sup, k } = limitsAt(toks, i)
    const sub = raw === null || sup !== null ? raw : regionOrientation(raw).sub
    if (sub === null || sup !== null || sub.length === 0 || regionNameOf(sub) !== null) continue
    // 境界の上の積分 ∮_{∂{…}} は、∂ の中の集合を範囲として描く（名前の ∂D は名前の範囲の欄で。文書 11 の BD5）
    const bd = boundaryTokens(sub)
    if (bd !== null) {
      if (regionNameOf(bd) === null && bd.length > 0) out.push(joinToks(bd))
      continue
    }
    // 条件だけの書き方（∬_{x² + y² ≤ 1}）は、d の文字と積分記号の数から点を決めた集合にする
    const multi = foldsOf(toks[i])
    let vars: string[] = []
    try {
      const span = integrandSpan(toks, k, multi)
      vars = span.vars
      // 複素積分の経路（|z| = 1・0 → 1 + i）は、平面の範囲として描けない（経路の図は文書 6 の Z4）
      if (classifyComplex({ sub, sup: null }, span, REGIONS, multi) !== null) continue
    } catch {
      // d が無い（書いている途中）
    }
    out.push(joinToks(regionTokens(sub, vars, multi)))
  }
  return out
}

/** 曲線の上の dx・dy・dz として読む文字 */
const COORD_LETTERS = new Set(['x', 'y', 'z'])
/** 点の座標として、書く順が決まっている文字の並び */
const POINT_ORDERS = [['x', 'y', 'z', 'w'], ['u', 'v', 'w'], ['s', 't'], ['p', 'q'], ['r', 'theta', 'z']]
/**
 * 範囲の点の座標の並び。∬_D x dy dx の dy dx は「先に y で積む」という順番で、D の点は (x, y) のまま
 * （d の順をそのまま使うと、[0,1]×[0,2] の 1 つ目の区間が y のものになり、値が変わる）。決まった順の無い組は d の順
 */
function pointOrder(vars: string[]): string[] {
  const order = POINT_ORDERS.find((o) => vars.every((v) => o.includes(v)))
  return order === undefined || new Set(vars).size !== vars.length ? vars : order.filter((v) => vars.includes(v))
}

/** 折れ線の矢印（0 \to 1 \to 1+i） */
const PATH_ARROWS = new Set(['\\to', '\\rightarrow', '\\longrightarrow'])

/**
 * 積分記号の下が、複素積分の経路の書き方のうち、計算エンジンの範囲の形（集合・等式）で書けないもの（文書 6 の Z1）:
 * 折れ線 0 \to 1 \to 1+i と点の並び [0, 1, 1+i]（3 点以上。2 点の [a, b] は区間のまま）は points、
 * 範囲の欄が空の名前（∮_γ。定義 γ(t) = … を使う）は name。どれでもなければ null
 */
function complexPathOf(sub: Token[]): { points: Token[][] } | { name: string } | null {
  const arrows = splitTop(sub, (t) => PATH_ARROWS.has(t))
  if (arrows.length >= 2) return { points: arrows }
  const span = bracketSpan(sub, 0, ['[', '\\lbrack'])
  if (span !== null && span.next === sub.length) {
    const items = splitTop(span.inner, (t) => t === ',')
    if (items.length >= 3) return { points: items }
  }
  const name = regionNameOf(sub)
  if (name !== null) {
    const def = (REGIONS[name] ?? '').trim()
    if (def === '' || def.includes('\\placeholder')) return { name }
  }
  // ギリシャ文字の添字の付いた経路 C_\varepsilon・\gamma_{\delta}（半径の文字）
  const at = sub[2] === '{' && sub.length === 5 && sub[4] === '}' ? 3 : sub.length === 3 ? 2 : -1
  if (at > 0 && sub[1] === '_' && regionNameOf([sub[0]]) !== null && greekEngineName(sub[at]) !== null) return { name: joinToks(sub) }
  return null
}

/** 積分の中身が `… d\\overline{z}`・`… d\\bar z` で終わるなら、中身の終わりと、その後ろの位置 */
function conjugateDifferential(toks: Token[], start: number): { end: number; next: number } | null {
  let depth = 0
  for (let k = start; k < toks.length; k++) {
    const t = toks[k]
    if (t === '\\left' || t === '\\right') {
      depth += t === '\\left' ? 1 : -1
      k++
      continue
    }
    if (depth === 0 && (RELATIONS.has(t) || INTEGRALS.has(t) || [',', ';', '=', '+', '-', '\\wedge'].includes(t) && k > start)) return null
    if (['{', '(', '['].includes(t)) depth++
    else if (['}', ')', ']'].includes(t)) depth--
    if (depth !== 0 || t !== 'd' || !['\\overline', '\\bar'].includes(toks[k + 1])) continue
    const next = toks[k + 2] === 'z' ? k + 3 : toks[k + 2] === '{' && toks[k + 3] === 'z' && toks[k + 4] === '}' ? k + 5 : -1
    // dz̄ ∧ dz は面の要素（微分形式の道）
    const after = toks.slice(next).find((t) => !SPACES.has(t))
    return next > 0 && after !== '\\wedge' && after !== '\\land' && after !== 'd' ? { end: k, next } : null
  }
  return null
}

/** 座標の組 `(0,0)`・`(1,2,3)` の成分。組でなければ null */
function pointParts(text: string): string[] | null {
  const t = text.trim()
  if (!t.startsWith('(') || !t.endsWith(')')) return null
  const parts = splitOutside(t.slice(1, -1), (c) => c === ',')
  return parts !== null && (parts.length === 2 || parts.length === 3) && parts.every((p) => p.trim() !== '') ? parts.map((p) => p.trim()) : null
}

/** 折れ線の点が全部、同じ数の座標の組 (a, b)・(a, b, c) なら、点ごとの座標の式。そうでなければ null */
function tuplePoints(points: Token[][]): string[][] | null {
  const out = points.map((p) => {
    const inner = stripParens(p)
    return inner.length === p.length ? [] : splitTop(inner, (t) => t === ',').map((c) => new Converter(c).run().trim())
  })
  const n = out[0]?.length ?? 0
  return (n === 2 || n === 3) && out.every((p) => p.length === n && p.every((c) => c !== '')) ? out : null
}

/** 等式の辺が |z − a|（中身が z の 1 次式）か: 等式は円 */
function circleSide(side: Token[]): boolean {
  const s = side.filter((t) => !SPACES.has(t) && t !== '\\left' && t !== '\\right')
  if (s.length < 3 || !['|', '\\vert', '\\lvert'].includes(s[0]) || !['|', '\\vert', '\\rvert'].includes(s[s.length - 1])) return false
  const inner = s.slice(1, -1)
  return inner.filter((t) => t === 'z').length === 1 && inner.every((t) => /^[A-Za-z0-9.+\-{}()]$/.test(t) || t === '\\frac' || t === '\\cdot')
}

/**
 * 円 |ζ − a| = r・名前の経路 γ・折れ線の上の、ζ の積分なら、下の欄と残りの字句の ζ を w にしたもの（w が使ってあれば u・v）。
 * d の後に ζ が無い・下の欄が経路でなければ null。替えるのは、この積分の後ろの全部（同じ行の後ろの ζ も、ふつう積分の文字）
 */
function zetaIntegral(sub: Token[], rest: Token[]): { sub: Token[]; rest: Token[] } | null {
  const zeta = (t: Token | undefined) => t === '\\zeta'
  const next = (k: number) => rest.slice(k + 1).find((t) => !SPACES.has(t))
  if (!rest.some((t, k) => t === 'd' && zeta(next(k)))) return null
  const circle = sub.some(zeta) && equalityCondition(sub)
  if (!circle && complexPathOf(sub) === null) return null
  const name = ['w', 'u', 'v'].find((n) => !sub.includes(n) && !rest.includes(n))
  if (name === undefined) return null
  const swap = (ts: Token[]) => ts.map((t) => (zeta(t) ? name : t))
  return { sub: swap(sub), rest: swap(rest) }
}

/**
 * 複素平面の格子 $\mathbb Z[i]$・$\mathbb Z[\omega]$・$\mathbb Z[\sqrt{-2}]$・$\mathbb Z+i\mathbb Z$ の元 `letter` を、整数 2 つの式 $a+b\theta$ にしたもの。
 * 条件の中の元も置き換える（$z\bar z$ は $|z|^2$ に。有限個かどうかを決めやすい）。実数の $\mathbb Z[\sqrt2]$（数直線に詰まる）などは null
 */
function latticeElement(letter: Token[], ring: Token[], cond: Token[]): { point: Token[]; letters: Token[]; cond: Token[] } | null {
  const own = letter.filter((t) => !isSpaceTok(t))
  if (own.length !== 1 || !/^[a-zA-Z]$/.test(own[0]) || cond.length === 0) return null
  const text = joinToks(ring.filter((t) => !isSpaceTok(t) && t !== '\\left' && t !== '\\right')).replace(/\s+/g, '').replace(/\\lbrack/g, '[').replace(/\\rbrack/g, ']')
  const m = /^\\mathbb\{?Z\}?(?:\[(i|\\omega|\\sqrt\{-\d+\}|\\sqrt\{\d+\}i|i\\sqrt\{?\d+\}?)\]|\+(i|\\omega)\\mathbb\{?Z\}?)$/.exec(text)
  if (m === null) return null
  const used = new Set(cond)
  const letters = ['a', 'b', 'm', 'n', 'p', 'q'].filter((v) => !used.has(v) && v !== own[0]).slice(0, 2)
  if (letters.length < 2) return null
  // √−2 は √2 i と書く（実数の式の √ は、負の数で値なし）
  const theta = (m[1] ?? m[2]).replace(/^\\sqrt\{-(\d+)\}$/, '\\sqrt{$1}i')
  const point = tokenize(`${letters[0]}+${letters[1]}${theta}`)
  // |z|² = a² + k b²（k は i なら 1）。ω などは絶対値のまま
  const k2 = theta === 'i' ? '' : /\d+/.exec(theta)?.[0] ?? null
  const norm = k2 === null ? ['|', ...point, '|', '^', '2'] : tokenize(`(${letters[0]}^2+${k2}${letters[1]}^2)`)
  const z = own[0]
  const bar = (k: number): number => (!['\\bar', '\\overline'].includes(cond[k]) ? -1 : cond[k + 1] === z ? k + 2 : cond[k + 1] === '{' && cond[k + 2] === z && cond[k + 3] === '}' ? k + 4 : -1)
  const out: Token[] = []
  const isBar = (t: Token | undefined) => ['|', '\\vert', '\\lvert', '\\rvert'].includes(t ?? '')
  for (let k = 0; k < cond.length; k++) {
    const square = isBar(cond[k]) && cond[k + 1] === z && isBar(cond[k + 2]) && cond[k + 3] === '^' ? (cond[k + 4] === '2' ? k + 5 : cond.slice(k + 4, k + 7).join('') === '{2}' ? k + 7 : -1) : -1
    if (square > 0) {
      out.push(...norm)
      k = square - 1
    } else if (cond[k] === z && bar(k + 1) > 0) {
      out.push(...norm)
      k = bar(k + 1) - 1
    } else if (cond[k] === z) out.push('(', ...point, ')')
    else out.push(cond[k])
  }
  return { point, letters, cond: out }
}

/** `[x^n]` の後ろに来ると、係数を取り出す式と読む命令（括弧・分数・和・積・根号・関数） */
const SERIES_HEADS = new Set(['(', '\\frac', '\\dfrac', '\\tfrac', '\\prod', '\\sum', '\\sqrt', '\\exp', '\\sin', '\\cos', '\\tan', '\\sinh', '\\cosh', '\\tanh', '\\ln', '\\log', '\\arctan', '\\arcsin'])

/**
 * 母関数の係数 `[x^n]f(x)`・`[x^2y^3](1+x+y)^5`（文書 44）の、文字と番号の並び。`inner` は角括弧の中、`rest` は後ろ。
 * 中身が文字のべきの積で、すぐ後ろの式がその文字の全部を使うときだけ（`[x^2]` だけ・`[x^2]+1`・`[x^2]\cdot(1+x)`・`[x](1+x)` はガウス記号のまま。
 * べきの無い `[q]` は、座標でも媒介変数でもない文字のときだけ）
 */
function coefficientOf(inner: Token[], rest: Token[]): { v: Token; n: Token[] }[] | null {
  const parts: { v: Token; n: Token[] }[] = []
  let powered = false
  for (let k = 0; k < inner.length; ) {
    const v = inner[k++]
    if (!/^[a-z]$/.test(v) || v === 'e' || v === 'i' || parts.some((p) => p.v === v)) return null
    let n: Token[] = ['1']
    if (inner[k] === '^') {
      powered = true
      if (inner[k + 1] === '{') {
        const close = inner.indexOf('}', k)
        if (close < 0) return null
        n = inner.slice(k + 2, close)
        k = close + 1
      } else {
        n = inner.slice(k + 1, k + 2)
        k += 2
      }
      if (n.length === 0 || n.some((t) => !/^(?:[0-9a-z+\-])$/.test(t) || t === v)) return null
    }
    parts.push({ v, n })
  }
  if (parts.length === 0 || (!powered && parts.some((p) => /^[xyzt]$/.test(p.v)))) return null
  // すぐ後ろの項の終わり（関係・カンマ・括弧の外の + −）まで
  let depth = 0
  let end = 0
  for (; end < rest.length; end++) {
    const t = rest[end]
    if (t === '\\left' || ['(', '[', '{', '\\{'].includes(t)) depth++
    else if (t === '\\right' || [')', ']', '}', '\\}'].includes(t)) {
      if (depth === 0) break
      depth--
    } else if (depth === 0 && (['+', '-', '−', ',', ';'].includes(t) || isRelationTok(t))) break
  }
  const term = rest.slice(0, end)
  const head = term[0]
  const series = SERIES_HEADS.has(head ?? '') || (head === '\\left' && term[1] === '(') || (head === 'e' && term[1] === '^') ||
    /^(?:\\exponentialE|\\mathrm\{e\})\^/.test(term.slice(0, 5).join('')) ||
    ((/^[A-Za-z]$/.test(head ?? '') || greekEngineName(head ?? '') !== null) && (term[1] === '(' || (term[1] === '\\left' && term[2] === '(')) && !parts.some((p) => p.v === head))
  return series && parts.every((p) => term.includes(p.v)) ? parts : null
}

/** 積分記号の下が、集合か範囲の名前（区間の直積 [0,1]×[0,2] ではない）か。P dx + Q dy を曲線の上の積分として読むのはこのときだけ */
function isCurveRegion(sub: Token[]): boolean {
  sub = regionOrientation(sub).sub
  if (regionNameOf(sub) !== null || boundaryTokens(sub) !== null) return true
  return sub[0] === '\\{' || (sub[0] === '\\left' && sub[1] === '\\{') || equalityCondition(sub)
}

// ---- 名前で書いた積分の範囲（∬_D f dA の D）----
// 積分記号の下に範囲そのものを書くと、小さくて読みにくく、式も長くなる。下に 1 文字（D・C・V・Ω など）だけを書き、
// 範囲は式の下の欄に書く。同じ名前はどの式でも同じ範囲を指す

/** 範囲の名前（積分記号の下の文字。"D"・"\\Omega" など）→ 範囲の LaTeX（{(x,y) | 条件} か [0,1]×[0,2]） */
let REGIONS: Record<string, string> = {}

/** 範囲の欄の中身を知らせる（latexToText が積分の範囲を置き換えるのに使う） */
export function setRegions(regions: Record<string, string>) {
  REGIONS = regions
  forgetTexts() // 範囲の中身で変換の結果が変わるので、覚えた結果を捨てる
}

/** `a*b=a-b` の行で、記号 * に演算を決めているか（決めていれば、シートの * は掛け算でなくその演算。文書 43） */
let STAR_OPERATION = false
/** 行の並びに、* の演算を決める行 `a*b=…`・`*:A\\times A\\to A` があるか。右辺に両方の文字が無ければ（x*y=1 など）、等式のまま */
export function definesStar(rows: readonly string[]): boolean {
  return rows.some((r) => {
    if (/^\s*\*\s*(?::|\\colon)/.test(r)) return true
    const m = /^\s*([A-Za-z])\s*\*\s*([A-Za-z])\s*=(.*)$/s.exec(r)
    return !!m && m[1] !== m[2] && [m[1], m[2]].every((n) => rawTokenize(m[3]).includes(n))
  })
}
/** * が演算の記号かを知らせる */
export function setStarOperation(on: boolean) {
  if (STAR_OPERATION === on) return
  STAR_OPERATION = on
  forgetTexts()
}

/** 一覧の行で決めてある大文字の名前（A(x,y)=…・A=…・A:V→W・A∈M）。この名前の A(1,2) は値で、点の書き方でない。知らされていなければ null で、点の行は読まない */
let OWN_CAPITALS: string | null = null
/** 行の並びで決めている大文字の名前を、決まった順に並べたもの（[`setOwnCapitals`] に渡す） */
export function ownCapitals(rows: readonly string[]): string {
  const names = new Set<string>()
  for (const r of rows) {
    const m = /^\s*(?:\\(?:mathrm|mathbf|operatorname)\s*\{\s*)?([A-Z])(?![A-Za-z])/.exec(r)
    if (m && /[=:]|\\(?:colon|in|sim|coloneqq)(?![A-Za-z])/.test(r)) names.add(m[1])
  }
  return [...names].sort().join('')
}
export function setOwnCapitals(names: string | null) {
  if (OWN_CAPITALS === names) return
  OWN_CAPITALS = names
  forgetTexts()
}
/** 点だけの行 A(1,2)・P(a,0)（学校の書き方）を A=(1,2) に。数か、スライダーによく使う文字の座標が 2 つか 3 つで、A の定義が無いとき */
function pointRow(text: string): string {
  const m = /^\s*([A-Z])((?:_(?:\d+|\(\d+\)))?)\s*(\([^=<>≤≥≠∈;]*\))\s*$/.exec(text)
  if (!m || OWN_CAPITALS === null || OWN_CAPITALS.includes(m[1]) || !/\d/.test(m[3])) return text
  if (/[a-zA-Z]/.test(m[3].replace(/sqrt|(?<![a-zA-Z])(?:pi|[abcdhkmpqrs])(?![a-zA-Z(])/g, ''))) return text
  let [depth, commas] = [0, 0]
  for (const c of m[3].slice(1, -1)) {
    if (c === '(') depth++
    else if (c === ')') depth--
    else if (c === ',') commas += depth === 0 ? 1 : 9
    if (depth < 0) return text
  }
  return depth === 0 && (commas === 1 || commas === 2) ? `${m[1]}${m[2]}=${m[3]}` : text
}

/** シートの行で定義した集合（範囲の名前 → 集合の LaTeX。[`sheetSetDefinition`]）。欄を隠した名前の図（∂D の「∫ 積分を描く」）に使う（AB4） */
let SHEET_SETS: Record<string, string> = {}

/** シートの行で定義した集合を知らせる（計算の道は変えない。値は計算エンジンがシートの定義を引く） */
export function setSheetSets(sets: Record<string, string>) {
  SHEET_SETS = sets
}

/** シートの行 `C(t)=(…),\ a\le t\le b` で決めた経路（範囲の名前 → 点の集合 `\{(…)\mid a\le t\le b\}`。[`pathSetDefinition`]）。∫_C の図に使う */
let PATH_SETS: Record<string, string> = {}

/** シートの行で決めた経路を知らせる（図だけに使う。値は計算エンジンがシートの定義を引く） */
export function setPathSets(sets: Record<string, string>) {
  PATH_SETS = sets
}

/** 範囲の欄で「向きを逆にする」を入れた範囲の名前（文書 11 の BD6 の D8） */
let REVERSED: Set<string> = new Set()

/** 「向きを逆にする」を入れた範囲の名前を知らせる（同じ名前を使う全部の積分に、計算エンジンの印 {rev} を付ける） */
export function setReversedRegions(names: Iterable<string>) {
  REVERSED = new Set(names)
  forgetTexts()
}

/**
 * 積分記号の下の範囲の向き（文書 11 の BD6 の D8）。先頭の −（\int_{-C}・\iint_{-S}・\oint_{-\partial S}・\oint_{\partial(-S)}）を外し、
 * 範囲の欄で「向きを逆にする」を入れた名前なら、もう一度逆にする（−S の S に入れていれば元の向き）。
 * sub は − を外した字句、rev は向きを逆にするか。− の後が範囲の名前・集合・∂ でなければ（∬_{−x ≤ y} などの条件）外さない
 */
export function regionOrientation(sub: string[], reversed: Set<string> = REVERSED): { sub: string[]; rev: boolean } {
  const solid = (ts: Token[]) => ts.filter((t) => t !== ' ' && !SPACES.has(t))
  const minus = (t: Token | undefined) => t === '-' || t === '−'
  const regionLike = (ts: Token[]) => {
    const t = solid(ts)
    return regionNameOf(t) !== null || t[0] === '\\{' || t[0] === '\\lbrace' || (t[0] === '\\left' && t[1] === '\\{') || (t[0] === '\\partial' && t[1] !== '_')
  }
  let toks = sub
  let rev = false
  const lead = solid(sub)
  if (minus(lead[0]) && regionLike(lead.slice(1))) {
    rev = true
    toks = lead.slice(1)
  }
  const bd = boundaryTokens(toks)
  if (bd !== null) {
    let inner = bd
    if (minus(inner[0]) && regionLike(inner.slice(1))) {
      rev = !rev
      inner = inner.slice(1)
      toks = ['\\partial', '(', ...inner, ')']
    }
    const name = regionNameOf(inner)
    if (name !== null && reversed.has(name)) rev = !rev
    return { sub: toks, rev }
  }
  const name = regionNameOf(solid(toks))
  if (name !== null && reversed.has(name)) rev = !rev
  return { sub: toks, rev }
}

/**
 * 変換した結果（変換できなかったときは、その LatexError）。同じ LaTeX を何度も変換するので覚えておく
 * （再生中・計算し直しのたびに、全部の行の式を変換していた）。結果は LaTeX と範囲の中身だけで決まる
 */
/** 覚えておく文の数（行の多い一覧の、全部の行が入る大きさ） */
const KEEP_TEXTS = 20_000
const textCache = new Map<string, string | LatexError>()

const GREEK: Record<string, string> = {
  '\\Gamma': 'Γ', '\\Delta': 'Δ', '\\Theta': 'Θ', '\\Lambda': 'Λ', '\\Xi': 'Ξ', '\\Pi': 'Π', '\\Sigma': 'Σ', '\\Phi': 'Φ', '\\Psi': 'Ψ', '\\Omega': 'Ω',
  '\\alpha': 'α', '\\beta': 'β', '\\gamma': 'γ', '\\delta': 'δ', '\\eta': 'η', '\\sigma': 'σ', '\\omega': 'ω', '\\partial': '∂',
}

/**
 * 点ごとの集合の 1 つ `F(2)`・`S^{1/2}`（文書 26 の SN16。大文字の名前。`F_2` は範囲の名前の読み）が `at` から始まるなら、終わりの次の位置。
 * 補集合 A^c・逆関係 R^{-1} は除く
 */
function setMemberSpan(toks: Token[], at: number): number | null {
  if (!/^[A-Z]$/.test(toks[at] ?? '')) return null
  const paren = bracketSpan(toks, at + 1, ['('])
  if (paren !== null) return paren.inner.length > 0 ? paren.next : null
  if (toks[at + 1] !== '^' || toks[at + 2] === undefined) return null
  if (toks[at + 2] !== '{') return /^[a-z0-9]$/.test(toks[at + 2]) && toks[at + 2] !== 'c' ? at + 3 : null
  let depth = 0
  for (let k = at + 2; k < toks.length; k++) {
    if (toks[k] === '{') depth++
    else if (toks[k] === '}' && --depth === 0) {
      const index = toks.slice(at + 3, k).join('')
      return index === '' || index === 'c' || index === '-1' ? null : k + 1
    }
  }
  return null
}

/** 積分記号の下の全体が、点ごとの集合の 1 つ（F(2)・S^{1/2}）か、数の添字の付いた S_{0.5}・F_{1/2} か */
function isSetMember(sub: Token[]): boolean {
  if (setMemberSpan(sub, 0) === sub.length) return true
  return /^[A-Z]$/.test(sub[0] ?? '') && sub[1] === '_' && sub[2] === '{' && sub.indexOf('}', sub.length - 1) === sub.length - 1 && !sub.includes(',') && regionNameOf(sub) === null
}

/** 積分記号の下が範囲の名前（1 文字）なら、その名前。そうでなければ null */
function regionNameOf(sub: Token[]): string | null {
  const head = (t: Token | undefined) => t !== undefined && (/^[A-Za-z]$/.test(t) || t in GREEK)
  if (sub.length === 1) return head(sub[0]) ? sub[0] : null
  // 添字の付いた名前 C_1・D_{12}・C_{a}（"C_1"・"D_12" を名前にする）
  if (!head(sub[0]) || sub[1] !== '_') return null
  const idx = sub[2] === '{' && sub[sub.length - 1] === '}' ? sub.slice(3, -1) : sub.slice(2)
  if (idx.length === 0 || !idx.every((t) => /^[A-Za-z0-9]$/.test(t)) || (sub[2] !== '{' && idx.length !== 1)) return null
  return `${sub[0]}_${idx.join('')}`
}

/** 範囲の名前の表示（"\\Omega" → "Ω"、"C_1" → "C₁"） */
export function regionLabel(name: string): string {
  const [head, idx] = name.split('_')
  const sub = idx === undefined ? '' : /^\d+$/.test(idx) ? [...idx].map((d) => '₀₁₂₃₄₅₆₇₈₉'[Number(d)]).join('') : `_${idx}`
  return (GREEK[head] ?? head) + sub
}

/**
 * 積分記号の下（名前なら範囲の欄の中身）を、集合か区間の直積の形のトークンにする。
 * 条件だけの書き方 ∬_{x² + y² ≤ 1}（よく使う略記）は、点を d の文字（dx dy）か積分記号の数（∬ なら (x, y)）にした集合にする
 */
function regionTokens(sub: Token[], vars: string[], multi: number): Token[] {
  // 単位円周 S^1・単位球面 S^2
  const sphere = unitSphere(sub)
  if (sphere !== null) {
    // 複素積分の S^1 は |z| = 1
    if (vars.length === 1 && /^[zw]$/.test(vars[0]) && sphere.includes('x,y\\right')) return regionTokens(tokenize(`\\left|${vars[0]}\\right|=1`), vars, multi)
    return tokenize(sphere)
  }
  if (isSetMember(sub)) return namedSetTokens(sub, vars, multi)
  let toks = sub
  const name = regionNameOf(sub)
  if (name !== null) {
    const def = (REGIONS[name] ?? '').trim()
    // 欄が空の名前は、シートの行で定義した集合（C: x^2+y^2=1・C=\{…\}）として計算エンジンに渡す（2026-12-09 の AB2c の Q10）。
    // 定義も無ければ、計算エンジンが「欄に書くか、行で定義してください」と言う
    if (def === '' || def.includes('\\placeholder')) return namedSetTokens(sub, vars, multi)
    toks = tokenize(def)
  }
  const isSet = toks[0] === '\\{' || (toks[0] === '\\left' && toks[1] === '\\{')
  const hasRel = splitTop(toks, (t) => t === ',').some((p) => p.some((t) => RELATIONS.has(t) || t === '=' || t === '\\in'))
  if (!isSet && hasRel && !toks.some((t) => SET_OPS.has(t))) {
    const surface = manifoldPoint(toks, vars, multi)
    if (surface !== null) return ['\\left', '\\{', '\\left', '(', ...surface.flatMap((v, k) => (k === 0 ? [v] : [',', v])), '\\right', ')', '\\mid', ...toks, '\\right', '\\}']
    const coords = vars.length > 0 && vars.every((v) => /^[a-z](?:_\d+)?$/.test(v)) && !vars.includes('s') ? vars : null
    const n = vars.length === 1 && vars[0] === 'A' ? 2 : vars.length === 1 && vars[0] === 'V' ? 3 : Math.max(multi, coords?.length ?? 0)
    const names = coords ?? ['x', 'y', 'z', 'w'].slice(0, n)
    const point = names.flatMap((v, k) => (k === 0 ? tokenize(v) : [',', ...tokenize(v)]))
    return ['\\left', '\\{', '\\left', '(', ...point, '\\right', ')', '\\mid', ...toks, '\\right', '\\}']
  }
  return toks
}

/** 積分記号の下が、括弧の無い等式の条件（`x^2+y^2=1`・`y=x^2, 0\le x\le1`）か */
function equalityCondition(toks: Token[]): boolean {
  if (toks[0] === '\\{' || (toks[0] === '\\left' && toks[1] === '\\{') || toks.some((t) => SET_OPS.has(t))) return false
  return splitTop(toks, (t) => t === ',').some((p) => splitTop(p, (t) => t === '=').length >= 2)
}

/**
 * 等式をじかに書いた範囲（\oint_{x^2+y^2=1}・\iint_{x^2+y^2+z^2=1}）の点の座標（文書 36 の RG2）。等式の範囲は、座標の空間の中の曲線・曲面なので、
 * d の文字（dx・ds・dS）だけでは座標が決まらない: 条件と d に出てくる x, y, z のうち、いちばん後ろの文字まで（少なくとも (x, y)）。
 * 面の要素 dS・dσ と 3 重積分は、いつも空間。等式の無い条件・経路 |z| = 1（条件と d の文字が同じ 1 つ）は null（今までの読み）
 */
function manifoldPoint(cond: Token[], vars: string[], multi: number): string[] | null {
  if (!equalityCondition(cond)) return null
  const names = ['x', 'y', 'z']
  const letters = bareLetters(plainLetters(cond))
  const inCond = names.filter((n) => letters.has(n))
  const inVars = names.filter((n) => vars.includes(n))
  if (inVars.length === 1 && inCond.length === 1 && inCond[0] === inVars[0] && vars.length === 1) return null
  // 座標でない d の文字（du など）は、その文字の範囲（今までの読み）
  if (vars.some((v) => /^[a-z]$/.test(v) && !['s', 'r', 'l'].includes(v) && !names.includes(v))) return null
  const space = multi === 3 || inCond.includes('z') || inVars.includes('z') || vars.some((v) => v === 'S' || v === 'sigma' || v === '\\sigma')
  return space ? names : ['x', 'y']
}

/** `\operatorname{max}`・`\mathrm{…}` の名前の中の文字を除いた字句 */
function plainLetters(ts: Token[]): Token[] {
  const out: Token[] = []
  for (let k = 0; k < ts.length; k++) {
    const end = /^\\(?:operatorname|mathrm|text|mathbf)$/.test(ts[k]) && ts[k + 1] === '{' ? closeBraceAt(ts, k + 1) : -1
    if (end > k) k = end
    else out.push(ts[k])
  }
  return out
}

/**
 * 範囲の欄が空の名前 C の範囲: 集合 `\{(x,y) \mid (x,y) \in C\}`（計算エンジンが、シートの行の C の定義を引く。2026-12-09 の AB2c の Q10）。
 * 点は d の文字が座標 2 つ以上ならその組、∭ なら (x, y, z)、ほかは (x, y)（C が空間の集合なら、計算エンジンが (x, y, z) にする）
 */
function namedSetTokens(name: Token[], vars: string[], multi: number): Token[] {
  const names = vars.length >= 2 && vars.every((v) => COORD_LETTERS.has(v)) ? vars : multi >= 3 ? ['x', 'y', 'z'] : ['x', 'y']
  const point = ['\\left', '(', ...names.flatMap((v, k) => (k === 0 ? [v] : [',', v])), '\\right', ')']
  return ['\\left', '\\{', ...point, '\\mid', ...point, '\\in', ...name, '\\right', '\\}']
}

/** 集合の演算の記号（積分の範囲・範囲の図で、集合どうしをつなぐもの） */
const SET_OPS = new Set(['\\cup', '\\cap', '\\setminus'])

/** 集合の括弧の中の点の部分（{(x, y) | …} の (x, y)）。集合でなければ null */
function setPoint(toks: Token[]): Token[] | null {
  const open = toks[0] === '\\left' && toks[1] === '\\{' ? 2 : toks[0] === '\\{' ? 1 : 0
  if (open === 0) return null
  const parts = splitTop(toks.slice(open, toks.length - open), (t) => t === '\\mid' || t === '|' || t === ':' || t === '\\vert' || t === '\\colon')
  return parts.length >= 2 ? parts[0] : null
}

/** トークンの並びを、集合の演算の記号で分けたものと、その間の記号 */
function splitSetOps(toks: Token[]): { parts: Token[][]; ops: Token[] } {
  const parts = splitTop(toks, (t) => SET_OPS.has(t))
  const ops: Token[] = []
  let depth = 0
  for (let k = 0; k < toks.length; k++) {
    const t = toks[k]
    if (t === '\\left' || t === '\\right') {
      depth += t === '\\left' ? 1 : -1
      k++
      continue
    }
    if (t === '{' || t === '(' || t === '[') depth++
    else if (t === '}' || t === ')' || t === ']') depth--
    if (depth === 0 && SET_OPS.has(t)) ops.push(t)
  }
  return { parts, ops }
}

/** 集合の演算の記号で分けた並び（記号も 1 つの要素として残す） */
function splitTopKeeping(toks: Token[]): Token[][] {
  const { parts, ops } = splitSetOps(toks)
  return parts.flatMap((p, k) => (k === 0 ? [p] : [[ops[k - 1]], p]))
}

/** 範囲の欄に中身のある名前は、その中身（括弧で囲む）。無ければ名前のまま */
function openedName(name: Token[], vars: string[], multi: number): Token[] {
  const def = (REGIONS[regionNameOf(name) ?? ''] ?? '').trim()
  return def === '' || def.includes('\\placeholder') ? name : ['\\left', '(', ...regionTokens(tokenize(def), vars, multi), '\\right', ')']
}

/**
 * 積分記号の下が「∂ 集合」（\partial D・\partial\{…\}・\partial(A\setminus B)。文書 11 の D7）なら、∂ の後の字句
 * （外側の括弧は外す）。そうでなければ null
 */
function boundaryTokens(sub: Token[]): Token[] | null {
  const toks = sub.filter((t) => t !== ' ' && !SPACES.has(t))
  if (toks[0] !== '\\partial' || toks[1] === '_') return null
  const rest = toks.slice(1)
  // \partial{D}（中括弧で囲んだ名前）
  if (rest[0] === '{' && rest[rest.length - 1] === '}' && splitTop(rest, () => false).length === 1) {
    const inner = rest.slice(1, -1)
    if (regionNameOf(inner) !== null) return inner
  }
  return stripParens(rest)
}

/**
 * 集合の境界の上の積分の範囲（\oint_{\partial D}・\oiint_{\partial V}）を、@intset の範囲の引数「点,点∈∂(集合)」にする（文書 11 の BD5）。
 * 範囲の名前（D）はその欄の中身に置き換える（∪・∩・∖ でつないだ名前も。欄が空の名前は、シートの行で定義した集合の名前として渡す）。
 * 点は集合の点（{(x, y) | …} の (x, y)）。集合の点が書かれていなければ、∯ とベクトル場の成分が 3 つなら (x, y, z)、ほかは (x, y)。
 * ∂ の範囲でなければ null
 */
function boundaryRegion(sub: Token[], multi: number, components = 0): string | null {
  const rest = boundaryTokens(sub)
  if (rest === null) return null
  if (rest.length === 0) throw new LatexError('∂ の後に、範囲の名前か集合を書いてください（例: \\partial D）')
  const { parts, ops } = splitSetOps(rest)
  const resolved = parts.map((part) => {
    const name = regionNameOf(stripParens(part))
    if (name === null) return part
    const def = (REGIONS[name] ?? '').trim()
    // 欄が空の名前は、シートの行で定義した集合の名前として渡す（1 つだけでも。2026-12-09 の AB2c）
    if (def === '' || def.includes('\\placeholder')) return part
    const toks = regionTokens(tokenize(def), [], multi)
    return parts.length === 1 ? toks : ['(', ...toks, ')']
  })
  // 点が文字 z だけの集合 {z | |z² − 1| < 2} は、複素平面の集合（数直線の集合の縁は点なので、その上の積分は無い）
  for (const [k, p] of resolved.entries()) {
    const point = setPoint(stripParens(p))
    if (point === null || point.filter((t) => !SPACES.has(t)).join('') !== 'z') continue
    const at = p.indexOf('z')
    resolved[k] = [...p.slice(0, at + 1), '\\in', '\\mathbb', '{', 'C', '}', ...p.slice(at + 1)]
  }
  const joined: Token[] = resolved.flatMap((p, k) => (k === 0 ? p : [ops[k - 1], ...p]))
  // 点: どの部分も同じ変数の組の集合なら、その組
  const points = resolved.map((p) => setPoint(stripParens(p)))
  const comps = points.map((p) => (p === null ? null : splitTop(stripParens(p), (t) => t === ',')))
  const plain = comps.every((cs) => cs !== null && cs.every((c) => c.length === 1 && /^[A-Za-z]$/.test(c[0])))
  const key = (cs: Token[][] | null) => (cs ?? []).map((c) => c[0]).join(',')
  // 媒介変数で書いた集合（{(cos t, sin t, z) | …}）は、点の成分の数（曲面の縁なら 3 つ。文書 11 の BD6）
  const sizes = comps.filter((cs) => cs !== null).map((cs) => cs!.length)
  const names =
    plain && comps.length > 0 && comps.every((cs) => key(cs) === key(comps[0]))
      ? comps[0]!.map((c) => c[0])
      : multi >= 2 || components === 3 || sizes.includes(3)
        ? ['x', 'y', 'z']
        : ['x', 'y']
  const point = `(${names.join(',')})`
  return `${point},${point}∈∂(${new Converter(joined).run()})`
}

/** ベクトル場の式（計算エンジンの文字列 "(-y,x)"）の成分の数（組でなければ 0） */
function tupleSize(body: string): number {
  const t = body.replace(/\s+/g, '')
  if (!t.startsWith('(') || !t.endsWith(')')) return 0
  let depth = 0
  let n = 1
  for (let k = 1; k < t.length - 1; k++) {
    const c = t[k]
    if (c === '(' || c === '[' || c === '{') depth++
    else if (c === ')' || c === ']' || c === '}') {
      depth--
      if (depth < 0) return 0
    } else if (c === ',' && depth === 0) n++
  }
  return n
}

/** 同じ深さの字句だけを見る（\left・\right と括弧の対の中は飛ばす）。位置と字句 */
function outerTokens(toks: Token[]): [number, Token][] {
  const out: [number, Token][] = []
  let depth = 0
  for (let k = 0; k < toks.length; k++) {
    const t = toks[k]
    if (t === '\\left' || t === '\\right') {
      if (t === '\\left' && depth === 0) out.push([k, toks[k + 1]])
      depth += t === '\\left' ? 1 : -1
      k++
      continue
    }
    if ([')', ']', '}', '\\}', '\\rbrace', '\\rbrack'].includes(t)) depth--
    else {
      if (depth === 0) out.push([k, t])
      if (['(', '[', '{', '\\{', '\\lbrace', '\\lbrack'].includes(t)) depth++
    }
  }
  return out
}

/** 範囲 1 つに見えるか: 名前・集合・∂・括弧・写像の像 φ(…)・区間の直積 */
function chainAtom(toks: Token[]): 'plain' | 'image' | null {
  const head = toks[0] === '\\left' ? toks[1] : toks[0]
  if (toks.length === 0) return null
  if (regionNameOf(toks) !== null) return 'plain'
  if (toks[0] === '\\partial' && toks[1] !== '_') return chainAtom(toks.slice(1)) === null ? null : 'plain'
  const outer = outerTokens(toks)
  if (['\\{', '\\lbrace', '[', '\\lbrack', '('].includes(head)) return outer.some(([, t]) => t === '+' || t === '-' || t === '=' || RELATIONS.has(t)) ? null : 'plain'
  // φ([0,1]^2)・F_1(D): 名前のすぐ後ろが括弧で、そこで終わる。点ごとの集合 F(2) は違う
  const at = outer.findIndex(([, t]) => t === '(' || t === '[')
  const name = at < 1 ? [] : toks.slice(0, outer[at][0])
  if (at < 1 || at !== outer.length - 1 || (regionNameOf(name) === null && !(name.length === 1 && greekEngineName(name[0]) !== null))) return null
  const inside = toks.slice(outer[at][0]).filter((t) => t !== '\\left')[1] ?? ''
  return /^[A-Z[(]$/.test(inside) || inside.startsWith('\\') ? 'image' : null
}

/** 範囲が鎖の書き方（和・差・倍・写像の像と、その境界）か。x+y\le1 のような条件は違う */
function isChainRegion(sub: Token[]): boolean {
  const toks = stripParens(sub.filter((t) => t !== ' ' && !SPACES.has(t)))
  if (toks.length < 2) return false
  // 片側が無限の直積 [0,\infty)\times[0,1]
  if (toks.includes('\\infty') && toks.includes('\\times') && !toks.includes('\\mid') && toks.some((t) => t === '(' || t === ')') && ['[', '('].includes(toks[0] === '\\left' ? toks[1] : toks[0])) return true
  const outer = outerTokens(toks)
  if (outer.some(([, t]) => t === '=' || t === ',' || t === '\\mid' || t === '\\in' || RELATIONS.has(t))) return false
  if (toks[0] === '\\partial' && toks[1] !== '_' && !outer.some(([, t]) => t === '+' || t === '-')) return isChainRegion(toks.slice(1))
  const cuts = outer.filter(([, t]) => t === '+' || t === '-').map(([k]) => k)
  if (cuts.length > 0) {
    const edges = cuts[0] === 0 ? cuts : [-1, ...cuts]
    const terms = edges.map((k, i) => toks.slice(k + 1, edges[i + 1] ?? toks.length))
    return terms.every((t) => chainAtom(t) !== null || chainMultiple(t))
  }
  return chainAtom(toks) === 'image' || chainMultiple(toks)
}

/** 数（かスライダー 1 文字・分数）と範囲の積 2C・a\partial D・\frac12(C_1+C_2) か */
function chainMultiple(toks: Token[]): boolean {
  let k = 0
  while (/^[0-9.]$/.test(toks[k] ?? '')) k++
  if (k === 0 && toks[0] === '\\frac') {
    for (k = 1; k < 3; k++) if (!/^\d$/.test(toks[k] ?? '') && toks[k] !== '{') return false
    // \frac{…}{…} の 2 つの引数
    let depth = 0
    let args = 0
    for (k = 1; k < toks.length && args < 2; k++) {
      if (toks[k] === '{') depth++
      else if (toks[k] === '}') depth--
      if (depth === 0) args++
    }
  } else if (k === 0 && /^[a-z]$/.test(toks[0] ?? '') && toks[1] !== '_') k = 1
  if (k === 0) return false
  while (toks[k] === '\\cdot' || toks[k] === '\\times') k++
  const rest = toks.slice(k)
  // a(D) は、写像 a の像（a が数なら、計算エンジンが倍と読む）
  return chainAtom(rest) !== null || (stripParens(rest).length < rest.length && isChainRegion(rest))
}

/** 鎖の範囲の、@intset の引数「(x,y),(x,y)∈鎖」。点の文字は使われない（座標は、計算エンジンが形式から決める）。鎖でなければ null */
function chainRegion(sub: Token[], multi: number): string | null {
  if (!isChainRegion(sub)) return null
  const toks = sub.filter((t) => t !== ' ')
  const out: Token[] = []
  for (let k = 0; k < toks.length; k++) {
    // 範囲の欄に中身のある名前は、その集合に
    const len = toks[k + 1] !== '_' ? 1 : toks[k + 2] === '{' ? toks.indexOf('}', k) - k + 1 : 3
    const name = toks[k - 1] === '_' ? null : regionNameOf(toks.slice(k, k + len))
    const def = name === null ? '' : (REGIONS[name] ?? '').trim()
    if (def === '' || def.includes('\\placeholder')) out.push(toks[k])
    else {
      out.push('(', ...regionTokens(tokenize(def), [], multi), ')')
      k += len - 1
    }
  }
  return `(x,y),(x,y)∈${new Converter(out).run().trim()}`
}

/**
 * 積分の範囲（積分記号の下）を、計算エンジンの @intset の範囲の引数の並びにする（足し合わせる範囲ごとに 1 つ）。
 * - 集合どうしの ∩・∪・∖（点が同じ変数の組）は、条件「(x, y) ∈ A ∩ B」の 1 つの範囲
 * - 媒介変数で書いた曲線・曲面どうしの ∪（折れ線の経路など）は、それぞれの範囲の積分の和
 */
function regionsOf(sub: Token[], vars: string[], multi: number, components = 0): string[] {
  // 鎖（文書 39 の WF3）: C_1+C_2・2C・\partial(S-T)・\varphi([0,1]^2)
  const chain = chainRegion(sub, multi)
  if (chain !== null) return [chain]
  // 集合の境界 ∂D（文書 11 の BD5）
  const bd = boundaryRegion(sub, multi, components)
  if (bd !== null) return [bd]
  const toks = regionTokens(sub, vars, multi)
  const { parts, ops } = splitSetOps(toks)
  if (parts.length === 1) return [regionOf(toks, vars)]
  const points = parts.map(setPoint)
  // 名前や直積を混ぜた面の範囲 \iint_{A\cup B} は、点の条件「(x, y) ∈ A ∪ B」（文書 33）
  const area = multi >= 2 || (vars.length === 1 && vars[0] === 'A') || (vars.length >= 2 && vars.every((v) => COORD_LETTERS.has(v)))
  if (area && points.some((p) => p === null)) {
    const split = splitTopKeeping(toks).map((p) => (regionNameOf(p) === null ? p : openedName(p, vars, multi)))
    return [regionOf(namedSetTokens(split.flat(), vars, multi), vars)]
  }
  if (points.some((p) => p === null)) throw new LatexError('∪・∩・∖ でつなぐ積分の範囲は、どれも {(x, y) | 条件} の形の集合で書いてください')
  const comps = points.map((p) => splitTop(stripParens(p!), (t) => t === ','))
  const isPlain = comps.every((cs) => cs.every((c) => c.length === 1 && /^[A-Za-z]$/.test(c[0])))
  const key = (cs: Token[][]) => cs.map((c) => c[0]).join(',')
  if (isPlain && comps.every((cs) => key(cs) === key(comps[0]))) {
    const names = comps[0].map((c) => c[0])
    const point = names.length === 1 ? names[0] : `(${names.join(',')})`
    return [`${point},${point}∈${new Converter(toks).run()}`]
  }
  if (ops.every((t) => t === '\\cup')) return parts.map((p) => regionOf(p, vars))
  throw new LatexError('曲線・曲面（媒介変数で書いた集合）どうしは ∪ でだけつなげます（∩・∖ は、点を (x, y) と書いた集合どうしで使えます）')
}

const INTEGRALS = new Set(['\\int', '\\intop', '\\smallint', '\\oint', '\\iint', '\\oiint', '\\iiint', '\\iiiint'])
/** 積分記号 1 つの重なりの数（\iint は 2） */
const foldsOf = (t: Token) => (t === '\\iint' || t === '\\oiint' ? 2 : t === '\\iiint' ? 3 : t === '\\iiiint' ? 4 : 1)

/**
 * 式の中の、名前で書いた積分の範囲（上端の無い積分記号の下の 1 文字）。出てきた順で、同じ名前は 1 回だけ。
 * template は、その範囲の欄に最初に入れておく雛形（積分の種類から決める）
 */
export function regionsUsed(latex: string): { name: string; template: string }[] {
  const toks = tokensOrEmpty(latex)
  const out: { name: string; template: string }[] = []
  /** 位置 k から引数 1 つ分（{…} か 1 トークン）を読み、中身と次の位置を返す */
  const group = (k: number): [Token[], number] => {
    if (toks[k] !== '{') return [toks[k] === undefined ? [] : [toks[k]], k + 1]
    let depth = 1
    let j = k + 1
    for (; j < toks.length && depth > 0; j++) {
      if (toks[j] === '{') depth++
      else if (toks[j] === '}') depth--
    }
    return [toks.slice(k + 1, j - 1), j]
  }
  for (let i = 0; i < toks.length; i++) {
    if (!INTEGRALS.has(toks[i])) continue
    let k = i + 1
    let sub: Token[] | null = null
    let upper = false
    while (LIMIT_SCRIPTS.has(toks[k])) {
      const t = toks[k++]
      if (t === '_') [sub, k] = group(k)
      else if (t === '^') {
        upper = true
        k = group(k)[1]
      }
    }
    // 境界の上の積分 \oint_{\partial D} の D も範囲の名前（文書 11 の BD5）。向きを逆にする −C・∂(−S) の名前も（BD6）
    if (sub && !upper) sub = regionOrientation(sub).sub
    const inner = sub && !upper ? boundaryTokens(sub) : null
    const name = sub && !upper ? (inner !== null ? regionNameOf(inner) : regionNameOf(sub)) : null
    if (name === null || out.some((r) => r.name === name)) continue
    if (inner !== null) {
      // ∮_{∂D} の D は平面の領域、∯_{∂V} の V は空間の領域
      const point = toks[i] === '\\oiint' || toks[i] === '\\iint' ? '\\left(x,y,z\\right)' : '\\left(x,y\\right)'
      out.push({ name, template: `\\left\\{${point}\\mid\\placeholder{}\\right\\}` })
      continue
    }
    // 雛形: ∬ … dA は平面の領域、∭ は空間の領域、それ以外（線積分・面積分）は媒介変数で書いた曲線・曲面
    let end = toks.length
    for (let j = k; j < toks.length; j++) {
      if (INTEGRALS.has(toks[j])) {
        end = j
        break
      }
    }
    // 複素積分 ∮_γ … dz（文書 6 の Z1）: 経路は複素数の式 1 つ {γ(t) | 0 ≤ t ≤ 2π}（欄が空なら定義 γ(t) = … を使う）
    if (SINGLE_INTEGRALS.has(toks[i]) || toks[i] === '\\oint') {
      const span = (() => {
        try {
          return integrandSpan(toks, k, 1)
        } catch {
          return null
        }
      })()
      if (span && !span.vector && span.vars.length === 1 && span.vars[0] === 'z') {
        out.push({ name, template: '\\left\\{\\placeholder{}\\mid 0\\le t\\le 2\\pi\\right\\}' })
        continue
      }
    }
    const rest = toks.slice(k, end).join('')
    const point =
      toks[i] === '\\iiint' ? '\\left(x,y,z\\right)' : (toks[i] === '\\iint' || toks[i] === '\\oiint') && !/d\\mathbf\{S\}|dS/.test(rest) ? '\\left(x,y\\right)' : '\\left(\\placeholder{}\\right)'
    out.push({ name, template: `\\left\\{${point}\\mid\\placeholder{}\\right\\}` })
  }
  return out
}

/** 媒介変数の名前になりうるギリシャ文字 */
const PARAM_GREEK = new Set(['\\theta', '\\vartheta', '\\varphi', '\\phi', '\\rho', '\\sigma', '\\tau', '\\alpha', '\\beta', '\\psi', '\\omega', '\\lambda', '\\mu', '\\nu'])

/**
 * 積分の範囲（範囲の欄の中身）を、グラフに描くための式（LaTeX）にする。描ける形でなければ null。
 * - 平面の領域 {(x, y) | 条件}・[0,1]×[0,2] は、3 次元でも柱にならないよう、高さ 0 の面 {(x, y, z) | 条件, z = 0} にする
 * - 点を式で書いた集合 {(r cos θ, r sin θ) | 0 ≤ r ≤ 1, …} は、媒介変数の名前を計算エンジンが読める t・u・v に付け替える
 */
export function regionDisplayLatex(def: string): string | null {
  let toks = tokenize(def).filter((t) => t !== ' ')
  if (toks.length === 0 || toks.includes('\\placeholder')) return null
  // 集合どうしの ∪・∩・∖ は、それぞれを描く式にしてつなぐ
  const { parts, ops } = splitSetOps(toks)
  if (parts.length > 1) {
    const shown = parts.map((p) => regionDisplayLatex(joinToks(p)))
    if (shown.some((x) => x === null)) return null
    return shown.reduce((a, b, k) => `${a}${ops[k - 1]} ${b}`)!
  }
  const text = (ts: Token[]) => ts.map((t) => (/^\\[A-Za-z]+$/.test(t) ? `${t} ` : t)).join('')
  const strip = (open: Token[], close: Token[]) => {
    if (open.every((t, k) => toks[k] === t) && close.every((t, k) => toks[toks.length - close.length + k] === t)) {
      toks = toks.slice(open.length, toks.length - close.length)
      return true
    }
    return false
  }
  const set = (point: string, cond: string) => `\\left\\{\\left(${point}\\right)\\mid ${cond}\\right\\}`
  if (!(strip(['\\left', '\\{'], ['\\right', '\\}']) || strip(['\\{'], ['\\}']) || strip(['\\lbrace'], ['\\rbrace']))) {
    // 区間の直積 [a,b]×[c,d]: 座標は x, y, z の順
    const boxes: Token[][] = [[]]
    let depth = 0
    for (let k = 0; k < toks.length; k++) {
      const t = toks[k]
      if (t === '\\left') depth++
      else if (t === '\\right') depth--
      if (depth === 0 && t === '\\times') boxes.push([])
      else boxes[boxes.length - 1].push(t)
    }
    const conds: string[] = []
    for (const [k, box] of boxes.entries()) {
      const inner = box[0] === '\\left' ? box.slice(2, -2) : box.slice(1, -1)
      const open = box[0] === '\\left' ? box[1] : box[0]
      const comma = inner.indexOf(',')
      if (open !== '[' || comma < 1 || comma === inner.length - 1 || k > 2) return null
      conds.push(`${text(inner.slice(0, comma))}\\le ${'xyz'[k]}\\le ${text(inner.slice(comma + 1))}`)
    }
    if (conds.length === 1) return null
    return conds.length === 2 ? set('x,y,z', `${conds.join(',')},z=0`) : set('x,y,z', conds.join(','))
  }
  // 点と条件に分ける
  let sep = -1
  let depth = 0
  for (let k = 0; k < toks.length && sep < 0; k++) {
    const t = toks[k]
    if (t === '{' || t === '\\left') depth++
    else if (t === '}' || t === '\\right') depth--
    else if (depth === 0 && (t === '\\mid' || t === '|' || t === ':' || t === '\\vert' || t === '\\colon')) sep = k
  }
  if (sep < 1 || sep === toks.length - 1) return null
  let point = toks.slice(0, sep)
  const cond = expandListedRanges(toks.slice(sep + 1))
  if (point[0] === '\\left' && point[1] === '(' && point[point.length - 2] === '\\right') point = point.slice(2, -2)
  else if (point[0] === '(' && point[point.length - 1] === ')') point = point.slice(1, -1)
  const names = text(point).split(',').map((n) => n.trim())
  if (names.every((n) => /^[A-Za-z]$/.test(n))) {
    // 変数の組: 2 つなら、3 つ目の座標 = 0 の面にする
    if (names.length !== 2) return set(names.join(','), text(cond))
    const third = ['z', 'w', 'c'].find((n) => !names.includes(n) && !cond.includes(n))
    return third ? set(`${names.join(',')},${third}`, `${text(cond)},${third}=0`) : set(names.join(','), text(cond))
  }
  // 点を式で書いた集合: 条件に出てくる文字（媒介変数）を t・u・v に付け替える
  const isName = (t: Token) => (/^[A-Za-z]$/.test(t) && t !== 'e' && t !== 'i' && t !== 'd') || PARAM_GREEK.has(t)
  const params = [...new Set(cond.filter(isName))].filter((t) => point.includes(t))
  if (params.length === 0 || params.length > 3) return null
  const targets = params.length === 1 ? ['t'] : ['u', 'v', 't']
  const free = targets.filter((n) => !params.includes(n))
  const rename = new Map<Token, Token>()
  for (const p of params) {
    if (!targets.includes(p)) rename.set(p, free.shift()!)
  }
  const re = (ts: Token[]) => text(ts.map((t) => rename.get(t) ?? t))
  return set(re(point), re(cond))
}

/** 不等号のトークン */
const RELATIONS = new Set(['<', '>', '\\lt', '\\gt', '\\le', '\\leq', '\\ge', '\\geq', '\\leqslant', '\\geqslant', '\\leqq', '\\geqq'])

/** 小さい方から書く不等号（≤・<）か */
const LESS = new Set(['<', '\\lt', '\\le', '\\leq', '\\leqslant', '\\leqq'])

/**
 * 条件の並びの省略形「a ≤ x, y ≤ b」「a ≤ x, y, z ≤ b」（どの文字も a 以上 b 以下）を、「a ≤ x ≤ b, a ≤ y ≤ b, …」に直す。
 * 先頭の条件が「… 不等号 文字」、最後の条件が「文字 不等号 …」で、不等号の向きがそろっていて、文字がどれも違い、
 * 両端（a・b）に並べた文字も座標（x, y, z, w）も出てこないときだけ直す（「x ≤ y, z ≤ 1」は x ≤ y と z ≤ 1 のまま）
 */
export function expandListedRanges(cond: Token[]): Token[] {
  const raw = splitTop(cond, (t) => t === ',')
  // 並べた名前を見るときは、間の空白（\ ・\,）を数えない（直した条件には空白を入れない）
  const items = raw.map((it) => it.filter((t) => !SPACES.has(t)))
  /** 名前 1 つ（a・c_1・c_{12}・\theta・\hat{x}。A10・H3） */
  const isVar = isNameToks
  /** 名前の後ろが不等号の条件「x ≤ …」の、不等号の位置（そうでなければ −1） */
  const upperAt = (it: Token[] | undefined) => {
    const r = it ? it.findIndex((t) => RELATIONS.has(t)) : -1
    return it && r > 0 && r < it.length - 1 && isVar(it.slice(0, r)) ? r : -1
  }
  /** ts の中に、名前 v（トークンの並び）がそのまま出てくるか */
  const has = (ts: Token[], v: Token[]) => ts.some((_, p) => v.every((t, q) => ts[p + q] === t))
  /** 並べた名前が全部違い、端（ends）に並べた名前も座標も出てこない */
  const ok = (vars: Token[][], ends: Token[]) => {
    const keys = vars.map(joinToks)
    return new Set(keys).size === keys.length && ![...vars, ['x'], ['y'], ['z'], ['w']].some((v) => has(ends, v))
  }
  const out: Token[][] = []
  for (let k = 0; k < items.length; k++) {
    const first = items[k]
    // 先頭: 「a ≤ x」（最後の不等号の後が名前 1 つ）
    const relAt = first.findLastIndex((t) => RELATIONS.has(t))
    let j = k + 1
    while (j < items.length && isVar(items[j])) j++
    const last = items[j]
    const r = upperAt(last)
    const lastIsUpper = r > 0
    // 量化の頭 \forall x, y, z > 0: 名前の並びは頭のもの。後ろの y, z > 0 だけを条件に開くと、z が量化から外れる
    const quantifier = first.findLastIndex((t) => QUANTIFIERS.has(t))
    if (quantifier >= 0 && isVar(first.slice(quantifier + 1)) && j > k + 1) {
      out.push(...raw.slice(k, j + 1))
      k = j
      continue
    }
    if (relAt > 0 && isVar(first.slice(relAt + 1))) {
      const lo = first.slice(0, relAt + 1)
      // 両側 a ≤ x, y ≤ b
      if (lastIsUpper) {
        const hi = last.slice(r)
        const vars = [first.slice(relAt + 1), ...items.slice(k + 1, j), last.slice(0, r)]
        if (LESS.has(first[relAt]) === LESS.has(last[r]) && ok(vars, [...lo, ...hi])) {
          for (const v of vars) out.push([...lo, ...v, ...hi])
          k = j
          continue
        }
      }
      // 片側 0 ≤ x, y（文字だけの条件は、それだけでは意味が無いので、前の条件の続き）
      const vars = [first.slice(relAt + 1), ...items.slice(k + 1, j)]
      if (j > k + 1 && ok(vars, lo)) {
        for (const v of vars) out.push([...lo, ...v])
        k = j - 1
        continue
      }
    }
    // 片側 x, y, z ≥ 0（先頭から文字だけの条件が続き、最後が「文字 不等号 …」）
    if (isVar(first) && lastIsUpper) {
      const hi = last.slice(r)
      const vars = [...items.slice(k, j), last.slice(0, r)]
      if (!hi.slice(1).some((t) => RELATIONS.has(t)) && ok(vars, hi)) {
        for (const v of vars) out.push([...v, ...hi])
        k = j
        continue
      }
    }
    out.push(raw[k])
  }
  return out.reduce((a, b) => [...a, ',', ...b])
}

/**
 * 集合の条件の、並べた所属と ∧ `m,n\in S\land m\ne n` を `m\in S\land n\in S\land m\ne n` に（文書 26 の SN5・#385）。
 * 後ろが `,` だけの `m,n\in S,\ m\ne n` は、計算エンジンがそのまま読む
 */
function expandListedMembers(cond: Token[]): Token[] {
  const items = splitTop(cond, (t) => t === ',')
  const bare = items.map((it) => it.filter((t) => !SPACES.has(t)))
  const and = (t: Token) => t === '\\land' || t === '\\wedge' || t === '∧'
  const out: Token[][] = []
  for (let k = 0; k < items.length; k++) {
    let j = k
    while (j < items.length && isNameToks(bare[j])) j++
    const parts = j > k && j < items.length ? splitTop(bare[j], and) : []
    const at = parts.length > 1 ? parts[0].findIndex((t) => t === '\\in' || t === '∈') : -1
    const other = bare[j]?.some((t) => ['\\lor', '\\vee', '\\Rightarrow', '\\implies', '\\Leftrightarrow', '\\iff'].includes(t))
    if (at < 1 || other || !isNameToks(parts[0].slice(0, at))) {
      out.push(items[k])
      continue
    }
    const names = [...bare.slice(k, j), parts[0].slice(0, at)]
    out.push([...names.map((n) => [...n, ...parts[0].slice(at)]), ...parts.slice(1)].reduce((a, b) => [...a, '\\land', ...b]))
    k = j
  }
  return out.reduce((a, b) => [...a, ',', ...b])
}

/**
 * トークンの並びが名前 1 つか（条件の並びの略で並べる名前）: 英字 1 文字・名前に使えるギリシャ文字（\theta・\alpha）・
 * アクセント・書体の付いた文字（\hat{x}・\mathcal{A}）に、英数字の下付き（c_1・c_{12}・a_n）が付いてもよい
 */
function isNameToks(ts: Token[]): boolean {
  const base = (t: Token | undefined) =>
    t !== undefined && (/^[A-Za-z]$/.test(t) || PARAM_GREEK.has(t) || (t.startsWith('\\') && isNameCommand(t.slice(1))))
  let k: number
  if (base(ts[0])) k = 1
  else if (['\\mathcal', '\\mathscr', '\\mathfrak'].includes(ts[0]) || (ts[0]?.startsWith('\\') && isAccentCommand(ts[0].slice(1)))) {
    if (ts[1] !== '{' || !base(ts[2]) || ts[3] !== '}') return false
    k = 4
  } else return false
  if (ts.length === k) return true
  if (ts[k] !== '_') return false
  const sub = ts.slice(k + 1)
  const alnum = (t: Token) => /^[A-Za-z0-9]$/.test(t)
  if (sub.length === 1) return alnum(sub[0])
  return sub.length >= 3 && sub[0] === '{' && sub[sub.length - 1] === '}' && sub.slice(1, -1).every(alnum)
}

// ---- 積分を描く（被積分関数を、積分する範囲の上に描く）----
// 計算エンジンには手を入れず、積分の式から「描くための式」（LaTeX）を作って、ふつうの式と同じ道で描く

/** 積分を描くための式 */
export interface IntegralView {
  /** 描くための式（LaTeX） */
  latex: string
  /** 何を描いているかの説明 */
  note: string
  /** 3 重積分: 被積分関数の値を、領域の中の色（伝達関数）で描く */
  field?: boolean
  /**
   * 3 重積分（変数が 3 つの範囲の積分）: 被積分関数と領域を、変数を x, y, z に直した `cases(f, 領域) = 0` の形にしたもの（LaTeX）。
   * 被積分関数が定数で、図が領域そのものになるときも入れる。断面の積分 A(c)（文書 10 の SL6）を頼むのに使う
   */
  cases?: string
  /**
   * 曲面・曲線の上を、被積分関数の値の色で塗る（latex は {(x, y, z, 値) | 条件} の形。最後の成分は座標ではなく色。
   * 計算エンジンには PLOT_VALUE_COLOR のビットで頼む）
   */
  valueColor?: boolean
  /** 線積分: 図形（曲線の上の幕）と、値の色で塗った曲線のどちらでも描ける（選ぶボタンを出す） */
  colorChoice?: boolean
  /** 進み具合のスライダーで動かす積分の変数（範囲を「下の端 〜 途中」に縮める）。動かせない形なら無い */
  sweep?: string
  /**
   * 複素積分（文書 6 の Z4）: 図の行は被積分関数の下敷き（偏角の色）。経路・特異点・途中までの値（進み具合は経路の長さの割合）は、
   * 元の行の計算の結果から画面が描く（partial は無い）
   */
  complex?: boolean
  /** 進み具合までの積分（値を出すための LaTeX）。sweep が無ければ無い */
  partial?: string
  /** 一緒に描くもの（ベクトル場の矢印・今の点・接線・法線・場の矢印）。latex の t は 0〜1 の矢印の媒介変数 */
  extras?: IntegralExtra[]
  /** 描いている積分（式の中の何番目か・積分の数・その積分だけの LaTeX。#198） */
  target?: { index: number; count: number; label: string }
  /** 1 変数の定積分: 正の部分・負の部分の値の式（寄与の符号。向きが逆なら入れ替えてある。D4） */
  parts?: { positive: string; negative: string }
  /** 端に x のある積分（累積関数 F(x) = ∫_a^x f(t) dt）を、x = at で描いた図（#167） */
  accum?: IntegralAccum
  /**
   * 3D 表示で、図の高さが縦（z）の向きで、高さ 0 から立つ（1 変数の定積分の幕・2 重積分の立体・平面の曲線の幕）。
   * 持ち上げ（文書 12 の IV3。縦の拡大）を使える
   */
  lift?: boolean
  /**
   * 線積分の幕（文書 12 の IV4）: latex は値の色の曲線の式（{(r, 高さ) | 条件}）で、画面がその節の列から帯の形の幕を組み立てる（curtain.ts）。
   * e は幕を立てる向き（単位ベクトル。曲線が乗っている平面に垂直）、length は曲線の長さ L = ∫|r′| dt の LaTeX（描いている所まで）、
   * inPlane は曲線が座標の平面（2D・x = c・y = c・z = c）の上にあるか（広げた先を座標軸の上にできる。D10。curtain.ts の unrollTarget）
   */
  curtain?: { e: [number, number, number]; length: string; inPlane: boolean }
  /**
   * 被積分関数の曲面 z = f(x, y) の LaTeX（文書 12 の IV6。平面の曲線の上のスカラーの線積分・2 重積分で、被積分関数が平面の点の関数のとき）。
   * 画面は添えの行（役 integrand）として、濃さのスライダーで出す
   */
  surface?: string
  /** 通して再生（IV6）の段の組（幕・2 重積分の図のとき。integralStory.ts） */
  story?: import('./integralStory').StoryKind
  /**
   * 媒介変数 2 つの曲面の上の面積分（文書 12 の IV8）: 曲面を (u, v) の長方形へ平らに広げられる。stretch は面積の伸び
   * J = |r_u × r_v| の LaTeX、kind は今の色の種類（座標の形 f dx dy・等式で書いた曲面には付けない）
   */
  flatten?: { stretch: string; kind: IntegralValueKind }
  /**
   * 2 重積分の薄切り（文書 12 の IV7。変数の組で書いた 2 重積分で、進み具合の変数があるとき）: 断面の位置 x₀ と断面積 A(x) の式。
   * 断面積を出せない範囲（x の範囲の端が数でない）なら error
   */
  section?: IntegralSection
}

/**
 * 2 重積分の薄切り（IV7）: variable は進み具合の変数（断面に垂直な軸）、at は今の位置 x₀（進み具合の位置）、range は x の範囲 [a, b]、
 * area(x) は断面積 A(x)（内側の積分）の LaTeX、formula は値の行に出す A(x₀) = ∫ … dy の LaTeX、
 * cannot は計算エンジンが内側の積分をどの x でも求められなかったときの説明
 */
export type IntegralSection =
  | { variable: string; at: number; range: [number, number]; area: (x: number) => string; formula: string; cannot: string }
  | { variable: string; error: string }

/**
 * 面積分の曲面の色の種類（IV8。D15）: 被積分関数 f（F · dS は F · n）・面積の伸び J = |r_u × r_v|・その積 f · J
 * （f · J を (u, v) の長方形の上で du dv について足すと面積分の値）
 */
export type IntegralValueKind = 'f' | 'stretch' | 'both'

/** 累積関数の図の、今の x₀ での値の式など（#167） */
export interface IntegralAccum {
  variable: string
  at: number
  /** 上の端 < 下の端（面積の符号が逆） */
  reversed: boolean
  /** F(x₀) の LaTeX */
  value: string
  /** 値の行に出す F(x₀) = ∫_a^{x₀} … の LaTeX */
  formula: string
  /** F(x₀) が定義されるか（下の端から x₀ の間に積分できない所があれば false。図は出さない） */
  defined: boolean
  /** F′(x₀) の LaTeX と値 */
  slope?: string
  slopeValue?: number
  /** F′ = f と言えるとき（上端がちょうど x で、下の端と中身に x が無い）の f(x₀) */
  integrandAt?: number
}

/** 積分の図に添える図形の役 */
export type IntegralRole = 'path' | 'field' | 'point' | 'tangent' | 'normal' | 'vector' | 'component' | 'riemann' | 'negative' | 'integrand' | 'accum' | 'guide' | 'section' | 'piece' | 'orientation'

/** 積分の図に添える図形 */
export interface IntegralExtra {
  /**
   * path: 積分する経路・領域そのもの（範囲全体）、field: ベクトル場の矢印、point: 今の点、tangent: 接線（単位）、normal: 法線（単位）、vector: 場の向き、
   * component: 場の接線・法線の成分、riemann: リーマン和などの近似の図形、negative: 1 変数の定積分の負の寄与、integrand: 被積分関数の曲線、
   * accum: 累積関数の曲線、guide: 上の端での高さの縦の線、section: 2 重積分の立体の断面（IV7）、
   * piece: 境界の 2 つ目からの部分（図と同じ見た目。文書 11 の BD7）、
   * orientation: 境界・縁の向きの矢印（`@orient` の行。計算と同じ点と向き。BD7）
   */
  role: IntegralRole
  latex: string
  /** 説明（式の下に色と一緒に出す） */
  label: string
  /** 同じ役の行が 2 つ以上あるときの見分け（無ければ役の名前。piece:1 など） */
  key?: string
  /** view: 図そのものと同じ見た目（色・濃さ・値の色）で描く */
  look?: 'view'
}

/** 式に積分記号があるか（「積分を描く」のボタンを出すかどうか） */
export function hasIntegral(latex: string): boolean {
  if (!/\\(?:o?i{1,4}nt|intop|smallint)(?![A-Za-z])/.test(latex)) return false
  // とびとびの点の積分 ∫ f Δt・∫ f d_q x は、面積の図の対象でない（値だけを出す。文書 41 の CG4）
  if (!/\\Delta|_/.test(latex)) return true
  try {
    const toks = discreteTokens(tokenize(latex))
    // 確率積分 ∫ f dW_t のある式も（値は道ごとに変わり、面積の図にならない。文書 41 の CG5）
    if (toks.some((t, i) => SINGLE_INTEGRALS.has(t) && stochasticAt(toks, i + 1, limitsAt(toks, i)) !== null)) return false
    return toks.some((t) => /^\\(?:o?i{1,4}nt|intop|smallint)$/.test(t))
  } catch {
    return true
  }
}

/** トークンを LaTeX に戻す（コマンドの後に空白を入れる） */
const joinToks = (ts: Token[]) => ts.map((t) => (/^\\[A-Za-z]+$/.test(t) ? `${t} ` : t)).join('')

/** 計算エンジンの文を、かっこの外のカンマで分ける */
function topCommas(text: string): string[] {
  const out = ['']
  let depth = 0
  for (const c of text) {
    if ('([{⦃⟦'.includes(c)) depth++
    else if (')]}⦄⟧'.includes(c)) depth--
    if (c === ',' && depth === 0) out.push('')
    else out[out.length - 1] += c
  }
  return out
}

/** 括弧の外にある区切り sep で分ける */
function splitTop(toks: Token[], sep: (t: Token) => boolean): Token[][] {
  const out: Token[][] = [[]]
  let depth = 0
  for (let k = 0; k < toks.length; k++) {
    const t = toks[k]
    if (t === '\\left' || t === '\\right') {
      depth += t === '\\left' ? 1 : -1
      out[out.length - 1].push(t)
      if (k + 1 < toks.length) out[out.length - 1].push(toks[++k]) // 括弧そのものは深さに数えない
      continue
    }
    // \begin{cases} … \end{cases} の中も深さに数える（場合分けの中の不等号・& で区切らない。#200）
    if (t === '{' || t === '(' || t === '[' || t === '\\{' || t === '\\begin') depth++
    else if (t === '}' || t === ')' || t === ']' || t === '\\}' || t === '\\end') depth--
    if (depth === 0 && sep(t)) out.push([])
    else out[out.length - 1].push(t)
  }
  return out
}

/**
 * toks[k] から始まる括弧 1 組（`[`・`(`・`\lbrack` か、その前に `\left` の付いたもの。開きは `opens` のどれか）の中身と、閉じの次の位置。
 * 閉じは `]`・`)`・`\rbrack`・`\right` 付きのどれでもよい（半開区間 (0, 1] のため）。中の括弧・波括弧は深さに数える。括弧で始まらない・閉じていなければ null
 */
function bracketSpan(toks: Token[], k: number, opens: Token[] = ['[', '(', '\\lbrack']): { inner: Token[]; next: number } | null {
  const left = toks[k] === '\\left'
  if (!opens.includes(toks[left ? k + 1 : k] ?? '')) return null
  const start = k + (left ? 2 : 1)
  let depth = 1
  for (let j = start; j < toks.length; j++) {
    const t = toks[j]
    if (t === '\\left' || t === '\\right') {
      depth += t === '\\left' ? 1 : -1
      if (depth === 0) return { inner: toks.slice(start, j), next: j + 2 }
      j++ // 括弧そのものは数えない
      continue
    }
    if (t === '[' || t === '(' || t === '{' || t === '\\lbrack') depth++
    else if (t === ']' || t === ')' || t === '}' || t === '\\rbrack') depth--
    if (depth === 0) return { inner: toks.slice(start, j), next: j + 1 }
  }
  return null
}

/** k から \operatorname{ub}(S)・\operatorname{lb}(S) が続けば、その次の位置 */
function boundsSpan(toks: Token[], k: number): number | null {
  if (toks[k] !== '\\operatorname' || toks[k + 1] !== '{') return null
  const end = toks.indexOf('}', k)
  if (!['ub', 'lb'].includes(toks.slice(k + 2, end).join(''))) return null
  return bracketSpan(toks, end + 1, ['('])?.next ?? null
}

/** 行列の全体 \mathbb R^{2\times2}・M_2(\mathbb R) が書いてある（文書 35 の DT2） */
const MATRIX_SPACE = /(?:GL|SL|SO|O)(?:\})?_(?:\w|\{\w+\})(?:\\left)?\(\\mathbb\{?R\}?|(?:GL|SL|SO|O)(?:\})?(?:\\left)?\(\d+,\\mathbb\{?R\}?|\\mathbb\{?R\}?\^\{\w+\\times|M_(?:\w|\{[\w,]+\})(?:\\left)?\(\\mathbb\{?R/
/** 行列を動く文を読んでいる間 */
let matrixStatement = false

/** 量化の記号 */
const QUANTIFIERS = new Set(['\\forall', '\\exists', '\\nexists'])
/** 範囲のすぐ後ろに、区切りも空白も無しで続けてよい字句: 名前を付けた文 `\forall a\in\mathbb R\operatorname{Cont}(f,a)`・否定（文書 31 の LF8。数式欄は空白を入れない） */
const NAMED_AFTER_RANGE = /^\\(?:operatorname|mathrm|text|lnot|neg|int|iint|oint|sum|prod|lim|frac|dfrac|sqrt|det|sin|cos|tan|exp|ln|log)$/
const COMPARISONS: Record<string, '>' | '≥' | '<' | '≤' | '≠'> = {
  '>': '>', '\\gt': '>', '\\ge': '≥', '\\geq': '≥', '\\geqq': '≥', '\\geqslant': '≥',
  '<': '<', '\\lt': '<', '\\le': '≤', '\\leq': '≤', '\\leqq': '≤', '\\leqslant': '≤', '\\ne': '≠', '\\neq': '≠',
}

/**
 * 条件 1 つの主語の側（a < t < b の t、‖v‖ = 1 の ‖v‖、x² + y² = 1 の左辺）に出てくる名前（計算エンジンの書き方。文書 33 の TI4）。
 * 関数の名前（次が括弧）・e・π・ノルムの添字・転置の T は除く
 */
function subjectNames(clause: Token[], relation: (t: Token) => boolean): string[] {
  const at = clause.indexOf('\\in')
  const sides = splitTop(at < 0 ? clause : clause.slice(0, at), relation)
  // 数から書いた 1\le j・0<t は、右が主語
  const plain = (s: Token[]) => !s.some((t) => /^[A-Za-z]$/.test(t) || (t.startsWith('\\') && isNameCommand(t.slice(1))))
  const side = sides.length > 2 ? sides.slice(1, -1).flat() : sides.length === 2 && at < 0 && plain(sides[0]) ? sides[1] : sides[0]
  const out: string[] = []
  const groupEnd = (k: number) => {
    if (side[k] !== '{') return k + 1
    let depth = 0
    for (let j = k; j < side.length; j++) {
      if (side[j] === '{') depth++
      else if (side[j] === '}' && --depth === 0) return j + 1
    }
    return side.length
  }
  for (let k = 0; k < side.length; ) {
    const t = side[k]
    // 関数の名前 mod(…)（合同式から）・\operatorname{lcm} の字は、動く名前ではない
    if (side.slice(k, k + 4).join('') === 'mod(') {
      k += 3
      continue
    }
    if (t === '\\operatorname' && side[k + 1] === '{') {
      k = groupEnd(k + 1)
      continue
    }
    const letter = /^[A-Za-z]$/.test(t) || (t.startsWith('\\') && t !== '\\pi' && isNameCommand(t.slice(1)))
    if (!letter) {
      const script = t === '_' || (t === '^' && ['T', '\\top', '\\mathsf', '\\mathrm'].includes(side[k + 1] === '{' ? side[k + 2] : side[k + 1]))
      k = script ? groupEnd(k + 1) : k + 1
      continue
    }
    const end = side[k + 1] === '_' ? groupEnd(k + 2) : k + 1
    const call = side[end] === '(' || (side[end] === '\\left' && side[end + 1] === '(')
    if (t !== 'e' && !(call && /^[f-hF-HP-Q]$/.test(t))) out.push(new Converter(side.slice(k, end)).run().trim())
    k = end
  }
  return [...new Set(out)]
}

/** 条件が、名前 `v` 1 つを端で挟むか片側から比べる形なら、[開きの括弧, 下の端, 上の端, 閉じの括弧]。向きのそろわない形・= は null */
function comparedInterval(clause: Token[], relation: (t: Token) => boolean, v: string): [string, string, string, string] | null {
  const sides = splitTop(clause, relation).map((s) => (s.length > 0 ? new Converter(s).run().trim() : ''))
  const signs: Token[] = []
  let depth = 0
  for (const t of clause) {
    if (['(', '[', '{'].includes(t)) depth++
    else if ([')', ']', '}'].includes(t)) depth--
    else if (depth === 0 && relation(t)) signs.push(t)
  }
  const at = sides.indexOf(v)
  if (at < 0 || sides.length > 3 || (sides.length === 3 && at !== 1) || signs.length !== sides.length - 1) return null
  let range: [string, string, string, string] = ['(', '-∞', '∞', ')']
  for (const [k, s] of signs.entries()) {
    const rel = COMPARISONS[s]
    if (rel === undefined || rel === '≠') return null
    // 名前の左に書いた端か右に書いた端か
    const left = k < at
    const end = sides[left ? k : k + 1]
    const below = left === (rel === '<' || rel === '≤')
    const closed = rel === '≤' || rel === '≥'
    if (below ? range[1] !== '-∞' : range[2] !== '∞') return null
    range = below ? [closed ? '[' : '(', end, range[2], range[3]] : [range[0], range[1], end, closed ? ']' : ')']
  }
  return range
}

/** 文字 v が、名前の下付き a_n・a_{n+1} の中に出てくるか */
function inSubscript(toks: Token[], v: string): boolean {
  return toks.some((t, k) => {
    if (t !== '_' || !/^[A-Za-z]$/.test(toks[k - 1] ?? '')) return false
    if (toks[k + 1] !== '{') return toks[k + 1] === v
    const end = toks.indexOf('}', k + 1)
    return toks.slice(k + 2, end).includes(v)
  })
}

/** 添字までの 1 つの名前の終わり */
function nameEndAt(toks: Token[], j: number): number | null {
  const t = toks[j] ?? ''
  // ベクトル \vec x・\vec{x}
  if (t === '\\vec') {
    const end = toks[j + 1] === '{' && toks[j + 3] === '}' ? j + 4 : j + 2
    return /^[a-z]$/.test(toks[end === j + 4 ? j + 2 : j + 1] ?? '') && toks[end] !== '_' ? end : null
  }
  if (!/^[A-Za-z]$/.test(t) && !(isNameCommand(t.slice(1)) && t.startsWith('\\')) && !PARAM_GREEK.has(t)) return null
  if (toks[j + 1] !== '_') return j + 1
  if (toks[j + 2] !== '{') return j + 3
  const close = toks.indexOf('}', j + 2)
  return close < 0 ? null : close + 1
}

/**
 * 量化の頭で束縛したばかりの文字に重ねた条件 `\forall a>0,a\ne1,\ …`・`\forall a>0\ (a\ne1)\ …`・`\forall x>0,x<1\ …`。
 * 後ろに本文（関係のある文）が続くときだけ（`\forall x>0,\ x\ne0` の x≠0 は本文）
 */
function sameLetterRange(toks: Token[], from: number, bound: string[]): { name: string; rel: '>' | '≥' | '<' | '≤' | '≠'; edge: string; end: number } | null {
  const skip = (j: number) => {
    while (SPACES.has(toks[j] ?? '') || toks[j] === '~') j++
    return j
  }
  let start = skip(from)
  if (toks[start] === ',') start = skip(start + 1)
  else if (toks[start] !== '(' && toks[start] !== '\\left') return null
  const group = bracketSpan(toks, start, ['('])
  const inner = group ? group.inner : toks.slice(start)
  const first = group ? 0 : start
  const own = group ? inner : toks
  const end = nameEndAt(own, first)
  if (end === null) return null
  const name = new Converter(own.slice(first, end)).run().replace(/\s+/g, '')
  let sign = end
  while (SPACES.has(own[sign] ?? '')) sign++
  if (!bound.includes(name) || !COMPARISONS[own[sign]]) return null
  const range = comparedRange(own, first)
  if (!range || range.at !== sign || group && range.end !== inner.length) return null
  const edge = own.slice(sign + 1, range.end)
  if (edge.some((t) => COMPARISONS[t] || t === '=' || STATEMENT_SIGNS.has(t) || MEMBER_SIGNS.has(t) || QUANTIFIERS.has(t) || t === ',')) return null
  const next = group ? group.next : range.end
  let body = skip(next)
  if ([',', ':', '\\colon'].includes(toks[body])) body = skip(body + 1)
  const rest = toks.slice(body)
  if (rest.length === 0 || STATEMENT_SIGNS.has(rest[0]) || MEMBER_SIGNS.has(rest[0]) || COMPARISONS[rest[0]] || rest[0] === '=') return null
  // 閉じ括弧で終わる (∀x∈S, x≤3)∧… の x≤3 は、括弧の中の文
  if ([')', ']', '}', '\\}', '\\right', '|'].includes(rest[0])) return null
  if (!rest.some((t) => t === '=' || COMPARISONS[t] || STATEMENT_SIGNS.has(t) || MEMBER_SIGNS.has(t))) return null
  return { name, rel: range.rel, edge: new Converter(edge).run().trim(), end: next }
}

/**
 * コンマで並べた次の範囲か: `\forall a>0,b>0\ \frac{a+b}2\ge\sqrt{ab}`・`\forall x\in\mathbb R,\ y\in\mathbb R,\ x+y=y+x` の b・y。
 * まだ束縛していない名前と範囲があり、その後ろに、その名前を使う文が続くときだけ（`\forall x>0,\ y>0` の y>0 は本文）
 */
function furtherHead(toks: Token[], from: number, bound: string[]): boolean {
  const skip = (j: number) => {
    while (SPACES.has(toks[j] ?? '') || toks[j] === '~') j++
    return j
  }
  const start = skip(from)
  const end = nameEndAt(toks, start)
  if (end === null) return false
  const name = toks.slice(start, end)
  if (bound.includes(new Converter(name).run().replace(/\s+/g, ''))) return false
  const at = skip(end)
  let next: number | undefined
  if (toks[at] === '\\in') {
    const real = toks.slice(at + 1).join('').startsWith('\\mathbbR') ? 3 : toks.slice(at + 1).join('').startsWith('\\mathbb{R}') ? 5 : 0
    next = setRangeEnd(toks, at + 1, false)?.end ?? (real > 0 ? at + real : bracketSpan(toks, at + 1)?.next)
  } else if (COMPARISONS[toks[at]]) next = comparedRange(toks, start)?.end
  if (next === undefined || next >= toks.length) return false
  const sep = toks[next]
  if (!SPACES.has(sep) && ![',', ':', '\\colon', '(', '\\left', '~'].includes(sep) && !QUANTIFIERS.has(sep) && !NAMED_AFTER_RANGE.test(sep)) return false
  let body = skip(next)
  if ([',', ':', '\\colon'].includes(toks[body])) body = skip(body + 1)
  const rest = toks.slice(body)
  if (rest.length === 0 || STATEMENT_SIGNS.has(rest[0]) || MEMBER_SIGNS.has(rest[0]) || COMPARISONS[rest[0]] || rest[0] === '=') return false
  return rest.includes(name[0]) && rest.some((t) => t === '=' || COMPARISONS[t] || STATEMENT_SIGNS.has(t) || MEMBER_SIGNS.has(t))
}

/**
 * 範囲を書かない量化の頭 `\forall x,`・`\exists y (…)`・`\forall x,y:` なら、変数の並びの終わりの位置（文書 33 の TI14）。
 * 並びの続きか本文の始まりかは、名前の次の字句で決める: `\exists y, x=y^2` の x は、次が = なので本文。
 * `\exists a,b\in S`・`\forall x,y>0` は名前の並びの全部に範囲が付く今までの形だが、`\exists y, x>y` のように、比べる相手に
 * 並びの名前が出てくるか、同じ名前をもう 1 度書いていれば、そこからが本文
 */
function bareHead(toks: Token[], from: number): number | null {
  const skip = (j: number) => {
    while (SPACES.has(toks[j] ?? '') || toks[j] === '~') j++
    return j
  }
  const nameEnd = (j: number) => nameEndAt(toks, j)
  const names: string[] = []
  // ここまでの名前の並びの終わり
  let head: number | null = null
  let at = skip(from)
  for (;;) {
    const end = nameEnd(at)
    if (end === null) return head
    const name = toks.slice(at, end).join('')
    const next = skip(end)
    const t = toks[next] ?? ''
    if (names.includes(name)) return head
    if (t === '\\in') return null
    if (COMPARISONS[t]) {
      if (head === null) return null
      const range = comparedRange(toks, at)
      const other = range ? toks.slice(next + 1, range.end) : []
      return names.some((n) => !n.includes('_') && other.includes(n)) ? head : null
    }
    if (t === ',') {
      names.push(name)
      head = end
      at = skip(next + 1)
      continue
    }
    const group = t === '(' || (t === '\\left' && toks[next + 1] === '(')
    // ∀i,k\ A_{ik}>0: 広い空白で切れた名前が本文にも出てくるなら、積 k·A_{ik} でなく変数
    if (head !== null && toks.slice(end, next).some((x) => /^(?:\\[ ;]|\\q?quad|~)$/.test(x)) && toks.slice(next).join('\n').split('\n').includes(name)) return end
    // ∀x,y (x<y ⇒ …): 文を包む括弧の前の y は、積でなく変数（文書 33 の TS2）
    if (group && head !== null && bracketSpan(toks, next)?.inner.some((x) => COMPARISONS[x] || STATEMENT_SIGNS.has(x) || QUANTIFIERS.has(x))) return end
    if (t === ':' || t === '\\colon' || QUANTIFIERS.has(t) || group) {
      // `∃y, x(…)` の x( は、本文の積
      return group && head !== null ? head : end
    }
    // 空白だけで区切った ∀x\ x^2≥0
    if (head === null) return next > end && next < toks.length ? end : null
    // ∀a,b\ a+b=b+a・(∀i,j,k): 広い空白か文の終わりの前の、並びの最後の名前も変数（積の b·a ではない）
    if (next >= toks.length || ['\\ ', '\\;', '\\quad', '\\qquad', '~'].includes(toks[end] ?? '')) return end
    return head
  }
}

/**
 * 内包の縦棒の左が、要素の名前 1 つの不等式の範囲（\delta>0・0<d\le1・n\ge3・h\ne0）なら、その名前と、整数の文字か（文書 33 の TS2）。
 * 名前と範囲の読みは、量化の頭 [`comparedRange`] と同じ（番号の文字 i〜n・N は整数）。両側が名前 a<x なら、条件 `cond` に出るほう
 */
function comparedElement(head: Token[], cond: Token[]): { name: Token[]; whole: boolean } | null {
  if (head.some((t) => t === '\\in' || t === '∈')) return null
  const sides = splitTop(head, (t) => COMPARISONS[t] !== undefined).map((e) => e.filter((t) => !SPACES.has(t) && t !== '~'))
  if (sides.length < 2 || sides.length > 3 || sides.some((e) => e.length === 0)) return null
  const named = (e: Token[]) => isNameToks(e.map((t) => (t === '\\delta' ? 'd' : t))) && !(e.length === 1 && (e[0] === 'e' || e[0] === '\\pi' || e[0] === '\\infty'))
  const uses = (e: Token[]) => cond.some((_, k) => e.every((t, j) => cond[k + j] === t))
  const found = sides.length === 3 ? [sides[1]].filter(named) : sides.filter(named)
  const name = found.find(uses)
  // {y ≠ c | c ∈ {0}} は、c ごとの領域の集まり
  if (name !== found[0] && ['x', 'y', 'z'].includes(found[0]?.[0])) return null
  return name ? { name, whole: name.length === 1 && /^[i-nN]$/.test(name[0]) } : null
}

/**
 * 量化の頭が「変数 比較 端」（∀ε>0・∃N≥1）なら、比較の位置・向き・端の終わり。∈ が先に来れば null（文書 31 の LF1）。
 * 端は、区切り（, :）・次の量化・文を包む括弧（中に関係か論理の記号がある \left(…\right)）の手前まで
 */
/** 文字 `v` を整数として使っているか（添字・指数・階乗・関数や数列の引数・割り切れる・余り・二項係数・整数の集合） */
function countsWith(toks: Token[], v: string): boolean {
  if (toks.some((t) => /^\\(?:p?mod|bmod|mid|nmid|binom|dbinom|tbinom|gcd|lcm)$/.test(t)) || toks.join('').includes('\\mathbb{Z}') || toks.join('').includes('\\mathbb{N}')) return true
  let depth = 0
  /** 添字・指数・引数の括弧の深さ */
  const inside: number[] = []
  for (let j = 0; j < toks.length; j++) {
    const t = toks[j]
    const before = toks[j - 1] === '\\left' ? toks[j - 2] : toks[j - 1]
    if (t === '{' || t === '(' || t === '[') {
      depth++
      if (before === '_' || before === '^' || (t === '(' && /^[A-Za-z]$/.test(before ?? '') && before !== v)) inside.push(depth)
    } else if (t === '}' || t === ')' || t === ']') {
      if (inside.at(-1) === depth) inside.pop()
      depth--
    } else if (t === v && (inside.length > 0 || toks[j - 1] === '_' || toks[j - 1] === '^' || toks[j + 1] === '!')) return true
  }
  return false
}

const MEMBER_SIGNS = new Set(['\\in', '\\notin', '\\ni', '\\subset', '\\subseteq', '\\subsetneq', '\\supset', '\\supseteq', '\\nsubseteq'])
function comparedRange(toks: Token[], from: number): { at: number; rel: '>' | '≥' | '<' | '≤' | '≠'; end: number } | null {
  let at = from
  // 組 ∀(x,y)≠(0,0): 右も組
  const group = bracketSpan(toks, from)
  if (group) {
    let sign = group.next
    while (SPACES.has(toks[sign] ?? '')) sign++
    let start = sign + 1
    while (SPACES.has(toks[start] ?? '')) start++
    const right = COMPARISONS[toks[sign]] === '≠' ? bracketSpan(toks, start) : null
    return right && right.inner.includes(',') ? { at: sign, rel: '≠', end: right.next } : null
  }
  while (at < toks.length && !COMPARISONS[toks[at]]) {
    if (toks[at] === '\\in' || QUANTIFIERS.has(toks[at]) || toks[at] === '\\left' || toks[at] === '(') return null
    at++
  }
  if (at >= toks.length) return null
  let end = at + 1
  /** 区切り無しで続く文 ∀n≥N |a_n−L|<ε の始まりか: 絶対値の縦棒か空白で、この先の括弧の外に関係がある（文書 33 の TS2） */
  const sized = (j: number) => toks[j] === '\\left' && ['|', '\\vert', '\\lvert'].includes(toks[j + 1])
  const opens = (k: number) => {
    if (!sized(k) && !['|', '\\vert', '\\lvert', '\\int', '\\oint', '\\sum', '\\prod', '\\lim'].includes(toks[k]) && !SPACES.has(toks[k])) return false
    let depth = 0
    for (let j = k; j < toks.length; j++) {
      const t = toks[j]
      if (t === '\\left' || t === '\\right') {
        depth += t === '\\left' ? 1 : -1
        j++
      } else if (t === '(' || t === '[' || t === '{' || t === '\\{') depth++
      else if (t === ')' || t === ']' || t === '}' || t === '\\}') depth--
      else if (depth === 0 && (COMPARISONS[t] || MEMBER_SIGNS.has(t) || STATEMENT_SIGNS.has(t))) return true
      else if (depth === 0 && (t === ',' || t === ':' || t === '\\colon' || QUANTIFIERS.has(t))) return false
      if (depth < 0) return false
    }
    return false
  }
  while (end < toks.length) {
    const t = toks[end]
    if (t === ',' || t === ':' || t === '\\colon' || t === ')' || t === '\\right' || QUANTIFIERS.has(t)) break
    if (end > at + 1 && !toks.slice(at + 1, end).every((x) => SPACES.has(x)) && opens(end)) break
    if (sized(end)) {
      // 端の中の絶対値 ∀x>\left|a\right|
      let depth = 0
      do {
        if (toks[end] === '\\left' || toks[end] === '\\right') depth += toks[end++] === '\\left' ? 1 : -1
        end++
      } while (end < toks.length && depth > 0)
      continue
    }
    const span = bracketSpan(toks, end)
    if (span) {
      if (end > at + 1 && span.inner.some((x) => COMPARISONS[x] || STATEMENT_SIGNS.has(x) || QUANTIFIERS.has(x))) break
      end = span.next
    } else if (t === '{') {
      let depth = 0
      for (; end < toks.length; end++) {
        if (toks[end] === '{') depth++
        else if (toks[end] === '}' && --depth === 0) break
      }
      end++
    } else end++
  }
  while (end > at + 1 && (SPACES.has(toks[end - 1]) || toks[end - 1] === '~')) end--
  return end > at + 1 ? { at, rel: COMPARISONS[toks[at]], end } : null
}
/**
 * 量化の頭（`at` から）が大小を続けて書いた `a>b>0`・`0<a<b`・`0<x<1` なら、小さい側から 1 文字ずつの頭 `b>0,\forall a>b` に
 * 書き直した並び。前に量化した文字（`known`）は端の数と同じ扱い。続きの無い `a>b` や、向きのまじるものはそのまま
 */
function chainedHead(toks: Token[], from: number, sign: Token, known: (name: string) => boolean): Token[] {
  const found = comparedRange(toks, from)
  if (!found) return toks
  // 絶対値の範囲 |x|<r
  const sized = toks.slice(from, found.at).filter((t) => !SPACES.has(t) && !['\\left', '\\right'].includes(t))
  const bar = (t: Token) => ['|', '\\vert', '\\lvert', '\\rvert'].includes(t)
  if (sized.length === 3 && bar(sized[0]) && bar(sized[2]) && /^[A-Za-z]$/.test(sized[1]) && (found.rel === '<' || found.rel === '≤') && !toks.slice(found.at + 1, found.end).some((t) => COMPARISONS[t])) {
    const [edge, ends] = [toks.slice(found.at + 1, found.end), found.rel === '<' ? ['(', ')'] : ['[', ']']]
    return [...toks.slice(0, from), sized[1], '\\in', ends[0], '-', ...(edge.length > 1 ? ['(', ...edge, ')'] : edge), ',', ...edge, ends[1], ...toks.slice(found.end)]
  }
  const [parts, rels]: [Token[][], string[]] = [[[]], []]
  let depth = 0
  for (const t of toks.slice(from, found.end)) {
    if (t === '(' || t === '{' || t === '[') depth++
    else if (t === ')' || t === '}' || t === ']') depth--
    if (depth === 0 && COMPARISONS[t]) {
      rels.push(COMPARISONS[t])
      parts.push([])
    } else if (!SPACES.has(t)) parts[parts.length - 1].push(t)
  }
  const up = rels.every((r) => r === '<' || r === '≤')
  if (rels.length < 2 || parts.some((p) => p.length === 0) || (!up && !rels.every((r) => r === '>' || r === '≥'))) return toks
  // 小さい順に並べる
  if (!up) {
    parts.reverse()
    rels.reverse()
  }
  const strict = rels.map((r) => r === '<' || r === '>')
  const fresh = parts.map((p) => p.length === 1 && (/^[A-Za-z]$/.test(p[0]) || isNameCommand(p[0].slice(1))) && !['e', 'i', '\\pi'].includes(p[0]) && !known(p[0].replace('\\', '')))
  const names = parts.filter((_, k) => fresh[k]).map((p) => p[0])
  // 新しい文字の無い条件が残る・同じ文字が 2 回・端の式に新しい文字がある形は、読まない
  if (names.length === 0 || new Set(names).size !== names.length || parts.some((p, k) => !fresh[k] && p.some((t) => names.includes(t)))) return toks
  if (strict.some((_, k) => !fresh[k] && !fresh[k + 1])) return toks
  const heads: Token[] = []
  parts.forEach((p, k) => {
    if (!fresh[k]) return
    if (heads.length > 0) heads.push(',', sign)
    const [low, high] = [k > 0 ? parts[k - 1] : null, k + 1 < parts.length && !fresh[k + 1] ? parts[k + 1] : null]
    if (low && high) {
      if (/^[i-nN]$/.test(p[0])) heads.push(p[0], '\\in', '\\mathbb', 'Z', '\\cap', strict[k - 1] ? '(' : '[', ...low, ',', ...high, strict[k] ? ')' : ']')
      else heads.push(p[0], '\\in', strict[k - 1] ? '(' : '[', ...low, ',', ...high, strict[k] ? ')' : ']')
    } else if (low) heads.push(p[0], strict[k - 1] ? '>' : '\\ge', ...low)
    else if (high) heads.push(p[0], strict[k] ? '<' : '\\le', ...high)
    else heads.push(p[0], '\\in', '\\mathbb', 'R')
  })
  return [...toks.slice(0, from), ...heads, ...toks.slice(found.end)]
}
/** 文にだけ出る記号（括弧が文を包んでいるかを見る） */
const STATEMENT_SIGNS = new Set(['=', '\\in', '\\notin', '\\subset', '\\subseteq', '\\land', '\\lor', '\\wedge', '\\vee', '\\lnot', '\\neg', '\\Rightarrow', '\\implies', '\\iff', '\\Leftrightarrow', '\\mid', '\\equiv'])

/** 集合の演算の記号（量化の範囲をどこまで読むか） */
const RANGE_OPERATORS = new Set(['\\cup', '\\cap', '\\setminus', '\\smallsetminus', '\\backslash', '\\times', '\\triangle', '\\bigtriangleup'])

/**
 * ∀・∃ の頭（`at` から）が部分集合 `s\subseteq X` なら、同じ意味の `s\in\mathcal P(X)` に書き直した並び。頭でなければそのまま
 * （`\forall y\in x\,(y\subseteq x)` の ⊆ は中身）。真部分集合・⊇ と、言葉で条件を付けたもの（`\forall C\subset P\,(\text{chain})`）は誤り
 */
function subsetsAsMembers(toks: Token[], at: number): Token[] {
  let k = at
  while (k < toks.length && (/^[A-Za-z\d,_{}]$/.test(toks[k]) || SPACES.has(toks[k]) || isNameCommand(toks[k].slice(1)))) k++
  if (k === at || !SUBSET_COMMANDS.has(toks[k] ?? '')) return toks
  const range = ['\\subset', '\\subseteq', '\\subseteqq'].includes(toks[k]) ? setRangeEnd(toks, k + 1, true) : null
  const after = range ? toks.slice(range.end).findIndex((t) => !SPACES.has(t) && t !== '~') : -1
  const note = range && after >= 0 ? bracketSpan(toks, range.end + after, ['(']) : null
  // 言葉だけの括弧 (\text{chain}) は、読めない条件。中身の (U\text{ は開集合}\land …) は、計算エンジンが読む
  const words = note !== null && /^(?:\\text\{[^{}]*\})+$/.test(note.inner.filter((t) => !SPACES.has(t) && t !== '~').join(''))
  if (!range || words) throw new LatexError('部分集合を動く ∀・∃ は確かめられません')
  return [...toks.slice(0, k), '\\in', '\\mathcal', 'P', '(', ...toks.slice(k + 1, range.end), ')', ...toks.slice(range.end)]
}

/** toks[k] から始まる剰余の集合 `\\mathbb Z/6\\mathbb Z`・`\\mathbb Z/n\\mathbb Z` の次の位置（文書 42 の ST4）。ほかの形は null */
function residueClasses(toks: Token[], k: number): number | null {
  const skip = (j: number) => {
    while (SPACES.has(toks[j] ?? '')) j++
    return j
  }
  const integers = (j: number) => (toks[j] !== '\\mathbb' ? null : toks[j + 1] === 'Z' ? j + 2 : toks[j + 1] === '{' && toks[j + 2] === 'Z' && toks[j + 3] === '}' ? j + 4 : null)
  const first = integers(k)
  if (first === null || toks[skip(first)] !== '/') return null
  let at = skip(skip(first) + 1)
  const from = at
  while (/^\d$/.test(toks[at] ?? '')) at++
  if (at === from && /^[a-z]$/.test(toks[at] ?? '')) at++
  return at === from ? null : integers(skip(at))
}

/**
 * 行列の群を動く頭 ∃P∈GL_2(ℝ), 中身 を、∃P∈M_2(ℝ), (det P≠0)∧(中身) に（∀ なら ⇒）。toks[k] は量化の記号の次。
 * SL は det P=1、O は PᵀP=I、SO は両方。ほかの範囲はそのまま
 */
function matrixGroupHead(toks: Token[], k: number, quantifier: string): Token[] {
  const at = toks.indexOf('\\in', k)
  const found = at < 0 ? null : matrixGroupAt(toks, at + 1)
  if (!found) return toks
  const { group, size, end } = found
  const names = toks.slice(k, at).filter((t) => !SPACES.has(t) && t !== ',')
  if (!names.every((t) => /^[A-Za-z]$/.test(t))) return toks
  let from = end
  while (SPACES.has(toks[from] ?? '') || toks[from] === ',' || toks[from] === ':') from++
  // 作用域は、囲む括弧の終わりか行の終わりまで
  let depth = 0
  let stop = from
  for (; stop < toks.length; stop++) {
    if (['(', '[', '{', '\\{', '\\lbrack'].includes(toks[stop])) depth++
    else if ([')', ']', '}', '\\}', '\\rbrack'].includes(toks[stop]) && --depth < 0) break
  }
  if (depth < 0 && toks[stop - 1] === '\\right') stop--
  if (stop === from) return toks
  const conditions = names.flatMap((v) => matrixGroupConditions([v], group, size)).flatMap((c, j) => (j ? ['\\land', ...c] : c))
  const space = ['M', '_', '{', ...size, '}', '(', '\\mathbb', '{', 'R', '}', ')', ',']
  const link = quantifier === 'forall' ? '\\Rightarrow' : '\\land'
  return [...toks.slice(0, at + 1), ...space, '(', ...conditions, ')', link, '(', ...matrixGroupMembers(toks.slice(from, stop)), ')', ...toks.slice(stop)]
}

/** 所属の記号の後ろの、立体の行列の群の名前 `A\\in\\mathrm{GL}_2(\\mathbb R)`・`\\operatorname{SO}(3)` を、ただの字の並びに */
function matrixGroupNames(toks: Token[]): Token[] {
  const out: Token[] = []
  for (let k = 0; k < toks.length; k++) {
    out.push(toks[k])
    if (toks[k] !== '\\in' && toks[k] !== '\\notin') continue
    let j = k + 1
    while (SPACES.has(toks[j] ?? '')) j++
    // 字の並びのまま書いた量化の範囲 \exists Q\in SO(2) も、立体の名前に
    if (toks[j] === 'S' && toks[j + 1] === 'O' && /^(?:\\left)?\((?:\d+|n)(?:\\right)?\)/.test(toks.slice(j + 2, j + 9).join('')) && /^[A-Z]$/.test(toks[k - 1] ?? '') && ['\\exists', '\\forall'].includes(toks[k - 2] ?? '')) {
      out.push('\\operatorname', '{', 'S', 'O', '}')
      k = j + 1
      continue
    }
    if (!['\\mathrm', '\\operatorname'].includes(toks[j] ?? '') || toks[j + 1] !== '{') continue
    const end = toks.indexOf('}', j)
    const name = toks.slice(j + 2, end).filter((t) => !SPACES.has(t)).join('')
    if (!/^(?:GL|SL|SO|O)$/.test(name) || !['_', '(', '\\left'].includes(toks[end + 1] ?? '')) continue
    // ∀ の範囲の回転の全体 SO(2) は、1 つの名前のまま（latexDecor.ts と setRangeEnd）
    out.push(...(name === 'SO' && toks[end + 1] !== '_' && (toks.includes('\\forall') || toks.includes('\\exists')) ? ['\\operatorname', '{', ...name, '}'] : name))
    k = end
  }
  return out
}

/** toks[k] から始まる行列の群 `GL_2(\\mathbb R)`・`SL(2,\\mathbb R)`・`\\mathrm{SO}_3(\\mathbb R)` の名前・次数と、次の位置 */
function matrixGroupAt(toks: Token[], k: number): { group: string; size: Token[]; end: number } | null {
  let text = ''
  for (let end = k; end < toks.length && text.length < 60; end++) {
    text += SPACES.has(toks[end]) ? '' : toks[end]
    const found = /^(?:\\(?:operatorname|mathrm)\{(GL|SL|SO|O)\}|(GL|SL|SO|O))(?:_\{?(\w+)\}?(?:\\left)?\(|(?:\\left)?\((\d+),)\\mathbb(?:\{R\}|R)(?:\\right)?\)$/.exec(text)
    if (found) return { group: found[1] ?? found[2], size: [...(found[3] ?? found[4])], end: end + 1 }
  }
  return null
}

/** 行列 v が群 GL・SL・O・SO に入る条件（SL は det v=1、O は vᵀv=I、SO は両方） */
function matrixGroupConditions(v: Token[], group: string, size: Token[]): Token[][] {
  return [
    ...(group === 'O' || group === 'SO' ? [[...v, '^', '{', '\\top', '}', ...v, '=', 'I', '_', '{', ...size, '}']] : []),
    ...(group === 'GL' ? [['\\det', ...v, '\\ne', '0']] : group === 'O' ? [] : [['\\det', ...v, '=', '1']]),
  ]
}

/** 行列の群を動く文の中身の `AB\\in SL_2(\\mathbb R)`・`A^{-1}\\in O_2(\\mathbb R)`・`A+B\\in GL_2(\\mathbb R)` も、条件の式に */
function matrixGroupMembers(body: Token[]): Token[] {
  let toks = body
  let floor = 0
  for (let at = toks.indexOf('\\in'); at >= 0; at = toks.indexOf('\\in', at + 1)) {
    const found = matrixGroupAt(toks, at + 1)
    if (!found) continue
    // 前の区切り（文の記号・コンマ・囲む括弧の始まり）まで戻る。範囲を書いた頭 \forall B\in SL_2(\mathbb R) は、その ∀ が読む
    let from = at
    for (let depth = 0; from > floor; from--) {
      const t = toks[from - 1]
      if (t === ')' || t === '}') depth++
      else if ((t === '(' || t === '{') && --depth < 0) break
      else if (depth === 0 && (STATEMENT_SIGNS.has(t) || t === ',' || t === '\\forall' || t === '\\exists')) break
    }
    if (toks[from - 1] === '\\forall' || toks[from - 1] === '\\exists') {
      floor = found.end
      continue
    }
    while (SPACES.has(toks[from] ?? '')) from++
    const own = toks.slice(from, at).filter((t) => !SPACES.has(t))
    if (own.length === 0) continue
    const v = own.length === 1 ? own : ['(', ...own, ')']
    const conditions = matrixGroupConditions(v, found.group, found.size).flatMap((c, j) => (j ? ['\\land', ...c] : c))
    toks = [...toks.slice(0, from), '(', ...conditions, ')', ...toks.slice(found.end)]
    at = from
  }
  return toks
}

/**
 * toks[k] から始まる量化の範囲が、区間 1 つ・ℝ のほかの集合（{0,1,2}・[0,1]∪[2,3]・ℤ・A・∅・Aᶜ）なら、その終わりの位置と、項をつなぐ記号の位置。
 * 項（括弧 1 組・波括弧 1 組・数の集合・名前と上下の添字）を演算の記号でつないだ所まで。区間 1 つ・ℝ（組の変数 `pair` でないとき）・読めない形は null
 */
function setRangeEnd(toks: Token[], k: number, pair: boolean): { end: number; operators: number[] } | null {
  const skip = (j: number) => {
    while (SPACES.has(toks[j] ?? '') || toks[j] === '~') j++
    return j
  }
  const group = (j: number) => {
    if (toks[j] !== '{') return j + 1
    let depth = 0
    for (; j < toks.length; j++) {
      if (toks[j] === '{') depth++
      else if (toks[j] === '}' && --depth === 0) return j + 1
    }
    return j
  }
  let special = pair
  const operators: number[] = []
  let at = skip(k)
  for (;;) {
    const t = toks[at] ?? ''
    const span = bracketSpan(toks, at)
    const braces = braceSpan(toks, at)
    const classes = residueClasses(toks, at)
    const lattice = classes === null ? multiplesOfInteger(toks, at) : null
    if (classes !== null) {
      special = true
      at = classes
    } else if (lattice !== null) {
      special = true
      at = lattice
    } else if (span) {
      if (residueClasses(span.inner, 0) === span.inner.length) special = true
      at = span.next
    } else if (braces) {
      special = true
      at = braces.next
    } else if (t === '\\mathbb' || t === '\\overline') {
      if (t === '\\overline' || !['R', '{'].includes(toks[at + 1]) || (toks[at + 1] === '{' && toks[at + 2] !== 'R')) special = true
      const letter = toks.slice(at + 1, group(at + 1)).join('').replace(/[{}]/g, '')
      at = group(at + 1)
      // 体の拡大 ℚ(√2)・ℚ(√2,√3) と、添加した環 ℤ[i]（続けて書いた括弧。関係のある文の括弧は、量化の中身）
      const adjoined = t === '\\mathbb' && /^[QZ]$/.test(letter) ? bracketSpan(toks, at, letter === 'Q' ? ['(', '['] : ['[']) : null
      if (adjoined && !isStatement(adjoined.inner)) at = adjoined.next
      // 有限体の上の多項式の環 𝔽_3[x]
      if (letter === 'F' && toks[at] === '_') {
        const ring = bracketSpan(toks, group(at + 1), ['['])
        if (ring && /^[A-Za-z]$/.test(ring.inner.filter((x) => !SPACES.has(x)).join(''))) at = ring.next
      }
    } else if (t === '\\mathcal') {
      // 冪集合 𝒫(X) は引数まで。集合の族 \forall U\in\mathcal O\ (U\cup V\in\mathcal O) の括弧（関係のある文か、後ろに何も無い括弧）は中身
      special = true
      const name = group(at + 1)
      const argument = bracketSpan(toks, skip(name), ['('])
      at = argument && skip(argument.next) < toks.length && !isStatement(argument.inner) ? argument.next : name
    } else if (t === '\\operatorname' && toks.slice(at + 1, group(at + 1)).join('') === '{SO}') {
      // 回転の全体 SO(2)。後ろの (2) は、O(2) と同じく中身の頭に残る（core/src/views/expansion/isotropy.rs が読む）
      special = true
      at = group(at + 1)
    } else if (mapSet(toks, at) !== null) {
      // 核・像 \ker f・\operatorname{im}(f)・\ker(A-2I)
      special = true
      at = mapSet(toks, at) as number
    } else if (/^\d+$/.test(t)) {
      // 0=∅ と決めたグラフの、集合としての数 ∀x∈3（文書 31 の LF7）
      special = true
      while (/^\d+$/.test(toks[at] ?? '')) at++
    } else if (/^[A-Za-z]$/.test(t) || t === '\\emptyset' || t === '\\varnothing' || isNameCommand(t.slice(1))) {
      special = true
      at++
    } else return null
    const named = at
    while (toks[at] === '_' || toks[at] === '^' || toks[at] === "'") {
      special = true
      at = toks[at] === "'" ? at + 1 : group(at + 1)
    }
    // 像 g(X)・g(\{1,2\})・逆像 g^{-1}(\{3\}) は、すぐ後ろの引数まで。中身の文の括弧 \forall a\in A(a>0) とは、関係の有無と、集合らしさで見分ける
    if (/^[A-Za-z]$/.test(t) || isNameCommand(t.slice(1))) {
      const image = bracketSpan(toks, at, ['(', '['])
      const inner = (image?.inner ?? []).filter((x) => !SPACES.has(x)).join('')
      const setLike = /^([A-Z](_(\w|\{\w+\}))?|\\mathbb(\{[RQZN]\}|[RQZN]))$/.test(inner) || /^(\\left)?\\(\{|lbrace).*\\(\}|rbrace)$/.test(inner) || /^(\\left)?(\[|\\lbrack)[^=<>]*,[^=<>]*(\)|\]|\\rbrack)$/.test(inner)
      if (image && setLike && skip(image.next) < toks.length && !['O', 'M', '\\Omega'].includes(t)) at = image.next
    }
    // 中心を書いた球 B_\delta(a)・B_{\varepsilon}(0,0) は、括弧まで（関係のある文の括弧は、量化の中身）
    if (/^[BU]$/.test(t) && /^_\{?\\(?:delta|varepsilon|epsilon|rho|eta)\}?$/.test(toks.slice(named, at).join(''))) {
      const center = bracketSpan(toks, skip(at), ['('])
      if (center && !isStatement(center.inner) && skip(center.next) < toks.length) at = center.next
    }
    // 行列の全体 M_2(\mathbb R)・M_{2,3}(\mathbb R)（文書 35 の DT2）
    const reals = t === 'M' && toks[at - 1] !== 'M' ? bracketSpan(toks, skip(at), ['(']) : null
    if (reals && /^\\mathbb\{?R\}?$/.test(reals.inner.join(''))) at = reals.next
    const next = skip(at)
    if (!RANGE_OPERATORS.has(toks[next] ?? '')) return special ? { end: at, operators } : null
    special = true
    operators.push(next)
    at = skip(next + 1)
  }
}

/** toks[at] から、写像・行列の核か像 \ker f・\ker(A-2I)・\operatorname{im}f・\mathrm{Im}(f) が続いていれば、その名前か括弧までの終わりの位置 */
function mapSet(toks: Token[], at: number): number | null {
  let j = at + 1
  if (toks[at] === '\\operatorname' || toks[at] === '\\mathrm') {
    const word = /^\{(ker|Ker|im|Im|ran|range|Range)\}/.exec(toks.slice(j, j + 9).join(''))
    if (!word) return null
    j += toks.slice(j, j + 9).indexOf('}') + 1
  } else if (toks[at] !== '\\ker' && toks[at] !== '\\Im') return null
  while (SPACES.has(toks[j] ?? '')) j++
  const group = bracketSpan(toks, j, ['('])
  if (group) return isStatement(group.inner) ? null : group.next
  return /^[A-Za-z]$/.test(toks[j] ?? '') || isNameCommand((toks[j] ?? '').slice(1)) ? j + 1 : null
}

/** toks[at] から、倍数の集合 6ℤ・2ℤ+1・1+2ℤ・nℤ が続いていれば、その終わりの位置（ℤ/6ℤ の形は [`residueClasses`]） */
function multiplesOfInteger(toks: Token[], at: number): number | null {
  const skip = (j: number) => {
    while (SPACES.has(toks[j] ?? '')) j++
    return j
  }
  // 数か 1 文字
  const factor = (j: number) => {
    let end = j
    while (/^\d+$/.test(toks[end] ?? '')) end++
    return end > j ? end : /^[a-z]$/.test(toks[j] ?? '') ? j + 1 : null
  }
  const integers = (j: number) => (toks[j] !== '\\mathbb' ? null : toks[j + 1] === 'Z' ? j + 2 : toks[j + 1] === '{' && toks[j + 2] === 'Z' && toks[j + 3] === '}' ? j + 4 : null)
  const multiple = (j: number) => {
    const c = factor(j)
    return c === null ? null : integers(skip(c))
  }
  const sign = (j: number) => toks[skip(j)] === '+' || toks[skip(j)] === '-'
  const whole = multiple(at)
  if (whole !== null) {
    const shift = sign(whole) ? factor(skip(skip(whole) + 1)) : null
    return shift ?? whole
  }
  const shift = factor(at)
  return shift !== null && toks[skip(shift)] === '+' ? multiple(skip(skip(shift) + 1)) : null
}

/** 括弧の外に関係・論理の記号がある文か（集合の族の後ろの括弧が、引数でなく量化の中身だと見分ける） */
function isStatement(toks: Token[]): boolean {
  return splitTop(toks, (t) => BODY_SIGNS.has(t)).length > 1
}

const BODY_SIGNS = new Set([
  '=', '<', '>', '\\le', '\\leq', '\\leqslant', '\\ge', '\\geq', '\\geqslant', '\\lt', '\\gt', '\\ne', '\\neq', '\\in', '\\notin', '\\subset', '\\subseteq',
  '\\supset', '\\supseteq', '\\subsetneq', '\\land', '\\wedge', '\\lor', '\\vee', '\\lnot', '\\neg', '\\Rightarrow', '\\implies', '\\iff', '\\Leftrightarrow',
])

/** 波括弧 1 組 `\\{…\\}`・`\\left\\{…\\right\\}` の中身と次の位置（順序の引数。文書 13 の PO0）。k が波括弧でなければ null */
function braceSpan(toks: Token[], k: number): { inner: Token[]; next: number } | null {
  if (toks[k] === '\\left' && toks[k + 1] === '\\{') return bracketSpan(toks, k, ['\\{'])
  if (toks[k] !== '\\{') return null
  let depth = 0
  for (let j = k; j < toks.length; j++) {
    if (toks[j] === '\\{') depth++
    else if (toks[j] === '\\}' && --depth === 0) return { inner: toks.slice(k + 1, j), next: j + 1 }
  }
  return null
}

/** 変換した後の文字列が、外側の括弧 1 組で包んだ組 (a, b)・(a, b, c) か（方向微分の向き D_{(1, 2)}） */
function isTupleText(s: string): boolean {
  if (!s.startsWith('(') || !s.endsWith(')')) return false
  let depth = 0
  let commas = 0
  for (let k = 0; k < s.length; k++) {
    const c = s[k]
    if ('([{⟦'.includes(c)) depth++
    else if (')]}⟧'.includes(c)) depth--
    if (depth === 0 && k < s.length - 1) return false // 外側の括弧が途中で閉じた（(a)+(b)）
    if (depth === 1 && c === ',') commas++
  }
  return commas > 0
}

/** 外側の括弧 \left( … \right)・( … ) を 1 組外す */
function stripParens(toks: Token[]): Token[] {
  const pairs: [Token[], Token[]][] = [
    [['\\left', '('], ['\\right', ')']],
    [['('], [')']],
  ]
  for (const [open, close] of pairs) {
    if (toks.length < open.length + close.length) continue
    if (!open.every((t, k) => toks[k] === t) || !close.every((t, k) => toks[toks.length - close.length + k] === t)) continue
    // 先頭の括弧が最後の括弧と対になっているか（(a)+(b) を外さない）
    let depth = 0
    let ok = true
    for (let k = 0; k < toks.length - 1 && ok; k++) {
      if (toks[k] === '(') depth++
      else if (toks[k] === ')') depth--
      if (depth === 0 && k >= open.length - 1) ok = false
    }
    if (ok) return toks.slice(open.length, toks.length - close.length)
  }
  return toks
}

/** 積分記号の後の下付き・上付き（無ければ null）と、その後の位置 */
/** 同値類 [a]_R の下付き（文書 13 の QT0）: 関係の記号（∼ ≼ ≺ ≽ ≻）・比較（≤ < ≥ > =）・1 文字の英字の名前なら、計算エンジンの文字。ほかは null */
const CLASS_SYMBOLS: Record<string, string> = {
  '\\sim': '∼',
  '\\approx': '≈',
  '\\cong': '≅',
  '\\simeq': '≃',
  '\\preceq': '≼',
  '\\prec': '≺',
  '\\succeq': '≽',
  '\\succ': '≻',
  '\\le': '≤',
  '\\leq': '≤',
  '\\leqslant': '≤',
  '\\ge': '≥',
  '\\geq': '≥',
  '\\geqslant': '≥',
  '<': '<',
  '\\lt': '<',
  '>': '>',
  '\\gt': '>',
  '=': '=',
}
function classRelation(sub: Token[]): string | null {
  const t = sub.filter((x) => !SPACES.has(x))
  if (t.length !== 1) return null
  if (CLASS_SYMBOLS[t[0]]) return CLASS_SYMBOLS[t[0]]
  return /^[A-Za-z]$/.test(t[0]) ? t[0] : null
}

/** Σ・Π・⋃・⋂ の下付きで、添字の文字の後ろに書く「素数」の言葉（`\text{素数}`・`\text{ prime}`。文書 19 の EL14・D22） */
const PRIME_WORDS = new Set(['素数', 'は素数', 'prime', 'primes', 'isprime'])
/** 同じ所の「奇数」「偶数」の言葉と、2 で割った余り */
const PARITY_WORDS = new Map([['奇数', '1'], ['は奇数', '1'], ['odd', '1'], ['isodd', '1'], ['偶数', '0'], ['は偶数', '0'], ['even', '0'], ['iseven', '0']])

/**
 * Σ・Π・⋃・⋂ の下だけに書いた添字の条件を、計算エンジンの読む形にそろえる（上の端の無いとき）
 * - `1<=i,j<=3` → `1<=i<=3,1<=j<=3`
 * - `abs(k)<=N` → `-(N)<=k<=N`、`0<abs(k)<=N` は `k≠0` も（⋃・⋂ の |t|<r は、連続な t なのでそのまま）
 * - `n=1,3,5,…` → 1 以上の奇数、`k=1,2,…,n` → `1<=k<=n`、`k=1,4,9` → `k∈⦃1,4,9⦄`。等差でない並びは、続きを決められない
 * - `n 奇数` だけ → 1 以上の奇数
 */
function indexConditions(cond: string, sym: string, continuous: boolean): string {
  const many = /^([^,<>=≠]*)(<=|<)\s*([A-Za-z]\w*(?:\s*,\s*[A-Za-z]\w*)+)\s*(<=|<)\s*([^,<>=≠]+)(,.*)?$/s.exec(cond)
  if (many) return `${many[3].split(',').map((n) => `${many[1].trim()}${many[2]}${n.trim()}${many[4]}${many[5].trim()}`).join(',')}${many[6] ?? ''}`
  const size = continuous ? null : /^\s*(0\s*<\s*)?abs\(\s*([A-Za-z]\w*)\s*\)\s*(<=|<)\s*([^,<>=≠]+)(,.*)?$/s.exec(cond)
  if (size) return `-(${size[4].trim()})${size[3]}${size[2]}${size[3]}${size[4].trim()}${size[1] ? `,${size[2]}≠0` : ''}${size[5] ?? ''}`
  const parity = /^\s*mod\s*\(\s*([A-Za-z]\w*)\s*,2\)=([01])\s*$/.exec(cond)
  if (parity?.[2] === '1') return `${parity[1]}>=1,${cond.trim()}`
  if (parity) throw new LatexError(`${sym} の偶数の添字は、始まりも書いてください（${parity[1]} ≥ 0 か ${parity[1]} ≥ 2）`)
  const list = /^\s*([A-Za-z]\w*)\s*=(.*)$/s.exec(cond)
  const items = list ? topCommas(list[2]).map((s) => s.trim()) : []
  if (!list || items.length < 2 || items.some((s) => s === '' || /[<>=≠∈∉∣]|\bmod\b/.test(s))) return cond
  const v = list[1]
  const at = items.indexOf('…')
  if (at < 0) return `${v}∈⦃${items.join(',')}⦄`
  const first = items.slice(0, at)
  const step = Number(first[1]) - Number(first[0])
  const even = first.length > 1 && first.every((s, k) => /^-?\d+$/.test(s) && Number(s) === Number(first[0]) + k * step) && step > 0
  if (!even || at < items.length - 2) throw new LatexError(`${sym} の添字の並びは、1, 3, 5, … や 1, 2, …, n のように同じ幅で増える形だけです。ほかは条件（n ≥ 1 など）で書いてください`)
  const last = items[at + 1]
  const range = last === undefined ? `${v}>=${first[0]}` : `${first[0]}<=${v}<=${last}`
  return step === 1 ? range : `${range},mod(${v},${step})=${((Number(first[0]) % step) + step) % step}`
}

/** 番号の文字だけの並び `ijk`・`{alpha},{beta}`・`mu nu`・`i_1,i_2`（ギリシャ文字は波括弧を付けて返す。違うものが並ぶときだけ。ほかの形なら null） */
function indexLetters(cond: string): string[] | null {
  const words = cond.trim().split(/[\s,]+/)
  const names = words.flatMap((w) => (/^(?:theta|phi|rho|sigma|tau|mu|nu|psi|pi)(?:_\d+)?$/.test(w) ? [w.replace(/^[a-z]+/, '{$&}')] : (w.match(/\{\w+\}(?:_\d+)?|[A-Za-z](?:_\d+)?|./g) ?? [])))
  return names.length > 0 && names.every((n) => /^(?:\{\w+\}|[A-Za-z]+)(?:_\d+)?$/.test(n)) && new Set(names).size === names.length ? names : null
}

/** 条件の並び `1<=i<=3,1<=j<=3,i≠j` が範囲を決めている、2 つ以上の添字 */
function rangedIndices(cond: string): string[] {
  const names = topCommas(cond).map((p) => /^[^<>=≠]+(?:<=|<)\s*([A-Za-z]\w*)\s*(?:<=|<)[^<>=≠]+$/.exec(p.trim())?.[1]).filter((n): n is string => n !== undefined)
  return names.length > 1 && new Set(names).size === names.length ? names : []
}

/**
 * 最初の条件が文字の連鎖 `0<=i<j`・`i<j<k` で、別の等式の 1 つの辺 `i+j`・`i+j+k` が、その文字を全部使っているときの添字。
 * 等式の無い `1<=i<j<=n` の端の n は、今までどおり外の文字（2026-12-08 の Q4）
 */
function tiedIndices(pieces: string[]): string[] | null {
  const chain = pieces[0].split(/<=|</).map((s) => s.trim())
  if (chain.length < 3 || /[>=≠]/.test(pieces[0].replace(/<=/g, '<')) || chain.some((s) => !/^(?:[a-m]|\d+)$/.test(s))) return null
  const letters = chain.filter((s) => /^[a-m]$/.test(s))
  if (letters.length < 2 || new Set(letters).size !== letters.length) return null
  const sum = (side: string) => {
    const plain = side.replace(/\s/g, '')
    return /^[a-m0-9+*^()]+$/.test(plain) && letters.every((n) => plain.includes(n)) && [...plain].every((c) => !/[a-m]/.test(c) || letters.includes(c))
  }
  return pieces.slice(1).some((p) => /^[^<>=≠]+=[^<>=≠]+$/.test(p) && p.split('=').some(sum)) ? letters : null
}

/** 多項式を動く頭 `\exists q(x)\in\mathbb Q[x]` の q(x) を、q に（後ろの q(x) も。環の文字が同じときだけ） */
function polynomialHead(toks: Token[], from: number): Token[] {
  let at = from
  while (SPACES.has(toks[at] ?? '')) at++
  const call = (k: number) => {
    const own: number[] = []
    for (let j = k + 1; own.length < 3 && j < toks.length; j++) if (!SPACES.has(toks[j]) && toks[j] !== '\\left' && toks[j] !== '\\right') own.push(j)
    return own.length === 3 && toks[own[0]] === '(' && toks[own[2]] === ')' ? { letter: toks[own[1]], end: own[2] + 1 } : null
  }
  const q = toks[at]
  const head = /^[A-Za-z]$/.test(q ?? '') ? call(at) : null
  if (!head || !/^[A-Za-z]$/.test(head.letter)) return toks
  let next = head.end
  while (SPACES.has(toks[next] ?? '')) next++
  const range = toks.slice(next).filter((t) => !SPACES.has(t)).slice(0, 18).join('')
  if (!new RegExp(`^\\\\in\\\\mathbb\\{?(?:[QZRC]\\}?|F\\}?_\\{?[0-9a-z]+\\}?)(?:\\\\left)?\\[${head.letter}(?:\\\\right)?\\]`).test(range)) return toks
  const out = toks.slice(0, at)
  for (let k = at; k < toks.length; k++) {
    out.push(toks[k])
    const c = toks[k] === q ? call(k) : null
    if (c && c.letter === head.letter) k = c.end - 1
  }
  return out
}

/** 複素数の文字の方程式 `z^(3)=8`・`z^(2)+z+1=0`・`{zeta}^(3)=1`（続けて z≠1）が決める添字の文字 */
function rootIndex(cond: string): string | undefined {
  const [first, ...rest] = topCommas(cond).map((s) => s.trim())
  const letter = /^[^<>=≠∈∉∣⊆]*=[^<>=≠∈∉∣⊆]*$/.test(first ?? '') ? /(?<![A-Za-z_{])(?:[zw]|\{(?:zeta|omega|xi)\})(?![A-Za-z_])/.exec(first)?.[0] : undefined
  // 右辺が 0 の多項式 \sum_{x^3-x=0}・\prod_{\alpha^2-3\alpha+1=0} は、x・t・α でも根の全部（\sum_{x^2=4} の x は決めつけない）
  if (letter === undefined && rest.length === 0 && /=\s*0\s*$/.test(first ?? '') && !/[@<>≠∈∉∣⊆]/.test(first)) {
    const own = new Set(first.match(/(?<![A-Za-z_{])(?:[xyt]|\{(?:alpha|beta|gamma|rho)\})(?![A-Za-z_])/g) ?? [])
    const [x] = own
    const side = first.slice(0, first.lastIndexOf('=')).trim()
    // 決めた関数の根 f(α)=0 も（f(x)=0 は [`solvedIndices`]）
    const called = own.size === 1 && /^[A-Za-z]\s*\(\s*#\s*\)$/.test(side.replaceAll(x, '#'))
    return called || (own.size === 1 && side !== x && !/[A-Za-z]\s*\(/.test(side.replaceAll(x, '#'))) ? x : undefined
  }
  // 上の端を書く前の \sum_{z=1} は、方程式でない
  if (letter === undefined || /@/.test(first) || first.split('=').some((side) => side.trim() === letter)) return undefined
  return rest.every((p) => p.startsWith(`${letter}≠`) || p.startsWith(`${letter} ≠`)) ? letter : undefined
}

/** 1 点の逆像 \sum_{x\in g^{-1}(y)}・\sum_{(x,y)\in F^{-1}(3,4)} の括弧の中を、1 点の集合に（∈ の右なので、逆関数の値ではない） */
function fibreIndex(cond: string): string {
  return cond.replace(/(∈\s*(?:[A-Za-z]|\{\w+\})\s*\^\(-1\)\s*)\(((?:[^()]|\((?:[^()]|\([^()]*\))*\))*)\)/g, (all, head: string, own: string) => {
    // \{4\} は、数の式の中では小数部分とも読む
    const inside = /^\s*@fracpart\((.*)\)\s*$/s.exec(own)?.[1] ?? own
    const set = /[⦃∪∩∖ℝℤℕℚ[\]]/.test(inside) || /^\s*[A-Z](?:_\w+)?\s*$/.test(inside)
    return set ? all : `${head}(⦃${topCommas(inside).length > 1 ? `(${inside})` : inside}⦄)`
  })
}

/**
 * 添字の後ろに : で条件を書いた \sum_{x:\,g(x)=y}・\sum_{(x,y):\,F(x,y)=p}・\sum_{d:\,d\mid n}。等式で決まる x・y などは実数、ほかは条件だけを残す
 */
function colonIndex(cond: string): string {
  const m = /^(\([A-Za-z](?:\s*,\s*[A-Za-z])*\)|[A-Za-z])\s*:\s*(?!=)(.+)$/s.exec(cond)
  if (!m) return cond
  const names = m[1].replace(/[()\s]/g, '').split(',')
  const pinned = /=/.test(m[2]) && !/[<>∈∣]|\bmod\b/.test(m[2]) && names.every((n) => /^[p-z]$/.test(n))
  // z・w は複素数の文字: \sum_{z:\,z^3=8} は根の全部
  if (pinned && names.length === 1 && /^[zw]$/.test(names[0])) return m[2]
  return pinned ? `${m[1]}∈${names.map(() => 'ℝ').join('×')},${m[2]}` : m[2]
}

/**
 * 先の条件 `x∈X`・`(x,y)∈S` が添字を決めていて、続く条件 `g(x)=3`・`F(x,y)=(3,4)` のほかの文字が、呼び出した関数の名前だけか
 * （像の 1 点に来る元の上の和 \sum_{x\in X,\,g(x)=y}）
 */
function calledBeside(pieces: string[], at: string, names: string[]): boolean {
  const own = pieces
    .slice(0, pieces.indexOf(at))
    .flatMap((p) => (/^(?:([A-Za-z])|\(([A-Za-z](?:\s*,\s*[A-Za-z])*)\))\s*∈/.exec(p)?.slice(1).find((m) => m !== undefined) ?? '').split(','))
    .map((n) => n.trim())
    .filter((n) => n !== '')
  // e^x の e は、番号でなく定数
  const napier = (n: string) => n === 'e' && !own.includes(n) && /(?<![A-Za-z])e\s*\^/.test(at)
  if (own.length > 0 && names.some(napier)) return names.every((n) => own.includes(n) || napier(n))
  const rest = names.filter((n) => !own.includes(n))
  return own.length > 0 && rest.length > 0 && rest.every((n) => !new RegExp(`(?<![A-Za-z])${n}(?!\\s*(?:'\\s*)*\\()`).test(at))
}

/**
 * 式の値の条件で決まる添字（文書 44）: `a^(2)+b^(2)=n`・`a+b=n,a,b>=0`・`ab<=n,a,b>=1`・`k^(2)<=n`。最初の条件の、文字が 2 つ以上ある辺
 * （無ければ、1 文字の式 k² ≤ n の側）の文字が添字で、反対の辺の文字 n は外の文字。並べた `a,b>=0` は 1 つずつに開く。
 * 範囲が決まるかは計算エンジンが見る。1 文字の等式 x² = 4 は、整数を動くとは限らないので読まない
 */
function solvedIndices(source: string): { names: string[]; cond: string } | null {
  // 1 の n 乗根 zⁿ = 1 の n は、外の文字
  if (/^\s*[A-Za-z]\^\([^=]*\)\s*=\s*1\s*$/.test(source)) return null
  // max(a, b) ≤ n は「a ≤ n かつ b ≤ n」、min(a, b) ≥ n は「a ≥ n かつ b ≥ n」
  const sized: string[] = []
  const cond = topCommas(source)
    .flatMap((p) => {
      const m = /^\s*(max|min)\s*\((.*)\)\s*(<=|<|>=|>)([^<>=≠]+)$/.exec(p)
      const items = m && (m[1] === 'max') === m[3].startsWith('<') ? topCommas(m[2]) : []
      const letters = items.map((a) => /^\s*(?:abs\s*\(\s*([A-Za-z])\s*\)|([A-Za-z]))\s*$/.exec(a))
      if (items.length < 2 || letters.some((l) => l === null)) return [p]
      sized.push(...letters.map((l) => l![1] ?? l![2]))
      const end = m![4].trim()
      return letters.map((l) => (l![1] && m![1] === 'max' ? `-(${end})${m![3]}${l![1]}${m![3]}${end}` : `${l![0].trim()}${m![3]}${end}`))
    })
    .join(',')
  const lettersOf = (s: string): string[] | null => {
    const out: string[] = []
    // 添字の付いた文字・波括弧の名前・束縛のある式は、決めつけない
    if (/[_{}@#]/.test(s)) return null
    // gcd(m, n) = 1 の m・n は、範囲を決めない（どちらが外の文字かも、これだけでは分からない）
    let plain = s.replace(/\babs(?=\s*\()/g, ' ')
    // 括弧の無い sin x・ln x の名前も、文字の積ではない
    plain = plain.replace(/(?<![A-Za-z])(?:a?(?:sin|cos|tan|cot|sec|csc)h?|ln|log|exp|sqrt)(?=\s+[A-Za-z\d])/g, ' ')
    // 内側の括弧から（mod((k)-(1),4) の中の括弧は、印 ‹› にしてから名前ごと消す）
    for (let k = 0; k < 16 && /\([^()]*\)/.test(plain); k++) plain = plain.replace(/[A-Za-z]{2,}\s*\([^()]*\)/g, ' ').replace(/\(([^()]*)\)/g, '‹$1›')
    plain = plain.replace(/[A-Za-z]{2,}\s*‹[^]*$/, ' ')
    for (const m of plain.matchAll(/[A-Za-z]+/g)) {
      for (const c of m[0]) if (!out.includes(c)) out.push(c)
    }
    return out
  }
  // 途中に書いた 1<=a,b<=4 も、1<=a<=4,1<=b<=4 に（先頭のものは [`indexConditions`]）
  const each = cond.replace(/([^,<>=≠]+)(<=|<)\s*([A-Za-z](?:\s*,\s*[A-Za-z])+)\s*(<=|<)([^,<>=≠]+)/g, (_, a, p, names, q, b) => names.split(',').map((n: string) => `${a}${p}${n.trim()}${q}${b}`).join(','))
  const ranged = (p: string) => /^[^<>=≠]+(?:<=|<)\s*([A-Za-z])\s*(?:<=|<)[^<>=≠]+$/.exec(p.trim())?.[1]
  const pieces = topCommas(each).map((s) => s.trim())
  const listed = rangedIndices(each)
  if (listed.length > 0) return { names: listed, cond: each }
  // 0<=i<j,i+j=6・i<j<k,i+j+k=9: 連鎖の端の文字 j も、別の等式で動く添字と一緒に決まるなら添字
  const tied = tiedIndices(pieces)
  if (tied !== null) return { names: tied, cond: each }
  // 範囲が先に書いてあれば、その文字が添字（1≤m≤n, gcd(m,n)=1 の n は外の文字）
  if (ranged(pieces[0]) !== undefined) return null
  // 名前を並べた条件 a,b>=0（a だけの片と b>=0）を 1 つずつに
  const open: string[] = []
  let waiting: string[] = []
  for (const p of pieces) {
    if (/^[A-Za-z]$/.test(p)) {
      waiting.push(p)
      continue
    }
    const tail = /^[A-Za-z]\s*((?:<=|>=|<|>|≠|∈).*)$/s.exec(p)?.[1]
    if (waiting.length > 0 && tail === undefined) return null
    open.push(...waiting.map((n) => `${n}${tail}`), p)
    waiting = []
  }
  if (waiting.length > 0) return null
  if (sized.length > 1) return { names: [...new Set(sized)], cond: open.join(',') }
  // i<j,i,j∈S: ∈ で範囲を書いた文字が添字
  const members = open.map((p) => /^([A-Za-z])\s*∈/.exec(p)?.[1]).filter((n): n is string => n !== undefined)
  if (members.length > 1 && members.length === new Set(members).size && open.length > members.length) return { names: members, cond: open.join(',') }
  for (const p of open) {
    if (/[∈∉∣⊆⊂⊊∧∨≠]/.test(p) || !/[<>=]/.test(p)) continue
    const sides = p.split(/<=|>=|<|>|=/).map((s) => s.trim())
    const letters = sides.map(lettersOf)
    if (letters.some((l) => l === null)) return null
    const rich = letters.filter((l) => l!.length > 1)
    // 1 文字の式は k² ≤ n・2k ≤ n の形だけ
    const lone = sides.length === 2 && /^[^=>]*<=?[^=>]*$/.test(p) && letters[0]!.length === 1 && /\^\(|^\d+\s*[A-Za-z]/.test(sides[0]) ? letters[0]! : null
    const names = rich.length === 1 ? rich[0]! : rich.length === 0 ? lone : null
    if (names && calledBeside(open, p, names)) return null
    if (!names || (names.length === 1 && /^[xyzt]$/.test(names[0])) || letters.some((l) => l !== names && l!.some((n) => names.includes(n)))) continue
    return { names, cond: open.join(',') }
  }
  const only = open.map(ranged).filter((n): n is string => n !== undefined)
  return only.length === 1 ? { names: only, cond: open.join(',') } : null
}

/**
 * Σ・Π・⋃・⋂ の下付きの、素数と `\substack` の書き方（文書 19 の EL14・D22）を、今の条件の書き方に写したトークン。
 * 構造を写すだけで、意味（`\prod_p` の p を素数と読む慣習など）は計算エンジンが決める。当てはまる所が無ければ null（今のまま）
 * - `\substack{A\\B}` → `A, B`（行は「かつ」。\lim の下の \substack と同じ読み）
 * - `k\text{ 奇数}`・`k\text{ odd}` → `\operatorname{mod}(k,2)=1`
 * - `d|12`（1 本の縦線）→ `d\mid12`。`|k|\le3` の 2 本は絶対値
 * - `p\ \text{素数}`・`p\text{ prime}`・`p\in\mathbb{P}`（`\mathbb P`）→ `\operatorname{isprime}(p)=1`（`\mathbb{P}` を素数の集合と読むのはここだけ）
 */
function indexConditionTokens(raw: Token[]): Token[] | null {
  let toks = raw
  let changed = false
  if (toks[0] === '\\substack' && toks[1] === '{' && toks.at(-1) === '}') {
    toks = toks.slice(2, -1).map((t) => (t === '\\\\' ? ',' : t))
    changed = true
  } else if (toks.includes('\\\\') && !toks.includes('\\begin')) {
    // \substack を書かずに改行だけした \sum_{k=1\\k\ne2} も、同じ「かつ」
    toks = toks.map((t) => (t === '\\\\' ? ',' : t))
    changed = true
  }
  const bar = (t: Token) => t === '|' || t === '\\vert'
  if (toks.some(bar)) {
    const parts = splitTop(toks, (t) => t === ',')
    if (parts.some((p) => p.filter(bar).length === 1)) {
      toks = parts.flatMap((p, k) => [...(k > 0 ? [','] : []), ...(p.filter(bar).length === 1 ? p.map((t) => (bar(t) ? '\\mid' : t)) : p)])
      changed = true
    }
  }
  const isprime = (v: Token): Token[] => ['\\operatorname', '{', ...'isprime'.split(''), '}', '(', v, ')', '=', '1']
  const out: Token[] = []
  for (let k = 0; k < toks.length; k++) {
    const t = toks[k]
    // 条件の並びの先頭（カンマの後）の、添字の文字 1 つ
    const head = out.filter((u) => !isSpaceTok(u) && u.trim() !== '').at(-1)
    if (/^[A-Za-z]$/.test(t) && (head === undefined || head === ',')) {
      let j = k + 1
      while (isSpaceTok(toks[j]) || toks[j]?.trim() === '') j++
      if (['\\text', '\\textrm', '\\mathrm'].includes(toks[j]) && toks[j + 1] === '{') {
        const end = toks.indexOf('}', j + 2)
        const word = end < 0 ? '' : toks.slice(j + 2, end).filter((c) => !isSpaceTok(c) && c.trim() !== '').join('').toLowerCase()
        if (PRIME_WORDS.has(word)) {
          out.push(...isprime(t))
          k = end
          changed = true
          continue
        }
        const rest = PARITY_WORDS.get(word)
        if (rest !== undefined) {
          out.push('\\operatorname', '{', 'm', 'o', 'd', '}', '(', t, ',', '2', ')', '=', rest)
          k = end
          changed = true
          continue
        }
      }
      if (toks[j] === '\\in' && toks[j + 1] === '\\mathbb') {
        const m = j + 1
        const last = toks[m + 1] === 'P' ? m + 1 : toks[m + 1] === '{' && toks[m + 2] === 'P' && toks[m + 3] === '}' ? m + 3 : -1
        if (last > 0) {
          out.push(...isprime(t))
          k = last
          changed = true
          continue
        }
      }
    }
    out.push(t)
  }
  return changed ? out : null
}

function limitsAt(toks: Token[], i: number): { sub: Token[] | null; sup: Token[] | null; k: number } {
  const group = (k: number): [Token[], number] => {
    if (toks[k] !== '{') return [toks[k] === undefined ? [] : [toks[k]], k + 1]
    let depth = 1
    let j = k + 1
    for (; j < toks.length && depth > 0; j++) {
      if (toks[j] === '{') depth++
      else if (toks[j] === '}') depth--
    }
    return [toks.slice(k + 1, j - 1), j]
  }
  let k = i + 1
  let sub: Token[] | null = null
  let sup: Token[] | null = null
  while (LIMIT_SCRIPTS.has(toks[k])) {
    const t = toks[k++]
    if (t === '_') [sub, k] = group(k)
    else if (t === '^') [sup, k] = group(k)
  }
  return { sub, sup, k }
}

/** 下付きだけで範囲を決められる記号（上の枠を空のままにしてよい） */
const UNDER_RANGE_OPERATORS = new Set(['\\sum', '\\prod', '\\coprod', '\\bigsqcup', '\\bigcup', '\\bigcap', '\\bigvee', '\\bigwedge', '\\bigoplus'])
/** 範囲を表す記号（区間・波括弧の前半と、比べる記号・所属・集合の演算） */
const UNDER_RANGE_TOKENS = new Set(['\\in', '<', '>', '\\lt', '\\gt', '\\le', '\\leq', '\\leqslant', '\\ge', '\\geq', '\\geqslant', '\\ne', '\\neq', '\\mid', '\\{', '\\lbrace', '\\mathbb',
  '\\cup', '\\cap', '\\setminus', '\\partial', '\\subset', '\\subseteq', '\\substack'])

/** 書いていない枠か（空白と、空の `\placeholder{}` だけ） */
const isBlankScript = (ts: Token[]) => ts.every((t) => SPACES.has(t) || t === '\\placeholder' || t === '{' || t === '}')

/** 下付きの中身が、上の端が無くても決まる範囲（集合・条件・範囲の名前）か。数や `n=1` は、上の端が要る */
function isWholeRange(sub: Token[], integral: boolean): boolean {
  const body = sub.filter((t) => !SPACES.has(t))
  if (body.some((t) => UNDER_RANGE_TOKENS.has(t))) return true
  if (!integral) return false
  if (body.some((t) => t === '=')) return !/^[A-Za-z]$|^\\[a-z]+$/.test(body[0]) || body[1] !== '='
  const name = regionNameOf(body)
  if (name !== null) return /^[A-Z]/.test(name) || /^\\(?:gamma|Gamma|Omega|Sigma|Lambda)/.test(name)
  // 区間 [0,1]・(0,∞)
  const inner = body.filter((t) => t !== '\\left' && t !== '\\right')
  return /^[[(]$/.test(inner[0] ?? '') && /^[\])]$/.test(inner.at(-1) ?? '') && inner.includes(',')
}

/** 下に 2 行の条件を書ける、最大・最小の記号 */
const EXTREMES = new Set(['\\max', '\\min', '\\sup', '\\inf'])

/**
 * 積分・和の記号の下付き・上付きを、1 つの書き方にそろえる（2026-12-24 の利用者の頼み。範囲は下付きだけでも決められる）
 * - 範囲を下に書いて、上の枠が空のまま（`\int_{D}^{}`・`\int_{0\le x\le1}^{\placeholder{}}`・`\sum_{k\in A}^{}`）→ 上付きを除く。
 *   数や `n=1` だけの下付きは、上の端の書き忘れなので、そのまま（誤りになる）
 * - 変数の名前つきの端 `\int_{x=0}^{1}`・`\int_{x=0}^{x=1}` → `\int_{0}^{1}`（積分する変数と同じ名前のときだけ）
 * - 積分の下の 2 行の条件 `\iint_{\substack{A\\B}}` → `A, B`（Σ の下と同じ読み。`\max`・`\min`・`\sup`・`\inf` の下も）
 */
function rangeScripts(toks: Token[]): Token[] {
  if (!toks.some((t) => INTEGRALS.has(t) || UNDER_RANGE_OPERATORS.has(t) || EXTREMES.has(t))) return toks
  // 右から直すと、入れ子の内側の積分が先に決まる
  let out = toks
  for (let i = toks.length - 1; i >= 0; i--) {
    const integral = INTEGRALS.has(out[i])
    const extreme = EXTREMES.has(out[i])
    if (!integral && !extreme && !UNDER_RANGE_OPERATORS.has(out[i])) continue
    const { sub, sup, k } = limitsAt(out, i)
    if (sub === null) continue
    let lower = sub
    let upper = sup
    if ((integral || extreme) && lower[0] === '\\substack' && lower[1] === '{' && lower.at(-1) === '}') lower = lower.slice(2, -1).map((t) => (t === '\\\\' ? ',' : t))
    if (upper !== null && isBlankScript(upper) && !isBlankScript(lower) && isWholeRange(lower, integral)) upper = null
    if (integral && upper !== null && /^[A-Za-z]$|^\\[a-z]+$/.test(lower[0] ?? '') && lower[1] === '=' && lower.length > 2) {
      let vars: string[] = []
      try {
        vars = integrandSpan(out, k, 1).vars
      } catch {
        // 打ちかけの式。変数がまだ無い
      }
      const v = lower[0]
      if (vars.includes(v) || vars.includes(v.slice(1))) {
        lower = lower.slice(2)
        if (upper[0] === v && upper[1] === '=') upper = upper.slice(2)
      }
    }
    if (lower === sub && upper === sup) continue
    out = [...out.slice(0, i + 1), '_', '{', ...lower, '}', ...(upper === null ? [] : ['^', '{', ...upper, '}']), ...out.slice(k)]
  }
  return out
}

/**
 * 極限だけの行（\lim_{n\to\infty} b_n）の、lim の後の式（LaTeX。#125: 極限の判定の見出しに、書いた式を出す）。
 * 極限の行でなければ null。行全体を括弧で囲んだ形（\left(\lim … \right)）は、外の括弧を除く
 */
export function limitBody(latex: string): string | null {
  const toks = rawTokenize(latex)
  let k = 0
  while (toks[k] === '(' || toks[k] === '\\left') k++
  const opened = toks.slice(0, k).filter((t) => t === '(').length
  if (toks[k] !== '\\lim') return null
  let body = toks.slice(limitsAt(toks, k).k)
  for (let n = 0; n < opened && body.at(-1) === ')'; n++) body = body.slice(0, body.at(-2) === '\\right' ? -2 : -1)
  return body.length > 0 ? joinToks(body) : null
}

/**
 * 1 行に Σ^∞・広義積分だけを書いた行（文書 2 の X3）の、部分和 S_n・F(R) の LaTeX。上の端（∞）か、R にした端を `variable` にする
 * （`\sum_{k=1}^{\infty}\frac1k` → `\sum_{k=1}^{N}\frac1k`、`\int_0^1\frac{dx}{x}`（下の端を R に）→ `\int_{R}^{1}\frac{dx}{x}`）。
 * `moving`: 積分で R にした端（−1 下・1 上）。`split`: 両方の端が広義の積分を分けた点（もう一方の端をこの数にする）。書けなければ null
 */
export function partialLatex(latex: string, series: boolean, moving: number, split: string | undefined, variable: string): string | null {
  const toks = rawTokenize(latex)
  let k = 0
  while (toks[k] === '(' || toks[k] === '\\left') k++
  const opened = toks.slice(0, k).filter((t) => t === '(').length
  // ∞ までの積（部分積 P_n。文書 19 の EL15）も級数の側
  if (series ? toks[k] !== '\\sum' && toks[k] !== '\\prod' : toks[k] !== '\\int') return null
  const { sub, sup, k: after } = limitsAt(toks, k)
  if (!sub || !sup) return null
  let body = toks.slice(after)
  for (let n = 0; n < opened && body.at(-1) === ')'; n++) body = body.slice(0, body.at(-2) === '\\right' ? -2 : -1)
  if (body.length === 0) return null
  const head = toks[k]
  const group = (ts: Token[]) => `{${joinToks(ts)}}`
  if (series) return `${head}_${group(sub)}^{${variable}}${joinToks(body)}`
  const other = split === undefined ? null : `{${split}}`
  const lower = moving < 0 ? `{${variable}}` : (other ?? group(sub))
  const upper = moving > 0 ? `{${variable}}` : (other ?? group(sup))
  return `${head}_${lower}^${upper}${joinToks(body)}`
}

const LIMIT_ARROWS = new Map([
  ['\\to', 0], ['\\rightarrow', 0], ['\\longrightarrow', 0], ['→', 0],
  ['\\uparrow', -1], ['↑', -1], ['\\downarrow', 1], ['↓', 1],
  // 斜めの矢印 x ↘ 0（上から＝右から）・x ↗ 0（左から）は ↓・↑ と同じ（文書 21 の RD7）
  ['\\searrow', 1], ['↘', 1], ['\\nearrow', -1], ['↗', -1],
])

/** 極限の変数の名前（1 文字か添字つき・ギリシャ文字・{名前}） */
const LIMIT_VARIABLE = /^(?:[A-Za-z][0-9]*|theta|phi|rho|sigma|tau|mu|nu|\{[A-Za-z]\w*\})$/

/**
 * 多変数の極限の下付き（文書 2 の X0。D8）: `(x,y)\to(a,b)`（3 変数まで。\left( \right) でもよい）なら変数と近づく先の成分。
 * 1 変数の形なら null（[`limitApproach`] が読む）。`x\to a, y\to b` は「(x, y) → (a, b) の形で」の誤り
 */
function multiLimitApproach(sub: Token[] | null, sup: Token[] | null): { variables: string[]; targets: string[]; condition?: string } | null {
  let conditions = sub ?? []
  if (conditions[0] === '\\substack' && conditions[1] === '{' && conditions.at(-1) === '}') conditions = conditions.slice(2, -1)
  const groups = splitTop(conditions, (t) => t === ',' || t === ';' || t === '\\\\')
  // x → a, y → b（矢印が 2 つ以上）
  if (groups.filter((g) => splitTop(g, (t) => LIMIT_ARROWS.has(t)).length === 2).length >= 2) {
    throw new LatexError('多変数の極限は (x, y) → (a, b) の形で書いてください')
  }
  // 除く所の条件 (u,v) → (a,a), u ≠ v
  if (groups.length === 2 && groups[1].some((t) => t === '\\ne' || t === '\\neq')) {
    const whole = multiLimitApproach(groups[0], sup)
    return whole && { ...whole, condition: setText(groups[1]).trim() }
  }
  const listed = listedLimitApproach(groups, sup)
  if (listed) return listed
  const parts = splitTop(groups[0], (t) => LIMIT_ARROWS.has(t))
  if (groups.length !== 1 || parts.length !== 2) return null
  const left = splitTop(stripParens(parts[0]), (t) => t === ',')
  if (left.length < 2 || stripParens(parts[0]).length === parts[0].length) return null
  const right = splitTop(stripParens(parts[1]), (t) => t === ',')
  if (sup !== null || LIMIT_ARROWS.get(conditions[parts[0].length]) !== 0) throw new LatexError('多変数の極限には、片側の向き（⁺・⁻）は付けられません')
  const variables = left.map((v) => new Converter(v).run().trim())
  // 左の成分に式がある (x+y, x-y) → (2, 0) は、→ の左が式の極限（文書 2 の X5。D12）。変数は計算エンジンが決める
  const names = variables.every((v) => LIMIT_VARIABLE.test(v))
  if (variables.some((v) => v === '')) throw new LatexError('多変数の極限の → の左の成分を書いてください')
  if (variables.length > 3) throw new LatexError('多変数の極限は、変数 2 つか 3 つで書いてください')
  if (names && new Set(variables).size !== variables.length) throw new LatexError('多変数の極限の変数が重なっています')
  if (right.length !== variables.length || stripParens(parts[1]).length === parts[1].length) {
    throw new LatexError(`多変数の極限の変数の数（${variables.length}）と、近づく先の成分の数を合わせてください（(x, y) → (0, 0) の形）`)
  }
  const targets = right.map((t) => new Converter(t).run().trim())
  if (targets.some((t) => t === '')) throw new LatexError('多変数の極限の近づく先を書いてください')
  return { variables, targets }
}

/**
 * 名前を並べた多変数の極限 `x,y\to0`・`x,y\to(1,2)`（2026-12-08 の Q5。文書 2 の D8 を改めた）: 組の極限 (x, y) → (0, 0)・(1, 2) と同じ。
 * 近づく先が組でなければ、どの名前も同じ値に近づける。最後のかたまりだけに矢印があり、その前が名前だけのときに限る
 * （`k\to\infty, k\in\mathbb N`・`x\to2, 2<x` は 1 変数の条件のまま）。当てはまらなければ null
 */
function listedLimitApproach(groups: Token[][], sup: Token[] | null): { variables: string[]; targets: string[] } | null {
  if (groups.length < 2) return null
  const bare = groups.map((g) => g.filter((t) => !SPACES.has(t)))
  const last = bare[bare.length - 1]
  const parts = splitTop(last, (t) => LIMIT_ARROWS.has(t))
  if (parts.length !== 2 || parts[0].length === 0) return null
  const heads = [...bare.slice(0, -1), parts[0]]
  if (heads.some((h) => h.length === 0 || h.some((t) => LIMIT_ARROWS.has(t) || RELATIONS.has(t) || t === '\\in'))) return null
  const variables = heads.map((h) => new Converter(h).run().trim())
  if (!variables.every((v) => LIMIT_VARIABLE.test(v))) return null
  if (variables.length > 3) throw new LatexError('多変数の極限は、変数 2 つか 3 つで書いてください')
  if (new Set(variables).size !== variables.length) throw new LatexError('多変数の極限の変数が重なっています')
  const arrow = last.find((t) => LIMIT_ARROWS.has(t)) ?? ''
  const oneSided = sup !== null || LIMIT_ARROWS.get(arrow) !== 0 || /\^\(\s*[+\-−]\s*\)$/.test(new Converter(parts[1]).run().trim())
  if (oneSided) throw new LatexError('多変数の極限には、片側の向き（⁺・⁻）は付けられません')
  const inner = stripParens(parts[1])
  const comps = splitTop(inner, (t) => t === ',')
  let targets: string[]
  if (comps.length > 1 && inner.length !== parts[1].length) {
    if (comps.length !== variables.length) {
      throw new LatexError(`多変数の極限の変数の数（${variables.length}）と、近づく先の成分の数を合わせてください（(x, y) → (0, 0) の形）`)
    }
    targets = comps.map((t) => new Converter(t).run().trim())
  } else {
    const target = new Converter(parts[1]).run().trim()
    targets = variables.map(() => target)
  }
  if (targets.some((t) => t === '')) throw new LatexError('多変数の極限の近づく先を書いてください')
  return { variables, targets }
}

function limitApproach(sub: Token[] | null, sup: Token[] | null, conditioned = false) {
  let conditions = sub ?? []
  if (conditions[0] === '\\substack' && conditions[1] === '{' && conditions.at(-1) === '}') {
    conditions = conditions.slice(2, -1)
  }
  const [head, domain, ...extra] = splitTop(conditions, (t) => t === ',' || t === ';' || t === '\\\\')
  // 矢印を略した \lim_n・\lim_{n}（文字 1 つだけ）は n → ∞（文書 21 の RD7）
  const bare = (head ?? []).filter((t) => !SPACES.has(t))
  if (!domain && sup === null && bare.length === 1 && /^[A-Za-z]$/.test(bare[0])) return { variable: bare[0], target: '∞', side: 0, sequence: false, condition: '' }
  const parts = splitTop(head, (t) => LIMIT_ARROWS.has(t))
  const invalid = () => new LatexError('lim の下に x → a の形で変数と近づく先を書いてください')
  if (extra.length > 0 || parts.length !== 2) throw invalid()
  const variable = new Converter(parts[0]).run()
  const approach = new Converter(parts[1]).run()
  const suffix = /(?:\^\(\s*([+\-−])\s*\)|([+\-−])\s*0?)$/.exec(approach)
  const mark = suffix?.index ? suffix : null
  // 日本式の片側極限 x → +0・x → −0（2026-12-08 の Q9）: 0 に右から・左から（x → a + 0 の a = 0 の場合）
  const zero = /^([+\-−])\s*0$/.exec((mark ? approach.slice(0, mark.index) : approach).trim())
  const target = zero ? '0' : (mark ? approach.slice(0, mark.index) : approach).trim()
  if (!variable.trim() || !target) throw invalid()
  const sign = (s: string) => s === '+' ? 1 : s === '-' || s === '−' ? -1 : 0
  const markedSide = sup === null ? 0 : sign(new Converter(sup).run())
  if (sup !== null && !markedSide) throw invalid()
  const arrow = LIMIT_ARROWS.get(head[parts[0].length]) ?? 0
  const domainText = domain ? new Converter(domain).run().replace(/\s/g, '') : ''
  const sequence = domainText === variable + '∈ℕ'
  let restrictedSide = 0
  let condition = ''
  if (domain && !sequence) {
    // x>a と a<x は同じ側。極限点と異なる境界は方向の指定として読まない。
    const relation = /^(.*?)([<>])([^<>]+)$/.exec(domainText)
    const boundary = target.replace(/\s/g, '')
    const isPoint = (s: string) => s === boundary || '(' + s + ')' === boundary || s === '(' + boundary + ')'
    if (relation && relation[1] === variable && isPoint(relation[3])) restrictedSide = relation[2] === '>' ? 1 : -1
    if (relation && relation[3] === variable && isPoint(relation[1])) restrictedSide = relation[2] === '<' ? 1 : -1
    // 近づき方の条件 h ∈ E・x ≠ a
    if (!restrictedSide && conditioned && /^[^∈≠]+[∈≠][^∈≠]+$/.test(domainText)) condition = setText(domain).trim()
    if (!restrictedSide && !condition) throw new LatexError('片側極限は x → a, x > a または x → a, x < a の形で書いてください')
  }
  const sides = [arrow, sign(mark?.[1] ?? mark?.[2] ?? ''), sign(zero?.[1] ?? ''), markedSide, restrictedSide].filter(Boolean)
  if ((sequence && sides.length > 0) || sides.some((side) => side !== sides[0])) throw new LatexError('極限の近づく向きが一致していません')
  return { variable: variable.trim(), target, side: sides[0] ?? 0, sequence, condition }
}

// ---- 意味を付けた記号（文書 21 の RD14。D19〜D23）----

/** 集合の包含の命令（∀・∃ の後なら誤り、有限集合の波括弧の左右） */
const SUBSET_COMMANDS = new Set([
  '\\subset', '\\subseteq', '\\subseteqq', '\\subsetneq', '\\subsetneqq', '\\varsubsetneq', '\\varsubsetneqq', '\\supset', '\\supseteq',
  '\\supseteqq', '\\supsetneq', '\\supsetneqq', '\\varsupsetneq', '\\nsubset', '\\nsubseteq', '\\nsupset', '\\nsupseteq',
])
/** 名前 1 つの添字 `A_n`・`a_{n}` の、1 文字の添字（初めのもの。無ければ null） */
function firstIndex(toks: Token[]): string | null {
  const t = toks.filter((t) => !SPACES.has(t))
  for (let k = 1; k < t.length; k++) {
    if (['=', '\\in', '\\subset', '\\subseteq', '<', '>', '\\le', '\\ge'].includes(t[k])) return null
    if (t[k] !== '_' || !/^(?:[A-Za-z]|\\[A-Za-z]+|\})$/.test(t[k - 1])) continue
    const own = t[k + 1] === '{' && t[k + 3] === '}' ? t[k + 2] : t[k + 1]
    return own !== undefined && /^[a-z]$/.test(own) ? own : null
  }
  return null
}

/** \not の後の関係 → 否定の命令 */
const NEGATED: Record<string, string> = {
  '\\subset': '\\nsubset', '\\subseteq': '\\nsubseteq', '\\supset': '\\nsupset', '\\supseteq': '\\nsupseteq', '\\in': '\\notin', '=': '\\ne',
  '\\mid': '\\nmid', '\\parallel': '\\nparallel',
}

/**
 * 意味を付けた記号の書き換え（文書 21 の RD14）: `\not\subset` → `\nsubset`（`\not\in`・`\not=` も）、
 * `\overline{\lim}`・`\varlimsup` → `\limsup`、`\underline{\lim}`・`\varliminf` → `\liminf`（線の下に範囲まで入れた `\overline{\lim_{n\to\infty}}` も）、
 * 黒板太字の 1 `\mathbb{1}`・`\mathbb 1`（指示関数）→ `\mathbf{1}`（RD3 の `\mathbf 1_S` と同じ文）
 */
function symbolNotations(toks: Token[]): Token[] {
  if (!toks.some((t) => t === '\\not' || t === '\\overline' || t === '\\underline' || t === '\\varlimsup' || t === '\\varliminf' || t === '\\mathbb')) return toks
  const out: Token[] = []
  for (let k = 0; k < toks.length; k++) {
    const t = toks[k]
    if (t === '\\not' && NEGATED[toks[k + 1]]) {
      out.push(NEGATED[toks[++k]])
      continue
    }
    if ((t === '\\overline' || t === '\\underline') && toks[k + 1] === '{' && toks[k + 2] === '\\lim' && toks[k + 3] === '}') {
      out.push(t === '\\overline' ? '\\limsup' : '\\liminf')
      k += 3
      continue
    }
    if ((t === '\\overline' || t === '\\underline') && toks[k + 1] === '{' && toks[k + 2] === '\\lim' && (toks[k + 3] === '_' || toks[k + 3] === '\\limits')) {
      // 線の下に、\lim とその下付きだけがあるとき
      const sub = toks[k + 3] === '\\limits' ? k + 4 : k + 3
      const end = closingBrace(toks, k + 1)
      if (toks[sub] === '_' && toks[sub + 1] === '{' && end > 0 && closingBrace(toks, sub + 1) === end - 1) {
        out.push(t === '\\overline' ? '\\limsup' : '\\liminf', ...toks.slice(k + 3, end))
        k = end
        continue
      }
    }
    if (t === '\\varlimsup' || t === '\\varliminf') {
      out.push(t === '\\varlimsup' ? '\\limsup' : '\\liminf')
      continue
    }
    if (t === '\\mathbb' && toks[k + 1] === '{' && toks[k + 2] === '1' && toks[k + 3] === '}') {
      out.push('\\mathbf', '{', '1', '}')
      k += 3
      continue
    }
    if (t === '\\mathbb' && toks[k + 1] === '1') {
      out.push('\\mathbf', '{', '1', '}')
      k += 1
      continue
    }
    out.push(t)
  }
  return out
}

/** 指示関数の添字の条件に使う関係（これが深さ 0 にあれば、添字は集合でなく条件 `\mathbf 1_{x>0}`） */
const INDICATOR_RELATIONS = new Set([
  '<', '>', '=', '\\lt', '\\gt', '\\le', '\\leq', '\\leqq', '\\leqslant', '\\ge', '\\geq', '\\geqq', '\\geqslant', '\\ne', '\\neq', '\\in', '\\notin',
])
/** 隣にあれば、角括弧が文のかっこになる記号 */
const LOGIC_NEIGHBORS = new Set(['\\land', '\\lor', '\\wedge', '\\vee', '\\lnot', '\\neg', '\\Rightarrow', '\\implies', '\\Leftarrow', '\\iff', '\\Leftrightarrow', '\\to', '\\oplus', '\\Longrightarrow', '\\Longleftrightarrow'])

/** 行列の成分の式の文。成分の全体の [j=i+1] は、計算エンジンの @matrixof が「成り立てば 1」と読む（今までの文のまま） */
function entryText(toks: Token[]): string {
  const bare = toks.filter((t) => !SPACES.has(t) && !isSpaceTok(t))
  const span = bracketSpan(bare, 0, ['[', '\\lbrack'])
  const whole = span !== null && span.next === bare.length && iversonCondition(span.inner) !== null
  return whole ? `[${new Converter(span.inner).run().trim()}]` : new Converter(toks).run().trim()
}

/** アイバーソンの括弧 [φ] の中身から、場合分けの条件（字句）。条件 1 つでなければ null */
function iversonCondition(inner: Token[]): Token[] | null {
  const top = topLevel(inner)
  const outside = inner.filter((_, k) => top[k])
  if (inner.length === 0 || outside.some((t) => [',', ';', '&', '\\\\', '\\Rightarrow', '\\implies', '\\iff', '\\Leftrightarrow', '\\to', '\\mapsto', '\\sim'].includes(t) || QUANTIFIERS.has(t) || ELLIPSIS.has(t))) return null
  // k は 3 の倍数
  const word = inner.findIndex((t) => t === '\\text')
  if (word > 0 && inner[word + 1] === '{') {
    const close = closeBraceAt(inner, word + 1)
    const [first, tail] = [inner.slice(word + 2, close).filter((t) => !/^\s$/.test(t)).join(''), inner.slice(close + 1)]
    const k = inner.slice(0, word)
    const parity = PARITY_WORDS.get(first)
    if (parity !== undefined && tail.length === 0) return [...'mod', '(', ...k, ',', '2', ')', '=', parity]
    const second = tail.findIndex((t) => t === '\\text')
    if (first === 'は' && second > 0 && /^(?:の)?倍数$/.test(tail.slice(second + 2, -1).filter((t) => !/^\s$/.test(t)).join(''))) return [...tail.slice(0, second), '\\mid', ...k]
    return null
  }
  const relation = (ts: Token[]): boolean => ts.some((t) => INDICATOR_RELATIONS.has(t) || t === '\\equiv')
  if (relation(outside)) return inner
  // かっこの中の条件を ∧・∨・¬ でつないだもの
  if (outside.some((t) => ['\\land', '\\lor', '\\wedge', '\\vee', '\\lnot', '\\neg'].includes(t))) return relation(inner) ? inner : null
  // 割り切る 3 \mid k・3 | k（行列・ベクトルの [A \mid b] ではない）
  const bars = inner.flatMap((t, k) => (top[k] && (t === '\\mid' || t === '|') ? [k] : []))
  if (bars.length !== 1 || bars[0] === 0 || bars[0] === inner.length - 1) return null
  if (inner.some((t) => /^[A-Z]$/.test(t) || ['\\begin', '\\mathbf', '\\boldsymbol', '\\vec', '\\bm'].includes(t))) return null
  return [...inner.slice(0, bars[0]), '\\mid', ...inner.slice(bars[0] + 1)]
}

/** 定義の左辺の後ろに来る記号（`\mathbf{1}_{[a,b]}(x) = …`・`:=`） */
const DEFINE_SIGNS = new Set(['=', ':', '\\coloneqq', '\\coloneq', '\\colonequals', '\\triangleq', '\\eqdef', '\\equiv'])

/**
 * 指示関数の入った畳み込み $(\mathbf1_{[0,1]}*\mathbf1_{[0,1]})(x)$・$(\mathbf1_{[0,1]}*f)(x)$ を、定義の積分
 * $\int_{-\infty}^{\infty}\mathbf1_{[0,1]}(\tau)\,\mathbf1_{[0,1]}(x-\tau)\,d\tau$ の字句に（名前の付いた関数どうしは計算エンジンの ⊛）
 */
function indicatorConvolutions(toks: Token[]): Token[] {
  /** `k` からの、引数の無い関数（指示関数か、1 文字の名前）の終わり。無ければ -1 */
  const func = (k: number): number => {
    if (/^[a-z]$/.test(toks[k] ?? '')) return k + 1
    if (toks[k] !== '\\mathbf' && toks[k] !== '\\boldsymbol') return -1
    const at = toks[k + 1] === '{' && toks[k + 2] === '1' && toks[k + 3] === '}' ? k + 4 : toks[k + 1] === '1' ? k + 2 : -1
    if (at < 0 || toks[at] !== '_') return -1
    return toks[at + 1] === '{' ? closeBraceAt(toks, at + 1) + 1 : at + 2
  }
  const skip = (k: number) => {
    while (SPACES.has(toks[k] ?? '') || isSpaceTok(toks[k])) k++
    return k
  }
  const out: Token[] = []
  for (let k = 0; k < toks.length; k++) {
    const pair = bracketSpan(toks, k, ['('])
    const args = pair ? bracketSpan(toks, skip(pair.next), ['(']) : null
    const from = skip(toks[k] === '\\left' ? k + 2 : k + 1)
    const mid = pair && args ? func(from) : -1
    const sign = mid > 0 ? skip(mid) : -1
    if (!pair || !args || sign < 0 || !['*', '\\ast'].includes(toks[sign])) {
      out.push(toks[k])
      continue
    }
    const second = skip(sign + 1)
    const end = func(second)
    const closing = end > 0 ? toks[skip(end)] : ''
    const both = [toks.slice(from, mid), toks.slice(second, end)]
    if ((closing !== ')' && closing !== '\\right') || !both.some((f) => f.length > 1) || args.inner.includes(',') || args.inner.includes('\\tau')) {
      out.push(toks[k])
      continue
    }
    out.push('\\int', '_', '{', '-', '\\infty', '}', '^', '{', '\\infty', '}', ...both[0], '(', '\\tau', ')', ...both[1], '(', ...args.inner, '-', '\\tau', ')', 'd', '\\tau')
    k = args.next - 1
  }
  return out
}

/**
 * 指示関数の値（文書 23 の ST1・D8）: 引数のある `\mathbf{1}_S(x)`（`\mathbb{1}` は symbolNotations が、`\bm{1}` は rawTokenize が同じ形にする）を、
 * 場合分け「S に入れば 1、それ以外 0」`\gpindicator\left(\begin{cases}1&条件\\0\end{cases}\right)` にする
 * （`\gpindicator` は計算エンジンの `@indicator`。値はそのままで、読み方の行を出す）。S は
 * - 区間の直書き `[a, b)`・`\left(0,\frac1n\right)` → `a \le x < b`（端が ±∞ ならその側は無し）。直積 `[a,b) \times [c,d)` は引数ごと（215）
 * - 条件 `x > 0`・`\{X \le t\}`（引数なし）→ その条件
 * - ほか（集合の名前 `A`・集合の式）→ `x \in A`（引数が 2 つ・3 つなら `(x, y) \in A`）
 * 引数の無い `\mathbf 1_A`（`\int \mathbf 1_A\,d\mu` の中）と、行の頭の定義の左辺 `\mathbf{1}_{[a,b]}(x) = …`（308）は今のまま名前（RD3 の `{one_S}`）
 */
function indicatorValues(source: Token[]): Token[] {
  if (!source.some((t) => t === '\\mathbf' || t === '\\boldsymbol')) return source
  const toks = indicatorConvolutions(source)
  const skip = (k: number) => {
    while (SPACES.has(toks[k] ?? '') || isSpaceTok(toks[k])) k++
    return k
  }
  const out: Token[] = []
  for (let k = 0; k < toks.length; k++) {
    const t = toks[k]
    if (t !== '\\mathbf' && t !== '\\boldsymbol') {
      out.push(t)
      continue
    }
    // 太字の 1 と添字
    let j = toks[k + 1] === '{' && toks[k + 2] === '1' && toks[k + 3] === '}' ? k + 4 : toks[k + 1] === '1' ? k + 2 : -1
    if (j < 0 || toks[j] !== '_') {
      out.push(t)
      continue
    }
    let sub: Token[]
    if (toks[j + 1] === '{') {
      const close = closeBraceAt(toks, j + 1)
      sub = toks.slice(j + 2, close)
      j = close + 1
    } else {
      sub = toks.slice(j + 1, j + 2)
      j += 2
    }
    const p = skip(j)
    const paren = bracketSpan(toks, p, ['('])
    const args = paren ? splitTop(paren.inner, (x) => x === ',').filter((a) => a.some((x) => !SPACES.has(x))) : []
    const next = paren ? paren.next : j
    // 行の頭の定義の左辺（308）は名前のまま
    const lead = toks.slice(0, k).every((x) => SPACES.has(x) || isSpaceTok(x))
    const cond = lead && paren && DEFINE_SIGNS.has(toks[skip(next)] ?? '') ? null : indicatorCondition(indicatorValues(sub), args.map(indicatorValues))
    if (cond === null) {
      out.push(t)
      continue
    }
    out.push('\\gpindicator', '\\left', '(', '\\begin', '{', ...'cases', '}', '1', '&', ...cond, '\\\\', '0', '\\end', '{', ...'cases', '}', '\\right', ')')
    k = (cond.length > 0 && args.length === 0 ? j : next) - 1
  }
  return out
}

/**
 * 積分の中身にある、引数の無い指示関数 `\mathbf 1_{\mathbb Q}`・`\mathbf 1_{[0,1]}`（添字が数の集合か区間）に引数 x を付けて、値の場合分けにした字句。
 * ほかに文字があれば（`f\mathbf 1_A` など）、または付ける所が無ければ null（集合の名前 `\mathbf 1_A` は計算エンジンが読む）
 */
function pointedIndicators(toks: Token[]): Token[] | null {
  const out: Token[] = []
  let found = false
  for (let k = 0; k < toks.length; k++) {
    if (toks[k] !== '\\mathbf' && toks[k] !== '\\boldsymbol') {
      if (/^(?:[A-Za-z]|\\[A-Za-z]{2,})$/.test(toks[k]) && !SPACES.has(toks[k]) && !isSpaceTok(toks[k]) && toks[k] !== '\\cdot') return null
      out.push(toks[k])
      continue
    }
    const at = toks[k + 1] === '{' && toks[k + 2] === '1' && toks[k + 3] === '}' ? k + 4 : toks[k + 1] === '1' ? k + 2 : -1
    if (at < 0 || toks[at] !== '_') return null
    const end = toks[at + 1] === '{' ? closeBraceAt(toks, at + 1) + 1 : at + 2
    const sub = toks.slice(at + 1, end).filter((t) => t !== '{' && t !== '}' && !SPACES.has(t))
    if (sub[0] !== '\\mathbb' && sub[0] !== '[' && sub[0] !== '(') return null
    let next = end
    while (SPACES.has(toks[next] ?? '')) next++
    if (toks[next] === '(') return null
    out.push(...toks.slice(k, end), '(', 'x', ')')
    found = true
    k = end - 1
  }
  return found ? indicatorValues(out) : null
}

/** 指示関数の添字 `sub` と引数 `args` から、場合分けの条件（LaTeX の字句）。値にしない形なら null */
function indicatorCondition(sub: Token[], args: Token[][]): Token[] | null {
  const bare = sub.filter((x) => !SPACES.has(x) && !isSpaceTok(x))
  if (bare.length === 0) return null
  const top = topLevel(bare)
  // 有限集合の直書き \{0\}・\{1,2\} の引数つき \mathbf 1_{\{0\}}(x) は、1 変数なら x = 0（・x = 1 ∨ x = 2）、ほかは集合への所属（#381）
  const list = args.length > 0 && !bare.includes('\\mid') ? braceSpan(bare, 0) : null
  if (list && list.next === bare.length && list.inner.length > 0 && !topLevel(list.inner).some((at, i) => at && INDICATOR_RELATIONS.has(list.inner[i]))) {
    if (args.length === 1) return splitTop(list.inner, (x) => x === ',').flatMap((v, i) => [...(i > 0 ? ['\\lor'] : []), ...args[0], '=', ...v])
    return ['\\left', '(', ...args.flatMap((a, i) => (i > 0 ? [',', ...a] : a)), '\\right', ')', '\\in', ...bare]
  }
  // 条件の添字（引数なし）。外側の波括弧 \{x > 0\} は外す
  if (bare.some((x, i) => top[i] && INDICATOR_RELATIONS.has(x)) || (braceSpan(bare, 0)?.next === bare.length && !bare.includes('\\mid'))) {
    // 引数つき 𝟏_{x²+w²≤1}(x, w): 引数が条件の文字の並びなら、条件のまま（条件だけでは、ほかの引数の入れ方が決まらない）
    if (args.length > 0 && !args.every((a) => a.length === 1 && /^[a-z]$/.test(a[0]) && bare.includes(a[0]))) return null
    const brace = braceSpan(bare, 0)
    return brace && brace.next === bare.length ? brace.inner : bare
  }
  if (args.length === 0) return null
  // 区間の直書き（直積なら引数ごと）
  const parts = splitTop(bare, (x) => x === '\\times')
  const intervals = parts.map(intervalBounds)
  if (intervals.every((v) => v !== null)) {
    if (intervals.length !== args.length) return null
    const out: Token[] = []
    intervals.forEach((v, i) => {
      if (i > 0) out.push('\\land')
      if (v!.lo) out.push(...v!.lo, v!.loOpen ? '<' : '\\le')
      out.push(...args[i])
      if (v!.hi) out.push(v!.hiOpen ? '<' : '\\le', ...v!.hi)
      if (!v!.lo && !v!.hi) out.push('=', ...args[i])
    })
    return out
  }
  // 集合の名前・集合の式への所属
  const point = args.length === 1 && args[0].length === 1 ? args[0] : ['\\left', '(', ...args.flatMap((a, i) => (i > 0 ? [',', ...a] : a)), '\\right', ')']
  return [...point, '\\in', ...bare]
}

/** 区間の直書き `[a, b)`・`\left(a,b\right]` の端（±∞ の端は null）と開閉。区間でなければ null */
function intervalBounds(toks: Token[]): { lo: Token[] | null; hi: Token[] | null; loOpen: boolean; hiOpen: boolean } | null {
  const q = toks.filter((x) => !SPACES.has(x) && !isSpaceTok(x))
  const span = bracketSpan(q, 0, ['[', '(', '\\lbrack'])
  if (!span || span.next !== q.length) return null
  const ends = splitTop(span.inner, (x) => x === ',')
  if (ends.length !== 2 || ends.some((e) => e.length === 0)) return null
  const infinite = (e: Token[]) => e.length <= 2 && e[e.length - 1] === '\\infty' && (e.length === 1 || e[0] === '-' || e[0] === '+')
  const open = q[q[0] === '\\left' ? 1 : 0] === '('
  const close = q[q.length - 1]
  return { lo: infinite(ends[0]) ? null : ends[0], hi: infinite(ends[1]) ? null : ends[1], loOpen: open, hiOpen: close === ')' }
}

/** 極限で確かめる主張の記号（行の深さ 0 にあるもの） */
const CLAIM_ARROWS = new Set(['\\sim', '\\rightrightarrows', '\\to'])
const CLAIM_IFF = new Set(['\\iff', '\\Leftrightarrow', '\\Longleftrightarrow'])
/** 一様収束の印 (\text{unif.}) の中身 */
const UNIFORM_WORDS = new Set(['unif', 'unif.', 'uniformly', 'uniform', '一様'])

/** 深さ 0 の位置（括弧・波括弧・\left \right の外）の印の列 */
function topLevel(toks: Token[]): boolean[] {
  let depth = 0
  return toks.map((t) => {
    if (t === '{' || t === '(' || t === '[' || t === '\\left' || t === '\\{' || t === '\\lbrack') depth++
    else if (t === '}' || t === ')' || t === ']' || t === '\\right' || t === '\\}' || t === '\\rbrack') depth--
    return depth === 0 && !['}', ')', ']', '\\}', '\\rbrack'].includes(t)
  })
}

/**
 * 極限で確かめる主張の行（文書 21 の RD14・D23）。行の後ろの、空白の後の括弧の注釈 `(x \to a)`・`(x \in [a, b])`・`(\text{unif.})` を外し、
 * 深さ 0 の `\sim`・`\rightrightarrows`・`\to` で左右に分ける:
 * - `f \sim g \quad (x \to a)` → `@asymp(x,a,(f),(g))`（向きつきは `@asymp(x,a,1,(f),(g))`）。注釈の無い `\sim` は今の関係（null）
 * - `f_n \rightrightarrows f`・`f_n \to f \; (\text{unif.})` → `@unif((f_n),(f))`（範囲があれば `@unif((f_n),(f),x,a,b)`）
 * - `a_n \to a`（左に n がある。\lim の外）→ `@tends((a_n),(a))`
 *
 * `\iff` で 2 つを結んだ行は ` ⇔ ` でつなぐ。写像の矢印の行（`\colon`・`\mapsto`・`:`）と、当てはまらない行は null
 */
function limitClaimRow(latex: string): string | null {
  if (!/\\(?:sim|rightrightarrows|to)(?![A-Za-z])/.test(latex) || /\\(?:colon|mapsto)(?![A-Za-z])|:/.test(latex)) return null
  const toks = arithmeticSymbols(tokenize(latex))
  const top = topLevel(toks)
  const parts: Token[][] = [[]]
  toks.forEach((t, k) => {
    if (top[k] && CLAIM_IFF.has(t)) parts.push([])
    else parts[parts.length - 1].push(t)
  })
  if (parts.length > 2) return null
  const claims = parts.map(limitClaimOf)
  if (claims.some((c) => c === null)) return null
  return claims.join(' ⇔ ')
}

/**
 * 点での極限の主張 `f(x)\to L\ (x\to a)`・`f(x)\to L\ \text{as}\ x\to a` → `\lim_{x\to a}\left(f(x)\right)=L`。
 * 数列の `a_n\to L\ (n\to\infty)` は [`limitClaimOf`] のまま。当てはまらなければ null
 */
function pointLimitRow(latex: string): string | null {
  if ((latex.match(/\\(?:to|rightarrow)(?![A-Za-z])/g) ?? []).length !== 2 || /\\(?:colon|mapsto|lim|iff|Leftrightarrow|sum|prod|int)(?![A-Za-z])|:/.test(latex)) return null
  const gap = String.raw`(?:\\[,;:! ]|\\quad|\\qquad|~|\s|,)*`
  const to = String.raw`\\(?:to|rightarrow)(?![A-Za-z])`
  const one = String.raw`((?:\\left\s*)?\([a-z](?:_\w)?(?:,\s*[a-z](?:_\w)?)+(?:\\right\s*)?\)|[a-z](?:_\w)?|\\[a-z]+)`
  const near = String.raw`\s*${one}\s*${to}\s*((?:(?!\\to|\\rightarrow).)+?)\s*`
  const m =
    new RegExp(`^(.+?)${to}(.+?)${gap}(?:\\\\left\\s*)?\\(${near}(?:\\\\right\\s*)?\\)\\s*$`, 's').exec(latex) ??
    new RegExp(`^(.+?)${to}(.+?)${gap}\\\\text\\s*\\{\\s*as\\s*\\}${gap}${near}$`, 's').exec(latex)
  if (!m) return null
  const [left, right, variable, target] = [m[1], m[2], m[3], m[4]].map((t) => t.trim())
  const letters = variable.replace(/\\left|\\right|[()\s]/g, '').split(',')
  if (right === '' || /[=<>]|\\(?:leq?|geq?|in|sim)(?![A-Za-z])/.test(left + right) || !balanced(left) || !balanced(right) || !balanced(target)) return null
  if (letters.includes('n') && target === '\\infty' || letters.some((v) => !tokenize(left).includes(v[0] === '\\' ? v : v[0]))) return null
  return `\\lim_{${variable}\\to ${target}}\\left(${left}\\right)=${right}`
}

/** 丸括弧・波括弧の数が合っているか */
function balanced(text: string): boolean {
  let depth = 0
  for (const c of text) {
    if ('({'.includes(c)) depth++
    else if (')}'.includes(c) && --depth < 0) return false
  }
  return depth === 0
}

/** 主張の後ろの範囲の不等号 */
const RANGE_SIGNS = new Set(['<', '>', '\\lt', '\\gt', '\\le', '\\ge', '\\leq', '\\geq', '\\leqq', '\\geqq', '\\leqslant', '\\geqslant'])

/** 主張 1 つ（[`limitClaimRow`]）。当てはまらなければ null */
function limitClaimOf(part: Token[]): string | null {
  let body = part.slice()
  const trim = () => {
    while (body.length > 0 && (SPACES.has(body[0]) || body[0] === '~')) body.shift()
    while (body.length > 0 && (SPACES.has(body[body.length - 1]) || body[body.length - 1] === '~')) body.pop()
  }
  trim()
  let approach: { variable: string; target: string; side: number } | null = null
  let range = ''
  // 不等式で書いた範囲 (0 < x \le 1)
  let between = ''
  let uniform = false
  // 後ろの注釈の括弧を外す（空白の後の ( … ) だけ）
  for (;;) {
    trim()
    let end = body.length - 1
    if (body[end] !== ')') break
    const close = body[end - 1] === '\\right' ? end - 1 : end
    let depth = 0
    let open = -1
    for (let k = end; k >= 0; k--) {
      // 半開区間 [0,1) は、両端の種類が違う
      if (body[k] === ')' || body[k] === ']') depth++
      else if (body[k] === '(' || body[k] === '[') {
        depth--
        if (depth === 0) {
          open = k
          break
        }
      }
    }
    if (open <= 0) break
    const start = body[open - 1] === '\\left' ? open - 1 : open
    if (start <= 0 || !(SPACES.has(body[start - 1]) || body[start - 1] === '~')) break
    const inner = body.slice(open + 1, close).filter((t) => !SPACES.has(t))
    const words = inner.filter((t) => /^[A-Za-z.一様]+$/.test(t) && !['\\text', '\\mathrm', '\\textrm'].includes(t)).join('')
    const innerTop = topLevel(inner)
    if (inner.some((t, k) => innerTop[k] && LIMIT_ARROWS.has(t))) {
      const a = limitApproach(inner, null)
      approach = { variable: a.variable, target: a.target, side: a.side }
    } else if (inner.some((t, k) => innerTop[k] && t === '\\in')) {
      const at = inner.indexOf('\\in')
      const x = new Converter(inner.slice(0, at)).run().replace(/\s+/g, '')
      if (!/^[A-Za-z]$/.test(x)) return null
      const set = inner.slice(at + 1).filter((t) => t !== '\\left' && t !== '\\right')
      if (['\\mathbb R', '\\mathbb { R }', '\\R'].includes(set.join(' '))) range = `,${x},-∞,∞`
      else {
        // 両端の括弧の種類が違ってよい [0,1)・[0,\infty)
        if (!['[', '(', '\\lbrack'].includes(set[0]) || ![']', ')', '\\rbrack'].includes(set.at(-1) ?? '')) return null
        const ends = splitTop(set.slice(1, -1), (t) => t === ',').map((e) => new Converter(e).run().trim())
        if (ends.length !== 2) return null
        // 開いた有限の端は、不等式の範囲と同じ道で残す（計算エンジンの文の形は「f_n は 0<=x<1 で g に一様収束する」）
        const [loOpen, hiOpen] = [set[0] === '(' && !ends[0].includes('∞'), set.at(-1) === ')' && !ends[1].includes('∞')]
        if (loOpen !== hiOpen && !ends.some((e) => e.includes('∞'))) between = `${ends[0]}${loOpen ? '<' : '<='}${x}${hiOpen ? '<' : '<='}${ends[1]}`
        else range = `,${x},${ends.join(',')}`
      }
    } else if (!between && inner.some((t, k) => innerTop[k] && RANGE_SIGNS.has(t)) && !inner.includes('=')) {
      between = new Converter(inner).run()
    } else if (inner.some((t) => t === '\\text' || t === '\\mathrm' || t === '\\textrm') && UNIFORM_WORDS.has(words)) {
      uniform = true
    } else break
    end = start - 1
    body = body.slice(0, end + 1)
  }
  trim()
  const top = topLevel(body)
  // 添字の \sim（同値類 [x]_\sim）は関係ではない
  const arrows = body.map((t, k) => (top[k] && CLAIM_ARROWS.has(t) && body[k - 1] !== '_' && body[k - 1] !== '^' ? k : -1)).filter((k) => k >= 0)
  if (arrows.length !== 1) return null
  const at = arrows[0]
  const op = body[at]
  const left = body.slice(0, at)
  const right = body.slice(at + 1)
  if (left.length === 0 || right.length === 0) return null
  if (op === '\\sim' && (!approach || range || between || uniform)) return null
  if (op === '\\to' && !uniform && !left.includes('n')) return null
  const l = new Converter(left).run()
  const r = new Converter(right).run()
  if (op === '\\sim' && approach) {
    return `@asymp(${approach.variable},${approach.target}${approach.side ? ',' + approach.side : ''},(${l}),(${r}))`
  }
  // ⇉・→ の注釈の (n → ∞) は、書かなくても同じ
  if (approach && !(approach.variable === 'n' && approach.target === '∞')) return null
  // 端の開閉が残るように、言葉の文「f_n は 0 < x ≤ 1 で g に一様収束する」と同じ形で渡す
  if (between) return range ? null : `${l} は ${between} で ${r} に${op === '\\rightrightarrows' || uniform ? '一様' : '各点'}収束する`
  if (op === '\\rightrightarrows' || uniform) return `@unif((${l}),(${r})${range})`
  return `@tends((${l}),(${r})${range})`
}

/** 収束の種類の文字 → 計算エンジンの名前 */
const CONVERGENCES: Record<string, string> = { P: 'P', p: 'P', Pr: 'P', d: 'd', D: 'd', L: 'd', law: 'd', 'a.s.': 'as', 'a.s': 'as', as: 'as', 'a.e.': 'as' }

/**
 * 乱数の収束の行（文書 36 の RG9）: `L_n\xrightarrow{P}c`・`\xrightarrow{d}N(0,1)`・`\overset{\mathrm{a.s.}}{\longrightarrow}`
 * → `@converges(P,(L_n),(c))`。後ろの `(n\to\infty)` は書いても書かなくてもよい。矢印の上の文字が違えば null
 */
function convergenceRow(latex: string): string | null {
  if (!/\\(?:xrightarrow|overset|stackrel)(?![A-Za-z])/.test(latex)) return null
  const row = latex.replace(/(?:\\[,;:! ]|\\quad|\\qquad|\s|,)*(?:\\left)?\(\s*n\s*\\(?:to|rightarrow)\s*\\infty\s*(?:\\right)?\)\s*$/, '')
  const over = String.raw`\{((?:[^{}]|\{[^{}]*\})*)\}`
  const arrow = String.raw`(?:\\(?:long)?rightarrow|\\to|\\longrightarrow)(?![A-Za-z])`
  const m = new RegExp(String.raw`^(.+?)(?:\\xrightarrow(?:\[[^\]]*\])?\s*${over}|\\(?:overset|stackrel)\s*${over}\s*(?:\{\s*${arrow}\s*\}|${arrow}))(.+)$`, 's').exec(row)
  if (!m) return null
  const mode = CONVERGENCES[(m[2] ?? m[3]).replace(/\\(?:mathrm|text|textrm|mathbb|mathcal|operatorname|rm)(?![A-Za-z])|[{}\s]|\\[,;:! ]/g, '')]
  if (mode === undefined) return null
  const text = (part: string) => new Converter(tokenize(part)).run()
  return `@converges(${mode},(${text(m[1])}),(${text(m[4])}))`
}

/** 漸近の記号の字体 `\mathcal O`・`\mathrm{O}` */
const LANDAU_FONTS = new Set(['\\mathcal', '\\mathrm', '\\mathscr', '\\mathit'])

/**
 * 漸近の主張の行（文書 36 の RG3）。後ろの向き `(x \to a)`・`, x \to a`・`\text{as } x \to a` を外して頭に付ける:
 * - `f=h+O(g)\ (x\to a)`・`f=o(g)`・`f=\Theta(g)`・`f\in O(g)` → `@toward(x,a)f=h+O(g)`（片側は `@toward(x,a,1)`）
 * - `f\ll g` → `@ll((f),(g))`（向きがあれば頭に `@toward(…)`）
 * - `f\sim g,\ x\to a` → `@asymp(…)`（空白と括弧の形は [`limitClaimRow`] が先に読む）
 *
 * 向きの無い `f=O(g)` は、ふつうに直した文のまま（計算エンジンが、n だけなら n → ∞ と読み、ほかは案内を出す）。当てはまらない行は null
 */
function landauRow(latex: string): string | null {
  if (!/\\ll(?![A-Za-z])|\\to(?![A-Za-z])|\\rightarrow|→|\\in(?![A-Za-z])|\\mathcal|\\mathrm|\\mathscr/.test(latex) || /\\(?:colon|mapsto|lim|forall|exists)(?![A-Za-z])|:/.test(latex)) return null
  // Σ・∫ のある行は、漸近の記号か ∼・≪ のあるものだけ（文書 36 の RG9。Σ の下の端の矢印などは、今までの読みのまま）
  if (/\\(?:int|sum)(?![A-Za-z])/.test(latex) && !/(?<![A-Za-z\\])[Oo]\s*\}?\s*(?:\\left\s*)?\(|\\(?:Theta|sim|ll)(?![A-Za-z])/.test(latex)) return null
  let body = arithmeticSymbols(tokenize(latex))
  const trim = () => {
    const blank = (t: Token | undefined) => t !== undefined && (SPACES.has(t) || t === '~')
    while (blank(body[0])) body.shift()
    while (blank(body[body.length - 1])) body.pop()
  }
  trim()
  const arrowIn = (inner: Token[]) => {
    const top = topLevel(inner)
    return inner.some((t, k) => top[k] && LIMIT_ARROWS.has(t))
  }
  let approach: ReturnType<typeof limitApproach> | null = null
  const end = body.length - 1
  if (body[end] === ')') {
    let depth = 0
    let open = end
    for (; open >= 0; open--) {
      if (body[open] === ')') depth++
      else if (body[open] === '(' && --depth === 0) break
    }
    const sized = body[end - 1] === '\\right'
    const inner = body.slice(open + 1, sized ? end - 1 : end).filter((t) => !SPACES.has(t))
    if (open > 0 && arrowIn(inner)) {
      approach = limitApproach(inner, null)
      body = body.slice(0, sized ? open - 1 : open)
    }
  } else {
    // 括弧の無い向き: 最後のカンマか \text{as}・大きい空白の後
    const top = topLevel(body)
    let from = -1
    body.forEach((t, k) => {
      if (top[k] && (t === ',' || t === '\\quad' || t === '\\qquad' || t === '\\text')) from = k
    })
    if (from > 0 && arrowIn(body.slice(from))) {
      let at = from + 1
      if (body[from] === '\\text') at = body[at] === '{' ? closingBrace(body, at) + 1 : at + 1
      const inner = body.slice(at).filter((t) => !SPACES.has(t))
      if (body[from] === '\\text' && body[from - 1] === ',') from--
      approach = limitApproach(inner, null)
      body = body.slice(0, from)
    }
  }
  while (body[body.length - 1] === ',' || SPACES.has(body[body.length - 1] ?? '')) body.pop()
  // 字体の付いた O・o は、ただの文字に
  let styled = false
  for (let k = 0; k < body.length; k++) {
    if (!LANDAU_FONTS.has(body[k])) continue
    const close = body[k + 1] === '{' ? closingBrace(body, k + 1) : k + 1
    const inner = body.slice(body[k + 1] === '{' ? k + 2 : k + 1, body[k + 1] === '{' ? close : close + 1)
    if (inner.length === 1 && (inner[0] === 'O' || inner[0] === 'o')) {
      body.splice(k, close - k + 1, inner[0])
      styled = true
    }
  }
  const isMark = (k: number) => (body[k] === 'O' || body[k] === 'o' || body[k] === '\\Theta') && (body[k + 1] === '(' || (body[k + 1] === '\\left' && body[k + 2] === '(')) && body[k - 1] !== '_'
  const top = topLevel(body)
  const at = (names: string[]) => body.map((t, k) => (top[k] && names.includes(t) ? k : -1)).filter((k) => k >= 0)
  const side = approach?.side ? `,${approach.side}` : ''
  const toward = approach ? `@toward(${approach.variable},${approach.target}${side})` : ''
  const [relation, ...more] = at(['=', '\\in', '\\ll', '\\sim'])
  if (relation === undefined || more.length > 0 || relation === 0 || relation === body.length - 1) return null
  const [l, r] = [body.slice(0, relation), body.slice(relation + 1)]
  const text = (toks: Token[]) => new Converter(toks).run()
  if (body[relation] === '\\ll') return `${toward}@ll((${text(l)}),(${text(r)}))`
  if (body[relation] === '\\sim') return approach ? `@asymp(${approach.variable},${approach.target}${side},(${text(l)}),(${text(r)}))` : null
  if (!body.some((_, k) => k > relation && top[k] && isMark(k))) return null
  // 向きが無くてよいのは、変数が n だけの式 n!=\mathcal O(n^n) だけ（\mathcal O(X) は開集合の族。様相の行）
  const others = body.some((t) => t === '\\mathbb' || (/^[A-Za-z]$/.test(t) && !['n', 'e', 'O', 'o'].includes(t)))
  if (!approach && (!styled || body[relation] !== '=' || others)) return null
  return `${toward}${text(l)}=${text(r)}`
}

// ---- 極限・評価・定義の記法（文書 21 の RD7）----

/** 片側の値の束縛変数の候補（括弧の中と関数の名前に無い最初のもの） */
const ONE_SIDED_VARS = ['t', 's', 'u', 'h', 'v', 'w']
const SIGNS = new Set(['+', '-', '−'])

/** 点での値の下付き `x=a, y=b` → `x,a,y,b`（@at の引数） */
function pointPairs(sub: Token[]): string {
  return splitTop(sub, (t) => t === ',').map((p) => {
    const eq = p.indexOf('=')
    if (eq <= 0 || eq === p.length - 1) throw new LatexError('点での値は、式|_{x = a, y = b} の形で書いてください')
    return `${new Converter(p.slice(0, eq)).run().trim()},${new Converter(p.slice(eq + 1)).run()}`
  }).join(',')
}

/**
 * 成分で決めた行列の、2 つの番号の範囲: `1\le i,j\le n`・`1\le i\le m,\ 1\le j\le n`・`i,j=1`（と上の `n`）→ `i,1,n;j,1,n`（@matrixof の引数）。
 * 当てはまらなければ null。番号は座標の文字（x・y・z・w・t・u・v）でない小文字だけ
 */
function entryRanges(sub: Token[], sup: Token[] | null): string | null {
  const text = (toks: Token[]) => {
    try {
      return new Converter(toks).run().replace(/\s+/g, '')
    } catch {
      return ''
    }
  }
  const range = text(sub)
  const letter = '([a-hj-su-z]|i)'
  const upper = sup?.length ? text(sup) : ''
  const done = (parts: [string, string, string][]) =>
    parts.length === 2 && parts[0][0] !== parts[1][0] && parts.every(([v, lo, hi]) => !/^[xyzwtuv]$/.test(v) && lo && hi) ? parts.map((p) => p.join(',')).join(';') : null
  // i,j=1 と、上の n
  const from = new RegExp(`^${letter},${letter}=([^,=]+)$`).exec(range)
  if (from) return upper ? done([[from[1], from[3], upper], [from[2], from[3], upper]]) : null
  if (upper) return null
  const lower = (lo: string, rel: string) => (rel === '<' ? `${lo}+1` : lo)
  const higher = (hi: string, rel: string) => (rel === '<' ? `${hi}-1` : hi)
  const both = new RegExp(`^([^,<>=]+)(<=|<)${letter},${letter}(<=|<)([^,<>=]+)$`).exec(range)
  if (both) return done([both[3], both[4]].map((v) => [v, lower(both[1], both[2]), higher(both[6], both[5])]))
  const sides = range.split(',').map((p) => new RegExp(`^([^<>=]+)(<=|<)${letter}(<=|<)([^<>=]+)$`).exec(p))
  if (sides.length !== 2 || sides.some((s) => !s)) return null
  return done(sides.map((s) => [s![3], lower(s![1], s![2]), higher(s![5], s![4])]))
}

/**
 * 大きさだけを添えた行列 $(a_{ij})_{2\times3}$ の、2 つの番号の範囲 → `i,1,2;j,1,3`。番号は、中身の `_{ij}` の 2 文字か、中身にある i と j。
 * 当てはまらなければ null
 */
function sizedRanges(inner: Token[], sub: Token[]): string | null {
  const flat = sub.filter((t) => !SPACES.has(t)).join('')
  const size = /^(\d+|[a-z])\\times(\d+|[a-z])$/.exec(flat)
  if (!size) return null
  const body = inner.filter((t) => !SPACES.has(t)).join('')
  const pair = /_\{([a-z]),?([a-z])\}/.exec(body)
  const plain = body.replace(/\\[A-Za-z]+/g, ' ')
  const [i, j] = pair ? [pair[1], pair[2]] : ['i', 'j']
  if (i === j || /[xyzwtuv]/.test(i + j) || !plain.includes(i) || !plain.includes(j)) return null
  return `${i},1,${size[1]};${j},1,${size[2]}`
}

/**
 * 番号で並べた組の、番号の範囲: `i=1`（と上の `n-1`）・`1\le i\le n`・`i=1,\ldots,n` → `i,1,n-1`（@tupleof の引数）。
 * 当てはまらない・終わりの無いものは null。番号の文字は [`entryRanges`] と同じ
 */
function tupleRange(sub: Token[], sup: Token[] | null): string | null {
  const text = (toks: Token[]) => {
    try {
      return new Converter(toks).run().replace(/\s+/g, '')
    } catch {
      return ''
    }
  }
  const range = text(sub)
  const upper = sup?.length ? text(sup) : ''
  const done = (v: string, lo: string, hi: string) => (/^[a-hj-su-z]$|^i$/.test(v) && !/^[xyzwtuv]$/.test(v) && lo && hi && !/∞/.test(lo + hi) ? `${v},${lo},${hi}` : null)
  const from = /^([a-z])=([^,=<>]+)$/.exec(range)
  if (from) return upper ? done(from[1], from[2], upper) : null
  if (upper) return null
  // i=1,…,n・i=1,2,…,n（計算エンジンの文では i=[1,…,n]）
  const listed = /^([a-z])=\[?([^,=<>[\]]+)(?:,([^,=<>[\]]+))?,…,([^,=<>[\]]+)\]?$/.exec(range)
  if (listed) return listed[3] === undefined || Number(listed[3]) === Number(listed[2]) + 1 ? done(listed[1], listed[2], listed[4]) : null
  const both = /^([^,<>=]+)(<=|<)([a-z])(<=|<)([^,<>=]+)$/.exec(range)
  return both && done(both[3], both[2] === '<' ? `${both[1]}+1` : both[1], both[4] === '<' ? `${both[5]}-1` : both[5])
}

/** 評価 [F]_a^b・F|_{x=a}^{x=b} → ` @evaldiff(F,a,b[,x]) `（端は値か x=a の形） */
function evaluationText(body: string, sub: Token[], sup: Token[]): string {
  const bound = (tokens: Token[]) => {
    const parts = splitTop(tokens, (token) => token === '=').map((part) => new Converter(part).run())
    if (parts.length > 2 || parts.some((part) => !part)) throw new LatexError('評価の端点は値か x=a の形で書いてください')
    return { value: parts.at(-1)!, variable: parts.length === 2 ? parts[0] : undefined }
  }
  const lo = bound(sub)
  const hi = bound(sup)
  if (lo.variable && hi.variable && lo.variable !== hi.variable) {
    throw new LatexError('評価の下端と上端には同じ変数を指定してください')
  }
  const variable = lo.variable ?? hi.variable
  return ` @evaldiff(${[body, lo.value, hi.value, variable].filter((arg) => arg !== undefined).join(',')}) `
}

/**
 * 片側の値の略記の、括弧の中身 `a+0`・`a-0`・`a+`・`a-`・`a^+`・`a^{-}`・`+0`・`-0` なら、lim の下の近づく先の字句（中身そのまま）。
 * 当てはまらなければ null。中身の深さ 0 にカンマがあれば（引数が 2 つ以上）null
 */
function oneSidedTarget(inner: Token[]): Token[] | null {
  const ts = inner.filter((t) => !SPACES.has(t))
  if (splitTop(ts, (t) => t === ',').length > 1) return null
  const n = ts.length
  // ±0 だけ（0 に右・左から）
  if (n === 2 && SIGNS.has(ts[0]) && ts[1] === '0') return ts
  let head = -1
  if (n >= 3 && ts[n - 2] === '^' && SIGNS.has(ts[n - 1])) head = n - 2
  else if (n >= 5 && ts[n - 4] === '^' && ts[n - 3] === '{' && SIGNS.has(ts[n - 2]) && ts[n - 1] === '}') head = n - 4
  else if (n >= 3 && SIGNS.has(ts[n - 2]) && ts[n - 1] === '0') head = n - 2
  else if (n >= 2 && SIGNS.has(ts[n - 1])) head = n - 1
  if (head <= 0) return null
  // 前が演算子・関係・開き括弧なら、片側の印ではない（a\cdot+0 など）
  const before = ts[head - 1]
  if (SIGNS.has(before) || before === '^' || before === '_' || before === '(' || before === '{' || before === '=' || before === ',' || before === '\\cdot' || before === '\\times') return null
  return ts
}

/**
 * 極限・評価・定義の記法を、今読める字句にそろえる（文書 21 の RD7。字句の段で置き換えるので、文字で打った形と同じ道に乗る）:
 * - 片側の値 `f(a+0)`・`f(a-0)`・`f(a+)`・`f(a-)`・`f(a^+)`・`f(a^-)`・`f(+0)` → `\left(\lim_{t\to a+0} f(t)\right)`（今の `@lim` の向きの約束のまま。
 *   関数の名前は文字 1 つ（e・i・d を除く）で、添字・累乗の後ろでないときだけ。t は中身と名前に無い文字）
 * - 重積分の `d(x,y)`・`d(x,y,z)` → `dx\,dy(\,dz)`（直前の積分が ∬・∭ で、文字の数が合うときか、範囲の名前で書いた ∫_D のとき）。
 *   範囲の名前で書いた積分（上の端が無い）の `d\mu` → `dA`（面積要素。∭ なら dV）
 * - 定義の記号 `\stackrel{\mathrm{def}}{=}`・`\overset{def}{=}`・`\stackrel{\triangle}{=}`・`:=`・`≔`・`≜` → `=`
 */
function limitEvalNotations(toks: Token[]): Token[] {
  const out: Token[] = []
  /** 直前の積分記号の位置（out の中） */
  let lastIntegral = -1
  for (let k = 0; k < toks.length; k++) {
    const t = toks[k]
    if (INTEGRALS.has(t)) lastIntegral = out.length
    // 定義の記号
    if ((t === '\\stackrel' || t === '\\overset') && toks[k + 1] === '{') {
      const topEnd = closingBrace(toks, k + 1)
      const top = topEnd > 0 ? toks.slice(k + 2, topEnd).filter((x) => !['{', '}', '\\mathrm', '\\text', '\\rm', '\\textrm', '\\operatorname', '\\scriptscriptstyle', '\\scriptstyle'].includes(x) && !SPACES.has(x)).join('') : ''
      const bottom = topEnd > 0 ? (toks[topEnd + 1] === '{' && toks[topEnd + 2] === '=' && toks[topEnd + 3] === '}' ? topEnd + 4 : toks[topEnd + 1] === '=' ? topEnd + 2 : -1) : -1
      if ((top === 'def' || top === '\\triangle' || top === '\\vartriangle') && bottom > 0) {
        out.push('=')
        k = bottom - 1
        continue
      }
    }
    if ((t === ':' && toks[k + 1] === '=') || t === '≔' || t === '≜') {
      out.push('=')
      if (t === ':') k++
      continue
    }
    // 微分記号 d（\mathrm{d} も）
    const dLen = t === 'd' || t === '\\differentialD' ? 1 : t === '\\mathrm' && toks[k + 1] === '{' && toks[k + 2] === 'd' && toks[k + 3] === '}' ? 4 : 0
    if (dLen > 0 && lastIntegral >= 0 && !/^[A-Za-z]$/.test(out.at(-1) ?? '')) {
      const integral = out[lastIntegral]
      const limits = limitsAt(out, lastIntegral)
      const named = limits.sub !== null && limits.sup === null
      const p = k + dLen
      // 分母の d\mu（\frac{d\nu}{d\mu}）は変えない
      if (toks[p] === '\\mu' && named && toks[p + 1] !== '}' && !isMeasureRange(limits.sub!, toks.slice(p + 1))) {
        out.push(...toks.slice(k, p), integral === '\\iiint' ? 'V' : 'A')
        k = p
        continue
      }
      const span = bracketSpan(toks, p, ['('])
      const close = span ? toks[span.next - 1] : undefined
      if (span && close === ')' && !['^', '_', '}'].includes(toks[span.next])) {
        const names = splitTop(span.inner.filter((x) => !SPACES.has(x)), (x) => x === ',')
        const letters = names.every((nm) => nm.length === 1 && (/^[A-Za-z]$/.test(nm[0]) || DIFF_GREEK.has(nm[0]))) && new Set(names.map((nm) => nm[0])).size === names.length
        const multi = foldsOf(integral) > 1 ? foldsOf(integral) : named ? names.length : 0
        if (letters && (names.length === 2 || names.length === 3) && names.length === multi) {
          names.forEach((nm, j) => out.push(...(j > 0 ? ['\\,'] : []), ...toks.slice(k, p), nm[0]))
          k = span.next - 1
          continue
        }
      }
    }
    // 片側の値 f(a+0)
    const prev = out.at(-1) ?? ''
    if (/^[A-Za-z]$/.test(t) && !'eid'.includes(t) && prev !== '_' && prev !== '^' && toks[k + 1] !== undefined) {
      const span = bracketSpan(toks, k + 1, ['('])
      const target = span && toks[span.next - 1] === ')' ? oneSidedTarget(span.inner) : null
      if (span && target) {
        const used = new Set([t, ...target])
        const v = ONE_SIDED_VARS.find((c) => !used.has(c))!
        out.push('\\left', '(', '\\lim', '_', '{', v, '\\to', ...target, '}', t, '(', v, ')', '\\right', ')')
        k = span.next - 1
        continue
      }
    }
    out.push(t)
  }
  return out
}

/**
 * 積分する範囲: 変数の組と条件（{(x, y) | 条件}）か、点を式で書いた集合（{(r cos θ, r sin θ) | 範囲}）か、
 * 1 次式に解けない等式で書いた曲線・曲面（{(x, y) | x² + y² = 1}。eqs は等式ごとの左辺 − 右辺）
 */
type IntegralRegion =
  | { names: string[]; cond: Token[] }
  | { comps: Token[][]; params: Token[]; cond: Token[]; label?: Map<Token, Token> }
  | { implicit: true; names: string[]; eqs: Token[][]; cond: Token[] }

/** 積分記号の下の範囲（名前なら範囲の欄の中身）を読む。vars は dx\,dy の変数（区間の直積の変数の名前に使う） */
function integralRegion(sub: Token[], vars: string[], multi = 1): IntegralRegion {
  // 向きを逆にした範囲（−C・「向きを逆にする」。文書 11 の BD6）の図は、まだ無い（幕の高さ F · T の符号と矢印は BD7）
  const orient = regionOrientation(sub)
  if (orient.rev) throw new LatexError('向きを逆にした範囲の積分は、まだ図にできません（値は計算します。「範囲を表示」で範囲は描けます）')
  sub = orient.sub
  // 集合の境界の上の積分（文書 11 の BD5）の図は、まだ無い（値は計算する。境界の矢印は BD7）
  if (boundaryTokens(sub) !== null) throw new LatexError('境界 ∂ の上の積分は、まだ図にできません（値は計算します。「範囲を表示」で集合は描けます）')
  // ほかの行で決めた範囲の名前は、その行の中身を積分記号の下に書いたのと同じ
  const name = regionNameOf(sub)
  const written = name !== null && regionFieldEmpty(REGIONS[name]) ? (PATH_SETS[name] ?? SHEET_SETS[name]) : undefined
  if (written !== undefined) sub = tokenize(written)
  const toks = regionTokens(sub, vars, multi)
  if (splitSetOps(toks).parts.length > 1) throw new LatexError('∪・∩・∖ でつないだ範囲の積分は、まだ図にできません（値は計算します。「範囲を表示」で範囲は描けます）')
  const fenced = (open: Token[], close: Token[]) => open.every((t, k) => toks[k] === t) && close.every((t, k) => toks[toks.length - close.length + k] === t)
  const set = fenced(['\\left', '\\{'], ['\\right', '\\}']) ? 2 : fenced(['\\{'], ['\\}']) || fenced(['\\lbrace'], ['\\rbrace']) ? 1 : 0
  if (set === 0) {
    // 区間の直積 [a,b]×[c,d]。変数は dx\,dy の順（dA・dV なら x, y, z）
    const boxes = splitTop(toks, (t) => t === '\\times')
    const names = vars.length === boxes.length && vars.every((v) => /^[a-z]$/.test(v)) ? vars : ['x', 'y', 'z'].slice(0, boxes.length)
    const cond: Token[] = []
    for (const [k, box] of boxes.entries()) {
      const inner = box[0] === '\\left' ? box.slice(2, -2) : box.slice(1, -1)
      const ends = splitTop(inner, (t) => t === ',')
      if ((box[0] === '\\left' ? box[1] : box[0]) !== '[' || ends.length !== 2 || ends.some((e) => e.length === 0) || k > 2) {
        throw new LatexError('積分する範囲は、{(x,y) | 条件} か [0,1]×[0,2] の形で書いてください')
      }
      if (k > 0) cond.push(',')
      cond.push(...ends[0], '\\le', names[k], '\\le', ...ends[1])
    }
    return { names, cond }
  }
  const inner = toks.slice(set, toks.length - set)
  const parts = splitTop(inner, (t) => t === '\\mid' || t === '|' || t === ':' || t === '\\vert' || t === '\\colon')
  if (parts.length < 2 || parts[0].length === 0 || parts[1].length === 0) throw new LatexError('積分する範囲の集合は {(x,y) | 条件} の形で書いてください')
  // 2 本目より後の | は、条件の中の絶対値。そのまま戻す
  const cond = expandListedRanges(parts.slice(1).reduce((a, b) => [...a, '|', ...b]))
  const comps = splitTop(stripParens(parts[0]), (t) => t === ',')
  // 名前だけの組でも、同じ名前が 2 回ある (x, x) は、x を媒介変数にした曲線・曲面（対角線 y = x など）
  if (comps.every((c) => c.length === 1 && /^[A-Za-z]$/.test(c[0])) && new Set(comps.map((c) => c[0])).size === comps.length) {
    const names = comps.map((c) => c[0])
    // 等式の条件（y = x²・x = y = z）があれば、解いて曲線・曲面の点の式にする。解けない等式（x² + y² = 1）は、そのまま描く
    const parts = splitTop(cond, (t) => t === ',')
    if (!parts.some((p) => p.includes('='))) return { names, cond }
    try {
      return solveEqualities(names, cond)
    } catch (e) {
      if (!(e instanceof LatexError) || !e.message.startsWith('この等式の範囲は図にできません')) throw e
      const eqs = parts.flatMap((p) => {
        const sides = splitTop(p, (t) => t === '=')
        return sides.slice(1).map((r, k) => ['\\left', '(', ...sides[k], '\\right', ')', '-', '\\left', '(', ...r, '\\right', ')'])
      })
      return { implicit: true, names, eqs, cond }
    }
  }
  // 媒介変数は、条件に出てくる文字のうち、点の式にも出てくるもの（点の式に出てくる順）
  const isName = (t: Token) => (/^[A-Za-z]$/.test(t) && t !== 'e' && t !== 'i' && t !== 'd') || PARAM_GREEK.has(t)
  const inCond = new Set(cond.filter(isName))
  const params = [...new Set(comps.flat().filter((t) => inCond.has(t)))]
  return renameCoordParams({ comps, params, cond })
}

/**
 * 変数の組の範囲 {(x, y, z) | 条件} の等式（`y = x^2`・`x = y = z`）を、片方が名前 1 つのものだけ解いて、媒介変数で書いた範囲にする
 * （計算エンジンの解き方より狭い。図にするためだけ）。解けなければ、描けない理由の LatexError
 */
function solveEqualities(names: string[], cond: Token[]): IntegralRegion {
  const solved = new Map<string, Token[]>()
  const put = (ts: Token[]): Token[] => ts.flatMap((t) => (solved.has(t) ? ['\\left', '(', ...solved.get(t)!, '\\right', ')'] : [t]))
  const rest: Token[][] = []
  for (const part of splitTop(cond, (t) => t === ',')) {
    if (!part.includes('=')) {
      rest.push(part)
      continue
    }
    const sides = splitTop(part, (t) => t === '=')
    if (sides.some((side) => side.length === 0 || side.some((t) => RELATIONS.has(t)))) throw new LatexError('等式と不等式を 1 つの条件にまとめた範囲は描けません（値は計算します）')
    for (let k = 0; k + 1 < sides.length; k++) {
      const [a, b] = [put(sides[k]), put(sides[k + 1])]
      const single = (ts: Token[]) => (ts.length === 1 && names.includes(ts[0]) && !solved.has(ts[0]) ? ts[0] : null)
      // 両方が名前なら、後ろの座標を前の座標で書く（x = y = z は y = x, z = x）
      const [na, nb] = [single(a), single(b)]
      let target = na && nb ? (names.indexOf(na) > names.indexOf(nb) ? na : nb) : (nb ?? na)
      let value = target === nb && na !== target ? a : b
      if (target === null) {
        // x + y + z = 1 のように、足し算の項の 1 つが座標だけなら、その座標について解く（後ろの座標から）
        const iso = isolateTerm(a, b, names.filter((n) => !solved.has(n)))
        if (iso === null) throw new LatexError('この等式の範囲は図にできません（y = x² や x + y + z = 1 のように、座標 1 つについて解ける形なら描けます。値は計算します）')
        ;[target, value] = iso
      }
      if (value.includes(target)) throw new LatexError('この等式の範囲は図にできません（値は計算します）')
      for (const [n, v] of solved) solved.set(n, v.flatMap((t) => (t === target ? ['\\left', '(', ...value, '\\right', ')'] : [t])))
      solved.set(target, value)
    }
  }
  const params = names.filter((n) => !solved.has(n))
  if (params.length === 0) throw new LatexError('等式で範囲が 1 点になります')
  const comps = names.map((n) => (solved.has(n) ? solved.get(n)! : [n]))
  const left = rest.map(put).reduce<Token[]>((a, b) => (a.length === 0 ? b : [...a, ',', ...b]), [])
  return renameCoordParams({ comps, params, cond: left })
}

/** 同じ深さの + と − で、符号付きの項に分ける（先頭の符号の無い項は +） */
function signedTerms(toks: Token[]): { sign: '+' | '-'; toks: Token[] }[] {
  const out: { sign: '+' | '-'; toks: Token[] }[] = [{ sign: '+', toks: [] }]
  let depth = 0
  for (let k = 0; k < toks.length; k++) {
    const t = toks[k]
    if (t === '\\left' || t === '\\right') {
      depth += t === '\\left' ? 1 : -1
      out[out.length - 1].toks.push(t, toks[++k])
      continue
    }
    if (t === '{' || t === '(' || t === '[') depth++
    else if (t === '}' || t === ')' || t === ']') depth--
    const prev = toks[k - 1]
    if (depth === 0 && (t === '+' || t === '-') && !(prev === '^' || prev === '_')) {
      if (out[out.length - 1].toks.length === 0 && out.length === 1) out[0].sign = t
      else out.push({ sign: t, toks: [] })
      continue
    }
    out[out.length - 1].toks.push(t)
  }
  return out
}

/**
 * 等式 a = b の、ほかに出てこない座標 1 つだけの項（x + y + z = 1 の z）を選んで、その座標と値（トークン）を返す。無ければ null
 */
function isolateTerm(a: Token[], b: Token[], free: string[]): [string, Token[]] | null {
  const paren = (ts: Token[]) => ['\\left', '(', ...ts, '\\right', ')']
  for (const [x, y] of [[a, b], [b, a]]) {
    const terms = signedTerms(x)
    for (const n of [...free].reverse()) {
      const k = terms.findIndex((t) => t.toks.length === 1 && t.toks[0] === n)
      if (k < 0) continue
      const others = terms.filter((_, j) => j !== k)
      if (others.some((t) => t.toks.includes(n)) || y.includes(n)) continue
      const rest = others.flatMap((t, j) => (j === 0 && t.sign === '+' ? t.toks : [t.sign, ...t.toks]))
      // +n + rest = y なら n = y − (rest)、−n + rest = y なら n = (rest) − y
      const value = terms[k].sign === '+' ? (rest.length ? [...paren(y), '-', ...paren(rest)] : y) : rest.length ? [...paren(rest), '-', ...paren(y)] : ['-', ...paren(y)]
      return [n, value]
    }
  }
  return null
}

/**
 * 座標と同じ名前の媒介変数（{(x, x²) | 0 ≤ x ≤ 1} の x）を、使われていない文字に付け替える。
 * 被積分関数の x, y, z に点の成分を入れるとき、媒介変数の x と座標の x を取り違えないように
 */
function renameCoordParams(region: { comps: Token[][]; params: Token[]; cond: Token[] }): IntegralRegion {
  // label: 付け替えた名前 → 書いた名前（進み具合のスライダーの見出しは、書いた名前で出す）
  const clash = region.params.filter((p) => p === 'x' || p === 'y' || p === 'z')
  if (clash.length === 0) return region
  const used = new Set([...region.comps.flat(), ...region.cond])
  const free = ['t', 's', 'u', 'v', 'p', 'q'].filter((n) => !used.has(n))
  const to = new Map<Token, Token>()
  for (const p of clash) to.set(p, free.shift() ?? p)
  const re = (ts: Token[]) => ts.map((t) => to.get(t) ?? t)
  const label = new Map([...to].map(([a, b]) => [b, a]))
  return { comps: region.comps.map(re), params: region.params.map((p) => to.get(p) ?? p), cond: re(region.cond), label }
}

/** 位置 k が、括弧の無い引数の積に入る文字か（e と、微分 dx・d\theta の d は入らない） */
function isBareLetter(toks: Token[], k: number): boolean {
  const letter = (t: Token | undefined) => t !== undefined && (/^[A-Za-z]$/.test(t) || BARE_COORDINATES.has(t) || (t.startsWith('\\') && t !== '\\pi' && isNameCommand(t.slice(1))))
  return letter(toks[k]) && toks[k] !== 'e' && !(toks[k] === 'd' && letter(toks[k + 1]))
}

/**
 * from から続けて書いた積（数・π・文字と、その添字・指数。関数の肩の \sin^2 の ^2 も）の終わりと、文字の数・因子の数。
 * 計算エンジンの parser.rs の product_argument と同じ切り方
 */
function bareRun(toks: Token[], from: number): { end: number; letters: number; factors: number } {
  let [letters, factors, k] = [0, 0, from]
  for (; k < toks.length; k++) {
    const t = toks[k]
    if (t === '_' || t === '^') {
      k = toks[k + 1] === '{' ? closeBraceAt(toks, k + 1) : k + 1
      continue
    }
    // 文字の後ろの i（\cos t+\sin t i）は、掛ける虚数単位
    if (t === 'i' && letters > 0) break
    if (isBareLetter(toks, k)) letters++
    else if (!/^[0-9.]$/.test(t) && t !== '\\pi') break
    if (!(/^[0-9.]$/.test(t) && /^[0-9.]$/.test(toks[k - 1] ?? ''))) factors++
  }
  return { end: k, letters, factors }
}

/**
 * 分数・根号・数で始まる括弧の無い引数に、続けて書いた積も入れる（\sin 2(x+1) = \sin(2(x+1))・\sin\frac{n\pi}{L}x・\cos\sqrt2t を、括弧で包む）。
 * 数だけの頭の後ろなら文字のある括弧も。文字の後ろの括弧（\sin x(1+y)）・数だけの括弧（\ln 2(e-1)）・組（\cos\frac{\pi}{3}(1,0)）と、
 * 間 \, で離したものは外
 */
function headedArguments(ts: Token[]): Token[] {
  if (!ts.some((t) => t.startsWith('\\') && (FUNCTIONS.has(t.slice(1)) || t === '\\lg'))) return ts
  const argEnd = (k: number) => (ts[k] === '{' ? closeBraceAt(ts, k) : k) + 1
  const scripts = (k: number) => {
    while (ts[k] === '^' || ts[k] === '_') k = argEnd(k + 1)
    return k
  }
  /** 位置 k の丸括弧の終わりの次（丸括弧でなければ k） */
  const group = (k: number) => {
    const sized = ts[k] === '\\left' && ts[k + 1] === '('
    if (!sized && ts[k] !== '(') return k
    let depth = 0
    for (let j = k; j < ts.length; j++) {
      if (ts[j] === '(' || ts[j] === '{' || ts[j] === '[') depth++
      else if (ts[j] === ')' || ts[j] === '}' || ts[j] === ']') {
        if (--depth === 0) return j + 1
      } else if (ts[j] === ',' && depth === 1) return k
    }
    return k
  }
  const lettered = (from: number, to: number) => ts.slice(from, to).some((_, j) => isBareLetter(ts, from + j))
  const out: Token[] = []
  for (let k = 0; k < ts.length; k++) {
    out.push(ts[k])
    if (!ts[k].startsWith('\\') || !(FUNCTIONS.has(ts[k].slice(1)) || ts[k] === '\\lg')) continue
    const from = scripts(k + 1)
    let end = from
    if (/^\\[dt]?frac$/.test(ts[from] ?? '')) end = argEnd(argEnd(from + 1))
    else if (ts[from] === '\\sqrt') end = argEnd(ts[from + 1] === '[' ? ts.indexOf(']', from) + 1 : from + 1)
    const fraction = end > from
    let letters = lettered(from, end)
    let [to, at] = [end, end]
    while (at < ts.length && !(fraction && at === end && (ts[at] === '^' || ts[at] === '_'))) {
      const run = bareRun(ts, at)
      // 前に文字があれば、続きの i は掛ける虚数単位
      if (run.end > at && !(letters && ts[at] === 'i')) {
        letters ||= run.letters > 0
        at = run.end
        // 数だけの頭（\sin 2x）は、計算エンジンがまとめる
        if (fraction || to > end) to = at
      }
      // 名前の直後の括弧（\sin\frac12f(x)）は、呼び出しかもしれないので一緒に
      const name = run.end === at && run.factors > 0 && isBareLetter(ts, at - 1) && !BARE_COORDINATES.has(ts[at - 1]) && fraction
      const close = group(at)
      if (close === at || !(name || (!letters && lettered(at, close)))) break
      if (at === from) break
      at = to = scripts(close)
      if (name) break
    }
    if (to === end || to === from) continue
    out.push(...ts.slice(k + 1, from), '\\left', '(', ...ts.slice(from, to), '\\right', ')')
    k = to - 1
  }
  return out
}

/**
 * 括弧の無い関数の引数の積（\sin nx・\cos 2x）のうち、文字 letters のどれかを含むものを \left( … \right) で包む。
 * 文字を括弧に入れた式で置き換えると \sin n\left(…\right) となり、引数が n だけに読まれるため（#377）
 */
function wrapBareArguments(ts: Token[], letters: (t: Token) => boolean): Token[] {
  const out: Token[] = []
  for (let k = 0; k < ts.length; k++) {
    out.push(ts[k])
    if (!ts[k].startsWith('\\') || !(FUNCTIONS.has(ts[k].slice(1)) || ts[k] === '\\lg')) continue
    // 関数の肩の指数・底（\sin^2 nx・\log_2 nx）は括弧の前に残す
    let from = k + 1
    while (ts[from] === '^' || ts[from] === '_') from = (ts[from + 1] === '{' ? closeBraceAt(ts, from + 1) : from + 1) + 1
    const { end: next, factors } = bareRun(ts, from)
    if (factors < 2) continue
    const product = ts.slice(from, next)
    if (!product.some(letters)) continue
    out.push(...ts.slice(k + 1, from), '\\left', '(', ...product, '\\right', ')')
    k = next - 1
  }
  return out
}

/** 中身の x, y, z に点の成分を入れる（\operatorname{max} などの名前の中の文字は変えない） */
function substitute(body: Token[], comps: Token[][]): Token[] {
  body = wrapBareArguments(body, (t) => t.length === 1 && comps['xyz'.indexOf(t)] !== undefined)
  const out: Token[] = []
  for (let k = 0; k < body.length; k++) {
    const t = body[k]
    if ((t === '\\operatorname' || t === '\\mathrm' || t === '\\text' || t === '\\mathbf') && body[k + 1] === '{') {
      const end = body.indexOf('}', k)
      out.push(...body.slice(k, end < 0 ? body.length : end + 1))
      k = end < 0 ? body.length : end
      continue
    }
    const c = comps['xyz'.indexOf(t)]
    if (t.length === 1 && c) out.push('\\left', '(', ...c, '\\right', ')')
    else out.push(t)
  }
  return out
}

// ---- 積分の分類（何の積分か）----
// 積分記号は自由に書ける（∫・∬・∭・∮・∯ のどれでも、範囲は区間・集合・媒介変数表示・等式のどれでも）。
// 書いた範囲の次元 k と、点の成分の数 n（範囲が入っている空間の次元）、被積分関数の形（スカラー場 f か、F · dr・F · dS か）、
// d の後の文字から、何の積分かを決める。どれも「k 次元の範囲 M の上で、k 次元の大きさ（長さ・面積・体積）について足し合わせる」
// ∫_M f dμ の場合で、定積分（区間）・2 重積分（平面の領域）・3 重積分（空間の領域）の範囲を、曲げた曲線・曲面に広げたものが
// 線積分・面積分

/** 積分 1 つの分類 */
export interface IntegralKind {
  /** 何の積分か（「スカラー場の線積分」など） */
  kind: string
  /** 範囲の書き方と形（「媒介変数表示の平面の曲線（媒介変数 t）」） */
  region: string
  /** 媒介変数で書いたときの式・性質（「∫_C f ds = ∫_a^b f(r(t)) |r′(t)| dt」） */
  formula: string
  /** 図にできない積分（4 次元以上の範囲）なら、図のボタンの代わりに出す理由 */
  undrawn?: string
}

/** 媒介変数のギリシャ文字の表示 */
const PARAM_SYMBOL: Record<string, string> = {
  '\\theta': 'θ', '\\vartheta': 'ϑ', '\\varphi': 'φ', '\\phi': 'ϕ', '\\rho': 'ρ', '\\sigma': 'σ', '\\tau': 'τ',
  '\\alpha': 'α', '\\beta': 'β', '\\psi': 'ψ', '\\omega': 'ω', '\\lambda': 'λ', '\\mu': 'μ', '\\nu': 'ν',
}

/** 範囲の形の名前（k 次元の範囲が n 次元の空間にある） */
function shapeOf(k: number, n: number): string {
  if (k <= 0) return '点'
  if (k === 1) return n === 1 ? '区間' : n === 2 ? '平面の曲線' : '空間の曲線'
  if (k === 2) return n === 2 ? '平面の領域' : '曲面'
  return k === 3 && n === 3 ? '空間の領域' : `${k} 次元の範囲`
}

/**
 * 式の中の積分を、出てきた順に分類する（入れ子の累次積分 ∫∫ … dx dy は 1 つにまとめる）。
 * regions は名前で書いた範囲（∬_D の D）の中身。書いている途中で読めない積分は飛ばす
 */
export function integralKinds(latex: string, regions: Record<string, string> = REGIONS, paths: Set<string> = new Set()): IntegralKind[] {
  DEFINED_PATHS = paths
  // 積分の文字 ζ は、w に替えて調べ、説明を ζ に戻す（変換と同じ。[`zetaIntegral`]）
  if (/d\s*\\zeta(?![A-Za-z])/.test(latex) && !/(?<![\\A-Za-z])w/.test(latex)) {
    const plain = (s: string) => s.replace(/\\zeta(?![A-Za-z])/g, 'w ')
    const back = (s: string) => s.replace(/(?<![A-Za-z])(d?)w(?![A-Za-z])/g, '$1ζ')
    return integralKinds(plain(latex), Object.fromEntries(Object.entries(regions).map(([k, v]) => [k, plain(v)])), paths).map((k) => ({ ...k, region: back(k.region), formula: back(k.formula) }))
  }
  if (!hasIntegral(latex)) return []
  let toks: Token[]
  try {
    toks = tokenize(latex)
  } catch {
    return []
  }
  const out: IntegralKind[] = []
  for (const p of integralPositions(toks)) {
    try {
      const k = classifyIntegral(toks, p.at, regions)
      if (k) out.push(k)
    } catch {
      // 書いている途中（d が無いなど）
    }
  }
  return out
}

/** 式の中の 1 つの積分（対象の積分を選ぶチップ・値の行に出す。#198） */
export interface IntegralTarget {
  /** 0 から数えた番号（integralKinds と同じ数え方） */
  index: number
  /** その積分だけの LaTeX（積分記号から d の文字まで。曲線の上の P dx + Q dy は続く項も） */
  label: string
  /** 積分の分類（integralKinds の kind。書いている途中で分類できなければ空） */
  kind: string
}

/**
 * 上下の端のある積分の中身が丸ごと上下の端のある積分なら（累次積分）、その内側の積分記号の位置（外から順）。
 * 累次積分を 1 つに数える所（分類・対象の一覧）はどれもこれを使う
 */
function nestedIntegralChain(toks: Token[], head: { k: number }, span: { end: number }): number[] {
  const out: number[] = []
  let start = head.k
  let end = span.end
  for (;;) {
    const nested = nestedBoundedIntegral(toks.slice(start, end))
    if (!nested) break
    const pos = start + nested.offset
    out.push(pos)
    start = pos + nested.head.k
    end = pos + nested.span.end
  }
  return out
}

/**
 * 式の中の積分の位置（字句の番号 at）と、その積分の字句の終わり end（d の文字の後。曲線の上の P dx + Q dy は続く項の後）。
 * 丸ごと内側の累次積分は、外側に含めて数えない。
 * 書いている途中で読めない積分（d が無いなど）も、積分記号ごとに 1 つと数える（end は次の積分記号の手前まで）
 */
function integralPositions(toks: Token[]): { at: number; end: number }[] {
  const out: { at: number; end: number }[] = []
  const skip = new Set<number>()
  for (let i = 0; i < toks.length; i++) {
    if (!INTEGRALS.has(toks[i]) || skip.has(i)) continue
    let end: number
    let nested: number[] = []
    try {
      const multi = foldsOf(toks[i])
      const head = limitsAt(toks, i)
      // 曲線の上の (P dx + Q dy) の括弧は、描くときと同じく外して読む（外した字句の数だけ、終わりの位置をずらす）
      const ts = head.sub !== null && head.sup === null ? unwrapFormTokens(toks, head.k, multi) : toks
      const span = integrandSpan(ts, head.k, multi)
      if (head.sup !== null) nested = nestedIntegralChain(ts, head, span)
      end = span.next
      if (head.sub !== null && head.sup === null && isCurveRegion(head.sub) && !span.vector && span.vars.length === 1 && COORD_LETTERS.has(span.vars[0])) {
        end = formTerms(ts, span.next, span.vars[0]).next
      }
      end += toks.length - ts.length
      for (const p of nested) skip.add(p)
    } catch {
      end = toks.findIndex((t, k) => k > i && INTEGRALS.has(t))
      if (end < 0) end = toks.length
    }
    out.push({ at: i, end })
  }
  return out
}

/** 式の中の積分の一覧（対象の積分を選ぶチップ。数え方は integralKinds と同じ。#198） */
export function integralTargets(latex: string, regions: Record<string, string> = REGIONS): IntegralTarget[] {
  if (!hasIntegral(latex)) return []
  let toks: Token[]
  try {
    toks = tokenize(latex)
  } catch {
    return []
  }
  return integralPositions(toks).map((p, index) => {
    let kind = ''
    try {
      kind = classifyIntegral(toks, p.at, regions)?.kind ?? ''
    } catch {
      // 書いている途中
    }
    return { index, label: targetLabel(toks, p), kind }
  })
}

/** その積分だけの LaTeX（主値の印 \PV は、その積分の一部として入れる。後ろの空白は除く） */
function targetLabel(toks: Token[], p: { at: number; end: number }): string {
  const from = isWayMark(toks[p.at - 1]) ? p.at - 1 : p.at
  let to = p.end
  while (to > from && SPACES.has(toks[to - 1])) to--
  return joinToks(toks.slice(from, to))
}

/** which 番目の積分の、積分記号の字句の位置 at（範囲の外なら最初の積分。積分が無ければ −1）と、番号・数・その積分の LaTeX */
function integralAt(toks: Token[], which: number): { at: number; index: number; count: number; label: string } {
  const ps = integralPositions(toks)
  const index = Number.isInteger(which) && which >= 0 && which < ps.length ? which : 0
  const p = ps[index]
  if (!p) return { at: -1, index: 0, count: 0, label: '' }
  return { at: p.at, index, count: ps.length, label: targetLabel(toks, p) }
}

/**
 * 集合の境界の上の積分 ∮_{∂D}・∯_{∂V} の分類（文書 11 の BD5）。bd は ∂ の後の字句（範囲の名前か集合）。
 * 平面の集合の境界は曲線（D を左に見る向き）、空間の集合の境界は曲面（外向きの法線）
 */
function classifyBoundary(bd: Token[], regions: Record<string, string>, multi: number, vector: boolean, ds: string[], ring: string): IntegralKind {
  const name = regionNameOf(bd)
  let set = bd
  if (name !== null) {
    const def = (regions[name] ?? '').trim()
    if (def === '' || def.includes('\\placeholder')) {
      return { kind: '範囲を書くと決まります', region: `${regionLabel(name)} の範囲（下の欄）がまだ空です（シートの行に ${regionLabel(name)}: … か ${regionLabel(name)} = {…} の定義があれば、その集合を使います）`, formula: '集合 {(x, y) | 不等式}（立体なら {(x, y, z) | 不等式}）で書けます' }
    }
    set = tokenize(def)
  }
  const shape = setShape(stripParens(set))
  const n = shape !== null ? shape.n : multi >= 2 ? 3 : 2
  const coordD = ds.length > 0 && ds.every((v) => COORD_LETTERS.has(v))
  // 曲面（等式のある空間の集合・媒介変数 2 つの空間の点）の縁（文書 11 の BD6）
  if (shape !== null && shape.n === 3 && shape.k === 2) {
    const label = `∂${name !== null ? regionLabel(name) : 'S'}`
    const region = `曲面の縁 ${label}（向きは面の法線から右ねじ: 法線の先から見て反時計回り。法線は面積分 ∬_S F · dS と同じ）`
    const auto = `縁は曲面から自動で見つける（媒介変数の曲面の継ぎ目・つぶれた辺は打ち消し合う）`
    if (vector) return { kind: 'ベクトル場の線積分（曲面の縁の上）', region, formula: `∮_{∂S} F · dr。${THEOREM.stokes}で ∬_S (∇ × F) · dS と等しい。${auto}${ring}` }
    if (coordD) return { kind: '座標についての線積分（P dx + Q dy + R dz の形）', region, formula: `∮_{∂S} P dx + Q dy + R dz（${THEOREM.stokes}で、面積分 ∬_S (∇ × F) · dS と等しい）。${auto}${ring}` }
    return { kind: 'スカラー場の線積分（弧長についての線積分）', region, formula: `∮_{∂S} f ds（向きに依らない。f = 1 なら縁の長さ）。${auto}${ring}` }
  }
  const label = `∂${name !== null ? regionLabel(name) : n === 3 ? 'V' : 'D'}`
  const check = `境界は集合から自動で見つけ、同じ点と重みで${n === 2 ? '面積' : '体積'}も計算して検査する`
  if (n === 2) {
    const region = `平面の領域の境界 ${label}（領域を左に見る向き: 外側の曲線は反時計回り、穴の曲線は時計回り）`
    if (vector) {
      return { kind: 'ベクトル場の線積分（領域の境界の上）', region, formula: `∮_{∂D} F · dr。${THEOREM.green}で ∬_D (∂Q/∂x − ∂P/∂y) dA と等しい。${check}${ring}` }
    }
    if (coordD) return { kind: '座標についての線積分（P dx + Q dy の形）', region, formula: `∮_{∂D} P dx + Q dy（${THEOREM.green}で ∬_D (∂Q/∂x − ∂P/∂y) dA と等しい）。${check}${ring}` }
    return { kind: 'スカラー場の線積分（弧長についての線積分）', region, formula: `∮_{∂D} f ds（向きに依らない。f = 1 なら境界の長さ）。${check}${ring}` }
  }
  const region = `空間の領域の境界 ${label}（外向きの法線）`
  if (vector) {
    return { kind: 'ベクトル場の面積分（立体の境界の上）', region, formula: `∯_{∂V} F · dS。${THEOREM.gauss}で ∭_V ∇ · F dV と等しい。${check}${ring}` }
  }
  if (coordD) return { kind: '座標についての面積分（f dx dy の形）', region, formula: `∯_{∂V} f dx dy（向きのある面積分）。${check}${ring}` }
  return { kind: 'スカラー場の面積分（面積についての面積分）', region, formula: `∯_{∂V} f dS（向きに依らない。f = 1 なら境界の面積）。${check}${ring}` }
}

/**
 * 集合の形（点の成分の数 n と、範囲の次元 k）。{(x, y, z) | 等式, …} は等式の数だけ次元が下がり、{r(u, v) | …}（媒介変数の点）は
 * 条件に出てくる媒介変数の数。集合でなければ null（文書 11 の BD6: 曲面の縁の分類）
 */
function setShape(set: Token[]): { n: number; k: number } | null {
  const point = setPoint(set)
  if (point === null) return null
  const comps = splitTop(stripParens(point), (t) => t === ',')
  const open = set[0] === '\\left' ? 2 : 1
  const inner = set.slice(open, set.length - open)
  const cond = splitTop(inner, (t) => t === '\\mid' || t === '|' || t === ':' || t === '\\vert' || t === '\\colon').slice(1).flat()
  const eqs = splitTop(cond, (t) => t === ',').reduce((s, p) => s + splitTop(p, (t) => t === '=').length - 1, 0)
  const n = comps.length
  if (comps.every((c) => c.length === 1 && /^[A-Za-z]$/.test(c[0]))) return { n, k: n - eqs }
  const isName = (t: Token) => (/^[A-Za-z]$/.test(t) && t !== 'e' && t !== 'i' && t !== 'd') || PARAM_GREEK.has(t)
  const inCond = new Set(cond.filter(isName))
  return { n, k: new Set(comps.flat().filter((t) => inCond.has(t))).size - eqs }
}

// ---- 定理の相手側（文書 11 の BD7）----
// 境界の上の積分と、定理で等しくなる中の積分（グリーン・ガウス・ストークス）。式の下に相手側の値と差を出し、「行に追加」で行にする

/** 定理の相手側の積分 */
export interface TheoremPartner {
  /** 定理の名前（「グリーンの定理」など） */
  name: string
  /** 相手側の積分の LaTeX（そのまま行に書ける形） */
  latex: string
}

/** 定理の名前（integralKinds の説明の文と、相手側の表で同じもの） */
const THEOREM = { green: 'グリーンの定理', gauss: 'ガウスの発散定理', stokes: 'ストークスの定理' } as const

/** ベクトル場が名前だけ（F・\vec{F}・\mathbf{F}）か */
function fieldName(ts: Token[]): boolean {
  return (ts.length === 1 && /^[A-Za-z]$/.test(ts[0])) || (ts.length === 4 && ['\\vec', '\\mathbf', '\\boldsymbol'].includes(ts[0]) && ts[1] === '{' && ts[3] === '}')
}

/** 括弧で囲んだ組 (P, Q)・\left(P,Q,R\right) の成分（組でなければ null） */
function tupleParts(ts: Token[]): Token[][] | null {
  const inner = unwrapWhole(ts)
  if (inner === null) return null
  const parts = splitTop(inner, (t) => t === ',')
  return parts.length >= 2 && parts.every((p) => p.length > 0) ? parts : null
}

const pdiff = (v: string, f: Token[] | string) => `\\frac{\\partial}{\\partial ${v}}\\left(${typeof f === 'string' ? f : joinToks(f)}\\right)`

/**
 * 積分の式（最初の積分）の、定理で等しくなる相手側の積分（文書 11 の BD7）。
 *
 * | 書いた式 | 相手側 | 定理 |
 * |---|---|---|
 * | ∮_{∂D} F · dr・∮_{∂D} P dx + Q dy（D は平面の領域） | ∬_D (∂Q/∂x − ∂P/∂y) dA（F が名前なら ∬_D ∇ × F dA） | グリーン |
 * | ∯_{∂V} F · dS | ∭_V ∇ · F dV | ガウスの発散 |
 * | ∮_{∂S} F · dr（S は曲面） | ∬_S (∇ × F) · dS | ストークス |
 * | ∬_D ∇ × F dA・∭_V ∇ · F dV・∬_S (∇ × F) · dS | それぞれの左側 | 同じ |
 *
 * 範囲の向き（−S・∂(−S)）は相手側にも付ける（範囲の欄の「逆向き」は名前に付いているので、両方に効く）。表に無い形なら null
 */
export function theoremPartner(latex: string, regions: Record<string, string> = REGIONS): TheoremPartner | null {
  if (!hasIntegral(latex)) return null
  let toks: Token[]
  try {
    toks = tokenize(latex)
  } catch {
    return null
  }
  const first = integralPositions(toks)[0]
  if (!first) return null
  try {
    return partnerAt(toks, first.at, regions)
  } catch {
    return null // 書いている途中
  }
}

function partnerAt(toks: Token[], i: number, regions: Record<string, string>): TheoremPartner | null {
  const sym = toks[i]
  const multi = foldsOf(sym)
  const head0 = limitsAt(toks, i)
  if (head0.sub === null || head0.sup !== null) return null
  const ts = unwrapFormTokens(toks, head0.k, multi)
  const head = limitsAt(ts, i)
  const span = integrandSpan(ts, head.k, multi)
  const body = ts.slice(head.k, span.end).filter((t) => t !== ' ')
  // 書いた向き（−S・∂(−S)・−∂S）だけ。範囲の欄の「逆向き」は名前に付いているので、向きのある相手側（ストークス）にはそのまま効く。
  // 向きに依らない側（dA・dV。グリーン・ガウス）は値が変わらないので、書いた向きと欄の向きを合わせた向き（full）で符号を付ける
  const orient = regionOrientation(head.sub!, new Set())
  const full = regionOrientation(head.sub!)
  const sub = orient.sub.filter((t) => t !== ' ' && !SPACES.has(t))
  const bd = boundaryTokens(sub)
  if (bd !== null) {
    if (bd.length === 0) return null
    // 範囲の形（平面の領域・立体・曲面）
    const name = regionNameOf(bd)
    let set = bd
    if (name !== null) {
      const def = (regions[name] ?? '').trim()
      if (def === '' || def.includes('\\placeholder')) return null
      set = tokenize(def)
    } else {
      const parts = splitSetOps(bd).parts
      if (parts.length > 1) {
        const p0 = stripParens(parts[0])
        const n0 = regionNameOf(p0)
        set = n0 !== null ? tokenize(regions[n0] ?? '') : p0
      }
    }
    const shape = setShape(stripParens(set))
    const n = shape?.n ?? (sym === '\\oiint' ? 3 : 2)
    const k = shape?.k ?? n
    const region = orient.rev ? `-${regionWrap(bd)}` : joinToks(bd)
    // 向きに依らない相手側（∬ dA・∭ dV）: 範囲はそのまま、境界の向きが逆なら −1 倍
    const plain = joinToks(bd)
    const sign = full.rev ? '-' : ''
    if (sym === '\\oint' && n === 2 && k === 2) {
      // グリーン: ∬_D (∂Q/∂x − ∂P/∂y) dA
      let P: string | null = null
      let Q: string | null = null
      if (span.vector) {
        if (fieldName(body)) return { name: THEOREM.green, latex: `${sign}\\iint_{${plain}}\\nabla\\times ${joinToks(body)}\\,dA` }
        const cs = tupleParts(body)
        if (cs === null || cs.length !== 2) return null
        ;[P, Q] = cs.map(joinToks)
      } else {
        const v = span.vars[0]
        if (span.vars.length !== 1 || (v !== 'x' && v !== 'y')) return null
        const terms = [{ v, body: ts.slice(head.k, span.end) }, ...formTerms(ts, span.next, v).terms.map((t) => ({ v: t.v, body: [...(t.sign === '-' ? ['-'] : []), ...ts.slice(t.from, t.end)] }))]
        if (terms.some((t) => t.v !== 'x' && t.v !== 'y')) return null
        for (const t of terms) {
          if (t.v === 'x') P = joinToks(t.body)
          else Q = joinToks(t.body)
        }
      }
      const parts = [...(Q !== null ? [pdiff('x', Q)] : []), ...(P !== null ? [`-${pdiff('y', P)}`] : [])]
      if (parts.length === 0) return null
      return { name: THEOREM.green, latex: `${sign}\\iint_{${plain}}\\left(${parts.join('')}\\right)dA` }
    }
    if (!span.vector) return null
    if (sym === '\\oiint' && n === 3 && k === 3) {
      // ガウス: ∭_V ∇ · F dV
      if (fieldName(body)) return { name: THEOREM.gauss, latex: `${sign}\\iiint_{${plain}}\\nabla\\cdot ${joinToks(body)}\\,dV` }
      const cs = tupleParts(body)
      if (cs === null || cs.length !== 3) return null
      const div = cs.map((c, j) => pdiff('xyz'[j], c)).join('+')
      return { name: THEOREM.gauss, latex: `${sign}\\iiint_{${plain}}\\left(${div}\\right)dV` }
    }
    if (sym === '\\oint' && n === 3 && k === 2) {
      // ストークス: ∬_S (∇ × F) · dS
      if (fieldName(body)) return { name: THEOREM.stokes, latex: `\\iint_{${region}}\\left(\\nabla\\times ${joinToks(body)}\\right)\\cdot d\\mathbf{S}` }
      const cs = tupleParts(body)
      if (cs === null || cs.length !== 3) return null
      const [P, Q, R] = cs
      const curl = [`${pdiff('y', R)}-${pdiff('z', Q)}`, `${pdiff('z', P)}-${pdiff('x', R)}`, `${pdiff('x', Q)}-${pdiff('y', P)}`]
      return { name: THEOREM.stokes, latex: `\\iint_{${region}}\\left(${curl.join(',')}\\right)\\cdot d\\mathbf{S}` }
    }
    return null
  }
  // 逆向き: 中の積分 → 境界の上の積分。範囲は名前か集合（区間の直積の境界は書けない）
  const regionLike = regionNameOf(sub) !== null || sub[0] === '\\{' || sub[0] === '\\lbrace' || (sub[0] === '\\left' && sub[1] === '\\{')
  if (!regionLike) return null
  const target = orient.rev ? `\\partial\\left(-${regionWrap(sub)}\\right)` : `\\partial ${joinToks(sub)}`
  // 向きに依らない左辺（∬ dA・∭ dV）の相手側は、いつも領域を左に見る向き・外向き。欄で逆にした名前は ∂(−D) と書いて打ち消す
  const subName = regionNameOf(sub)
  const plainTarget = subName !== null && REVERSED.has(subName) ? `\\partial\\left(-${regionWrap(sub)}\\right)` : `\\partial ${joinToks(sub)}`
  const nablaOf = (ts2: Token[], op: string): Token[] | null => (ts2[0] === '\\nabla' && ts2[1] === op ? ts2.slice(2) : null)
  const fieldOk = (f: Token[] | null): f is Token[] => f !== null && (fieldName(f) || tupleParts(f) !== null)
  if (sym === '\\iint' && !span.vector) {
    // ∬_D ∇ × F dA → ∮_{∂D} F · dr
    const f = nablaOf(body, '\\times')
    if (!fieldOk(f)) return null
    return { name: THEOREM.green, latex: `\\oint_{${plainTarget}}${joinToks(f)}\\cdot d\\mathbf{r}` }
  }
  if (sym === '\\iiint' && !span.vector) {
    const f = nablaOf(body, '\\cdot')
    if (!fieldOk(f)) return null
    return { name: THEOREM.gauss, latex: `\\oiint_{${plainTarget}}${joinToks(f)}\\cdot d\\mathbf{S}` }
  }
  if (sym === '\\iint' && span.vector) {
    // ∬_S (∇ × F) · dS → ∮_{∂S} F · dr
    const f = nablaOf(unwrapWhole(body) ?? body, '\\times')
    if (!fieldOk(f)) return null
    return { name: THEOREM.stokes, latex: `\\oint_{${target}}${joinToks(f)}\\cdot d\\mathbf{r}` }
  }
  return null
}

/** 範囲の名前・集合は、そのまま（− を付けても範囲として読める）。それ以外（∪・∖ でつないだもの）は括弧で囲む */
function regionWrap(ts: Token[]): string {
  const plain = regionNameOf(ts) !== null || ts[0] === '\\{' || ts[0] === '\\lbrace' || (ts[0] === '\\left' && ts[1] === '\\{')
  return plain ? joinToks(ts) : `\\left(${joinToks(ts)}\\right)`
}

/** 分類の文に出す、字句の並びの読みやすい形（|z − 1| = 2・e^(it)・0 ≤ t ≤ 2π）。込み入った形は崩れてもよい（説明だけに使う） */
function plainText(ts: Token[]): string {
  const SYMBOLS: Record<string, string> = {
    '|': '|', '\\vert': '|', '\\lvert': '|', '\\rvert': '|', '\\mid': ' | ', '\\pi': 'π', '\\infty': '∞', '\\cdot': '·', '\\times': '×',
    '\\le': ' ≤ ', '\\leq': ' ≤ ', '\\ge': ' ≥ ', '\\geq': ' ≥ ', '<': ' < ', '>': ' > ', '\\lt': ' < ', '\\gt': ' > ', '=': ' = ',
    '-': ' − ', '+': ' + ', ',': ', ', '\\{': '{', '\\}': '}', '\\to': ' → ', '\\rightarrow': ' → ', '\\longrightarrow': ' → ',
    '\\sqrt': '√', '\\in': ' ∈ ', '\\mathbb': '',
  }
  const group = (k: number): [Token[], number] => {
    if (ts[k] !== '{') return [ts[k] === undefined ? [] : [ts[k]], k + 1]
    const end = closingBrace(ts, k)
    return end < 0 ? [ts.slice(k + 1), ts.length] : [ts.slice(k + 1, end), end + 1]
  }
  let out = ''
  for (let k = 0; k < ts.length; k++) {
    const t = ts[k]
    if (t === '\\left' || t === '\\right' || t === '{' || t === '}' || SPACES.has(t)) continue
    if (t === '\\frac' || t === '\\dfrac' || t === '\\tfrac') {
      const [a, k1] = group(k + 1)
      const [b, k2] = group(k1)
      const wrap = (s: string) => (/^[\w.π]+$/.test(s) ? s : `(${s})`)
      out += `${wrap(plainText(a))}/${wrap(plainText(b))}`
      k = k2 - 1
    } else if (t === '^' || t === '_') {
      const [a, k1] = group(k + 1)
      const s = plainText(a)
      out += t + (a.length > 1 ? `(${s})` : s)
      k = k1 - 1
    } else if ((t === '\\operatorname' || t === '\\mathrm') && ts[k + 1] === '{') {
      // \operatorname{Re} z は「Re z」
      const [a, k1] = group(k + 1)
      out += `${a.join('')} `
      k = k1 - 1
    } else if (t in SYMBOLS) out += SYMBOLS[t]
    else if (t in GREEK) out += GREEK[t]
    else if (t in PARAM_SYMBOL) out += PARAM_SYMBOL[t]
    else if (t.startsWith('\\')) out += `${t.slice(1)} `
    else out += t
  }
  return out.replace(/\s+/g, ' ').replace(/^ | $/g, '').replace(/\( /g, '(').replace(/ \)/g, ')')
}

/** ほかの行で経路として決めた名前（C(t) = …・C = [0, 1, 1 + i]。[`integralKinds`] が入れる） */
let DEFINED_PATHS: Set<string> = new Set()

const emptyRegion = (set: string | undefined) => (set ?? '').trim() === '' || (set ?? '').includes('\\placeholder')

/**
 * 複素積分の分類（文書 6 の Z1）。d の文字が z の 1 重の積分で、経路が複素数の経路の書き方（円 |z − a| = r・媒介変数 {e^{it} | …}・
 * 端が複素数・折れ線・名前で定義した経路）のときだけ。そうでなければ null（今までの分類）
 */
function classifyComplex(head: { sub: Token[] | null; sup: Token[] | null }, span: { vars: string[]; vector: boolean; arc?: boolean }, regions: Record<string, string>, multi: number): IntegralKind | null {
  // 積分の文字が z でないとき（|w| = 1 の上の dw）: z と入れ替えた形で調べ、説明の文字を戻す
  const own = span.vars[0]
  if (span.vars.length === 1 && (own === 'w') && head.sub !== null && head.sup === null) {
    const turn = (ts: Token[]) => ts.map((t) => (t === own ? 'z' : t === 'z' ? own : t))
    const name = regionNameOf(head.sub)
    const def = name === null ? head.sub : tokenize((regions[name] ?? '').trim())
    if (name === null ? !def.includes(own) && !splitTop(def, (t) => t === ',' || PATH_ARROWS.has(t)).some((_, k) => k > 0) : def.length > 0 && !def.includes(own)) return null
    const found = classifyComplex({ sub: name === null ? turn(def) : head.sub, sup: null }, { ...span, vars: ['z'] }, name === null ? regions : { ...regions, [name]: joinToks(turn(def)) }, multi)
    if (found === null) return null
    const back = (s: string) => s.replace(/[zw]/g, (c) => (c === 'z' ? 'w' : 'z'))
    return { ...found, region: back(found.region), formula: found.formula.replace('f(z) dz', 'f(w) dw').replace('|dz|', '|dw|').replace('z は積分の変数', 'w は積分の変数') }
  }
  if (multi !== 1 || span.vector || span.vars.length !== 1 || span.vars[0] !== 'z') return null
  const arc = span.arc === true
  const hasI = (ts: Token[]) => bareLetters(ts).has('i')
  let path: string | null = null
  if (head.sub !== null && head.sup !== null) {
    if (arc || hasI(head.sub) || hasI(head.sup)) path = `線分 ${plainText(head.sub)} → ${plainText(head.sup)}`
  } else if (head.sub !== null) {
    let sub = head.sub
    const named = complexPathOf(sub)
    if (named !== null && 'points' in named) {
      path = `${named.points.length === 2 ? '線分' : '折れ線'} ${named.points.map(plainText).join(' → ')}`
    } else if (named !== null) {
      const label = regionLabel(named.name)
      path = `定義した経路 ${label}（${label}(t) = … の行。範囲は、その行の後ろか別の行の 0 ≤ t ≤ 1。無ければ 0 ≤ t ≤ 2π）`
    } else {
      const name = regionNameOf(sub)
      if (name !== null && DEFINED_PATHS.has(name) && emptyRegion(regions[name])) path = `ほかの行の経路 ${regionLabel(name)}`
      if (name !== null) sub = tokenize((regions[name] ?? '').trim())
      const point = setPoint(stripParens(sub))
      const eq = splitTop(sub, (t) => t === '=')
      const letters = bareLetters(plainLetters(sub))
      if (point === null && eq.length === 2 && splitTop(sub, (t) => t === ',').length === 1 && eq.some((s, k) => circleSide(s) && !bareLetters(eq[1 - k]).has('z'))) {
        path = `円 ${plainText(sub)}（反時計回り）`
      } else if (point === null && eq.length === 2 && (letters.has('z') || letters.has('x') || letters.has('y'))) {
        path = `曲線 ${plainText(sub)}（囲む側を左に見る向き。輪が 1 つなら反時計回り）`
      } else if (point === null && hasI(sub)) {
        const span2 = bracketSpan(sub, 0, ['[', '\\lbrack'])
        const items = span2 !== null && span2.next === sub.length ? splitTop(span2.inner, (t) => t === ',') : []
        if (items.length === 2) path = `線分 ${items.map(plainText).join(' → ')}`
      } else if (point !== null) {
        const comps = splitTop(stripParens(point), (t) => t === ',')
        const bare = comps.length === 1 && comps[0].filter((t) => !SPACES.has(t)).length === 1
        if (comps.length === 1 && !bare) {
          const open = sub[0] === '\\left' ? 2 : 1
          const inner = sub.slice(open, sub.length - open)
          const cond = splitTop(inner, (t) => t === '\\mid' || t === '|' || t === ':' || t === '\\vert' || t === '\\colon').slice(1).flat()
          path = `媒介変数表示 ${plainText(point)}（${plainText(cond)}）`
        }
      }
      if (path !== null && name !== null) path = `${regionLabel(name)}: ${path}`
    }
  }
  if (path === null) return null
  if (arc) {
    return { kind: '複素数の経路の上の、弧長についての積分', region: path, formula: '∫_C f |dz| = ∫_a^b f(γ(t)) |γ′(t)| dt（向きに依らない。f = 1 なら経路の長さ）' }
  }
  return {
    kind: '複素積分',
    region: path,
    formula: '∫_C f(z) dz = ∫_a^b f(γ(t)) γ′(t) dt（γ′ は記号微分。z は積分の変数で、空間の座標の z ではない。経路の向きを逆にすると符号が変わる）',
  }
}

function classifyIntegral(toks: Token[], i: number, regions: Record<string, string>): IntegralKind | null {
  const kind = classifyIntegralOf(toks, i, regions)
  const head = limitsAt(toks, i)
  // 向きを逆にした範囲（−C・範囲の欄の「向きを逆にする」。文書 11 の BD6）
  if (kind && head.sub !== null && head.sup === null && regionOrientation(head.sub).rev) {
    return { ...kind, region: `${kind.region}（向きを逆にした範囲: 向きのある積分は −1 倍、向きに依らない積分は同じ値）` }
  }
  return kind
}

/** 端が c − i∞ と c + i∞ の積分（ラプラス逆変換の経路）の、縦の直線の実部 c と、上へ向かうか。ほかの端なら null */
function verticalLine(sub: Token[] | null, sup: Token[] | null): { c: string; up: boolean } | null {
  const end = (toks: Token[]) => {
    let s = joinToks(toks).replace(/\s|\\[,;:! ]|\\left|\\right/g, '')
    while (/^\{.*\}$/.test(s)) s = s.slice(1, -1)
    const m = /^(.*?)([+-]?)(?:i(?:\\cdot|\\times)?\\infty|\\infty(?:\\cdot)?i)$/s.exec(s)
    if (!m || (m[1] !== '' && m[2] === '')) return null
    try {
      return { c: m[1] === '' ? '0' : plainText(tokenize(m[1])).trim(), up: m[2] !== '-' }
    } catch {
      return null
    }
  }
  const [lo, hi] = [sub && end(sub), sup && end(sup)]
  return lo && hi && lo.c === hi.c && lo.up !== hi.up ? { c: lo.c, up: hi.up } : null
}

/** 範囲の無い積分（不定積分）の、図のボタンの代わりの文（行の図が曲線の族か、C = 0 の 1 つの面） */
export const UNDRAWN_RANGELESS = '範囲が無いので、面積の図はありません'

/** 式の中の積分が、どれも範囲の無い不定積分か（`\\int x`・`\\int\\omega` のように d の無いものも） */
export function isRangeless(latex: string): boolean {
  let toks: Token[]
  try {
    toks = tokenize(latex)
  } catch {
    return false
  }
  const at = toks.flatMap((t, i) => (/^\\(?:i{1,4}nt|oi{0,2}nt|intop|smallint)$/.test(t) ? [i] : []))
  return at.length > 0 && at.every((i) => {
    const head = limitsAt(toks, i)
    return head.sub === null && head.sup === null
  })
}

/** 図にできない次元の積分の、図のボタンの代わりに出す理由 */
const UNDRAWN_BOX = '図はありません（成分 x_i で書いた積分は、値だけを求めます）'
const undrawnText = (k: number) => `図はありません（${k} 次元の範囲は、画面の 3 次元に描けません）`

/** 複素数の領域 ℂ・ℂ^n・\{z\in\mathbb C\mid 不等式\} の、ℂ の個数。等式のある集合（曲線など）・ほかの範囲なら null */
function complexDomain(sub: Token[]): { power: string; whole: boolean } | null {
  const text = sub.join('').replace(/\s+/g, '').replace(/\\left|\\right|\\[,;:! ]/g, '')
  const room = String.raw`\\mathbb(?:\{C\}|C)(?:\^(?:\{(\w+)\}|(\w)))?`
  const whole = new RegExp(`^${room}$`).exec(text)
  if (whole) return { power: whole[1] ?? whole[2] ?? '1', whole: true }
  const set = new RegExp(String.raw`^\\\{[^=]*?\\in${room}(?:\\mid|\\vert|\||:|\\colon)([^=]*)\\\}$`).exec(text)
  return set ? { power: set[1] ?? set[2] ?? '1', whole: false } : null
}

/** 複素平面・ℂⁿ の領域の上の面積・体積の積分の種類 */
function complexRegionKind(plane: { power: string; whole: boolean }, ring: string): IntegralKind {
  const one = plane.power === '1'
  // 実の次元（ℂⁿ なら 2n）
  const real = /^\d+$/.test(plane.power) ? String(2 * Number(plane.power)) : `2${plane.power}`
  const space = one ? '複素平面' : `ℂ^${plane.power}（実 ${real} 次元）`
  return {
    kind: one ? '2 重積分（複素平面の領域の上の積分）' : `${real} 重積分（ℂ^${plane.power} の領域の上の積分）`,
    region: plane.whole ? `${space}の全体` : `不等式で書いた、${space}の領域`,
    formula: one ? `z = x + iy と置いた ∬ f dx dy（f = 1 なら領域の面積）${ring}` : `変数をそれぞれ z = x + iy と置いた、${real} 個の実変数についての重積分（f = 1 なら領域の ${real} 次元の体積）${ring}`,
    ...(one ? {} : { undrawn: `図はありません（実 ${real} 次元の範囲は、画面の 3 次元に描けません）` }),
  }
}

/** 2 つの複素数の経路の上の ∬ f |dz||dw|・∬ f dz dw（範囲は \\{(z,w)\\mid |z|=1,|w|=2\\} か、括弧の無い条件）の分類。ほかの形なら null */
function twoPaths(sub: Token[], toks: Token[], from: number, span: { vars: string[] }): IntegralKind | null {
  const arcs = doubleArcs(toks, from)
  const vars = arcs?.vars ?? span.vars
  if (vars.length !== 2 || !vars.every((v) => COMPLEX_PATH_LETTERS.has(v))) return null
  const open = sub[0] === '\\left' && sub[1] === '\\{' ? 2 : sub[0] === '\\{' ? 1 : 0
  const cond = open === 0 ? sub : splitTop(sub.slice(open, sub.length - open), (t) => t === '\\mid').slice(1).flat()
  const paths = curvePair(cond, vars)
  if (paths === null) return null
  const [a, b] = vars.map((v) => PARAM_SYMBOL[v] ?? ({ '\\zeta': 'ζ', '\\xi': 'ξ' }[v] ?? v))
  const [da, db] = arcs ? [`|d${a}|`, `|d${b}|`] : [`d${a}`, `d${b}`]
  return {
    kind: arcs ? '2 つの経路の弧長についての積分' : '2 つの経路の上の複素積分',
    region: `複素平面の経路の組（${a} は ${plainText(paths[0]).trim()}、${b} は ${plainText(paths[1]).trim()} の上）`,
    formula: `∬ f ${da} ${db} = ∫ (∫ f ${db}) ${da}（${arcs ? '経路ごとの弧長の積分を順に計算する。f = 1 なら 2 つの経路の長さの積' : '経路ごとの複素積分を順に計算する。閉じた経路の向きは反時計回り'}）`,
    undrawn: '図はありません（2 つの複素数の組は、実数で 4 つの成分があります）',
  }
}

function classifyIntegralOf(toks: Token[], i: number, regions: Record<string, string>): IntegralKind | null {
  const sym = toks[i]
  const multi = foldsOf(sym)
  const closed = sym === '\\oint' || sym === '\\oiint'
  const head = limitsAt(toks, i)
  const span = integrandSpan(toks, head.k, multi)
  const body = toks.slice(head.k, span.end)
  const ds = span.vars.map((v) => PARAM_SYMBOL[v] ?? v)
  const dText = ds.map((v) => `d${v}`).join(' ')
  const ring = closed ? `（${sym === '\\oint' ? '∮' : '∯'} は、閉じた${sym === '\\oint' ? '曲線' : '曲面'}の上の積分であることを表す記号。計算は ${sym === '\\oint' ? '∫' : '∬'} と同じ）` : ''
  // 向きを逆にした −C も、同じ経路の説明（向きの注は呼ぶ側が足す）
  const vertical = multi === 1 && !span.vector && !span.arc ? verticalLine(head.sub, head.sup) : null
  if (vertical) {
    const s = ds[0] ?? 's'
    const [c, far] = [vertical.c.replaceAll('-', '−'), vertical.up ? ['−', '+'] : ['+', '−']]
    return {
      kind: '複素積分（縦の直線）',
      region: `複素平面の縦の直線 Re ${s} = ${c}（${vertical.up ? '下から上へ' : '上から下へ'}、${c} ${far[0]} i∞ から ${c} ${far[1]} i∞ まで）`,
      formula: `${s} = ${c} + iu と置いて ${vertical.up ? '' : '−'}i ∫_{−∞}^{∞} f(${c} + iu) du（実数の区間の上の積分ではない。直線を左右に動かしても、間に f の特異点が無く遠くで f が 0 に近づくなら同じ値）`,
    }
  }
  // |z|<1 の上の dA(z)・dz∧dz̄ など、複素平面の領域の上の面積分（値の側と同じ読み。complexVolume.ts）
  const planar = head.sub === null || head.sup !== null ? null : planeIntegral(toks, head.k, regionOrientation(head.sub).sub)
  if (planar !== null) return complexRegionKind({ power: String(planar.power), whole: planar.whole }, ring)
  const complex = classifyComplex(head.sub === null ? head : { ...head, sub: regionOrientation(head.sub).sub }, span, regions, multi)
  if (complex) return { ...complex, formula: complex.formula + ring }
  if (head.sub === null && head.sup === null) {
    // P dx + Q dy: 続く ± の項にも、微分の印がある
    const rest = toks.slice(span.next)
    const stop = rest.findIndex((t) => t === '=' || t === '\\int')
    const more = /^[+-]/.test(rest[0] ?? '') && (stop < 0 ? rest : rest.slice(0, stop)).some((t, k, v) => t === 'd' && /^([A-Za-z]|\\[a-z]+)$/.test(v[k + 1] ?? ''))
    if (more) return { kind: '不定積分（1 次形式）', region: '範囲なし', formula: '∫ ω = {F ∣ dF = ω}（全微分すると ω になる関数の全部）', undrawn: UNDRAWN_RANGELESS }
    return {
      kind: '不定積分',
      region: '範囲なし',
      formula: `∫ f ${dText} = {F ∣ F′ = f}（微分すると f になる関数の集合）`,
      undrawn: UNDRAWN_RANGELESS,
    }
  }
  if (head.sup !== null) {
    // 上下の端のある積分。中身が丸ごと、上下の端のある積分なら累次積分
    const depth = 1 + nestedIntegralChain(toks, head, span).length
    if (depth === 1) {
      return {
        kind: '定積分',
        region: '区間 [a, b]（1 次元の範囲）',
        formula: `∫_a^b f ${dText}（区間を曲線に曲げたものが線積分 ∫_C f ds）`,
      }
    }
    return {
      kind: `累次積分（${depth} 重）`,
      ...(depth > 3 ? { undrawn: undrawnText(depth) } : {}),
      region: `端で書いた ${depth} 次元の領域`,
      formula: `内側の定積分から順に計算する。領域の上の ${depth} 重積分と同じ値（フビニの定理。中身の大きさ |f| の積分が有限のとき）`,
    }
  }
  // 範囲（名前なら、その欄の中身）
  if (head.sub === null) return null
  let sub: Token[] = regionOrientation(head.sub).sub
  // 集合の境界の上の積分 ∮_{∂D}・∯_{∂V}（文書 11 の BD5）
  const bdToks = boundaryTokens(sub)
  if (bdToks !== null) return classifyBoundary(bdToks, regions, multi, span.vector, ds, ring)
  const name = regionNameOf(sub)
  if (name !== null) {
    const def = (regions[name] ?? '').trim()
    if (def === '' || def.includes('\\placeholder')) {
      // 集合の関数の定義 μ(A) = ∫_A … の A は、渡す集合（文書 41 の CG9）
      if (new RegExp(`^(?:\\\\?[A-Za-z]+)(?:_\\w|_\\{\\w+\\})?(?:\\\\left)?\\(${name}(?:\\\\right)?\\)=`).test(joinToks(toks).replace(/\s+/g, ''))) {
        return { kind: '渡した集合の上の積分', region: `${regionLabel(name)} は、この行の関数に渡す集合（μ([0, 1]) のように使う）`, formula: '中身を、渡した集合の上で積む' }
      }
      if (DEFINED_PATHS.has(name) && (multi >= 2 || ds.includes('S'))) return { kind: '面積分', region: `ほかの行の曲面 ${regionLabel(name)}`, formula: '曲面の面積の要素 |S_u × S_v| du dv を掛けて積む' }
      if (DEFINED_PATHS.has(name)) return { kind: '線積分', region: `ほかの行の経路 ${regionLabel(name)}`, formula: '経路の向きに沿って積む' }
      return { kind: '範囲を書くと決まります', region: `${regionLabel(name)} の範囲（下の欄）がまだ空です（シートの行に ${regionLabel(name)}: … か ${regionLabel(name)} = {…} の定義があれば、その集合を使います）`, formula: '集合 {(x, y) | 条件} か、媒介変数表示 {(x(t), y(t)) | a ≤ t ≤ b} で書けます' }
    }
    sub = tokenize(def)
  }
  // ℂ・ℂⁿ の領域の上の、面積・体積での積分（dz・dz̄ の線積分は classifyComplex）
  const plane = span.vector || !ds.every((v) => /^(?:A|V|m|x|y|\\mu|\\lambda)$/.test(v)) ? null : complexDomain(sub)
  if (plane !== null) return complexRegionKind(plane, ring)
  const pair = multi === 2 && !span.vector ? twoPaths(sub, toks, head.k, span) : null
  if (pair !== null) return pair
  // 曲線を横切る F · n ds の曲線は、F · dr と同じ平面の曲線
  const across = span.vector && span.vars.length === 1 && span.vars[0] === 'n'
  const rt = regionTokens(sub, across ? ['r'] : span.vars, multi)
  const { parts } = splitSetOps(rt)
  const unionNote = parts.length > 1 ? '（∪・∩・∖ でつないだ範囲）' : ''
  const part = parts[0]
  // 範囲の次元 k・点の成分の数 n・書き方
  let k: number
  let n: number
  let how: 'box' | 'set' | 'equation' | 'param'
  let params: string[] = []
  // 媒介変数のトークン（d の後の文字と比べる。\theta など）
  let raw: string[] = []
  const point = setPoint(part)
  if (point === null) {
    // 区間の直積 [a, b] × [c, d]
    const factors = splitTop(part, (t) => t === '\\times').map((f) => plainText(f))
    const boxes = factors.length
    const same = factors.every((f) => f === factors[0])
    // 1 つの文字の dx で積む [0,1]^n（letterBox）は、x_1, …, x_n の重積分
    if (parts.length === 1 && !span.vector && span.vars.length === 1 && /^[a-z](?:_1)?$/.test(span.vars[0]) && (boxes > 1 || topLevel(part).some((top, j) => top && part[j] === '^'))) {
      const x = span.vars[0][0]
      return { kind: '箱の上の重積分', region: same ? `箱 ${factors[0]}${boxes > 1 ? `^${boxes}` : ''}（${x} = (${x}_1, ${x}_2, …) の成分が、どれも同じ区間を動く）` : `箱 ${factors.join('×')}（${x} = (${x}_1, ${x}_2, …) の成分が、順にこの区間を動く）`, formula: '1 変数ずつの積・和に分かれる式は、分けて積む（分かれなければ重積分）', undrawn: UNDRAWN_BOX }
    }
    // 同じ区間のくり返し [0,1]^4 は 4 個
    const times = (f: Token[]) => Number(/(?:\]|\\rbrack|\\mathbb\{?R\}?)\^\{?(\d+)\}?$/.exec(f.join('').replace(/\s+/g, ''))?.[1] ?? 1)
    n = splitTop(part, (t) => t === '\\times').reduce((s, f) => s + times(f), 0)
    k = n
    how = 'box'
  } else {
    const comps = splitTop(stripParens(point), (t) => t === ',')
    const open = part[0] === '\\left' ? 2 : 1
    const inner = part.slice(open, part.length - open)
    const cond = splitTop(inner, (t) => t === '\\mid' || t === '|' || t === ':' || t === '\\vert' || t === '\\colon').slice(1).flat()
    const eqs = splitTop(cond, (t) => t === ',').reduce((s, p) => s + splitTop(p, (t) => t === '=').length - 1, 0)
    n = comps.length
    // 番号の付いた変数 x_1 も、変数 1 つ
    const numbered = (c: Token[]) => /^[A-Za-z](?:_\{?\d+\}?)?$/.test(c.join(''))
    if (comps.every(numbered)) {
      params = comps.map((c) => c.join('').replace(/[{}]/g, ''))
      how = eqs > 0 ? 'equation' : 'set'
    } else {
      const isName = (t: Token) => (/^[A-Za-z]$/.test(t) && t !== 'e' && t !== 'i' && t !== 'd') || PARAM_GREEK.has(t)
      const inCond = new Set(cond.filter(isName))
      raw = [...new Set(comps.flat().filter((t) => inCond.has(t)))]
      params = raw.map((t) => PARAM_SYMBOL[t] ?? t)
      how = 'param'
    }
    k = params.length - eqs
  }
  const shape = shapeOf(k, n)
  const region =
    (how === 'box'
      ? k === 1 ? shape : `区間の直積（${shape}）`
      : how === 'set'
        ? `集合 {(${params.join(', ')}) | 不等式} で書いた${shape}`
        : how === 'equation'
          ? `等式で書いた${shape}（集合の書き方。媒介変数を使わない）`
          : `媒介変数表示の${shape}（媒介変数 ${params.join(', ')}）`) + unionNote
  const coordD = ds.length > 0 && ds.every((v) => COORD_LETTERS.has(v)) && how !== 'box' && how !== 'set'
  const paramD = how === 'param' && span.vars.length > 0 && span.vars.every((v) => raw.includes(v))
  const divergence = body[0] === '\\nabla' && body[1] === '\\cdot'
  if (k <= 0) return { kind: '範囲が点', region, formula: '大きさ 0 の範囲の上の積分は 0' }
  if (paramD) {
    return { kind: '媒介変数についての積分', region, formula: `∫ f ${dText}（媒介変数の範囲の上の、ふつうの重積分。長さ・面積の要素 |r′|・|r_u × r_v| は掛けない）${ring}` }
  }
  if (k === 1 && n === 1) return { kind: '定積分', region, formula: `区間の上の ∫ f ${dText}${ring}` }
  if (k === 1) {
    if (across) {
      return {
        kind: 'ベクトル場の流束（曲線を横切る量）',
        region,
        formula: `∮_C F · n ds = ∮_C P dy − Q dx（F = (P, Q) の法線成分 F · n を弧長で積分したもの。閉じた曲線の n は外向きで、∬_D div F dA と等しい）${ring}`,
      }
    }
    if (span.vector) {
      return {
        kind: 'ベクトル場の線積分',
        region,
        formula: `∫_C F · dr = ∫_a^b F(r(t)) · r′(t) dt（F の接線成分 F · T を弧長で積分したもの。C の向きを逆にすると符号が変わる）${ring}`,
      }
    }
    if (coordD) {
      return {
        kind: '座標についての線積分（P dx + Q dy の形）',
        region,
        formula: `∫_C P dx = ∫_a^b P(r(t)) x′(t) dt（向きのある線積分。P dx + Q dy + R dz は (P, Q, R) · dr と同じ）${ring}`,
      }
    }
    return {
      kind: 'スカラー場の線積分（弧長についての線積分）',
      region,
      formula: `∫_C f ds = ∫_a^b f(r(t)) |r′(t)| dt（向きに依らない。f = 1 なら C の長さ。C が x 軸の区間なら定積分）${ring}`,
    }
  }
  if (k === 2 && n === 2) {
    return {
      kind: '2 重積分（平面の領域の上の積分）',
      region,
      formula:
        how === 'param'
          ? `∬_D f dA = ∬ f(r(u, v)) |det J| du dv（変数変換。J は r のヤコビ行列。極座標なら |det J| = r）${ring}`
          : `∬_D f dA（f = 1 なら D の面積。条件から累次積分にして計算する）${ring}`,
    }
  }
  if (k === 2) {
    if (span.vector) {
      return {
        kind: 'ベクトル場の面積分',
        region,
        formula: `∬_S F · dS = ∬ F(r(u, v)) · (r_u × r_v) du dv（F の法線成分 F · n を面積で積分したもの。法線の向きを逆にすると符号が変わる）${ring}`,
      }
    }
    if (coordD) {
      return {
        kind: '座標についての面積分（f dx dy の形）',
        region,
        formula: `∬_S f dx dy = ∬ f(r(u, v)) (r_u × r_v)_z du dv（向きのある面積分。曲面を xy 平面に映した、符号付きの面積で積分する）${ring}`,
      }
    }
    return {
      kind: 'スカラー場の面積分（面積についての面積分）',
      region,
      formula: `∬_S f dS = ∬ f(r(u, v)) |r_u × r_v| du dv（向きに依らない。f = 1 なら S の面積。S が平面の領域なら 2 重積分）${ring}`,
    }
  }
  if (k === 3 && n === 3) {
    return {
      kind: divergence ? '3 重積分（体積分）: 発散 ∇ · F の体積分' : '3 重積分（体積分）',
      region,
      formula:
        (how === 'param' ? '∭_V f dV = ∭ f(r(u, v, w)) |det J| du dv dw（変数変換。球座標なら |det J| = ρ² sin φ）' : '∭_V f dV（f = 1 なら V の体積。条件から累次積分にして計算する）') +
        (divergence ? `。${THEOREM.gauss}で、V の境界の面の外向きの面積分 ∯_{∂V} F · dS と等しい` : ''),
    }
  }
  if (k === n) {
    return {
      kind: `${k} 重積分（${k} 次元の体積）`,
      region,
      formula: `f = 1 なら範囲の ${k} 次元の体積。球・楕円体・単体は公式で、ほかは内側の変数から順に積む（数値で求めた値には、誤差の目安を書く）${ring}`,
      undrawn: undrawnText(k),
    }
  }
  return { kind: `${k} 次元の範囲の上の積分`, region, formula: '4 次元以上の空間の中の曲線・曲面の上の積分は計算できません', undrawn: undrawnText(k) }
}

/**
 * 式の which 番目の積分（0 から。数え方は integralKinds と同じ。範囲の外なら最初の積分）を、グラフに描くための式にする。積分が無ければ null、描けない形なら error（理由）。
 * - 1 変数の定積分: 曲線と軸の間の面積（高さ 0 の面）
 * - 2 重積分（累次積分・領域の上の積分）: 領域の上の、高さが被積分関数の立体（体積が積分の値）。
 *   範囲が変数の式（1 ≤ x ≤ y）でも、条件をそのまま不等式として描くので、そのまま描ける
 * - 3 重積分: 領域の中を、被積分関数の値の色で塗る
 * - 線積分: 曲線が平面（xy・yz・zx 平面に平行な平面）の上にあれば、曲線の上に立てた、高さが被積分関数の幕（F · dr は接線の成分）。
 *   `color` なら、幕の代わりに曲線を値の色で塗る。平面の上に無い空間の曲線は、いつも値の色で塗る
 * - 曲面の上の面積分: 曲面を、被積分関数の値（F · dS は法線の成分 F · n）の色で塗る
 */
export function integralDisplay(
  latex: string,
  progress = 1,
  scale = 1,
  flat = true,
  color = false,
  evaluate?: NumberEval,
  which = 0,
  at?: number,
  xRange: [number, number] = [-5, 5],
  valueKind: IntegralValueKind = 'f',
): IntegralView | { error: string } | null {
  if (!hasIntegral(latex)) return null
  const zeta = /d\s*\\zeta(?![A-Za-z])/.test(latex) && !/(?<![\\A-Za-z])w/.test(latex)
  const toks = tokenize(zeta ? latex.replace(/\\zeta(?![A-Za-z])/g, 'w ') : latex)
  // 描くのは which 番目の積分（#198。範囲の外なら最初の積分）
  const { at: i, index, count, label } = integralAt(toks, which)
  if (i < 0) return null
  try {
    // 複素積分（文書 6 の Z1）は、z を横軸にした面積の図にはしない
    const multi = foldsOf(toks[i])
    const head = limitsAt(toks, i)
    const span = integrandSpan(toks, head.k, multi)
    if (head.sub !== null && head.sup === null && span.vars.length === 1 && !span.vector && letterBox(head.sub, span.vars[0], toks, span.next) !== null) return { error: UNDRAWN_BOX }
    // 複素平面の領域の上の面積分は、z = x + iy と置いた実の二重積分の図
    const planar = head.sub === null || head.sup !== null ? null : planeIntegral(toks, head.k, head.sub)
    if (planar !== null && planar.power > 1) return { error: `図はありません（実 ${2 * planar.power} 次元の範囲は、画面の 3 次元に描けません）` }
    if (planar?.real) {
      const view = integralView(tokenize(joinToks([...toks.slice(0, i), ...planar.real, ...toks.slice(planar.end)])), i, Math.min(1, Math.max(0, progress)), scale, flat, color, evaluate, { at, xRange, drawn: false }, valueKind)
      const times = planar.factor.length > 0 ? `。値は、この体積の ${plainText(planar.factor).replace(/[()\s]/g, '')} 倍（形式を dx dy に直した係数）` : ''
      return { ...view, note: `z = x + iy と置いた図（高さを描くのは、f の値が実数の所だけ）。${view.note}${times}`, target: { index, count, label } }
    }
    if (classifyComplex(head, span, REGIONS, multi)) {
      // 複素積分（文書 6 の Z4）: 経路・特異点・途中までの値は、行の計算の結果（MeshResult::contour）から画面が描く。
      // 図の行そのものは、被積分関数の下敷き z = f(x + iy)（偏角の色。2D 表示）
      if (!flat) return { error: '複素積分の図（複素平面の経路・特異点・途中までの値）は 2D 表示で描きます' }
      let inner = toks.slice(head.k, span.end)
      const own = span.vars[0]
      if (own !== 'z') {
        if (inner.includes('z')) return { error: `積分の文字のほかに z が残っているので、図を描けません（z の値を数で書いてください）` }
        inner = inner.map((t) => (t === own ? 'z' : t))
      }
      return { ...complexIntegralView(inner, span.arc === true), target: { index, count, label } }
    }
  } catch {
    // 書いている途中（下の道で誤りを出す）
  }
  try {
    const accum = { at, xRange, drawn: rowDrawsIntegral(toks, integralPositions(toks)[index]) }
    return { ...integralView(toks, i, Math.min(1, Math.max(0, progress)), scale, flat, color, evaluate, accum, valueKind), target: { index, count, label } }
  } catch (e) {
    if (e instanceof LatexError) return { error: e.message }
    throw e
  }
}

/**
 * 複素積分の図（文書 6 の Z4）の図の行: 被積分関数 f の z を x + iy にした陽関数 z = f(x + iy)。画面は偏角の色（complexMode 'arg'）で薄く敷く。
 * 経路・向き・特異点・途中までの値は、元の行の計算の結果（`contourView.ts`）から描くので、ここでは進み具合の変数の名前（経路の媒介変数 t）だけ
 */
function complexIntegralView(body: Token[], arc: boolean): IntegralView {
  return {
    latex: complexOfZ(body),
    note: arc
      ? '複素平面の経路（矢印は向き）と、途中までの積分 ∫ f |dz| の値の軌跡。下敷きは被積分関数 f(z) の偏角の色'
      : '複素平面の経路（矢印は向き）・特異点と留数・途中までの積分 ∫ f dz の値の軌跡。下敷きは被積分関数 f(z) の偏角の色',
    sweep: 't',
    complex: true,
  }
}

/**
 * 式 f(z) の z を複素数 x + iy として読んだ陽関数 z = f(x + iy) の LaTeX（文書 6 の Z4 の下敷き・Z6 の ⚙）。
 * 空の式は f = 1。z は波括弧で囲んで入れる（e^z の上付きが 1 字分だけにならないように）
 */
function complexOfZ(body: Token[]): string {
  const keep = body.filter((t) => !SPACES.has(t) && t !== ' ')
  const f = keep.length === 0 ? ['1'] : putLetter(keep, 'z', ['{', ...tokenize('\\left(x+iy\\right)'), '}'])
  return `z=\\left(${joinToks(f)}\\right)`
}

/** 式の中で「z を複素数として読む」とき、使ってよい @ の命令（和・積。積分・写像・軌跡などの命令の行は f(z) ではない） */
const COMPLEX_Z_COMMANDS = new Set(['sum', 'prod'])

/**
 * ⚙「z を複素数 x + iy として読む」（文書 6 の Z6）: 行 f(z) を、計算エンジンに渡す z = f(x + iy) の LaTeX にする。
 * 効かない行なら null: `=`・不等式・論理・集合の記号がある、括弧の外の `,` がある（組・連立）、z を使わない、
 * 座標の x・y も使う（3 変数の関数 f(x, y, z) は今のまま）、積分の行、和・積のほかの命令（写像 z ↦ f(z)・軌跡など）の行。
 * 式の欄の文字は変えず、渡す文字列だけをこれにする
 */
export function complexZLatex(latex: string): string | null {
  if (latex.trim() === '' || hasIntegral(latex)) return null
  let text: string
  try {
    text = latexToText(latex)
  } catch {
    return null
  }
  if (/[=<>≤≥≠;|∧∨¬⇒⇐⇔⊕⊼⊽∩∪∖△∈∉∋⊤⊥∅ℝℤℕℂℚ⦃⦄ᶜ∁∂↦]/.test(text)) return null
  for (const m of text.matchAll(/@([A-Za-z]+)/g)) if (!COMPLEX_Z_COMMANDS.has(m[1])) return null
  const topComma = (s: string) => {
    let depth = 0
    for (const c of s) {
      if (c === '(' || c === '[' || c === '{' || c === '⟦') depth++
      else if (c === ')' || c === ']' || c === '}' || c === '⟧') depth--
      else if (c === ',' && depth === 0) return true
    }
    return false
  }
  // 組 (z, 1) の点も f(z) ではない
  const t = text.trim()
  if (topComma(t) || (/^\(.*\)$/s.test(t) && topComma(t.slice(1, -1)))) return null
  const toks = tokenize(latex)
  const used = bareLetters(toks)
  if (!used.has('z') || used.has('x') || used.has('y')) return null
  return complexOfZ(toks)
}

/**
 * 行が「y = 積分」か「F(x) = 積分」だけで、その行がもう累積関数のグラフ y = F(x) を描いているか（2D 表示。#167）。
 * 行に積分のほかの項があれば、行のグラフは F ではない
 */
function rowDrawsIntegral(toks: Token[], p: { at: number; end: number } | undefined): boolean {
  if (!p) return false
  const from = isWayMark(toks[p.at - 1]) ? p.at - 1 : p.at
  const keep = (ts: Token[]) => ts.filter((t) => !SPACES.has(t) && t !== ' ')
  if (keep(toks.slice(p.end)).length > 0) return false
  const head = keep(toks.slice(0, from)).join(' ')
  return head === 'y =' || /^[A-Za-z] (?:\\left \( x \\right \)|\( x \)) =$/.test(head)
}

/** 累積関数の図の指定: 端の x に入れる数 at（無ければ累積関数の形は描けない）・横の表示範囲・行がもう F のグラフを描いているか */
interface AccumOptions {
  at?: number
  xRange: [number, number]
  drawn: boolean
}

/** 1 文字の名前 from に、字句の並び to を入れる（添字の一部・添字の付いた名前は変えない。renameLetter と同じ見分け方） */
function putLetter(ts: Token[], from: string, to: Token[]): Token[] {
  // 名前 1 つ（x_0 も）を入れるなら、積のままで引数に読まれる
  if (!BARE_COORDINATES.has(to[0] ?? '') || (to.length > 1 && to[1] !== '_')) ts = wrapBareArguments(ts, (t) => t === from)
  return ts.flatMap((t, k) => (t === from && ts[k + 1] !== '_' && ts[k - 1] !== '_' && !(ts[k - 1] === '{' && ts[k - 2] === '_') ? to : [t]))
}

/** 数だけの式なら、その数の書き方にそろえる（\left(3\right) → 3） */
function tidyNumber(ts: Token[]): Token[] {
  const n = plainNumber(joinToks(ts))
  return n === null ? ts : tokenize(numTex(n))
}

/**
 * 端に横の座標 x がある 1 変数の積分（累積関数 F(x) = ∫_a^x f(t) dt。#167）か。
 * 端に x があり、ほかの座標（y・z）が端にも中身にも無いとき。中身の x（∫_0^x f(x, t) dt）もよい
 */
function accumulates(lo: Token[], hi: Token[], body: Token[], v: string): boolean {
  const ends = bareLetters([...lo, ...hi])
  const inBody = bareLetters(body)
  return v !== 'x' && ends.has('x') && !['y', 'z'].some((c) => c !== v && (ends.has(c) || inBody.has(c)))
}

/** 累積関数の形の端と中身の x に、数 at を入れる（at が負なら括弧付きの数。端が数だけになれば、数の書き方にそろえる） */
function putAt(lo: Token[], hi: Token[], body: Token[], at: number) {
  const n = tokenize(at < 0 ? numTex(at) : `\\left(${numTex(at)}\\right)`)
  return { lo: tidyNumber(putLetter(lo, 'x', n)), hi: tidyNumber(putLetter(hi, 'x', n)), body: putLetter(body, 'x', n) }
}

/** 1 変数の積分の記号（\int と、同じ意味の \intop・\smallint） */
const SINGLE_INTEGRALS = new Set(['\\int', '\\intop', '\\smallint'])

/**
 * 1 文字の名前として使っている文字（x_1・t_{2} の x・t、a_x の x のような添字の一部は除く）。
 * 積分の変数でない座標 x, y, z が残っているかを調べるのに使う（x_1 は座標の x ではない。#199）
 */
function bareLetters(ts: Token[]): Set<string> {
  const inSub = new Array<boolean>(ts.length).fill(false)
  for (let k = 0; k < ts.length; k++) {
    if (ts[k] !== '_') continue
    if (k > 0) inSub[k - 1] = true // 添字の付いた名前の本体（x_1 の x）
    if (ts[k + 1] !== '{') {
      inSub[k + 1] = true
      continue
    }
    let depth = 0
    for (let j = k + 1; j < ts.length; j++) {
      if (ts[j] === '{') depth++
      else if (ts[j] === '}' && --depth === 0) break
      inSub[j] = true
    }
  }
  return new Set(ts.filter((t, k) => !inSub[k] && /^[A-Za-z]$/.test(t)))
}

/** 式の中の、添字でも添字付きの名前でもない 1 文字の名前（complexRow.ts） */
export function bareLettersOf(latex: string): Set<string> {
  return bareLetters(tokenize(latex))
}

/** 1 文字の名前 from を to に付け替える（添字の一部・添字の付いた名前は変えない） */
function renameLetter(ts: Token[], from: string, to: string): Token[] {
  if (!BARE_COORDINATES.has(to)) ts = wrapBareArguments(ts, (t) => t === from)
  return ts.map((t, k) => (t === from && ts[k + 1] !== '_' && ts[k - 1] !== '_' && !(ts[k - 1] === '{' && ts[k - 2] === '_') ? to : t))
}

/** 式に使っていない 1 文字の名前（積分の変数を付け替えるとき） */
function freshLetter(ts: Token[], avoid: string[] = []): string {
  const used = new Set([...ts, ...avoid])
  return ['t', 's', 'u', 'w', 'r', 'q', 'p', 'v', 'm', 'n'].find((c) => !used.has(c)) ?? 'τ'
}

/**
 * 式全体が 1 組の括弧 ( … )・\left( … \right) で囲まれていれば、その中身。そうでなければ null
 * （累次積分の内側を括弧で囲んだ形 ∫_0^1 (∫_0^x y dy) dx。#197）
 */
function unwrapWhole(ts: Token[]): Token[] | null {
  const n = ts.length
  const open = (t: Token) => t === '(' || t === '[' || t === '\\lbrack'
  const expectedClose = (t: Token, u: Token) => t === '(' ? u === ')' : u === ']' || u === '\\rbrack'
  if (n >= 4 && ts[0] === '\\left' && open(ts[1]) && ts[n - 2] === '\\right' && expectedClose(ts[1], ts[n - 1])) {
    let depth = 0
    for (let k = 0; k < n; k++) {
      if (ts[k] === '\\left') depth++
      else if (ts[k] === '\\right' && --depth === 0 && k !== n - 2) return null
    }
    return ts.slice(2, n - 2)
  }
  if (n >= 2 && open(ts[0]) && expectedClose(ts[0], ts[n - 1])) {
    let depth = 0
    for (let k = 0; k < n; k++) {
      if (ts[k] === '\\left' || ts[k] === '\\right') {
        depth += ts[k] === '\\left' ? 1 : -1
        k++
      } else if (['(', '[', '\\lbrack', '{'].includes(ts[k])) depth++
      else if ([')', ']', '\\rbrack', '}'].includes(ts[k])) depth--
      if (depth === 0 && k !== n - 1) return null
    }
    return ts.slice(1, n - 1)
  }
  return null
}

/** 本体が丸ごと定積分であるとき、空白や囲みを除いた位置と範囲を返す。 */
function nestedBoundedIntegral(body: Token[]) {
  let offset = 0
  let end = body.length
  while (SPACES.has(body[offset])) offset++
  while (end > offset && SPACES.has(body[end - 1])) end--
  let tokens = body.slice(offset, end)
  for (let inner = unwrapWhole(tokens); inner; inner = unwrapWhole(tokens)) {
    offset += tokens[0] === '\\left' ? 2 : 1
    let start = 0
    while (SPACES.has(inner[start])) start++
    offset += start
    tokens = inner.slice(start)
    while (SPACES.has(tokens.at(-1) ?? '')) tokens.pop()
  }
  if (!SINGLE_INTEGRALS.has(tokens[0])) return null
  const head = limitsAt(tokens, 0)
  if (!head.sub?.length || !head.sup?.length) return null
  try {
    const span = integrandSpan(tokens, head.k, 1)
    if (!span.vector && span.vars.length === 1 && tokens.slice(span.next).every((t) => SPACES.has(t))) return { tokens, head, span, offset }
  } catch {
    // 入力途中で内側の積分がまだ完成していない。
  }
  return null
}

/**
 * 積分の中身が、係数の付いた括弧の微分形式 `2(x\,dy-y\,dx)`・`\frac1{x^2+y^2}\left(-y\,dx+x\,dy\right)` なら、係数を項に配った字句（文書 36 の RG2）。
 * 括弧の後ろに積が続く・係数の中に d がある・足し算なら null
 */
function scaledForm(toks: Token[], i: number): Token[] | null {
  let k = i
  let depth = 0
  const negative = toks[i] === '-'
  if (negative) k++
  const from = k
  for (; k < toks.length; k++) {
    const t = toks[k]
    if (depth === 0 && (t === '(' || (t === '\\left' && toks[k + 1] === '('))) {
      const span = bracketSpan(toks, k, ['('])
      if (span === null) return null
      const parts = formParts(span.inner)
      if (parts === null) {
        k = span.next - 1
        continue
      }
      const coef = toks.slice(from, k).filter((x) => x !== ' ')
      while (coef.length > 0 && (SPACES.has(coef[coef.length - 1]) || coef[coef.length - 1] === '\\cdot')) coef.pop()
      if (coef.length === 0 && !negative) return null
      // 後ろに続くのは、項の終わりだけ
      let after = span.next
      while (SPACES.has(toks[after] ?? '') || toks[after] === ' ') after++
      if (after < toks.length && !['+', '-', '=', ',', ')', '}', ']', '\\right'].includes(toks[after]) && !RELATIONS.has(toks[after])) return null
      const lead: Token[] = coef.length > 0 ? ['\\left', '(', ...coef, '\\right', ')'] : []
      const flip = (s: '+' | '-') => (negative ? (s === '+' ? '-' : '+') : s)
      const spread = spreadForm(
        parts.map((p) => ({ ...p, sign: flip(p.sign) as '+' | '-' })),
        (c) => (c.length > 0 ? [...lead, '\\left', '(', ...c, '\\right', ')'] : lead.length > 0 ? lead : ['1']),
      )
      return [...toks.slice(0, i), ...spread, ...toks.slice(span.next)]
    }
    if (depth === 0 && (t === '+' || t === '-' || t === '=' || t === ',' || t === '&' || RELATIONS.has(t) || INTEGRALS.has(t) || differentialAt(toks, k))) return null
    if (t === '{' || t === '[') depth++
    else if (t === '}' || t === ']' || t === ')') {
      if (depth === 0) return null
      depth--
    } else if (t === '\\left') {
      const span = bracketSpan(toks, k, ['(', '[', '|', '\\lvert'])
      if (span === null) return null
      k = span.next - 1
    }
  }
  return null
}

/**
 * 積分の中身が、括弧で囲んだ微分形式（(−y dx + x dy)・\left( … \right)）なら、括弧を外した字句の並び。
 * 括弧の外に d が無く、中身が「P dx ± Q dy …」で終わるときだけ（(x + 1) dx は外さない。#130・#207）
 */
export function unwrapFormTokens(toks: Token[], i: number, multi: number): Token[] {
  toks = scaledForm(toks, i) ?? toks
  const plain = toks[i] === '('
  if (!plain && (toks[i] !== '\\left' || toks[i + 1] !== '(')) return toks
  // 対応する閉じ括弧
  let depth = 0
  let r = i
  for (; r < toks.length; r++) {
    const t = toks[r]
    if (plain) {
      if (t === '(' || t === '{' || t === '\\left') depth++
      else if ((t === ')' || t === '}' || t === '\\right') && --depth === 0) break
    } else if (t === '\\left') depth++
    else if (t === '\\right' && --depth === 0) break
  }
  if (r >= toks.length) return toks
  const after = plain ? r + 1 : r + 2
  // 括弧の外（後ろ）に d があれば、括弧はふつうの括弧（(x + 1) dx）
  try {
    const outer = integrandSpan(toks, i, multi)
    if (outer.end >= after) return toks
  } catch {
    // 括弧の外に d が無い
  }
  const inner = toks.slice(i + (plain ? 1 : 2), r)
  // 形式の名前・関数の微分の混じる (\omega+2\,df) は、括弧ごと計算エンジンへ
  const terms = signedTerms(inner.filter((t) => t !== ' '))
  if (terms.some((term) => !term.toks.some((_, k) => differentialAt(term.toks, k)) || term.toks.some((_, k) => FUNCTION_LETTER.test(differentialAt(term.toks, k)?.v ?? '')))) return toks
  let span
  try {
    span = integrandSpan(inner, 0, multi)
  } catch {
    return toks
  }
  let end = span.vars.length === 1 && COORD_LETTERS.has(span.vars[0]) ? formTerms(inner, span.next, span.vars[0]).next : span.next
  while (SPACES.has(inner[end] ?? '')) end++
  if (end !== inner.length) return toks
  return [...toks.slice(0, i), ...inner, ...toks.slice(after)]
}

/** 定積分の近似の方法（左端・右端・中点のリーマン和、台形則、シンプソン則） */
export type RiemannMethod = 'left' | 'right' | 'mid' | 'trap' | 'simpson'

export const RIEMANN_METHODS: { id: RiemannMethod; label: string; order: string }[] = [
  { id: 'left', label: '左端', order: 'O(1/n)' },
  { id: 'right', label: '右端', order: 'O(1/n)' },
  { id: 'mid', label: '中点', order: 'O(1/n²)' },
  { id: 'trap', label: '台形', order: 'O(1/n²)' },
  { id: 'simpson', label: 'シンプソン', order: 'O(1/n⁴)' },
]

/** 近似の図形（latex）・近似の値の式（sum）・正確な積分の式（exact） */
export interface RiemannView {
  latex: string
  sum: string
  exact: string
  /** 説明（「左端のリーマン和（n = 8）」） */
  label: string
  /** 実際に使った n（シンプソンは偶数に切り上げる） */
  n: number
  /** 下の端・上の端と、変数を x にした被積分関数（「この和を行にする」。上の端が下の端より大きいと分かるか、文字のときだけ） */
  parts?: { lo: string; hi: string; body: string }
}

/**
 * 1 変数の定積分 ∫_a^b f dx を、n 等分した近似で描く（学習用。計画のおすすめ 2）。
 * 図形は 1 つの集合: Δx = (b − a)/n、K = min(⌊(x − a)/Δx⌋, n − 1) として、
 * 長方形の高さ f(a + (K + c)Δx)（左端 c = 0・右端 c = 1・中点 c = 1/2）、台形は両端を結ぶ線分、シンプソンは 2 区間ごとの放物線
 * の、0 との間の領域 { (x, h, k) | a ≤ x ≤ b, min(0, F) ≤ h ≤ max(0, F), k = 0 }
 */
export function riemannDisplay(latex: string, method: RiemannMethod, nIn: number, which = 0, at?: number): RiemannView | { error: string } | null {
  if (!hasIntegral(latex)) return null
  try {
    const toks = tokenize(latex)
    // 近似するのは which 番目の積分（#198。範囲の外なら最初の積分）
    const i = integralAt(toks, which).at
    if (i < 0) return null
    // \intop・\smallint も \int と同じ（#195）
    if (!SINGLE_INTEGRALS.has(toks[i])) throw new LatexError('近似は、1 変数の定積分 ∫_a^b f dx で描けます')
    if (toks[i - 1] === '\\FP') throw new LatexError('有限部分（f.p.）の積分は、近似を描けません（限りなく大きくなる分を除いた値なので、長方形の和では近づけません）')
    if (toks[i - 1] === '\\PV') throw new LatexError('主値（PV）の積分は、近似を描けません（区間の中の特異点の両側を打ち消し合わせた値なので、長方形の和では近づけません）')
    const head = limitsAt(toks, i)
    if (head.sub === null || head.sup === null || head.sub.length === 0 || head.sup.length === 0) throw new LatexError('近似は、上下の端のある定積分で描けます')
    const span = integrandSpan(toks, head.k, 1)
    if (span.vector) throw new LatexError('近似は、値が数になる被積分関数で描けます')
    let body = toks.slice(head.k, span.end)
    if (body.length === 0) throw new LatexError('積分する式を書いてください')
    if (INTEGRALS.has(body[0])) throw new LatexError('近似は、1 変数の定積分（入れ子でないもの）で描けます')
    let v = span.vars[0]
    // 端に積分の変数と同じ名前があれば（∫_0^x x² dx）、中身の変数を付け替える（端の x は別のもの。積分の図と同じ。#194）
    if (bareLetters([...head.sub, ...head.sup]).has(v)) {
      const to = freshLetter(toks)
      body = renameLetter(body, v, to)
      v = to
    }
    // 端に x がある累積関数の形（#167）は、今の x₀ を入れた積分を近似する
    if (at !== undefined && accumulates(head.sub, head.sup, body, v)) {
      const put = putAt(head.sub, head.sup, body, at)
      head.sub = put.lo
      head.sup = put.hi
      body = put.body
    }
    const free = ['x', 'y', 'z'].find((c) => c !== v && (bareLetters(body).has(c) || bareLetters(head.sub!).has(c) || bareLetters(head.sup!).has(c)))
    if (free) throw new LatexError(`範囲か中身に、積分の変数でない ${free} があるので描けません`)
    /** 式に出てくる 1 文字（添字の付いた名前の文字も）。足す名前（Σ の添字など）と重ねない */
    const used = new Set([...body, ...head.sub, ...head.sup].filter((t) => /^[A-Za-z]$/.test(t)))
    let n = Math.max(1, Math.min(400, Math.round(nIn)))
    if (method === 'simpson' && n % 2 === 1) n += 1
    const paren = (x: string) => `\\left(${x}\\right)`
    const a = paren(joinToks(head.sub))
    const b = paren(joinToks(head.sup))
    const D = `\\frac{${b}-${a}}{${n}}`
    /**
     * 被積分関数の、点 p での値。字句を置き換えず、点での値 \left. f \right|_{t = p} にする
     * （中の Σ_{t=1}^3 の添字 t・添字の付いた名前 t_1 は、積分の変数ではないので変えない。#178・#207）
     */
    const f = (p: string) => `\\left.${paren(joinToks(body))}\\right|_{${v}=${p}}`
    // Σ の添字・図の座標の名前は、式に出てこない名前にする（利用者の k・j … を使っていても重ねない。#178）
    const spare = ['k', 'j', 'm', 'n', 'p', 'q', 'r', 's', 'l', 'g', 'h', 'w', 'y', 'z', 'a', 'b', 'c', 'u'].filter((c) => !used.has(c) && c !== v)
    const idx = spare[0] ?? 'k'
    const [h, kk] = ['y', 'z', 'w', 'h', 'q', 'p', ...spare].filter((c) => c !== v && !used.has(c) && c !== idx)
    const X = (c: string) => `${a}+${paren(c)}${D}`
    const K = `\\min\\left(\\left\\lfloor\\frac{${v}-${a}}{${D}}\\right\\rfloor,${n - 1}\\right)`
    let F: string
    let sum: string
    if (method === 'left' || method === 'right' || method === 'mid') {
      const c = method === 'left' ? '0' : method === 'right' ? '1' : '\\frac{1}{2}'
      F = f(X(`${K}+${c}`))
      sum = `${D}\\sum_{${idx}=0}^{${n - 1}}${f(X(`${idx}+${c}`))}`
    } else if (method === 'trap') {
      const x0 = X(K)
      F = `${f(x0)}+\\frac{${f(X(`${K}+1`))}-${f(x0)}}{${D}}${paren(`${v}-${paren(x0)}`)}`
      sum = `\\frac{${D}}{2}\\left(${f(a)}+${f(b)}\\right)+${D}\\sum_{${idx}=1}^{${n - 1}}${f(X(idx))}`
    } else {
      const P = `\\min\\left(\\left\\lfloor\\frac{${v}-${a}}{2${D}}\\right\\rfloor,${n / 2 - 1}\\right)`
      const [x0, x1, x2] = [X(`2${paren(P)}`), X(`2${paren(P)}+1`), X(`2${paren(P)}+2`)]
      const d = (p: string, q: string) => paren(`${v}-${paren(p)}`) + paren(`${v}-${paren(q)}`)
      F = `\\frac{${f(x0)}${d(x1, x2)}-2${f(x1)}${d(x0, x2)}+${f(x2)}${d(x0, x1)}}{2${paren(D)}^{2}}`
      sum = `\\frac{${D}}{3}\\left(${f(a)}+${f(b)}+4\\sum_{${idx}=1}^{${n / 2}}${f(X(`2${idx}-1`))}+2\\sum_{${idx}=1}^{${n / 2 - 1}}${f(X(`2${idx}`))}\\right)`
    }
    // 上の端 < 下の端（∫_1^0）でも、図は小さいほうから大きいほうまで（値は向きの分だけ符号が逆。#179）
    const [na, nb] = [plainNumber(joinToks(head.sub)), plainNumber(joinToks(head.sup))]
    const same = joinToks(head.sub).replace(/\s+/g, '') === joinToks(head.sup).replace(/\s+/g, '') || (na !== null && na === nb)
    const reversed = na !== null && nb !== null && na > nb
    const range = na !== null && nb !== null ? (reversed ? `${b}\\le ${v}\\le ${a}` : `${a}\\le ${v}\\le ${b}`) : `\\min\\left(${a},${b}\\right)\\le ${v}\\le\\max\\left(${a},${b}\\right)`
    const set = `\\left\\{\\left(${v},${h},${kk}\\right)\\mid ${range},\\min\\left(0,${F}\\right)\\le ${h}\\le\\max\\left(0,${F}\\right),${kk}=0\\right\\}`
    const exact = `\\int_{${joinToks(head.sub)}}^{${joinToks(head.sup)}}${joinToks(body)}\\,d${v}`
    const name = RIEMANN_METHODS.find((m) => m.id === method)!.label
    const base = method === 'trap' ? `台形則（n = ${n}）` : method === 'simpson' ? `シンプソン則（n = ${n}）` : `${name}のリーマン和（n = ${n}）`
    // 上下の端が同じなら、積分も近似も 0（つぶれた図は出さない）
    if (same) return { latex: '', sum: '0', exact: '0', label: `${base}: 上下の端が同じなので 0`, n }
    const label = reversed ? `${base}: 上の端が下の端より小さいので、値は面積の符号を逆にしたもの（左端・右端は積分の向きで、下の端の側が左端）` : base
    const parts = reversed ? undefined : { lo: joinToks(head.sub), hi: joinToks(head.sup), body: joinToks(v === 'x' ? body : renameLetter(body, v, 'x')) }
    return { latex: set, sum, exact, label, n, parts }
  } catch (e) {
    if (e instanceof LatexError) return { error: e.message }
    throw e
  }
}

/**
 * 数を LaTeX に書く（有効数字 12 桁。小さい区間の途中 0.0000002 を 0 に丸めない。#193）。
 * 指数表記 2e-7 は e がネイピア数と読まれるので、小数で書く
 */
const numTex = (v: number) => {
  const x = Number(v.toPrecision(12))
  let r = String(x)
  const m = /^(-?)(\d+)(?:\.(\d+))?e([+-]\d+)$/.exec(r)
  if (m) {
    const digits = m[2] + (m[3] ?? '')
    const point = m[2].length + Number(m[4])
    r = point <= 0 ? `${m[1]}0.${'0'.repeat(-point)}${digits}` : point >= digits.length ? m[1] + digits + '0'.repeat(point - digits.length) : `${m[1]}${digits.slice(0, point)}.${digits.slice(point)}`
  }
  return r.startsWith('-') ? `\\left(${r}\\right)` : r
}

/**
 * 条件の中の「下の端 ≤ 変数 ≤ 上の端」を探す（names の順に、端にほかの変数を含まないものを優先）。
 * 見つかれば、その変数・条件の位置・両端（parts は、その変数の範囲を書いている条件の番号。薄切り（IV7）で外す）
 */
type Sweep = { name: string; lo: Token[]; hi: Token[]; with: (hi: Token[]) => Token[]; parts: number[] }

function findSweep(cond: Token[], names: string[]): Sweep[] {
  const parts = splitTop(cond, (t) => t === ',')
  const found: Sweep[] = []
  const LESS = ['<', '\\lt', '\\le', '\\leq', '\\leqslant', '\\leqq']
  const MORE = ['>', '\\gt', '\\ge', '\\geq', '\\geqslant', '\\geqq']
  const join = (ps: Token[][]) => ps.flatMap((p, k) => (k === 0 ? p : [',', ...p]))
  /** 片側だけの条件（0 ≤ x・x ≤ 1・x ≥ 0・1 ≥ x）: 変数ごとの下の端・上の端と、その条件の位置 */
  const lower = new Map<string, { part: number; lo: Token[] }>()
  const upper = new Map<string, { part: number; hi: Token[] }>()
  parts.forEach((p, k) => {
    const pieces = splitTop(p, (t) => RELATIONS.has(t))
    const rels = p.filter((t) => RELATIONS.has(t))
    const less = rels.every((r) => LESS.includes(r))
    const more = rels.every((r) => MORE.includes(r))
    if (pieces.length === 3 && (less || more) && pieces[1].length === 1 && names.includes(pieces[1][0])) {
      // 下 ≤ 変数 ≤ 上（上 ≥ 変数 ≥ 下 も同じ）
      const [lo, hi] = less ? [pieces[0], pieces[2]] : [pieces[2], pieces[0]]
      const name = pieces[1][0]
      found.push({ name, lo, hi, with: (h) => join(parts.map((q, j) => (j === k ? [...lo, '\\le', name, '\\le', ...h] : q))), parts: [k] })
      return
    }
    if (pieces.length !== 2 || !(less || more)) return
    const [a, b] = pieces
    const one = (ts: Token[]) => ts.length === 1 && names.includes(ts[0])
    // a < 変数 なら下の端 a、変数 < b なら上の端 b（> なら逆）
    if (one(b) && !one(a)) {
      if (less) lower.set(b[0], { part: k, lo: a })
      else upper.set(b[0], { part: k, hi: a })
    } else if (one(a) && !one(b)) {
      if (less) upper.set(a[0], { part: k, hi: b })
      else lower.set(a[0], { part: k, lo: b })
    }
  })
  for (const [name, l] of lower) {
    const u = upper.get(name)
    if (!u || found.some((f) => f.name === name)) continue
    // 上の端の条件だけを「変数 ≤ 途中」に書き換える
    found.push({ name, lo: l.lo, hi: u.hi, with: (h) => join(parts.map((q, j) => (j === u.part ? [name, '\\le', ...h] : q))), parts: [l.part, u.part] })
  }
  const free = (f: Sweep) => ![...f.lo, ...f.hi].some((t) => names.includes(t))
  return names.flatMap((n) => found.filter((f) => f.name === n)).sort((a, b) => Number(free(b)) - Number(free(a)))
}

/** 数だけの端（3・2\\pi・\\frac{\\pi}{2}・-1.5 など）の値。式なら null */
function plainNumber(latex: string): number | null {
  const t = latex.replace(/\s+/g, '').replace(/^\\left\((.*)\\right\)$/, '$1')
  const frac = /^(-?)\\frac\{(.+)\}\{(.+)\}$/.exec(t)
  if (frac) {
    const [n, d] = [plainNumber(frac[2]), plainNumber(frac[3])]
    return n === null || d === null || d === 0 ? null : (frac[1] ? -1 : 1) * (n / d)
  }
  const m = /^(-?)(\d+(?:\.\d+)?|\.\d+)?(\\pi)?$/.exec(t)
  if (!m || (m[2] === undefined && m[3] === undefined)) return null
  return (m[1] ? -1 : 1) * (m[2] === undefined ? 1 : Number(m[2])) * (m[3] ? Math.PI : 1)
}

/** 「下の端 + s (上の端 − 下の端)」（両端が数なら、計算した数） */
const between = (lo: Token[], hi: Token[], s: number): string => {
  const [a, b] = [joinToks(lo), joinToks(hi)]
  if (s >= 1) return b
  const [na, nb] = [plainNumber(a), plainNumber(b)]
  if (na !== null && nb !== null) return numTex(na + s * (nb - na))
  return `\\left(${a}\\right)+${numTex(s)}\\left(\\left(${b}\\right)-\\left(${a}\\right)\\right)`
}

/** 展開してはじめて x, y が出てくる記号（∇ · 𝐅・定義したベクトル場の名前）。被積分関数の曲面にはしない */
const OPAQUE_BODY = new Set(['\nabla', '\vec', '\mathbf', '\boldsymbol', '\mathbb'])

/**
 * 被積分関数の曲面 z = f(x, y)（文書 12 の IV6）。from の 2 つの変数を x・y に読み替える（2 重積分の立体と同じ座標）。
 * 展開の要る記号（∇・𝐅）や、読み替えた後に z が残る中身は描かない（undefined）
 */
function integrandSurface(body: Token[], from: string[]): string | undefined {
  if (body.length === 0 || body.some((t) => OPAQUE_BODY.has(t))) return undefined
  const to = new Map(from.map((n, k) => [n, 'xy'[k]]))
  const out = body.map((t) => to.get(t) ?? t)
  if (out.includes('z')) return undefined
  return `z=${joinToks(out)}`
}

/**
 * 2 重積分の薄切り（文書 12 の IV7）: 進み具合の変数 sw（外側の変数 x）の位置 x₀ と、断面積 A(x) = ∫ f(x, y) dy の式を作る関数。
 * 内側の積分は、領域の条件から x の範囲の条件を外し、残りの x に数を入れた 1 変数の積分（累次積分なら ∫_c^d、集合で書いた領域なら
 * ∫_{\{y | 残りの条件\}}。集合は c > d の所が空なので、端の形でも集合のまま）。x の範囲の端が数でなければ（1 ≤ x ≤ y）断面積を出せない
 */
function sectionOf(names: string[], cond: Token[], body: Token[], sw: Sweep | undefined, progress: number, iterated: boolean, evaluate?: NumberEval): IntegralSection | undefined {
  if (!sw) return undefined
  const other = names.find((n) => n !== sw.name)!
  const cannot = { variable: sw.name, error: `この範囲は断面積を出せません（内側の範囲を c ≤ ${other} ≤ d の形で書くと出せます）` }
  const num = (ts: Token[]) => {
    if (ts.some((t) => names.includes(t))) return null
    const s = joinToks(ts)
    const v = plainNumber(s) ?? evaluate?.(s) ?? null
    return v !== null && Number.isFinite(v) ? v : null
  }
  const [a, b] = [num(sw.lo), num(sw.hi)]
  if (a === null || b === null) return cannot
  const trim = (p: Token[]) => {
    let [s, e] = [0, p.length]
    while (s < e && (SPACES.has(p[s]) || p[s] === ' ')) s++
    while (e > s && (SPACES.has(p[e - 1]) || p[e - 1] === ' ')) e--
    return p.slice(s, e)
  }
  const rest = splitTop(cond, (t) => t === ',').filter((_, k) => !sw.parts.includes(k)).map(trim)
  if (!rest.some((p) => bareLetters(p).has(other))) return cannot
  const inner = iterated && rest.length === 1 ? findSweep(rest[0], [other]).find((f) => f.name === other) : undefined
  const areaAt = (to: Token[]) => {
    const put = (ts: Token[]) => putLetter(ts, sw.name, to)
    const f = joinToks(put(body))
    if (inner) return `\\int_{${joinToks(tidyNumber(put(inner.lo)))}}^{${joinToks(tidyNumber(put(inner.hi)))}}${f}\\,d${other}`
    const c = rest.map((p) => joinToks(put(p))).join(',')
    return `\\int_{\\left\\{${other}\\mid ${c}\\right\\}}${f}\\,d${other}`
  }
  const numToks = (x: number) => tokenize(x < 0 ? numTex(x) : `\\left(${numTex(x)}\\right)`)
  return {
    variable: sw.name,
    at: a + progress * (b - a),
    range: [a, b],
    area: (x: number) => areaAt(numToks(x)),
    formula: `A\\left(${sw.name}_0\\right)=${areaAt([sw.name, '_', '0'])}`,
    cannot: cannot.error,
  }
}

/** 被積分関数がベクトル場の演算（∇ · 𝐅）なら、その場 𝐅（矢印で添える）。ベクトル場の積分なら中身そのもの */
function fieldOf(body: Token[], vector: boolean): Token[] | null {
  // 定義した場の名前だけ（F・𝐅）なら、定義の行がもう矢印を描いているので、重ねない
  const nameOnly = (ts: Token[]) =>
    (ts.length === 1 && /^[A-Za-z]$/.test(ts[0])) || (ts.length === 4 && ['\\vec', '\\mathbf', '\\boldsymbol', '\\mathbb'].includes(ts[0]) && ts[1] === '{' && ts[3] === '}')
  if (vector) return nameOnly(body) ? null : body
  const k = body.findIndex((t, j) => t === '\\nabla' && body[j + 1] === '\\cdot')
  return k === 0 && !nameOnly(body.slice(2)) ? body.slice(2) : null
}

function integralView(
  toks: Token[],
  i: number,
  progress: number,
  scale: number,
  flat = true,
  color = false,
  evaluate?: NumberEval,
  accum?: AccumOptions,
  valueKind: IntegralValueKind = 'f',
): IntegralView {
  const multi = foldsOf(toks[i])
  const head0 = limitsAt(toks, i)
  // 曲線の上の (P dx + Q dy) の括弧は、計算と同じく外す（#207）
  if (head0.sub !== null && head0.sup === null && formIntegrandEnd(toks, head0.k) !== null) throw new LatexError('微分形式の名前・∧ のある積分は、まだ図にできません（値は計算します）。係数を書いた ∮ P dx + Q dy の形なら描けます')
  if (head0.sub !== null && head0.sup === null) toks = unwrapFormTokens(toks, head0.k, multi)
  const head = limitsAt(toks, i)
  let span = integrandSpan(toks, head.k, multi)
  let body = toks.slice(head.k, span.end)
  let region: IntegralRegion
  /** 上下の端のある積分の、変数ごとの端（外側から） */
  let bounds: { lo: Token[]; hi: Token[] }[] = []
  if (head.sub !== null && head.sup !== null) {
    // 上下の端のある積分（入れ子なら累次積分）: 外側の変数から順に、範囲を条件にする
    const names: string[] = []
    const cond: Token[] = []
    let lim = head
    bounds = []
    for (;;) {
      if (span.vector || lim.sub === null || lim.sup === null || lim.sub.length === 0 || lim.sup.length === 0) throw new LatexError('積分の範囲を書いてください（∫ の下と上）')
      if (names.length > 0) cond.push(',')
      let v = span.vars[0]
      // 積分の変数（ダミー）と同じ名前が、端か外側の積分の変数にもあるなら、中身の変数を付け替える
      // （∫_0^x x² dx の上の端の x・∫_0^1 ∫_0^x x dx dx の外側の x は、中身の x とは別のもの。#194・#207）
      if (names.includes(v) || bareLetters([...lim.sub, ...lim.sup]).has(v)) {
        const to = freshLetter(toks, names)
        body = renameLetter(body, v, to)
        v = to
      }
      names.push(v)
      bounds.push({ lo: lim.sub, hi: lim.sup })
      cond.push(...lim.sub, '\\le', v, '\\le', ...lim.sup)
      // 中身が丸ごと、上下の端のある積分なら、その中へ進む（括弧で囲んだ内側 (∫_0^x y dy) も。#197）
      const inner = nestedBoundedIntegral(body)
      if (!inner) break
      lim = inner.head
      span = inner.span
      body = inner.tokens.slice(lim.k, span.end)
    }
    region = { names, cond }
  } else if (head.sub !== null && boundaryTokens(regionOrientation(head.sub).sub) !== null) {
    // 集合の境界・曲面の縁の上の積分（文書 11 の BD7）: 境界の部分ごとの図と、向きの矢印
    if (body.length === 0) throw new LatexError('積分する式を書いてください')
    const v = span.vars[0]
    const forms =
      !span.vector && span.vars.length === 1 && COORD_LETTERS.has(v)
        ? [{ v, body }, ...formTerms(toks, span.next, v).terms.map((t) => ({ v: t.v, body: [...(t.sign === '-' ? ['-'] : []), ...toks.slice(t.from, t.end)] }))]
        : null
    return boundaryView(toks[i], head.sub, body, span.vector, forms, color)
  } else if (head.sub !== null) {
    region = integralRegion(head.sub, span.vars, multi)
  } else {
    throw new LatexError('不定積分は描けません（範囲のある積分を描きます）')
  }
  if (body.length === 0) throw new LatexError('積分する式を書いてください')
  if ('implicit' in region) {
    // 曲線の上の P dx + Q dy: 続く項もまとめて、接線の成分 P T_x + Q T_y を高さにする
    const v = span.vars[0]
    const forms =
      span.vars.length === 1 && COORD_LETTERS.has(v) && region.names.includes(v)
        ? [{ v, body }, ...formTerms(toks, span.next, v).terms.map((t) => ({ v: t.v, body: [...(t.sign === '-' ? ['-'] : []), ...toks.slice(t.from, t.end)] }))]
        : null
    return implicitView(region, body, span.vector, forms, color)
  }
  const paren = (ts: Token[] | string) => `\\left(${typeof ts === 'string' ? ts : joinToks(ts)}\\right)`
  const set = (point: string, cond: string) => `\\left\\{${point}\\mid ${cond}\\right\\}`
  // 媒介変数そのものを使う被積分関数（(t + 1, t²)）は、空間の場ではないので矢印の場を添えない
  const usesParams = !('names' in region) && body.some((t) => region.params.includes(t))
  const field = usesParams ? null : fieldOf(body, span.vector)
  /** 積分する経路・領域そのもの（範囲全体。名前で書いた範囲も、積分記号の下に直接書いた範囲も） */
  const pathExtra = (): IntegralExtra[] => {
    // 立体（3 重積分・媒介変数 3 つ）は、積分の図そのものが立体なので重ねない
    if ('names' in region ? region.names.length === 3 : region.params.length === 3) return []
    if ('names' in region && region.names.length === 1) {
      // 1 変数の区間: 横の軸の上の線分（変数の名前は x に読み替える）
      const n = region.names[0]
      const cond = joinToks(region.cond.map((t) => (t === n ? 'x' : t)))
      return [{ role: 'path', latex: set(paren('x,y,z'), `${cond},y=0,z=0`), label: '積分する区間' }]
    }
    const src =
      'names' in region
        ? set(paren(region.names.join(',')), joinToks(region.cond))
        : set(paren(region.comps.map(joinToks).join(',')), joinToks(region.cond))
    const latex = regionDisplayLatex(src)
    if (!latex) return []
    const label = 'names' in region ? (region.names.length === 1 ? '積分する区間' : '積分する領域') : region.params.length === 1 ? '経路' : region.params.length === 2 ? '積分する曲面・領域' : '積分する立体'
    return [{ role: 'path', latex, label }]
  }
  const fieldExtra = (): IntegralExtra[] => [...pathExtra(), ...(field ? [{ role: 'field' as const, latex: joinToks(field), label: 'ベクトル場' }] : [])]

  if ('names' in region) {
    const { names } = region
    if (span.vector) throw new LatexError('F · dr・F · dS の積分は、曲線・曲面を {(cos t, sin t) | 0 ≤ t ≤ 2π} の形で書いたものを描けます')
    if (new Set(names).size !== names.length) throw new LatexError('積分の変数の名前が重なっています')
    // 1 変数の定積分 ∫_a^b f dt: 符号の色分け・上端 < 下端・端に x のある累積関数（#167）
    if (names.length === 1 && bounds.length === 1 && SINGLE_INTEGRALS.has(toks[i])) {
      return singleView(toks, i, names[0], bounds[0], body, progress, scale, flat, evaluate, accum)
    }
    // 進み具合: 1 つの変数の範囲を「下の端 〜 途中」に縮める
    const sw = findSweep(region.cond, names)[0]
    let cond = region.cond
    if (sw && progress < 1) {
      cond = sw.with(tokenize(between(sw.lo, sw.hi, progress)))
    }
    const sym = ['\\int', '\\iint', '\\iiint'][names.length - 1] ?? '\\int'
    // 主値（PV）は、∫_a^b の形のまま途中の端にする（主値は範囲の集合の形では書けない）
    const partial = !sw
      ? undefined
      : isWayMark(toks[i - 1]) && names.length === 1
        ? `${wayLatex(toks[i - 1])}\\int_{${joinToks(sw.lo)}}^{${between(sw.lo, sw.hi, progress)}}${joinToks(body)}\\,d${names[0]}`
        : `${sym}_{${set(paren(names.join(',')), joinToks(cond))}}${joinToks(body)}\\,${names.map((n) => `d${n}`).join('\\,')}`
    const swept = { sweep: sw?.name, partial, extras: fieldExtra() }
    // 積分の変数でない座標 x, y, z が残っていると、1 つの図形にならない（∫_0^x … dt は x ごとに違う図形）
    const used = new Set([...bareLetters(body), ...bareLetters(cond)])
    const free = ['x', 'y', 'z'].find((n) => used.has(n) && !names.includes(n))
    if (free) throw new LatexError(`範囲か中身に、積分の変数でない ${free} があるので描けません（${free} が数なら描けます）`)
    // 足す座標の名前は、添字の付いた名前（x_1）の文字とも重ねない
    for (const t of [...body, ...cond]) if (/^[A-Za-z]$/.test(t)) used.add(t)
    /** 積分の変数でも式の中の文字でもない、足す座標の名前 */
    const extra = ['z', 'y', 'x', 'w', 'h', 'k', 'q', 'p'].filter((n) => !names.includes(n) && !used.has(n))
    const f = joinToks(body)
    const betweenZero = (h: string) => `\\min\\left(0,${f}\\right)\\le ${h}\\le\\max\\left(0,${f}\\right)`
    if (names.length === 1) {
      const [h, k] = [extra.find((n) => n !== 'z') ?? extra[0], extra.find((n) => n === 'z') ?? extra[1]]
      // 2D 表示: 横の軸の上に、縦（2 つ目の座標）の向きに高さ f の面。3D 表示: 線積分と同じく、横の軸の上に立てた高さ f（3 つ目の座標 z）の幕
      if (!flat) {
        return {
          latex: set(paren(`${names[0]},${h},${k}`), `${joinToks(cond)},${h}=0,${betweenZero(k)}`),
          note: '軸の上に立てた幕（高さが被積分関数。面積が積分の値。高さ 0 より下は負）',
          lift: true,
          ...swept,
        }
      }
      return {
        latex: set(paren(`${names[0]},${h},${k}`), `${joinToks(cond)},${betweenZero(h)},${k}=0`),
        note: '曲線と軸の間（面積が積分の値。軸より下は負）',
        ...swept,
      }
    }
    if (names.length === 2) {
      // 被積分関数の曲面（IV6）: 立体と同じ座標（外側の変数が x、内側が y）の z = f
      const surface = integrandSurface(body, names)
      // 薄切り（IV7）: 進み具合の位置 x₀ の断面（立体の条件に x = x₀ を足した集合）と、断面積 A(x) の式
      const section = sectionOf(names, region.cond, body, sw, progress, bounds.length === 2, evaluate)
      const sectionExtra: IntegralExtra[] =
        section && 'area' in section && progress > 0 && progress < 1
          ? [{ role: 'section', latex: set(paren(`${names.join(',')},${extra[0]}`), `${joinToks(region.cond)},${sw!.name}=${numTex(section.at)},${betweenZero(extra[0])}`), label: `断面（${section.variable} = ${Number(section.at.toPrecision(4))}）` }]
          : []
      return {
        latex: set(paren(`${names.join(',')},${extra[0]}`), `${joinToks(cond)},${betweenZero(extra[0])}`),
        note: '領域の上の、高さが被積分関数の立体（体積が積分の値。高さ 0 より下は負）',
        lift: true,
        ...(surface ? { surface, story: 'double' as const } : {}),
        ...swept,
        ...(section ? { section } : {}),
        extras: [...swept.extras, ...sectionExtra],
      }
    }
    // 値を色で塗る描き方（陰関数の F の値）は、名前を読み替えないので、変数を x, y, z に直す（断面の積分 A(c) も同じ形で頼む。SL6）
    const to = new Map(names.map((n, k) => [n, 'xyz'[k]]))
    const re = (ts: Token[]) => joinToks(ts.map((t) => to.get(t) ?? t))
    const cases = names.length === 3 ? `\\begin{cases}${re(body)}&${re(cond)}\\end{cases}=0` : undefined
    if (names.length === 3 && !body.some((t) => names.includes(t)) && !field) {
      // 被積分関数が定数なら、色で塗っても一色になって形が分からない。領域そのもの（境目の面）を描く
      return {
        latex: set(paren(names.join(',')), joinToks(cond)),
        note: '被積分関数が定数なので、領域を描く（体積 × 値が積分の値）',
        cases,
        ...swept,
      }
    }
    if (names.length === 3) {
      return {
        latex: cases!,
        note: '領域の中を、被積分関数の値の色で塗る',
        field: true,
        cases,
        ...swept,
      }
    }
    throw new LatexError('4 重以上の積分は描けません')
  }

  const { comps, params } = region
  const dim = comps.length
  if (params.length === 0) throw new LatexError('範囲の条件に、媒介変数の範囲（0 ≤ t ≤ 2π など）を書いてください')
  if (params.length > 3 || dim < 2 || dim > 3) throw new LatexError('この形の範囲の上の積分は描けません')
  // 進み具合: 最初の媒介変数の範囲を「下の端 〜 途中」に縮める
  const sweeps = findSweep(region.cond, params)
  const sw = sweeps.find((f) => f.name === params[0]) ?? sweeps[0]
  let cond = region.cond
  if (sw && progress < 1) {
    cond = sw.with(tokenize(between(sw.lo, sw.hi, progress)))
  }
  // 曲線の上の P dx + Q dy は、続く項も同じ曲線の上の積分にして足す
  const tail = span.vars.length === 1 && COORD_LETTERS.has(span.vars[0]) && params.length === 1 ? formTerms(toks, span.next, span.vars[0]) : { terms: [], next: span.next }
  const partialRegion = set(paren(comps.map(joinToks).join(',')), joinToks(cond))
  const partial = sw
    ? `${toks[i]}_{${partialRegion}}${joinToks(toks.slice(head.k, span.next))}${tail.terms.map((t) => `${t.sign}${toks[i]}_{${partialRegion}}${joinToks(toks.slice(t.from, t.next))}`).join('')}`
    : undefined

  // 媒介変数を、計算エンジンが読める u・v・t に付け替える（足す 1 つは、残った名前）
  // 曲線の幕は媒介変数 2 つの曲面なので u・v（t と u を混ぜると、計算エンジンは 3 つの媒介変数の立体として読む）
  const targets = params.length === 1 ? ['u', 'v'] : ['u', 'v', 't']
  const free = targets.filter((n) => !params.includes(n))
  const rename = new Map<Token, Token>()
  for (const p of params) {
    if (!targets.includes(p)) rename.set(p, free.shift()!)
  }
  const s = free.shift() ?? 't'
  const r = paren(comps.map(joinToks).join(','))
  /** 被積分関数の、点 r での値（\left. 中身 \right|_{x = …}。∇ × 𝐅 のように、展開してから点を入れる） */
  // 中身が名前だけ（定義した F・𝐅）か、∇ のように展開してはじめて x, y, z が出てくる式なら、点での値の形にする。
  // それ以外は、中身の x, y, z に点の成分を直接入れる
  const isOpaque = (body: Token[]) => body.some((t) => t === '\\nabla' || t === '\\vec' || t === '\\mathbf' || t === '\\boldsymbol' || t === '\\mathbb' || t === '\\operatorname') || (body.length === 1 && /^[A-Za-z]$/.test(body[0]))
  const opaque = isOpaque(body)
  const valueAt = (pt: string[], ts: Token[] = body) =>
    isOpaque(ts)
      ? `\\left.${joinToks(ts)}\\right|_{${pt.map((c, k) => `${'xyz'[k]}=${c}`).join(',')}}`
      : paren(substitute(ts, pt.map((c) => tokenize(c))))
  const value = valueAt(comps.map(joinToks))
  /** 被積分関数の曲面（IV6）にできない中身（展開の要る記号・定義した関数の名前だけ。x・y だけの中身はそのまま曲面にできる） */
  const opaqueSurface = opaque && !(body.length === 1 && (body[0] === 'x' || body[0] === 'y'))
  const range = `${joinToks(cond)},0\\le ${s}\\le 1`
  const finish = (latex: string) => joinToks(tokenize(latex).map((t) => rename.get(t) ?? t))

  // 今の点（掃いている媒介変数は途中の値、ほかの媒介変数は範囲の真ん中）と、そこでの矢印
  const extras: IntegralExtra[] = fieldExtra()
  if (sw) {
    const at = new Map<Token, string>()
    at.set(sw.name, paren(between(sw.lo, sw.hi, progress)))
    for (const p of params) {
      if (at.has(p)) continue
      const f = sweeps.find((x) => x.name === p)
      if (f) at.set(p, paren(between(f.lo, f.hi, 0.5)))
    }
    if (at.size === params.length && params.length < 3) {
      const put = (latex: string) => joinToks(tokenize(latex).flatMap((t) => (at.has(t) ? tokenize(at.get(t)!) : [t])))
      const point = comps.map((c) => put(joinToks(c)))
      const P = paren(point.join(','))
      extras.push({ role: 'point', latex: P, label: '今の点' })
      const arrow = (v: string) => `${P}+t${paren(v)}`
      const unit = (v: string) => `\\frac{${numTex(scale)}${paren(v)}}{\\left|${paren(v)}\\right|}`
      const deriv = (p: string) => `\\left.\\frac{\\partial}{\\partial ${p}}${r}\\right|_{${params.map((q) => `${q}=${at.get(q)}`).join(',')}}`
      // 被積分関数に媒介変数そのもの（F = (t + 1, t²)）があれば、それにも今の値を入れる
      const fAt = put(valueAt(point))
      if (params.length === 1) {
        const T = deriv(params[0])
        extras.push({ role: 'tangent', latex: arrow(unit(T)), label: '接線の向き r′' })
        if (span.vector) {
          extras.push({ role: 'vector', latex: arrow(`\\frac{${numTex(scale)}${fAt}}{\\left|${fAt}\\right|}`), label: 'F（向き）' })
          extras.push({ role: 'component', latex: arrow(`\\frac{${numTex(scale)}\\left(${fAt}\\cdot ${paren(T)}\\right)${paren(T)}}{\\left|${fAt}\\right|\\left|${paren(T)}\\right|^{2}}`), label: 'F の接線の成分（F · dr の F · T）' })
        }
      } else if (params.length === 2 && dim === 3) {
        const N = `${paren(deriv(params[0]))}\\times ${paren(deriv(params[1]))}`
        extras.push({ role: 'normal', latex: arrow(unit(N)), label: '法線の向き r_u × r_v' })
        if (span.vector) {
          extras.push({ role: 'vector', latex: arrow(`\\frac{${numTex(scale)}${fAt}}{\\left|${fAt}\\right|}`), label: 'F（向き）' })
          extras.push({ role: 'component', latex: arrow(`\\frac{${numTex(scale)}\\left(${fAt}\\cdot ${paren(N)}\\right)${paren(N)}}{\\left|${fAt}\\right|\\left|${paren(N)}\\right|^{2}}`), label: 'F の法線の成分（F · dS の F · n）' })
        }
      }
    }
  }
  const swept = { sweep: sw ? (region.label?.get(sw.name) ?? sw.name) : undefined, partial, extras }

  if (params.length === 3) {
    // 媒介変数 3 つの立体（体積分）: 立体そのもの（進み具合で、最初の媒介変数の範囲まで）
    if (span.vector) throw new LatexError('立体の上の F · d… は描けません')
    return {
      latex: finish(set(r, joinToks(cond))),
      note:
        body[0] === '\\nabla' && body[1] === '\\cdot'
          ? '積分する立体（発散 ∇ · F を体積で足し合わせる。値は、境界の面の外向きの面積分 ∯ F · dS と同じ: ガウスの発散定理）'
          : '積分する立体（体積要素 |det J| で被積分関数を足し合わせる）',
      ...swept,
    }
  }
  /** 値の色で塗る曲面・曲線（{(r, 値) | 条件}。積分する経路・曲面そのものなので、経路の図は添えない） */
  const colored = (val: string, note: string): IntegralView => ({
    latex: finish(set(paren(`${comps.map(joinToks).join(',')},${val}`), joinToks(cond))),
    note,
    valueColor: true,
    ...swept,
    extras: swept.extras.filter((e) => e.role !== 'path'),
  })
  const COLOR_NOTE = '（赤は正・青は負、白は 0。|値| が大きいほど濃い）'
  if (params.length === 1) {
    const d = `\\left(\\frac{d}{d${joinToks([params[0]])}}${r}\\right)`
    // P dx + Q dy の高さは、接線の成分 (P x′ + Q y′) / |r′|（幕の面積が積分の値になる。前は P だけだった）
    const isForm = !span.vector && span.vars.length === 1 && COORD_LETTERS.has(span.vars[0])
    const formSum = !isForm
      ? ''
      : [{ sign: '+', v: span.vars[0], ts: body }, ...tail.terms.map((t) => ({ sign: t.sign, v: t.v, ts: toks.slice(t.from, t.end) }))]
          .filter((t) => 'xyz'.indexOf(t.v) < dim)
          .map((t) => `${t.sign}${paren(valueAt(comps.map(joinToks), t.ts))}\\left(\\frac{d}{d${joinToks([params[0]])}}${paren(comps['xyz'.indexOf(t.v)])}\\right)`)
          .join('')
          .replace(/^\+/, '')
    const height = span.vector ? `\\frac{${value}\\cdot ${d}}{\\left|${d}\\right|}` : isForm ? `\\frac{${formSum || '0'}}{\\left|${d}\\right|}` : value
    const what = span.vector ? 'F の接線の向きの成分 F · T ' : isForm ? '接線の向きの成分' : '被積分関数'
    // 曲線が乗っている座標の平面（xy・yz・zx 平面に平行な平面）: 媒介変数によらない成分。平面の曲線は xy 平面の上。
    // 幕はその平面に垂直な座標軸の向きに立てる。z 軸に平行な直線 (0, 0, t) のように 2 つの成分が定数なら、x の向き（#207）
    const fixed = dim === 2 ? 2 : [2, 0, 1].find((k) => !comps[k].some((t) => params.includes(t)))
    // 座標の平面でなくても、曲線が 1 つの平面（y = x・x + y + z = 1 など）の上にあれば、その平面に垂直な向きに幕を立てる
    // （曲線の点を数値で求めて確かめる。計算できなければ値の色）
    const whole = sweeps.find((f) => f.name === params[0])
    const normal = fixed === undefined && evaluate && whole ? curvePlane(comps, params[0], whole, evaluate) : null
    if (fixed === undefined && !normal) return colored(height, `空間の曲線（平面の上に無い）を、${what}の値の色で塗る${COLOR_NOTE}`)
    if (color) return { ...colored(height, `曲線を、${what}の値の色で塗る${COLOR_NOTE}`), colorChoice: true }
    // 幕（文書 12 の IV4）: 値の色の曲線の式（節の位置と、節ごとの高さ）で頼み、画面が節の列から帯の形の幕を組み立てる
    // （curtain.ts。幕を立てる向き e ⊥ r′ なので、幕の面積がちょうど積分の値）。経路の図は、幕の底の曲線として添える
    const p0 = joinToks([params[0]])
    // 曲線の長さ L = ∫|r′| dt（描いている所まで。進み具合の途中なら途中まで）。範囲が a ≤ t ≤ b の形でなければ ∫_C 1 ds
    const length =
      sw && sw.name === params[0]
        ? `\\int_{${joinToks(sw.lo)}}^{${progress < 1 ? between(sw.lo, sw.hi, progress) : joinToks(sw.hi)}}\\left|\\frac{d}{d${p0}}${r}\\right|\\,d${p0}`
        : `\\int_{${partialRegion}}1\\,ds`
    const curtain = (e: [number, number, number], inPlane: boolean, note: string): IntegralView => ({
      latex: finish(set(paren(`${comps.map(joinToks).join(',')},${height}`), joinToks(cond))),
      note,
      valueColor: true,
      colorChoice: true,
      curtain: { e, length, inPlane },
      ...swept,
    })
    if (dim === 2) {
      // 平面の曲線: 高さが被積分関数の幕（z の向き）。F · dr は接線の向きの成分 F · r′ / |r′|。
      // スカラーの線積分で、被積分関数が平面の点の関数なら、被積分関数の曲面 z = f(x, y) も出せる（IV6。幕の上の縁が曲面に乗る）
      // （P dx の形は、高さが中身そのものでないので出さない）
      const surface = span.vector || isForm || usesParams || opaqueSurface ? undefined : integrandSurface(body, ['x', 'y'])
      return {
        ...curtain([0, 0, 1], true, span.vector ? '曲線の上の幕（高さは F の接線の向きの成分。面積が積分の値）' : isForm ? '曲線の上の幕（高さは接線の向きの成分。面積が積分の値）' : '曲線の上の幕（高さが被積分関数。面積が積分の値）'),
        lift: true,
        ...(surface ? { surface } : {}),
        story: surface ? 'scalarLine' : 'vectorLine',
      }
    }
    // 平面の上の空間の曲線: 平面に垂直な向き e（座標の平面なら座標軸）に立てた幕。座標の平面なら座標軸の上に広げる
    // （z = c・y = c の平面は x 軸、x = c の平面は y 軸。斜めの平面は、始点の接線の向きに広げる。D10）
    const e: [number, number, number] = fixed !== undefined ? [0, 1, 2].map((k) => (k === fixed ? 1 : 0)) as [number, number, number] : normal!
    const toward = fixed !== undefined ? `${'xyz'[fixed]} 軸の向き` : '曲線が乗っている平面に垂直な向き'
    // 空間の曲線の幕は、被積分関数の曲面を出さない（通して再生は ② 経路を引く・⑤ 広げる・⑥ だけ）
    return {
      ...curtain(
        e,
        fixed !== undefined,
        span.vector ? `曲線の上の幕（${toward}の高さは F の接線の向きの成分。面積が積分の値）` : isForm ? `曲線の上の幕（${toward}の高さは接線の向きの成分。面積が積分の値）` : `曲線の上の幕（${toward}の高さが被積分関数。面積が積分の値）`,
      ),
      story: 'vectorLine',
    }
  }
  if (dim === 2) {
    if (span.vector) throw new LatexError('平面の領域の上の F · dS は描けません')
    const surface = usesParams || opaqueSurface ? undefined : integrandSurface(body, ['x', 'y'])
    return {
      latex: finish(set(paren(`${comps.map(joinToks).join(',')},${s}${value}`), range)),
      note: '領域の上の、高さが被積分関数の立体（体積が積分の値）',
      lift: true,
      ...(surface ? { surface, story: 'double' as const } : {}),
      ...swept,
    }
  }
  // 曲面: 被積分関数の値の色で塗る。F · dS は法線 n = r_u × r_v / |r_u × r_v| の向きの成分 F · n
  const du = (p: Token) => `\\left(\\frac{\\partial}{\\partial ${joinToks([p])}}${r}\\right)`
  const cross = `${du(params[0])}\\times ${du(params[1])}`
  const normal = `\\frac{${cross}}{\\left|${cross}\\right|}`
  const f = span.vector ? `${value}\\cdot ${paren(normal)}` : value
  const fNote = span.vector ? `曲面を、F の法線の向きの成分 F · n の値の色で塗る（n は r_u × r_v の向き）${COLOR_NOTE}` : `曲面を、被積分関数の値の色で塗る${COLOR_NOTE}`
  // 座標の形 ∬ f dx dy は、伸びが符号付きの (r_u × r_v)_z なので広げない（色は今までどおり f）
  if (span.vars.length > 0 && span.vars.every((v) => COORD_LETTERS.has(v))) return colored(f, fNote)
  // 曲面を (u, v) の長方形へ平らに広げる（IV8）: 色は f・面積の伸び J = |r_u × r_v|・f · J から選ぶ（D15）
  const stretch = `\\left|${cross}\\right|`
  const flatten = { flatten: { stretch, kind: valueKind } }
  if (valueKind === 'stretch') {
    return { ...colored(stretch, '曲面を、面積の伸び J = |r_u × r_v|（(u, v) の小さな升が、曲面の上で何倍の面積になるか）の色で塗る（紫は 0、黄ほど大きい）'), ...flatten }
  }
  if (valueKind === 'both') {
    const fName = span.vector ? '(F · n)' : 'f'
    return { ...colored(`${paren(f)}\\cdot ${stretch}`, `曲面を、${fName} · J（面積の伸び J = |r_u × r_v| を掛けた値）の色で塗る${COLOR_NOTE}`), ...flatten }
  }
  return { ...colored(f, fNote), ...flatten }
}

/** 正の寄与（積分の図そのもの）と負の寄与（添えの行 negative）の色（SIGNED_STOPS の杏〜紅と青。D4） */
export const POSITIVE_COLOR = '#e8703f'
export const NEGATIVE_COLOR = '#3f7fcc'
/** 2 重積分の断面（IV7）と、断面積の小さなグラフの色（立体の杏〜紅・青と見分けられる濃い色） */
export const SECTION_COLOR = '#5a1e5c'

/**
 * 1 変数の定積分 ∫_a^b f dt の図（2D 表示は曲線と軸の間、3D 表示は軸の上に立てた幕）。
 * - 符号の色分け（D4）: 図そのものは正の寄与、負の寄与は添えの行（役 negative）。寄与の符号 = f の符号 × 向き
 * - 上端 < 下端（∫_1^0）: 範囲は小さいほうから大きいほうまで（値は向きの分だけ符号が逆。riemannDisplay の #179 と同じ）
 * - 端に x のある累積関数 F(x) = ∫_a^x f(t) dt（#167）: x に今の x₀ を入れて描き、被積分関数の曲線・累積関数の曲線・
 *   点 (x₀, F(x₀))・接線（傾き F′(x₀)）・縦の線（上の端での高さ f）を添える
 */
function singleView(
  toks: Token[],
  i: number,
  v: string,
  ends: { lo: Token[]; hi: Token[] },
  body0: Token[],
  progressIn: number,
  scale: number,
  flat: boolean,
  evaluate: NumberEval | undefined,
  opts: AccumOptions | undefined,
): IntegralView {
  const pv = wayLatex(toks[i - 1])
  const paren = (s: string) => `\\left(${s}\\right)`
  const set = (point: string, cond: string) => `\\left\\{${point}\\mid ${cond}\\right\\}`
  const at = opts?.at !== undefined && Number.isFinite(opts.at) && accumulates(ends.lo, ends.hi, body0, v) ? opts.at : undefined
  let { lo, hi } = ends
  let body = body0
  if (at !== undefined) ({ lo, hi, body } = putAt(lo, hi, body, at))
  // 積分の変数でない座標 x, y, z が残っていると、1 つの図形にならない（∫_0^x … dt は x ごとに違う図形。x₀ が無い古い呼び出しも）
  const used = new Set([...bareLetters(body), ...bareLetters(lo), ...bareLetters(hi)])
  const free = ['x', 'y', 'z'].find((n) => used.has(n) && n !== v)
  if (free) throw new LatexError(`範囲か中身に、積分の変数でない ${free} があるので描けません（${free} が数なら描けます）`)
  // 累積関数の図は x₀ のスライダーで動かす（進み具合は使わない）
  const progress = at === undefined ? progressIn : 1
  /** 端の数（数だけの端はそのまま、式なら計算エンジンで。分からなければ null） */
  const valueOf = (ts: Token[]): number | null => plainNumber(joinToks(ts)) ?? evaluate?.(joinToks(ts)) ?? null
  const [na, nb] = [valueOf(lo), valueOf(hi)]
  const reversed = na !== null && nb !== null && na > nb
  const end = progress < 1 ? tokenize(between(lo, hi, progress)) : hi
  const [L, R] = reversed ? [end, lo] : [lo, end]
  const cond = [...L, '\\le', v, '\\le', ...R]
  const f = joinToks(body)
  const dv = `\\,d${v}`
  /** 下の端から b までの積分（向きのまま） */
  const integral = (g: string, b: Token[] = end) => `${pv}\\int_{${joinToks(lo)}}^{${joinToks(b)}}${g}${dv}`
  const partial = pv || reversed || at !== undefined ? integral(f) : `\\int_{${set(paren(v), joinToks(cond))}}${f}${dv}`
  // 正の部分・負の部分（∫ max(0, f)・∫ min(0, f)。向きが逆なら入れ替える）。主値は両側が発散するので出さない
  const parts = pv
    ? undefined
    : reversed
      ? { positive: integral(`\\min\\left(0,${f}\\right)`), negative: integral(`\\max\\left(0,${f}\\right)`) }
      : { positive: integral(`\\max\\left(0,${f}\\right)`), negative: integral(`\\min\\left(0,${f}\\right)`) }
  // 足す座標の名前は、式の中の文字（添字の付いた名前 x_1 の文字も）と重ねない
  const letters = new Set(used)
  for (const t of [...body, ...cond]) if (/^[A-Za-z]$/.test(t)) letters.add(t)
  const extra = ['z', 'y', 'x', 'w', 'h', 'k', 'q', 'p'].filter((n) => n !== v && !letters.has(n))
  const [h, k] = [extra.find((n) => n !== 'z') ?? extra[0], extra.find((n) => n === 'z') ?? extra[1]]
  const above = (q: string) => `0\\le ${q}\\le ${f}`
  const below = (q: string) => `${f}\\le ${q}\\le 0`
  // 2D 表示: 横の軸の上に、縦（2 つ目の座標）の向きに高さ f の面。3D 表示: 横の軸の上に立てた、高さ f（3 つ目の座標 z）の幕
  const region = (band: (q: string) => string) =>
    flat ? set(paren(`${v},${h},${k}`), `${joinToks(cond)},${band(h)},${k}=0`) : set(paren(`${v},${h},${k}`), `${joinToks(cond)},${h}=0,${band(k)}`)
  const [pos, neg] = reversed ? [below, above] : [above, below]
  const COLORS = '橙は正の寄与、青は負の寄与'
  const base = flat ? `曲線と軸の間（面積が積分の値。${COLORS}）` : `軸の上に立てた幕（高さが被積分関数。面積が積分の値。${COLORS}）`
  const turned = reversed ? '。上の端が下の端より小さいので向きが逆（軸より上が負の寄与、下が正の寄与）' : ''
  const extras: IntegralExtra[] = [
    { role: 'path', latex: set(paren('x,y,z'), `${joinToks(cond.map((t) => (t === v ? 'x' : t)))},y=0,z=0`), label: '積分する区間' },
    { role: 'negative', latex: region(neg), label: '負の寄与' },
  ]
  const view: IntegralView = { latex: region(pos), note: base + turned, sweep: at === undefined ? v : undefined, partial, parts, extras, lift: true }
  if (at === undefined) return view

  // ---- 累積関数 F(x) = ∫_a^x f(t) dt の x₀ での図（#167）----
  const x0 = numTex(at)
  const F = integral(f, hi)
  const F0 = evaluate ? evaluate(F) : null
  const original = `${pv}\\int_{${joinToks(ends.lo)}}^{${joinToks(ends.hi)}}${joinToks(body0)}${dv}`
  const toX0 = (ts: Token[]) => joinToks(putLetter(ts, 'x', ['x', '_', '0']))
  const formula = `F\\left(x_0\\right)=${pv}\\int_{${toX0(ends.lo)}}^{${toX0(ends.hi)}}${toX0(body0)}${dv}`
  // 上端がちょうど x で、下の端と中身に x が無ければ F′(x₀) = f(x₀)（微積分の基本定理）
  const plain = (ts: Token[]) => ts.filter((t) => !SPACES.has(t))
  const exact = plain(ends.hi).join('') === 'x' && !bareLetters(ends.lo).has('x') && !bareLetters(body0).has('x')
  const info = { variable: 'x', at, reversed, value: F, formula, defined: true }
  if (F0 !== null && !Number.isFinite(F0)) {
    // 下の端から x₀ の間に、積分できない所がある（発散・定義域の外）: 面積・点・接線を出さない
    return {
      latex: '',
      note: 'この x₀ では積分が定義されません（下の端から x₀ までの間に、積分できない所があります）',
      partial,
      accum: { ...info, defined: false },
      extras: [],
    }
  }
  const slope = `\\left.\\frac{d}{dx}\\left(${original}\\right)\\right|_{x=${x0}}`
  const m = evaluate ? evaluate(slope) : null
  const fAt = nb !== null && Number.isFinite(nb) && evaluate ? evaluate(`\\left.${paren(f)}\\right|_{${v}=${numTex(nb)}}`) : null
  /** 平面の点（3D 表示は、幕を立てている xz 平面の上） */
  const pt = (X: string, Y: string) => (flat ? paren(`${X},${Y}`) : paren(`${X},0,${Y}`))
  const F0tex = F0 !== null ? numTex(F0) : paren(F)
  // 横の表示範囲の全体を動く点 X(t)（添える曲線の媒介変数 t は 0〜1）
  const [xa, xb] = opts!.xRange
  const X = paren(`${numTex(xa)}+${numTex(xb - xa)}t`)
  extras.push({ role: 'integrand', latex: pt(X, joinToks(putLetter(body, v, tokenize(X)))), label: '被積分関数 f' })
  if (!opts!.drawn || !flat) {
    // 行がまだ F のグラフを描いていなければ（y = の無い形・3D 表示）、累積関数の曲線を足す。積分の変数は t と重ねない
    const w = freshLetter([...toks, ...body0], ['t', 'x'])
    const at_ = (ts: Token[]) => joinToks(putLetter(ts, 'x', tokenize(X)))
    const Fx = `${pv}\\int_{${at_(ends.lo)}}^{${at_(ends.hi)}}${at_(renameLetter(body0, v, w))}\\,d${w}`
    extras.push({ role: 'accum', latex: pt(X, Fx), label: '累積関数 F' })
  }
  if (fAt !== null && Number.isFinite(fAt) && nb !== null) {
    extras.push({ role: 'guide', latex: pt(numTex(nb), `${numTex(fAt)}t`), label: exact ? '高さ f(x₀)（F の増える速さ）' : '上の端での高さ f' })
  }
  if (m !== null && Number.isFinite(m) && F0 !== null) {
    const c = scale / Math.sqrt(1 + m * m)
    extras.push({ role: 'tangent', latex: pt(`${x0}+${numTex(c)}\\left(2t-1\\right)`, `${F0tex}+${numTex(c * m)}\\left(2t-1\\right)`), label: '接線（傾き F′(x₀)）' })
  }
  extras.push({ role: 'point', latex: pt(x0, F0tex), label: '点 (x₀, F(x₀))' })
  return {
    ...view,
    // 向きが逆のことは、値の行の下に言う（x₀ を動かしている間に、この文の行の数を変えない）
    note: `F(x₀) = 下の端から x₀ までの、曲線と軸の間の符号付きの面積（${COLORS}）`,
    accum: {
      ...info,
      slope,
      slopeValue: m !== null && Number.isFinite(m) ? m : undefined,
      integrandAt: exact && fAt !== null && Number.isFinite(fAt) ? fAt : undefined,
    },
  }
}

/** LaTeX の式の数値（計算できなければ null。画面側が計算エンジンで求める。準備中も null） */
export type NumberEval = (latex: string) => number | null

/**
 * 媒介変数表示の空間の曲線 comps（媒介変数 p、範囲 range）が 1 つの平面の上にあれば、その平面の単位法線（上・x・y の向きを優先）。
 * 平面の上に無い・数値で求められなければ null。直線なら、直線に垂直でいちばん上を向いた向き
 */
function curvePlane(comps: Token[][], p: Token, range: { lo: Token[]; hi: Token[] }, evaluate: NumberEval): [number, number, number] | null {
  const lo = evaluate(joinToks(range.lo))
  const hi = evaluate(joinToks(range.hi))
  if (lo === null || hi === null || !Number.isFinite(lo) || !Number.isFinite(hi) || lo === hi) return null
  const pts: number[][] = []
  const N = 16
  for (let k = 0; k <= N; k++) {
    // 端の特異点（0 で割るなど）を避けて、少し内側からとる
    const t = lo + ((hi - lo) * (k + 0.37)) / (N + 0.74)
    const at = tokenize(`\\left(${numTex(t)}\\right)`)
    const q = comps.map((c) => evaluate(joinToks(c.flatMap((x) => (x === p ? at : [x])))))
    if (q.some((v) => v === null)) return null
    if (q.every((v) => Number.isFinite(v))) pts.push(q as number[])
  }
  if (pts.length < 3) return null
  const sub = (a: number[], b: number[]) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
  const dot = (a: number[], b: number[]) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
  const cross = (a: number[], b: number[]) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
  const len = (a: number[]) => Math.sqrt(dot(a, a))
  const p0 = pts[0]
  const pa = pts.reduce((m, q) => (len(sub(q, p0)) > len(sub(m, p0)) ? q : m), p0)
  const d = sub(pa, p0)
  const size = len(d)
  if (!(size > 1e-12)) return null
  const pb = pts.reduce((m, q) => (len(cross(sub(q, p0), d)) > len(cross(sub(m, p0), d)) ? q : m), p0)
  let n = cross(sub(pb, p0), d)
  if (len(n) <= 1e-9 * size * size) {
    // 直線: 直線に垂直で、いちばん上を向いた向き（縦の直線なら x の向き）
    const u = d.map((v) => v / size)
    const up = Math.abs(u[2]) > 0.999 ? [1, 0, 0] : [0, 0, 1]
    n = sub(up, u.map((v) => v * dot(up, u)))
  }
  n = n.map((v) => v / len(n))
  if (pts.some((q) => Math.abs(dot(sub(q, p0), n)) > 1e-7 * size)) return null
  // 向きをそろえる（上向き。水平な向きなら x、それも 0 なら y の正の向き）
  const lead = [2, 0, 1].find((k) => Math.abs(n[k]) > 1e-9) ?? 2
  if (n[lead] < 0) n = n.map((v) => -v)
  return n.map((v) => (Math.abs(v) < 1e-12 ? 0 : Number(v.toPrecision(12)))) as [number, number, number]
}

/**
 * 1 次式に解けない等式で書いた範囲（{(x, y) | x² + y² = 1}・{(x, y, z) | x² + y² + z² = 1}）の上の積分の図。
 * 媒介変数が無いので、等式と不等式の集合のまま描く（進み具合のスライダーは無い）:
 * - 平面の曲線 G(x, y) = 0: 曲線の上に立てた、高さが被積分関数の幕。F · dr は接線 (−G_y, G_x)/|∇G| の向きの成分
 *   （計算エンジンと同じ向き: 左辺 < 右辺 の側を左に見る向き）
 * - 曲面 G(x, y, z) = 0: 法線 ∇G/|∇G| の向きに、被積分関数の分だけ厚くした殻 0 ≤ G/|∇G| ≤ f（G/|∇G| は曲面からの距離の近似）
 * - 空間の曲線（等式 2 つ）: 曲線そのもの
 */
function implicitView(region: { names: string[]; eqs: Token[][]; cond: Token[] }, body: Token[], vector: boolean, forms: { v: string; body: Token[] }[] | null, color = false): IntegralView {
  const { names, eqs, cond } = region
  const k = names.length - eqs.length
  if (k < 1) throw new LatexError('等式で範囲が点になります（積分は 0）')
  const free = ['x', 'y', 'z'].find((n) => bareLetters(body).has(n) && !names.includes(n))
  if (free) throw new LatexError(`中身に、範囲の変数でない ${free} があるので描けません`)
  const used = new Set(body.filter((t) => /^[A-Za-z]$/.test(t)))
  const paren = (ts: string) => `\\left(${ts}\\right)`
  const set = (point: string, c: string) => `\\left\\{${paren(point)}\\mid ${c}\\right\\}`
  const field = fieldOf(body, vector)
  const region0 = set(names.join(','), joinToks(cond))
  const extras: IntegralExtra[] = [
    { role: 'path', latex: regionDisplayLatex(region0) ?? region0, label: k === 1 ? '経路' : '積分する曲面' },
    ...(field ? [{ role: 'field' as const, latex: joinToks(field), label: 'ベクトル場' }] : []),
  ]
  // 名前だけで書いた場 F は、点 (x, y, z) での値の形にする（前は F · (∇G) が F(∇G) と読まれて、描けなかった）
  const named = vector && fieldOf(body, true) === null
  const f = named ? `\\left.${joinToks(body)}\\right|_{${names.map((v) => `${v}=${v}`).join(',')}}` : joinToks(body)
  const g = joinToks(eqs[0])
  const d = (v: string, eq = g) => `\\frac{\\partial}{\\partial ${v}}\\left(${eq}\\right)`
  const between = (h: string, v: string) => `\\min\\left(0,${h}\\right)\\le ${v}\\le\\max\\left(0,${h}\\right)`
  /** 曲面・曲線を、値 h の色で塗る（{(x, y, z, h) | 条件}。範囲そのものなので、経路の図は添えない） */
  const colored = (h: string, note: string): IntegralView => ({
    latex: set(`${names.join(',')},${h}`, joinToks(cond)),
    note: `${note}（赤は正・青は負、白は 0。|値| が大きいほど濃い）`,
    valueColor: true,
    extras: extras.slice(1),
  })
  if (names.length === 2 && k === 1) {
    const e = ['z', 'w', 'h', 'k', 'q'].find((n) => !names.includes(n) && !used.has(n)) ?? 'z'
    const T = paren(`-${d(names[1])},${d(names[0])}`)
    // P dx + Q dy は、単位接線 T/|T| の成分を掛けて足す（dx = T_x ds）
    const tx = (v: string) => (v === names[0] ? `-${d(names[1])}` : d(names[0]))
    const h = forms
      ? `\\frac{${forms.map((t) => `${paren(joinToks(t.body))}${paren(tx(t.v))}`).join('+')}}{\\left|${T}\\right|}`
      : vector
        ? `\\frac{${paren(f)}\\cdot ${T}}{\\left|${T}\\right|}`
        : f
    if (color) {
      return {
        ...colored(h, vector || forms ? '曲線を、接線の向きの成分の値の色で塗る（向きは、左辺 < 右辺 の側を左に見る向き）' : '曲線を、被積分関数の値の色で塗る'),
        colorChoice: true,
      }
    }
    return {
      colorChoice: true,
      lift: true,
      latex: set(`${names.join(',')},${e}`, `${joinToks(cond)},${between(h, e)}`),
      note:
        vector || forms
          ? '曲線の上の幕（高さは接線の向きの成分。向きは、左辺 < 右辺 の側を左に見る向き。面積が積分の値）'
          : '曲線の上の幕（高さが被積分関数。面積が積分の値）',
      extras,
    }
  }
  if (names.length === 3 && k === 2) {
    // 曲面 G = 0: 被積分関数の値の色で塗る。F · dS は法線 ∇G/|∇G|（G が増える向き）の成分
    const grad = paren(names.map((v) => d(v)).join(','))
    if (vector) return colored(`\\frac{${paren(f)}\\cdot ${grad}}{\\left|${grad}\\right|}`, '曲面を、F の法線（左辺 − 右辺 が増える向き）の向きの成分の値の色で塗る')
    return colored(f, '曲面を、被積分関数の値の色で塗る')
  }
  if (names.length === 3 && k === 1 && eqs.length === 2) {
    // 等式 2 つの空間の曲線: 値の色で塗る。F · dr は接線 ∇G₁ × ∇G₂ の向きの成分（計算エンジンと同じ向き）
    const g2 = joinToks(eqs[1])
    const T = `${paren(names.map((v) => d(v)).join(','))}\\times ${paren(names.map((v) => d(v, g2)).join(','))}`
    if (vector) return colored(`\\frac{${paren(f)}\\cdot\\left(${T}\\right)}{\\left|${T}\\right|}`, '空間の曲線を、F の接線（∇G₁ × ∇G₂ の向き）の向きの成分の値の色で塗る')
    return colored(f, '空間の曲線を、被積分関数の値の色で塗る')
  }
  return {
    latex: region0,
    note: '積分する曲線（この形の曲線は、値の色を塗れません。値は計算します）',
    extras: extras.slice(1),
  }
}

/** 大きい方から書く不等号（≥・>）か（小さい方からは LESS） */
const GREATER = new Set(['>', '\\gt', '\\ge', '\\geq', '\\geqslant', '\\geqq'])

/**
 * 集合 {(x, y) | 不等式, …}・{(x, y, z) | 不等式, …}（「かつ」だけ）の境界の部分: 不等式ごとの等式 g = 0 と、残りの不等式。
 * g は集合が {g ≤ 0} の側になる向き（a ≤ b なら a − b、a ≥ b なら b − a）。等式・≠・論理記号のある集合は null
 */
function boundaryPieces(set: Token[]): { names: string[]; pieces: { g: Token[]; cond: Token[] }[] } | null {
  const point = setPoint(set)
  if (point === null) return null
  const comps = splitTop(stripParens(point), (t) => t === ',')
  if (!comps.every((c) => c.length === 1 && /^[A-Za-z]$/.test(c[0]))) return null
  const names = comps.map((c) => c[0])
  const open = set[0] === '\\left' ? 2 : 1
  const inner = set.slice(open, set.length - open)
  const parts = splitTop(inner, (t) => t === '\\mid' || t === '|' || t === ':' || t === '\\vert' || t === '\\colon')
  if (parts.length !== 2) return null
  const cond = expandListedRanges(parts[1])
  if (cond.some((t) => ['=', '\\ne', '\\neq', '\\lor', '\\land', '\\vee', '\\wedge', '\\lnot', '\\neg', '\\cup', '\\cap', '\\setminus', '\\in'].includes(t))) return null
  const atoms: { a: Token[]; rel: Token; b: Token[] }[] = []
  for (const part of splitTop(cond, (t) => t === ',')) {
    // 括弧の外の関係で分ける（1 ≤ x² + y² ≤ 4 は 2 つの不等式）
    const sides: Token[][] = [[]]
    const top: Token[] = []
    let depth = 0
    for (const t of part) {
      if (t === '\\left' || t === '(' || t === '{' || t === '[') depth++
      else if (t === '\\right' || t === ')' || t === '}' || t === ']') depth--
      if (depth === 0 && (LESS.has(t) || GREATER.has(t))) {
        top.push(t)
        sides.push([])
      } else sides[sides.length - 1].push(t)
    }
    if (sides.length < 2 || sides.some((s) => s.length === 0) || top.length !== sides.length - 1) return null
    for (let k = 0; k + 1 < sides.length; k++) atoms.push({ a: sides[k], rel: top[k], b: sides[k + 1] })
  }
  if (atoms.length === 0) return null
  const paren = (ts: Token[]) => ['\\left', '(', ...ts, '\\right', ')']
  const pieces = atoms.map((atom, k) => {
    const [lo, hi] = LESS.has(atom.rel) ? [atom.a, atom.b] : [atom.b, atom.a]
    const g = [...paren(lo), '-', ...paren(hi)]
    const rest = atoms.filter((_, j) => j !== k).flatMap((o, j) => [...(j > 0 ? [','] : []), ...o.a, o.rel, ...o.b])
    const eq = [...atom.a, '=', ...atom.b]
    return { g, cond: rest.length > 0 ? [...eq, ',', ...rest] : eq }
  })
  return { names, pieces }
}

/**
 * 集合の境界の上の積分（∮_{∂D}・∯_{∂V}・∮_{∂S}。文書 11 の BD7）の図。
 * - 不等式の「かつ」で書いた平面の領域・立体: 境界の部分（不等式ごとの等式の曲線・曲面）ごとに、今の等式の曲線・曲面の図（幕・値の色）を作る。
 *   最初の部分が図そのもの、ほかの部分は添えの行（role piece。図と同じ見た目）。向きは領域を左に見る向き・外向き（範囲を逆にすれば逆）
 * - 曲面の縁 ∂S: 曲面そのもの（半透明）
 * - それ以外の形（∪・∖・媒介変数の集合・シートの集合の名前）: 範囲そのもの
 * どれにも、計算と同じ点・同じ向きの矢印の行（role orientation。`@orient`）を添える
 */
function boundaryView(
  sym: Token,
  rawSub: Token[],
  body: Token[],
  vector: boolean,
  forms: { v: string; body: Token[] }[] | null,
  color: boolean,
): IntegralView {
  const orient = regionOrientation(rawSub)
  const bd = boundaryTokens(orient.sub) ?? []
  if (bd.length === 0) throw new LatexError('∂ の後に、範囲の名前か集合を書いてください（例: \\partial D）')
  const name = regionNameOf(bd)
  let set = stripParens(bd)
  if (name !== null) {
    // 欄が空でシートの行に定義があれば、その集合（欄を隠している。AB4）
    const def = regionFieldEmpty(REGIONS[name]) ? (SHEET_SETS[name] ?? '') : (REGIONS[name] ?? '').trim()
    if (def === '' || def.includes('\\placeholder')) throw new LatexError(`${regionLabel(name)} の範囲を、下の欄に書いてください`)
    set = tokenize(def)
  }
  const shape = setShape(stripParens(set))
  const n = shape?.n ?? (sym === '\\oiint' ? 3 : vector && tupleParts(body)?.length === 3 ? 3 : 2)
  const k = shape?.k ?? n
  // 向きの矢印: 範囲はそのまま（−S・範囲の欄の「逆向き」も同じ印になる）、中身は使わないので 0 のベクトル場
  const zero = n === 3 ? '\\left(0,0,0\\right)' : '\\left(0,0\\right)'
  const arrows: IntegralExtra = {
    role: 'orientation',
    latex: `${sym === '\\oiint' ? '\\oiint' : '\\oint'}_{${joinToks(rawSub)}}${zero}\\cdot d\\mathbf{${sym === '\\oiint' ? 'S' : 'r'}}`,
    label: k === 2 && n === 3 ? '向き（縁を回る向きと曲面の法線。計算と同じ）' : n === 3 ? '向き（境界の外向きの法線。計算と同じ）' : '向き（境界を回る向き。計算と同じ）',
  }
  const field = fieldOf(body, vector)
  const fieldExtra: IntegralExtra[] = field ? [{ role: 'field', latex: joinToks(field), label: 'ベクトル場' }] : []
  const display = regionDisplayLatex(joinToks(stripParens(set)))
  const reversed = orient.rev ? '（向きを逆にした範囲）' : ''
  if (k === 2 && n === 3) {
    if (!display) throw new LatexError('この曲面は描けません（値は計算します）')
    return { latex: display, note: `曲面 S（半透明）と、縁を回る向き・法線の向きの矢印${reversed}。縁の向きは法線から右ねじ`, extras: [...fieldExtra, arrows] }
  }
  const split = boundaryPieces(stripParens(set))
  if (split === null || split.names.length !== n || (n === 2 ? sym !== '\\oint' : sym !== '\\oiint')) {
    if (!display) throw new LatexError('この形の境界は描けません（値は計算します）')
    return { latex: display, note: `積分する範囲と、境界の向きの矢印${reversed}（この形の境界には、値の幕・色はまだ描けません。値は計算します）`, extras: [...fieldExtra, arrows] }
  }
  const neg = (g: Token[]) => ['-', '\\left', '(', ...g, '\\right', ')']
  const views = split.pieces.map((p) => implicitView({ names: split.names, eqs: [orient.rev ? neg(p.g) : p.g], cond: p.cond }, body, vector, forms, color))
  const [main, ...others] = views
  const pieceExtras: IntegralExtra[] = others.map((v, j) => ({ role: 'piece', key: `piece:${j + 1}`, latex: v.latex, label: `境界の部分 ${j + 2}`, look: 'view' }))
  const path: IntegralExtra[] = display ? [{ role: 'path', latex: display, label: n === 2 ? '積分する領域 D' : '積分する立体 V' }] : []
  const how = orient.rev
    ? n === 2
      ? '領域を右に見る向き（向きを逆にした範囲）'
      : '内向きの法線（向きを逆にした範囲）'
    : n === 2
      ? '領域を左に見る向き（外側は反時計回り、穴は時計回り）'
      : '外向きの法線'
  const note = main.note.replace(/向きは、左辺 < 右辺 の側を左に見る向き/, `向きは${how}`).replace(/F の法線（左辺 − 右辺 が増える向き）/, `F の${how}`)
  return {
    ...main,
    note: `${note}${split.pieces.length > 1 ? `。境界は ${split.pieces.length} つの部分` : ''}`,
    extras: [...path, ...fieldExtra, ...pieceExtras, arrows],
  }
}

/** 行の全体の書き方を 1 つの形に（latexSpelling.ts）: 囲みの $…$・文の終わりの「.」・\\leqslant・全角の字など */
const oneSpelling = (source: string) => {
  const latex = stackedRows(bareRow(canonicalSpelling(plainLatex(source))))
  if (hasLooseWrapper(latex)) throw new LatexError('式を 1 つずつ、別の行に貼り付けてください（1 つの行に、式が 2 つ以上あるか、文章が混ざっています）')
  return latex === source ? latex : canonicalSpelling(latex)
}

/** LaTeX を計算エンジン用の式の文字列に変換する。変換できなければ LatexError を投げる */
export function latexToText(source: string): string {
  const hit = textCache.get(source)
  if (hit !== undefined) {
    if (hit instanceof LatexError) throw hit
    return hit
  }
  if (textCache.size >= KEEP_TEXTS) textCache.clear()
  try {
    const latex = oneSpelling(source)
    const ring = residueSums(latex)
    const { row: planar, mark } = extendedPlaneMap(propositionArrows(quantifierWords(trailingRange(gatherBrackets(informationBars(digitAfterIndex(uprightWords(plainDeclaration(latex)))))))))
    const row = riemannSphere(planar)
    // 可算個の直積・位相の言葉の行の {0,1} は、保存した行でも集合
    const text = keepsBraces(latex) ? latexToSetText(latex) : ring !== null ? residueText(ring) : statementDefinition(row, convertRow) ?? initialValueList(convertRow(textbookQuantity(formSpaces(plainEquals(spacedCondition(row)))))) + mark
    textCache.set(source, text)
    return text
  } catch (e) {
    if (e instanceof LatexError) textCache.set(source, e)
    throw e
  }
}

/**
 * 包含写像の宣言 `\iota:\partial M\hookrightarrow M`（名前は \iota・i・j）→ `@inclusion({iota};∂(M);M)`。引き戻し $\iota^*\omega$ は、
 * 書いた範囲に制限した $\omega$（core の textbook/inclusions.rs）。ほかの行なら null
 */
function inclusionRow(latex: string): string | null {
  const m = /^\s*(\\iota(?![A-Za-z])|[ij])\s*(?::|\\colon(?![A-Za-z]))(.+?)\\hookrightarrow(?![A-Za-z])(.+)$/s.exec(latex)
  if (!m) return null
  const [name, from, to] = [m[1], m[2], m[3]].map((s) => convertRow(s).trim())
  return `@inclusion(${name};${from};${to})`
}

/**
 * 拡張した複素平面の間の写像の宣言 `f:\widehat{\mathbb C}\to\widehat{\mathbb C},\ f(z)=\frac1z`（`z\mapsto`・`\mathbb C\cup\{\infty\}` も）は、
 * 関数の定義 `f(z)=\frac1z` に、宣言の印（両側とも `@sphere`、値の側だけなら `@tosphere`）を付けた文。f(0)=∞・f(∞)=0 は、宣言した写像の値の行として
 * 計算エンジンが答える（core の textbook/spheres.rs・limits_state/undefined.rs）。宣言だけの行の \widehat{\mathbb C} は、\mathbb C\cup\{\infty\} に直す
 */
function extendedPlaneMap(latex: string): { row: string; mark: string } {
  const same = { row: latex, mark: '' }
  if (!/\\(?:wide)?hat|\\infty/.test(latex) || !/\\(?:to|rightarrow|longrightarrow)(?![A-Za-z])/.test(latex)) return same
  const plane = String.raw`\\mathbb\s*(?:\{\s*C\s*\}|C(?![A-Za-z]))`
  const hat = String.raw`\\(?:wide)?hat\s*(?:\{\s*${plane}\s*\}|${plane})`
  const union = String.raw`(?:\\left)?\(?\s*${plane}\s*\\cup\s*(?:\\left)?\\\{\s*\\infty\s*(?:\\right)?\\\}\s*(?:\\right)?\)?`
  const extended = String.raw`(?:${hat}|${union})`
  const head = String.raw`^\s*([A-Za-z])\s*(?::|\\colon(?![A-Za-z]))\s*(${extended}|${plane})\s*\\(?:to|rightarrow|longrightarrow)(?![A-Za-z])\s*(${extended}|${plane})`
  const m = new RegExp(String.raw`${head}\s*(?:,|\\[ ,;:]|\\q?quad(?![A-Za-z])|\s)+(?:([A-Za-z])\s*(?:\\left)?\(\s*([a-z])\s*(?:\\right)?\)\s*=|([a-z])\s*\\(?:long)?mapsto(?![A-Za-z]))(.+)$`, 's').exec(latex)
  const wide = (side: string) => new RegExp(`^${extended}$`).test(side)
  if (m && (wide(m[2]) || wide(m[3])) && (m[4] === undefined || m[4] === m[1])) {
    return { row: `${m[1]}(${m[5] ?? m[6]})=${m[7].trim()}`, mark: !wide(m[3]) ? '' : wide(m[2]) ? ' @sphere' : ' @tosphere' }
  }
  if (new RegExp(`${head}\\s*$`).test(latex)) return { row: latex.replace(new RegExp(hat, 'g'), String.raw`\mathbb C\cup\{\infty\}`), mark: '' }
  return same
}

/**
 * リーマン球面 `\widehat{\mathbb C}`・`\hat{\mathbb C}`・`\mathbb C_\infty` は、定義のまま `\mathbb C\cup\{\infty\}`（∞ が入るかは core の complex_rows/sphere.rs）。
 * 正則な f の複素の行列式 `\det_{\mathbb C}Df` は f'(z)
 */
function riemannSphere(latex: string): string {
  if (!latex.includes('\\mathbb')) return latex
  const plane = String.raw`\\mathbb\s*(?:\{\s*C\s*\}|C)`
  const sphere = new RegExp(String.raw`\\(?:wide)?hat\s*(?:\{\s*${plane}\s*\}|${plane})|${plane}\s*_\s*(?:\{\s*\\infty\s*\}|\\infty(?![A-Za-z]))`, 'g')
  const det = new RegExp(String.raw`\\det\s*(?:\\nolimits\s*)?_\s*(?:\{\s*${plane}\s*\}|${plane})\s*D\s*([A-Za-z])(?!\s*(?:\\left)?\()`, 'g')
  return latex.replace(sphere, String.raw`(\mathbb{C}\cup\{\infty\})`).replace(det, "$1'(z)")
}

/** 余りの環の上の和・積の行（[`residueSums`]） */
function residueText(ring: { sides: string[]; modulus: number }): string {
  return `@residue(${ring.sides.map((s) => `(${latexToText(s).trim()})`).join(';')};${ring.modulus})`
}

/** 微分形式の空間の間の外微分 `d:\Omega^1(M)\to\Omega^2(M)`（文書 39 の WF8）を `(d;1;M)` に。写す先の次数が 1 つ上でないもの・範囲の違うものは、そのまま */
function formSpaces(latex: string): string {
  if (!latex.includes('\\Omega') || !/\\(?:to|rightarrow|longrightarrow)(?![A-Za-z])/.test(latex)) return latex
  const space = String.raw`\\Omega\s*\^\s*(?:\{\s*([^{}]*?)\s*\}|(\w))\s*(?:\\left)?\(((?:[^()]|\((?:[^()]|\([^()]*\))*\))*?)(?:\\right)?\)`
  const map = new RegExp(String.raw`(?:\\mathrm\s*\{\s*d\s*\}|\\mathrm\s+d|(?<![\\A-Za-z])d)(?:_\{?\w+\}?)?\s*(?::|\\colon(?![A-Za-z]))(?:\s|\\[,;:! ])*${space}\s*\\(?:to|rightarrow|longrightarrow)(?![A-Za-z])\s*${space}`, 'g')
  const degree = (s: string) => (/^\d+$/.test(s) ? Number(s) : NaN)
  return latex.replace(map, (all, a1, a2, m: string, b1, b2, n: string) => {
    const [a, b] = [degree(a1 ?? a2), degree(b1 ?? b2)]
    return b === a + 1 && m.replace(/\s+/g, '') === n.replace(/\s+/g, '') ? `(d;${a};${m})` : all
  })
}

/** 定義の ⇔（`:\Leftrightarrow`・`\overset{\mathrm{def}}{\iff}`・`\iff_{\mathrm{def}}` など。文書 31 の LF4） */
const IFF = '\\\\(?:iff|Leftrightarrow|Longleftrightarrow)(?![A-Za-z])'
const DEF_WORD = '(?:\\{\\s*)?(?:\\\\(?:mathrm|text|textrm|rm|operatorname)\\s*)?\\{?\\s*(?:def|定義)\\.?\\s*\\}?(?:\\s*\\})?'
const DEFINING = new RegExp(
  `:\\s*(?:\\\\[,;:! ]\\s*)*${IFF}|\\\\(?:overset|stackrel)\\s*${DEF_WORD}\\s*(?:\\{\\s*${IFF}\\s*\\}|${IFF})|${IFF}\\s*(?:_|\\^)\\s*${DEF_WORD}`,
)
/** 定義の左辺: 名前と、文字だけの引数（`P`・`P(x)`・`\operatorname{Cont}(f,a)`・`\text{連続}(f,a)`） */
const STATEMENT_NAME = '(?:\\\\(?:operatorname|mathrm|text|textrm|mathsf|textbf|mathbf)\\s*\\{[^{}\\\\]+\\}|[A-Za-z](?:_\\{?\\w\\}?)?)'
const STATEMENT_HEAD = new RegExp(`^\\s*(${STATEMENT_NAME})\\s*((?:\\\\left)?\\((?:[^()]*)(?:\\\\right)?\\))?\\s*$`)
/** 文と分かる記号（`P(x): x>0` のコロンや `:=` を、文の定義と読むため） */
const STATES = /\\(?:forall|exists|nexists|land|lor|wedge|vee|lnot|neg|Rightarrow|implies|iff|Leftrightarrow|in|notin|subseteq|subset|le|leq|leqq|leqslant|ge|geq|geqq|geqslant|ne|neq|mid|equiv|lt|gt)(?![A-Za-z])|[<>=]/

/** 行の頭の定義の記号 `A:=…`・`A\coloneqq…` を、ふつうの `=` に（集合の行の読み方が、左辺の後ろの `=` を見る） */
function plainEquals(latex: string): string {
  const m = /^([^=:<>]*?)(?::\s*=|\\(?:coloneqq|coloneq|colonequals|triangleq)(?![A-Za-z]))/.exec(latex)
  return m && STATEMENT_HEAD.test(m[1]) ? `${m[1]}=${latex.slice(m[0].length)}` : latex
}

/**
 * 文書 36 の RG4 の、行の全体の形で決まる書き方。2 つの文字の上限と、関数の内積の決まりの行 `\langle f,g\rangle=\int_a^b fg`・`…=\int_a^b f\overline{g}\,dx`（文書 36 の RG4）: 変数を省いた f・g を f(x)・g(x) に、
 * 省いた dx を足す。関数に引数が書いてある行・ほかの文字で積分する行は、そのまま
 */
function textbookQuantity(written: string): string {
  const latex = bookOperators(analysisWriting(written))
  // 「A は可逆」「AB が正則」・A is invertible（文書 37 の LN8）
  const said = /^\s*([^=<>]+?)\s*\\text(?:rm)?\s*\{\s*(?:(?:は|が)\s*(?:可逆|正則)(?:行列)?|is\s+(?:invertible|nonsingular))\s*\}\s*$/s.exec(latex)
  if (said && !/\\(?:iff|Leftrightarrow|Rightarrow|implies|land|lor|wedge|vee|forall|exists|text|in)(?![A-Za-z])/.test(said[1])) return `\\operatorname{invertible}\\left(${said[1]}\\right)`
  // 2 つの文字を動かす上限・下限 \sup_{p,q\in A}\lVert p-q\rVert（直径・集合どうしの距離の定義）は、集合の上限 \sup\{…\mid p,q\in A\} と同じ
  // 等式の片側 \operatorname{diam}(A)=\sup_{p,q\in A}\lVert p-q\rVert でも
  const pair = /(^|=)\s*\\(sup|inf)\s*_\s*\{([^{}]*,[^{}]*\\in(?![A-Za-z])[^{}]*)\}\s*((?:\\left)?(?:\\[lL]?[vV]ert|\\\||\|)[^=<>]*(?:\\[rL]?[vV]ert|\\\||\|))\s*(?=$|=)/gs
  if (pair.test(latex)) return latex.replace(pair, (_, before: string, op: string, moved: string, body: string) => `${before}\\${op}\\left\\{${body}\\mid ${moved}\\right\\}`)
  const m = /^(\s*(?:\\left)?\\langle\s*([a-zA-Z])\s*,\s*([a-zA-Z])\s*(?:\\right)?\\rangle\s*(?::\s*)?=\s*\\int(?![A-Za-z])\s*(?:[_^]\s*(?:\{[^{}]*\}|\\[A-Za-z]+|[^\s\\{}])\s*){0,2})(.*)$/s.exec(latex)
  if (!m || m[2] === m[3]) return latex
  const end = /(?:\\[,;:! ]\s*)*\s*d\s*x\s*$/.exec(m[4])
  const body = end ? m[4].slice(0, end.index) : m[4]
  const bare = new RegExp(String.raw`(?<![A-Za-z\\])(?:${m[2]}|${m[3]})(?:'+(?!')|(?![A-Za-z']))(?!\s*(?:\\left\s*)?\()`, 'g')
  // 1 文字ずつの並び fg を分けて見る
  const letters = body.replace(/\\[A-Za-z]+/g, (c) => `${c} `).replace(new RegExp(`(?<![A-Za-z\\\\])([${m[2]}${m[3]}])(?=[${m[2]}${m[3]}](?![A-Za-z]))`, 'g'), '$1 ')
  if (!end && /(?<![A-Za-z\\])d\s*(?:[a-z]|\\[a-z]+)/.test(letters) || !bare.test(letters)) return latex
  return `${m[1]}${letters.replace(bare, '$&(x)')}\\,dx`
}

/** 括弧の中を除いた文（全体が 1 つの丸括弧なら、その中）。`\sum_{k=1}^n`・`P(X\le x)` の中の記号を見ないため */
function outermost(body: string): string {
  const strip = (s: string) => {
    for (let k = 0; k < 40; k++) {
      const next = s.replace(/\{[^{}]*\}|\([^()]*\)/g, ' ')
      if (next === s) break
      s = next
    }
    return s
  }
  const plain = body.replace(/\\(?:left|right)(?=[()])/g, '')
  const out = strip(plain)
  return out.trim() === '' && plain.includes('(') ? strip(plain.trim().slice(1, -1)) : out
}

/** 条件で決める写像の、値の文字（`y`・`m`・`P`・`\theta`・`y_1`） */
const VALUE_LETTER = /^\s*(?:[A-Za-z]|\\(?:mathbf|vec|boldsymbol)\s*\{?[A-Za-z]\}?|\\[A-Za-z]+)(?:_\{?\w\}?)?\s*$/
/** 行の終わりの、空白で離した括弧の条件 `\quad(x\ge0)` */
const TAIL_CONDITION = /(?:\\q?quad|\\[ ,;:]|~)\s*(?:\\left)?\(((?:[^()]|\([^()]*\))*)(?:\\right)?\)\s*$/

/**
 * 値の決まる写像を条件で決める行（文書 36 の RG5）→ `y=g(x):⇔条件`。`y=g(x):\Leftrightarrow…`・`g(x)=y:\Leftrightarrow…`・
 * 前の `x\ge0,`・後ろの `\quad(x\ge0)` の範囲は「かつ」で足す。`g(x):=\exists!y…` は `g(x):=@unique(y)…`（名前が小文字のときだけ。大文字は真偽の定義）。
 * 当てはまらなければ null
 */
function conditionMap(latex: string, convert: (latex: string) => string): string | null {
  const call = (side: string): string | null => {
    const m = STATEMENT_HEAD.exec(side)
    if (!m?.[2]) return null
    const letters = m[2].replace(/^(?:\\left)?\(|(?:\\right)?\)$/g, '').split(',')
    if (letters.length > 3 || !letters.every((p) => VALUE_LETTER.test(p))) return null
    const word = /\{([^{}]+)\}$/.exec(m[1])
    if (word && !/^[\p{L}\p{N}]+$/u.test(word[1].trim())) return null
    return `${word ? `{${word[1].trim()}} ` : convert(m[1])}(${letters.map((p) => convert(p).trim()).join(',')})`
  }
  const chosen = /:\s*=\s*\\exists\s*!|\\(?:coloneqq|coloneq)\s*\\exists\s*!/.exec(latex)
  if (chosen) {
    const head = latex.slice(0, chosen.index)
    if (!/^\s*[a-z]/.test(head)) return null
    const name = call(head)
    const body = convert(latex.slice(chosen.index).replace(/^:\s*=|^\\coloneqq?/, '')).trim()
    return name && body.startsWith('@unique(') ? `${name}:=${body}` : null
  }
  const sign = DEFINING.exec(latex)
  if (!sign) return null
  let left = latex.slice(0, sign.index)
  let body = latex.slice(sign.index + sign[0].length)
  const range: string[] = []
  // 前に書いた範囲 `x\ge0,\ y=g(x)`: 最後の `=` を含むコンマの後ろが、写像の頭
  const eq = left.lastIndexOf('=')
  if (eq < 0) return null
  for (let k = eq, depth = 0; k >= 0; k--) {
    if (')]}'.includes(left[k])) depth++
    else if ('([{'.includes(left[k])) depth--
    else if (left[k] === ',' && depth === 0 && left[k - 1] !== '\\') {
      range.push(left.slice(0, k))
      left = left.slice(k + 1).replace(/^(?:\\[ ,;:]|\\q?quad|\s)+/, '')
      break
    }
  }
  const [a, b, more] = left.split('=')
  if (more !== undefined || b === undefined) return null
  const [first, second] = [call(a), call(b)]
  if (!(first && VALUE_LETTER.test(b)) && !(second && VALUE_LETTER.test(a))) return null
  const tail = TAIL_CONDITION.exec(body)
  if (tail && STATES.test(tail[1]) && !/(?:\\(?:land|lor|wedge|vee|lnot|neg|Rightarrow|implies|iff|Leftrightarrow)|[=<>])\s*$/.test(body.slice(0, tail.index)) && !/\\(?:forall|exists)[^()=<>]*$/.test(body.slice(0, tail.index))) {
    range.push(tail[1])
    body = body.slice(0, tail.index)
  }
  if (body.trim() === '') return null
  const text = range.length ? `(${convert(body)})${range.map((r) => `∧(${convert(r)})`).join('')}` : convert(body)
  return `${first ? `${first}=${convert(b).trim()}` : `${convert(a).trim()}=${second}`}:⇔${text}`
}

/**
 * 文に名前を付ける定義の行（文書 31 の LF4）→ `名前(引数):⇔文`。教科書の書き方のどれでも: `P(x):\Leftrightarrow…`・`\overset{\mathrm{def}}{\iff}`・
 * 引数のある名前なら `P(x):\ …`・`P(x):=…`（右が文のとき）も。定義の行でなければ null
 */
function statementDefinition(latex: string, convert: (latex: string) => string): string | null {
  if (!latex.includes(':') && !/\\(?:overset|stackrel|coloneqq|coloneq|colon|triangleq)|(?:iff|ightarrow)\s*[_^]/.test(latex)) return null
  const map = conditionMap(latex, convert)
  if (map) return map
  const sign = DEFINING.exec(latex)
  let head: RegExpExecArray | null = null
  let body = ''
  if (sign) {
    head = STATEMENT_HEAD.exec(latex.slice(0, sign.index))
    body = latex.slice(sign.index + sign[0].length)
  } else {
    const m = /:\s*=|\\(?:coloneqq|coloneq|colon|triangleq)(?![A-Za-z])|:/.exec(latex)
    if (!m) return null
    head = STATEMENT_HEAD.exec(latex.slice(0, m.index))
    body = latex.slice(m.index + m[0].length)
    if (!head?.[2] || !STATES.test(outermost(body)) || /\\(?:to|mapsto|rightarrow)(?![A-Za-z])/.test(body.split(STATES)[0]) || /^\s*\\left\\\{|^\s*\\\{/.test(body)) return null
    // 値の定義 `f(x):=x^2`・場合分けは今までの道（右のいちばん外に文の記号が無い）
    if (/\\begin/.test(body)) return null
  }
  if (!head || body.trim() === '') return null
  const letters = (head[2] ?? '').replace(/^(?:\\left)?\(|(?:\\right)?\)$/g, '')
  if (head[2] && !letters.split(',').every((p) => /^\s*(?:[A-Za-z]|\\[A-Za-z]+|\{\\[A-Za-z]+\})(?:_\{?\w\}?)?\s*$/.test(p))) return null
  // 角の括弧で囲んだ本体 `P:⇔ [ … ]` は、そのまま
  const word = /\{([^{}]+)\}$/.exec(head[1])
  const name = word ? `{${word[1].trim()}} ` : convert(head[1])
  if (word && !/^[\p{L}\p{N}]+$/u.test(word[1].trim())) return null
  return `${name}${head[2] ? `(${letters.split(',').map((p) => convert(p).trim()).join(',')})` : ''}:⇔${convert(body)}`
}

const setTextCache = new Map<string, string | LatexError>()
/** 変換の結果を変える決まり（範囲の欄・* の読み）が変わったとき、覚えた結果を全部捨てる */
function forgetTexts() {
  textCache.clear()
  setTextCache.clear()
  letterTokens.forget()
}

/**
 * 新しく打った行（印 `view.line` のある行。views/lineMark.ts）の、計算エンジンの文（文書 26 の SN5）。保存した行は今までの [`latexToText`]:
 * - 波括弧の並び \{1,2,3\}・1 要素の \{2\} は、いつも有限集合 ⦃…⦄（関数の引数 \max\{a,b\} と、条件の入る波括弧は今までどおり）
 * - 区間・有限集合の冪 [0,1]^2 は直積に開く
 * - 波括弧か区間のある定義は `A=(…)`、数 2 つの区間だけの定義は `A=⦃x∣x∈([0,1])⦄`（計算エンジンの views/lines.rs の claim が、
 *   保存した行の定義と見分ける）
 * - 集合どうしの等式 \{0\}=[0,0] の 1 要素の波括弧も集合（[`setEqualityRow`]。文書 26 の SN12）
 */
export function latexToSetText(source: string): string {
  const known = setTextCache.get(source)
  if (known instanceof LatexError) throw known
  if (known !== undefined) return known
  if (setTextCache.size > KEEP_TEXTS) setTextCache.clear()
  // 教科書の文のままの主張（wordedClaims.ts）。文の全部が分かったときだけ
  const worded = wordedText(source, latexToSetText)
  if (worded !== null) {
    setTextCache.set(source, worded)
    return worded
  }
  bracesAreSets = true
  try {
    const latex = oneSpelling(source)
    const ring = residueSums(latex)
    const { row: planar, mark } = extendedPlaneMap(propositionArrows(quantifierWords(trailingRange(gatherBrackets(informationBars(digitAfterIndex(uprightWords(plainDeclaration(latex)))))))))
    const row = riemannSphere(planar)
    const text = singleSet(sharedConditions(numberWords(ring !== null ? residueText(ring) : pointRow(markPowers(statementDefinition(row, convertRow) ?? functionNotation(setEqualityRow(lineSetRow(initialValueList(convertRow(textbookQuantity(formSpaces(plainEquals(spacedCondition(signedPower(row)))))))))))) + mark)))
    setTextCache.set(source, text)
    return text
  } catch (e) {
    if (e instanceof LatexError) setTextCache.set(source, e)
    throw e
  } finally {
    bracesAreSets = false
  }
}

/**
 * 頂点の集合 `\{\pm1\}^4` を `\{-1,1\}^4` に。波括弧の中が 1 つだけだと、式の括弧（小数部分・まとめ）と読まれて (±1)⁴ = 1 になっていた。
 * 冪の付いたものだけ（`\{\pm1\}` は、そのままで 2 個の集合）
 */
function signedPower(latex: string): string {
  return latex.replace(/(\\left\s*)?\\\{\s*\\pm\s*(\d+(?:\.\d+)?|[a-z])\s*(\\right\s*)?\\\}(?=\s*\^)/g, (_, l, v, r) => `${l ?? ''}\\{-${v},${v}${r ?? ''}\\}`)
}

/** 広い空きの前後にあれば、つなぐ言葉のある文（条件を足した行でない） */
const JOINING = /\\(?:forall|exists|nexists|iff|implies|impliedby|Rightarrow|Leftarrow|Leftrightarrow|Longrightarrow|Longleftrightarrow|to|land|lor|wedge|vee|lnot|neg|mid|text|mathrm|operatorname|begin|because|therefore|coloneqq|equiv|sim|simeq|approx|cong)(?![A-Za-z])|:/

/** 合同式 1 つだけの文（≡ が 1 つで、`\pmod` で終わる） */
const CONGRUENCE = /^(?:(?!\\equiv(?![A-Za-z])|\\p?mod(?![A-Za-z]))[^=<>])*\\equiv(?![A-Za-z])(?:(?!\\equiv(?![A-Za-z])|\\pmod(?![A-Za-z]))[^=<>])*\\pmod\s*(?:\{[^{}]*\}|[^\s{}\\])(?:\s|\\right\)|\))*$/

/**
 * 集合の波括弧の中の、空きだけで離した条件・元を、カンマの並びに: `\{x\mid x>0\quad x<3\}` → `\{x\mid x>0,x<3\}`・`\{1\quad2\}` → `\{1,2\}`。
 * 前は空きを読み飛ばして `0x<3`（掛け算）とつないでいた。狭い空き `\ `・`\,` は積（`2\,x`）にも使うので、つなぐと不等号の向きが
 * 食い違う（`x>0\ x<3`）ときだけ
 */
function spacedInSets(latex: string): string {
  if (!/\\(?:\{|lbrace(?![A-Za-z]))/.test(latex) || !/\\(?:q?quad(?![A-Za-z])|[ ,;:])/.test(latex)) return latex
  const inner = /(\\(?:\{|lbrace(?![A-Za-z])))((?:(?!\\(?:[{}]|[lr]brace(?![A-Za-z])))[\s\S])*)(\\left|\\right)?(\\(?:\}|rbrace(?![A-Za-z])))/g
  // 内側の集合から。書き換えた波括弧は、外側を見る間だけ別の字にする
  const kept: string[] = []
  let out = latex
  for (let before = ''; before !== out; ) {
    before = out
    out = out.replace(inner, (_, open: string, body: string, size: string | undefined, close: string) => {
      kept.push(open + commaForSpaces(body) + (size ?? '') + close)
      return `\uE000${kept.length - 1}\uE001`
    })
  }
  for (let before = ''; before !== out; ) {
    before = out
    out = out.replace(/\uE000(\d+)\uE001/g, (_, k: string) => kept[Number(k)])
  }
  return out
}

function commaForSpaces(body: string): string {
  const bar = /\\(?:mid|vert|colon)(?![A-Za-z])|(?<!\\(?:left|right|big[lrm]?|Big[lrm]?)\s*)[|:∣]/.exec(body)
  const head = bar ? body.slice(0, bar.index + bar[0].length) : ''
  const rest = body.slice(head.length)
  const gap = /(?:\s|\\[,;: ])*\\q?quad(?![A-Za-z])(?:\s|\\[,;: ]|\\q?quad(?![A-Za-z]))*|\s*\\[,;: ](?:\s|\\[,;: ])*/g
  /** 括弧の外の関係の字（無ければ空）。1 つの文にならないものは null */
  const signs = (part: string): string[] | null => {
    if (part.trim() === '' || JOINING.test(CONGRUENCE.test(part) ? part.replace('\\equiv', '=') : part)) return null
    try {
      const all = tokenize(part)
      let depth = 0
      for (const t of all) {
        depth += t === '{' || t === '(' || t === '[' || t === '\\{' ? 1 : t === '}' || t === ')' || t === ']' || t === '\\}' ? -1 : 0
        if (depth < 0) return null
      }
      const items = all.filter((t) => !isSpaceTok(t))
      const isSign = (t: Token) => isRelationTok(t) || t === '\\in' || t === '\\notin' || t === '\\equiv'
      const edge = (t: Token) => isSign(t) || /^(?:[,;+\-*/|∣]|\\(?:cdot|times|cup|cap|setminus|pm|mp|pmod|mid|div))$/.test(t)
      if (depth !== 0 || edge(items[0]) || edge(items[items.length - 1])) return null
      return topTokens(all).filter(isSign)
    } catch {
      return null
    }
  }
  const up = (t: string) => /^(?:<|\\(?:lt|le|leq|leqq|leqslant))$/.test(t)
  const down = (t: string) => /^(?:>|\\(?:gt|ge|geq|geqq|geqslant))$/.test(t)
  let out = ''
  let from = 0
  const gaps = [...rest.matchAll(gap)]
  for (const [k, g] of gaps.entries()) {
    // 前の区切り（カンマか、直した空き）から、次の広い空きかカンマまで
    const left = rest.slice(from, g.index)
    const after = rest.slice(g.index + g[0].length)
    const next = gaps.slice(k + 1).find((h) => /quad/.test(h[0]))
    const right = after.slice(0, next ? next.index - g.index - g[0].length : undefined)
    const [a, b] = [signs(lastPart(left)), signs(firstPart(right))]
    let split = false
    if (a && b) {
      const wide = /quad/.test(g[0])
      if (bar) split = a.length > 0 && b.length > 0 && (wide || (a.some(down) && b.some(up)) || (a.some(up) && b.some(down)))
      else split = wide && a.length === 0 && b.length === 0
    }
    if (split) {
      out += left + ','
      from = g.index + g[0].length
    }
  }
  return head + out + rest.slice(from)
}

/** 括弧の外の最後の（最初の）カンマで分けた、終わりの（始めの）かたまり */
const commaParts = (s: string) => splitOutside(s, (t) => t === ',') ?? [s]
const lastPart = (s: string) => commaParts(s).slice(-1)[0]
const firstPart = (s: string) => commaParts(s)[0]

/**
 * 広い空き `\quad` だけで離した 2 つの関係 `x^2+y^2=1\quad x>0`・`x=1\quad y=2`・`f(x)=x^2\quad x\ge0` を、条件の丸括弧か、並びのカンマに。
 * 前は空きを読み飛ばして `1x>0`（掛け算）とつなぎ、だまって別の図を描いた。`\text{for }x>0` の英語・日本語のつなぎも同じ
 */
function spacedCondition(row: string): string {
  const latex = spacedInSets(row)
  const gaps = [...latex.matchAll(/(?:\s|\\[,;: ])*(?:\\q?quad(?![A-Za-z])(?:\s|\\[,;: ]|\\q?quad(?![A-Za-z]))*)(?:\\text\s*\{\s*(?:for|if|when|where|with|ただし)\s*\}\s*)?|\s*\\text\s*\{\s*(?:for|if|when|where|with|ただし)\s*\}\s*/g)]
  if (gaps.length === 0) return latex
  const parts: string[] = []
  let from = 0
  for (const g of gaps) {
    parts.push(latex.slice(from, g.index))
    from = g.index + g[0].length
  }
  parts.push(latex.slice(from))
  // 丸括弧の条件 (x>0) も、括弧を外して並べる
  for (const [k, p] of parts.entries()) if (k > 0) parts[k] = p.replace(/^\s*(?:\\left)?\(([^()]*)\)\s*$/, (_, inner: string) => inner.replace(/\\right$/, ''))
  const relation = (part: string) => {
    // 合同式 a\equiv b\pmod n は、それだけで 1 つの等式
    const congruent = CONGRUENCE.test(part)
    if (part.trim() === '' || JOINING.test(congruent ? part.replace('\\equiv', '=') : part)) return null
    if (congruent) return { equal: true, congruent }
    try {
      const all = tokenize(part)
      let depth = 0
      for (const t of all) {
        depth += t === '{' || t === '(' || t === '[' || t === '\\{' ? 1 : t === '}' || t === ')' || t === ']' || t === '\\}' ? -1 : 0
        if (depth < 0) return null
      }
      const top = topTokens(all).filter((t) => !isSpaceTok(t))
      const ends = all.filter((t) => !isSpaceTok(t))
      const rels = top.filter((t) => isRelationTok(t) || t === '\\in' || t === '\\notin')
      const edge = (t: Token | undefined) => t === undefined || t === ',' || isRelationTok(t) || t === '\\in' || t === '\\notin' || t === '+' || t === '\\cdot' || t === '\\times'
      // 括弧だけの条件 (x≥0) は、今までの道
      if (depth !== 0 || rels.length === 0 || edge(ends[0]) || edge(ends[ends.length - 1])) return null
      return { equal: rels.includes('='), congruent }
    } catch {
      return null
    }
  }
  const read = parts.map(relation)
  if (read.some((r) => r === null)) return latex
  // 合同式のある行は、全部が成り立つかの文（カンマの並びは、連立方程式と読む）
  if (read.some((r) => r!.congruent)) return parts.join('\\land ')
  // 後ろの等式はカンマの並び、不等号・∈ は 1 つの丸括弧にまとめる
  const listed = parts.filter((_, k) => k === 0 || read[k]!.equal)
  const conds = parts.filter((_, k) => k > 0 && !read[k]!.equal)
  return listed.join(',\\quad ') + (conds.length === 0 ? '' : conds.some((c) => /,/.test(c.replace(/\[[^\]]*\]|\([^)]*\)/g, ''))) ? `,\\quad ${conds.join(',\\quad ')}` : `\\quad\\left(${conds.join(',')}\\right)`)
}

/** 括弧の外で `at` に当たる所で分ける。括弧が合わなければ null */
function splitOutside(text: string, at: (c: string) => boolean): string[] | null {
  const out = ['']
  let depth = 0
  for (const c of text) {
    if ('([⦃⟦{'.includes(c)) depth++
    else if (')]⦄⟧}'.includes(c)) depth--
    if (depth < 0) return null
    if (depth === 0 && at(c)) out.push('')
    else out[out.length - 1] += c
  }
  return depth === 0 ? out : null
}

/** 座標・媒介変数を使う式（区間の端・要素にすると、曲線や場になるもの） */
const usesCoordinate = (text: string) => /[xyzwtuv]|theta|phi|rho/.test(text.replace(/(?!theta|phi|rho)[a-z]{2,}/g, ' '))

/** 数 2 つの括弧 [a,b]・(a,b]（端の式は文のまま）なら true。点の並び [(0,0),(1,1)]・省略の並び・座標の式は区間でない */
export function isIntervalText(text: string): boolean {
  if (!/^[[(].*[\])]$/s.test(text)) return false
  const ends = splitOutside(text.slice(1, -1), (c) => c === ',')
  return ends !== null && ends.length === 2 && ends.every((e) => e.trim() !== '' && !/[[⦃⟦…∣=<>≤≥]/.test(e) && !/^\(.*,.*\)$/s.test(e.trim())) && !usesCoordinate(ends.join(' '))
}

const SET_SIGNS = '∪∩∖△'
const SET_RELATIONS = /[=<>≤≥≠∈∉∋⊂⊆⊊⊃⊇⊋⊄⊈⊅⊉∧∨¬⇒⇐⇔∼≈;…]/
/** 定義の頭 `A=`・`A_1=`・`{alpha}=`（座標・定数・媒介変数の名前は除く） */
const SET_HEAD = /^\s*(?![xyzwreituv]\s*=)((?:[A-Za-z](?:_\(?\d+\)?)?|\{\w+\})\s*=)(.+)$/s

/** 行を、定義の頭と右辺に分ける。右辺に関係・論理の記号が括弧の外にあれば null */
function setRowParts(text: string): { head: string; body: string } | null {
  const m = SET_HEAD.exec(text)
  const head = m ? m[1].replace(/\s+/g, '') : ''
  const body = (m ? m[2] : text).trim()
  // 同一視で割った商 [0,1]×[-1,1]/((0,t)∼(1,-t)) は、商の行（文書 27 の NQ3）
  if (body.includes('∼')) return null
  const bare = splitOutside(body, (c) => SET_RELATIONS.test(c))
  return bare !== null && bare.length === 1 && body !== '' ? { head, body } : null
}

/**
 * 行の全体・等号の辺・要素の数の中の、名前の冪 `A^(2)` に、新しい行の印（指数の前の空白 `A^( 2)`）を付ける。A がほかの行で決めた集合なら、
 * 計算エンジン（set_power.rs）が直積 A×A と読む。行列・数の 2 乗なら、印が無いのと同じ
 */
function markPowers(text: string): string {
  return markInterval(text).replace(/(^|[=≠]|abs\(|#\()(\s*(?:[A-Z](?:_?\d+)?|\{cal_[A-Z]\}))\^\(([2-9])\)(?=\s*(?:$|[=≠)]))/g, '$1$2^( $3)')
}

/** 台が開区間の構造の行 M=((-1,1),⋆)（2 つ目が演算の記号だけ） */
const OPEN_CARRIER = /^((?:[^=()]{1,20}=)?\()\(([^(),;∞]+,[^(),;∞]+)\)(?=,[-+*×⋆⊞⊠⋄⊖⊗⊓⊔•⊛⊕⊙△∘⊘](?:_\(\w+\))?[,)])/

/** 開区間の台に空白の印を付ける。印の無い (0,1) を、計算エンジンは波括弧 {0,1} と読む（保存した行の字がそうなっている） */
const markInterval = (text: string) => text.replace(OPEN_CARRIER, '$1( $2)')

/** 区間・有限集合の冪 [0,1]^(2)・⦃0,1⦄^(3) */
const POWERED = /^([[(⦃].*[\])⦄])\s*\^\(([1-9])\)$/s
const isListText = (f: string) => /^⦃[^∣]*⦄$/s.test(f)

/** 集合の演算でつないだ `terms`（`body` を分けたもの）の冪を、くり返しの直積に開く */
function openPowers(body: string, terms: string[]): string {
  const open = (t: string) =>
    (splitOutside(t, (c) => c === '×') ?? [t])
      .map((f) => {
        const m = POWERED.exec(f.trim())
        return m && (isListText(m[1].trim()) || isIntervalText(m[1].trim())) ? Array(Number(m[2])).fill(m[1].trim()).join('×') : f.trim()
      })
      .join('×')
  let out = ''
  let rest = body
  for (const t of terms) {
    out += open(t.trim())
    rest = rest.slice(t.length)
    out += rest.slice(0, 1)
    rest = rest.slice(1)
  }
  return out
}

/** 字の並びが、丸括弧の組 1 つ (a,b)・\left(a,b\right) だけか */
function onePoint(toks: string[]): boolean {
  const t = toks.filter((t) => t !== '\\left' && t !== '\\right')
  if (t[0] !== '(' || t[t.length - 1] !== ')') return false
  let depth = 0
  let comma = false
  for (let k = 0; k < t.length; k++) {
    if (['(', '[', '{', '\\{', '\\lbrack'].includes(t[k])) depth++
    else if ([')', ']', '}', '\\}', '\\rbrack'].includes(t[k])) depth--
    else if (t[k] === ',' && depth === 1) comma = true
    if (depth === 0 && k + 1 < t.length) return false
  }
  return comma
}

/** 1 要素の波括弧だけの文（変換では小数部分 @fracpart(0)）の中身。ほかは undefined */
function singleBrace(side: string): string | undefined {
  const inner = /^@fracpart\((.*)\)$/s.exec(side)?.[1]
  return inner !== undefined && splitOutside(inner, () => false) !== null ? inner.trim() : undefined
}

/** 1 要素の集合の像 f(\{2\})（文書 36 の RG4）・像の逆像 f^{-1}(f(\{1\})) の、いちばん中の波括弧を集合に。ほかの形は null */
function imaged(s: string): string | null {
  const call = /^((?:[A-Za-z]|\{\w+\})(?:\^\(-1\))?)\s*\((.*)\)$/s.exec(s)
  if (!call) return null
  const e = singleBrace(call[2].trim())
  if (e !== undefined) return usesCoordinate(e) ? null : `${call[1]}(⦃${e}⦄)`
  const inner = imaged(call[2].trim())
  return inner === null ? null : `${call[1]}(${inner})`
}

/**
 * 新しい行の、集合どうしの等式 `集合=集合`・その反対 `集合≠集合`（計算エンジンの claim::sets が、2 つの包含で確かめる主張と読む。文書 26 の SN12）。
 * 左辺が名前だけの行 `A=…` は定義なので、そのまま。どれかの辺が集合の記号で書いてあるときだけ、1 要素の波括弧の辺を ⦃…⦄ に直し、冪を開く。
 * 小数部分の等式 \{a\}=0.5・\{a\}=\{b\} は、集合の記号の辺が無いのでそのまま（数だけの \{0\}=\{1\} は集合）
 */
function setEqualityRow(text: string): string {
  const sides = splitOutside(text, (c) => c === '=' || c === '≠')?.map((s) => s.trim())
  const signs = outsideText(text).match(/[=≠]/g) ?? []
  // 逆像だけの行 f^{-1}(f(\{1\}))
  if (signs.length === 0 && /^(?:[A-Za-z]|\{\w+\})\^\(-1\)\s*\(/.test(text)) return imaged(text.trim()) ?? text
  if (!sides || sides.length < 2 || sides.some((s) => s === '') || SET_HEAD.test(text) || /^[ℝℤℕℚℂ]$/.test(sides[0])) return text
  // 条件の集合の閉包との等式 \overline{\{x^2+y^2<1\}}=\{x^2+y^2\le1\} の、条件だけの波括弧も集合
  let shut = false
  if (sides.some((s) => /^@(?:cl|interior|ext)\(⦃/.test(s))) sides.forEach((s, k) => {
    if (/^\([^@⦃]*[<>≤≥=][^@⦃]*\)$/.test(s) && splitOutside(s, (c) => c === '(')?.length === 1 && splitOutside(s.slice(1, -1), (c) => c === ',')?.length === 1) [sides[k], shut] = [`⦃${s.slice(1, -1).trim()}⦄`, true]
  })
  // `=` のほかの関係・論理の記号が括弧の外にある行は、別の読み
  if (sides.some((s) => (splitOutside(s, (c) => SET_RELATIONS.test(c) || c === ',')?.length ?? 2) > 1)) return text
  if (sides.some((s) => imaged(s) !== null)) sides.forEach((s, k) => (sides[k] = imaged(s) ?? s))
  const single = sides.map(singleBrace)
  // 集合の像 f(\{-1,1\})・f(A\cap B) の辺も集合
  const image = (s: string): boolean => {
    const call = /^(?:[A-Za-z]|\{\w+\})(?:\^\(-1\))?\s*\((.*)\)$/s.exec(s)
    return call !== null && (image(call[1].trim()) || /[⦃∪∩∖△ℝℤℕℚ]/.test(outsideText(call[1])) || /^\s*@prod(?:sets?)?\(/.test(call[1]))
  }
  // ⋃・⋂ の辺も集合（文書 42 の D2・ST9）
  const sure = (s: string) => /[⦃[∪∩∖△∅ℝℤℕℚ]|^@(?:big(?:cup|cap)|prodsets?)\(/.test(outsideText(s)) || image(s)
  const numbers = single.every((e) => e !== undefined && /^-?[\d./()]+$/.test(e))
  // 数を集合で決める 1={0}・n+1={n}（文書 31 の LF7）: 整数の小数部分は 0 なので、小数部分の式としては意味が無い
  const digit = sides.length === 2 && (/^[1-9]\d*$/.test(sides[0]) && /^\d+$/.test(single[1] ?? '') || /^[kmn]\s*\+\s*1$/.test(sides[0]) && single[1]?.trim() === sides[0][0])
  if (!numbers && !digit && !sides.some(sure)) return shut ? sides.reduce((left, right, k) => `${left}${signs[k - 1]}${right}`) : text
  return sides
    .map((s, k) => {
      const e = single[k]
      if (e !== undefined && !usesCoordinate(e)) return `⦃${e}⦄`
      const terms = splitOutside(s, (c) => SET_SIGNS.includes(c))
      return terms ? openPowers(s, terms) : s
    })
    .reduce((left, right, k) => `${left}${signs[k - 1]}${right}`)
}

/** 括弧の外の文字と、いちばん外の開き括弧だけ */
function outsideText(text: string): string {
  let depth = 0
  let out = ''
  for (const c of text) {
    if (')]⦄⟧}'.includes(c)) depth--
    if (depth === 0) out += c
    if ('([⦃⟦{'.includes(c)) depth++
  }
  return out
}

/** 区間だけの和・差 [0,1]+[2,3]・(0,1)+[2,3)（文書 26 の SN18）。保存した行では、閉区間は数の並びの足し算、丸括弧は波括弧の並びかもしれない */
function isIntervalSum(body: string): boolean {
  const terms = splitOutside(body, (c) => c === '+' || c === '-' || c === '−')?.map((t) => t.trim())
  return terms !== undefined && terms.length > 1 && terms.every(isIntervalText) && terms.some((t) => !/^\(.*\)$/s.test(t))
}

/**
 * 座標を関数と書いた新しい行 `y(x)=x^2`・`z(x,y)=…`・`y'(x)=-y(x)` を、`y=x^2`・`z=…`・`y'=-y` と同じにする（文書 33 の TI12）。
 * 保存した行の `y(x)` は積 y·x のまま（`y(x)=x^2` は直線 y = x、`y'(x)=2x` は y' = 2 になる。教科書の意味ではない）
 */
function functionNotation(text: string): string {
  const head = /^\s*([xyz])\s*\(\s*([xyz](?:\s*,\s*[xyz])?)\s*\)\s*=(?!=)(.*)$/s.exec(text)
  const bare = (e: string, n: string) => e.replace(/\{\w+\}|@?[A-Za-z]{2,}(?=\s*\()|[A-Za-z]_\(?\w+/g, ' ').includes(n)
  if (head && !head[2].includes(head[1]) && !/[<>≤≥≠⦃]/.test(head[3]) && !(splitOutside(head[3], (c) => c === ',' || c === '=')?.[1]) && !bare(head[3], head[1])) return `${head[1]}=${head[3].trim()}`
  // 曲線の成分の並び x(t)=cos t, y(t)=sin t は、x=cos t, y=sin t と同じ
  const curve = splitOutside(text, (c) => c === ',')?.map((p) => /^\s*([xyz])\s*\(\s*t\s*\)\s*=([^=<>≤≥≠]+)$/.exec(p))
  if (curve && curve.length > 1 && curve.every((m) => m !== null && !/[xyz]'*\s*\(\s*t\s*\)/.test(m[2]))) return curve.map((m) => `${m![1]}=${m![2].trim()}`).join(', ')
  // 等式でない式と、t の積分の中の x'(t) は、微分方程式ではない（x(t)=… の行の関数。書いたまま渡す）
  if (/@int\(t,/.test(text) || !splitOutside(text, (c) => c === '=')?.[1]) return text
  // ∀t y'(t)=y(t)(1-y(t)) は、決めた関数 y の主張。書いたまま渡す
  if (/^\s*(?:¬\s*\(?\s*)?@(?:forall|exists|unique)\(/.test(text)) return text
  // 速さ・エネルギー E(t)=x'(t)^2+x(t)^2 は、決めた x(t) を使う関数の定義。微分方程式ではない
  if (/^\s*(?![xyz]\s*\()(?:[A-Za-z]|\{\w+\}|theta|phi|rho|sigma|tau|mu|nu|psi)(?:_\w+)?\s*\(\s*t\s*\)\s*=/.test(text)) return text
  // y(t)(1-y(t)) を y(1-y) に縮めると「y に 1-y を入れる」と読めるので、後ろの括弧との間に積の記号を
  const short = (own: RegExp) => text.replace(own, (_, name: string, primes: string, open: string | undefined) => `${name}${primes}${open ? '*(' : ''}`)
  // 時刻の微分方程式の x(t)・y'(t)
  if (/[xyz]'+\s*\(\s*t\s*\)|@diff\(t\)\s*[xyz]\b/.test(text)) return short(/(?<![A-Za-z_{@])([xyz])('*)\s*\(\s*t\s*\)(\s*\()?/g)
  // 微分方程式の中の y(x)・y'(x)（独立変数は x）
  if (/y'+\s*\(\s*x\s*\)|@diff\(x\)\s*y\b/.test(text)) return short(/(?<![A-Za-z_{@])(y)('*)\s*\(\s*x\s*\)(\s*\()?/g)
  return text
}

/** 初期値を波括弧で並べた条件 `y(0)=⦃0.2,0.5⦄`（1 つだけなら、変換では小数部分 `y(0)= @fracpart(3)`） */
const LISTED_VALUE = /^(\s*(?:[A-Za-z]|\{\w+\})'*\s*\([^=]*\)\s*=\s*)(?:⦃([^∣⦃⦄]*)⦄|@fracpart\((.*)\))\s*$/s

/**
 * 常微分方程式の行の条件 `y'=x-y, y(0)=⦃1,2⦄` の波括弧は、集合ではなく、重ねて描く初期値の並び `y(0)=(1,2)`（文書 33 の TI12。
 * 保存した行ではいつもこの読みで、新しい行だけが誤りになっていた）。方程式（導関数のある等式）が同じ行に無ければ、そのまま
 */
function initialValueList(text: string): string {
  if (!/⦃|@fracpart\(/.test(text) || !/'|@diff\(/.test(text)) return text
  const parts = splitOutside(text, (c) => c === ',')
  if (!parts) return text
  const listed = parts.map((p) => LISTED_VALUE.exec(p))
  if (listed.every((m) => m === null) || !parts.some((p, k) => !listed[k] && /(?:'|@diff\().*=|=.*(?:'|@diff\()/s.test(p))) return text
  return parts.map((p, k) => (listed[k] ? `${listed[k][1]}(${(listed[k][2] ?? listed[k][3]).trim()})` : p)).join(',')
}

/** 指数が文字か 4 からの、区間の冪 `[-1,1]^(n)` を、点の集合の形 `⦃x∣x∈[-1,1]^(n)⦄` に。当てはまらなければ null */
function wideBox(text: string): string | null {
  const m = /^(\[.*[\])]|\(.*\])\s*\^\(([a-z]|[4-9]|\d{2,})\)$/s.exec(text)
  return m && isIntervalText(m[1].trim()) ? `⦃x∣x∈${m[1].trim()}^(${m[2]})⦄` : null
}

/** 新しい行の、波括弧と区間だけの集合・直積・演算の行（[`latexToSetText`]）。当てはまらなければ、そのまま返す */
function lineSetRow(text: string): string {
  // 点・番号ごとの区間 F(x)=[0,x]・A_n=[0,1/n]（大文字の名前で、端が引数を使うもの。文書 26 の SN16）は、集合の印の括弧を付ける: 値が並びの関数でなく、集合の族
  const family = /^\s*((?:[A-Z](?:_\(?\d+\)?)?|\{cal_[A-Z]\})\s*_?\(\s*([a-z]|\{\w+\}|theta|phi|rho)(?:\s*,\s*(?:[a-z]|\{\w+\}))*\s*\))\s*=\s*(\[.*\])\s*$/s.exec(text)
  if (family) {
    const ends = splitOutside(family[3].slice(1, -1), (c) => c === ',')
    const args = family[1].slice(family[1].indexOf('(') + 1, -1).split(',').map((a) => a.trim())
    const uses = (a: string) => (a.length > 1 ? family[3].includes(a) : new RegExp(`(?<![A-Za-z{_])(?:[a-z]*)${a}`).test(family[3].replace(/(?:sin|cos|tan|exp|ln|log|sqrt|abs|min|max|pi)(?![a-z])/g, ' ')))
    if (ends?.length === 2 && ends.every((e) => e.trim() !== '' && !/[[⦃⟦…∣=<>≤≥]/.test(e) && !/^\(.*,.*\)$/s.test(e.trim())) && args.some(uses)) return `${family[1].replace(/\s+/g, '')}=(${family[3]})`
  }
  const row = setRowParts(text)
  if (!row) return text
  // 開いた区間の冪 D=(-1,1)^2 は、点の集合の形で（組の冪は無いので、ベクトルではない）
  const open = /^[A-Z](?:_?\d+)?\s*=\s*$/.test(row.head) ? /^(\(.*\))\s*\^\(([a-z]|\d+)\)$/s.exec(row.body) : null
  if (open && isIntervalText(open[1].trim())) return `${row.head}⦃x∣x∈${open[1].trim()}^(${open[2]})⦄`
  // 定義は、保存した行の並びの足し算と見分けられるように、括弧を 2 重にする（views/setmath/mark.rs）
  if (row.head !== '' && isIntervalSum(row.body)) return `${row.head}((${row.body}))`
  // 指数が文字か 10 からの冪 D=[-1,1]^n は、直積に開けないので、点の集合の形で
  const wide = row.head !== '' && !/\^\(\d\)$/.test(row.body) ? wideBox(row.body) : null
  if (wide !== null) return `${row.head}${wide}`
  const terms = splitOutside(row.body, (c) => SET_SIGNS.includes(c))
  const factors = terms?.flatMap((t) => splitOutside(t.trim(), (c) => c === '×') ?? []).map((f) => f.trim())
  if (!terms || !factors || factors.some((f) => f === '')) return text
  const base = (f: string) => POWERED.exec(f)?.[1].trim() ?? f
  const list = isListText
  // 丸括弧の組 (0,1) は、ほかに集合があるときだけ区間（行 (1,2)×(3,4) は今までどおりベクトルの外積）
  const sure = (f: string) => list(f) || (isIntervalText(f) && !/^\(.*\)$/s.test(f))
  if (!factors.map(base).some(sure) && !(terms.length > 1 && factors.map(base).some(isIntervalText))) return text
  const body = openPowers(row.body, terms)
  // 書体の付いた名前 \mathcal A は、文の形を変えずに今までの定義で渡す（計算エンジンの集合の名前は英数字だけ）
  if (row.head === '') return body
  if (/^\{\w*_\w*\}/.test(row.head)) return text
  // 分割 Δ=[0,1]（文書 28 の 2.2）は、点 2 つの分割
  if (/^\{Delta\}/.test(row.head)) return text
  return isIntervalText(body) ? `${row.head}⦃x∣x∈(${body})⦄` : `${row.head}(${body})`
}

/** 新しい行なら、集合の図を数直線に描くかもしれない行か（集合の演算・補集合・区間・波括弧だけの行とその定義。名前だけの行は、定義の行に従う） */
export function isSetRowText(text: string): boolean {
  const row = setRowParts(text)
  if (!row) return false
  const terms = splitOutside(row.body, (c) => SET_SIGNS.includes(c))
  if (terms === null) return false
  if (terms.length > 1 || /ᶜ$|\^\(c\)$|^∁/.test(row.body) || isIntervalSum(row.body)) return true
  const factors = (splitOutside(row.body, (c) => c === '×') ?? []).map((f) => f.trim())
  // 組 (0,1) だけの行は、はじめは点（文書 26 の D5）。(1,2)×(3,4) はベクトルの外積
  const sure = (f: string) => /^⦃[^∣]*⦄$/s.test(f) || (isIntervalText(f) && !/^\(.*\)$/s.test(f))
  return factors.some(sure) || (factors.length > 1 && factors.some((f) => /^[A-Z](?:_?\d+)?$/.test(f)))
}

/** 数 2 つの組だけの行 (0,1)・その定義 A=(0,1) なら、頭と組（「点｜区間」を選べる行。文書 26 の D5） */
export function numberPair(text: string): { head: string; pair: string } | null {
  const row = setRowParts(text)
  // 台と順序の組 K=(D,≼)・K=({Up}(W,R),⊆)（文書 32）は、点でも区間でもない
  if (row && /,\s*(?:[⊆⊂⊇⊃≼≽∣]|<=|>=)\s*\)$/.test(row.body)) return null
  return row && /^\(.*\)$/s.test(row.body) && isIntervalText(row.body) ? { head: row.head, pair: row.body.replace(/\s+/g, ' ') } : null
}

/**
 * ∀・∃ で動かす、プライムの付いた文字 `\forall a,b,a',b'\in\mathbb N` を、1 つの名前 `{aʹ}` にして変換する（文書 34 の NS6）。
 * プライムは微分の記号なので、束縛した文字のものだけ。変換の間は、行の中で使っていない番号の文字 a_{71} にしておく。無ければ null
 */
function boundPrimes(latex: string): string | null {
  if (!/\\(?:forall|exists|nexists)/.test(latex) || !/'|\\prime/.test(latex)) return null
  const primed = "([A-Za-z])((?:'|\\s*\\^\\s*\\{?\\s*(?:\\\\prime\\s*)+\\}?)+)"
  const names = new Map<string, string>()
  for (const m of latex.matchAll(/\\(?:forall|exists|nexists)(?![A-Za-z])((?:\s|\\[ ,;!]|\\left|\\right|\\prime|[A-Za-z(),'^{}!])*)/g)) {
    for (const found of m[1].matchAll(new RegExp(primed, 'g'))) {
      const [whole, letter, marks] = found
      // ∀x f''(x) の f'' は、関数の微分
      if (/^(?:\s|\\left)*\(/.test(m[1].slice(found.index + whole.length) + latex.slice(m.index + m[0].length))) continue
      const count = marks.replace(/\\prime/g, "'").replace(/[^']/g, '').length
      const key = letter + "'".repeat(count)
      if (names.has(key)) continue
      let k = 70 + count
      while (new RegExp(`${letter}_\\{?${k}(?!\\d)`).test(latex) || [...names.values()].includes(`${letter}_{${k}}`)) k++
      names.set(key, `${letter}_{${k}}`)
    }
  }
  if (names.size === 0) return null
  const plain = latex.replace(new RegExp(`(?<!\\\\[A-Za-z]*)${primed}`, 'g'), (whole, letter: string, marks: string) => names.get(letter + marks.replace(/\\prime/g, "'").replace(/[^']/g, '')) ?? whole)
  let text = convertLatex(plain)
  for (const [name, own] of names) text = text.replace(new RegExp(`${own.replace(/[{}]/g, '')}(?!\\d)`, 'g'), `{${name.replace(/'/g, 'ʹ')}}`)
  return text
}

/** 括弧で囲った量化の頭 `(\forall x\in A)(\exists y\in B)(…)` は、括弧の無い書き方と同じ */
function bareQuantifiers(latex: string): string {
  return latex.replace(/(?:\\left)?\((\s*\\(?:forall|exists|nexists)(?![A-Za-z])(?:[^()\\]|\\(?!left|right)[A-Za-z]+|\\[,;! ])*?)(?:\\right)?\)(?=\s*(?:\\[,;! ]\s*)*(?:\\left)?\()/g, '$1\\,')
}

/** 括弧の開き閉じがそろっているか */
function evenBrackets(s: string): boolean {
  let depth = 0
  for (const c of s.replace(/\\[{}]/g, (m) => m[1])) {
    if ('({['.includes(c)) depth++
    if (')}]'.includes(c) && --depth < 0) return false
  }
  return depth === 0
}

/** 条件の後ろに書いた量化 {s | f(x) ≥ f(a)+s(x−a) (∀x)} を、条件の前に（範囲が無ければ実数。文書 41 の CG2） */
function trailingQuantifier(latex: string): string {
  if (!/\\(?:forall|exists)/.test(latex)) return latex
  // 行の終わりの T_{ijk}=T_{jik}\ (\forall i,j,k) も、前に書いた \forall i,j,k,\ T_{ijk}=T_{jik} と同じ
  const last = /^((?:(?!\\forall|\\exists|\\mid(?![A-Za-z])).)*[=<>](?:(?!\\forall|\\exists|\\mid(?![A-Za-z])).)*?|(?:(?!\\forall|\\exists|\\mid(?![A-Za-z])).)*\\(?:[lg]eq?|neq?)(?![A-Za-z])(?:(?!\\forall|\\exists|\\mid(?![A-Za-z])).)*?)(?:\\[,;:! ]|\\q?quad(?![A-Za-z])|,|\s)*(?:\\left)?\(\s*(\\forall(?![A-Za-z])\s*(?:(?!\\forall|\\exists)[^()])+?)\s*(?:\\right)?\)\s*$/.exec(latex)
  if (last !== null && !last[1].includes('\\{')) return `${last[2]},\\ ${last[1]}`
  // 括弧の無い x^2\ge0,\ \forall x\in\mathbb R・|x+y|\le|x|+|y|\quad\forall x,y\in\mathbb R。範囲を書かない \forall x は計算エンジンが読む（set_writings/quadratic.rs）
  const plain = /^((?:(?!\\(?:forall|exists|nexists|to|text|Rightarrow|implies|iff|Leftrightarrow)(?![A-Za-z])|\\\{).)*?)((?:\\[,;:! ]|\\q?quad(?![A-Za-z])|,|\s)*)(\\forall(?![A-Za-z])\s*(?:[A-Za-z]|\\[a-z]+)(?:_(?:\w|\{\w+\}))?(?:\s*,\s*(?:[A-Za-z]|\\[a-z]+)(?:_(?:\w|\{\w+\}))?)*\s*(?:\\in(?![A-Za-z])|[<>]|\\(?:[lg]eq?|neq?)(?![A-Za-z]))(?:(?!\\(?:forall|exists|Rightarrow|implies|iff|land|lor|in|notin)(?![A-Za-z])|[=<>]|\\(?:[lg]eq?|neq?)(?![A-Za-z])).)+)$/.exec(latex)
  if (plain !== null && !/\\top(?![A-Za-z])|\^\s*\{?\s*T/.test(plain[1]) && /[=<>]|\\(?:[lg]eq?|neq?|in|notin|subseteq|subset|mid|equiv)(?![A-Za-z])/.test(plain[1]) && evenBrackets(plain[1])) return `${plain[3]},\\ ${plain[1]}`
  // 集合の条件の後ろ \{a\mid a\ge x\ \forall x\in S\}
  latex = latex.replace(
    /(\\mid(?![A-Za-z]))((?:(?!\\mid|\\forall|\\exists|\\\{|\\\}|,).)+?)(?:\\[,;:! ]|\\q?quad(?![A-Za-z])|,|\s)*(\\forall(?![A-Za-z])\s*(?:[A-Za-z]|\\[a-z]+)(?:_(?:\w|\{\w+\}))?(?:\s*,\s*[A-Za-z])*\s*(?:\\in(?![A-Za-z])|[<>]|\\(?:[lg]eq?|neq?)(?![A-Za-z]))(?:(?!\\(?:forall|exists|Rightarrow|implies|iff|land|lor|mid|in|notin)(?![A-Za-z])|\\[{}]|[=<>]|\\(?:[lg]eq?|neq?)(?![A-Za-z])).)+?)\s*(?=(?:\\right)?\\(?:\}|rbrace))/g,
    (all, bar, body, head) => (evenBrackets(body) && evenBrackets(head) ? `${bar} ${head},${body}` : all),
  )
  return latex.replace(
    /(\\mid(?![A-Za-z]))((?:(?!\\mid|\\forall|\\exists|\\\{|\\\}).)+?)(?:\\[,;:! ]|\\q?quad(?![A-Za-z])|\s)*(?:\\left)?\(\s*(\\(?:forall|exists)(?![A-Za-z])\s*)((?:[^(),[\]]|\[[^\]]*\])*?)\s*(?:\\right)?\)\s*(?=(?:\\right)?\\(?:\}|rbrace))/g,
    (_, bar, body, q, range) => `${bar} ${q}${/\\in(?![A-Za-z])|[<>]|\\[lg]eq?(?![A-Za-z])/.test(range) ? range : `${range}\\in\\mathbb{R}`},${body}`,
  )
}

/**
 * 0 から数える番号だけのケット |01\rangle を、単位ベクトルの積 e_1\otimes e_2 に（番号に 1 を足す）。文字のケット |\psi\rangle は、その名前のベクトル。
 * 並べたケット |0\rangle|1\rangle・|\phi\rangle|\chi\rangle は積。内積・ブラの \langle がある式は変えない
 */
function digitKets(latex: string): string {
  if (!latex.includes('\\rangle') || latex.includes('\\langle')) return latex
  const name = String.raw`(?:\\[A-Za-z]+|[A-Za-z])(?:_(?:\{\w+\}|\w))?`
  const ket = String.raw`(?:\\left\s*)?(?:\||\\vert(?![A-Za-z])|\\lvert(?![A-Za-z]))\s*([0-8]+|${name})\s*(?:\\right\s*)?\\rangle(?![A-Za-z])`
  return latex.replace(new RegExp(`${ket}(?:\\s*${ket})*`, 'g'), (whole) => {
    const parts = [...whole.matchAll(new RegExp(ket, 'g'))].map((m) => m[1])
    const factors = parts.flatMap((t) => (/^\d/.test(t) ? [...t].map((d) => `e_{${Number(d) + 1}}`) : [t]))
    return ` ${factors.join('\\otimes ')} `
  })
}

/** 最も近い整数 \lfloor x\rceil（左が床・右が天井の括弧）→ \lfloor x+\frac12\rfloor。前は床 ⌊x⌋ と読んでいた */
function nearestInteger(latex: string): string {
  if (!latex.includes('\\rceil') || !latex.includes('\\lfloor')) return latex
  const open: { at: number; end: number; floor: boolean }[] = []
  const edits: { at: number; end: number; text: string }[] = []
  for (const m of latex.matchAll(/(?:\\(?:left|right|bigl?|bigr?|Bigl?|Bigr?)\s*)?\\(lfloor|lceil|rfloor|rceil)(?![A-Za-z])/g)) {
    const end = m.index + m[0].length
    if (m[1][0] === 'l') open.push({ at: m.index, end, floor: m[1] === 'lfloor' })
    else {
      const from = open.pop()
      if (from?.floor && m[1] === 'rceil') edits.push({ at: m.index, end, text: `+\\frac{1}{2}${m[0].replace('rceil', 'rfloor')}` })
    }
  }
  return edits.reduceRight((t, e) => t.slice(0, e.at) + e.text + t.slice(e.end), latex)
}

function convertLatex(latex: string): string {
  latex = derivativeSpellings(nearestInteger(tensorNotation(digitKets(bareQuantifiers(trailingQuantifier(trailingRange(tensorRankNames(statementSpellings(sequenceArrows(normalizeExternalLatex(latex)))))))))))
  // 外積代数の教科書の書き方 T(V)/⟨v⊗v∣v∈V⟩・∀z∈Λ^nV（文書 40 の EA2）
  const exterior = exteriorRow(latex, convertLatex)
  if (exterior !== null) return exterior
  // 測度の関係の否定 \nu\not\ll\mu・\nu\not\perp\mu（文書 41 の CG9）
  const denied = /^((?:(?!\\not(?![A-Za-z]))[^=<>])+)\\not\s*(?:\\mathrel\s*)?(?:\{\s*)?\\(ll|perp)(?![A-Za-z])(?:\s*\})?((?:(?!\\not(?![A-Za-z]))[^=<>])+)$/.exec(latex)
  if (denied !== null) return `¬(${convertLatex(`${denied[1]}\\${denied[2]} ${denied[3]}`).trim()})`
  // 多項式の剰余環の割る所 \mathbb R[X]/\langle X^2+1\rangle は、丸括弧と同じ（文書 34 の NS7）
  latex = latex.replace(/(\\mathbb\s*\{?\s*(?:[RQZC]\s*\}?|F\s*\}?\s*_\s*(?:\{[^{}]*\}|\w))\s*(?:\\left)?\[\s*[A-Za-z]\s*(?:\\right)?\]\s*\/\s*)(?:\\left)?\\langle((?:(?!\\langle|\\rangle).)*?)(?:\\right)?\\rangle/g, '$1($2)')
  // 体のノルム \operatorname{N}_{K/\mathbb Q} は N_{K/\mathbb Q} と同じ（文書 42 の ST8）
  latex = latex.replace(/\\(?:operatorname|mathrm)\s*\{\s*N(?:m)?\s*\}\s*_/g, 'N_')
  const primes = boundPrimes(latex)
  if (primes !== null) return primes
  // 点の名前の行 \mathrm{A}(1,2) は点の定義 A=(1,2)、図形の名前の行 C: x^2+y^2=1 は集合の定義 C=\{(x,y)\mid …\}（AB2c の Q7・Q10）
  latex = namedFigureLatex(latex) ?? pointRows(latex) ?? latex
  // 最小・最大を取る点 \arg\min_{x\in A}f(x) は \operatorname{argmin} と同じ（文書 26 の SN18）
  latex = latex.replace(/\\arg\s*(?:\\[,!;:]\s*)?\\(min|max)(?![a-zA-Z])/g, '\\operatorname{arg$1}')
  // 極限で確かめる主張 f \sim g \quad (x \to a)・f_n \rightrightarrows f・a_n \to a（文書 21 の RD14・D23）
  latex = pointLimitRow(latex) ?? latex
  const limitClaim = convergenceRow(latex) ?? limitClaimRow(latex) ?? landauRow(latex)
  if (limitClaim !== null) return limitClaim
  // 商の行 \mathbb{R}^2/\mathbb{Z}^2・類の行 [a]_{\mathbb{R}/\mathbb{Z}}（文書 27 の NQ2）
  const quotient = quotientRow(latex)
  if (quotient !== null) return quotient
  // a ≡ b \pmod{n} は、mod(a − b, n) = 0（計画 M13。行の中・集合の中のどこでも。rowAbbreviations の pmodItems）
  // 矢印の書き方 f\colon\mathbb R\to[0,\infty),\ x\mapsto x^2 は、順序対の集合の定義（文書 13 の RL2。\mapsto の読み分けの「名前つき」で \to があるとき）
  const operation = operationRow(latex)
  if (operation !== null) return operation
  // 有限の群の間の写像の宣言（文書 42 の ST5）
  const grouped = groupMapRow(latex, (t) => convertPiece(rawTokenize(t)))
  if (grouped !== null) return grouped
  const path = pathDeclaration(latex)
  if (path !== null) return path
  const maplets = mapletsRow(latex)
  if (maplets !== null) return maplets
  const arrow = arrowRow(latex)
  if (arrow !== null) return arrow
  // 写像の書き方 f\colon x\mapsto x^2 は、関数の定義 f(x)=x^2 と同じ
  const map = latex.match(/^\s*([A-Za-z])\s*(?:\\colon|:)\s*([A-Za-z])\s*\\mapsto(.*)$/s)
  if (map) latex = `${map[1]}\\left(${map[2]}\\right)=${map[3]}`
  // 平面から平面への写像 (x,y)\mapsto(x^2-y^2,2xy)・F\colon(u,v)\mapsto(…)（文書 25 の FV14b）。(x,y)\mapsto A(x,y) は下の線形写像の行のまま
  const plane = map ? null : planeMapRow(latex)
  if (plane !== null) return plane
  // 左辺がベクトルの写像の行 \vec{x}\mapsto A\vec{x} は、線形写像の行（文書 14 の LX1・D1。読み分けは名前つき → ベクトル → 1 文字の順。6 章）
  const linear = map ? null : linearRow(latex)
  if (linear !== null) return linear
  // 名前の無い写像の行 z\mapsto f(z) は、等角写像の行（文書 4 の C0・D1）。z だけを受け付ける
  const anon = map ? null : latex.match(/^\s*([A-Za-z])\s*\\mapsto(.*)$/s)
  if (anon) {
    if (BIT_SIGN.test(anon[2])) return `{transitions}(${anon[1]}↦${new Converter(tokenize(anon[2])).run()})`
    if (anon[1] !== 'z') throw new LatexError('名前の無い関数 x ↦ … は、ほかの定義の引数に書いてください（例: T(x ↦ x², 3)）。行にするなら z ↦ f(z) の形です')
    return `@conformal(${new Converter(tokenize(anon[2])).run()})`
  }
  // Desmos の範囲の波括弧 y=x^2\{0<x\le1\} は、y=x^2, 0<x<=1（文書 15 の D26。後ろから 1 つずつ外す）
  const curve = bracedCurveRange(latex)
  if (curve !== null) return convertLatex(curve)
  const ranged = peelRangeBraces(latex)
  const limited = ranged && limitedDefinition(latex)
  if (limited) return limited
  const bounded = ranged ? null : boundedDefinition(latex)
  if (bounded) return bounded
  if (ranged) return `${explicitHeight(convertLatex(ranged.body))}, ${new Converter(tokenize(ranged.cond)).run()}`
  const text = bigIntervalRow(intervalProductRow(new Converter(rowAbbreviations(tokenize(latex))).run()))
  // d\mu で書いた面積 {d_A} に印を付ける: 測度 μ を決めた図では、計算エンジンが面積で計算せずに μ で積む（文書 28 の 2.7）
  return /d\s*(?:\\,)?\\mu(?![A-Za-z])/.test(latex) ? text.replace(/\{d_([AV])\}/g, '{d_$1},{by_mu}') : text
}

/**
 * 有限の ⋃・⋂ で区間を組んだ行 `C = ⋂_{n=1}^{4} ⋃_{k=0}^{…} [a, b]`（`C=@bigcap(n; …) @bigcup(k; …) [a,b]`。文書 21 の RD5 の 376）を、
 * 数直線の集合 `C=⦃x∣@bigcap(n; …) @bigcup(k; …) (a<=x<=b)⦄` にする（x ∈ C と同じ図。名前が無ければ集合だけの行）。
 * 区間の端の括弧（開・閉）は < と <= に。当てはまらなければ、そのまま返す
 */
function bigIntervalRow(text: string): string {
  const at = text.search(/@big(?:cup|cap)\(/)
  if (at < 0) return text
  const prefix = text.slice(0, at)
  if (!/^\s*(?:(?:[A-Za-z]|\{\w+\})(?:_\(?\w+\)?)?\s*=\s*)?$/.test(prefix)) return text
  let k = at
  let heads = ''
  while (true) {
    while (text[k] === ' ') k++
    const m = /^@big(?:cup|cap)\(/.exec(text.slice(k))
    if (!m) break
    let depth = 0
    let j = k + m[0].length - 1
    for (; j < text.length; j++) {
      if (text[j] === '(') depth++
      else if (text[j] === ')' && --depth === 0) break
    }
    if (j >= text.length) return text
    heads += `${text.slice(k, j + 1)} `
    k = j + 1
  }
  const body = text.slice(k).trim()
  const open = body[0]
  const shut = body[body.length - 1]
  if (!(open === '[' || open === '(') || !(shut === ']' || shut === ')')) return text
  const inner = body.slice(1, -1)
  let depth = 0
  let comma = -1
  for (let i = 0; i < inner.length; i++) {
    const c = inner[i]
    if (c === '(' || c === '[') depth++
    else if (c === ')' || c === ']') depth--
    else if (c === ',' && depth === 0) {
      if (comma >= 0) return text
      comma = i
    }
    if (depth < 0) return text
  }
  if (comma < 0 || depth !== 0 || /\bx\b/.test(inner)) return text
  const lo = inner.slice(0, comma).trim()
  const hi = inner.slice(comma + 1).trim()
  const cond = `${heads}(${lo}${open === '[' ? '<=' : '<'}x${shut === ']' ? '<=' : '<'}${hi})`
  return `${prefix.trim()}⦃x∣${cond}⦄`
}

/**
 * 区間の直積だけの行 `Q = [-1,1]×[0,2]×[-0.5,1.5]`・`[0,1]×[0,2]`（文書 21 の RD5）を、点の集合
 * `Q=⦃(x,y,z)∣(x,y,z)∈[-1,1]×[0,2]×[-0.5,1.5]⦄` にする（直積はリストの積ではない。左辺の名前は集合の名前。文書 13）。
 * 区間 2 つは (x, y)、3 つは (x, y, z)。当てはまらなければ、そのまま返す
 */
function intervalProductRow(text: string): string {
  const m = /^((?:[A-Za-z]|\{\w+\})(?:_\(?\w+\)?)?=)?(\[[^\[\]]*\](?:×\[[^\[\]]*\]){1,2})$/.exec(text.replace(/\s+/g, ''))
  if (!m) return text
  const factors = m[2].slice(1, -1).split(']×[')
  const oneComma = (f: string) => {
    let depth = 0
    let commas = 0
    for (const c of f) {
      if (c === '(') depth++
      else if (c === ')') depth--
      else if (c === ',' && depth === 0) commas++
    }
    return commas === 1 && !/[xyz]/.test(f.replace(/[a-z]{2,}/g, ''))
  }
  if (!factors.every(oneComma)) return text
  const point = factors.length === 2 ? '(x,y)' : '(x,y,z)'
  return `${m[1] ?? ''}⦃${point}∣${point}∈${m[2]}⦄`
}

const NUMBER_SETS: Record<string, string> = { R: 'ℝ', Z: 'ℤ', Q: 'ℚ', C: 'ℂ', N: 'ℕ' }

/** 字句 k からの数の集合 `\mathbb{Z}`・`\mathbb Z`・`\Z` の字と次の位置 */
function numberSetAt(toks: Token[], k: number): { set: string; next: number } | null {
  if (toks[k] !== '\\mathbb') return null
  const braced = toks[k + 1] === '{'
  const set = NUMBER_SETS[toks[k + (braced ? 2 : 1)] ?? '']
  return set && (!braced || toks[k + 3] === '}') ? { set, next: k + (braced ? 4 : 2) } : null
}

/** 終わりまでが冪 `^2`・`^{n}` なら `^(2)`、何も無ければ空の文。ほかは null */
function wholePower(toks: Token[], k: number): string | null {
  if (k >= toks.length) return ''
  if (toks[k] !== '^') return null
  const { sup, k: next } = limitsAt(toks, k - 1)
  return next === toks.length && sup?.length && /^[A-Za-z0-9]+$/.test(sup.join('')) ? `^(${sup.join('')})` : null
}

/** 字句の終わりにある冪を外した、1 組の括弧の中身と冪 */
function poweredParens(toks: Token[]): { inner: Token[]; power: string } | null {
  const up = toks.lastIndexOf('^')
  const whole = wholeParens(toks, 0)
  if (whole) return { inner: whole, power: '' }
  const inner = up > 0 ? wholeParens(toks.slice(0, up), 0) : null
  const power = inner ? wholePower(toks, up) : null
  return inner && power !== null ? { inner, power } : null
}

/** 数の集合・その冪と積だけの字句（商の左側）の文。ほかの字があれば null */
function numberSetProduct(toks: Token[]): string | null {
  const parts = splitTop(toks, (t) => t === '\\times').map((p) => {
    const one = numberSetAt(p, 0)
    if (one) {
      const power = wholePower(p, one.next)
      return power === null ? null : one.set + power
    }
    const group = poweredParens(p)
    const inner = group && numberSetProduct(group.inner)
    return group && inner ? `(${inner})${group.power}` : null
  })
  return parts.includes(null) ? null : parts.join('×')
}

const convertPiece = (toks: Token[]) => new Converter(rowAbbreviations(tokenize(joinToks(toks)))).run().trim()

/**
 * 商の割る側（ℤ から作った群）の文: `2ℤ`・`ℤ^(2)`・`ℤ×⦃0⦄`・`ℤ+ tau ℤ`・`⟨(1,0),(0,1)⟩`。ふつうの変換と違うのは、冪を ℤ×ℤ に開かないこと
 * （2ℤ² と 2ℤ×ℤ が同じ文になるため）・⟨ ⟩ を内積と、{0} を小数部分と読まないこと
 */
function divisorText(toks: Token[]): string {
  const sums = splitTop(toks, (t) => t === '+' || t === '\\oplus')
  if (sums.length > 1 && sums.every((p) => p.length > 0)) return sums.map(divisorText).join('+')
  const factors = splitTop(toks, (t) => t === '\\times')
  if (factors.length > 1) return factors.map(divisorText).join('×')
  const plain = toks.filter((t) => t !== '\\left' && t !== '\\right')
  if (plain.join('') === '\\{0\\}') return '⦃0⦄'
  if ((plain[0] === '\\langle' || plain[0] === '\\lang') && (plain.at(-1) === '\\rangle' || plain.at(-1) === '\\rang')) {
    const scaled = toks[0] === '\\left'
    const inner = toks.slice(scaled ? 2 : 1, scaled ? -2 : -1)
    return `⟨${splitTop(inner, (t) => t === ',').map(convertPiece).join(',')}⟩`
  }
  const hasGroup = (p: Token[]) => p.some((t, k) => numberSetAt(p, k) !== null || t === '\\langle')
  // 数・式（係数）の後ろの ℤ か、括弧でくくった群
  for (let k = 0; k < toks.length; k++) {
    const front = () => (k === 0 ? '' : toks[k - 1] === '\\cdot' ? convertPiece(toks.slice(0, k - 1)) : convertPiece(toks.slice(0, k)))
    const set = numberSetAt(toks, k)
    if (set) {
      const rest = toks.slice(set.next)
      if (rest.some((t) => t === '\\mathbb')) break
      const power = wholePower(toks, set.next)
      if (power !== null) return front() + set.set + power
      if (rest.join('') === '[i]') return `${front()}${set.set}[i]`
      return `${front()}${set.set}${convertPiece(rest)}`
    }
    if (toks[k] === '(' || (toks[k] === '\\left' && toks[k + 1] === '(')) {
      const inner = wholeParens(toks, k)
      if (inner && hasGroup(inner)) return `${front()}(${divisorText(inner)})`
      const span = bracketSpan(toks, k, ['('])
      if (!span) break
      k = span.next - 1
    }
  }
  return convertPiece(toks)
}

/** 数の集合を割った商（と、その積・冪）の文。割り算が無い・左が数の集合でないなら null。分数の形は、類の下付きの中だけ */
function quotientText(toks: Token[], fraction = false): string | null {
  if (fraction && toks[0] === '\\frac' && toks[1] === '{') {
    const a = bracesAt(toks, 1)
    const b = a && toks[a.next] === '{' ? bracesAt(toks, a.next) : null
    const left = a && b?.next === toks.length ? numberSetProduct(a.inner) : null
    return left && b ? `${left}/${divisorText(b.inner)}` : null
  }
  let divided = false
  const parts = splitTop(toks, (t) => t === '\\times').map((p) => {
    const sides = splitTop(p, (t) => t === '/')
    if (sides.length > 1) {
      const left = numberSetProduct(sides[0])
      const right = p.slice(sides[0].length + 1)
      if (left === null || right.length === 0) return null
      divided = true
      return `${left}/${divisorText(right)}`
    }
    const group = poweredParens(p)
    const inner = group && quotientText(group.inner)
    if (group && inner) {
      divided = true
      return `(${inner})${group.power}`
    }
    return numberSetProduct(p)
  })
  return divided && !parts.includes(null) ? parts.join('×') : null
}

/** toks[k] の `{` から、合う `}` までの中身と次の位置 */
function bracesAt(toks: Token[], k: number): { inner: Token[]; next: number } | null {
  let depth = 0
  for (let j = k; j < toks.length; j++) {
    if (toks[j] === '{') depth++
    else if (toks[j] === '}' && --depth === 0) return { inner: toks.slice(k + 1, j), next: j + 1 }
  }
  return null
}

/** 同一視で割る前の集合（ℝ・区間 `[0,1]` とその積・`S^n`・`D^n`）の文。ほかの字があれば null（文書 27 の NQ3） */
function gluedSpace(toks: Token[]): string | null {
  const parts = splitTop(toks, (t) => t === '\\times').map((p) => {
    const set = numberSetProduct(p)
    if (set) return set
    const ball = /^([SD])\^(?:([A-Za-z\d])|\{([A-Za-z]|\d+)\})$/.exec(p.join(''))
    if (ball) return `${ball[1]}^(${ball[2] ?? ball[3]})`
    const span = bracketSpan(p, 0)
    const ends = span ? splitTop(span.inner, (t) => t === ',') : []
    const power = span && wholePower(p, span.next)
    if (!span || power === null || ends.length !== 2 || ends.some((e) => e.length === 0)) return null
    const [open, close] = [p[p[0] === '\\left' ? 1 : 0], p[span.next - 1]].map((t) => (t === '\\lbrack' ? '[' : t === '\\rbrack' ? ']' : t))
    return `${open}${ends.map(convertPiece).join(',')}${close}${power}`
  })
  return parts.includes(null) ? null : parts.join('×')
}

/**
 * 同一視で割った商の文: `[0,1]×[-1,1]/((0,t)∼(1,-t))`・`S^(2)/(p∼-p)`・`D^(2)/∂D^(2)`・`[0,1]/⦃0,1⦄`（分数の形も同じ文にする）。
 * 波括弧の `\{0,1\}` を組と読まないこと・類の下付きの中でも読めることだけが、ふつうの変換と違う。当てはまらなければ null
 */
function gluedText(toks: Token[]): string | null {
  let [left, right] = splitTop(toks, (t) => t === '/') as [Token[], Token[] | undefined]
  if (toks[0] === '\\frac' && toks[1] === '{') {
    const a = bracesAt(toks, 1)
    const b = a && toks[a.next] === '{' ? bracesAt(toks, a.next) : null
    if (!a || b?.next !== toks.length) return null
    ;[left, right] = [a.inner, b.inner]
  } else if (!right || left.length + right.length + 1 !== toks.length) return null
  const space = gluedSpace(wholeParens(left, 0) ?? left)
  if (space === null) return null
  if (right[0] === '\\partial') {
    const edge = gluedSpace(wholeParens(right, 1) ?? right.slice(1))
    return edge === null ? null : `${space}/∂${edge.includes('×') ? `(${edge})` : edge}`
  }
  const braces = braceSpan(right, 0)
  const set = braces?.next === right.length ? braces.inner : null
  const inner = set ?? wholeParens(right, 0) ?? right
  const items = splitTop(inner, (t) => t === ',').map((p) => splitTop(p, (t) => t === '\\sim'))
  if (items.every((p) => p.length === 2 && p.every((e) => e.length > 0))) return `${space}/(${items.map((p) => p.map(convertPiece).join('∼')).join(',')})`
  return set && items.every((p) => p.length === 1 && p[0].length > 0) && !space.startsWith('ℝ') ? `${space}/⦃${items.map((p) => convertPiece(p[0])).join(',')}⦄` : null
}

/** 類 `\left[a\right]_{\mathbb{R}/\mathbb{Z}}` だけの字句 → `[a]_(ℝ/ℤ)`。下付きが数の集合の商でなければ null（関係の類 `[a]_\sim` は今までの道） */
function quotientClass(toks: Token[]): string | null {
  const span = bracketSpan(toks, 0, ['[', '\\lbrack'])
  if (!span || span.inner.length === 0) return null
  const { sub, sup, k } = limitsAt(toks, span.next - 1)
  if (!sub?.length || sup || k !== toks.length) return null
  const space = gluedText(sub) ?? quotientText(sub, true)
  return space === null ? null : `[${convertPiece(span.inner)}]_(${space})`
}

/** 2 つの類の平らな距離 `d\left([p]_{\mathbb{R}/\mathbb{Z}},[q]_{\mathbb{R}/\mathbb{Z}}\right)` → `d([p]_(ℝ/ℤ),[q]_(ℝ/ℤ))`（文書 27 の NQ4）。数の集合の商の類が無ければ null */
function quotientDistance(toks: Token[]): string | null {
  const inner = wholeParens(toks, 1)
  const parts = inner ? splitTop(inner, (t) => t === ',') : []
  const classes = parts.map(quotientClass)
  // 片方が名前つきの商の類 [q]_T なら、そちらは今までの変換（@class）
  if (parts.length !== 2 || classes.every((c) => c === null) || parts.some((p) => p.length === 0)) return null
  return `d(${parts.map((p, k) => classes[k] ?? convertPiece(p)).join(',')})`
}

/**
 * 数の集合を群で割った商の行（文書 27 の NQ2）: `\mathbb{R}/2\mathbb{Z}`・`\mathbb{R}^2/\mathbb{Z}^2`・`\mathbb{Z}/4\mathbb{Z}\times\mathbb{Z}/5\mathbb{Z}`・
 * 名前つきの `T=\mathbb{R}/\mathbb{Z}`・類 `[a]_{\mathbb{R}/\mathbb{Z}}`・2 つの類の比べ `[a]_{…}=[b]_{…}`。
 * `/` の左が数の集合・その冪と積のときだけ（f/g の割り算・分数・ほかの行は null で、今までの道）。読む側は core/src/views/quotient.rs。
 * 同一視で割った商（gluedText。文書 27 の NQ3）も、同じ 3 つの形で読む
 */
function quotientRow(latex: string): string | null {
  const glued = /\\sim|\\partial|\\\{/.test(latex)
  if (!(latex.includes('\\mathbb') || glued) || !(latex.includes('/') || latex.includes(']') || latex.includes('\\frac'))) return null
  const toks = rawTokenize(latex).filter((t) => !SPACES.has(t))
  const sides = splitTop(toks, (t) => t === '=')
  if (sides.length > 2) return null
  const classes = sides.map(quotientClass)
  if (!classes.includes(null)) return classes.join('=')
  // 2 つの類が違う `[a]_{…}\ne[b]_{…}`（文書 42 の ST7）
  const apart = splitTop(toks, (t) => t === '\\ne' || t === '\\neq').map(quotientClass)
  if (apart.length === 2 && !apart.includes(null)) return apart.join('≠')
  if (sides.length === 1 && toks[0] === 'd') return quotientDistance(toks)
  const space = (side: Token[]) => (glued ? gluedText(side) : null) ?? quotientText(side)
  if (sides.length === 1) return space(toks)
  if (!/^(?:[A-Za-z]|\\[A-Za-z]+)(?:_(?:\d|\{\d+\}))?$/.test(sides[0].join(''))) return null
  const right = space(sides[1])
  return right === null ? null : `${convertPiece(sides[0])}=${right}`
}

/** 写像の宣言の矢印 f: A \to B（文書 13 の RL2） */
const MAP_ARROWS = new Set(['\\to', '\\rightarrow', '\\longrightarrow'])
/** 定義域・終域を、直積の前で括弧でくくる集合の演算（直積より弱い） */
const WEAK_SET_OPS = new Set(['\\cup', '\\cap', '\\setminus', '\\smallsetminus', '\\triangle', '\\backslash', '\\bigtriangleup', ...SUBSET_COMMANDS])
/** 矢印の書き方の、値の新しい変数の候補（式と変数に無い最初のもの） */
const ARROW_VALUE_VARS = ['y', 'w', 'v', 'u', 's', 'r', 'q', 'p']
const ARROW_FORM = '写像は f: A → B, x ↦ 式 の形で書いてください（x は 1 文字か (x, y)）'

/**
 * 宣言だけの行 $D\colon\mathbb R^2\times\mathbb R^2\to\mathbb R$ → `@mapdecl(D;2,2;1)`（引数の大きさ;値の大きさ。行列は `2x2`）。
 * 性質だけで決めた写像（文書 35 の DT3）の次元を決める。$\mathbb R$ のべきの直積でなければ null
 */
function mapDeclaration(name: string, domain: Token[], codomain: Token[]): string | null {
  const sizes = (toks: Token[]): string[] | null => {
    const text = toks.filter((t) => t !== '\\left' && t !== '\\right').join('').replace(/\\mathbb(?:\{R\}|R)|\\R(?![A-Za-z])/g, 'R')
    const one = (t: string): string[] | null => {
      const power = /^\(R(?:\^(?:\{(\d+)\}|(\d)))?\)\^(?:\{(\d+)\}|(\d))$/.exec(t)
      if (power) return Array<string>(Number(power[3] ?? power[4])).fill(power[1] ?? power[2] ?? '1')
      const m = /^R(?:\^(?:\{(\d+)(?:\\times(\d+))?\}|(\d)))?$/.exec(t)
      if (!m) return null
      if (m[2] !== undefined) return m[1] === m[2] ? [`${m[1]}x${m[2]}`] : null
      return [m[1] ?? m[3] ?? '1']
    }
    // べきの中の \times（行列の大きさ）では切らない
    const parts = text.split(/\\times(?![^{]*\})/).map(one)
    return parts.every((p) => p !== null) ? parts.flat() : null
  }
  const [from, to] = [sizes(domain), sizes(codomain)]
  // 名前を付けた空間からの宣言 f:V\times V\to\mathbb R（文書 40 の EA3）。大きさは計算エンジンが V=\mathbb R^3 の行から決める
  if (from === null && to !== null && to.length === 1) {
    const names = domain.filter((t) => t !== '\\left' && t !== '\\right').join('').split('\\times').map((t) => (/^[A-Z]$/.test(t) ? t : (sizes(rawTokenize(t))?.join(',') ?? null)))
    if (names.length <= 6 && names.every((t) => t !== null)) return `@mapdecl(${name};${names.join(',')};${to[0]})`
  }
  if (from === null || to === null || to.length !== 1 || [...from, ...to].some((n) => /^0/.test(n)) || from.length > 6) return null
  return `@mapdecl(${name};${from.join(',')};${to[0]})`
}

/**
 * 元の行き先を矢印で並べた写像 `f:X\to Y,\ a\mapsto1,\ b\mapsto2`・`f\colon a\mapsto1,b\mapsto2`（矢印 2 つ以上）→ 宣言と値の行 `f:X→Y,f(a)=1,f(b)=2`
 * （文書 42 の ST1。計算エンジンの textbook/value_tables.rs が 1 つの表に）。1 つだけの `x\mapsto 式` は関数のまま（null）
 */
function mapletsRow(latex: string): string | null {
  if ((latex.match(/\\(?:long)?mapsto(?![A-Za-z])/g)?.length ?? 0) < 2) return null
  const toks = rawTokenize(latex).filter((t) => !SPACES.has(t))
  if (!/^[A-Za-z]$/.test(toks[0] ?? '') || (toks[1] !== ':' && toks[1] !== '\\colon')) return null
  const maps = (t: Token) => t === '\\mapsto' || t === '\\longmapsto'
  const list = splitTop(toks.slice(2), (t) => t === ',')
  const head = list.findIndex((p) => p.some(maps))
  const pairs = list.slice(head).map((p) => splitTop(p, maps))
  if (pairs.length < 2 || pairs.some((p) => p.length !== 2 || p[1].length === 0 || !/^(?:[a-z](?:_(?:\w|\{\w+\}))?|-?\d+)$/.test(p[0].join('')))) return null
  const values = pairs.map(([a, b]) => `${toks[0]}(${convertLatex(joinToks(a)).trim()})=${convertLatex(joinToks(b)).trim()}`)
  const declared = list.slice(0, head)
  if (declared.length === 0) return values.join(',')
  const between = declared.reduce<Token[]>((out, p, k) => [...out, ...(k > 0 ? [','] : []), ...p], [])
  const declaration = joinToks([...toks.slice(0, 2), ...between])
  return [(setDeclaration(declaration) ?? convertLatex(declaration)).trim(), ...values].join(',')
}

/**
 * 矢印の書き方の行 `f:A\to B,\ x\mapsto 式`（`\colon`・`\rightarrow` も）→ `@arrow f=⦃(x,y)∣((x,y)∈A×B)∧(y=式)⦄`（文書 13 の RL2）。
 * 値の変数は、式と変数に無い最初の文字（y・w・v・u…）。変数が組 `(x,y)`・式が組なら、成分ごとに値の変数を作り、等式を ∧ でつなぐ。
 * コロンは行の先頭の 1 文字の名前の直後で、後ろの深さ 0 に `\to` があるときだけ（無ければ null。`f\colon x\mapsto x^2` は関数の定義のまま）。
 * 宣言だけの行 `f\colon A\to B` は誤り
 */
function arrowRow(latex: string): string | null {
  const toks = rawTokenize(latex).filter((t) => !SPACES.has(t))
  if (!/^[A-Za-z]$/.test(toks[0] ?? '') || (toks[1] !== ':' && toks[1] !== '\\colon')) return null
  const name = toks[0]
  // 深さ 0 の字句の位置（\left・\right の括弧は深さに数える）
  const top: number[] = []
  let depth = 0
  for (let k = 2; k < toks.length; k++) {
    const t = toks[k]
    if (t === '\\left' || t === '\\right') {
      depth += t === '\\left' ? 1 : -1
      k++
      continue
    }
    if (t === '{' || t === '(' || t === '[' || t === '\\{' || t === '\\begin') depth++
    else if (t === '}' || t === ')' || t === ']' || t === '\\}' || t === '\\end') depth--
    else if (depth === 0) top.push(k)
  }
  const arrowAt = top.find((k) => MAP_ARROWS.has(toks[k]))
  if (arrowAt === undefined) return null
  const mapsAt = top.find((k) => k > arrowAt && (toks[k] === '\\mapsto' || toks[k] === '\\longmapsto'))
  if (mapsAt === undefined) {
    const declared = mapDeclaration(name, toks.slice(2, arrowAt), toks.slice(arrowAt + 1))
    if (declared !== null) return declared
  }
  // 名前だけの宣言 h: K → L は、K・L が代数の行なら準同型かを調べる行（文書 32 の BA6。違えば、計算エンジンが同じ誤りを言う）
  const plain = (part: Token[]) => /^[A-Z](?:_(?:\w|\{\w+\}))?$/.test(part.join(''))
  if (mapsAt === undefined && plain(toks.slice(2, arrowAt)) && plain(toks.slice(arrowAt + 1))) return `${name}:${convertPiece(toks.slice(2, arrowAt))}→${convertPiece(toks.slice(arrowAt + 1))}`
  // 位相の付いた空間の間の写像 f:(X,S)\to(Y,T)・f:(X,S)\to Q（文書 42 の ST6。連続かを調べる行）
  const spaceOf = (part: Token[]) => plain(part) || (/^(?:\\left)?\(.*,.*(?:\\right)?\)$/s.test(part.filter((x) => x !== ' ').join('')) && !part.includes('\\mapsto'))
  const [from, to] = [toks.slice(2, arrowAt), toks.slice(arrowAt + 1)]
  if (mapsAt === undefined && spaceOf(from) && spaceOf(to)) return `${name}:${convertPiece(from).trim()}→${convertPiece(to).trim()}`
  // 空間の間の写像でもなければ、集合の間の宣言（setDeclaration。文書 42 の ST3）
  if (mapsAt === undefined) throw new LatexError(`写像の宣言の後に「, x ↦ 式」を続けて書いてください（${name}: A → B, x ↦ x^2）`)
  const commaAt = top.filter((k) => k > arrowAt && k < mapsAt && toks[k] === ',').pop()
  if (commaAt === undefined) throw new LatexError(ARROW_FORM)
  const domain = toks.slice(2, arrowAt)
  const codomain = toks.slice(arrowAt + 1, commaAt)
  const head = toks.slice(commaAt + 1, mapsAt)
  const body = toks.slice(mapsAt + 1)
  if (domain.length === 0 || codomain.length === 0 || body.length === 0) throw new LatexError(ARROW_FORM)
  // 変数: 1 文字か、2 文字の組 (x,y)（\left・\right は付いても付かなくても）
  const inner = head[0] === '\\left' && head[head.length - 2] === '\\right' ? head.slice(2, -2) : head[0] === '(' ? head.slice(1, -1) : head
  const vars = inner.length === 1 ? inner : inner.length === 3 && inner[1] === ',' ? [inner[0], inner[2]] : []
  if (vars.length === 0 || vars.some((v) => !/^[A-Za-z]$/.test(v)) || new Set(vars).size !== vars.length || vars.includes(name)) throw new LatexError(ARROW_FORM)
  // 値: 組なら成分ごと
  const parts = splitTop(stripParens(body), (t) => t === ',')
  const values = parts.length > 1 && parts.every((p) => p.length > 0) ? parts : [body]
  const used = new Set([name, ...vars, ...body.filter((t) => /^[A-Za-z]$/.test(t))])
  const fresh = ARROW_VALUE_VARS.filter((v) => !used.has(v)).slice(0, values.length)
  if (fresh.length < values.length) throw new LatexError('写像の値の変数に使える文字がありません（式の中の 1 文字の名前を減らしてください）')
  const side = (s: Token[]) => (topTokens(s).some((t) => WEAK_SET_OPS.has(t)) ? `\\left(${joinToks(s)}\\right)` : joinToks(s))
  const point = [...vars, ...fresh].join(',')
  const cond = values.map((v, k) => `${fresh[k]}=${joinToks(v)}`).join('\\land ')
  return `@arrow ${convertLatex(`${name}=\\left\\{\\left(${point}\\right)\\in ${side(domain)}\\times ${side(codomain)}\\mid ${cond}\\right\\}`)}`
}

/**
 * 経路の宣言 $\gamma\colon[0,1]\to\mathbb C,\ \gamma(t)=(1+i)t$・$\gamma\colon[0,1]\to\mathbb C,\ t\mapsto(1+i)t$ → 範囲つきの関数の定義
 * `{gamma}(t)= @cases((1+i)t,0<=t<=1)`。閉区間からの複素数の値の写像と、ギリシャ文字の名前の平面・空間の曲線だけ（ほかの形は null）
 */
function pathDeclaration(latex: string): string | null {
  const toks = rawTokenize(latex).filter((t) => !SPACES.has(t))
  const greek = /^\\(?:gamma|Gamma|sigma|alpha|beta|eta|phi|varphi|psi|zeta|xi|rho|tau)$/.test(toks[0] ?? '')
  // 名前の添字 \gamma_1・C_{12}・\Gamma_R も
  const close = toks[1] === '_' && toks[2] === '{' ? toks.indexOf('}', 3) + 1 : 0
  const size = toks[1] !== '_' ? 1 : close || 3
  const name = toks.slice(0, size)
  if (!(greek || /^[A-Za-z]$/.test(toks[0] ?? '')) || (toks[size] !== ':' && toks[size] !== '\\colon')) return null
  const sides = splitTop(toks.slice(size + 1), (t) => MAP_ARROWS.has(t))
  if (sides.length !== 2) return null
  const from = sides[0].filter((t) => t !== '\\left' && t !== '\\right')
  if (from[0] !== '[' || from[from.length - 1] !== ']') return null
  const ends = splitTop(from.slice(1, -1), (t) => t === ',')
  const [to] = splitTop(sides[1], (t) => t === ',')
  const space = to.join('').replace(/\\mathbb\{?([RC])\}?/g, '$1')
  if (ends.length !== 2 || !(space === 'C' || (greek && /^R\^\{?[23]\}?$/.test(space)))) return null
  const rule = sides[1].slice(to.length + 1)
  const maps = splitTop(rule, (t) => t === '\\mapsto' || t === '\\longmapsto')
  let letter: Token | undefined
  let body: Token[]
  if (maps.length === 2 && maps[0].length === 1) {
    letter = maps[0][0]
    body = maps[1]
  } else {
    const plain = splitTop(rule, (t) => t === '=')
    const left = plain[0].filter((t) => t !== '\\left' && t !== '\\right')
    // 頭の名前（\gamma_1 と \gamma_{1} は同じ）と、括弧の中の文字
    const bare = (ts: Token[]) => ts.filter((t) => t !== '{' && t !== '}').join(' ')
    if (plain.length !== 2 || left.length < 4 || bare(left.slice(0, -3)) !== bare(name) || left[left.length - 3] !== '(' || left[left.length - 1] !== ')') return null
    letter = left[left.length - 2]
    body = plain[1]
  }
  if (!/^(?:[A-Za-z]|\\[a-z]+)$/.test(letter ?? '') || body.length === 0) return null
  return convertLatex(`${joinToks(name)}\\left(${letter}\\right)=${joinToks(body)},\\ ${joinToks(ends[0])}\\le ${letter}\\le ${joinToks(ends[1])}`)
}

/**
 * 集合の間の写像の宣言だけの行 $f\colon[0,1]\to\mathbb R$（文書 42 の ST3）→ `f:[0,1]→ℝ`。決まりは別の行の $f(x)=\dots$ で、計算エンジンが値の入る所・
 * 単射・全射を調べる。同じ行に $f(x)=式$ を続けた形は、矢印の写像 $x\mapsto 式$ と同じ。ほかの形は null
 */
function setDeclaration(latex: string): string | null {
  const toks = rawTokenize(latex).filter((t) => !SPACES.has(t))
  if (!/^[A-Za-z]$/.test(toks[0] ?? '') || (toks[1] !== ':' && toks[1] !== '\\colon')) return null
  const sides = splitTop(toks.slice(2), (t) => MAP_ARROWS.has(t))
  if (sides.length !== 2 || sides.some((s) => s.includes('\\mapsto') || s.includes('\\longmapsto'))) return null
  const [to, ...rest] = splitTop(sides[1], (t) => t === ',')
  if (rest.length === 0) return `${toks[0]}:${memberSet(sides[0])}→${memberSet(to)}`
  const rule = sides[1].slice(to.length + 1).filter((t) => t !== '\\left' && t !== '\\right')
  const [own, open, letter, close, equal, ...body] = rule
  if (own !== toks[0] || open !== '(' || !/^[A-Za-z]$/.test(letter ?? '') || close !== ')' || equal !== '=' || body.length === 0) return null
  return arrowRow(`${joinToks([...toks.slice(0, 2), ...sides[0], '\\to', ...to])},${letter}\\mapsto ${joinToks(sides[1].slice(splitTop(sides[1], (t) => t === '=')[0].length + 1))}`)
}

/** 集合の位置の部品の、計算エンジンの文（`\{1,2\}` を、組でなく集合に） */
function memberSet(part: Token[]): string {
  if (part.length === 0) throw new LatexError(ARROW_FORM)
  return convertLatex(`x\\in ${joinToks(part)}`).replace(/^\s*x\s*∈\s*/, '').trim()
}

/**
 * 写像の集まり $\{f\mid f:X\to Y\}$・$\{f:X\to Y\mid 条件\}$ の、写像の名前・両側（計算エンジンの文）・残りの条件。ほかの集合なら null。
 * `head` は区切りの左、`cond` は右、`colon` は区切りがコロンか（`f` の後ろのコロンで切れた形）
 */
function mapCollection(head: Token[], cond: Token[], colon: boolean): { name: string; from: string; to: string; rest: Token[]; value?: Token[] } | null {
  let own = head.filter((t) => !SPACES.has(t))
  let toks = cond.filter((t) => !SPACES.has(t))
  // 値の組や式の集まり {(f(a),f(b)) \mid f:X\to Y}: 左の式は、そのまま渡す
  const value = own.length > 1 && !colon && /^[A-Za-z]$/.test(toks[0] ?? '') && (toks[1] === ':' || toks[1] === '\\colon') && own.includes(toks[0]) ? own : undefined
  if (value) own = [toks[0]]
  if (own.length !== 1 || !/^[A-Za-z]$/.test(own[0])) return null
  if (!colon) {
    if (toks[0] !== own[0] || (toks[1] !== ':' && toks[1] !== '\\colon')) return null
    toks = toks.slice(2)
  }
  const sides = splitTop(toks, (t) => MAP_ARROWS.has(t))
  if (sides.length < 2) return null
  // 終域は、初めの区切り（,・∧・縦線）まで
  const after = toks.slice(sides[0].length + 1)
  const first = splitTop(after, (t) => t === ',' || t === '\\land' || t === '\\wedge' || t === '\\mid' || t === '∣' || t === '|' || t === ';')[0]
  if (sides[0].length === 0 || first.length === 0) return null
  return { name: own[0], from: memberSet(sides[0]), to: memberSet(first), rest: after.slice(first.length + 1), ...(value ? { value } : {}) }
}

/** 演算の宣言の頭に書ける記号（文書 43）。`+`・`\\cdot` などは、添字の付いたものだけ */
const OPERATION_SIGNS = new Set(['\\star', '\\ast', '\\bullet', '\\diamond', '\\odot', '\\ominus', '\\oslash', '\\boxplus', '\\boxtimes', '\\oplus', '\\otimes', '\\triangle', '\\circ', '\\sqcap', '\\sqcup', '*'])
const INDEXED_SIGNS = new Set(['+', '-', '\\cdot', '\\times'])

/**
 * 演算の宣言の行（文書 43 の OP1）: `\\star:A\\times A\\to A,\\ (x,y)\\mapsto 式` → `@op(⋆;A×A;A)x⋆y=式`。
 * `\\star:A\\times A\\to A,\\ x\\star y=式`・`,\\ \\star(x,y)=式` も同じ。式の無い宣言だけの行は `@op(⋆;A×A;A)`。演算の宣言でなければ null
 */
function operationRow(latex: string): string | null {
  if (!/\\(?:to|rightarrow|longrightarrow)(?![A-Za-z])/.test(latex)) return null
  const toks = rawTokenize(latex).filter((t) => !SPACES.has(t))
  let k = 1
  if (toks[0] === '\\operatorname' && toks[1] === '{') k = toks.indexOf('}') + 1
  const indexed = toks[k] === '_'
  if (indexed) k = toks[k + 1] === '{' ? toks.indexOf('}', k) + 1 : k + 2
  const named = toks[0] === '\\operatorname'
  if (!(named || OPERATION_SIGNS.has(toks[0]) || (indexed && INDEXED_SIGNS.has(toks[0])))) return null
  if (toks[k] !== ':' && toks[k] !== '\\colon') return null
  const head = toks.slice(0, k)
  const rest = toks.slice(k + 1)
  const sides = splitTop(rest, (t) => MAP_ARROWS.has(t))
  if (sides.length !== 2) return null
  const [codomain, ...more] = splitTop(sides[1], (t) => t === ',')
  // 式の中のコンマは戻す
  const tail = more.reduce<Token[]>((out, p, n) => (n ? [...out, ',', ...p] : p), [])
  if (sides[0].length === 0 || codomain.length === 0) throw new LatexError(OPERATION_FORM)
  // 記号は、文字ではさんだ形で変換してから切り出す
  const infix = (a: Token[], b: Token[]) => [...a, ...head, ...b]
  const sign = convertPiece(infix(['x'], ['y'])).replace(/^x\s*/, '').replace(/\s*y$/, '')
  const typed = `@op(${sign};${convertPiece(sides[0])};${convertPiece(codomain)})`
  if (tail.length === 0) return typed
  const arrow = splitTop(tail, (t) => t === '\\mapsto' || t === '\\longmapsto')
  const row = (vars: Token[], body: Token[]): string => {
    const names = splitTop(stripParens(vars), (t) => t === ',')
    if (names.length !== 2 || body.length === 0) throw new LatexError(OPERATION_FORM)
    return `${typed}${convertLatex(joinToks([...infix(names[0], names[1]), '=', ...body]))}`
  }
  if (arrow.length === 2) return row(arrow[0], arrow[1])
  const equal = tail.indexOf('=')
  if (equal < 0) throw new LatexError(OPERATION_FORM)
  const left = tail.slice(0, equal)
  if (joinToks(left.slice(0, head.length)) === joinToks(head)) return row(left.slice(head.length), tail.slice(equal + 1))
  return `${typed}${convertLatex(joinToks(tail))}`
}
const OPERATION_FORM = '演算の宣言は ⋆: A × A → A, (x, y) ↦ 式 の形で書いてください（式を別の行に x ⋆ y = 式 と書いても同じです）'

/** 線形写像の行の左辺: \vec{x}・\mathbf{x}・\boldsymbol{x}（括弧なしの \vec x も）・(x, y)・(x, y, z)（\left・\right は付いても付かなくても） */
const LINEAR_LHS = /^\s*(?:\\(vec|mathbf|boldsymbol)\s*(?:\{\s*([A-Za-z])\s*\}|([A-Za-z]))|(?:\\left\s*)?\(\s*x\s*,\s*y\s*(,\s*z\s*)?(?:\\right\s*)?\))\s*\\mapsto(.*)$/s

/** 平面の写像の行: (名前とコロン) と、2 つの文字の組、\mapsto、右辺 */
const MAP_LETTER = String.raw`(?:[A-Za-z]|\\[A-Za-z]+)(?:_(?:\d|\{\d+\}))?`
const LONG_MAP = new RegExp(String.raw`^\s*(?:([A-Za-z])\s*(?:\\colon|:|=)\s*)?(?:\\left\s*)?\(\s*(${MAP_LETTER}(?:\s*,\s*${MAP_LETTER}){2,})\s*(?:\\right\s*)?\)\s*\\mapsto(.*)$`, 's')
const PLANE_MAP = new RegExp(String.raw`^\s*(?:([A-Za-z])\s*(?:\\colon|:)\s*)?(?:\\left\s*)?\(\s*(${MAP_LETTER})\s*,\s*(${MAP_LETTER})\s*(?:\\right\s*)?\)\s*\\mapsto(.*)$`, 's')
/** 0・1 の値の演算の記号（1 文字の写像 x \mapsto \lnot x・4 成分からの写像は、これがあるときだけ状態の動きと読む。文書 32 の BA12） */
const BIT_SIGN = /\\(?:land|wedge|lor|vee|lnot|neg|oplus|veebar|barwedge|uparrow|downarrow|Rightarrow|implies)(?![A-Za-z])/
/** 組だけの右辺（(x,y) そのもの・行列 × (x,y)・大きさの違う組）は、線形写像の行が読む（誤りの文も） */
const LINEAR_TAIL = /(?:\\left\s*)?\(\s*x\s*,\s*y\s*(?:,\s*z\s*)?(?:\\right\s*)?\)\s*$/

/**
 * 平面から平面への写像の行 `(x,y)\mapsto(x^2-y^2,2xy)` → `{mapping}((x,y),(x^(2)-y^(2),2xy))`、
 * 名前つきの `F\colon(x,y)\mapsto(…)` → `F(x,y)=(…)`（文書 25 の FV14b。計算は core/src/views/image_pane.rs）。当てはまらなければ null
 */
function planeMapRow(latex: string): string | null {
  // 3 成分以上の写像（文書 32 の BA1）: 名前つきは関数の定義 G(a,b,c)=(b,c,a)。名前の無い 3 成分は、点ごとの矢印（ベクトル場。計算エンジンが読む）
  const long = latex.match(LONG_MAP)
  if (long && long[3].trim() !== '' && !/\\(?:to|rightarrow)(?![A-Za-z])/.test(latex)) {
    const names = long[2].split(',').map((s) => s.trim())
    if (long[1]) return convertLatex(`${long[1]}\\left(${names.join(',')}\\right)=${long[3]}`)
    const linear = names.join('') === 'xyz' && LINEAR_TAIL.test(long[3]) && !/^\s*(?:\\left\s*)?\([^()]*\)\s*$/.test(long[3].replace(/\\right\s*/g, ''))
    if (names.length > 3 && BIT_SIGN.test(long[3])) return `{transitions}((${names.map((s) => new Converter(tokenize(s)).run().trim()).join(',')})↦${new Converter(tokenize(long[3])).run()})`
    if (names.length > 3) throw new LatexError('4 つ以上の成分の写像は、G(a, b, c, d) = (…) のように名前を付けた行にしてください（0・1 の動きの図は transitions(G)）')
    if (names.length === 3 && !linear && long[3].trim() !== '(x,y,z)') return `{mapping}((${names.map((s) => new Converter(tokenize(s)).run()).join(',')}),${new Converter(tokenize(long[3])).run()})`
  }
  const m = latex.match(PLANE_MAP)
  if (!m || m[4].trim() === '') return null
  const [, name, a, b, rhs] = m
  if (name) return convertLatex(`${name}\\left(${a},${b}\\right)=${rhs}`)
  // (x,y)\mapsto A(x,y) は線形写像。足した形 A(x,y)+(1,2)・(x,y)+(1,2) はこちら
  if (a === 'x' && b === 'y' && LINEAR_TAIL.test(rhs) && !/[+-]/.test(rhs.replace(LINEAR_TAIL, '').replace(/\\begin.*?\\end\{\w+\}/gs, '').replace(/[({].*?[)}]/gs, ''))) return null
  const text = (s: string) => new Converter(tokenize(s)).run()
  return `{mapping}((${text(a).trim()},${text(b).trim()}),${text(rhs)})`
}

/**
 * 線形写像の行 `\vec{x}\mapsto A\vec{x}` → `@linear(A)`（文書 14 の LX1）。左辺がベクトルでなければ null。
 * 右辺は「行列 × 同じベクトル」で、最後の同じ左辺を外した残りが行列の式（`AB`・`2A`・`\begin{pmatrix}…\end{pmatrix}`）。
 * 左辺の名前は束縛する文字なので、同じ名前のベクトルの定義があっても見ない（右辺から外すだけ）
 */
function linearRow(latex: string): string | null {
  const m = latex.match(LINEAR_LHS)
  if (!m) return null
  const [, cmd, braced, bare, third, rhs] = m
  const name = braced ?? bare
  // 右辺の終わりの左辺（同じ書き方）
  const tail = cmd
    ? new RegExp(String.raw`\\${cmd}\s*(?:\{\s*${name}\s*\}|${name}(?![A-Za-z]))\s*$`)
    : new RegExp(String.raw`(?:\\left\s*)?\(\s*x\s*,\s*y\s*${third ? String.raw`,\s*z\s*` : ''}(?:\\right\s*)?\)\s*$`)
  const body = rhs.replace(/(?:\\[,;:! ]|\s)+$/, '')
  const at = body.search(tail)
  if (at < 0) throw new LatexError('線形写像の行は x ↦ A x の形（右辺は 行列 × 同じベクトル）で書いてください')
  // 行列と左辺の間の \cdot・空白は外す
  const matrix = body.slice(0, at).replace(/(?:\\cdot|\\[,;:! ]|\s)+$/, '').trim()
  if (matrix === '') throw new LatexError('線形写像の行には行列を書いてください（x ↦ A x の A）')
  return `@linear(${new Converter(tokenize(matrix)).run()})`
}

/** 範囲の波括弧の中身にあれば、条件とみなす関係の記号 */
const RANGE_RELATIONS = new Set(['<', '>', '=', '\\le', '\\leq', '\\leqslant', '\\ge', '\\geq', '\\geqslant', '\\lt', '\\gt', '≤', '≥'])
/** 範囲の波括弧の中身にあれば、条件でない（集合の書き方・場合分け）記号 */
const RANGE_STOPS = new Set(['\\mid', ':', '|', '\\vert', '\\colon', '\\middle', '∣', '\\{', '\\lbrace'])
/** 範囲の波括弧の前にあれば、波括弧は式の一部（集合・ベクトルの値・引数）とみなす記号 */
const RANGE_BEFORE = new Set([
  '=', '<', '>', '\\le', '\\leq', '\\ge', '\\geq', '\\lt', '\\gt', '\\ne', '\\neq', '\\in', '\\notin', '\\subset', '\\subseteq',
  '\\cup', '\\cap', '\\setminus', '\\times', '\\cdot', '+', '-', ',', '(', '[', '{', '^', '_', '\\left', '\\middle',
])

/**
 * 式の最後の `\{…\}`・`\left\{…\right\}`（`\lbrace`・`\rbrace` も）で、中身が条件（`<`・`\le`・`>`・`\ge`・`=` を含み、
 * `\mid`・`:`・縦線を含まない）だけのものを外す（Desmos の範囲の書き方。文書 15 の D26）。
 * 前が空・関係の記号・演算の記号なら外さない（`v=\{1,2,3\}`・`S=\{x>0\}` は今のまま）
 */
function peelRangeBraces(latex: string): { body: string; cond: string } | null {
  // 字句と、元の文字列の中の位置
  const toks: { t: string; at: number }[] = []
  for (let i = 0; i < latex.length; ) {
    const c = latex[i]
    if (/\s/.test(c)) {
      i++
      continue
    }
    let j = i + 1
    if (c === '\\') {
      if (j < latex.length && /[a-zA-Z]/.test(latex[j])) while (j < latex.length && /[a-zA-Z]/.test(latex[j])) j++
      else j++
    }
    toks.push({ t: latex.slice(i, j), at: i })
    i = j
  }
  while (toks.length > 0 && SPACES.has(toks[toks.length - 1].t)) toks.pop()
  const n = toks.length
  const isClose = (t: string) => t === '\\}' || t === '\\rbrace'
  const isOpen = (t: string) => t === '\\{' || t === '\\lbrace'
  if (n < 3 || !isClose(toks[n - 1].t)) return null
  const lr = toks[n - 2]?.t === '\\right'
  // 対応する開きの波括弧（中の波括弧は条件でないので、入れ子は考えない）
  let k = n - (lr ? 3 : 2)
  while (k >= 0 && !isOpen(toks[k].t) && !isClose(toks[k].t)) k--
  if (k < 0 || !isOpen(toks[k].t)) return null
  if (lr !== (toks[k - 1]?.t === '\\left')) return null
  const start = lr ? k - 1 : k
  const inner = toks.slice(k + 1, n - (lr ? 2 : 1))
  if (start <= 0 || inner.length === 0) return null
  // 絶対値の縦棒（\left|x\right|・|x|）は、集合の ∣ ではない: 値の後ろでない所で開き、次の縦棒で閉じる（#381）
  let bar = false
  const stops = inner.some((x, j) => {
    if (x.t !== '|' && x.t !== '\\vert') return RANGE_STOPS.has(x.t)
    const prev = inner[j - 1]?.t
    if (prev === '\\left' || prev === '\\right') return false
    if (!bar && prev !== undefined && !RANGE_RELATIONS.has(prev) && !['+', '-', '\\cdot', '\\times', '(', ','].includes(prev)) return true
    bar = !bar
    return false
  })
  if (!inner.some((x) => RANGE_RELATIONS.has(x.t)) || stops || bar) return null
  let b = start - 1
  while (b >= 0 && SPACES.has(toks[b].t)) b--
  if (b < 0 || RANGE_BEFORE.has(toks[b].t)) return null
  const innerEnd = toks[n - (lr ? 2 : 1)].at
  return { body: latex.slice(0, toks[start].at), cond: latex.slice(toks[k].at + toks[k].t.length, innerEnd) }
}

/** 全体が 1 つの組 `(a, b, …)` なら、その成分 */
function textTupleParts(text: string): string[] | null {
  if (!text.startsWith('(') || !splitsAtTop(text, 0)) return null
  const out: string[] = []
  let depth = 0
  let from = 1
  for (let k = 0; k < text.length; k++) {
    const c = text[k]
    if (c === '(' || c === '[' || c === '⟦') depth++
    else if (c === ')' || c === ']' || c === '⟧') depth--
    if ((c === ',' && depth === 1) || depth === 0) {
      out.push(text.slice(from, k).trim())
      from = k + 1
      if (depth === 0) return k === text.length - 1 ? out : null
    }
  }
  return null
}

/**
 * 範囲の波括弧の付いた関数の定義 `f(x)=x^2\{x>0\}` を、場合分けの定義 `f(x)=@cases(x^(2),x>0)` にする（条件の外では値が無い。
 * `f(x)=x^2, x>0` のままでは定義と読まれず、f が使えない）。引数が名前だけの `名前(引数)=式` でなければ null。`more` は波括弧の外に書いた条件
 */
function limitedDefinition(latex: string, more?: Token[]): string | null {
  const conds: string[] = more ? [new Converter(more).run().trim()] : []
  let body = latex
  for (let r = peelRangeBraces(body); r; r = peelRangeBraces(body)) {
    conds.unshift(new Converter(tokenize(r.cond)).run().trim())
    body = r.body
  }
  const m = /^(\s*(?:[A-Za-z]|\{\w+\})(?:_\(?\w+\)?)?\s*\(\s*[A-Za-z]+(?:\s*,\s*[A-Za-z]+)*\s*\)\s*=)([^=<>≠]+)$/.exec(convertLatex(body))
  if (!m || splitsAtTop(`(${m[2]})`, 0)) return null
  const cond = conds.length === 1 ? conds[0] : conds.map((c) => `(${c})`).join('∧')
  const value = m[2].trim()
  // 組（曲線・ベクトル場の定義）は、成分ごとに
  const parts = textTupleParts(value)
  return `${m[1]} ${parts ? `(${parts.map((v) => `@cases(${v},${cond})`).join(',')})` : `@cases(${value},${cond})`}`
}

/**
 * 定義域を後ろに書いた関数の定義 `f(x)=x^2\ (0\le x\le1)`・`f(x)=x^2,\ x>0`（文書 33 の TI12）を、波括弧の `f(x)=x^2\{…\}` と同じ場合分けに。
 * 前は「変数 'f' はここでは使えません」の誤り。条件が引数の範囲で、右辺が 1 つの式のときだけ（曲線の定義は [`curveDefinition`]）
 */
function boundedDefinition(latex: string): string | null {
  if (!/\)\s*=/.test(latex) || !/[<>]|\\(?:lt|gt|leq?|geq?|leqq|geqq|leqslant|geqslant|in|neq?)(?![A-Za-z])/.test(latex)) return null
  const toks = tokenize(latex)
  if (toks.some((t) => t === '\\forall' || t === '\\exists' || t === '\\nexists' || t === '\\mid' || t === '\\mathbb') || inlineCases(toks)) return null
  const items = splitTop(toks, (t) => t === ',')
  const at = items.findIndex((it, k) => k > 0 && topTokens(it).some((t) => PAREN_CONDITION.has(t)) && !topTokens(it).includes('='))
  const tail = items.length === 1 ? trailingCondition(toks) : null
  const body = tail ? tail.body : at === 1 ? items[0] : null
  const cond = tail ? tail.cond : at === 1 && items.slice(1).every((it) => topTokens(it).some((t) => PAREN_CONDITION.has(t))) ? items.slice(1).flatMap((it, k) => (k > 0 ? [',', ...it] : it)) : null
  if (!body || !cond) return null
  const sides = splitTop(body, (t) => t === '=')
  if (sides.length !== 2 || topTokens(body).some((t) => PAREN_CONDITION.has(t))) return null
  const head = sides[0].filter((t) => !SPACES.has(t) && t !== '\\left' && t !== '\\right')
  const args = head.slice(head.indexOf('(') + 1, -1).filter((t) => t !== ',')
  // 引数の無い条件・引数を使わない値は、定義ではなく値の等式かもしれない
  if (head[0] === undefined || COORD_LETTERS.has(head[0]) || !args.some((a) => cond.includes(a)) || !args.some((a) => sides[1].includes(a))) return null
  return attemptNull(() => limitedDefinition(joinToks(body), spanInequalities(cond)))
}

/** 条件の中の区間 `t\in[0,1)` を、不等式 `0\le t<1` に（ほかの条件はそのまま） */
function spanInequalities(cond: Token[]): Token[] {
  return splitTop(cond, (t) => t === ',').flatMap((part, k) => {
    const spans = part.includes('\\in') ? namedSpans(part, (t) => /^[A-Za-z]$/.test(t) || PARAM_GREEK.has(t)) : null
    const written = spans?.flatMap((s, j) => [...(j > 0 ? [','] : []), ...tokenize(s.lo), s.strict[0] ? '<' : '\\le', s.name, s.strict[1] ? '<' : '\\le', ...tokenize(s.hi)])
    return [...(k > 0 ? [','] : []), ...(written ?? part)]
  })
}

/**
 * 範囲の波括弧の付いた、左辺の無い式 `f(x,y)\{条件\}` の本体（計算エンジンの文）に `z=` を付ける（#383）。
 * 条件の無い `f(x,y)` は計算エンジンが z = f(x, y) と読むが、`f(x,y), 条件` の並びは `|x|, |y| ≤ 1` と同じ略記（どちらも ≤ 1）に読まれるため。
 * 付けるのは x か y を使う 1 つの式だけ。関係・カンマ・集合の記号のある式、組（媒介変数表示・ベクトル場）、z・w・媒介変数を使う式、
 * 積分・極限など文字を束縛する命令（Σ・Π・場合分けは除く）を使う式は、そのまま返す
 */
function explicitHeight(text: string): string {
  let depth = 0
  for (let k = 0; k < text.length; k++) {
    const c = text[k]
    if (c === '(' || c === '[') {
      // 名前（f・f_1・{name}・f'・@sum）の後でない括弧の中のカンマは、引数でなく組 (−y, x)
      if (c === '(' && !/[A-Za-z}'](?:_?\d+)?\s*$/.test(text.slice(0, k)) && splitsAtTop(text, k)) return text
      depth++
    } else if (c === ')' || c === ']') depth--
    else if (depth === 0 && /[=<>,;:"…≠∈∉⊆⊂⊇⊃⊊∣⇒⇔¬∧∨∪∩∖△∀∃⦃⦄⟦⟧°]/.test(c)) return text
  }
  if (/@(?!(?:sum|prod|cases)\b)/.test(text)) return text
  // 関数の名前・{名前} を除いた、1 文字ずつの名前
  const letters = text.replace(/@\w+|\{\w+\}/g, ' ').replace(/[A-Za-z]{2,}/g, (w) => (ENGINE_NAME_SET.has(w) ? ' ' : w))
  return /[xy]/.test(letters) && !/[zwtuv]/.test(letters) ? `z=${text.trimStart()}` : text
}

/** 変換できなければ null */
function attemptNull<T>(read: () => T): T | null {
  try {
    return read()
  } catch (e) {
    if (e instanceof LatexError) return null
    throw e
  }
}

/** `text[open]` の括弧の中の、いちばん外側にカンマがあるか */
function splitsAtTop(text: string, open: number): boolean {
  let depth = 0
  for (let k = open; k < text.length; k++) {
    const c = text[k]
    if (c === '(' || c === '[' || c === '⟦') depth++
    else if (c === ')' || c === ']' || c === '⟧') {
      if (--depth === 0) return false
    } else if (c === ',' && depth === 1) return true
  }
  return false
}

// ---- 略した書き方の読み替え（2026-12-08 の AB2a。調べた表は「略した書き方の調査」）----

/** 括弧の中の条件にあれば、後ろの括弧を条件と読む関係の記号（= は引数・点での値と紛れるので入れない） */
const PAREN_CONDITION = new Set([...RANGE_RELATIONS, ...RELATIONS, '\\in', '\\notin', '\\ne', '\\neq', '≠', '∈', '∉'].filter((t) => t !== '='))

/** 行の中の 1 つのかたまりの関係の記号（= と不等号・≠・∈）か */
const isRelationTok = (t: Token) => t === '=' || PAREN_CONDITION.has(t)

/** 名前の関数の引数の括弧の前に来る書体の命令（`\operatorname{locus}(…)` の括弧は条件にしない） */
const NAME_FONTS = new Set(['\\operatorname', '\\mathrm', '\\text', '\\mathit', '\\textrm', '\\mathbb', '\\mathcal', '\\mathsf', '\\mathscr', '\\mathfrak', '\\mathtt'])

/** 乱数の名前になりうる字句か: 大文字・座標でないギリシャ文字 */
const isRandomLetter = (t: Token) => /^[A-Z]$/.test(t) || (t.startsWith('\\') && isNameCommand(t.slice(1)))

/**
 * `P(…)` の括弧の中が、確率の条件か（文書 25 の FV0）: カンマで分けたどれもが関係で、比べているものに乱数の名前（大文字・ギリシャ文字）がある。
 * 後ろの括弧の範囲 `(1-t)A+tP\ (0\le t\le1)`（J4）は、真ん中が媒介変数・座標なので条件のまま。関係の無い `P(x)`・`P(1,2)` も今までどおり
 */
function isEvent(inner: Token[]): boolean {
  return splitTop(inner, (t) => t === ',').every((part) => {
    const sides = splitTop(part, isRelationTok)
    return sides.length > 1 && (sides.length === 3 ? [sides[1]] : sides).some((side) => side.some(isRandomLetter))
  })
}

/** 深さ 0 の字句（括弧の中を除く） */
function topTokens(toks: Token[]): Token[] {
  const out: Token[] = []
  let depth = 0
  for (let k = 0; k < toks.length; k++) {
    const t = toks[k]
    if (t === '\\left' || t === '\\right') {
      depth += t === '\\left' ? 1 : -1
      k++
      continue
    }
    if (t === '{' || t === '(' || t === '[' || t === '\\{' || t === '\\begin') depth++
    else if (t === '}' || t === ')' || t === ']' || t === '\\}' || t === '\\end') depth--
    else if (depth === 0) out.push(t)
  }
  return out
}

/**
 * 式の最後の括弧 `(…)`・`\left(…\right)` の中が条件（括弧の中の外側に不等号・∈・≠）なら、括弧の前（body）と中身（cond）。
 * 教科書の後ろの括弧の定義域 `y=x^2\ (0\le x\le2)`（J4）。括弧の前が空・関係や演算の記号・関数の名前（`\operatorname{locus}(…)`・`\sin(…)`）なら null
 */
function trailingCondition(toks: Token[]): { body: Token[]; cond: Token[] } | null {
  let n = toks.length
  while (n > 0 && SPACES.has(toks[n - 1])) n--
  if (n < 4 || toks[n - 1] !== ')') return null
  const lr = toks[n - 2] === '\\right'
  // 対応する開き括弧（同じ深さ）
  let depth = 0
  let start = -1
  for (let k = n - 1; k >= 0; k--) {
    const t = toks[k]
    const prev = toks[k - 1]
    if (prev === '\\right' || prev === '\\left') {
      depth += prev === '\\right' ? 1 : -1
      k--
      if (depth === 0) {
        start = k
        break
      }
      continue
    }
    if (t === ')' || t === ']' || t === '}' || t === '\\}') depth++
    else if (t === '(' || t === '[' || t === '{' || t === '\\{') depth--
    if (depth === 0) {
      start = k
      break
    }
  }
  if (start <= 0 || (lr ? toks[start] !== '\\left' || toks[start + 1] !== '(' : toks[start] !== '(')) return null
  const cond = toks.slice(start + (lr ? 2 : 1), n - (lr ? 2 : 1))
  if (!topTokens(cond).some((t) => PAREN_CONDITION.has(t))) return null
  // E(\le,2) の ≤ は、関係を渡す引数（文書 29）
  if (splitTop(cond, (t) => t === ',').some((part) => PAREN_CONDITION.has(part.filter((t) => !SPACES.has(t)).join('')))) return null
  let b = start - 1
  while (b >= 0 && SPACES.has(toks[b])) b--
  if (b < 0) return null
  const before = toks[b]
  // P(X\le1) は確率（文書 25 の FV0。Converter.probability が読む）
  if (before === 'P' && isEvent(splitTop(cond, (t) => t === '\\mid')[0])) return null
  // 括弧の前が値の終わり（数・文字 1 つ・閉じ括弧・名前の命令）のときだけ。演算・関係・\neg の後や、続けて書いた名前 @cases(…)・f o r(…) の引数は条件にしない
  const valueEnd = /^[A-Za-z0-9.'!|)\]}]$/.test(before) ||
    // 1+x+x^2+\cdots\ (|x|<1)
    ['\\cdots', '\\ldots', '\\dots', '\\dotsb', '…'].includes(before) ||
    // \sin\theta (0\le\theta\le\pi): ギリシャ文字の後は、括弧の中がその文字の範囲だけのとき
    (PARAM_GREEK.has(before) && spansOf(cond)?.some((s) => s.name === before)) ||
    (before.startsWith('\\') && (isNameCommand(before.slice(1)) || ['\\pi', '\\infty', '\\prime', '\\rvert', '\\vert', '\\rfloor', '\\rceil', '\\rbrack', '\\rVert', '\\Vert'].includes(before)))
  if (!valueEnd || (/^[A-Za-z]$/.test(before) && (toks[b - 1] === '@' || (/^[A-Za-z]$/.test(toks[b - 1] ?? '') && !(spansOf(cond) && !callName(toks, b)))))) return null
  if (before === '}') {
    // \operatorname{locus}(…)・\mathrm{f}(…) は名前の関数の引数
    let d = 0
    let k = b
    for (; k >= 0; k--) {
      if (toks[k] === '}') d++
      else if (toks[k] === '{' && --d === 0) break
    }
    if (NAME_FONTS.has(toks[k - 1] ?? '')) return null
  }
  return { body: toks.slice(0, b + 1), cond }
}

/** 字句 b で終わる続けて書いた英字が、命令の名前（@cases など）か、よく使う関数・つなぎの語か（文字の積 -hy・zx ではない） */
function callName(toks: Token[], b: number): boolean {
  let k = b
  while (k >= 0 && /^[A-Za-z]$/.test(toks[k])) k--
  return toks[k] === '@' || /^(?:for|if|when|or|and|mod|max|min|gcd|lcm|sin|cos|tan|exp|log|ln|det|dim|sup|inf)$/.test(toks.slice(k + 1, b + 1).join(''))
}

/**
 * 1 行の場合分け `f(x)=x\ (x\ge0),\ -x\ (x<0)`（J5）: 「左辺 = 値 (条件), 値 (条件), …」を `\begin{cases}` と同じにする。
 * 最後の値だけは条件が無くてもよい（それ以外の場合）。当てはまらなければ null
 */
function inlineCases(toks: Token[]): Token[] | null {
  const items = splitTop(toks, (t) => t === ',')
  if (items.length < 2) return null
  const first = items[0]
  const eq = topTokens(first).filter((t) => t === '=').length === 1 ? splitTop(first, (t) => t === '=') : null
  if (!eq || eq.length !== 2 || eq[0].length === 0) return null
  const rows: Token[] = []
  const pieces = [eq[1], ...items.slice(1)]
  for (const [k, piece] of pieces.entries()) {
    const c = trailingCondition(piece)
    const value = c ? c.body : piece
    if (topTokens(value).some(isRelationTok) || value.every((t) => SPACES.has(t))) return null
    if (!c && (k < pieces.length - 1 || k < 2)) return null
    if (k > 0) rows.push('\\\\')
    rows.push(...value, ...(c ? ['&', ...c.cond] : []))
  }
  return [...eq[0], '=', ...rawTokenize('\\begin{cases}'), ...rows, ...rawTokenize('\\end{cases}')]
}

/** 条件が 1 つの名前の範囲か（`0\le t\le\pi`・`t\in[0,\pi]`。カンマで並べてもよい） */
function isSpan(cond: Token[]): boolean {
  return splitTop(cond, (t) => t === ',').every((part) => {
    const top = topTokens(part)
    return top.includes('\\in') || top.includes('∈') || top.filter((t) => PAREN_CONDITION.has(t)).length === 2
  })
}

/**
 * 値が点になる式か: 組に数を掛けた・足した式 `2(\cos t,\sin t)`・`(1,2)+3(\cos t,\sin t)`、複素数の式 `re^{it}`（関係の記号・外側のカンマの無いもの）。#385
 */
function movingPoint(ts: Token[]): boolean {
  const top = topTokens(ts)
  if (top.some((t) => t === ',' || t === '\\mid' || t === '=' || PAREN_CONDITION.has(t))) return false
  if (ts.some((t) => COORD_LETTERS.has(t))) return false
  for (let k = 0; k < ts.length; k++) {
    const span = bracketSpan(ts, k, ['('])
    if (!span) continue
    // 関数の引数 f(a,b)・\max(a,b) は組でない
    const before = ts[k - 1] ?? ''
    const call = /^[f-hF-Hu-wpqPQ']$/.test(before) || before.startsWith('\\') && !['\\cdot', '\\times', '\\pi', '\\left'].includes(before) && !PARAM_GREEK.has(before)
    if (!call && splitTop(span.inner, (t) => t === ',').length >= 2) return true
    k = span.next - 1
  }
  return ts.includes('i') && ts.includes('^') && ts.includes('e')
}

/**
 * 媒介変数の組の後ろの括弧が媒介変数だけの範囲 `(\cos t,\sin t)\ (0\le t\le\pi)`（J4・H4）なら、集合 `\{(\cos t,\sin t)\mid 0\le t\le\pi\}`
 */
function parametricRange(body: Token[], cond: Token[]): Token[] | null {
  let b = body.length
  while (b > 0 && SPACES.has(body[b - 1])) b--
  const ts = body.slice(0, b)
  const span = bracketSpan(ts, 0, ['('])
  const tuple = span !== null && span.next === ts.length && splitTop(span.inner, (t) => t === ',').length >= 2
  if (!tuple && !(movingPoint(ts) && isSpan(cond))) return null
  if (cond.some((t) => COORD_LETTERS.has(t))) return null
  return ['\\left', '\\{', ...ts, '\\mid', ...cond, '\\right', '\\}']
}

/**
 * 範囲の欄で描く媒介変数の行（2026-12-09 の AB3）: `(\cos t,\sin t)\ (0\le t\le\pi)`・`(s,t,st)\ (0\le s,t\le1)`。
 * 画面は行を書いたまま、本体 body を普通の媒介変数の曲線・曲面として、範囲を行の範囲の欄に入れて描く（像集合の点で描かない）
 */
export interface ParamRangeRow {
  /** 行の本体（LaTeX）。媒介変数の名前は、計算エンジンが読める t・u・v に付け替えてある */
  body: string
  /** 欄の名前（t・u・v。行に書いた順）→ [最小, 最大]（LaTeX） */
  ranges: Record<string, [string, string]>
  /** 欄の名前 → 端を含まない（< で書いた）か [最小の側, 最大の側] */
  strict: Record<string, [boolean, boolean]>
  /** 欄の名前 → 行に書いた名前（LaTeX。\theta・s） */
  written: Record<string, string>
  /** 写像の行 z ↦ f(z) だけ: 範囲が極座標（r・θ）か */
  polar?: boolean
}

/**
 * 媒介変数の曲線・曲面 1 つの後ろに範囲を波括弧で書いた行 `(t^2,(1-t)^2)\left\{0\le t\le1\right\}`（並べた `\{…\}\{…\}` も）を、
 * 丸括弧で書いた形 `(t^2,(1-t)^2)\left(0\le t\le1\right)` にする（#381。前は組と条件の連立に読み、「表示中の座標を使った式に」の誤りになった）。
 * 組でない・範囲に座標 x, y, z を使う（点の条件）なら null
 */
function bracedCurveRange(latex: string): string | null {
  const listed = listedCurveRange(latex)
  if (listed) return listed
  const conds: string[] = []
  let body = latex
  for (let r = peelRangeBraces(body); r; r = peelRangeBraces(body)) {
    conds.unshift(r.cond)
    body = r.body
  }
  if (conds.length === 0) return null
  const cond = conds.join(',')
  return parametricRange(tokenize(body), tokenize(cond)) ? `${body}\\left(${cond}\\right)` : null
}

/**
 * 範囲をカンマか空きの後に続けて書いた曲線・曲面 `x=\cos t,\ y=\sin t,\ 0\le t\le\pi`・`(\cos t,\sin t)\quad t\in[0,\pi]` を、
 * 丸括弧で書いた形 `x=\cos t,\ y=\sin t\left(0\le t\le\pi\right)` にする。当てはまらなければ null
 */
function listedCurveRange(latex: string): string | null {
  if (!/\\le|\\lt|<|≤|\\in(?![a-z])|∈/.test(latex)) return null
  // 括弧（半開区間 (0, 1] も）が、その中で閉じているか
  const closed = (text: string) => {
    let depth = 0
    for (const c of text) {
      depth += '([{'.includes(c) ? 1 : ')]}'.includes(c) ? -1 : 0
      if (depth < 0) return false
    }
    return depth === 0
  }
  for (const m of latex.matchAll(/,|\\q?quad(?![a-z])/g)) {
    const body = latex.slice(0, m.index).replace(/(?:,|\\[,;: ]|\\q?quad|\s)+$/, '')
    const cond = latex.slice(m.index + m[0].length).replace(/^(?:,|\\[,;: ]|\\q?quad|\s)+/, '')
    if (body === '' || cond === '' || cond.startsWith('(') || cond.startsWith('\\left') || cond.includes('=') || !closed(body) || !closed(cond)) continue
    let b: Token[]
    let c: Token[]
    try {
      b = tokenize(body)
      c = tokenize(cond)
    } catch {
      // 途中のカンマで切ると、読めない（閉じていない括弧など）
      continue
    }
    if (!isSpan(c) || !spansOf(c)) continue
    if (coordinateEquations(b) || (b.includes(',') && parametricRange(b, c))) return `${body}\\left(${cond}\\right)`
  }
  return null
}

/** 範囲 1 つ（a ≤ t ≤ b） */
interface Span {
  name: Token
  lo: string
  hi: string
  strict: [boolean, boolean]
}

/** 条件が名前ごとの区間（a ≤ t ≤ b・t ∈ [a, b]・並べた名前の略）だけなら、その並び */
function spansOf(cond: Token[]): Span[] | null {
  return namedSpans(cond, (t) => (/^[A-Za-z]$/.test(t) && !COORD_LETTERS.has(t) && t !== 'e' && t !== 'i' && t !== 'd') || PARAM_GREEK.has(t))
}

/** 条件が、`isName` の名前ごとの範囲だけなら、その範囲。ほかは null */
function namedSpans(cond: Token[], isName: (t: Token) => boolean): Span[] | null {
  const conds = paramConditions(joinToks(cond))
  if (!conds || conds.length === 0) return null
  const found: Span[] = []
  for (const c of conds) {
    if (c.parts.length !== 3 || c.integer !== undefined) return null
    const less = c.rels.every((r) => r === '<' || r === '<=')
    if (!less && !c.rels.every((r) => r === '>' || r === '>=')) return null
    const name = c.parts[1].trim()
    if (!isName(name) || found.some((f) => f.name === name)) return null
    const [lo, hi] = less ? [c.parts[0], c.parts[2]] : [c.parts[2], c.parts[0]]
    const strict = c.rels.map((r) => r === '<' || r === '>') as [boolean, boolean]
    found.push({ name, lo: lo.trim(), hi: hi.trim(), strict: less ? strict : [strict[1], strict[0]] })
  }
  return found
}

/**
 * 1 つの値の式の後ろの範囲 `B(s)+tB'(s)\ (0\le t\le1)`・`P(a,u,v)\ (0\le u,v\le1)`・`\frac1{1+it}\ (0\le t\le9)`（文書 33 の TI12）。
 * 前は「= か不等号を付けて」の誤り。値が点・複素数になる式かは計算エンジンが決める
 */
function isCurveValue(body: Token[], cond: Token[]): boolean {
  return !topTokens(body).some((t) => t === ',' || t === '\\mid' || isRelationTok(t)) && !body.some((t) => COORD_LETTERS.has(t) || t === '\\{') && !cond.some((t) => COORD_LETTERS.has(t)) && isSpan(cond)
}

/**
 * 時刻 t の微分方程式の行に書いた、解く時間 `x'=y,\ y'=-x\ (0\le t\le40)`・`…,\ 0\le t\le40`（文書 33 の TI12）。前は「行ごとに x' = 式」の誤り。
 * t が時刻と分かる行（x の導関数か、t のある行）だけ。y' = f(x, y) の独立変数は x なので、t の範囲は意味が無い
 */
function odeRange(toks: Token[]): ParamRangeRow | null {
  if (!toks.some((t) => t === "'" || t === '\\prime' || t === '\\dot' || t === '\\ddot' || t === '\\frac')) return null
  const found: Span[] = []
  const rest: Token[][] = []
  for (const item of splitTop(toks, (t) => t === ',')) {
    const top = topTokens(item)
    const alone = !top.includes('=') && top.some((t) => PAREN_CONDITION.has(t))
    const tail = alone ? null : trailingCondition(item)
    const spans = alone ? spansOf(item) : tail && spansOf(tail.cond)
    if (alone && !spans) return null
    if (spans) found.push(...spans)
    if (!alone) rest.push(spans ? tail!.body : item)
  }
  if (found.length !== 1 || found[0].name !== 't' || rest.length === 0 || !rest.every((r) => r.includes('='))) return null
  const body = joinToks(rest.flatMap((r, k) => (k > 0 ? [',', ...r] : r))).trim()
  const flat = body.replace(/[\s{}]/g, '')
  const derivative = /[A-Za-z](?:'|\^\\prime)|\\d?dot[A-Za-z]|\\frac(?:d[A-Za-z]|d\^2[A-Za-z])/
  if (!derivative.test(flat) || !(/x(?:'|\^\\prime)|\\d?dotx|\\frac(?:d|d\^2)xd/.test(flat) || rest.flat().includes('t'))) return null
  const [f] = found
  return { body, ranges: { t: [f.lo, f.hi] }, strict: { t: f.strict }, written: { t: 't' } }
}

/** 字句ごとに、命令の名前 `\operatorname{…}`・`\mathrm{…}` の中の字か */
function commandLetters(ts: Token[]): boolean[] {
  const out = ts.map(() => false)
  for (let k = 0; k < ts.length; k++) {
    if (!NAME_FONTS.has(ts[k]) || ts[k + 1] !== '{') continue
    for (let j = k + 2; j < ts.length && ts[j] !== '}'; j++) out[j] = true
  }
  return out
}

/** 名前 n が積分の変数（∫ … dn）か */
const integrated = (ts: Token[], n: Token) => ts.some((t) => SINGLE_INTEGRALS.has(t)) && ts.some((t, k) => t === 'd' && ts.slice(k + 1).find((u) => !SPACES.has(u)) === n)

/**
 * 写像の行の範囲 `z\mapsto z^2\ (-1\le\operatorname{Re}z\le1,\ 0\le\operatorname{Im}z\le2)`（文書 33 の TI12）→ 行の範囲の欄 re・im。
 * 極座標 `(0\le r\le1,\ 0\le\theta\le\frac\pi2)`・`(1\le\left|z\right|\le2,\ 0\le\arg z\le\pi)` は、欄 r・theta（書かない角は 1 周）
 */
function mapRange(toks: Token[]): ParamRangeRow | null {
  if (!toks.includes('\\mapsto')) return null
  const tail = trailingCondition(toks)
  if (!tail) return null
  const row: ParamRangeRow = { body: joinToks(tail.body).trim(), ranges: {}, strict: {}, written: {} }
  for (const part of splitTop(tail.cond, (t) => t === ',')) {
    const rels = topTokens(part).filter(isRelationTok)
    const sides = splitTop(part, isRelationTok).map((e) => joinToks(e.filter((t) => !SPACES.has(t))).trim())
    const name = /^\\(?:operatorname\s*\{(Re|Im)\}|(Re|Im|real|imag))\s*(?:\\left)?\(?\s*z\s*(?:\\right)?\)?$/.exec(sides[1] ?? '')
    if (sides.length !== 3 || !rels.every((r) => LESS.has(r))) return null
    const k = name ? (/^(?:Re|real)$/.test(name[1] ?? name[2]) ? 're' : 'im') : polarName(sides[1])
    if (k === null) return null
    if (k in row.ranges) return null
    row.ranges[k] = [sides[0], sides[2]]
    row.strict[k] = rels.map((r) => r === '<' || r === '\\lt') as [boolean, boolean]
    row.written[k] = sides[1]
  }
  const names = Object.keys(row.ranges)
  if (names.length === 0) return null
  row.polar = names.some((k) => k === 'r' || k === 'theta')
  // 直交座標と極座標を混ぜた範囲は読まない
  if (row.polar && names.some((k) => k === 're' || k === 'im')) return null
  if (row.polar && !('theta' in row.ranges)) {
    row.ranges.theta = ['-\\pi', '\\pi']
    row.strict.theta = [false, false]
    row.written.theta = '\\theta'
  }
  return row
}

/** 極座標の名前: r・|z| は欄 r、θ・arg z・Arg z は欄 theta。ほかは null */
function polarName(s: string): 'r' | 'theta' | null {
  const t = s.replace(/\\(?:left|right|,|;|!)/g, '').replace(/\s/g, '')
  if (/^(?:r|\|z\||\\vertz\\vert|\\lvertz\\rvert)$/.test(t)) return 'r'
  return /^(?:\\theta|\\arg\(?z\)?|\\operatorname\{[Aa]rg\}\(?z\)?)$/.test(t) ? 'theta' : null
}

/**
 * 4 つ以上の番号つきの媒介変数の範囲 `(t_1\cos t_2,…)\ (0\le t_1\le1,\ …,\ 0\le t_4\le1)`（文書 33 の TI12。前は「入力変数は 3 つまで」の誤り）。
 * 名前だけの組 `(t_1,t_2,t_3,t_4)` は、今までどおり点の集合の領域
 */
function manyRanges(toks: Token[]): ParamRangeRow | null {
  const tail = trailingCondition(toks)
  if (!tail || !parametricRange(tail.body, tail.cond)) return null
  const conds = paramConditions(joinToks(tail.cond))
  if (!conds || conds.length < 4) return null
  const body = joinToks(tail.body).trim()
  const row: ParamRangeRow = { body, ranges: {}, strict: {}, written: {} }
  for (const c of conds) {
    const name = /^t_\{?(\d)\}?$/.exec((c.parts[1] ?? '').replace(/\s/g, ''))
    if (!name || c.parts.length !== 3 || c.integer !== undefined || !c.rels.every((r) => r === '<' || r === '<=') || /t_/.test(c.parts[0] + c.parts[2])) return null
    const k = `t${name[1]}`
    if (k in row.ranges || !new RegExp(`t_\\{?${name[1]}`).test(body.replace(/\s/g, ''))) return null
    row.ranges[k] = [c.parts[0].trim(), c.parts[2].trim()]
    row.strict[k] = c.rels.map((r) => r === '<') as [boolean, boolean]
    row.written[k] = c.parts[1]
  }
  return /^(?:\\left)?\((?:t_\{?\d\}?,?)+(?:\\right)?\)$/.test(body.replace(/\s/g, '')) ? null : row
}

/**
 * カンマの後ろに書いた範囲 `\gamma(t)=(t,t^2),\ -5\le t\le5`・`S(u,v)=(…),\ 0\le u\le1,\ 0\le v\le1` の、本体と範囲（[`curveDefinition`] に渡す）。
 * 行の文は場合分けのまま（ほかの行の積分が使う）で、範囲だけを欄に写す。写さないと、欄の 0〜2π と重なる所しか描かれない
 */
function commaCondition(toks: Token[]): { body: Token[]; cond: Token[] } | null {
  const parts = splitTop(toks, (t) => t === ',')
  const from = parts.findIndex((p, k) => k > 0 && topTokens(p).some((t) => PAREN_CONDITION.has(t)))
  if (from !== 1 || !parts[0].includes('=')) return null
  const cond = parts.slice(1).flatMap((p, k) => (k > 0 ? [',', ...p] : p)).filter((t) => !SPACES.has(t))
  return { body: parts[0], cond }
}

/**
 * 曲線・曲面の定義の後ろの範囲 `\gamma(t)=(\cos t,\sin t)\ (0\le t\le4\pi)`（文書 33 の TI12）。前は「両側を同じ成分の数に」の誤り。
 * 定義の行は引数の名前のまま渡し、範囲は引数の順に欄 t（2 つ以上なら u・v・t）に入れる
 */
function curveDefinition(toks: Token[], tail = trailingCondition(toks)): ParamRangeRow | null {
  if (!tail || !isSpan(tail.cond)) return null
  const sides = splitTop(tail.body, (t) => t === '=')
  if (sides.length !== 2) return null
  const head = sides[0].filter((t) => !SPACES.has(t) && t !== '\\left' && t !== '\\right')
  const open = head.indexOf('(')
  if (open < 1 || head[head.length - 1] !== ')' || !parametricRange(sides[1].filter((t) => !SPACES.has(t)), tail.cond)) return null
  const args = head.slice(open + 1, -1).filter((t) => t !== ',')
  const found = spansOf(tail.cond)
  if (!found || args.length === 0 || args.length > 3 || new Set(args).size < args.length || args.some((t) => COORD_LETTERS.has(t))) return null
  if (found.some((f) => !args.includes(f.name) || rawTokenize(`${f.lo} ${f.hi}`).some((t) => args.includes(t)))) return null
  const fields = args.length === 1 ? ['t'] : ['u', 'v', 't']
  const row: ParamRangeRow = { body: joinToks(tail.body).trim(), ranges: {}, strict: {}, written: {} }
  for (const f of found) {
    const k = fields[args.indexOf(f.name)]
    row.ranges[k] = [f.lo, f.hi]
    row.strict[k] = f.strict
    row.written[k] = f.name
  }
  return row
}

/**
 * 座標を媒介変数の式で書いた本体 `(x,y)=(\cos t,\sin t)`・`x=\cos t,\ y=\sin t`・`\begin{cases}x=\cos t\\y=\sin t\end{cases}` を、
 * 媒介変数の組 `(\cos t,\sin t)` にする（範囲の無い行は計算エンジンが同じに読む）。書いていない座標は 0。当てはまらなければ null
 */
function coordinateEquations(body: Token[]): Token[] | null {
  let ts = body.filter((t) => !SPACES.has(t) && t !== '&')
  const text = ts.join('')
  if (/^\\begin\{(cases|aligned)\}/.test(text)) {
    const close = ts.indexOf('}')
    const end = ts.lastIndexOf('\\end')
    if (end < close || ts[ts.length - 1] !== '}' || ts.indexOf('\\begin', close) > 0) return null
    ts = ts.slice(close + 1, end).map((t) => (t === '\\\\' ? ',' : t))
    while (ts[ts.length - 1] === ',') ts.pop()
  }
  const parts = splitTop(ts, (t) => t === ',').map((p) => splitTop(p, (t) => t === '='))
  if (parts.some((p) => p.length !== 2)) return null
  let names = parts.map((p) => p[0].join(''))
  let values = parts.map((p) => p[1])
  if (parts.length === 1) {
    const inside = (side: Token[]) => {
      const span = bracketSpan(side, 0, ['('])
      return span !== null && span.next === side.length ? splitTop(span.inner, (t) => t === ',') : []
    }
    names = inside(parts[0][0]).map((n) => n.join(''))
    values = inside(parts[0][1])
  }
  const axes = ['x', 'y', 'z']
  if (names.length < 2 || names.length !== values.length || new Set(names).size < names.length || names.some((n) => !axes.includes(n))) return null
  if (values.some((v) => v.length === 0 || v.some((t) => COORD_LETTERS.has(t)))) return null
  const items = (names.includes('z') ? axes : axes.slice(0, 2)).map((a) => values[names.indexOf(a)] ?? ['0'])
  return ['\\left', '(', ...items.flatMap((v, k) => (k > 0 ? [',', ...v] : v)), '\\right', ')']
}

/** 範囲も中に並べた連立 `\begin{cases}x=\cos t\\y=\sin t\\0\le t\le\pi\end{cases}` を、カンマで並べた行に。ほかはそのまま */
function listedSystem(latex: string): string {
  const system = /^\s*\\begin\{(cases|aligned)\}((?:(?!\\begin)[^])*)\\end\{\1\}\s*$/.exec(latex)
  const lines = system?.[2].replace(/&/g, '').split('\\\\').map((l) => l.trim()).filter((l) => l !== '') ?? []
  return lines.length > 1 && /<|\\l(?:e|t|eq)(?![A-Za-z])|\\in(?![A-Za-z])/.test(lines[lines.length - 1]) ? lines.join(',') : latex
}

/** 番号の付いた連立の微分方程式の行か（views/numberedOde.ts） */
function numberedOdeLine(latex: string): boolean {
  if (!latex.includes('_') || !/'|\\prime|\\d?dot(?![A-Za-z])|\\frac/.test(latex)) return false
  try {
    return numberedOdeNames([latexToText(latex)])[0] !== null
  } catch {
    return false
  }
}

/**
 * 行が「媒介変数の組 (後ろの括弧に媒介変数ごとの範囲)」なら、その本体と範囲（AB3）。
 * 条件が名前ごとの区間（a ≤ t ≤ b・t ∈ [a, b]・並べた名前の略）だけで、端が媒介変数を使わないときだけ。ほかは null（今までの集合の読み）
 */
export function paramRangeRow(latex: string): ParamRangeRow | null {
  // 番号の付いた連立 \dot x_i=…,\ 0\le t\le 6 は、時間の範囲も計算エンジンが読む（範囲の欄に移すと、ほかの行へ渡す文と食い違う）
  if (numberedOdeLine(latex)) return null
  latex = listedSystem(latex)
  latex = bracedCurveRange(latex) ?? latex
  if (!/\)|'|\\d?dot/.test(latex)) return null
  let toks: Token[]
  try {
    toks = tokenize(normalizeExternalLatex(latex))
  } catch {
    return null
  }
  const written = trailingCondition(toks)
  const tuple = written && coordinateEquations(written.body)
  if (tuple) toks = [...tuple, '(', ...written.cond, ')']
  if (toks.some((t) => t === '\\exists' || t === '\\nexists' || t === '\\forall' || t === '\\pmod') || inlineCases(toks)) return null
  const later = odeRange(toks) ?? curveDefinition(toks) ?? mapRange(toks) ?? manyRanges(toks)
  if (later) return later
  const comma = commaCondition(toks)
  const listed = comma && curveDefinition(toks, comma)
  // 文は書いた行のまま（場合分け）。欄には範囲だけ
  if (listed) return { ...listed, body: latex }
  const tail = trailingCondition(toks)
  if (!tail || !(parametricRange(tail.body, tail.cond) || isCurveValue(tail.body, tail.cond))) return null
  const found = spansOf(tail.cond)
  if (!found) return null
  let b = tail.body.length
  while (b > 0 && SPACES.has(tail.body[b - 1])) b--
  const body = tail.body.slice(0, b)
  const names = found.map((f) => f.name)
  // 端に媒介変数（長方形でない範囲 0 ≤ s ≤ t）・本体に使っていない名前は、集合の読みのまま
  if (found.some((f) => rawTokenize(`${f.lo} ${f.hi}`).some((t) => names.includes(t)))) return null
  // 命令の名前 \operatorname{round} の中の字は、媒介変数ではない
  const named = commandLetters(body)
  const letters = body.filter((_, k) => !named[k])
  if (found.length === 0 || found.length > 3 || names.some((n) => !letters.includes(n))) return null
  // 媒介変数の名前を t・u・v に付け替える（集合の読みと同じ: 1 つなら t、2 つ以上なら u, v, t）。本体の付け替え先の文字が媒介変数でなければ、集合の読みのまま
  const targets = names.length === 1 ? ['t'] : ['u', 'v', 't'].slice(0, Math.max(names.length, 2))
  // 積分の変数 ∫_0^t cos(u²) du の u は、付け替え先に使わなければ、そのままでよい
  const free = targets.filter((n) => !names.includes(n))
  if (letters.some((t) => ['t', 'u', 'v'].includes(t) && !names.includes(t) && (!integrated(letters, t) || names.some((n) => !targets.includes(n))))) return null
  const rename = new Map<Token, Token>(names.map((n) => [n, targets.includes(n) ? n : free.shift()!]))
  if ([...rename.values()].some((v) => v === undefined)) return null
  const row: ParamRangeRow = { body: joinToks(body.map((t, k) => (named[k] ? t : (rename.get(t) ?? t)))).trim(), ranges: {}, strict: {}, written: {} }
  for (const f of found) {
    const k = rename.get(f.name)!
    row.ranges[k] = [f.lo, f.hi]
    row.strict[k] = f.strict
    row.written[k] = f.name
  }
  return row
}

/**
 * 範囲の欄で描く媒介変数の行（paramRangeRow）の後ろの括弧を、範囲 ranges（欄の名前 → [最小, 最大]）で書き直した行（AB3。欄を手で変えたとき）。
 * 本体と括弧の書き方（\left( … \right) か ( … )）はそのまま。範囲が全部同じなら並べた名前の略（0 ≤ s, t ≤ 1）。当てはまらなければ null
 */
export function withParamRanges(latex: string, ranges: Record<string, [string, string]>): string | null {
  const row = paramRangeRow(latex)
  if (!row) return null
  latex = listedSystem(latex)
  // 範囲を波括弧で書いた行は、丸括弧の形に直して書く（#381）
  latex = bracedCurveRange(latex) ?? latex
  // 行の最後の括弧（同じ深さ）を、文字の位置で探す
  const re = /\\left\s*\(|\\right\s*\)|\\[A-Za-z]+|\\.|[()]/g
  const marks: { s: number; e: number; open: boolean; lr: boolean }[] = []
  for (const m of latex.matchAll(re)) {
    const t = m[0]
    if (t === '(' || t === ')' || /^\\(left|right)\s*[()]$/.test(t)) marks.push({ s: m.index, e: m.index + t.length, open: t.endsWith('('), lr: t.startsWith('\\') })
  }
  if (row.written.t === 't' && odeRange(tokenize(normalizeExternalLatex(latex)))) {
    const [lo, hi] = ranges.t ?? row.ranges.t
    return `${row.body}\\ \\left(${lo}${row.strict.t[0] ? '<' : '\\le '}t${row.strict.t[1] ? '<' : '\\le '}${hi}\\right)`
  }
  // カンマの後ろに範囲を並べた定義は、カンマのまま書き直す
  const comma = commaCondition(tokenize(normalizeExternalLatex(latex)))
  if (comma && row.body === latex) {
    const spans = Object.keys(row.ranges).map((k) => {
      const [lo, hi] = ranges[k] ?? row.ranges[k]
      return `${lo}${row.strict[k][0] ? '<' : '\\le '}${row.written[k].trim()}${row.strict[k][1] ? '<' : '\\le '}${hi}`
    })
    // 定義の部分は、書いた字のまま（括弧の外の初めのカンマまで）
    let depth = 0
    const cut = [...latex].findIndex((c) => {
      depth += '([{'.includes(c) ? 1 : ')]}'.includes(c) ? -1 : 0
      return c === ',' && depth === 0
    })
    const out = `${latex.slice(0, cut)},\\ ${spans.join(',\\ ')}`
    return paramRangeRow(out) ? out : null
  }
  const end = marks.at(-1)
  if (!end || end.open || latex.slice(end.e).trim() !== '') return null
  let depth = 0
  let start = -1
  for (let k = marks.length - 1; k >= 0; k--) {
    depth += marks[k].open ? -1 : 1
    if (depth === 0) {
      start = k
      break
    }
  }
  if (start < 0) return null
  const open = marks[start]
  const keys = Object.keys(row.ranges)
  const rel = (strict: boolean) => (strict ? '<' : '\\le ')
  const item = (k: string, names: string) => {
    const [lo, hi] = ranges[k] ?? row.ranges[k]
    const [sl, sh] = row.strict[k]
    return `${lo}${rel(sl)}${names}${rel(sh)}${hi}`
  }
  const same = keys.every((k) => JSON.stringify([ranges[k] ?? row.ranges[k], row.strict[k]]) === JSON.stringify([ranges[keys[0]] ?? row.ranges[keys[0]], row.strict[keys[0]]]))
  const cond = keys.length > 1 && same ? item(keys[0], keys.map((k) => row.written[k].trim()).join(',')) : keys.map((k) => item(k, row.written[k].trim())).join(',\\ ')
  const out = `${latex.slice(0, open.e)}${cond}${latex.slice(end.s)}`
  // 書き直した行が同じ本体・範囲に読めなければ書き直さない（[0, 1) のような括弧で位置がずれたとき）
  const back = paramRangeRow(out)
  return back && back.body === row.body && Object.keys(back.ranges).join() === keys.join() ? out : null
}

/**
 * 一般解の整数のパラメータ `x=\frac{\pi}{2}+k\pi,\ k\in\mathbb Z`（J3。後ろの括弧 `(k\in\mathbb Z)` も J4 でこの形になる）:
 * 平面の点の集合 `\{(x,y)\mid x=\frac{\pi}{2}+k\pi,\ k\in\mathbb Z\}`（k ごとの図形を全部描く）。座標 z を使う行・集合の行・k を使わない行はそのまま
 */
function integerFamily(toks: Token[]): Token[] | null {
  const items = splitTop(toks, (t) => t === ',').map((it) => it.filter((t) => !SPACES.has(t)))
  if (items.length < 2 || toks.some((t) => t === 'z' || t === '\\{' || t === '\\mid' || t === '\\exists' || t === '\\nexists' || t === '\\forall')) return null
  const names = new Set<Token>()
  for (const it of items) {
    const braced = it.length === 6 && it[3] === '{' && it[5] === '}' ? it[4] : null
    const letter = it.length === 4 ? it[3] : braced
    if (/^[A-Za-z]$/.test(it[0] ?? '') && it[1] === '\\in' && it[2] === '\\mathbb' && (letter === 'Z' || letter === 'N') && !COORD_LETTERS.has(it[0])) names.add(it[0])
  }
  if (names.size === 0) return null
  const rest = items.filter((it) => !(it[1] === '\\in' && names.has(it[0])))
  // 番号の付いた族の定義 x_i=(i,i^2),\ i\in\mathbb N（core/src/textbook/index_rows.rs）は、そのまま
  const sub = rest[0]?.[1] === '_' ? rest[0].slice(2, rest[0].indexOf('=')) : []
  if (/^[A-Za-z]$/.test(rest[0]?.[0] ?? '') && rest[0].includes('=') && sub.some((t) => names.has(t))) return null
  if (rest.length === 0 || !rest.some((it) => it.some((t) => names.has(t))) || !toks.some((t) => t === 'x' || t === 'y')) return null
  return ['\\left', '\\{', '\\left', '(', 'x', ',', 'y', '\\right', ')', '\\mid', ...toks, '\\right', '\\}']
}

/** 値の並びに使える命令（数の式。名前・座標・関係を含まない） */
const VALUE_COMMANDS = new Set(['\\pi', '\\frac', '\\dfrac', '\\tfrac', '\\sqrt', '\\left', '\\right', '\\cdot', '\\times', '\\pm', '\\mp', '\\exponentialE'])
const ELLIPSIS = new Set(['\\ldots', '\\cdots', '\\dots', '\\dotsc', '\\dotsb', '…'])

/** 波括弧の並びを、ここで書き並べる要素の数（文書 13 の FN0）。これより多い並びは `…` のまま渡し、計算エンジンが並べる */
const MAX_LISTED = 4096

/**
 * 番号の付いた文字の並び `e_1,\dots,e_4`・`|x_1|,\dots,|x_5|`・`p_1,\dots,p_n` は、`…` のまま計算エンジンへ渡す（番号の間の項は core/src/numbered.rs・
 * core/src/textbook/fills.rs が書く）。
 * ほかの並びは null
 */
function numberedItems(items: Token[][], isDots: (item: Token[]) => boolean): string[] | null {
  const at = items.findIndex(isDots)
  if (items.filter(isDots).length !== 1 || at < 1 || at !== items.length - 2 || items.some((it) => it.length === 0)) return null
  const texts = items.map((it) => (isDots(it) ? '…' : new Converter(it).run().trim()))
  // 終わりの番号は文字の式 p_(n) でもよい（始めは番号の数）
  return texts.every((t, k) => t === '…' || (k < at ? /[A-Za-z}]_\d/ : /[A-Za-z}]_[\d(]/).test(t)) ? texts : null
}

/**
 * 波括弧の並びの `…` を等差に広げた要素（計算エンジンの文字。文書 13 の FN0）。`…` は 1 つだけ、前に数が 1 つ以上・後ろに数が 1 つ。
 * 差は `…` の前の 2 つの差（前が 1 つなら ±1）。終わりに届かないなら誤り
 */
function expandEllipsis(items: Token[][], isDots: (item: Token[]) => boolean): string[] {
  const at = items.findIndex(isDots)
  if (items.filter(isDots).length > 1 || at < 1 || at !== items.length - 2) {
    throw new LatexError('… は、{1, 2, …, 12} のように、最後の要素の前に 1 つだけ書いてください')
  }
  const num = (item: Token[]) => {
    if (item.length === 0) throw new LatexError('{1, …, 12} の要素が空です')
    const text = new Converter(item).run()
    const v = Number(text.replace(/^\((.*)\)$/, '$1'))
    if (!Number.isFinite(v)) throw new LatexError(`… で並べる要素は数で書いてください（${text}）`)
    return v
  }
  const head = items.slice(0, at).map(num)
  const last = num(items[items.length - 1])
  const a = head[head.length - 1]
  const step = head.length >= 2 ? a - head[head.length - 2] : last >= a ? 1 : -1
  const count = (last - a) / step
  const n = Math.round(count)
  if (step === 0 || !(count >= -1e-9) || Math.abs(count - n) > 1e-9 * Math.max(1, Math.abs(count))) {
    throw new LatexError(`… の並びが終わりの ${last} に届きません（差 ${+step.toPrecision(12)} で並べています）`)
  }
  if (head.length + n > MAX_LISTED) return [...head.map(String), '…', String(last)]
  const out = head.map((v) => String(v))
  for (let j = 1; j <= n; j++) out.push(String(+(a + j * step).toPrecision(15)))
  return out
}

/**
 * 1 ずつ増える番号の並び `0,\dots,n-1`・`1,2,\dots,n` で、終わり（か始まり）が文字の式のときの、始まりと終わりの式（文書 25 の FV0）。
 * 両方が数の並び・差が 1 でない並びは null（[`expandEllipsis`] が広げる）
 */
function integerRange(items: Token[][], isDots: (item: Token[]) => boolean): [string, string] | null {
  const at = items.findIndex(isDots)
  if (items.filter(isDots).length !== 1 || at < 1 || at !== items.length - 2 || items.some((it) => it.length === 0)) return null
  const texts = items.map((it) => (isDots(it) ? '' : new Converter(it).run().trim()))
  const letters = (t: string) => !Number.isFinite(Number(t.replace(/^\((.*)\)$/, '$1')))
  const last = texts[texts.length - 1]
  if (!letters(texts[0]) && !letters(last)) return null
  const head = texts.slice(0, at).map(Number)
  if (at > 1 && !head.every((v, k) => Number.isInteger(v) && (k === 0 || v === head[k - 1] + 1))) return null
  return [texts[0], last]
}

/** 裸の値（数・π・e と演算だけの式）か */
function isBareValue(toks: Token[]): boolean {
  const ts = toks.filter((t) => !SPACES.has(t))
  return ts.length > 0 && ts.some((t) => /^[0-9]$/.test(t) || t === '\\pi' || t === 'e') &&
    ts.every((t) => /^[0-9.]$/.test(t) || ['+', '-', '*', '/', '^', '{', '}', '(', ')', 'e'].includes(t) || VALUE_COMMANDS.has(t) || (t.startsWith('\\') && FUNCTIONS.has(t.slice(1))))
}

/**
 * 裸の値の並び `x=1,2`・`n=1,2,3,\ldots`（2026-12-08 の Q11）: 「左辺 = 裸の値」の後に裸の値か … だけが続くときだけ、値のどれか（または）と読む。
 * 行ではリスト `x=[1,2]`。集合の条件（inSet）で左辺が名前 1 つなら所属 `n∈{1,2}`、1 ずつ増える整数の並び `n=1,2,3,\ldots` は `n∈ℤ, n≥1`
 * （終わりがあれば `1≤n≤10`）。それ以外のカンマは今までどおり「かつ」
 */
function listedValues(toks: Token[], inSet: boolean): Token[] {
  if (!toks.includes(',') || !toks.includes('=')) return toks
  const items = splitTop(toks, (t) => t === ',')
  const out: Token[][] = []
  for (let k = 0; k < items.length; k++) {
    const item = items[k]
    const eq = topTokens(item).filter(isRelationTok)
    const sides = eq.length === 1 && eq[0] === '=' ? splitTop(item, (t) => t === '=') : null
    let j = k + 1
    while (j < items.length && (isBareValue(items[j]) || items[j].filter((t) => !SPACES.has(t)).every((t) => ELLIPSIS.has(t)) && items[j].some((t) => ELLIPSIS.has(t)))) j++
    if (!sides || sides.length !== 2 || sides[0].every((t) => SPACES.has(t)) || !isBareValue(sides[1]) || j === k + 1) {
      out.push(item)
      continue
    }
    const lhs = sides[0].filter((t) => !SPACES.has(t))
    const values = [sides[1], ...items.slice(k + 1, j)].map((v) => v.filter((t) => !SPACES.has(t)))
    const dots = values.findIndex((v) => v.some((t) => ELLIPSIS.has(t)))
    const name = lhs.length === 1 && /^[A-Za-z]$/.test(lhs[0])
    if (inSet && name) {
      const ints = values.map((v) => (v.length > 0 && /^-?\d+$/.test(v.join('')) ? Number(v.join('')) : NaN))
      const before = dots < 0 ? ints : ints.slice(0, dots)
      const step1 = before.length >= 2 && before.every((v, i) => Number.isInteger(v) && (i === 0 || v === before[i - 1] + 1))
      if (dots >= 0) {
        // 1 ずつ増える整数の並び（… の後は終わりの値 1 つか、無し）
        const end = values.slice(dots + 1)
        if (!step1 || end.length > 1 || (end.length === 1 && !(Number.isInteger(ints[dots + 1]) && ints[dots + 1] >= before[before.length - 1]))) {
          out.push(...items.slice(k, j))
          k = j - 1
          continue
        }
        out.push([lhs[0], '\\in', '\\mathbb', '{', 'Z', '}'], [...String(before[0]).split(''), '\\le', lhs[0], ...(end.length === 1 ? ['\\le', ...String(ints[dots + 1]).split('')] : [])])
      } else {
        out.push([lhs[0], '\\in', '\\left', '\\{', ...values.flatMap((v, i) => (i > 0 ? [',', ...v] : v)), '\\right', '\\}'])
      }
    } else {
      out.push([...sides[0], '=', '\\left', '[', ...values.flatMap((v, i) => (i > 0 ? [',', ...v] : v)), '\\right', ']'])
    }
    k = j - 1
  }
  return out.reduce((a, b) => [...a, ',', ...b])
}

/**
 * 個数つきの波括弧 \underbrace{1+1+\cdots+1}_{n}・\underbrace{x\cdot x\cdots x}_{n\text{ 個}}・\underbrace{11\cdots1}_{n}。
 * 項がどれも同じなら n・t、tⁿ、同じ数字を n 個並べた数。注釈が個数の式でないとき・項が違うときは null（注釈は捨てる）
 */
function repeatedCopies(body: string, label: Token[]): string | null {
  const flat = body.replace(/\s+/g, '')
  if (flat.split('…').length !== 2) return null
  const count: Token[] = []
  for (let k = 0; k < label.length; k++) {
    if (['\\text', '\\mathrm', '\\textrm'].includes(label[k]) && label[k + 1] === '{') k = closingBrace(label, k + 1)
    else if (!SPACES.has(label[k])) count.push(label[k])
  }
  const n = count.join('')
  if (!/^(?:\d*[a-zA-Z]|\d+)(?:[+-]\d+)?$/.test(n)) return null
  const digits = /^(\d)\1*…\1+$/.exec(flat)
  if (digits) return digits[1] === '0' ? null : `(${digits[1]}*(10^(${n})-1)/9)`
  for (const sign of ['+', '*']) {
    const terms: string[] = []
    let depth = 0
    let from = 0
    // 「x*x…x」は「x*x*…*x」と同じ
    const row = sign === '*' ? flat.replace(/\*?…\*?/, '*…*') : flat
    for (let k = 0; k <= row.length; k++) {
      if (/[([⦃]/.test(row[k] ?? '')) depth++
      else if (/[)\]⦄]/.test(row[k] ?? '')) depth--
      if (k === row.length || (depth === 0 && row[k] === sign)) {
        terms.push(row.slice(from, k))
        from = k + 1
      }
    }
    const own = terms.filter((t) => t !== '…')
    if (own.length + 1 !== terms.length || own.length < 2 || own[0] === '' || own.some((t) => t !== own[0])) continue
    return sign === '+' ? `((${n})*(${own[0]}))` : `((${own[0]})^(${n}))`
  }
  return null
}

/** かっこの式の高階の導関数 (e^{2x})^{(3)}・(\sin x)^{(n)} を、(e^{2x}) に ' を 3 つ付けた形・\frac{d^n}{dx^n}(\sin x) に。文字を含まない括弧・組は今までどおり */
function bracketDerivatives(toks: Token[]): Token[] {
  for (let p = toks.indexOf('^'); p >= 0; p = toks.indexOf('^', p + 1)) {
    if (toks[p - 1] !== ')' || toks[p + 1] !== '{' || toks[p + 2] !== '(') continue
    const close = closingBrace(toks, p + 1)
    if (close < 0 || toks[close - 1] !== ')') continue
    const order = toks.slice(p + 3, close - 1).filter((t) => !SPACES.has(t)).join('')
    if (!/^(?:[1-9]|[nkm](?:[+-]\d)?)$/.test(order)) continue
    let depth = 0
    let open = p - 1
    for (; open >= 0; open--) {
      if (toks[open] === ')') depth++
      else if (toks[open] === '(' && --depth === 0) break
    }
    if (open < 0) continue
    const inner = toks.slice(open + 1, p - 1)
    if (inner.includes(',')) continue
    const letter = ['x', 't', 'z', '\\theta'].find((v) => inner.includes(v))
    const first = toks[open - 1] === '\\left' ? open - 1 : open
    let before = first - 1
    while (SPACES.has(toks[before] ?? '')) before--
    // 関数の名前・括弧の後（f(x)^{(n)}・\sin(x)^{(n)}）は、別の書き方
    if (letter === undefined || !/^(?:|[=<>+\-,;{(\d]|\\(?:cdot|times|ne|le|ge|quad|land|lor|Rightarrow|Leftrightarrow|iff|implies))$/.test(toks[before] ?? '')) continue
    const group = toks.slice(first, p)
    const made = /^\d$/.test(order) ? [...group, ...Array<Token>(Number(order)).fill("'")] : [...tokenize(`\\frac{d^{${order}}}{d${letter}^{${order}}}`), ...group]
    toks = [...toks.slice(0, first), ...made, ...toks.slice(close + 1)]
    p = first + made.length - 1
  }
  return toks
}

/** toks[start..eq) の、いちばん外の量化（∀x,y∈ℤ・∃x∈{0,1}・∀n≥1・∀x）の範囲の後。カンマの後から始まる「y∈ℤ …」も、範囲の後 */
function afterQuantifiers(toks: Token[], start: number, eq: number): number {
  let depth = 0
  for (let k = start; k < eq; k++) {
    const t = toks[k]
    if (['(', '[', '{', '\\{'].includes(t)) depth++
    else if ([')', ']', '}', '\\}'].includes(t)) depth--
    if (depth !== 0) continue
    let end: number | null = null
    if (t === '\\in') end = setRangeEnd(toks, k + 1, true)?.end ?? null
    else if (t === '\\forall' || t === '\\exists' || t === '\\nexists') end = comparedRange(toks, k + 1)?.end ?? bareHead(toks, k + 1)
    if (end !== null && end > k && end < eq) {
      start = end
      k = end - 1
    }
  }
  return start
}

/**
 * 合同式 `a\equiv b\pmod{n}` を、行の中・集合の条件の中のどこでも `mod((a)-(b),n)=0` にする（J13。集合の中で「括弧が閉じていません」だった）。
 * かたまりの始まりは、同じ深さの区切り（`,`・`\mid`・`\land`・`\lor`・開き括弧）の後
 */
function pmodItems(toks: Token[]): Token[] {
  let p = toks.indexOf('\\pmod')
  while (p >= 0) {
    // かたまりの始まり（同じ深さで、区切りか開き括弧の次）と ≡ の位置
    let depth = 0
    let start = 0
    let eq = -1
    // 教科書の \arg(zw)=\arg z+\arg w\pmod{2\pi}: かたまりの中の = が 1 つだけなら、≡ と同じ
    const plain: number[] = []
    for (let k = p - 1; k >= 0; k--) {
      const t = toks[k]
      const prev = toks[k - 1]
      if (prev === '\\left' || prev === '\\right') {
        depth += prev === '\\right' ? 1 : -1
        if (depth < 0) {
          start = k + 1
          break
        }
        k--
        continue
      }
      if (t === ')' || t === ']' || t === '}' || t === '\\}') depth++
      else if (t === '(' || t === '[' || t === '{' || t === '\\{') depth--
      if (depth < 0) {
        start = k + 1
        break
      }
      if (depth === 0 && [',', '\\mid', '∣', '\\land', '\\wedge', '\\lor', '\\vee', '\\colon', ':', '\\iff', '\\Leftrightarrow', '\\Longleftrightarrow', '\\Rightarrow', '\\Longrightarrow', '\\implies', '\\lnot', '\\neg'].includes(t)) {
        start = k + 1
        break
      }
      // 場合分け・行列の、前の行の終わりと、始まりの \begin{cases} の後
      if (depth === 0 && (t === '\\\\' || t === '\\cr' || (t === '&' && toks[k + 1] !== '\\equiv'))) {
        start = k + 1
        break
      }
      if (depth === 0 && t === '\\begin') {
        start = closingBrace(toks, k + 1) + 1
        break
      }
      if (depth === 0 && t === '\\equiv' && eq < 0) eq = k
      if (depth === 0 && t === '=') plain.push(k)
    }
    if (eq < 0 && plain.length === 1) eq = plain[0]
    let q = p + 1
    while (SPACES.has(toks[q] ?? '')) q++
    let n: Token[]
    let end: number
    if (toks[q] === '{') {
      const close = closingBrace(toks, q)
      if (close < 0) return toks
      n = toks.slice(q + 1, close)
      end = close + 1
    } else {
      n = toks[q] === undefined ? [] : [toks[q]]
      end = q + 1
    }
    if (eq < 0 || n.length === 0) return toks
    const body = afterQuantifiers(toks, start, eq)
    // 範囲のすぐ後に書いた合同式は、区切りを足して範囲と分ける（\ge1 の後の m を、範囲の続きと読まない）
    const cut = body > start && !toks.slice(body, eq).find((t) => !SPACES.has(t))?.match(/^[,:]$/)
    start = body
    // 桁をそろえる & は ≡ の前に書く
    let a = toks.slice(start, eq).filter((t) => t !== '&')
    // 否定の付いた合同式（合同でない）は、割った余りが 0 でない
    while (SPACES.has(a.at(-1) ?? '')) a = a.slice(0, -1)
    const denied = a.at(-1) === '\\not'
    if (denied) a = a.slice(0, -1)
    const b = toks.slice(eq + 1, p)
    toks = [...toks.slice(0, start), ...(cut ? [','] : []), 'm', 'o', 'd', '(', '(', ...a, ')', '-', '(', ...b, ')', ',', ...n, ')', denied ? '\\ne' : '=', '0', ...toks.slice(end)]
    p = toks.indexOf('\\pmod')
  }
  return toks
}

const SET_OPENS = new Set(['[', '(', '\\{', '\\lbrack', '\\lbrace'])
const SET_CLOSES = new Set([']', ')', '\\}', '\\rbrack', '\\rbrace'])

/**
 * 集合の直積 `\prod_{i=1}^{2}[0,1]` → `[0,1]\times[0,1]`、`\prod_{i=1}^{3}\{0,1\}` → `\{0,1\}\times\{0,1\}\times\{0,1\}`（数の積と読んで [0, 1] の積になっていた）。
 * 中身が、区間（両端とも丸括弧の組は除く）か波括弧で、後ろが行の終わりか集合の記号・`=`・区切りのときだけ。中の番号には数を入れる
 */
function productsOfSets(toks: Token[]): Token[] {
  for (let p = toks.indexOf('\\prod'); p >= 0; p = toks.indexOf('\\prod', p + 1)) {
    const { sub, sup, k } = limitsAt(toks, p)
    const solid = (l: Token[]) => l.filter((t) => !SPACES.has(t))
    const lower = solid(sub ?? [])
    let at = k
    while (SPACES.has(toks[at] ?? '') || toks[at] === '~') at++
    const first = toks[at] === '\\left' ? at + 1 : at
    if (!sup || !SET_OPENS.has(toks[first] ?? '')) continue
    let depth = 0
    let commas = 0
    let end = first
    for (; end < toks.length; end++) {
      const t = toks[end]
      if (SET_OPENS.has(t) || t === '{') depth++
      else if ((SET_CLOSES.has(t) || t === '}') && --depth === 0) break
      else if (t === ',' && depth === 1) commas++
    }
    if (end >= toks.length) continue
    const brace = toks[first] === '\\{' || toks[first] === '\\lbrace'
    if (!brace && (commas !== 1 || (toks[first] === '(' && toks[end] === ')'))) continue
    let next = end + 1
    while (SPACES.has(toks[next] ?? '')) next++
    if (toks[next] !== undefined && !['=', ',', '\\times', '\\cup', '\\cap', '\\setminus', '\\subset', '\\subseteq', '\\ne', '\\neq', '\\}', ')', '\\right', '}'].includes(toks[next])) continue
    const from = Number(lower.slice(2).join(''))
    const to = Number(solid(sup).join(''))
    const n = to - from + 1
    // 可算個の直積 \prod_{n=1}^{\infty}[0,1]（文書 42 の ST9）→ @prodsets(n;1)
    if (lower[1] === '=' && Number.isInteger(from) && solid(sup).join('') === '\\infty') {
      toks = [...toks.slice(0, p), `${RAW} @prodsets(${lower[0]};${from}) `, ...toks.slice(at)]
      continue
    }
    if (lower[1] !== '=' || !Number.isInteger(n) || n < 1 || n > 3) {
      throw new LatexError('集合の直積 \\prod は、番号の範囲を数で、3 つまでにして書いてください（例: \\prod_{i=1}^{2}[0,1]）')
    }
    const factors = Array.from({ length: n }, (_, j) => [
      ...(j > 0 ? ['\\times'] : []),
      ...toks.slice(at, end + 1).flatMap((t) => (t === lower[0] ? [...String(from + j)] : [t])),
    ])
    toks = [...toks.slice(0, p), ...factors.flat(), ...toks.slice(end + 1)]
  }
  return toks
}

/**
 * `\operatorname{Res}(f,g)` が 2 つの多項式の終結式か（留数 `\operatorname{Res}(f,a)` でなく）: 右が f の文字を使う式 `x-a`・`x^2+1`・`g(x)`、
 * または関数の名前どうし `\operatorname{Res}(f,g)`。右が文字 1 つだけなら、f の文字そのもの（多項式 x）のほかは、留数の点
 */
function isResultant(f: Token[], g: Token[]): boolean {
  const solid = (l: Token[]) => l.filter((t) => !SPACES.has(t))
  const [a, b] = [solid(f), solid(g)]
  if (a.length === 1 && b.length === 1) return /^[fghFGHPQ]$/.test(a[0]) && /^[fghFGHPQ]$/.test(b[0])
  // 関数とその導関数 Res(f, f')（判別式の定義の式）
  if (a.length === 1 && /^[fghFGHPQ]$/.test(a[0]) && b[0] === a[0] && /^('|\^\{?\\prime\}?)$/.test(b.slice(1).join(''))) return true
  if (a.some((t) => /^\\(d|t)?frac$/.test(t)) || a.includes('/')) return false
  const main = ['z', 'w', 's', 'x', 't', 'y', 'X'].find((v) => a.includes(v))
  // Res(x^2-4, x) の x は、点でなく多項式 x（点は、f の文字そのものでない）
  if (b.length === 1) return a.length > 1 && b[0] === main
  return main !== undefined && b.includes(main)
}

/** `\frac{a}{p}` だけの括弧 `\left(\frac{a}{p}\right)` が `at` から始まれば、分子・分母と、閉じ括弧の次の位置 */
function lonelyFraction(toks: Token[], at: number): { top: Token[]; bottom: Token[]; next: number } | null {
  let k = at
  const skip = () => {
    while (SPACES.has(toks[k] ?? '')) k++
  }
  const sized = toks[k] === '\\left'
  if (sized) k++
  if (toks[k++] !== '(') return null
  skip()
  if (!['\\frac', '\\dfrac', '\\tfrac'].includes(toks[k++] ?? '')) return null
  const group = (): Token[] | null => {
    skip()
    if (toks[k] !== '{') return toks[k] === undefined ? null : [toks[k++]]
    const close = closingBrace(toks, k)
    if (close < 0) return null
    const inner = toks.slice(k + 1, close)
    k = close + 1
    return inner
  }
  const top = group()
  const bottom = top && group()
  if (!top || !bottom) return null
  skip()
  if (sized && toks[k++] !== '\\right') return null
  return toks[k] === ')' ? { top, bottom, next: k + 1 } : null
}

/**
 * 数論の記号（文書 36 の RG3）:
 * - 素数の個数 `\pi_{\mathbb P}(x)` → `\operatorname{primepi}(x)`（添字の無い `\pi(x)` は π·x のまま）
 * - ルジャンドル・ヤコビの記号 `\left(\frac ap\right)`: 印 `_{\mathrm L}`・`_{\mathrm J}` を付けたものと、法が分母と同じ合同式
 *   `\left(\frac ap\right)\equiv\cdots\pmod p` の中のもの（分母が法で割り切れる分数は、合同式では意味を持たない）。ほかの `\left(\frac37\right)` は分数のまま
 */
function arithmeticSymbols(toks: Token[]): Token[] {
  const solid = (l: Token[]) => l.filter((t) => !SPACES.has(t) && t !== '{' && t !== '}').join('')
  const moduli = toks.flatMap((t, k) => {
    if (t !== '\\pmod') return []
    let q = k + 1
    while (SPACES.has(toks[q] ?? '')) q++
    const close = toks[q] === '{' ? closingBrace(toks, q) : q
    return close < 0 ? [] : [solid(toks.slice(q, close + 1))]
  })
  const out: Token[] = []
  for (let k = 0; k < toks.length; ) {
    if (toks[k] === '\\pi' && toks[k + 1] === '_') {
      const close = toks[k + 2] === '{' ? closingBrace(toks, k + 2) : -1
      const sub = close < 0 ? toks.slice(k + 2, k + 4) : toks.slice(k + 3, close)
      const next = close < 0 ? k + 4 : close + 1
      if (sub[0] === '\\mathbb' && solid(sub.slice(1)) === 'P') {
        out.push(...tokenize('\\operatorname{primepi}'))
        k = next
        continue
      }
    }
    const found = toks[k] === '\\left' || toks[k] === '(' ? lonelyFraction(toks, k) : null
    if (found) {
      let { next } = found
      let name = moduli.includes(solid(found.bottom)) ? 'legendreSymbol' : ''
      if (toks[next] === '_') {
        const close = toks[next + 1] === '{' ? closingBrace(toks, next + 1) : -1
        // 立体にしない (a/p)_L も同じ記号（分数の下降階乗に L・J を使うことはまず無い）
        const mark = close < 0 ? toks.slice(next + 1, next + 2) : toks.slice(next + 2, close)
        const letter = solid(['\\mathrm', '\\text', '\\textrm'].includes(mark[0]) ? mark.slice(1) : mark)
        name = letter === 'L' ? 'legendreSymbol' : letter === 'J' ? 'jacobiSymbol' : ''
        if (name) next = close < 0 ? next + 2 : close + 1
      }
      if (name) {
        out.push(...tokenize(`\\operatorname{${name}}`), '\\left', '(', ...arithmeticSymbols(found.top), ',', ...found.bottom, '\\right', ')')
        k = next
        continue
      }
    }
    out.push(toks[k++])
  }
  return out
}

/** 行の略記の読み替え（字句のまま）: 合同式・集合の直積・1 行の場合分け・後ろの括弧の条件・一般解の整数・値の並び */
function rowAbbreviations(toks: Token[]): Token[] {
  if (toks.includes('\\pi') || toks.includes(')')) toks = arithmeticSymbols(toks)
  if (toks.includes('\\pmod')) toks = pmodItems(toks)
  if (toks.includes('\\in') || toks.includes('\\notin')) toks = matrixGroupNames(toks)
  if (toks.includes(')')) toks = bracketDerivatives(toks)
  if (toks.includes('\\prod')) toks = productsOfSets(toks)
  // ∃a∈[0,1] \left(…\right) の括弧は中身（文書 13 の RL0）
  if (toks.includes(')') && !toks.some((t) => t === '\\exists' || t === '\\nexists' || t === '\\forall')) {
    const cases = inlineCases(toks)
    if (cases) return cases
    const tail = trailingCondition(toks)
    // 範囲つきの曲線の定義は、範囲を欄（paramRangeRow）で渡すので、文は本体だけ
    if (tail) toks = parametricRange(tail.body, tail.cond) ?? (curveDefinition(toks) ? tail.body : [...tail.body, ',', ...tail.cond])
  }
  return integerFamily(toks) ?? listedValues(toks, false)
}

// ---- 点の名前・図形の名前の行（2026-12-09 の AB2c。調べた表は「略した書き方の調査」の J6・J6'、決めごとは Q7・Q10）----

/** 立体の文字の書体（点の名前 \mathrm{A}。斜体の A(1,2) は関数の呼び出しのまま） */
const UPRIGHT_FONTS = new Set(['\\mathrm', '\\textrm', '\\mathup', '\\textup'])

/** 図形の名前にしない名前（座標・e・i・媒介変数・極座標の名前。計算エンジンの definable と同じ） */
const FIGURE_RESERVED = new Set(['x', 'y', 'z', 'w', 'e', 'i', 't', 'u', 'v', '\\theta', '\\vartheta', '\\phi', '\\varphi', '\\rho'])

/** 名前の後の数字の添字 _1・_{12}（toks[k] から）。数字と次の位置。添字が無ければ空の数字、数字でない添字なら null */
function digitSubscript(toks: Token[], k: number): { digits: string; next: number } | null {
  if (toks[k] !== '_') return { digits: '', next: k }
  if (/^\d$/.test(toks[k + 1] ?? '')) return { digits: toks[k + 1], next: k + 2 }
  if (toks[k + 1] !== '{') return null
  let j = k + 2
  while (/^\d$/.test(toks[j] ?? '')) j++
  return toks[j] === '}' && j > k + 2 ? { digits: toks.slice(k + 2, j).join(''), next: j + 1 } : null
}

/** 字句 from から最後までが 1 組の括弧 (…)・\left(…\right) なら、その中身。そうでなければ null */
function wholeParens(toks: Token[], from: number): Token[] | null {
  const lr = toks[from] === '\\left'
  const open = lr ? from + 1 : from
  if (toks[open] !== '(') return null
  let depth = 0
  for (let k = from; k < toks.length; k++) {
    const t = toks[k]
    if (t === '\\left' || t === '\\right') {
      depth += t === '\\left' ? 1 : -1
      k++
    } else if (t === '(' || t === '[' || t === '{' || t === '\\{') depth++
    else if (t === ')' || t === ']' || t === '}' || t === '\\}') depth--
    if (depth === 0) return k === toks.length - 1 && (!lr || toks[k - 1] === '\\right') ? toks.slice(open + 1, lr ? k - 1 : k) : null
  }
  return null
}

/**
 * 点の名前の行（Q7）: 行がまるごと立体の名前と座標の組 `\mathrm{A}(1,2)`・`\mathrm{P}_1(3,4)`・`\mathrm{B}(1,2,3)` なら、
 * 点の定義 `A=\left(1,2\right)` の LaTeX。名前は大文字 1 つ（添字は数字）。座標 x・y・z を使った組（動く点）は誤り。当てはまらなければ null
 */
function pointRowLatex(toks: Token[]): string | null {
  if (!UPRIGHT_FONTS.has(toks[0])) return null
  let letter: Token
  let k: number
  let sub = ''
  if (toks[1] === '{') {
    letter = toks[2]
    const inside = digitSubscript(toks, 3)
    if (!inside || toks[inside.next] !== '}') return null
    sub = inside.digits
    k = inside.next + 1
  } else {
    letter = toks[1]
    k = 2
  }
  if (!/^[A-Z]$/.test(letter ?? '')) return null
  const after = digitSubscript(toks, k)
  if (!after || (sub && after.digits)) return null
  sub ||= after.digits
  const inner = wholeParens(toks, after.next)
  if (!inner) return null
  const items = splitTop(inner, (t) => t === ',')
  if (items.length < 2 || items.length > 3 || items.some((it) => it.length === 0)) return null
  const name = sub ? `${letter}_{${sub}}` : letter
  const coords = inner.filter((t, j) => COORD_LETTERS.has(t) && inner[j + 1] !== '_' && !UPRIGHT_FONTS.has(inner[j - 2] ?? ''))
  if (coords.length > 0) {
    const shown = sub ? `${letter}${sub}` : letter
    throw new LatexError(
      `点 ${shown} の座標に ${[...new Set(coords)].join(', ')}（表示中の座標）は使えません。動く点は ${shown} = (cos t, sin t) のように媒介変数で定義し、軌跡は locus(${shown}, t) で描けます`,
    )
  }
  return `${name}=\\left(${joinToks(inner)}\\right)`
}

/** 関係の記号のほかに、図形の名前の行の右側にあってはいけない記号（写像の宣言 f: A → B・名前の無い写像・比 a:b） */
const FIGURE_STOPS = new Set([':', '\\colon', '\\to', '\\rightarrow', '\\longrightarrow', '\\mapsto', '\\longmapsto'])

/**
 * 図形の名前の行（Q10）: `\ell: y=2x+1`・`C: x^2+y^2=1`・`C\colon …`・`C_1: …` なら、名前の点の集合の定義
 * `\ell=\left\{\left(x,y\right)\mid y=2x+1\right\}`（z を使えば (x, y, z)）の LaTeX。
 * 右側に関係の記号と座標が要る。`\to` のある行は写像の宣言（文書 13 の RL2）なので読まない。当てはまらなければ null
 */
function figureRowLatex(toks: Token[]): string | null {
  const head = toks[0]
  if (head === undefined || FIGURE_RESERVED.has(head)) return null
  if (!/^[A-Za-z]$/.test(head) && !(head.startsWith('\\') && isNameCommand(head.slice(1)))) return null
  // 数字の添字 C_1 と、文字の添字 C_R・\Gamma_{R}
  const at = toks[1] === '_' && toks[2] === '{' ? 3 : 2
  const letter = toks[1] === '_' && (/^[A-Za-z]$/.test(toks[at] ?? '') || greekEngineName(toks[at] ?? '') !== null) && (at === 2 || toks[4] === '}')
  const sub = letter ? { digits: toks[at], next: at === 3 ? 5 : 3 } : digitSubscript(toks, 1)
  if (!sub || (toks[sub.next] !== ':' && toks[sub.next] !== '\\colon')) return null
  const body = toks.slice(sub.next + 1)
  // 命令の名前の数字の添字 \ell_1 の図形は、まだ読まない。複素平面の経路 \gamma_1: |z| = 1 だけ
  if (head.startsWith('\\') && /^\d/.test(sub.digits) && (!body.includes('z') || body.includes('x') || body.includes('y'))) return null
  const top = topTokens(body)
  if (top.some((t) => FIGURE_STOPS.has(t)) || !top.some(isRelationTok)) return null
  const name = sub.digits ? `${head}_{${sub.digits}}` : head
  const timed = timePathLatex(name, body)
  if (timed) return timed
  if (!body.some((t) => COORD_LETTERS.has(t))) {
    // z でない文字の複素平面の曲線 C: |w| = 1・C: |ζ - 1| = 2・C: \operatorname{Re}w = 0
    const letters = ['w', '\\zeta'].filter((v) => body.includes(v))
    const complex = body.some((t) => ['|', '\\vert', '\\lvert', '\\Re', '\\Im'].includes(t)) || /\\operatorname(?:\{|\*)*(?:Re|Im)/.test(joinToks(body).replace(/\s+/g, ''))
    return letters.length === 1 && complex ? `${name}=\\left\\{${letters[0]}\\in\\mathbb{C}\\mid ${joinToks(body)}\\right\\}` : null
  }
  const point = body.includes('z') ? '\\left(x,y,z\\right)' : '\\left(x,y\\right)'
  return `${name}=\\left\\{${point}\\mid ${joinToks(body)}\\right\\}`
}

/**
 * 時間などの文字の経路 `C\colon t=1-e^{-is},\ 0\le s\le\pi`（複素の時間の微分方程式の経路）→ `C(s)=1-e^{-is},\ 0\le s\le\pi`。
 * 左の文字は座標でない 1 文字（`t(s)=…` も）で、右に動く文字 s の範囲があるときだけ。$z=\dots$ の経路は今までどおり
 */
function timePathLatex(name: string, body: Token[]): string | null {
  const letter = (t: Token | undefined) => t !== undefined && /^(?:[A-Za-z]|\\(?:theta|vartheta|phi|varphi|tau|sigma|lambda|mu|alpha|beta|xi|eta|zeta))$/.test(t) && !COORD_LETTERS.has(t) && !['r', 'e', 'i'].includes(t)
  if (!letter(body[0]) || body.some((t) => COORD_LETTERS.has(t))) return null
  const [rule, range, ...more] = splitTop(body, (t) => t === ',')
  if (!range || more.length > 0) return null
  const parts = splitTop(range.filter((t) => t !== '\\left' && t !== '\\right'), (t) => ['\\le', '\\leq', '\\leqslant', '<', '\\lt'].includes(t))
  const s = parts[1]
  if (parts.length !== 3 || s.length !== 1 || !letter(s[0]) || s[0] === body[0] || !parts[0].length || !parts[2].length) return null
  // t = … か t(s) = …
  let k = 1
  if (rule[k] === '\\left') k++
  if (rule[k] === '(') {
    if (rule[k + 1] !== s[0]) return null
    k += rule[k + 2] === '\\right' ? 4 : 3
  }
  if (rule[k] !== '=' || rule.slice(k + 1).some((t) => t === body[0] || isRelationTok(t)) || k + 1 >= rule.length) return null
  return `${name}\\left(${s[0]}\\right)=${joinToks(rule.slice(k + 1))},${joinToks(range)}`
}

/** 点の名前・図形の名前の行を、定義の行の LaTeX にする（[`pointRowLatex`]・[`figureRowLatex`]）。どちらでもなければ null */
export function namedFigureLatex(latex: string): string | null {
  const toks = rawTokenize(latex).filter((t) => !SPACES.has(t))
  return pointRowLatex(toks) ?? figureRowLatex(toks)
}

/**
 * 右辺が、区間で書いた数直線の集合か: `[0,1]\cup[2,3]`・`(0,1]`・`[0,1]\setminus\mathbb{Q}` と、∫_A の範囲に使える数 2 つの並び `[0,1]`
 * （文書 28 の RL5。計算エンジンの `measure.rs` の `of_intervals`・`lebesgue.rs` の `interval_row` と同じ形）
 */
function writtenLineSet(rest: Token[]): boolean {
  const toks = rest.filter((t) => t !== '\\left' && t !== '\\right')
  if (toks.some((t) => ['\\cup', '\\cap', '\\setminus'].includes(t))) return lineSetText(rest, false) !== null
  if (toks[0] !== '[' && toks[0] !== '(') return false
  // 括弧 1 組だけ: (0,1) は点なので、丸括弧どうしは除く
  const last = toks[toks.length - 1]
  const one = splitTop(rest.slice(rest[0] === '\\left' ? 2 : 1, rest[0] === '\\left' ? -2 : -1), (t) => t === ',').length === 2
  return one && ((toks[0] === '[' && (last === ']' || last === ')')) || last === ']')
}

/**
 * 行が集合の定義（図形の名前の行 `C: x^2+y^2=1`・`C = \{(x,y)\mid …\}`）なら、範囲の名前（[`regionNameOf`] の形 C・C_1）と集合の LaTeX。
 * 範囲の欄が空の ∮_C は、計算エンジンがこの定義を引く（AB2c）。画面は、この名前の欄を隠し、積分の分類にこの集合を使う（2026-12-09 の AB4）
 */
export function sheetSetDefinition(latex: string): { name: string; set: string } | null {
  try {
    const toks = rawTokenize(namedFigureLatex(latex) ?? latex).filter((t) => t !== ' ' && !SPACES.has(t))
    const eq = toks.indexOf('=')
    if (eq <= 0) return null
    const name = regionNameOf(toks[0] === '{' && toks[eq - 1] === '}' ? toks.slice(1, eq - 1) : toks.slice(0, eq))
    const rest = toks.slice(eq + 1)
    if (name === null) return null
    const sphere = unitSphere(rest)
    if (sphere !== null) return { name, set: sphere }
    const braces = rest[0] === '\\{' || (rest[0] === '\\left' && rest[1] === '\\{')
    return braces || writtenLineSet(rest) ? { name, set: joinToks(rest) } : null
  } catch {
    return null
  }
}

/** 単位円周 `S^1`・単位球面 `S^2`（`\mathbb S^2` も）の、点の集合の LaTeX。ほかの文なら null */
function unitSphere(toks: Token[]): string | null {
  const text = toks.join('').replace(/[\s{}]|\\mathbb/g, '')
  if (text === 'S^1') return String.raw`\left\{\left(x,y\right)\mid x^2+y^2=1\right\}`
  return text === 'S^2' ? String.raw`\left\{\left(x,y,z\right)\mid x^2+y^2+z^2=1\right\}` : null
}

/**
 * 行が範囲つきの経路の定義 `C(t)=(t,t^2),\ 0\le t\le1`（後ろの括弧・`t\in[0,1]` も）なら、範囲の名前と、点の集合の LaTeX。
 * 範囲が行に無ければ、範囲だけの行 `ranges`（`0\le t\le1`）のうち同じ文字のもの。どちらも無ければ null。
 * 曲面の定義 `S(u,v)=(u,v,uv),\ 0\le u\le1,\ 0\le v\le1` も同じ
 */
export function pathSetDefinition(latex: string, ranges: string[] = []): { name: string; set: string } | null {
  if (!latex.includes('=') || !latex.includes(')')) return null
  return attemptNull(() => {
    const toks = tokenize(latex).filter((t) => !SPACES.has(t))
    const eq = splitTop(toks, (t) => t === '=')
    if (eq.length !== 2) return null
    const head = eq[0].filter((t) => t !== '\\left' && t !== '\\right')
    const open = head.indexOf('(')
    const name = open < 1 ? null : regionNameOf(head.slice(0, open))
    const args = head.slice(open + 1, -1).filter((t) => t !== ',')
    if (name === null || args.length > 2 || head.length !== open + 2 * args.length + 1 || head[head.length - 1] !== ')') return null
    const span = bracketSpan(eq[1], 0, ['('])
    if (span === null || (args.length === 1 && COORD_LETTERS.has(args[0]))) return null
    const parts = splitTop(span.inner, (t) => t === ',')
    if (parts.length <= args.length || parts.length > 3 || parts.some((p) => p.length === 0)) return null
    // 組の後ろ: 何も無いか、カンマ・空き・括弧で続けた範囲
    let rest = eq[1].slice(span.next)
    if (rest[0] === ',') rest = rest.slice(1)
    const inside = bracketSpan(rest, 0, ['('])
    if (inside !== null && inside.next === rest.length) rest = inside.inner
    const conds = rest.length > 0 ? [rest] : ranges.map((r) => tokenize(r).filter((t) => !SPACES.has(t)))
    const spans = conds.flatMap((cond) => namedSpans(cond, (t) => args.includes(t)) ?? [])
    const rel = (open: boolean) => (open ? '<' : '\\le')
    const found = args.map((arg) => spans.find((s) => s.name === arg))
    if (found.some((s) => s === undefined)) return null
    const written = found.map((s) => `${s!.lo}${rel(s!.strict[0])} ${s!.name} ${rel(s!.strict[1])} ${s!.hi}`)
    return { name, set: `\\left\\{\\left(${joinToks(span.inner)}\\right)\\mid ${written.join(',')}\\right\\}` }
  })
}

/** 範囲の欄が空か（雛形の \placeholder だけのものも空） */
export const regionFieldEmpty = (def: string | undefined) => {
  const d = (def ?? '').trim()
  return d === '' || d.includes('\\placeholder')
}

/** 範囲の欄（regions）の空の名前を、シートの行の集合の定義（[`sheetSetDefinition`]）で埋めた表。積分の分類に使う（計算には使わない） */
export function withSheetSets(regions: Record<string, string>, sheet: Record<string, string>): Record<string, string> {
  const out = { ...regions }
  for (const [name, set] of Object.entries(sheet)) if (regionFieldEmpty(out[name])) out[name] = set
  return out
}

/** 行が点の名前の行 `\mathrm{A}(1,2)` か（1 行に並べた `\mathrm{A}(1,2),\ \mathrm{B}(3,4)` を分けるのに使う。abbrevRows.ts） */
export function isPointRow(latex: string): boolean {
  try {
    return pointRowLatex(rawTokenize(latex).filter((t) => !SPACES.has(t))) !== null
  } catch {
    return false
  }
}

/** 名前の付いた点を並べた行 `\mathrm{A}(1,2),\ \mathrm{B}(3,4)` は、並べた定義 `A=(1,2),B=(3,4)`（前は誤り）。当てはまらなければ null */
function pointRows(latex: string): string | null {
  if (!latex.includes(',') || ![...UPRIGHT_FONTS].some((f) => latex.includes(f))) return null
  const parts = splitTop(rawTokenize(latex).filter((t) => !SPACES.has(t)), (t) => t === ',')
  if (parts.length < 2) return null
  const points = parts.map((p) => pointRowLatex(p))
  return points.every((p) => p !== null) ? points.join(',') : null
}

/** 裸の床・天井の括弧（\left / \right の付いていないもの）の開き → 閉じ */
const BARE_FENCES: Record<string, string> = { '\\lfloor': '\\rfloor', '\\lceil': '\\rceil' }

/**
 * 対になった裸の \lfloor … \rfloor / \lceil … \rceil を \left\lfloor … \right\rfloor の形に直す。
 * MathLive は裸の ⌊ ⌋ を1組の括弧として扱わないので、その後ろで / を打つと、分子に式の先頭（z= など）まで入ってしまう。
 * 同じ { } の中で対になっているものだけを直し、対にならないものはそのまま残す。
 * 例) "z=\lfloor x\rfloor" → "z=\left\lfloor x\right\rfloor"
 *
 * 中に括弧のある裸の丸括弧も直す: MathLive は関数の名前の後ろの \sin(2(x-s)) の内側の括弧を捨てて「sin(2x−s))」と見せる（値は変わらない）。
 * 例) "\sin(2(x-s))" → "\sin\left(2(x-s)\right)"
 */
export function fenceBareDelimiters(latex: string): string {
  return fenceNestedParens(fenceBareFloors(latex))
}

/** 中に丸括弧のある裸の ( … ) を \left( … \right) に。対が合わない式（(0, 1] など）は 1 つも変えない */
function fenceNestedParens(latex: string): string {
  const inserts = new Map<number, string>()
  const stack: { close: string; at: number; nested: boolean }[] = []
  for (const m of latex.matchAll(/\\(?:left|right)(?![a-zA-Z])\s*(?:\\[a-zA-Z]+|\\.|.)|\\.|[{}()[\]]/g)) {
    const t = m[0]
    const top = stack[stack.length - 1]
    if (t.startsWith('\\left')) {
      if (t.endsWith('(') && top) top.nested = true
      stack.push({ close: '\\right', at: -1, nested: false })
    } else if (t.startsWith('\\right') && t.length > 6) {
      if (stack.pop()?.close !== '\\right') return latex
    } else if (t === '{' || t === '[') stack.push({ close: t === '{' ? '}' : ']', at: -1, nested: false })
    else if (t === '(') {
      if (top) top.nested = true
      stack.push({ close: ')', at: m.index, nested: false })
    } else if (t === '}' || t === ']' || t === ')') {
      const open = stack.pop()
      if (open?.close !== t) return latex
      if (t === ')' && open.nested) {
        inserts.set(open.at, '\\left')
        inserts.set(m.index, '\\right')
      }
      // 分数・根号などの中の括弧も、外の丸括弧から見れば中の括弧
      if (open.nested && stack.length) stack[stack.length - 1].nested = true
    }
  }
  if (stack.length > 0 || inserts.size === 0) return latex
  let out = ''
  for (let i = 0; i < latex.length; i++) out += (inserts.get(i) ?? '') + latex[i]
  return out
}

/** [`fenceBareDelimiters`] の床・天井の分 */
function fenceBareFloors(latex: string): string {
  /** 直す所（文字の位置 → 前に入れる \left / \right） */
  const inserts = new Map<number, string>()
  /** 開いている { と裸の開き括弧（{ は null） */
  const stack: ({ name: string; at: number } | null)[] = []
  /** 直前の \left / \right の終わりの位置（無ければ -1） */
  let leftRightEnd = -1
  for (const m of latex.matchAll(/\\(?:left|right|[lr](?:floor|ceil))(?![a-zA-Z])|\\.|[{}]/g)) {
    const t = m[0]
    const at = m.index
    // \left / \right の直後の括弧はそのまま（間の空白は飛ばす）
    const fenced = leftRightEnd >= 0 && latex.slice(leftRightEnd, at).trim() === ''
    leftRightEnd = t === '\\left' || t === '\\right' ? at + t.length : -1
    if (fenced) continue
    if (t === '{') stack.push(null)
    else if (t === '}') {
      while (stack.length && stack[stack.length - 1] !== null) stack.pop() // この { } の中で閉じなかった開き括弧
      stack.pop()
    } else if (t in BARE_FENCES) stack.push({ name: t, at })
    else if (t === '\\rfloor' || t === '\\rceil') {
      const top = stack[stack.length - 1]
      if (top && BARE_FENCES[top.name] === t) {
        stack.pop()
        inserts.set(top.at, '\\left')
        inserts.set(at, '\\right')
      }
    }
  }
  if (inserts.size === 0) return latex
  let out = ''
  for (let i = 0; i < latex.length; i++) out += (inserts.get(i) ?? '') + latex[i]
  return out
}

// ---------------------------------------------------------------------------
// 媒介変数表示の組 \left(a, b, c\right) を成分に分けたり、つなげたりする
// ---------------------------------------------------------------------------

/**
 * 式全体が1組の括弧で、その一番外側にカンマがあれば、成分の LaTeX の配列を返す。そうでなければ null。
 * 例) "\left(\cos t,\sin t,t\right)" → ["\cos t", "\sin t", "t"]
 */
/** 組の成分が、数でなく集合（ℝ・ℝ∖{−1}・{0,1}）か、演算・関係の記号だけか */
const SET_PART = /^(?:\\left)?(?:\\mathbb(?:\{[A-Z]\}|\s*[A-Z])|\\\{|\\varnothing|\\emptyset|\\mathcal\{?\s*P\}?)/
const SIGN_PART = /^\\(?:star|ast|bullet|diamond|odot|oplus|otimes|ominus|oslash|boxplus|boxtimes|triangle|circ|cdot|times|cup|cap|sqcap|sqcup|land|lor|wedge|vee|leq?|geq?|leqslant|preceq|subseteq|sim|mid)(?:_\{?\w+\}?)?$/
/**
 * 縦に並べて編集する、点の成分 (x, y, z)。集合と演算の組 $(\mathbb R,\star)$（代数）は座標でないので、分けずに 1 行のまま（null）。
 * `sets`: 集合と決まっている名前（位相の空間 $(X,T)$ など）
 */
export function pointComponents(latex: string, sets: (name: string) => boolean = () => false): string[] | null {
  const parts = splitTuple(latex)
  return parts !== null && parts.some((p) => SET_PART.test(p) || SIGN_PART.test(p) || sets(p)) ? null : parts
}

export function splitTuple(latex: string): string[] | null {
  const s = latex.trim()
  let inner: string
  if (s.startsWith('\\left(') && s.endsWith('\\right)')) inner = s.slice(6, -7)
  else if (s.startsWith('(') && s.endsWith(')')) inner = s.slice(1, -1)
  else return null

  const parts: string[] = []
  let depth = 0
  let start = 0
  for (let i = 0; i < inner.length; i++) {
    if (inner.startsWith('\\left', i)) {
      depth++
      i += 4
    } else if (inner.startsWith('\\right', i)) {
      depth--
      i += 5
    } else if (inner[i] === '\\') {
      i++ // \{ \, などの次の1文字は飛ばす
    } else if ('{(['.includes(inner[i])) depth++
    else if ('})]'.includes(inner[i])) depth--
    else if (inner[i] === ',' && depth === 0) {
      parts.push(inner.slice(start, i).trim())
      start = i + 1
    }
    // 外側の括弧が途中で閉じている（例: (x+1)(y+1)）なら組ではない
    if (depth < 0) return null
  }
  if (depth !== 0) return null
  parts.push(inner.slice(start).trim())
  return parts.length >= 2 ? parts : null
}

/** 成分の配列を "\left(a,b,c\right)" に戻す */
export function joinTuple(parts: string[]): string {
  return `\\left(${parts.join(',')}\\right)`
}


/** スライダーの値の条件（`ab > 1`・`0 < a < 1, b \ge 1` のような、不等式だけの行）。左から順の式（LaTeX）と不等号 */
export interface ParamCondition {
  parts: string[]
  /** 不等号（'<' | '<=' | '>' | '>='）。parts[k] と parts[k + 1] の間 */
  rels: ('<' | '<=' | '>' | '>=')[]
  /** parts[integer] が整数でなければ成り立たない（`n \in \mathbb{N}`・`n \in \mathbb{Z}`。2026-12-08 の Q2） */
  integer?: number
}

/**
 * 不等式だけの行を、条件の並びに分ける（括弧の外の `,`・`\land` で区切り、不等号の連鎖 0 < a < 1 も読む）。
 * 並べた名前の略 `a, b > 0`・`0 < a, b < 1`・`0 \le c_1, c_2 \le 1` は名前ごとの条件に開く（expandListedRanges。A7・A8・A10）。
 * 範囲の所属 `a \in [0, 2]`・`a, b \in (0, 1]`・`n \in \mathbb{N}`（1 から）・`n \in \mathbb{Z}`・`a \in \mathbb{R}` も条件（`0 \le a \le 2` と同じ。Q2）。
 * 等号・≠・集合の記号など、不等式だけでない行なら null（値が数になるか＝座標を使わないかは、呼ぶ側が計算して確かめる）
 */
export function paramConditions(latex: string): ParamCondition[] | null {
  if (!/[<>]|\\(?:le|ge|lt|gt|leq|geq|leqslant|geqslant|leqq|geqq|in)(?![A-Za-z])/.test(latex)) return null
  // 言葉で書いた文「任意の ε>0 に対して…」は、文字の範囲の行ではない
  if (quantifierWords(trailingRange(latex)) !== latex) return null
  let toks: Token[]
  try {
    toks = tokenize(latex)
  } catch {
    return null
  }
  if (toks.some((t) => t === '=' || t === '\\ne' || t === '\\neq' || t === '\\mid' || t === '\\{' || t === '\\lor' || t === '\\vee' || t === '\\neg')) return null
  // 大きい順の固有値 λ₁(H) の不等式・両辺が階数の不等式は、スライダーの範囲でなく、定理を確かめる文（文書 37 の LN8）
  if (/\\lambda\s*_\s*\{?\s*(?:\d|\\m(?:in|ax))\s*\}?\s*(?:\\left)?\(\s*[A-Z]/.test(latex)) return null
  if (/\\operatorname\{rank\}/.test(latex) && latex.split(/[<>]|\\(?:le|ge|lt|gt|leq|geq|leqslant|geqslant|leqq|geqq)(?![A-Za-z])/).every((p) => /\\operatorname\{rank\}/.test(p))) return null
  if (toks.includes(',')) toks = expandListedRanges(toks)
  const chains = splitTop(toks, (t) => t === ',' || t === '\\land' || t === '\\wedge').map((c) => c.filter((t) => !SPACES.has(t)))
  const out: ParamCondition[] = []
  /** ∈ の前に並べた名前（`a, b \in [0, 2]` の a） */
  let listed: Token[][] = []
  for (const c of chains) {
    if (c.length === 0) continue
    if (isNameToks(c)) {
      listed.push(c)
      continue
    }
    const inAt = c.filter((t) => t === '\\in').length === 1 ? c.indexOf('\\in') : -1
    if (inAt >= 0) {
      const name = c.slice(0, inAt)
      if (!isNameToks(name)) return null
      const range = rangeConditions(c.slice(inAt + 1))
      if (!range) return null
      for (const n of [...listed, name]) out.push(...range(joinToks(n)))
      listed = []
      continue
    }
    if (listed.length > 0) return null
    if (c.includes('\\in')) return null
    // 括弧・場合分けの中の不等号は数えない（splitTop と同じ深さだけ。区切った不等号を、区切った順に覚える）
    const rels: Token[] = []
    const pieces = splitTop(c, (t) => {
      if (!RELATIONS.has(t)) return false
      rels.push(t)
      return true
    })
    if (pieces.length < 2 || pieces.length !== rels.length + 1 || pieces.some((p) => p.length === 0)) return null
    out.push({
      parts: pieces.map(joinToks),
      rels: rels.map((r) => {
        const less = LESS.has(r)
        const strict = r === '<' || r === '>' || r === '\\lt' || r === '\\gt'
        return less ? (strict ? '<' : '<=') : strict ? '>' : '>='
      }),
    })
  }
  if (listed.length > 0) return null
  return out.length > 0 ? out : null
}

/**
 * ∈ の右（区間 [a, b]・(a, b]・(a, ∞)・ℕ・ℤ・ℝ）から、名前（LaTeX）の条件を作る関数。読めない集合なら null。
 * ℕ は 1 から（エンジンの ℕ・{(n, 1/n) | n ∈ ℕ} と同じ）
 */
function rangeConditions(set: Token[]): ((name: string) => ParamCondition[]) | null {
  if (set[0] === '\\mathbb') {
    const c = set[1] === '{' && set[3] === '}' && set.length === 4 ? set[2] : set.length === 2 ? set[1] : ''
    if (c === 'N') return (n) => [{ parts: ['1', n], rels: ['<='], integer: 1 }]
    if (c === 'Z') return (n) => [{ parts: [n], rels: [], integer: 0 }]
    if (c === 'R') return (n) => [{ parts: [n], rels: [] }]
    return null
  }
  const span = bracketSpan(set, 0)
  if (!span || span.next !== set.length) return null
  const open = set[set[0] === '\\left' ? 1 : 0]
  const close = set[span.next - 1]
  const ends = splitTop(span.inner, (t) => t === ',')
  if (ends.length !== 2 || ends.some((e) => e.length === 0)) return null
  const infinite = (e: Token[], sign: string) => (e.length === 1 && e[0] === '\\infty' && sign === '+') || (e.length === 2 && e[0] === sign && e[1] === '\\infty')
  const lo = infinite(ends[0], '-') ? null : joinToks(ends[0])
  const hi = infinite(ends[1], '+') ? null : joinToks(ends[1])
  if (ends.some((e) => e.includes('\\infty')) && ((lo !== null && ends[0].includes('\\infty')) || (hi !== null && ends[1].includes('\\infty')))) return null
  const loRel = open === '[' || open === '\\lbrack' ? '<=' : '<'
  const hiRel = close === ']' || close === '\\rbrack' ? '<=' : '<'
  return (n) => {
    const parts = [...(lo !== null ? [lo] : []), n, ...(hi !== null ? [hi] : [])]
    const rels = [...(lo !== null ? [loRel] : []), ...(hi !== null ? [hiRel] : [])] as ParamCondition['rels']
    return [{ parts, rels }]
  }
}

/**
 * 組の範囲を区間の直積で書いた行 `(s,\theta)\in[0,2]\times[0,\pi]`・`(u,v)\in[0,1]^2` の、名前ごとの条件（別の行の範囲。spanRows.ts）。
 * 組でない行は paramConditions と同じ。名前の数と因子の数が合わない・区間でない因子があれば null
 */
export function spanConditions(latex: string): ParamCondition[] | null {
  const plain = paramConditions(latex)
  if (plain) return plain
  let toks: Token[]
  try {
    toks = tokenize(latex).filter((t) => !SPACES.has(t))
  } catch {
    return null
  }
  const out: ParamCondition[] = []
  for (const part of splitTop(toks, (t) => t === ',' || t === '\\land' || t === '\\wedge')) {
    const at = part.indexOf('\\in')
    const tuple = at > 0 ? bracketSpan(part, 0, ['(']) : null
    if (!tuple || tuple.next !== at) return null
    const names = splitTop(tuple.inner, (t) => t === ',')
    const sets: Token[][] = []
    for (const f of splitTop(part.slice(at + 1), (t) => t === '\\times')) {
      // 累乗 [0,1]^2・[0,1]^{2}
      const up = f.indexOf('^', f.length > 4 ? f.length - 4 : 0)
      const n = up < 0 ? 1 : Number(f.slice(up + 1).filter((t) => t !== '{' && t !== '}').join(''))
      if (!Number.isInteger(n) || n < 1 || n > 9) return null
      for (let k = 0; k < n; k++) sets.push(up < 0 ? f : f.slice(0, up))
    }
    if (names.length < 2 || names.length !== sets.length || !names.every(isNameToks)) return null
    for (const [k, n] of names.entries()) {
      const range = rangeConditions(sets[k])
      if (!range) return null
      out.push(...range(joinToks(n)))
    }
  }
  return out.length > 0 ? out : null
}

/** 式の字句（LaTeX の文字・命令 1 つずつ。命令の名前 `\operatorname{…}` の中の字は除く）。読めない式は空 */
export const letterTokens = perText((latex: string): string[] => {
  try {
    const toks = tokenize(latex)
    const named = commandLetters(toks)
    return toks.filter((_, k) => !named[k])
  } catch {
    return []
  }
})

/** 式の中の文字（1 字か `\theta` のような命令 1 つ）を、表 `names` のとおりに一度に付け替えた式 */
export function renameLetters(latex: string, names: Record<string, string>): string {
  const toks = tokenize(latex)
  const named = commandLetters(toks)
  return joinToks(toks.map((t, k) => (named[k] ? t : (names[t] ?? t)))).trim()
}

/** 条件が成り立つか（値は parts の順） */
export function conditionHolds(rels: ParamCondition['rels'], values: number[]): boolean {
  return rels.every((r, k) => {
    const [a, b] = [values[k], values[k + 1]]
    if (!Number.isFinite(a) || !Number.isFinite(b)) return false
    return r === '<' ? a < b : r === '<=' ? a <= b : r === '>' ? a > b : a >= b
  })
}

/**
 * ブール代数として読む行（文書 9 の BL1）の LaTeX を、変換の前に書き直す:
 * `\sum m(1,3)` → `\operatorname{minterms}(1,3)`、`\prod M(0,2)` → `\operatorname{maxterms}(0,2)`、
 * `d(2,7)`・`\sum d(2,7)`・`\prod D(…)` → `\operatorname{dontcare}(2,7)`（`\Sigma`・`\Pi` も）
 */
export function booleanLatex(latex: string): string {
  const open = String.raw`\s*(?:\\nolimits\s*)?(?:\{\s*)?`
  const paren = String.raw`\s*(?:\})?\s*(\\left\s*)?\(`
  return latex
    .replace(new RegExp(String.raw`\\(?:sum|Sigma)${open}m${paren}`, 'g'), (_m, left) => `\\operatorname{minterms}${left ?? ''}(`)
    .replace(new RegExp(String.raw`\\(?:prod|Pi)${open}M${paren}`, 'g'), (_m, left) => `\\operatorname{maxterms}${left ?? ''}(`)
    .replace(new RegExp(String.raw`(?:\\(?:sum|Sigma|prod|Pi)${open}(?:d|D)|(?<![A-Za-z\\])d)${paren}`, 'g'), (_m, left) => `\\operatorname{dontcare}${left ?? ''}(`)
}

/**
 * 行に ⚙ を入れなくても、ブール代数として読む行（文書 21 の RD12・D12）: `\sum m(…)`・`\prod M(…)`・`\operatorname{minterms}(…)`・
 * `\operatorname{maxterms}(…)`。この書き方は論理回路の意味しかない（和・積の添字が無い Σ m）ので自動で読む（添字のある普通の Σ は変えない）
 */
export const isBooleanNotation = perText((latex: string): boolean => /\\operatorname\{(?:minterms|maxterms)\}/.test(booleanLatex(latex)))

/** 「ブール代数として読む」の案内を出す行か: 論理式らしい行。集合の和 A+B（文書 26 の SN18）と読めた行（種類の文で分かる）には出さない */
export function offersLogic(latex: string, kind: string | undefined, error?: string): boolean {
  // 1・0 のある等式 A+1=1・A\overline A=0 は、数の式としては読めなかった（A を決めていない）ときだけ
  if (error !== undefined && /変数 '[A-Z]'/.test(error) && logicWithConstants(latex)) return true
  return looksLikeLogic(latex) && !/^(?:不等式の領域|像集合|数直線の集合|有限集合|空集合)/.test(kind ?? '')
}

/** 1・0 の入ったブール代数の式・等式らしい行: 大文字の変数・1・0 と、積・和・上線・⊕ だけ。1 か 0 か等号があり、和か上線か ⊕ か 0 との積がある */
export function logicWithConstants(latex: string): boolean {
  const s = latex.replace(/\\(?:left|right|,|;|!|:|quad)/g, '').replace(/\\cdot/g, '').replace(/[\s{}()]/g, '')
  const bare = s.replace(/\\(?:overline|bar)/g, '~').replace(/\\oplus/g, '^').replace(/\\lnot|\\neg/g, '~')
  if (!/^[A-Z01~^+'=]+$/.test(bare) || !/[A-Z]/.test(bare)) return false
  const sides = bare.split('=')
  return sides.length <= 2 && sides.every((t) => t !== '') && /[01=]/.test(bare) && (/[~^+']/.test(bare) || /0/.test(bare)) && !/[01]{2}/.test(bare)
}

/**
 * 論理式らしい行（D12）: 大文字 1 字の変数を 2 種類以上、積（並べる・`\cdot`）・和 `+`・上線 `\overline`・`\bar`・括弧・`'` だけで書いた行。
 * 共役 $\overline z$（小文字）・閉包 $\overline A$（変数 1 つ）・Σ の和・関数の名前は含まない。⚙「ブール代数として読む」の案内を出す
 */
export function looksLikeLogic(latex: string): boolean {
  const s = latex
    .replace(/\\(?:left|right|,|;|!|:|quad)/g, '')
    .replace(/\\(?:overline|bar)/g, '')
    .replace(/\\cdot/g, '')
    .replace(/[\s{}()+']/g, '')
  if (!/^[A-Z]+$/.test(s)) return false
  return new Set(s).size >= 2
}
