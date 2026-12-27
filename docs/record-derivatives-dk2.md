# いろいろな微分の点検（dk2。2026-12-27）

共変・外・余・ラドン–ニコディム・リー・擬の 6 種類の微分を、「記号の形」と「定義どおりの形」で書いて、今の計算エンジンの答えを記録したもの（外と余は B にまとめた）。
エンジンと画面は直していない。正しく答えた行は `core/tests/derivative_audit_dk2.rs` のふつうのテスト、‼ と × は同じファイルの `#[ignore]` のテスト（正しい答えを期待値にした）。

**直した後（担当 da3。2026-12-27）**: テストの `#[ignore]` の 267 行のうち 264 行が正しい答えになり、ふだん流れるテストへ移した（うち 36 行は、この担当の前にもう直っていた）。残り 3 行と理由は `derivative_audit_dk2.rs` の `#[ignore]` の文。
下の表の「出た答え」「分類」は、直す前のまま。`f(x)=(1-x^2)^2(1+x)` との $\langle Du,f\rangle$ の 2 行は、$f$ が遠くで 0 にならず両辺が ∞ に発散するので、期待値を「値が無い」に直した。

| 種類 | 行 | ◎ | ○ | △ | × | ‼ |
|---|---|---|---|---|---|---|
| A. 共変微分 | 148 | 0 | 58 | 3 | 87 | 0 |
| B. 外微分・余微分 | 168 | 93 | 39 | 9 | 24 | 3 |
| C. ラドン–ニコディム微分 | 284 | 177 | 0 | 18 | 61 | 28 |
| D. リー微分 | 171 | 60 | 41 | 32 | 31 | 7 |
| E. 擬微分（擬微分作用素・弱微分） | 248 | 52 | 73 | 24 | 76 | 23 |
| 合計 | 1019 | 382 | 211 | 86 | 279 | 61 |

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

## C. ラドン–ニコディム微分


### C1 密度の記号

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 記号 | `\mu=\lambda`、`\nu(A)=\int_A2x\,dx`、**`\frac{d\nu}{d\mu}=2x`** | 真 | 断る: 関数は、f(x) のように引数を書いて使ってください | × |
| 記号 | `\mu=\lambda`、`\nu(A)=\int_A2x\,dx`、**`\frac{d\nu}{d\mu}=x`** | 偽 | 断る: 関数は、f(x) のように引数を書いて使ってください | × |
| 記号 | `\mu=\lambda`、`\nu(A)=\int_A2x\,dx`、**`\frac{d\nu}{d\mu}(x)=2x`** | 真 | 陰関数（密度は、μ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。μ の無い所は 0 とした）） | △ |
| 記号 | `\mu=\lambda`、`\nu(A)=\int_A2x\,dx`、**`\frac{d\nu}{d\mu}(x)=3x`** | 偽 | 陰関数（密度は、μ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。μ の無い所は 0 とした））・厳密値 x=0 | △ |
| 記号 | `\mu=\lambda`、`\nu(A)=\int_A2x\,dx`、**`\frac{d\nu}{d\mu}\left(\frac12\right)`** | 1 | 1 | ◎ |
| 記号 | `\mu=\lambda`、`\nu(A)=\int_A2x\,dx`、**`\frac{d\nu}{d\mu}\left(\frac12\right)=1`** | 真 | 成り立つ（真）（密度は、μ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。μ の無い所は 0 とした）） | ◎ |
| 記号 | `\mu=\lambda`、`\nu(A)=\int_A2x\,dx`、**`\frac{d\nu}{d\mu}\left(\frac12\right)=\frac12`** | 偽 | 成り立たない（偽）（左 1、右 0.5）（密度は、μ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。μ の無い所は 0 とした）） | ◎ |
| 記号 | `\mu=\lambda`、`\nu(A)=\int_A2x\,dx`、**`\nu\ll\mu`** | 真 | 成り立つ（真）。絶対連続: μ で測って 0 の集合は、ν で測っても 0（点の重みと密度を、部分ごとに比べた） | ◎ |
| 記号 | `\mu=\lambda`、`\nu(A)=\int_A2x\,dx`、**`\nu\perp\mu`** | 偽 | 成り立たない（偽）。互いに特異でない: 区間 (−∞, ∞) では、どちらの密度も 0 でない | ◎ |
| 記号 | `\mu=\lambda\|_{[0,1]}`、`d\nu=2x\,d\mu`、**`\frac{d\nu}{d\mu}=2x`** | 真 | 断る: 関数は、f(x) のように引数を書いて使ってください | × |
| 記号 | `\mu=\lambda\|_{[0,1]}`、`d\nu=2x\,d\mu`、**`\frac{d\nu}{d\mu}=x`** | 偽 | 断る: 関数は、f(x) のように引数を書いて使ってください | × |
| 記号 | `\mu=\lambda\|_{[0,1]}`、`d\nu=2x\,d\mu`、**`\frac{d\nu}{d\mu}(x)=2x`** | 真 | 陰関数（密度は、μ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。μ の無い所は 0 とした）） | △ |
| 記号 | `\mu=\lambda\|_{[0,1]}`、`d\nu=2x\,d\mu`、**`\nu\ll\mu`** | 真 | 成り立つ（真）。絶対連続: μ で測って 0 の集合は、ν で測っても 0（点の重みと密度を、部分ごとに比べた） | ◎ |
| 記号 | `\mu=\lambda\|_{[0,1]}`、`d\nu=2x\,d\mu`、**`\nu\not\ll\mu`** | 偽 | 成り立たない（偽）。絶対連続: μ で測って 0 の集合は、ν で測っても 0（点の重みと密度を、部分ごとに比べた） | ◎ |
| 記号 | `d\nu=2x\,dx`、**`\frac{d\nu}{d\lambda}=2x`** | 真 | 断る: 関数は、f(x) のように引数を書いて使ってください | × |
| 記号 | `d\nu=2x\,dx`、**`\frac{d\nu}{d\lambda}=x^2`** | 偽 | 断る: 関数は、f(x) のように引数を書いて使ってください | × |
| 記号 | `d\nu=2x\,dx`、**`\frac{d\nu}{d\lambda}(3)=6`** | 真 | 成り立つ（真）（密度は、λ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。λ の無い所は 0 とした）） | ◎ |
| 記号 | `d\nu=2x\,dx`、**`\frac{d\nu}{d\lambda}(3)=9`** | 偽 | 成り立たない（偽）（左 6、右 9）（密度は、λ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。λ の無い所は 0 とした）） | ◎ |
| 記号 | `d\nu=2x\,dx`、**`\frac{d\nu}{dx}=2x`** | 真 | 断る: 測度は数ではありません。μ([0, 1]) のように、集合を入れて使ってください | × |
| 記号 | `d\nu=2x\,dx`、**`\nu'(x)=2x`** | 真 | 断る: 変数 'nu' はここでは使えません | × |
| 記号 | `\mu=\lambda`、`\nu(A)=\int_A2x\,dx`、**`\forall x\in\mathbb R,\ \frac{d\nu}{d\mu}(x)=2x`** | 真 | 不等式の領域（密度は、μ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。μ の無い所は 0 とした）） | △ |
| 記号 | `\mu=\lambda`、`\nu(A)=\int_A2x\,dx`、**`\forall x\in\mathbb R,\ \frac{d\nu}{d\mu}(x)=3x`** | 偽 | 図形なし（密度は、μ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。μ の無い所は 0 とした））（空集合） | △ |
| 記号 | `\mu=\lambda`、`\nu(A)=\int_A2x\,dx`、**`\forall x\in[0,1],\ \frac{d\nu}{d\mu}(x)=2x`** | 真 | 不等式の領域（密度は、μ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。μ の無い所は 0 とした）） | △ |
| 記号 | `\mu=\lambda`、`\nu(A)=\int_A2x\,dx`、**`\forall x\in[0,1],\ \frac{d\nu}{d\mu}(x)=3x`** | 偽 | 図形なし（密度は、μ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。μ の無い所は 0 とした））（空集合） | △ |
| 記号 | `\mu=\lambda`、`\nu(A)=\int_A2x\,dx`、**`\frac{d\nu}{d\mu}=2x\ \lambda\text{-a.e.}`** | 真 | ほとんど至る所で成り立つ（真）: 違う所の測度は 0 | ◎ |
| 記号 | `\mu=\lambda`、`\nu(A)=\int_A2x\,dx`、**`d\nu=2x\,d\mu`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ‼ |
| 記号 | `\mu=\lambda`、`\nu(A)=\int_A2x\,dx`、**`d\nu=3x\,d\mu`** | 偽 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ‼ |
| 記号 | `\nu(A)=\int_A2x\,dx`、**`d\nu=2x\,dx`** | 真 | 断る: 集合 jet_A は定義されていません（jet_A = {(x, y) \| …} の行を足してください） | × |
| 記号 | `\nu(A)=\int_A2x\,dx`、**`d\nu=3x\,dx`** | 偽 | 断る: 集合 jet_A は定義されていません（jet_A = {(x, y) \| …} の行を足してください） | × |
| 記号 | `\nu(A)=\int_A2x\,dx`、**`d\nu=3x\,d\lambda`** | 偽 | 測度 ν（密度） | △ |

### C2 定義（区間・和・スライダー）

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 定義 | `\mu=\lambda`、`\nu(A)=\int_A2x\,dx`、**`\nu([0,1])=\int_{[0,1]}\frac{d\nu}{d\mu}\,d\mu`** | 真 | 成り立つ（真） | ◎ |
| 定義 | `\mu=\lambda`、`\nu(A)=\int_A2x\,dx`、**`\nu([0,1])=2\int_{[0,1]}\frac{d\nu}{d\mu}\,d\mu`** | 偽 | 成り立たない（偽）（左 1、右 2） | ◎ |
| 定義 | `\mu=\lambda`、`\nu(A)=\int_A2x\,dx`、**`\nu\left([0,\frac12]\cup[\frac34,1]\right)=\int_{[0,\frac12]\cup[\frac34,1]}2x\,d\mu`** | 真 | 成り立つ（真） | ◎ |
| 定義 | `\mu=\lambda`、`\nu(A)=\int_A2x\,dx`、**`\nu\left([0,\frac12]\cup[\frac34,1]\right)=\int_{[0,\frac12]\cup[\frac34,1]}x\,d\mu`** | 偽 | 成り立たない（偽）（左 0.6875、右 0.3437…） | ◎ |
| 定義 | `\nu(A)=\int_A2x\,dx`、**`\nu\left([0,\frac12]\cup[\frac34,1]\right)`** | 0.6875 | 0.6875 | ◎ |
| 定義 | `\nu(A)=\int_A2x\,dx`、**`\nu([0,1])`** | 1 | 1 | ◎ |
| 定義 | `\mu=\lambda`、`\nu(A)=\int_A2x\,dx`、**`\int_{[0,1]}\frac{d\nu}{d\mu}\,d\mu`** | 1 | 1 | ◎ |
| 定義 | スライダー `a=0.3`、`\mu=\lambda`、`\nu(A)=\int_A2x\,dx`、`A=[0,a]`、**`\nu(A)=\int_A\frac{d\nu}{d\mu}\,d\mu`** | 真 | 成り立つ（真）（a = 0.3 のとき）（保存した行の読みでは: 測度 ν（密度）（密度は、μ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。μ の無い所は 0 とした））） | ◎ |
| 定義 | スライダー `a=0.3`、`\mu=\lambda`、`\nu(A)=\int_A2x\,dx`、`A=[0,a]`、**`\nu(A)=\int_A\frac{d\nu}{d\mu}\,d\mu+1`** | 偽 | 成り立たない（偽）（左 0.09、右 1.09）（a = 0.3 のとき）（保存した行の読みでは: 断る: ν は増えるだけの集合関数ではありません。ν(∅) = 1 です。∅ での値は 0 にしてください） | ◎ |
| 定義 | スライダー `a=0.3`、`\nu(A)=\int_A2x\,dx`、`A=[0,a]`、**`\nu(A)`** | 0.09 | 0.09 | ◎ |
| 定義 | スライダー `a=0.3`、`\nu(A)=\int_A2x\,dx`、`A=[0,a]`、**`\nu(A)=a^2`** | 真 | 成り立つ（真）（a = 0.3 のとき） | ◎ |
| 定義 | スライダー `a=0.3`、`\nu(A)=\int_A2x\,dx`、`A=[0,a]`、**`\nu(A)=a`** | 偽 | 成り立たない（偽）（左 0.09、右 0.3）（a = 0.3 のとき） | ◎ |
| 定義 | スライダー `a=0.3`、**`\int_0^a2x\,dx`** | 0.09 | 0.09 | ◎ |
| 定義 | `\nu(A)=\int_A2x\,dx`、**`\forall a\in[0,1],\ \nu([0,a])=a^2`** | 真 | 断る: 数値では決められません（集合の区間の端を全部は見つけられませんでした。範囲を区切ると決まることがあります） | × |
| 定義 | `\nu(A)=\int_A2x\,dx`、**`\forall a\in[0,1],\ \nu([0,a])=a`** | 偽 | 断る: 数値では決められません（集合の区間の端を全部は見つけられませんでした。範囲を区切ると決まることがあります） | × |
| 定義 | `\nu(A)=\int_A2x\,dx`、**`\forall A,\ \nu(A)=\int_A\frac{d\nu}{d\lambda}\,d\lambda`** | 真 | 断る: 集合 A は定義されていません（A = {(x, y) \| …} の行を足してください） | × |
| 定義 | スライダー `a=0.3`、`\nu(A)=\int_A2x\,dx`、**`\nu([0,a])=\int_{[0,a]}\frac{d\nu}{d\lambda}\,d\lambda`** | 真 | 成り立つ（真）（a = 0.3 のとき） | ◎ |
| 定義 | スライダー `a=0.3`、`\nu(A)=\int_A2x\,dx`、**`\nu([0,a])=2\int_{[0,a]}\frac{d\nu}{d\lambda}\,d\lambda`** | 偽 | 成り立たない（偽）（左 0.09、右 0.18）（a = 0.3 のとき） | ◎ |
| 定義 | スライダー `a=0.3`、`\nu(A)=\int_A2x\,dx`、**`\nu([a,1])=1-a^2`** | 真 | 成り立つ（真）（a = 0.3 のとき） | ◎ |
| 定義 | スライダー `a=0.3`、`\nu(A)=\int_A2x\,dx`、**`\nu([a,1])=1-a`** | 偽 | 成り立たない（偽）（左 0.91、右 0.7）（a = 0.3 のとき） | ◎ |
| 定義 | スライダー `a=0.3`、`\nu(A)=\int_A2x\,dx`、**`\nu([0,a]\cup[\frac12,1])=a^2+\frac34`** | 真 | 成り立つ（真）（a = 0.3 のとき） | ◎ |
| 定義 | スライダー `a=0.3`、`\nu(A)=\int_A2x\,dx`、**`\nu([0,a]\cup[\frac12,1])=a^2+\frac12`** | 偽 | 成り立たない（偽）（左 0.84、右 0.59）（a = 0.3 のとき） | ◎ |
| 定義 | スライダー `q=0.01`、**`\lambda([\frac12-q,\frac12+q])`** | 0.02 | 0.020000000000000018 | ◎ |
| 定義 | スライダー `q=0.01`、**`\lambda([0.5-q,0.5+q])`** | 0.02 | 0.020000000000000018 | ◎ |
| 定義 | スライダー `q=0.01`、**`\lambda([-q,q])`** | 0.02 | 0.02 | ◎ |
| 定義 | スライダー `q=0.01`、**`\lambda([0,q])`** | 0.01 | 0.01 | ◎ |
| 定義 | スライダー `q=0.01`、**`\lambda([0,1+q])`** | 1.01 | 1.01 | ◎ |
| 定義 | スライダー `q=0.01`、**`\lambda([\frac12-q,\frac12+q])=2q`** | 真 | 成り立つ（真）（q = 0.01 のとき） | ◎ |
| 定義 | スライダー `q=0.01`、**`\lambda([\frac12-q,\frac12+q])=0`** | 偽 | 成り立たない（偽）（左 0.02000…、右 0）（q = 0.01 のとき） | ◎ |
| 定義 | スライダー `q=0.3`、**`\lambda([\frac12-q,\frac12+q])`** | 0.6 | 0.6000000000000001 | ◎ |
| 定義 | スライダー `q=0.3`、**`\lambda([\frac12-q,\frac12+q])=2q`** | 真 | 成り立つ（真）（q = 0.3 のとき） | ◎ |
| 定義 | スライダー `q=0.3`、**`\lambda([\frac12-q,\frac12+q])=q`** | 偽 | 成り立たない（偽）（左 0.6000…、右 0.3）（q = 0.3 のとき） | ◎ |
| 定義 | スライダー `q=0.05`、**`\lambda([\frac12-q,\frac12+q])`** | 0.1 | 0.10000000000000003 | ◎ |
| 定義 | スライダー `q=0.05`、**`\lambda([2-q,2+q])`** | 0.1 | 0.09999999999999987 | ◎ |
| 定義 | スライダー `q=0.01`、`\nu(A)=\int_A2x\,dx`、**`\nu([\frac12-q,\frac12+q])`** | 0.02 | 数直線の集合の上の積分の値・厳密値の欄「値が ∞ です」 | ‼ |
| 定義 | スライダー `q=0.01`、`\nu(A)=\int_A2x\,dx`、**`\frac{\nu([\frac12-q,\frac12+q])}{\lambda([\frac12-q,\frac12+q])}=1`** | 真 | 成り立たない（偽）（左 ∞、右 1）（q = 0.01 のとき）・厳密値の欄「値が ∞ です」 | ‼ |
| 定義 | スライダー `q=0.01`、`\nu(A)=\int_A2x\,dx`、**`\frac{\nu([\frac12-q,\frac12+q])}{\lambda([\frac12-q,\frac12+q])}=2`** | 偽 | 成り立たない（偽）（左 ∞、右 2）（q = 0.01 のとき）・厳密値の欄「値が ∞ です」 | ‼ |
| 定義 | スライダー `q=0.3`、`\nu(A)=\int_A2x\,dx`、**`\frac{\nu([\frac12-q,\frac12+q])}{\lambda([\frac12-q,\frac12+q])}=1`** | 真 | 成り立たない（偽）（左 ∞、右 1）（q = 0.3 のとき）・厳密値の欄「値が ∞ です」 | ‼ |
| 定義 | スライダー `q=0.3`、`\nu(A)=\int_A2x\,dx`、**`\frac{\nu([\frac12-q,\frac12+q])}{\lambda([\frac12-q,\frac12+q])}=2`** | 偽 | 成り立たない（偽）（左 ∞、右 2）（q = 0.3 のとき）・厳密値の欄「値が ∞ です」 | ‼ |
| 定義 | スライダー `q=0.01`、`\mu=\lambda`、`\nu(A)=\int_A2x\,dx`、**`\frac{\nu([\frac12-q,\frac12+q])}{\mu([\frac12-q,\frac12+q])}=1`** | 真 | 成り立たない（偽）（左 ∞、右 1）（q = 0.01 のとき）・厳密値の欄「値が ∞ です」 | ‼ |
| 定義 | `\nu(A)=\int_A2x\,dx`、**`\frac{\nu([0.4,0.6])}{\lambda([0.4,0.6])}`** | 1 | 1.0000000000000002 | ◎ |
| 定義 | `\nu(A)=\int_A2x\,dx`、**`\frac{\nu([0.49,0.51])}{\lambda([0.49,0.51])}`** | 1 | 0.9999999999999991 | ◎ |
| 定義 | **`\lambda([0.49,0.51])`** | 0.02 | 0.020000000000000018 | ◎ |
| 定義 | スライダー `q=0.3`、`\nu(A)=\int_A2x\,dx`、**`\nu([\frac12-q,\frac12+q])`** | 0.6 | 数直線の集合の上の積分の値・厳密値の欄「値が ∞ です」 | ‼ |
| 定義 | スライダー `q=0.3`、`\nu(A)=\int_A2x\,dx`、**`\nu([0.5-q,0.5+q])`** | 0.6 | 数直線の集合の上の積分の値・厳密値の欄「値が ∞ です」 | ‼ |
| 定義 | スライダー `q=0.3`、`\nu(A)=\int_A2x\,dx`、**`\nu([1-q,1+q])`** | 1.2 | 数直線の集合の上の積分の値・厳密値の欄「値が ∞ です」 | ‼ |
| 定義 | スライダー `q=0.3`、`\nu(A)=\int_A2x\,dx`、**`\nu([-q,q])`** | 0 | 数直線の集合の上の積分の値・厳密値の欄「値が ∞ です」 | ‼ |
| 定義 | スライダー `q=0.3`、`\nu(A)=\int_A2x\,dx`、**`\nu([0,q])`** | 0.09 | 数直線の集合の上の積分の値・厳密値の欄「値が ∞ です」 | ‼ |
| 定義 | スライダー `q=0.3`、`\nu(A)=\int_A2x\,dx`、**`\nu([0,1+q])`** | 1.69 | 数直線の集合の上の積分の値・厳密値の欄「値が ∞ です」 | ‼ |
| 定義 | スライダー `q=0.3`、`\nu(A)=\int_A2x\,dx`、**`\nu([0.2,q+0.3])+0.08`** | 0.4 | z = f(x, y)・厳密値の欄「値が ∞ です」 | ‼ |
| 定義 | スライダー `q=0.3`、`\nu(A)=\int_A2x\,dx`、**`\nu((\frac12-q,\frac12+q))`** | 0.6 | 数直線の集合の上の積分の値・厳密値の欄「値が ∞ です」 | ‼ |
| 定義 | スライダー `q=0.3`、`\nu(A)=\int_A1\,dx`、**`\nu([\frac12-q,\frac12+q])`** | 0.6 | 数直線の集合の上の積分の値・厳密値の欄「値が ∞ です」 | ‼ |
| 定義 | スライダー `q=0.3`、`d\nu=2x\,dx`、**`\nu([\frac12-q,\frac12+q])`** | 0.6 | 0.6 | ◎ |
| 定義 | `\nu(A)=\int_A2x\,dx`、**`\nu([0.2,0.8])`** | 0.6 | 0.6 | ◎ |
| 定義 | `\nu(A)=\int_A2x\,dx`、**`\nu([\frac12-0.3,\frac12+0.3])`** | 0.6 | 0.6 | ◎ |
| 定義 | スライダー `a=0.3`、`\nu(A)=\int_A2x\,dx`、**`\nu([\frac12-a,\frac12+a])`** | 0.6 | 0.6 | ◎ |
| 定義 | スライダー `b=0.3`、`\nu(A)=\int_A2x\,dx`、**`\nu([0,b])`** | 0.09 | 0.09 | ◎ |
| 定義 | スライダー `c=0.3`、`\nu(A)=\int_A2x\,dx`、**`\nu([0,c])`** | 0.09 | 0.09 | ◎ |
| 定義 | スライダー `k=0.3`、`\nu(A)=\int_A2x\,dx`、**`\nu([0,k])`** | 0.09 | 0.09 | ◎ |
| 定義 | スライダー `m=0.3`、`\nu(A)=\int_A2x\,dx`、**`\nu([0,m])`** | 0.09 | 0.09 | ◎ |
| 定義 | スライダー `p=0.3`、`\nu(A)=\int_A2x\,dx`、**`\nu([0,p])`** | 0.09 | 0.09 | ◎ |
| 定義 | スライダー `q=0.3`、`\nu(A)=\int_A2x\,dx`、**`\nu([0,q])=q^2`** | 真 | 成り立たない（偽）（左 ∞、右 0.09）（q = 0.3 のとき）・厳密値の欄「値が ∞ です」 | ‼ |
| 定義 | スライダー `q=0.3`、`\nu(A)=\int_A2x\,dx`、**`\nu([0,q])=q`** | 偽 | 成り立たない（偽）（左 ∞、右 0.3）（q = 0.3 のとき）・厳密値の欄「値が ∞ です」 | ‼ |
| 定義 | スライダー `q=0.3`、**`\int_{[0,q]}2x\,dx`** | 0.09 | 0.09 | ◎ |
| 定義 | スライダー `q=0.3`、**`\int_{[0,q]}2x\,d\lambda`** | 0.09 | 0.09 | ◎ |
| 定義 | スライダー `s=0.3`、`\nu(A)=\int_A2x\,dx`、**`\nu([0,s])`** | 0.09 | 0.09 | ◎ |
| 定義 | スライダー `b=0.3`、`\mu(A)=\int_A2x\,dx`、**`\mu([0,b])`** | 0.09 | 0.09 | ◎ |
| 定義 | スライダー `b=0.3`、`\mu(A)=\int_A2x\,dx`、`A=[0,b]`、**`\mu(A)`** | 0.09 | 0.09 | ◎ |
| 定義 | スライダー `b=2`、`\nu(A)=\int_A2x\,dx`、**`\nu([0,b])`** | 4 | 4 | ◎ |

### C3 局所の比の極限

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 定義 | `\mu=\lambda`、`\nu(A)=\int_A2x\,dx`、**`\lim_{r\to0}\frac{\nu\left(\left(\frac12-r,\frac12+r\right)\right)}{\mu\left(\left(\frac12-r,\frac12+r\right)\right)}`** | 1 | 断る: 数値では決められません（集合の区間の端を全部は見つけられませんでした。範囲を区切ると決まることがあります） | × |
| 定義 | `\mu=\lambda`、`\nu(A)=\int_A2x\,dx`、**`\lim_{r\to0+}\frac{\nu\left(\left(\frac12-r,\frac12+r\right)\right)}{\mu\left(\left(\frac12-r,\frac12+r\right)\right)}=1`** | 真 | 断る: 数値では決められません（集合の区間の端を全部は見つけられませんでした。範囲を区切ると決まることがあります） | × |
| 定義 | `\mu=\lambda`、`\nu(A)=\int_A2x\,dx`、**`\lim_{r\to0+}\frac{\nu\left(\left(\frac12-r,\frac12+r\right)\right)}{\mu\left(\left(\frac12-r,\frac12+r\right)\right)}=2`** | 偽 | 断る: 数値では決められません（集合の区間の端を全部は見つけられませんでした。範囲を区切ると決まることがあります） | × |
| 定義 | `\mu=\lambda`、`\nu(A)=\int_A2x\,dx`、**`\lim_{r\to0+}\frac{\nu\left(\left(x-r,x+r\right)\right)}{\mu\left(\left(x-r,x+r\right)\right)}=2x`** | 真 | 断る: 数値では決められません（集合の区間の端を全部は見つけられませんでした。範囲を区切ると決まることがあります） | × |
| 定義 | `n(a,b)=\int_a^b2s\,ds`、`m(a,b)=b-a`、**`\lim_{r\to0}\frac{n(c-r,c+r)}{m(c-r,c+r)}=2c`** | 真 | 調べた 12 組の値では成り立つ（全部で成り立つかは決められません） | △ |
| 定義 | `n(a,b)=\int_a^b2s\,ds`、`m(a,b)=b-a`、**`\lim_{r\to0}\frac{n(c-r,c+r)}{m(c-r,c+r)}=c`** | 偽 | 成り立たない（偽）。反例: c = 0.8 のとき、左辺 1.6・右辺 0.8 | ◎ |
| 定義 | `n(a,b)=\int_a^b2s\,ds`、`m(a,b)=b-a`、**`\lim_{r\to0}\frac{n(\frac12-r,\frac12+r)}{m(\frac12-r,\frac12+r)}`** | 1 | 1 | ◎ |
| 定義 | **`\lim_{r\to0}\frac{\int_{\frac12-r}^{\frac12+r}2s\,ds}{2r}=1`** | 真 | 成り立つ（真） | ◎ |
| 定義 | **`\lim_{r\to0}\frac{\int_{\frac12-r}^{\frac12+r}2s\,ds}{2r}=2`** | 偽 | 成り立たない（偽）（左 1、右 2） | ◎ |
| 定義 | `\nu(A)=\int_A2x\,dx`、**`\lim_{r\to0}\frac{\nu\left(\left[\frac12-r,\frac12+r\right]\right)}{\lambda\left(\left[\frac12-r,\frac12+r\right]\right)}`** | 1 | 断る: 数値では決められません（集合の区間の端を全部は見つけられませんでした。範囲を区切ると決まることがあります） | × |
| 定義 | `\nu(A)=\int_A2x\,dx`、**`\lim_{h\to0+}\frac{\nu\left(\left[\frac12,\frac12+h\right]\right)}{h}`** | 1 | 断る: 数値では決められません（集合の区間の端を全部は見つけられませんでした。範囲を区切ると決まることがあります） | × |
| 定義 | `\nu(A)=\int_A2x\,dx`、スライダー `q=0.01`、**`\frac{\nu\left(\left[\frac12-q,\frac12+q\right]\right)}{\lambda\left(\left[\frac12-q,\frac12+q\right]\right)}=1`** | 真 | 成り立たない（偽）（左 ∞、右 1）（q = 0.01 のとき）・厳密値の欄「値が ∞ です」 | ‼ |
| 定義 | `\nu(A)=\int_A2x\,dx`、スライダー `q=0.01`、**`\frac{\nu\left(\left[\frac12-q,\frac12+q\right]\right)}{\lambda\left(\left[\frac12-q,\frac12+q\right]\right)}=2`** | 偽 | 成り立たない（偽）（左 ∞、右 2）（q = 0.01 のとき）・厳密値の欄「値が ∞ です」 | ‼ |
| 定義 | **`\forall c\in\mathbb R,\ \lim_{s\to0}\frac{\int_{c-s}^{c+s}2t\,dt}{2s}=2c`** | 真 | 真か偽か、この方法では決められません | △ |
| 定義 | **`\forall c\in\mathbb R,\ \lim_{s\to0}\frac{\int_{c-s}^{c+s}2t\,dt}{2s}=c`** | 偽 | 真か偽か、この方法では決められません | △ |

### C4 連鎖・逆数

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 記号 | `d\mu=e^{-x}\,dx`、`d\nu=2x\,d\mu`、**`\frac{d\nu}{d\lambda}=\frac{d\nu}{d\mu}\frac{d\mu}{d\lambda}`** | 真 | 断る: 関数は、f(x) のように引数を書いて使ってください | × |
| 記号 | `d\mu=e^{-x}\,dx`、`d\nu=2x\,d\mu`、**`\frac{d\nu}{d\lambda}=\frac{d\nu}{d\mu}`** | 偽 | 断る: 関数は、f(x) のように引数を書いて使ってください | × |
| 記号 | `d\mu=e^{-x}\,dx`、`d\nu=2x\,d\mu`、**`\frac{d\nu}{d\lambda}(1)=\frac{d\nu}{d\mu}(1)\cdot\frac{d\mu}{d\lambda}(1)`** | 真 | 成り立つ（真）（密度は、λ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。λ の無い所は 0 とした））（密度は、μ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。μ の無い所は 0 とした）） | ◎ |
| 記号 | `d\mu=e^{-x}\,dx`、`d\nu=2x\,d\mu`、**`\frac{d\nu}{d\lambda}(1)=\frac{d\nu}{d\mu}(1)`** | 偽 | 成り立たない（偽）（左 0.7357…、右 2）（密度は、λ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。λ の無い所は 0 とした））（密度は、μ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。μ の無い所は 0 とした）） | ◎ |
| 記号 | `d\mu=e^{-x}\,dx`、`d\nu=2x\,d\mu`、**`\frac{d\nu}{d\lambda}(1)`** | 0.73575888 | 0.7357588823428847 | ◎ |
| 記号 | `d\mu=e^{-x}\,dx`、`d\nu=2x\,d\mu`、**`\frac{d\nu}{d\mu}(1)`** | 2 | 2 | ◎ |
| 記号 | `d\mu=e^{-x}\,dx`、`d\nu=(1+x^2)\,dx`、**`\frac{d\mu}{d\nu}=\left(\frac{d\nu}{d\mu}\right)^{-1}`** | 真 | 断る: 関数は、f(x) のように引数を書いて使ってください | × |
| 記号 | `d\mu=e^{-x}\,dx`、`d\nu=(1+x^2)\,dx`、**`\frac{d\mu}{d\nu}=\frac{d\nu}{d\mu}`** | 偽 | 断る: 関数は、f(x) のように引数を書いて使ってください | × |
| 記号 | `d\mu=e^{-x}\,dx`、`d\nu=(1+x^2)\,dx`、**`\frac{d\mu}{d\nu}(1)=\frac{1}{\frac{d\nu}{d\mu}(1)}`** | 真 | 成り立つ（真）（密度は、ν で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。ν の無い所は 0 とした））（密度は、μ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。μ の無い所は 0 とした）） | ◎ |
| 記号 | `d\mu=e^{-x}\,dx`、`d\nu=(1+x^2)\,dx`、**`\frac{d\mu}{d\nu}(1)=\frac{d\nu}{d\mu}(1)`** | 偽 | 成り立たない（偽）（左 0.1839…、右 5.436…）（密度は、ν で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。ν の無い所は 0 とした））（密度は、μ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。μ の無い所は 0 とした）） | ◎ |
| 記号 | `d\mu=e^{-x}\,dx`、`d\nu=(1+x^2)\,dx`、**`\frac{d\nu}{d\mu}(1)`** | 5.43656366 | 5.43656365691809 | ◎ |
| 記号 | `d\mu=e^{-x}\,dx`、`d\nu=(1+x^2)\,dx`、**`\frac{d\mu}{d\nu}(1)`** | 0.18393972 | 0.18393972058572117 | ◎ |
| 記号 | `d\mu=e^{-x}\,dx`、`d\nu=(1+x^2)\,dx`、**`\frac{d\nu}{d\mu}(x)=(1+x^2)e^x`** | 真 | 陰関数（密度は、μ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。μ の無い所は 0 とした）） | △ |
| 記号 | `d\mu=e^{-x}\,dx`、`d\nu=(1+x^2)\,dx`、**`\frac{d\nu}{d\mu}(x)=(1+x^2)e^{-x}`** | 偽 | 陰関数（密度は、μ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。μ の無い所は 0 とした）） | △ |
| 定義 | `m(x)=e^{-x}`、`n(x)=2xe^{-x}`、**`\int_0^2\frac{n(x)}{m(x)}m(x)\,dx=\int_0^2n(x)\,dx`** | 真 | 成り立つ（真） | ◎ |
| 定義 | `m(x)=e^{-x}`、`n(x)=2xe^{-x}`、**`\int_0^2\frac{n(x)}{m(x)}\,dx=\int_0^2n(x)\,dx`** | 偽 | 成り立たない（偽）（左 4、右 1.187…） | ◎ |
| 定義 | `m(x)=e^{-x}`、`n(x)=2xe^{-x}`、**`\int_0^1\frac{n(x)}{m(x)}\,dx=1`** | 真 | 成り立つ（真） | ◎ |
| 記号 | `d\mu=e^{-x}\,dx`、`d\nu=(1+x^2)\,dx`、**`\forall x\in\mathbb R,\ \frac{d\nu}{d\mu}(x)=(1+x^2)e^x`** | 真 | 断る: ∀x の作用域の中の等式は、まだ描けません（∀ の中身は、不等式だけにしてください） | × |
| 記号 | `d\mu=e^{-x}\,dx`、`d\nu=(1+x^2)\,dx`、**`\forall x\in\mathbb R,\ \frac{d\nu}{d\mu}(x)=(1+x^2)e^{-x}`** | 偽 | 断る: ∀x の作用域の中の等式は、まだ描けません（∀ の中身は、不等式だけにしてください） | × |
| 記号 | `d\mu=e^{-x}\,dx`、`d\nu=(1+x^2)\,dx`、**`\forall x\in\mathbb R,\ \frac{d\nu}{d\lambda}(x)=\frac{d\nu}{d\mu}(x)\cdot\frac{d\mu}{d\lambda}(x)`** | 真 | 断る: ∀x の作用域の中の等式は、まだ描けません（∀ の中身は、不等式だけにしてください） | × |
| 記号 | `d\mu=e^{-x}\,dx`、`d\nu=(1+x^2)\,dx`、**`\forall x\in\mathbb R,\ \frac{d\nu}{d\lambda}(x)=\frac{d\nu}{d\mu}(x)`** | 偽 | 断る: ∀x の作用域の中の等式は、まだ描けません（∀ の中身は、不等式だけにしてください） | × |
| 記号 | `d\mu=e^{-x}\,dx`、`d\nu=(1+x^2)\,dx`、**`\forall x\in\mathbb R,\ \frac{d\nu}{d\mu}(x)\cdot\frac{d\mu}{d\nu}(x)=1`** | 真 | 断る: ∀x の作用域の中の等式は、まだ描けません（∀ の中身は、不等式だけにしてください） | × |
| 記号 | `d\mu=e^{-x}\,dx`、`d\nu=(1+x^2)\,dx`、**`\forall x\in\mathbb R,\ \frac{d\nu}{d\mu}(x)\cdot\frac{d\mu}{d\nu}(x)=2`** | 偽 | 断る: ∀x の作用域の中の等式は、まだ描けません（∀ の中身は、不等式だけにしてください） | × |

### C5 有限集合の重み

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 記号 | `\mu=\frac12\delta_0+\frac12\delta_1`、`\nu=\frac14\delta_0+\frac34\delta_1`、**`\frac{d\nu}{d\mu}(0)`** | 0.5 | 0.5 | ◎ |
| 記号 | `\mu=\frac12\delta_0+\frac12\delta_1`、`\nu=\frac14\delta_0+\frac34\delta_1`、**`\frac{d\nu}{d\mu}(1)`** | 1.5 | 1.5 | ◎ |
| 記号 | `\mu=\frac12\delta_0+\frac12\delta_1`、`\nu=\frac14\delta_0+\frac34\delta_1`、**`\frac{d\nu}{d\mu}(1)=\frac32`** | 真 | 成り立つ（真）（密度は、μ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。μ の無い所は 0 とした）） | ◎ |
| 記号 | `\mu=\frac12\delta_0+\frac12\delta_1`、`\nu=\frac14\delta_0+\frac34\delta_1`、**`\frac{d\nu}{d\mu}(1)=\frac34`** | 偽 | 成り立たない（偽）（左 1.5、右 0.75）（密度は、μ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。μ の無い所は 0 とした）） | ◎ |
| 記号 | `\mu=\frac12\delta_0+\frac12\delta_1`、`\nu=\frac14\delta_0+\frac34\delta_1`、**`\nu\ll\mu`** | 真 | 成り立つ（真）。絶対連続: μ で測って 0 の集合は、ν で測っても 0（点の重みと密度を、部分ごとに比べた） | ◎ |
| 定義 | `\mu=\frac12\delta_0+\frac12\delta_1`、`\nu=\frac14\delta_0+\frac34\delta_1`、**`\nu(\{0,1\})=\int_{\{0,1\}}\frac{d\nu}{d\mu}\,d\mu`** | 真 | 成り立つ（真） | ◎ |
| 定義 | `\mu=\frac12\delta_0+\frac12\delta_1`、`\nu=\frac14\delta_0+\frac34\delta_1`、**`\nu(\{0,1\})=\int_{\{0,1\}}\frac{d\nu}{d\mu}\,d\lambda`** | 偽 | 成り立たない（偽）（左 1、右 0） | ◎ |
| 定義 | `\mu=\frac12\delta_0+\frac12\delta_1`、`\nu=\frac14\delta_0+\frac34\delta_1`、**`\int_{\{1\}}\frac{d\nu}{d\mu}\,d\mu`** | 0.75 | 0.75 | ◎ |
| 定義 | `\nu=\frac14\delta_0+\frac34\delta_1`、**`\nu(\{1\})`** | 0.75 | 0.75 | ◎ |
| 定義 | `p=[\frac12,\frac14,\frac14]`、`q=[\frac13,\frac13,\frac13]`、**`\sum_{i=1}^3\frac{q_i}{p_i}p_i=1`** | 真 | 成り立つ（真） | ◎ |
| 定義 | `p=[\frac12,\frac14,\frac14]`、`q=[\frac13,\frac13,\frac13]`、**`\sum_{i=1}^3\frac{q_i}{p_i}=1`** | 偽 | 成り立たない（偽）（左 3.333…、右 1） | ◎ |
| 定義 | `p=[\frac12,\frac14,\frac14]`、`q=[\frac13,\frac13,\frac13]`、**`\sum_{i=1}^3\frac{q_i}{p_i}`** | 3.33333333 | 3.333333333333333 | ◎ |

### C6 尤度比（正規分布）

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 記号 | `X\sim N(0,1)`、`Y\sim N(1,1)`、**`\frac{dP_Y}{dP_X}(x)=e^{x-\frac12}`** | 真 | 断る: d/d の後には、変数か測度の名前を書いてください | × |
| 記号 | `X\sim N(0,1)`、`Y\sim N(1,1)`、**`\frac{dP_Y}{dP_X}(x)=e^{x+\frac12}`** | 偽 | 断る: d/d の後には、変数か測度の名前を書いてください | × |
| 記号 | `X\sim N(0,1)`、`Y\sim N(1,1)`、**`\frac{dP_Y}{dP_X}(1)=\sqrt e`** | 真 | 断る: 乱数の条件だけの行は描けません。成り立つ確率は P(X ≤ 1) のように書いてください | × |
| 記号 | `X\sim N(0,1)`、`Y\sim N(1,1)`、**`\frac{dP_Y}{dP_X}(1)=e`** | 偽 | 断る: 乱数の条件だけの行は描けません。成り立つ確率は P(X ≤ 1) のように書いてください | × |
| 記号 | `X\sim N(0,1)`、`Y\sim N(1,1)`、**`\frac{dP_Y}{dP_X}(1)`** | 1.64872127 | 断る: d/d の後には、変数か測度の名前を書いてください | × |
| 記号 | `X\sim N(0,1)`、`Y\sim N(1,1)`、**`P_Y\ll P_X`** | 真 | 成り立つ（真）。絶対連続: P_X で測って 0 の集合は、P_Y で測っても 0（点の重みと密度を、部分ごとに比べた） | ◎ |
| 定義 | `p(x)=\frac{1}{\sqrt{2\pi}}e^{-\frac{x^2}{2}}`、`q(x)=\frac{1}{\sqrt{2\pi}}e^{-\frac{(x-1)^2}{2}}`、**`\forall x\in\mathbb R,\ \frac{q(x)}{p(x)}=e^{x-\frac12}`** | 真 | 真か偽か、この方法では決められません | △ |
| 定義 | `p(x)=\frac{1}{\sqrt{2\pi}}e^{-\frac{x^2}{2}}`、`q(x)=\frac{1}{\sqrt{2\pi}}e^{-\frac{(x-1)^2}{2}}`、**`\forall x\in\mathbb R,\ \frac{q(x)}{p(x)}=e^{x+\frac12}`** | 偽 | 成り立たない（偽）。反例: x = 0 | ◎ |
| 定義 | `p(x)=\frac{1}{\sqrt{2\pi}}e^{-\frac{x^2}{2}}`、`q(x)=\frac{1}{\sqrt{2\pi}}e^{-\frac{(x-1)^2}{2}}`、**`\int_{-\infty}^\infty\frac{q(x)}{p(x)}p(x)\,dx=1`** | 真 | 成り立つ（真） | ◎ |
| 定義 | `p(x)=\frac{1}{\sqrt{2\pi}}e^{-\frac{x^2}{2}}`、`q(x)=\frac{1}{\sqrt{2\pi}}e^{-\frac{(x-1)^2}{2}}`、**`\int_{-\infty}^\infty\frac{q(x)}{p(x)}p(x)\,dx=2`** | 偽 | 成り立たない（偽）（左 1、右 2） | ◎ |
| 定義 | `p(x)=\frac{1}{\sqrt{2\pi}}e^{-\frac{x^2}{2}}`、**`\int_{-\infty}^{\infty}e^{x-\frac12}p(x)\,dx=1`** | 真 | 成り立つ（真） | ◎ |
| 定義 | `p(x)=\frac{1}{\sqrt{2\pi}}e^{-\frac{x^2}{2}}`、**`\int_{-\infty}^{\infty}e^{x}p(x)\,dx=1`** | 偽 | 成り立たない（偽）（左 1.6487、右 1） | ◎ |
| 定義 | `p(x)=\frac{1}{\sqrt{2\pi}}e^{-\frac{x^2}{2}}`、`q(x)=\frac{1}{\sqrt{2\pi}}e^{-\frac{(x-1)^2}{2}}`、**`\int_{-\infty}^{\infty}\ln\frac{q(x)}{p(x)}q(x)\,dx=\frac12`** | 真 | 断る: 積分が収束しないようです（∞ までの積分が発散する・とても遅く 0 に近づく・範囲の中に中身が定義されない所がある） | × |
| 記号 | `d\mu=\frac{1}{\sqrt{2\pi}}e^{-\frac{x^2}{2}}\,dx`、`d\nu=\frac{1}{\sqrt{2\pi}}e^{-\frac{(x-1)^2}{2}}\,dx`、**`\frac{d\nu}{d\mu}(x)=e^{x-\frac12}`** | 真 | 陰関数（密度は、μ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。μ の無い所は 0 とした）） | △ |
| 記号 | `d\mu=\frac{1}{\sqrt{2\pi}}e^{-\frac{x^2}{2}}\,dx`、`d\nu=\frac{1}{\sqrt{2\pi}}e^{-\frac{(x-1)^2}{2}}\,dx`、**`\frac{d\nu}{d\mu}(x)=e^{x+\frac12}`** | 偽 | 陰関数（密度は、μ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。μ の無い所は 0 とした）） | △ |
| 記号 | `d\mu=\frac{1}{\sqrt{2\pi}}e^{-\frac{x^2}{2}}\,dx`、`d\nu=\frac{1}{\sqrt{2\pi}}e^{-\frac{(x-1)^2}{2}}\,dx`、**`\frac{d\nu}{d\mu}(0)`** | 0.60653066 | 0.6065306597126334 | ◎ |
| 記号 | `d\mu=\frac{1}{\sqrt{2\pi}}e^{-\frac{x^2}{2}}\,dx`、`d\nu=\frac{1}{\sqrt{2\pi}}e^{-\frac{(x-1)^2}{2}}\,dx`、**`\int_{\mathbb R}\frac{d\nu}{d\mu}\,d\mu=1`** | 真 | 断る: 関数の値の無い所があります（x = −669.2 の近く） | × |
| 記号 | `d\mu=\frac{1}{\sqrt{2\pi}}e^{-\frac{x^2}{2}}\,dx`、`d\nu=\frac{1}{\sqrt{2\pi}}e^{-\frac{(x-1)^2}{2}}\,dx`、**`\int_{\mathbb R}\frac{d\nu}{d\mu}\,d\mu=2`** | 偽 | 断る: 関数の値の無い所があります（x = −669.2 の近く） | × |
| 記号 | `X\sim N(0,1)`、`Y\sim N(1,1)`、`\mu=P_X`、`\nu=P_Y`、**`\frac{d\nu}{d\mu}(1)`** | 1.64872127 | 1.6487212707001282 | ◎ |
| 記号 | `X\sim N(0,1)`、`Y\sim N(1,1)`、`\mu=P_X`、`\nu=P_Y`、**`\frac{d\nu}{d\mu}(1)=\sqrt e`** | 真 | 成り立つ（真）（密度は、μ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。μ の無い所は 0 とした）） | ◎ |
| 記号 | `X\sim N(0,1)`、`Y\sim N(1,1)`、`\mu=P_X`、`\nu=P_Y`、**`\frac{d\nu}{d\mu}(1)=e`** | 偽 | 成り立たない（偽）（左 1.648…、右 2.718…）（密度は、μ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。μ の無い所は 0 とした）） | ◎ |
| 記号 | `X\sim N(0,1)`、`Y\sim N(1,1)`、`\mu=P_X`、`\nu=P_Y`、**`\nu\ll\mu`** | 真 | 成り立つ（真）。絶対連続: μ で測って 0 の集合は、ν で測っても 0（点の重みと密度を、部分ごとに比べた） | ◎ |
| 定義 | `X\sim N(0,1)`、`Y\sim N(1,1)`、`p(x)=\frac{1}{\sqrt{2\pi}}e^{-\frac{x^2}{2}}`、`q(x)=\frac{1}{\sqrt{2\pi}}e^{-\frac{(x-1)^2}{2}}`、**`\int_{-\infty}^{\infty}\left(\ln\frac{q(x)}{p(x)}\right)q(x)\,dx`** | 0.5 | 断る: 積分が収束しないようです（∞ までの積分が発散する・とても遅く 0 に近づく・範囲の中に中身が定義されない所がある） | × |
| 定義 | `X\sim N(0,1)`、`Y\sim N(1,1)`、`p(x)=\frac{1}{\sqrt{2\pi}}e^{-\frac{x^2}{2}}`、`q(x)=\frac{1}{\sqrt{2\pi}}e^{-\frac{(x-1)^2}{2}}`、**`\int_{-\infty}^{\infty}\left(\ln\frac{q(x)}{p(x)}\right)q(x)\,dx=\frac12`** | 真 | 成り立つ（真） | ◎ |
| 定義 | `X\sim N(0,1)`、`Y\sim N(1,1)`、`p(x)=\frac{1}{\sqrt{2\pi}}e^{-\frac{x^2}{2}}`、`q(x)=\frac{1}{\sqrt{2\pi}}e^{-\frac{(x-1)^2}{2}}`、**`\int_{-\infty}^{\infty}\left(\ln\frac{q(x)}{p(x)}\right)q(x)\,dx=1`** | 偽 | 成り立たない（偽）（左 1/2、右 1） | ◎ |
| 定義 | `X\sim N(0,1)`、`Y\sim N(1,1)`、`q(x)=\frac{1}{\sqrt{2\pi}}e^{-\frac{(x-1)^2}{2}}`、**`\int_{-\infty}^{\infty}\left(x-\frac12\right)q(x)\,dx=\frac12`** | 真 | 成り立つ（真） | ◎ |
| 定義 | `X\sim N(0,1)`、`Y\sim N(1,1)`、`p(x)=\frac{1}{\sqrt{2\pi}}e^{-\frac{x^2}{2}}`、`q(x)=\frac{1}{\sqrt{2\pi}}e^{-\frac{(x-1)^2}{2}}`、**`\frac{q(1)}{p(1)}`** | 1.64872127 | 1.6487212707001282 | ◎ |
| 定義 | `X\sim N(0,1)`、`Y\sim N(1,1)`、`p(x)=\frac{1}{\sqrt{2\pi}}e^{-\frac{x^2}{2}}`、`q(x)=\frac{1}{\sqrt{2\pi}}e^{-\frac{(x-1)^2}{2}}`、**`\frac{q(1)}{p(1)}=\sqrt e`** | 真 | 成り立つ（真） | ◎ |
| 定義 | `X\sim N(0,1)`、`Y\sim N(1,1)`、`p(x)=\frac{1}{\sqrt{2\pi}}e^{-\frac{x^2}{2}}`、`q(x)=\frac{1}{\sqrt{2\pi}}e^{-\frac{(x-1)^2}{2}}`、**`\frac{q(1)}{p(1)}=e`** | 偽 | 成り立たない（偽）（左 1.648…、右 2.718…） | ◎ |
| 記号 | `d\mu=\frac{1}{\sqrt{2\pi}}e^{-\frac{x^2}{2}}\,dx`、`d\nu=\frac{1}{\sqrt{2\pi}}e^{-\frac{(x-1)^2}{2}}\,dx`、**`\forall x\in\mathbb R,\ \frac{d\nu}{d\mu}(x)=e^{x-\frac12}`** | 真 | 断る: ∀x の作用域の中の等式は、まだ描けません（∀ の中身は、不等式だけにしてください） | × |
| 記号 | `d\mu=\frac{1}{\sqrt{2\pi}}e^{-\frac{x^2}{2}}\,dx`、`d\nu=\frac{1}{\sqrt{2\pi}}e^{-\frac{(x-1)^2}{2}}\,dx`、**`\forall x\in\mathbb R,\ \frac{d\nu}{d\mu}(x)=e^{x+\frac12}`** | 偽 | 断る: ∀x の作用域の中の等式は、まだ描けません（∀ の中身は、不等式だけにしてください） | × |
| 記号 | `d\mu=\frac{1}{\sqrt{2\pi}}e^{-\frac{x^2}{2}}\,dx`、`d\nu=\frac{1}{\sqrt{2\pi}}e^{-\frac{(x-1)^2}{2}}\,dx`、**`\int_{[-3,3]}\frac{d\nu}{d\mu}\,d\mu=\nu([-3,3])`** | 真 | 真か偽か、数値では決められません（左右の差は 10⁻⁹ より小さい。等しいかは確かめていません） | △ |
| 記号 | `d\mu=\frac{1}{\sqrt{2\pi}}e^{-\frac{x^2}{2}}\,dx`、`d\nu=\frac{1}{\sqrt{2\pi}}e^{-\frac{(x-1)^2}{2}}\,dx`、**`\int_{[-3,3]}\frac{d\nu}{d\mu}\,d\mu=2\nu([-3,3])`** | 偽 | 成り立たない（偽）（左 0.9772…、右 1.954…） | ◎ |
| 記号 | `X\sim N(0,1)`、`Y\sim N(1,1)`、**`P_Y\perp P_X`** | 偽 | 成り立たない（偽）。互いに特異でない: 区間 (−∞, ∞) では、どちらの密度も 0 でない | ◎ |
| 記号 | `X\sim N(0,1)`、`Y\sim N(1,1)`、**`P_Y\not\ll P_X`** | 偽 | 成り立たない（偽）。絶対連続: P_X で測って 0 の集合は、P_Y で測っても 0（点の重みと密度を、部分ごとに比べた） | ◎ |
| 定義 | `p(x)=\frac{1}{\sqrt{2\pi}}e^{-\frac{x^2}{2}}`、`q(x)=\frac{1}{\sqrt{2\pi}}e^{-\frac{(x-1)^2}{2}}`、**`\int_{-\infty}^{\infty}\left(\ln\frac{q(x)}{p(x)}\right)q(x)\,dx`** | 0.5 | 断る: 積分が収束しないようです（∞ までの積分が発散する・とても遅く 0 に近づく・範囲の中に中身が定義されない所がある） | × |
| 定義 | `p(x)=\frac{1}{\sqrt{2\pi}}e^{-\frac{x^2}{2}}`、`q(x)=\frac{1}{\sqrt{2\pi}}e^{-\frac{(x-1)^2}{2}}`、**`\int_{-\infty}^{\infty}\left(\ln\frac{q(x)}{p(x)}\right)q(x)\,dx=\frac12`** | 真 | 成り立つ（真） | ◎ |
| 定義 | `p(x)=\frac{1}{\sqrt{2\pi}}e^{-\frac{x^2}{2}}`、`q(x)=\frac{1}{\sqrt{2\pi}}e^{-\frac{(x-1)^2}{2}}`、**`\int_{-\infty}^{\infty}\left(\ln\frac{q(x)}{p(x)}\right)q(x)\,dx=1`** | 偽 | 成り立たない（偽）（左 1/2、右 1） | ◎ |

### C7 絶対連続でない例・分解

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 記号 | `\nu=\delta_0`、**`\nu\ll\lambda`** | 偽 | 成り立たない（偽）。絶対連続でない: 点 x = 0 は、λ で測ると 0、ν で測ると 1 | ◎ |
| 記号 | `\nu=\delta_0`、**`\nu\not\ll\lambda`** | 真 | 成り立つ（真）。絶対連続でない: 点 x = 0 は、λ で測ると 0、ν で測ると 1 | ◎ |
| 記号 | `\nu=\delta_0`、**`\nu\perp\lambda`** | 真 | 成り立つ（真）。互いに特異: ν ののっている所と λ ののっている所を、別々に取れる（重みのある点・密度が 0 でない区間に、共通の所が無い） | ◎ |
| 記号 | `\nu=\delta_0`、**`\lambda\ll\nu`** | 偽 | 成り立たない（偽）。絶対連続でない: 区間 (−∞, ∞) は（ν の重みのある、長さ 0 の所は除く）、ν で測ると 0、λ で測ると 0 でない | ◎ |
| 記号 | `\nu=\delta_0`、**`\frac{d\nu}{d\lambda}(0)`** | 値が無い | 断る: ν は λ に対して絶対連続でない（ν ≪ λ が成り立たない）ので、密度 dν/dλ はありません: 点 x = 0 は、λ で測ると 0、ν で測ると 1 | ◎ |
| 記号 | `\nu=\delta_0`、**`\frac{d\nu}{d\lambda}`** | 値が無い | 断る: ν は λ に対して絶対連続でない（ν ≪ λ が成り立たない）ので、密度 dν/dλ はありません: 点 x = 0 は、λ で測ると 0、ν で測ると 1 | ◎ |
| 記号 | `\nu=\delta_0`、**`\frac{d\nu}{d\lambda}(1)`** | 値が無い | 断る: ν は λ に対して絶対連続でない（ν ≪ λ が成り立たない）ので、密度 dν/dλ はありません: 点 x = 0 は、λ で測ると 0、ν で測ると 1 | ◎ |
| 定義 | **`\lambda(\{0\})`** | 0 | 0 | ◎ |
| 定義 | **`\delta_0(\{0\})`** | 1 | 測度（点の重み 1 個） | △ |
| 定義 | **`\lambda(\{0\})=0\land\delta_0(\{0\})=1`** | 真 | 断る: 表示中の座標（x, y, z）のどれかを使った式にしてください | × |
| 定義 | **`\lambda(\{0\})=\delta_0(\{0\})`** | 偽 | 断る: 変数 'delta0' はここでは使えません（パラメータとして定義してください） | × |
| 記号 | **`\delta_0\ll\lambda`** | 偽 | 成り立たない（偽）。絶対連続でない: 点 x = 0 は、λ で測ると 0、δ_0 で測ると 1 | ◎ |
| 記号 | **`\delta_0\not\ll\lambda`** | 真 | 成り立つ（真）。絶対連続でない: 点 x = 0 は、λ で測ると 0、δ_0 で測ると 1 | ◎ |
| 記号 | **`\delta_0\perp\lambda`** | 真 | 成り立つ（真）。互いに特異: δ_0 ののっている所と λ ののっている所を、別々に取れる（重みのある点・密度が 0 でない区間に、共通の所が無い） | ◎ |
| 記号 | **`\frac{d\delta_0}{d\lambda}(0)`** | 値が無い | 断る: δ_0 は λ に対して絶対連続でない（δ_0 ≪ λ が成り立たない）ので、密度 dδ_0/dλ はありません: 点 x = 0 は、λ で測ると 0、δ_0 で測ると 1 | ◎ |
| 記号 | **`\frac{d\delta_0}{d\lambda}`** | 値が無い | 断る: δ_0 は λ に対して絶対連続でない（δ_0 ≪ λ が成り立たない）ので、密度 dδ_0/dλ はありません: 点 x = 0 は、λ で測ると 0、δ_0 で測ると 1 | ◎ |
| 記号 | `\nu=\frac12\lambda+\frac12\delta_0`、**`\nu\ll\lambda`** | 偽 | 成り立たない（偽）。絶対連続でない: 点 x = 0 は、λ で測ると 0、ν で測ると 0.5 | ◎ |
| 記号 | `\nu=\frac12\lambda+\frac12\delta_0`、**`\nu\perp\lambda`** | 偽 | 成り立たない（偽）。互いに特異でない: 区間 (−∞, ∞) では、どちらの密度も 0 でない | ◎ |
| 記号 | `\nu=\frac12\lambda+\frac12\delta_0`、**`\nu_{\mathrm{ac}}([0,1])`** | 0.5 | 0.5 | ◎ |
| 記号 | `\nu=\frac12\lambda+\frac12\delta_0`、**`\nu_s([0,1])`** | 0.5 | 0.5 | ◎ |
| 記号 | `\nu=\frac12\lambda+\frac12\delta_0`、**`\nu_{\mathrm{pp}}(\{0\})`** | 0.5 | 0.5 | ◎ |
| 記号 | `\nu=\frac12\lambda+\frac12\delta_0`、**`\nu([0,1])=\nu_{\mathrm{ac}}([0,1])+\nu_s([0,1])`** | 真 | 成り立つ（真） | ◎ |
| 記号 | `\nu=\frac12\lambda+\frac12\delta_0`、**`\nu([0,1])=\nu_{\mathrm{ac}}([0,1])`** | 偽 | 成り立たない（偽）（左 1、右 0.5） | ◎ |
| 記号 | `\nu=\frac12\lambda+\frac12\delta_0`、**`\lambda\ll\nu`** | 真 | 成り立つ（真）。絶対連続: ν で測って 0 の集合は、λ で測っても 0（点の重みと密度を、部分ごとに比べた） | ◎ |
| 記号 | `\nu=\frac12\lambda+\frac12\delta_0`、**`\frac{d\lambda}{d\nu}(1)`** | 2 | 2 | ◎ |
| 記号 | `\nu=\frac12\lambda+\frac12\delta_0`、**`\frac{d\lambda}{d\nu}(0)`** | 0 | 0 | ◎ |
| 記号 | `\nu=\frac12\lambda+\frac12\delta_0`、**`\frac{d\nu_{\mathrm{ac}}}{d\lambda}(1)`** | 0.5 | 1 次の微分形式 0・厳密値 0 | ‼ |
| 記号 | `\nu=\frac12\lambda+\frac12\delta_0`、**`\frac{d\nu}{d\lambda}(1)`** | 値が無い | 断る: ν は λ に対して絶対連続でない（ν ≪ λ が成り立たない）ので、密度 dν/dλ はありません: 点 x = 0 は、λ で測ると 0、ν で測ると 0.5 | ◎ |
| 定義 | `\nu=\frac12\lambda+\frac12\delta_0`、**`\nu([0,1])`** | 1 | 1 | ◎ |
| 定義 | `\nu=\frac12\lambda+\frac12\delta_0`、**`\nu((0,1])`** | 0.5 | 0.5 | ◎ |
| 定義 | `\nu=\frac12\lambda+\frac12\delta_0`、**`\lim_{r\to0}\frac{\nu((-r,r))}{2r}`** | 値が無い | 断る: 数値では決められません（集合の区間の端を全部は見つけられませんでした。範囲を区切ると決まることがあります） | × |
| 定義 | `\mu=\delta_0`、**`\mu(\{0\})`** | 1 | 1 | ◎ |
| 定義 | `\mu=\delta_0`、**`\mu(\{1\})`** | 0 | 0 | ◎ |
| 定義 | `\mu=\delta_0`、**`\mu(\{0\})=1`** | 真 | 成り立つ（真） | ◎ |
| 定義 | `\mu=\delta_0`、**`\mu(\{0\})=0`** | 偽 | 成り立たない（偽）（左 1、右 0） | ◎ |
| 定義 | **`\lambda(\{0\})=0`** | 真 | 成り立つ（真） | ◎ |
| 定義 | **`\lambda(\{0\})=1`** | 偽 | 成り立たない（偽）（左 0、右 1） | ◎ |
| 定義 | **`\int_{\{0\}}f(x)\,d\lambda(x)=0`** | 真 | 成り立つ（真） | ◎ |
| 記号 | `\nu=\frac12\lambda+\frac12\delta_0`、**`\nu_{\mathrm{ac}}([1,2])`** | 0.5 | 0.5 | ◎ |
| 記号 | `\nu=\frac12\lambda+\frac12\delta_0`、**`\nu_s(\{0\})=\frac12`** | 真 | 成り立つ（真） | ◎ |
| 記号 | `\nu=\frac12\lambda+\frac12\delta_0`、**`\nu_s(\{0\})=1`** | 偽 | 成り立たない（偽）（左 0.5、右 1） | ◎ |
| 記号 | `\nu=\frac12\lambda+\frac12\delta_0`、**`\frac{d\nu}{d\lambda}(0)`** | 値が無い | 断る: ν は λ に対して絶対連続でない（ν ≪ λ が成り立たない）ので、密度 dν/dλ はありません: 点 x = 0 は、λ で測ると 0、ν で測ると 0.5 | ◎ |

### C8 自分の例

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 記号 | `d\rho=3t^2\,dt`、**`\frac{d\rho}{d\lambda}(t)=3t^2`** | 真 | 断る: 表示中の座標（x, y, z）のどれかを使った式にしてください | × |
| 記号 | `d\rho=3t^2\,dt`、**`\frac{d\rho}{d\lambda}(t)=2t^2`** | 偽 | 断る: 表示中の座標（x, y, z）のどれかを使った式にしてください | × |
| 記号 | `d\rho=3t^2\,dt`、**`\frac{d\rho}{d\lambda}(2)`** | 12 | 断る: 変数 'd' はここでは使えません（使える変数: x, y） | × |
| 記号 | `d\rho=3t^2\,dt`、**`\rho([0,2])`** | 8 | 断る: 変数 'rho' はここでは使えません（使える変数: x, y） | × |
| 記号 | `\mu=2\lambda+3\delta_1`、`\nu=\lambda+\delta_1`、**`\frac{d\nu}{d\mu}(0)`** | 0.5 | 0.5 | ◎ |
| 記号 | `\mu=2\lambda+3\delta_1`、`\nu=\lambda+\delta_1`、**`\frac{d\nu}{d\mu}(1)`** | 0.33333333 | 0.3333333333333333 | ◎ |
| 記号 | `\mu=2\lambda+3\delta_1`、`\nu=\lambda+\delta_1`、**`\frac{d\nu}{d\mu}(1)=\frac13`** | 真 | 成り立つ（真）（密度は、μ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。μ の無い所は 0 とした）） | ◎ |
| 記号 | `\mu=2\lambda+3\delta_1`、`\nu=\lambda+\delta_1`、**`\frac{d\nu}{d\mu}(1)=\frac12`** | 偽 | 成り立たない（偽）（左 0.3333…、右 0.5）（密度は、μ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。μ の無い所は 0 とした）） | ◎ |
| 記号 | `\mu=2\lambda+3\delta_1`、`\nu=\lambda+\delta_1`、**`\nu([0,2])=\int_{[0,2]}\frac{d\nu}{d\mu}\,d\mu`** | 真 | 成り立つ（真） | ◎ |
| 記号 | `\mu=2\lambda+3\delta_1`、`\nu=\lambda+\delta_1`、**`\nu([0,2])=\int_{[0,2]}\frac{d\nu}{d\mu}\,d\lambda`** | 偽 | 成り立たない（偽）（左 3、右 1） | ◎ |
| 記号 | `C(x)=\operatorname{cantor}(x)`、`\nu=\mu_C`、**`\nu\ll\lambda`** | 偽 | 成り立たない（偽）。絶対連続でない: ν の自己相似な部分は長さ 0 の所にのっていて、そこは λ で測ると 0 | ◎ |
| 記号 | `C(x)=\operatorname{cantor}(x)`、`\nu=\mu_C`、**`\nu\perp\lambda`** | 真 | 成り立つ（真）。互いに特異: ν ののっている所と λ ののっている所を、別々に取れる（重みのある点・密度が 0 でない区間に、共通の所が無い） | ◎ |
| 記号 | `C(x)=\operatorname{cantor}(x)`、`\nu=\mu_C`、**`\frac{d\nu}{d\lambda}(\frac12)`** | 値が無い | 断る: ν は λ に対して絶対連続でない（ν ≪ λ が成り立たない）ので、密度 dν/dλ はありません: ν の自己相似な部分は長さ 0 の所にのっていて、そこは λ で測ると 0 | ◎ |
| 記号 | `\nu=\delta_0`、`\mu=\delta_1`、**`\nu\ll\mu`** | 偽 | 成り立たない（偽）。絶対連続でない: 点 x = 0 は、μ で測ると 0、ν で測ると 1 | ◎ |
| 記号 | `\nu=\delta_0`、`\mu=\delta_1`、**`\nu\perp\mu`** | 真 | 成り立つ（真）。互いに特異: ν ののっている所と μ ののっている所を、別々に取れる（重みのある点・密度が 0 でない区間に、共通の所が無い） | ◎ |
| 記号 | `\nu=\delta_0`、`\mu=\delta_1`、**`\frac{d\nu}{d\mu}(0)`** | 値が無い | 断る: ν は μ に対して絶対連続でない（ν ≪ μ が成り立たない）ので、密度 dν/dμ はありません: 点 x = 0 は、μ で測ると 0、ν で測ると 1 | ◎ |
| 記号 | `\nu=\lambda\|_{[0,1]}`、`\mu=\lambda\|_{[0,2]}`、**`\nu\ll\mu`** | 真 | 成り立つ（真）。絶対連続: μ で測って 0 の集合は、ν で測っても 0（点の重みと密度を、部分ごとに比べた） | ◎ |
| 記号 | `\nu=\lambda\|_{[0,1]}`、`\mu=\lambda\|_{[0,2]}`、**`\mu\ll\nu`** | 偽 | 成り立たない（偽）。絶対連続でない: 区間 (1, 2) は、ν で測ると 0、μ で測ると 0 でない | ◎ |
| 記号 | `\nu=\lambda\|_{[0,1]}`、`\mu=\lambda\|_{[0,2]}`、**`\frac{d\nu}{d\mu}(\frac12)`** | 1 | 1 | ◎ |
| 記号 | `\nu=\lambda\|_{[0,1]}`、`\mu=\lambda\|_{[0,2]}`、**`\frac{d\nu}{d\mu}(\frac32)`** | 0 | 0 | ◎ |
| 記号 | `\nu=\lambda\|_{[0,1]}`、`\mu=\lambda\|_{[0,2]}`、**`\frac{d\mu}{d\nu}(\frac32)`** | 値が無い | 断る: μ は ν に対して絶対連続でない（μ ≪ ν が成り立たない）ので、密度 dμ/dν はありません: 区間 (1, 2) は、ν で測ると 0、μ で測ると 0 でない | ◎ |
| 記号 | `\nu=-3\lambda`、**`\frac{d\nu}{d\lambda}(1)`** | -3 | -3 | ◎ |
| 記号 | `\nu=-3\lambda`、**`\frac{d\nu}{d\lambda}(x)=-3`** | 真 | 成り立つ（真）（密度は、λ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。λ の無い所は 0 とした）） | ◎ |
| 記号 | `\nu=-3\lambda`、**`\frac{d\nu}{d\lambda}(x)=3`** | 偽 | 成り立たない（偽）（左 −3、右 3）（密度は、λ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。λ の無い所は 0 とした）） | ◎ |
| 記号 | スライダー `k=2`、`d\nu=kx\,dx`、**`\frac{d\nu}{d\lambda}(3)`** | 6 | 6 | ◎ |
| 記号 | スライダー `k=2`、`d\nu=kx\,dx`、**`\frac{d\nu}{d\lambda}(3)=3k`** | 真 | 成り立つ（真）（k = 2 のとき）（密度は、λ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。λ の無い所は 0 とした）） | ◎ |
| 記号 | スライダー `k=2`、`d\nu=kx\,dx`、**`\frac{d\nu}{d\lambda}(3)=k`** | 偽 | 成り立たない（偽）（左 6、右 2）（k = 2 のとき）（密度は、λ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。λ の無い所は 0 とした）） | ◎ |
| 記号 | `\mu(A)=\int_A(x+y)\,dA`、**`\frac{d\mu}{d\lambda}(1,2)`** | 3 | 断る: 測度の比べ方（≪・⊥・密度）は、数直線の測度どうしだけ使えます | × |
| 記号 | `\mu(A)=\int_A(x+y)\,dA`、**`\frac{d\mu}{d\lambda}(x,y)=x+y`** | 真 | 断る: 測度の比べ方（≪・⊥・密度）は、数直線の測度どうしだけ使えます | × |
| 定義 | `\mu(A)=\int_A(x+y)\,dA`、**`\mu([0,1]\times[0,1])`** | 1 | 1 | ◎ |
| 記号 | `\nu(A)=\int_A\|x\|\,dx`、**`\frac{d\nu}{d\lambda}(-2)`** | 2 | 2 | ◎ |
| 記号 | `\nu(A)=\int_A\|x\|\,dx`、**`\nu\ll\lambda`** | 真 | 成り立つ（真）。絶対連続: λ で測って 0 の集合は、ν で測っても 0（点の重みと密度を、部分ごとに比べた） | ◎ |
| 定義 | `\nu(A)=\int_A\|x\|\,dx`、**`\nu([-1,1])`** | 1 | 1 | ◎ |
| 記号 | `d\nu=3t^2\,dt`、**`\frac{d\nu}{d\lambda}(2)`** | 12 | 断る: 変数 't' はここでは使えません（パラメータとして定義してください） | × |
| 記号 | `d\nu=3t^2\,dt`、**`\nu([0,2])`** | 8 | 断る: 変数 't' はここでは使えません（パラメータとして定義してください） | × |
| 記号 | `d\nu=3t^2\,dt`、**`\frac{d\nu}{d\lambda}(2)=12`** | 真 | 断る: 変数 't' はここでは使えません（パラメータとして定義してください） | × |
| 記号 | `d\nu=3t^2\,dt`、**`\frac{d\nu}{d\lambda}(2)=8`** | 偽 | 断る: 変数 't' はここでは使えません（パラメータとして定義してください） | × |
| 記号 | `\nu(E)=\int_E3t^2\,dt`、**`\frac{d\nu}{d\lambda}(2)`** | 12 | 断る: 変数 't' はここでは使えません（パラメータとして定義してください） | × |
| 記号 | `\rho(A)=\int_A3x^2\,dx`、**`\rho([0,2])`** | 8 | 断る: A の範囲を、下の欄に書くか、A: x^2 + y^2 = 1・A = {(x, y) \| …} のような行で定義してください | × |
| 記号 | `\rho(A)=\int_A3x^2\,dx`、**`\frac{d\rho}{d\lambda}(2)`** | 12 | 1 次の微分形式 0・厳密値 0 | ‼ |
| 記号 | `\rho(A)=\int_A3x^2\,dx`、**`\frac{d\rho}{d\lambda}(2)=12`** | 真 | 断る: A の範囲を、下の欄に書くか、A: x^2 + y^2 = 1・A = {(x, y) \| …} のような行で定義してください | × |
| 記号 | `\rho(A)=\int_A3x^2\,dx`、**`\frac{d\rho}{d\lambda}(2)=0`** | 偽 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ‼ |
| 記号 | `d\rho=3x^2\,dx`、**`\rho([0,2])`** | 8 | 断る: 変数 'rho' はここでは使えません（使える変数: x, y） | × |
| 記号 | `d\rho=3x^2\,dx`、**`\frac{d\rho}{d\lambda}(2)`** | 12 | 断る: 変数 'd' はここでは使えません（使える変数: x, y） | × |
| 記号 | `m(A)=\int_A3x^2\,dx`、**`m([0,2])`** | 8 | 8 | ◎ |
| 記号 | `m(A)=\int_A3x^2\,dx`、**`\frac{dm}{d\lambda}(2)`** | 12 | 1 次の微分形式 0・厳密値 0 | ‼ |
| 記号 | `\mu(E)=\int_E3x^2\,dx`、**`\mu([0,2])`** | 8 | 8 | ◎ |
| 記号 | `\mu(E)=\int_E3x^2\,dx`、**`\frac{d\mu}{d\lambda}(2)`** | 12 | 12 | ◎ |
| 記号 | `\mu(E)=\int_E3x^2\,dx`、**`\frac{d\mu}{d\lambda}(2)=0`** | 偽 | 成り立たない（偽）（左 12、右 0）（密度は、λ で測って 0 の所を除いて決まる（重みのある点では重みの比、ほかは密度の比。λ の無い所は 0 とした）） | ◎ |
| 記号 | `\nu(A)=\int_A3t^2\,dt`、**`\nu([0,2])`** | 8 | 8 | ◎ |
| 記号 | `\nu(A)=\int_A3t^2\,dt`、**`\frac{d\nu}{d\lambda}(2)`** | 12 | 断る: 変数 't' はここでは使えません（パラメータとして定義してください） | × |
| 記号 | `\nu=\lambda+\delta_0`、**`\frac{d\nu_{ac}}{d\lambda}(1)`** | 1 | 1 次の微分形式 0・厳密値 0 | ‼ |
| 記号 | `\nu=\lambda+\delta_0`、**`\frac{d\nu_{\mathrm{ac}}}{d\lambda}(1)`** | 1 | 1 次の微分形式 0・厳密値 0 | ‼ |
| 記号 | `\nu=\lambda+\delta_0`、**`\frac{d\nu_{\mathrm{ac}}}{d\lambda}(1)=1`** | 真 | 断る: 測度は数ではありません。μ([0, 1]) のように、集合を入れて使ってください | × |
| 記号 | `\nu=\lambda+\delta_0`、**`\frac{d\nu_{\mathrm{ac}}}{d\lambda}(1)=0`** | 偽 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ‼ |

## D. リー微分


### D1 関数

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 記号 | `X(x,y)=(-y,x)`、`f(x,y)=x^2+y^2`、**`\mathcal L_Xf=0`** | 真 | 成り立つ（真）。どの点でも、両辺が等しい | ◎ |
| 記号 | `X(x,y)=(-y,x)`、`f(x,y)=x^2+y^2`、**`\mathcal L_Xf=1`** | 偽 | 成り立たない（偽）。値の差（左 − 右）が −1 | ◎ |
| 記号 | `X(x,y)=(-y,x)`、`h(x,y)=x`、**`\mathcal L_Xh=-y`** | 真 | 成り立つ（真）。どの点でも、両辺が等しい | ◎ |
| 記号 | `X(x,y)=(-y,x)`、`h(x,y)=x`、**`\mathcal L_Xh=y`** | 偽 | 成り立たない（偽）。y = 1 で、値の差（左 − 右）が −2 | ◎ |
| 記号 | `X(x,y)=(-y,x)`、`f(x,y)=x^2+y^2`、**`L_Xf=0`** | 真 | 断る: f は関数です。f(x) のように引数を書いてください | × |
| 記号 | `X(x,y)=(-y,x)`、`h(x,y)=x`、**`L_Xh=-y`** | 真 | 断る: h は関数です。h(x) のように引数を書いてください | × |
| 記号 | `X(x,y)=(-y,x)`、`h(x,y)=x`、**`L_Xh=y`** | 偽 | 断る: h は関数です。h(x) のように引数を書いてください | × |
| 記号 | `X(x,y)=(-y,x)`、`f(x,y)=x^2+y^2`、**`\mathcal{L}_{X}f=X\cdot\nabla f`** | 真 | 真か偽か、この方法では決められません | △ |
| 記号 | `X(x,y)=(-y,x)`、`h(x,y)=x`、**`X(h)=-y`** | 真 | 断る: h は関数です。h(x) のように引数を書いてください | × |
| 記号 | `X(x,y)=(-y,x)`、`h(x,y)=x`、**`Xh=-y`** | 真 | 断る: X は関数です。X(x) のように引数を書いてください | × |
| 記号 | `X=-y\,\partial_x+x\,\partial_y`、`f(x,y)=x^2+y^2`、**`\mathcal L_Xf=0`** | 真 | 断る: f は関数です。f(x) のように引数を書いてください | × |
| 記号 | `X=-y\,\partial_x+x\,\partial_y`、`f(x,y)=x^2+y^2`、**`\mathcal L_Xf=1`** | 偽 | 断る: f は関数です。f(x) のように引数を書いてください | × |
| 記号 | `X=-y\,\partial_x+x\,\partial_y`、**`\mathcal L_Xx=-y`** | 真 | L の定義 | △ |
| 記号 | `X=-y\,\partial_x+x\,\partial_y`、**`\mathcal L_Xx=y`** | 偽 | L の定義 | △ |
| 記号 | `X=-y\,\partial_x+x\,\partial_y`、`f(x,y)=x^2+y^2`、**`Xf=0`** | 真 | 断る: f は関数です。f(x) のように引数を書いてください | × |
| 記号 | `X=-y\frac{\partial}{\partial x}+x\frac{\partial}{\partial y}`、**`\mathcal L_Xx=-y`** | 真 | L の定義 | △ |
| 記号 | `X=-y\frac{\partial}{\partial x}+x\frac{\partial}{\partial y}`、**`\mathcal L_Xx=y`** | 偽 | L の定義 | △ |
| 記号 | `X=-y\frac{\partial}{\partial x}+x\frac{\partial}{\partial y}`、**`\mathcal L_X(dx\wedge dy)=0`** | 真 | 断る: リー微分 𝓛_X の X が、ベクトル場として決まっていません（X(x, y) = (−y, x) のような行を足してください） | × |
| 記号 | `X(x,y)=(-y,x)`、`h(x,y)=x`、**`L_{X}h=-y`** | 真 | 断る: h は関数です。h(x) のように引数を書いてください | × |
| 記号 | `X(x,y)=(-y,x)`、`h(x,y)=x`、**`L_X(h)=-y`** | 真 | 断る: X は関数です。X(x) のように引数を書いてください | × |
| 記号 | `X(x,y)=(-y,x)`、`h(x,y)=x`、**`L_X(h)=y`** | 偽 | 断る: X は関数です。X(x) のように引数を書いてください | × |
| 記号 | `X(x,y)=(-y,x)`、`h(x,y)=x`、**`\pounds_Xh=-y`** | 真 | 読めない: \pounds はまだ使えません | × |
| 記号 | `X(x,y)=(-y,x)`、`h(x,y)=x`、**`\mathscr L_Xh=-y`** | 真 | 断る: h は関数です。h(x) のように引数を書いてください | × |
| 記号 | `X(x,y)=(-y,x)`、`h(x,y)=x`、**`X\cdot\nabla h=-y`** | 真 | 成り立つ（真）。どの点でも、両辺が等しい | ◎ |
| 記号 | `X(x,y)=(-y,x)`、`h(x,y)=x`、**`X\cdot\nabla h=y`** | 偽 | 陰関数 | △ |
| 記号 | `X(x,y)=(-y,x)`、`f(x,y)=x^2+y^2`、**`\mathcal L_Xf=df(X)`** | 真 | 成り立つ（真）。どの点でも、両辺が等しい | ◎ |
| 記号 | `X(x,y)=(-y,x)`、`f(x,y)=x^2+y^2`、**`\mathcal L_Xf=df(X)+1`** | 偽 | 成り立たない（偽）。値の差（左 − 右）が −1 | ◎ |
| 記号 | `X(x,y)=(-y,x)`、`f(x,y)=x^2+y^2`、**`\forall x,y\in\mathbb R,\ X\cdot\nabla f=0`** | 真 | 陰関数 | △ |
| 記号 | `X(x,y)=(-y,x)`、`f(x,y)=x^2+y^2`、**`\forall x,y\in\mathbb R,\ X\cdot\nabla f=1`** | 偽 | 陰関数 | △ |
| 記号 | `X=(-y,x)`、`f(x,y)=x`、**`\mathcal L_Xf=-y`** | 真 | 成り立つ（真）。どの点でも、両辺が等しい | ◎ |
| 記号 | `X=(-y,x)`、`f(x,y)=x`、**`\mathcal L_Xf=y`** | 偽 | 成り立たない（偽）。y = 1 で、値の差（左 − 右）が −2 | ◎ |
| 記号 | `X(x,y)=(-y,x)`、`f(x,y)=x^2+y^2`、**`X\cdot\nabla f=0`** | 真 | 成り立つ（真）。どの点でも、両辺が等しい | ◎ |
| 記号 | `X(x,y)=(-y,x)`、`f(x,y)=x^2+y^2`、**`X\cdot\nabla f=1`** | 偽 | 成り立たない（偽）。どの点でも、差（左 − 右）が −1 | ◎ |
| 記号 | `X(x,y)=(-y,x)`、`f(x,y)=x^2+y^2`、**`X(x,y)\cdot\nabla f(x,y)=0`** | 真 | 成り立つ（真）。どの点でも、両辺が等しい | ◎ |
| 記号 | `X(x,y)=(-y,x)`、`f(x,y)=x^2+y^2`、**`X(x,y)\cdot\nabla f(x,y)=1`** | 偽 | 成り立たない（偽）。どの点でも、差（左 − 右）が −1 | ◎ |

### D2 ベクトル場

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 記号 | `X(x,y)=(-y,x)`、`Y(x,y)=(x,0)`、**`\mathcal L_XY=[X,Y]`** | 真 | 成り立つ（真）。どの点でも、成分が全部等しい | ◎ |
| 記号 | `X(x,y)=(-y,x)`、`Y(x,y)=(x,0)`、**`\mathcal L_XY=[Y,X]`** | 偽 | 成り立たない（偽）。y = 1 で、x 方向の成分の差（左 − 右）が −2 | ◎ |
| 記号 | `X(x,y)=(-y,x)`、`Y(x,y)=(x,0)`、**`\mathcal L_XY=(-y,-x)`** | 真 | 成り立つ（真）。どの点でも、成分が全部等しい | ◎ |
| 記号 | `X(x,y)=(-y,x)`、`Y(x,y)=(x,0)`、**`\mathcal L_XY=(y,x)`** | 偽 | 成り立たない（偽）。y = 1 で、x 方向の成分の差（左 − 右）が −2 | ◎ |
| 記号 | `X(x,y)=(-y,x)`、`Y(x,y)=(x,0)`、**`L_XY=[X,Y]`** | 真 | 成り立たない（偽）。(L_X, x, y) = (1, 1, 1) で、x 方向の成分の差（左 − 右）が 2 | ‼ |
| 記号 | `X(x,y)=(-y,x)`、`Y(x,y)=(x,0)`、**`L_XY=[Y,X]`** | 偽 | 成り立たない（偽）。(L_X, x, y) = (2, 0, 1) で、x 方向の成分の差（左 − 右）が −1 | ◎ |
| 記号 | `X(x,y)=(-y,x)`、`Y(x,y)=(x,0)`、**`[X,Y]=(X\cdot\nabla)Y-(Y\cdot\nabla)X`** | 真 | 断る: ここに値が必要です（21文字目） | × |
| 記号 | `X(x,y)=(-y,x)`、`Y(x,y)=(x,0)`、**`[X,Y]=(X\cdot\nabla)Y+(Y\cdot\nabla)X`** | 偽 | 断る: ここに値が必要です（21文字目） | × |
| 記号 | `X(x,y)=(-y,x)`、**`\mathcal L_XX=0`** | 真 | 成り立つ（真）。どの点でも、成分が全部等しい | ◎ |
| 記号 | `X=-y\,\partial_x+x\,\partial_y`、`Y=x\,\partial_x`、**`[X,Y]=-y\,\partial_x-x\,\partial_y`** | 真 | 断る: 式が途中で終わっています（30文字目） | × |
| 記号 | `X=-y\,\partial_x+x\,\partial_y`、`Y=x\,\partial_x`、**`[X,Y]=y\,\partial_x+x\,\partial_y`** | 偽 | 断る: 式が途中で終わっています（29文字目） | × |
| 記号 | `X=-y\,\partial_x+x\,\partial_y`、`Y=x\,\partial_x`、**`\mathcal L_XY=[X,Y]`** | 真 | L の定義 | △ |
| 記号 | `X(x,y)=(-y,x)`、`Y(x,y)=(x,0)`、**`L_X Y=(-y,-x)`** | 真 | 断る: Y は関数です。Y(x) のように引数を書いてください | × |
| 記号 | `X(x,y)=(-y,x)`、`Y(x,y)=(x,0)`、**`L_X Y=Y`** | 偽 | 断る: Y は関数です。Y(x) のように引数を書いてください | × |
| 記号 | `X(x,y)=(-y,x)`、`Y(x,y)=(x,0)`、**`L_{X}Y=[X,Y]`** | 真 | 成り立たない（偽）。(L_X, x, y) = (1, 1, 1) で、x 方向の成分の差（左 − 右）が 2 | ‼ |
| 記号 | `X(x,y)=(-y,x)`、`\omega=x\,dy`、**`L_X\omega=\mathcal L_X\omega`** | 真 | 成り立たない（偽）。x = 1 で、dx の係数の差（左 − 右）が −1 | ‼ |
| 記号 | `X(x,y)=(-y,x)`、`\omega=x\,dy`、**`L_X\omega=\omega`** | 偽 | 成り立たない（偽）。(L_X, x) = (0, 3) で、dy の係数の差（左 − 右）が −3 | ◎ |
| 記号 | `X(x,y)=(-y,x)`、`\omega=x\,dy`、**`\mathcal L_X\omega=\omega`** | 偽 | 成り立たない（偽）。x = 1 で、dx の係数の差（左 − 右）が 1 | ◎ |
| 記号 | `X(x,y)=(-y,x)`、`Y(x,y)=(x,0)`、**`[X,Y](1,2)=(-2,-1)`** | 真 | 断る: スカラーと2 成分のベクトルは、掛け算だけが使えます（単位行列は I か E: 3I − A） | × |
| 記号 | `X(x,y)=(-y,x)`、`Y(x,y)=(x,0)`、**`[X,Y](1,2)=(2,1)`** | 偽 | 断る: スカラーと2 成分のベクトルは、掛け算だけが使えます（単位行列は I か E: 3I − A） | × |
| 記号 | `X(x,y)=(-y,x)`、`\omega=x\,dy`、**`L_X\omega=x\,dx-y\,dy`** | 真 | 成り立たない（偽）。x = 1 で、dx の係数の差（左 − 右）が −1 | ‼ |
| 記号 | `X(x,y)=(-y,x)`、`\omega=x\,dy`、**`L_X\omega=x\,dx+y\,dy`** | 偽 | 成り立たない（偽）。x = 1 で、dx の係数の差（左 − 右）が −1 | ◎ |
| 記号 | `X(x,y)=(-y,x)`、**`L_X(x\,dy)=x\,dx-y\,dy`** | 真 | 一般には成り立たない。反例:  なら、dx の係数の差（左 − 右）が −x | ‼ |
| 記号 | `X(x,y)=(-y,x)`、**`L_X(x\,dy)=x\,dx+y\,dy`** | 偽 | 一般には成り立たない。反例:  なら、dx の係数の差（左 − 右）が −x | ◎ |
| 記号 | `X(x,y)=(-y,x)`、`g=dx^2+dy^2`、**`L_Xg=g`** | 偽 | 成り立たない（偽）。L_X = 2 で、dx⊗dx の係数の差（左 − 右）が 1 | ◎ |

### D3 形式・計量

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 記号 | `X(x,y)=(-y,x)`、`\omega=x\,dy`、`g=dx^2+dy^2`、**`\mathcal L_X\omega=d(i_X\omega)+i_Xd\omega`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ◎ |
| 記号 | `X(x,y)=(-y,x)`、`\omega=x\,dy`、`g=dx^2+dy^2`、**`\mathcal L_X\omega=d(i_X\omega)-i_Xd\omega`** | 偽 | 成り立たない（偽）。x = 1 で、dx の係数の差（左 − 右）が −2 | ◎ |
| 記号 | `X(x,y)=(-y,x)`、`\omega=x\,dy`、`g=dx^2+dy^2`、**`\mathcal L_X\omega=d(\iota_X\omega)+\iota_X(d\omega)`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ◎ |
| 記号 | `X(x,y)=(-y,x)`、`\omega=x\,dy`、`g=dx^2+dy^2`、**`\mathcal L_X\omega=d(\iota_X\omega)-\iota_X(d\omega)`** | 偽 | 成り立たない（偽）。x = 1 で、dx の係数の差（左 − 右）が −2 | ◎ |
| 記号 | `X(x,y)=(-y,x)`、`\omega=x\,dy`、`g=dx^2+dy^2`、**`\mathcal L_X\omega=x\,dx-y\,dy`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ◎ |
| 記号 | `X(x,y)=(-y,x)`、`\omega=x\,dy`、`g=dx^2+dy^2`、**`\mathcal L_X\omega=x\,dx+y\,dy`** | 偽 | 成り立たない（偽）。y = 1 で、dy の係数の差（左 − 右）が −2 | ◎ |
| 記号 | `X(x,y)=(-y,x)`、`g=dx^2+dy^2`、**`\mathcal L_X(dx\wedge dy)=0`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ◎ |
| 記号 | `X(x,y)=(-y,x)`、`g=dx^2+dy^2`、**`\mathcal L_X(dx\wedge dy)=dx\wedge dy`** | 偽 | 成り立たない（偽）。dx∧dy の係数の差（左 − 右）が −1 | ◎ |
| 記号 | `X(x,y)=(-y,x)`、`g=dx^2+dy^2`、**`\mathcal L_Xg=0`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ◎ |
| 記号 | `X(x,y)=(-y,x)`、`g=dx^2+dy^2`、**`\mathcal L_Xg=g`** | 偽 | 成り立たない（偽）。dx⊗dx の係数の差（左 − 右）が −1 | ◎ |
| 記号 | `X(x,y)=(-y,x)`、`\omega=x\,dy`、`g=dx^2+dy^2`、**`L_X\omega=d(i_X\omega)+i_Xd\omega`** | 真 | 成り立たない（偽）。x = 1 で、dx の係数の差（左 − 右）が −1 | ‼ |
| 記号 | `X(x,y)=(-y,x)`、`g=dx^2+dy^2`、**`L_X(dx\wedge dy)=0`** | 真 | 断る: L の偏微分の文字を読めません | × |
| 記号 | `X(x,y)=(-y,x)`、`g=dx^2+dy^2`、**`L_Xg=0`** | 真 | 成り立たない（偽）。L_X = 1 で、dx⊗dx の係数の差（左 − 右）が 1 | ‼ |
| 記号 | `X(x,y)=(x,y)`、`g=dx^2+dy^2`、**`\mathcal L_Xg=2g`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ◎ |
| 記号 | `X(x,y)=(x,y)`、`g=dx^2+dy^2`、**`\mathcal L_Xg=0`** | 偽 | 成り立たない（偽）。dx⊗dx の係数の差（左 − 右）が 2 | ◎ |
| 記号 | `X(x,y)=(x,y)`、`g=dx^2+dy^2`、**`\mathcal L_Xg=g`** | 偽 | 成り立たない（偽）。dx⊗dx の係数の差（左 − 右）が 1 | ◎ |
| 記号 | `X(x,y)=(x,y)`、`g=dx^2+dy^2`、**`\mathcal L_X(dx\wedge dy)=2\,dx\wedge dy`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ◎ |
| 記号 | `X(x,y)=(x,y)`、`g=dx^2+dy^2`、**`\mathcal L_X(dx\wedge dy)=dx\wedge dy`** | 偽 | 成り立たない（偽）。dx∧dy の係数の差（左 − 右）が 1 | ◎ |
| 記号 | `X(x,y)=(x,y)`、`g=dx^2+dy^2`、**`\mathcal L_X(dx\wedge dy)=(\nabla\cdot X)\,dx\wedge dy`** | 真 | 真か偽か、この方法では決められません | △ |
| 記号 | `X(x,y)=(x,y)`、`g=dx^2+dy^2`、**`\mathcal L_Xg=2dx\otimes dx+2dy\otimes dy`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ◎ |

### D4 流れの定義（関数・形式）

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 定義 | スライダー `t=0.7`、`F(x,y)=(x\cos t-y\sin t,x\sin t+y\cos t)`、**`F^*(dx\wedge dy)=dx\wedge dy`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ◎ |
| 定義 | スライダー `t=0.7`、`F(x,y)=(x\cos t-y\sin t,x\sin t+y\cos t)`、**`F^*(dx\wedge dy)=2\,dx\wedge dy`** | 偽 | 成り立たない（偽）。dx∧dy の係数の差（左 − 右）が −1 | ◎ |
| 定義 | スライダー `t=0.7`、`F(x,y)=(x\cos t-y\sin t,x\sin t+y\cos t)`、**`F^*(x^2+y^2)=x^2+y^2`** | 真 | 成り立つ（真）。どの点でも、両辺が等しい | ◎ |
| 定義 | スライダー `t=0.7`、`F(x,y)=(x\cos t-y\sin t,x\sin t+y\cos t)`、**`F^*(x^2+y^2)=x^2-y^2`** | 偽 | 成り立たない（偽）。y = 1 で、値の差（左 − 右）が 2 | ◎ |
| 定義 | スライダー `t=0.7`、`F(x,y)=(x\cos t-y\sin t,x\sin t+y\cos t)`、`\omega=x\,dy`、**`F^*\omega=(x\cos t-y\sin t)(\sin t\,dx+\cos t\,dy)`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ◎ |
| 定義 | スライダー `t=0.7`、`F(x,y)=(x\cos t-y\sin t,x\sin t+y\cos t)`、`\omega=x\,dy`、**`F^*\omega=(x\cos t-y\sin t)(\sin t\,dx-\cos t\,dy)`** | 偽 | 成り立たない（偽）。(x, y) = (1, 1) で、dy の係数の差（左 − 右）が 0.184517 | ◎ |
| 定義 | `\omega=x\,dy`、`F(x,y)=(x\cos t-y\sin t,x\sin t+y\cos t)`、**`\lim_{t\to0}\frac{F^*\omega-\omega}{t}=x\,dx-y\,dy`** | 真 | 真か偽か、この方法では決められません | △ |
| 定義 | `\omega=x\,dy`、`F(x,y)=(x\cos t-y\sin t,x\sin t+y\cos t)`、**`\lim_{t\to0}\frac{F^*\omega-\omega}{t}=x\,dx+y\,dy`** | 偽 | 真か偽か、この方法では決められません | △ |
| 定義 | `\omega=x\,dy`、`F(x,y)=(x\cos t-y\sin t,x\sin t+y\cos t)`、**`\left.\frac{d}{dt}F^*\omega\right\|_{t=0}=x\,dx-y\,dy`** | 真 | 断る: 引き戻し F^* の F が写像として決まっていません（F(t) = (t, t^3) のような行を足してください） | × |
| 定義 | `\omega=x\,dy`、`\varphi_t(x,y)=(x\cos t-y\sin t,x\sin t+y\cos t)`、**`\lim_{t\to0}\frac{\varphi_t^*\omega-\omega}{t}=x\,dx-y\,dy`** | 真 | 断る: 関数は、f(x) のように引数を書いて使ってください | × |
| 定義 | `\omega=x\,dy`、`\varphi_t(x,y)=(x\cos t-y\sin t,x\sin t+y\cos t)`、**`\lim_{t\to0}\frac{\varphi_t^*\omega-\omega}{t}=x\,dx+y\,dy`** | 偽 | 断る: 関数は、f(x) のように引数を書いて使ってください | × |
| 定義 | `\omega=x\,dy`、`\varphi_t(x,y)=(x\cos t-y\sin t,x\sin t+y\cos t)`、`X(x,y)=(-y,x)`、**`\lim_{t\to0}\frac{\varphi_t^*\omega-\omega}{t}=\mathcal L_X\omega`** | 真 | 断る: 引き戻し )^* の ) が写像として決まっていません（F(t) = (t, t^3) のような行を足してください） | × |
| 定義 | `f(x,y)=x`、`p(t,x,y)=x\cos t-y\sin t`、`q(t,x,y)=x\sin t+y\cos t`、**`\lim_{t\to0}\frac{f(p(t,x,y),q(t,x,y))-f(x,y)}{t}=-y`** | 真 | 陰関数 | △ |
| 定義 | `f(x,y)=x`、`p(t,x,y)=x\cos t-y\sin t`、`q(t,x,y)=x\sin t+y\cos t`、**`\lim_{t\to0}\frac{f(p(t,x,y),q(t,x,y))-f(x,y)}{t}=y`** | 偽 | 陰関数・厳密値 y=0 | △ |
| 定義 | `p(t,x,y)=x\cos t-y\sin t`、**`\lim_{t\to0}\frac{p(t,x,y)\sin t}{t}=x`** | 真 | 陰関数 | △ |
| 定義 | `p(t,x,y)=x\cos t-y\sin t`、**`\lim_{t\to0}\frac{p(t,x,y)\sin t}{t}=-x`** | 偽 | 陰関数・厳密値 x=0 | △ |
| 定義 | `p(t,x,y)=x\cos t-y\sin t`、**`\lim_{t\to0}\frac{p(t,x,y)\cos t-x}{t}=-y`** | 真 | 陰関数 | △ |
| 定義 | `p(t,x,y)=x\cos t-y\sin t`、**`\lim_{t\to0}\frac{p(t,x,y)\cos t-x}{t}=y`** | 偽 | 陰関数・厳密値 y=0 | △ |
| 定義 | `f(x,y)=x`、`p(t,x,y)=x\cos t-y\sin t`、`q(t,x,y)=x\sin t+y\cos t`、**`\lim_{t\to0}\frac{f(p(t,2,3),q(t,2,3))-f(2,3)}{t}`** | -3 | -3 | ◎ |
| 定義 | `p(t,x,y)=x\cos t-y\sin t`、`q(t,x,y)=x\sin t+y\cos t`、**`\lim_{t\to0}\frac{p(t,2,3)^2+q(t,2,3)^2-13}{t}=0`** | 真 | 真か偽か、数値では決められません（左右の差は 10⁻⁹ より小さい。等しいかは確かめていません） | △ |
| 定義 | `p(t,x,y)=x\cos t-y\sin t`、`q(t,x,y)=x\sin t+y\cos t`、**`\lim_{t\to0}\frac{p(t,2,3)^2+q(t,2,3)^2-13}{t}=1`** | 偽 | 成り立たない（偽）（左 0、右 1） | ◎ |
| 定義 | スライダー `t=0.4`、`F(x,y)=(e^tx,e^ty)`、**`F^*(dx\wedge dy)=e^{2t}\,dx\wedge dy`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ◎ |
| 定義 | スライダー `t=0.4`、`F(x,y)=(e^tx,e^ty)`、**`F^*(dx\wedge dy)=e^{t}\,dx\wedge dy`** | 偽 | 成り立たない（偽）。dx∧dy の係数の差（左 − 右）が 0.733716 | ◎ |
| 定義 | **`\lim_{s\to0}\frac{e^{2s}-1}{s}=2`** | 真 | 成り立つ（真） | ◎ |
| 定義 | **`\lim_{s\to0}\frac{e^{2s}-1}{s}=1`** | 偽 | 成り立たない（偽）（左 2、右 1） | ◎ |
| 定義 | `F(x,y)=(e^tx,e^ty)`、**`\lim_{t\to0}\frac{F^*(dx\wedge dy)-dx\wedge dy}{t}=2\,dx\wedge dy`** | 真 | 真か偽か、この方法では決められません | △ |
| 定義 | `F(x,y)=(e^tx,e^ty)`、**`\lim_{t\to0}\frac{F^*(dx\wedge dy)-dx\wedge dy}{t}=dx\wedge dy`** | 偽 | 真か偽か、この方法では決められません | △ |
| 定義 | `\omega=x\,dy`、スライダー `t=0.000001`、`F(x,y)=(x\cos t-y\sin t,x\sin t+y\cos t)`、**`F^*\omega=(x\cos t-y\sin t)\,d(x\sin t+y\cos t)`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ◎ |
| 定義 | `\omega=x\,dy`、スライダー `t=0.000001`、`F(x,y)=(x\cos t-y\sin t,x\sin t+y\cos t)`、**`F^*\omega=\omega`** | 偽 | 成り立たない（偽）。(x, y) = (1, 1) で、dx の係数の差（左 − 右）が 0.000001 | ◎ |
| 定義 | **`\forall x,y\in\mathbb R,\ \lim_{s\to0}\frac{(x\cos s-y\sin s)\sin s}{s}=x`** | 真 | 真か偽か、この方法では決められません | △ |
| 定義 | **`\forall x,y\in\mathbb R,\ \lim_{s\to0}\frac{(x\cos s-y\sin s)\sin s}{s}=-x`** | 偽 | 真か偽か、この方法では決められません | △ |
| 定義 | **`\forall x,y\in\mathbb R,\ \lim_{s\to0}\frac{(x\cos s-y\sin s)\cos s-x}{s}=-y`** | 真 | 真か偽か、この方法では決められません | △ |
| 定義 | **`\forall x,y\in\mathbb R,\ \lim_{s\to0}\frac{(x\cos s-y\sin s)\cos s-x}{s}=y`** | 偽 | 真か偽か、この方法では決められません | △ |
| 定義 | **`\lim_{s\to0}\frac{(a\cos s-b\sin s)\cos s-a}{s}=-b`** | 真 | 成り立つ（真）。両辺が決まるどの a、b でも（両辺を別々に計算した式が同じ） | ◎ |
| 定義 | **`\lim_{s\to0}\frac{(a\cos s-b\sin s)\cos s-a}{s}=b`** | 偽 | 断る: 変数 'a' はここでは使えません（パラメータとして定義してください） | × |
| 定義 | **`\left.\frac{d}{ds}\left((a\cos s-b\sin s)\cos s\right)\right\|_{s=0}=-b`** | 真 | 成り立つ（真）。両辺が決まるどの a、b、s でも（両辺を別々に計算した式が同じ） | ◎ |
| 定義 | **`\left.\frac{d}{ds}\left((a\cos s-b\sin s)\cos s\right)\right\|_{s=0}=b`** | 偽 | 断る: 変数 'a' はここでは使えません（パラメータとして定義してください） | × |
| 定義 | **`\left.\frac{d}{ds}\left((2\cos s-3\sin s)\cos s\right)\right\|_{s=0}`** | -3 | -3 | ◎ |
| 定義 | **`\lim_{s\to0}\frac{(2\cos s-3\sin s)^2+(2\sin s+3\cos s)^2-13}{s}=0`** | 真 | 真か偽か、数値では決められません（左右の差は 10⁻⁹ より小さい。等しいかは確かめていません） | △ |
| 定義 | **`\lim_{s\to0}\frac{(2\cos s-3\sin s)^2+(2\sin s+3\cos s)^2-13}{s}=1`** | 偽 | 成り立たない（偽）（左 0、右 1） | ◎ |
| 定義 | `P(t,x,y)=x\cos t-y\sin t`、`Q(t,x,y)=x\sin t+y\cos t`、**`\forall x,y\in\mathbb R,\ \lim_{t\to0}\frac{P(t,x,y)Q(t,x,y)-xy}{t}=x^2-y^2`** | 真 | 真か偽か、この方法では決められません | △ |
| 定義 | `P(t,x,y)=x\cos t-y\sin t`、`Q(t,x,y)=x\sin t+y\cos t`、**`\forall x,y\in\mathbb R,\ \lim_{t\to0}\frac{P(t,x,y)Q(t,x,y)-xy}{t}=x^2+y^2`** | 偽 | 真か偽か、この方法では決められません | △ |

### D5 流れの定義（ベクトル場）

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 定義 | `R(t)=\begin{pmatrix}\cos t&-\sin t\\\sin t&\cos t\end{pmatrix}`、**`\lim_{t\to0}\frac{R(-t)\begin{pmatrix}2\cos t-3\sin t\\0\end{pmatrix}-\begin{pmatrix}2\\0\end{pmatrix}}{t}=\begin{pmatrix}-3\\-2\end{pmatrix}`** | 真 | 成り立つ（真） | ◎ |
| 定義 | `R(t)=\begin{pmatrix}\cos t&-\sin t\\\sin t&\cos t\end{pmatrix}`、**`\lim_{t\to0}\frac{R(-t)\begin{pmatrix}2\cos t-3\sin t\\0\end{pmatrix}-\begin{pmatrix}2\\0\end{pmatrix}}{t}=\begin{pmatrix}3\\-2\end{pmatrix}`** | 偽 | 成り立たない（偽）（第 1 成分の差が −6） | ◎ |
| 定義 | **`\lim_{t\to0}\frac{(x\cos t-y\sin t)\cos t-x}{t}=-y`** | 真 | 陰関数 | △ |
| 定義 | **`\lim_{t\to0}\frac{(x\cos t-y\sin t)\cos t-x}{t}=y`** | 偽 | 陰関数・厳密値 y=0 | △ |
| 定義 | **`\lim_{t\to0}\frac{-(x\cos t-y\sin t)\sin t}{t}=-x`** | 真 | 陰関数 | △ |
| 定義 | **`\lim_{t\to0}\frac{-(x\cos t-y\sin t)\sin t}{t}=x`** | 偽 | 陰関数・厳密値 x=0 | △ |
| 定義 | `X(x,y)=(-y,x)`、`Y(x,y)=(x,0)`、`\varphi_t(x,y)=(x\cos t-y\sin t,x\sin t+y\cos t)`、**`\lim_{t\to0}\frac{(d\varphi_{-t})Y(\varphi_t(p))-Y(p)}{t}=[X,Y](p)`** | 真 | 断る: phi_t の引数は 2 個です（1 個あります） | × |

### D6 ヤコビの恒等式

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 記号 | `X(x,y)=(-y,x)`、`Y(x,y)=(x,0)`、`Z(x,y)=(xy,y^2)`、**`[X,[Y,Z]]+[Y,[Z,X]]+[Z,[X,Y]]=0`** | 真 | 成り立つ（真）。どの点でも、成分が全部等しい | ○ |
| 記号 | `X(x,y)=(-y,x)`、`Y(x,y)=(x,0)`、`Z(x,y)=(xy,y^2)`、**`[X,[Y,Z]]-[Y,[Z,X]]+[Z,[X,Y]]=0`** | 偽 | 成り立たない（偽）。x = 1 で、x 方向の成分の差（左 − 右）が 2 | ○ |
| 記号 | `X(x,y)=(-y,x)`、`Y(x,y)=(x,0)`、`Z(x,y)=(xy,y^2)`、**`\mathcal L_X[Y,Z]=[\mathcal L_XY,Z]+[Y,\mathcal L_XZ]`** | 真 | 成り立つ（真）。どの点でも、成分が全部等しい | ○ |
| 記号 | `X(x,y)=(-y,x)`、`Y(x,y)=(x,0)`、`Z(x,y)=(xy,y^2)`、**`\mathcal L_X[Y,Z]=[\mathcal L_XY,Z]-[Y,\mathcal L_XZ]`** | 偽 | 成り立たない（偽）。x = 1 で、x 方向の成分の差（左 − 右）が 2 | ○ |
| 記号 | `X(x,y)=(A(x,y),B(x,y))`、`Y(x,y)=(C(x,y),D(x,y))`、`Z(x,y)=(E(x,y),F(x,y))`、**`[X,[Y,Z]]+[Y,[Z,X]]+[Z,[X,Y]]=0`** | 真 | 成り立つ（真）。どの点でも、成分が全部等しい（A, B, C, D, E, F は、どんななめらかな関数でも。偏微分の順は入れ替えてよいとしました） | ○ |
| 記号 | `X(x,y)=(A(x,y),B(x,y))`、`Y(x,y)=(C(x,y),D(x,y))`、`Z(x,y)=(E(x,y),F(x,y))`、**`[X,[Y,Z]]+[Y,[Z,X]]-[Z,[X,Y]]=0`** | 偽 | 一般には成り立たない。反例: A = x、C = 1、E = x、F = 0、D = 0、B = 0 なら、x 方向の成分の差（左 − 右）が −2 | ○ |

### D7 自分の例

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 記号 | `X(x,y,z)=(y,-x,1)`、`\omega=z\,dx\wedge dy`、**`\mathcal L_X\omega=dx\wedge dy`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ○ |
| 記号 | `X(x,y,z)=(y,-x,1)`、`\omega=z\,dx\wedge dy`、**`\mathcal L_X\omega=0`** | 偽 | 成り立たない（偽）。dx∧dy の係数の差（左 − 右）が 1 | ○ |
| 記号 | `X(x,y,z)=(y,-x,1)`、`\omega=z\,dx\wedge dy`、**`\mathcal L_X\omega=d(\iota_X\omega)+\iota_X(d\omega)`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ○ |
| 記号 | `X(x,y,z)=(y,-x,1)`、**`\mathcal L_X(dx\wedge dy\wedge dz)=0`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ○ |
| 記号 | `X(x,y,z)=(y,-x,1)`、**`\mathcal L_X(dx\wedge dy\wedge dz)=dx\wedge dy\wedge dz`** | 偽 | 成り立たない（偽）。dx∧dy∧dz の係数の差（左 − 右）が −1 | ○ |
| 記号 | `V(u,v)=(u^2,uv)`、`\eta=v\,du`、**`\mathcal L_V\eta=3uv\,du`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ○ |
| 記号 | `V(u,v)=(u^2,uv)`、`\eta=v\,du`、**`\mathcal L_V\eta=2uv\,du`** | 偽 | 成り立たない（偽）。(u, v) = (1, 1) で、du の係数の差（左 − 右）が 1 | ○ |
| 記号 | `V(u,v)=(u^2,uv)`、**`\mathcal L_V(du\wedge dv)=3u\,du\wedge dv`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ○ |
| 記号 | `V(u,v)=(u^2,uv)`、**`\mathcal L_V(du\wedge dv)=2u\,du\wedge dv`** | 偽 | 成り立たない（偽）。u = 1 で、du∧dv の係数の差（左 − 右）が 1 | ○ |
| 記号 | `g=dr^2+r^2d\theta^2`、`T(r,\theta)=(0,1)`、**`\mathcal L_Tg=0`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ○ |
| 記号 | `g=dr^2+r^2d\theta^2`、`T(r,\theta)=(0,1)`、**`\mathcal L_Tg=g`** | 偽 | 成り立たない（偽）。dr⊗dr の係数の差（左 − 右）が −1 | ○ |
| 記号 | `g=dr^2+r^2d\theta^2`、`U(r,\theta)=(1,0)`、**`\mathcal L_Ug=0`** | 偽 | 成り立たない（偽）。r = 1 で、dθ⊗dθ の係数の差（左 − 右）が 2 | ○ |
| 記号 | `g=dr^2+r^2d\theta^2`、`U(r,\theta)=(1,0)`、**`\mathcal L_Ug=2r\,d\theta\otimes d\theta`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ○ |
| 記号 | `g=dr^2+r^2d\theta^2`、`U(r,\theta)=(1,0)`、**`\mathcal L_Ug=r\,d\theta\otimes d\theta`** | 偽 | 成り立たない（偽）。r = 1 で、dθ⊗dθ の係数の差（左 − 右）が 1 | ○ |
| 記号 | `X(x)=(x^2)`、**`\mathcal L_X\sin x=x^2\cos x`** | 真 | 断る: cal_L_(…) の添字: cal_L が定義されていません（数列なら cal_L_(n) = … の行、ベクトル・行列なら cal_L = … の行を足してください） | × |
| 記号 | `X(x,y)=(x^2,0)`、`f(x,y)=\sin x`、**`\mathcal L_Xf=x^2\cos x`** | 真 | 成り立つ（真）。どの点でも、両辺が等しい | ○ |
| 記号 | `X(x,y)=(x^2,0)`、`f(x,y)=\sin x`、**`\mathcal L_Xf=x\cos x`** | 偽 | 成り立たない（偽）。x = 2 で、値の差（左 − 右）が −0.832294 | ○ |
| 記号 | `X(x,y)=(x^2,0)`、`f(x,y)=\sin x`、**`\mathcal L_X(f\,dy)=x^2\cos x\,dy`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ○ |
| 記号 | `X(x,y)=(1,0)`、`f(x,y)=\|x\|`、**`\mathcal L_Xf=1`** | 偽 | 成り立たない（偽）。x = −5/3 で、値の差（左 − 右）が −2 | ○ |
| 記号 | `X(x,y)=(1,0)`、`f(x,y)=\|x\|`、**`\mathcal L_Xf=0`** | 偽 | 成り立たない（偽）。x = 1 で、値の差（左 − 右）が 1 | ○ |
| 記号 | スライダー `k=2`、`X(x,y)=(kx,-ky)`、**`\mathcal L_X(dx\wedge dy)=0`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ○ |
| 記号 | スライダー `k=2`、`X(x,y)=(kx,-ky)`、**`\mathcal L_X(dx\wedge dy)=k\,dx\wedge dy`** | 偽 | 成り立たない（偽）。dx∧dy の係数の差（左 − 右）が −2 | ○ |
| 記号 | スライダー `k=2`、`X(x,y)=(kx,-ky)`、**`\mathcal L_X(xy)=0`** | 真 | 成り立つ（真）。どの点でも、両辺が等しい | ○ |
| 記号 | スライダー `k=2`、`X(x,y)=(kx,-ky)`、**`\mathcal L_X(xy)=2xy`** | 偽 | 成り立たない（偽）。(x, y) = (1, 1) で、値の差（左 − 右）が −2 | ○ |
| 記号 | スライダー `k=2`、`X(x,y)=(kx,-ky)`、**`\mathcal L_X(x^2)=4x^2`** | 真 | 成り立つ（真）。スライダーの今の値で、両辺が等しい | ○ |
| 記号 | スライダー `k=2`、`X(x,y)=(kx,-ky)`、**`\mathcal L_X(x^2)=2x^2`** | 偽 | 成り立たない（偽）。x = 1 で、値の差（左 − 右）が 2 | ○ |
| 記号 | `X(x,y)=(1,0)`、`\omega=A(x,y)\,dx+B(x,y)\,dy`、**`\mathcal L_X\omega=A_x\,dx+B_x\,dy`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0（A, B は、どんななめらかな関数でも。偏微分の順は入れ替えてよいとしました） | ○ |
| 記号 | `X(x,y)=(1,0)`、`\omega=A(x,y)\,dx+B(x,y)\,dy`、**`\mathcal L_X\omega=A_y\,dx+B_y\,dy`** | 偽 | 一般には成り立たない。反例: A = x なら、dx の係数の差（左 − 右）が 1 | ○ |
| 記号 | `X(x,y,z)=(1,0,y)`、`Y(x,y,z)=(0,1,0)`、**`[X,Y]=(0,0,-1)`** | 真 | 成り立つ（真）。どの点でも、成分が全部等しい | ○ |
| 記号 | `X(x,y,z)=(1,0,y)`、`Y(x,y,z)=(0,1,0)`、**`[X,Y]=(0,0,1)`** | 偽 | 成り立たない（偽）。z 方向の成分の差（左 − 右）が −2 | ○ |
| 記号 | `X(x,y,z)=(1,0,y)`、**`\mathcal L_X(dz-y\,dx)=0`** | 偽 | 成り立たない（偽）。dy の係数の差（左 − 右）が 1 | ○ |
| 記号 | `X(x,y,z)=(1,0,y)`、**`\mathcal L_X(dz-y\,dx)=dx`** | 偽 | 成り立たない（偽）。dx の係数の差（左 − 右）が −1 | ○ |
| 記号 | `Y(x,y,z)=(0,1,0)`、**`\mathcal L_Y(dz-y\,dx)=-dx`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ○ |
| 記号 | `X(x,y)=(y,x)`、`g=dx^2-dy^2`、**`\mathcal L_Xg=0`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ○ |
| 記号 | `X(x,y)=(y,x)`、`g=dx^2-dy^2`、**`\mathcal L_Xg=2g`** | 偽 | 成り立たない（偽）。dx⊗dx の係数の差（左 − 右）が −2 | ○ |
| 記号 | `X(x,y,z)=(1,0,y)`、**`\mathcal L_X(dz-y\,dx)=dy`** | 真 | 成り立つ（真）。どの点でも、係数の差が全部 0 | ○ |

## E. 擬微分（擬微分作用素・弱微分）


### E1 フーリエで書いた iξ・−ξ²

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 定義 | `F(\xi)=\int_{-\infty}^{\infty}e^{-ix\xi}e^{-x^2}\,dx`、**`F(1)=\sqrt\pi e^{-\frac14}`** | 真 | 成り立つ（真） | ○ |
| 定義 | `F(\xi)=\int_{-\infty}^{\infty}e^{-ix\xi}e^{-x^2}\,dx`、**`F(1)=\sqrt\pi e^{-\frac12}`** | 偽 | 成り立たない（偽）（左 1.380…、右 1.075…） | ○ |
| 定義 | `F(\xi)=\int_{-\infty}^{\infty}e^{-ix\xi}e^{-x^2}\,dx`、**`\frac{1}{2\pi}\int_{-\infty}^{\infty}e^{i\xi}i\xi F(\xi)\,d\xi`** | -0.73575888 | 断る: どの文字で積むかが決まりません（ξ, d があります）。積分の変数を dd のように書いてください | × |
| 定義 | `F(\xi)=\int_{-\infty}^{\infty}e^{-ix\xi}e^{-x^2}\,dx`、**`\frac{1}{2\pi}\int_{-\infty}^{\infty}e^{i\xi}(-\xi^2)F(\xi)\,d\xi`** | 0.73575888 | 断る: どの文字で積むかが決まりません（ξ, d があります）。積分の変数を dd のように書いてください | × |
| 定義 | `F(\xi)=\int_{-\infty}^{\infty}e^{-ix\xi}e^{-x^2}\,dx`、**`\frac{1}{2\pi}\int_{-\infty}^{\infty}e^{i\xi}F(\xi)\,d\xi`** | 0.36787944 | 断る: どの文字で積むかが決まりません（ξ, d があります）。積分の変数を dd のように書いてください | × |
| 定義 | `h(\xi)=\sqrt\pi e^{-\frac{\xi^2}{4}}`、**`\frac{1}{2\pi}\int_{-\infty}^{\infty}e^{i\xi}i\xi h(\xi)\,d\xi`** | -0.73575888 | 断る: どの文字で積むかが決まりません（ξ, d があります）。積分の変数を dd のように書いてください | × |
| 定義 | `h(\xi)=\sqrt\pi e^{-\frac{\xi^2}{4}}`、**`\frac{1}{2\pi}\int_{-\infty}^{\infty}e^{i\xi}i\xi h(\xi)\,d\xi=-\frac2e`** | 真 | 断る: どの文字で積むかが決まりません（ξ, d があります）。積分の変数を dd のように書いてください | × |
| 定義 | `h(\xi)=\sqrt\pi e^{-\frac{\xi^2}{4}}`、**`\frac{1}{2\pi}\int_{-\infty}^{\infty}e^{i\xi}i\xi h(\xi)\,d\xi=\frac2e`** | 偽 | 断る: どの文字で積むかが決まりません（ξ, d があります）。積分の変数を dd のように書いてください | × |
| 定義 | `h(\xi)=\sqrt\pi e^{-\frac{\xi^2}{4}}`、**`\frac{1}{2\pi}\int_{-\infty}^{\infty}e^{i\xi}(-\xi^2)h(\xi)\,d\xi=\frac2e`** | 真 | 断る: どの文字で積むかが決まりません（ξ, d があります）。積分の変数を dd のように書いてください | × |
| 定義 | `h(\xi)=\sqrt\pi e^{-\frac{\xi^2}{4}}`、**`\frac{1}{2\pi}\int_{-\infty}^{\infty}e^{i\xi}(-\xi^2)h(\xi)\,d\xi=-\frac2e`** | 偽 | 断る: どの文字で積むかが決まりません（ξ, d があります）。積分の変数を dd のように書いてください | × |
| 定義 | `h(\xi)=\sqrt\pi e^{-\frac{\xi^2}{4}}`、**`\frac{1}{2\pi}\int_{-\infty}^{\infty}e^{ix\xi}i\xi h(\xi)\,d\xi=-2xe^{-x^2}`** | 真 | 断る: どの文字で積むかが決まりません（x, ξ, d があります）。積分の変数を dd のように書いてください | × |
| 定義 | `h(\xi)=\sqrt\pi e^{-\frac{\xi^2}{4}}`、**`\frac{1}{2\pi}\int_{-\infty}^{\infty}e^{ix\xi}i\xi h(\xi)\,d\xi=2xe^{-x^2}`** | 偽 | 断る: どの文字で積むかが決まりません（x, ξ, d があります）。積分の変数を dd のように書いてください | × |
| 定義 | `h(\xi)=\sqrt\pi e^{-\frac{\xi^2}{4}}`、**`\forall x\in\mathbb R,\ \frac{1}{2\pi}\int_{-\infty}^{\infty}e^{ix\xi}i\xi h(\xi)\,d\xi=-2xe^{-x^2}`** | 真 | 断る: どの文字で積むかが決まりません（x, ξ, d があります）。積分の変数を dd のように書いてください | × |
| 定義 | `h(\xi)=\sqrt\pi e^{-\frac{\xi^2}{4}}`、**`\forall x\in\mathbb R,\ \frac{1}{2\pi}\int_{-\infty}^{\infty}e^{ix\xi}i\xi h(\xi)\,d\xi=2xe^{-x^2}`** | 偽 | 断る: どの文字で積むかが決まりません（x, ξ, d があります）。積分の変数を dd のように書いてください | × |
| 定義 | `h(k)=\sqrt\pi e^{-\frac{k^2}{4}}`、`T(x)=\frac{1}{2\pi}\int_{-\infty}^{\infty}e^{ixk}ik\,h(k)\,dk`、**`T(1)`** | -0.73575888 | -0.7357588823428846 | ○ |
| 定義 | `h(k)=\sqrt\pi e^{-\frac{k^2}{4}}`、`T(x)=\frac{1}{2\pi}\int_{-\infty}^{\infty}e^{ixk}ik\,h(k)\,dk`、`u(x)=e^{-x^2}`、**`T(1)=u'(1)`** | 真 | 成り立つ（真） | ○ |
| 定義 | `h(k)=\sqrt\pi e^{-\frac{k^2}{4}}`、`T(x)=\frac{1}{2\pi}\int_{-\infty}^{\infty}e^{ixk}ik\,h(k)\,dk`、`u(x)=e^{-x^2}`、**`T(1)=u(1)`** | 偽 | 成り立たない（偽）（左 −0.7357…、右 0.3678…） | ○ |
| 定義 | `h(k)=\sqrt\pi e^{-\frac{k^2}{4}}`、`T(x)=\frac{1}{2\pi}\int_{-\infty}^{\infty}e^{ixk}ik\,h(k)\,dk`、`u(x)=e^{-x^2}`、**`T(x)=u'(x)`** | 真 | 陰関数 | △ |
| 定義 | `h(k)=\sqrt\pi e^{-\frac{k^2}{4}}`、`T(x)=\frac{1}{2\pi}\int_{-\infty}^{\infty}e^{ixk}ik\,h(k)\,dk`、`u(x)=e^{-x^2}`、**`T(x)=-u'(x)`** | 偽 | 陰関数 | △ |
| 定義 | `h(k)=\sqrt\pi e^{-\frac{k^2}{4}}`、**`\frac{1}{2\pi}\int_{-\infty}^{\infty}e^{ik}ik\,h(k)\,dk`** | -0.73575888 | -0.7357588823428846 | ○ |
| 定義 | `h(k)=\sqrt\pi e^{-\frac{k^2}{4}}`、**`\frac{1}{2\pi}\int_{-\infty}^{\infty}e^{ik}(-k^2)h(k)\,dk`** | 0.73575888 | 0.7357588823428847 | ○ |
| 定義 | `h(k)=\sqrt\pi e^{-\frac{k^2}{4}}`、**`\frac{1}{2\pi}\int_{-\infty}^{\infty}e^{ik}ik\,h(k)\,dk=-\frac2e`** | 真 | 成り立つ（真） | ○ |
| 定義 | `h(k)=\sqrt\pi e^{-\frac{k^2}{4}}`、**`\frac{1}{2\pi}\int_{-\infty}^{\infty}e^{ik}ik\,h(k)\,dk=\frac2e`** | 偽 | 成り立たない（偽）（左 −0.7357…、右 0.7357…） | ○ |
| 定義 | `h(k)=\sqrt\pi e^{-\frac{k^2}{4}}`、**`\frac{1}{2\pi}\int_{-\infty}^{\infty}e^{ik}(-k^2)h(k)\,dk=\frac2e`** | 真 | 成り立つ（真） | ○ |
| 定義 | `h(k)=\sqrt\pi e^{-\frac{k^2}{4}}`、**`\frac{1}{2\pi}\int_{-\infty}^{\infty}e^{ik}(-k^2)h(k)\,dk=-\frac2e`** | 偽 | 成り立たない（偽）（左 0.7357…、右 −0.7357…） | ○ |
| 定義 | `h(k)=\sqrt\pi e^{-\frac{k^2}{4}}`、**`\forall x\in\mathbb R,\ \frac{1}{2\pi}\int_{-\infty}^{\infty}e^{ixk}ik\,h(k)\,dk=-2xe^{-x^2}`** | 真 | 成り立つ（真） | ○ |
| 定義 | `h(k)=\sqrt\pi e^{-\frac{k^2}{4}}`、**`\forall x\in\mathbb R,\ \frac{1}{2\pi}\int_{-\infty}^{\infty}e^{ixk}ik\,h(k)\,dk=2xe^{-x^2}`** | 偽 | 成り立たない（偽）。反例: x = 1 | ○ |
| 定義 | `F(k)=\int_{-\infty}^{\infty}e^{-ikx}e^{-x^2}\,dx`、**`\frac{1}{2\pi}\int_{-\infty}^{\infty}e^{ik}ik\,F(k)\,dk`** | -0.73575888 | 20 秒で打ち切り | △ |
| 定義 | **`\int_{-\infty}^{\infty}e^{-\frac{\xi^2}{4}}\,d\xi`** | 3.5449077 | 断る: どの文字で積むかが決まりません（ξ, d があります）。積分の変数を dd のように書いてください | × |
| 定義 | **`\int_{-\infty}^{\infty}e^{-\frac{\xi^2}{4}}\,\mathrm d\xi`** | 3.5449077 | 断る: どの文字で積むかが決まりません（ξ, d があります）。積分の変数を dd のように書いてください | × |
| 定義 | **`\int_{-\infty}^{\infty}e^{-\frac{\xi^2}{4}}d\xi`** | 3.5449077 | 断る: どの文字で積むかが決まりません（ξ, d があります）。積分の変数を dd のように書いてください | × |
| 定義 | **`\int_{-\infty}^{\infty}e^{-\frac{\omega^2}{4}}\,d\omega`** | 3.5449077 | 断る: どの文字で積むかが決まりません（ω, d があります）。積分の変数を dd のように書いてください | × |
| 定義 | **`\int_{-\infty}^{\infty}e^{-\frac{\theta^2}{4}}\,d\theta`** | 3.5449077 | 3.544907701811032 | ○ |
| 定義 | **`\int_{-\infty}^{\infty}e^{-\frac{\eta^2}{4}}\,d\eta`** | 3.5449077 | 断る: どの文字で積むかが決まりません（η, d があります）。積分の変数を dd のように書いてください | × |
| 定義 | **`\int_{-\infty}^{\infty}e^{-\frac{\zeta^2}{4}}\,d\zeta`** | 3.5449077 | 断る: どの文字で積むかが決まりません（ζ, d があります）。積分の変数を dd のように書いてください | × |
| 定義 | `F(k)=\int_{-\infty}^{\infty}e^{-ikx}e^{-x^2}\,dx`、**`\frac{1}{2\pi}\int_{-\infty}^{\infty}e^{ik}F(k)\,dk`** | 0.36787944 | 20 秒で打ち切り | △ |
| 定義 | `F(k)=\int_{-\infty}^{\infty}e^{-ikx}e^{-x^2}\,dx`、**`\frac{1}{2\pi}\int_{-\infty}^{\infty}\|k\|F(k)\,dk`** | 1.12837917 | 20 秒で打ち切り | △ |
| 定義 | `F(k)=\int_{-\infty}^{\infty}e^{-ikx}e^{-x^2}\,dx`、**`\frac{1}{2\pi}\int_{-10}^{10}e^{ik}ik\,F(k)\,dk`** | -0.73575888 | -0.7921807799354309 | ‼ |
| 定義 | `F(k)=\int_{-\infty}^{\infty}e^{-ikx}e^{-x^2}\,dx`、**`F(1)`** | 1.38038845 | 1.380388447043143 | ○ |
| 定義 | `F(k)=\int_{-\infty}^{\infty}e^{-ikx}e^{-x^2}\,dx`、**`F(4)`** | 0.03246362 | 0.03246362468013167 | ○ |
| 定義 | `F(k)=\int_{-\infty}^{\infty}e^{-ikx}e^{-x^2}\,dx`、**`F(8)`** | 2e-7 | 1.9946340381141497e-7 | ○ |
| 定義 | `F(k)=\int_{-\infty}^{\infty}e^{-ikx}e^{-x^2}\,dx`、**`F(10)`** | 0 | 2.4615744702296283e-11 | ○ |
| 定義 | `F(k)=\int_{-\infty}^{\infty}e^{-ikx}e^{-x^2}\,dx`、**`\int_{-10}^{10}F(k)\,dk`** | 6.28318531 | 6.193482921433345 | ‼ |
| 定義 | `F(k)=\int_{-\infty}^{\infty}e^{-ikx}e^{-x^2}\,dx`、**`\int_{-10}^{10}e^{ik}F(k)\,dk`** | 2.3114547 | 2.4370742065170736 | ‼ |
| 定義 | `F(k)=\int_{-\infty}^{\infty}e^{-ikx}e^{-x^2}\,dx`、**`\int_{-10}^{10}\cos(k)F(k)\,dk`** | 2.3114547 | 2.437074206517074 | ‼ |
| 定義 | `F(k)=\int_{-\infty}^{\infty}e^{-ikx}e^{-x^2}\,dx`、**`\int_{-10}^{10}-k\sin(k)F(k)\,dk`** | -4.6229094 | -4.977418637120365 | ‼ |
| 定義 | `F(k)=\int_{-\infty}^{\infty}e^{-ikx}e^{-x^2}\,dx`、**`\int_{-10}^{10}ike^{ik}F(k)\,dk`** | -4.6229094 | -4.977418637120365 | ‼ |
| 定義 | `F(k)=\int_{-\infty}^{\infty}e^{-ikx}e^{-x^2}\,dx`、**`\int_{-8}^{8}ike^{ik}F(k)\,dk`** | -4.6229094 | -5.138903566825902 | ‼ |
| 定義 | `F(k)=\int_{-\infty}^{\infty}e^{-ikx}e^{-x^2}\,dx`、**`\int_{-1}^{1}\|k\|F(k)\,dk`** | 1.56826162 | 1.5683444609725696 | ‼ |
| 定義 | `h(k)=\sqrt\pi e^{-\frac{k^2}{4}}`、**`\int_{-10}^{10}ike^{ik}h(k)\,dk`** | -4.6229094 | -4.6229093992309345 | ○ |
| 定義 | `h(k)=\sqrt\pi e^{-\frac{k^2}{4}}`、**`\frac{1}{2\pi}\int_{-10}^{10}e^{ik}ik\,h(k)\,dk`** | -0.73575888 | -0.7357588823535874 | ○ |
| 定義 | `F(k)=\int_{-\infty}^{\infty}e^{-x^2}\cos(kx)\,dx`、**`\int_{-10}^{10}F(k)\,dk`** | 6.28318531 | 6.193482921433345 | ‼ |
| 定義 | `G(k)=\int_0^\infty e^{-x}\cos(kx)\,dx`、**`\int_{-3}^{3}G(k)\,dk`** | 2.49809154 | 2.5031404017142185 | ‼ |
| 定義 | `G(k)=\int_0^\infty e^{-x}\cos(kx)\,dx`、**`\int_{0}^{3}G(k)\,dk`** | 1.24904577 | 1.2515702008571095 | ‼ |
| 定義 | `G(k)=\int_0^{10}e^{-x}\cos(kx)\,dx`、**`\int_{0}^{3}G(k)\,dk`** | 1.24904605 | 1.2490362578483558 | ‼ |
| 定義 | `G(k)=\int_0^\infty e^{-kx}\,dx`、**`\int_{1}^{2}G(k)\,dk`** | 0.69314718 | 0.6931484947746301 | ○ |
| 定義 | `G(k)=\int_{-\infty}^{\infty}e^{-kx^2}\,dx`、**`\int_{1}^{2}G(k)\,dk`** | 1.46834885 | 1.4683629925531525 | ‼ |
| 定義 | **`\int_{-10}^{10}\int_{-\infty}^{\infty}e^{-x^2}\cos(kx)\,dx\,dk`** | 6.28318531 | 6.283185307169926 | ○ |
| 定義 | **`\int_{-10}^{10}\int_{-\infty}^{\infty}e^{-x^2}\cos(kx)\,dx\,dk=2\pi`** | 真 | 真か偽か、数値では決められません（左右の差は 10⁻⁹ より小さい。等しいかは確かめていません） | △ |
| 定義 | **`\int_{-10}^{10}\int_{-\infty}^{\infty}e^{-x^2}\cos(kx)\,dx\,dk=6`** | 偽 | 成り立たない（偽）（左 6.283…、右 6） | ○ |
| 定義 | `F(k)=\int_{-\infty}^{\infty}e^{-ikx}e^{-x^2}\,dx`、**`\int_{-5}^{5}F(k)\,dk`** | 6.28062835 | 6.290705876379231 | ‼ |
| 定義 | `F(k)=\int_{-\infty}^{\infty}e^{-ikx}e^{-x^2}\,dx`、**`\int_{-10}^{10}F(k)\,dk=6`** | 偽 | 成り立たない（偽）（左 6.193…、右 6） | ○ |
| 定義 | `F(k)=\int_{-\infty}^{\infty}e^{-ikx}e^{-x^2}\,dx`、**`\int_{-10}^{10}F(k)\,dk=6.193482921433345`** | 偽 | 真か偽か、数値では決められません（左右の差は 10⁻⁹ より小さい。等しいかは確かめていません） | △ |

### E2 |D| の記号

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 記号 | `u(x)=e^{-x^2}`、**`(\|D\|u)(0)`** | 1.12837917 | 断る: 変数 'D' はここでは使えません（使える変数: x, y） | × |
| 記号 | `u(x)=e^{-x^2}`、**`\|D\|u(0)`** | 1.12837917 | 断る: 変数 'D' はここでは使えません（使える変数: x, y） | × |
| 記号 | **`\|D\|\cos(3x)=3\cos(3x)`** | 真 | 断る: 変数 'D' はここでは使えません（使える変数: x, y, z） | × |
| 記号 | **`\|D\|\cos(3x)=9\cos(3x)`** | 偽 | 断る: 変数 'D' はここでは使えません（使える変数: x, y, z） | × |
| 記号 | **`(-\Delta)^{1/2}\cos(3x)=3\cos(3x)`** | 真 | 断る: Δ を決める行がありません（Δ=[0, 0.5, 1] のような行を足してください） | × |
| 記号 | **`(-\Delta)^{1/2}\cos(3x)=9\cos(3x)`** | 偽 | 断る: Δ を決める行がありません（Δ=[0, 0.5, 1] のような行を足してください） | × |
| 記号 | `u(x)=e^{-x^2}`、**`(-\Delta)^{\frac12}u(0)=\frac{2}{\sqrt\pi}`** | 真 | 断る: Δ を決める行がありません（Δ=[0, 0.5, 1] のような行を足してください） | × |
| 記号 | `u(x)=e^{-x^2}`、**`\left((-\Delta)^{\frac12}u\right)(0)`** | 1.12837917 | 断る: Δ を決める行がありません（Δ=[0, 0.5, 1] のような行を足してください） | × |
| 記号 | **`\sqrt{-\Delta}\cos(3x)=3\cos(3x)`** | 真 | 断る: Δ を決める行がありません（Δ=[0, 0.5, 1] のような行を足してください） | × |
| 記号 | `u(x)=e^{-x^2}`、**`\|D\|(\|D\|u)=-u''`** | 真 | 断る: u は関数です。u(x) のように引数を書いてください | × |
| 記号 | `u(x)=e^{-x^2}`、**`\|D\|(\|D\|u)=u''`** | 偽 | 断る: u は関数です。u(x) のように引数を書いてください | × |

### E3 |D| の定義

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 定義 | **`\frac{1}{2\pi}\int_{-\infty}^{\infty}\|\xi\|\sqrt\pi e^{-\frac{\xi^2}{4}}\,d\xi`** | 1.12837917 | 断る: どの文字で積むかが決まりません（ξ, d があります）。積分の変数を dd のように書いてください | × |
| 定義 | **`\frac{1}{2\pi}\int_{-\infty}^{\infty}\|\xi\|\sqrt\pi e^{-\frac{\xi^2}{4}}\,d\xi=\frac{2}{\sqrt\pi}`** | 真 | 断る: どの文字で積むかが決まりません（ξ, d があります）。積分の変数を dd のように書いてください | × |
| 定義 | **`\frac{1}{2\pi}\int_{-\infty}^{\infty}\|\xi\|\sqrt\pi e^{-\frac{\xi^2}{4}}\,d\xi=\frac{1}{\sqrt\pi}`** | 偽 | 断る: どの文字で積むかが決まりません（ξ, d があります）。積分の変数を dd のように書いてください | × |
| 定義 | **`\frac1\pi\int_{-\infty}^{\infty}\frac{1-e^{-y^2}}{y^2}\,dy`** | 1.12837917 | 1.1283791670955525 | ○ |
| 定義 | **`\frac1\pi\int_{-\infty}^{\infty}\frac{1-e^{-y^2}}{y^2}\,dy=\frac{2}{\sqrt\pi}`** | 真 | 真か偽か、数値では決められません（左右の差は 10⁻⁹ より小さい。等しいかは確かめていません） | △ |
| 定義 | **`\frac1\pi\int_{-\infty}^{\infty}\frac{1-e^{-y^2}}{y^2}\,dy=\frac{1}{\sqrt\pi}`** | 偽 | 成り立たない（偽）（左 1.128…、右 0.5641…） | ○ |
| 定義 | **`\frac1\pi\operatorname{p.v.}\int_{-\infty}^{\infty}\frac{1-e^{-y^2}}{y^2}\,dy=\frac{2}{\sqrt\pi}`** | 真 | 真か偽か、数値では決められません（左右の差は 10⁻⁹ より小さい。等しいかは確かめていません） | △ |
| 定義 | `u(x)=e^{-x^2}`、**`\frac1\pi\operatorname{p.v.}\int_{-\infty}^{\infty}\frac{u(0)-u(y)}{(0-y)^2}\,dy`** | 1.12837917 | 1.1283791670955525 | ○ |
| 定義 | `u(x)=e^{-x^2}`、**`\frac1\pi\int_0^\infty\frac{2u(0)-u(s)-u(-s)}{s^2}\,ds`** | 1.12837917 | 1.1283791671041152 | ○ |
| 定義 | **`\frac2\pi\int_0^\infty\frac{1-\cos(3s)}{s^2}\,ds`** | 3 | 2.9999999999807976 | ○ |
| 定義 | **`\frac2\pi\int_0^\infty\frac{1-\cos(3s)}{s^2}\,ds=3`** | 真 | 真か偽か、数値では決められません（左右の差は 10⁻⁹ より小さい。等しいかは確かめていません） | △ |
| 定義 | **`\frac2\pi\int_0^\infty\frac{1-\cos(3s)}{s^2}\,ds=9`** | 偽 | 成り立たない（偽）（左 2.999…、右 9） | ○ |
| 定義 | **`\frac1\pi\int_{-\infty}^\infty\frac{1-\cos y}{y^2}\,dy=1`** | 真 | 真か偽か、数値では決められません（左右の差は 10⁻⁹ より小さい。等しいかは確かめていません） | △ |
| 定義 | `A(x)=\frac{1}{2\pi}\int_{-\infty}^{\infty}e^{ixk}\|k\|\sqrt\pi e^{-\frac{k^2}{4}}\,dk`、**`A(0)`** | 1.12837917 | 1.1283791670955126 | ○ |
| 定義 | `B(x)=\frac1\pi\int_0^\infty\frac{2e^{-x^2}-e^{-(x+s)^2}-e^{-(x-s)^2}}{s^2}\,ds`、**`B(0)`** | 1.12837917 | z = f(x, y)（変数の端の積分は近似です。誤差の見積もりが大きい点（振動が速い所など）は、値を出さずに描きません）（x = 0 では 0/0 の形になるので、B(0) という数はありません） | ‼ |
| 定義 | `A(x)=\frac{1}{2\pi}\int_{-\infty}^{\infty}e^{ixk}\|k\|\sqrt\pi e^{-\frac{k^2}{4}}\,dk`、`B(x)=\frac1\pi\int_0^\infty\frac{2e^{-x^2}-e^{-(x+s)^2}-e^{-(x-s)^2}}{s^2}\,ds`、**`A(1)=B(1)`** | 真 | 断る: 右の値が実数になりません（極限が無い・定義されない所など） | × |
| 定義 | `A(x)=\frac{1}{2\pi}\int_{-\infty}^{\infty}e^{ixk}\|k\|\sqrt\pi e^{-\frac{k^2}{4}}\,dk`、`B(x)=\frac1\pi\int_0^\infty\frac{2e^{-x^2}-e^{-(x+s)^2}-e^{-(x-s)^2}}{s^2}\,ds`、**`A(1)=B(1)+1`** | 偽 | 断る: 右の値が実数になりません（極限が無い・定義されない所など） | × |
| 定義 | `A(x)=\frac{1}{2\pi}\int_{-\infty}^{\infty}e^{ixk}\|k\|\sqrt\pi e^{-\frac{k^2}{4}}\,dk`、**`A(1)`** | -0.08593624 | -0.08593624458727492 | ○ |
| 定義 | `B(x)=\frac1\pi\int_0^\infty\frac{2e^{-x^2}-e^{-(x+s)^2}-e^{-(x-s)^2}}{s^2}\,ds`、**`B(1)`** | -0.08593624 | z = f(x, y)（変数の端の積分は近似です。誤差の見積もりが大きい点（振動が速い所など）は、値を出さずに描きません）（x = 1 では 0/0 の形になるので、B(1) という数はありません） | ‼ |
| 定義 | **`\frac{1}{2\pi}\int_{-\infty}^{\infty}\|\xi\|\cdot\|\xi\|\sqrt\pi e^{-\frac{\xi^2}{4}}\,d\xi`** | 2 | 断る: どの文字で積むかが決まりません（ξ, d があります）。積分の変数を dd のように書いてください | × |
| 定義 | **`\frac{1}{2\pi}\int_{-\infty}^{\infty}\|\xi\|^2\sqrt\pi e^{-\frac{\xi^2}{4}}\,d\xi=2`** | 真 | 断る: どの文字で積むかが決まりません（ξ, d があります）。積分の変数を dd のように書いてください | × |
| 定義 | **`\frac{1}{2\pi}\int_{-\infty}^{\infty}\|\xi\|^2\sqrt\pi e^{-\frac{\xi^2}{4}}\,d\xi=-2`** | 偽 | 断る: どの文字で積むかが決まりません（ξ, d があります）。積分の変数を dd のように書いてください | × |
| 定義 | **`\frac{1}{2\pi}\int_{-\infty}^{\infty}\|k\|\sqrt\pi e^{-\frac{k^2}{4}}\,dk`** | 1.12837917 | 1.1283791670955128 | ○ |
| 定義 | **`\frac{1}{2\pi}\int_{-\infty}^{\infty}\|k\|\sqrt\pi e^{-\frac{k^2}{4}}\,dk=\frac{2}{\sqrt\pi}`** | 真 | 成り立つ（真） | ○ |
| 定義 | **`\frac{1}{2\pi}\int_{-\infty}^{\infty}\|k\|\sqrt\pi e^{-\frac{k^2}{4}}\,dk=\frac{1}{\sqrt\pi}`** | 偽 | 成り立たない（偽）（左 1.128…、右 0.5641…） | ○ |
| 定義 | **`\frac{1}{2\pi}\int_{-\infty}^{\infty}\|k\|^2\sqrt\pi e^{-\frac{k^2}{4}}\,dk=2`** | 真 | 成り立つ（真） | ○ |
| 定義 | **`\frac{1}{2\pi}\int_{-\infty}^{\infty}\|k\|^2\sqrt\pi e^{-\frac{k^2}{4}}\,dk=-2`** | 偽 | 成り立たない（偽）（左 2、右 −2） | ○ |
| 定義 | `B(x)=\int_0^\infty\frac{2e^{-x^2}-e^{-(x+s)^2}-e^{-(x-s)^2}}{s^2}\,ds`、**`B(0)`** | 3.5449077 | z = f(x, y)（変数の端の積分は近似です。誤差の見積もりが大きい点（振動が速い所など）は、値を出さずに描きません）（x = 0 では 0/0 の形になるので、B(0) という数はありません） | ‼ |
| 定義 | `B(x)=\int_0^\infty\frac{2e^{-x^2}-e^{-(x+s)^2}-e^{-(x-s)^2}}{s^2}\,ds`、**`B(1)`** | -0.26997667 | z = f(x, y)（変数の端の積分は近似です。誤差の見積もりが大きい点（振動が速い所など）は、値を出さずに描きません）（x = 1 では 0/0 の形になるので、B(1) という数はありません） | ‼ |
| 定義 | **`\int_0^\infty\frac{2e^{-1}-e^{-(1+s)^2}-e^{-(1-s)^2}}{s^2}\,ds`** | -0.26997667 | -0.2699766746861661 | ○ |
| 定義 | `K(x)=\int_0^1\frac{1-\cos(xs)}{s^2}\,ds`、**`K(1)`** | 0.48638537 | 0.4863853749505055 | ○ |
| 定義 | `K(x)=\int_0^1\frac{\sin(xs)}{s}\,ds`、**`K(1)`** | 0.94608307 | 0.9460830703671831 | ○ |
| 定義 | `B(x)=\int_0^\infty\frac{2e^{-x^2}-e^{-(x+s)^2}-e^{-(x-s)^2}}{s^2}\,ds`、**`B(0)=2\sqrt\pi`** | 真 | 断る: 左の値が実数になりません（極限が無い・定義されない所など）。x = 0 では 0/0 の形になるので、B(0) という数はありません | ‼ |
| 定義 | `B(x)=\int_0^\infty\frac{2e^{-x^2}-e^{-(x+s)^2}-e^{-(x-s)^2}}{s^2}\,ds`、**`B(0)=1`** | 偽 | 断る: 左の値が実数になりません（極限が無い・定義されない所など）。x = 0 では 0/0 の形になるので、B(0) という数はありません | ‼ |
| 定義 | `B(x)=\int_0^\infty\frac{1-e^{-x^2s^2}}{s^2}\,ds`、**`B(1)`** | 1.77245385 | 1.7724538517097614 | ○ |
| 定義 | `B(x)=\int_0^\infty\frac{1-e^{-x^2s^2}}{s^2}\,ds`、**`B(2)`** | 3.5449077 | 3.5449077015828285 | ○ |
| 定義 | `B(x)=\int_0^\infty\frac{1-\cos(xs)}{s^2}\,ds`、**`B(3)`** | 4.71238898 | z = f(x, y)（変数の端の積分は近似です。誤差の見積もりが大きい点（振動が速い所など）は、値を出さずに描きません） | △ |
| 定義 | `B(x)=\int_0^\infty\frac{1-\cos(xs)}{s^2}\,ds`、**`B(3)=\frac{3\pi}{2}`** | 真 | 断る: 左の値が実数になりません（極限が無い・定義されない所など） | × |
| 定義 | `B(x)=\int_0^\infty\frac{1-\cos(xs)}{s^2}\,ds`、**`B(3)=\frac{9\pi}{2}`** | 偽 | 断る: 左の値が実数になりません（極限が無い・定義されない所など） | × |
| 定義 | `K(x)=\int_0^\infty\frac{\sin(xs)}{s}\,ds`、**`K(1)`** | 1.57079633 | z = f(x, y)（変数の端の積分は近似です。誤差の見積もりが大きい点（振動が速い所など）は、値を出さずに描きません） | △ |
| 定義 | `B(x)=\int_0^1\frac{x-x\cos s}{s^2}\,ds`、**`B(1)`** | 0.48638537 | 0.4863853749505055 | ○ |
| 定義 | `G(x)=\int_0^\infty\frac{1-e^{-s^2}}{s^2}\,ds+x`、**`G(0)`** | 1.77245385 | 1.7724538508579661 | ○ |
| 定義 | `H(x)=\int_0^\infty\frac{2e^{-x^2}-e^{-(x+s)^2}-e^{-(x-s)^2}}{s^2}\,ds`、**`H(0)`** | 3.5449077 | z = f(x, y)（変数の端の積分は近似です。誤差の見積もりが大きい点（振動が速い所など）は、値を出さずに描きません）（x = 0 では 0/0 の形になるので、H(0) という数はありません） | ‼ |
| 定義 | `u(x)=e^{-x^2}`、`A(x)=\int_0^\infty\frac{2u(x)-u(x+s)-u(x-s)}{s^2}\,ds`、**`A(0)`** | 3.5449077 | z = f(x, y)（変数の端の積分は近似です。誤差の見積もりが大きい点（振動が速い所など）は、値を出さずに描きません）（x = 0 では 0/0 の形になるので、A(0) という数はありません） | ‼ |
| 定義 | `E(x)=\int_0^1\frac{2e^{-x^2}-e^{-(x+s)^2}-e^{-(x-s)^2}}{s^2}\,ds`、**`E(0)`** | 1.72305541 | z = f(x, y)（変数の端の積分は近似です。誤差の見積もりが大きい点（振動が速い所など）は、値を出さずに描きません）（x = 0 では 0/0 の形になるので、E(0) という数はありません） | ‼ |

### E4 (1−Δ)⁻¹

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 記号 | **`(1-\Delta)^{-1}\cos(2x)=\frac{\cos(2x)}{5}`** | 真 | 断る: Δ を決める行がありません（Δ=[0, 0.5, 1] のような行を足してください） | × |
| 記号 | **`(1-\Delta)^{-1}\cos(2x)=5\cos(2x)`** | 偽 | 断る: Δ を決める行がありません（Δ=[0, 0.5, 1] のような行を足してください） | × |
| 記号 | `u(x)=e^{-x^2}`、**`\left((1-\Delta)^{-1}u\right)(0)`** | 0.54564136 | 断る: Δ を決める行がありません（Δ=[0, 0.5, 1] のような行を足してください） | × |
| 定義 | **`\frac12\int_{-\infty}^{\infty}e^{-\|y\|}\cos(2y)\,dy=\frac15`** | 真 | 成り立つ（真） | ○ |
| 定義 | **`\frac12\int_{-\infty}^{\infty}e^{-\|y\|}\cos(2y)\,dy=5`** | 偽 | 成り立たない（偽）（左 0.2000…、右 5） | ○ |
| 定義 | **`\frac12\int_{-\infty}^{\infty}e^{-\|y\|}e^{-y^2}\,dy`** | 0.54564136 | 0.545641360765047 | ○ |
| 定義 | **`\frac{1}{2\pi}\int_{-\infty}^{\infty}\frac{\sqrt\pi e^{-\frac{k^2}{4}}}{1+k^2}\,dk`** | 0.54564136 | 0.5456413607650471 | ○ |
| 定義 | **`\frac12\int_{-\infty}^{\infty}e^{-\|y\|}e^{-y^2}\,dy=\frac{1}{2\pi}\int_{-\infty}^{\infty}\frac{\sqrt\pi e^{-\frac{k^2}{4}}}{1+k^2}\,dk`** | 真 | 真か偽か、数値では決められません（左右の差は 10⁻⁹ より小さい。等しいかは確かめていません） | △ |
| 定義 | **`\frac12\int_{-\infty}^{\infty}e^{-\|y\|}e^{-y^2}\,dy=\frac{1}{\pi}\int_{-\infty}^{\infty}\frac{\sqrt\pi e^{-\frac{k^2}{4}}}{1+k^2}\,dk`** | 偽 | 成り立たない（偽）（左 0.5456…、右 1.091…） | ○ |
| 定義 | **`\frac{1}{2\pi}\int_{-\infty}^{\infty}\frac{e^{ix\xi}}{1+\xi^2}\,d\xi=\frac12e^{-\|x\|}`** | 真 | 断る: どの文字で積むかが決まりません（x, ξ, d があります）。積分の変数を dd のように書いてください | × |
| 定義 | **`\frac{1}{2\pi}\int_{-\infty}^{\infty}\frac{e^{ix\xi}}{1+\xi^2}\,d\xi=e^{-\|x\|}`** | 偽 | 断る: どの文字で積むかが決まりません（x, ξ, d があります）。積分の変数を dd のように書いてください | × |
| 定義 | `w(x)=\frac{\cos(2x)}{5}`、**`\forall x\in\mathbb R,\ w(x)-w''(x)=\cos(2x)`** | 真 | 成り立つ（真） | ○ |
| 定義 | `w(x)=\frac{\cos(2x)}{5}`、**`\forall x\in\mathbb R,\ w(x)+w''(x)=\cos(2x)`** | 偽 | 成り立たない（偽）。反例: x = 0 | ○ |
| 定義 | **`\forall x\in\mathbb R,\ \frac{1}{2\pi}\int_{-\infty}^{\infty}\frac{e^{ixk}}{1+k^2}\,dk=\frac12e^{-\|x\|}`** | 真 | 成り立つ（真） | ○ |
| 定義 | **`\forall x\in\mathbb R,\ \frac{1}{2\pi}\int_{-\infty}^{\infty}\frac{e^{ixk}}{1+k^2}\,dk=e^{-\|x\|}`** | 偽 | 成り立たない（偽）。反例: x = 0 | ○ |
| 定義 | **`\frac{1}{2\pi}\int_{-\infty}^{\infty}\frac{\cos(2k)}{1+k^2}\,dk=\frac12e^{-2}`** | 真 | 成り立つ（真） | ○ |
| 定義 | **`\frac{1}{2\pi}\int_{-\infty}^{\infty}\frac{\cos(2k)}{1+k^2}\,dk=e^{-2}`** | 偽 | 成り立たない（偽）（左 0.06766…、右 0.1353…） | ○ |
| 記号 | **`(I-\Delta)^{-1}\cos(2x)=\frac{\cos(2x)}{5}`** | 真 | 断る: Δ を決める行がありません（Δ=[0, 0.5, 1] のような行を足してください） | × |
| 記号 | **`(1-D^2)^{-1}\cos(2x)=\frac{\cos(2x)}{5}`** | 真 | 断る: 変数 'D' はここでは使えません（使える変数: x, y, z） | × |

### E5 半分の微分

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 記号 | **`D_{-\infty}^{1/2}\sin x=\sin\left(x+\frac\pi4\right)`** | 真 | 成り立つ（真）。両辺が決まるどの x でも（両辺を別々に計算した式が同じ） | ◎ |
| 記号 | **`D_{-\infty}^{1/2}\sin x=\sin\left(x+\frac\pi2\right)`** | 偽 | 陰関数 | △ |
| 記号 | `f(x)=\sin x`、**`D_{-\infty}^{1/2}f(1)`** | 0.97706126 | 0.9770612638994757 | ◎ |
| 記号 | `f(x)=\sin x`、**`D_{-\infty}^{1/2}f(0)=\frac{\sqrt2}{2}`** | 真 | 成り立つ（真）。両辺が決まるどの x でも（両辺を別々に計算した式が同じ） | ◎ |
| 記号 | `f(x)=\sin x`、**`D_{-\infty}^{1/2}f(0)=1`** | 偽 | 成り立たない（偽）（左 0.7071…、右 1） | ◎ |
| 記号 | **`D^{1/2}\sin x=\sin\left(x+\frac\pi4\right)`** | 偽 | 陰関数（分数階の積分を求積の和で近似（誤差の見積もり 10⁻¹⁰ より小さい）） | △ |
| 定義 | **`\frac{1}{\sqrt\pi}\int_0^\infty\frac{\cos s}{\sqrt s}\,ds`** | 0.70710678 | 0.7071067811865474 | ◎ |
| 定義 | **`\frac{1}{\sqrt\pi}\int_0^\infty\frac{\cos s}{\sqrt s}\,ds=\frac{1}{\sqrt2}`** | 真 | 真か偽か、数値では決められません（左右の差は 10⁻⁹ より小さい。等しいかは確かめていません） | △ |
| 定義 | **`\frac{1}{\sqrt\pi}\int_0^\infty\frac{\cos s}{\sqrt s}\,ds=1`** | 偽 | 成り立たない（偽）（左 0.7071…、右 1） | ◎ |
| 定義 | **`\operatorname{Im}\left(i^{\frac12}e^{ix}\right)=\sin\left(x+\frac\pi4\right)`** | 真 | 陰関数 | △ |
| 定義 | **`\forall x\in\mathbb R,\ \operatorname{Im}\left(e^{\frac{i\pi}{4}}e^{ix}\right)=\sin\left(x+\frac\pi4\right)`** | 真 | 成り立つ（真） | ◎ |
| 定義 | **`\forall x\in\mathbb R,\ \operatorname{Im}\left(e^{\frac{i\pi}{4}}e^{ix}\right)=\sin\left(x-\frac\pi4\right)`** | 偽 | 成り立たない（偽）。反例: x = 0 | ◎ |
| 記号 | `f(x)=\sin x`、**`\forall x\in\mathbb R,\ D_{-\infty}^{1/2}f(x)=\sin\left(x+\frac\pi4\right)`** | 真 | 成り立つ（真） | ◎ |
| 記号 | `f(x)=\sin x`、**`\forall x\in\mathbb R,\ D_{-\infty}^{1/2}f(x)=\sin\left(x+\frac\pi2\right)`** | 偽 | 成り立たない（偽） | ◎ |
| 記号 | `f(x)=\sin x`、**`D_{-\infty}^{1/2}D_{-\infty}^{1/2}f(1)=\cos1`** | 真 | 成り立つ（真）。両辺が決まるどの x でも（両辺を別々に計算した式が同じ） | ◎ |
| 記号 | `f(x)=\sin x`、**`D_{-\infty}^{1/2}D_{-\infty}^{1/2}f(1)=\sin1`** | 偽 | 成り立たない（偽）（左 0.5403…、右 0.8414…） | ◎ |
| 記号 | **`D_{-\infty}^{1/2}e^{2x}=\sqrt2e^{2x}`** | 真 | 成り立つ（真）。両辺が決まるどの x でも（両辺を別々に計算した式が同じ） | ◎ |
| 記号 | **`D_{-\infty}^{1/2}e^{2x}=2e^{2x}`** | 偽 | 陰関数・厳密値 \text{実数の解はありません} | △ |

### E6 x の係数と順序

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 定義 | `u(x)=e^{-x^2}`、**`\frac{d}{dx}(xu(x))-x\frac{d}{dx}u(x)=u(x)`** | 真 | 陰関数 | △ |
| 定義 | `u(x)=e^{-x^2}`、**`\frac{d}{dx}(xu(x))=x\frac{d}{dx}u(x)`** | 偽 | 陰関数・厳密値 \text{実数の解はありません} | △ |
| 記号 | `u(x)=e^{-x^2}`、**`[D,x]u=u`** | 真 | 断る: u は関数です。u(x) のように引数を書いてください | × |
| 記号 | `u(x)=e^{-x^2}`、**`xDu=D(xu)`** | 偽 | 断る: u は関数です。u(x) のように引数を書いてください | × |
| 定義 | `D(f)(x)=f'(x)`、`M(f)(x)=xf(x)`、**`D(M(p))(x)-M(D(p))(x)=p(x)`** | 真 | 断る: 関数 p が決まっていません。p(x) = … の行を足してください | × |
| 定義 | `D(f)(x)=f'(x)`、`M(f)(x)=xf(x)`、**`D(M(p))(x)=M(D(p))(x)`** | 偽 | 成り立たない（偽）。反例: x = 1 | ○ |
| 定義 | **`\frac{1}{2\pi}\int_{-\infty}^{\infty}e^{i\xi}\cdot1\cdot i\xi\sqrt\pi e^{-\frac{\xi^2}{4}}\,d\xi`** | -0.73575888 | 断る: どの文字で積むかが決まりません（ξ, d があります）。積分の変数を dd のように書いてください | × |
| 定義 | **`\frac{1}{2\pi}\int_{-\infty}^{\infty}e^{2i\xi}\cdot2\cdot i\xi\sqrt\pi e^{-\frac{\xi^2}{4}}\,d\xi`** | -0.14652511 | 断る: どの文字で積むかが決まりません（ξ, d があります）。積分の変数を dd のように書いてください | × |
| 定義 | `u(x)=e^{-x^2}`、**`\forall x\in\mathbb R,\ \frac{d}{dx}(xu(x))-xu'(x)=u(x)`** | 真 | 成り立つ（真） | ○ |
| 定義 | `u(x)=e^{-x^2}`、**`\forall x\in\mathbb R,\ \frac{d}{dx}(xu(x))=xu'(x)`** | 偽 | 成り立たない（偽）。反例: x = 0 | ○ |
| 定義 | `L(f)(x)=\lim_{h\to0}\frac{f(x+h)-f(x)}{h}`、`M(f)(x)=xf(x)`、**`L(M(p))(x)-M(L(p))(x)=p(x)`** | 真 | 成り立つ（真）。どの x でも等しい（左辺を計算すると p(x)）（p は、何回でも微分できる関数として、文字のまま計算しました） | ○ |
| 定義 | `L(f)(x)=\lim_{h\to0}\frac{f(x+h)-f(x)}{h}`、`M(f)(x)=xf(x)`、**`L(M(p))(x)=M(L(p))(x)`** | 偽 | 成り立たない（偽）。p(x) = x+1 のとき、x = 1 で 左 − 右 = 2（p は、何回でも微分できる関数として、文字のまま計算しました） | ○ |
| 定義 | `L(f)(x)=\lim_{h\to0}\frac{f(x+h)-f(x)}{h}`、`M(f)(x)=xf(x)`、**`L(M(p))(x)-M(L(p))(x)=2p(x)`** | 偽 | 成り立たない（偽）。p(x) = x+1 のとき、x = 1 で 左 − 右 = −2（p は、何回でも微分できる関数として、文字のまま計算しました） | ○ |

### E7 弱微分

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 定義 | `u(x)=\|x\|`、`f(x)=(1-x^2)^2(1+x)`、`s(x)=\operatorname{sgn}(x)`、**`\int_{-1}^1u(x)f'(x)\,dx=-\int_{-1}^1s(x)f(x)\,dx`** | 真 | 真か偽か、数値では決められません（左右の差は 10⁻⁹ より小さい。等しいかは確かめていません） | △ |
| 定義 | `u(x)=\|x\|`、`f(x)=(1-x^2)^2(1+x)`、`s(x)=\operatorname{sgn}(x)`、**`\int_{-1}^1u(x)f'(x)\,dx=\int_{-1}^1s(x)f(x)\,dx`** | 偽 | 成り立たない（偽）（左 −0.3333…、右 0.3333…） | ◎ |
| 定義 | `u(x)=\|x\|`、`f(x)=(1-x^2)^2(1+x)`、**`\int_{-1}^1u(x)f'(x)\,dx`** | -0.33333333 | -0.33333333333333326 | ◎ |
| 定義 | `f(x)=(1-x^2)^2(1+x)`、`s(x)=\operatorname{sgn}(x)`、**`\int_{-1}^1s(x)f(x)\,dx`** | 0.33333333 | 0.33333333333333337 | ◎ |
| 記号 | `u(x)=\|x\|`、**`\langle Du,\varphi\rangle=-\langle u,\varphi'\rangle`** | 真 | 断る: ⟨T, φ⟩ の φ には、関数の名前を 1 つ書いてください | × |
| 記号 | `u(x)=\|x\|`、**`\langle Du,\varphi\rangle=\langle u,\varphi'\rangle`** | 偽 | 断る: ⟨T, φ⟩ の φ には、関数の名前を 1 つ書いてください | × |
| 記号 | `u(x)=\|x\|`、**`Du=\operatorname{sgn}(x)`** | 真 | 成り立つ（真）。超関数として等しい（左辺は −1（x < 0）・1（x > 0）） | ◎ |
| 記号 | `u(x)=\|x\|`、**`Du=-\operatorname{sgn}(x)`** | 偽 | 成り立たない（偽）。関数の部分が違います（左辺は −1（x < 0）・1（x > 0）） | ◎ |
| 記号 | `u(x)=\|x\|`、**`D^2u=2\delta`** | 真 | 成り立つ（真）。超関数として等しい（左辺は 2δ(x)） | ◎ |
| 記号 | `u(x)=\|x\|`、**`D^2u=\delta`** | 偽 | 成り立たない（偽）。x = 0 の δ の係数が 1 だけ違います（左辺は 2δ(x)） | ◎ |
| 記号 | `u(x)=\|x\|`、**`D^2u=0`** | 偽 | 成り立たない（偽）。x = 0 の δ の係数が 2 だけ違います（左辺は 2δ(x)） | ◎ |
| 定義 | `s(x)=\operatorname{sgn}(x)`、`f(x)=(1-x^2)^2`、**`\int_{-1}^1s(x)f'(x)\,dx`** | -2 | -2 | ◎ |
| 定義 | `s(x)=\operatorname{sgn}(x)`、`f(x)=(1-x^2)^2`、**`\int_{-1}^1s(x)f'(x)\,dx=-2f(0)`** | 真 | 成り立つ（真） | ◎ |
| 定義 | `s(x)=\operatorname{sgn}(x)`、`f(x)=(1-x^2)^2`、**`\int_{-1}^1s(x)f'(x)\,dx=0`** | 偽 | 成り立たない（偽）（左 −2、右 0） | ◎ |
| 記号 | `s(x)=\operatorname{sgn}(x)`、**`Ds=2\delta`** | 真 | 成り立つ（真）。超関数として等しい（左辺は 2δ(x)） | ◎ |
| 記号 | `s(x)=\operatorname{sgn}(x)`、**`Ds=0`** | 偽 | 成り立たない（偽）。x = 0 の δ の係数が 2 だけ違います（左辺は 2δ(x)） | ◎ |
| 記号 | `u(x)=\|x\|`、`f(x)=(1-x^2)^2(1+x)`、**`\langle Du,f\rangle=-\langle u,f'\rangle`** | 真 | 断る: ⟨T, φ⟩ の φ には、関数の名前を 1 つ書いてください | × |
| 記号 | `u(x)=\|x\|`、`f(x)=(1-x^2)^2(1+x)`、**`\langle Du,f\rangle=\langle u,f'\rangle`** | 偽 | 断る: ⟨T, φ⟩ の φ には、関数の名前を 1 つ書いてください | × |
| 記号 | `u(x)=\|x\|`、`f(x)=e^{-(x-1)^2}`、**`\langle Du,f\rangle=-\langle u,f'\rangle`** | 真 | 断る: ⟨T, φ⟩ の φ には、関数の名前を 1 つ書いてください | × |
| 記号 | `u(x)=\|x\|`、`f(x)=e^{-(x-1)^2}`、**`\langle Du,f\rangle=\langle u,f'\rangle`** | 偽 | 断る: ⟨T, φ⟩ の φ には、関数の名前を 1 つ書いてください | × |
| 記号 | `u(x)=\|x-1\|`、**`D^2u=2\delta_1`** | 真 | 成り立つ（真）。超関数として等しい（左辺は 2δ(x−1)） | ◎ |
| 記号 | `u(x)=\|x-1\|`、**`D^2u=2\delta_0`** | 偽 | 成り立たない（偽）。x = 1 の δ の係数が 2 だけ違います（左辺は 2δ(x−1)） | ◎ |
| 記号 | `u(x)=\|x-1\|`、**`D^2u=2\delta(x-1)`** | 真 | 成り立つ（真）。超関数として等しい（左辺は 2δ(x−1)） | ◎ |
| 記号 | `u(x)=\|x-1\|`、**`D^2u=2\delta(x)`** | 偽 | 成り立たない（偽）。x = 1 の δ の係数が 2 だけ違います（左辺は 2δ(x−1)） | ◎ |
| 記号 | `u(x)=\max(x,0)`、**`Du=H(x)`** | 真 | 成り立つ（真）。超関数として等しい（左辺は 0（x < 0）・1（x > 0）） | ◎ |
| 記号 | `u(x)=\max(x,0)`、**`Du=1`** | 偽 | 成り立たない（偽）。関数の部分が違います（左辺は 0（x < 0）・1（x > 0）） | ◎ |
| 記号 | `u(x)=\max(x,0)`、**`D^2u=\delta`** | 真 | 成り立つ（真）。超関数として等しい（左辺は δ(x)） | ◎ |
| 記号 | `u(x)=\max(x,0)`、**`D^2u=2\delta`** | 偽 | 成り立たない（偽）。x = 0 の δ の係数が −1 だけ違います（左辺は δ(x)） | ◎ |
| 記号 | `u(x)=\|x\|`、`f(x)=e^{-(x-1)^2}`、**`\langle Du,f\rangle`** | 1.49364827 | 断る: 原始関数が見つかりません | × |
| 記号 | `u(x)=\|x\|`、`\varphi(x)=e^{-(x-1)^2}`、**`\langle Du,\varphi\rangle=-\langle u,\varphi'\rangle`** | 真 | 断る: ⟨T, φ⟩ の φ には、関数の名前を 1 つ書いてください | × |
| 記号 | `u(x)=\|x\|`、`\varphi(x)=e^{-(x-1)^2}`、**`\langle Du,\varphi\rangle=\langle u,\varphi'\rangle`** | 偽 | 断る: ⟨T, φ⟩ の φ には、関数の名前を 1 つ書いてください | × |
| 記号 | `u(x)=\|x\|`、`\varphi(x)=e^{-(x-1)^2}`、**`\langle Du,\varphi\rangle`** | 1.49364827 | 断る: 原始関数が見つかりません | × |
| 記号 | `u(x)=\|x\|`、`\varphi(x)=e^{-(x-1)^2}`、**`\langle u,\varphi'\rangle`** | -1.49364827 | 断る: ⟨T, φ⟩ の φ には、関数の名前を 1 つ書いてください | × |
| 記号 | `C(x)=\operatorname{cantor}(x)`、**`DC=0`** | 偽 | 断る: 値が限りなく大きくなるかもしれない関数は、超関数としてはまだ計算できません（多項式・三角関数・指数関数・\|x\|・段で書いてください） | × |
| 記号 | `u(x)=x\|x\|`、**`Du=2\|x\|`** | 真 | 成り立つ（真）。超関数として等しい（左辺は −2x（x < 0）・2x（x > 0）） | ◎ |
| 記号 | `u(x)=x\|x\|`、**`Du=2x`** | 偽 | 成り立たない（偽）。関数の部分が違います（左辺は −2x（x < 0）・2x（x > 0）） | ◎ |
| 記号 | `u(x)=x\|x\|`、**`D^3u=4\delta`** | 真 | 成り立つ（真）。超関数として等しい（左辺は 4δ(x)） | ◎ |
| 記号 | `u(x)=x\|x\|`、**`D^3u=2\delta`** | 偽 | 成り立たない（偽）。x = 0 の δ の係数が 2 だけ違います（左辺は 4δ(x)） | ◎ |
| 記号 | `u(x)=\frac1x`、**`Du`** | 値が無い | 断る: 値が限りなく大きくなるかもしれない関数は、超関数としてはまだ計算できません（多項式・三角関数・指数関数・\|x\|・段で書いてください） | ◎ |

### E8 ペティス・ほとんど至る所の微分

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 定義 | `f(t)=(\cos t,\sin t)`、`g(t)=(-\sin t,\cos t)`、`a=(2,3)`、**`\forall t\in\mathbb R,\ \frac{d}{dt}(a\cdot f(t))=a\cdot g(t)`** | 真 | 成り立つ（真） | ◎ |
| 定義 | `f(t)=(\cos t,\sin t)`、`g(t)=(-\sin t,\cos t)`、`a=(2,3)`、**`\forall t\in\mathbb R,\ \frac{d}{dt}(a\cdot f(t))=a\cdot f(t)`** | 偽 | 成り立たない（偽）。反例: t = 0 | ◎ |
| 定義 | `f(t)=(\cos t,\sin t)`、`g(t)=(-\sin t,\cos t)`、`a=(2,3)`、**`\frac{d}{dt}(a\cdot f(t))=a\cdot g(t)`** | 真 | 断る: 表示中の座標（x, y, z）のどれかを使った式にしてください | × |
| 定義 | `f(t)=(\cos t,\sin t)`、`g(t)=(-\sin t,\cos t)`、`a=(2,3)`、**`\frac{d}{dt}(a\cdot f(t))=a\cdot f(t)`** | 偽 | 断る: 表示中の座標（x, y, z）のどれかを使った式にしてください | × |
| 定義 | `g(t)=(-\sin t,\cos t)`、スライダー `p=2`、スライダー `q=3`、**`\forall t\in\mathbb R,\ \frac{d}{dt}(p\cos t+q\sin t)=-p\sin t+q\cos t`** | 真 | 成り立つ（真）（p = 2、q = 3 のとき） | ◎ |
| 定義 | `g(t)=(-\sin t,\cos t)`、スライダー `p=2`、スライダー `q=3`、**`\forall t\in\mathbb R,\ \frac{d}{dt}(p\cos t+q\sin t)=p\sin t+q\cos t`** | 偽 | 成り立たない（偽）（p = 2、q = 3 のとき） | ◎ |
| 記号 | `f(x)=\|x\|`、`g(x)=\operatorname{sgn}(x)`、**`f'=g\ \text{a.e.}`** | 真 | 断る: f' はまだ使えません | × |
| 記号 | `f(x)=\|x\|`、`g(x)=\operatorname{sgn}(x)`、**`f'=-g\ \text{a.e.}`** | 偽 | 断る: f' はまだ使えません | × |
| 定義 | `C(x)=\operatorname{cantor}(x)`、`f(x)=x(1-x)`、**`\int_0^1C(x)f'(x)\,dx`** | -0.125 | -0.12499999922691138（z = f(x, y)（積分の誤差の見積もりが目標（10⁻¹⁰）に届いていません（端で発散する・激しく振動するなど））） | ◎ |
| 定義 | `C(x)=\operatorname{cantor}(x)`、`f(x)=x(1-x)`、**`\int_0^1C(x)f'(x)\,dx=-\frac18`** | 真 | 真か偽か、数値では決められません（左右の差は 10⁻⁹ より小さい。等しいかは確かめていません）（積分の誤差の見積もりが目標（10⁻¹⁰）に届いていません（端で発散する・激しく振動するなど）） | △ |
| 定義 | `C(x)=\operatorname{cantor}(x)`、`f(x)=x(1-x)`、**`\int_0^1C(x)f'(x)\,dx=0`** | 偽 | 成り立たない（偽）（左 −0.1249…、右 0）（積分の誤差の見積もりが目標（10⁻¹⁰）に届いていません（端で発散する・激しく振動するなど）） | ◎ |
| 記号 | `f(x)=\|x\|`、`g(x)=\operatorname{sgn}(x)`、**`f'(x)=g(x)\ \text{a.e.}`** | 真 | ほとんど至る所で成り立つ（真）: 違う所の測度は 0 | ◎ |
| 記号 | `f(x)=\|x\|`、`g(x)=\operatorname{sgn}(x)`、**`f'(x)=-g(x)\ \text{a.e.}`** | 偽 | ほとんど至る所では成り立たない（偽）: 違う所の測度は ∞ | ◎ |
| 記号 | `g(x)=\operatorname{sgn}(x)`、`C(x)=\operatorname{cantor}(x)`、**`C'(x)=0\ \text{a.e.}`** | 真 | 断る: カントール関数は、増える所（長さ 0 の集合）では微分できず、ほかの所では傾き 0 です。導関数を積んでも元に戻りません（増分で積むなら ∫ f dC と書いてください） | × |
| 記号 | `g(x)=\operatorname{sgn}(x)`、`C(x)=\operatorname{cantor}(x)`、**`C'(x)=1\ \text{a.e.}`** | 偽 | 断る: カントール関数は、増える所（長さ 0 の集合）では微分できず、ほかの所では傾き 0 です。導関数を積んでも元に戻りません（増分で積むなら ∫ f dC と書いてください） | × |
| 定義 | `f(t)=(t,\|t\|)`、`g(t)=(1,\operatorname{sgn}(t))`、スライダー `a=2`、スライダー `b=3`、**`at+b\|t\|=(a,b)\cdot f(t)`** | 真 | 成り立つ（真）。両辺が決まるどの 実数 t でも（実部と虚部に分けて、文字のまま比べた） | ◎ |
| 定義 | `f(t)=(t,\|t\|)`、`g(t)=(1,\operatorname{sgn}(t))`、スライダー `a=2`、スライダー `b=3`、**`\int_{-1}^{2}(a,b)\cdot g(t)\,dt=(a,b)\cdot f(2)-(a,b)\cdot f(-1)`** | 真 | 成り立つ（真）（a = 2、b = 3 のとき） | ◎ |
| 定義 | `f(t)=(t,\|t\|)`、`g(t)=(1,\operatorname{sgn}(t))`、スライダー `a=2`、スライダー `b=3`、**`\int_{-1}^{2}(a,b)\cdot g(t)\,dt=(a,b)\cdot f(2)+(a,b)\cdot f(-1)`** | 偽 | 成り立たない（偽）（左 9、右 11）（a = 2、b = 3 のとき） | ◎ |
| 記号 | `g(t)=(1,\operatorname{sgn}(t))`、スライダー `a=2`、スライダー `b=3`、`h(t)=at+b\|t\|`、`k(t)=a+b\operatorname{sgn}(t)`、**`h'(t)=k(t)\ \text{a.e.}`** | 真 | 断る: 変数 't' はここでは使えません（パラメータとして定義してください） | × |
| 記号 | `g(t)=(1,\operatorname{sgn}(t))`、スライダー `a=2`、スライダー `b=3`、`h(t)=at+b\|t\|`、`k(t)=a+b\operatorname{sgn}(t)`、**`h'(t)=2k(t)\ \text{a.e.}`** | 偽 | 断る: 変数 't' はここでは使えません（パラメータとして定義してください） | × |
| 記号 | `h(x)=2x+3\|x\|`、`k(x)=2+3\operatorname{sgn}(x)`、**`h'(x)=k(x)\ \text{a.e.}`** | 真 | ほとんど至る所で成り立つ（真）: 違う所の測度は 0 | ◎ |
| 記号 | `h(x)=2x+3\|x\|`、`k(x)=2+3\operatorname{sgn}(x)`、**`h'(x)=2k(x)\ \text{a.e.}`** | 偽 | ほとんど至る所では成り立たない（偽）: 違う所の測度は ∞ | ◎ |
| 記号 | `h(x)=2x+3\|x\|`、`k(x)=2+3\operatorname{sgn}(x)`、**`\forall x\in\mathbb R,\ h'(x)=k(x)`** | 偽 | 真か偽か、この方法では決められません | △ |

### E9 自分の例

| 形 | 書いた LaTeX（終わりの太字が見る行） | 正しい答え | 出た答え | 分類 |
|---|---|---|---|---|
| 記号 | **`\|D\|\sin(5t)=5\sin(5t)`** | 真 | 断る: 表示中の座標（x, y, z）のどれかを使った式にしてください | × |
| 記号 | **`\|D\|\sin(5t)=5\cos(5t)`** | 偽 | 断る: 表示中の座標（x, y, z）のどれかを使った式にしてください | × |
| 記号 | **`(-\Delta)^{\frac14}\cos(16x)=4\cos(16x)`** | 真 | 断る: Δ を決める行がありません（Δ=[0, 0.5, 1] のような行を足してください） | × |
| 記号 | **`(-\Delta)^{\frac14}\cos(16x)=16\cos(16x)`** | 偽 | 断る: Δ を決める行がありません（Δ=[0, 0.5, 1] のような行を足してください） | × |
| 記号 | **`e^{-\|D\|}\cos x=\frac{\cos x}{e}`** | 真 | 断る: 変数 'D' はここでは使えません（使える変数: x, y, z） | × |
| 定義 | **`\frac{1}{2\pi}\int_{-\infty}^{\infty}e^{ik}\sqrt\pi e^{-\frac{k^2}{4}}\,dk`** | 0.36787944 | 0.36787944117144233 | ○ |
| 定義 | **`\frac{1}{2\pi}\int_{-\infty}^{\infty}e^{-k^2}\sqrt\pi e^{-\frac{k^2}{4}}\,dk`** | 0.4472136 | 0.44721359549995787 | ○ |
| 定義 | **`\frac{1}{2\pi}\int_{-\infty}^{\infty}\|k\|\pi e^{-\|k\|}\,dk`** | 1 | 1 | ○ |
| 定義 | **`\frac{1}{2\pi}\int_{-\infty}^{\infty}\|k\|\pi e^{-\|k\|}\,dk=1`** | 真 | 成り立つ（真） | ○ |
| 定義 | **`\frac1\pi\int_{-\infty}^{\infty}\frac{1}{1+y^2}\,dy`** | 1 | 1 | ○ |
| 定義 | **`\frac1\pi\int_{-\infty}^{\infty}\frac{1-\frac{1}{1+y^2}}{y^2}\,dy`** | 1 | 0.9999999999999192 | ○ |
| 定義 | **`\frac1\pi\int_0^\infty\frac{2\sin s}{s}\,ds=1`** | 真 | 成り立つ（真） | ○ |
| 定義 | **`\frac1\pi\int_0^\infty\frac{2\sin s}{s}\,ds=0`** | 偽 | 成り立たない（偽）（左 0.9999…、右 0） | ○ |
| 定義 | **`\frac{1}{2\pi}\int_{-\infty}^{\infty}e^{k^2}\sqrt\pi e^{-\frac{k^2}{4}}\,dk`** | 値が無い | 値: +∞ に発散 | ○ |
| 定義 | **`\frac1\pi\int_{-\infty}^{\infty}\frac{1}{y^2}\,dy`** | 値が無い | 値: +∞ に発散 | ○ |
| 定義 | `u(x)=e^{-\|x\|}`、**`\frac1\pi\int_0^\infty\frac{2u(0)-2u(s)}{s^2}\,ds`** | 値が無い | 値: +∞ に発散 | ○ |
| 定義 | **`\frac{1}{2\pi}\int_{-\infty}^{\infty}\|k\|\frac{2}{1+k^2}\,dk`** | 値が無い | 値: +∞ に発散 | ○ |
