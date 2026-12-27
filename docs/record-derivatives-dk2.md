# いろいろな微分の点検（dk2。2026-12-27）

共変・外・余・ラドン–ニコディム・リー・擬の 6 種類の微分を、「記号の形」と「定義どおりの形」で書いて、今の計算エンジンの答えを記録したもの（外と余は B にまとめた）。
エンジンと画面は直していない。正しく答えた行は `core/tests/derivative_audit_dk2.rs` のふつうのテスト、‼ と × は同じファイルの `#[ignore]` のテスト（正しい答えを期待値にした）。

| 種類 | 行 | ◎ | ○ | △ | × | ‼ |
|---|---|---|---|---|---|---|
| A. 共変微分 | 148 | 0 | 58 | 3 | 87 | 0 |
| B. 外微分・余微分 | 168 | 93 | 39 | 9 | 24 | 3 |
| 合計 | 316 | 93 | 97 | 12 | 111 | 3 |

分類は 1 行ごと: **◎** 正しい（同じ題目の記号の形も定義の形も、正しい主張か値を答える）／**○** 正しいが、その題目で正しく答えるのは片方の形だけ／**△** 読めるが、真偽・値を言わない（「決められません」・曲線の図だけ・20 秒で打ち切り）／
**×** 読めない・断る／**‼** 間違った値・間違った真偽（結論だけ合っていて、途中の値が違うものも入れた）。書き方を変えて試した行も 1 行に数えるので、個数は「読めない記法の数」ではない。

**直すなら（多く直る順の見込み）**

1. 計量の行 $g$ から $\Gamma$ と $\nabla_XY$・$\nabla_{\dot\gamma}\dot\gamma$ を成分で計算する土台。A の × のほとんど。リー微分（$[X,Y]$・$\mathcal L_X$）と同じベクトル場の仕組みに載せられる
2. 積分の文字に $\xi$・$\omega$・$\eta$・$\zeta$ を使えるようにする（$d\theta$ は今も読める）。E の定義の行が、文字を $k$ に替えると多く読めたので、いちばん小さい直しで済みそう
3. 作用素 $|D|$・$(-\Delta)^{s}$・$(1-\Delta)^{-1}$ を、フーリエの記号 $p(\xi)$ を掛ける演算として読む。E の記号の行
4. $x$ の等式（$\frac{d\nu}{d\mu}(x)=2x$・極限の等式）を、方程式の図でなく「どの $x$ でも成り立つか」と答える口。C と D の △
5. $\frac{d\nu}{d\mu}=2x$ のように点を書かない密度と、$P_X$・$\rho$ などの測度の名前。C の ×
6. $L_X$ を $\mathcal L_X$ と同じに、$X=-y\,\partial_x+x\,\partial_y$ をベクトル場の行として、$\lim_{t\to0}\frac{\varphi_t^*\omega-\omega}t$ を形式の極限として読む。D の ×・‼

## ‼ 間違った値・間違った真偽

いちばん短い再現の行（ほかの行 → 見る行）。1〜3 は、注意書きなしに違う数を出すので重い。

1. **名前を付けた積分を、もう一度積分すると、数がずれる**。`G(k)=\int_0^\infty e^{-x}\cos(kx)\,dx` → `\int_0^3G(k)\,dk` は $\arctan3=1.2490458$ が正しいが、1.2515702。
   `F(k)=\int_{-\infty}^{\infty}e^{-ikx}e^{-x^2}\,dx` → `\int_{-10}^{10}F(k)\,dk` は $2\pi=6.2831853$ が正しいが、6.1934829。注意書きは出ない。$F(1)$ などの 1 点の値は正しく、名前を使わず重ねて書いた
   `\int_{-10}^{10}\int_{-\infty}^{\infty}e^{-x^2}\cos(kx)\,dx\,dk` も正しい。$\hat u$ を定義して逆変換する行（擬微分の定義そのもの）が全部これに当たる
2. **スライダーの名前が `q` だと、積分で決めた測度が ∞ になる**。`q=0.3`、`\nu(A)=\int_A2x\,dx` → `\nu([0,q])=q^2` に「成り立たない（偽）（左 ∞、右 0.09）」。試したほかの 25 個の名前（$a,b,c,p,r,s$・$Q$・$q_1$ など）では正しく、
   `d\nu=2x\,dx` と決めた測度や `\int_{[0,q]}2x\,dx` でも正しい。中で仮に使う文字とぶつかっているらしい（場所は確かめていない）
3. **測度の微分を、数の微分と読んで 0 にする**。`\mu=\lambda`、`\nu(A)=\int_A2x\,dx` → `d\nu=3x\,d\mu` に「成り立つ（真）」（正しい `d\nu=2x\,d\mu` の「真」も、両辺を 0 と見ただけ）。
   `\rho(A)=\int_A3x^2\,dx` → `\frac{d\rho}{d\lambda}(2)` は 12 が正しいが 0。`\nu=\lambda+\delta_0` → `\frac{d\nu_{\mathrm{ac}}}{d\lambda}(1)` は 1 が正しいが 0（どちらも「$=0$」に真と言う）
4. **$L_X$ を、ただの数の文字と読む**。`X(x,y)=(-y,x)`、`g=dx^2+dy^2` → `L_Xg=0` に「成り立たない（偽）。L_X = 1 で…」。`L_XY=[X,Y]`・`L_X\omega=\dots`・`L_X(x\,dy)=\dots` も偽になる（$\mathcal L_X$ なら全部正しい）
5. **$\delta f$ を、ディラックの $\delta$ と $f$ の積と読む**。`f(x,y)=x+1` → `\delta f=0` に「成り立たない（偽）」。$\delta$ は両方の意味で使う記号なので余微分と決まるわけではないが、
   同じエンジンが `\delta df=-\Delta f` と `d\delta f+\delta df=-\Delta f` は余微分として正しく答えるので、行ごとに意味が変わっている
6. **ある値を「無い」と言う**。`B(x)=\int_0^\infty\frac{2e^{-x^2}-e^{-(x+s)^2}-e^{-(x-s)^2}}{s^2}\,ds` → `B(0)` に「0/0 の形になるので、B(0) という数はありません」。正しくは $2\sqrt\pi$（$s=0$ で中身が 0/0 になるだけで、積分はある。$|D|$ の積分の形）

重いものに入れなかった気づき: `\int_{-\infty}^{\infty}\left(\ln\frac{q(x)}{p(x)}\right)q(x)\,dx`（正規分布どうし。答え $\frac12$）は、厳密値の欄に $\frac12$ が出るのに、行は「積分が収束しないようです」と断る（× に数えた）。

## 決めたこと

- **余微分の符号**: $\delta=(-1)^{n(k+1)+1}\star d\star$（エンジンの注記と同じ）。$\mathbb R^3$ の 1 形式で $\delta\omega=-\operatorname{div}$、2 形式で $\delta\beta=+\star d\star\beta$
- **文**: 保存した行は `latexToText`、打った行は `latexToSetText`（⚙ の `line` の印つき）と、画面の `rowText` の 3 通り。答えが違ったのは 2 行だけで、
  `A=[0,a]` のある `\nu(A)=\int_A\frac{d\nu}{d\mu}\,d\mu` は、打った行では正しく真、保存した行では $\nu$ の 2 つ目の定義と読む（`+1` を付けた偽の行も同じで、保存した行では断る）。分類は打った行の答えで付けた
- **確かめた範囲**: エンジンの入口（種類の文・値・厳密値の欄）まで。ブラウザの画面では見ていない。時間は 1 行ごとに 20 秒で切った（切れたのは $\hat u$ を積分で決めたまま $\pm\infty$ で積む行だけ）
- **半分の微分**: 記号 $(i\xi)^{1/2}$ に当たるのは $-\infty$ から始める `D_{-\infty}^{1/2}`。何も書かない `D^{1/2}` は 0 から始めるので、`D^{1/2}\sin x=\sin(x+\frac\pi4)` の正しい答えは「偽」
- 下の表の LaTeX は、縦棒を `\|` と書いた（表の区切りと分けるため）。「正しい答え」の「値が無い」は、断るか「∞ に発散」と言うのが正しい行


## A. 共変微分


### A1 クリストッフェル記号

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 記号 | `g=\begin{pmatrix}1&0\\0&r^2\end{pmatrix}`、**`\Gamma^r_{\theta\theta}=-r`** | 真 | 断る: Gamma_(…) の添字: Gamma が定義されていません（数列なら Gamma_(n) = … の行、ベクトル・行列なら Gamma = … の行を足してください） | × |
| 記号 | `g=\begin{pmatrix}1&0\\0&r^2\end{pmatrix}`、**`\Gamma^r_{\theta\theta}=r`** | 偽 | 断る: Gamma_(…) の添字: Gamma が定義されていません（数列なら Gamma_(n) = … の行、ベクトル・行列なら Gamma = … の行を足してください） | × |
| 記号 | `g=\begin{pmatrix}1&0\\0&r^2\end{pmatrix}`、**`\Gamma^{\theta}_{r\theta}=\frac1r`** | 真 | 断る: Gamma_(…) の添字: Gamma が定義されていません（数列なら Gamma_(n) = … の行、ベクトル・行列なら Gamma = … の行を足してください） | × |
| 記号 | `g=\begin{pmatrix}1&0\\0&r^2\end{pmatrix}`、**`\Gamma^{\theta}_{r\theta}=-\frac1r`** | 偽 | 断る: Gamma_(…) の添字: Gamma が定義されていません（数列なら Gamma_(n) = … の行、ベクトル・行列なら Gamma = … の行を足してください） | × |
| 記号 | `g=\begin{pmatrix}1&0\\0&r^2\end{pmatrix}`、**`\Gamma^1_{22}=-r`** | 真 | 断る: 変数 'Gamma22' はここでは使えません（パラメータとして定義してください） | × |
| 記号 | `g=\begin{pmatrix}1&0\\0&r^2\end{pmatrix}`、**`\Gamma^1_{22}=r`** | 偽 | 断る: 変数 'Gamma22' はここでは使えません（パラメータとして定義してください） | × |
| 記号 | `g=\begin{pmatrix}1&0\\0&r^2\end{pmatrix}`、**`\Gamma^{r}{}_{\theta\theta}=-r`** | 真 | 読めない: 添字は文字の後ろに付けてください（例: w₂） | × |
| 記号 | `g=\begin{pmatrix}1&0\\0&r^2\end{pmatrix}`、**`\Gamma^r_{\theta\theta}(r,\theta)=-r`** | 真 | 断る: Gamma_(…) の添字: Gamma が定義されていません（数列なら Gamma_(n) = … の行、ベクトル・行列なら Gamma = … の行を足してください） | × |
| 記号 | `ds^2=dr^2+r^2d\theta^2`、**`\Gamma^r_{\theta\theta}=-r`** | 真 | 断る: Gamma_(…) の添字: Gamma が定義されていません（数列なら Gamma_(n) = … の行、ベクトル・行列なら Gamma = … の行を足してください） | × |
| 記号 | `ds^2=dr^2+r^2d\theta^2`、**`\Gamma^r_{\theta\theta}=r`** | 偽 | 断る: Gamma_(…) の添字: Gamma が定義されていません（数列なら Gamma_(n) = … の行、ベクトル・行列なら Gamma = … の行を足してください） | × |
| 記号 | `ds^2=dr^2+r^2d\theta^2`、**`\Gamma^{\theta}_{r\theta}=\frac1r`** | 真 | 断る: Gamma_(…) の添字: Gamma が定義されていません（数列なら Gamma_(n) = … の行、ベクトル・行列なら Gamma = … の行を足してください） | × |
| 記号 | `g=\begin{pmatrix}1&0\\0&r^2\end{pmatrix}`、**`\Gamma_{\theta\theta}^{r}=-r`** | 真 | 断る: Gamma_(…) の添字: Gamma が定義されていません（数列なら Gamma_(n) = … の行、ベクトル・行列なら Gamma = … の行を足してください） | × |
| 記号 | `g=\begin{pmatrix}1&0\\0&r^2\end{pmatrix}`、**`\begin{Bmatrix}r\\\theta\,\theta\end{Bmatrix}=-r`** | 真 | 断る: ベクトルの等式・不等式は、両側を同じ成分の数のベクトルにしてください | × |
| 記号 | `g=\begin{pmatrix}1&0\\0&r^2\end{pmatrix}`、**`\Gamma^r_{22}=-r`** | 真 | 断る: 変数 'Gamma22' はここでは使えません（パラメータとして定義してください） | × |
| 記号 | `g=\begin{pmatrix}1&0\\0&r^2\end{pmatrix}`、**`\Gamma_{1,22}=-r`** | 真 | 断る: Gamma_(…) の添字: Gamma が定義されていません（数列なら Gamma_(n) = … の行、ベクトル・行列なら Gamma = … の行を足してください） | × |

### A2 クリストッフェルの定義（成分の和）

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 定義 | `a(r,\theta)=1`、`b(r,\theta)=r^2`、**`\frac12\cdot\frac{1}{a(r,\theta)}\left(-\frac{\partial}{\partial r}b(r,\theta)\right)=-r`** | 真 | 成り立つ（真）。どの (r, θ) でも等しい（恒等式） | ○ |
| 定義 | `a(r,\theta)=1`、`b(r,\theta)=r^2`、**`\frac12\cdot\frac{1}{a(r,\theta)}\left(-\frac{\partial}{\partial r}b(r,\theta)\right)=r`** | 偽 | 成り立たない（偽）。r = 1 で 左 − 右 = −2 | ○ |
| 定義 | `b(r,\theta)=r^2`、**`\frac{1}{2b(r,\theta)}\frac{\partial}{\partial r}b(r,\theta)=\frac1r`** | 真 | 成り立つ（真）。どの (r, θ) でも等しい（恒等式） | ○ |
| 定義 | `b(r,\theta)=r^2`、**`\frac{1}{2b(r,\theta)}\frac{\partial}{\partial r}b(r,\theta)=\frac{1}{r^2}`** | 偽 | 成り立たない（偽）。r = 2 で 左 − 右 = 0.25 | ○ |
| 定義 | `g_{11}(r,\theta)=1`、`g_{12}(r,\theta)=0`、`g_{22}(r,\theta)=r^2`、**`\frac{1}{2g_{11}}\left(\partial_\theta g_{12}+\partial_\theta g_{12}-\partial_rg_{22}\right)=-r`** | 真 | 成り立つ（真）。どの (r, θ) でも等しい（恒等式） | ○ |
| 定義 | `g_{11}(r,\theta)=1`、`g_{12}(r,\theta)=0`、`g_{22}(r,\theta)=r^2`、**`\frac{1}{2g_{11}}\left(\partial_\theta g_{12}+\partial_\theta g_{12}-\partial_rg_{22}\right)=r`** | 偽 | 成り立たない（偽）。r = 1 で 左 − 右 = −2 | ○ |
| 定義 | `x_1=r`、`g=\begin{pmatrix}1&0\\0&x_1^2\end{pmatrix}`、**`\Gamma^k_{ij}=\frac12\sum_{l=1}^{2}g^{kl}\left(\partial_ig_{jl}+\partial_jg_{il}-\partial_lg_{ij}\right)`** | 真 | 断る: Gamma_(…) の添字: Gamma が定義されていません（数列なら Gamma_(n) = … の行、ベクトル・行列なら Gamma = … の行を足してください） | × |
| 定義 | `g(r,\theta)=\begin{pmatrix}1&0\\0&r^2\end{pmatrix}`、**`\frac12\left(g(r,\theta)^{-1}\right)_{11}\left(-\frac{\partial}{\partial r}g(r,\theta)_{22}\right)=-r`** | 真 | 読めない: 添字は文字の後ろに付けてください（例: w₂） | × |
| 定義 | `g(r,\theta)=\begin{pmatrix}1&0\\0&r^2\end{pmatrix}`、**`\frac12\left(g(r,\theta)^{-1}\right)_{11}\left(-\frac{\partial}{\partial r}g(r,\theta)_{22}\right)=r`** | 偽 | 読めない: 添字は文字の後ろに付けてください（例: w₂） | × |
| 定義 | **`\Gamma^k_{ij}=\frac12\sum_{l=1}^{2}g^{kl}\left(\partial_ig_{jl}+\partial_jg_{il}-\partial_lg_{ij}\right)`** | 真 | 断る: Gamma_(…) の添字: Gamma が定義されていません（数列なら Gamma_(n) = … の行、ベクトル・行列なら Gamma = … の行を足してください） | × |

### A3 ベクトル場の共変微分

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 記号 | `g=dx^2+dy^2`、`X(x,y)=(-y,x)`、`Y(x,y)=(x^2,xy)`、**`\nabla_XY=(-2xy,x^2-y^2)`** | 真 | 断る: Y は関数です。Y(x) のように引数を書いてください | × |
| 記号 | `g=dx^2+dy^2`、`X(x,y)=(-y,x)`、`Y(x,y)=(x^2,xy)`、**`\nabla_XY=(2xy,x^2-y^2)`** | 偽 | 断る: Y は関数です。Y(x) のように引数を書いてください | × |
| 記号 | `g=dx^2+dy^2`、`X(x,y)=(-y,x)`、`Y(x,y)=(x^2,xy)`、**`\nabla_XY-\nabla_YX=[X,Y]`** | 真 | 断る: 閉じ括弧 ')' が必要です（14文字目） | × |
| 記号 | `g=dx^2+dy^2`、`X(x,y)=(-y,x)`、`Y(x,y)=(x^2,xy)`、**`\nabla_XY-\nabla_YX=[Y,X]`** | 偽 | 断る: 閉じ括弧 ')' が必要です（14文字目） | × |
| 記号 | `g=dx^2+dy^2`、`X(x,y)=(-y,x)`、`Y(x,y)=(x^2,xy)`、**`D_XY=(-2xy,x^2-y^2)`** | 真 | 断る: Y は関数です。Y(x) のように引数を書いてください | × |
| 記号 | `X(x,y)=(-y,x)`、`Y(x,y)=(x^2,xy)`、**`\nabla_XY=(-2xy,x^2-y^2)`** | 真 | 断る: Y は関数です。Y(x) のように引数を書いてください | × |
| 記号 | `X(x,y)=(-y,x)`、`Y(x,y)=(x^2,xy)`、**`\nabla_XY=(2xy,x^2-y^2)`** | 偽 | 断る: Y は関数です。Y(x) のように引数を書いてください | × |
| 記号 | `X(x,y)=(-y,x)`、`Y(x,y)=(x^2,xy)`、**`\nabla_XY-\nabla_YX=[X,Y]`** | 真 | 断る: 閉じ括弧 ')' が必要です（14文字目） | × |
| 記号 | `X(x,y)=(-y,x)`、`Y(x,y)=(x^2,xy)`、**`\nabla_XY-\nabla_YX=[Y,X]`** | 偽 | 断る: 閉じ括弧 ')' が必要です（14文字目） | × |
| 記号 | `X(x,y)=(-y,x)`、`Y(x,y)=(x^2,xy)`、**`\left(X\cdot\nabla\right)Y=(-2xy,x^2-y^2)`** | 真 | 断る: ここに値が必要です（11文字目） | × |
| 記号 | `X(x,y)=(-y,x)`、`Y(x,y)=(x^2,xy)`、**`\left(X\cdot\nabla\right)Y=(2xy,x^2-y^2)`** | 偽 | 断る: ここに値が必要です（11文字目） | × |
| 記号 | `X(x,y)=(-y,x)`、`Y(x,y)=(x^2,xy)`、**`\left(X\cdot\nabla\right)Y-\left(Y\cdot\nabla\right)X=[X,Y]`** | 真 | 断る: ここに値が必要です（21文字目） | × |
| 記号 | `X(x,y)=(-y,x)`、`Y(x,y)=(x^2,xy)`、**`\left(X\cdot\nabla\right)Y-\left(Y\cdot\nabla\right)X=[Y,X]`** | 偽 | 断る: ここに値が必要です（21文字目） | × |
| 記号 | `ds^2=dr^2+r^2d\theta^2`、`V(r,\theta)=\left(\cos\theta,-\frac{\sin\theta}{r}\right)`、**`\nabla_iV^j=0`** | 真 | 断る: 関数のべき乗 f² は使えません（f(x)^2 と書いてください） | × |
| 記号 | `ds^2=dr^2+r^2d\theta^2`、`V(r,\theta)=\left(\cos\theta,-\frac{\sin\theta}{r}\right)`、**`\nabla_rV=0`** | 真 | 断る: V は関数です。V(x) のように引数を書いてください | × |
| 記号 | `ds^2=dr^2+r^2d\theta^2`、`V(r,\theta)=\left(\cos\theta,-\frac{\sin\theta}{r}\right)`、**`\nabla_\theta V=0`** | 真 | 断る: V は関数です。V(x) のように引数を書いてください | × |
| 記号 | `ds^2=dr^2+r^2d\theta^2`、`V(r,\theta)=\left(\cos\theta,-\frac{\sin\theta}{r}\right)`、**`\partial_\theta V=0`** | 偽 | 真か偽か、この方法では決められません | △ |
| 記号 | `ds^2=dr^2+r^2d\theta^2`、`V(r,\theta)=\left(\cos\theta,-\frac{\sin\theta}{r}\right)`、**`\nabla V=0`** | 真 | 断る: ∇（勾配） はスカラーの式に使ってください | × |
| 記号 | `ds^2=dr^2+r^2d\theta^2`、`X(r,\theta)=(0,1)`、**`\nabla_XX=(-r,0)`** | 真 | 断る: X は関数です。X(x) のように引数を書いてください | × |
| 記号 | `ds^2=dr^2+r^2d\theta^2`、`X(r,\theta)=(0,1)`、**`\nabla_XX=(r,0)`** | 偽 | 断る: X は関数です。X(x) のように引数を書いてください | × |
| 記号 | `ds^2=dr^2+r^2d\theta^2`、`X(r,\theta)=(0,1)`、**`\nabla_XX=0`** | 偽 | 断る: X は関数です。X(x) のように引数を書いてください | × |
| 記号 | `X(x,y)=(-y,x)`、`Y(x,y)=(x^2,xy)`、**`\nabla_{X}Y(x,y)=(-2xy,x^2-y^2)`** | 真 | 断る: ベクトルの等式・不等式は、両側を同じ成分の数のベクトルにしてください | × |
| 記号 | `X(x,y)=(-y,x)`、`Y(x,y)=(x^2,xy)`、**`\nabla_{X}Y(x,y)=(2xy,x^2-y^2)`** | 偽 | 断る: ベクトルの等式・不等式は、両側を同じ成分の数のベクトルにしてください | × |
| 記号 | `X(x,y)=(-y,x)`、`Y(x,y)=(x^2,xy)`、**`\nabla_XY(1,2)=(-4,-3)`** | 真 | 断る: スカラーと2 成分のベクトルは、掛け算だけが使えます（単位行列は I か E: 3I − A） | × |
| 記号 | `X(x,y)=(-y,x)`、`Y(x,y)=(x^2,xy)`、**`\nabla_XY(1,2)=(4,-3)`** | 偽 | 断る: スカラーと2 成分のベクトルは、掛け算だけが使えます（単位行列は I か E: 3I − A） | × |
| 記号 | `X(x,y)=(-y,x)`、`Y(x,y)=(x^2,xy)`、**`(\nabla_XY)(1,2)=(-4,-3)`** | 真 | 断る: Y は関数です。Y(x) のように引数を書いてください | × |
| 記号 | `X(x,y)=(-y,x)`、`Y(x,y)=(x^2,xy)`、**`(X\cdot\nabla Y)(1,2)=(-4,-3)`** | 真 | 断る: ∇（勾配） はスカラーの式に使ってください | × |
| 定義 | `X(x,y)=(-y,x)`、`Y(x,y)=(x^2,xy)`、**`DY(x,y)\left[X(x,y)\right]=(-2xy,x^2-y^2)`** | 真 | 断る: 向きは 2 つの成分のベクトルで書いてください | × |
| 定義 | `X(x,y)=(-y,x)`、`Y(x,y)=(x^2,xy)`、**`DY(x,y)\left[X(x,y)\right]=(2xy,x^2-y^2)`** | 偽 | 断る: 向きは 2 つの成分のベクトルで書いてください | × |
| 定義 | `Y(x,y)=(x^2,xy)`、**`DY(1,2)\left[(-2,1)\right]=(-4,-3)`** | 真 | 断る: @limset はまだ使えません | × |
| 定義 | `Y(x,y)=(x^2,xy)`、**`DY(1,2)\left[(-2,1)\right]=(4,-3)`** | 偽 | 断る: @limset はまだ使えません | × |
| 定義 | `Y(x,y)=(x^2,xy)`、**`\lim_{h\to0}\frac{Y(1-2h,2+h)-Y(1,2)}{h}=(-4,-3)`** | 真 | 断る: ここに値が必要です（41文字目） | × |
| 定義 | `Y(x,y)=(x^2,xy)`、**`\lim_{h\to0}\frac{Y(1-2h,2+h)-Y(1,2)}{h}=(4,-3)`** | 偽 | 断る: ここに値が必要です（41文字目） | × |
| 定義 | `X(x,y)=(-y,x)`、`Y(x,y)=(x^2,xy)`、**`DY(1,2)[(-2,1)]-DX(1,2)[(1,2)]=(-2,-4)`** | 真 | 断る: @limset はまだ使えません | × |
| 定義 | `X(x,y)=(-y,x)`、`Y(x,y)=(x^2,xy)`、**`DY(1,2)[(-2,1)]-DX(1,2)[(1,2)]=(2,4)`** | 偽 | 断る: @limset はまだ使えません | × |

### A4 共変微分の成分の式（定義）

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 定義 | `P(r,\theta)=\cos\theta`、`Q(r,\theta)=-\frac{\sin\theta}{r}`、**`\frac{\partial}{\partial\theta}P(r,\theta)-rQ(r,\theta)=0`** | 真 | 成り立つ（真）。どの (r, θ) でも等しい（恒等式） | ○ |
| 定義 | `P(r,\theta)=\cos\theta`、**`\frac{\partial}{\partial\theta}P(r,\theta)=0`** | 偽 | 成り立たない（偽）。θ = 1 で 左 − 右 = −0.841471 | ○ |
| 定義 | `P(r,\theta)=\cos\theta`、`Q(r,\theta)=-\frac{\sin\theta}{r}`、**`\frac{\partial}{\partial\theta}P(r,\theta)+rQ(r,\theta)=0`** | 偽 | 成り立たない（偽）。(r, θ) = (1, 1) で 左 − 右 = −1.682942 | ○ |
| 定義 | `Q(r,\theta)=-\frac{\sin\theta}{r}`、**`\frac{\partial}{\partial r}Q(r,\theta)+\frac1rQ(r,\theta)=0`** | 真 | 成り立つ（真）。どの (r, θ) でも等しい（恒等式） | ○ |
| 定義 | `Q(r,\theta)=-\frac{\sin\theta}{r}`、**`\frac{\partial}{\partial r}Q(r,\theta)=0`** | 偽 | 成り立たない（偽）。(r, θ) = (1, 1) で 左 − 右 = 0.841471 | ○ |
| 定義 | `P(r,\theta)=\cos\theta`、`Q(r,\theta)=-\frac{\sin\theta}{r}`、**`\frac{\partial}{\partial\theta}Q(r,\theta)+\frac1rP(r,\theta)=0`** | 真 | 成り立つ（真）。どの (r, θ) でも等しい（恒等式） | ○ |
| 定義 | `Q(r,\theta)=-\frac{\sin\theta}{r}`、**`\frac{\partial}{\partial\theta}Q(r,\theta)=0`** | 偽 | 成り立たない（偽）。(r, θ) = (1, 1) で 左 − 右 = −0.540302 | ○ |
| 定義 | `P(r,\theta)=\cos\theta`、`Q(r,\theta)=-\frac{\sin\theta}{r}`、**`\partial_\theta P-rQ=0`** | 真 | 成り立つ（真）。どの (r, θ) でも等しい（恒等式） | ○ |
| 定義 | `P(r,\theta)=\cos\theta`、**`\partial_\theta P=0`** | 偽 | 成り立たない（偽）。θ = 1 で 左 − 右 = −0.841471 | ○ |

### A5 計量は平行

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 記号 | `g=\begin{pmatrix}1&0\\0&r^2\end{pmatrix}`、**`\nabla_kg_{ij}=0`** | 真 | 断る: g（計量の行の名前）は、この式の中ではまだ使えません | × |
| 記号 | `g=\begin{pmatrix}1&0\\0&r^2\end{pmatrix}`、**`\nabla g=0`** | 真 | 断る: ∇ の相手の関数 g がありません（g が決まっていません。g(x, y) = … の行を足してください） | × |
| 記号 | `g=\begin{pmatrix}1&0\\0&r^2\end{pmatrix}`、**`\nabla g=g`** | 偽 | 断る: ∇ の相手の関数 g がありません（g が決まっていません。g(x, y) = … の行を足してください） | × |
| 記号 | `g=\begin{pmatrix}1&0\\0&r^2\end{pmatrix}`、**`\nabla_rg=0`** | 真 | 断る: g（計量の行の名前）は、この式の中ではまだ使えません | × |
| 定義 | `b(r,\theta)=r^2`、**`\frac{\partial}{\partial r}b(r,\theta)-\frac1rb(r,\theta)-\frac1rb(r,\theta)=0`** | 真 | 成り立つ（真）。どの (r, θ) でも等しい（恒等式） | ○ |
| 定義 | `b(r,\theta)=r^2`、**`\frac{\partial}{\partial r}b(r,\theta)-\frac1rb(r,\theta)=0`** | 偽 | 成り立たない（偽）。r = 1 で 左 − 右 = 1 | ○ |
| 定義 | `b(r,\theta)=r^2`、**`\frac{\partial}{\partial r}b(r,\theta)=0`** | 偽 | 成り立たない（偽）。r = 1 で 左 − 右 = 2 | ○ |

### A6 測地線

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 記号 | `g=\begin{pmatrix}1&0\\0&\sin^2\theta\end{pmatrix}`、`\gamma(t)=\left(\frac\pi2,t\right)`、**`\nabla_{\dot\gamma}\dot\gamma=0`** | 真 | 読めない: \nabla の下には、差分をとる変数を書いてください（例: \nabla_{x}、幅を変えるなら \nabla_{x, h}） | × |
| 記号 | `g=\begin{pmatrix}1&0\\0&\sin^2\theta\end{pmatrix}`、`\gamma(t)=\left(\frac\pi2,t\right)`、**`\nabla_{\gamma'}\gamma'=0`** | 真 | 読めない: \nabla の下には、差分をとる変数を書いてください（例: \nabla_{x}、幅を変えるなら \nabla_{x, h}） | × |
| 記号 | `g=\begin{pmatrix}1&0\\0&\sin^2\theta\end{pmatrix}`、`\gamma(t)=\left(\frac\pi4,t\right)`、**`\nabla_{\dot\gamma}\dot\gamma=0`** | 偽 | 読めない: \nabla の下には、差分をとる変数を書いてください（例: \nabla_{x}、幅を変えるなら \nabla_{x, h}） | × |
| 記号 | `g=\begin{pmatrix}1&0\\0&\sin^2\theta\end{pmatrix}`、`\gamma(t)=\left(\frac\pi4,t\right)`、**`\nabla_{\gamma'}\gamma'=0`** | 偽 | 読めない: \nabla の下には、差分をとる変数を書いてください（例: \nabla_{x}、幅を変えるなら \nabla_{x, h}） | × |
| 定義 | `p(t)=\frac\pi2`、`q(t)=t`、**`p''(t)-\sin(p(t))\cos(p(t))q'(t)^2=0`** | 真 | 成り立つ（真）。両辺が決まるどの t でも（両辺を別々に計算した式が同じ） | ○ |
| 定義 | `p(t)=\frac\pi2`、`q(t)=t`、**`q''(t)+2\frac{\cos(p(t))}{\sin(p(t))}p'(t)q'(t)=0`** | 真 | 成り立つ（真）。両辺が決まるどの t でも（両辺を別々に計算した式が同じ） | ○ |
| 定義 | `p(t)=t`、`q(t)=1`、**`p''(t)-\sin(p(t))\cos(p(t))q'(t)^2=0`** | 真 | 成り立つ（真）。両辺が決まるどの t でも（両辺を別々に計算した式が同じ） | ○ |
| 定義 | `p(t)=t`、`q(t)=1`、**`q''(t)+2\frac{\cos(p(t))}{\sin(p(t))}p'(t)q'(t)=0`** | 真 | 成り立つ（真）。両辺が決まるどの t でも（両辺を別々に計算した式が同じ） | ○ |
| 定義 | `p(t)=\frac\pi4`、`q(t)=t`、**`p''(t)-\sin(p(t))\cos(p(t))q'(t)^2=0`** | 偽 | 成り立たない（偽）。反例: t = 0.7 のとき、左辺 -0.5・右辺 0 | ○ |
| 定義 | `p(t)=\frac\pi4`、`q(t)=t`、**`p''(t)-\sin(p(t))\cos(p(t))q'(t)^2=-\frac12`** | 真 | 成り立つ（真）。両辺が決まるどの t でも（両辺を別々に計算した式が同じ） | ○ |
| 定義 | `p(t)=\frac\pi4`、`q(t)=t`、**`p''(t)-\sin(p(t))\cos(p(t))q'(t)^2=\frac12`** | 偽 | 成り立たない（偽）。反例: t = 0.7 のとき、左辺 -0.5・右辺 0.5 | ○ |
| 記号 | `g=\begin{pmatrix}1&0\\0&\sin^2\theta\end{pmatrix}`、`c(t)=\left(\frac\pi2,t\right)`、**`\nabla_{c'}c'=0`** | 真 | 読めない: \nabla の下には、差分をとる変数を書いてください（例: \nabla_{x}、幅を変えるなら \nabla_{x, h}） | × |
| 記号 | `g=\begin{pmatrix}1&0\\0&\sin^2\theta\end{pmatrix}`、`c(t)=\left(\frac\pi2,t\right)`、**`\frac{D}{dt}c'(t)=0`** | 真 | 断る: 表示中の座標（x, y, z）のどれかを使った式にしてください | × |
| 記号 | `g=\begin{pmatrix}1&0\\0&\sin^2\theta\end{pmatrix}`、`c(t)=\left(\frac\pi2,t\right)`、**`\nabla_{\dot c}\dot c=0`** | 真 | 読めない: \nabla の下には、差分をとる変数を書いてください（例: \nabla_{x}、幅を変えるなら \nabla_{x, h}） | × |
| 定義 | `g=\begin{pmatrix}1&0\\0&\sin^2\theta\end{pmatrix}`、`c(t)=\left(\frac{\cos t}{\sqrt2},\frac{\sin t}{\sqrt2},\frac1{\sqrt2}\right)`、**`\forall t\in\mathbb R,\ \|c''(t)-(c''(t)\cdot c(t))c(t)\|=\frac12`** | 真 | 成り立つ（真） | ○ |
| 定義 | `g=\begin{pmatrix}1&0\\0&\sin^2\theta\end{pmatrix}`、`c(t)=\left(\frac{\cos t}{\sqrt2},\frac{\sin t}{\sqrt2},\frac1{\sqrt2}\right)`、**`\forall t\in\mathbb R,\ \|c''(t)-(c''(t)\cdot c(t))c(t)\|=0`** | 偽 | 成り立たない（偽）。反例: t = 1 | ○ |
| 定義 | `c(t)=\left(\frac{\cos t}{\sqrt2},\frac{\sin t}{\sqrt2},\frac1{\sqrt2}\right)`、**`\forall t\in\mathbb R,\ \|c''(t)-(c''(t)\cdot c(t))c(t)\|=\frac12`** | 真 | 成り立つ（真） | ○ |
| 定義 | `c(t)=\left(\frac{\cos t}{\sqrt2},\frac{\sin t}{\sqrt2},\frac1{\sqrt2}\right)`、**`\forall t\in\mathbb R,\ \|c''(t)-(c''(t)\cdot c(t))c(t)\|=0`** | 偽 | 成り立たない（偽）。反例: t = 1 | ○ |
| 定義 | `c(t)=\left(\frac{\cos t}{\sqrt2},\frac{\sin t}{\sqrt2},\frac1{\sqrt2}\right)`、**`\forall t\in\mathbb R,\ \|c''(t)-(c''(t)\cdot c(t))c(t)\|=1`** | 偽 | 成り立たない（偽）。反例: t = 1 | ○ |

### A7 平行移動・緯線 1 周

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 定義 | スライダー `c=1`、`f(t)=\cos(t\cos c)`、`h(t)=-\frac{\sin(t\cos c)}{\sin c}`、**`f'(t)-\sin(c)\cos(c)h(t)=0`** | 真 | 成り立つ（真）。両辺が決まるどの t でも（両辺を別々に計算した式が同じ） | ○ |
| 定義 | スライダー `c=1`、`f(t)=\cos(t\cos c)`、`h(t)=-\frac{\sin(t\cos c)}{\sin c}`、**`f'(t)+\sin(c)\cos(c)h(t)=0`** | 偽 | 成り立たない（偽）。反例: t = 0.7 のとき、左辺 -0.399023・右辺 0・厳密値 t=\frac{\pi n}{\cos 1}\quad\left(n\in\mathbb{Z}\right) | ○ |
| 定義 | スライダー `c=1`、`f(t)=\cos(t\cos c)`、`h(t)=-\frac{\sin(t\cos c)}{\sin c}`、**`h'(t)+\frac{\cos c}{\sin c}f(t)=0`** | 真 | 成り立つ（真）。両辺が決まるどの t でも（両辺を別々に計算した式が同じ） | ○ |
| 定義 | スライダー `c=1`、`f(t)=\cos(t\cos c)`、`h(t)=-\frac{\sin(t\cos c)}{\sin c}`、**`h'(t)-\frac{\cos c}{\sin c}f(t)=0`** | 偽 | 成り立たない（偽）。反例: t = 0.7 のとき、左辺 -1.193427・右辺 0・厳密値 t=\frac{\pi}{2\cos 1}+\frac{\pi n}{\cos 1}\quad\left(n\in\mathbb{Z}\right) | ○ |
| 定義 | スライダー `c=1`、`f(t)=\cos(t\cos c)`、**`\cos(2\pi(1-\cos c))=f(2\pi)`** | 真 | 成り立つ（真）（c = 1 のとき） | ○ |
| 定義 | スライダー `c=1`、`f(t)=\cos(t\cos c)`、**`\cos(2\pi(1-\sin c))=f(2\pi)`** | 偽 | 成り立たない（偽）（左 0.5436…、右 −0.9681…）（c = 1 のとき） | ○ |
| 定義 | **`\int_0^{2\pi}\int_0^{\pi/3}\sin\theta\,d\theta\,d\phi`** | 3.14159265 | 3.1415926535897927 | ○ |
| 定義 | **`\int_0^{2\pi}\int_0^{\pi/3}\sin\theta\,d\theta\,d\phi=2\pi\left(1-\cos\frac\pi3\right)`** | 真 | 成り立つ（真） | ○ |
| 定義 | **`\int_0^{2\pi}\int_0^{\pi/3}\sin\theta\,d\theta\,d\phi=2\pi\cos\frac\pi3+1`** | 偽 | 成り立たない（偽）（左 3.141…、右 4.141…） | ○ |
| 定義 | **`x''=\sin(x)\cos(x)y'^2,\ y''=-2\frac{\cos(x)}{\sin(x)}x'y',\ x(0)=\frac\pi2,\ y(0)=0,\ x'(0)=0,\ y'(0)=1`** | 真 | 常微分方程式の解曲線 | △ |
| 定義 | スライダー `b=1`、**`2\pi(1-\cos b)+2\pi\cos b=2\pi`** | 真 | 成り立つ（真）（b = 1 のとき） | ○ |
| 定義 | スライダー `b=1`、**`2\pi(1-\cos b)-2\pi\cos b=2\pi`** | 偽 | 成り立たない（偽）（左 −0.5064…、右 6.283…）（b = 1 のとき） | ○ |

### A8 はめ込んだ曲面の正射影

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 定義 | `c(t)=(\cos t,\sin t,0)`、`N(t)=(\cos t,\sin t,0)`、**`c''(t)-(c''(t)\cdot N(t))N(t)=0`** | 真 | 成り立つ（真）。どの点でも、成分が全部等しい | ○ |
| 定義 | `c(t)=(\cos t,\sin t,0)`、**`c''(t)=0`** | 偽 | 断る: 表示中の座標（x, y, z）のどれかを使った式にしてください | × |
| 定義 | `c(t)=\left(\frac{\cos t}{\sqrt2},\frac{\sin t}{\sqrt2},\frac1{\sqrt2}\right)`、**`c''(t)-(c''(t)\cdot c(t))c(t)=0`** | 偽 | 成り立たない（偽）。両辺の値がある、どの点でも、第 3 成分の差（左 − 右）が 0.353553 | ○ |
| 定義 | `c(t)=\left(\frac{\cos t}{\sqrt2},\frac{\sin t}{\sqrt2},\frac1{\sqrt2}\right)`、**`c''(t)-(c''(t)\cdot c(t))c(t)=\left(-\frac{\cos t}{2\sqrt2},-\frac{\sin t}{2\sqrt2},\frac{1}{2\sqrt2}\right)`** | 真 | 成り立つ（真）。両辺が決まるどの t でも（両辺を別々に計算した式が同じ） | ○ |
| 定義 | `c(t)=\left(\frac{\cos t}{\sqrt2},\frac{\sin t}{\sqrt2},\frac1{\sqrt2}\right)`、**`c''(t)-(c''(t)\cdot c(t))c(t)=\left(\frac{\cos t}{2\sqrt2},-\frac{\sin t}{2\sqrt2},\frac{1}{2\sqrt2}\right)`** | 偽 | 断る: 表示中の座標（x, y, z）のどれかを使った式にしてください | × |
| 定義 | `c(t)=(\sin t,0,\cos t)`、**`c''(t)-(c''(t)\cdot c(t))c(t)=0`** | 真 | 成り立つ（真）。どの点でも、成分が全部等しい | ○ |
| 定義 | `c(t)=(\sin t,0,\cos t)`、**`c''(t)+(c''(t)\cdot c(t))c(t)=0`** | 偽 | 断る: 表示中の座標（x, y, z）のどれかを使った式にしてください | × |
| 定義 | `c(t)=\left(\cos t,\sin t,t\right)`、`N(t)=\left(\cos t,\sin t,0\right)`、**`c''(t)-(c''(t)\cdot N(t))N(t)=0`** | 真 | 成り立つ（真）。どの点でも、成分が全部等しい | ○ |
| 定義 | `c(t)=\left(\cos t,\sin t,t\right)`、`N(t)=\left(\cos t,\sin t,0\right)`、**`c''(t)-(c''(t)\cdot N(t))N(t)=(0,0,1)`** | 偽 | 成り立たない（偽）。どの点でも、第 3 成分の差（左 − 右）が −1 | ○ |

### A9 自分の例

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 記号 | `g=\frac{dx^2+dy^2}{y^2}`、**`\Gamma^x_{xy}=-\frac1y`** | 真 | 断る: 変数 'Gamma' はここでは使えません | × |
| 記号 | `g=\frac{dx^2+dy^2}{y^2}`、**`\Gamma^x_{xy}=\frac1y`** | 偽 | 断る: 変数 'Gamma' はここでは使えません | × |
| 記号 | `g=\frac{dx^2+dy^2}{y^2}`、**`\Gamma^y_{xx}=\frac1y`** | 真 | 断る: 変数 'Gamma' はここでは使えません | × |
| 記号 | `g=\frac{dx^2+dy^2}{y^2}`、`Y(x,y)=(1,0)`、**`\nabla_YY=\left(0,\frac1y\right)`** | 真 | 断る: Y は関数です。Y(x) のように引数を書いてください | × |
| 記号 | `g=\frac{dx^2+dy^2}{y^2}`、`Y(x,y)=(1,0)`、**`\nabla_YY=(0,0)`** | 偽 | 断る: Y は関数です。Y(x) のように引数を書いてください | × |
| 記号 | `g=\frac{dx^2+dy^2}{y^2}`、`X(x,y)=(0,1)`、**`\nabla_XX=\left(0,-\frac1y\right)`** | 真 | 断る: X は関数です。X(x) のように引数を書いてください | × |
| 記号 | `g=\frac{dx^2+dy^2}{y^2}`、`X(x,y)=(0,1)`、**`\nabla_XX=(0,0)`** | 偽 | 断る: X は関数です。X(x) のように引数を書いてください | × |
| 定義 | `E(x,y)=\frac1{y^2}`、**`-\frac{1}{2E(x,y)}\frac{\partial}{\partial y}E(x,y)=\frac1y`** | 真 | 成り立つ（真）。どの (x, y) でも等しい（恒等式） | ○ |
| 定義 | `E(x,y)=\frac1{y^2}`、**`-\frac{1}{2E(x,y)}\frac{\partial}{\partial y}E(x,y)=-\frac1y`** | 偽 | 陰関数・厳密値 \text{実数の解はありません} | △ |
| 定義 | `E(x,y)=\frac1{y^2}`、**`\frac{1}{2E(x,y)}\frac{\partial}{\partial y}E(x,y)=-\frac1y`** | 真 | 成り立つ（真）。どの (x, y) でも等しい（恒等式） | ○ |
| 定義 | `p(t)=\tanh t`、`q(t)=\frac{1}{\cosh t}`、**`p''(t)-\frac{2}{q(t)}p'(t)q'(t)=0`** | 真 | 成り立つ（真）。両辺が決まるどの t でも（両辺を別々に計算した式が同じ） | ○ |
| 定義 | `p(t)=\tanh t`、`q(t)=\frac{1}{\cosh t}`、**`p''(t)+\frac{2}{q(t)}p'(t)q'(t)=0`** | 偽 | 成り立たない（偽）。反例: t = 0.7 のとき、左辺 -1.534465・右辺 0 | ○ |
| 定義 | `p(t)=\tanh t`、`q(t)=\frac{1}{\cosh t}`、**`q''(t)+\frac{1}{q(t)}\left(p'(t)^2-q'(t)^2\right)=0`** | 真 | 成り立つ（真）。両辺が決まるどの t でも（両辺を別々に計算した式が同じ） | ○ |
| 定義 | `p(t)=\tanh t`、`q(t)=\frac{1}{\cosh t}`、**`q''(t)-\frac{1}{q(t)}\left(p'(t)^2-q'(t)^2\right)=0`** | 偽 | 成り立たない（偽）。反例: t = 0.7 のとき、左辺 -0.429391・右辺 0 | ○ |
| 定義 | `p(t)=t`、`q(t)=1`、**`q''(t)+\frac{1}{q(t)}\left(p'(t)^2-q'(t)^2\right)=0`** | 偽 | 成り立たない（偽）。反例: t = 0.7 のとき、左辺 1・右辺 0 | ○ |
| 記号 | `X(x,y)=(1,y)`、`Y(x,y)=(y,x)`、`f(x,y)=x^2y`、**`\nabla_X(fY)=f\nabla_XY+(Xf)Y`** | 真 | 断る: f は関数です。f(x) のように引数を書いてください | × |
| 記号 | `X(x,y)=(1,y)`、`Y(x,y)=(y,x)`、`f(x,y)=x^2y`、**`\nabla_X(fY)=f\nabla_XY`** | 偽 | 断る: f は関数です。f(x) のように引数を書いてください | × |
| 記号 | `X(x,y)=(1,y)`、`Y(x,y)=(y,x)`、`f(x,y)=x^2y`、**`\nabla_{fX}Y=f\nabla_XY`** | 真 | 断る: 閉じ括弧 ')' が必要です（9文字目） | × |
| 記号 | `X(x,y)=(1,y)`、`Y(x,y)=(y,x)`、`f(x,y)=x^2y`、**`\nabla_{fX}Y=2f\nabla_XY`** | 偽 | 断る: 閉じ括弧 ')' が必要です（9文字目） | × |
| 記号 | `X(x,y)=(1,y)`、`f(x,y)=x^2y`、**`\nabla_Xf=2xy+x^2y`** | 真 | 断る: f は関数です。f(x) のように引数を書いてください | × |
| 記号 | `X(x,y)=(1,y)`、`f(x,y)=x^2y`、**`\nabla_Xf=2xy`** | 偽 | 断る: f は関数です。f(x) のように引数を書いてください | × |
| 定義 | `X(x,y)=(1,y)`、`Y(x,y)=(y,x)`、`f(x,y)=x^2y`、**`\left(X\cdot\nabla\right)(fY)=f\left(X\cdot\nabla\right)Y+(X\cdot\nabla f)Y`** | 真 | 断る: ここに値が必要です（11文字目） | × |
| 定義 | `X(x,y)=(1,y)`、`Y(x,y)=(y,x)`、`f(x,y)=x^2y`、**`\left(X\cdot\nabla\right)(fY)=f\left(X\cdot\nabla\right)Y`** | 偽 | 断る: ここに値が必要です（11文字目） | × |
| 定義 | `X(x,y)=(1,y)`、`f(x,y)=x^2y`、**`X\cdot\nabla f=2xy+x^2y`** | 真 | 成り立つ（真）。どの点でも、両辺が等しい | ○ |
| 定義 | `X(x,y)=(1,y)`、`Y(x,y)=(y,x)`、**`\lim_{h\to0}\frac{Y((x,y)+hX(x,y))-Y(x,y)}{h}=(y,1)`** | 真 | 断る: ここに値が必要です（46文字目） | × |
| 定義 | `X(x,y)=(1,y)`、`Y(x,y)=(y,x)`、**`\lim_{h\to0}\frac{Y((x,y)+hX(x,y))-Y(x,y)}{h}=(1,y)`** | 偽 | 断る: ここに値が必要です（46文字目） | × |
| 記号 | `X(u,v)=(v,1)`、`Y(u,v)=(uv,u)`、**`\nabla_XY=(v^2+u,v)`** | 真 | 断る: Y は関数です。Y(x) のように引数を書いてください | × |
| 記号 | `X(u,v)=(v,1)`、`Y(u,v)=(uv,u)`、**`\nabla_XY=(v^2,v)`** | 偽 | 断る: Y は関数です。Y(x) のように引数を書いてください | × |
| 定義 | `A(u,v)=u^4`、**`\frac{1}{2A(u,v)}\frac{\partial}{\partial u}A(u,v)=\frac2u`** | 真 | 成り立つ（真）。どの (u, v) でも等しい（恒等式） | ○ |
| 定義 | `A(u,v)=u^4`、**`\frac{1}{2A(u,v)}\frac{\partial}{\partial u}A(u,v)=\frac4u`** | 偽 | 成り立たない（偽）。u = 1 で 左 − 右 = −2・厳密値 \text{実数の解はありません} | ○ |
| 記号 | `g=\begin{pmatrix}1&0\\0&r^2\end{pmatrix}`、**`\Gamma^{\theta}_{r\theta}(0,0)`** | 値が無い | 断る: Gamma_(…) の添字: Gamma が定義されていません（数列なら Gamma_(n) = … の行、ベクトル・行列なら Gamma = … の行を足してください） | × |
| 定義 | `g=\begin{pmatrix}1&0\\0&r^2\end{pmatrix}`、`b(r)=r^2`、**`\frac{b'(0)}{2b(0)}`** | 値が無い | z = f(x, y)（0/0 の形なので、値は決まりません） | ○ |

## B. 外微分・余微分


### B1 外微分

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 記号 | `\omega=x\,dy`、**`d\omega=dx\wedge dy`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ◎ |
| 記号 | `\omega=x\,dy`、**`d\omega=-dx\wedge dy`** | 偽 | 成り立たない（偽）。dx∧dy の係数の差（左 − 右）が 2 | ◎ |
| 記号 | `\omega=x\,dy`、**`d\omega=dy\wedge dx`** | 偽 | 成り立たない（偽）。dx∧dy の係数の差（左 − 右）が 2 | ◎ |
| 記号 | `\omega=x\,dy`、**`d(d\omega)=0`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ◎ |
| 記号 | `\omega=x\,dy`、**`d(d\omega)=dx\wedge dy`** | 偽 | 成り立たない（偽）。dx∧dy の係数の差（左 − 右）が −1 | ◎ |
| 記号 | `\omega=x\,dy`、**`dd\omega=0`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ◎ |
| 記号 | `\omega=x\,dy`、`f(x,y)=x^2y`、**`d(f\omega)=df\wedge\omega+f\,d\omega`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ◎ |
| 記号 | `\omega=x\,dy`、`f(x,y)=x^2y`、**`d(f\omega)=df\wedge\omega-f\,d\omega`** | 偽 | 成り立たない（偽）。(x, y) = (1, 1) で、dx∧dy の係数の差（左 − 右）が 2 | ◎ |
| 記号 | `\omega=x\,dy`、`f(x,y)=x^2y`、**`d(f\omega)=3x^2y\,dx\wedge dy`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ◎ |
| 記号 | `\omega=x\,dy`、`f(x,y)=x^2y`、**`d(f\omega)=2x^2y\,dx\wedge dy`** | 偽 | 成り立たない（偽）。(x, y) = (1, 1) で、dx∧dy の係数の差（左 − 右）が 1 | ◎ |
| 記号 | `f(x,y)=x^2y`、**`d^2f=0`** | 真 | 断る: f は関数です。f(x) のように引数を書いてください | × |
| 記号 | `\omega=P(x,y)\,dx+Q(x,y)\,dy`、**`d\omega=\left(\frac{\partial Q}{\partial x}-\frac{\partial P}{\partial y}\right)dx\wedge dy`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0（P, Q は、どんななめらかな関数でも。偏微分の順は入れ替えてよいとしました） | ◎ |
| 記号 | `\omega=P(x,y)\,dx+Q(x,y)\,dy`、**`d\omega=\left(\frac{\partial Q}{\partial x}+\frac{\partial P}{\partial y}\right)dx\wedge dy`** | 偽 | 一般には成り立たない。反例: P = y なら、dx∧dy の係数の差（左 − 右）が −2 | ◎ |
| 記号 | `f(x,y)=x^2y`、**`d(df)=0`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ◎ |
| 記号 | `f(x,y)=x^2y`、**`d(df)=dx\wedge dy`** | 偽 | 成り立たない（偽）。dx∧dy の係数の差（左 − 右）が −1 | ◎ |
| 記号 | `f(x,y)=x^2y`、**`ddf=0`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ◎ |

### B2 grad・rot・div

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 記号 | `f(x,y,z)=x^2y+\sin z`、**`df=2xy\,dx+x^2\,dy+\cos z\,dz`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ○ |
| 記号 | `f(x,y,z)=x^2y+\sin z`、**`df=2xy\,dx+x^2\,dy-\cos z\,dz`** | 偽 | 成り立たない（偽）。z = 1 で、dz の係数の差（左 − 右）が 1.080605 | ○ |
| 記号 | `f(x,y,z)=x^2y+\sin z`、**`\nabla f=(df)^\sharp`** | 真 | 成り立つ（真）。どの点でも、成分が全部等しい。計量は標準の dx² + dy² + dz² | ○ |
| 記号 | `F(x,y,z)=(yz,x^2,xy+z^2)`、**`\operatorname{rot}F=(\star dF^\flat)^\sharp`** | 真 | 成り立つ（真）。どの点でも、成分が全部等しい。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ○ |
| 記号 | `F(x,y,z)=(yz,x^2,xy+z^2)`、**`\operatorname{rot}F=-(\star dF^\flat)^\sharp`** | 偽 | 成り立たない（偽）。x = 1 で、x 方向の成分の差（左 − 右）が 2。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ○ |
| 記号 | `F(x,y,z)=(yz,x^2,xy+z^2)`、**`\operatorname{div}F=\star d\star F^\flat`** | 真 | 成り立つ（真）。どの点でも、両辺が等しい。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ○ |
| 記号 | `F(x,y,z)=(yz,x^2,xy+z^2)`、**`\operatorname{div}F=-\star d\star F^\flat`** | 偽 | 成り立たない（偽）。z = 1 で、値の差（左 − 右）が 4。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ○ |
| 記号 | **`d(yz\,dy\wedge dz+x^2\,dz\wedge dx+(xy+z^2)\,dx\wedge dy)=2z\,dx\wedge dy\wedge dz`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ○ |
| 記号 | **`d(yz\,dy\wedge dz+x^2\,dz\wedge dx+(xy+z^2)\,dx\wedge dy)=(2z+2x)\,dx\wedge dy\wedge dz`** | 偽 | 成り立たない（偽）。x = 1 で、dx∧dy∧dz の係数の差（左 − 右）が −2 | ○ |
| 記号 | `F(x,y,z)=(yz,x^2,xy+z^2)`、**`\nabla\cdot(\nabla\times F)=0`** | 真 | 成り立つ（真） | ○ |
| 記号 | `f(x,y,z)=x^2y+\sin z`、**`\nabla\times(\nabla f)=0`** | 真 | 成り立つ（真）。どの (x, y, z) でも、両辺の成分が全部等しい | ○ |

### B3 定義 X(ω(Y))−Y(ω(X))−ω([X,Y])

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 記号 | `\omega=x\,dy`、`X(x,y)=(1,y)`、`Y(x,y)=(xy,x)`、**`d\omega(X,Y)=X(\omega(Y))-Y(\omega(X))-\omega([X,Y])`** | 真 | 断る: X の引数は 2 個です（1 個あります） | × |
| 記号 | `\omega=x\,dy`、`X(x,y)=(1,y)`、`Y(x,y)=(xy,x)`、**`d\omega(X,Y)=X(\omega(Y))-Y(\omega(X))`** | 偽 | 断る: X の引数は 2 個です（1 個あります） | × |
| 記号 | `\omega=x\,dy`、`X(x,y)=(1,y)`、`Y(x,y)=(xy,x)`、**`d\omega(X,Y)=X(\omega(Y))-Y(\omega(X))+\omega([X,Y])`** | 偽 | 断る: X の引数は 2 個です（1 個あります） | × |
| 記号 | `\omega=x\,dy`、`X(x,y)=(1,y)`、`Y(x,y)=(xy,x)`、**`d\omega(X,Y)=\mathcal L_X(\omega(Y))-\mathcal L_Y(\omega(X))-\omega([X,Y])`** | 真 | 真か偽か、この方法では決められません | △ |
| 記号 | `\omega=x\,dy`、`X(x,y)=(1,y)`、`Y(x,y)=(xy,x)`、**`d\omega(X,Y)=\mathcal L_X(\omega(Y))-\mathcal L_Y(\omega(X))+\omega([X,Y])`** | 偽 | 真か偽か、この方法では決められません | △ |
| 記号 | `\omega=x\,dy`、`X(x,y)=(1,y)`、`Y(x,y)=(xy,x)`、**`d\omega(X,Y)=x-xy^2`** | 真 | 陰関数 | △ |
| 記号 | `\omega=x\,dy`、`X(x,y)=(1,y)`、`Y(x,y)=(xy,x)`、**`d\omega(X,Y)=x+xy^2`** | 偽 | 陰関数 | △ |
| 定義 | `X(x,y)=(1,y)`、`Y(x,y)=(xy,x)`、**`X\cdot\nabla(x^2)-Y\cdot\nabla(xy)-x\left(X\cdot\nabla x-Y\cdot\nabla y\right)=x-xy^2`** | 真 | 成り立つ（真）。どの点でも、両辺が等しい | ◎ |
| 定義 | `X(x,y)=(1,y)`、`Y(x,y)=(xy,x)`、**`X\cdot\nabla(x^2)-Y\cdot\nabla(xy)=x-xy^2`** | 偽 | 陰関数 | △ |
| 記号 | `\omega=x\,dy`、`X(x,y)=(1,y)`、`Y(x,y)=(xy,x)`、**`(d\omega)(X,Y)=x-xy^2`** | 真 | 陰関数 | △ |
| 記号 | `\omega=x\,dy`、`X(x,y)=(1,y)`、`Y(x,y)=(xy,x)`、**`(d\omega)(X,Y)=x+xy^2`** | 偽 | 陰関数 | △ |
| 記号 | `\omega=x\,dy`、`X(x,y)=(1,y)`、`Y(x,y)=(xy,x)`、**`\forall x,y\in\mathbb R,\ d\omega(X,Y)=x-xy^2`** | 真 | 成り立つ（真） | ◎ |
| 記号 | `\omega=x\,dy`、`X(x,y)=(1,y)`、`Y(x,y)=(xy,x)`、**`\forall x,y\in\mathbb R,\ d\omega(X,Y)=x+xy^2`** | 偽 | 成り立たない（偽）。反例: x = 1、y = 1 | ◎ |
| 記号 | `\omega=x\,dy`、**`(d\omega)_{(2,3)}((1,3),(6,2))=-16`** | 真 | 断る: omega（微分形式の行の名前）は、この式の中ではまだ使えません | × |
| 記号 | `\omega=x\,dy`、**`(d\omega)_{(2,3)}((1,3),(6,2))=16`** | 偽 | 断る: omega（微分形式の行の名前）は、この式の中ではまだ使えません | × |
| 記号 | `\omega=x\,dy`、**`(d\omega)_{(2,3)}((1,3),(6,2))`** | -16 | 断る: omega（微分形式の行の名前）は、この式の中ではまだ使えません | × |
| 記号 | `\omega=x\,dy`、`X(x,y)=(1,y)`、`Y(x,y)=(xy,x)`、**`\iota_Y\iota_Xd\omega=\mathcal L_X(\iota_Y\omega)-\mathcal L_Y(\iota_X\omega)-\iota_{[X,Y]}\omega`** | 真 | 成り立つ（真）。どの点でも、両辺が等しい | ◎ |
| 記号 | `\omega=x\,dy`、`X(x,y)=(1,y)`、`Y(x,y)=(xy,x)`、**`\iota_Y\iota_Xd\omega=\mathcal L_X(\iota_Y\omega)-\mathcal L_Y(\iota_X\omega)+\iota_{[X,Y]}\omega`** | 偽 | 成り立たない（偽）。x = 2 で、値の差（左 − 右）が 4 | ◎ |
| 定義 | `X(x,y)=(1,y)`、`Y(x,y)=(xy,x)`、**`\forall x,y\in\mathbb R,\ X(x,y)\cdot\nabla(x^2)-Y(x,y)\cdot\nabla(xy)-x(1-x)=x-xy^2`** | 真 | 成り立つ（真） | ◎ |
| 定義 | `X(x,y)=(1,y)`、`Y(x,y)=(xy,x)`、**`\forall x,y\in\mathbb R,\ X(x,y)\cdot\nabla(x^2)-Y(x,y)\cdot\nabla(xy)=x-xy^2`** | 偽 | 成り立たない（偽）。反例: x = -1、y = 1 | ◎ |

### B4 定義（小さな四辺形・円のまわりの積分）

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 定義 | `P(x,y)=0`、`Q(x,y)=x`、**`\lim_{h\to0}\frac{1}{h^2}\left(\int_0^hP(t,0)\,dt+\int_0^hQ(h,t)\,dt-\int_0^hP(t,h)\,dt-\int_0^hQ(0,t)\,dt\right)=1`** | 真 | 成り立つ（真） | ◎ |
| 定義 | `P(x,y)=0`、`Q(x,y)=x`、**`\lim_{h\to0}\frac{1}{h^2}\left(\int_0^hP(t,0)\,dt+\int_0^hQ(h,t)\,dt-\int_0^hP(t,h)\,dt-\int_0^hQ(0,t)\,dt\right)=-1`** | 偽 | 成り立たない（偽）（左 1、右 −1） | ◎ |
| 定義 | `P(x,y)=0`、`Q(x,y)=x`、**`\lim_{h\to0}\frac{1}{h^2}\left(\int_0^hP(t,0)\,dt+\int_0^hQ(h,t)\,dt-\int_0^hP(t,h)\,dt-\int_0^hQ(0,t)\,dt\right)`** | 1 | 1 | ◎ |
| 定義 | `P(x,y)=-y^2`、`Q(x,y)=x^2y`、**`\lim_{h\to0}\frac{1}{h^2}\left(\int_0^hP(1+t,2)\,dt+\int_0^hQ(1+h,2+t)\,dt-\int_0^hP(1+t,2+h)\,dt-\int_0^hQ(1,2+t)\,dt\right)`** | 8 | 8.000000000116415 | ◎ |
| 定義 | `P(x,y)=-y^2`、`Q(x,y)=x^2y`、**`\lim_{h\to0}\frac{1}{h^2}\left(\int_0^hP(1+t,2)\,dt+\int_0^hQ(1+h,2+t)\,dt-\int_0^hP(1+t,2+h)\,dt-\int_0^hQ(1,2+t)\,dt\right)=8`** | 真 | 成り立つ（真） | ◎ |
| 定義 | `P(x,y)=-y^2`、`Q(x,y)=x^2y`、**`\lim_{h\to0}\frac{1}{h^2}\left(\int_0^hP(1+t,2)\,dt+\int_0^hQ(1+h,2+t)\,dt-\int_0^hP(1+t,2+h)\,dt-\int_0^hQ(1,2+t)\,dt\right)=0`** | 偽 | 成り立たない（偽）（左 8.000…、右 0） | ◎ |
| 定義 | **`\lim_{r\to0}\frac{1}{\pi r^2}\int_0^{2\pi}(r\cos t)(r\cos t)\,dt`** | 1 | 1 | ◎ |
| 定義 | **`\lim_{r\to0}\frac{1}{\pi r^2}\oint_{x^2+y^2=r^2}x\,dy`** | 1 | 断る: 座標を使う極限の中身に、極限の変数を使う積分・数列の項は、まだ書けません | × |
| 定義 | **`\oint_{x^2+y^2=1}x\,dy=\pi`** | 真 | 成り立つ（真） | ◎ |
| 定義 | **`\oint_{x^2+y^2=1}x\,dy=-\pi`** | 偽 | 成り立たない（偽）（左 3.141…、右 −3.141…） | ◎ |

### B5 余微分

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 記号 | `\omega=x^2\,dx+yz\,dy+xz\,dz`、**`\delta\omega=-(2x+z+x)`** | 真 | 成り立つ（真）。どの点でも、両辺が等しい。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ◎ |
| 記号 | `\omega=x^2\,dx+yz\,dy+xz\,dz`、**`\delta\omega=2x+z+x`** | 偽 | 成り立たない（偽）。(x, z) = (1, 1) で、値の差（左 − 右）が −8。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ◎ |
| 記号 | `\omega=x^2\,dx+yz\,dy+xz\,dz`、**`\delta\delta\omega=0`** | 真 | 成り立つ（真）。どの点でも、両辺が等しい。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ◎ |
| 記号 | `\omega=x^2\,dx+yz\,dy+xz\,dz`、**`\delta\omega=-\star d\star\omega`** | 真 | 成り立つ（真）。どの点でも、両辺が等しい。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ◎ |
| 記号 | `\omega=x^2\,dx+yz\,dy+xz\,dz`、**`\delta\omega=\star d\star\omega`** | 偽 | 成り立たない（偽）。(x, z) = (1, 1) で、値の差（左 − 右）が −8。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ◎ |
| 記号 | `\omega=x^2\,dx+yz\,dy+xz\,dz`、**`d^*\omega=-3x-z`** | 真 | 断る: omega（微分形式の行の名前）は、この式の中ではまだ使えません | × |
| 記号 | `\omega=x^2\,dx+yz\,dy+xz\,dz`、**`d^*\omega=3x+z`** | 偽 | 断る: omega（微分形式の行の名前）は、この式の中ではまだ使えません | × |
| 記号 | `\omega=x^2\,dx+yz\,dy+xz\,dz`、**`d^{\dagger}\omega=-3x-z`** | 真 | 断る: omega（微分形式の行の名前）は、この式の中ではまだ使えません | × |
| 記号 | `\beta=xy\,dy\wedge dz+z^2\,dx\wedge dy`、**`\delta\delta\beta=0`** | 真 | 成り立つ（真）。どの点でも、両辺が等しい。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ◎ |
| 記号 | `\beta=xy\,dy\wedge dz+z^2\,dx\wedge dy`、**`\delta\delta\beta=x`** | 偽 | 成り立たない（偽）。x = 1 で、値の差（左 − 右）が −1。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ◎ |
| 記号 | `\beta=xy\,dy\wedge dz+z^2\,dx\wedge dy`、**`\delta\beta=\star d\star\beta`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ◎ |
| 記号 | `\beta=xy\,dy\wedge dz+z^2\,dx\wedge dy`、**`\delta\beta=-\star d\star\beta`** | 偽 | 成り立たない（偽）。x = 1 で、dz の係数の差（左 − 右）が −2。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ◎ |
| 記号 | `\beta=xy\,dy\wedge dz+z^2\,dx\wedge dy`、**`\delta\beta=-x\,dz`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ◎ |
| 記号 | `\beta=xy\,dy\wedge dz+z^2\,dx\wedge dy`、**`\delta\beta=x\,dz`** | 偽 | 成り立たない（偽）。x = 1 で、dz の係数の差（左 − 右）が −2。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ◎ |
| 記号 | **`\delta\left(xy\,dy\wedge dz+z^2\,dx\wedge dy\right)=-x\,dz`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ◎ |
| 記号 | `f(x,y,z)=x^2y+z^3`、**`(d\delta+\delta d)f=-\Delta f`** | 真 | 断る: 変数 'f' はここでは使えません（パラメータとして定義してください） | × |
| 記号 | `f(x,y,z)=x^2y+z^3`、**`(d\delta+\delta d)f=\Delta f`** | 偽 | 断る: 変数 'f' はここでは使えません（パラメータとして定義してください） | × |
| 記号 | `f(x,y,z)=x^2y+z^3`、**`\delta df=-\Delta f`** | 真 | 成り立つ（真）。どの点でも、両辺が等しい。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ◎ |
| 記号 | `f(x,y,z)=x^2y+z^3`、**`\delta df=\Delta f`** | 偽 | 成り立たない（偽）。(y, z) = (1, 1) で、値の差（左 − 右）が −16。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ◎ |
| 記号 | `f(x,y,z)=x^2y+z^3`、**`\delta df=-2y-6z`** | 真 | 成り立つ（真）。どの点でも、両辺が等しい。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ◎ |
| 記号 | `f(x,y,z)=x^2y+z^3`、**`\delta df=2y+6z`** | 偽 | 成り立たない（偽）。(y, z) = (1, 1) で、値の差（左 − 右）が −16。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ◎ |
| 記号 | `f(x,y,z)=x^2y+z^3`、**`\delta f=0`** | 真 | 成り立たない（偽）。x = 0 の δ の係数が z³ だけ違います（左辺は z³δ(x)） | ‼ |
| 記号 | `f(x,y)=x^3-3xy^2`、**`\delta df=0`** | 真 | 成り立つ（真）。どの点でも、両辺が等しい。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy²。向きは (x, y) の順 | ◎ |
| 記号 | `f(x,y)=x^3-3xy^2`、**`\delta df=1`** | 偽 | 成り立たない（偽）。値の差（左 − 右）が −1。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy²。向きは (x, y) の順 | ◎ |
| 記号 | `f(x,y,z)=x^2y+z^3`、**`\delta(f)=0`** | 真 | 断る: f は関数です。f(x) のように引数を書いてください | × |
| 記号 | `f(x,y,z)=x^2y+z^3`、**`\delta f=1`** | 偽 | 成り立たない（偽）。x = 0 の δ の係数が z³ だけ違います（左辺は z³δ(x)） | ◎ |
| 記号 | `f(x,y,z)=x^2y+z^3`、**`\star d\star f=0`** | 真 | 断る: 3 次元には、4 次の形式はありません | × |
| 記号 | `f(x,y,z)=x^2y+z^3`、**`\delta(df)=-\Delta f`** | 真 | 成り立つ（真）。どの点でも、両辺が等しい。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ◎ |
| 記号 | `f(x,y,z)=x^2y+z^3`、**`\delta(df)=\Delta f`** | 偽 | 成り立たない（偽）。(y, z) = (1, 1) で、値の差（左 − 右）が −16。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ◎ |
| 記号 | `f(x,y,z)=x^2y+z^3`、**`d\delta f+\delta df=-\Delta f`** | 真 | 成り立つ（真）。どの点でも、両辺が等しい。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ◎ |
| 記号 | `f(x,y,z)=x^2y+z^3`、**`d\delta f+\delta df=\Delta f`** | 偽 | 成り立たない（偽）。(y, z) = (1, 1) で、値の差（左 − 右）が −16。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ◎ |
| 記号 | `f(x,y,z)=x^2y+z^3`、**`\Delta_Hf=-\Delta f`** | 真 | 成り立つ（真）。どの点でも、両辺が等しい。Δ_H = dδ + δd（関数では −∇²）。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ◎ |
| 記号 | `f(x,y,z)=x^2y+z^3`、**`\Delta_Hf=\Delta f`** | 偽 | 成り立たない（偽）。(y, z) = (1, 1) で、値の差（左 − 右）が −16。Δ_H = dδ + δd（関数では −∇²）。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ◎ |
| 記号 | `\omega=x^2\,dx+yz\,dy+xz\,dz`、**`d^{\ast}\omega=-3x-z`** | 真 | 断る: omega（微分形式の行の名前）は、この式の中ではまだ使えません | × |
| 記号 | `\omega=x^2\,dx+yz\,dy+xz\,dz`、**`\delta(\omega)=-3x-z`** | 真 | 成り立つ（真）。どの点でも、両辺が等しい。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ◎ |
| 記号 | `\omega=x^2\,dx+yz\,dy+xz\,dz`、**`\delta(\omega)=3x+z`** | 偽 | 成り立たない（偽）。(x, z) = (1, 1) で、値の差（左 − 右）が −8。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ◎ |
| 記号 | `\omega=x^2\,dx+yz\,dy+xz\,dz`、**`\Delta_H\omega=-2\,dx`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0。Δ_H = dδ + δd（関数では −∇²）。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ◎ |
| 記号 | `\omega=x^2\,dx+yz\,dy+xz\,dz`、**`\Delta_H\omega=2\,dx`** | 偽 | 成り立たない（偽）。dx の係数の差（左 − 右）が −4。Δ_H = dδ + δd（関数では −∇²）。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ◎ |
| 記号 | **`\delta\left(x^2\,dx\right)=-2x`** | 真 | 断る: 座標が x だけでは、何次元の図形かが決まりません（計量の行 g = dx² + dy² か、ds² = dx² + dy² を足してください） | × |
| 記号 | **`\delta\left(x^2\,dx\right)=2x`** | 偽 | 断る: 座標が x だけでは、何次元の図形かが決まりません（計量の行 g = dx² + dy² か、ds² = dx² + dy² を足してください） | × |
| 記号 | `f(x,y,z)=x^2y+z^3`、**`\delta f=f`** | 偽 | 成り立たない（偽）。x = 0 の δ の係数が z³ だけ違います（左辺は z³δ(x)） | ◎ |
| 記号 | `f(x,y)=x^2+y^2`、**`\delta f=0`** | 真 | 成り立たない（偽）。x = 0 の δ の係数が y² だけ違います（左辺は y²δ(x)） | ‼ |
| 記号 | `f(x,y)=x+1`、**`\delta f=0`** | 真 | 成り立たない（偽）。x = 0 の δ の係数が 1 だけ違います（左辺は δ(x)） | ‼ |
| 記号 | `f(x,y)=x+1`、**`\delta f=1`** | 偽 | 成り立たない（偽）。x = 0 の δ の係数が 1 だけ違います（左辺は δ(x)） | ◎ |

### B6 星・余微分の成分の式

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 定義 | `A(x,y,z)=x^2`、`B(x,y,z)=yz`、`C(x,y,z)=xz`、**`\star d\star\left(A(x,y,z)\,dx+B(x,y,z)\,dy+C(x,y,z)\,dz\right)=3x+z`** | 真 | 成り立つ（真）。どの点でも、両辺が等しい。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ◎ |
| 定義 | `A(x,y,z)=x^2`、`B(x,y,z)=yz`、`C(x,y,z)=xz`、**`\star d\star\left(A(x,y,z)\,dx+B(x,y,z)\,dy+C(x,y,z)\,dz\right)=-3x-z`** | 偽 | 成り立たない（偽）。(x, z) = (1, 1) で、値の差（左 − 右）が 8。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ◎ |
| 定義 | `A(x,y,z)=x^2`、`B(x,y,z)=yz`、`C(x,y,z)=xz`、**`d\left(A(x,y,z)\,dy\wedge dz+B(x,y,z)\,dz\wedge dx+C(x,y,z)\,dx\wedge dy\right)=(3x+z)\,dx\wedge dy\wedge dz`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ◎ |
| 定義 | `A(x,y,z)=x^2`、`B(x,y,z)=yz`、`C(x,y,z)=xz`、**`d\left(A(x,y,z)\,dy\wedge dz+B(x,y,z)\,dz\wedge dx+C(x,y,z)\,dx\wedge dy\right)=(x+z)\,dx\wedge dy\wedge dz`** | 偽 | 成り立たない（偽）。x = 1 で、dx∧dy∧dz の係数の差（左 − 右）が 2 | ◎ |
| 記号 | `\omega=P(x,y,z)\,dx+Q(x,y,z)\,dy+R(x,y,z)\,dz`、**`\delta\omega=-\frac{\partial P}{\partial x}-\frac{\partial Q}{\partial y}-\frac{\partial R}{\partial z}`** | 真 | 成り立つ（真）。どの点でも、両辺が等しい（P, Q, R は、どんななめらかな関数でも。偏微分の順は入れ替えてよいとしました）。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ◎ |
| 記号 | `\omega=P(x,y,z)\,dx+Q(x,y,z)\,dy+R(x,y,z)\,dz`、**`\delta\omega=\frac{\partial P}{\partial x}+\frac{\partial Q}{\partial y}+\frac{\partial R}{\partial z}`** | 偽 | 一般には成り立たない。反例: P = x、Q = 0、R = 0 なら、値の差（左 − 右）が −2。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ◎ |

### B7 極座標の星と余微分

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 記号 | `ds^2=dr^2+r^2d\theta^2`、**`\star dr=r\,d\theta`** | 真 | 成り立つ（真）。r ≠ 0 の所で、係数の差が全部 0。計量は dr² + r² dθ²。向きは (r, θ) の順。r > 0 の所で | ◎ |
| 記号 | `ds^2=dr^2+r^2d\theta^2`、**`\star dr=d\theta`** | 偽 | 成り立たない（偽）。r = 2 で、dθ の係数の差（左 − 右）が 1。計量は dr² + r² dθ²。向きは (r, θ) の順。r > 0 の所で | ◎ |
| 記号 | `ds^2=dr^2+r^2d\theta^2`、**`\star d\theta=-\frac1r\,dr`** | 真 | 成り立つ（真）。r ≠ 0 の所で、係数の差が全部 0。計量は dr² + r² dθ²。向きは (r, θ) の順。r > 0 の所で | ◎ |
| 記号 | `ds^2=dr^2+r^2d\theta^2`、**`\delta dr=-\frac1r`** | 真 | 成り立つ（真）。r ≠ 0 の所で、両辺が等しい。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は dr² + r² dθ²。向きは (r, θ) の順。r > 0 の所で | ◎ |
| 記号 | `ds^2=dr^2+r^2d\theta^2`、**`\delta dr=\frac1r`** | 偽 | 成り立たない（偽）。r = 1 で、値の差（左 − 右）が −2。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は dr² + r² dθ²。向きは (r, θ) の順。r > 0 の所で | ◎ |
| 記号 | `ds^2=dr^2+r^2d\theta^2`、**`\delta dr=0`** | 偽 | 成り立たない（偽）。r = 1 で、値の差（左 − 右）が −1。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は dr² + r² dθ²。向きは (r, θ) の順。r > 0 の所で | ◎ |
| 記号 | `ds^2=dr^2+r^2d\theta^2`、**`\delta d\theta=0`** | 真 | 成り立つ（真）。r ≠ 0 の所で、両辺が等しい。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は dr² + r² dθ²。向きは (r, θ) の順。r > 0 の所で | ◎ |
| 記号 | `ds^2=dr^2+r^2d\theta^2`、**`\delta(r^2\,dr)=-3r`** | 真 | 成り立つ（真）。r ≠ 0 の所で、両辺が等しい。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は dr² + r² dθ²。向きは (r, θ) の順。r > 0 の所で | ◎ |
| 記号 | `ds^2=dr^2+r^2d\theta^2`、**`\delta(r^2\,dr)=-2r`** | 偽 | 成り立たない（偽）。r = 1 で、値の差（左 − 右）が −1。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は dr² + r² dθ²。向きは (r, θ) の順。r > 0 の所で | ◎ |
| 記号 | `ds^2=dr^2+r^2d\theta^2`、**`\delta(r^2\,d\theta)=0`** | 真 | 成り立つ（真）。r ≠ 0 の所で、両辺が等しい。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は dr² + r² dθ²。向きは (r, θ) の順。r > 0 の所で | ◎ |
| 記号 | `ds^2=dr^2+r^2d\theta^2`、`f(r,\theta)=r^3\cos\theta`、**`\delta df=-8r\cos\theta`** | 真 | 成り立つ（真）。r ≠ 0 の所で、両辺が等しい。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は dr² + r² dθ²。向きは (r, θ) の順。r > 0 の所で | ◎ |
| 記号 | `ds^2=dr^2+r^2d\theta^2`、`f(r,\theta)=r^3\cos\theta`、**`\delta df=8r\cos\theta`** | 偽 | 成り立たない（偽）。(r, θ) = (1, 1) で、値の差（左 − 右）が −8.644837。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は dr² + r² dθ²。向きは (r, θ) の順。r > 0 の所で | ◎ |
| 定義 | `ds^2=dr^2+r^2d\theta^2`、`f(r,\theta)=r^3\cos\theta`、**`-\frac1r\frac{\partial}{\partial r}\left(r\frac{\partial}{\partial r}f(r,\theta)\right)-\frac1{r^2}\frac{\partial^2}{\partial\theta^2}f(r,\theta)=-8r\cos\theta`** | 真 | 成り立つ（真）。どの (r, θ) でも等しい（恒等式） | ◎ |
| 定義 | `ds^2=dr^2+r^2d\theta^2`、`f(r,\theta)=r^3\cos\theta`、**`-\frac1r\frac{\partial}{\partial r}\left(r\frac{\partial}{\partial r}f(r,\theta)\right)-\frac1{r^2}\frac{\partial^2}{\partial\theta^2}f(r,\theta)=8r\cos\theta`** | 偽 | 成り立たない（偽）。(r, θ) = (1, 1) で 左 − 右 = −8.644837 | ◎ |

### B8 内積での定義

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 定義 | **`\int_{-1}^1\int_{-1}^1(-2x(1-y^2))(xy^2)\,dx\,dy=\int_{-1}^1\int_{-1}^1(1-x^2)(1-y^2)(-y^2)\,dx\,dy`** | 真 | 成り立つ（真） | ◎ |
| 定義 | **`\int_{-1}^1\int_{-1}^1(-2x(1-y^2))(xy^2)\,dx\,dy=\int_{-1}^1\int_{-1}^1(1-x^2)(1-y^2)y^2\,dx\,dy`** | 偽 | 成り立たない（偽）（左 −0.3555…、右 0.3555…） | ◎ |
| 記号 | `a(x,y)=(1-x^2)(1-y^2)`、`\beta=xy^2\,dx`、`D=[-1,1]\times[-1,1]`、**`\iint_D\langle da,\beta\rangle\,dA=\iint_Da\,\delta\beta\,dA`** | 真 | 読めない: ⟨ の閉じ括弧 ⟩ がありません | × |
| 記号 | `a(x,y)=(1-x^2)(1-y^2)`、`\beta=xy^2\,dx`、`D=[-1,1]\times[-1,1]`、**`\iint_D\langle da,\beta\rangle\,dA=-\iint_Da\,\delta\beta\,dA`** | 偽 | 読めない: ⟨ の閉じ括弧 ⟩ がありません | × |
| 記号 | `a(x,y)=(1-x^2)(1-y^2)`、`\beta=xy^2\,dx`、`D=[-1,1]\times[-1,1]`、**`\int_Dda\wedge\star\beta=\int_Da\wedge\star\delta\beta`** | 真 | 真か偽か、この方法では決められません。計量は標準の dx² + dy²。向きは (x, y) の順。δ = (−1)^(n(k+1)+1) ⋆d⋆ | △ |
| 記号 | `a(x,y)=(1-x^2)(1-y^2)`、`\beta=xy^2\,dx`、`D=[-1,1]\times[-1,1]`、**`\int_Dda\wedge\star\beta=-\int_Da\wedge\star\delta\beta`** | 偽 | 真か偽か、この方法では決められません。計量は標準の dx² + dy²。向きは (x, y) の順。δ = (−1)^(n(k+1)+1) ⋆d⋆ | △ |
| 記号 | `a(x,y)=(1-x^2)(1-y^2)`、`\beta=xy^2\,dx`、**`\int_{[-1,1]\times[-1,1]}da\wedge\star\beta=-\frac{16}{45}`** | 真 | 断る: ここに値が必要です（48文字目） | × |
| 記号 | `a(x,y)=(1-x^2)(1-y^2)`、`\beta=xy^2\,dx`、**`\int_{[-1,1]\times[-1,1]}da\wedge\star\beta=\frac{16}{45}`** | 偽 | 断る: ここに値が必要です（48文字目） | × |
| 定義 | `a(x)=\sin(\pi x)`、`b(x)=x^2`、**`\int_0^1a'(x)b(x)\,dx=-\int_0^1a(x)b'(x)\,dx`** | 真 | 成り立つ（真） | ◎ |
| 定義 | `a(x)=\sin(\pi x)`、`b(x)=x^2`、**`\int_0^1a'(x)b(x)\,dx=\int_0^1a(x)b'(x)\,dx`** | 偽 | 成り立たない（偽）（左 −0.6366…、右 0.6366…） | ◎ |
| 定義 | `a(x)=x`、`b(x)=x^2`、**`\int_0^1a'(x)b(x)\,dx=-\int_0^1a(x)b'(x)\,dx`** | 偽 | 成り立たない（偽）（左 0.3333…、右 −0.6666…） | ◎ |
| 記号 | `a(x,y)=(1-x^2)(1-y^2)`、`\beta=xy^2\,dx`、**`\int_{-1}^1\int_{-1}^1\langle da,\beta\rangle\,dx\,dy=-\frac{16}{45}`** | 真 | 読めない: ⟨ の閉じ括弧 ⟩ がありません | × |
| 記号 | `a(x,y)=(1-x^2)(1-y^2)`、`\beta=xy^2\,dx`、**`\int_{-1}^1\int_{-1}^1\langle da,\beta\rangle\,dx\,dy=\frac{16}{45}`** | 偽 | 読めない: ⟨ の閉じ括弧 ⟩ がありません | × |
| 記号 | `a(x,y)=(1-x^2)(1-y^2)`、`\beta=xy^2\,dx`、**`\langle da,\beta\rangle=-2x^2y^2(1-y^2)`** | 真 | 成り立つ（真）。どの点でも、両辺が等しい。計量は標準の dx² + dy² | ◎ |
| 記号 | `a(x,y)=(1-x^2)(1-y^2)`、`\beta=xy^2\,dx`、**`\langle da,\beta\rangle=2x^2y^2(1-y^2)`** | 偽 | 成り立たない（偽）。(x, y) = (3, 2) で、値の差（左 − 右）が 432。計量は標準の dx² + dy² | ◎ |
| 記号 | `a(x,y)=(1-x^2)(1-y^2)`、`\beta=xy^2\,dx`、**`da\wedge\star\beta=-2x^2y^2(1-y^2)\,dx\wedge dy`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0。計量は標準の dx² + dy²。向きは (x, y) の順 | ◎ |
| 記号 | `a(x,y)=(1-x^2)(1-y^2)`、`\beta=xy^2\,dx`、**`da\wedge\star\beta=2x^2y^2(1-y^2)\,dx\wedge dy`** | 偽 | 成り立たない（偽）。(x, y) = (3, 2) で、dx∧dy の係数の差（左 − 右）が 432。計量は標準の dx² + dy²。向きは (x, y) の順 | ◎ |
| 記号 | `a(x,y)=(1-x^2)(1-y^2)`、`\beta=xy^2\,dx`、**`d(a\star\beta)=da\wedge\star\beta-a\wedge\star\delta\beta`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0。計量は標準の dx² + dy²。向きは (x, y) の順。δ = (−1)^(n(k+1)+1) ⋆d⋆ | ◎ |
| 記号 | `a(x,y)=(1-x^2)(1-y^2)`、`\beta=xy^2\,dx`、**`d(a\star\beta)=da\wedge\star\beta+a\wedge\star\delta\beta`** | 偽 | 成り立たない（偽）。(x, y) = (0, 3) で、dx∧dy の係数の差（左 − 右）が −144。計量は標準の dx² + dy²。向きは (x, y) の順。δ = (−1)^(n(k+1)+1) ⋆d⋆ | ◎ |

### B9 自分の例

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 記号 | `\omega=x_1\,dx_2+x_3x_4\,dx_1`、**`d\omega=dx_1\wedge dx_2+x_4\,dx_3\wedge dx_1+x_3\,dx_4\wedge dx_1`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ○ |
| 記号 | `\omega=x_1\,dx_2+x_3x_4\,dx_1`、**`d\omega=dx_1\wedge dx_2+x_4\,dx_1\wedge dx_3+x_3\,dx_4\wedge dx_1`** | 偽 | 成り立たない（偽）。x_4 = 1 で、dx_1∧dx_3 の係数の差（左 − 右）が −2 | ○ |
| 記号 | `\eta=u^2\,dv`、**`d\eta=2u\,du\wedge dv`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ○ |
| 記号 | `\eta=u^2\,dv`、**`d\eta=2u\,dv\wedge du`** | 偽 | 成り立たない（偽）。u = 1 で、du∧dv の係数の差（左 − 右）が 4 | ○ |
| 記号 | `\eta=u^2\,dv`、**`\delta\eta=0`** | 真 | 成り立つ（真）。どの点でも、両辺が等しい。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の du² + dv²。向きは (u, v) の順 | ○ |
| 記号 | `\eta=v\,dv`、**`d\eta=0`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ○ |
| 記号 | `\eta=v\,dv`、**`d\eta=dv`** | 偽 | 成り立たない（偽）。dv の係数の差（左 − 右）が −1 | ○ |
| 記号 | `\omega=\frac{-y\,dx+x\,dy}{x^2+y^2}`、**`d\omega=0`** | 真 | 成り立つ（真）。x²+y² ≠ 0 の所で、係数の差が全部 0 | ○ |
| 記号 | `\omega=\frac{-y\,dx+x\,dy}{x^2+y^2}`、**`d\omega=dx\wedge dy`** | 偽 | 成り立たない（偽）。(x, y) = (1, 1) で、dx∧dy の係数の差（左 − 右）が −1 | ○ |
| 記号 | `\omega=\frac{-y\,dx+x\,dy}{x^2+y^2}`、**`\delta\omega=0`** | 真 | 成り立つ（真）。x²+y² ≠ 0 の所で、両辺が等しい。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy²。向きは (x, y) の順 | ○ |
| 記号 | `\omega=\frac{-y\,dx+x\,dy}{x^2+y^2}`、**`\oint_{x^2+y^2=1}\omega=2\pi`** | 真 | 成り立つ（真） | ○ |
| 記号 | `\omega=\frac{-y\,dx+x\,dy}{x^2+y^2}`、**`\oint_{x^2+y^2=1}\omega=0`** | 偽 | 成り立たない（偽）（左 6.283…、右 0） | ○ |
| 記号 | `\omega=\frac{x\,dx+y\,dy}{x^2+y^2}`、**`\delta\omega=0`** | 真 | 成り立つ（真）。x²+y² ≠ 0 の所で、両辺が等しい。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy²。向きは (x, y) の順 | ○ |
| 記号 | `\omega=\frac{x\,dx+y\,dy}{x^2+y^2}`、**`\delta\omega=1`** | 偽 | 成り立たない（偽）。値の差（左 − 右）が −1。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy²。向きは (x, y) の順 | ○ |
| 記号 | `\omega=e^{xy}\,dx`、**`d\omega=-xe^{xy}\,dx\wedge dy`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ○ |
| 記号 | `\omega=e^{xy}\,dx`、**`d\omega=xe^{xy}\,dx\wedge dy`** | 偽 | 成り立たない（偽）。(x, y) = (1, 1) で、dx∧dy の係数の差（左 − 右）が −5.436564 | ○ |
| 記号 | `\omega=e^{xy}\,dx`、**`\delta\omega=-ye^{xy}`** | 真 | 成り立つ（真）。どの点でも、両辺が等しい。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy²。向きは (x, y) の順 | ○ |
| 記号 | `\omega=e^{xy}\,dx`、**`\delta\omega=ye^{xy}`** | 偽 | 成り立たない（偽）。(x, y) = (1, 1) で、値の差（左 − 右）が −5.436564。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy²。向きは (x, y) の順 | ○ |
| 記号 | スライダー `k=3`、`\omega=x^k\,dy`、**`d\omega=3x^2\,dx\wedge dy`** | 真 | 成り立つ（真）。スライダーの今の値で、係数の差が全部 0 | ○ |
| 記号 | スライダー `k=3`、`\omega=x^k\,dy`、**`d\omega=2x^2\,dx\wedge dy`** | 偽 | 成り立たない（偽）。x = 1 で、dx∧dy の係数の差（左 − 右）が 1 | ○ |
| 記号 | `\omega=\|x\|\,dy`、**`d\omega=dx\wedge dy`** | 偽 | 成り立たない（偽）。x = −5/3 で、dx∧dy の係数の差（左 − 右）が −2 | ○ |
| 記号 | `\omega=\|x\|\,dy`、**`d\omega=0`** | 偽 | 成り立たない（偽）。x = 1 で、dx∧dy の係数の差（左 − 右）が 1 | ○ |
| 記号 | `\eta=v\,dv`、**`d\eta=du\wedge dv`** | 偽 | 成り立たない（偽）。du∧dv の係数の差（左 − 右）が −1 | ○ |
| 記号 | `\omega=y\,dx+z\,dy+x\,dz`、**`\star d\omega=-(dx+dy+dz)`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ○ |
| 記号 | `\omega=y\,dx+z\,dy+x\,dz`、**`\star d\omega=dx+dy+dz`** | 偽 | 成り立たない（偽）。dx の係数の差（左 − 右）が −2。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ○ |
| 記号 | `\omega=y\,dx+z\,dy+x\,dz`、**`\delta\omega=0`** | 真 | 成り立つ（真）。どの点でも、両辺が等しい。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ○ |
| 記号 | `\omega=y\,dx+z\,dy+x\,dz`、**`\delta d\omega=0`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ○ |
| 記号 | `\omega=y\,dx+z\,dy+x\,dz`、**`\delta d\omega=dx`** | 偽 | 成り立たない（偽）。dx の係数の差（左 − 右）が −1。δ = (−1)^(n(k+1)+1) ⋆d⋆。計量は標準の dx² + dy² + dz²。向きは (x, y, z) の順 | ○ |
