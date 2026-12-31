// 名前は付かないが、ほかの行の読み方を決める行（文書 42 の ST7）。計算エンジンへ、定義の行と一緒に渡す（読む側は core/src/textbook の
// gluings.rs・quotients.rs・descents.rs）:
//
// - はり合わせの行 (0,t)∼(1,1-t)・x∼-x（X/∼ の ∼ を決める。スライダーだけの行は問いで、渡しても何も決めない）
// - 商だけの行 X/∼・X/R（下付きの無い [1]=[2]・q(x)=[x] が、どの関係の類かを決める）
// - 商の上の写像 f̄([x])=f(x)（ほかの行の f̄([2]) を決める）
// - 数の集合の商だけの行 ℝ/ℤ・ℂ^×/(z∼3z)、F([x,y])=…、組の類の演算の決まり（numberQuotients.ts の settlesClasses。読む側は core/src/views/quotient/sheet.rs）
// - 経路の範囲だけの行 0≤t≤1（別の行の C(t)=(1+i)t の範囲。∫_C が使う。読む側は core/src/textbook/paths.rs。[`isRangeRow`]。積分の行にだけ渡す）
// - 決めていない行列の宣言 A,B∈M_2(ℝ) と、その仮定 A^T=A（[`declaresMatrices`]。A・B の入った等式を、どの行列でもの文と読む）
// - 乱数の分布を決める行 f_{X,Y}(x,y)=x+y（0≤x,y≤1。[`isLawRow`]。名前 X を使う行が読む。同じ X を決める行が 2 つあれば、どちらも渡して食い違いを言う）

import { isLawRow } from './viewNames.ts'
import { settlesClasses } from '../numberQuotients.ts'
import { perText } from '../perText.ts'

/** はり合わせの行（X∼N(0,1) のような乱数の宣言は、左が大文字） */
const GLUING = /^\s*[^\sA-Z⇔⇒∧∨¬@/=∈∣[<>≠~][^⇔⇒∧∨¬@=∈∣[<>≠~]*∼[^⇔⇒∧∨¬@=∈∣[<>≠~]*$/
/** 商だけの行 */
const QUOTIENT = /^[^=⇔⇒∧∨¬∈∣<>≠]*\/\s*(?:∼|\(\s*∼\s*\)|[A-Z])\s*$/
/** 商の上の写像の行 */
const DESCENT = /^\s*(?:[A-Za-z]|\{\w+\}|conj\(\s*[A-Za-z]\s*\))\s*\(\s*(?:@gauss|@class)\([^=]*\)\s*\)\s*=[^=]+$/

/** 範囲だけの行 0<=t<=1（座標の文字は除く） */
const RANGE = /^\s*[^\s<>=∈∣;][^<>=∈∣;]*<=?\s*(?:[a-wA-Z]|\{?(?:theta|phi|tau|sigma|alpha|beta|lambda|mu)\}?)\s*<=?[^<>=∈∣;]+$/

/** 経路の媒介変数の範囲だけの行か（計算エンジンの式の文） */
export function isRangeRow(source: string | null): boolean {
  // 曲面 S(u,v) の 2 つの範囲は、1 行に並べてもよい
  return source !== null && source.split(/,(?![^()]*\))/).every((part) => RANGE.test(part))
}

/** 範囲だけの行 `range` を使っている経路の名前（計算エンジンの式の文で、別の行に C(t)=… と、C の上の積分があるとき）。無ければ null */
export function pathOfRange(range: string | null, others: (string | null)[]): string | null {
  return ranged(range, others).find((p) => p.used)?.name ?? null
}

/** 範囲だけの行 `range` の文字が、別の行 C(t)=… の引数なら、その名前（まだどの積分も使っていないもの。引数なので、スライダーの条件ではない） */
export function argumentOfRange(range: string | null, others: (string | null)[]): string | null {
  return ranged(range, others)[0]?.name ?? null
}

function ranged(range: string | null, others: (string | null)[]): { name: string; used: boolean }[] {
  if (!isRangeRow(range)) return []
  const letters = (range ?? '').split(/,(?![^()]*\))/).map((part) => /<=?\s*([^<>=]+?)\s*<=?/.exec(part)?.[1])
  return others.flatMap((row) => {
    const head = /^\s*([A-Za-z](?:_\w+)?|\{\w+\}(?:_\w+)?)\s*\(\s*([^()=]+?)\s*\)\s*=/.exec(row ?? '')
    const own = head?.[2].split(',').map((a) => a.trim()) ?? []
    if (!head || own.length > 2 || !letters.every((l) => l !== undefined && own.includes(l))) return []
    const used = others.some((o) => o !== null && (o.includes(`@intset(${head[1]};`) || (o.includes('@intset(') && o.includes(`∈${head[1]};`))))
    return [{ name: head[1], used }]
  })
}

/** 変数 1 つで決めた名前 C(t) = …・{gamma}(s) = …、変数 2 つの組 S(u,v) = (…)（曲面）と、点の並び C = [0, 1, 1+i]（積分の下の C が指す経路。括弧は外す。
 * ギリシャ文字の名前 {gamma} は、積分の下の字 `\gamma`（latex.ts の regionNameOf）でも引けるように両方） */
export function definedPaths(rows: (string | null)[]): Set<string> {
  return new Set(rows.flatMap((row) => {
    const head = /^\s*(?:([A-Za-z](?:_\w+)?)|\{(\w+)\}(?:_(\w+))?)(?:_\((\w+)\))?\s*(?:\(\s*[^()=,]+?\s*\)\s*=|\(\s*[^()=,]+?\s*,\s*[^()=,]+?\s*\)\s*=\s*\(.*,|=\s*\[[^\][]*,[^\][]*,[^\][]*\]\s*$)/.exec(row ?? '')
    if (!head) return []
    // 下付きの名前 γ_0・γ_s・C_s は、積分の下の字 \gamma_0・\gamma_s・C_s でも
    if (head[1] !== undefined) return head[4] === undefined ? [head[1]] : [`${head[1]}_${head[4]}`]
    const sub = head[3] ?? head[4]
    return sub === undefined ? [head[2], `\\${head[2]}`] : [head[2], `\\${head[2]}`, `\\${head[2]}_${sub}`]
  }))
}

/** 経路の範囲の行を使いうる行か（LaTeX） */
export function readsRanges(latex: string): boolean {
  return /\\o?int(?![A-Za-z])|\\ind(?![A-Za-z])/.test(latex)
}

/** 包含写像の宣言 ι: ∂M ↪ M（引き戻し ι^*ω の行が使う） */
const INCLUSION = /^\s*@inclusion\(/

/** 行列・テンソルの形だけの宣言 A∈ℝ^(50×3)・G∈ℝ^(2×m),H∈ℝ^(m×2×m)・A∈M_(2,3)(ℝ)（縮約の順を数える行が使う。core/src/tensors/networks.rs） */
const SHAPE = /^[^=<>∣@∀∃⦃]*∈\s*(?:[ℝℂℚℤ]\^\([^()]*×[^()]*\)|M_\([^()]*\)\s*\([ℝℂℚℤ]\)|\{Mat\}\s*(?:_\([^()]*\)\s*\([ℝℂℚℤ]\)|\([^()]*;\s*[ℝℂℚℤ]\)))[^=<>∣@∀∃⦃]*$/
/** 形の宣言を使いうる行か（LaTeX）: 図の命令・Σ・行列の名前の並び */
const SHAPED = /\\operatorname\{(?:network|contractionorder)\}|\\sum|^[A-Z(\\][A-Za-z0-9_{}^\\() ]*[A-Z)}]$/

/** 決めていない行列の宣言 A,B∈M_2(ℝ)・P∈M_(2,3)(ℝ),Q∈ℝ^(2×2)・A,B∈SO(2)・A∈GL_(n)(ℝ)・A∈SL(2,ℝ) と、その行列の仮定 A^(T)=A・Q^(T)Q=I・A^(2)=I（core/src/matrix_letters.rs） */
const NAME = String.raw`(?:[A-Z](?:_\d+)?|\{\w+\})`
const GROUP = String.raw`\{?(?:S?O|[GS]L)\}?`
const SPACE = String.raw`(?:\{?S?O\}?\(\w\)|${GROUP}_(?:\w|\(\w\))\([ℝℂ]\)|${GROUP}\(\w,[ℝℂ]\)|M_(?:\w|\(\w+(?:,\w+)?\))\([ℝℂℚℤ]\)|[ℝℂℚℤ]\^\(\w+×\w+\))`
const MATRICES = new RegExp(`^${NAME}(?:,${NAME})*∈${SPACE}(?:,${NAME}(?:,${NAME})*∈${SPACE})*$`)
const ASSUMED = new RegExp(`^(${NAME})(?:\\^\\(T\\)=-?\\1|=\\1\\^\\(T\\)|\\^\\(T\\)\\1=I|\\1\\^\\(T\\)=I|\\^\\(2\\)=(?:\\1|I|O))$`)

/** 行列の宣言・仮定の行か（計算エンジンの式の文） */
export function declaresMatrices(source: string | null): boolean {
  const text = source?.replace(/\s+/g, '') ?? ''
  return MATRICES.test(text) || ASSUMED.test(text)
}

/** ほかの行の読み方を決める行か（計算エンジンの式の文） */
export const isCompanionRow = (source: string | null): boolean => source !== null && companion(source)
const companion = perText((source) => !source.includes('\n') && (GLUING.test(source) || QUOTIENT.test(source) || DESCENT.test(source) || INCLUSION.test(source) || SHAPE.test(source) || settlesClasses(source) || isLawRow(source) || declaresMatrices(source)))

/** 上の行が変わったら計算し直す行か（LaTeX） */
export function readsCompanions(latex: string): boolean {
  // 大文字 1 つの名前（乱数 X の分布を決める行を使う E[X]・P(X≤1)・Y=X^2）
  return /\\sim(?![A-Za-z])|\[|\\lbrack|(?<![A-Za-z\\])[A-Z](?![A-Za-z])/.test(latex) || /(?:\\iota|[ij])\s*\^\s*\{?\s*(?:\\ast|\\star|\*)/.test(latex) || /\/\s*(?:\{?\\sim|[A-Z]\s*$)/.test(latex) || SHAPED.test(latex)
}
