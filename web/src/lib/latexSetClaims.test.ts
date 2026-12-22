// 集合どうしの等式・包含の行（文書 26 の SN12）: 新しい行の LaTeX が、計算エンジンの主張の文（core/tests/set_claims.rs の式）になる。
// 左辺が名前だけの行は定義のまま、小数部分の等式 \{a\}=0.5 と、保存した行の文は変わらない。実行: npm test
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

// ---- 集合 = 集合 ----
typed(raw`\left\{t^2\mid t\in\left[-1,1\right]\right\}=\left[0,1\right]`, '⦃t^(2)∣t∈[-1,1]⦄=[0,1]')
typed(raw`\{x\mid x^2<4\}=(-2,2)`, '⦃x∣x^(2)<4⦄=(-2,2)')
typed(raw`(-2,2)=[-2,2]`, '(-2,2)=[-2,2]')
typed(raw`\{0\}\cup(0,1)=[0,1)`, '⦃0⦄∪(0,1)=[0,1)')
typed(raw`\{x\in\mathbb Z\mid x^2\le2\}=\{-1,0,1\}`, '⦃x∣(x∈ℤ)∧(x^(2)<=2)⦄=⦃-1,0,1⦄')
typed(raw`\{0\}=[0,0]`, '⦃0⦄=[0,0]')
typed(raw`[0,1]=\{a\}`, '[0,1]=⦃a⦄')
typed(raw`\{\frac12\}=[0,1]`, '⦃((1)/(2))⦄=[0,1]')
typed(raw`[0,1]=\{\frac12\}`, '[0,1]=⦃((1)/(2))⦄')
typed(raw`[0,1]=\{a+1\}`, '[0,1]=⦃a+1⦄')
typed(raw`\emptyset=\{0\}`, '∅=⦃0⦄')
typed(raw`\{0\}=\{1\}`, '⦃0⦄=⦃1⦄')
typed(raw`\{0,1\}^2=\{(0,0),(0,1),(1,0),(1,1)\}`, '⦃0,1⦄×⦃0,1⦄=⦃(0,0),(0,1),(1,0),(1,1)⦄')
typed(raw`\mathbb{Z}\subseteq\{2k\mid k\in\mathbb{Z}\}`, 'ℤ⊆ ⦃2k∣k∈ℤ⦄')

// ---- 定義の行は今のまま ----
typed(raw`A=\{1,2\}`, 'A=(⦃1,2⦄)')
typed(raw`A=[0,1)`, 'A=⦃x∣x∈([0,1))⦄')
typed(raw`A=\{x\mid x^2<4\}`, latexToText(raw`A=\{x\mid x^2<4\}`))

// ---- 集合でない等式は今のまま（小数部分・ベクトル・曲線）----
for (const latex of [raw`\{a\}=0.5`, raw`\{x\}=0.5`, raw`\{a\}=\{b\}`, raw`y=\{x\}`, raw`(x,y)=(1,2)`, raw`x^2+y^2=1`, raw`f(x)=\{x\}`]) {
  typed(latex, latexToText(latex).replace(/\s+/g, ' ').trim())
}

// ---- 保存した行の文は変えない ----
saved(raw`\{1,2\}=\{2,1\}`, '(1,2)=(2,1)')
saved(raw`[0,1]=\{0\}`, '[0,1]= @fracpart(0)')

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('latexSetClaims: すべて成功')
