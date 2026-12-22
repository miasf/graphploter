// 束縛の名前（文書 26 の SN3）: 集合・⋃・∃ の LaTeX が、計算エンジンの文（core/tests/set_bound_names.rs の式）になる。
// 括弧の無い引数 \cos k\pi をどこまで読むかは計算エンジンが決めるので、ここでは掛け算・括弧を足さずにそのまま渡ることを見る。実行: npm test
import { latexToText } from './latex.ts'

let failures = 0
function check(latex: string, want: string) {
  let got: string
  try {
    got = latexToText(latex).replace(/\s+/g, ' ').trim()
  } catch (e) {
    got = `誤り: ${e instanceof Error ? e.message : String(e)}`
  }
  if (got !== want) {
    failures++
    console.log(`NG  ${latex}\n    結果: ${got}\n    期待: ${want}`)
  }
}
const raw = String.raw

// ---- 指示書の表 ----
check(raw`\{(\cos bk,\sin bk)\mid k\in\{0,1,2\}\}`, '⦃( cos bk, sin bk)∣k∈⦃0,1,2⦄⦄')
check(raw`\{(\cos k\pi,k)\mid k\in\{0,1,2,3\}\}`, '⦃( cos k pi ,k)∣k∈⦃0,1,2,3⦄⦄')
check(raw`\{(\sin\frac{k\pi}2,k)\mid k\in\{0,1,2,3\}\}`, '⦃( sin ((k pi)/(2)),k)∣k∈⦃0,1,2,3⦄⦄')
check(raw`\{(i,i^2)\mid i\in\{1,2,3\}\}`, '⦃(i,i^(2))∣i∈⦃1,2,3⦄⦄')
check(raw`\{x\mid\exists y\in[0,2],\ x=y^2-1\}`, '⦃x∣@exists(y,0,2) x=y^(2)-1⦄')
check(raw`\{(s,s^2)\mid s\in[-1,1]\}`, '⦃(s,s^(2))∣s∈[-1,1]⦄')
check(raw`\{(p,q)\mid p\ge0,\ q\ge0,\ p+2q\le2\}`, '⦃(p,q)∣p>=0, q>=0, p+2q<=2⦄')
check(raw`\{(s,t)\mid s\ge0,\ t\ge0,\ s+t\le2\}`, '⦃(s,t)∣s>=0, t>=0, s+t<=2⦄')
check(raw`R\circ R\circ R`, 'R∘R∘R')
check(raw`\bigcup_{n=1}^{3}\{(n,k)\mid k\in\{0,1\}\}`, '@bigcup(n; 1<=n<=3) ⦃(n,k)∣k∈⦃0,1⦄⦄')
check(raw`\bigcup_{n=1}^{3}\{k/n\mid0\le k\le n,\ k\in\mathbb Z\}`, '@bigcup(n; 1<=n<=3) ⦃k/n∣0<=k<=n, k∈ℤ⦄')

// ---- 続く π と分母 ----
check(raw`\{\cos k\pi/3\mid k\in\{0,1\}\}`, '⦃ cos k pi /3∣k∈⦃0,1⦄⦄')
check(raw`\{\cos 2\pi k/5\mid k\in\{0,1\}\}`, '⦃ cos 2 pi k/5∣k∈⦃0,1⦄⦄')
check(raw`\{(a,1)\mid\lvert a\rvert\le1\}`, '⦃(a,1)∣abs(a)<=1⦄')

// ---- 変えないもの ----
check(raw`y=\sin ax`, 'y= sin ax')
check(raw`\sin x\cos y`, 'sin x cos y')
check(raw`\sum_{n=1}^{5}\sin nx`, '@sum(n,1,5) sin nx')
check(raw`\{(x,ax)\mid x\in[0,1]\}`, '⦃(x,ax)∣x∈[0,1]⦄')
check(raw`\{(a,y)\mid0\le y\le1\}`, '⦃(a,y)∣0<=y<=1⦄')

if (failures) {
  console.log(`latexSetNames: ${failures} 個 NG`)
  process.exit(1)
}
console.log('latexSetNames: 全部 OK')
