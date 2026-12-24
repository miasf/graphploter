// 範囲を書かない ∀・∃ と、条件を下付きにした上限・最大（文書 33 の TI14・TI4）の LaTeX → 計算エンジンの文
import { latexToSetText } from './latex.ts'
import { isValueText } from './valueRow.ts'

let failures = 0
const plain = (s: string) => s.replace(/\s+/g, '')
function check(latex: string, want: string) {
  let got: string
  try {
    got = plain(latexToSetText(latex))
  } catch (e) {
    got = `誤り ${(e as Error).message}`
  }
  if (got !== plain(want)) {
    failures++
    console.error(`NG  ${latex}\n    結果: ${got}\n    期待: ${plain(want)}`)
  }
}

// 広い空き \quad だけで離した条件・並び: カンマ・丸括弧で書いた行と同じ（前は 1x>0 の掛け算につながり、だまって別の図になった）
for (const [spaced, listed] of [
  [String.raw`x^2+y^2=1\quad x>0`, String.raw`x^2+y^2=1\quad(x>0)`],
  [String.raw`y=x^2\quad 0\le x\le1`, String.raw`y=x^2,\ 0\le x\le1`],
  [String.raw`y=\sin x\qquad x\in[0,\pi]`, String.raw`y=\sin x,\ x\in[0,\pi]`],
  [String.raw`f(x)=x^2\quad x\ge0`, String.raw`f(x)=x^2\ (x\ge0)`],
  [String.raw`y=\sin x\quad 0\le x\le\pi\quad y\ge\frac12`, String.raw`y=\sin x,\ 0\le x\le\pi,\ y\ge\frac12`],
  [String.raw`y=\log x\quad(x>0)\quad y<1`, String.raw`y=\log x,\ x>0,\ y<1`],
  [String.raw`z=xy\quad x\in[0,1],\ y\in[0,1]`, String.raw`z=xy,\ x\in[0,1],\ y\in[0,1]`],
  [String.raw`x=1\quad y=2`, String.raw`x=1,\ y=2`],
  [String.raw`y'=y\quad y(0)=1`, String.raw`y'=y,\ y(0)=1`],
  [String.raw`y=x^2\text{ for }x>0`, String.raw`y=x^2,\ x>0`],
  [String.raw`y=x^2\quad\text{if }x>0`, String.raw`y=x^2,\ x>0`],
]) check(spaced, latexToSetText(listed))
// つなぐ言葉・記号のある空き、行の終わりの空き、式の途中の空きは、今までどおり
check(String.raw`a=b\quad\iff\quad c=d`, 'a=b⇔c=d')
check(String.raw`y=x^2\quad`, 'y=x^(2)')
check(String.raw`\int_0^1x\,dx\quad=\frac12`, '@int(x,0,1)(x)=((1)/(2))')
check(String.raw`y=2\quad x`, 'y=2x')
check(String.raw`\{x\mid x^2<2\quad\}`, '⦃x∣x^(2)<2⦄')

// 範囲の無い量化: 名前の並びの続きか、本文の始まりか
check(String.raw`\forall x,\ x^2\ge0`, '@forall(x) x^(2)>=0')
check(String.raw`\forall x\ \exists y,\ y>x`, '@forall(x) @exists(y) y>x')
check(String.raw`\forall x\,(x^2\ge0)`, '@forall(x) x^(2)>=0')
check(String.raw`\exists x: x^2=2`, '@exists(x) x^(2)=2')
check(String.raw`\forall x,y,\ x+y=y+x`, '@forall(x) @forall(y) x+y=y+x')
check(String.raw`\forall x,y,\ x<y\Rightarrow x^3<y^3`, '@forall(x) @forall(y) x<y⇒x^(3)<y^(3)')
check(String.raw`\{x\mid\exists y,\ (x-2)^2+y^2\le1\}`, '⦃x∣@exists(y) (x-2)^(2)+y^(2)<=1⦄')
check(String.raw`\nexists x: x^2=-1`, '¬@exists(x) x^(2)=-1')
check(String.raw`\forall n,\ n^2\ge n`, '@forall(n∈ℤ) n^(2)>=n')
// 本文の比べる相手に、並びの名前が出てくる: 前は x まで「ある x」に含めていた
check(String.raw`\{x\mid\exists y, x>y\}`, '⦃x∣@exists(y) x>y⦄')
// 範囲のある今までの形はそのまま
check(String.raw`\exists a,b\in[0,1],\ a+b=x`, '@exists(a,0,1) @exists(b,0,1) a+b=x')
check(String.raw`\forall x,y>0,\ xy>0`, '@forall(x∈(0,∞)) @forall(y∈(0,∞)) xy>0')
// 名前が 3 つ以上でも、全部が量化される（前は、並べた条件 y, z > 0 の略記と読んで z > 0 が本文に落ちていた）
check(String.raw`\forall x,y,z>0,\ xyz>0`, '@forall(x∈(0,∞)) @forall(y∈(0,∞)) @forall(z∈(0,∞)) xyz>0')
check(String.raw`\exists a,b,c\ge1,\ a+b=c`, '@exists(a∈[1,∞)) @exists(b∈[1,∞)) @exists(c∈[1,∞)) a+b=c')
check(String.raw`\forall\varepsilon>0\ \exists\delta>0,\ \delta<\varepsilon`, '@forall({varepsilon}∈(0,∞)) @exists({delta}∈(0,∞)) {delta}<{varepsilon}')

// 1 つの名前の範囲は、区間で書いたときと同じ形
check(String.raw`\max_{0\le t\le2}(3t-t^3)`, '@max(t,0,2) (3t-t^(3))')
check(String.raw`\max_{2\ge t\ge0}(3t-t^3)`, '@max(t,0,2) (3t-t^(3))')
check(String.raw`\sup_{0<t<1}t^2`, '@sup(t∈(0,1)) t^(2)')
check(String.raw`\inf_{t>0}\left(t+\frac1t\right)`, '@inf(t∈(0,∞)) (t+((1)/(t)))')
check(String.raw`\max_{1\le k\le3}k^2`, '@max(k∈ℤ∩[1,3]) k^(2)')
// ほかは、動く名前を並べる
check(String.raw`\sup_{\lVert v\rVert=1}\lVert Av\rVert`, '@sup(v; @norm(v)=1) @norm(Av)')
check(String.raw`\sup_{v\ne0}\frac{\lVert Av\rVert}{\lVert v\rVert}`, '@sup(v; v≠0) ((@norm(Av))/(@norm(v)))')
check(String.raw`\max_{x^2+y^2=1}xy`, '@max(x,y; x^(2)+y^(2)=1) xy')
check(String.raw`\max_{x^2+y^2=1,\ x\ge0}(x+y)`, '@max(x,y; x^(2)+y^(2)=1,x>=0) (x+y)')
check(String.raw`\max_{ax+by=1}xy`, '@max(x,y; ax+by=1) xy')
check(String.raw`\max_{v\in\mathbb R^2,\ \lVert v\rVert=1}\lVert Av\rVert`, '@max(v; v∈[-∞,∞]×[-∞,∞],@norm(v)=1) @norm(Av)')
// 今までの下付き
check(String.raw`\sup_{\preceq}S`, '@supof(S,≼)')
check(String.raw`\sup_{t\in[0,1]}t^2`, '@max(t,0,1) t^(2)')
check(String.raw`\max_{1\le k\le n}\Delta x_k`, '@mesh(x)')

// 点の側に書いたノルム（\right\| と \mid が続いても、区切りの || と読み違えない）
check(String.raw`\max\left\{\left\|Av\right\|\mid v\in\mathbb{R}^2,\left\|v\right\|=1\right\}`, 'max ⦃@norm(Av)∣v∈[-∞,∞]×[-∞,∞], @norm(v) =1⦄')
check(String.raw`\left\{\|v\|\mid v\in\mathbb{R}^2\right\}`, '⦃@norm(v)∣v∈[-∞,∞]×[-∞,∞]⦄')
check(String.raw`\left\{2\Vert v\Vert+\Vert u\Vert\,\middle\vert\,v\in\mathbb{R}^2\right\}`, '⦃2 @norm(v) + @norm(u)∣v∈[-∞,∞]×[-∞,∞]⦄')

// 値だけの行（座標 x・y は、条件の上で動く名前）
for (const [latex, want] of [
  [String.raw`\max_{x^2+y^2=1}xy`, true],
  [String.raw`\sup_{\lVert v\rVert=1}\lVert Av\rVert`, true],
  [String.raw`x+\max_{0\le t\le1}t`, false],
] as const) {
  if (isValueText(latexToSetText(latex)) !== want) {
    failures++
    console.error(`NG  値の行か ${latex}`)
  }
}

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('latexConditions: 全部通った')
