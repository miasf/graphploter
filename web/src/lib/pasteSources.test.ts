// ほかの道具・教科書から貼り付けた LaTeX と Unicode の式（担当 kb1）: 貼った文が、ふつうに書いた式と同じ文になるか。
// 組は [貼った文, ふつうの書き方]。DIFFERENT は、似ているが違う意味のもの（同じになってはいけない）。実行: npm test
import { latexToSetText, latexToText } from './latex.ts'
import { clipboardLatex } from './latexPaste.ts'

const raw = String.raw
/** 欄に入る LaTeX（貼り付けの道。MathLive に任せる文は、そのまま） */
const pasted = (s: string) => clipboardLatex(null, s) ?? s
const bare = (s: string) => s.replace(/\s+/g, '')
const read = (f: (latex: string) => string, latex: string) => {
  try {
    return bare(f(latex))
  } catch (e) {
    return `!${e instanceof Error ? e.message : e}`
  }
}

export const PASTED: readonly (readonly [string, string])[] = [
  // ---- 大きさ・飾り・空き ----
  [raw`y=\dfrac{1}{x^2+1}`, raw`y=\frac{1}{x^2+1}`],
  [raw`y=\tfrac12 x+\tfrac13`, raw`y=\frac{1}{2}x+\frac{1}{3}`],
  [raw`y = \displaystyle\frac{x}{1+|x|}`, raw`y=\frac{x}{1+\left|x\right|}`],
  [raw`y = x\,\sin\,x`, raw`y=x\sin x`],
  [raw`y=\,x^2\;+\:3\!x`, raw`y=x^2+3x`],
  [raw`y=x~+~1`, raw`y=x+1`],
  [raw`y=\bigl(x+1\bigr)^2`, raw`y=\left(x+1\right)^2`],
  [raw`y=\Bigg(\frac{x}{2}\Bigg)^{3}`, raw`y=\left(\frac{x}{2}\right)^3`],
  [raw`y=\big|x-1\big|`, raw`y=\left|x-1\right|`],
  [raw`y=\textcolor{red}{x^2}+1`, raw`y=x^2+1`],
  [raw`\boldsymbol{y}=x^2`, raw`\mathbf{y}=x^2`],
  [raw`y=\mathop{\rm sin} x`, raw`y=\sin x`],
  [raw`y=\mathrm{sin}(x)`, raw`y=\sin\left(x\right)`],
  [raw`y=\text{sin}(x)`, raw`y=\sin\left(x\right)`],
  [raw`y=\operatorname*{sinc}(x)`, raw`y=\operatorname{sinc}\left(x\right)`],
  [raw`y=\operatorname{\sin}(x)`, raw`y=\sin\left(x\right)`],
  [raw`y=\mathit{x}^2`, raw`y=x^2`],
  [raw`y=\mathnormal{x}+1`, raw`y=x+1`],
  [raw`y=\phantom{-}x^2`, raw`y=x^2`],
  [raw`y=x^2\quad`, raw`y=x^2`],
  [raw`y=x^2.`, raw`y=x^2`],
  [raw`y=x^2,`, raw`y=x^2`],
  [raw`y=e^{-x^2}\hspace{1em}`, raw`y=e^{-x^2}`],
  [raw`y=\hspace*{2mm}x+1\hfill`, raw`y=x+1`],
  [raw`y=\mathord{x}+1`, raw`y=x+1`],
  [raw`y=\ensuremath{x^2}`, raw`y=x^2`],
  [raw`y=\textstyle\sum_{k=1}^{3}kx`, raw`y=\sum_{k=1}^{3}kx`],
  [raw`y=\sum\nolimits_{k=1}^{3}kx`, raw`y=\sum_{k=1}^{3}kx`],
  [raw`y=\sum\limits_{k=1}^{3}kx`, raw`y=\sum_{k=1}^{3}kx`],
  // ---- 囲み ----
  [raw`$y=x^2$`, raw`y=x^2`],
  [raw`$$y=\sin x$$`, raw`y=\sin x`],
  [raw`\(y=\cos x\)`, raw`y=\cos x`],
  [raw`\[ y=\tan x \]`, raw`y=\tan x`],
  ['$$\ny = x^2\n$$', raw`y=x^2`],
  ['\\[\n\\begin{aligned}\ny &= x^2\n\\end{aligned}\n\\]', raw`y=x^2`],
  [raw`\begin{equation}y=x^3\end{equation}`, raw`y=x^3`],
  [raw`\begin{equation*}y=x^3\end{equation*}`, raw`y=x^3`],
  ['\\begin{equation}\\label{eq:a}\n  y = \\sqrt{x}\n\\end{equation}', raw`y=\sqrt{x}`],
  [raw`\begin{equation}y=x^3\tag{3.1}\end{equation}`, raw`y=x^3`],
  [raw`\begin{align}y&=x^2\end{align}`, raw`y=x^2`],
  [raw`\begin{align*}y&=x^2\\\end{align*}`, raw`y=x^2`],
  [raw`\begin{gather}y=x^2\end{gather}`, raw`y=x^2`],
  [raw`\begin{multline}y=x^2\\+3x\end{multline}`, raw`y=x^2+3x`],
  [raw`\begin{split}y&=x^2+1\end{split}`, raw`y=x^2+1`],
  [raw`y=x^2 \tag{1}`, raw`y=x^2`],
  [raw`y=x^2 \tag*{(a)}`, raw`y=x^2`],
  [raw`y=x^2 \label{eq:para} \nonumber`, raw`y=x^2`],
  [raw`y=x^2 \qquad (1)`, raw`y=x^2`],
  ['y = \\sqrt{x} % 根号', raw`y=\sqrt{x}`],
  ['y = x^2\n    + 2x\n    - 1', raw`y=x^2+2x-1`],
  // ---- 括弧 ----
  [raw`y=\left.\frac{d}{dx}x^2\right|_{x=x}`, raw`y=\left.\frac{d}{dx}x^2\right|_{x=x}`],
  [raw`\left.\frac{d}{dx}x^3\right|_{x=2}`, raw`\left.\frac{d}{dx}x^3\right\vert_{x=2}`],
  [raw`\left.\frac{x^3}{3}\right|_0^1`, raw`\left[\frac{x^3}{3}\right]_{0}^{1}`],
  [raw`\frac{d}{dx}x^3\Big|_{x=2}`, raw`\left.\frac{d}{dx}x^3\right|_{x=2}`],
  [raw`y=\lvert x\rvert`, raw`y=\left|x\right|`],
  [raw`y=\left\lvert x\right\rvert`, raw`y=\left|x\right|`],
  [raw`y=\mid x\mid`, raw`y=\left|x\right|`],
  [raw`\left\| (3,4) \right\|`, raw`\left\Vert\left(3,4\right)\right\Vert`],
  [raw`\|(3,4)\|`, raw`\left\Vert\left(3,4\right)\right\Vert`],
  [raw`y=\lfloor x \rfloor`, raw`y=\left\lfloor x\right\rfloor`],
  [raw`y=\left\lbrace\begin{array}{ll} x & x>0\\ 0 & x\le 0\end{array}\right.`, raw`y=\begin{cases}x&x>0\\0&x\le0\end{cases}`],
  [raw`\{(x,y)\mid x^2+y^2<1\}`, raw`\left\{\left(x,y\right)\mid x^2+y^2<1\right\}`],
  [raw`\{(x,y) : x^2+y^2<1\}`, raw`\left\{\left(x,y\right)\mid x^2+y^2<1\right\}`],
  [raw`\{(x,y) \colon x^2+y^2<1\}`, raw`\left\{\left(x,y\right)\mid x^2+y^2<1\right\}`],
  [raw`\{(x,y)\,|\,x^2+y^2<1\}`, raw`\left\{\left(x,y\right)\mid x^2+y^2<1\right\}`],
  [raw`\{(x,y)\,\vert\,x^2+y^2<1\}`, raw`\left\{\left(x,y\right)\mid x^2+y^2<1\right\}`],
  [raw`\Set{(x,y) | x^2+y^2<1}`, raw`\left\{\left(x,y\right)\mid x^2+y^2<1\right\}`],
  [raw`\set{1,2,3}`, raw`\left\{1,2,3\right\}`],
  [raw`y=\abs{x-1}`, raw`y=\left|x-1\right|`],
  [raw`\norm{(3,4)}`, raw`\left\Vert\left(3,4\right)\right\Vert`],
  [raw`y=\floor{x}`, raw`y=\left\lfloor x\right\rfloor`],
  [raw`y=\ceil{x}`, raw`y=\left\lceil x\right\rceil`],
  [raw`\binom{5}{2}`, raw`\binom{5}{2}`],
  [raw`\dbinom{5}{2}`, raw`\binom{5}{2}`],
  [raw`{5 \choose 2}`, raw`\binom{5}{2}`],
  [raw`{x+1 \over x-1}`, raw`\frac{x+1}{x-1}`],
  [raw`y=1{,}000x`, raw`y=1000x`],
  [raw`y=1{,}5x`, raw`y=1.5x`],
  [raw`F(x)=\left.x^2\right|_{x=3}`, raw`F(x)=x^2\Big|_{x=3}`],
  // ---- 場合分け ----
  [raw`f(x)=\begin{cases}x^2 & \text{if } x\ge 0\\ -x & \text{if } x<0\end{cases}`, raw`f\left(x\right)=\begin{cases}x^2&x\ge0\\-x&x<0\end{cases}`],
  [raw`f(x)=\begin{cases}x^2, & x\ge 0,\\ -x, & x<0.\end{cases}`, raw`f\left(x\right)=\begin{cases}x^2&x\ge0\\-x&x<0\end{cases}`],
  [raw`f(x)=\begin{cases}1 & \text{if $x>0$}\\ 0 & \text{otherwise}\end{cases}`, raw`f\left(x\right)=\begin{cases}1&x>0\\0&\text{otherwise}\end{cases}`],
  [raw`f(x)=\begin{cases}1 & \mbox{for } x>0\\ 0 & \mbox{else}\end{cases}`, raw`f\left(x\right)=\begin{cases}1&x>0\\0&\text{otherwise}\end{cases}`],
  [raw`f(x)=\begin{dcases}1 & x>0\\ 0 & x\le 0\end{dcases}`, raw`f\left(x\right)=\begin{cases}1&x>0\\0&x\le0\end{cases}`],
  [raw`f(x)=\begin{cases}1 & (x>0)\\ 0 & (x\le 0)\end{cases}`, raw`f\left(x\right)=\begin{cases}1&\left(x>0\right)\\0&\left(x\le0\right)\end{cases}`],
  [raw`f(x)=\left\{\begin{array}{cl}1 & \textrm{if }x>0\\ 0 & \textrm{otherwise}\end{array}\right.`, raw`f\left(x\right)=\begin{cases}1&x>0\\0&\text{otherwise}\end{cases}`],
  [raw`f(x)=\left\{\begin{aligned}1 && x>0\\ 0 && x\le0\end{aligned}\right.`, raw`f\left(x\right)=\begin{cases}1&x>0\\0&x\le0\end{cases}`],
  [raw`f(x)=\begin{cases}1 & \text{when } x>0\\ 0 & \text{それ以外}\end{cases}`, raw`f\left(x\right)=\begin{cases}1&x>0\\0&\text{otherwise}\end{cases}`],
  [raw`f(x)=\begin{cases}1 & (x>0\text{ のとき})\\ 0 & (\text{その他})\end{cases}`, raw`f\left(x\right)=\begin{cases}1&(x>0)\\0&\text{otherwise}\end{cases}`],
  // ---- 連立 ----
  [raw`\begin{cases}x+y=3\\x-y=1\end{cases}`, raw`x+y=3,\ x-y=1`],
  [raw`\left\{\begin{aligned}x+y&=3\\x-y&=1\end{aligned}\right.`, raw`x+y=3,\ x-y=1`],
  [raw`\left\{\begin{array}{l}x+y=3\\x-y=1\end{array}\right.`, raw`x+y=3,\ x-y=1`],
  [raw`\begin{cases}x+y=3,\\x-y=1.\end{cases}`, raw`x+y=3,\ x-y=1`],
  [raw`\begin{align*}x+y&=3\\x-y&=1\end{align*}`, raw`x+y=3,\ x-y=1`],
  [raw`\begin{align}x+y&=3 \tag{1}\\x-y&=1 \tag{2}\end{align}`, raw`x+y=3,\ x-y=1`],
  [raw`\begin{alignat}{2}x+y&=3\\x-y&=1\end{alignat}`, raw`x+y=3,\ x-y=1`],
  // ---- 微分・積分の d ----
  [raw`\int_0^1 x^2\,\mathrm{d}x`, raw`\int_{0}^{1}x^2\,dx`],
  [raw`\int_0^1 x^2\,\mathrm dx`, raw`\int_{0}^{1}x^2\,dx`],
  [raw`\int_0^1 x^2\,{\rm d}x`, raw`\int_{0}^{1}x^2\,dx`],
  [raw`\int_0^1 x^2\,\text{d}x`, raw`\int_{0}^{1}x^2\,dx`],
  [raw`\int_0^1 x^2\,\operatorname{d}\!x`, raw`\int_{0}^{1}x^2\,dx`],
  [raw`\int_0^1 x^2\,\mathop{}\!\mathrm{d}x`, raw`\int_{0}^{1}x^2\,dx`],
  [raw`\int_0^1 x^2\,\differentialD x`, raw`\int_{0}^{1}x^2\,dx`],
  [raw`\int_0^1 x^2 \dd{x}`, raw`\int_{0}^{1}x^2\,dx`],
  [raw`\int_0^1 x^2 \dd x`, raw`\int_{0}^{1}x^2\,dx`],
  [raw`\int\limits_{0}^{1}x^2dx`, raw`\int_{0}^{1}x^2\,dx`],
  [raw`\int\nolimits_{0}^{1}x^2dx`, raw`\int_{0}^{1}x^2\,dx`],
  [raw`\int_0^1\!\!\int_0^1 xy\,dx\,dy`, raw`\int_{0}^{1}\int_{0}^{1}xy\,dx\,dy`],
  [raw`y=\frac{\mathrm{d}}{\mathrm{d}x}x^3`, raw`y=\frac{d}{dx}x^3`],
  [raw`y=\dv{x} x^3`, raw`y=\frac{d}{dx}x^3`],
  [raw`y=\dv{}{x} x^3`, raw`y=\frac{d}{dx}x^3`],
  [raw`\pdv{f}{x}`, raw`\frac{\partial f}{\partial x}`],
  [raw`\pdv[2]{f}{x}`, raw`\frac{\partial^{2}f}{\partial x^{2}}`],
  [raw`\frac{\mathrm{d}y}{\mathrm{d}x}=y`, raw`\frac{dy}{dx}=y`],
  // ---- 字体・演算子 ----
  [raw`x\in\R`, raw`x\in\mathbb{R}`],
  [raw`x\in\mathbf{R}`, raw`x\in\mathbb{R}`],
  [raw`x\in\mathrm{R}`, raw`x\in\mathbb{R}`],
  [raw`\lim\limits_{x\to 0}\frac{\sin x}{x}`, raw`\lim_{x\to0}\frac{\sin x}{x}`],
  [raw`\lim_{x\rightarrow 0}\frac{\sin x}{x}`, raw`\lim_{x\to0}\frac{\sin x}{x}`],
  [raw`\underset{x\to 0}{\lim}\frac{\sin x}{x}`, raw`\lim_{x\to0}\frac{\sin x}{x}`],
  [raw`\underset{x\to 0}{\operatorname{lim}}\frac{\sin x}{x}`, raw`\lim_{x\to0}\frac{\sin x}{x}`],
  [raw`\mathop{\lim}\limits_{x \to 0}\frac{\sin x}{x}`, raw`\lim_{x\to0}\frac{\sin x}{x}`],
  [raw`\operatorname*{lim}_{x\to 0}\frac{\sin x}{x}`, raw`\lim_{x\to0}\frac{\sin x}{x}`],
  [raw`\underset{x\in[0,1]}{\max}\,x(1-x)`, raw`\max_{x\in\left[0,1\right]}x\left(1-x\right)`],
  [raw`\operatorname*{argmin}_{x\in[0,3]}(x-1)^2`, raw`\operatorname{argmin}_{x\in\left[0,3\right]}\left(x-1\right)^2`],
  [raw`\underset{x\in[0,3]}{\operatorname{arg\,min}}\,(x-1)^2`, raw`\operatorname{argmin}_{x\in\left[0,3\right]}\left(x-1\right)^2`],
  [raw`\overset{n}{\underset{k=1}{\sum}}k`, raw`\sum_{k=1}^{n}k`],
  [raw`\sum_{\substack{1\le k\le 9\\ k\ne 5}}k`, raw`\sum_{1\le k\le9,\,k\ne5}k`],
  [raw`\sum_{\begin{subarray}{l}1\le k\le 9\\ k\ne 5\end{subarray}}k`, raw`\sum_{1\le k\le9,\,k\ne5}k`],
  [raw`\bm{F}(x,y)=(-y,x)`, raw`\mathbf{F}\left(x,y\right)=\left(-y,x\right)`],
  [raw`\boldsymbol{F}(x,y)=(-y,x)`, raw`\mathbf{F}\left(x,y\right)=\left(-y,x\right)`],
  [raw`\pmb{F}(x,y)=(-y,x)`, raw`\mathbf{F}\left(x,y\right)=\left(-y,x\right)`],
  [raw`\overrightarrow{F}(x,y)=(-y,x)`, raw`\vec{F}\left(x,y\right)=\left(-y,x\right)`],
  [raw`y=\mathrm{arcsin}\,x`, raw`y=\arcsin x`],
  [raw`y=\sin^{-1}x`, raw`y=\arcsin x`],
  [raw`y=\exp\left(-x^{2}\right)`, raw`y=\exp(-x^2)`],
  [raw`y=\mathrm{e}^{-x^2}`, raw`y=e^{-x^2}`],
  [raw`y=\operatorname{e}^{-x^2}`, raw`y=e^{-x^2}`],
  [raw`\mathrm{e}^{\mathrm{i}\pi}`, raw`e^{i\pi}`],
  [raw`y=x{\times}2`, raw`y=x\times2`],
  [raw`x^2+y^2\leqslant 4`, raw`x^2+y^2\le4`],
  [raw`x^2+y^2\leq 4`, raw`x^2+y^2\le4`],
  [raw`x\neq y`, raw`x\ne y`],
  [raw`x\not=y`, raw`x\ne y`],
  [raw`A\cup B=\emptyset`, raw`A\cup B=\varnothing`],
  [raw`A^{\mathsf{T}}`, raw`A^{T}`],
  [raw`A^{\top}`, raw`A^{T}`],
  [raw`A^{\intercal}`, raw`A^{T}`],
  [raw`\begin{bmatrix}1&2\\3&4\end{bmatrix}`, raw`\begin{pmatrix}1&2\\3&4\end{pmatrix}`],
  [raw`\left(\begin{array}{cc}1&2\\3&4\end{array}\right)`, raw`\begin{pmatrix}1&2\\3&4\end{pmatrix}`],
  [raw`\left[\begin{matrix}1&2\\3&4\end{matrix}\right]`, raw`\begin{pmatrix}1&2\\3&4\end{pmatrix}`],
  [raw`\bigl(\begin{smallmatrix}1&2\\3&4\end{smallmatrix}\bigr)`, raw`\begin{pmatrix}1&2\\3&4\end{pmatrix}`],
  [raw`\begin{pmatrix*}[r]1&-2\\3&4\end{pmatrix*}`, raw`\begin{pmatrix}1&-2\\3&4\end{pmatrix}`],
  [raw`\pmatrix{1&2\cr 3&4}`, raw`\begin{pmatrix}1&2\\3&4\end{pmatrix}`],
  // ---- Unicode・全角 ----
  ['y＝x＋1', raw`y=x+1`],
  ['y＝２ｘ－３', raw`y=2x-3`],
  ['ｙ＝（ｘ＋１）＾２', raw`y=\left(x+1\right)^2`],
  ['y = x²', raw`y=x^2`],
  ['y = x³ − 2x', raw`y=x^3-2x`],
  ['x² + y² ≤ 4', raw`x^2+y^2\le4`],
  ['x² + y² ≦ 4', raw`x^2+y^2\le4`],
  ['x ≧ 0', raw`x\ge0`],
  ['y = √x', raw`y=\sqrt{x}`],
  ['y = √(x+1)', raw`y=\sqrt{x+1}`],
  ['y = 2·x', raw`y=2\cdot x`],
  ['y = 2×x', raw`y=2\times x`],
  ['y = x÷2', raw`y=x\div2`],
  ['∑_{k=1}^{5} k', raw`\sum_{k=1}^{5}k`],
  ['∫_{0}^{1} x^2 dx', raw`\int_{0}^{1}x^2\,dx`],
  ['∫₀¹ x² dx', raw`\int_{0}^{1}x^2\,dx`],
  ['∀x∈ℝ, x²≥0', raw`\forall x\in\mathbb{R},\ x^2\ge0`],
  ['{x ∈ ℝ | x² < 2}', raw`\left\{x\in\mathbb{R}\mid x^2<2\right\}`],
  ['A ∪ B ⊆ C', raw`A\cup B\subseteq C`],
  ['sin θ', raw`\sin\theta`],
  ['r = 1 + cos θ', raw`r=1+\cos\theta`],
  ['a₁ + a₂', raw`a_1+a_2`],
  ['y = |x|', raw`y=\left|x\right|`],
  ['𝑦 = 𝑥 + 1', raw`y=x+1`],
  ['y = sin(x) + 1/2', raw`y=\sin\left(x\right)+1/2`],
  ['y=x^2　', raw`y=x^2`],
  ['y = x\u00a0+\u200b1', raw`y=x+1`],
  [raw`f(x)=x^2 \quad (x∈ℝ)`, raw`f\left(x\right)=x^2\quad\left(x\in\mathbb{R}\right)`],
  [raw`x^2+y^2≤\frac{1}{4}`, raw`x^2+y^2\le\frac{1}{4}`],
  [raw`\sum_{n=1}^{∞}\frac{1}{n^2}`, raw`\sum_{n=1}^{\infty}\frac{1}{n^2}`],
]

/** 似ているが意味の違うもの */
export const DIFFERENT: readonly (readonly [string, string])[] = [
  [raw`y=x^2.5`, raw`y=x^25`],
  [raw`y=x^{2.5}`, raw`y=x^{25}`],
  [raw`y=\sin x^2`, raw`y=\left(\sin x\right)^2`],
  [raw`y=\frac{1}{2}x`, raw`y=\frac{1}{2x}`],
  [raw`y=x^2 \qquad (x>1)`, raw`y=x^2`],
  [raw`y=x(1)`, raw`y=x`],
  [raw`\begin{pmatrix}1&2\\3&4\end{pmatrix}`, raw`\begin{vmatrix}1&2\\3&4\end{vmatrix}`],
  [raw`\{x\mid x^2<2\}`, raw`\{x\mid x^2\le2\}`],
  [raw`\mathbf{x}=2`, raw`x=2`],
  ['x₁ + 1', raw`x+11`],
  ['∑_{k=1}^{5} k', raw`\prod_{k=1}^{5}k`],
  [raw`\overline{z}`, raw`z`],
  [raw`y=\sin^{2}x`, raw`y=\arcsin\left(x\right)`],
]

let failures = 0
for (const [i, [source, plain]] of PASTED.entries()) {
  for (const f of [latexToSetText, latexToText]) {
    const [got, want] = [read(f, pasted(source)), read(f, plain)]
    if (got === want && !want.startsWith('!')) continue
    failures++
    console.log(`NG ${i} ${f === latexToText ? '保存した行' : '打った行'}  ${source}\n    結果: ${got}\n    期待: ${want}`)
    break
  }
}
for (const [source, plain] of DIFFERENT) {
  const [got, want] = [read(latexToText, pasted(source)), read(latexToText, plain)]
  if (got !== want) continue
  failures++
  console.log(`NG  同じになってはいけない  ${source}  ${plain}\n    ${got}`)
}
if (failures > 0) throw new Error(`${failures} 件失敗（${PASTED.length} 組）`)
console.log('pasteSources: すべて成功')
