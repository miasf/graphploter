# 計画: 分割・代表点・リーマン和と、測度・ルベーグ積分（文書 28）

> この文書の群・欄の名前は、2026-12-25 の分け直しの前のもの。今の欄は [文書 38](plan-sample-regroup.md) の「5. 旧い欄と新しい欄の対応」で引く

利用者の頼み（2026-12-22）: 「リーマン和 $R(f,\Delta,\zeta)$ の形を実装し、代表点の選び方を自由に決めて極限の値を見る」「極限は
$\lvert\Delta\rvert\to0$・$d(\Delta)\to0$ の表記そのものを一般にやれるように」「代表点は、ただの $f(\zeta)$・$f(\zeta_k)$ でも、規則または（有限なら）手で範囲の中から選べるように」
「ルベーグ積分も、測度単体やその関連を入れて本当の意味で実装」「足す機能・読み方は積分以外でも使えるように」「それ系のサンプルも変更・追加」。

**この文書の芯**: 積分専用の命令を作らない。次の 4 つを**値**（ほかの行・ほかの式で使えるもの）として足し、リーマン和もルベーグ積分も、その組み合わせで書けるようにする。

| 値 | 書き方 | 積分以外での使い道 |
|---|---|---|
| **分割** $\Delta$ | `Δ=[0,0.3,0.5,1]`・$0=x_0<x_1<\cdots<x_n=1$・$x_k=\frac kn$ | 補間の節点・オイラー法の刻み・ヒストグラムの束・値域の刻み |
| **選んだ元** $\zeta$ | $\zeta_k\in[x_{k-1},x_k]$・$c\in[0,1]$・$P\in\{(x,y)\mid x^2+y^2=1\}$ | 平均値の定理の $c$・円の上だけを動く点・集合の代表元・標本点 |
| **測度** $\mu$ | $\mu=2\lambda+3\delta_1$・$d\mu=e^{-x}dx$・$\mu=f_*\lambda$ | 長さ・面積・個数・確率・質量の分布 |
| **量が近づく極限** | $\lim_{\lvert\Delta\rvert\to0}$・$\lim_{a_n\to0}$・$\lim_{\lVert x\rVert\to\infty}$ | 数列・多変数・刻み幅 $h\to0$ の収束 |

## 0. 進み具合

| ステップ | 状態 | メモ |
|---|---|---|
| RL0 | 済み | 分割の値・読み・4 つの空の形。文の表は記録「RL0」。後の作業者は `parser/notation.rs`・`latex.ts` を触らずに、自分のファイルの関数の中身を書く |
| RL1 | 済み（2026-12-22、`claude/rl1`） | 選んだ元 $c\in A$・$\zeta_k\in[x_{k-1},x_k]$、選び方 11 通り、余った番号 $k$ を並べる、任意の選び方の範囲と $\sup_\zeta$。RL4 が引く入口は記録「RL1」 |
| RL2 | 済み | 測度の値・集合の大きさ・逆像・外測度・容積・集合の上極限と下極限と、その絵。RL5 が使う入口は記録「RL2」 |
| RL3 | 済み（2026-12-22、`claude/rl3`） | 数・点・数列の番号。広がり・判定・パネル・図は、分割（RL6）が `Nearby` を 1 つ足せば使える形 |
| RL4 | 済み（2026-12-22、`claude/rl4`・`claude/rl4b`） | リーマン和と本来の形: 済み（$R$・上の和・下の和の値と絵、本来の形を出す・入れる、任意の $\zeta$ の範囲と判定。RL6・RL9 が引く入口は記録「RL4」）。2.7a の道具（上積分・振れ幅・変動・スティルチェス・判定）: 済み（記録「RL4b」） |
| RL5 | 済み（2026-12-22、`claude/rl5`） | $\int_Af\,d\mu$（正の部分・負の部分）・$dx$ と $d\lambda$ の違い・a.e.・$L^p$・ess sup・$D_f$・集合の上だけの塗り。RL7 が引く入口は記録「RL5」 |
| RL6 | 済み（2026-12-23、`claude/rl6`） | $\lvert\Delta\rvert\to0$ の 2 段の答え・積分の形と厳密値・帯と短冊の ▶、番号で変わる分割の $\lim_{n\to\infty}$。RL9 がつなぐ口は記録「RL6」 |
| RL7 | 済み（2026-12-23、`claude/rl7`） | 値域を刻む和と絵・式で書いた単関数の和・層の積み重ね $\mu(\{f>t\})$・収束の種類の表・サンプル 4 個 |
| RL8 | 済み（2026-12-23） | サンプルの書き直し 19 個と足した 2 個・キーの長押し 22 個・README。数と見つけたことは記録「RL8」 |
| RL9 | 済み（2026-12-23、`claude/rl9`） | $n$ 重・線・面・流束・$m$ 次元。写像 $\Phi$ と箱の分割の 1 つの作り。∫ の行を和の行にするボタンも。RL6 がつなぐ入口は記録「RL9」 |

### 記録（計画との違い・足りない口・測った数）

#### RL0

2026-12-22、枝 `claude/rl0`。

**決めた読み方**（計画の 2.2 との違いもここ）

- `latex.ts` は、図の中に Δ の行があるかを見ない。$\Delta$ を名前にするのは、**掛かる相手が後ろに無い所**（`)`・`,`・`|`・`=`・`:`・`→`・式の終わりなど）だけ。
  この位置の $\Delta$ は今まで必ず誤りだったので、読みが変わる式は無い。相手のある $\Delta u$・$\Delta_xf$ の文は 1 文字も変わらない。
  Δ を決める行があるかは**計算エンジン**が見て、無ければ「Δ を決める行がありません」と誤りにする（どの行を足し引きしても、文の作り直しが要らない。`App.svelte` に状態を増やさずに済む）
- $\Delta x_k$ の文は今までどおり `@lap x_(k)`。$x$ が分割の点の文字のときだけ、解析器が幅（`nodewidth`）にする
- $d\mu$ は、範囲が平面の集合・名前のときは今までの面積 `{d_A}` に印 `{by_mu}` を足した文にする。測度 μ の行（`Claim::marks` の `mu%measure`）が無い図では、解析器が印を捨てる（節は前とまったく同じ）
- 行 $0=x_0<x_1<x_2<1$ の分割の名前は Δ。点の文字は、鎖に書いた文字（$y_0<\cdots$ なら $y$）、書いていなければ $x$。分割が 2 つ以上あって文字も書いていなければ、名前がちょうど Δ のもの、それも無ければ誤り
- 決めていない $n$ が区間の数になるのは、$\sum_{k=1}^n$ の端（中身が分割の点・幅を使うとき）・$x_n$・$\Delta x_n$ の番号・行 `n` だけ。$S_n=\sum_{k=1}^n\cdots$ の行の $n$ は項の番号のまま

**計算エンジンに届く文と、命令の引数**（空白は除いてある。集合の引数は `Expr::Cond(Formula::Set(…))`、省いた引数は `Expr::Text("")`。
解析器は `core/src/parser/notation.rs`、命令の表は `core/src/views/mod.rs` の `CALLS`・`SIGNS`・`BINDERS`・`PREFIXES`）

| 書き方 | 届く文 | 命令（ファイル）と引数 |
|---|---|---|
| $\Delta=[0,0.3,1]$・$\Delta_1=[\ldots]$ | `{Delta}=[0,0.3,1]`・`{Delta}_1=[…]` | 行（`partition::claim`）。名前は `Delta`・`Delta1` |
| $\Delta=\{x_k\}_{k=0}^n$ | `{Delta}=@nodes(x_(k),k,0,n)` | 同上（式の中の `@nodes` は値の並び） |
| $0=x_0<x_1<x_2<1$・$\Delta:a=x_0<\cdots<x_n=b$ | `0=x_0<x_1<x_2<1`・`{Delta}:a=x_0<…<x_(n)=b` | 同上（名前は `Delta`） |
| $P=\operatorname{partition}([0,1],n)$・$\Delta_n=\ldots$ | `P={partition}([0,1],n)`・`{Delta}_(n)={partition}([0,1],n)` | 同上（$\Delta_n$ は番号で変わる分割。$\Delta_4$ は `{Delta}_4`） |
| $x_k$・$x_2$・$\Delta x_k$ | `x_(k)`・`x_2`・`@lap x_(k)` | 値（`partition::node`・`nodewidth`） |
| $\lvert\Delta\rvert$・$\lVert\Delta\rVert$・$d(\Delta)$・$\operatorname{mesh}(\Delta)$・$\max_k\Delta x_k$ | `abs({Delta})`・`@norm({Delta})`・`d({Delta})`・`{mesh}({Delta})`・`@mesh(x)` | `mesh`（分割） |
| $R(f,\Delta,\zeta)$・$S(f,\Delta,\zeta)$・$R(f,\Delta,\zeta;g)$ | `R(f,{Delta},{zeta})`・`R(f,{Delta},{zeta};g)` | `rsum`（riemann）: 名前, f, Δ, ζ, g |
| $U(f,\Delta)$・$S(f,\Delta)$・$\overline S(f,\Delta)$ | `U(f,{Delta})`・`conj(S)(f,{Delta})` | `upsum`: 名前（`U`・`S`・`bar_S`）, f, Δ |
| $L(f,\Delta)$・$s(f,\Delta)$・$\underline S(f,\Delta)$ | `L(f,{Delta})`・`{under_S}(f,{Delta})` | `downsum`: 名前, f, Δ |
| $\overline{\int_a^b}f\,dx$・$\overline{\int}_a^b$・$\underline{\int_a^b}f\,dx$ | `@upint(x,a,b)(f)`・`@lowint(x,a,b)(f)` | `upint`・`lowint`: x, a, b, f（$dg(x)$ なら組 (f, g(x))） |
| $\inf_\Delta U(f,\Delta)$・$\sup_\Delta L(f,\Delta)$ | `@infpart U(f,{Delta})`・`@suppart L(f,{Delta})` | `infpart`・`suppart`: 和の式 |
| $\int_0^1x\,d(x^2)$・$\int_a^bf(x)\,dg(x)$・$d\lfloor x\rfloor$ | `@stieltjes(x,0,1)(x,x^(2))` | `stieltjes`: x, a, b, 組 (f, g) |
| $\int_a^bf\,dg$ | `@int(g,a,b)(f)`（今までどおり） | g が関数の定義で中身に数の g が無ければ、解析器が `stieltjes` にする（g は f・g・h・F・G・H） |
| $V_a^b(f)$・$\int_a^b\lvert df\rvert$ | `V_(a)^(b)(f)`・`@variation(f,a,b)` | `variation`: f, a, b |
| $\omega_f([a,b])$・$\omega_f(x)$ | `{omega}_(f)([a,b])`・`{omega}_(f)(x)` | `oscillation`: f, 集合か点 |
| $c\in A$・$\zeta_k\in[x_{k-1},x_k]$ | `c∈A`・`{zeta}_(k)∈[x_(k-1),x_(k)]` | 行（`choice::claim`・`choice::row`） |
| $\mu(A)$・$\lambda([0,2]\cup[3,4])$・$\mu(\{0\})$・$\#A$ | `mu(A)`・`{lambda}([0,2]∪[3,4])`・`mu(⦃0⦄)`・`{count}(A)` | `measure`（measure）: 測度の式, 集合 |
| $\mu^*(A)$・$\mu_*(A)$ | `mu^(∗)(A)`・`{mu}_(*)(A)` | `outermeasure`・`innermeasure`: 測度の名前, 集合 |
| $\overline J(A)$・$\underline J(A)$・$\operatorname{outercontent}(A)$ | `conj(J)(A)`・`{under_J}(A)`・`{outercontent}(A)` | `outercontent`・`innercontent`: 集合 |
| $\lvert A\rvert$・$\operatorname{length}(A)$・$\operatorname{area}(A)$・$\operatorname{volume}(A)$ | `abs(A)`・`{length}(A)`・… | `size`・`length`・`area`・`volume`: 集合（$\lvert A\rvert$ は、条件・区間で決めた集合だけ。`A=\{3,4\}` は今までどおりベクトルの大きさ） |
| $\mu=2\lambda+3\delta_1$・$d\mu=e^{-x}dx$・$\mu((a,b])=F(b)-F(a)$ | `mu=2{lambda}+3{delta}_1`・`d mu=e^(-x)dx`・`mu((a,b])=F(b)-F(a)` | 行（`measure::claim`） |
| $\delta_a$・$\delta_{1/n}$・$\delta_{(0,1)}$（$\delta_1$ は `{delta}_1`） | `@pointmass(a)`・`@pointmass(1/n)`・`@pointmass((0,1))` | `pointmass`: 点。**$\delta_x f$・$\delta_{ij}$ は今までどおり** |
| $f_*\mu$・$\mu\circ f^{-1}$・$\mu\vert_A$・$\mu\times\nu$ | `f_(*)mu`・`mu∘f^(-1)`・`@restrict(mu,A)`・`mu×nu` | `pushforward`: f, 測度／今までの合成・外積の節／`restrict`: 測度, 集合 |
| $f^{-1}(B)$・$f^{-1}([1,4])$ | `f^(-1)(B)`・`f^(-1)([1,4])` | 集合の位置で `SetE::Preimage`。$f^{-1}(x)$ は今までどおり |
| $\int_{[0,1]}f\,d\mu$・$\int f\,d\lambda$・$\int_{\mathbb N}\cdots d\#$・$d(f_*\mu)$・$d\mu(x)$ | `@lebint([0,1];mu)(f)`・`@lebint(ℝ;{lambda})(f)`・`@lebint([0,1];mu;x)(f(x))` | `lebint`: 動く文字, 集合, 測度の式, f |
| $\int_Af\,d\mu$（A は名前・平面の集合） | `@intset((x,y),(x,y)∈A;{d_A},{by_mu})(f)` | μ の行があれば `measure::over_region`、無ければ今までの面積 |
| $\int_{[0,1]\cup[2,3]}x^2dx$・$\int_{\mathbb R}\cdots dx$ のうち今まで誤りだったもの | `@lebint([0,1]∪[2,3];{dx};x)(x^(2))` | `lebint`（測度の式が `{dx}`） |
| $\lVert f\rVert_{L^p(\mu)}$・$\lVert f\rVert_p$・$\lVert f\rVert_{L^2([0,1])}$ | `@lpnorm(f,p,mu)`・`@lpnorm(f,p)`・`@lpnormon(f,2,[0,1])` | `lpnorm`・`lpnormon`: f, p, 測度・集合 |
| $\operatorname{ess\,sup}f$・$\operatorname{ess\,sup}_{[0,1]}f$ | `@esssup(f)`・`@esssup(f,[0,1])` | `esssup`・`essinf`: f, 集合 |
| $D_f$・$\operatorname{disc}(f)$ | `D_(f)`・`{disc}(f)` | 集合の位置で `SetE::Named("disc of f")` → `measure::named_set` |
| $\limsup_{n\to\infty}A_n$・$\liminf$ | `@limsup(n,∞)A_(n)` | 集合の位置で $\bigcap_n\bigcup_{k\ge n}$ の `Formula::Big`（中身が区間・波括弧のとき） |
| $\lim_{\lvert\Delta\rvert\to0}$・$\lim_{d(\Delta)\to0}$ | `@mlim((abs({Delta})),(0))…`・`@mlim((d({Delta})),(0))…` | `netlimit::row`（行）・`netlimit::value`（式の中）。→ の左は `mesh` の命令になっている |
| $\lim_{a_n\to0}$・$\lim_{x^2+y^2\to0}$・$\lim_{\lVert x\rVert\to\infty}$ | `@mlim((a_(n)),(0))…`・`@mlim((x^(2)+y^(2)),(0))…`・`@mlim((@norm(x)),(∞))…`（今までどおり） | 同上 |

**作ったもの**

- 分割の値（`core/src/views/partition.rs`・`core/tests/view_partition.rs` 14 個。ほかの 4 つの空の形のテスト 11 個）: 書き方 (a)〜(d)、点・幅・一番広い幅・区間の数、軸の上の絵（一番広い区間を太く示す $\lvert\Delta\rvert$ の行も）、
  点をつかむ（隣の点の手前まで。`InputPoint::within`）、ボタン「点を足す」「点を消す」（`Act::PutItem`・`DropItem`・`Act::Number` と `web/src/lib/views/partitionText.ts`。個数がスライダーの等分には出さない）、⚙「点を足す」で図をたたいた所に足す、
  ⚙（自分で・等分・等比・片寄せ・乱数・n・比・強さ・種・置く軸）。$\Delta_n$ は $n=1,2,4,\ldots,64$ の ▶
- **ほかの機能から使う入口は `partition::nodes_of(x, e)`**（`Nodes` の `count`・`at(k)`・`expr(k)`・`width(k)`・`widest`・`mesh`・`ends`）。等分・等比・片寄せは番号から直に計算するので、$n=10^9$ でも止まらない
- 空の形: `views/choice.rs`・`riemann.rs`・`measure.rs`・`netlimit.rs` と、テスト・⚙（`ChoiceSettings` など 4 つ）・サンプルのファイル 4 つ。表の行・`features.ts`・`panels.ts`・キー・サンプルの並びもつないである
- キーの頁「分割と測度」（「f(x)」のタブ）。今出るのは Δ・partition・mesh・𝟏_A。ほかの 7 個は、機能が入ったら `viewNames.ts` の `READY_FEATURES` の `//` を外す（文書 25 と同じ決まり）
- サンプル 2 個（「測度とルベーグ積分」・「数値計算と信号」）

**後の作業者への口**

- RL1: 選んだ元を `choice::claim` で引き受け、`value` で値を返す。$\sum_{k=1}^n$ の決めていない $n$ は、機能 `choice` の番号つきの名前を使う Σ でも区間の数になる
- RL2: 測度の行の `Claim` に `marks: vec!["mu%measure"]` を入れると、`mu(…)` の括弧がいつも集合になり、`{by_mu}` の印が残る
- 集合の記号が命令の引数の中だけにある行（`mu([0,2]∪[3,4])`・`{lambda}(A∩B)+1`）は、条件の行でなく値の行に回る（`equation.rs` の `set_value_row`）
- 名前 R・U・μ などのスライダーが勝つ道は、`riemann::taken`・`measure::taken` にある（中身を書くときも、初めに呼ぶ）

**足りない口・まだのこと**

- （RL5 で直した）範囲の名前 $\int_Af\,d\mu$ で、`A=[0,1]\cup[2,3]` のように波括弧で始まらない集合の行は、画面が「範囲の欄」を隠さない（`sheetSetDefinition` が波括弧だけを見る）。計算には関係しない（RL5 で見る）
- 今の ⚙「∫ 積分を描く」の「この和を行にする」ボタン（2.5）は `ExpressionItem.svelte` に足す（RL4）
- $\limsup A_n$ の中身が番号つきの名前 `A_(n)` のとき（集合の位置に番号つきの名前が書けない）と、$\delta_a(A)$ で A が名前のとき（今までの差分の文）は、まだ読めない（RL2）
- 点の番号の余った文字 $k$ を並べるのは RL1。今は「変数 'k' はここでは使えません」のまま

**測った数**

- core の全体（nextest）: 3152 個通過・落ちた 0・飛ばした 124（ignore の印）。180 秒。web: `npm run check` 誤り 0、`npm test` 133 ファイル通過
- `row_digest`（変更前の `2553807` と比べた）: 前からあるサンプルの 2240 行で、種類の文・頂点・線・点の数は全部同じ。座標のハッシュが違う 137 行は、変更前の版を 2 回流しても違う行とちょうど同じ。
  テストに書いてある式も足した 3094 行（`--tests`）では、新しい 5 つのテストの式を除くと、「3 秒で調べた数」が出る 1 行だけ違う（時間で変わる行）。サンプルの LaTeX から作る文は 1 文字も変わらない
- 画面（クラウドの Chrome・ソフトウェアの描画）: サンプルの 5 行の計算はどれも 40 ms 以下。点を隣の先まで引くと、隣の手前（0.5 の隣で 0.499）で止まる。⚙ の刻み方を変えても項目の位置は動かない。幅 390 ではみ出さない。console の誤り 0

**手元で見る式**: `\Delta=[0,0.3,0.5,1]` の点をつかむ・ボタンを押す・⚙ の刻み方を変える。`|\Delta|`、`\sum_{k=1}^{n}x_k^2\Delta x_k`（0.577）、`0=x_0<x_1<x_2<1`、`\Delta_n=\operatorname{partition}([0,1],n)`（▶）、
`\Delta=[0,0.5,0.3]`（誤りの文）、Δ の行を消した `|\Delta|`（誤りの文）、`\mu([0,1])`（準備中）

#### RL1

2026-12-22、枝 `claude/rl1`。

**作ったもの**（`core/src/views/choice.rs` と `choice/place.rs`・`choice/index.rs`・`choice/reach.rs`、テストは `core/tests/view_choice.rs`・`web/src/lib/choiceView.test.ts`）

- **選んだ元の行**: 決めていない名前の $c\in A$・$\zeta_k\in[x_{k-1},x_k]$。A は区間とその和・差・共通部分、有限集合（数・組）、条件で書いた集合、$\mathbb R$・$\mathbb Z$・$\mathbb N$・$\mathbb Q$（と $\mathbb Q\cap A$・$A\setminus\mathbb Q$）、平面・空間の図形。
  座標の名前 $x,y,z,w,r,\theta,\varphi,\rho$ と媒介変数 $t,u,v$（番号つきの $t_k$ は選んだ元）、もう決めてある名前（スライダー・$P=(1,0)$・乱数。行の順によらない）は今までどおり。同じ名前の 2 つ目の ∈ の行は、選んだ元の真偽
- **選び方**（⚙ の `pick` と行の下のボタン）: 自分で・左端・右端・真ん中・割合・乱数・関数の最大・最小の所・有理数から・無理数から・任意。選べないとき（開いた端・$\mathbb R$ の左端・最大が無い）は、ボタンを残して理由を言う
- **余った番号 $k$**: 番号の範囲は使った名前から決める（分割の点 0〜n・幅 1〜n・選んだ元・並び 1〜個数・数列は終わりなし。番号の合う所だけ）。値・点・区間 $[A_k,B_k]$・線や曲線（番号ごとに 1 本）・`interp` などの点の並び。
  番号つきの名前の定義の行 $\zeta_k=\frac{x_{k-1}+x_k}2$ も、分割の番号だけを描く（前は $x_{-1}$ の誤りだった）
- **任意**: 式の値の範囲 $m\le E\le M$（端を取るか・すき間・「どの選び方でも」）、$\sup_\zeta$・$\inf_\zeta$・$\max_\zeta$・$\min_\zeta$（下に集合を書いてもよい。座標を使う中身も、区間 1 つなら可）
- キー `ζₖ∈`、サンプル 4 個、README「選んだ元（代表点）」。注（`Scene::notes`）の中の `$…$` を数式で出す（`ViewNotes.svelte`。RL4 の本来の形にも使える）

**ほかの機能から引く入口**（どれも `crate::views::choice::` の下）

| 入口 | 答え |
|---|---|
| `choices_of(x, &Expr::Var("zeta"))` | `Option<Rc<Choices>>`。選んだ元の行でなければ `None`（並び `ζ=[0.1,…]`・数列 `ζ_k=…` は、`Expr::Index` をそのまま展開すればよい） |
| `Choices::at(x, Some(k))` | `Pick { value, at }`: 値の式（端は書いた形・有理数は分数・無理数は √2 の倍数つき。`value` を入れれば $\mathbf1_{\mathbb Q}$ も由来で決まる）と数 |
| `Choices::rule`・`arbitrary()`・`numbers()` | 由来（`Rule`）・任意か・番号の範囲 |
| `Choices::general(&k の式)` | 一般項の式（規則のときだけ。$x_{k-1}$ のまま） |
| `Choices::even_general()` | 等分のときの一般項の LaTeX $\frac{2k-1}{2n}$ |
| `Choices::explain(x)` | 値の所に出す LaTeX（規則は一般項、手・乱数は並び、有理数からは集合と分数、任意は集合） |
| `Choices::on(&nodes)` | 同じ選び方を、別の分割に当てはめたもの（RL6 の $\lvert\Delta\rvert\to0$。手で選んだものは番号ごとの割合） |
| `Choices::with_rule(rule)` | 選び方だけを替えたもの |
| `reach(x, &式, &["zeta".into()])` | 選び方の全部で動く範囲 `Reach { lo, hi, lo_in, hi_in, proven, spans }`（名前を渡さなければ、任意の行の名前だけを動かす）。`Reach::tex(式の LaTeX)`・`notes()` が画面の文 |
| `reach_on(x, &式, "s", &a, &b)` | 文字 $s$ を $[a,b]$ の全部で動かした範囲（項ごとの $\sup$・$\inf$。上の和・下の和） |
| `partition::Nodes::even()` | 等分なら両端の式と n |

**決めたこと・計画との違い**

- 手で動かした所は、座標でなく小区間の中の割合（`at.3`）で書く。そのための口 `Write::Share(鍵, 下端, 上端)` を `scene.rs`・`scene.ts`・`App.svelte` に足した。ζ_k の行は、動かすまで真ん中
- 今まで「c のスライダーがまだありません」と出ていた $c\in[0,2]$ の行は、D2 のとおり「1 つ選ぶ」行にした。スライダーを足す道は、行の下の「スライダーにする」に残した（$0\le c\le2$ の行は今までどおり）
- $\sup_R S$（順序の関係）と紛れないように、$\sup_c E$ は後ろの式に c が出てくるときだけ選んだ元の上限と読む
- 番号が決まっていない文字が $n$ で、図に分割か選んだ元があれば、今までどおり区間の数（$\zeta_n$ は最後の元）
- $f(x)=x\,\mathbf1_{\mathbb Q}(x)$ のような関数に数・選んだ元を入れた値が、前は「ℚ は描けません」の誤りだった。引数を入れてから決めるようにした（`expand.rs`）。行が $\mathbf1_{\mathbb Q}(\zeta_k)$ だけのときも値になる（`equation.rs`）
- `Shaped::Each`（番号ごとの文を全部描く）を `views/mod.rs` に足した。`choice` は、点の並びの引数を先に開くため、`SHAPES` で `data` より前

**足りない口・まだのこと**

- $\forall\zeta$ の行（全部の選び方で成り立つかの真偽）は読まない。任意の元を使う等式・不等式・曲線 $y=cx$ は、今つかんでいる 1 つの選び方で描き、そう知らせる
- 任意の元の選ぶ集合が別の任意の元で変わる（$d\in[0,c]$）と、$\sup$ の中に別の任意の元が残る式は、「まだ計算できません」と言う
- 平面・空間の点を使う範囲は、いつも「標本で確かめた範囲」。そこからの真ん中・割合・有理数だけの選び方は無い
- 点の並びを定義する行 `P=(\zeta_k,f(\zeta_k))` を、ほかの行から並びとして使うことはできない（定義を集めるときには、番号の範囲が分からない）。`\operatorname{interp}((\zeta_k,f(\zeta_k)))(x)` のように直に書く
- `\operatorname{hull}((\zeta_k,\ldots))` など、行の全体が命令の行の中の $k$ は開かない（`VIEWS` が先に読む）

**測った数**

- テスト: core 3,208 個が通過（飛ばした 124）、`view_choice` 29 個、web 134 ファイルが通過。`views.test.ts` の「つかめる点」は、元の枝でも WASM があると落ちていた（RL0 で取っ手に `within` が足されたのに、期待の値が前のまま）ので、今の形に直した
- `row_digest`: 今までのサンプルの行 2,277 は、種類の文と点・線の数が 1 つも変わらない。テストの式 2,723 のうち変わったのは 7 つ: $k\in\{1,2,3\}$・$k\in\mathbb Z$・$c\in\mathbb Q$・$c\in[0,1]$ など 6 つは D2 の「1 つ選ぶ」行、残り 1 つは 3 秒で調べた組の数の文
  （ハッシュだけの違いは、元の版どうしでも違う行だけ）
- 画面（クラウドの Chrome。ソフトウェアの描画）: $\zeta_k$ の行 2 ms、円の上の点 $P$ の行 22 ms（図形の見本を覚える前は 366 ms）。1,500 等分で $\zeta$ を任意にした $\sum f(\zeta_k)\Delta x_k$ は 241 ms。$10^9$ 等分の $\zeta_k$ の行も描ける
- 選び方のボタンと ⚙ の選び方を変えても、ほかの欄の位置は動かない。幅 390 ではみ出す要素は 0

**手元で見る式**: `\Delta=[0,0.3,0.5,1]`、`\zeta_k\in[x_{k-1},x_k]`（つかむ・ボタン・⚙）、`f(\zeta_k)`、`(\zeta_k,f(\zeta_k))`、`[x_{k-1},x_k]`、`\sum_{k=1}^{n}f(\zeta_k)\Delta x_k`（右端 0.577・左端 0.143・真ん中 0.32・有理数から 0.26319・任意で 0.143〜0.577）、
`\sup_\zeta\sum_{k=1}^{n}f(\zeta_k)\Delta x_k`、`\mathbf{1}_{\mathbb{Q}}(\zeta_k)`、`P\in\{(x,y)\mid x^2+y^2=1\}`、`c\in(0,1)` を任意にした `c^2-c`、`\max_c c^2`（無い、と出る）

#### RL2

2026-12-22、枝 `claude/rl2`。

**作ったもの**（中身は `core/src/views/measure.rs` と `measure/` の 5 つ。テストは `core/tests/view_measure.rs`）

- `sets.rs`: 数直線の集合を「整数・整数でない有理数・無理数」の 3 つの組に分けて、組ごとの区間の並びで持つ（`Classes`）。長さは無理数の組、外容積は 3 つを合わせたもの、
  内容積は共通部分なので、$\mathbb Q\cap[0,1]$ も $[0,1]\setminus\mathbb Q$ も同じ計算で済む。端は、集合に出てくる等式を解いた式（$\frac\pi6$・$\sqrt c$・$\ln2$）に直す。
  直せない端は数値のままで、厳密値の欄は出さない
- `mass.rs`: 測度の値（`Measure` = 部分 `Part` の和）と、集合の大きさ `Mass`。値は計算できる式で持つので、値の欄と厳密値の欄が同じ式から答える
- `read.rs`: 2.6 の書き方の全部。`tail.rs`: 終わりの無い $\bigcup_n$・$\bigcap_n$・$\limsup A_n$・$\liminf A_n$ を区間の和に。`draw.rs`: 絵
- 集合の行 $S=f^{-1}([1,4])$・$f^{-1}(B)$・$\limsup A_n$ は今まで誤りだった。集合として引き受け、$x\in S$・$S\cap T$・$\mu(S)$ に使える（$f^{-1}(x)$ の逆関数は変えていない）
- 番号つきの集合 $A_n$・$A_3$ を集合の位置に書ける（RL0 の「足りない口」）。$[0,\frac1n)$ のような半分開いた区間の列も。$\delta_a(A)$ は、A が集合の名前なら点 a の重み
- $a_n=\lambda([0,\frac1n]\cup[2,3])$ は数列、$2\lambda(A)+1$ は数の式の行（集合の記号があっても論理式と読まない。`measure::value_row`）
- ⚙ は「塗る」「点の重みの棒」「覆う段の数」。サンプル 4 個

**ほかの機能から引く入口**（`crate::views::measure::`）

| 関数・型 | 使い方 |
|---|---|
| `measure_value(x, &Expr) -> Result<Measure, String>` | 測度の式（名前 `mu`・`2{lambda}+3{delta}_1`・`f_(*)mu`・`{count}`・`P_X`）を値に。`lebint` の引数の測度はこれで読む。`{dx}` は `Measure::lebesgue()` |
| `Measure { parts, assumed }` | `assumed` は、決めていない μ・ν を長さで読んだときの名前（知らせる文に使う） |
| `Part { scale, kind, dim, on }` | `scale` 倍・種類・次元（0 は集合に合わせる）・**台**（制限の集合。`None` なら全体） |
| `Kind::Density(g)` | **密度**。変数は `x`・`y`・`z`。ルベーグ測度は `Num(1)` |
| `Kind::Point(a)`・`Kind::Points { n, from, to, weight, at }` | **点の重み**（1 つ・番号の列。`to` が `None` なら ∞ まで） |
| `Kind::Count`・`Cdf`・`Image { map, of }`・`Product(a, b)` | 数える測度・分布関数・写した測度（$\int g\,d(f_*\mu)=\int g\circ f\,d\mu$ なら `map` を中身に入れて `of` で積分）・積 |
| `measure_of(x, &Measure, &SetE) -> Result<Mass, String>` | 集合の上での測度。`Mass { expr, value, exact, notes }`。`exact` が偽なら `crate::expand::mark_numeric()` を呼び、厳密値を出さない |
| `size_of(x, &SetE)` | 測度を決めずに、長さ・面積・体積 |
| `Measure::on(&SetE)`・`scaled(&Expr)`・`plus` | 制限・スカラー倍・和 |

- 引き受けた測度の行の `Claim` には `marks: ["mu%measure"]` が入る。`over_region`（$\int_Af\,d\mu$、A が名前・平面の集合）に印 `by_mu` の名前が来るので、`measure_value(x, &Expr::Var("mu"))` で引ける
- 厳密値の欄に出すには、`exact_form` の命令の名前に自分のものを足し、計算できる式を返す

**計画との違い**

- 内測度・外測度は、ここで書ける集合がどれも測れる（ボレル）集合なので、値は測度と同じ。違いの出る例は作れないので、「測れる集合なので同じ」と書く
- 密度に負の所があれば誤りにせず、知らせて符号つきの大きさとして足す。分布関数 $F$ が減る所があるときは誤り
- 決めていない $\mu$・$2\lambda$ だけの行と、小文字の $b=2\lambda$ は測度にしない（これからスライダーにする文字のことが多いので、今までどおり「スライダーを追加」を出す）。$\mu=2\lambda$・$P=2\lambda$ は測度
- 新しく打った有限集合の $\lvert A\rvert$ は要素の数になった（前は「まだ計算できません」。`core/tests/set_reading.rs` の期待も直した）。保存した行の $A=\{3,4\}$ はベクトルの大きさのまま
- 限りなく広がる平面の集合は、箱で切って広げた大きさと比べてから値を出す。今までの重積分は、$x>2,\ 0<y<\frac1{x\ln x}$ の面積（$\infty$）を $3.66$ と出すことがあった（測度の側は「決められません」にする。重積分そのものは直していない）
- 平面のマス目の絵は、$\overline J(A)$・$\underline J(A)$ の行で `cells` を呼ぶ。有理点の集合のようにマスで調べられないものは、絵なしで値だけ

**足りない口・まだのこと**

- $\lambda(\{\sin x>\frac12\})$ のように、周期で終わりなく続く集合は「数値では決められません」（範囲を区切れば出る）。端が振れながら近づく $A_n$（$[0,1+\frac{\sin n}n]$）の上極限も
- （RL7 で直した）座標の入った $y=\mu(\{f>x\})$ は、まだ曲線にならない。「数値では決められません」の誤りになる
- 積の測度で、長方形でない集合を測れるのは、密度どうしか、片方が点の重みのとき
- 分布関数の値は、$\lfloor x\rfloor$ が入ると厳密値の欄に出ない（厳密値の道に $\lfloor\cdot\rfloor$ の高い精度の値が無い）
- 名前に $\rho$ は使えない（座標の名前）

**測った数**

- core のテスト（クラウド、nextest・fasttest）: 3206 個通過・落ちた 0・飛ばした 124（290 秒）。このうち `view_measure` が 28 個
- `row_digest`: サンプルの行 2277 個の種類の文・図・ハッシュは、変更の前と同じ（同じ版を 2 回流しても変わるハッシュは除いた）。変わったのは、この機能のテストの行だけ
- 1 行の計算（最適化を弱めた版）: 数直線の測度は 1〜10 ms、平面の領域は 5〜130 ms。限りなく広がる領域（$y>x^2$・$0<y<\frac1x$）は、箱を広げて確かめるので 1〜4 秒

**手元で見る式**: `\mu=2\lambda+3\delta_1` と `\mu([0,1])`（5）・`\mu([0,1))`（2）。`\lambda(\{x\in[0,2\pi]\mid\sin x>\frac12\})`（$\frac{2\pi}3$）。`\overline{J}(\mathbb Q\cap[0,1])`（1）と `\lambda^*(\mathbb Q\cap[0,1])`（0）の ▶。
`A_n=[0,1+\frac{(-1)^n}2]` と `\lambda(\limsup_{n\to\infty}A_n)`（$\frac32$）。`f(x)=x^2`・`S=f^{-1}([1,4])`・`\lambda(S)`（2）。`\nu=f_*(\lambda|_{[0,1]})` と `\nu([0,\frac14])`（$\frac12$）

#### RL3

2026-12-22、枝 `claude/rl3`。

**作ったもの**（`core/src/netlimit.rs` と `netlimit/`、テスト `core/tests/view_netlimit.rs`）

| ファイル | 中身 |
|---|---|
| `netlimit/spread.rs` | **芯**。段 $k$（$2^{-k-1}\le\lvert q-q_0\rvert<2^{-k}$）ごとの $E$ の最小・最大 `Shell` から、`Verdict`（値・±∞・違う（下極限, 上極限）・決められない）を決める `judge`。$X$ が何かは知らない。口は `trait Nearby { fn shell(k) }` |
| `netlimit/points.rs` | 数・点。$q=q_0$ の中心を探し、中心（か無限遠）から出る半直線の上で段に入る点を取り、最大・最小の向きから登る。前の段の向きの動き方を延ばした所からも登るので、細くなる尾根（$y=x^2$・$y=2x+x^2$）を見失わない。中身の分母・$\ln$ の中が 0 になる向きを探してそのそばも見る（$\frac{x^3+y^3}{x-y}$ は 45° のごく細い所だけで限りなく大きい）。中心が線・面に並ぶときは、一番良い中心から $q=q_0$ の上を歩く |
| `netlimit/terms.rs` | 数列の番号。一般項の式があれば $n=2^{46}$ まで（続く 24 個と散らした番号）、漸化式なら 4,096 まで |
| `netlimit/careful.rs` | 式の丸め誤差の見積もり。桁落ちした標本（$\frac{1-\cos s}{s^2}$ の $s=10^{-9}$）を広がりに入れない |
| `netlimit/exact.rs` | 厳密値。今の厳密な極限に直せる形だけ: 量だけの式（$t\to q_0$）・数列（$n\to\infty$）・平方の和（多変数の極限）・$\lvert x\rvert\to\infty$（左右） |
| `netlimit/draw.rs` | δ のグラフの帯、$q=q_0\pm\delta$ の線・最大と最小の点、▶（δ） |

**決めた読み方**

- 受け持つのは、今までの道で誤りだった形だけ: 変数の数と成分の数が違う・近づく先が $\pm\infty$・数列の項・ベクトルの名前。変数と成分の数が同じで近づく先が有限なら（$\lvert h\rvert\to0$・$2x\to1$・$(x+y,x-y)\to\ldots$）、今までの行き先ごとのパネルのまま
- **$q$ がちょうど $q_0$ の $X$ は使わない**（$0<\lvert q-q_0\rvert<\delta$。2.4 の式には $0<$ が無いが、ふつうの極限で $x=a$ を除くのと同じにした。$(1+a_n)^{1/a_n}$ の $a_n=0$ の項は値が無い）。
  使わなかった項があれば知らせに書く。途中からずっと $q_0$ ちょうどなら「近づき方がありません」と誤り。$\sin(\pi n)/n$ のような丸めの残りだけの項も「ちょうど」とみなす
- 数列は $a_n\to q_0$（$n\to\infty$）を先に確かめる。部分列だけが近づくもの（$(-1)^n+1$ など）も「a_n は 0 に近づきません」
- 中身が量だけの式なら、量を 1 つの変数と見た今の極限の値を使う（$\frac1{\ln n}$ のようにゆっくりでも決まる）。側（$x^2+y^2$ なら上だけ）は標本から決める。広がりの判定と食い違えば「決められない」
- 縮むと言うのは、離れ方が段の 1/3 ごとに 1/9 ほどより速く小さくなるときだけ（外挿の値が別にあれば少しゆっくりでもよい）。$\frac1{\ln(x^2+2y^2)}$ や、$\delta^{1/5}$ よりゆっくりしたものは「数値では決められません」
- 丸めに埋もれた標本が 1/4 を超える段は、段ごと使わない（残った標本だけの広がりは狭いほうへ偏り、$\sin\frac1q$ が収束して見えた）
- 「違う」の両端は、段ごとのばらつきの桁に丸めて出す（$\sin n$ の標本の端 0.9998 は 1）
- 数の $\lVert x\rVert$ は $\lvert x\rvert$（極限の外でも。今まで誤りだった形だけ）。ベクトルの名前 $\lVert\mathbf x\rVert$ は成分 2 つ（中身がそれで読めなければ 3 つ）
- 座標を使う中身は、量だけの式なら点ごとの極限にする（$y=\lim_{a_n\to0}(1+xa_n)^{1/a_n}$ は $e^x$ の曲線）。ほかは誤り

**RL6 が分割を足す口**

1. `spread::Nearby` を分割で作る: `shell(k)` で、$\lvert\Delta\rvert$ が段に入る分割（等分・片寄り・乱数）をいくつか作り、和の最小・最大を `End { e, noise, at }` にして返す（`at` は表示に使う数。区間の数など）。
   「どんな選び方でも」は、`lo` に下の和・`hi` に上の和を入れたもう 1 つの `Nearby` にすれば、同じ `judge` で判定できる
2. `netlimit::Source` に枝を足す（`shell`・`label`・`Net::answer` の `along`・`reached` の match、`draw::scene` の match）
3. `Form::read` の `over_partitions` で `None` にしている所で形を返し、`blocked` を消す
4. ⚙ は `NetlimitSettings.svelte` に項目を足す（`steps` は分割では小さい既定がよい。$k=40$ は $10^{12}$ 個の区間になる）。キー「lim|Δ|→0」は「lim q→0」の長押しに足す

**計画との違い**

- キー「lim|Δ|→0」は、RL6 まで押すと「準備中」になるので、使える「lim q→0」（長押しで ‖x‖→∞）に替えた
- 厳密値の口として `exact/convert.rs` の表に 1 行と `Converter::context`、画面では `App.svelte` の 1 か所（絵の行は厳密値を頼まない、の例外）を足した。帯の塗りは `Scene::band`（ほかの機能の小さなグラフでも使える）

**足りない口・まだのこと**

- 中身が組（ベクトル）の極限、組の近づく先に数列の項を使うもの、座標を使う中身のうち量だけの式でないもの
- 3 変数の図は、値が最大・最小の点だけ（面 $q=q_0+\delta$ は描かない）

**測った数**

- 1 行の時間（40 段。クラウドの 4 コア）: 画面（WASM の `--fast`）で 2 変数 86〜207 ms・数 93 ms・数列 58 ms。ネイティブで 2 変数 0.1〜0.3 秒・中心が線や面に並ぶもの 0.3〜0.5 秒・
  $uvw\to0$（3 変数で面に並ぶ）2 秒。式の中（$y=\lim\ldots$）でも、スライダーを動かすたびに同じだけ掛かる
- 手で答えを出した意地悪な式 83 個（尾根・極・線に並ぶ近づく先・桁落ち・振動・数列）で、違う答えは 0 個（作っている途中で見つけた 6 種類の間違いは直して、テストに足した）。
  「決められない」は 2 個: $(x^2+2y^2)^{0.1}$（0）と $e^{x+y}\to0$ での $\frac1{x+y}$（0）。どちらもゆっくりすぎるもの
- 全体のテスト: core 3,211 個（流す時間 259 秒）で落ちたのは 1 個（`limit_forms` の「$\lim_{xy\to1}x$ は書けない」という期待。書けるようになったので、答えの −∞ から +∞ に直して通過）。
  `npm run check` は誤り 0、`npm test` は 134 ファイル全部通過（`views.test.ts` の 1 行は、RL0 が足した `within` の欄が期待に無くて落ちていたので足した）
- 図の比べ（`row_digest`、サンプルとテストの式 5,000 行）: 変わったのは、前の版どうしでも毎回変わる行だけ

**手元で見る式**: サンプル（欄「極限」の終わりの 4 個）、`\lim_{x^2+y^2\to0}\frac{x^2y}{x^4+y^2}`（3D でも）、`\lim_{\left\|x\right\|\to\infty}\frac{x}{\sqrt{x^2+1}}`、`a_n=\frac1n` と `\lim_{a_n\to0}(1+a_n)^{\frac1{a_n}}`、
`a_n=1+\frac1n` に変えたとき（誤りの文）、`\lim_{xy\to0}x`（−∞ から +∞）、`\lim_{x^2+y^2\to0}\frac1{\ln(x^2+2y^2)}`（決められない）

**マージの後に直した所**（2026-12-22）: RL1 の「余った番号を並べる」が $\lim_{a_n\to0}$ の $n$ まで並べて誤りになっていた（→ の左の文字は極限が動かすので除く）。2D で最大・最小の点が奥行きの範囲で切られ、値の高さからずれていた。段の文は定義どおり「差が δ より小さい所」に

#### RL4

2026-12-22、枝 `claude/rl4`（リーマン和と本来の形）。上積分・下積分・振れ幅・全変動・$\int f\,dg$ は枝 `claude/rl4b`（この枝に取り込んである）。

**作ったもの**（`core/src/views/riemann.rs` と `riemann/form.rs`・`riemann/read.rs`・`riemann/draw.rs`、テストは `core/tests/view_riemann.rs`・`web/src/lib/riemannView.test.ts`）

- **値**: $R$・$S$（$\zeta$ を省くと左端）・上の和・下の和・$R(f,\Delta,\zeta;g)$。$f$ は定義した関数・$x$ の式・$\sin$・$\mathbf1_{\mathbb Q}$（名前だけでも）。$\zeta$ は選んだ元の行・並び・数列・その場の並び。上の和・下の和は小区間ごとの `reach_on`
- **絵**: 正と負で色の違う短冊・代表点の ●（引くと、代表点の行の ⚙ の割合が変わる）・下の和から上の和までの帯・小さなグラフ（横が $\lvert\Delta\rvert$。選び方ごとの和と $\int$）・$n$ と $\lvert\Delta\rvert$ と $\int$ との差
- **本来の形を出す**: 書いた形 → 代表点の決まり（規則は一般項、手・乱数は並び、有理数からは集合と分数）→ 一般項を入れた形（無ければ項を並べた形）→ $n$ のままの閉じた形・厳密値 → 数。上の和・下の和は、どの小区間でも同じ側の端で取るときだけ $\sup$ を端の値に替えた段も出す。
  ボタン「この形を行にする」「一般項の形を行にする」「式をコピー」
- **本来の形を入れる**: 2.5a の表の 4 行（$\lim_{n\to\infty}$ の積分の形も）。値は今までの $\sum$ のまま
- **任意の $\zeta$**: 範囲と、その下の 1 行に `darboux::integrable` の判定。$\sup_\zeta R$・$\inf_\zeta R$ の値と短冊
- ⚙「∫ 積分を描く」の「この和を行にする」（`web/src/lib/views/riemannRows.ts`。$\Delta$・$\zeta$ がもうあれば別の名前にする）、サンプル 5 個、README「リーマン和」、キー

**RL6 が引く入口**（`crate::views::riemann::`）

| 入口 | 答え |
|---|---|
| `Sum::of(x, "rsum", args)` | 命令の引数から、足すもの 1 組（関数・分割・代表点・g） |
| `Sum::on(&nodes)` | 同じ関数・同じ選び方の、別の分割での和（書き並べた $\zeta=[\ldots]$・数列は `None`） |
| `Sum::value(x)` | 値の式（ふつうは数） |
| `Sum::extremes(x)` | 上の和・下の和・端を取るか・証明ずみか・小区間ごとの下限と上限（時間で区切って続きから。`done` が区間の数より小さければ途中） |
| `Sum::integral(x)`・`draw::range(x, &sum)` | $\int_a^bf$・任意の代表点での範囲 |
| `draw::halved(x, &nodes)` | 小区間を 2 つずつに割った分割 |
| `read::read(x, &式)`・`read::limit(x, &式)` | 本来の形で書いた $\sum$・$\lim_{n\to\infty}\sum$ の読み取り |

**RL9 が引く入口**: 足すものの文は `form::Shape { indices, value, size }`（番号は 2 つ以上でもよい）と `Shape::tex`、名前の LaTeX は `form::name_tex`、数は `form::number_tex`、厳密値は `form::exact_value`。
短冊は `draw::Bar { x, y }` と `draw::layers(row, &bars)`（塗りと輪郭の点）。1 変数の関数は `Integrand`（`of`・`at`・`opened`）。`Sum::of` は 2 変数の関数を「関数は 2 変数ですが、分割は 1 つです」と断るので、種類を分けるのはその前（`rsum` と `draw::row` の入口）

**決めたこと・計画との違い**

- 別の分割で決めた $\zeta$ を使うと（$R(f,\Delta_2,\zeta)$ で $\zeta_k$ は $\Delta$ の行）、同じ選び方をその分割の小区間に使い、そう知らせる
- スティルチェスの短冊は、横を $g$ の値にして描く（面積が 1 項になる）。小さなグラフと $\int$ との差は出さない
- 等分の読み取りで、数だけで書いた $1+\frac k4$ のように端が 1 つに決まらないものは、書いた番号のずれ（$k-1$・$2k-1$）、無ければ番号の始まり（1 からなら右端、0 からなら左端）で決める。$n$ がスライダーなら、$n$ を変えても端が動かない読み方だけを取る。
  幅を書いていない $\sum f(k)$・番号の式の刻みと幅が違う和は、リーマン和と言わない
- 行を見る順（`SHAPES`）で `riemann` を `choice` の前にした（任意の $\zeta$ の $R$ を、「任意の選び方で動く値」の行より先に見るため）
- 任意の代表点の $\sum$ の行は、書いた形のまま $0.143\le\sum\ldots\le0.577$ と出す
- 口を足した所: `Write::ShareOf`（つかんだ点を、ほかの行の ⚙ に書く）・`Act::Copy`（式を写す）・`Choices::nodes`・`expr`・`share_key`・`name`・`partition::count_expr`・`partition::letter`。
  厳密値の Worker には ⚙ の値が届かないので、分割・代表点を使う行の厳密値は、この「本来の形」の段で出す。ふつうの $\sum f(\frac kn)\frac1n$ の行の厳密値は今までどおり（`keepsExact`）
- 直した不具合: $f(x)=\mathbf1_{\mathbb Q}(x)$ の $f(\frac13)$ が「丸めた小数なので…」の誤りだった（引数を先に小数へ直す道に入っていた。`expand.rs`）。
  「有理数から」「無理数から」が、12 等分の $[\frac23,\frac34]$ などで「区間がせますぎて」の誤りになっていた（逆数の丸めで、開いた端の $\frac34$ を選んでいた。`choice::simplest`）
- 数式の注（`ViewNotes.svelte` の `.formula`）は、横に送る棒の場所をいつも取っておく（式の長さが変わっても、行の高さが変わらない）

**足りない口・まだのこと**

- $n$ 重・線・面（2.5a の (c)）は RL9、$\lvert\Delta\rvert\to0$ は RL6
- 数式キーボードの 𝟏_ℚ を含む関数・場合分けの関数は、一般項の段で中身を開かずに $f\left(\frac k4\right)$ のまま書く（`ellipsis::tex_of` に場合分けの書き方が無い）
- $y=R(f,\Delta,\zeta)$・$I=R(\ldots)$ の行には絵を重ねない（値は使える）
- 積の順を変えて書いた和は読むが、$\frac{b-a}n$ を配って書いた和（$\sum\left(\frac{b-a}nf(\ldots)+\ldots\right)$）・2 つの和の差は読まない

**測った数**

- 行の比べ（`row_digest`。サンプルの全部の 2336 行を、変更前の `a945673` と `claude/rl4b` を取り込んだこの枝で）: 種類の文が変わった行は 0。絵が付いた $\sum$ の行は 2 つで、どちらもサンプル「自分で刻んだ区間で足す」（RL0）の $\sum_{k=1}^nx_k^2\Delta x_k$ と $\sum_{k=1}^nx_{k-1}^2\Delta x_k$（右端・左端の短冊）。
  ほかに座標のハッシュだけ違う 137 行は、同じ版を 2 回流しても違う行とちょうど同じ
- core の全体（nextest。`claude/rl4b` を取り込んだ後）: 3246 個通過・落ちた 0・飛ばした 124（ignore の印）。257 秒。web: `npm run check` 誤り 0、`npm test` 136 ファイル通過
- 画面（クラウドの Chrome・ソフトウェアの描画）: サンプル 5 個の console の誤り 0。● を引くと $\zeta_3$ が 2.5 → 2.078 になり、短冊・値・式が一緒に変わる。⚙ の 3 項目を押す前後で、どの項目の位置も同じ。幅 390 で横にはみ出さない。
  「この和を行にする」で 3 行が足され、押したボタンは動かない。1 行の計算は 3〜30 ms（任意の代表点の初めの 1 回と、判定・閉じた形の初めの 1 回は 300 ms ほど）

**手元で見る式**: `f(x)=x^2`・`\Delta=[0,0.3,0.5,1]`・`\zeta_k\in[x_{k-1},x_k]`・`R(f,\Delta,\zeta)`（● を引く。右端 0.577・左端 0.143・有理数から 0.263194）、ζ の行を「任意」に（0.143〜0.577 と「リーマン積分できる」）、`U(f,\Delta)`・`L(f,\Delta)`、
`R(\mathbf{1}_{\mathbb{Q}},\Delta,\zeta)`、`n=4` と `\Delta=\operatorname{partition}([0,1],n)`（閉じた形）、`\sum_{k=1}^{n}(\frac{k}{n})^2\frac{1}{n}`（勧めるだけ → 「短冊を描く」）、`\lim_{n\to\infty}\sum_{k=1}^{n}\frac{n}{n^2+k^2}`（$\frac\pi4$）、
`\sum_{k=1}^{2}f(\zeta_k)(x_{k+1}-x_k)`（区間の外）、`\int_0^2x^2dx` の「∫ 積分を描く」→「右端」→「この和を行にする」

**RL4b（2.7a の道具）**

2026-12-22、枝 `claude/rl4b`（リーマン和 $R$・$U$・$L$ と本来の形は別の枝 `claude/rl4`）。

**作ったもの**（`core/src/views/darboux.rs`・`darboux/shape.rs`（関数を連続な区間に分ける）・`darboux/draw.rs`（絵）、テストは `core/tests/view_darboux.rs`、⚙ は `DarbouxSettings.svelte`、機能の名前は `darboux`）

- **判定**: 関数を、折れ目・跳び・値の無い点の間の「連続な区間」に分ける。不連続点が有限個で有界なら、上積分 = 下積分 = ふつうの $\int$。端で限りなく大きくなるなら、その側は $\pm\infty$、もう片方は広義の積分。
  $\mathbf1_{\mathbb Q}(x)$ を使う関数は「有理数のときの式」「無理数のときの式」に分け、上は大きいほう・下は小さいほうの $\int$。
  分けきれない関数（$x\lfloor\frac1x\rfloor$）は、差の大きい小区間から半分にしながら、上の和と下の和を区間演算で挟む（差が値の $10^{-4}$ になったら「できる」、縮まなければ「決められません」）
- **上積分・下積分** $\overline{\int_a^b}f\,dx$・$\inf_\Delta U$・$\sup_\Delta L$・$\inf_\Delta\sup_\zeta R$・$\sup_\Delta\inf_\zeta R$（$\inf_\Delta L$・$\sup_\Delta U$ は分けないときの値）。端に $x$ を使えば曲線。絵は 1〜128 等分の帯（▶）と小さなグラフ
- **振れ幅** $\omega_f([a,b])$・$\omega_f(p)$・曲線 $y=\omega_f(x)$・$\sum\omega_k\Delta x_k$
- **変動** $V_a^b(f)$・$\int_a^b\lvert df\rvert$・正の変動 $P_a^b(f)$・負の変動 $N_a^b(f)$、端は $\pm\infty$ でもよい。$y=V_a^x(f)$ は曲線。端の近くで限りなく振動する関数は、幅が半分ずつの殻に分けた合計の減り方で、有限か $\infty$ かを決める（数値）
- **スティルチェス積分** $\int_a^bf\,dg$ と、$g$ が増えるときの上積分・下積分。$\int fg'dx$ ＋ $f\times$ 跳び。計算できない形は部分積分。同じ所で跳べば「値がありません」と理由（跳ぶ側が左右で違えば、分割に跳びの点を入れるなら決まることも言う）
- 値の式を、今までの節（$\int$ と数）だけの式に直して厳密値の道へ渡すので、$\frac13$・$\sqrt2$・$4$ の形で出る（`exact/convert.rs` の 1 か所から `exact_form` を呼ぶ）
- キーは「分割と測度」の頁に 4 個（上積分・$\omega_f$・$V(f)$・$\int f\,d(g)$。長押しで下積分・$P$・$N$ など）、サンプル 5 個（欄「測度とルベーグ積分」）、README「上積分・振れ幅・全変動・スティルチェス積分」

**ほかの機能から引く入口**（`crate::views::darboux::`）

| 入口 | 答え |
|---|---|
| `integrable(x, &f, "x", &a, &b)` | `Integrable { upper, lower, upper_form, lower_form, equal, basis, reason }`。f は関数の名前（`Expr::Var`）か式。`upper`・`lower` は $\pm\infty$ もあり、決められなければ `None`。`equal` がリーマン積分できるか、`basis` が `Proven`・`Numeric`・`Unknown`、`*_form` は厳密値の道に渡せる式。`verdict()` が画面の 1 行。時間が足りなければ「計算の途中です」で始まる誤り（続きは次の頼みで進む） |
| `exact_form(defs, params, 命令, 引数)` | 命令の値になる、$\int$ と数だけの式 |
| `choice::reach::branches(x, &e, "x")` | x が有理数のとき・無理数のときの、展開した式 |
| `choice::reach::reach_over(x, &e, "x", &集合)` | 集合の全部で動かした範囲（`reach_on` の、集合を渡せる形） |

**計画との違い**

- $\frac1{\sqrt x}$ のように上に有界でない関数は、下積分に広義の積分の値（$2$）を出す（下の和の上限としては正しい値）。判定は「リーマン積分できない」
- 値の無い点（$\frac{\sin x}x$ の $0$）は除いて考え、そう書く。値の無い**区間**があれば誤り
- $V_a^x(f)$ の曲線は $x\ge a$ だけ
- 名前だけの行 $V_0^{3}(\lfloor x\rfloor)$ のために、`parser/notation.rs` の全変動の読みを、$x$ の式にも広げた（$V$・$V_0$ のスライダーがあれば今までどおり積）。$P_a^b(f)$・$N_a^b(f)$ の読みも同じ所に足した
- 値の行は「上積分の値」などの説明にし、厳密値も出す（`App.svelte` の、絵のある行は厳密値を出さない決まりから `darboux` を外した。`claude/rl4` の `keepsExact` と同じ行なので、合わせるときは両方を残す）

**足りない口・まだのこと**

- $\int_0^{2\pi}\lvert d\sin x\rvert$・$\int\cos x\,d\sin x$（$d$ の後ろに括弧の無い関数）は `latex.ts` が読まない。$d(\sin x)$・$V_0^{2\pi}(\sin)$ と書く
- $\int_0^xf\,dg$ のように端が動くスティルチェス積分の曲線、$g$ の跳びが限りなくあるもの、端が $\infty$ のものは、まだ計算しない（誤りで言う）
- $\mathbf1_{\mathbb Q}(x^2)$ のように、有理数かどうかが式の形から決まらないものは「決められません」
- `core/tests/view_riemann.rs` の「準備中」のテストから、ここに移した命令の 5 つを消した

**測った数**

- core の全体（nextest）: 3227 個通過・落ちた 0・飛ばした 124（ignore の印）。324 秒。web: `npm run check` 誤り 0、`npm test` 135 ファイル通過
- `row_digest`（変更前の `a945673` と比べた）: 前からあるサンプルの 2336 行で、種類の文・頂点・線・点の数は全部同じ。ハッシュが違う 137 行は、変更前の版を 2 回流しても違う行とちょうど同じ
- 画面（クラウドの Chrome・ソフトウェアの描画）: サンプル 5 個の行は、ほとんどが 50 ms 以下。端の近くで限りなく振動する全変動の 2 行だけ約 1 秒（ほかの組み立てと同時に測った数）。$x\lfloor\frac1x\rfloor$ は「計算の途中」を何度か経て、65536 個の区間で挟んだ 0.822467 になる。
  ⚙ の値を変えても項目の位置は動かず、幅 390 ではみ出さない。console の誤り 0

**手元で見る式**: `f(x)=x\mathbf{1}_{\mathbb{Q}}(x)` と `\overline{\int_0^1}f(x)\,dx`（▶）・`\underline{\int_0^1}f(x)\,dx`、`\overline{\int_0^1}\frac{1}{\sqrt{x}}\,dx`、`\overline{\int_0^1}x\lfloor\frac1x\rfloor\,dx`、
`\Delta=[0,0.3,0.5,1]` と `\inf_\Delta U(f,\Delta)`・`\sum_{k=1}^{n}\omega_f([x_{k-1},x_k])\Delta x_k`、`y=\omega_f(x)`、`V_0^{2\pi}(\sin)`（⚙「変動の絵」）、`V_0^3(\lfloor x\rfloor)`、`y=V_0^{x}(\sin)`、
`\int_0^1x\,d(x^2)`、`\int_0^2x\,d\lfloor x\rfloor`（⚙「横の軸」）、`\int_0^2\lfloor x\rfloor\,d\lfloor x\rfloor`（値が無い、と出る）

**マージの後に直した所**（2026-12-23、RL2・RL4・RL4b）: 厳密値の道の口（`exact/convert.rs` の `view_form`）を、変動・上積分と測度の両方が通る 1 か所にした（別々に足した腕の片方しか通らず、測度の厳密値が消えていた）。
「有理数から」の選び方（`choice::simplest`）は、逆数を使わずに分数の値だけを比べて探す（1〜200 等分の全部の小区間で、端を拾わないことをテストで確かめた）。
`limit_forms` の $xy\to1$ のテストは、時間の区切りで途中の判定を読んで落ちることがあったので、時間によらない描き方にした

#### RL5

2026-12-22、枝 `claude/rl5`。

**作ったもの**（中身は `core/src/views/lebesgue.rs` と `lebesgue/` の 6 つ、テストは `core/tests/view_lebesgue.rs`。`measure.rs` の子として置いた（`#[path]`）ので、`measure/` の道具をそのまま使う）

| ファイル | 中身 |
|---|---|
| `lebesgue.rs` | 積分の頼み `Ask`、$dx$ と書いた集合の上の積分、$\mathbf1_{\mathbb Q}$ を使う $\int_a^bf\,dx$（D3）、端の動く $\int_{[0,x]}f\,d\mu$ の曲線、厳密値の口 |
| `lebesgue/integral.rs` | 正の部分・負の部分 `Sides`。密度・点の重み・番号の列・数える測度・分布関数・写した測度・積・制限の全部。有限か ∞ かの判定 `fate` |
| `lebesgue/cloud.rs` | 平面・空間の領域で、限りなく大きくなる点と遠くを輪に分けて調べる（累次積分が有限の値で通り抜ける $\frac{x^2-y^2}{(x^2+y^2)^2}$ を「できません」にする） |
| `lebesgue/steps.rs` | 分布関数 $F$ を、密度 $F'$ と跳びの点の重みに分ける |
| `lebesgue/almost.rs` | a.e. の行・$f_n\to f$ a.e.・$D_f$・ふつうの $\int_a^b$ の行の 1 行・$\mathbf1_{\mathbb Q}$ を使う関数の行の絵 |
| `lebesgue/norms.rs` | $L^p$ ノルム（数の並びも）・ess sup・ess inf |
| `lebesgue/draw.rs` | 集合の上だけの塗り（正と負の色・密度の濃さ 6 段）・点の重みの棒と札 |

- **有限か ∞ か**: 符号の変わる所が並べられる区間は、符号ごとに今までの ∫ で。並べられない区間は、端へ向かって幅が 2 倍ずつの殻の大きさの比で決める（一定で 1 より小さければ有限、1 なら ∞、1 へゆっくり近づく途中なら決めない）。
  符号が 1 つの広義の積分は、厳密値の道（原始関数の端の極限）→ $x=e^u$・$x=a+e^{-u}$ の置き換え → 殻、の順に確かめる。今までの ∫ は $\frac1{x\ln^2x}$ を発散、$\tan x$ の $[0,\frac\pi2]$ を $37.3$ と言うため
- **関数は展開する前の式で持つ**: 有理数かどうかの答えが、長さの積分（ほとんど全部の点は無理数）と点の重み（$\delta_{1/3}$ の点は有理数）で違う
- 区間で書いた集合の行 `A=[0,1]\cup[2,3]`・`A=(0,1]`・`A=[0,1]\setminus\mathbb Q`・`A=B\cup C` は、今まで行そのものが誤りだった。集合として引き受け、`sheetSetDefinition` も合わせた（範囲の欄を隠す。`A=[0,1]` も）
- キー「∫f dμ」の長押しに ‖f‖・ess sup・a.e.・$D_f$。サンプル 4 個、README「ルベーグ積分」

**RL7 が引く入口**（`crate::views::measure::lebesgue::`）

| 入口 | 答え |
|---|---|
| `asked(x, &行の式)` | $\int_Af\,d\mu$ だけの行なら、頼み `Ask { f, on, measure, dim }`（`f` は座標 $x,y,z$ の、展開する前の式） |
| `Ask::of(x, &f, 動く文字, &集合, 測度)` | 自分で作るとき（測度は `measure_value`。関数の名前だけでも、$f+g$ でも） |
| `Ask::sides(x)` | `Sides { plus, minus, total }`（どれも `Mass`。`plus`・`minus` は 0 以上で ∞ もある。平面で大きさの数だけが分からないときは NaN） |
| `Ask::value(x)` | 値と知らせる文。両方 ∞ なら誤り `NOT_INTEGRABLE` |
| `Ask::level(x, Rel::Gt, &t の式)` | $\mu(\{x\in A\mid f(x)>t\})$（`Rel` は 5 つとも。値域の帯は `Ge` と `Lt` の差） |
| `Ask::almost(x)` | 測度 0 の点を除いた $f$ の式（展開ずみ。絵の標本に使える） |
| `norms::mass(x, "esssup", 引数)` | ess sup の `Mass`（値域の刻みの上の端に使える） |

**決めたこと・計画との違い**

- $\int_Af\,dx$（$dx$ と書いた、集合の上の積分）は広義の積分のまま（$\int_{\mathbb R}\frac{\sin x}xdx=\pi$）。正と負に分けるのは $d\mu$・$d\lambda$ と書いたときだけ
- `\int_1^0f\,d\lambda` は範囲 $[1,0]$（空の集合）で 0 とし、向きのことを 1 行で知らせる
- リーマン和の判定の文には何も足していない（「不連続点は 2 個で、有界」と、もう言っているため）。$\mathbf1_{\mathbb Q}$ のリーマン和の行に「∫ = 0 との差」が出ないように、そこからの積分には D3 を使わない
- 注意書きが増えたのは、跳びのある関数の $\int_a^b$ だけの行。今のサンプルでは「逆像 — y = x² の値が [1, 4) に入る x は…」の 3 行目だけ。
  サンプル「いくら刻んでも閉じないすき間」の隠してある行 $f(x)=x\mathbf1_{\mathbb Q}(x)$ は、誤りだったのが絵になった
- `darboux.rs` は `mod shape` を `pub(super)` にした 1 語だけ。`choice/reach.rs` に `classed`（文字がどれも無理数・どれも有理数のときの式）と `reach_in`（平面の範囲）を足した
- `latex.ts` の ess sup は、後ろの 1 つの項の全部を関数にする（`\operatorname{ess\,sup}_{[0,1]}x^2` が $(\operatorname{ess\,sup}x)^2$ になっていた）。$dP_X$・$L^2([0,1]\times[0,1])$ の読みも足した
- `viewNames.ts` に、測度の行と区間で書いた集合の行の名前を足した（隠したまま開いた `d\nu=…` の行が、使う行に届いていなかった）

**足りない口・まだのこと**

- $f^+$・$f^-$ の書き方、累次の $\int\!\int f\,d\mu\,d\nu$、測度の微分の書き方 $\mu(dx)$ は読まない
- 無限個の区間に分かれる集合（$\{\sin x>0\}$ の全体）の上の積分と、項の符号がそろわない 2 重の和は「数値では決められません」
- $\frac{\sin(x^2)}x$ のように、だんだん細かく振動してゆっくり小さくなる関数も決められない。殻の比が 1 から 0.001 以内のもの（$x^{-1.001}$ ほど）は、∞ と見分けられず ∞ にする
- 名前で書いた $\lambda(G)$（$G=[0,1]$ の行）は、今までどおり $\lambda$ と $G$ の積と読む（$\int_G$ は区間）
- $\int_a^b$ の「∫ 積分を描く」の幕は、$\mathbf1_{\mathbb Q}$ を使う関数では描けない（自動では始めない）

**測った数**

- core の全体（クラウド、nextest・fasttest）: 3343 個通過・落ちた 0・飛ばした 124。190 秒。このうち `view_lebesgue` が 26 個。web: `npm run check` 誤り 0、`npm test` 137 ファイル通過
- `row_digest`（変更前の `c435474` と、サンプルの全部の行 2398 とテストの式 2842）: サンプルで種類の文が変わったのは、上の「決めたこと」に書いた 2 行だけ（頂点・線・点の数は同じ）。
  テストの式で変わったのは、この機能のテストの式と、半分開いた区間の行（`B=(0,1]` など。前は誤り）と、3 秒で調べた数が出る 1 行。座標のハッシュだけ違う 137 行は、前の版を 2 回流しても同じ数だけ違う
- サンプル 4 個の全部の行を、スライダーの端と途中の 120 通りで読んで、誤り 0
- 1 行の計算（ネイティブ）: ふつうの 1 変数は 0.2〜5 ms、符号が終わりなく変わる関数は 40〜230 ms、ess sup は 1〜25 ms、平面の領域は 5〜60 ms、
  平面で符号が両方ある・限りなく大きくなる関数は 0.25〜0.75 秒。画面（WASM の `--fast`）では、サンプルのスライダーで動く行が 1〜5 ms（ノルムは 15 ms）
- 画面（クラウドの Chrome・ソフトウェアの描画）: console の誤り 0。⚙ の「塗る」「棒」を押す前後で動く項目は 0（幅 1400・390）。幅 390 ではみ出す要素は 0

**手元で見る式**: `\mu=2\lambda+3\delta_1` と `\int_{[0,1]}x^2\,d\mu`（$\frac{11}3$。1 の棒に ×3）、`\int_{(0,\infty)}\frac{\sin x}x\,d\lambda`（できません）と `\int_0^\infty\frac{\sin x}x\,dx`（$\frac\pi2$）、
`\int_0^1\mathbf{1}_{\mathbb{Q}}(x)\,dx`、`\int_{\mathbb{N}}\frac{(-1)^n}n\,d\#`（できません）、`A=[0,1]\cup[2,3]` と `\int_Ax^2\,d\mu`（$\frac{20}3$。範囲の欄が出ない）、`f=g\ \text{a.e.}`（$g$ は $x=1$ だけ違う）、
`\operatorname{ess\,sup}_{[0,3]}\lfloor x\rfloor`（2）、`f(x)=\lfloor x\rfloor` と `D_f`・`\lambda(D_f)`、`\int_{[0,1]\times[0,1]}\frac{x^2-y^2}{(x^2+y^2)^2}\,d\lambda`（できません）、サンプル（欄「測度とルベーグ積分」の終わりの 4 個）

#### RL6

2026-12-23、枝 `claude/rl6`。

**作ったもの**（`core/src/netlimit/partitions.rs` と `partitions/`、テストは `core/tests/view_netlimit_partition.rs`・`web/src/lib/netlimitView.test.ts`）

| ファイル | 中身 |
|---|---|
| `netlimit/partitions.rs` | 読み取り `Asked`（動かす分割・中身の和・区間の数）、δ ごとの計算（`Nearby` を 1 つ足した `Partitions`。判定は RL3 の `judge` のまま）、2 段の答え、式の中の値 `value`、外に付いた $\sup_\zeta$・$\inf_\zeta$ の `outer`、厳密値の道に渡す `exact_form` |
| `partitions/make.rs` | 幅が δ より小さい分割 8 通り: 今の分割を細かくしたもの・等分・左右の片寄せ・1 か所だけ粗いもの・乱数 2 つ・端のほかの点が全部無理数のもの |
| `partitions/index.rs` | 番号で変わる分割（スライダー $n$・$\Delta_n$・$\{x_k\}_{k=0}^{n+1}$）の $\lim_{n\to\infty}$ |
| `partitions/draw.rs` | 行の文・LaTeX・小さなグラフ・▶ の短冊 |

- **中身は何でもよい**: 名前 Δ の分割を別の分割に替えて（`partition::replaced`）中身をそのまま計算するので、$x_k$・$\Delta x_k$・$\lvert\Delta\rvert$・$\zeta_k$・区間の数が全部替わる。
  $n$ は区間の数（決めていない $n$、分割の行に書いたスライダー $n$、$\sum$ の終わりに書いた区間の数）
- **1 段目**: この行の選び方のままの値。**2 段目**: 和 1 つなら上の和と下の和（`Sum::extremes`）と `darboux::integrable`、ほかの式なら選び方 6 通りの値の広がり。
  中の和が全部リーマン積分できて、残りが四則・絶対値・$\sin$・$\cos$・$\exp$ だけなら、和を $\int$ に替えた式が極限（証明ずみ。$2R+1$ は $\frac53$）
- **$n\to\infty$**: 幅が 0 に行けば積分の値、行かなければ、縮まない小区間の項と残りの積分の和（$0^2\cdot\frac12+\int_{1/2}^1x^2dx=\frac7{24}$）と「$\lvert\Delta\rvert$ は 0.5 のままで、0 に近づきません」。分割が $n$ で変わらない行にも同じ知らせ

**直した不具合**

- $y=\lim_{n\to\infty}R(f,\Delta)$ で Δ の行がスライダー $n$ を使うとき、分割の $n$ が止まったままの値（$n=4$ なら $0.21875$）を黙って極限と言っていた
- 量が近づく極限の行（RL3）が、1 回の頼みで 2 回呼ばれると、途中まで調べた段を忘れて初めからになっていた（覚えた状態を戻していなかった）
- $x_k$ を式で決めた分割 $\Delta=\{x_k\}$ で、$\zeta_k\in[x_{k-1},x_k]$ が「番号（2 から）が合いません」の誤りになっていた（`choice::cells`）

**RL9 とつなぐときの口**

- 分割は組で動く: `Asked::moved` は並びで、$(\lvert\Delta_1\rvert,\lvert\Delta_2\rvert)\to(0,0)$ なら 2 つ。段ごとに同じ作り方の組・片方だけがずっと細かい組・作り方の違う組を試す
- 新しい和が `partition::nodes_of(x, 名前)` で分割を引いていれば、`replaced` でそのまま替わり、数値の極限と判定は何も足さずに出る。代表点は `choice::choices_of` から引けば、選び方 6 通りの試しも効く（`choice::apart`）
- 2 段目を証明ずみにする・積分の形を出すには、`Asked::part` に命令の枝を足して `Part` を作る（`Part::whole` が積分できるかの判定）。短冊の代わりの絵は `draw::scene` の `strips` の所
- $\lvert\Delta_1\times\Delta_2\rvert$ を 1 つの量に書くなら、`Asked::read` の `mesh` の引数を 2 つの名前に開く

**足した小さな口**: `timing::trial`（試しの計算。続きは別に覚え、途中の値かどうかを返す）・`timing::whole`、`partition::replaced`・`from_points`・`name_of`、`choice::apart`・`Choices::unrestricted`、`expand.rs` の $\lim_{n\to\infty}$ の 1 か所、`views/mod.rs` の `SHAPES` の 1 行

**計画との違い**

- δ は、区間の長さに合わせた 2 の累乗から始める（$[0,1]$ なら $\frac12$、$[0,100]$ なら 64。$\frac12$ から始めると、長い区間で小区間が何百倍にもなる）。段の数の既定は 10（分割 2 つ以上は 7）。⚙ の上限は無い
- 分割の作り方で変わる極限がある: $\mathbf1_{\mathbb Q}$ の左端の和は、点が有理数なら 1、無理数なら 0 の近く。「分割の作り方で 0 から 1 まで」と言う。$n\lvert\Delta\rvert$ も等分なら 1、片寄せでは限りなく大きい
- 並べて書いた $\zeta=[0.1,0.4,0.9]$ は、小区間の中の割合にして使う（増えた分は真ん中）。選び方で変わる関数では「1 つに決まりません」と言う
- キーは、頁「分割と測度」が 3 段でいっぱいなので、「lim q→0」の場所を「lim|Δ|→0」にし、「lim q→0」と「‖x‖→∞」はその長押しに移した

**足りない口・まだのこと**

- $\limsup_{\lvert\Delta\rvert\to0}$・$\liminf$ と、$\lim_{\lvert\Delta_1\rvert,\lvert\Delta_2\rvert\to0}$（組の括弧なし）は `latex.ts` が読まない。組の形で書く
- 座標を使う中身（$y=\lim R(f(x+t),\ldots)$）は誤り。分割の幅とほかの量を一緒に近づける組も誤り
- $\int f\,dg$ の和は、2 段目がいつも数値（$\int$ の値の式は出すが、厳密値は出さない）
- $\lim_{n\to\infty}$ の行の厳密値は、行の注に出すだけ（厳密値の道は通らない）

**測った数**

- core の全体（クラウド、nextest・fasttest）: 3339 個通過・落ちた 0・飛ばした 124（ignore の印）。259 秒。このうち `view_netlimit_partition` が 24 個
- `row_digest`（サンプルの全部の行とテストの式 5,223 行を、変更前の `c435474` と比べた）: 種類の文と点・線の数が変わったのは、前の版どうしでも変わる「3 秒で調べた数」の 1 行だけ。座標のハッシュが違う 138 行は、前の版を 2 回流しても違う行とちょうど同じ
- サンプル 3 個の行を、スライダーの範囲の全部（$c$ は 0.3 おき、$h$ は 0.1 おき、$n$ は 1〜40）で描いて誤り 0
- 1 行の時間（ネイティブ、区切らずに最後まで）: $x^2$ の $R$ が 0.4 秒、$\mathbf1_{\mathbb Q}$ の任意の代表点が 1.5〜2 秒、$\sin\frac1x$ が 6 秒（画面では 0.25 秒ずつ続きから進む）。式の中の値は、定理で決まるときは粗い 6 段だけなので数ミリ秒〜0.02 秒
- 画面（クラウドの Chrome・ソフトウェアの描画）: サンプル 3 個の console の誤り 0。⚙ の「図」を変える前後で、⚙ の欄の位置は同じ（「描かない」では、⚙ の後ろの式一覧の説明が 1 行短くなる）。幅 390 で横にはみ出さない。web: `npm run check` 誤り 0、`npm test` 137 ファイル通過

**手元で見る式**: サンプル（欄「測度とルベーグ積分」の終わりの 3 個。▶ で短冊が細かくなる）。`f(x)=x^2`・`\Delta=[0,0.3,0.5,1]`・`\zeta_k\in[x_{k-1},x_k]` と `\lim_{|\Delta|\to0}R(f,\Delta,\zeta)`（$\frac13$）、
ζ の行を「任意」に、`\lim_{|\Delta|\to0}(2R(f,\Delta,\zeta)+1)`（$\frac53$）、`\sup_\zeta\lim_{|\Delta|\to0}R(\mathbf{1}_{\mathbb{Q}},\Delta,\zeta)`（1）、`\lim_{|\Delta|\to0}n|\Delta|`（1 から ∞）、
`\lim_{|\Delta|\to0}\sum_{k=1}^{n}(\Delta x_k)^2`（0）、`\lim_{n\to\infty}R(f,\Delta)`（Δ の行に n を使ったとき・使わないとき）

#### RL7

2026-12-23、枝 `claude/rl7`（`claude/rl5` の仕上げを取り込み済み）。

**作ったもの**（中身は `core/src/views/lebesgue/` の新しい 3 つ。テストは `core/tests/view_layers.rs`・`web/src/lib/layersView.test.ts`）

- `slices.rs` **値域を刻む和**: $\int_Af\,d\mu$ の行の ⚙「値域を刻む」。和は $\sum_ky_{k-1}\mu(B_k)=\sum_k(y_k-y_{k-1})\,\mu(\{f\ge y_k\})$ で計算する（$\infty-\infty$ が出ない）。
  絵は、縦の目盛りの帯・横の帯・その値を取る $x$ の集まり（軸のすぐ下）・柱を、全部 1 枚の塗りの層に同じ値で入れるので、同じ帯は必ず同じ色。目盛りの ●（`Write::Share`。動かした割合は刻みの数ごとに覚える）、
  ▶ と小さなグラフ（刻みを半分ずつ、帯 1,024 個まで）、帯ごとの項、厳密値（帯が 12 個までで、端が式で解けるとき）、ボタン「この和を行にする」。密度・点の重み・数える測度・分布関数・写した測度、平面（値と色のマス）
- **式で書いた単関数の和** $\sum_{k=1}^ny_{k-1}\,\mu(f^{-1}([y_{k-1},y_k)))$（$\cap A$ を付けてもよい）: 値は今までの $\sum$ で出る（区間の数の $n$ のままでも）。同じ絵を重ねる
- `layers.rs` **層の積み重ね**: $\mu(\{f>c\})$ の $c$ に決まっていない文字があれば、$c$ の式にする。$f$ を上がるだけ・下がるだけの区間に分け（`darboux/shape.rs`）、逆関数を式でほどくか（$\sqrt c$・$\arccos$）、
  ほどけなければ点ごとに数で解く節（`relation/implicit.rs`）にする。だから $y=\mu(\{f>x\})$ の曲線・$G(t)=\ldots$ の関数・$\int_0^\infty\ldots dt$ の値が、どれも今までの道で動く。
  波括弧の中の関数の名前だけの条件 $\{f>t\}$・$\{\lvert f\rvert\ge t\}$ を水準集合と読む（`parser/notation.rs` の `level_set`。今までは誤り）
- `converge.rs` **収束の種類の表**: $f_n\to f$ a.e. の行・$f_n(x)\to f(x)\ (x\in[0,1])$・$f_n\rightrightarrows f$ の行の ⚙「収束の種類を見比べる」（$\varepsilon$ と $p$ も ⚙）。3 つの数は番号ごとに今ある計算（`reach_over`・`level`・`norm`）で出し、標本ではない。
  点ごとは、番号の組 $[2^k,2^{k+1})$ の全部の番号での最大を $2^{12}$ まで見る（何度も戻ってくるすべるこぶを見落とさない）。▶ で $f_n$ の曲線

**直した不具合**

- 幅の狭い場合分け（$\mathbf1_{(0,1/10)}$ を $[0,1]$ で）を、集合の計算の標本が見落とし、$\int_{[0,1]}\mathbf1_{(0,1/10)}\,d\lambda=0$・$\operatorname{ess\,sup}=0$ と**黙って違う答え**を出していた。
  場合分けを、標本でなく条件の符号で区間に分ける（`line_set/signs.rs` の `split_cases`）。集合・上限・測度のどれも直る
- $\int_{\mathbb R}\mathbf1_{[10,11]}\,d\lambda=0$ になっていた（符号が 1 つなら、0 の続く所も含めた広い範囲で積分していた）。値のある区間だけで積分する（`lebesgue/integral.rs`）
- `f_n→0 a.e.` が、番号を 2 のべきだけで見ていて、すべるこぶを「近づく（真）」と言っていた
- $f_n(x)\to0\ (x\in[0,1])$・$f_n\rightrightarrows0$ のように、列の名前で書いた主張は誤りだった。数値判定で答える。画面では $f_n(x)=x^n$ の行が定義の行として渡っていなかった（`viewNames.ts`）

**計画との違い**

- 目盛りは、いつも 0 から外へ取る（負の値は $f^-$ を同じ刻みで）。$y_n$ 以上の所は $y_n$ の高さで足す（定数・$\mathbf1_A$ がいつも正しくなり、上に有界でない $f$ も同じ形で済む）。
  上に有界でないときの $y_n$ は $T\,\mu(\{f\ge T\})$ が値の 1/8 ほどになる 2 のべき、▶ ではその上に比のそろった目盛りを足して高さを 2 倍ずつにする
- 分割の行の名前で刻むと、目盛りをつかむのは分割の行の側（その行の ⚙「置く軸」を縦に）
- ▶ の棒は「帯の数」。帯の色は、番号ごとの 8 色でなく高さの色の帯（帯が多くても、高さの順が分かる）
- 値を色で付けた塗りの「薄い役目」を薄く描くようにした（`sceneLayer.ts`・`sceneColors.ts` の `PALE_FILL`。使うのはこの絵だけ）

**足りない口・まだのこと**

- 高さの動く集合は、数直線の関数だけ。平面の $\lambda(\{f>x\})$・番号の終わらない点の重み・$\sin\frac1t$ のように上がり下がりが限りなくある関数は「数値では決められません」
- 層の積み重ねの値には、厳密値が出ない（$\approx$ の数だけ）
- 負の側の目盛り（$y_0<0$）のある $\sum$ の行は、値だけで絵を重ねない（書いた式の $y_{k-1}$ は 0 から遠い側になり、この絵と違うため）
- 収束の表は、長さ（ルベーグ測度）と、$n$ の式で決めた $f_n$ だけ。漸化式の $f_{n+1}$・$\mu$-a.e. は誤りの文で言う。$\frac1{\ln n}$ ほどゆっくりしたものは「数値では決められません」
- 平面の刻みの絵は ▶ が無い（色のマスだけ）

**測った数**

- core の全体（nextest）: 3373 個通過・落ちた 0・飛ばした 124（ignore の印）。194 秒。このうち `view_layers` が 29 個。web: `npm run check` 誤り 0、`npm test` 138 ファイル通過
- `row_digest`: 変更前（`f23ef0b1`）からあるサンプルの 2,398 行で、種類の文が変わった行は 0。点の数が変わったのは 2 行（サンプル「どんな数から選ぶかで答えが変わる」の $R(\mathbf1_{\mathbb Q},\Delta,p)$・$R(\mathbf1_{\mathbb Q},\Delta,q)$ の
  小さなグラフから ∫ の線 7 点が消えた）で、取り込んだ RL5 の「リーマン和の行の ∫ との差には使わない」によるもの。ほかにハッシュだけ違う 137 行は、変更前の版を 2 回流しても違う行とちょうど同じ
- 画面（クラウドの Chrome・ソフトウェアの描画、WASM の `--fast`）: 値域を刻む行 31〜49 ms（▶ の 8 段と小さなグラフの全部）、収束の表 42〜226 ms、$y=\lambda(\{f>x\})$ の曲線 13〜46 ms、$\int_0^2\lambda(\{f>t\})\,dt$ は 1.9 秒（$\arccos$ の端で細かく分ける。スライダーを動かしても計算し直さない）
- サンプル 4 個の console の誤り 0。⚙ の「値域を刻む」「収束の種類を見比べる」を押す前後で、9 項目の位置は同じ（幅 1300・390）。幅 390 ではみ出さない。明るい・暗い背景の両方で、柱と軸の上の色が同じ。● を引くと 6.073 → 5.996、「この和を行にする」の行の値は 6.073132185（もとの和と同じ）

**手元で見る式**: サンプル（欄「測度とルベーグ積分」の終わりの 4 個）。`\mu=2\lambda+3\delta_1` と `\int_{[0,1]}x^2\,d\mu`（⚙「値域を刻む」、● を引く、▶、「この和を行にする」）、刻みの分割に `[0,1/4,1]`（$\frac18$・外は $\frac58$）、
`\int_{(0,1]}\frac{1}{\sqrt{x}}\,d\lambda`（上に有界でない）、`\int_{[0,2\pi]}\sin x\,d\lambda`（負の側）、`y=\lambda(\{t\in[0,1]\mid t^2>x\})`（$1-\sqrt x$）、`f(x)=x^2`・`\mu=\lambda|_{[0,1]}`・`\int_0^{\infty}\mu(\{f>t\})dt`（$\frac13$）、
`f_n(x)=x^n` と `f_n\to0\ \text{a.e.},0\le x\le1`（⚙「収束の種類を見比べる」）

#### RL8

2026-12-23、手元。

- **書き直したサンプル**: `samples/measure.ts` の初めの 19 個（∫ だけだった短冊・単関数・逆像・指示関数・数え上げを、$\Delta$・$\zeta$・$\mu$・$f^{-1}$・$d\nu$ の行に）、`samples/fv16a.ts` の 3 個
  （値で刻む板を $\sum_ky_{k-1}\lambda(f^{-1}([y_{k-1},y_k))\cap[0,1])$ に、覆いを $\lambda(\bigcup\cdots)$ に、滑る箱の重なりに点 $(a,\lambda([0,1]\cap[a-1,a]))$）。欄の並びと数は同じ
- **足したサンプル**: `samples/views/riemann.ts` に 2 個。$\lim_{\lvert\Delta_1\times\Delta_2\rvert\to0}R$（ふぞろいな割り方と乱数の代表点）と、円柱に内接する三角形。三角形の面は、升の中の位置 $(q,s)$ を頂点の重み
  $\max(1-q-s,0)$・$\min(q,1-s)$・$\min(s,1-q)$・$\max(q+s-1,0)$ に直すと、式 1 つの曲面で描ける。右に、接する板の和（いつも $4\pi$）を並べた
- **キー**: 今までの 15 個のキーの長押しに 22 個（$c\in A$・$\eta_j$、$U$・$L$・床と線と面の $R$、$\lvert\Delta_1\times\Delta_2\rvert\to0$、$\lambda$・$\#$・$\mu(\{f>t\})$・外測度・内測度・外容積・内容積・上極限・下極限、$f_n\to f$ a.e.、
  $d\mu$・$f_*\mu$・$\mu|_A$・$\mu\times\nu$）。キーの入れる式から作った 13 組の図で、値が手計算と同じことを画面で確かめた
- **キーの確かめで見つけて直したもの**: $\nu=\mu|_A$（$A=[0,2]$ の行）が測度と読まれず、$\nu([1,5])$ が黙って長さの 4 になっていた（正しくは $\mu=2\lambda$ で 2）。$k=\lambda(A)$・$y=\mu(A)x$ も。`docs/debug-log.md`
- **絵を見て直したもの**: Direct3D の塗りで、定義域の端の近くに余分な縦の線（`gpu2dMaterial.ts`）

#### RL9

2026-12-23、枝 `claude/rl9`（$n$ 重・線・面・流束・$m$ 次元のリーマン和）。

**作ったもの**（`core/src/views/riemann/pieces.rs` と `pieces/form.rs`・`read.rs`・`rows.rs`・`draw.rs`、テストは `core/tests/view_riemann_pieces.rs` 28 個・`web/src/lib/riemannView.test.ts`）

- **1 つの作り** `Pieces`: 写像 $\Phi$（書かなければ恒等）・分割ごとの点と代表点（1 変数の `Sum` をそのまま使う）・足す関数。小片は $m$ 本の辺のベクトルを持ち（恒等なら座標の幅、$m=1$ なら弦、$m\ge2$ なら $\Phi_{u_d}\Delta u_d$）、
  数の関数は 値 × $\sqrt{\det(e_a\cdot e_b)}$、ベクトルの関数は $F\cdot e_1$ か $\det(F,e_1,\ldots,e_m)$。種類 `Sort` は名前と絵だけを分ける
- **書き方**: 2.5a (c) の表の 7 行の $R$（スティルチェスは RL4 のまま）と、$n$ 重の $U$・$L$。代表点は $(\xi,\eta)$ か、1 つの $\zeta$（同じ選び方をどの分割にも）。合わない組は「関数は 1 変数ですが、分割は 2 つです」「図形は 1 変数ですが…」など
- **本来の形を出す**: 書いた形 → 代表点の決まり → 一般項 → 閉じた形・厳密値 → 数。種類の名前は値の行の説明に。接する小片の大きさは、$\cos^2=1-\sin^2$ でそろえて根号を外す（球面なら $\sin\left(\frac{\pi(2i-1)}{2n}\right)\cdot\frac{2\pi^2}{n^2}$）。
  区間の数がスライダーなら $\frac{(m+1)(n+1)}{4mn}$ のような閉じた形
- **本来の形を入れる**: $\sum_i\sum_j$・$\sum_k$ の表の 6 つの形（恒等の一般項 $\sum_i\sum_jf(\frac in,\frac jm)\frac1{nm}$ も）。値は今までの $\sum$ のまま。読み取った形は、5 つの小片で元の式と数で比べる。
  点を省いた $f(S)\lVert S_u\times S_v\rVert\Delta u_i\Delta v_j$ は、代表点を補った文で計算し、そう知らせる
- **絵**: 柱（2D 表示では色の付いた長方形。$\xi$・$\eta$ の点はつかめる）・弦と短冊・場の矢印・接する小片・法線の矢印と柱・3 重の小さな箱・小さなグラフ。描く小片は 4,000 個ほどまで（多ければ隣をまとめる。値は全部で計算）
- **∫ の側**: 「∫ 積分を描く」の隣の「この和を行にする」。行は計算エンジンが作る（`askView('sumrows', '番号;使っている名前')`）。長方形でない $D$・端が動く累次積分は長方形で囲み、外では 0 の関数の行を足して知らせる。図を見せるのは和の行だけ（関数の面が柱を隠すため）。できない形は理由を同じ所に出す
- サンプル 4 個・README の表・⚙「場・法線の矢印」

**RL6 とつなぐ入口**（`crate::views::riemann::pieces::`）

| 入口 | 答え |
|---|---|
| `applies(x, op, args)` | `rsum` などの引数が、この種類か（偽なら 1 変数の `Sum::of`） |
| `Pieces::of(x, op, args)` | 引数から、足すもの 1 組 |
| `Pieces::on(&[Nodes])` | 同じ関数・図形・選び方の、**別の分割の組**での和（1 変数の `Sum::on` と同じ形。書き並べた代表点は `None`） |
| `Pieces::nodes()`・`Pieces::mesh()` | 今の分割の組・一番広い幅 |
| `Pieces::value(x)`・`Pieces::whole(x)` | 値の式（時間で区切る）・区切らずに足した数（小片の少ないとき） |
| `Pieces::extremes(x)`・`Pieces::range(x)` | 小片ごとの下限・上限の和（「どんな選び方でも」の判定に）・任意の代表点での範囲と、ちょうどその範囲か |
| `Pieces::integral(x)` | 近づく先の積分（箱を半分にした値と合ったときだけ） |

$\lvert\Delta\rvert\to0$ の分割の組は、分割ごとに `spread::Nearby` の分割を作って `on` に渡せばよい。

**計画との違い・決めたこと**

- 分割の点の文字は、書いていなければ番号で決める（$\Delta$・$\Delta_1$ は $x$・$t$・$u$、$\Delta_2$ は $y$・$v$、$\Delta_3$ は $z$・$w$、$\Delta_4$ は $p$、$\Delta_5$ は $q$）。$t_k=\ldots$・$y_0=\ldots$ の行や同じ名前のスライダーがあれば、そちら。
  $\Delta_1$ と $\Delta_2$ があるときの $x_k$ は、今までは誤りで、$\Delta_1$ の点になる
- 1 つの $\zeta$ を「任意」にしたときは、小片ごとに別々に選ぶ（下の和から上の和まで）。$(\xi,\eta)$ が任意なら、$\xi_i$ はどの $j$ でも同じ点なので、小片が 64 個までなら動く範囲を計算し、多ければ「この外へは出ない」とだけ言う
- 流束は、1 つ次元の低い図形（$N=m+1$）なら 3 次元でなくても足せる
- 「この和を行にする」の代表点は真ん中、区間の数は線 12・2 重 8 × 8・3 重 4 × 4 × 4

**口を足した所**（どれも、今まで誤りだった形だけ）: `latex.ts`（`\Delta_1\times`）・`parser.rs`（$S_u(a,b)$ の引数の名前での偏微分。印 `S%by:u`）・`parser/notation.rs`（括弧で包んだ $(\Delta_1\times\Delta_2)$）・`expand.rs`（その値）・
`views/mod.rs`（`Shaped::Recast`: 書き直した文を描いて絵を重ねる・`ASKS` の `sumrows`）・`scene.rs` の `Scene::value_only`（高さが和の値の平面 $z=$ 定数 を描かない。3D で柱を隠すため。1 変数の和の行は今までどおり描く）・`partition.rs`（文字の決まり、$\sum_{j=1}^n$ の $n$ は $j$ の付いた点の分割の数）・`choice/reach.rs` の `reach_box`・`choice/place.rs` の `box_of`

**直した不具合**

- $\tau_k\in[\ldots]$・$\sigma_k\in[\ldots]$ の行が、選んだ元の行にならず誤りだった（`choice.rs`）
- 場合分けの関数のリーマン和の行で、計算が止まっていた（名前の無い内部の関数を LaTeX・エンジンの文に書こうとして落ちた。1 変数でも。`ellipsis/show.rs`・`exact/latex.rs`）
- 一般項で $\pi k$ が `\pik` に、$[-2,2]$ の幅が `2--2` になっていた（1 変数でも）

**足りない口・まだのこと**

- $\zeta_{ij}\in[x_{i-1},x_i]\times[y_{j-1},y_j]$ と 2 つの番号で選ぶ行、$\Delta=\Delta_1\times\Delta_2$ と名前を付けた直積、$\sum_{i,j}$ と 1 つの $\Sigma$ に番号を 2 つ書く形は読まない
- 曲線・曲面の本来の形の一般項（名前の無い図形で開いた式）は、行に足すと値だけになる（絵は付かない）
- 等式で書いた曲線 $x^2+y^2=1$ の積分・端が 2 つ以上の変数で動く累次積分・$P\,dx+Q\,dy$ は、「この和を行にする」で行にできない（理由を出す）
- 6 重以上の和には、∫ との差を出さない

**測った数**

- 答えの表（2.5a (c)）の値は全部合う。自分で手計算した例は 30 ほど（折れ線・平らな板・円環・$x-y$ の任意の代表点・場合分けの円板など。テストの中に計算を書いた）
- 1 行の計算（クラウドの 4 コア・ネイティブの fasttest。値・本来の形・絵・小さなグラフ・∫ との差まで）: 2 重 40 ms ほど・線 15〜60 ms・面 0.05〜0.33 秒（厳密値と、大きさの簡約がほとんど）・$S^3$ の 8 個 0.7 秒・600 万個の 2 重の和 0.5 秒
- 行の比べ（`row_digest`。サンプルの全部の 2,398 行を、始めの `c435474` とこの枝で）: 種類の文が変わった行は 0。違うのは、同じ版を 2 回流しても違う 137 行とちょうど同じ行だけ。**今までのサンプルの $\sum$ の行で、絵が新しく付いたものは無い**
- core の全体（nextest）: 3,344 個通過・落ちた 0・飛ばした 124（ignore の印）。web: `npm run check` 誤り 0、`npm test` 137 ファイル通過
- サンプル 4 個を、スライダーの全部の値（144 通り）で描いて誤り 0
- 画面（クラウドの Chrome・ソフトウェアの描画）: サンプル 4 個と「この和を行にする」5 通り（円板・端が動く累次積分・円・球面の流束・限りの無い範囲）で console の誤り 0。押したボタンも、⚙ の 4 項目も、前後で位置が同じ。幅 390 で横にはみ出さない
- 直した期待: `view_partition.rs` の「$\Delta_1$・$\Delta_2$ があると $x_1$ は決まらない」（$\Delta_1$ の点になった。ほかの名前の分割が 2 つなら、今までどおり誤り）、`views.test.ts` の機能の行の一覧（$\tau_k$・$\sigma_i$・$\zeta_i$ を足した）

**手元で見る式**: サンプル（欄「測度とルベーグ積分」の「柱を並べて…」から 4 個）、`f(x,y)=x^2y`・`\Delta_1=\operatorname{partition}([0,1],2)`・`\Delta_2=\operatorname{partition}([0,1],2)`・`\xi_i\in[x_{i-1},x_i]`・`\eta_j\in[y_{j-1},y_j]` と `R(f,\Delta_1\times\Delta_2,(\xi,\eta))`（右端で $\frac{15}{32}$。2D で点を引く）、
`U(f,\Delta_1\times\Delta_2)`、`\sum_{i=1}^{2}\sum_{j=1}^{2}f(\xi_i,\eta_j)\Delta x_i\Delta y_j`、`R(1,\Delta,\tau;(\cos t,\sin t))`（$\Delta$ は $[0,\pi]$ の 4 等分。$4\sqrt{2-\sqrt2}$）、
`S(u,v)=(\sin u\cos v,\sin u\sin v,\cos u)` と `R((x,y,z),\Delta_1\times\Delta_2,\sigma;S)`、`\iint_{x^2+y^2\le1}x^2\,dA` →「この和を行にする」

#### RL6 と RL9 のつなぎ（2026-12-23、手元）

$n$ 重・線・面・流束の和にも、分割の幅の極限がかけられる（`netlimit/partitions/wide.rs`）。

- 書き方は $\lim_{(\lvert\Delta_1\rvert,\lvert\Delta_2\rvert)\to(0,0)}$ か、直積の幅 $\lim_{\lvert\Delta_1\times\Delta_2\rvert\to0}$（直積の幅は一番広い辺）。中身は $R$・$U$・$L$ と、本来の形の $\sum_i\sum_j$
- 判定: 足す関数と図形の接ベクトルが箱の上で連続（飾り付きの区間演算を、箱を分けながら）なら、どの選び方でも $\int f\,dS$ で**証明ずみ**。
  不連続な所があっても有界で、そこを含む小片の体積の合計が縮むなら積分できる（数値）。場合分けは、条件が箱の全部で決まるかを見る
- 値の所に累次積分の形 $\int_0^1\int_0^1x^2y\,dx\,dy=\frac16$、▶ で小片が細かくなる
- 片方の幅だけを 0 に近づけると、残った分割の選び方の分だけ変わる（積分とは言わない）
- 値の桁: 段ごとの近づき方がそろわない和（円板の $\mathbf1$ など）は、広がりの桁までしか言わない（四分円が 0.789779 と出ていた。正しくは $\frac\pi4\approx0.7854$。今は 0.79）。1 変数の和も同じ

**足りない口・まだのこと**: $\mathbf1_{x^2+y^2\le1}$ のように、累次積分が数値で求まらない関数は 2 桁ほどだけ。限りの無い関数 $\frac1{\sqrt{xy}}$ は「数値では決められません」（「積分できない」とは言わない）。$U$・$L$ と $\mathbf1_{\mathbb Q}$ の 2 重の極限は 4〜10 秒（ネイティブ。画面では区切って進む）

## 1. 調べた結果（2026-12-22、`b0cea5fe` の画面に 36 通り入れて確かめた）

**できる**

- 並びと番号で書いたリーマン和: `P=[0,0.3,0.5,1]`、$\sum_{k=1}^{3}f(P_{k+1})(P_{k+1}-P_k)$ → 0.577（正しい）
- `ζ=[0.1,0.4,0.9]` は「数の並び」。$f(\zeta)$ → $[0.01,0.16,0.81]$、$(\zeta,0)$ → 3 点
- $\lim_{n\to\infty}\sum_{k=1}^n(\frac kn)^2\frac1n$ → 1/3。$\lim_{\lvert h\rvert\to0}\frac{\sin h}h$ → 1（→ の左が式の極限。文書 2 の X5）
- $\sum_{k=1}^{4}\inf_{x\in[\frac{k-1}4,\frac k4]}f(x)\cdot\frac14$ → 0.21875（下のダルブー和。正しい）
- $\int_{\{(x,y)\mid x^2+y^2\le1\}}x^2\,d\mu$（平面の領域は、$d\mu$ を面積として計算する）

**できない**

| 入れたもの | 今の答え | 原因 |
|---|---|---|
| `Δ=[0,0.3,0.5,1]`・$R(f,\Delta,\zeta)$・$\lvert\Delta\rvert$・$d(\Delta)$ | 「ここに値が必要です」 | `latex.ts` の 2460 行: $\Delta$ はいつも差分・ラプラシアンの記号 |
| $f(\zeta_k)$・$(\zeta_k,f(\zeta_k))$ | 「変数 'k' はここでは使えません」 | 余った番号 $k$ を並べる決まりが無い |
| $\lim_{a_n\to0}(1+a_n)^{1/a_n}$ | 「極限の変数を使う数列の項は、まだ使えません」 | 近づく量が数列の項 |
| $\lim_{x^2+y^2\to0}\frac{\sin(x^2+y^2)}{x^2+y^2}$ | 「近づける変数が決まりません（変数の数と成分の数が違います）」 | 1 つの量に変数が 2 つ |
| $\lim_{\lVert x\rVert\to\infty}e^{-\lVert x\rVert}$ | 「@norm には行列・ベクトルを」 | 数の $\lVert\cdot\rVert$ が無い |
| $\mu([0,2]\cup[3,4])$・$\lambda(\{x\mid\sin x>\frac12,\ldots\})$・$\lvert A\rvert$・length・area | 「閉じ括弧が必要です」ほか | 集合を引数に取る値が無い |
| $\int_{[0,1]}x^2\,d\mu$・$\int_{\mathbb R}e^{-x^2}d\mu$ | 「dA は平面の領域の上の積分に使う記号です」 | 1 次元の $d\mu$ |
| $\int_{[0,1]\cup[2,3]}x^2dx$ | 「どれも {(x, y) \| 条件} の形で」 | 1 次元の範囲の $\cup$ |
| $\int_0^1\mathbf 1_{\mathbb Q}(x)dx$ | 「条件には x < 1 のように…」 | $\mathbb Q$ の指示関数の積分 |
| $\int_0^1x\,d(x^2)$ | 「積分の変数を dx のように」 | スティルチェス積分 |
| $f^{-1}([1,4])$ | 「逆関数は y = f⁻¹(x) の形でだけ」 | 逆像（集合）が値になっていない |

（2026-12-23: 欄「測度とルベーグ積分」を、x の側を刻む「リーマン和とリーマン積分」と、集合の大きさを量る「測度とルベーグ積分」に分けた。下の各組の「欄」は分ける前の名前）

サンプルの欄「測度とルベーグ積分」は、∫・指示関数・帯の絵を並べたもので、測度も、値域を刻む和も出てこない。

## 2. 設計

### 2.1 作りの場所

文書 25 の「分野ごとの見方」のつなぎ（`core/src/views/mod.rs` の `CLAIMS`・`CALLS`・`SHAPES`）に、新しい 4 つのファイルを足す。

| ファイル | 中身 |
|---|---|
| `core/src/views/partition.rs` | 分割の値・その行の絵・$\lvert\Delta\rvert$・番号 $x_k$・$\Delta x_k$ |
| `core/src/views/choice.rs` | 選んだ元の行・選び方の規則・余った番号 $k$ を並べる |
| `core/src/views/riemann.rs` | $R$・上の和・下の和・スティルチェスの和・その絵と表 |
| `core/src/views/measure.rs` | 測度の値・$\mu(A)$・$\int f\,d\mu$・値域を刻む絵 |
| `core/src/netlimit.rs` | 量が近づく極限（2.4） |

集合は今ある部品を使う（1 次元は `line_set.rs`、所属は `belongs.rs`、2 次元の領域は積分の道）。新しい集合の表し方は作らない。

### 2.2 分割

- **書き方**: (a) 名前が $\Delta$（$\Delta_1$・$\Delta_n$ も）の行に、増える数の並び。(b) $0=x_0<x_1<x_2<1$ や $a=x_0<\cdots<x_n=b$ の鎖
  （$x_k$ の決まりが別の行にあればそれ、無ければ等分）。(c) $\Delta=\{x_k\}_{k=0}^{n}$（$x_k=\ldots$ の行と一緒に）。
  (d) $\operatorname{partition}([0,1],n)$: 等分。ほかの名前（$P=\operatorname{partition}(0,0.3,1)$）でも分割になる
- 増えない並び・同じ点は、並べ替えずに「$x_2=0.5$ の次が 0.3 で、増えていません」と誤りにする
- **番号は 0 から**: 分割 $\Delta$ の $x_k$ は $k=0,\ldots,n$。並び `L=[…]` の番号は今までどおり 1 から（変えない）
- **使える値**: $\lvert\Delta\rvert=\lVert\Delta\rVert=d(\Delta)=\operatorname{mesh}(\Delta)$（一番広い幅）、$\Delta x_k=x_k-x_{k-1}$、$n$（区間の数）。
  $\lvert\Delta\rvert$ の行は、一番広い区間を太く示す
- **絵**: 軸の上の刻み。数で書いた端はつかんで動かせる（隣を越えない）。端でない点は、軸のたたいた所に足せる・消せる（⚙ のボタン）
- **⚙**: 等分・等比・片側に寄せる・乱数・自分で。$n$ の欄
- $\Delta$ は、行 `Δ=…` があるときだけ名前になる。$\Delta_x f$（差分）・$\Delta u$（ラプラシアン）の読み方は変えない

### 2.3 選んだ元（代表点）

- **書き方**: 決めていない名前 $c$ の行 $c\in A$ が「$A$ から 1 つ選ぶ」。番号つきなら $\zeta_k\in[x_{k-1},x_k]$ で、$k$ ごとに 1 つ。
  $x,y,z,r,\theta$ などの図の座標の名前と、もう決めてある名前では、今までどおり（図・真偽の行）
- **選び方**（⚙。行の下のボタンでも）: 左端・右端・真ん中・割合 $\theta$（スライダー）・乱数（引き直す）・**自分で**（つかんで動かす。集合の外へは出ない）・
  式（$\zeta_k=\frac{x_{k-1}+x_k}2$ と行で書くのと同じ）・関数を選んで最大・最小の所
- **有限の規則**: $k$ の範囲が有限なら全部を手で動かせる。書き換え先は行の ⚙ の値（`item.view`）で、分割の点を動かしても割合を保つ（区間からはみ出さない）
- 行 `ζ=[0.1,0.4,0.9]` を手で書いたときは、値は変えない。リーマン和で使ったとき区間の外なら「$\zeta_2=0.9$ は $[0.3,0.5]$ の外です」と 1 行で知らせる（値は出す）
- **余った番号を並べる**: $f(\zeta_k)$・$(\zeta_k,f(\zeta_k))$・$[x_{k-1},x_k]$ のように、番号つきの名前だけで使われている文字 $k$ が決まっていなければ、番号の全部を並べて描く
  （$k$ のスライダーがあれば、その 1 つ）。分割・選んだ元・並び・数列のどれでも同じ決まり
- 積分以外の例: 平均値の定理（$c\in\{x\mid f'(x)=\frac{f(b)-f(a)}{b-a}\}$）、円の上の点 $P\in\{(x,y)\mid x^2+y^2=1\}$（つかむと円の上だけを動く）、
  標本点での折れ線・補間、$\mathbb Z/n$ の類の代表元

### 2.3a 任意の選び方（2026-12-22 に利用者が足すよう頼んだ）

「選んだ元」の選び方に**任意**を足す。1 つに決めず、選び方の全部を一度に考える。

- **書き方**: 行 $\zeta_k\in[x_{k-1},x_k]$・$c\in A$ の ⚙（と行の下のボタン）で「任意」。式では $\forall\zeta$、$\sup_\zeta$・$\inf_\zeta$・$\max_\zeta$・$\min_\zeta$（下に $\zeta_k\in[x_{k-1},x_k]$ と書いてもよい）、分割も $\sup_\Delta$・$\inf_\Delta$
- **値**: 任意の元を使う式 $E$ の値は、選び方で動く**範囲**。値の所に $m\le E\le M$ と出し、端を取るか（$<$ か $\le$ か）も分かるときは書き分ける。
  範囲が 1 点なら、ふつうの数「$=v$（どの選び方でも）」。絵は、取る値の全部の帯（$f(c)$ なら縦の軸の上の区間、短冊なら上の和と下の和の間）と、つかんで試せる 1 つの選び方
- **汎用**: リーマン和だけの仕組みにしない。$f(c)$・$(c,f(c))$・$c^2-c$・$\sup_{c\in A}f(c)$・任意の点の組 $\lvert f(c)-f(d)\rvert$ も同じ。
  任意の元が 2 つ以上なら、同じ名前は同じ元（$c-c=0$）、違う名前は別々に動く
- **判定**（行の値の所か、その下の 1 行）:

| 行 | 値の所（厳密値の欄） | その下の 1 行 |
|---|---|---|
| $R(f,\Delta,\zeta)$、$\zeta$ は任意 | $0.143\le R\le0.577$ | 「分割を細かくすると 1 つの値 $\frac13$ に決まります（リーマン積分できる）」か「細かくしても幅 $1$ が残ります（リーマン積分できない）」 |
| $\lim_{\lvert\Delta\rvert\to0}R(f,\Delta,\zeta)$ | $=\frac13$（どの選び方でも）／「極限なし（選び方で $0$ から $1$）」 | 根拠: 証明ずみ・数値判定の別 |
| $\sup_\zeta R(f,\Delta,\zeta)$・$\inf_\zeta R(f,\Delta,\zeta)$ | 上の和・下の和の値 | 取る選び方があるか（無ければ「限りなく近づくが、ちょうどにはならない」） |
| $\inf_\Delta\sup_\zeta R$・$\sup_\Delta\inf_\zeta R$ | 上積分・下積分の値 | 2 つが等しいか |
| $\lim_{\lvert\Delta\rvert\to0}\sup_\zeta R$・$\lim(\sup_\zeta R-\inf_\zeta R)$ | 上積分・振れの和の極限 | |

- **計算**: $\sup$・$\inf$ は、和の中で $\zeta_k$ が 1 つの項にだけ出る形なら区間ごとに分けて求める（今の `sup`・`inf`。区間演算で挟めれば証明ずみ）。分けられない形は標本で広げ、「標本で確かめた範囲」と書く。
  $\mathbf1_{\mathbb Q}$ のような、標本では片方しか見えない関数は、式の形（$\mathbb Q$ と無理数がどの区間にも詰まっている）で上限・下限を決める。黙って片方だけを出さない
- 手で計算した答え: $x^2$・$\Delta=[0,0.3,0.5,1]$ で $0.143\le R\le0.577$、$\mathbf1_{\mathbb Q}$・$[0,1]$ は $0\le R\le1$ で極限なし、$c\in[0,1]$ が任意なら $c^2-c$ は $-\frac14$ から $0$、
  $c\in(0,1)$ なら $0<c<1$、$f=5$（定数）は $R=5(b-a)$（どの選び方でも）、$x$・$[0,1]$ の $n$ 等分は $\frac12-\frac1{2n}\le R\le\frac12+\frac1{2n}$

### 2.4 量が近づく極限

$\lim_{q(X)\to q_0}E(X)$ の定義は 1 つ: どんな $\varepsilon$ にも、$\lvert q(X)-q_0\rvert<\delta$ なら $\lvert E(X)-L\rvert<\varepsilon$ となる $\delta$ があること。
$X$ は数・点・数列の番号・**分割**のどれでもよい。

- **計算**: $\delta=2^{-1},2^{-2},\ldots$ ごとに、$\lvert q-q_0\rvert<\delta$ の $X$ をいろいろ作って $E$ の広がり $[\min,\max]$ を取る。広がりが 1 点に縮めば収束、
  縮まなければ「近づき方で違う」。パネルには $\delta$ ごとの広がりの帯を描く
- **数の $q$**: $\lim_{x^2+y^2\to0}$・$\lim_{\lVert x\rVert\to\infty}$ は、$q=q_0+\delta$ の面の上の点を取る。$\lim_{a_n\to0}$ は $a_n$ がその近くに入る番号 $n$
  （$a_n\to0$ とならない数列なら「$a_n$ は 0 に近づきません」）
- **分割の $q$**: $\lvert\Delta\rvert\to0$（$d(\Delta)$・$\lVert\Delta\rVert$・$\max_k\Delta x_k$ も同じ）は、等分・片寄り・乱数の分割を作り、代表点は次の 2 通りを**分けて**出す
  1. **この行の選び方のまま**（$\zeta$ の規則を新しい分割に使う。手で選んだものは割合で）→ 値
  2. **どんな選び方でも**: 上の和と下の和が同じ値に近づくか → 「どの選び方でも同じ（リーマン積分できる）」「選び方で 0 から 1 まで変わる（リーマン積分できない）」
- 真偽の強さは今の極限と同じ書き分け（数値判定・証明ずみ）。上の和・下の和が区間演算で挟めれば「証明ずみ」
- $n\to\infty$ と $\lvert\Delta\rvert\to0$ は別のもの。例: $[0,\frac12]$ を割らずに残りだけを $n$ 等分すると $n\to\infty$ でも $\lvert\Delta\rvert=\frac12$。
  $x^2$ の左端の和は $\frac7{24}$ に近づき、$\frac13$ にならない（サンプルにする）

### 2.5 リーマン和

- $R(f,\Delta,\zeta)=\sum_{k=1}^n f(\zeta_k)(x_k-x_{k-1})$。$R$・$S$ が決めていない名前で、2 つ目が分割のときだけ。$\zeta$ を省くと左端
- 上の和 $\overline S(f,\Delta)$・$U(f,\Delta)$、下の和 $\underline S(f,\Delta)$・$s(f,\Delta)$・$L(f,\Delta)$（名前を決めていなければ）。$\sup$・$\inf$ は今の `sup`・`inf` の計算
- スティルチェス: $R(f,\Delta,\zeta;g)=\sum f(\zeta_k)(g(x_k)-g(x_{k-1}))$ と $\int_a^bf\,dg$・$\int_0^1x\,d(x^2)$。跳びのある $g$（$\lfloor x\rfloor$）も
- **Σ で書いたものも同じ絵**: $\sum_{k=1}^nf(\zeta_k)\Delta x_k$ の形を見つけたら、短冊の絵を出す（値は今までの Σ の計算）
- **絵**: 短冊（符号で色分け）・代表点の ●（つかむと高さが変わる）・上の和と下の和の帯。値の行の下に $n$・$\lvert\Delta\rvert$・$\int$ との差
- **小さなグラフ**: $\lvert\Delta\rvert$ を横、和を縦に、分割を細かくしたときの点（選び方ごとの色）。$\int$ の値の線に集まる
- 今の ⚙「∫ 積分を描く」の短冊（左・右・中点・台形・シンプソン）は残し、「この和を行にする」のボタンで $\Delta$・$\zeta$・$R$ の 3 行を足す

### 2.5a 本来の形（2026-12-22 に利用者が足すよう頼んだ）

$R(f,\Delta,\zeta)$ は短く書けるが、何を足しているかが見えず、2 重積分・線積分・面積分では「ただの積分」と区別がつかない。**本来の形（$\sum$ と関数で書いた形）を出し、本来の形を入れても同じに働く**ようにする。

**(a) 出す**: $R$・$U$・$L$ の行の値の所（厳密値の欄）に、次の順で並べる。前の段と同じになる段は省く。

| 段 | 例（$f=x^2$、$[0,1]$ の $n=4$ 等分・右端） |
|---|---|
| 1. 本来の形 | $\sum_{k=1}^{4}f(\zeta_k)(x_k-x_{k-1})$ |
| 2. 分割と代表点の一般項を入れた形 | $\sum_{k=1}^{4}\left(\frac k4\right)^2\cdot\frac14$ |
| 3. 閉じた形・厳密値 | $\frac{(n+1)(2n+1)}{6n^2}$（$n$ がスライダーのとき）・$\frac{15}{32}$ |
| 4. 数 | $0.46875$ |

- **代表点の一般項**: 選び方が規則なら $\zeta_k=x_{k-1}$（左端）・$x_k$（右端）・$\frac{x_{k-1}+x_k}2$（真ん中）・$(1-\theta)x_{k-1}+\theta x_k$（割合）と、
  分割の一般項も決まっていれば $k$ の式（真ん中・等分なら $\zeta_k=a+\frac{(2k-1)(b-a)}{2n}$）。代表点の行 $\zeta_k\in[x_{k-1},x_k]$ の値の所にも同じものを出す。
  手で選んだもの・乱数は一般項が無いので、式を作らず $\zeta=(0.1,0.4,0.9)$ と並べる（多ければ「…」と個数）
- **どんな数から選んだかを書く**: 選び方に「有理数から」「無理数から」を足す。値の所は $\zeta_k\in\mathbb Q\cap[x_{k-1},x_k]$・$\zeta_k\in[x_{k-1},x_k]\setminus\mathbb Q$ を添える。
  有理数は、区間の内側で分母がいちばん小さい分数（毎回同じ）を選び $\zeta_1=\frac14$ のように分数で出す。無理数は「有理数 ＋ 小さい $\sqrt2$ の倍数」の形で持つ。
  $\mathbf1_{\mathbb Q}(\zeta_k)$ は、小数でなく**この由来**で決める（有理数から → $1$、無理数から → $0$）。$\mathbb Q$ のほかの集合（$\zeta_k\in A\cap[x_{k-1},x_k]$）でも、行に書いた集合をそのまま出す。空なら誤り
- 任意の選び方（2.3a）では、1 段目の下に $\zeta_k\in[x_{k-1},x_k]$（任意）と書き、範囲を出す
- $U$・$L$ は $\sum_k\sup_{[x_{k-1},x_k]}f\cdot(x_k-x_{k-1})$ の形。上がるだけ・下がるだけの $f$ なら、$\sup$ の所を端の値に置き換えた形も
- 長い式は欄の中で横に送る（行の高さを変えない。`docs/ui-layout.md`）。式はコピーでき、「この形を行にする」で下の行に入る

**(b) 入れる**: 本来の形で書いた行も、$R$ と同じ絵・⚙・極限の判定になる。値は、いつも今までの $\sum$ の計算（読み取りで値を変えない）。

| 書いた形 | 読み取り |
|---|---|
| $\sum_{k=1}^nf(\zeta_k)(x_k-x_{k-1})$・$\sum f(\zeta_k)\Delta x_k$ | 名前から分割と代表点が決まる |
| $\sum_{k=1}^nf\!\left(a+\frac{k(b-a)}n\right)\frac{b-a}n$・$\sum_{k=0}^{n-1}\ldots$・$\frac1n\sum_{k=1}^nf(\frac kn)$ | 等分。$f$ の中身から右端・左端・真ん中を決める |
| $\sum_{k=1}^n\left(\frac kn\right)^2\frac1n$・$\sum_{k=1}^n\frac n{n^2+k^2}$ | $\frac kn=x$・$\frac1n=dx$ と見て $f$ を作る。読み方が 1 つに決まらないので「$[0,1]$ の $x^2$ のリーマン和とも読めます」と**勧めるだけ**で、押したら短冊を描く |
| 上の形に $\lim_{n\to\infty}$・$\lim_{\lvert\Delta\rvert\to0}$ | 値の所に $=\int_0^1x^2\,dx=\frac13$ と、積分の形も出す |

- 読み取った後は、$\sum_k f(\zeta_k)(x_k-x_{k-1})$ に戻した式を元の式と**数で比べて**確かめる（$n$ を 3 つ。合わなければ読み取らない）
- 幅が代表点と合わない和（$\sum f(\zeta_k)(x_{k+1}-x_k)$ で $\zeta_k\in[x_{k-1},x_k]$ など）はリーマン和と言わず、「代表点が区間の外です」と知らせる

**(c) 次元と種類を広げる**: 足すものを「関数の値 × 小片の大きさ」と見て、小片の種類だけを替える。どれも本来の形で入れても、$R$ で短く書いてもよい。

| 種類 | 本来の形 | 短い書き方 |
|---|---|---|
| $n$ 重 | $\sum_{i}\sum_{j}f(\xi_i,\eta_j)\,\Delta x_i\Delta y_j$（3 重以上も） | $R(f,\Delta_1\times\Delta_2,\zeta)$ |
| スティルチェス | $\sum_kf(\zeta_k)(g(x_k)-g(x_{k-1}))$ | $R(f,\Delta,\zeta;g)$ |
| 線積分（長さ） | $\sum_kf(\gamma(\tau_k))\,\lVert\gamma(t_k)-\gamma(t_{k-1})\rVert$ | $R(f,\Delta,\tau;\gamma)$ |
| 線積分（ベクトル場） | $\sum_kF(\gamma(\tau_k))\cdot(\gamma(t_k)-\gamma(t_{k-1}))$ | $R(F,\Delta,\tau;\gamma)$ |
| 面積分 | $\sum_{i,j}f(S(\sigma_i,\tau_j))\,\lVert S_u\times S_v\rVert\Delta u_i\Delta v_j$ | $R(f,\Delta_1\times\Delta_2,\zeta;S)$ |
| 流束 | $\sum_{i,j}F(S)\cdot(S_u\times S_v)\,\Delta u_i\Delta v_j$ | $R(F,\Delta_1\times\Delta_2,\zeta;S)$ |
| 曲空間・$m$ 次元 | $\sum f(\Phi(\zeta))\sqrt{\det(J_\Phi^{\mathsf T}J_\Phi)}\,\Delta u_1\cdots\Delta u_m$ | $R(f,\Delta_1\times\cdots\times\Delta_m,\zeta;\Phi)$ |

- 作りは最後の行の 1 つ（写像 $\Phi:\mathbb R^m\to\mathbb R^N$ と箱の分割）。$\Phi$ が恒等なら $n$ 重、$m=1$ なら線、$m=2$ なら面。種類ごとの計算を別々に書かない
- $R$ の種類は、$f$ の値（数・ベクトル）・分割の数・4 つ目の成分の数で決まる。決まったものを本来の形で値の所に出すので、何の和かが分かる。合わない組は「$f$ は 2 変数ですが、分割は 1 つです」と誤り
- **面は内接する三角形の面積で足さない**: 細かくしても面積に近づかないことがある（シュワルツの提灯）。接する平行四辺形（上の形）で足す。線は弦の長さでよい
- **絵**: 2 重は柱、線は曲線の上の弦と、曲線の上に立てた短冊、面は接する小片（色が $f$ の値）、流束は小片の法線の矢印と柱。$m\ge3$ は値と式だけ（3 重で恒等なら小さな箱）
- $\int$ の側（$\iint_D$・$\int_C$・$\iint_S$）の ⚙ にも「本来の形を出す」を置き、対応する和の行を足せる

**手で計算した答え**

| 式 | 答え |
|---|---|
| $x^2$・$[0,1]$・$n$ 等分の右端・真ん中 | $\frac{(n+1)(2n+1)}{6n^2}$・$\frac13-\frac1{12n^2}$ |
| $x^2$・$\Delta=[0,0.3,0.5,1]$・「有理数から」（$\zeta=\frac14,\frac13,\frac23$） | $\frac{0.3}{16}+\frac{0.2}9+\frac{4\cdot0.5}9=0.263194\ldots$ |
| $\mathbf1_{\mathbb Q}$・$[0,1]$・「有理数から」「無理数から」 | $1$・$0$ |
| $\lim_{n\to\infty}\sum_{k=1}^n\frac n{n^2+k^2}$ | $\int_0^1\frac{dx}{1+x^2}=\frac\pi4$ |
| $x^2y$・$[0,1]^2$・$2\times2$ の右端 | $0.625\cdot0.75=0.46875$（積分は $\frac16$） |
| $f=1$・$\gamma=(\cos t,\sin t)$・$[0,\pi]$・4 等分 | $8\sin\frac\pi8=3.06146\ldots$（$\pi$ へ） |
| $F=(-y,x)$・単位円の 1 周・$n$ 等分・左端 | $n\sin\frac{2\pi}n$（$n=4$ で $4$、$2\pi$ へ） |
| $f=1$・単位球面・$\theta$ を 2 等分の真ん中（$\varphi$ は何等分でも） | $\sqrt2\,\pi^2=13.9577\ldots$（$4\pi$ へ） |
| $f=1$・$S^3$・3 つの角を 2 等分ずつの真ん中 | $\frac{\sqrt2}2\pi^3=21.925\ldots$（$2\pi^2$ へ） |

### 2.6 測度

- **値**: 絶対連続の部分（密度 $g(x)\,dx$）＋点の重み $\sum c_i\delta_{a_i}$＋数える測度、の和。1 次元と 2 次元。写した測度（像）・制限・積はこの形に直せるものは直し、
  直せなければ $\mu(f^{-1}(A))$ で計算する
- **書き方**: $\mu=2\lambda+3\delta_1$、$d\mu=e^{-x}\,dx$、$\mu(A)=\int_Ae^{-x}dx$、$\mu=\#$（数える）、$\mu((a,b])=F(b)-F(a)$、$\mu=\sum_{n=1}^\infty2^{-n}\delta_{1/n}$、
  $\mu=f_*\lambda$・$\mu=\lambda\circ f^{-1}$、$\mu|_A$、$\mu\times\nu$。乱数 $X$ の分布 $P_X$ も測度
- $\lambda(A)$・$m(A)$・$\mu(A)$ は、その名前を決めていなければルベーグ測度（1 次元の集合なら長さ、2 次元なら面積、3 次元なら体積）。「長さで測りました（$\mu$ を決めていないとき）」と知らせる
- $\delta_a$（$a$ が数・点・名前）は点 $a$ の重み。クロネッカーの $\delta_{ij}$・差分 $\delta_x f$・決めてある名前の読み方は変えない
- **測れる集合**: `line_set` の区間の和（厳密な端はそのまま。$\frac{2\pi}3$ の形で出す）、有限・可算の集合（$\mathbb Q\cap[0,1]$ は 0、「可算なので」と理由）、不等式の領域、$f^{-1}(B)$、
  $\cup\cap\setminus$ と番号つきの $\bigcup_n$。描けない $\mathbb Q$ でも測度は出る
- $f^{-1}(B)$ は集合の値にする（$B$ が集合のとき。$f^{-1}(x)$ の逆関数の読み方は変えない）
- **絵**: 測度の行は、密度の曲線の下を塗り、点の重みは棒と ●（高さが重み）。$\mu(A)$ の行は、$A$ と、その上の部分だけを塗る
- 値が $\infty$ のときは $\infty$ と出す

### 2.7 ルベーグ積分

- $\int_Af\,d\mu=\int_Af^+d\mu-\int_Af^-d\mu$。どちらも有限なら値。片方だけ $\infty$ なら $\pm\infty$。両方 $\infty$ なら「ルベーグ積分できません（正の部分も負の部分も ∞）」
- $\int_A f\,d\lambda$ と、$dx$ の書き方の違い: $\int_0^\infty\frac{\sin x}x\,dx$ は今までどおり広義積分の $\frac\pi2$、$\int_{(0,\infty)}\frac{\sin x}x\,d\lambda$ は「できません」
- **測度 0 は消える**: $\int_{[0,1]}\mathbf1_{\mathbb Q}\,d\lambda=0$、$f$ を可算個の点で変えても同じ。$\{f\ne g\}$ の測度が 0 なら $f=g$ a.e. を真と判定する
- **値域を刻む和**（これが定義の絵）: 値域の分割 $\Delta$（2.2 と同じ値。縦の軸に置く）で $\sum_ky_{k-1}\,\mu(f^{-1}([y_{k-1},y_k)))$。
  絵は横の帯ごとに 1 色で、その値を取る $x$ の集まりを軸の上に同じ色で塗る。$y_k$ をつかむと動く。▶ で刻みを倍に
- **層の積み重ね**: $\int f\,d\mu=\int_0^\infty\mu(\{f>t\})\,dt$。$y=\mu(\{f>x\})$ を曲線の行として描ける
- 使える値: $\lVert f\rVert_{L^p(\mu)}$・$\operatorname{ess\,sup}$。写した測度では $\int g\,d(f_*\mu)=\int g\circ f\,d\mu$ を両辺で確かめられる

### 2.7a この分野の道具（2026-12-22 に利用者が足すよう頼んだ: 「上積分・下積分など、そういう分野のものも」）

どれも行の値・式の中の値として使え、なるべく絵を付ける。

| 道具 | 書き方 | 決まり | 作るステップ |
|---|---|---|---|
| 上積分・下積分 | $\overline{\int_a^b}f\,dx$・$\underline{\int_a^b}f\,dx$、$\overline{\int}_a^b$、$\inf_\Delta U(f,\Delta)$・$\sup_\Delta L(f,\Delta)$ | 上の和の下限・下の和の上限。等しければ「リーマン積分できる（値 …）」、違えば差も。絵は上の和と下の和の帯が $\lvert\Delta\rvert$ を細かくして閉じていく様子 | RL4 |
| 振れ幅 | $\omega_f([a,b])=\sup f-\inf f$・$\omega_f(x)$（点での振れ幅）、$\sum\omega_k\Delta x_k$ | $\sum\omega_k\Delta x_k=U-L$ | RL4 |
| 有界変動・全変動 | $V_a^b(f)$・$\int_a^b\lvert df\rvert$、正の変動・負の変動 | 分割ごとの $\sum\lvert f(x_k)-f(x_{k-1})\rvert$ の上限。なめらかなら $\int\lvert f'\rvert$、跳びは跳びの大きさを足す。∞ もある | RL4 |
| ダルブー・スティルチェス | $\overline{\int}f\,dg$・$\underline{\int}f\,dg$ | $g$ が増えるとき | RL4 |
| 外測度・内測度 | $\mu^*(A)$・$\mu_*(A)$（$\lambda^*$・$m^*$ も） | 開いた区間で覆う長さの下限・中に入る閉集合の上限。被覆の絵（マス目の絵は FV13 の `cells`）。測れる集合では等しい | RL2 |
| ジョルダン外容積・内容積 | $\overline J(A)$・$\underline J(A)$、$\operatorname{outercontent}$・$\operatorname{innercontent}$ | **有限個**の区間（長方形）で外と内から。$\mathbb Q\cap[0,1]$ は外 1・内 0（外測度は 0）。この違いを 1 行で言う | RL2 |
| 不連続点の集合 | $D_f$・$\operatorname{disc}(f)$ | 集合の値。「測度 0 ⇔（有界なら）リーマン積分できる」を行の知らせに | RL5 |
| 上極限・下極限の集合 | $\limsup_{n\to\infty}A_n$・$\liminf_{n\to\infty}A_n$ | $\bigcap_n\bigcup_{k\ge n}A_k$・$\bigcup_n\bigcap_{k\ge n}A_k$ | RL2 |
| 本質的な上限・$L^p$ ノルム | $\operatorname{ess\,sup}f$・$\lVert f\rVert_{L^p}$・$\lVert f\rVert_\infty$ | 測度 0 の所を見ない | RL5 |
| 収束の種類 | $f_n\to f$ を各点・一様・a.e.・測度・$L^p$ で見比べる表 | $\sup\lvert f_n-f\rvert$・$\mu(\{\lvert f_n-f\rvert>\varepsilon\})$・$\lVert f_n-f\rVert_p$ の 3 つの数を $n$ について並べる | RL7 |

手で計算した答え: $\mathbf1_{\mathbb Q}$ の $[0,1]$ は上積分 $1$・下積分 $0$。$x\,\mathbf1_{\mathbb Q}(x)$ の $[0,1]$ は $\frac12$・$0$（ルベーグ積分は $0$）。$x^2$ は両方 $\frac13$。
$\omega_{\mathbf1_{\mathbb Q}}(x)=1$、$\omega_{\operatorname{sgn}}(0)=2$、$x^2$ の $\Delta=[0,0.3,0.5,1]$ で $\sum\omega_k\Delta x_k=0.577-0.143=0.434$。
$V_0^{2\pi}(\sin)=4$、$V_{-1}^1(\operatorname{sgn})=2$、$V_0^3(\lfloor x\rfloor)=3$、$V_0^1(x\sin\frac1x)=\infty$。
$A_n=[0,1+\frac{(-1)^n}2]$: $\limsup A_n=[0,\frac32]$・$\liminf A_n=[0,\frac12]$。$\operatorname{ess\,sup}\mathbf1_{\mathbb Q}=0$（$\sup$ は $1$）。

### 2.8 手で計算した答え（テストに使う）

$f(x)=x^2$、$\Delta=[0,0.3,0.5,1]$、$\zeta=[0.1,0.4,0.9]$:

| 式 | 答え |
|---|---|
| $R(f,\Delta,\zeta)$ | $0.01\cdot0.3+0.16\cdot0.2+0.81\cdot0.5=0.44$ |
| 上の和・下の和 | $0.577$・$0.143$ |
| $\lvert\Delta\rvert$・$\Delta x_2$ | $0.5$・$0.2$ |
| 4 等分の右端・真ん中 | $0.46875$・$0.328125$ |
| $\lim_{\lvert\Delta\rvert\to0}R(f,\Delta,\zeta)$ | $\frac13$（どの選び方でも） |
| $\mathbf1_{\mathbb Q}$ の $[0,1]$ の上の和・下の和 | いつも $1$・$0$（リーマン積分できない） |
| $\frac1{\sqrt x}$ の $(0,1]$ | 上の和は $\infty$。広義積分・ルベーグ積分は $2$ |
| $\int_0^1x\,d(x^2)$・$\int_0^2x\,d\lfloor x\rfloor$ | $\frac23$・$3$ |
| $\lambda([0,2]\cup[3,4])$ | $3$ |
| $\lambda(\{x\in[0,2\pi]\mid\sin x>\frac12\})$ | $\frac{2\pi}3$ |
| $\mu=2\lambda+3\delta_1$: $\mu([0,1])$・$\mu([0,1))$・$\int_{[0,1]}x^2d\mu$ | $5$・$2$・$\frac{11}3$ |
| $\#(\{1,2,5\})$・$\int_{\mathbb N}\frac1{n^2}\,d\#$（$n\ge1$） | $3$・$\frac{\pi^2}6$ |
| $\nu=f_*(\lambda|_{[0,1]})$: $\nu([0,\frac14])$・$\int y\,d\nu$ | $\frac12$・$\frac13$ |
| $x^2$ を $[0,1]$ で、値域を $[0,\frac14,1]$ で刻む: 下・上 | $\frac18$・$\frac58$ |
| $\lambda(\{x\in[0,1]\mid x^2>t\})$ | $1-\sqrt t$（$0\le t\le1$） |

### 2.9 壊さないもの

- 今の $\int\cdots dx$ の値と絵・$\Delta_xf$・$\nabla$・$\delta_{ij}$・`L=[…]` の番号・$f^{-1}(x)$・`x∈A` の真偽。row_digest で、サンプルの行が 1 つも変わらないことを確かめる
- $\mu$・$\lambda$・$\delta$・$R$・$S$・$U$・$L$・$s$・$m$・$\Delta$・$\zeta$ のスライダーや定義があれば、いつもそちら

## 3. 決めてもらうこと

| # | 決めること | おすすめ | 決まり |
|---|---|---|---|
| D1 | $\lim_{\lvert\Delta\rvert\to0}R(f,\Delta,\zeta)$ の値 | 行の $\zeta$ の選び方での値を出し、「どの選び方でも同じか」を一緒に言う（2.4） | おすすめどおり（2026-12-22、利用者） |
| D2 | $c\in[0,1]$（$c$ が決まっていない）の行 | 「1 つ選ぶ」の行にする（2.3） | おすすめどおり（2026-12-22、利用者） |
| D3 | $\int_0^1\mathbf1_{\mathbb Q}(x)\,dx$（$dx$ で書いたとき） | 0 と出し、「リーマン積分では値がありません」と添える | おすすめどおり（2026-12-22、利用者） |
| D4 | 1/3 までの順番 | この文書を先にし、FV12・FV15・SN16・SN18 と軸の縮尺（FV23a）は後に回す | おすすめどおり（2026-12-22、利用者） |

## 4. ステップ

| ステップ | 中身 | 前提 | 担当 |
|---|---|---|---|
| **RL0** | 口: `latex.ts` の読み（$\Delta$ の名前・$\lvert\Delta\rvert$・$d(\Delta)$・$R(f,\Delta,\zeta)$・$c\in A$ の行・$\mu(A)$・$d\mu$・$\delta_a$・$f^{-1}(B)$・$f_*\mu$・$d(x^2)$・2.7a の $\overline{\int_a^b}$・$\underline{\int_a^b}$・$\omega_f$・$V_a^b$・$\mu^*$・$\mu_*$・$\overline J$・$\underline J$・集合の $\limsup$・$\liminf$）と、4 つのファイルの空の形・表の行・⚙ の口・キーボードの欄「分割と測度」。**分割の値（2.2）まで作る** | — | A |
| **RL1** | 選んだ元と、余った番号を並べる（2.3）、任意の選び方の値と $\sup_\zeta$・$\inf_\zeta$（2.3a。読みの足りない所は `latex.ts` に足してよい） | RL0 | A |
| **RL2** | 測度の値と $\mu(A)$・$f^{-1}(B)$（2.6）と、外測度・内測度・ジョルダン容積・集合の上極限・下極限（2.7a） | RL0 | A |
| **RL3** | 量が近づく極限: 数・点・数列の番号（2.4 の前半） | RL0 | A |
| **RL4** | リーマン和・上の和・下の和・スティルチェス（2.5）と、上積分・下積分・振れ幅・全変動（2.7a）、任意の $\zeta$ での範囲と判定（2.3a）、**本来の形を出す・入れる**（2.5a の (a)・(b)） | RL1 | A |
| **RL5** | ルベーグ積分の値・a.e.・$L^p$・ess sup・不連続点の集合（2.7・2.7a） | RL2 | A |
| **RL6** | $\lvert\Delta\rvert\to0$（2.4 の後半）と、選び方で違うことの絵、任意の $\zeta$ の極限の判定を厳密値の所に（2.3a） | RL3, RL4 | A |
| **RL7** | 値域を刻む絵・層の積み重ね・測度の絵・収束の種類の表（2.7・2.7a） | RL5 | B |
| **RL9** | $n$ 重・線・面・$m$ 次元のリーマン和（2.5a の (c)）。RL6 が先に入っていれば $\lvert\Delta\rvert\to0$ も | RL4 | A |
| **RL8** | サンプル（下）・README・キーボードの確かめ・区切り | 全部 | 本体 |
| 後の組 | ラドン・ニコディムの $\frac{d\nu}{d\mu}$・収束定理の見比べ | | |

RL1・RL2・RL3 は同時に進める。RL4 と RL5、RL6・RL7・RL9 も同時に進める。

**サンプル**（RL8。自分の題材で）: 今の「測度とルベーグ積分」の 23 個のうち、∫ だけで書いてある短冊・単関数・逆像・指示関数・数え上げの例を、$\Delta$・$\zeta$・$\mu$ を使う形に**書き直す**。
足すもの: 代表点を手で動かす和／上の和と下の和で挟む／選び方で値が変わる関数／$n\to\infty$ なのに $\lvert\Delta\rvert$ が縮まない分割／階段の $g$ のスティルチェス積分／
横に刻む和と縦に刻む和を並べる／分布関数と層の積み重ね／点の重みと密度を混ぜた測度／写した測度／平均値の定理の $c$／円の上だけを動く点／標本点の選び方で変わる補間／上積分と下積分の間／任意の代表点で動く値の帯が、分割を細かくすると 1 点に閉じる・閉じない／外容積 1・外測度 0 の集合／全変動が上り下りの合計になること／本来の形で書いた和と $R$ を並べる／有理数だけ・無理数だけから選ぶ $\mathbf1_{\mathbb Q}$／柱で足す 2 重の和／弦で足す線積分／球面を小片で足す／内接する三角形では面積に近づかない円柱。

### 各ステップで守ること

- 数に上限を付けない（時間で区切って続きを計算する）。黙って違う答えを出さない: 分からなければ「数値では決められません」
- テストは 2.8 の答えを先に書く。自分の例も 5 つ以上、手で計算して足す
- `Δ`・`μ` などの名前を決めてある行がある図では、今までの読み方のまま

## 5. ほかの計画との関係

- 文書 2 の X5（→ の左が式の極限）: `@mlim` の形と「行き先ごと」のパネルを使う
- 文書 12（積分の見せ方）: 短冊・色・幕はそのまま。文書 25 の FV13（マス目で測る `cells`）は外と内から挟む絵で、測度の行から勧める
- 文書 26: 集合・所属・$\sup$・$\inf$。SN16（番号ごとの集合）は余った番号の決まり（2.3）を使う側になる
