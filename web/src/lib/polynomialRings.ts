// 多項式の環の元の宣言 $f\in\mathbb F_3[X]$・$f,g\in K[X]$ の行（計算エンジンの core/src/derivatives/formal.rs）。
// 係数の環を決めるだけで、式は決めないので、下の f(X)=… の行とは「2 つ目の定義」にならない

/** 係数の環（1 文字の体の名前・{vec_F}_3・(ℤ/6ℤ)・ℚ など）と、角括弧の文字 1 つ */
const DECLARED = /^\s*((?:[A-Za-z]|\{\w+\})(?:\s*,\s*(?:[A-Za-z]|\{\w+\}))*)\s*∈\s*(?:\{vec_F\}_(?:\d+|\([^()]*\))|\(\s*ℤ\s*\/[^()]*ℤ\s*\)|ℤ\s*\/[^()]*ℤ|[ℤℚℝℂ]|[A-Z])\s*(?:@gauss\(\s*(?:[A-Za-z]|\{\w+\})\s*\)|\[\s*(?:[A-Za-z]|\{\w+\})\s*\])\s*$/

/** 宣言の行（計算エンジンの式の文）の、多項式の名前。ほかの行は空 */
export function declaredPolynomials(source: string): string[] {
  return DECLARED.exec(source)?.[1].split(',').map((n) => n.trim().replace(/[{}]/g, '')) ?? []
}
