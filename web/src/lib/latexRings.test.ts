// 環・体・加群の書き方（文書 42 の ST8）が、計算エンジン（core/src/rings.rs。テストは core/tests/rings_*.rs）の読む文になること。
// 実行: npm test -- latexRings
import { latexToSetText, latexToText } from './latex.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (got !== want) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const bare = (text: string) => text.replace(/\s+/g, ' ').trim()
const R = String.raw

// 保存した行の文・新しく打った行の文（同じなら省く）
for (const [latex, saved, typed] of [
  [R`I\trianglelefteq R`, 'I⊴R'],
  [R`I\unlhd R`, 'I⊴R'],
  [R`\{I\mid I\trianglelefteq R\}`, '⦃I∣I⊴R⦄'],
  [R`\{0,4,8\}\trianglelefteq R`, '(0,4,8)⊴R', '⦃0,4,8⦄⊴R'],
  [R`I=(4)\text{ in }R`, 'I=(4) in R'],
  [R`(4)\cap(6)=(0)\ \text{in}\ R`, '(4)∩(6)=(0) in R'],
  [R`R/(4)\text{ は体}`, 'R/(4) は体'],
  [R`\mathbb F_2[t]/(t^2+t+1)`, '{vec_F}_2 @gauss(t) /(t^(2)+t+1)'],
  [R`\mathbb{F}_{2}\left[t\right]/\left\langle t^2+t+1\right\rangle`, '{vec_F}_2 @gauss(t) /(t^(2)+t+1)'],
  [R`\mathbb F_p[t]/\langle t^2+1\rangle`, '{vec_F}_(p) @gauss(t) /(t^(2)+1)'],
  [R`\{(x,y)\in\mathbb F_5^2\mid y^2=x^3+x+1\}`, '⦃(x,y)∣((x,y)∈{vec_F}_5^(2))∧(y^(2)=x^(3)+x+1)⦄'],
  [R`\operatorname{N}_{K/\mathbb Q}(3+\sqrt2)`, 'N_(K/ℚ)(3+ sqrt(2))'],
  [R`N_{K/\mathbb{Q}}(3+\sqrt2)`, 'N_(K/ℚ)(3+ sqrt(2))'],
  [R`|\mathbb Z^2/A\mathbb Z^2|`, 'abs(ℤ×ℤ/A(ℤ×ℤ))'],
  [R`V_{\mathbb F_7}(x^2-2)`, 'V_({vec_F}_7)(x^(2)-2)'],
] as const) {
  check(`保存した行 ${latex}`, bare(latexToText(latex)), saved)
  check(`打った行 ${latex}`, bare(latexToSetText(latex)), typed ?? saved)
}

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('latexRings: OK')
