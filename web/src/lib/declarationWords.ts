// 宣言の行の言い換えを、1 つの書き方にそろえる（latex.ts の latexToText・latexToSetText が始めに呼ぶ）。行の全部が宣言のときだけ
//
// | 書き方 | そろえた形 |
// |---|---|
// | G\text{ を群とする}・\text{Let }G\text{ be a group} | G\text{ は群} |
// | n\text{ を自然数とする}・\text{Let }n\text{ be a natural number} | n\in\mathbb{N} |
// | a,b\text{ を正の実数とする}・a,b>0\text{ とする} | a,b>0 |
// | A\text{ を }n\text{ 次正方行列とする} | A\in M_{n}(\mathbb{R}) |
// | C\text{ は正の向きの単位円} | C:|z|=1 |
// | \text{Let }f:X\to Y・f:X\to Y\text{ は写像} | f:X\to Y |
//
// 「は」の文の種類（群・距離空間・独立など）は、計算エンジン（core/src/declaration_rows.rs）が読む

const R = String.raw
/** 文字の列の前後のしるし（数式には出ない字） */
const OPEN = '\u2039'
const CLOSE = '\u203a'
const LETTER = R`(?:[A-Za-z](?:_\{?\w\}?)?|\\(?:vec|mathbf|boldsymbol)\s*(?:\{\s*[A-Za-z]\s*\}|[A-Za-z])|\\(?:alpha|beta|gamma|delta|epsilon|varepsilon|theta|lambda|mu|nu|rho|sigma|tau|phi|varphi|psi|omega)(?![A-Za-z]))`
const LETTERS = new RegExp(R`^${LETTER}(?:\s*,\s*${LETTER})*$`)

/** 数とベクトルの種類 → 名前の並びの後ろに付ける式 */
const SETS: Readonly<Record<string, string>> = {
  実数: R`\in\mathbb{R}`, 整数: R`\in\mathbb{Z}`, 自然数: R`\in\mathbb{N}`, 正の整数: R`\in\mathbb{N}`, 有理数: R`\in\mathbb{Q}`, 複素数: R`\in\mathbb{C}`,
  正の実数: '>0', 正の数: '>0', 正: '>0', 負の実数: '<0', 負の数: '<0', 負: '<0', 非負の実数: R`\ge0`, 非負: R`\ge0`, '0でない実数': R`\ne0`, '0でない数': R`\ne0`, '0以上の実数': R`\ge0`,
  平面のベクトル: R`\in\mathbb{R}^2`, 平面ベクトル: R`\in\mathbb{R}^2`, 空間のベクトル: R`\in\mathbb{R}^3`, 空間ベクトル: R`\in\mathbb{R}^3`,
}
/** 英語の種類 → 日本語（冠詞と複数の s は外してある） */
const ENGLISH: Readonly<Record<string, string>> = {
  group: '群', 'finite group': '有限群', 'abelian group': 'アーベル群', 'commutative group': '可換群', 'cyclic group': '巡回群', ring: '環', 'commutative ring': '可換環', 'integral domain': '整域', field: '体',
  'vector space': 'ベクトル空間', 'metric space': '距離空間', 'topological space': '位相空間', 'probability space': '確率空間', 'measure space': '測度空間', 'hilbert space': 'ヒルベルト空間', 'banach space': 'バナッハ空間', manifold: '多様体',
  prime: '素数', 'prime number': '素数', integer: '整数', 'natural number': '自然数', 'positive integer': '正の整数', 'real number': '実数', real: '実数', 'positive real number': '正の実数', 'positive real': '正の実数', positive: '正', 'rational number': '有理数', 'complex number': '複素数',
  graph: 'グラフ', domain: '領域', 'open set': '開集合', 'closed set': '閉集合', map: '写像', mapping: '写像', function: '関数', 'continuous function': '連続関数', 'linear map': '線型写像', 'linear transformation': '線型変換', homomorphism: '準同型', bijection: '全単射', injection: '単射', surjection: '全射',
  bijective: '全単射', injective: '単射', surjective: '全射', linear: '線型', continuous: '連続', 'bounded sequence': '有界な数列', sequence: '数列', independent: '独立', 'independent random variable': '独立な確率変数', 'random variable': '確率変数', 'square matrix': '正方行列', 'unit circle': '単位円',
}

const words = (s: string) => `\\text{${s}}`
/** 前後の空き（\ ・\,・\quad）を外す */
const trim = (s: string) => s.replace(/^(?:\s|\\[ ,;:!]|\\q?quad(?![A-Za-z])|~)+|(?:\s|\\[ ,;:!]|\\q?quad(?![A-Za-z])|~)+$/g, '')

/** 英語の述語 `be a commutative ring` の種類 */
function english(s: string): string | null {
  const t = s.toLowerCase().replace(/[.。]\s*$/, '').trim().replace(/^(?:a|an|the)\s+/, '').replace(/\s+/g, ' ')
  return ENGLISH[t] ?? ENGLISH[t.replace(/s$/, '')] ?? ENGLISH[t.replace(/ies$/, 'y')] ?? ENGLISH[t.replace(/ces$/, 'x')] ?? null
}

/** 主語と種類から、そろえた行を作る */
function row(subject: string, kind: string): string | null {
  const who = trim(subject)
  const word = kind.replace(/\s+/g, '').replace(/[。.]$/, '')
  if (who === '' || word === '' || who.includes(OPEN)) return null
  const letters = LETTERS.test(who)
  const set = Object.hasOwn(SETS, word) ? SETS[word] : null
  if (set !== null) return letters ? who + set : null
  // n 次正方行列・2 次の実正方行列
  const square = /^‹?([a-z]|\d+)›?次の?(?:実)?(?:正方)?行列$/.exec(word.replace(/[‹›]/g, ''))
  if (square !== null) return letters && /^[A-Z]/.test(who) ? R`${who}\in M_{${square[1]}}(\mathbb{R})` : null
  if (/^[A-Z]$/.test(who)) {
    if (/^(?:正の向きの|反時計回りの)?単位円(?:周)?$/.test(word)) return `${who}:|z|=1`
  }
  // H は G の部分群
  const sub = /^([A-Z])の(正規)?部分群$/.exec(word.replace(/[‹›]/g, ''))
  if (sub !== null && /^[A-Z]$/.test(who)) return sub[2] === undefined ? R`${who}\le ${sub[1]}` : R`${who}\triangleleft ${sub[1]}`
  const arrow = /\\(?:to|rightarrow|longrightarrow)(?![A-Za-z])/.test(who)
  if (arrow && /^(?:写像|関数|函数)$/.test(word)) return who
  return null
}

/** 宣言の行の LaTeX を、そろえた形に。宣言でなければ、そのまま返す */
export function plainDeclaration(latex: string): string {
  // f,g:\mathbb R\to\mathbb R は、→ を極限と読まれるので、言葉に
  const several = /^\s*([a-zA-Z](?:\s*,\s*[a-zA-Z])+)\s*(?::|\\colon(?![A-Za-z]))([^:,=]+)\\(?:to|rightarrow|longrightarrow)(?![A-Za-z])([^:,=]+)$/.exec(latex)
  if (several !== null) return `${several[1]}\\text{ は}${trim(several[2])}\\text{から}${trim(several[3])}\\text{への写像}`
  if (!/\\(?:text|textrm|mathrm|mbox)\s*\{/.test(latex) || latex.includes(OPEN) || latex.includes('\n') || /\\begin|\\\\/.test(latex)) return latex
  const s = trim(latex.replace(/\\(?:text|textrm|mathrm|mbox)\s*\{([^{}]*)\}/g, (_, t: string) => (t === '' ? '' : OPEN + t + CLOSE)))
  const flat = (t: string) => t.replace(/[‹›]/g, '')
  // 英語: ‹Let ›…‹ be a …›・…‹ is a group›
  const said = /^(?:‹\s*(?:Let|Suppose|Assume)\s*›)?(.+?)‹\s*(?:be|is|are)\s+([^‹›]+)›(.*)$/.exec(s)
  if (said !== null) {
    const [, who, tail, rest] = said
    const kind = rest === '' ? english(tail) : null
    if (kind !== null) return row(who, kind) ?? trim(who) + words(` は${kind}`)
    // be an n\times n matrix
    const size = /^([a-z]|\d+)\s*\\times\s*([a-z]|\d+)\s*‹\s*(?:real\s+)?matri(?:x|ces)\s*\.?\s*›$/.exec(trim(rest))
    if (size !== null && size[1] === size[2] && /^(?:an?\s*)?$/.test(tail.trim()) && LETTERS.test(trim(who))) return R`${trim(who)}\in M_{${size[1]}}(\mathbb{R})`
    return latex
  }
  // ‹Let ›x\in\mathbb R・‹Let ›f:X\to Y
  const let_ = /^‹\s*(?:Let|Suppose|Assume)\s*›([^‹›]+)$/.exec(s)
  if (let_ !== null) return trim(let_[1])
  // …‹ とする›: 式だけの条件
  const assumed = /^([^‹›]+)‹\s*(?:とする|とおく|と仮定する)\s*。?\s*›$/.exec(s)
  if (assumed !== null) return trim(assumed[1])
  // 主語‹ を …とする›・主語‹ は …›
  const japanese = /^([^‹›]+)‹\s*([をは])(.*)›$/.exec(s)
  if (japanese === null) return latex
  const [, who, particle, body] = japanese
  const kind = /^(.*?)(とする|とおく|とします|である|です)?\s*。?\s*$/.exec(body)!
  if (particle === 'を' && (kind[2] === undefined || kind[2] === 'である' || kind[2] === 'です')) return latex
  // 「は」だけの行のうち、ほかの道が読んでいる「は自然数」「は正方行列」などは、数の種類と大きさのある行列と単位円だけを直す
  const plain = row(who, flat(kind[1]))
  if (plain !== null) return plain
  if (particle === 'は' && !/^(?:とする|とおく)/.test(kind[2] ?? '')) return latex
  // 述語の中の式（体 ›K‹ 上の）は、そのまま残す
  return `${trim(who)}\\text{ は${kind[1].replaceAll(CLOSE, '}').replaceAll(OPEN, '\\text{')}}`
}
