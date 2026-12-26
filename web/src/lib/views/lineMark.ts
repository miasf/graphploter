// 集合の行（文書 26 の SN5a・SN5）の、新しく打った行の印 `item.view.line` と、「点｜区間」の選択 `item.view.read`。
// ℝ・ℤ・(0, ∞) のような 1 つの集合の行は、前から別の絵で描けた。前に保存した行の絵を変えないように、
// 印がある行だけを数直線の上の集合として描く（core/src/views/numbers.rs）。積 ℝ²・ℤ×ℝ などは前は描けなかったので、印は要らない。
// 波括弧の並び・区間・集合の演算の行も同じ（core/src/views/lines.rs）。印のある行は、計算エンジンに送る文も集合の読みになる（rowText）
import { isSetRowText, latexToSetText, latexToText, numberPair } from '../latex.ts'
import { isOperationLaw } from '../operationAxioms.ts'
import { patchView, type ViewSettings } from './settings.ts'
import { pairName, usedAsSet } from './setUse.ts'

/** 片方の端が ∞ の区間 */
const HALF = String.raw`(?:\(-∞,[^=∩×∣]+[)\]]|[(\[][^=∩×∣]+,∞\))`
/** 1 つの数の集合・その略記（ℝ_{>0}・ℤ_{≥0}）と、それを右辺にした定義（計算エンジンの文） */
const SINGLE = new RegExp(String.raw`^(?:[^=∈∣]+=)?(?:[ℝℂℤℕℚ]|${HALF}|\([ℤℕℚ]∩${HALF}\))$`)
/** 数の集合だけでできた行かもしれない文（名前だけの行も） */
const NUMBERS = /^(?:[^=∈∣⦃]+=)?[^=∈∣⦃]*[ℝℂℤℕℚ∞][^=∈∣⦃]*$|^[\p{L}\d_{}]+$/u

/** 条件で書いた数直線の集合 {x ∣ …} と、番号で並べた和 ⋃_k {…}・⋃_k [k, k+1)（文書 26 の SN22・SN15。開閉・長さの説明と、数直線の図） */
const BUILT = /^(?:[^=∈∣⦃]+=)?(?:⦃(?![xyzw]=)[^,∣()]+∣|@(?:big(?:cup|cap)|coprod)\(.*\)\(*[⦃[(])/s
/** 括弧 1 組（中の入れ子は 2 段まで） */
const GROUP = String.raw`\((?:[^()]|\((?:[^()]|\([^()]*\))*\))*\)`
/** 番号・文字ごとの集合の極限 lim A_t・limsup {x ∣ …} と、定義どおりの ⋂⋃A_k・⋃⋂A_t（文書 34） */
const LIMIT = new RegExp(String.raw`^(?:[^=∈∣⦃]+=)?(?:@lim(?:sup|inf)?${GROUP}|@big(?:cup|cap)${GROUP}@big(?:cup|cap)${GROUP})\(*(?:(?:[A-Z]|\{cal_[A-Z]\})_?\(|⦃)[^=]*$`)
/** 集合の集合の行かもしれない文（包含の図の札が重なるかを決める。文書 26 の SN21）。名前だけの行は NUMBERS に当たる */
const FAMILY = /_P\}|\{wp\}|∅|⊆|⦃[^∣⦄]*⦃/

/** 名前の冪 A²（A がほかの行の集合なら直積）。印は空白だけなので（latex.ts の markPowers）、空白を除いた文では分からない */
const POWER = /\^\( [2-9]\)/

/**
 * 行列の名前（大文字・\Lambda・\mathbf b か、右辺に大文字の名前のある小文字）が左の `A=PDP^{-1}`・`b=Ax`・`M_{14}=1`。ほかの行で A を決めてあれば、
 * 2 つ目の定義でなく等式と読む（計算エンジンの matrix_rows の `restated`。文書 37 の LN9）。右辺が行列そのものだけの行は、ふつうの定義なので印を付けない
 */
const AGAIN = /^(?:([A-Z]|\{(?:Lambda|Sigma|vec_\w+)\})(?:_?\d+)?|([a-qs-w])(?:_?\d+)?)=([^=<>≤≥≠∈∉∣⊆⊂⇒⇔∧∨¬≈∼]+)$/
const again = (bare: string): boolean => {
  if (/^[A-Z]_\d\d=[^=]+$/.test(bare)) return true
  const m = AGAIN.exec(bare)
  if (!m) return false
  // 行列の中の文字は数えない（A=⟦a,b;c,d⟧）
  const rest = m[3].replace(/⟦[^⟦⟧]*⟧/g, '')
  return (m[1] ? /[A-Za-z]/ : /[A-Z]|\{vec_/).test(rest.replace(/@\w+|sqrt/g, '')) && /[A-Z]|\{(?:Lambda|Sigma|vec_)|⟦/.test(m[3])
}

const attempt = (read: () => string) => {
  try {
    return read()
  } catch {
    return null
  }
}
/** 劣微分 ∂f(a)・∂_C f(a)・∂°f(a) の行（値は数直線の集合。文書 41 の CG2） */
const SUBGRADIENT = /^(?:[^=∈∣⦃]+=)?(?:∂(?:\^\(°\))?|@diff\(C\))[a-z]\([^=]*\)$/

/** 不定積分の等式 ∫2x dx = x²（範囲の無い積分 1 つ = 式）。新しく打った行は「微分して中身に戻るか」の文、保存した行は前からの x の方程式の絵 */
const PRIMITIVE = /^@int\([A-Za-z]\)[^=<>≤≥≠∈∣⦃;]*=[^=<>≤≥≠∈∣⦃;]+$/

const textOf = (latex: string) => attempt(() => latexToText(latex))?.replace(/\s+/g, '') ?? null

/** 印を付ける行か: 数の集合 1 つ・集合の演算・区間と、波括弧の並びを集合と読むと文が変わる行 */
export function isSingleSet(latex: string): boolean {
  const text = attempt(() => latexToText(latex))
  const set = attempt(() => latexToSetText(latex))
  if (text === null || set === null) return false
  const bare = text.replace(/\s+/g, '')
  // 非交和 ∐A_i・A⊔B・A⨿B だけの行は、前は誤りだった（集合として描く）
  if (/^(?:[^=]*=)?(?:@coprod\(|[A-Z⦃({][^=]*[⊔⨿])/.test(bare) && !/^[a-z]/.test(bare)) return true
  return SINGLE.test(bare) || isSetRowText(text) || BUILT.test(bare) || SUBGRADIENT.test(bare) || again(bare) || LIMIT.test(bare) || POWER.test(set) || /^(?:[^=()]*=)?\(\( /.test(set) || set.replace(/\s+/g, '') !== bare
}

/** 向きを入れる微分 D_{\mathbf v} f・D_{(1,2)} f の行か（文書 41 の D5） */
export const usesDirection = (latex: string) => /D\s*_/.test(latex) && (attempt(() => latexToText(latex))?.includes('@ddir(') ?? false)

/** 向きの長さで割るか（⚙「方向を長さ 1 に直す」）。前に保存した行・サンプルは印が無く、割る。新しく打った行は 'raw' で、定義の極限のとおり */
export const unitDirection = (view: ViewSettings | undefined) => view?.dir !== 'raw'

/**
 * 測度・関数の増分で積む積分だけの行（$\int_Af\,d\mu$・$\int_a^bf\,dF$）の、「面積と柱」の図の ⚙（文書 41 の CG7。core/src/views/columns.rs）。
 * 前に保存した行・サンプルは印が無く、前からの絵のまま。新しく打った行に付ける
 */
export function columnMark(latex: string): 'bars' | 'plane' | null {
  if (!/^\s*\\int/.test(latex) || latex.includes('=')) return null
  const text = textOf(latex) ?? ''
  if (/^@stieltjes\(|^@int\((?:[A-Z]|\{\w+\}),/.test(text)) return 'plane'
  // 集合の上の ∫ f dx（測度が長さそのもの）は除く
  const plain = /^@lebint\([^;]*;\{dx\};[a-z]\)/.test(text)
  return (text.startsWith('@lebint(') && !plain) || /^@intset\(.*\{(?:by_\w+|d_(?![AVSxyztrsuv]\})\w+)\}/.test(text) ? 'bars' : null
}

/** 計算エンジンに送る行の文: 新しい行・「区間」を選んだ行は集合の読み、保存した行は今までの読み（変換できなければ例外） */
export function rowText(latex: string, view: ViewSettings | undefined): string {
  if (readAsInterval(view) && readsAsPair(latex)) {
    const text = latexToText(latex)
    const row = numberPair(text)
    if (row) return row.head === '' ? `⦃x∣x∈${row.pair}⦄` : `${row.head}⦃x∣x∈(${row.pair})⦄`
  }
  const text = view?.line === true ? latexToSetText(latex) : latexToText(latex)
  // 公理だけの演算の行を、公理にするか、公理から出るかを聞くか（文書 43 の OP6）
  const law = (view?.law === 'axiom' || view?.law === 'ask') && isOperationLaw(text) ? `@law(${view.law})` : ''
  return law + (unitDirection(view) ? text : text.replaceAll('@ddir(', '@dirv('))
}

/** 数 2 つの組の行を開区間と読むか: 「区間」を選んだ行（interval）と、使われ方で決まった行（used。文書 33 の TI1） */
export const readAsInterval = (view: ViewSettings | undefined) => view?.read === 'interval' || view?.read === 'used'

/**
 * 使われ方で「点」から「区間」へ、または元へ変わる行: 行の id → 新しい `view.read`。
 * 手で「点」「区間」を選んだ行（point・interval）は変えない
 */
export function pairReadings(rows: readonly { id: number; latex: string; view?: ViewSettings }[]): Map<number, 'used' | undefined> {
  const out = new Map<number, 'used' | undefined>()
  rows.forEach((row, k) => {
    const read = row.view?.read
    if ((read !== undefined && read !== 'used') || !/=\s*(?:\\left)?\s*\(/.test(row.latex)) return
    const name = pairName(row.latex)
    if (name === null || !readsAsPair(row.latex)) return
    const want = usedAsSet(name, rows.filter((_, j) => j !== k).map((r) => r.latex)) ? 'used' : undefined
    if (want !== read) out.set(row.id, want)
  })
  return out
}

/** 「点｜区間」を選ぶ行か: 数 2 つの組だけの行 (0, 1) と、その定義 A = (0, 1)（文書 26 の D5） */
export function readsAsPair(latex: string): boolean {
  const text = attempt(() => latexToSetText(latex))
  const pair = text === null ? null : numberPair(text)
  // 構造の行 G = (ℤ/6ℤ, +)・X = (ℝ², d)（文書 31 の LF6）は、数の組でない
  return pair !== null && !/[ℝℤℕℚ]/.test(pair.pair)
}

/** 画面の 1 画素の幅を知らせる行か（計算エンジンの文。点が詰まりすぎるかを決めるのに使う） */
export const wantsPixel = (source: string) => NUMBERS.test(source.replace(/\s+/g, '')) || FAMILY.test(source)

/** ∈ の図（⚙ `draw`。文書 31 の LF7）の行と、その図の上で反例を光らせる文の行か（札が重なるかを、画面の幅で決める） */
export const worldPixel = (source: string, view: ViewSettings | undefined, others: readonly { view?: ViewSettings }[]) =>
  ['in', 'nest', 'tree'].includes(String(view?.draw)) || (/^\s*@(?:forall|exists|unique)\(/.test(source) && others.some((it) => it.view?.draw === 'in'))

/**
 * 行の式が before から after に書き換わったときの ⚙ の値。集合の行になれば印を付け、ならなくなれば外す。数 2 つの組でなくなれば「区間」の選択も外す。
 * 書き方だけが変わったとき（保存した行を開いて、入力欄が書き直した）は、そのまま
 */
export function withLineMark(view: ViewSettings | undefined, before: string, after: string): ViewSettings | undefined {
  if (before === after || (textOf(before) ?? before) === (textOf(after) ?? after)) return view
  const mark = isSingleSet(after) || PRIMITIVE.test(textOf(after) ?? '')
  const read = view?.read !== undefined && !readsAsPair(after) ? patchView(view, { read: undefined }) : view
  // 方向微分を新しく書いた行は、長さで割らない読みに。前から方向微分だった行・手で選んだ行は、そのまま
  const directed = usesDirection(after)
  const kept = directed === usesDirection(before) || (directed && read?.dir !== undefined) ? read : patchView(read, { dir: directed ? 'raw' : undefined })
  // 測度・増分の積分を新しく書いた行は、面積と柱の図に。前からそうだった行・⚙ で選んだ行は、そのまま
  const [was, now] = [columnMark(before), columnMark(after)]
  const drawn = was === now ? kept : patchView(kept, { ...(was && kept?.[was] === 'column' ? { [was]: undefined } : {}), ...(now && kept?.[now] === undefined ? { [now]: 'column' } : {}) })
  return mark === (drawn?.line === true) ? drawn : patchView(drawn, { line: mark || undefined })
}

/** 段に分けて見せられる行か（文書 26 の SN15）: 名前を使って、∪・∩・∖・△・閉包・内部・境界の段が 2 つ以上になる式（定義の行は右辺） */
export function hasStages(latex: string): boolean {
  const text = attempt(() => latexToSetText(latex))?.replace(/^[^=∈∣⦃]+=/, '')
  if (!text || /[=<>≤≥≠∈∉∋⊂⊆⊊⊃⊇⊋⊄⊈⊅⊉∧∨¬⇒⇐⇔]/.test(text)) return false
  const joins = text.match(/[∪∩∖△]/g)?.length ?? 0
  const steps = joins + (text.match(/@(?:cl|interior|ext)|∂|conj|°/g)?.length ?? 0)
  const names = new Set(text.match(/(?<![A-Za-z{@])[A-Z](?:_?\d+)?(?![A-Za-z(])/g) ?? []).size
  return names >= 1 && (joins >= 1 && names + (steps - joins) >= 2 || steps >= 2)
}
