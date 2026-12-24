// 集合の個数・等しさ・所属の行の読み（文書 33 の「集合の個数と等しさの直し」）。計算エンジンの側は core/tests/set_counts.rs。実行: npm test
import { latexToSetText, latexToText } from './latex.ts'

let failures = 0
function check(read: (s: string) => string, latex: string, want: string) {
  let got: string
  try {
    got = read(latex).replace(/\s+/g, ' ').trim()
  } catch (e) {
    got = `誤り: ${e instanceof Error ? e.message : String(e)}`
  }
  if (got !== want) {
    failures++
    console.log(`NG  ${latex}\n    結果: ${got}\n    期待: ${want}`)
  }
}
const raw = String.raw
const typed = (latex: string, want: string) => check(latexToSetText, latex, want)
const saved = (latex: string, want: string) => check(latexToText, latex, want)
const both = (latex: string, want: string) => {
  typed(latex, want)
  saved(latex, want)
}

// ---- \lvert はいつも開き、\rvert はいつも閉じ（集合の記号の後ろでも） ----
both(raw`\lvert\mathbb Z\cap[2,9]\rvert`, 'abs(ℤ∩[2,9])')
both(raw`\lvert\{k\in D\mid k>1\}\rvert`, 'abs( ⦃k∣(k∈D)∧(k>1)⦄ )')
both(raw`|\mathbb Z\cap[2,9]|`, 'abs(ℤ∩[2,9])')
both(raw`\lvert A\cap\mathbb Z\rvert+1`, 'abs(A∩ℤ)+1')
both(raw`\lvert x\rvert\lvert y\rvert`, 'abs(x) abs(y)')
both(raw`|x||y|`, 'abs(x) abs(y)')
both(raw`\lvert\lvert x\rvert-1\rvert`, 'abs( abs(x)-1)')

// ---- 開いた端を外向きの角括弧で ----
both(raw`1\in[0,1[`, '1∈[0,1)')
both(raw`0\in]0,1]`, '0∈(0,1]')
both(raw`x\in]a,b[`, 'x∈(a,b)')
both(raw`1\in\left]0,1\right[`, '1∈(0,1)')
both(raw`1\in\left[0,1\right[`, '1∈[0,1)')
both(raw`1\in\left\rbrack0,1\right\rbrack`, '1∈(0,1]')
both(raw`1\in\bigl]0,1\bigr]`, '1∈(0,1]')
both(raw`1\in\mathopen{]}0,1\mathclose{[}`, '1∈(0,1)')
both(raw`]0,1[\cup]2,3]`, '(0,1)∪(2,3]')
typed(raw`[0,1[\cup]2,3]`, '[0,1)∪(2,3]')
both(raw`x\in[0,1[\land x>\frac12`, 'x∈[0,1)∧x>((1)/(2))')
// 点 (0,1) と読まれない形に
both(raw`]0,1[`, '⦃x∣x∈(0,1)⦄')
both(raw`A=]0,1[`, 'A= ⦃x∣x∈(0,1)⦄')
both(raw`\lambda(]0,1[)`, '{lambda} (⦃x∣x∈(0,1)⦄)')
// ふつうの角括弧は変わらない
both(raw`[0,1]\cup[2,3]`, '[0,1]∪[2,3]')
both(raw`[[1,2],[3,4]]`, '[[1,2],[3,4]]')
both(raw`[1,2,3]`, '[1,2,3]')

// ---- 集合どうしの ≠ ----
typed(raw`\{1\}\ne\{2\}`, '⦃1⦄≠⦃2⦄')
typed(raw`\{1\}\neq\left\{1,2\right\}`, '⦃1⦄≠⦃1,2⦄')
typed(raw`[0,1]\ne\{0\}`, '[0,1]≠⦃0⦄')
typed(raw`\{1\}=\{1+10^{-20}\}`, '⦃1⦄=⦃1+10^(-20)⦄')
typed(raw`\{2.5\}=0.5`, '@fracpart(2.5) =0.5')
typed(raw`\{x\}\ne0.5`, '@fracpart(x) ≠0.5')
saved(raw`\{1\}\ne\{2\}`, '@fracpart(1) ≠ @fracpart(2)')

// ---- 2 つ目からの引数の波括弧 ----
typed(raw`I(\{1,2\},\{2,3\})`, 'I(⦃1,2⦄,⦃2,3⦄)')
typed(raw`S(\{1,2\},\{2,3\},\{4\})`, 'S(⦃1,2⦄,⦃2,3⦄,⦃4⦄)')
typed(raw`M(\{3\})`, 'M(⦃3⦄)')
typed(raw`P_1(\{1,2\},\{3,4\})`, 'P_1(⦃1,2⦄,⦃3,4⦄)')
typed(raw`\max\{a,b\}`, 'max (a,b)')
typed(raw`M(\{x\})`, 'M( @fracpart(x) )')

if (failures > 0) {
  console.log(`\n${failures} 件失敗`)
  throw new Error('失敗')
}
console.log('latexSetCounts: すべて成功')
