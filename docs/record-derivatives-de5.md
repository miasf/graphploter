# 微分の書き方の残り（担当 de5）の記録

2026-12-28。始まりの版は 106acfdc。式は画面と同じ道（`rowText`）で文にして、描く入口と右下の厳密値で確かめた。テストは `core/tests/derivative_marks_de5.rs`・`web/src/lib/derivativeText.test.ts`。

## 作ったもの

| 部品 | 何をするか |
|---|---|
| `core/src/derivatives/formal.rs` | $f\in\mathbb F_p[X]$ と宣言した多項式の形式微分。使う名前が全部決まっていれば、決める行に環を付けて `core/src/rings/polys.rs` へ。決めていない多項式・$\mathbb Z/n\mathbb Z$・$\mathbb Q$ は、$f,f',f'',\dots$ を文字にした多項式で比べる |
| `core/src/derivatives/alike.rs` | 引数を略した 1 変数の導関数を $f'(t)$ にそろえる |
| `core/src/derivatives/strict.rs` | $(u,v)\to(a,a)$ の差の商。なめらかな式はテイラーの定理、場合分けは近くの導関数の極限 |
| `web/src/lib/derivativeSpellings.ts` | 画面の変換が断っていた $f'_x(1,2)$・$D_1D_2f$・$\partial_+f(a)$・$(f')'_+(0)$・$\left(\frac{\partial f}{\partial x}\right)_+(a,b)$ |

## 途中で見つけた、間違った答え（直した）

| 行 | 前の答え | 正しい答え | 原因 |
|---|---|---|---|
| $y(t)=t^3-t$ ; $\frac{dy}{dt}$・$\partial_ty$・$\left.\frac{dy}{dt}\right\vert_{t=2}$ | $0$ | $3t^2-1$・$11$ | 名前だけの $y$ を、$t$ に関係しない座標と読んでいた |
| $f(x)=\begin{cases}x^2\sin\frac1x&x\ne0\\0&x=0\end{cases}$ ; $f'(0)$ | $0.9993\dots$ | $0$ | 括弧の無い条件 $x=0$ は、括弧のある $(x=0)$ と違う節になり、場合分けの段が読めなかった（値・極限・はさみうちの段に共通） |
| $x\sin\frac1x$（同じ形）; $f'(0)$ | $0$ | 無い | 同じ |
| $\partial_1\partial_2f(0,0)$（$f=\frac{xy(x^2-y^2)}{x^2+y^2}$） | $-1$ | $1$ | 番号を書いた順に微分していた |
| $f,g\in\mathbb F_3[X]$ の行の $f(X)g(X)$・$2f(X)$・$2g(1)$ | $X^6+2X^2$ など | $X^5+2X$ など | 並べた積の後ろの括弧を、代入でなく積と読んでいた |
| $f\in\mathbb F_3[X]$ ; $f(X)=X^3+2X$ ; $f'(X)=2$・$D(f^3)=0$ | 偽 | 真 | 宣言の行を見ていなかった |
| $\frac d{dk}\sin\pi k=\pi(-1)^k$ | 真（どの整数 $k$ でも） | 真とは言わない | $k$ で微分しているのに、$k$ を整数の番号と見ていた |
| $f(x)=x^3$ ; $f_x(2)$ | $3x^2\cdot2$ の図 | $12$ | 1 変数の添字の後ろの括弧を積と読んでいた |

| 画面で $\dot y$・$\frac d{dm}\ln p(3,m)$・$q'(s)$（$q(s)=s^2$） | 微分方程式の誤り・「変数 m は使えません」 | $y'(t)$・$\frac3m-1$・$2s$ | 画面は読む行そのものも定義の並びに入れて渡す（`plot.worker.ts`）。自分の行を「ほかの行が決めた文字」と数えていた |

最後の行は、ほかの行だけを渡すテストでは見つからない。`core/tests/derivative_marks_de5.rs` の `ask` は、画面と同じく自分の行も渡す（dk1〜dk3 のテストは渡していない）。

画面の側では、$f\in\mathbb F_3[X]$ の行を $f$ の 1 つ目の定義と数えて、下の $f(X)=\dots$ を「2 つ目の定義」として渡さなかったので、宣言の行の鍵を分けた（`web/src/lib/polynomialRings.ts`）。

## 点検の記録（dk1〜dk3）の × と ‼ の流し直し

979 行（dk1 464・dk2 340・dk3 175）を、直す前と後の版で流した。ほとんどは da1〜da4 で直っていた。

- 画面の変換が断っていた 12 行（$\partial_\pm f(0)$・$(f')'_+(0)$・$f'_x(1,2)$・$D_1D_2f$ と $D_2D_1f$・$\left(\frac{\partial f}{\partial x}\right)_+(0,3)$・$\nabla_{\mathbf v}f(1,2)$・$\nabla_{(1,2)}f(1,2)$・番号つきの $\partial_4F(1,2,3,4)$）が、正しい値になった
- 場合分けの関数の、境目でない点の $f_x(0,3)$・$f_{xy}(1,1)$・$D_{(2,1)}f(0,0)$ は、値は正しいが右下の厳密値が「記法 cases はまだ…」だった。23 行で厳密値が出るようになった
  （残り 7 行は、$\lim_{k\to0}\frac{f_x(0,k)-f_x(0,0)}k$ のように極限の中に入ったものと、$Df(0,0)[(3,4)]$・名前の向き $D_vf(0,0)$。値は正しい）
- 前に正しかった行で、間違いになったものは無い。サンプルの全部の行 4902 とテストの式 10751 の図・種類の文（`row_digest`）は、時計で変わる行のほかは前と同じ

## 残り

- $\lim_{(p,q,r,s)\to(0,0,0,0)}$ のような 4 変数以上の極限（dk1 の E1-12、4 行）: 画面の変換と多変数の極限の判定が、変数 3 つまで
- $\left(\frac{\partial f}{\partial x}\right)_{u=3}$（止める文字に値を付けた形）・$g(r,\theta)_{22}$（関数の値の行列の成分）は、画面の変換が断るまま
- $d(xy)=dx\,dy$ は、$\wedge$ か対称な積かを聞き返すまま（da1 の決めごと）。$\ln\frac{q}{p}q$ は、$\ln$ の中がどこまでか文で決まらない
- $\frac d{dk}\cos\pi k=0$ のように、片側だけに文字のある等式は、右下に解 $k=n$ を出すだけで、恒等式としての真偽は言わない
- $f(x)=\lvert x\rvert$ の $\lim_{h\to0}\frac{f(x+h)-f(x-h)}{2h}$ は、グラフは正しいが、右下の式は出ない（$x$ の符号で式が変わるため）
- $f\in\mathbb F_3[X]$ のほかに、環の元としての図は無い（値と真偽だけ）
- $\dot u$（$u(x,t)$ が 2 変数）は、$\frac{\partial u}{\partial t}$ か全微分か決まらないので読まない

## 画面で確かめる式

- $f\in\mathbb F_3[X]$ ; $f(X)=X^3+2X$ ; $f'(X)$ → 値 2。$g\in\mathbb F_3[X]$ ; $g(X)=X^2+1$ を足して $D(fg)=D(f)g+fD(g)$ → 真
- $y(t)=t^3-t$ ; $\dot y$・$\frac{dy}{dt}$・$D_ty$・$\partial_ty$・$y_t$・$y'$ → どれも同じ図と $3t^2-1$
- $\ell(m)=\ln(m^3e^{-m})$ ; $\frac{\partial\ell}{\partial m}=\frac3m-1$ → 真
- $f(x)=x^3$ ; $\lim_{(u,v)\to(a,a),u\ne v}\frac{f(u)-f(v)}{u-v}$ → $3a^2$。$a=2$ の行を足すと 12
