// 名前は付かないが、ほかの行の読み方を決める行（文書 42 の ST7）。計算エンジンへ、定義の行と一緒に渡す（読む側は core/src/textbook の
// gluings.rs・quotients.rs・descents.rs）:
//
// - はり合わせの行 (0,t)∼(1,1-t)・x∼-x（X/∼ の ∼ を決める。スライダーだけの行は問いで、渡しても何も決めない）
// - 商だけの行 X/∼・X/R（下付きの無い [1]=[2]・q(x)=[x] が、どの関係の類かを決める）
// - 商の上の写像 f̄([x])=f(x)（ほかの行の f̄([2]) を決める）

/** はり合わせの行（X∼N(0,1) のような乱数の宣言は、左が大文字） */
const GLUING = /^\s*[^\sA-Z⇔⇒∧∨¬@/=∈∣[<>≠~][^⇔⇒∧∨¬@=∈∣[<>≠~]*∼[^⇔⇒∧∨¬@=∈∣[<>≠~]*$/
/** 商だけの行 */
const QUOTIENT = /^[^=⇔⇒∧∨¬∈∣<>≠]*\/\s*(?:∼|\(\s*∼\s*\)|[A-Z])\s*$/
/** 商の上の写像の行 */
const DESCENT = /^\s*(?:[A-Za-z]|\{\w+\}|conj\(\s*[A-Za-z]\s*\))\s*\(\s*(?:@gauss|@class)\([^=]*\)\s*\)\s*=[^=]+$/

/** ほかの行の読み方を決める行か（計算エンジンの式の文） */
export function isCompanionRow(source: string | null): boolean {
  return source !== null && !source.includes('\n') && (GLUING.test(source) || QUOTIENT.test(source) || DESCENT.test(source))
}

/** 上の行が変わったら計算し直す行か（LaTeX） */
export function readsCompanions(latex: string): boolean {
  return /\\sim(?![A-Za-z])|\[|\\lbrack/.test(latex) || /\/\s*(?:\{?\\sim|[A-Z]\s*$)/.test(latex)
}
