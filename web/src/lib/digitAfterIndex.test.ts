// 番号の直後の数（digitAfterIndex.ts）と、情報量の式の縦棒（views/informationRows.ts）の変換
import { latexToSetText, latexToText } from './latex.ts'

const R = String.raw
for (const [latex, want] of [
  [R`a_n=a_0 2^n`, 'a_(n)=a_0*2^(n)'],
  [R`a_n=a_02^n`, 'a_(n)=a_0*2^(n)'],
  [R`\lambda_{1}3`, '{lambda}_1*3'],
  [R`x_{12}`, 'x_12'],
  [R`x_12`, 'x_12'],
  [R`\log_2 8`, '@logbase(2) 8'],
  [R`y=\log_{10}6`, 'y= @logbase(10) 6'],
  [R`H(X|Y)\le H(X)`, 'H(X∣Y)<=H(X)'],
  [R`D_{\mathrm{KL}}(P\,\|\,Q)\ge0`, 'D(P∥Q)>=0'],
  [R`X\to Y\to Z`, 'X⟂Z∣Y'],
  [R`\|AB\|\le\|A\|\|B\|`, '@norm(AB) <= @norm(A) @norm(B)'],
  [R`f(x)\to1\ (x\to0)`, latexToText(R`f(x)\to1\quad(x\to0)`)],
  [R`p\uparrow q\equiv\neg(p\land q)`, 'p⊼q⇔¬(p∧q)'],
] as const) {
  const got = latexToSetText(latex).replace(/\s+/g, ' ').trim()
  if (got !== want.replace(/\s+/g, ' ').trim()) throw new Error(`${latex}: ${got} → ${want}`)
}
console.log('digitAfterIndex.test.ts: ok')
