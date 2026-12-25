// 文書 42 の ST3・ST2: 写像の宣言・写像の集まり・添字の付いた族の書き方を、計算エンジンの文に。
// 答え（真偽・個数）は core/tests/mappings.rs と core/tests/index_families.rs
import { LatexError, latexToSetText, latexToText } from './latex.ts'

const R = String.raw

function check(latex: string, fresh: string, saved = fresh) {
  for (const [f, want, name] of [[latexToSetText, fresh, '新しく打った行'], [latexToText, saved, '保存した行']] as const) {
    let got: string
    try {
      got = f(latex).replace(/\s+/g, ' ').trim()
    } catch (e) {
      if (!(e instanceof LatexError)) throw e
      got = `誤り: ${e.message}`
    }
    if (got !== want) throw Error(`${name} ${latex}\n  ${got}\n→ ${want}`)
  }
}

// 宣言だけの行。両側は集合の文（波括弧は、保存した行でも集合）
check(R`f\colon X\to Y`, 'f:X→Y')
check(R`f:\left[0,1\right]\to\mathbb{R}`, 'f:[0,1]→ℝ')
check(R`g\colon\left\{1,2\right\}\rightarrow\left(0,\infty\right)`, 'g:⦃1,2⦄→(0,∞)')
check(R`f:\mathbb{R}\to\left[0,\infty\right)`, 'f:ℝ→[0,∞)')
check(R`f:X\to Y\cup\left\{5\right\}`, 'f:X→Y∪⦃5⦄')
// 同じ行に決まりを続けた形は、矢印の写像と同じ
check(R`f:\left[0,1\right]\to\mathbb{R},\ f\left(x\right)=x^2`, '@arrow f=⦃(x,y)∣((x,y)∈[0,1]×ℝ)∧(y=x^(2))⦄', '@arrow f= ⦃(x,y)∣((x,y)∈[0,1]×ℝ)∧(y=x^(2))⦄')
// 空間の間の写像は、今までの読み
check(R`T\colon\mathbb R^3\to\mathbb R^2,\ T(x,y,z)=(x+y,y-z)`, '@spacemap(T;ℝ^(3);ℝ^(2);x,y,z;(x+y,y-z))')
// 前からある読み: ℝ のべきの宣言・x ↦ 式 の続く写像
check(R`f:\mathbb{R}\to\mathbb{R}`, '@mapdecl(f;1;1)')

// 写像の集まり
check(R`\left\{f\mid f\colon X\to Y\right\}`, '⦃f∣(f:X→Y)⦄')
check(R`\#\left\{f\mid f:X\to Y\right\}`, '{count} (⦃f∣(f:X→Y)⦄)')
check(R`\left\{f\colon X\to Y\mid f\left(1\right)=0\right\}`, '⦃f∣(f:X→Y)∧(f(1)=0)⦄')
check(R`\left\{g\mid g:\left\{1,2\right\}\to Y,\ g\left(1\right)\ne g\left(2\right)\right\}`, '⦃g∣(g:⦃1,2⦄→Y)∧(g(1)≠g(2))⦄')
check(R`\left\{f\mid f:X\to Y,\ \forall y\in Y,\ \exists x\in X,\ f\left(x\right)=y\right\}`, '⦃f∣(f:X→Y)∧(@forall(y∈Y) @exists(x∈X) f(x)=y)⦄')
check(R`Y^{X}`, 'Y^(X)')
// ほかの集合の、コロンの区切りは今までどおり
check(R`\left\{x:x>1\right\}`, '⦃x∣x>1⦄')
check(R`\left\{x\in X:x>1\right\}`, '⦃x∣(x∈X)∧(x>1)⦄')

// 下を省いた上極限・下極限は、中身の添字で n → ∞
check(R`\limsup A_n`, '@limsup(n,∞) A_(n)')
check(R`\liminf A_{k}`, '@liminf(k,∞) A_(k)')
check(R`\varlimsup A_n`, '@limsup(n,∞) A_(n)')
check(R`\overline{\lim}A_m`, '@limsup(m,∞) A_(m)')
check(R`\underline{\lim}A_n`, '@liminf(n,∞) A_(n)')
check(R`\limsup_{n\to\infty}A_n`, '@limsup(n,∞) A_(n)')
// 添字の文字が無ければ、今までどおり断る
check(R`\limsup A`, '誤り: lim の下に x → a の形で変数と近づく先を書いてください')
check(R`\limsup A_2`, '誤り: lim の下に x → a の形で変数と近づく先を書いてください')
