# 論理式の 4 つの展開を並べて見る（記録。2026-12-29）

0・1 の関数の行の下のボタン「4 つの展開」で、同じ表を「1 つの変数で割る」「⊕ の多項式」「実数の多項式」「±1 の波」で書いた係数の表を、同じ順に並べる。
使い方は `README.md` の「論理式の 4 つの展開を並べて見る」。

## 始めに確かめたこと（前の版で出来ていたもの）

- 係数の計算: $\operatorname{anf}(f)$・$\operatorname{mle}(f)$・$\operatorname{walsh}(f)$、点を選んだ ⊕ の展開、ブール微分・影響度の立方体
- 定義の式のままの等式の真偽: $f(x,y)=(\lnot x\land f(0,y))\lor(x\land f(1,y))$、$x\oplus y\oplus xy$、$x+y-xy$、$(-1)^f$ と 0・1 のそれぞれの波の和、頂点での $\lvert\frac{\partial p}{\partial x}\rvert=f_0\oplus f_1$
- ふつうの和で書いた $a(s)=\sum_{b_1\le s_1,\,b_2\le s_2}\dots$

足りなかったのは、4 つを同じ順に並べて行き来する図、決めていない行の扱いと、下の 2 つの読み。

## 直した答え

| 書き方 | 前 | 今 |
|---|---|---|
| $f(1,y)\oplus\bar x(f(0,y)\oplus f(1,y))$・$\bar xf(0,y)\lor xf(1,y)$（積の中の上線） | $\bar x$ が複素共役（= $x$）になり、正しい等式が「偽」 | $\lnot x$ |
| $\forall x\in\{0,1\}\ \bar x=1-x$・$\sum_{x\in\{0,1\}}\bar x\,2^x$（0・1 を動く文字の上線） | 「偽」・2 | 真・1 |
| $\bigoplus_{b\in\{0,1\}^2,\,b\le s}f(b)$・$b\le(1,1,0)$（組の成分ごとの順序） | 誤り | $b_1\le s_1$ かつ $b_2\le s_2$ |

複素数の行（$\bar z$・$z\bar z=\lvert z\rvert^2$）は、論理の演算も 0・1 を動く文字も無いので、共役のまま。

## 作ったもの

| 所 | 中身 |
|---|---|
| `core/fieldnum/src/truth_forms.rs` | 4 つの展開の係数を同じ番号の表にそろえ、項 1 つずつ足す。決めていない値は `None`。係数は `cube::anf`・`walsh::multilinear`・`walsh::coefficients` のもの |
| `core/src/views/truth_forms.rs`・`truth_forms/draw.rs` | 行の見分け・文・図 |
| `core/src/value_logic/table.rs` の `tabulate_open` | 値の無い組を `None` にした真理値表（ほかの機能は、今までどおり誤り） |
| `core/src/value_logic/rewrite.rs`・`vectors.rs` | 上線の否定・成分ごとの順序 |
| `web/src/lib/views/TruthFormsPanel.svelte`・`TruthFormsSettings.svelte`・`truthForms.ts` | 行の下の欄と ⚙ |

## 決めごと

- **番号の順**: 真理値表も係数の表も、先頭の変数が最上位の 2 進の順（次数の順ではない）。組 $S$ と頂点の番号が同じ行に並ぶ。⊕ と実数の多項式では、初めの $k$ 項だけ足すと、上の $k$ 行はもう元と合っている
- **項の番号は 1 つ**: 「選んだ項」と「ここまで」は同じ番号を使う。欄が増えず、選んだ項を中心に前と後を見比べられる
- **割る展開の差は ⊕**: 2 つの項は同時に 1 にならないので、∨ と ⊕ は同じ
- **波の読み方**の始めの設定は $(-1)^f$（$\operatorname{walsh}(f)$ と同じ）。0・1 のままに替えると、係数は $\frac12(\delta_{S,\varnothing}-\hat f(S))$
- **止めた変数**: 変数の数は変えず、その変数によらない関数にする。その変数を含む組の係数が 0 になるのが、表の上で見える
- **中の点**: 頂点の外で、$\frac{\partial p}{\partial x}$ とブール微分が同じとは言わない。真ん中の 2 つの値を並べて書く

## 残したもの

- $\operatorname{walsh}(f)$ だけの行の棒の図には、0・1 のまま見る切り替えを付けていない（4 つの展開の図の ⚙ にある）
- 5 変数からは、マスの中に数を書かない（色と札だけ）。11 変数からは出さない
- 論理も 0・1 の範囲も無い行の $\bar x$（$g(x)=1-\bar x$ など）は共役のまま
