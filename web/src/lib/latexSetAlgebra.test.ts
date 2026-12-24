// 集合の代数・商・表現（文書 32 の BA6）の LaTeX が、計算エンジンの文（core/tests/bool_set_algebra.rs の式）になる。
// 3 つ目が無ければ、保存した行（latexToText）と新しく打った行（latexToSetText）は同じ文。実行: npm test
import { latexToSetText, latexToText } from './latex.ts'

let failures = 0
const clean = (f: (s: string) => string, latex: string) => {
  try {
    return f(latex).replace(/\s+/g, '')
  } catch (e) {
    return `誤り: ${e instanceof Error ? e.message : String(e)}`
  }
}
function check(latex: string, saved: string, typed = saved) {
  for (const [what, got, want] of [['保存した行', clean(latexToText, latex), saved], ['新しい行', clean(latexToSetText, latex), typed]]) {
    if (got === want) continue
    failures++
    console.log(`NG  ${latex}（${what}）\n    結果: ${got}\n    期待: ${want}`)
  }
}
const raw = String.raw

// 集合どうしの等式の波括弧は、保存した行でも集合（開いた区間 (1,3) と同じ字にしない）
check(raw`h(\{1,3\})=\{1\}`, 'h(⦃1,3⦄)=⦃1⦄')
check(raw`h(\varnothing)=\{1,3\}`, 'h(∅)=⦃1,3⦄')
check(raw`(A\setminus B)\cup(B\setminus A)=\{1,3\}`, '(A∖B)∪(B∖A)=⦃1,3⦄')
check(raw`c(\{1,2\}\cup\{3\})=c(\{1,2\})\cap c(\{3\})`, 'c(⦃1,2⦄∪⦃3⦄)=c(⦃1,2⦄)∩c(⦃3⦄)')
// 数の並び・区間・小数部分は今までどおり
check(raw`f(1)=\{1,3\}`, 'f(1)=(1,3)', 'f(1)=⦃1,3⦄')
check(raw`A\cup B=(1,3)`, 'A∪B=(1,3)')
check(raw`\{a\}=0.5`, '@fracpart(a)=0.5')
check(raw`f(\{1,2\})`, 'f((1,2))', 'f(⦃1,2⦄)')
// 部分集合を動く ∀・∃。中身の ⊆ は、頭ではない
check(raw`\forall X\in\mathcal P(A)\left(c(X)\subseteq A\right)`, '@forall(X∈{cal_P}(A))c(X)⊆A')
check(raw`\forall X,Y\subseteq A\left(X\subseteq Y\Rightarrow c(Y)\subseteq c(X)\right)`, '@forall(X∈{cal_P}(A))@forall(Y∈{cal_P}(A))X⊆Y⇒c(Y)⊆c(X)')
check(raw`\exists X\subseteq\{1,2\}\,(X\cup\{3\}=\{3\})`, '@exists(X∈{cal_P}(⦃1,2⦄))X∪⦃3⦄=⦃3⦄')
check(raw`\forall C\subset P,\ C=P`, '誤り: 部分集合を動く ∀・∃ は確かめられません')

// 条件で決めた集合と並べた集合の等式。小数部分どうしの等式は今までどおり
check(raw`\exists a\in X\left(\{y\in X\mid y<a\}=\{1,3\}\right)`, '@exists(a∈X)⦃y∣(y∈X)∧(y<a)⦄=⦃1,3⦄')
check(raw`\left\{1,3\right\}\ne\left\{y\in X\mid y<4\right\}`, '⦃1,3⦄≠⦃y∣(y∈X)∧(y<4)⦄')
check(raw`\{a\}=\{b\}`, '@fracpart(a)=@fracpart(b)')

// 代数の写像の宣言（式の無い h: K → L）と、同型・自由な代数
check(raw`h\colon K\to L`, 'h:K→L')
check(raw`h\colon A\to[0,1]`, '誤り: 写像の宣言の後に「, x ↦ 式」を続けて書いてください（h: A → B, x ↦ x^2）')
check(raw`K\cong\mathcal{P}\left(\operatorname{atoms}\left(K\right)\right)`, 'K≅{cal_P}({atoms}(K))')
check(raw`K\cong L`, 'K≅L')
check(raw`F=\operatorname{free}\left(x,y\right)`, 'F={free}(x,y)')

// 有限の関係の商
check(raw`D/{\sim}`, 'D/(∼)')
check(raw`\#(D/{\sim})`, '{count}(D/(∼))')
check(raw`\{1,3\}\in D/{\sim}`, '⦃1,3⦄∈D/(∼)')
check(raw`D/{\sim}=\{\{1,3\},\{2,4\}\}`, 'D/(∼)=⦃⦃1,3⦄,⦃2,4⦄⦄')
check(raw`\{5,10\}\in K/\{1,2\}`, '⦃5,10⦄∈K/⦃1,2⦄')
check(raw`\frac{D}{R}`, '((D)/(R))')
check(raw`\mathbb R/\mathbb Z`, 'ℝ/ℤ')

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('latexSetAlgebra.test.ts: ok')
