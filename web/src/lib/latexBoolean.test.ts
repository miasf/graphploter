// 値としての ∧・∨・⊕・¬ の行（文書 32 の BA1）の LaTeX が、計算エンジンの文（core/tests/bool_values.rs の式）になる。
// 保存した行（latexToText）と、新しく打った行（latexToSetText）の両方。実行: npm test
import { latexToSetText, latexToText } from './latex.ts'

let failures = 0
const clean = (f: (s: string) => string, latex: string) => {
  try {
    return f(latex).replace(/\s+/g, '')
  } catch (e) {
    return `誤り: ${e instanceof Error ? e.message : String(e)}`
  }
}
/** 保存した行の文と、新しい行の文（省くと同じ）。空白は見ない */
function check(latex: string, saved: string, typed = saved) {
  for (const [what, got, want] of [
    ['保存した行', clean(latexToText, latex), saved],
    ['新しい行', clean(latexToSetText, latex), typed],
  ]) {
    if (got === want) continue
    failures++
    console.log(`NG  ${latex}（${what}）\n    結果: ${got}\n    期待: ${want}`)
  }
}
const raw = String.raw

check(raw`f(x,y)=x\land\lnot y`, 'f(x,y)=x∧¬y')
// 引数を書いた微分
check(raw`\frac{\partial f(x,y)}{\partial x}`, '@diff(x)f(x,y)')
check(raw`\frac{\partial f}{\partial x}`, '@diff(x)f')
// 集合の上の ⨁
check(raw`\bigoplus_{b\in\{0,1\}^2}f(b)`, '@bigoplus(b;b∈⦃0,1⦄^(2))f(b)')
check(raw`\bigoplus_{S\subseteq\{1,2\}}1`, '@bigoplus(S;S⊆⦃1,2⦄)1')
check(raw`\bigoplus_{k=1}^{3}a_k`, '@bigoplus(k,1,3)a_(k)')
// 所属の右の {0,1} は、保存した行でも集合（開いた区間にしない）
check(raw`\{(x,y)\in\{0,1\}^2\mid x=y\}`, '⦃(x,y)∣((x,y)∈⦃0,1⦄^(2))∧(x=y)⦄')
// 3 成分の写像。2 成分は今までどおり
check(raw`(a,b,c)\mapsto(b,c,a)`, '{mapping}((a,b,c),(b,c,a))')
check(raw`G\colon(a,b,c)\mapsto(b,c,a)`, 'G(a,b,c)=(b,c,a)')

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('latexBoolean: すべて成功')
