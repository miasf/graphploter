//! 教科書の定義の書き方（文書 34 の NS6・NS7）を、計算エンジンがもう読める文に直す段。
//!
//! 入口は [`open`]: [`crate::generic::open`] の頭で、定義の行の全部とこれから読む行の文を書き直す。どの段も、書いた形から**集合・文を計算して**
//! 今までの形（条件で書いた集合 `⦃k∣…⦄`・関係 `p∼q`・点の引数 `p_(1)`）にするので、∈・⊆・∀・図・名前は今までの道がそのまま答える。
//!
//! | 段 | 書き方 |
//! |---|---|
//! | [`listed_families`] | 番号ごとに 1 行ずつ決めた集合の $\bigcup_{i=1}^3A_i$・$\bigcap_{i\in I}A_i$ |
//! | [`subset_choice`] | $\exists U\subseteq\mathbb R\,(U$ は開集合 $\land\,[0,1)=U\cap[0,2])$ |
//! | [`polar_images`] | 円・円環の上の $\{\operatorname{Log}z\mid\lvert z\rvert=1\}$・$\{\operatorname{Arg}z\mid\dots\}$ |
//! | [`counted_ranges`] | 整数の集合の列 $T_n=\{1,\dots,n\}$ の個数 $\lvert T_n\rvert$（$n$ の値を決めない文） |
//! | [`condition_sets`] | 点を書かない集合 $\{f=0\}\subset\{\lvert f\rvert\le0.3\}$ |
//! | [`endless`] | 終わりの無い列挙 `⦃1,2,3,…⦄`・`⦃…,-1,0,1,…⦄` |
//! | [`empty_index`] | 空の添字の $\prod_{i\in\varnothing}A_i$・有限の添字を動く $\{x\mid\forall i\in I,\ x\in A_i\}$・外の集合を後ろに書いた $\bigcap_{i\in I}A_i$（$X$ の中で） |
//! | [`kernels`] | 写像の値で決めた関係 $x\sim y\iff q(x)=q(y)$ の商（$q$ の像と同じ集まり） |
//! | [`least`] | 始めの元と閉じている演算で作る集合 `@capof ⦃K⊆ℝ∣0∈K, ∀x∈K x+1∈K⦄` |
//! | [`patterns`] | 引数を組で書いた関数 `M((a,b),(c,d))=(…)` |
//! | [`sequences`] | 数列の関係 `(a_(n))∼(b_(n))⇔…` と、数列の集まり `ℚ^(ℕ)` |
//! | [`classes`] | 下付きの無い同値類 `[(1,3)]=[(2,4)]` と、`x≈y⇔…` で決めた関係の `≈` |
//! | [`hypercomplex`] | 二重数 $\mathbb R[\varepsilon]/(\varepsilon^2)$・$\mathbb R[j]/(j^2-1)$・四元数 $\mathbb H$ の中の計算 |
//! | [`quaternion_rows`] | ℍ と書いていない四元数の値の行 $q=\frac{1+j}{\sqrt2}$・$q=\cos\theta+\mathbf n\sin\theta$ に印を付ける（[`crate::high_rows`] が先に呼ぶ） |
//! | [`coproducts`] | 非交和 $\coprod_{i=1}^3A_i$・$A\sqcup B$ |
//! | [`complex_heads`] | 実部と虚部・極形式で決めた複素関数 $f(x+iy)=u+iv$・$f(re^{i\theta})$ |
//! | [`plane_extremes`] | 複素数の円板・円の上の最大・最小 $\max_{\lvert z\rvert\le1}\lvert e^z\rvert$ |
//! | [`periodic_unions`] | 等しい間でくり返す区間の和 $\bigcup_{n\in\mathbb Z}(n,n+1)=\mathbb R\setminus\mathbb Z$ |
//! | [`lettered_unions`] | 端に決めていない文字のある $\bigcap_{\varepsilon>0}(a-\varepsilon,a+\varepsilon)=\{a\}$ |
//! | [`image_intervals`] | 楕円を動く 2 次以上の式の値の集合 $\{xy\mid x^2+y^2\le1\}=[-\frac12,\frac12]$ |
//! | [`relation_rows`] | 整数の関係の合成 $R\circ R=R$・$g\circ f=\operatorname{id}$・$f^{-1}(x)=h(x)$ |
//! | [`plane_letters`] | 範囲を書かない集合の複素数の文字 $\{\bar z\mid|z|<2\}$ |
//! | [`permutations`] | 置換 $\sigma\in S_n$・$\sigma(i)$・$\operatorname{sgn}(\sigma)$ を、辞書順の番号の式に（文書 35 の DT1） |
//! | [`entries`] | 成分で決めた行列 $H_{ij}=\dots$・小行列 $A_{\hat i\hat j}$・$\varepsilon_{ijk}$（文書 35 の DT1） |
//! | [`hulls`] | 点を結ぶ折れ線 $\bigcup_j[p_j,p_{j+1}]$・有限個の点の凸包とその合併 |
//! | [`index_rows`] | 番号と範囲を付けた定義 $x_i=\dots,\ 1\le i\le n$・$T_{ijk}=\dots,\ (i,j,k)\in I^3$ と、その番号 $T_{ljk}$ |
//! | [`iterated`] | 道の反復積分 $S^{12}(X)$・順番のある指数の級数 $I+\int A+\iint AA+\cdots$ |
//! | [`listed`] | 2 点の並びの名前 `L=[A,B]` と、並びの個数 `{length}(L)` |
//! | [`lengths`] | 関数の定義の中の長さ `S(a)=a{lambda}(A)`（積分 ∫_A 1 dx に） |
//! | [`cosets`] | 有限集合を関係で割った商 `D/R`・`D/(∼)` と、代数をイデアルで割った商 `K/I` の類の全部 |
//! | [`quotients`] | 有限集合の商 $A/R$・$A/{\sim}$（文書 36 の RG4） |
//! | [`memberships`] | 商の元としての類 $[2]\in X/{\sim}$（文書 42 の ST7） |
//! | [`pair_classes`] | 2 つ組を並べた関係の類 $[a]_R$（文書 42 の ST7） |
//! | [`point_classes`] | 1 つの文字で決めた関係の、点の類 $[(1,0,0)]=[(-1,0,0)]$（文書 42 の ST7） |
//! | [`gluings`] | 別の行で決めたはり合わせの商 $X/{\sim}$（文書 42 の ST7） |
//! | [`partitions`]・[`descents`] | 分割から決まる関係と、商の写像 $q(x)=[x]$・商の上の写像 $\bar f([x])=f(x)$（文書 42 の ST7） |
//! | [`quantities`] | 直径・集合どうしの距離・振れ幅・関数の内積（文書 36 の RG4） |
//! | [`class_maps`] | 剰余類の群の間の写像 $f:\mathbb Z\to\mathbb Z/n\mathbb Z$ の値・核・像・逆像 |
//! | [`coordinate_rows`] | $x=r\cos\theta$ の行の下の $\frac{\partial(x,y)}{\partial(r,\theta)}$、記号のフーリエ変換 $\mathcal F[f](\xi)$ |
//! | [`ideals`] | 整数の環のイデアル $(4)+(6)=(2)$・$(4)\cap(6)=(12)$ |
//! | [`kernel_ranges`] | 行列の核・像を動く $\forall v\in\ker A$・$\exists y\in\operatorname{im}A$ |
//! | [`polynomial_gcd`] | 多項式の $\gcd(x^2-1,x^3-1)=x-1$・$\operatorname{lcm}$ |
//! | [`letter_measures`] | 文字の入った集合の長さ $\forall a>0\ \mu([0,a])=a$・$\mu(A+t)$・$\mu(cA)$ |
//! | [`residue_sets`] | 剰余の集合 $G=\mathbb Z/n\mathbb Z$ を動く文・部分集合・個数（文書 42 の ST4） |
//! | [`layers`] | 層ケーキの積分 $\int_a^b\mu(\{f>t\})\,dt$（文書 36 の RG4） |
//! | [`restrictions`] | 写像の制限 $g=f|_A$ を、定義域が A の矢印の写像に（文書 42 の ST3） |
//! | [`index_sets`] | 2 重の添字・補集合や像の中の ⋃・⋂ を書き並べる。空の添字（文書 42 の ST2） |
//! | [`chance`] | どの事象・どの確率変数でも成り立つ公式 $P(A\cup B)=\dots$・$V[aX+b]=a^2V[X]$ と、母数が文字の分布の平均・分散 |
//! | [`information`] | エントロピー・相互情報量・KL ダイバージェンスの公式 $I(X;Y)=H(X)-H(X\mid Y)$・$D(P\|Q)\ge0$ |
//! | [`recurrence_claims`] | 漸化式で決めた $T(n)=2T(\frac n2)+n$ の値・一般項・$T(n)=\Theta(n\log n)$ と、文字の残る $y_n=(1+h\lambda)^ny_0$ |
//! | [`open_letters`] | 値の無い文字のある定義 $f(x)=px^3+qx^2+rx+s$ を使う等式 |
//! | [`growth_laws`] | 漸近の記号の残り: $n^2=\Omega(n\log n)$・$\sum_{k=1}^nk=\Theta(n^2)$・$f=O(g),\ g=O(h)\Rightarrow f=O(h)$ |
//! | [`bit_lengths`] | 桁の数 $\lfloor\log_2n\rfloor+1=\lceil\log_2(n+1)\rceil$ |
//! | [`difference_errors`] | 差分・数値積分の公式の誤差 $\frac{f(x+h)-f(x-h)}{2h}=f'(x)+O(h^2)$ |
//! | [`sum_inequalities`] | データと重みの、イェンセンの不等式・ギブスの不等式・項ごとの微分 |
//! | [`written_graphs`] | グラフの次数の和 $\sum_{v\in V}\deg(v)=2\lvert E\rvert$ と、頂点・辺・面の数 |
//! | [`boolean_laws`] | ブール代数の等式 $\overline{A\cdot B}=\overline A+\overline B$ |
//! | [`matrix_norms`] | 決めていない行列のノルムと条件数 $\|AB\|\le\|A\|\|B\|$ |
//! | [`extremum_pairs`] | $\max_x(f(x)+g(x))\le\max_xf(x)+\max_xg(x)$・$\max_y\min_xf(x,y)\le\min_x\max_yf(x,y)$ |
//! | [`logic_equations`] | 命題の記号の等式 $\lnot(a\land b)=\lnot a\lor\lnot b$ と、ビットごとの演算 $5\oplus3=6$ |
//! | [`log_upper`] | 上端が対数の和 $\sum_{k=0}^{\log_2n}\frac n{2^k}=2n-1$ は $n=2^m$ と置く |
//! | [`extremum_laws`] | $\operatorname{argmin}_xf(x)=\operatorname{argmax}_x(-f(x))$ と、文字の残る 2 次式の最小を取る点 |
//! | [`symmetric_terms`] | 条件 $a_{ij}=a_{ji}$ の行の下の、成分の和の等式 |
//! | [`quadratic_gradients`] | 決めていない行列の 2 次式の勾配 $\nabla_x\|Ax-b\|^2=2A^{\mathsf T}(Ax-b)$ |
//! | [`log_conditions`] | 条件の中の対数 $n\ge\log_2\frac{b-a}\varepsilon$ は累乗の条件・$\exists C\,\exists n_0\,\forall n\ge n_0\ f\le Cg$ は $f=O(g)$ |
//! | [`ranged_letters`] | 範囲を後ろか上の行に書いた文字の不等式 $f(\lambda x+(1-\lambda)y)\le\dots\ (0\le\lambda\le1)$ |
//! | [`index_named_arguments`] | 番号の文字を引数にした関数の族 $P_n(k)=k(k-1)^{n-1}$（[`crate::generic::install`] が先に呼ぶ） |
//! | [`claim_lists`] | 所属と包含をコンマで並べた $2\in A,\ 4\notin A$（「かつ」の文） |
//! | [`index_bounds`] | 番号を動く上限・下限の等式 $\sup_{n\in\mathbb N}a_n=1$・$\sup_na_n=1$（集合の形に） |
//! | [`function_conditions`] | 式を決めていない関数の等式を条件にした主張: $f(x+y)=f(x)+f(y)$ の下の $f(0)=0$、$P(x)=(x-a)Q(x)+R$ の下の $P(a)=R$ |
//! | [`angle_letters`] | 三角関数の外に出る角: 範囲の条件の下の角の和の等式 $\alpha+\beta=\frac{3\pi}4$、$0<\theta<\pi$ の下の $\sin\theta>0$ |
//! | [`angle_ranges`] | 象限の条件のある三角関数の値: $\sin\theta=\frac35,\ \frac\pi2<\theta<\pi$ の下の $\cos\theta=-\frac45$ |
//! | [`exponent_equations`] | 指数・対数の等式を条件にした等式: $2^a=5^b=10$ の下の $\frac1a+\frac1b=1$ |
//! | [`sequence_letters`] | 初項・公差などの文字を決めていない数列の等式: $a_n=a+(n-1)d$ の下の $a_{n+1}-a_n=d$・$\sum_{k=1}^na_k$ |
//! | [`quantified_above`] | 係数の条件の下の、$x$ についての主張: $a>0,\ b^2-4ac<0$ の下の $\forall x\ ax^2+bx+c>0$ |
//! | [`induction_axiom`]・[`multinomials`] | 中身を決めていない $P(n)$ の数学的帰納法の原理・多項定理 |
//! | [`vector_points`] | 内分・重心の位置ベクトルの等式 |
//! | [`coefficients`] | 恒等式の係数の比較: $\frac1{x(x+1)}=\frac Ax+\frac B{x+1}$ の $A,B$ と、恒等式の行を条件にした $\alpha+\beta=-\frac ba$ |
//! | [`contracted`] | 範囲を省いた縮約 $\max_kP_kQ_{kj}$・$\bigvee_k(R_{ik}\land S_{kj})$ と、番号 $j$ の残った行 |
//! | [`best_over`] | 集合の上の最大の短い書き方 $\max_Df$ と、最大を取る点の集合の等式 $\operatorname{argmax}_{(x,y)\in D}f=\{P_1,\dots,P_k\}$（∀ の文にして調べる） |
//! | [`components`] | 範囲を省いた成分の番号 $\max_ix_i$・$\sum x_i$・$\exists i$（$x\in\{0,1\}^n$ なら $1\le i\le n$）と、直積の上の最大 |
//! | [`unranged`] | 番号の範囲を書いていないべき級数 $\sum_n\frac{(x-1)^n}{3^n}$ |
//! | [`family_claims`] | 番号つきの関数を決めた後の値の主張 $F_n(1)=1$・族の 1 つの等式 $H_3=\{1,2,3\}$ |
//! | [`derived`] | 導集合 $E'$ と、その定義の式・数直線の集合の $\overline E=E$ |
//! | [`domains`] | 定義域を後ろに書いた関数 $f(x)=\dots,\ x\in\{0,1\}^n$ を場合分けに。その点を動かす文の中の $f(x)$ |
//! | [`paths`] | 別の行で範囲つきで決めた経路の上の積分 $\int_C$ |
//! | [`arc_products`] | 経路の直積の上の積分 $\iint_D\lvert dz\rvert\lvert dw\rvert$ を、経路ごとの積分の入れ子に |
//! | [`spheres`] | 拡張した複素平面の上の写像の宣言 $T\colon\widehat{\mathbb C}\to\widehat{\mathbb C}$（[`crate::generic::install`] が先に呼ぶ） |
//! | [`vector_names`] | 太字の無い行で決めた $F$ を使う $\iint_S\mathbf F\cdot d\mathbf S$ |
//! | [`integral_equations`]・[`fredholm`] | 積分方程式: 上の端が動くものは微分方程式に、両端が決まったものは解いた $u(x)=\dots$ に |
//! | [`solutions`] | 微分方程式の解の値 $u(1)$・$y'(2)$ を、初期条件で決まる解の式に |
//! | [`value_tables`] | 写像の値の行 $f(a)=1$・$f(b)=2$ を 1 つの表に（文書 42 の ST1。[`crate::generic::open`] が文字の元のすぐ後に呼ぶ） |
//! | [`braces`] | 1 つだけの波括弧 $\{x\}$ が集合か小数部分か（文書 42 の D2。読み分けはここだけ） |
//! | [`short_rows`] | 2 つの番号の漸化式・作用素 $D=\frac d{dx}$・離散フーリエ変換・$\min\max$ など、細かい記法の残り（[`crate::generic::open`] が先に呼ぶ） |
//! | [`shorthand`]・[`laws`] | 作用素 $T\sin$・$\{v\mid Bv=0\}$・$w(u,v)=-w(v,u)$・$f\circ g=g\circ f$（文書 42 の ST10。[`crate::generic::open`] が先に呼ぶ） |
//! | [`partial_bounds`] | $\forall N$ の中の $\bigcap_{n=1}^{N}U_n$ を、端の番号の区間に（文書 42 の ST9） |
//! | [`padic`] | $p$ 進の $\lvert x\rvert_p$・$v_p(x)$ を、分数の値と割り切れる条件に（文書 42 の ST9） |
//! | [`unbounded`] | 段の共通部分に付けた名前 $C=\bigcap_nC_n$ を開く（文書 42 の ST9） |
//! | [`tuple_conditions`] | 場合分けの条件 $(x,y)\ne(0,0)$ は $x\ne0\lor y\ne0$ |
//! | [`two_indices`] | 番号 2 つの関数 $\psi_{j,k}(x)$・$B_i^n(t)$・漸化式の $N_{i,p}(t)$・1 つずつ書いた点 $P_{0,1}$・零点 $j_{m,k}$ |
//! | [`densities`] | 決めた測度の $\frac{d\nu}{d\lambda}(2)$・$d\nu=2x\,d\mu$ は密度 |
//! | [`lie_letters`] | ベクトル場 $X$ の $L_X$ はリー微分・関数の $\delta f$ は余微分 |
//! | [`plain_letters`] | 決めていない $H(x)$ は段の関数・引数の名前に使った $e$・$i$ は引数 |
//! | [`principal`] | 主値の名前 $\operatorname{Log}$・$\operatorname{Arg}$（自分で決めた名前なら、その定義） |
//! | [`whole_numbers`] | 最大公約数・約数の条件の文字は整数・床の等式は区間・$\bigcup_nR^n$ は $R^+$・$\left(\frac25\right)$ だけの行 |
//! | [`number_theory`] | 余りの式の像 $\{3^k\bmod11\mid k\in\mathbb N\}$・$2^k\mid30!$・$p\in\mathbb P$・$\operatorname{ord}_{35}(8)$・ルジャンドルの記号の和と積・$[\overline{1,2}]$・$\lvert GL_2(\mathbb F_7)\rvert$・円分多項式 $\Phi_n$ |
//! | [`resultants`] | 終結式 $\operatorname{Res}(f,g)$・判別式 $\operatorname{disc}(f)$ を、係数の文字の式に |
//! | [`set_statements`] | 像の等式 $f(A)=[4,7)$・$\sup f(A)$・$R=R^{-1}$・$\lvert R\circ R\rvert$・演算の中の 1 点の集合 |
//! | [`again`] | もう決めた集合の名前を左に書いた等式 `A=ℕ`（これから読む行だけ） |
//!
//! 書き直しでなく計算の部品: 番号の式の動き（[`growth`]・[`waves`]）と、番号で並べた数の上限・下限（[`terms`]）。
//!
//! - 読んだ規則は、その行の注に出す（[`explain`]）。注は書き直した行の文で覚えるので、使うだけの行には付かない
//! - ほかの行の誤りは、その行を読むときに出す（[`open`] が Err にするのは、これから読む行の誤りだけ）
//! - 読む形が無ければ、字の並びだけ見てすぐ帰る

use std::cell::RefCell;

use crate::eval::Params;

pub(crate) mod figures;
mod again;
mod arc_products;
mod bounded_solutions;
pub(crate) mod class_maps;
pub(crate) mod coordinate_rows;
pub(crate) mod ideals;
pub(crate) mod kernel_ranges;
pub(crate) mod letter_measures;
mod finite_groups;
pub(crate) mod braces;
mod captures;
pub(crate) mod class_sums;
mod classes;
pub(crate) mod column_letters;
mod components;
pub(crate) mod contracted;
mod complex_heads;
mod complex_volumes;
mod coproducts;
mod condition_sets;
mod listed_families;
mod polar_images;
mod subset_choice;
mod counted_ranges;
mod counts;
pub(crate) mod cosets;
pub(crate) mod descents;
mod domains;
mod empty_index;
pub(crate) use empty_index::EMPTY_PRODUCT;
pub(crate) mod endless;
pub(crate) mod family_claims;
pub(crate) mod entries;
pub(crate) mod repeated;
pub(crate) mod growth;
pub(crate) mod fills;
mod fibre_sums;
mod gluings;
pub(crate) mod hypercomplex;
pub(crate) mod quaternion_rows;
pub(crate) mod hulls;
pub(crate) mod index_rows;
pub(crate) mod index_sets;
mod layers;
mod least;
pub(crate) mod chance;
pub(crate) mod jets;
pub(crate) mod motions;
pub(crate) mod boundary_theorems;
mod polynomial_fields;
pub(crate) mod round_regions;
mod claim_lists;
mod index_bounds;
pub(crate) mod letter_rows;
mod lengths;
mod listed;
mod inclusions;
pub(crate) mod inner_products;
mod interval_integrals;
mod least_value;
pub(crate) mod split_integrals;
pub(crate) mod special_rules;
mod special_forms;
pub(crate) mod any_integrals;
pub(crate) mod any_sets;
pub(crate) mod function_norms;
mod operator_norms;
pub(crate) mod information;
pub(crate) mod open_letters;
pub(crate) mod index_named_arguments;
pub(crate) mod ranged_letters;
pub(crate) mod log_conditions;
pub(crate) mod quadratic_gradients;
pub(crate) mod symmetric_terms;
pub(crate) mod extremum_laws;
pub(crate) mod extremum_pairs;
pub(crate) mod log_upper;
pub(crate) mod logic_equations;
pub(crate) mod matrix_norms;
pub(crate) mod boolean_laws;
pub(crate) mod written_graphs;
pub(crate) mod sum_inequalities;
pub(crate) mod bit_lengths;
pub(crate) mod growth_laws;
pub(crate) mod difference_errors;
pub(crate) mod own_rules;
pub(crate) mod recurrence_claims;
mod iterated;
mod kernels;
pub(crate) use kernels::KERNEL;
mod known_names;
mod projections;
mod abbreviations;
mod set_sums;
mod bare_indices;
pub(crate) mod best_over;
mod general_terms;
mod steady_limits;
pub(crate) mod generated_maps;
pub(crate) mod fredholm;
pub(crate) mod integer_counts;
mod integral_equations;
mod operator_families;
mod memberships;
mod map_values;
mod map_words;
pub(crate) mod named_subscripts;
mod angle_ranges;
pub(crate) mod angle_letters;
pub(crate) mod coefficients;
pub(crate) mod exponent_equations;
pub(crate) mod function_conditions;
pub(crate) mod induction_axiom;
pub(crate) mod multinomials;
pub(crate) mod quantified_above;
pub(crate) mod sequence_letters;
pub(crate) mod vector_points;
mod pair_classes;
mod partitions;
mod paths;
pub(crate) mod named_intervals;
mod nearest;
mod nested_bounds;
pub(crate) mod number_theory;
pub(crate) mod padic;
mod partial_bounds;
mod patterns;
pub(crate) mod permutations;
mod densities;
mod unranged;
mod derived;
pub(crate) mod tuple_conditions;
pub(crate) mod two_indices;
mod lie_letters;
mod plain_letters;
mod plane_letters;
mod plane_extremes;
mod periodic_unions;
mod lettered_unions;
mod image_intervals;
mod relation_rows;
mod subset_complements;
pub(crate) mod principal;
mod point_classes;
mod quantities;
mod quotients;
mod reciprocals;
mod residue_sets;
pub(crate) mod root_counts;
pub(crate) use residue_sets::{residues, NOTE as CLASSES};
mod restrictions;
mod ring_names;
pub(crate) mod related_things;
mod polynomial_gcd;
pub(crate) mod resultants;
pub(crate) mod given_equations;
mod given_rows;
pub(crate) mod roles;
// 体・楕円関数・位相の、文字のままの公式（入口は early_laws.rs）
pub(crate) mod early_laws;
mod field_letters;
mod fixed_points;
mod function_fields;
mod jacobi_laws;
mod number_fields;
mod wp_laws;
pub(crate) mod characteristic;
pub(crate) mod closures;
pub(crate) mod family_laws;
pub(crate) mod first_order;
pub(crate) mod listed_equalities;
pub(crate) mod omitted_all;
mod sample_means;
pub(crate) mod samples;
pub(crate) mod bare_bounds;
pub(crate) mod function_laws;
pub(crate) mod mean_values;
pub(crate) mod sequence_laws;
pub(crate) mod set_sizes;
pub(crate) mod spaces;
pub(crate) mod accumulation;
pub(crate) mod well_defined;
pub(crate) mod angle_equations;
pub(crate) mod above;
pub(crate) mod any_group;
pub(crate) mod any_ring;
pub(crate) mod element_orders;
pub(crate) mod predicate_steps;
pub(crate) mod whole_claims;
pub(crate) mod indexed_claims;
pub(crate) mod group_theorems;
pub(crate) mod letter_orders;
pub(crate) mod graph_counts;
pub(crate) mod number_names;
pub(crate) mod dimension_rows;
mod foreign;
pub(crate) mod orthogonal_forms;
pub(crate) mod matrix_rules;
// 行で決めていない [A,B]・A'・A⁺・R(θ)・g_a と、点 A(1,2)・平行（入口は generic.rs）
pub(crate) mod matrix_notations;
pub(crate) mod parallel_vectors;
pub(crate) mod pseudo_inverses;
pub(crate) mod rotations;
pub(crate) mod subscripted_maps;
pub(crate) mod written_points;
pub(crate) mod vector_heads;
pub(crate) mod vector_rules;
pub(crate) mod letter_conditions;
pub(crate) mod beta_letter;
mod sequences;
mod set_statements;
pub(crate) mod terms;
pub(crate) mod value_tables;
mod lattices;
mod laws;
pub(crate) mod shorthand;
pub(crate) mod short_rows;
pub(crate) mod solutions;
pub(crate) mod spheres;
mod block_literals;
mod settled_cases;
pub(crate) mod tensor_identities;
mod vector_names;
mod unbounded;
pub(crate) mod waves;
mod whole_numbers;
mod zero_based;

pub(crate) use sequences::Role;

/// 書き直した文（変わらなければ None）
pub(crate) type Read = Result<Option<String>, String>;

/// 式の一覧から分かること
pub(crate) struct Sheet<'a> {
    pub params: &'a Params,
    /// 式の一覧の行の全部（定義と、これから読む行）
    pub lines: Vec<String>,
    /// そのうち、定義として渡された行
    pub others: Vec<String>,
    /// 置換の名前（初めに使うときに 1 回だけ読む）
    permutations: std::cell::OnceCell<permutations::Names>,
    /// 行列の名前と、成分の決め方
    entries: std::cell::OnceCell<entries::Tables>,
    /// 番号と範囲を付けた定義の行
    families: std::cell::OnceCell<index_rows::Table>,
    /// 関数の定義の行の、引数と右辺
    functions: std::cell::OnceCell<std::collections::HashMap<String, (Vec<String>, String)>>,
    /// 定義をたどると自分に戻る名前
    returning: std::cell::OnceCell<std::collections::BTreeSet<String>>,
}

/// 書き直しの段（上から順に掛ける）。`Vec` には行の注を足す
type Step = fn(&str, &Sheet, &mut Vec<String>) -> Read;
const STEPS: &[Step] = &[index_bounds::read, claim_lists::read, plane_extremes::read, periodic_unions::read, lettered_unions::read, image_intervals::read, relation_rows::read, classes::as_sets, endless::sequence, condition_sets::read, counted_ranges::read, listed_families::read, subset_choice::read, polar_images::read, bare_indices::read, bounded_solutions::read, finite_groups::read, complex_volumes::read, empty_index::read, map_words::read, sample_means::read, fibre_sums::read, iterated::read, kernels::read, set_statements::read, set_sums::read, best_over::read, abbreviations::read, projections::read, figures::read, known_names::read, root_counts::read, reciprocals::read, map_values::read, generated_maps::read, ring_names::read, related_things::read, crate::views::numbers::extensions::statement, crate::views::numbers::elements::read, integral_equations::read, fredholm::read, nested_bounds::read, crate::views::function_spaces::integrable, inclusions::read, zero_based::read, column_letters::read, plain_letters::steps, number_theory::read, whole_numbers::read, polynomial_gcd::read, resultants::read, contracted::read, index_rows::read, captures::read, family_claims::read, derived::read, components::read, unranged::read, lattices::read, hypercomplex::read, complex_heads::read, plane_letters::read, subset_complements::read, coproducts::read, counts::read, unbounded::ordinals, gluings::read, partitions::read, quotients::read, descents::read, memberships::read, permutations::read, fills::read, hulls::read, nearest::read, entries::read, crate::derivatives::numbered::read, classes::approx, endless::read, least::read, patterns::read, sequences::read, residue_sets::read, point_classes::read, class_sums::read, classes::read, pair_classes::read, listed::read, lengths::read, quantities::read, layers::read, cosets::read, restrictions::read, index_sets::read, partial_bounds::read, unbounded::read, padic::read, vector_names::read, arc_products::read, paths::read, domains::read, solutions::read, steady_limits::read, general_terms::read];
/// これから読む行だけに掛ける段
const ROW_STEPS: &[Step] = &[again::read, letter_rows::read, descents::used];

thread_local! {
    /// 書き直した行の文と、その注
    static NOTES: RefCell<Vec<(String, Vec<String>)>> = const { RefCell::new(Vec::new()) };
    /// 書き直した行の文と、文に残っていない、使った定義の名前
    static USED: RefCell<Vec<(String, Vec<String>)>> = const { RefCell::new(Vec::new()) };
    /// 数列の行の、書き直した文と役目
    static ROLES: RefCell<Vec<(String, Role)>> = const { RefCell::new(Vec::new()) };
}

/// 注の頭に付ける印: ほかの段が行をさらに書き直しても、引き継ぐ注（画面には出さない）
pub(crate) const OWN: char = '\u{2060}';

/// 書き直した行 `from` を、後の段が `to` に替えたとき、印のある注と、使った名前・商の上の写像を引き継ぐ
pub(crate) fn follow(from: &[String], to: &[String]) {
    for (a, b) in from.iter().zip(to).filter(|(a, b)| a.trim() != b.trim()) {
        let notes: Vec<String> = NOTES.with(|n| n.borrow().iter().filter(|x| x.0 == a.trim()).flat_map(|x| x.1.clone()).filter(|t| t.starts_with(OWN)).collect());
        if notes.is_empty() {
            continue;
        }
        NOTES.with(|n| n.borrow_mut().push((b.trim().into(), notes)));
        carry(a, b);
        descents::follow(a, b);
    }
}

/// 書き直して文から消えた定義の名前（その定義が変わったら、行を計算し直すため）
pub(crate) fn depends(line: &str, names: Vec<String>) {
    USED.with(|u| u.borrow_mut().push((line.trim().into(), names)));
}

/// 文 `from` で覚えた名前を、その文を入れた行 `to` でも使う
pub(crate) fn carry(from: &str, to: &str) {
    USED.with(|u| {
        let mut u = u.borrow_mut();
        let names: Vec<String> = u.iter().filter(|x| x.0 == from.trim()).flat_map(|x| x.1.clone()).collect();
        if !names.is_empty() {
            u.push((to.trim().into(), names));
        }
    });
}

/// 数列の行の役目を覚える
fn play(line: &str, role: Role) {
    ROLES.with(|r| r.borrow_mut().push((line.trim().into(), role)));
}

/// 行の文の役目（数列の行でなければ None）
pub(crate) fn role(source: &str) -> Option<Role> {
    ROLES.with(|r| r.borrow().iter().find(|x| x.0 == source.trim()).map(|x| x.1.clone()))
}

/// 式の一覧の行 `src`（改行区切り）とこれから読む行 `rows` を書き直す。返すのは書き直した `src`（変わらなければ None）
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Read {
    NOTES.with(|n| n.borrow_mut().clear());
    ROLES.with(|r| r.borrow_mut().clear());
    USED.with(|u| u.borrow_mut().clear());
    crate::derivatives::subgradient::forget();
    permutations::forget();
    entries::forget();
    index_rows::forget();
    cosets::forget();
    descents::forget();
    // 先に開いた短い書き方の注と、文から消えた名前
    for (r, t) in rows.iter().zip(shorthand::take()) {
        if !t.notes.is_empty() {
            NOTES.with(|n| n.borrow_mut().push((r.trim().into(), t.notes)));
        }
        if !t.names.is_empty() {
            depends(r, t.names);
        }
    }
    for (row, notes, names) in crate::derivatives::told(rows) {
        NOTES.with(|n| n.borrow_mut().push((row.clone(), notes)));
        depends(&row, names);
    }
    // 複素解析の行を先に開いた注と、使った名前
    for r in rows.iter() {
        if let Some(t) = crate::complex_rows::told(r) {
            NOTES.with(|n| n.borrow_mut().push((r.trim().into(), t.notes)));
            depends(r, t.names);
        }
    }
    // 規則の式に直した数列の行 a_n=1,2,4,8,… の注
    for r in rows.iter() {
        let notes = endless::told(r);
        if !notes.is_empty() {
            NOTES.with(|n| n.borrow_mut().push((r.trim().into(), notes)));
        }
    }
    principal::remember(src.lines().chain(rows.iter().map(String::as_str)), params);
    let mut now: Option<Vec<String>> = None;
    // 大きさが文字の行列（文書 37 の LN2）
    let listed: Vec<String> = src.lines().map(|l| l.trim().to_string()).collect();
    let before: Vec<String> = rows.to_vec();
    if let Some((lines, used)) = crate::family::open(&listed, rows, params)? {
        now = Some(lines);
        for (old, new) in before.iter().zip(rows.iter()).filter(|(old, new)| old != new) {
            remember(old.trim(), new, Vec::new());
            depends(new, used.clone());
        }
    }
    // 番号 2 つの関数 ψ_{j,k}(x)・B_i^n(t) と、1 つずつ書いた点 P_{0,1}
    if let Some(lines) = two_indices::open(now.as_deref().unwrap_or(&listed), rows, params)? {
        now = Some(lines);
    }
    // 引数の名前の e・i と、定義の中の段の関数 H(x)
    let mut changed = now.is_some();
    let mut lines: Vec<String> = now.take().unwrap_or(listed);
    for (step, with_rows) in [(crate::derivatives::repeated::read as Step, true), (plain_letters::arguments, true), (plain_letters::steps, false), (crate::derivatives::fields::read, true), (crate::derivatives::spectral::letters, true), (crate::derivatives::measures::letters, true)] {
        let sheet = Sheet::new(params, &lines, rows);
        for l in lines.iter_mut() {
            if let Some(t) = step(l, &sheet, &mut Vec::new())? {
                remember(l, &t, Vec::new());
                *l = t;
                changed = true;
            }
        }
        if with_rows {
            step_rows(step, &sheet, rows)?;
        }
    }
    // 微分の書き方（文書 41 の CG2）。値の行の計算は重いことがあるので、ほかの行は定義の行だけ開く
    {
        let sheet = Sheet::new(params, &lines, rows);
        for l in lines.iter_mut() {
            let mut notes = Vec::new();
            if let Ok(Some(t)) = crate::derivatives::read_line(l, &sheet, &mut notes) {
                remember(l, &t, notes);
                *l = t;
                changed = true;
            }
        }
        for step in [crate::derivatives::notations::read, lie_letters::read, densities::read, crate::derivatives::measures::ratios, crate::derivatives::measures::intervals, crate::derivatives::spectral::closed, crate::derivatives::read] {
            step_rows(step, &sheet, rows)?;
        }
        if changed {
            now = Some(lines);
        }
    }
    let mut lines: Vec<String> = now.take().unwrap_or_else(|| src.lines().map(|l| l.trim().to_string()).collect());
    // 一覧の写しと、そこから作る表（関数・成分・番号の定義）は、どれかの行が変わるまで、次の段でもそのまま使う
    // （段は 100 を超え、ほとんどの段はどの行も変えない）
    let mut held: Option<Sheet> = None;
    for step in STEPS {
        let sheet = held.take().unwrap_or_else(|| Sheet::new(params, &lines, rows));
        let mut moved = false;
        for l in lines.iter_mut() {
            let mut notes = Vec::new();
            if let Ok(Some(t)) = step(l, &sheet, &mut notes) {
                remember(l, &t, notes);
                moved |= *l != t;
                *l = t;
            }
        }
        let before = rows.to_vec();
        step_rows(*step, &sheet, rows)?;
        held = (!moved && before == rows).then_some(sheet);
    }
    let sheet = held.take().unwrap_or_else(|| Sheet::new(params, &lines, rows));
    let mut now = Some(lines);
    let before: Vec<String> = rows.iter().map(|r| r.trim().to_string()).collect();
    for step in ROW_STEPS {
        step_rows(*step, &sheet, rows)?;
    }
    // 定義でなくなった行は、定義の一覧からも外す
    for old in before.iter().zip(rows.iter()).filter(|(old, new)| old != new).map(|p| p.0) {
        now.as_mut().into_iter().for_each(|l| l.retain(|x| x != old));
    }
    // 有限の位相の行 (X,T)・f:(X,S)→(Y,T)（文書 42 の ST6）
    crate::views::finite_topology::remember(&Sheet::new(params, now.as_deref().unwrap_or_default(), rows).lines);
    Ok(now.map(|l| l.join("\n")).filter(|t| t != src))
}

impl<'a> Sheet<'a> {
    pub(crate) fn new(params: &'a Params, others: &[String], rows: &[String]) -> Sheet<'a> {
        Sheet { params, lines: others.iter().map(String::as_str).chain(rows.iter().map(|r| r.trim())).map(String::from).collect(), others: others.to_vec(), permutations: std::cell::OnceCell::new(), entries: std::cell::OnceCell::new(), families: std::cell::OnceCell::new(), functions: std::cell::OnceCell::new(), returning: std::cell::OnceCell::new() }
    }

    /// 一覧の行が名前 `n` を、数でないもの（演算 $D=\frac d{dx}$・$D(f)=f'$、行列、組、集合）に決めているか
    pub(crate) fn names(&self, n: &str) -> bool {
        self.lines.iter().any(|l| crate::generic::left_name(l).is_some_and(|m| m == n) && l.split_once('=').is_some_and(|(_, r)| r.contains(['@', '⟦', '⦃', '[', ',', '\''])))
    }

    /// 一覧の行 `n(x)=…` が関数 `n` を決めているか（$d(x)=\dots$ の d は係数でない）
    pub(crate) fn applies(&self, n: &str) -> bool {
        self.lines.iter().any(|l| crate::parser::definition_head(l).is_some_and(|h| h.0 == n))
    }

    /// 名前の定義をたどると自分に戻るか（[`crate::self_calls`]）。戻る名前は、式に開かない
    pub(crate) fn returns(&self, name: &str) -> bool {
        self.returning.get_or_init(|| crate::self_calls::names(&self.lines)).contains(name)
    }

    /// 関数の定義の行の表
    pub(crate) fn functions(&self) -> &std::collections::HashMap<String, (Vec<String>, String)> {
        self.functions.get_or_init(|| crate::derivatives::functions(&self.lines))
    }

    fn families(&self) -> &index_rows::Table {
        self.families.get_or_init(|| index_rows::Table::read(self))
    }

    fn entries(&self) -> &entries::Tables {
        self.entries.get_or_init(|| entries::Tables::read(self))
    }

    fn permutations(&self) -> &permutations::Names {
        self.permutations.get_or_init(|| permutations::Names::read(self))
    }
}

/// はり合わせの商 `X/(∼)` の、曲面の分類（円なら Some(None)）。同一視の行は一覧から探す。読めない・描けない商は None
pub(crate) fn glued(text: &str, params: &Params, src: &str, lines: &[String]) -> Option<Option<crate::topology::Glued>> {
    let others: Vec<String> = src.lines().map(|l| l.trim().to_string()).collect();
    let rows: Vec<String> = lines.iter().filter(|l| !others.contains(l)).cloned().collect();
    let opened = gluings::read(text, &Sheet::new(params, &others, &rows), &mut Vec::new()).ok()?;
    crate::views::quotient::surface_of(opened.as_deref().unwrap_or(text), params)
}

fn step_rows(step: Step, sheet: &Sheet, rows: &mut [String]) -> Result<(), String> {
    for r in rows.iter_mut() {
        let mut notes = Vec::new();
        if let Some(t) = step(r.trim(), sheet, &mut notes)? {
            remember(r.trim(), &t, notes);
            *r = t;
        }
    }
    Ok(())
}

/// `new` に書き直した行の注（前の段の注も引き継ぐ）
pub(crate) fn remember(old: &str, new: &str, mut notes: Vec<String>) {
    USED.with(|u| {
        let mut u = u.borrow_mut();
        let before: Vec<String> = u.iter().filter(|x| x.0 == old.trim()).flat_map(|x| x.1.clone()).collect();
        if !before.is_empty() && old.trim() != new.trim() {
            u.push((new.trim().into(), before));
        }
    });
    NOTES.with(|n| {
        let mut n = n.borrow_mut();
        if let Some((_, before)) = n.iter().find(|x| x.0 == old) {
            notes = before.iter().cloned().chain(notes).collect();
        }
        if !notes.is_empty() && !n.iter().any(|x| x.0 == new) {
            n.push((new.into(), notes));
        }
    });
}

/// 行の文が、後の段で `new` に変わった（注と使った名前を引き継ぐ）
pub(crate) fn follow_row(old: &str, new: &str) {
    if old != new.trim() {
        remember(old, new.trim(), Vec::new());
    }
}

/// ほかの段（[`crate::generic`]）が読んだ規則を、その行の注に足す
pub(crate) fn tell(line: &str, note: &str) {
    NOTES.with(|n| {
        let mut n = n.borrow_mut();
        match n.iter_mut().find(|x| x.0 == line.trim()) {
            Some(x) if x.1.iter().any(|t| t == note) => {}
            Some(x) => x.1.push(note.into()),
            None => n.push((line.trim().into(), vec![note.into()])),
        }
    });
}

/// 名前 `name` の経路の、点の式・媒介変数・範囲の両端（範囲が無く、0〜2π で 1 周して戻る道なら、その範囲）
pub(crate) fn declared_path(name: &str, sheet: &Sheet) -> Option<(String, String, String, String)> {
    paths::ends(name, sheet)
}

/// 微分方程式の行の、文字を y と x にそろえた文・名前の組・独立変数
pub(crate) fn ode_shape(line: &str, sheet: &Sheet) -> Option<(String, Vec<(String, String)>, String)> {
    solutions::letters(line, sheet)
}

/// 書き直した行か（終わりの無い列挙・作られる集合）
fn rewritten(line: &str) -> bool {
    NOTES.with(|n| n.borrow().iter().any(|x| x.0 == line))
}

/// 行を読んだ後に、その行の注を付ける
pub(crate) fn explain(source: &str) {
    crate::numbered::explain_sizes(source);
    USED.with(|u| {
        for (_, names) in u.borrow().iter().filter(|x| x.0 == source.trim()) {
            let (params, defs): (Vec<String>, Vec<String>) = names.iter().cloned().partition(|n| crate::expand::is_slider(n));
            crate::expand::note_params(&params);
            defs.iter().for_each(|n| crate::expand::note_used(n));
        }
    });
    NOTES.with(|n| {
        for (_, notes) in n.borrow().iter().filter(|x| x.0 == source.trim()) {
            notes.iter().map(|t| t.trim_start_matches(OWN)).filter(|t| !t.is_empty()).for_each(crate::expand::add_note);
        }
    });
}

/// 書き直した集合で動かす文字。行の中・スライダー・ほかの行の名前と重ならないもの
fn letter(sheet: &Sheet, busy: &str) -> String {
    let taken = |l: &str| {
        busy.contains(l) || sheet.params.contains_key(l) || sheet.lines.iter().any(|x| x.split(['=', '(', '∼', '⇔']).next().is_some_and(|h| h.trim() == l))
    };
    ["k", "j", "m", "n", "l", "q", "s"].into_iter().find(|l| !taken(l)).map_or_else(|| "{rank}".into(), String::from)
}
