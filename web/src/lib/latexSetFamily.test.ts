// 式の族（文書 26 の SN10）: 区切りの左が方程式・不等式の集合の LaTeX が、計算エンジンの文（core/tests/set_family.rs の式）になる。
// 範囲つきの式 y = x² {0 < x ≤ 1}・区切りの無い波括弧は、族の文にならない。実行: npm test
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

// ---- 指示書の式 ----
check(raw`\left\{y=ax\mid a\in\left[1,2\right]\right\}`, '⦃y=ax∣a∈[1,2]⦄')
check(raw`\{y=x+c\mid\left|c\right|<1\}`, '⦃y=x+c∣abs(c)<1⦄')
check(raw`\{x^2+y^2=r^2\mid1\le r\le2\}`, '⦃x^(2)+y^(2)=r^(2)∣1<=r<=2⦄')
check(raw`\{(x-k)^2+y^2=1\mid k\in\{0,3\}\}`, '⦃(x-k)^(2)+y^(2)=1∣k∈⦃0,3⦄⦄')
check(raw`\{x\cos a+y\sin a=1\mid0\le a<2\pi\}`, '⦃x cos a+y sin a=1∣0<=a<2 pi⦄')
check(raw`\{y\ge ax\mid a\in\{0,1\}\}`, '⦃y>=ax∣a∈⦃0,1⦄⦄')
check(raw`\{y=a\mid a\in\emptyset\}`, '⦃y=a∣a∈∅⦄')
check(raw`\{z=c\mid0\le c\le1\}`, '⦃z=c∣0<=c<=1⦄')
check(raw`F=\{y=ax\mid a\in[1,2]\}`, 'F= ⦃y=ax∣a∈[1,2]⦄')

// ---- 区切りの書き方・文字 2 つ・≠ ----
check(raw`\{y=ax|a\in[1,2]\}`, '⦃y=ax∣a∈[1,2]⦄')
check(raw`\{y=ax:a\in[1,2]\}`, '⦃y=ax∣a∈[1,2]⦄')
check(raw`\{y=ax+b\mid a,b\in[0,1]\}`, '⦃y=ax+b∣a,b∈[0,1]⦄')
check(raw`\{y\ne c\mid c\in\{0\}\}`, '⦃y≠c∣c∈⦃0⦄⦄')

// ---- 族でないもの ----
check(raw`y=x^2\left\{0<x\le1\right\}`, 'y=x^(2), 0<x<=1')
check(raw`\{(x,y)\mid y=x\}`, '⦃(x,y)∣y=x⦄')

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('latexSetFamily: すべて成功')
