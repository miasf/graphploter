// 文書 33（docs/plan-textbook-input.md）の TI10: 教科書の定義だけで書いた行の「LaTeX → 計算エンジンの文」。
// 意味（値・図）は core/tests/textbook_input.rs が、ここの文字列で確かめる。
// 実行: node --experimental-strip-types --no-warnings web/src/lib/latexTextbook.test.ts
import { latexToText } from './latex.ts'

let failures = 0
function check(latex: string, want: string) {
  let got: string
  try {
    got = latexToText(latex)
  } catch (e) {
    got = `誤り: ${(e as Error).message}`
  }
  if (got !== want) {
    failures++
    console.log(`NG  ${latex}\n    結果: ${got}\n    期待: ${want}`)
  }
}

// 範囲を外の添字に任せた積と、下の段に条件を足した和・積
check(String.raw`\sum_{i=1}^{3}Y_i\prod_{j\ne i}(X_i-X_j)`, '@sum(i,1,3) Y_(i) @prodset(j; j≠i) (X_(i)-X_(j))')
check(String.raw`\prod_{\substack{j=1\\j\ne i}}^{3}(X_i-X_j)`, '@prodset(j; 1<=j<=3,j≠i) (X_(i)-X_(j))')
check(String.raw`\sum_{\substack{k=1\\k\ne3}}^{5}k^2`, '@sumset(k; 1<=k<=5,k≠3) k^(2)')
check(String.raw`\sum_{\substack{k=1\\k\ne3}}^{\infty}k^{-2}`, '@sumset(k; 1<=k,k≠3) k^(-2)')
check(String.raw`\sum_{k=1}^{5}k^2`, '@sum(k,1,5) k^(2)')
// 組の成分を動かす最小・最大
check(String.raw`\min_{(a,b)\in\mathbb R^2}E(a,b)`, '@min(a,b; (a,b)∈[-∞,∞]×[-∞,∞]) E(a,b)')
check(String.raw`\max_{\left(a,b\right)\in D}(a+b)`, '@max(a,b; (a,b)∈D) (a+b)')
// 転置の書体（文書 33 の TS6）。\mathsf は、前は {sf_T} 乗と読んで誤り
for (const t of [String.raw`\top`, String.raw`\mathsf T`, String.raw`\mathsf{T}`, String.raw`\mathrm T`, String.raw`\intercal`, 'T']) check(`A^{${t}}A`, 'A^(T)A')
check(String.raw`x^{\mathsf{S}}`, 'x^( {sf_S} )')

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('latexTextbook: ok')
