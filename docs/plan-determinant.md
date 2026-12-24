# 文書 35: 行列式を、定義式・定理・性質のどれからでも

利用者の要望（2026-12-24）: 行列式の定義式が動くか。諸定理・有名な行列の形と結果がどう振る舞うか。多重線型性と交代性だけを示した写像が動くか。だめなら実装する。

ステップは 3 つ。どれも、行列式の専用の答えを足すのではなく、**置換・行列・多重線型の写像を、ふつうの値として書けるようにする**。

| ステップ | 状況 | 記録 |
|---|---|---|
| DT1 定義式（置換の和・余因子・成分で決めた行列） | 済み（2026-12-24） | 終わりの「DT1 の記録」 |
| DT2 定理と、有名な形 | 済み（2026-12-24） | 下の「DT2 の記録」 |
| DT3 性質だけで決めた写像 | まだ | |

## 0. 始める前の点検（2026-12-24。取り込み版 22265fe5。手計算の答えと比べた 86 行）

**動く**: 数の行列の $\det$（厳密値も）・$\det(AB)=\det A\det B$・$\det(A^{-1})$・$\det A^{\mathsf T}$（数の行列）・ケーリー・ハミルトン（数の行列）・$p(\lambda)=\det(\lambda I-A)$・$\frac{d}{dt}\det A(t)$・コーシー・ビネの積、
成分を文字で書いた $\forall a,b,c,d\in\mathbb R$ の等式と不等式（行の入れ替え・足し込み・ヴァンデルモンド・巡回・アダマールの不等式）、$\begin{vmatrix}\cdots\end{vmatrix}=0$ の直線・円、$\frac{(j-i)(k-i)(k-j)}2$ を使った 3 重の和、
$D(p,q)=p_1q_2-p_2q_1$ と**式で決めた**関数の多重線型性・交代性の判定、スカラー三重積。

**動かない**（どれも誤りの文。違う値は出ていない）:

| 書き方 | 今 | ステップ |
|---|---|---|
| $\sum_{\sigma\in S_n}\operatorname{sgn}(\sigma)\prod_iA_{i,\sigma(i)}$・$a_{i\sigma(i)}$・$S_3$・$\#S_3$ | 「集合 S3 は定義されていません」 | DT1 |
| $\sigma=\begin{pmatrix}1&2&3\\2&1&3\end{pmatrix}$ の $\operatorname{sgn}(\sigma)$ | 「行列は渡せません」 | DT1 |
| $\varepsilon_{ijk}$ | 定義されていない | DT1 |
| 余因子展開の $M_{1j}$・$A_{\hat i\hat j}$ | 定義されていない・読めない | DT1 |
| 行列を引数に取る関数 $D(M)=M_{1,1}M_{2,2}-M_{1,2}M_{2,1}$ | $M$ が定義されていない | DT1 |
| $H_{ij}=\frac1{i+j-1}$・$(x_i^{j-1})_{1\le i,j\le n}$ | 行列と読まない | DT1 |
| $\forall A\in\mathbb R^{2\times2}$・$\forall A,B\in M_2(\mathbb R)$ | 「閉じ括弧が必要です」 | DT2 |
| $\det(e^A)$・$\det\begin{pmatrix}A&0\\0&D\end{pmatrix}$・$\det(\operatorname{diag}(\dots))$ | 断る | DT2 |
| $uv^{\mathsf T}$・$v^{\mathsf T}v$（列ベクトルの転置） | 「ベクトルのべきは使えません」 | DT2 |
| $\det(u,v)$・$\det(a_1,a_2)$（列を並べる） | 「引数は 1 個です」 | DT2 |
| $\operatorname{adj}(A)$ だけの行・$I_2$・$I_3$ | 断る | DT2 |
| $\det A\ne0\Leftrightarrow\operatorname{rank}A=2$（数の行列）・$\det(A-\lambda I)=0$ | 断る | DT2 |
| $\frac{\partial x}{\partial r}$（$x(r,\theta)=\dots$ と決めたとき）を成分に | 断る | DT2 |
| $D(au+bv,w)=aD(u,w)+bD(v,w)$・$D(u,v)=-D(v,u)$・$D(e_1,e_2)=1$ だけの $D$ | 「D が D 自身を使っています」 | DT3 |

## 1. 共通の決まり

- **定義のままの行と短い名前が同じ答え**になること。対をテストに入れ、真の例と同じ数だけ偽の例を入れる。行列の大きさ・文字・行と列の役を変えた例も
- 今の読みを変えない。とくに $\sigma$（標準偏差・スライダーの名前）・$S_n$（部分和・数列）・$\varepsilon$・$M$・$\hat x$・$A^2$・$A_{12}$（1 行 2 列か 12 番か）は、使う行の形で決まるときだけ新しい読みにし、同じ名前の定義があればそちら
- 大きさの限り: 計算が止まらないこと。$S_n$ の和は $n\le8$ くらいまで全部を足し、その先は「項が $n!$ 個」と言って $\det$ を案内する
- 「全部の組で確かめた」「式の計算で決まった」「反例を探した」を文で分ける。途中までの調べで真と言わない
- 値は厳密値の道（`core/src/exact`）にも通す

## 2. DT1 定義式

触る所: `core/src/permutation.rs`（新）・`core/src/textbook/`（読み）・`core/tests/determinant_definition.rs`（新）・画面の読み（`latex.ts` に小さく）。

- **置換は、1 から n までの番号を番号へ移す写像**という値。$\sigma(i)$・$\sigma\circ\tau$・$\sigma^{-1}$・2 行の書き方・巡回の書き方 $(1\ 2\ 3)$・自分で決めた $\sigma(k)=\begin{cases}\dots\end{cases}$。$S_n$ はその有限集合で、$\sum_{\sigma\in S_n}$・$\prod$・$\forall\sigma\in S_n$・$\{\sigma\in S_4\mid\operatorname{sgn}(\sigma)=1\}$・$\#$ に使える
- $\operatorname{sgn}$ は、転倒の数の $(-1)^{\#\{(i,j)\mid i<j,\ \sigma(i)>\sigma(j)\}}$・$\prod_{i<j}\frac{\sigma(j)-\sigma(i)}{j-i}$ と同じ値。数の $\operatorname{sgn}(x)$ は今のまま
- $\varepsilon_{ijk}$（何文字でも）。同じ名前の数列があればそちら
- **成分で決めた行列** $H_{ij}=\frac1{i+j-1}$（$1\le i,j\le3$）・$(x_i^{j-1})_{1\le i,j\le n}$・$[\dots]_{i,j=1}^n$。大きさ $n$ はスライダーでも
- **行列を引数に取る関数** $D(M)=\dots$ と、行と列を 1 つずつ消した小行列 $M_{ij}$・$A_{\hat i\hat j}$。余因子展開はどの行・列でも同じ値。自分で決めた $\det$ の再帰（$D_n$ を $D_{n-1}$ で）も
- 符号を付けない $\sum_{\sigma\in S_n}\prod_iA_{i,\sigma(i)}$（パーマネント）は別の値

**期待の値**（手計算）: $A=\begin{pmatrix}2&0&1\\1&3&-1\\0&5&4\end{pmatrix}$ の $\det=39$（6 項は、大きい順に $24,10,5,0,0,0$）。$\begin{pmatrix}1&2\\3&4\end{pmatrix}$ は $-2$、パーマネントは $10$。3 次のヒルベルト行列は $\frac1{2160}$。$x_i=i$ の 4 次のヴァンデルモンドは $12$。$\#S_4=24$、偶置換は 12 個。

**絵**: 行列式の項を 1 つずつ足していく図。マス目に、どの行・列にも 1 つずつ置いた駒（置換）と、その積・符号。▶ で項が進み、足した途中の値が動く。3 次のサラスの線も同じ図の見方の 1 つ。

## 3. DT2 定理と、有名な形

触る所: `core/src/judge`・`core/src/claim`（行列の量化）・`core/src/expand/linalg.rs`・`core/src/exact/matrix.rs`・`core/tests/determinant_theorems.rs`（新）・サンプル。

- **行列を動く文**: $\forall A\in\mathbb R^{m\times n}$・$M_n(\mathbb R)$・$\exists B$。成分を文字に直して、今の多項式の判定へ渡す（平面の点 $u\in\mathbb R^2$ を成分に直すのと同じ道。行列の専用の判定を作らない）。反例は行列で書く。成分が多くて決まらなければ「決められません」
- 行列どうしの等式（$A\operatorname{adj}(A)=\det(A)I$）・$I_n$・$O$・$\operatorname{diag}$・ブロック行列・列を並べた $\det(a_1,\dots,a_n)$ と $\begin{pmatrix}a_1&a_2\end{pmatrix}$・列ベクトルの転置 $uv^{\mathsf T}$（行列）と $v^{\mathsf T}v$（数）・$e^A$

**文の表**（行列の大きさを変えて 2・3 次）

| 定理 | 答え | 対になる偽の例 |
|---|---|---|
| $\det(AB)=\det A\det B$・$\det A^{\mathsf T}=\det A$ | 真 | $\det(A+B)=\det A+\det B$ は偽 |
| $\det(cA)=c^n\det A$ | 真 | $n\ge2$ で $c\det A$ は偽 |
| $A\operatorname{adj}(A)=\det(A)I$・クラメルの公式 | 真 | $A\operatorname{adj}(A)=I$ は偽 |
| ケーリー・ハミルトン $A^2-\operatorname{tr}(A)A+\det(A)I=O$ | 真 | 符号を 1 つ替えると偽 |
| $\det A\ne0\Leftrightarrow\exists B\,(AB=I)$ | 真 | $\det A\ne0\Leftrightarrow A\ne O$ は偽 |
| $A^{\mathsf T}=-A\Rightarrow\det A=0$ | 3 次は真 | 2 次は偽 |
| $A^{\mathsf T}A=I\Rightarrow(\det A)^2=1$ | 真 | $\Rightarrow\det A=1$ は偽（裏返し） |
| $\det(I_m+AB)=\det(I_n+BA)$（$A$ は $m\times n$） | 真 | $\det(AB)=\det(BA)$ は $m\ne n$ で偽 |
| $\det(A+uv^{\mathsf T})=\det A+v^{\mathsf T}\operatorname{adj}(A)u$ | 真 | $\det A+v^{\mathsf T}u$ は偽 |
| $\det(e^A)=e^{\operatorname{tr}A}$（数の行列） | 真 | $\det(e^A)=e^{\det A}$ は偽 |
| $\det\begin{pmatrix}A&B\\O&D\end{pmatrix}=\det A\det D$ | 真 | $\det\begin{pmatrix}A&B\\C&D\end{pmatrix}=\det A\det D-\det B\det C$ は偽 |
| グラム行列 $\det(A^{\mathsf T}A)\ge0$ | 真 | $>0$ は偽 |

**有名な形**: ヴァンデルモンド・巡回・三重対角（$2,-1$ は $n+1$）・ヒルベルト・パスカル（1）・コーシー・同伴行列・ハウスホルダー（$-1$）・回転（1）・交代 4 次（$(af-be+cd)^2$）・ヤコビ行列（極座標は $r$、球座標は $r^2\sin\theta$）・ロンスキー行列・$\min(i,j)$（1）。3 点を通る円・2 点を通る直線の式。$n$ をスライダーにして、値の並びと公式を重ねるサンプルも。

## 4. DT3 性質だけで決めた写像

触る所: `core/src/axioms.rs`（新。大きくなるなら `axioms/` の下に）・`core/fieldnum/src/multilinear.rs`（新。係数の連立 1 次方程式）・`core/tests/axiom_maps.rs`（新）。

利用者が書くのは、名前 $D$ の**性質の行だけ**（右辺に式の無い写像）。例:

- $D:\mathbb R^2\times\mathbb R^2\to\mathbb R$（無くてもよい）
- $D(au+bv,w)=aD(u,w)+bD(v,w)$（$\forall$ つきでも。和と定数倍を 2 行に分けても、どちらの引数でも）
- $D(u,v)=-D(v,u)$ か $D(u,u)=0$
- $D(e_1,e_2)=1$

**決め方**

1. 名前 $D$ を呼ぶ等式の行のうち、定義の形（左が $D(\text{違う文字},\dots)$ だけで、右に $D$ が無い）でないものを性質の行として集める。「自分自身を使っています」の誤りより先
2. どの引数で線型かを、性質の行から**導けたときだけ**言う。和と定数倍の両方が要る。符号の付いた入れ替えの行があれば、線型な引数は入れ替えの先へ移る
3. 線型と分かった引数で、$D(u,v)=\sum T_{ij}u_iv_j$（値がベクトルなら成分ごと）と置き、残りの性質の行を、文字の成分の恒等式として $T$ の連立 1 次方程式にする
4. 答えは 4 通り:
   - **1 つに決まる** → 導いた式 $D(u,v)=u_1v_2-u_2v_1$ をその名前の定義として使う。値・グラフ・ほかの文が、ふつうの定義と同じに動く
   - **定数を除いて決まる** → 「$D(u,v)=c\,(u_1v_2-u_2v_1)$。$D(e_1,e_2)$ の値を 1 つ決めれば決まる」。値の行は $c$ を残した式で答え、$c$ に関わらない文（$D(u,u)=0$・$D(Au,Av)=\det(A)D(u,v)$）は真・偽を言う
   - **矛盾** → 「この性質を全部満たす写像は無い」と、ぶつかる行を言う
   - **足りない** → 何が足りないか（「2 つ目の引数で線型かが決まりません」）
5. 性質から導いた式は、最後に元の性質の行へ入れて確かめる

**期待の値**

| 性質 | 答え |
|---|---|
| 2 次・双線型・交代・$D(e_1,e_2)=1$ | $D((1,2),(3,4))=-2$ |
| 3 次・三重線型・交代・$D(e_1,e_2,e_3)=1$ | $D((2,0,1),(1,3,-1),(0,5,4))=39$ |
| 2 次・双線型・交代だけ | $c\,(u_1v_2-u_2v_1)$。$D(u,u)=0$ は真、$D(e_1,e_2)=1$ は決まらない |
| $\mathbb R^2$ の 3 つの引数・三重線型・交代 | いつも 0（$=1$ と書けば矛盾） |
| 双線型・$D(u,v)=D(v,u)$・$D(e_i,e_j)$ が 1 と 0 | 内積 |
| 双線型・対称・交代 | 0 |
| 1 つ目だけ線型・$D(v,v)=0$ | 2 つ目が線型とは言えない（$g(v)(u_1v_2-u_2v_1)$ が全部満たす） |
| 和だけ（定数倍の行が無い） | 線型と言わない |
| $T(au+bv)=aT(u)+bT(v)$・$T(1,0)=(2,0)$・$T(0,1)=(1,1)$ | $T(2,3)=(7,3)$。行列は $\begin{pmatrix}2&1\\0&1\end{pmatrix}$ |
| $\mathbb R^3$ の交代双線型で $e_1\times e_2=e_3$ と、その巡回 | 外積 |
| 行列の関数 $f(A+B)=f(A)+f(B)$・$f(cA)=cf(A)$・$f(AB)=f(BA)$・$f(I)=n$ | $\operatorname{tr}$（DT2 の行列の量化の後でよい） |

**絵**: 平行四辺形の面積（向きは色と矢印）。▶ で導く順に見せる: $D(u_1e_1+u_2e_2,\ v_1e_1+v_2e_2)$ を 4 つに分け、同じものが 2 つ並ぶ項が消え、残りが 1 つにまとまる。ずらし（$v\to v+ku$）で面積が変わらないことも、つかんで見られる。

### DT1 の記録

2026-12-24。枝 `claude/dt1`。

**作ったもの**

- 置換の値（`core/src/permutation.rs`）: $S_n$ の置換を、並び $(\sigma(1),\dots,\sigma(n))$ の**辞書順の番号** 1, …, n! の整数で持つ。計算は組み込みの関数
  `Func::Perm` 1 つ（計算エンジンの文 `@permute(何, n, σ, b)`。σ(b)・符号・積・逆・転倒の数・べき・$S_m\subset S_n$）。番号が整数なので、Σ・Π・∀・∃・集合・個数・＝ は
  今までの道がそのまま答える（厳密値の道・分数の全部の調べも）
- 読み（`core/src/textbook/permutations.rs`）: 対称群は ∈・⊆ の右・個数・それだけの行。置換の文字は、∈ の範囲の中か、置換の値を決めた行の名前。
  名前を付けた置換は、使う行に番号を直に入れる（使った定義に数える）。範囲の無い $\prod_i$・$\prod_{i<j}$・$\{(i,j)\mid i<j,\dots\}$ には、番号の範囲 1, …, n を足す
- 成分（`core/src/textbook/entries.rs`）: 成分で決めた行列・$a_{ij}$ と $A$ の対応・$a_{i\sigma(i)}$・$A_{\hat i\hat j}$・$M_{ij}$・$\varepsilon_{ijk}$・
  大きさが番号で決まる $D_n$。新しい命令は `@matrixof`（読む段で消える）・`@minor`・`{perm}`
- 一般の定義の種類の表（`generic/kinds.rs`）に「行列」を 1 項目。番号が 2 つの成分か小行列に使う引数は、行列を受け取る
- 図（`core/src/views/permutation.rs`）: 置換は上から下への矢印と交わり、置換の集合は小さな図の並び、和の行は駒のマス目・▶・途中の和。⚙「サラスの線」は、
  右に 2 列を足すだけで、もとのマス目は動かない
- 厳密値の道に、行列の成分 $A_{i,j}$（前は「まだ厳密に計算できません」）・小行列・パーマネント・1 × 1 の行列式
- ∀ の文の全部の調べ（`value_logic/finite.rs`）が、番号に ∀ の文字の入った行列の成分・個数の中の「かつ」の入れ子も読む
- 画面: `latex.ts` は $(\dots)_{1\le i,j\le n}$・$[\dots]_{i,j=1}^n$・$\hat1$・範囲の無い $\sum_{i,j,k}$ だけ。キーは「f(x)」の「表・系・行列」の頁の「置換」、サンプル 4 個（ベクトル・行列）

**計画との違い・決めたこと**（決められない所は、おすすめの側にした）

- 置換の値は、一般の定義の種類には足さなかった（種類は「渡した引数の具体化」の表で、置換は整数の値として、ふつうの数の引数で渡せるため）。足した種類は「行列」
- $\sigma=\begin{pmatrix}1&2\\2&1\end{pmatrix}$ は、名前が σ・τ・ρ・μ・ν・η か、どこかの行で sgn・∘・$^{-1}(\cdot)$ に使っていれば置換。$B=\begin{pmatrix}1&2\\2&1\end{pmatrix}$ は行列のまま
- 巡回は、番号の間に空白のある $(1\ 2\ 3)$ だけ。$(123)$ は数。それだけの行の $(1\ 2\ 3)$ も今までどおり数の積
- $M_{ij}$ は小行列**式**（$\det M_{ij}$ と書けば小行列）と読み、行の説明に書く。M を決めた行があればそちら
- 範囲の無い $H_{ij}=\dots$ は、右辺で同じ番号を使う行列 → それを並べた行の範囲 → スライダー n の順に大きさを決める。どれも無ければ書き方を案内する
- 行の説明の「反例: σ = (2 3)」は巡回の書き方
- 図はどれも第 1 象限の 0〜10 に置いた（原点を真ん中にすると、座標軸の目盛りの数が行列の数に重なる）。サラスの線は、数字に重ならないように、マスとマスの間だけに引く
- 番号が 2 つの集合の族 $F_{a,b}=\{\dots\}$・関係の合成 $Q_{ij}=\max_k\min(R_{ik},S_{kj})$・乱数 $\varepsilon_k\sim N(0,1)$ の $\varepsilon_{12}$ は、今までの読みのまま
  （全体のテストが、初めの版の読み違いを見つけた。テストを足した）

**確かめたこと**

- `core/tests/determinant_definition.rs` 16 個（真の例と偽の例を対に）・`core/src/permutation.rs` の中の 3 個・`web/src/lib/latexDeterminant.test.ts`
- サンプルと、テストの中の式の 9,305 行の図と種類の文を変更の前後で比べた（`row_digest`）
- Chrome（ソフトウェアの描画）で、サンプル 4 個を幅 1400 と 390 で撮った。▶ のコマを変える・⚙「サラスの線」を押す前後で、欄・ボタン・画布の位置は変わらない。
  行を順に打つ・スライダー n を動かすと、行列・行列式・項の図・$S_n$ の行がそろって変わる
- $\sum_{\sigma\in S_8}\operatorname{sgn}(\sigma)$（40,320 項）は 0.31 秒（クラウド。`--fast` の WASM）

**手元で見る式**: サンプル「ベクトル・行列」の終わりの 4 個。
`H_{ij}=\frac{1}{i+j-1},\ 1\le i,j\le n`（スライダー n と）・`\sum_{j=1}^{3}(-1)^{1+j}a_{1j}M_{1j}`（行列 A と）・`\forall\sigma,\tau\in S_3,\ \sigma\circ\tau=\tau\circ\sigma`

**足りない口・残したもの**

- 行列は 6 × 6 まで（`linalg::MAX_SIZE`）。$S_7$・$S_8$ の和は、成分を式で決めた関数か、符号だけの和で使える
- 行列の関数の再帰 $D(M)=\sum_j(-1)^{1+j}M_{1j}D(M_{\hat1\hat j})$ は、まだ書けない（一般の定義は、渡すものを変えながら自分を呼ぶ定義を止める）。$D_n$ の漸化式と、$D_n=\det(\dots)_{1\le i,j\le n}$ は書ける
- $\forall\sigma$ の行の ⚙「証拠・反例」の図は、置換では出ない（文の反例だけ）
- 成分に座標のある行列の和は、値の図（曲線）だけで、駒の図は出ない
- 交代群 $A_n$ の記号は、行列の名前と紛れるので読まない（$\{\sigma\in S_n\mid\operatorname{sgn}(\sigma)=1\}$ と書く）

### DT2 の記録

（2026-12-24）

**場所**

- `core/src/judge/matrices.rs`: 行列を動く文。行列の変数を成分の文字に直し、式は今までの展開の段（`expand`）に任せる（行列の定理は 1 つも知らない）。
  範囲は `parser.rs` の `matrix_space`・`square_space` が `ℝ^(r×c)` という名前の集合にする（大きさの文字は、使う所でスライダーの値に）
- `core/src/judge/many.rs`: 文字の多い多項式の条件（行列のことは知らない）。`never`（どの実数でも成り立たないと式の計算で言う）・`holds`（数を入れた真偽。定義されない所は「分からない」）・`somewhere`（成り立つ点を 1 つ）
- `core/src/views/matrix_words.rs`: adj・diag・$I_n$・$O_{m,n}$・ブロック行列・$e^A$・固有方程式の行。厳密値の道は `exact/matrix.rs`（並べ方 `assemble` は共通）
- `core/src/views/coordinate_functions.rs`: $x(r,\theta)=r\cos\theta$ の x を、$\frac{\partial x}{\partial r}$・$\frac{\partial(x,y)}{\partial(r,\theta)}$・$x(2,0)$ でだけ右辺に
- 画面: `latex.ts` の `setRangeEnd`（$M_2(\mathbb R)$ を切らない）・`matrixStatement`（行列を動く文の中で、大文字に $\in\mathbb R$ と書いてあることを残す）・`bareHead`（$\forall r,\theta\in\mathbb R$）。
  サンプルは `samples/views/determinants.ts`（4 個）、キーは「行列」のタブの長押し
- テスト: `core/tests/determinant_theorems.rs` と `core/tests/data/determinants.tsv`・`.txt`、`web/src/lib/latexDeterminants.test.ts`、`judge/many.rs`・`judge/matrices.rs`・`views/matrix_words.rs` の中

**調べる順**（`matrices.rs` の `decide`）

1. 簡単な行列（単位・対角・入れ替え・ずらし・回転・小さい整数）を入れて、例・反例を探す
2. 否定が成り立たないことを、式の計算で言う。否定の中の ∃ は新しい文字、∀ は入れてみる行列（$A^{-1}$・$A^{\mathsf T}$・$\operatorname{adj}A$ とその列・$I$ など）に替える。一部だけ入れても、否定が崩れれば確か
3. 1 次の等式で文字を消し、残りに小さい整数を入れて反例を探す
4. 成分の量化の文にして、今までの判定（`judge::decide`。文字は 18 個まで）へ

- 仮定の等式 $M=N$ には、そこから出る等式（$\det M=\det N$・$XY=cI$ なら $YX=cI$・$XY=M$ なら $\det(X)Y=\operatorname{adj}(X)M$）を添える。これで 3 次の直交行列・$AB=I\Rightarrow BA=I$ が、グレブナー基底の前に決まる
- グラム行列 $\det(A^{\mathsf T}A)\ge0$ は、2 次の文字を選んで $4ac-b^2$ に落とすことをくり返し、平方の形にする（`nonneg`）

**結果**: 答えの表 135 個（真 72・偽 63）が全部合い、「決められません」は 0。最も長い文で 0.2 秒ほど、$\det(AB)=\det A\det B$ は 3 次（文字 18 個）・4 次（32 個）とも 10 ms 以内（ネイティブ。目標は 2 秒）。
無作為な文 160 個のうち 159 個が決まり、否定・行列を入れた文との食い違いは 0。画面では、$n$ のスライダーを 1〜4 に動かしても、幅 1400・390 のどちらでも行の位置は変わらない

**計画との違い**

- 計画は「今の多項式の判定へ渡す」だけだったが、その判定は文字 18 個までで、1 文字ずつ量化を消すので 3 次で式が大きくなりすぎる。先に式の展開で決める `many.rs` を足した（行列の専用の判定ではなく、多項式の条件の判定）
- $v^T$ の $T$ がスライダーのときも、今までどおり転置（README に書いてある決まり。変えていない）
- 決めていない $\lambda$ の $\det(A-\lambda I)=0$ は、真偽でなく「λ = 3、−1 のとき成り立つ」

**見つけて直したもの**: 途中の版で、$\forall A\in\mathbb R^{3\times3}(\det A=0\Leftrightarrow\exists v\ne0\,(Av=0))$（真）に「偽」と答えた。4 の道で、ベクトル $v$ を数のまま渡し、$Av$ が行列の数倍になっていた。
ベクトルも成分に直し、範囲の無い大文字（行列かもしれない）は 4 の道に渡さないようにした。無作為に作った文で、否定・行列を入れた文と答えが食い違わないかを見るテスト（`matrices.rs`）も足した

**残したもの**（どれも「決められません」と答え、違う答えは出さない）

- $e^A$ の入った $\forall$ の文と、3 次以上の数の行列の $\det(e^A)=e^{\operatorname{tr}A}$（値は小数で一致するが、厳密値の道が無いので真と言わない。2 次は厳密に決まる）
- $\det A>0\Rightarrow\exists B\,(B^2=A)$（偽。反例の $A$ に「どの $B$ も違う」と言う道が無い）、3 次のアダマールの不等式
- $\forall A\,(AA^{-1}=I)$ のように、式の値が無い行列のある文は、そう言って決めない（$\det A\ne0\Rightarrow$ を付ければ決まる）
- 固有ベクトル・固有値を動く文（$\exists\lambda\exists v\ne0$ の 3 次）、行列の集合（$\{A\mid\det A=0\}$ と名前を付けたもの）・$GL_n(\mathbb R)$ を範囲に書くこと
- 大きさ $n$ のスライダーで行列そのものを作ること（三重対角の値の並びのサンプルは、1〜6 次を書き並べた。成分で決めた行列は DT1）

**手元で見る式**: サンプルを「行列式」で検索。`\forall A,B\in\mathbb R^{3\times3}(\det(AB)=\det A\det B)`・`\forall A\in\mathbb R^{n\times n}(\det(-A)=-\det A)` と $n$ のスライダー（奇数で真、偶数で偽）

**流したテスト**（2026-12-24）: core の全体 4611 個通過・落ちた 0・飛ばした 126、`npm run check` 誤り 0、`npm test` 196 ファイル通過。サンプルとテストの式 9307 行の前後の比べ（`row_digest`）は、種類の文が時間で変わる 1 行を除いて同じ。
図のハッシュは、前の版どうしを 2 回流しても 163 行が違い、それ以外の行は全部同じ。流していないもの: 時間のテスト（`scripts/timing.mjs`）・`npm run test:gpu`（クラウドに本物の GPU が無い）
