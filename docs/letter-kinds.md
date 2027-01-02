# 文字の種類（実数・複素数・整数…）をどこで決めるか

2027-01-02（担当 kc48）。$z$ は空間の座標（実数）でもあるので、行だけを見ると、$\lvert z\rvert^2$ を $z^2$ と書いてよいか分からない。
前は段ごとに、文字の名前（$n$ は整数・$r$ は正・$z$ は座標か複素数）で決めていた。今は、シートのほかの行が決めた種類を
`core/src/letter_kinds.rs` が 1 か所で求め、どの段もそれを先に見る。シートが何も決めていない文字は、今までの名前の読み方のまま。

## 種類を決める行（強い順）

| 行 | 例 |
|---|---|
| 宣言 | $z\in\mathbb C$・$a,b\in\mathbb R$・$n\in\mathbb Z$・「$z$ は複素数」・$A\in M_2(\mathbb R)$ |
| 複素数の記号 | $\bar z=-z$・$\operatorname{Re}z=\operatorname{Im}z$・$\arg z=\frac\pi4$ |
| 値 | $z=1+2i$・$z=x+iy$・$z=re^{i\theta}$・$w=\frac{z-1}{z+1}$（$z$ が複素数のとき） |
| 大小 | $z>0$・$0\le a<1$（実数） |
| 大きさ・累乗根・$z$ と $w$ だけの等式（$z$・$w$・$\zeta$・$\omega$ だけ） | $\lvert z\rvert=1$・$\lvert z\rvert=\lvert w\rvert$・$z^n=1$・$z^2+z+1=0$（実数でない解のある式）・$zw=1$ |

- $z=x^2+y^2$・$x^2+y^2+z^2=1$ のように、複素数の記号なしで $x$・$y$ と並べた行があれば、大きさ・累乗根の行だけでは複素数にしない
- $\lvert z\rvert<1$ だけでは決めない（空間の帯でもある）。$z^2=4$ のように解が全部実数の式も決めない
- 積分・和の変数は、その式の中だけの文字なので、シートの種類を使わない

## どの段が、文字を実数（整数・正）と決めているか

| 段 | 前 | 今 |
|---|---|---|
| 厳密値 `exact/convert.rs`（値の行の整理 `exact/expression.rs`・微分・積分・極限も通る） | 座標 $x,y,z,w$ と $t,u,v$ はいつも実数 | 複素数と決まる文字には性質を付けない。整数・自然数と決まれば、その性質 |
| 値の照らし合わせ `exact/assume.rs` の `sample_points` | 実数の点だけ | 複素数と決まる文字には、実部と虚部のある点 |
| 文字の等式 `discrete/complex_letters.rs`・`discrete/letters.rs` | $n,k,m,j,l$ は整数、$r,R,\rho$ は正、ほかは実数 | 宣言が先。複素数と決まる文字のある文は受けない |
| 複素数の点 `discrete/complex_points.rs` | 条件のある $z$ にも、条件の無い値を反例に出す | 条件の行のある文字では、反例を言わない |
| 条件の下の文 `textbook/letter_conditions.rs`・`above.rs`・`vector_rules.rs`・`whole_claims.rs`・`omitted_all.rs`・`ranged_letters.rs`・`quantified_above.rs`・`open_letters.rs`・`sum_inequalities.rs`・`closures.rs` | 文字は実数か整数 | 複素数と決まる文字のある文では「偽」（実数の反例）だけを残す（`letter_kinds::real_only`） |
| ∀ を補う文 `judge/unsaid.rs`・`high_rows/asides.rs` | 実数。番号の名前は整数・自然数 | 複素数と決まる文字のある文は受けない。整数は宣言が先 |
| 複素数の文 `complex_given.rs` | $z,w,\zeta,\omega$ は複素数、$n$ は自然数、$r$ は正、ほかは使われ方 | 宣言が先。宣言した文字だけの「ならば」・≠・∨ の文と、図の行（注に書く）も受ける |
| 方程式の解 `exact/solve.rs` | 実数の解と複素数の解を分けて書く | 変えていない |
| 図 `equation.rs`・`declare.rs` | 宣言 $z\in\mathbb C$ があれば実部と虚部の座標、無ければ座標 | 変えていない |
| テンソルの成分の式 `textbook/tensor_identities.rs` | $z_1$ の 1 は番号 | 複素数と決まる $z_1$ は受けない |
| 名前を決めていない集合 `views/unnamed_sets.rs` | 大文字の $\overline R$ は補集合 | 数・行列と宣言した文字は、集合と読まない |

$a+b=3$ の下の $a^2+b^2=9-2ab$ のような、四則だけの等式の条件（`textbook/given_equations.rs`）は、どの複素数でも正しい計算なので、種類を見ない。

## 確かめ方

- 表 `core/tests/data/letter_kinds.tsv`（手計算の答え）。テストは `core/tests/letter_kinds.rs` と `web/src/lib/letterKinds.test.ts`
- 名前と種類を総当たりで替えた行を、複素数の点で数えた答えと突き合わせる: `node --experimental-strip-types --no-warnings core/scripts/rows/kinds.mjs`（1 分ほど）
- 新しい段を足すとき: 文字を名前で「整数」「正」「実数」と決める前に `letter_kinds::whole_or`・`positive_or`・`is_complex` を見る
