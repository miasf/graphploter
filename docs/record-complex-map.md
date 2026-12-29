# 複素関数による写像を見る（記録。2026-12-29）

$f(z)=\dots$ の行と、像の行 $f(D)$ の下の「写像を見る」。使い方は `README.md` の「複素関数による写像を見る」。

## 始めに確かめたこと（前の版で出来ていたもの）

- 写した先の小窓（`views/image_pane.rs`）と像の検査（`views/map_checks.rs`）: 小さな円のゆがみ・重なりの枚数・像の本当の縁・3 つの面積・戻る点の数え方・等角の破れ。どれも**小窓**の中
- 式の行: $\frac{\partial f}{\partial z}$・$f_{\bar z}(p)$・$\det Df$・$\lvert f^{-1}(\{p\})\rvert$・$\operatorname{Area}(f(D))$・$\iint_D\lvert f'\rvert^2$
- 等角写像の行 $z\mapsto f(z)$ の網と移行

足りなかったのは、本体の図に描く見せ方、方向ごとの微分、市松、極のある領域の枚数と、下の読み。

## 直した答え

| 書き方 | 前 | 今 |
|---|---|---|
| $f(D)$・$E=f(D)$・$p\in f(D)$（$f$ が $\bar z$・$\lvert z\rvert$ を含む） | 誤り（「集合 D は式の中では使えません」など） | $\{f(z)\mid z\in D\}$ と同じ |
| $\{w\in\mathbb C\mid\exists z\in D,\ f(z)=w\}$ | 誤り | $f(D)$ と同じ |
| $\left\lvert\frac{f_{\bar z}(p)}{f_z(p)}\right\rvert$ で分母が 0 | 誤り（0 で割っています） | ∞ と 0/0 を分ける |
| $\frac12\left(\frac{\partial f}{\partial x}+i\frac{\partial f}{\partial y}\right)=z^2$ | 「陰関数」 | 真偽 |
| $\forall z\in\mathbb C,\ f_{\bar z}(z)=z^2$ | 誤り | 真偽と反例 |
| $\lim_{t\to0}\frac{f(1+te^{is})-f(1)}t=f_z(1)e^{is}$ | 「陰関数」 | 真偽 |
| $\max_\theta\lvert f_ze^{i\theta}+f_{\bar z}e^{-i\theta}\rvert=\lvert f_z\rvert+\lvert f_{\bar z}\rvert$（$\min$ も） | 「数値では決められません」 | 真偽 |
| $\max_{0\le\theta\le2\pi}$ | 読めない | $\theta\in[0,2\pi]$ と同じ |
| $\iint_D\lvert f'(z)\rvert^2\,dA=2\pi$・$\iint_D(\lvert f_z\rvert^2-\lvert f_{\bar z}\rvert^2)\,dA$ | 「決められません」・式のまま | 真偽 |
| $\operatorname{Area}(f(D))$（$z+\frac12\bar z$ など、正則でない 1 次） | 誤り | $\lvert\det\rvert\times D$ の面積 |
| $\operatorname{Area}(f(D))$（原点から離れた円板） | 誤り（図形がありません） | 近似の値 |
| $\lvert\{z\in D\mid f(z)=0\}\rvert=1$・$\lvert f^{-1}(\{p\})\cap D\rvert$ | 誤り | 真偽・値 |
| 有界な範囲の $\lvert\{z\in S\mid e^z=2\}\rvert$ | 誤り | 数値で探した個数（近似と書く） |
| $g(w)=\dots$ の $g_{\bar w}(p)$・$\frac{\partial g}{\partial\bar w}$ | 誤り・別の読み | $z$ と同じ |
| $f_z(p)=c$・$f_z=2\lvert z\rvert^2$（$f_{\bar z}$ の無い行） | 「陰関数」 | 真偽 |
| $\forall z\in\mathbb C,\ \det Df(z)<0$・$\{z\mid\det Df(z)=0\}$ | 誤り | 真偽・集合 |
| $N(w)=\lvert\{z\in D\mid f(z)=w\}\rvert$ の $N(0)$ | 誤り | 1 |
| 枚数: $\log z$ の円環 | 2 枚の所がある（切れ目をまたぐ三角形がすき間を埋めた） | 1 枚 |

## 作ったもの

| 所 | 中身 |
|---|---|
| `core/src/views/complex_map.rs`・`complex_map/{local,sheets,checker}.rs` | 3 つの見せ方の図と文 |
| `core/src/views/map_checks/sheet.rs` の `Sheet::within` | 極のある領域: 像の、見えている範囲に写る所だけを細かくする。果てしなく細かい所が残れば「調べきれない」 |
| `core/src/complex_rows/written_maps.rs` | 上の表の読み。計算は今までの道（`plane_maps.rs`・`set_size.rs` など）に渡す |
| `web/src/lib/views/complexMapRow.ts`・`ComplexMapPanel.svelte`・`ComplexMapSettings.svelte` | 欄を出す行の見分け・ボタン・⚙ |

## 決めごと

- **微分の値は、いつも差分で確かめる**: 刻みを 1/100 にして、差分と $f_ze^{i\theta}+f_{\bar z}e^{-i\theta}$ の差が縮まなければ「微分できない」。$\lvert\operatorname{Re}z\rvert$ の 0 のように、式の微分が値を持っても微分できない点がある
- **枚数は異なる点の数**。重複度を込めた個数は、臨界点の像ごとに文で分けて言う
- **個数を数値で探したとき**、見つけた解は確かにあるので、少なすぎる主張だけを偽と言い、同じ数なら「近似では一致」、多すぎる主張は「決められません」
- **市松の角度は、図ではなく $f_z,f_{\bar z}$ から**。元の市松の線を同じ投影で重ねて、図を傾けたゆがみと見分ける
- $f(z)=\dots$ の行だけで市松を見るときは、範囲の真ん中から右上の正方形を写す（真ん中を囲むと $z^2$ でも 2 重になり、模様が読めない）
- 4 次元以上では、入力を $(\operatorname{Re}z,\operatorname{Im}z,0,0)$、像を $(0,0,\operatorname{Re}w,\operatorname{Im}w)$ に置く

## 残り

- $f(D)=\{w\mid\lvert w\rvert\le1\}$ の「真」（円板が円板へちょうど重なることの証明）は、「決められません」のまま。違うときの「偽」は言える
- $\forall w\in\mathbb C\setminus\{0\},\ \lvert\{z\mid f(z)=w\}\rvert=2$ は「決められません」のまま（値が文字の点の個数）
- $\lvert\{z\in\mathbb C\mid z^2+\bar z=0\}\rvert$ のように、範囲を書かない $\bar z$ の方程式の解の個数（範囲を書けば、数値で探した個数を言う）
- 縁の上の解（$0\le\operatorname{Im}z$ の帯の $e^z=2$ の $\ln2$）は、数値では縁の中か外かを決めないので、個数を言わない
- $\log z$ の 0 のまわり（像が果てしなく左へ伸びる）は「調べきれない」

## 手元で見る式

- `f(z)=z+\frac12\bar z` → 「写像を見る」→ ▶
- `f(z)=z^3-3z`・`D=\{z\in\mathbb C\mid|z|\le3\}`・`f(D)` → 「写像を見る」→ 点 w をつかむ
- `f(z)=z+\frac1z`・`D=\{z\in\mathbb C\mid|z|\le2\}`・`f(D)`（極があっても数える）
- サンプルの欄「等角写像」の終わりの 4 つ
