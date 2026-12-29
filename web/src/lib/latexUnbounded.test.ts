// 無限の側の書き方（文書 42 の ST9）: 入力欄の LaTeX を、計算エンジンの文に
import { latexToSetText, latexToText } from './latex.ts'
import { viewDefinitionName } from './views/viewNames.ts'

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
// p 進の絶対値と付値。閉じた絶対値の下付きだけ（前は誤り）
set(String.raw`|12|_2=\frac14`, '@padicabs(2,12) =((1)/(4))')
set(String.raw`\left|x+y\right|_p\le\max(\left|x\right|_p,\left|y\right|_p)`, '@padicabs(p,x+y) <= max ( @padicabs(p,x) , @padicabs(p,y) )')
set(String.raw`\lvert x-3\rvert_{5}`, '@padicabs(5,x-3)')
set(String.raw`|x|_\infty`, '@padicabs(∞,x)')
set(String.raw`|x|^2`, 'abs(x)^(2)')
set(String.raw`\|x\|_2`, '@lpnorm(x,2)')
set('v_2(12)=2', 'v_2(12)=2')
set(String.raw`v_3(xy)=v_3(x)+v_3(y)`, 'v_3(xy)=v_3(x)+v_3(y)')
set(String.raw`v_2(0)=\infty`, 'v_2(0)=∞')
// 引数を黙って落とさない: v_2(t) の行があればその値、無ければ割れる回数として、計算エンジンが判定する
set('v_2(0)=5', 'v_2(0)=5')
set(String.raw`v_1(t)=\cos t`, 'v_1(t)= cos t')
set(String.raw`\sum_{n=0}^{\infty}2^n=-1\ \text{in}\ \mathbb Q_2`, '@padicin(2) @sum(n,0,∞) 2^(n)=-1')
set(String.raw`\sum_{n=0}^{\infty}2^n=-1\quad(\mathbb Q_{2})`, '@padicin(2) @sum(n,0,∞) 2^(n)=-1')
// 可算個の直積・数列
set(String.raw`\prod_{n=1}^{\infty}[0,1]`, '@prodsets(n;1) [0,1]')
set(String.raw`\prod_{n=1}^{\infty}\{0,1\}`, '@prodsets(n;1) ⦃0,1⦄')
set(String.raw`\left(\frac1n\right)_{n\in\mathbb N}\in[0,1]^{\mathbb N}`, '(((1)/(n)))∈[0,1]^(ℕ)')
set(String.raw`(x)_{n\in\mathbb N}`, '@seqof(n) (x)')
set(String.raw`f(x)=(x,x,\dots)`, 'f(x)= @seqof(n) (x)')
set(String.raw`f^{-1}(\prod_{n=1}^{\infty}(-1,1))=\{0\}`, 'f^(-1)( @prod(n,1,∞) (-1,1))=⦃0⦄')
// 逆極限・p 進の整数・写像の存在
set(String.raw`\varprojlim_{n}\mathbb Z/2^n\mathbb Z`, '@invlim(n) ℤ/2^(n)ℤ')
set(String.raw`\left(1,3,3,\dots\right)\in\varprojlim\mathbb{Z}/2^{n}\mathbb{Z}`, '(1,3,3,…)∈ @invlim(n) ℤ/2^(n)ℤ')
set(String.raw`\varprojlim X_n`, '@invlim(n) X_(n)')
set(String.raw`\varprojlim_{k}[0,\frac1k]`, '@invlim(k) [0,((1)/(k))]')
set(String.raw`\varprojlim_{n\in\mathbb N}X_{n}`, '@invlim(n) X_(n)')
set(String.raw`(0,0,0,\dots)\in\varprojlim_{n}X_n`, '(0,0,0,…)∈ @invlim(n) X_(n)')
set(String.raw`\mathbb Z_2`, '@adic(ℤ,2)')
set(String.raw`\mathbb Z/2\mathbb Z`, 'ℤ/2ℤ')
set(String.raw`\exists f:\mathbb N\to\mathbb Q\ \text{全単射}`, '@mapexists(bijective;ℕ;ℚ)')
set(String.raw`\exists f\colon\mathbb N\hookrightarrow\mathbb R`, '@mapexists(injective;ℕ;ℝ)')
set(String.raw`\exists f:\mathbb N\xrightarrow{\sim}\mathbb Q`, '@mapexists(bijective;ℕ;ℚ)')
// 前から読める行
set(String.raw`f|_{[0,1]}`, '@restrict(f,[0,1])')
set(String.raw`\prod_{n=1}^{\infty}(1+\frac1{n^2})`, '@prod(n,1,∞) (1+((1)/(n^(2))))')
// 隠した定義の行も、使う行へ渡す名前
cases++
if (viewDefinitionName(latexToText(String.raw`K=\bigcap_{n=0}^{\infty}C_n`)) !== 'K') wrong.push('K=⋂C_n の名前')
// 保存した行の文は変えない
cases++
if (!latexToText(String.raw`\bigcup_{n=1}^{3}\{n\}`).includes('@fracpart(n)')) wrong.push('保存した行の波括弧の読みが変わった')

// 書き並べた波括弧が、開いた区間 (0,1) にならない
const saved: [string, string][] = [
  [String.raw`\{0,1\}^{\mathbb N}`, '⦃0,1⦄^(ℕ)'],
  [String.raw`\prod_{n=1}^{\infty}\{0,1\}`, '@prodsets(n;1) ⦃0,1⦄'],
  [String.raw`\{0,1\}\text{ はコンパクト}`, '⦃0,1⦄ はコンパクト'],
  [String.raw`\prod_{n=1}^{\infty}(0,1)`, '@prod(n,1,∞) (0,1)'],
  // 番号の範囲だけを添えた数列
  [String.raw`\{a_n\}_{n\ge1}=\{2n+1\}`, '@fracpart(a_(n))=(2n+1)'],
  [String.raw`(a_n)_{n\geq0}`, '(a_(n))'],
  [String.raw`\{a_n\}_{n=1,2,\ldots}`, '@fracpart(a_(n))'],
]
for (const [latex, text] of saved) {
  cases++
  if (latexToText(latex).trim() !== text) wrong.push(`${latex} → ${latexToText(latex)}（${text}）`)
}

if (wrong.length) throw new Error(`${wrong.length} 個が違う:\n${wrong.join('\n')}`)
console.log(`無限の側の書き方 ${cases} 個を確かめた`)
