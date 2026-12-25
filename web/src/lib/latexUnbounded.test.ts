// 無限の側の書き方（文書 42 の ST9）: 入力欄の LaTeX を、計算エンジンの文に
import { latexToSetText, latexToText } from './latex.ts'

const wrong: string[] = []
let cases = 0
const set = (latex: string, want: string) => {
  cases++
  const got = latexToSetText(latex).trim()
  if (got !== want) wrong.push(`${latex}\n    ${got}\n    は ${want} のはず`)
}

// ⋂・⋃ の相手・中身の 1 つだけの波括弧は、1 要素の集合（文書 42 の D2）
set(String.raw`\bigcap_{n=1}^{\infty}U_n=\{0\}`, '@bigcap(n; 1<=n<=∞) U_(n)=⦃0⦄')
set(String.raw`\bigcap_{k=1}^{\infty}F_k\ne\{a\}`, '@bigcap(k; 1<=k<=∞) F_(k)≠⦃a⦄')
set(String.raw`\{2\}=\bigcup_{n=1}^{\infty}U_n`, '⦃2⦄=@bigcup(n; 1<=n<=∞) U_(n)')
set(String.raw`\bigcup_{n=1}^{3}\{n\}=\{1,2,3\}`, '@bigcup(n; 1<=n<=3) ⦃n⦄=⦃1,2,3⦄')
// 数の式の相手は、小数部分のまま
set(String.raw`\{x\}=0.5`, '@fracpart(x) =0.5')
set(String.raw`\{a\}=\{b\}`, '@fracpart(a) = @fracpart(b)')
// 保存した行の文は変えない
cases++
if (!latexToText(String.raw`\bigcup_{n=1}^{3}\{n\}`).includes('@fracpart(n)')) wrong.push('保存した行の波括弧の読みが変わった')

if (wrong.length) throw new Error(`${wrong.length} 個が違う:\n${wrong.join('\n')}`)
console.log(`無限の側の書き方 ${cases} 個を確かめた`)
