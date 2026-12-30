// 文書 21（docs/plan-catalog-reading.md）の RD14: 意味の無かった記号（集合の包含・部分集合を動く和・行列の ⊗ と ⊕・上極限と下極限・
// 漸近等価・一様収束と収束の矢印・\Box・\mathbb 1・\deg）の「LaTeX → 計算エンジンの文」。
// 意味（真偽・値）は core/tests/catalog_reading_rd14.rs が、ここの文字列で確かめる。
// 実行: node --experimental-strip-types --no-warnings web/src/lib/latexCatalogRd14.test.ts
import { latexToText } from './latex.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

/** 誤りなら文、通れば null */
function message(latex: string): string | null {
  try {
    latexToText(latex)
    return null
  } catch (e) {
    return (e as Error).message
  }
}

const cases: [string, string][] = [
  // 集合の包含（D20）。波括弧の並びは、包含の記号の左右で有限集合
  [String.raw`\{1,2\}\subset\{1,2,3\}`, '⦃1,2⦄⊂⦃1,2,3⦄'],
  [String.raw`\{1,4\}\subseteq\{1,2,3\}`, '⦃1,4⦄⊆⦃1,2,3⦄'],
  [String.raw`[0,1]\subsetneq[0,2]`, '[0,1]⊊[0,2]'],
  [String.raw`[0,1]\subsetneq[0,1]`, '[0,1]⊊[0,1]'],
  [String.raw`\{(x,y)\mid x^2+y^2<1\}\subset\{(x,y)\mid|x|<1\}`, '⦃(x,y)∣x^(2)+y^(2)<1⦄ ⊂ ⦃(x,y)∣abs(x)<1⦄'],
  [String.raw`\{(x,y)\mid |x|<1\}\supseteq\{(x,y)\mid x^2+y^2<1\}`, '⦃(x,y)∣abs(x)<1⦄ ⊇ ⦃(x,y)∣x^(2)+y^(2)<1⦄'],
  [String.raw`A\not\subset B`, 'A⊄B'],
  [String.raw`A\nsubseteq B`, 'A⊈B'],
  [String.raw`x\not\in A`, 'x∉A'],
  [String.raw`\mathbb N\subseteq\mathbb Z\subseteq\mathbb R`, 'ℕ⊆ℤ⊆ℝ'],
  [String.raw`I_1 \subseteq I_2 \subseteq \dots \subseteq I_n = I_{n+1} = \dots`, 'I_1⊆I_2⊆…⊆I_(n)=I_(n+1)=…'],
  // 部分集合を動く和
  [String.raw`\sum_{J\subseteq\{1,2,3\}}1`, '@sumset(J; J⊆⦃1,2,3⦄) 1'],
  [String.raw`\sum_{\emptyset\ne J\subseteq\{1,2,3\}}(-1)^{|J|-1}`, '@sumset(J; ∅≠J⊆⦃1,2,3⦄) (-1)^(abs(J)-1)'],
  // 行列の ⊗・⊕（D21）。数・論理の ⊕ は今のまま
  [String.raw`\begin{pmatrix}1&2\\3&4\end{pmatrix}\otimes\begin{pmatrix}0&1\\1&0\end{pmatrix}`, '⟦1,2;3,4⟧ ⊗ ⟦0,1;1,0⟧'],
  [String.raw`\begin{pmatrix}1&2\\3&4\end{pmatrix}\oplus\begin{pmatrix}0&1\\1&0\end{pmatrix}`, '⟦1,2;3,4⟧ ⊕ ⟦0,1;1,0⟧'],
  [String.raw`3 \oplus 5`, '3⊕5'],
  [String.raw`A^{\otimes 2}`, 'A^(⊗2)'],
  [String.raw`\bigoplus_{i=1}^{3} A_i`, '@bigoplus(i,1,3) A_(i)'],
  [String.raw`\bigotimes_{j=1}^{2} B`, '@bigotimes(j,1,2) B'],
  [String.raw`\bigwedge^{p} V`, '@wedgepow(p) V'],
  // 上極限・下極限（D22）。\overline{\lim}・\underline{\lim} も
  [String.raw`\limsup_{n\to\infty}(-1)^n(1+\frac1n)`, '@limsup(n,∞) (-1)^(n)(1+((1)/(n)))'],
  [String.raw`\liminf_{n\to\infty}(-1)^n(1+\frac1n)`, '@liminf(n,∞) (-1)^(n)(1+((1)/(n)))'],
  [String.raw`\limsup_{n\to\infty}\sin n`, '@limsup(n,∞) sin n'],
  [String.raw`\limsup_{x\to0}\sin\frac1x`, '@limsup(x,0) sin ((1)/(x))'],
  [String.raw`\limsup_{x\to0^+}\sin\frac1x`, '@limsup(x,0,1) sin ((1)/(x))'],
  [String.raw`\overline{\lim}_{n\to\infty} a_n`, '@limsup(n,∞) a_(n)'],
  [String.raw`\underline{\lim}_{n \to \infty} a_n`, '@liminf(n,∞) a_(n)'],
  [String.raw`\varlimsup_{n\to\infty} a_n`, '@limsup(n,∞) a_(n)'],
  // 漸近等価（D23）: 行の後ろの (x \to a)。付いていない \sim は文書 13 の関係
  [String.raw`\frac{x^2+1}{x}\sim x\quad(x\to\infty)`, '@asymp(x,∞,(((x^(2)+1)/(x))),(x))'],
  [String.raw`\sin x\sim x\quad(x\to0)`, '@asymp(x,0,(sin x),(x))'],
  [String.raw`x^2\sim x\quad(x\to\infty)`, '@asymp(x,∞,(x^(2)),(x))'],
  [String.raw`\pi(x) \sim \frac{x}{\ln x} \quad (x \to \infty)`, '@asymp(x,∞,(pi (x)),(((x)/(ln x))))'],
  [String.raw`x \sim y`, 'x∼y'],
  [String.raw`[x]_\sim = \{ y \in X \mid y \sim x \}`, '@class(x,∼) = ⦃y∣(y∈X)∧(y∼x)⦄'],
  // 一様収束・収束の矢印（D23）
  [String.raw`x^n\rightrightarrows0\quad(x\in[0,0.5])`, '@unif((x^(n)),(0),x,0,0.5)'],
  [String.raw`x^n\rightrightarrows0\quad(x\in[0,1])`, '@unif((x^(n)),(0),x,0,1)'],
  [String.raw`x^n\rightrightarrows 0\quad\left(x\in\left[0,0.5\right]\right)`, '@unif((x^(n)),(0),x,0,0.5)'],
  // 不等式で書いた範囲は、端の開閉が残るように言葉の文で
  [String.raw`f_n\rightrightarrows0\quad(0<x\le1)`, 'f_(n) は 0<x<=1 で 0 に一様収束する'],
  [String.raw`x^n\to0\quad(0\le x<1)`, 'x^(n) は 0<=x<1 で 0 に各点収束する'],
  [String.raw`\frac1n\to0`, '@tends((((1)/(n))),(0))'],
  [String.raw`a_n \to 0 \quad (n\to\infty)`, '@tends((a_(n)),(0))'],
  [String.raw`f_n \rightrightarrows f \iff f_n \to f \; (\text{unif.})`, '@unif((f_(n)),(f)) ⇔ @unif((f_(n)),(f))'],
  // \lim の中の \to・写像の矢印は今のまま
  [String.raw`\lim_{x\to0}\sin x`, '@lim(x,0) sin x'],
  [String.raw`f\colon\mathbb R\to[0,\infty),\ x\mapsto x^2`, '@arrow f= ⦃(x,y)∣((x,y)∈ℝ×[0,∞))∧(y=x^(2))⦄'],
  // ダランベール演算子（計算エンジンが書き直して読み方の行を出す）・指示関数・次数
  [String.raw`\Box u`, '@dalembert u'],
  [String.raw`\Box u = \frac{1}{c^2}\frac{\partial^2 u}{\partial t^2} - \nabla^2 u = 0`, '@dalembert u=((1)/(c^(2))) @diff(t,2) u - @lap u=0'],
  [String.raw`\deg(x^3-2x+1)`, '@deg (x^(3)-2x+1)'],
  [String.raw`\deg(xy+x)`, '@deg (xy+x)'],
  [String.raw`\deg p`, '@deg p'],
]
for (const [latex, want] of cases) check(latex, latexToText(latex), want)

// \mathbb 1 は RD3 の \mathbf 1 と同じ文
for (const [bb, bf] of [
  [String.raw`\mathbb 1_{[0,1]}(x)`, String.raw`\mathbf 1_{[0,1]}(x)`],
  [String.raw`\mathbb{1}_{[0,1]}(x)`, String.raw`\mathbf{1}_{[0,1]}(x)`],
  [String.raw`\mathbb{1}_A(x)`, String.raw`\mathbf{1}_A(x)`],
]) check(`${bb} と ${bf}`, latexToText(bb), latexToText(bf))

// 誤りの文（読み取りの誤りではなく、意味の誤り）
check('∀ の部分集合', message(String.raw`\forall C \subset P \, (\text{chain}), \; \exists u \in P \implies \exists m \in P`), '部分集合を動く ∀・∃ は確かめられません')
// \lim の外の → で、左に n が無いもの（写像の矢印など）は今のまま読めない
check('x → 1', message(String.raw`x\to1`), '→ の後ろに、何がどこへ近づくときかを書いてください（例: f(x) \\to 1 \\quad (x \\to 0)）')
// \square は読まない（グラフの直積の記号でもある）
check('□', message(String.raw`\square u`) !== null, true)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('latexCatalogRd14: ok')
