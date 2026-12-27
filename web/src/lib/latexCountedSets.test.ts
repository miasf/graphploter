// 数え上げ・上限・集合の族の行の読み。計算エンジンの側は core/tests/counted_sets.rs。実行: npm test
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

// ---- 集合の族の名前 \mathcal O の後ろの括弧は、量化の中身（𝒫(A) の括弧は引数） ----
both(raw`\forall U,V\in\mathcal O\ (U\cup V\in\mathcal O)`, '@forall(U∈{cal_O}) @forall(V∈{cal_O}) U∪V∈ {cal_O}')
both(raw`\forall U\in\mathcal{F}\left(U\subseteq X\right)`, '@forall(U∈{cal_F}) U⊆X')
both(raw`\exists U\in\mathcal F\ \forall V\in\mathcal F\ (U\subseteq V)`, '@exists(U∈{cal_F}) @forall(V∈{cal_F}) U⊆V')
both(raw`\forall X\in\mathcal P(A)\left(c(X)\subseteq A\right)`, '@forall(X∈{cal_P} (A)) c(X)⊆A')

// ---- ⋃ の中身の並びは、保存した行でも集合（組 (i, i+2) でない） ----
both(raw`\left\lvert\bigcup_{i=1}^4\{i,i+2\}\right\rvert`, 'abs( @bigcup(i; 1<=i<=4) ⦃i,i+2⦄)')

// ---- 2 つの文字を動かす上限は、等式の片側でも ----
both(raw`\operatorname{diam}(A)=\sup_{p,q\in A}\lvert p-q\rvert`, '{diam} (A)= @supof(⦃abs(p-q)∣p,q∈A⦄)')
both(raw`\sup_{p,q\in A}\lVert p-q\rVert=2`, '@supof(⦃@norm(p-q)∣p,q∈A⦄) =2')

typed(raw`\operatorname{diam}(\{1,4,9\})=8`, '{diam} (⦃1,4,9⦄)=8')

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('latexCountedSets: すべて成功')
