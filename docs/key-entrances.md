# 読める記法と、数式キーボードの入れ口

`web/scripts/key-entrances.mjs` が作る表（手で直さない）。記法は `core/tests/data/*.tsv` の行と README の式から集め、多く使う順に並べる。
入れ口は「タブ › 頁 › キー」。長押しの候補なら、その番目。候補を足す所は `web/src/lib/keyMore.ts`。

## 命令と記号（260 個）

| 記法 | 例 | 入れ口 |
|---|---|---|
| `\in` | `\in` | ∑∫∈ › 集合 › ∈　ほか 152 |
| `\frac` | `\frac43` | ∑∫∈ › 方程式 › dx/dt　ほか 50 |
| `\forall` | `\forall` | abc › 論理 › \forall　ほか 46 |
| `\mathbb{R}` | `\mathbb R` | ∑∫∈ › 集合 › ℝ　ほか 69 |
| `\mid` | `\mid` | ∑∫∈ › 数論 › d∣n　ほか 99 |
| `\le` | `\le` | ∑∫∈ › 数論 › H⊴G（長押しの 1 番目）　ほか 54 |
| `\Rightarrow` | `\implies` | abc › 論理 › \implies　ほか 21 |
| `\int` | `\int` | ∑∫∈ › 微積 › ∫dx　ほか 58 |
| `\sum` | `\sum` | ∑∫∈ › 微積 › Σ（長押しの 2 番目）　ほか 51 |
| `\infty` | `\infty` | ∑∫∈ › 微積 › ∞　ほか 30 |
| `\exists` | `\exists` | abc › 論理 › \exists　ほか 37 |
| `\pi` | `\pi` | f(x) › 複素数 › \pi　ほか 12 |
| `\to` | `\to` | ∑∫∈ › 集合 › ⇒（長押しの 1 番目）　ほか 48 |
| `\sin` | `\sin` | f(x) › 表・系・多値・有限の位相 › q′,p′　ほか 6 |
| `\land` | `\land` | ∑∫∈ › 集合 › ∧　ほか 40 |
| `\sqrt` | `\sqrt2` | ∑∫∈ › 環・体・加群 › (a) in R（長押しの 6 番目）　ほか 14 |
| `\cos` | `\cos` | f(x) › 基本 › cos　ほか 5 |
| `\mathbb{N}` | `\mathbb N` | ∑∫∈ › 集合 › ℕ　ほか 22 |
| `\ge` | `\ge` | abc › abc › \ge　ほか 14 |
| `\ldots` | `\dots` | ∑∫∈ › 微積 › …　ほか 17 |
| `\Leftrightarrow` | `\iff` | abc › 論理 › \iff　ほか 20 |
| `\det` | `\det` | ∑∫∈ › ベクトル › det　ほか 12 |
| `\lim` | `\lim` | ∑∫∈ › 分割とリーマン和 › lim\|Δ\|→0（長押しの 1 番目）　ほか 14 |
| `\mathbb{Z}` | `\mathbb Z` | ∑∫∈ › 集合 › ℤ　ほか 55 |
| `\times` | `\times` | ∑∫∈ › ベクトル › a×b　ほか 33 |
| `\vec` | `\vec` | ∑∫∈ › ベクトル › v⃗　ほか 10 |
| `\cdot` | `\cdot` | ∑∫∈ › ベクトル › a·b　ほか 28 |
| `\ne` | `\ne` | abc › abc › \ne　ほか 9 |
| `\max` | `\max` | abc › 和・積分 1 › max　ほか 26 |
| `\varepsilon` | `\varepsilon` | abc › ギリシャ文字 › \varepsilon　ほか 7 |
| `\mathbb{C}` | `\mathbb C` | ∑∫∈ › 集合 › ℝ（長押しの 3 番目）　ほか 18 |
| `\overline` | `\bar z` | abc › アクセント › ā　ほか 16 |
| `\sim` | `\sim` | abc › 似ている・定義 › \sim　ほか 51 |
| `\cup` | `\cup` | ∑∫∈ › 集合 › ∪　ほか 11 |
| `\lambda` | `\lambda` | abc › ギリシャ文字 › \lambda　ほか 9 |
| `\cap` | `\cap` | ∑∫∈ › 集合 › ∩　ほか 12 |
| `\partial` | `\partial` | abc › 書体・文字 › \partial　ほか 30 |
| `\circ` | `\circ` | ∑∫∈ › 微積 › f∘g　ほか 14 |
| `\theta` | `\theta` | abc › abc › \theta　ほか 9 |
| `\nabla` | `\nabla` | abc › 書体・文字 › \nabla　ほか 24 |
| `\equiv` | `\equiv` | ∑∫∈ › 数論 › ≡　ほか 3 |
| `\prod` | `\prod` | ∑∫∈ › 微積 › Π（長押しの 2 番目）　ほか 15 |
| `\ln` | `\ln` | 行列 › 演算 › Aⁿ（長押しの 4 番目）　ほか 8 |
| `\subseteq` | `\subseteq` | ∑∫∈ › 集合 › ⊆　ほか 16 |
| `\lor` | `\lor` | ∑∫∈ › 集合 › ∨　ほか 15 |
| `\pmod` | `p\equiv1\pmod2` | ∑∫∈ › 数論 › (mod n)　ほか 2 |
| `\binom` | `\binom` | ∑∫∈ › 数論 › C(n,k)　ほか 3 |
| `\Delta` | `\Delta` | ∑∫∈ › 分割とリーマン和 › Δ　ほか 31 |
| `\min` | `\min` | abc › 和・積分 1 › min　ほか 20 |
| `\delta` | `\delta` | abc › ギリシャ文字 › \delta　ほか 17 |
| `\varnothing` | `\emptyset` | abc › 書体・文字 › \emptyset　ほか 15 |
| `\setminus` | `\setminus` | ∑∫∈ › 集合 › ∖　ほか 5 |
| `\sup` | `\sup` | abc › 和・積分 1 › sup　ほか 8 |
| `\mathbb{Q}` | `\mathbb Q` | ∑∫∈ › 集合 › ℤ（長押しの 2 番目）　ほか 14 |
| `\mapsto` | `\mapsto` | abc › 矢印 › \mapsto　ほか 26 |
| `\subset` | `\subset` | ∑∫∈ › 集合 › ⊆（長押しの 1 番目）　ほか 2 |
| `\dim` | `\dim` | 行列 › ベクトル › dim　ほか 6 |
| `\gcd` | `\gcd` | ∑∫∈ › 数論 › gcd　ほか 2 |
| `\sigma` | `\sigma` | abc › ギリシャ文字 › \sigma　ほか 18 |
| `\mu` | `\mu` | abc › ギリシャ文字 › \mu　ほか 25 |
| `\oint` | `\oint` | abc › 和・積分 1 › ∮　ほか 10 |
| `\bigcup` | `\bigcup` | ∑∫∈ › 集合 › ⋃（長押しの 4 番目）　ほか 15 |
| `\neg` | `\neg` | ∑∫∈ › 集合 › ¬　ほか 13 |
| `\varphi` | `\varphi` | abc › abc › \varphi　ほか 8 |
| `\ker` | `\ker` | ∑∫∈ › ベクトル › ker　ほか 6 |
| `\gamma` | `\gamma` | abc › ギリシャ文字 › \gamma　ほか 9 |
| `\omega` | `\omega` | ∑∫∈ › 無限と p 進 › ω　ほか 23 |
| `\Vert` | `\Vert` | 行列 › 演算 › σₘᵢₙ（長押しの 3 番目）　ほか 8 |
| `\bigcap` | `\bigcap` | ∑∫∈ › 集合 › ⋂（長押しの 4 番目）　ほか 14 |
| `\alpha` | `\alpha` | abc › ギリシャ文字 › \alpha　ほか 9 |
| `\log` | `\log` | f(x) › 基本 › log　ほか 3 |
| `\oplus` | `\oplus` | ∑∫∈ › 集合 › XOR　ほか 17 |
| `\otimes` | `\otimes` | 行列 › 演算 › A⊗B　ほか 15 |
| `\mathbb{P}` | `\mathbb P` | abc › 黒板太字 𝔸 › \mathbb{P}　ほか 1 |
| `\pm` | `\pm` | ∑∫∈ › 微積 › ±　ほか 4 |
| `\iint` | `\iint` | ∑∫∈ › 微積 › ∬_D　ほか 10 |
| `\mathbb{F}` | `\mathbb{F}` | abc › 黒板太字 𝔸 › \mathbb{F}　ほか 12 |
| `\nu` | `\nu` | abc › ギリシャ文字 › \nu　ほか 18 |
| `\limsup` | `\limsup` | ∑∫∈ › 集合 › ⋂（長押しの 5 番目）　ほか 3 |
| `\xi` | `\xi` | abc › ギリシャ文字 › \xi |
| `\zeta` | `\zeta` | abc › ギリシャ文字 › \zeta　ほか 6 |
| `\mathbb{H}` | `\mathbb H` | abc › 黒板太字 𝔸 › \mathbb{H} |
| `\overrightarrow` | `\overrightarrow{AB}` | ∑∫∈ › ベクトル › v⃗（長押しの 1 番目）　ほか 1 |
| `\rangle` | `\|001\rangle` | ∑∫∈ › 数論 › ⟨a⟩　ほか 16 |
| `\langle` | `\langle\rangle` | ∑∫∈ › 数論 › ⟨a⟩　ほか 16 |
| `\lfloor` | `\lfloor x\rceil` | abc › 点・区切り › \lfloor　ほか 1 |
| `\rfloor` | `\lfloor b\rfloor` | abc › 点・区切り › \rfloor　ほか 1 |
| `\rho` | `\rho` | abc › ギリシャ文字 › \rho　ほか 5 |
| `\hat` | `\hat{x}` | abc › アクセント › â　ほか 1 |
| `\inf` | `\inf` | ∑∫∈ › 極限・上限 › inf（長押しの 5 番目）　ほか 7 |
| `\tan` | `\tan` | f(x) › 基本 › tan |
| `\tau` | `\tau` | abc › ギリシャ文字 › \tau　ほか 5 |
| `\notin` | `\notin` | ∑∫∈ › 集合 › ∈（長押しの 1 番目）　ほか 3 |
| `\chi` | `\chi` | abc › ギリシャ文字 › \chi　ほか 3 |
| `\ominus` | `\ominus` | ∑∫∈ › 論理・定義 › x⋆y=（長押しの 8 番目）　ほか 1 |
| `\perp` | `\perp` | ∑∫∈ › ベクトル › ⊥　ほか 7 |
| `\beta` | `\beta` | abc › ギリシャ文字 › \beta　ほか 6 |
| `\cong` | `\cong` | ∑∫∈ › 数論 › H⊴G（長押しの 4 番目）　ほか 7 |
| `\ell` | `\ell` | abc › 書体・文字 › \ell　ほか 1 |
| `\liminf` | `\liminf` | ∑∫∈ › 集合 › ⋂（長押しの 6 番目）　ほか 3 |
| `\mathbf{1}` | `\mathbf 1` | 行列 › 雛形 › (⋮⋮⋮)（長押しの 7 番目）　ほか 2 |
| `\sinh` | `\sinh` | f(x) › 基本 › sin（長押しの 2 番目）　ほか 1 |
| `\arctan` | `\arctan` | f(x) › 基本 › tan（長押しの 1 番目）　ほか 1 |
| `\rightrightarrows` | `\rightrightarrows` | abc › 矢印（その他） › \rightrightarrows　ほか 1 |
| `\Gamma` | `\Gamma` | abc › ギリシャ大文字 › \Gamma　ほか 9 |
| `\colon` | `\colon` | f(x) › 集合の世界・集合の代数 › h:K→L　ほか 11 |
| `\cosh` | `\cosh` | f(x) › 基本 › cos（長押しの 2 番目）　ほか 1 |
| `\Lambda` | `\Lambda^2A` | abc › ギリシャ大文字 › \Lambda　ほか 9 |
| `\deg` | `\deg` | 特殊 › 多項式 › deg p |
| `\kappa` | `\kappa` | abc › ギリシャ文字 › \kappa　ほか 3 |
| `\phi` | `\phi` | abc › ギリシャ文字 › \phi　ほか 4 |
| `\triangle` | `\triangle` | ∑∫∈ › 集合 › ∖（長押しの 1 番目）　ほか 3 |
| `\dot` | `\dot` | ∑∫∈ › 方程式 › ẋ　ほか 7 |
| `\models` | `\models` | abc › 順序・論理の関係 › \models　ほか 4 |
| `\star` | `\star` | abc › 演算 › \star　ほか 20 |
| `\approx` | `\approx` | abc › 似ている・定義 › \approx |
| `\bmod` | `\bmod` | ∑∫∈ › 数論 › mod　ほか 2 |
| `\leftrightarrow` | `p\leftrightarrow q` | ∑∫∈ › 集合 › ⇔（長押しの 1 番目）　ほか 1 |
| `\psi` | `\psi` | abc › ギリシャ文字 › \psi　ほか 7 |
| `\Box` | `\Box` | abc › 図形・その他 › \Box　ほか 6 |
| `\Omega` | `\Omega` | abc › ギリシャ大文字 › \Omega　ほか 4 |
| `\preceq` | `\preceq` | abc › 順序・論理の関係 › \preceq　ほか 1 |
| `\coth` | `\sum_{k\in\mathbb Z}\frac1{k^2+1}=\pi\coth\pi` | 特殊 › その他 › coth |
| `\nmid` | `\nmid` | abc › 順序・論理の関係 › \nmid |
| `\not` | `\not\exists` | ∑∫∈ › 無限と p 進 › X≅Y（長押しの 1 番目）　ほか 1 |
| `\arg` | `\arg` | f(x) › データ・複素曲線 › coamoeba（長押しの 1 番目）　ほか 1 |
| `\ast` | `\ast` | abc › 演算 › \ast　ほか 11 |
| `\iiint` | `\iiint` | ∑∫∈ › 微積 › ∭_V　ほか 5 |
| `\eta` | `\eta` | abc › ギリシャ文字 › \eta　ほか 1 |
| `\odot` | `\odot` | 行列 › 演算 › A⊗B（長押しの 3 番目）　ほか 3 |
| `\ddot` | `\ddot` | ∑∫∈ › 方程式 › ẍ　ほか 3 |
| `\exp` | `\exp` | f(x) › 基本 › log（長押しの 2 番目）　ほか 2 |
| `\complement` | `\complement A` | abc › 書体・文字 › \complement　ほか 1 |
| `\trianglelefteq` | `N\trianglelefteq G` | ∑∫∈ › 数論 › H⊴G　ほか 3 |
| `\Phi` | `\Phi` | abc › ギリシャ大文字 › \Phi　ほか 1 |
| `\Sigma` | `\Sigma` | abc › ギリシャ大文字 › \Sigma　ほか 3 |
| `\arcsin` | `\arcsin` | f(x) › 基本 › sin（長押しの 1 番目）　ほか 1 |
| `\bigoplus` | `\bigoplus` | ∑∫∈ › 集合 › XOR（長押しの 1 番目）　ほか 2 |
| `\leftarrow` | `[T]_{\mathcal C\leftarrow\mathcal B}` | 行列 › 空間と写像 › [T]ᴮ |
| `\nexists` | `\nexists` | abc › 論理 › \nexists |
| `\succeq` | `\succeq` | abc › 順序・論理の関係 › \succeq |
| `\dagger` | `A^\dagger` | abc › 演算（論理など） › \dagger　ほか 3 |
| `\mathbf{0}` | `\mathbf 0` | ∑∫∈ › ベクトル › v⃗（長押しの 2 番目） |
| `\succ` | `\succ` | abc › 順序・論理の関係 › \succ |
| `\cfrac` | `\cfrac` | abc › 括弧・分数・根号 › a/b…　ほか 1 |
| `\cot` | `\cot` | 特殊 › その他 › cot |
| `\tilde` | `\tilde R` | abc › アクセント › ã　ほか 3 |
| `\Diamond` | `\Diamond` | abc › 図形・その他 › \Diamond　ほか 2 |
| `\tanh` | `\tanh` | f(x) › 基本 › tan（長押しの 2 番目）　ほか 1 |
| `\rceil` | `\lceil a\rceil` | abc › 点・区切り › \rceil |
| `\iota` | `\iota` | abc › ギリシャ文字 › \iota　ほか 2 |
| `\lceil` | `\lceil a\rceil` | abc › 点・区切り › \lceil |
| `\aleph` | `\aleph` | abc › 書体・文字 › \aleph　ほか 2 |
| `\angle` | `\angle BAC` | abc › 図形・その他 › \angle　ほか 2 |
| `\prec` | `\prec` | abc › 順序・論理の関係 › \prec |
| `\substack` | `\substack` | ∑∫∈ › 微積 › Σ（長押しの 3 番目） |
| `\underline` | `\underline J(A)` | abc › アクセント › a̲　ほか 5 |
| `\oiint` | `\oiint` | abc › 和・積分 1 › ∯　ほか 4 |
| `\simeq` | `\simeq` | abc › 似ている・定義 › \simeq　ほか 2 |
| `\subsetneq` | `\subsetneq` | ∑∫∈ › 集合 › ⊆（長押しの 2 番目）　ほか 1 |
| `\bigwedge` | `\bigwedge` | abc › 和・積分 1 › ⋀　ほか 4 |
| `\bm` | `\bm{1}` | `\mathbf{0}` と同じ: ∑∫∈ › ベクトル › v⃗（長押しの 2 番目） |
| `\boxplus` | `\boxplus` | abc › 演算 › \boxplus　ほか 1 |
| `\ll` | `\ll` | abc › 等号・不等号 › \ll　ほか 3 |
| `\mathbb{T}` | `\mathbb T` | abc › 黒板太字 𝔸 › \mathbb{T}　ほか 1 |
| `\sqcup` | `\sqcup` | abc › 演算 › \sqcup　ほか 2 |
| `\wp` | `\wp` | abc › 書体・文字 › \wp　ほか 1 |
| `\downarrow` | `\downarrow` | ∑∫∈ › 集合 › NOR　ほか 2 |
| `\flat` | `X^\flat` | abc › 図形・その他 › \flat　ほか 3 |
| `\mathbb{CP}` | `\mathbb{CP}^1` | f(x) › 商・数の集合 › Sⁿ（長押しの 4 番目） |
| `\parallel` | `\parallel` | ∑∫∈ › ベクトル › ∥　ほか 1 |
| `\sharp` | `\alpha^\sharp` | abc › 図形・その他 › \sharp　ほか 3 |
| `\uparrow` | `\uparrow` | abc › 論理 › \uparrow　ほか 1 |
| `\xrightarrow` | `\xrightarrow{d} N(0, 1)` | f(x) › 乱数 › Xₖ∼（長押しの 5 番目）　ほか 3 |
| `\Theta` | `\Theta` | abc › ギリシャ大文字 › \Theta　ほか 2 |
| `\bigotimes` | `\bigotimes` | abc › 和・積分 1 › ⨂ |
| `\boldsymbol` | `\boldsymbol{F}` | abc › 書体・文字 › 𝜶　ほか 10 |
| `\bot` | `\bot` | abc › 論理 › \bot　ほか 1 |
| `\boxtimes` | `\boxtimes` | abc › 演算 › \boxtimes　ほか 1 |
| `\mathbb{E}` | `\mathbb{E}[X]` | abc › 黒板太字 𝔸 › \mathbb{E}　ほか 1 |
| `\supset` | `\supset` | abc › 集合・論理 › \supset　ほか 1 |
| `\widehat` | `\widehat{\mathbb C}` | abc › アクセント › âb　ほか 1 |
| `\Re` | `\Re` | abc › 書体・文字 › \Re　ほか 1 |
| `\arccos` | `\arccos` | f(x) › 基本 › cos（長押しの 1 番目）　ほか 1 |
| `\atop` | `\left[{n\atop k}\right]` | `\brace` と同じ: ∑∫∈ › 数論 › S(n,k)（長押しの 2 番目） |
| `\bigvee` | `\bigvee` | abc › 和・積分 1 › ⋁　ほか 2 |
| `\mathbb{RP}` | `\mathbb{RP}^2` | f(x) › 商・数の集合 › Sⁿ（長押しの 3 番目） |
| `\square` | `\square` | `\Box` と同じ: abc › 図形・その他 › \Box |
| `\varprojlim` | `\varprojlim X_n` | ∑∫∈ › 無限と p 進 › lim← ℤ/pⁿ（長押しの 1 番目）　ほか 1 |
| `\Im` | `\Im` | abc › 書体・文字 › \Im　ほか 4 |
| `\Leftarrow` | `\Leftarrow` | abc › 論理 › \Leftarrow　ほか 1 |
| `\Pi` | `\Pi` | abc › ギリシャ大文字 › \Pi　ほか 2 |
| `\boxed` | `\boxed` | abc › 括弧・分数・根号 › ▭ |
| `\brack` | `{n\brack k}` | ∑∫∈ › 数論 › S(n,k)（長押しの 3 番目） |
| `\circledast` | `a\circledast b` | abc › 演算 › \circledast　ほか 1 |
| `\csc` | `\csc` | 特殊 › その他 › csc |
| `\lbrack` | `\lbrack` | abc › 点・区切り › \lbrack |
| `\mathbb{1}` | `\mathbb{1}` | abc › 黒板太字 𝕒 › \mathbb{1}　ほか 3 |
| `\mathbb{D}` | `\mathbb D` | abc › 黒板太字 𝔸 › \mathbb{D} |
| `\mathbb{V}` | `\mathbb{V}[X]` | abc › 黒板太字 𝔸 › \mathbb{V}　ほか 1 |
| `\mp` | `\mp` | abc › 演算 › \mp |
| `\ni` | `\ni` | abc › 集合・論理 › \ni　ほか 1 |
| `\nsubseteq` | `\nsubseteq` | ∑∫∈ › 集合 › ⊆（長押しの 3 番目）　ほか 1 |
| `\overset` | `\overset{def}{=}` | f(x) › 乱数 › X∼N（長押しの 2 番目）　ほか 1 |
| `\prime` | `E=\frac{u^{\prime2}}2+u^2` | abc › アクセント › \prime　ほか 3 |
| `\rbrack` | `\rbrack` | abc › 点・区切り › \rbrack |
| `\rightharpoonup` | `e_n\rightharpoonup0` | abc › 矢印（その他） › \rightharpoonup　ほか 1 |
| `\sec` | `\sec` | 特殊 › その他 › sec |
| `\sqcap` | `\sqcap` | abc › 演算 › \sqcap　ほか 1 |
| `\stackrel` | `\stackrel{\mathrm{def}}{=}` | `\overset` と同じ: f(x) › 乱数 › X∼N（長押しの 2 番目） |
| `\therefore` | `\therefore` | abc › 論理 › \therefore |
| `\triangleleft` | `A_4\triangleleft S_4` | abc › 三角の関係 › \triangleleft |
| `\varlimsup` | `\varlimsup` | `\limsup` と同じ: ∑∫∈ › 集合 › ⋂（長押しの 5 番目） |
| `\amalg` | `A\amalg B` | abc › 演算（論理など） › \amalg |
| `\barwedge` | `\barwedge` | ∑∫∈ › 集合 › NAND　ほか 2 |
| `\bigm` | `\bigm\|` | `\mid` と同じ: ∑∫∈ › 数論 › d∣n |
| `\bigsqcup` | `\bigsqcup_{i\in I}A_i` | abc › 和・積分 1 › ⨆ |
| `\brace` | `{n\brace k}` | ∑∫∈ › 数論 › S(n,k)（長押しの 2 番目） |
| `\bullet` | `\bullet` | abc › 演算 › \bullet |
| `\cdotp` | `\cdotp` | `\cdot` と同じ: ∑∫∈ › ベクトル › a·b |
| `\centerdot` | `\centerdot` | abc › 演算 › \centerdot |
| `\coloneqq` | `\coloneqq` | abc › 似ている・定義 › \coloneqq |
| `\coprod` | `\coprod_{i=1}^3A_i` | ∑∫∈ › 集合 › ⋃（長押しの 1 番目） |
| `\degree` | `x\degree` | abc › アクセント › \degree |
| `\div` | `\frac{a}{b}=a/b=a\div b=ab^{-1}` | abc › 演算 › \div |
| `\divides` | `\divides` | abc › 順序・論理の関係 › \divides |
| `\dotsb` | `\dotsb` | `\ldots` と同じ: ∑∫∈ › 微積 › … |
| `\dotsc` | `\dotsc` | `\ldots` と同じ: ∑∫∈ › 微積 › … |
| `\dotsi` | `\dotsi` | `\ldots` と同じ: ∑∫∈ › 微積 › … |
| `\dotsm` | `\dotsm` | `\ldots` と同じ: ∑∫∈ › 微積 › … |
| `\dotso` | `\dotso` | `\ldots` と同じ: ∑∫∈ › 微積 › … |
| `\fallingdotseq` | `\fallingdotseq` | abc › 似ている・定義 › \fallingdotseq |
| `\gneq` | `\gneq` | abc › 等号・不等号 › \gneq |
| `\hbar` | `\hbar` | abc › 書体・文字 › \hbar |
| `\hookrightarrow` | `\iota:\partial M\hookrightarrow M` | `\to` と同じ: ∑∫∈ › 集合 › ⇒（長押しの 1 番目） |
| `\iiiint` | `\iiiint` | `\iiint` と同じ: ∑∫∈ › 微積 › ∭_V |
| `\ldotp` | `\ldotp` | `\ldots` と同じ: ∑∫∈ › 微積 › … |
| `\lg` | `\lg` | `\log` と同じ: f(x) › 基本 › log |
| `\lneq` | `\lneq` | abc › 等号・不等号 › \lneq |
| `\lrcorner` | `X\lrcorner\alpha` | ∑∫∈ › 微分形式 › ι_X（長押しの 1 番目） |
| `\mathbb{K}` | `\mathbb{K}` | abc › 黒板太字 𝔸 › \mathbb{K} |
| `\mathellipsis` | `\mathellipsis` | abc › 点・区切り › \mathellipsis |
| `\mathtt` | `\mathtt{a}` | abc › 書体・文字 › 𝙰 |
| `\mod` | `a\equiv b\mod n` | f(x) › 整数 › mod　ほか 6 |
| `\nearrow` | `x\nearrow a` | ∑∫∈ › 微積 › lim（長押しの 2 番目） |
| `\ngeq` | `\ngeq` | abc › 等号・不等号 › \ngeq |
| `\ngtr` | `\ngtr` | abc › 等号・不等号 › \ngtr |
| `\nleftrightarrow` | `\nleftrightarrow` | abc › 矢印（その他） › \nleftrightarrow |
| `\nleq` | `\nleq` | abc › 等号・不等号 › \nleq |
| `\nless` | `\nless` | abc › 等号・不等号 › \nless |
| `\nor` | `\nor` | abc › 演算（論理など） › \nor |
| `\overbrace` | `\overbrace{…}^{…}` | abc › 括弧・分数・根号 › ⏞ |
| `\pounds` | `\pounds_X` | abc › 図形・その他 › \pounds |
| `\searrow` | `x\searrow a` | ∑∫∈ › 微積 › lim（長押しの 1 番目） |
| `\supseteq` | `\supseteq` | ∑∫∈ › 集合 › ⊆（長押しの 4 番目）　ほか 1 |
| `\supsetneq` | `\supsetneq` | abc › 集合・論理 › \supsetneq |
| `\triangleq` | `\triangleq` | abc › 似ている・定義 › \triangleq |
| `\underbrace` | `\underbrace{…}_{…}` | abc › 括弧・分数・根号 › ⏟ |
| `\varinjlim` | `\varinjlim_nX_n` | ∑∫∈ › 無限と p 進 › 0→A→B→C→0（長押しの 2 番目） |
| `\veebar` | `\veebar` | abc › 演算（論理など） › \veebar　ほか 1 |

## 名前（414 個）

| 記法 | 例 | 入れ口 |
|---|---|---|
| tr | `\operatorname{tr}` | 行列 › 演算 › tr　ほか 2 |
| rank | `\operatorname{rank}` | 行列 › 演算 › rank　ほか 8 |
| span | `\mathrm{span}` | ∑∫∈ › ベクトル › Im（長押しの 1 番目）　ほか 5 |
| ord | `\operatorname{ord}_D` | f(x) › 式変形 › Res（長押しの 1 番目）　ほか 3 |
| Re | `\operatorname{Re}` | abc › 書体・文字 › \Re　ほか 1 |
| Im | `\operatorname{Im}` | abc › 書体・文字 › \Im　ほか 4 |
| mod | `\operatorname{mod}` | f(x) › 整数 › mod　ほか 6 |
| int | `\operatorname{int}` | ∑∫∈ › 微積 › ∫dx　ほか 58 |
| lcm | `\operatorname{lcm}` | f(x) › 整数 › lcm　ほか 1 |
| Res | `\operatorname{Res}(f,0)` | f(x) › 式変形 › Res　ほか 1 |
| otherwise | `\text{otherwise}` | ∑∫∈ › 微積 › {⋮　ほか 1 |
| adj | `\operatorname{adj}(A)` | 行列 › 演算 › det（長押しの 2 番目）　ほか 1 |
| im | `\operatorname{im}` | ∑∫∈ › 数論 › ker f（長押しの 1 番目）　ほか 2 |
| Log | `\operatorname{Log}` | f(x) › 複素数 › logₐ（長押しの 1 番目） |
| Arg | `\operatorname{Arg}` | f(x) › 複素数 › arg（長押しの 1 番目） |
| diag | `D=\operatorname{diag}(2,8)` | 行列 › 図と分解 › diag　ほか 1 |
| Exp | `X\sim\mathrm{Exp}(\lambda)` | f(x) › 乱数 › X∼Exp |
| id | `g\circ f=\operatorname{id}` | ∑∫∈ › 微積 › f∘g（長押しの 1 番目） |
| Cov | `\operatorname{Cov}(P)` | f(x) › 乱数 › 𝔼[X]（長押しの 5 番目）　ほか 1 |
| H | `\mathrm H` | f(x) › 整数 › ₙCᵣ（長押しの 2 番目）　ほか 1 |
| Poisson | `\operatorname{Poisson}(t^2)` | f(x) › 乱数 › X∼Bin（長押しの 2 番目） |
| Cont | `\mathrm{Cont}` | 行で自分で付ける名前 |
| Inj | `\mathrm{Inj}` | 行で自分で付ける名前 |
| Hom | `T\in\operatorname{Hom}(V,W)` | 行列 › 空間と写像 › T:V→W（長押しの 3 番目） |
| sgn | `\operatorname{sgn}` | 行列 › 置換と成分・縮約 › σ=(1 2 3)（長押しの 5 番目）　ほか 3 |
| Cong | `\operatorname{Cong}\left(m,2,3\right)` | 行で自分で付ける名前 |
| Group | `\operatorname{Group}\left(\mathbb R,xy,1\right)` | 行で自分で付ける名前 |
| dom | `\operatorname{dom}f` | ∑∫∈ › 集合 › f:A→B（長押しの 1 番目） |
| in | `I=(4)\text{ in }R` | ∑∫∈ › 集合 › ∈　ほか 152 |
| locus | `\operatorname{locus}` | 行列 › 作図 › 軌跡 |
| Bin | `\operatorname{Bin}(n, p)` | f(x) › 乱数 › X∼Bin |
| Conv | `\mathrm{Conv}` | 行で自分で付ける名前 |
| Open | `\mathrm{Open}` | 行で自分で付ける名前 |
| argmin | `\operatorname{argmin}_{x\in A}f(x)` | ∑∫∈ › 集合 › f:A→B（長押しの 3 番目） |
| stirling | `\operatorname{stirling}(n,k)` | ∑∫∈ › 数論 › S(n,k) |
| Cauchy | `\operatorname{Cauchy}(x_0, \gamma)` | f(x) › 乱数 › X∼Exp（長押しの 6 番目） |
| Comm | `\mathrm{Comm}(x+y)` | 行で自分で付ける名前 |
| Cvx | `\mathrm{Cvx}` | 行で自分で付ける名前 |
| Dense | `\operatorname{Dense}(\mathbb Z)` | 行で自分で付ける名前 |
| Prime | `\mathrm{Prime}` | 行で自分で付ける名前 |
| mle | `\operatorname{mle}(f)` | f(x) › ブール関数 › mle　ほか 1 |
| orbit | `\operatorname{orbit}` | ∑∫∈ › 漸化式 › orbit₁　ほか 4 |
| Acc | `\operatorname{Acc}\left(S,p\right)` | 行で自分で付ける名前 |
| Alone | `\operatorname{Alone}\left(S,p\right)` | 行で自分で付ける名前 |
| Assoc | `\operatorname{Assoc}\left(xy\right)` | 行で自分で付ける名前 |
| Bdd | `\operatorname{Bdd}\left(g\right)` | 行で自分で付ける名前 |
| BddS | `\operatorname{BddS}\left(p\right)` | 行で自分で付ける名前 |
| Closed | `\operatorname{Closed}\left(S\right)` | 行で自分で付ける名前 |
| Clus | `\operatorname{Clus}\left(p,L\right)` | 行で自分で付ける名前 |
| Comp | `\operatorname{Comp}\left(\mathbb R,S\right)` | 行で自分で付ける名前 |
| Convex | `\operatorname{Convex}\left(S\right)` | 行で自分で付ける名前 |
| Coprime | `\operatorname{Coprime}\left(4,9\right)` | 行で自分で付ける名前 |
| Cpt | `\operatorname{Cpt}\left(S\right)` | 行で自分で付ける名前 |
| Dec | `\operatorname{Dec}\left(g\right)` | 行で自分で付ける名前 |
| Der | `\operatorname{Der}\left(k,0,0\right)` | 行で自分で付ける名前 |
| Diff | `\operatorname{Diff}\left(g,a,1,1,a\right)` | 行で自分で付ける名前 |
| Dist | `\operatorname{Dist}\left(g\right)` | 行で自分で付ける名前 |
| Divides | `\operatorname{Divides}\left(4,6\right)` | 行で自分で付ける名前 |
| EigVal | `\operatorname{EigVal}\left(S,k\right)` | 行で自分で付ける名前 |
| EigVec | `\operatorname{EigVec}\left(S,\left(1,c\right)\right)` | 行で自分で付ける名前 |
| Eqv | `\operatorname{Eqv}\left(\left[-c,c\right],S\right)` | 行で自分で付ける名前 |
| Even | `\operatorname{Even}\left(g\right)` | 行で自分で付ける名前 |
| Fix | `\operatorname{Fix}\left(g,a\right)` | 行で自分で付ける名前 |
| Idem | `\operatorname{Idem}\left(g\right)` | 行で自分で付ける名前 |
| Inc | `\operatorname{Inc}\left(g\right)` | 行で自分で付ける名前 |
| IncS | `\operatorname{IncS}\left(p\right)` | 行で自分で付ける名前 |
| Indep | `\operatorname{Indep}\left(\left(2,1\right),\left(1,c\right)\right)` | 行で自分で付ける名前 |
| IndepP | `\operatorname{IndepP}\left(\frac{x+y}{4}\right)` | 行で自分で付ける名前 |
| Invo | `\operatorname{Invo}\left(g\right)` | 行で自分で付ける名前 |
| IsSup | `\operatorname{IsSup}\left(S,M\right)` | 行で自分で付ける名前 |
| LSup | `\operatorname{LSup}\left(p,L\right)` | 行で自分で付ける名前 |
| Largest | `\operatorname{Largest}\left(S,M\right)` | 行で自分で付ける名前 |
| Lim | `\operatorname{Lim}\left(g,1,L\right)` | 行で自分で付ける名前 |
| Lin | `\operatorname{Lin}\left(g\right)` | 行で自分で付ける名前 |
| Lip | `\operatorname{Lip}\left(g,L\right)` | 行で自分で付ける名前 |
| LocMax | `\operatorname{LocMax}\left(g,a\right)` | 行で自分で付ける名前 |
| Mean | `\operatorname{Mean}\left(g,m\right)` | 行で自分で付ける名前 |
| Metric | `\operatorname{Metric}\left(x-y\right)` | 行で自分で付ける名前 |
| ON | `\operatorname{ON}\left(\left(0,1\right),\left(1,0\right)\right)` | 行で自分で付ける名前 |
| Odd | `\operatorname{Odd}\left(g\right)` | 行で自分で付ける名前 |
| Onto | `\operatorname{Onto}\left(x^2,\left[-1,2\right],\left[0,c\right]\right)` | 行で自分で付ける名前 |
| Ord | `\operatorname{Ord}\left(\left[c,2\right],S\right)` | 行で自分で付ける名前 |
| Orth | `\operatorname{Orth}\left(\left(2,1\right),\left(c,2\right)\right)` | 行で自分で付ける名前 |
| Per | `\operatorname{Per}\left(h,1\right)` | 行で自分で付ける名前 |
| Perfect | `\operatorname{Perfect}\left(m\right)` | 行で自分で付ける名前 |
| PosDef | `\operatorname{PosDef}\left(S\right)` | 行で自分で付ける名前 |
| Surj | `\operatorname{Surj}\left(g\right)` | 行で自分で付ける名前 |
| Symm | `\operatorname{Symm}\left(S\right)` | 行で自分で付ける名前 |
| Tends | `\operatorname{Tends}\left(g,L\right)` | 行で自分で付ける名前 |
| UB | `\operatorname{UB}\left(S,M\right)` | 行で自分で付ける名前 |
| UC | `\operatorname{UC}\left(g\right)` | 行で自分で付ける名前 |
| Unif | `\operatorname{Unif}\left(h,\left[0,c\right]\right)` | 行で自分で付ける名前 |
| Unit | `\operatorname{Unit}\left(xy,1\right)` | 行で自分で付ける名前 |
| table | `\operatorname{table}(K)` | f(x) › 表・系・多値・有限の位相 › table　ほか 1 |
| cl | `\operatorname{cl}A` | ∑∫∈ › 集合 › Ā（長押しの 1 番目）　ほか 4 |
| disc | `\operatorname{disc}_t` | ∑∫∈ › 数論 › disc　ほか 2 |
| sign | `\operatorname{sign}` | f(x) › 整数 › sign |
| walsh | `\operatorname{walsh}(f)` | f(x) › ブール関数 › walsh　ほか 2 |
| eig | `\operatorname{eig}` | 行列 › 演算 › eig　ほか 2 |
| hull | `\operatorname{hull}(P)` | f(x) › データ・複素曲線 › hull |
| invertible | `\operatorname{invertible}(Q)` | 行列 › 演算 › rank（長押しの 1 番目）　ほか 1 |
| vol | `\mathrm{vol}` | ∑∫∈ › 微分形式 › vol |
| argmax | `\operatorname{argmax}` | ∑∫∈ › 集合 › f:A→B（長押しの 4 番目） |
| entropy | `\operatorname{entropy}` | f(x) › ブール関数 › entropy |
| gramschmidt | `\operatorname{gramschmidt}` | 行列 › 線形代数 › gramschmidt　ほか 2 |
| luk | `\operatorname{luk}` | f(x) › 表・系・多値・有限の位相 › luk |
| mid | `\operatorname{mid}(A,B)` | ∑∫∈ › 数論 › d∣n　ほか 99 |
| Inf | `\operatorname{Inf}(f)` | f(x) › ブール関数 › Inf（長押しの 1 番目）　ほか 1 |
| d | `\text{d}t` | `\int` と同じ: ∑∫∈ › 微積 › ∫dx |
| gen | `\operatorname{gen}` | f(x) › 束と代数 › gen　ほか 4 |
| hdist | `\operatorname{hdist}(p,q)` | f(x) › 双曲幾何 › hdist |
| proj | `\operatorname{proj}_uv` | 行列 › 図と分解 › gramschmidt（長押しの 3 番目） |
| Geom | `\operatorname{Geom}(p)` | f(x) › 乱数 › X∼Bin（長押しの 3 番目） |
| L | `\left(\frac ap\right)_{\mathrm L}` | ∑∫∈ › 数論 › 素数?（長押しの 2 番目） |
| Var | `\operatorname{Var}(X)` | f(x) › 乱数 › 𝔼[X]（長押しの 3 番目） |
| area | `\operatorname{area}(A)` | 行列 › 外積代数 › ∧（長押しの 2 番目） |
| atoms | `\operatorname{atoms}(K)` | f(x) › 束と代数 › atoms　ほか 2 |
| dist | `\operatorname{dist}(A,B)` | ∑∫∈ › 集合 › ∪（長押しの 8 番目）　ほか 1 |
| polar | `\operatorname{polar}` | ∑∫∈ › 集合 › ∪（長押しの 6 番目）　ほか 1 |
| qr | `\operatorname{qr}_Q(A)` | 行列 › 図と分解 › qr |
| quantile | `\operatorname{quantile}(L,p)` | f(x) › 乱数 › quantile |
| Brown | `W_t \sim \operatorname{Brown}` | f(x) › 乱数 › Wₜ∼Brown　ほか 1 |
| P | `\mathrm{P}(x,y)` | f(x) › 整数 › ₙCᵣ（長押しの 1 番目）　ほか 1 |
| conv | `\operatorname{conv}P+D` | ∑∫∈ › 集合 › ∪（長押しの 3 番目） |
| frame | `\operatorname{frame}(f, a)` | f(x) › 発展・構造・様相 › frame |
| hasse | `\operatorname{hasse}(K)` | f(x) › 束と代数 › hasse　ほか 2 |
| ideals | `\operatorname{ideals}(K)` | f(x) › 集合の世界・集合の代数 › ideals　ほか 1 |
| ind | `\operatorname{ind}(c,0)` | f(x) › 式変形 › ind |
| meet | `\operatorname{meet}(A,B,C,D)` | 行列 › 作図 › meet（長押しの 1 番目）　ほか 1 |
| termpolygon | `\operatorname{termpolygon}(f, z_0)` | f(x) › データ・複素曲線 › termpolygon（長押しの 1 番目）　ほか 1 |
| vec | `\operatorname{vec}(A)` | ∑∫∈ › ベクトル › v⃗　ほか 10 |
| Pf | `\operatorname{Pf}(A)` | 行列 › 外積代数 › Pf　ほか 1 |
| Stab | `\operatorname{Stab}(f)` | ∑∫∈ › 数論 › G↷X（長押しの 2 番目）　ほか 2 |
| Tr | `\operatorname{Tr}` | ∑∫∈ › 環・体・加群 › ℚ(√d)（長押しの 3 番目）　ほか 1 |
| Up | `\operatorname{Up}(W,R)` | f(x) › 発展・構造・様相 › Up(W,R)　ほか 1 |
| bdd | `\operatorname{bdd}(f)` | f(x) › ブール関数 › bdd（長押しの 1 番目）　ほか 1 |
| cells | `\operatorname{cells}(S,h)` | f(x) › 表・系・多値・有限の位相 › cells |
| div | `\operatorname{div}` | abc › 演算 › \div |
| dominant | `\operatorname{dominant}(f)` | f(x) › データ・複素曲線 › dominant　ほか 1 |
| escape | `\operatorname{escape}(z_0,N)` | f(x) › 反復 › escape |
| ext | `\operatorname{ext}A` | ∑∫∈ › 集合 › ext　ほか 1 |
| fourier | `\operatorname{fourier}(f,N)` | f(x) › 曲面・級数 › fourier　ほか 1 |
| hpolygon | `\operatorname{hpolygon}` | f(x) › 双曲幾何 › hpolygon |
| ifs | `\operatorname{ifs}(f,g,h,n)` | f(x) › フラクタル › ifs　ほか 1 |
| length | `\operatorname{length}(L)` | f(x) › 乱数 › quantile（長押しの 6 番目） |
| lsystem | `\operatorname{lsystem}` | f(x) › フラクタル › lsystem |
| minpoly | `\operatorname{minpoly}(A)` | 行列 › 図と分解 › charpoly（長押しの 1 番目）　ほか 1 |
| newton | `\operatorname{newton}(f,N)` | f(x) › 基本 › newton（長押しの 3 番目）　ほか 7 |
| sn | `\operatorname{sn}(u,m)` | `\operatorname{jacobiSN}` と同じ: 特殊 › 超幾何・楕円 › sn(u,m) |
| tiling | `\operatorname{tiling}(p,q)` | f(x) › 双曲幾何 › tiling　ほか 1 |
| transitions | `\operatorname{transitions}(G)` | f(x) › ブール関数 › transitions |
| ub | `\operatorname{ub}(S)` | ∑∫∈ › 極限・上限 › ub |
| B | `\mathrm B(2,3)` | `\operatorname{Bin}` と同じ: f(x) › 乱数 › X∼Bin |
| PV | `\mathrm{PV}\int_0^1 \frac{dt}{t}` | ∑∫∈ › 微積 › ∫ₐᵇ（長押しの 1 番目）　ほか 1 |
| anf | `\operatorname{anf}(f)` | f(x) › ブール関数 › anf |
| apollonius | `\operatorname{apollonius}(n)` | f(x) › フラクタル › apollonius　ほか 1 |
| cantor | `\operatorname{cantor}(x)` | ∑∫∈ › 分割とリーマン和 › ∫f d(g)（長押しの 4 番目） |
| centroid | `\operatorname{centroid}(A,B,C)` | 行列 › 作図 › 重心 |
| cube | `\operatorname{cube}(f)` | f(x) › ブール関数 › cube |
| diagonalize | `\operatorname{diagonalize}` | 行列 › 線形代数 › diagonalize　ほか 2 |
| envelope | `\operatorname{envelope}` | 行列 › 作図 › 包絡線 |
| epi | `\mathrm{epi}` | ∑∫∈ › 集合 › epi |
| erf | `\operatorname{erf}` | 特殊 › ゼータ・erf › erf |
| fit | `\operatorname{fit}(P,ax+b)` | f(x) › データ・複素曲線 › fit |
| hline | `\operatorname{hline}(p,q)` | f(x) › 双曲幾何 › hline |
| jordan | `\operatorname{jordan}` | 行列 › 図と分解 › jordanblocks（長押しの 1 番目）　ほか 1 |
| mean | `\operatorname{mean}(D)` | f(x) › 乱数 › quantile（長押しの 4 番目） |
| median | `\operatorname{median}(X)` | f(x) › 乱数 › quantile（長押しの 1 番目） |
| nullity | `\operatorname{nullity}M` | 行列 › 演算 › ker（長押しの 1 番目） |
| osc | `\operatorname{osc}(f,A)` | ∑∫∈ › 分割とリーマン和 › ω_f（長押しの 2 番目） |
| prime | `\prod_{p\text{ prime}}` | abc › アクセント › \prime　ほか 3 |
| spectrum | `\operatorname{spectrum}(f)` | f(x) › 発展・構造・様相 › spectrum |
| spline | `\operatorname{spline}(P)` | f(x) › データ・複素曲線 › spline |
| Cl | `\operatorname{Cl}(A)` | ∑∫∈ › 数論 › Z(G)（長押しの 4 番目）　ほか 2 |
| F=F+F--F+F | `\text{F=F+F--F+F}` | f(x) › フラクタル › lsystem |
| He | `\operatorname{He}_k` | f(x) › 乱数 › κ₃(X)（長押しの 4 番目） |
| Li | `\operatorname{Li}_s` | `\operatorname{polylog}` と同じ: 特殊 › ゼータ・erf › Liₛ(z) |
| Sing | `\operatorname{Sing}(f)` | ∑∫∈ › 数論 › disc（長押しの 3 番目） |
| a.e. | `f=g\ \text{a.e.}` | ∑∫∈ › 測度 › f=g a.e.　ほか 1 |
| act | `\operatorname{act}(S,f)` | f(x) › 発展・構造・様相 › act |
| amoeba | `\operatorname{amoeba}(f)` | f(x) › データ・複素曲線 › amoeba |
| arsinh | `\operatorname{arsinh}(1/x)` | `\operatorname{arcsinh}` と同じ: 特殊 › その他 › arcsinh |
| artanh | `\operatorname{artanh}(1/x)` | `\operatorname{arctanh}` と同じ: 特殊 › その他 › arctanh |
| atan2 | `\operatorname{atan2}(y,x)` | f(x) › 複素数 › arg（長押しの 2 番目） |
| circumcenter | `\operatorname{circumcenter}` | 行列 › 作図 › 外心 |
| cobweb | `\operatorname{cobweb}(a_0,N)` | ∑∫∈ › 漸化式 › cobweb　ほか 1 |
| cond | `\operatorname{cond}(M)` | 行列 › 演算 › σₘᵢₙ（長押しの 4 番目）　ほか 1 |
| contractionorder | `\operatorname{contractionorder}(A,B,C)` | 行列 › 置換と成分・縮約 › contractionorder |
| converge | `\operatorname{converge}` | f(x) › 反復 › converge |
| crit | `\operatorname{crit}f` | ∑∫∈ › 極限・上限 › crit |
| diam | `\operatorname{diam}(A)` | ∑∫∈ › 集合 › ∪（長押しの 7 番目） |
| dn | `\operatorname{dn}^2+m\operatorname{sn}^2=1` | `\operatorname{jacobiDN}` と同じ: 特殊 › 超幾何・楕円 › dn(u,m) |
| ecdf | `\operatorname{ecdf}(L,x)` | f(x) › 乱数 › quantile（長押しの 3 番目） |
| einsum | `\operatorname{einsum}("ij,jk->ik",A,B)` | 行列 › テンソル › Σₖ Tᵢⱼₖwₖ（長押しの 2 番目） |
| embeddings | `\operatorname{embeddings}(\alpha^n)` | 行列 › 添字の共有と素数の大きさ › embeddings |
| hangle | `\operatorname{hangle}` | f(x) › 双曲幾何 › hangle |
| interp | `\operatorname{interp}(P)` | f(x) › データ・複素曲線 › interp |
| iqr | `\operatorname{iqr}(X)` | f(x) › 乱数 › quantile（長押しの 2 番目） |
| iterate | `\operatorname{iterate}` | f(x) › 反復 › iterate |
| lb | `\operatorname{lb}` | ∑∫∈ › 極限・上限 › lb |
| lk | `\operatorname{lk}(\alpha,\beta)` | f(x) › 曲面・級数 › lk |
| lowrank | `\operatorname{lowrank}(A,k)` | 行列 › 図と分解 › qr（長押しの 4 番目）　ほか 1 |
| maximal | `\operatorname{maximal}(S)` | ∑∫∈ › 極限・上限 › maximal |
| network | `\operatorname{network}(ABC)` | 行列 › 置換と成分・縮約 › network　ほか 4 |
| odd | `i\text{ odd}` | `\text{ が奇数}` と同じ: ∑∫∈ › 論理・定義 › ならば（長押しの 6 番目） |
| orthocenter | `\operatorname{orthocenter}` | 行列 › 作図 › 外心（長押しの 2 番目） |
| orthogonalize | `\operatorname{orthogonalize}(\dots)` | 行列 › 図と分解 › gramschmidt（長押しの 1 番目） |
| reflect | `\operatorname{reflect}(P,A)` | 行列 › 作図 › reflect |
| stationary | `\operatorname{stationary}(P)` | 行列 › 図と分解 › stationary |
| supp | `\operatorname{supp}f` | ∑∫∈ › 集合 › f:A→B（長押しの 5 番目） |
| svd | `\operatorname{svd}_\Sigma(A)` | 行列 › 図と分解 › qr（長押しの 1 番目） |
| weierstrass | `\operatorname{weierstrass}(f,g)` | f(x) › 曲面・級数 › weierstrass |
| Area | `\operatorname{Area}(F(D))` | `\operatorname{area}` と同じ: 行列 › 外積代数 › ∧（長押しの 2 番目） |
| Ber | `\operatorname{Ber}(p)` | f(x) › 乱数 › X∼Bin（長押しの 1 番目） |
| Beta | `\operatorname{Beta}(a, b)` | f(x) › 乱数 › X∼Exp（長押しの 2 番目） |
| Bool | `\operatorname{Bool}(B)` | 行で自分で付ける名前 |
| F | `\operatorname{lsystem}\left(\text{F},\ \text{F=F+F--F+F},\ 60^{\circ},\ n\right)` | f(x) › フラクタル › lsystem |
| Gr | `\operatorname{Gr}(M)` | 行で自分で付ける名前 |
| J | `\left(\frac an\right)_{\mathrm J}` | ∑∫∈ › 数論 › 素数?（長押しの 3 番目） |
| Ln | `\operatorname{Ln}z` | `\operatorname{Log}` と同じ: f(x) › 複素数 › logₐ（長押しの 1 番目） |
| Mon | `\operatorname{Mon}(\gamma_1)` | f(x) › 曲面・級数 › lk（長押しの 2 番目）　ほか 1 |
| NA | `\mathrm{NA}` | ∑∫∈ › 微積 › {⋮（長押しの 1 番目） |
| Sub | `L=\operatorname{Sub}(a,b,c)` | ∑∫∈ › 数論 › ⟨a⟩（長押しの 3 番目）　ほか 1 |
| Sym | `\operatorname{Sym}(T)` | 行列 › テンソル › Sym |
| Taylor | `\operatorname{Taylor}\left(f, x, a, n\right)` | ∑∫∈ › 極限・上限 › Tₙ　ほか 4 |
| Top | `\operatorname{Top}(X)` | f(x) › 表・系・多値・有限の位相 › Top(X)　ほか 2 |
| Vol | `\operatorname{Vol}_2(P)` | `\iiint` と同じ: ∑∫∈ › 微積 › ∭_V |
| absorb | `\operatorname{absorb}(P)` | 行列 › 図と分解 › stationary（長押しの 1 番目） |
| absorbtime | `\operatorname{absorbtime}(P)` | 行列 › 図と分解 › stationary（長押しの 2 番目） |
| ac | `\nu_{\mathrm{ac}}(A)` | ∑∫∈ › 測度 › dν/dμ（長押しの 4 番目） |
| arcosh | `\operatorname{arcosh}` | `\operatorname{arccosh}` と同じ: 特殊 › その他 › arccosh |
| bezier | `\operatorname{bezier}(P)` | f(x) › データ・複素曲線 › bezier |
| bifurcation | `\operatorname{bifurcation}(f,a_0,p,q)` | ∑∫∈ › 漸化式 › 分岐図　ほか 1 |
| box | `\in\mathcal T_{\mathrm{box}}` | ∑∫∈ › 無限と p 進 › ∏₁^∞ X（長押しの 2 番目） |
| cn | `\operatorname{sn}^2+\operatorname{cn}^2=1` | `\operatorname{jacobiCN}` と同じ: 特殊 › 超幾何・楕円 › cn(u,m) |
| coamoeba | `\operatorname{coamoeba}(f)` | f(x) › データ・複素曲線 › coamoeba |
| cuts | `\operatorname{cuts}(Y,U)` | 行列 › 添字の共有と素数の大きさ › cuts　ほか 1 |
| dR | `H^1_{\mathrm{dR}}(M)` | ∑∫∈ › 微分形式 › H¹ |
| delaunay | `\operatorname{delaunay}(P)` | f(x) › データ・複素曲線 › delaunay |
| descent | `\operatorname{descent}(f,p,h,n)` | f(x) › 発展・構造・様相 › descent |
| divide | `\operatorname{divide}(A,B,m,n)` | 行列 › 作図 › 内分 |
| epicycles | `\operatorname{epicycles}(\gamma(t),N,\tau)` | f(x) › 曲面・級数 › epicycles |
| ess\,sup | `\operatorname{ess\,sup}_{[0,1]}f` | ∑∫∈ › 測度 › f=g a.e.（長押しの 2 番目） |
| expand | `\operatorname{expand}\left(f\left(x+2\right)\right)` | f(x) › 式変形 › expand |
| f.p. | `\mathrm{f.p.}\int_0^2x^{-3/2}\,dx` | ∑∫∈ › 微積 › ∫ₐᵇ（長押しの 2 番目）　ほか 1 |
| factor | `\operatorname{factor}\left(x^4-1\right)` | f(x) › 式変形 › factor |
| filters | `\operatorname{filters}(K)` | f(x) › 集合の世界・集合の代数 › ideals（長押しの 1 番目） |
| foot | `\operatorname{foot}(P,A,B)` | 行列 › 作図 › foot |
| fsm | `\operatorname{fsm}` | ∑∫∈ › 論理・定義 › fsm |
| geodesic | `\operatorname{geodesic}(\varphi,p,q)` | f(x) › 曲面・級数 › tube（長押しの 5 番目） |
| grad | `\operatorname{grad}` | `\nabla` と同じ: abc › 書体・文字 › \nabla |
| hcircle | `\operatorname{hcircle}(c,r)` | f(x) › 双曲幾何 › hcircle |
| hodge | `\operatorname{hodge}(K)` | 行列 › 置換と成分・縮約 › eᴬeᴮ（長押しの 4 番目） |
| i.i.d. | `\text{i.i.d.}` | `\mathrm{iid}` と同じ: f(x) › 乱数 › X∼N（長押しの 2 番目） |
| incenter | `\operatorname{incenter}` | 行列 › 作図 › 外心（長押しの 1 番目） |
| incidence | `\operatorname{incidence}(K,1)` | 行列 › 置換と成分・縮約 › eᴬeᴮ（長押しの 5 番目） |
| is invertible | `\text{ is invertible}` | `\text{ は可逆}` と同じ: 行列 › 演算 › rank（長押しの 5 番目） |
| isprime | `\operatorname{isprime}` | ∑∫∈ › 数論 › 素数? |
| lstsq | `\operatorname{lstsq}(A,b)` | 行列 › 図と分解 › gramschmidt（長押しの 4 番目） |
| maj | `\operatorname{maj}(x,y,z)` | f(x) › ブール関数 › maj |
| mandelbulb | `\operatorname{mandelbulb}\left(p\right)` | f(x) › フラクタル › mandelbulb |
| matpow | `\operatorname{matpow}(A)` | 行列 › 図と分解 › charpoly（長押しの 3 番目） |
| mesh | `\operatorname{mesh}(\Delta)` | ∑∫∈ › 分割とリーマン和 › mesh |
| minterms | `\operatorname{minterms}(…)` | ∑∫∈ › 論理・定義 › Σm |
| mohr | `\operatorname{mohr}(\sigma,n)` | 行列 › 置換と成分・縮約 › softmax（長押しの 3 番目） |
| neumann | `\operatorname{neumann}(A)` | 行列 › 図と分解 › charpoly（長押しの 5 番目） |
| null | `\operatorname{null}A` | `\operatorname{nullity}` と同じ: 行列 › 演算 › ker（長押しの 1 番目） |
| orbitpoints | `\operatorname{orbitpoints}(a_0,N)` | ∑∫∈ › 漸化式 › 点₁　ほか 2 |
| p.v. | `\mathrm{p.v.}` | `\operatorname{PV}` と同じ: ∑∫∈ › 微積 › ∫ₐᵇ（長押しの 1 番目） |
| partition | `\operatorname{partition}([0,1],n)` | ∑∫∈ › 分割とリーマン和 › partition |
| pinv | `\operatorname{pinv}(A)` | 行列 › 図と分解 › pinv |
| rkorder | `\operatorname{rkorder}(A,b)` | 行列 › 置換と成分・縮約 › eᴬeᴮ（長押しの 3 番目） |
| rot | `\operatorname{rot}` | `\nabla` と同じ: abc › 書体・文字 › \nabla |
| rotate | `\operatorname{rotate}(P,A,\theta)` | 行列 › 作図 › rotate |
| schmidt | `\operatorname{schmidt}(\psi)` | 行列 › 置換と成分・縮約 › softmax（長押しの 5 番目） |
| share | `\operatorname{share}(\{P,Q,R\},2)` | 行列 › 添字の共有と素数の大きさ › share　ほか 1 |
| softmax | `\operatorname{softmax}(S)V` | 行列 › 置換と成分・縮約 › softmax |
| std | `\operatorname{std}(X)` | f(x) › 乱数 › 𝔼[X]（長押しの 8 番目） |
| surface | `\operatorname{surface}\left(aba^{-1}b^{-1}\right)` | f(x) › 曲面・級数 › surface |
| symform | `\operatorname{symform}(T)` | 行列 › テンソルの階数 › T ↔ f |
| taylor | `\operatorname{taylor}(f,x,a,n)` | `\operatorname{Taylor}` と同じ: ∑∫∈ › 極限・上限 › Tₙ |
| top | `\operatorname{top}_X(B)` | f(x) › 表・系・多値・有限の位相 › (X,T)（長押しの 3 番目）　ほか 1 |
| tube | `\operatorname{tube}(\gamma,r)` | f(x) › 曲面・級数 › tube |
| ultrafilters | `\operatorname{ultrafilters}(K)` | f(x) › 集合の世界・集合の代数 › ultrafilters |
| var | `\operatorname{var}(D)` | f(x) › 乱数 › quantile（長押しの 5 番目） |
| voronoi | `\operatorname{voronoi}(P)` | f(x) › データ・複素曲線 › voronoi |
| width | `\operatorname{width}(A)` | ∑∫∈ › 集合 › ∪（長押しの 5 番目） |
| -a.e. | `f=g\ \mu\text{-a.e.}` | `\text{a.e.}` と同じ: ∑∫∈ › 測度 › f=g a.e. |
| Ai | `\operatorname{Bi}(z) = e^{i\pi/6}\operatorname{Ai}(z\omega) + e^{-i\pi/6}\operatorname{Ai} …` | `\operatorname{airyAi}` と同じ: 特殊 › ベッセル › Ai(z) |
| Alt | `\operatorname{Alt}(T)` | 行列 › テンソル › Sym（長押しの 1 番目） |
| BM | `\operatorname{BM}` | `\operatorname{Brown}` と同じ: f(x) › 乱数 › Wₜ∼Brown |
| Bd | `\operatorname{Bd}` | `\partial` と同じ: abc › 書体・文字 › \partial |
| Bi | `\operatorname{Bi}(z) = e^{i\pi/6}\operatorname{Ai}(z\omega) + e^{-i\pi/6}\operatorname{Ai} …` | `\operatorname{airyBi}` と同じ: 特殊 › ベッセル › Bi(z) |
| C | `{}_n\mathrm{C}_r` | f(x) › 整数 › ₙCᵣ　ほか 1 |
| Corr | `\operatorname{Corr}` | `\rho` と同じ: abc › ギリシャ文字 › \rho |
| Cum | `\operatorname{Cum}(X, Y, Z)` | `\kappa` と同じ: abc › ギリシャ文字 › \kappa |
| Det | `\operatorname{Det}(T)` | 行列 › テンソルの階数 › Det T |
| Eig | `\operatorname{Eig}` | `\operatorname{eig}` と同じ: 行列 › 演算 › eig |
| FP | `\operatorname{FP}` | `\operatorname{f.p.}` と同じ: ∑∫∈ › 微積 › ∫ₐᵇ（長押しの 2 番目） |
| GCD | `\operatorname{GCD}` | `\gcd` と同じ: ∑∫∈ › 数論 › gcd |
| Gamma | `\operatorname{Gamma}(k, \theta)` | abc › ギリシャ大文字 › \Gamma　ほか 9 |
| HG | `\operatorname{HG}(N, K, n)` | f(x) › 乱数 › X∼Bin（長押しの 5 番目） |
| LCM | `\operatorname{LCM}` | `\operatorname{lcm}` と同じ: f(x) › 整数 › lcm |
| LogNormal | `\operatorname{LogNormal}(\mu, \sigma^2)` | f(x) › 乱数 › X∼Exp（長押しの 7 番目） |
| Max | `\operatorname{Max}(R)` | ∑∫∈ › 環・体・加群 › (a) in R（長押しの 4 番目） |
| N | `\operatorname{N}` | `\operatorname{N}` と同じ |
| NB | `\operatorname{NB}(r, p)` | f(x) › 乱数 › X∼Bin（長押しの 4 番目） |
| PP | `N \sim \operatorname{PP}(\lambda)` | f(x) › 乱数 › Xₖ∼（長押しの 1 番目） |
| Pf. | `\mathrm{Pf.}` | `\operatorname{f.p.}` と同じ: ∑∫∈ › 微積 › ∫ₐᵇ（長押しの 2 番目） |
| Po | `X+Y\sim\mathrm{Po}(\lambda+\mu)` | `\operatorname{Poisson}` と同じ: f(x) › 乱数 › X∼Bin（長押しの 2 番目） |
| PoissonProcess | `\operatorname{PoissonProcess}` | `\operatorname{PP}` と同じ: f(x) › 乱数 › Xₖ∼（長押しの 1 番目） |
| Ric | `\operatorname{Ric}` | 行列 › テンソル › g=JᵀJ（長押しの 4 番目） |
| Riem | `\operatorname{Riem}` | `R^i{}_{jkl}` と同じ |
| Spec | `\operatorname{Spec}(R)` | ∑∫∈ › 環・体・加群 › (a) in R（長押しの 3 番目） |
| Weibull | `\operatorname{Weibull}(k, \lambda)` | f(x) › 乱数 › X∼Exp（長押しの 8 番目） |
| Wiener | `\operatorname{Wiener}` | `\operatorname{Brown}` と同じ: f(x) › 乱数 › Wₜ∼Brown |
| a.e. on | `\text{a.e. on }[0,1]` | `\text{a.e.}` と同じ: ∑∫∈ › 測度 › f=g a.e. |
| apart | `\operatorname{apart}\left(\frac{x}{x^2-3x+2}\right)` | f(x) › 式変形 › apart |
| arctan2 | `\operatorname{arctan2}(y,x)` | `\operatorname{atan2}` と同じ: f(x) › 複素数 › arg（長押しの 2 番目） |
| attention | `\operatorname{attention}(Q,K,V,i)` | 行列 › 置換と成分・縮約 › softmax（長押しの 2 番目） |
| bd | `\operatorname{bd} A` | `\partial` と同じ: abc › 書体・文字 › \partial |
| card | `\operatorname{card}(A)` | `\left\|` と同じ |
| catalan | `\operatorname{catalan}` | 特殊 › その他 › G 定数 |
| cbrt | `\operatorname{cbrt}\left(x\right)` | `\sqrt` と同じ: ∑∫∈ › 環・体・加群 › (a) in R（長押しの 6 番目） |
| charpoly | `\operatorname{charpoly}(A)` | 行列 › 図と分解 › charpoly |
| chol | `\operatorname{chol}(A)` | 行列 › 図と分解 › qr（長押しの 3 番目） |
| concat | `\operatorname{concat}(X,Y)` | 行列 › 空間と写像 › ∫dX¹dX²（長押しの 3 番目） |
| converges | `\text{ converges}` | `\text{ は収束}` と同じ: ∑∫∈ › 論理・定義 › 収束 |
| cov | `\operatorname{cov}(P)` | f(x) › データ・複素曲線 › fit（長押しの 3 番目） |
| cp | `\operatorname{cp}(T,2)` | 行列 › テンソルの階数 › cp |
| def | `\stackrel{\mathrm{def}}{=}` | `:\Leftrightarrow` と同じ: abc › 論理 › \iff |
| der | `\operatorname{der}_T(A)` | f(x) › 表・系・多値・有限の位相 › cl_T（長押しの 6 番目） |
| detour | `\operatorname{detour}(P,Q,R)` | 行列 › 添字の共有と素数の大きさ › share（長押しの 5 番目） |
| dft | `\operatorname{dft}(x)` | f(x) › 曲面・級数 › fourier（長押しの 1 番目） |
| divisorSigma | `\operatorname{divisorSigma}(k,n)` | ∑∫∈ › 数論 › σₖ(n)（長押しの 1 番目） |
| dt | `\mathrm{dt}` | `\int` と同じ: ∑∫∈ › 微積 › ∫dx |
| e | `e^x=\exp(x)=\mathrm{e}^x` | `\exp` と同じ: f(x) › 基本 › log（長押しの 2 番目） |
| echelon | `\operatorname{echelon}(A)` | 行列 › 図と分解 › rref（長押しの 1 番目） |
| env | `T_{\text{env}}=20` | 行で自分で付ける名前 |
| ess\,inf | `\operatorname{ess\,inf}f` | ∑∫∈ › 測度 › f=g a.e.（長押しの 4 番目） |
| eulergamma | `\operatorname{eulergamma}` | 特殊 › その他 › γ 定数 |
| extend | `\operatorname{extend}(v_1,v_2)` | 行列 › 空間と写像 › U∩W（長押しの 7 番目） |
| forward | `\operatorname{forward}(\pi,A,B,o)` | f(x) › 乱数 › viterbi（長押しの 1 番目） |
| frac | `\operatorname{frac}(x)` | ∑∫∈ › 方程式 › dx/dt　ほか 50 |
| free | `F=\operatorname{free}(x,y)` | f(x) › 集合の世界・集合の代数 › K/I（長押しの 5 番目） |
| gershgorin | `\operatorname{gershgorin}(A)` | 行列 › 図と分解 › charpoly（長押しの 4 番目） |
| hermite | `\operatorname{hermite}(M)` | 行列 › 図と分解 › jordanblocks（長押しの 4 番目） |
| hosvd | `\operatorname{hosvd}(T)` | 行列 › テンソルの階数 › hosvd |
| hseg | `\operatorname{hseg}\left(p,q\right)` | f(x) › 双曲幾何 › hseg |
| hypo | `\operatorname{hypo}f` | ∑∫∈ › 集合 › epi（長押しの 1 番目） |
| idft | `\operatorname{idft}(x)` | f(x) › 曲面・級数 › fourier（長押しの 2 番目） |
| if | `\text{if }x>0\text{ then }x+\frac1x\ge2` | `\text{ ならば }` と同じ: ∑∫∈ › 論理・定義 › ならば |
| iid | `X_1, \dots, X_n \overset{\mathrm{iid}}{\sim} U(0, 1)` | f(x) › 乱数 › X∼N（長押しの 2 番目）　ほか 1 |
| inertia | `\operatorname{inertia}(A)` | 行列 › 図と分解 › qr（長押しの 5 番目） |
| inv | `\operatorname{inv}_G(2)` | f(x) › 発展・構造・様相 › a⋆ᴳb（長押しの 4 番目） |
| is closed | `\text{ is closed}` | `\text{ は閉集合}` と同じ: ∑∫∈ › 無限と p 進 › コンパクト（長押しの 2 番目） |
| is even | `i\text{ is even}` | `\text{ は偶数}` と同じ: ∑∫∈ › 論理・定義 › 素数（長押しの 1 番目） |
| is irrational | `x\text{ is irrational}` | `\text{ は無理数}` と同じ: ∑∫∈ › 論理・定義 › 素数（長押しの 5 番目） |
| jordanblocks | `\operatorname{jordanblocks}(A)` | 行列 › 図と分解 › jordanblocks |
| lg | `\operatorname{lg}` | `\log` と同じ: f(x) › 基本 › log |
| li | `\pi(x)=\operatorname{li}(x)+O(\sqrt x\ln x)` | 特殊 › 積分 › li(z) |
| linv | `\operatorname{linv}(A)` | 行列 › 図と分解 › rref（長押しの 2 番目） |
| mangoldt | `\operatorname{mangoldt}(n)` | ∑∫∈ › 数論 › Λ(n) |
| maxterms | `\operatorname{maxterms}(…)` | ∑∫∈ › 論理・定義 › ΠM |
| menger | `\operatorname{menger}\left(n\right)` | f(x) › フラクタル › menger |
| minimal | `\operatorname{minimal}(S)` | ∑∫∈ › 極限・上限 › minimal |
| mlrank | `\operatorname{mlrank}(T)=(2,2,2)` | 行列 › テンソルの階数 › T₍₁₎（長押しの 1 番目） |
| modinv | `\operatorname{modinv}(a,m)` | ∑∫∈ › 数論 › a⁻¹ mod m |
| moebius | `\operatorname{moebius}(n)` | ∑∫∈ › 数論 › μ(n) |
| ndim | `\operatorname{ndim}(T)` | 行列 › テンソル › T₁₂₁（長押しの 5 番目） |
| parts | `\operatorname{parts}(T)` | 行列 › 置換と成分・縮約 › parts |
| pauli | `\operatorname{pauli}(A)` | 行列 › 置換と成分・縮約 › parts（長押しの 1 番目） |
| perm | `\operatorname{perm}(A)` | 行列 › 置換と成分・縮約 › Σsgn(σ)Π（長押しの 4 番目） |
| pivotsolve | `\operatorname{pivotsolve}(A,b,d)` | 行列 › 図と分解 › gramschmidt（長押しの 6 番目） |
| places | `\operatorname{places}(\frac{45}{28})` | 行列 › 添字の共有と素数の大きさ › places |
| plu | `\left(X,Y,Z\right)=\operatorname{plu}(A)` | 行列 › 図と分解 › PA=LU（長押しの 5 番目）　ほか 1 |
| posterior | `\operatorname{posterior}(\pi,A,B,o)` | f(x) › 乱数 › viterbi（長押しの 2 番目） |
| powersum | `\operatorname{powersum}(6x^2y)` | 行列 › 置換と成分・縮約 › parts（長押しの 3 番目） |
| pp | `\nu_{\mathrm{pp}}(A)` | ∑∫∈ › 測度 › dν/dμ（長押しの 5 番目） |
| pr | `\operatorname{pr}_1(A)` | ∑∫∈ › 集合 › A×B（長押しの 1 番目） |
| primebigomega | `\operatorname{primebigomega}(n)` | ∑∫∈ › 数論 › Ω(n) |
| primeomega | `\operatorname{primeomega}(n)` | ∑∫∈ › 数論 › ω(n) |
| prod | `\in\mathcal T_{\mathrm{prod}}` | ∑∫∈ › 微積 › Π（長押しの 2 番目）　ほか 15 |
| ran | `\operatorname{ran}f` | ∑∫∈ › 集合 › f:A→B（長押しの 2 番目） |
| rcf | `\operatorname{rcf}(A)` | 行列 › 図と分解 › jordanblocks（長押しの 2 番目） |
| realschur | `\operatorname{realschur}(A)` | 行列 › 図と分解 › 対角化 ℝ（長押しの 6 番目） |
| recurrence | `\operatorname{recurrence}(a_0,32,0.1)` | ∑∫∈ › 漸化式 › 近接網 |
| relations | `\operatorname{relations}(v_1,v_2,v_3)` | 行列 › 空間と写像 › U∩W（長押しの 6 番目） |
| reverse | `\operatorname{reverse}(X)` | 行列 › 空間と写像 › ∫dX¹dX²（長押しの 4 番目） |
| rinv | `\operatorname{rinv}(A)` | 行列 › 図と分解 › rref（長押しの 3 番目） |
| round | `y = X_{\operatorname{round}(x)}` | f(x) › 整数 › round |
| roundsolve | `\operatorname{roundsolve}(A,b,d)` | 行列 › 図と分解 › gramschmidt（長押しの 5 番目） |
| rref | `\operatorname{rref}(A)` | 行列 › 図と分解 › rref |
| s | `\textstyle` | 123・xyz |
| s.t. | `\exists x\in S\text{ s.t. }P` | `\mid` と同じ: ∑∫∈ › 数論 › d∣n |
| sc | `\nu_{\mathrm{sc}}(A)` | ∑∫∈ › 測度 › dν/dμ（長押しの 6 番目） |
| schur | `\operatorname{schur}(A)` | 行列 › 図と分解 › 対角化 ℝ（長押しの 5 番目） |
| shape | `\operatorname{shape}(T)` | 行列 › テンソル › T₁₂₁（長押しの 3 番目） |
| sig | `\operatorname{sig}_{12}(X)` | 行列 › 空間と写像 › ∫dX¹dX²（長押しの 1 番目）　ほか 1 |
| simdiag | `\operatorname{simdiag}(A,B)` | 行列 › 図と分解 › 対角化 ℝ（長押しの 3 番目） |
| size | `\operatorname{size}(T)` | 行列 › テンソル › T₁₂₁（長押しの 4 番目） |
| smith | `\operatorname{smith}(M)` | 行列 › 図と分解 › jordanblocks（長押しの 3 番目） |
| such that | `\text{such that}` | `\mid` と同じ: ∑∫∈ › 数論 › d∣n |
| sym | `D_{\mathrm{sym}}f(a)` | ∑∫∈ › 微分の種類 › D₊f（長押しの 2 番目） |
| symtensor | `\operatorname{symtensor}(x^3+3x^2y)` | 行列 › テンソルの階数 › T ↔ f（長押しの 1 番目） |
| then | `\text{if }x>0\text{ then }x+\frac1x\ge2` | `\text{ ならば }` と同じ: ∑∫∈ › 論理・定義 › ならば |
| totient | `\operatorname{totient}(n)` | ∑∫∈ › 数論 › φ(n) |
| triangularize | `\operatorname{triangularize}(A)` | 行列 › 図と分解 › 対角化 ℝ（長押しの 2 番目） |
| tt | `\operatorname{tt}(T)` | 行列 › テンソルの階数 › tt |
| ttrank | `\operatorname{ttrank}(T)` | 行列 › テンソルの階数 › tt（長押しの 1 番目） |
| twoerrors | `\operatorname{twoerrors}(Y^{\otimes n},Z,G,L)` | 行列 › 添字の共有と素数の大きさ › cuts（長押しの 4 番目） |
| unif. | `(\text{unif.})` | `\rightrightarrows` と同じ: abc › 矢印（その他） › \rightrightarrows |
| viterbi | `\operatorname{viterbi}(\pi,A,B,o)` | f(x) › 乱数 › viterbi |
| volume | `\operatorname{volume}(A)` | `\iiint` と同じ: ∑∫∈ › 微積 › ∭_V |

## 言葉の文（141 個）

| 記法 | 例 | 入れ口 |
|---|---|---|
| は | `T\text{ は }X\text{ の位相}` | f(x) › 表・系・多値・有限の位相 › (X,T)（長押しの 7 番目）　ほか 25 |
| は開集合 | `U\text{ は開集合}` | ∑∫∈ › 無限と p 進 › コンパクト（長押しの 1 番目） |
| が偶数 | `A_n=\begin{cases}[0,2]&n\text{ が偶数}\\ [1,3]&n\text{ が奇数}\end{cases}` | ∑∫∈ › 論理・定義 › ならば（長押しの 5 番目） |
| が奇数 | `A_n=\begin{cases}[0,2]&n\text{ が偶数}\\ [1,3]&n\text{ が奇数}\end{cases}` | ∑∫∈ › 論理・定義 › ならば（長押しの 6 番目） |
| は収束 | `a_n\text{ は収束}` | ∑∫∈ › 論理・定義 › 収束 |
| は単射 | `c\text{ は単射}` | ∑∫∈ › 集合 › f は 単射 |
| は閉集合 | `F\text{ は閉集合}` | ∑∫∈ › 無限と p 進 › コンパクト（長押しの 2 番目） |
| は連結 | `S\text{ は連結}` | ∑∫∈ › 無限と p 進 › コンパクト（長押しの 4 番目） |
| は全射 | `f\text{ は全射}` | ∑∫∈ › 集合 › f は 単射（長押しの 1 番目） |
| はコンパクト | `\text{ はコンパクト}` | ∑∫∈ › 無限と p 進 › コンパクト |
| は連続 | `f\text{ は連続}` | ∑∫∈ › 集合 › f は 単射（長押しの 6 番目） |
| は素数 | `p\text{ は素数}` | ∑∫∈ › 論理・定義 › 素数 |
| は体 | `\mathbb Z\text{ は体}` | ∑∫∈ › 環・体・加群 › 𝔽ₚ（長押しの 7 番目） |
| は奇数 | `n\text{ は奇数}` | ∑∫∈ › 論理・定義 › 素数（長押しの 2 番目） |
| は同値関係 | `\sim\text{ は同値関係}` | ∑∫∈ › 論理・定義 › 同値関係 |
| は全単射 | `f\text{ は全単射}` | ∑∫∈ › 集合 › f は 単射（長押しの 2 番目） |
| は絶対収束 | `\sum_{n=1}^\infty\frac{x^n}{n!}\text{ は絶対収束}` | ∑∫∈ › 論理・定義 › 収束（長押しの 2 番目） |
| で連続 | `g\text{ は }(0,0)\text{ で連続}` | ∑∫∈ › 論理・定義 › 微分可能（長押しの 1 番目） |
| は正則 | `S\text{は正則}` | f(x) › 式変形 › Res（長押しの 3 番目） |
| は発散 | `a_n\not\to0\Rightarrow\sum a_n\text{ は発散}` | ∑∫∈ › 論理・定義 › 収束（長押しの 1 番目） |
| 上既約 | `x^2-2\text{ は }\mathbb R\text{ 上既約}` | ∑∫∈ › 環・体・加群 › M[n]（長押しの 8 番目） |
| が単射 | `f\text{ が単射}\Rightarrow g\text{ が単射}` | ∑∫∈ › 論理・定義 › ならば（長押しの 3 番目） |
| は有界 | `a_n\text{ は有界}` | ∑∫∈ › 無限と p 進 › コンパクト（長押しの 3 番目） |
| は偶数 | `n\text{ は偶数}` | ∑∫∈ › 論理・定義 › 素数（長押しの 1 番目） |
| は推移的 | `R\text{ は推移的}` | ∑∫∈ › 論理・定義 › 同値関係（長押しの 6 番目） |
| で既約 | `x^3-2\text{ は }\mathbb Q[x]\text{ で既約}` | ∑∫∈ › 環・体・加群 › 𝔽ₚ（長押しの 5 番目） |
| は対称的 | `R\text{ は対称的}` | ∑∫∈ › 論理・定義 › 同値関係（長押しの 4 番目） |
| は対称行列 | `A\text{ は対称行列}` | 行列 › 演算 › Aᵀ（長押しの 2 番目） |
| で一様連続 | `f\text{ は }[0,1]\text{ で一様連続}` | ∑∫∈ › 論理・定義 › 微分可能（長押しの 3 番目） |
| で微分可能 | `f\text{ は }(0,0)\text{ で微分可能}` | ∑∫∈ › 論理・定義 › 微分可能（長押しの 2 番目） |
| で稠密 | `\mathbb Q\text{ は }\mathbb R\text{ で稠密}` | ∑∫∈ › 無限と p 進 › 完備（長押しの 2 番目） |
| は反射的 | `R\text{ は反射的}` | ∑∫∈ › 論理・定義 › 同値関係（長押しの 3 番目） |
| は対角化可能 | `A\text{ は対角化可能}` | 行列 › 演算 › Aᵀ（長押しの 5 番目） |
| は整域 | `R\text{ は整域}` | ∑∫∈ › 環・体・加群 › M[n]（長押しの 7 番目） |
| は正定値 | `S\text{ は正定値}` | 行列 › 演算 › Aᵀ（長押しの 4 番目） |
| は環 | `R\text{ は環}` | ∑∫∈ › 環・体・加群 › M[n]（長押しの 5 番目） |
| 条件 | `\{t\mid\text{条件}\}` | 「が条件収束」の言い換え: ∑∫∈ › 極限・上限 › Σ収束（長押しの 5 番目） |
| が全射 | `f\text{ が全射}\Rightarrow f(f^{-1}(B))=B` | ∑∫∈ › 論理・定義 › ならば（長押しの 4 番目） |
| が対称行列ならば | `A\text{ が対称行列ならば }A^2\text{ も}` | 「は対称行列」の言い換え: 行列 › 演算 › Aᵀ（長押しの 2 番目） |
| の臨界点 | `(1,0)\text{ は }f\text{ の臨界点}` | ∑∫∈ › 極限・上限 › crit（長押しの 3 番目） |
| は一様連続 | `f\text{ は一様連続}\Rightarrow f\text{ は連続}` | 「は連続」の言い換え: ∑∫∈ › 集合 › f は 単射（長押しの 6 番目） |
| は直交行列 | `A\text{ は直交行列}` | 行列 › 演算 › Aᵀ（長押しの 3 番目） |
| で極小 | `f\text{ は }(1,0)\text{ で極小}` | ∑∫∈ › 極限・上限 › crit（長押しの 1 番目） |
| の鞍点 | `(1,0)\text{ は }f\text{ の鞍点}` | ∑∫∈ › 極限・上限 › crit（長押しの 4 番目） |
| はリプシッツ連続 | `f\text{ はリプシッツ連続}` | ∑∫∈ › 論理・定義 › 微分可能（長押しの 4 番目） |
| は不定値 | `A\text{ は不定値}` | 行列 › ベクトル › A†（長押しの 8 番目） |
| は単調増加 | `a_n\text{ は単調増加}` | ∑∫∈ › 論理・定義 › 収束（長押しの 4 番目） |
| も対称行列 | `A\text{ が対称行列ならば }A^2\text{ も対称行列}` | 「は対称行列」の言い換え: 行列 › 演算 › Aᵀ（長押しの 2 番目） |
| が収束 | `\sum\frac{1}{n}\text{ が収束}` | ∑∫∈ › 極限・上限 › Σ収束（長押しの 2 番目）　ほか 2 |
| で | `f_n\text{ は }[0,1]\text{ で }0\text{ に一様収束}` | ∑∫∈ › 論理・定義 › 収束（長押しの 7 番目）　ほか 1 |
| と | `X\text{ と }Y\text{ は相似}` | ∑∫∈ › 論理・定義 › … の上（長押しの 2 番目）　ほか 5 |
| に一様収束 | `f_n\text{ は }[0,1]\text{ で }0\text{ に一様収束}` | ∑∫∈ › 論理・定義 › 収束（長押しの 7 番目） |
| の収束半径 | `f(z)\text{ の収束半径}` | ∑∫∈ › 極限・上限 › Σ収束（長押しの 6 番目） |
| は単調減少 | `a_n\text{ は単調減少}` | ∑∫∈ › 論理・定義 › 収束（長押しの 5 番目） |
| は微分可能 | `f\text{ は微分可能}\Rightarrow f\text{ は連続}` | ∑∫∈ › 論理・定義 › 微分可能 |
| 素数 | `\prod_{p\ \text{素数}}` | ∑∫∈ › 極限・上限 › Π素数（長押しの 1 番目）　ほか 1 |
| が直交行列ならば | `N\text{ が直交行列ならば }2N\text{ も}` | 「は直交行列」の言い換え: 行列 › 演算 › Aᵀ（長押しの 3 番目） |
| でリプシッツ連続 | `f\text{ は }[0,1]\text{ でリプシッツ連続}` | 「は連続」の言い換え: ∑∫∈ › 集合 › f は 単射（長押しの 6 番目） |
| で単射 | `\gamma\text{ は }[0,2\pi)\text{ で単射}` | 「全単射」の言い換え: ∑∫∈ › 無限と p 進 › ∃f 全単射 |
| で有界 | `f\text{ は }[a,b]\text{ で連続}\Rightarrow f\text{ は }[a,b]\text{ で有界}` | 「は有界」の言い換え: ∑∫∈ › 無限と p 進 › コンパクト（長押しの 3 番目） |
| に沿った解析接続 | `w\text{ の }C\text{ に沿った解析接続}` | f(x) › 式変形 › ind（長押しの 1 番目） |
| の | `w\text{ の }C\text{ に沿った解析接続}` | f(x) › 式変形 › ind（長押しの 1 番目）　ほか 1 |
| の収束半径は | `\sum_{n=1}^\infty\frac{x^n}{n}\text{ の収束半径は }1` | 「が収束」の言い換え: ∑∫∈ › 極限・上限 › Σ収束（長押しの 2 番目） |
| の解 | `y\text{ は }y'=y\text{ の解}` | ∑∫∈ › 論理・定義 › … の上（長押しの 5 番目） |
| はアーベル群 | `G\text{ はアーベル群}` | ∑∫∈ › 数論 › Z(G)（長押しの 6 番目） |
| は半正定値 | `A\text{ は半正定値}` | 行列 › 演算 › Aᵀ（長押しの 7 番目） |
| は可逆 | `A\text{ は可逆}` | 行列 › 演算 › rank（長押しの 5 番目） |
| は対称行列でも交代行列でもない | `A\text{ は対称行列でも交代行列でもない}` | 「は対称行列」の言い換え: 行列 › 演算 › Aᵀ（長押しの 2 番目） |
| は射影行列 | `P\text{ は射影行列}` | `\text{ は冪等行列}` と同じ: 行列 › ベクトル › A†（長押しの 5 番目） |
| は木 | `T\text{ は木}` | ∑∫∈ › 論理・定義 › 同値関係（長押しの 7 番目） |
| は条件収束 | `\int_0^\infty\frac{\sin x}xdx\text{ は条件収束}` | 「が収束」の言い換え: ∑∫∈ › 極限・上限 › Σ収束（長押しの 2 番目） |
| は正定値でも負定値でもない | `A\text{ は正定値でも負定値でもない}` | 「は正定値」の言い換え: 行列 › 演算 › Aᵀ（長押しの 4 番目） |
| は狭義単調増加 | `f'(x)>0\Rightarrow f\text{ は狭義単調増加}` | ∑∫∈ › 集合 › f は 単射（長押しの 7 番目） |
| は群 | `G\text{ は群}` | ∑∫∈ › 数論 › Z(G)（長押しの 5 番目） |
| は連結な平面グラフ | `G\text{ は連結な平面グラフ}` | 「は連結」の言い換え: ∑∫∈ › 無限と p 進 › コンパクト（長押しの 4 番目） |
| は順序関係 | `R\text{ は順序関係}\Rightarrow R\text{ は対称的}` | ∑∫∈ › 論理・定義 › 同値関係（長押しの 1 番目） |
| も | `N\text{ が直交行列ならば }2N\text{ も}` | `\text{ ならば }` と同じ: ∑∫∈ › 論理・定義 › ならば |
| 値 | `\lvert\text{値}\rvert` | 「の最小値は」の言い換え: ∑∫∈ › 極限・上限 › crit（長押しの 6 番目） |
| かつ | `\text{かつ}` | ∑∫∈ › 論理・定義 › ならば（長押しの 1 番目） |
| が4の倍数 | `A_n=\begin{cases}[0,2]&n\text{ が4の倍数}\\ [1,3]&\text{それ以外}\end{cases}` | 「の倍数」の言い換え: ∑∫∈ › 論理・定義 › 素数（長押しの 7 番目） |
| が交代行列ならば | `A\text{ が交代行列ならば }A^2\text{ も交代行列}` | 「は交代行列」の言い換え: 行列 › 演算 › Aᵀ（長押しの 6 番目） |
| が偶数のとき | `m+n\text{ が偶数のとき}` | 「は偶数」の言い換え: ∑∫∈ › 論理・定義 › 素数（長押しの 1 番目） |
| が可逆 | `AS\text{ が可逆}` | 「は可逆」の言い換え: 行列 › 演算 › rank（長押しの 5 番目） |
| が条件収束 | `\text{ が条件収束}` | ∑∫∈ › 極限・上限 › Σ収束（長押しの 5 番目） |
| が正則 | `u+iv\text{ が正則}` | 「は正則」の言い換え: f(x) › 式変形 › Res（長押しの 3 番目） |
| が正定値ならば | `B\text{ が正定値ならば }\det B>0` | 「は正定値」の言い換え: 行列 › 演算 › Aᵀ（長押しの 4 番目） |
| が発散 | `\text{ が発散}` | ∑∫∈ › 極限・上限 › Σ収束（長押しの 3 番目） |
| が素数ならば | `p\text{ が素数ならば }a^p\equiv a\pmod p` | 「素数」の言い換え: ∑∫∈ › 極限・上限 › Π素数（長押しの 1 番目） |
| が絶対収束 | `\sum a_n\text{ が絶対収束}` | ∑∫∈ › 極限・上限 › Σ収束（長押しの 4 番目） |
| それ以外 | `A_n=\begin{cases}[0,2]&n\text{ が4の倍数}\\ [1,3]&\text{それ以外}\end{cases}` | ∑∫∈ › 論理・定義 › ならば（長押しの 7 番目） |
| で一様収束 | `f_n\text{ は }[0,1]\text{ で一様収束}` | 「が収束」の言い換え: ∑∫∈ › 極限・上限 › Σ収束（長押しの 2 番目） |
| で完備 | `C([0,1])\text{ は }\lVert\cdot\rVert_1\text{ で完備}` | 「は完備」の言い換え: ∑∫∈ › 無限と p 進 › 完備 |
| で極値をとる | `f'(a)=0\Rightarrow f\text{ は }x=a\text{ で極値をとる}` | 「をとる」の言い換え: ∑∫∈ › 論理・定義 › … の上（長押しの 6 番目） |
| で極大 | `f\text{ は }(-1,0)\text{ で極大}` | `\text{ で極小}` と同じ: ∑∫∈ › 極限・上限 › crit（長押しの 1 番目） |
| ならば | `P^2=P\text{ ならば }(I-P)^2=I-P` | ∑∫∈ › 論理・定義 › ならば |
| に沿って続けた値 | `\log z\text{ を }\gamma\text{ に沿って続けた値}` | `\text{ に沿った解析接続}` と同じ: f(x) › 式変形 › ind（長押しの 1 番目） |
| の中で） | `\text{（}X\text{ の中で）}` | `\operatorname{cl}` と同じ: ∑∫∈ › 集合 › Ā（長押しの 1 番目） |
| の位相 | `T\text{ は }X\text{ の位相}` | f(x) › 表・系・多値・有限の位相 › (X,T)（長押しの 7 番目） |
| の固有ベクトル | `w\text{ は }B\text{ の固有ベクトル}` | 行列 › 演算 › eig（長押しの 5 番目） |
| の球の図 | `A\text{ の球の図}` | f(x) › 曲面・級数 › z ↦（長押しの 4 番目） |
| の素イデアル | `I\text{ は }R\text{ の素イデアル}` | ∑∫∈ › 環・体・加群 › (a) in R（長押しの 5 番目） |
| の調和共役 | `v\text{ は }u\text{ の調和共役}` | f(x) › 式変形 › Res（長押しの 4 番目） |
| の閉集合 | `\{2,3\}\text{ は }T\text{ の閉集合}` | f(x) › 表・系・多値・有限の位相 › (X,T)（長押しの 8 番目） |
| はべき零 | `A\text{ はべき零}` | `\text{ は冪零行列}` と同じ: 行列 › ベクトル › A†（長押しの 4 番目） |
| はコンパクト作用素 | `T\text{ はコンパクト作用素}` | ∑∫∈ › 無限と p 進 › 完備（長押しの 3 番目） |
| はハウスドルフ | `(X,T)\text{ はハウスドルフ}` | f(x) › 表・系・多値・有限の位相 › (X,T)（長押しの 6 番目） |
| は上に有界 | `a_n\text{ は単調増加},\ a_n\text{ は上に有界}\Rightarrow a_n\text{ は収束}` | ∑∫∈ › 論理・定義 › 収束（長押しの 6 番目） |
| は交代行列 | `A\text{ は交代行列}` | 行列 › 演算 › Aᵀ（長押しの 6 番目） |
| は単連結 | `X\text{ は単連結}` | ∑∫∈ › 無限と p 進 › π₁(X)（長押しの 3 番目） |
| は原子 | `r(x)=\{a\mid a\text{ は原子},\ a\le x\}` | `\operatorname{atoms}` と同じ: f(x) › 束と代数 › atoms |
| は反対称的 | `R\text{ は反対称的}\Leftrightarrow\forall x,y\,(xRy\land yRx\Rightarrow x=y)` | ∑∫∈ › 論理・定義 › 同値関係（長押しの 5 番目） |
| は可換環 | `R\text{ は可換環}` | ∑∫∈ › 環・体・加群 › M[n]（長押しの 6 番目） |
| は可換群 | `G\text{ は可換群}` | `\text{ はアーベル群}` と同じ: ∑∫∈ › 数論 › Z(G)（長押しの 6 番目） |
| は奇素数 | `p\text{ は奇素数}` | 「は素数」の言い換え: ∑∫∈ › 論理・定義 › 素数 |
| は完備 | `\ell^2\text{ は完備}` | ∑∫∈ › 無限と p 進 › 完備 |
| は完全 | `0\to\mathbb Z\xrightarrow{2}\mathbb Z\to\mathbb Z/2\mathbb Z\to0\text{ は完全}` | ∑∫∈ › 無限と p 進 › 0→A→B→C→0 |
| は定数 | `f'(x)=0\Rightarrow f\text{ は定数}` | ∑∫∈ › 論理・定義 › 微分可能（長押しの 6 番目） |
| は実数の範囲で対角化可能 | `A\text{ は実数の範囲で対角化可能}` | 行列 › 演算 › eig（長押しの 8 番目） |
| は対角化できない | `A\text{ は対角化できない}` | `\text{ は対角化可能}` と同じ: 行列 › 演算 › Aᵀ（長押しの 5 番目） |
| は巡回群 | `G\text{ は巡回群}` | ∑∫∈ › 数論 › Z(G)（長押しの 7 番目） |
| は整数 | `n\text{ は整数}` | ∑∫∈ › 論理・定義 › 素数（長押しの 3 番目） |
| は有理数 | `x\text{ は有理数}` | ∑∫∈ › 論理・定義 › 素数（長押しの 4 番目） |
| は有限群 | `G\text{ は有限群}` | ∑∫∈ › 数論 › Z(G)（長押しの 8 番目） |
| は有限集合 | `\{q\in\mathbb H\mid q^2=-1\}\text{ は有限集合}` | ∑∫∈ › 無限と p 進 › \|A\|（長押しの 2 番目） |
| は正定値と負定値のどちらでもない | `S\text{ は正定値と負定値のどちらでもない}` | 「は正定値」の言い換え: 行列 › 演算 › Aᵀ（長押しの 4 番目） |
| は無限集合 | `\{q\in\mathbb H\mid q^2=-1\}\text{ は無限集合}` | ∑∫∈ › 無限と p 進 › \|A\|（長押しの 1 番目） |
| は異なる素数 | `p,q\text{ は異なる素数}` | 「は素数」の言い換え: ∑∫∈ › 論理・定義 › 素数 |
| は相似 | `X\text{ と }Y\text{ は相似}` | 行列 › 演算 › eig（長押しの 7 番目） |
| は箱の位相で収束 | `x^{(n)}\text{ は箱の位相で収束する}` | ∑∫∈ › 無限と p 進 › x⁽ⁿ⁾（長押しの 2 番目） |
| は箱の位相で開 | `\text{ は箱の位相で開}` | ∑∫∈ › 無限と p 進 › コンパクト（長押しの 5 番目） |
| は自由加群 | `M\text{ は自由加群}` | ∑∫∈ › 環・体・加群 › M[n]（長押しの 2 番目） |
| は複素数の範囲で対角化可能 | `A\text{ は複素数の範囲で対角化可能}` | 「は素数」の言い換え: ∑∫∈ › 論理・定義 › 素数 |
| は負定値 | `A\text{ は負定値}` | 行列 › 演算 › Aᵀ（長押しの 8 番目） |
| は集合 | `\operatorname{dist}(A,B)\ (A,B\text{ は集合})` | 「は開集合」の言い換え: ∑∫∈ › 無限と p 進 › コンパクト（長押しの 1 番目） |
| ほかは | `\text{ほかは }0` | `\text{それ以外}` と同じ: ∑∫∈ › 論理・定義 › ならば（長押しの 7 番目） |
| または | `n^2\equiv0\text{ または }1\pmod4` | ∑∫∈ › 論理・定義 › ならば（長押しの 2 番目） |
| も交代行列 | `A\text{ が交代行列ならば }A^2\text{ も交代行列}` | 「は交代行列」の言い換え: 行列 › 演算 › Aᵀ（長押しの 6 番目） |
| も直交行列 | `N\text{ が直交行列ならば }N^{\mathsf T}\text{ も直交行列}` | 「は直交行列」の言い換え: 行列 › 演算 › Aᵀ（長押しの 3 番目） |
| を | `\log z\text{ を }\gamma\text{ に沿って続けた値}` | `\text{ に沿った解析接続}` と同じ: f(x) › 式変形 › ind（長押しの 1 番目） |
| 上で既約 | `x^3-2\text{ は }\mathbb Q\text{ 上で既約}` | 「で既約」の言い換え: ∑∫∈ › 環・体・加群 › 𝔽ₚ（長押しの 5 番目） |
| 全単射 | `\exists f:\mathbb N\to\mathbb Q\ \text{全単射}` | ∑∫∈ › 無限と p 進 › ∃f 全単射 |

