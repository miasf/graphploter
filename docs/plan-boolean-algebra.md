# 文書 32: ブール代数とその拡張（BA）

利用者の要望（2026-12-23）:

> 「ブール代数をただの表での表示でなく、厳密な定義に於いてのグラフプロットや判定を作れるだろうか。さらにブール代数の拡張してブール微分やブール代数における∧∨排他的論理和、否定などの非集合での意味づけ」

> 「論理学のうちの論理回路は表でいいし、そのまま変えなくてもいいけど、数学的なことはグラフのほうでも行けたいね」

> 「新たに定義した関数を使うのも全然いいけど、**本来の定義通りに入力してもできるようにして**ね。これはすべての分野で言えることだから。」

**到達点**: 利用者が「台・演算・指定値」を普通の行で書くと 1 つの代数になり、同じ式をその代数で読んで、グラフに描き、成り立つかを判定できる。ブール微分・影響度・束の含意・t ノルムなどは、短い名前でも教科書の定義のままでも書けて、同じ答え・同じ絵になる。

**証明器は作らない**（文書 31 と同じ）。有限の計算は全部調べて「確かめた」と言い、実数の上の文は文書 31 の判定（judge）に渡す。

渡された md は公開しない。この文書には、試した結果の数と、自分たちで作った例・広く知られた例だけを書く。

1 ステップ = 1 つのまとまったコミット。名前は **BA0〜BA12**。担当は `docs/agent-tiers.md` の段階。
「実装の土台」は出発点で、命令ではない。合わなければ直して、0 章に「計画との違い」を書く。

## 0. 進み具合

| ステップ | 状態 | 記録 |
|---|---|---|
| BA0 目標の表と、空のファイル | 済み（2026-12-23） | 下の「記録」。対 94 組のうち、始めに通ったのは 4 組 |
| BA1 値としての $\land,\lor,\oplus,\lnot$ と、足りない書き方 | 済み（2026-12-23） | BA1 の対 36 組が全部通る（表の全体は 44 / 98）。足りない口は記録に |
| BA2 代数の行・指定値・妥当 | まだ | |
| BA3 立方体とブール微分 | 済み（2026-12-24） | BA3 の対 8 組（47〜54 番）が全部通る。残したものは記録に |
| BA4 スペクトルと実数への拡張 | 済み（2026-12-24） | BA4 の対 12 組が全部通る（表の全体は 56 / 103）。残したものは記録に |
| BA5 束・補元・含意 | まだ | |
| BA6 集合の代数・ブール環・商・表現 | まだ | |
| BA7 多値・ファジィ・確率の区間 | まだ | |
| BA8 状態の動き | 済み（2026-12-24） | どの書き方も同じ図（`transitions(G)`・写像・定義の行・連立の漸化式・$Q'=\dots$）。更新の順番・入力・可逆。対の 86 番の定義の側だけは文の判定待ち |
| BA9 波形と決定図 | まだ | |
| BA10 様相・開集合の代数・部分空間 | まだ | |
| BA11 格子の辺のビットと情報の量 | まだ | |
| BA12 区切り | まだ | |

### 記録

（各ステップの担当が、自分の名前の節をここに足す。作ったもの・計画との違い・足りない口・測った数・手元で見る式）

#### BA0

- **対の表** `core/tests/data/boolean.tsv`: 94 組（偽・値なしが 24）。画面と同じ変換で計算エンジンの文にしたものが `boolean.txt`（新しく打った行の文と、保存した行の文の両方）。
  作り直しは `web/` で `BOOLEAN_WRITE=1 npm test -- booleanTable`、答え合わせは `core/tests/boolean_pairs.rs`（1 組だけ見るのは `BOOLEAN_ROW=8`）
- 見張り方は「通った数」でなく、1 行ずつの欄「通る・まだ」にした: 並べて進める担当が同じ数を書き換えてぶつからず、どの組が落ちたかも分かる。通るようになったら、自分の行を「通る」に直す
- 真理値の全部を 1 つの数で比べる書き方: $\sum_{(a,b,c)\in\{0,1\}^3}2^{4a+2b+c}g(a,b,c)$（値が 1 の点の番号の 2 のべきの和）
- 絵の比べ方は `common/sets.rs` の `Shape`（点・線の端・○・●・長さ・面積）。`common/view.rs` の `Sheet` は機能の絵だけで、今までの道の絵と比べられないため
- 計画との違い:
  - `VIEWS` の行の空の関数は `No` でなく「cube は準備中です」の誤りを返す（`No` だと「1 行にそれだけを書いてください」という間違った案内になる）
  - 新しい機能の `SHAPES`・`CLAIMS` は、どれも一般の定義（`general`）のすぐ後・表の頭に置いた（代数の行 $K=(\dots)$ を、集合・商の行より先に見るため）
  - 打った字を立体の名前に変える表（`TYPED_VIEW_NAMES`）は、`READY_FEATURES` の機能だけにした（まだ動かない cube・walsh などを打ったとき、文字の積のまま）
  - サンプルのファイル `valueLogic.ts`（BA1）も足した
- キーのまとまり: 頁「ブール関数」（ブール関数・スペクトル・状態・波形・辺と情報）と「束と代数」（代数・束・集合の代数・多値・様相）。命令のキーだけ入れてある。記号のキーは各担当が自分のまとまりに足す

#### BA1

- **計算エンジン** `core/src/value_logic.rs` と `value_logic/`: `rewrite.rs`（行を読む前に、値どうしの $\land,\lor,\oplus,\lnot,\Rightarrow$ を関数の呼び出しへ書き直す）・`vectors.rs`（$\{0,1\}^n$ の元の成分）・
  `finite.rs`（有限の範囲の ∀・∃ を分数で全部の組）・`draw.rs`（0・1 の点の絵）・`extent.rs`（条件に座標の入った最大・最小）。入口は `Defs::parse` の頭・`compile_row` の頭・厳密値の入口の 3 か所
- **1 章の 36 番**（黙って 0 の平面）を最初に直した。関数の式の全体が 0・1 の演算なら $f|_{x=0}\oplus f|_{x=1}$、ほかの式と混ざれば誤り、定義の行が読めなければ誤り。
  再発を防ぐテストは `core/tests/bool_values.rs` の `derivative_is_not_a_zero_plane`
- **対**: BA1 の 36 組（元の 32 組と、足した 95〜98 番）が全部通る。後のステップの組も 83・85・88・94 番が先に通った。表の全体は 44 / 98
- **テスト**: `core/tests/bool_values.rs`（11 個。新しい行・保存した行の両方、同名のスライダー・空・端の開閉・今までの読み・GLSL が 1 通り）、`exact_boolean.rs` の `ba1_…`、`web/src/lib/latexBoolean.test.ts`
- **今までの行**: サンプルとテストの式 6529 行の `row_digest` を変更の前後で比べた。サンプルの行に違いは無い。
  違ったのはテストの式の 3 行だけで、$3\oplus5$（下の「計画との違い」）・誤りの文の言い回し 1 行・時間で切る行 1 行。ほかの 154 行は、同じ版でも流すたびに標本の数が変わるので、種類の文だけを見た
- **直した前からの誤り**: 有限集合の $\sup\{1,2,3,6\}$ が表示の範囲の外の元を見落として 3／入れ子の個数 $\#\{\dots\}$ が 0／$y=\sup\{t\in\{0,1,2\}\mid t\le x\}$ が水平な線／
  保存した行の $(x,y)\in\{0,1\}^2$ を開いた区間と読む／新しい行の $\sum_{a\in\{0,1\}}$ が誤り
- **計画との違い**:
  - $\bigoplus$ は新しい命令でなく、$\operatorname{mod}(\sum,2)$ に書き直す（中身が 0・1 でなければ値なし）
  - GPU の命令は足さず、今ある命令の式に直す（$x\land y$ は $xy$ に、0・1 でなければ値なしになる項を足したもの）。区間の計算もそのまま通る
  - 有限の範囲の文は `judge.rs` を変えず、別のファイルで調べる。値の演算・$\gcd$ を使う文は先に、ほかの文は今までの判定が「決められません」のときだけ
  - コミットは「前半・後半」でなく「計算エンジンと変換」「キー・サンプル・記録」に分けた。書き方の読みと値の演算が、同じ書き直しの中で絡むため
  - $3\oplus5$ は前は誤り、今は値なしと案内（テストを 1 行直した）
- **足りない口**:
  - 写像の宣言だけの行 $f\colon\{0,1\}^n\to\{0,1\}$（式が無い）は読めない。$x\mapsto\dots$ と 1 つの文字の写像は、値の演算の関数にしない
  - $\operatorname{Inf}_x(f)=\frac12$ が、関数の列の定義と読まれる（BA3）
  - 名前の無い 2 成分の写像 $(x,y)\mapsto(x\oplus y,x)$ は点が出ない（BA8）
  - 条件に座標の入った $\max$ は、不等式を「かつ」でつないだ条件だけ。$[a,b]$ を 64 等分して探すので、それより細い区間は見落とすことがある
  - $x\land y$ と、0・1 に限らない座標を混ぜた行（$(x\land y)+z=1$）は誤り
- **測った数**: `row_digest` 6529 行は 96 秒（前は 104 秒の回もあり、差は揺れの中）。0・1 の点の行は 5〜30 ms、条件に座標の入った最大の曲線は約 100 ms
- **画面**: 2 個のサンプル・打った行 13 個・幅 390 を確かめた。長押しの候補（幅 320・390・1280 と横向き）は、はみ出し 0 個
- **手元で見る式**: $f(x,y)=x\land y$ と $z=\frac{\partial f}{\partial x}$（奥の 2 点が 1）／$x\oplus y=1$（2 点）／$y=\max\{t\in[0,1]\mid t^2\le x\}$／$\bigoplus_{b\in\{0,1\}^2}f(b)$（1）／$0.3\land0.8$（値なしと案内）

#### BA2

#### BA3

- **作ったもの**
  - 計算の芯 `core/fieldnum/src/cube.rs`: 差分（1 変数・向き・高階）・影響度の個数・感度・代数標準形・点での展開・$\frac{\partial f}{\partial x}=g$ の解。積の微分は 2 変数の $16\times16$ 組の全部、解の数 16 は 256 個の関数の全部で確かめた
  - 行と絵 `core/src/views/cube.rs`・`cube/change.rs`（差分の向きの見分け）・`cube/draw.rs`（絵）。2 変数からの定義の行・$\operatorname{cube}$・$\operatorname{anf}$・微分・$\operatorname{Inf}$・解の行
  - **微分の絵は、書き方によらず同じ**: 記号・値を入れた ⊕・反転した点との ⊕・$e_1$ を足した点との ⊕ を、展開する前の式の形から「どの変数の差分か」に直す。値だけが同じで差分の形でない式（$g(x,y,z)=\lnot y\land\lnot z$）は、ふつうの関数の立方体
  - $\operatorname{Inf}$ の添字は変数の名前・番号・スライダー・$\sum_i$ の $i$。$\operatorname{maj}$ は引数がいくつでも（偶数個で同じ数なら 0 と注を出す）
  - 逆 $\frac{\partial f}{\partial x}=g$: 解の全部の数・番号で選んだ 1 つ（⚙）・その $f$ を行にするボタン。$g$ が $x$ で変われば、食い違う組を言う
  - ⚙ `CubeSettings.svelte`・`cubeView.ts`、キー 5 個（長押し 5 個）、サンプル 4 個（欄「論理」）、README
- **一緒に直した誤り**

| 式 | 前 | 今 |
|---|---|---|
| $2^{-3}\#\{v\in\{0,1\}^3\mid\dots\}=\frac14$・$\sum_{v\in\{0,1\}^2}f(v)=3$ | 「座標のどれかを使った式に」の誤り | 真・偽（下準備で残した文。`claim` は変えず、`value_logic/finite.rs` で先に調べる） |
| $D_xf$（$f$ にスライダーがある） | 「変数 'D' はここでは使えません」 | 差分 |
| $D_{e_1}f$・$g(x,y,z)=f((x,y,z)\oplus e_1)$ | 向きが決まっていない誤り・読めない $e_1$ | 基本ベクトル |
| $\operatorname{Inf}_x(f)=\operatorname{Inf}_y(f)$ | 「関数の列」 | 真・偽 |
| $\frac{\partial f}{\partial x}$ だけの行（3 変数） | 「= 0 を付けてください」 | 立方体 |

- **対**: 47〜54 番が全部通る。52 番の定義の側は、$\operatorname{cube}$ と点の集合では辺のある・なしで絵が違うので、$\min$・$\max$ で値を書いた関数の $\operatorname{cube}$ に直した。● が集合 $\{(x,y,z)\in\{0,1\}^3\mid f=1\}$ の点と同じことは `bool_cube.rs` で見る
- **計画との違い**
  - 微分の行の 3 変数からは、頂点の ●・○ を置かない（$f$ の行と重ねて見るため。頂点をたたくと値は出る）。3D 表示の 2 変数は、値を高さにした 4 点と床の正方形
  - 光る辺・塗る面は、微分の行ではその行の色（2 つの向きを並べて見分ける）、関数の行の ⚙ では目立つ色
  - 角の 0・1 の並びの字は、3・4 変数で大きく見えるときだけ（4 変数は外の立方体だけ）。小さいときは「図に合わせて拡大」のボタン
  - 9 変数からは始めから色の表。4 階から上の差分は、辺だけの立方体と個数の文
  - $f(x)=\lnot x$（1 変数）の行は、今までどおり $y=f(x)$ の 2 点
- **今までの行**: サンプルとテストの式 7436 行の `row_digest` で、図か種類の文が変わったのは BA1 のサンプルの 5 行だけ（正方形の辺と光る辺が付いた。微分の 3 通りは、変更の後も 3 つともハッシュまで同じ）
- **テスト**: `core/tests/bool_cube.rs`・`fieldnum` の `cube`・`cube/change.rs`・`cube/draw.rs`・`web/src/lib/cubeView.test.ts`。
  全体は 4296 個のうち 4288 個が通り、落ちたのは 8 個。7 個（`real_and_complex_sets` の 2 個・`set_counts` の `close_ends_…`・`set_indexed` の `loops_are_errors`・`textbook_input` の `powers_of_named_sets_…`・`view_supremum` の `ends_from_limits_…`・`wrong_values` の `integer_samples_…`）は、この枝の始めの版でも同じに落ちる。
  残る `diagram` の `sliced_closure_resumes` は時計の刻みに頼るテストで、単独では 640 回中 1 回（始めの版は 640 回中 0 回）。触っていないファイル
- **足りない口・残したもの**
  - $f(p,q)$ のように引数が座標でない関数の、微分だけの行 $\frac{\partial f}{\partial p}$ は誤りのまま（$g(p,q)=\frac{\partial f}{\partial p}$ と名前を付ければ描ける）
  - 色だけの表（9 変数から）は、3D 表示でも床に平らに置く
- **手元で見る式**: $f(x,y,z)=(x\land\lnot y)\lor z$ と $D_zf$（3 本が光る）／$D_xD_yf$（床の面）／$\operatorname{Inf}_z(f)$（0.75）／$\frac{\partial f}{\partial x}=\lnot y\land\lnot z$（$f$ の行を消して。16 個）／$\operatorname{anf}(f)$

#### BA4

- **値**（`core/src/views/walsh.rs`・`core/fieldnum/src/walsh.rs`）: $\operatorname{walsh}(f)$・$\operatorname{mle}(f)$・$\operatorname{Stab}(f)$ は関数、$\operatorname{Stab}_\rho(f)$ は数。
  $f$ は関数の名前か式 $x\land y$。`z=mle(f)`・`2mle(f)+1`・$\frac{\partial}{\partial x}\operatorname{mle}(f)$ では座標に、`g(p,q)=mle(f)` では左辺の引数に当てはめる。
  $g(y,x)=\operatorname{mle}(f)$ は $\frac{\partial f}{\partial x}$ と同じく、$f$ の式の $x,y$ に名前で合わせる
- **図**（`views/walsh/draw.rs`）: `walsh(f)`・`W=walsh(f)`・`W` の行は、次数の順の棒・大きい順に足す ▶ と $(-1)^f$ の枠・たたいた組の模様を重ねた立方体。
  `mle(f)` だけの行は $[0,1]^2$ の曲面と角の点（3 変数からは ⚙ の値での切り口）、`Stab(f)` だけの行は $-1\le\rho\le1$ の曲線
- **直した読み**（前 → 今）:

| 式（$f=(x\land\lnot y)\lor z$） | 前 | 今 |
|---|---|---|
| $\operatorname{walsh}(f)(0,0,1)^2$・$\sum_ss_1\operatorname{walsh}(f)(s)^2$ | 「ベクトルのべきは使えません」 | $\frac9{16}$・$\frac14$ |
| $\operatorname{walsh}(f)(0,0,1)$ の厳密値 | 出ない（0.75） | $\frac34$（定義の行と同じ） |
| $w(s)=2^{-3}\sum_x(-1)^{f(x)+s\cdot x}$ の $w(0,0,1)$ | 「スカラーと 3 成分のベクトルは…」 | $\frac34$（$w((0,0,1))$ も） |
| $\hat f(s)=\dots$ の $\hat f(0,0,1)$ | 誤り | $\frac34$ |
| $g(p)=\sum_bf(b)\prod_ip_i^{b_i}(1-p_i)^{1-b_i}$ の $g(\frac12,\frac12,\frac12)$ | 「$p$ が定義されていません」 | $\frac58$ |
| $\sum_v\sum_u(-1)^{f(v)+f(v\oplus u)}\dots$ | 「f の引数は 2 個です（4 個あります）」（2 変数で） | 動く |
| $\sum_v\sum_w\dots(v_1\oplus w_1)$ | 「片側が組なら…」 | 動く（束縛した $w$ の $w_1$ を、座標の $w$ と読んでいた） |
| $\prod_{i=1}^n$ の中の $v_i$・$p_i$ の入った値の厳密値 | 出ない（「記法 cases は…」） | 分数で出る。条件が有理数どうしの比べになる場合分けを選ぶ（`exact/convert.rs` の `chosen_case`） |

- **対とテスト**: 対の表の 58〜61 番が通り、61 番の定義の側を $\frac{59}{128}$ から本来の定義の和に替え、99〜103 番を足した。
  `core/tests/bool_walsh.rs` 18 個（値 100 余り。真の文と、少し変えて偽になる文を対に）、`fieldnum` の `walsh` に 4 個（3 変数の 256 個の関数の全部で、二乗和・逆変換・影響度）
- **計画との違い**:
  - 角の点は `mle(f)` だけの行に付ける。$z=\operatorname{mle}(f)$ は定義の行と同じ曲面だけ（2.5 の「同じ絵」のため）
  - `views/walsh.rs` の `shape` は、いつも `No` ではなくなった（名前だけの行 `W` と、`mle(f)`・`Stab(f)` だけの行を見る）。見るのは行の頭の文字だけなので、ほかの行は遅くならない
  - サンプルは 4 個（拡張の切り口と、差分の XOR との違いを分けた）
  - $f$ の中のスライダーは `mle` の式に残し、動かしても GLSL が変わらない（変数が多く式が大きいときは、今の値の数にする）
- **今までの行**: サンプルとテストの式 7475 行の `row_digest` を前の版と比べ、変わったのは、新しいサンプルと新しいテストの式だけ（同じ版を 2 回流しても違う 154 行と、3 秒で区切る 1 行を除く）
- **測った数**: 3 変数の棒の図 5〜17 ms、6 変数 8 ms（クラウドの機械で）
- **残したもの**:
  - $\sum_{s\in\{0,1\}^3}\operatorname{walsh}(f)(s)^2=1$ のように、有限の和の値を比べる文は「表示中の座標のどれかを使った式に」の誤りのまま。原因は組 1 の前の下準備に書いた `claim.rs` の行の見分けで、ほかの担当が直している。$\forall$ の中では動く
  - 場合分けを含む値の差がちょうど 0（$g(\frac12,\frac14)-\operatorname{mle}(f)(\frac12,\frac14)$ で、$g$ が $\prod_i$ の定義）だと「値が桁落ちして形を描けません」。厳密値は 0 と出る。この仕事の前からある誤りで、$=$ の文なら真と出る
  - $z=\sum_bf(b)\prod_ix_i^{b_i}\dots$ の $x_i$ は、組 $x$ の行が無ければ誤り（座標 $x,y$ の番号とは読まない）。$g(p)=\dots$ の形で書く
  - $P(f=1)$ の書き方は読まない。確率は $\operatorname{mle}(f)$ で書く
  - $\operatorname{Stab}_2(f)$ は多項式の値を出す（反転の確率として読めるのは $-1\le\rho\le1$ だけ）
  - $y=\operatorname{Stab}_x(f)$ を境にした領域は、$f$ の中のスライダーを動かすと GLSL を組み直す（係数が数で入るため）
- **手元で見る式**: $f(x,y,z)=(x\land\lnot y)\lor z$ と $\operatorname{walsh}(f)$（棒をたたく・▶）／$\operatorname{mle}(f)$（⚙ の「z の値」）／$\operatorname{Stab}(f)$（「ρ をスライダーにした値を足す」）／$z=\frac{\partial}{\partial x}\operatorname{mle}(x\oplus y)$

#### BA5

#### BA6

#### BA7

#### BA8

- **計算の芯** `fieldnum/transition.rs`: 番号の表から、周期・行き着く先・流れ込む歩数・像の数・同じ先へ行く組（`flow`）、更新の順番（`in_order`・`one_at_a_time`）、入ったら出られない集まり（`trapped`）、輪と木の置き場所（`rings`）
- **読む所** `views/transitions/read.rs`: どの書き方も「状態 × 入力 → 次の状態」の 1 つの表にする。文字を書けない名前に替えてから、いつもの式の道（`value_logic` → 展開 → まとめて計算）に通すので、論理の記号の無い $\operatorname{mod}(x+y,2)$・$\lvert x-y\rvert$・多項式も同じ計算
- **絵** `views/transitions/draw.rs`: ● は周期の上、○ は二度と戻らない状態。往復する矢印は曲げる。▶ は矢印に沿って動く。点を押すと、そこから

**直した前と後**

| 式 | 前 | 今 |
|---|---|---|
| $G=(x\oplus y,x)$ と $\operatorname{transitions}(G)$ | 準備中です | 図（固定点 1 個・3 周期 1 個、可逆） |
| $(x,y)\mapsto(x\oplus y,x)$ | 「写像」で図は空 | 同じ図 |
| $(a,b,c)\mapsto(\lnot c,a,b)$ | 「命題論理の式」 | 図（6 周期と 2 周期） |
| 定義の行 $G(x,y)=(x\oplus y,x)$ | 「ベクトル場」で図は空 | 同じ図 |
| 1 行の $x_{n+1}=x_n\oplus y_n,\ y_{n+1}=x_n$（後ろに `,x_0=1,y_0=0` も） | 「x_(…) の添字」の誤り | 同じ図。$x_3$・$y_3$ をほかの行で使える |
| $(x_{n+1},y_{n+1})=(x_n\oplus y_n,x_n)$ | 誤り | 同じ図 |
| $Q'=T\oplus Q$・$Q^{+}=\dots$・$Q_{n+1}=T_n\oplus Q_n$ | 誤り | 2 状態の図。矢印の字が入力 $T$ |
| $p_{n+1}=p_n\oplus q_n$（決めていない文字の数列どうしの $\oplus$） | 読めない定義になる | 数列として読む（$x,y$ のときと同じ） |

固定点の集合・周期の文・1 対 1 の文（$G(a,b)=G(c,d)\Rightarrow(a,b)=(c,d)$）は、基準の版でもう動いていた。

- **決めたこと**:
  - 命令を書かない写像・定義の行を図にするのは、論理の演算があって、値がいつも 0・1 のときだけ。$(\operatorname{mod}(x+y,2),x)$・$(y,x)$ の行は今までどおりベクトル場で、`transitions(G)` と頼めば図になる
  - 初めの値も入力も決まっている 1 本ずつの漸化式の行は、今までどおり数列の図。状態の図は $\operatorname{transitions}(x,y)$
  - 「$x$ から順に」は、替えた後の値で次を計算する。$y_{n+1}$ の式に $x_{n+1}$ を書いた行と同じ動きになる（テストで見張る）
  - 入力つきの「3 歩ごとに同じ」は、調べた歩数で 3 回以上くり返したときだけ書き、「調べた 24 歩では」を付ける（証明ではない）
- **計画との違い**:
  - 1 行の連立は `claim` で引き受けず、定義の表を作る頭（`Defs::parse`）で 1 本ずつの行に分ける（`transitions::separated`）。引き受けると、座標 $x$ がほかの行でも引き受けた名前になるため
  - 触る所の表に無いファイルを 3 か所、小さく直した: `expand.rs`（上の 2 行）、`value_logic/rewrite.rs`（決めていない名前の漸化式は値）、`App.svelte` と `params.ts`（1 行に名前が 2 つ以上ある行を直したとき、$y$ だけを使う行も計算し直す）
  - 4 文字からは立方体でなく、周期を輪に並べる（⚙ で選べる）。時間を縦にした色の表は作らず、値の並びを文で書く
- **テスト**: `core/tests/bool_transitions.rs` に 18 個（指示の例 15 組と、名前・スライダー・退化した形・0・1 でない値・3D）、`fieldnum` に 9 個、`web/src/lib/transitions.test.ts`。対の表の 84 番を「通る」に
- **測った数**: core の全体は 4295 個通過・落ちた 0・飛ばした 125（261 秒）。web は `check` の誤り 0、`npm test` 184 ファイル通過。`row_digest` は 7442 行のうち、変わったのはテストの式 $G(x,y)=(x\land y,x\lor y)$ の 1 行（誤り → この図）だけ（同じ版でも揺れる 155 行は、種類の文を見た）。4〜32 状態の図は 4〜85 ms
- **残したもの**:
  - **対の表の 86 番**の定義の側 $\min(0,1)=\min(1,0)\land\max(0,1)=\max(1,0)\land0=1$ は、「連立一次方程式が矛盾しています」の誤り。数だけの等式を $\land$ でつないだ文を、文の判定が受けないため（この担当では変えない決まり）。短い側（$\forall$ の文）は偽と答える
  - `latex.ts` の読みの不足: 4 成分の $(a,b,c,d)\mapsto(\dots)$・番号つきの $(x_1,x_2)\mapsto(\dots)$・1 文字の $x\mapsto\lnot x$ は、画面が読めない。$\operatorname{transitions}((a,b,c,d)\mapsto\dots)$ か関数の行なら動く
  - $T_0=1,\ T_1=1,\dots$ を 1 行に並べる形は読めない（$T=[1,1,0,1]$ か、1 行ずつ書けば $\operatorname{transitions}(Q)$ は動く。数列の図 $Q_n$ のほうは、1 行ずつの形を今までどおり読めない）
  - 2 つ前の値を使う漸化式は、この図にしない（誤りの文で言う）
- **手元で見る式**: $(x,y)\mapsto(x\land y,x\lor y)$ と ⚙「どれか 1 つだけ」（10 から 00 か 11）／$(a,b,c)\mapsto(b\land c,a\lor c,a\oplus b)$（4 歩の流れ込み）／$Q'=(J\land\lnot Q)\lor(\lnot K\land Q)$／$(x_{n+1},y_{n+1})=(x_n\oplus y_n,x_n),(x_0,y_0)=(1,0)$ と $x_2+10y_2$（10）

#### BA9

#### BA10

#### BA11

#### BA12

#### 組 1 の前の下準備（2026-12-24）

BA3・BA4・BA8 が一緒に使う部品と、ブール関数の行の誤りの直し。3 つの本体（立方体・スペクトル・状態の図）は作っていない。

**3 人が使う口**

| もの | 場所 | 使い方 |
|---|---|---|
| 真理値の表 | `value_logic/table.rs` の `of(x, f)`（式の中の命令 `CallFn`）・`named(name, params)`（行の機能 `Row`） | `Table { vars, values }`。`vars` は左辺の引数の名前（$\operatorname{Inf}_x$ の x の番号を引ける）、`values[code]` は `bool`。値が 0・1 でない・値が無い・関数でない・定義が無い、は誤りの文（$f(x,y)=x+y$ は「f(1, 1) は 2」）。24 変数まで |
| 頂点の番号 | `fieldnum::cube::bit(n, k)` | 先頭の変数が最上位のビット。$f(1,1,0)$ は番号 `0b110`。表・立方体・係数・`bool_props.rs` で同じ |
| 立方体の頂点 | `fieldnum::cube::place(n, code, flat) -> [f64; 3]` | n ≤ 3 は本当の座標（2D の n = 3 は斜めから見た形）、n = 4 は大小 2 つの立方体、n ≥ 5 は 1 の個数の段。画面の軸へは `Row::place` で |
| 立方体の辺 | `fieldnum::cube::edges(n) -> Vec<(a, b, k)>` | a は変数 k が 0 の端、b は 1 の端 |
| スペクトルの係数 | `fieldnum::walsh::coefficients(&values)` | 番号 S の順。速い変換。`walsh(f)(0,0,1)` の値もこれ |
| 添字つきの命令 | `views::SUBSCRIPTED`（`Inf`・`Stab`） | `Inf_x(f)` は関数 `influence` に `[x, f]`、`Inf_1(f)` は `[1, f]`、`Inf(f)` は `[f]` で届く。`Stab_{1/2}(f)` は `[1/2, f]`、`Stab_ρ(f)` は `[rho, f]` |
| 種類の順 | `views/mod.rs` の `SHAPES` の説明 | 値が 1 つの関数の定義は cube、値が組の写像は transitions、walsh は命令だけ（`shape` はいつも `No`） |
| キーを出す | `viewNames.ts` の `READY_FEATURES` | 自分の行の `//` を外す |

**直した誤り**

| 式（$f=(x\land\lnot y)\lor z$） | 前 | 今 |
|---|---|---|
| $D_{(1,1,0)}f$ の $(1,0,0)$・$(0,0,0)$ | 1.414…・0.707… | 1・0 |
| $f=x\land y$ の $D_{(1,1)}f(0,0)$ | 0 | 1 |
| $D_{\mathbf v}f(x,y)$（$v=(1,1)$ の行がある） | 黙って 0 | $f(x)\oplus f(x\oplus v)$。$v$ が決まっていなければ誤り |
| $\#\{v\mid f(v)\ne f(v\oplus e_1)\}$・集合だけの行 | 「e1 は使えません」・0 点 | 2・2 点 |
| $f(v\oplus(1,0,0))$（$\sum$・$\#$ の中） | 誤り | 2 |
| $\sum_i\sum_v(f(v)\oplus f(v\oplus e_i))$ | 誤り | 10 |
| $\{(x,y)\mid G(x,y)=(x,y)\}$（$G=(x\land y,x\lor y)$） | 0 点 | 3 点 |
| $\forall x,y\,(G(G(G(x,y)))=(x,y))$ | 決められません | 真 |
| $G(1,0)$ の案内 | 「ほかの数が入っています」が付く | 付かない |
| $H(x,y)=G(G(x,y))$ の $H(1,1)$ | 「文字は 2 個です」 | 点 $(1,0)$ |
| 逆変換の $\forall$（$\sum_sw(s)(-1)^{s\cdot x}=(-1)^{f(x)}$） | 図形なし（0 = 0） | 真 |
| $\lvert g(1,y)-g(0,y)\rvert=f(0,y)\oplus f(1,y)$（$g$ は多重線形の拡張） | 決められません | 真 |
| $\operatorname{Inf}_x(f)=\frac14$ | 「関数の列」の定義 | 命令（中身は BA3） |

- **原因で、指示の見込みと違ったもの**:
  - $e_1$ の誤りは `vectors.rs` でも `relation/finite.rs` でもなく、一般の定義の `generic/points.rs`。$v\in\{0,1\}^3$ の $v$ を先に $(x,y,z)$ に開くので、$e_1$ が残っていた。n = 4 で動いたのは、開くのが 2・3 成分だけだから。`_` か $\lvert\ \rvert$ のある行だけなので、$v_1=1$ も落ちていた
  - $H(x,y)=G(G(x,y))$ は `views/families.rs`。$G(x,y)=(y,1-x)$ の組を開いた区間 $(p,q)$ の族と読んでいた
  - 逆変換は、$\sum_{(a,b)}$ が束縛する a, b を「決まっていない文字」と数えて、有限の全部を調べる前に降りていた。もう 1 つは $0^0$ を分数の計算が値なしにしていたこと（数の計算と同じ 1 に）
- **テスト**: `bool_values.rs` に 9 個、`table.rs` に 3 個、`fieldnum` の `cube` に 5 個・`walsh` に 2 個。対の表は 55〜57 番が通って 47 / 98
- **今までの行**: サンプルとテストの式 6878 行の `row_digest` で、種類の文も図も変わらなかった（同じ版を 2 回流しても違う 155 行と、3 秒で区切る 1 行を除く）
- **前からの失敗**: `textbook_input.rs` の `bifurcation_ridges_follow_the_zoom`（分岐図の点の数 1770000 と 1767000）は、この枝の始めの版の CI でも同じ数で落ちている。触っていない
- **読みが変わった所**: 引数が 2 つ以上で値が丸括弧の組の関数 $G(a,b)=(a,b)$ から作った $H(a,b)=G(a,b)$ は、写像になった。$x\in H(1,2)$ と区間に使うことは、もうできない（$x\in G(1,2)$ は今までどおり）
- **残したもの**:
  - 個数や有限の和の値を比べる文 $2^{-3}\#\{v\mid\dots\}=\frac14$・$\#\{1,2\}=2$・$\sum_{v\in\{0,1\}^2}f(v)=1$ は「表示中の座標のどれかを使った式に」の誤り。主張の行の見分け（`claim.rs` の `read_claim`）が、集合の記号のある行を全部外すため。`claim` はほかの担当が直しているので変えていない。**対の表の 53 番（BA3）の定義の側が、これで落ちている**。集合に名前を付けた $2\#D=4$ は動く
  - 引数が 1 つの曲線 $F(t)=(t,t^2)$ と $H(t)=F(2t)$ の $H(3)$ は、前から区間 $(6,36)$ と読まれる。$F(x)=(0,x)$ の区間の族と形が同じで、決めるのに利用者の判断が要る
  - $f(v\oplus w)$ の $w$ に、別の行で決めた組 $w=(1,0,0)$ を使う形は誤りのまま（$(1,0,0)$ か $e_1$ と書けば動く）


## 1. 今の動き（2026-12-23、公開版 8388bb5c）

代表の 40 個を、画面と同じ変換（`latexToText`・`latexToSetText`・`booleanLatex`）を通して計算エンジンに入れた。画面（ブラウザ）では見ていない。

| 結果 | 数 |
|---|---|
| もう動く | 13 |
| 答えは右下に出るが、グラフ領域は空 | 5 |
| 読めない（誤りになる） | 17 |
| 答えや読みが違う・真偽が伝わらない | 5 |

**もう動く（13）**: 1 $\{0,1\}^3$ の 8 点 ／ 2 $z=\sum_{a=0}^1\sum_{b=0}^1f(a,b)x^a(1-x)^{1-a}y^b(1-y)^{1-b}$ の曲面 ／ 3 多数決 $f$ の $\frac18\sum_a\sum_b\sum_c(-1)^{f(a,b,c)}(-1)^{a+b+c}=-\frac12$ ／ 4 $\mathcal P(\{1,2,3\})$ と包含の図 ／ 5 $A\cap(A\cup B)=A$（真）／
6 $\{x\in W\mid\exists y\in P\ (x,y)\in R\}$ と $\{x\in W\mid\forall y\in W\ ((x,y)\in R\Rightarrow y\in P)\}$ ／ 7 $R\circ R$ ／ 8 $\{(x,y)\in D\times D\mid\gcd(x,y)=x\}$（$D$ は 30 の約数。27 点）／ 9 $T(x,y)=\max(0,x+y-1)$ の曲面と $T(0.6,0.6)=0.2$ ／ 10 関数を渡す定義 $N(T,x,y)=1-T(1-x,1-y)$ と $z=N(g,x,y)$ ／
11 $\sup\{t\in[0,1]\mid\min(0.8,t)\le0.3\}=0.3$ ／ 12 $G(x,y)=(y,1-x)$ と $\operatorname{orbit}(G,(0,0),4)$ ／ 13 $\{(x,y)\in S\times S\mid y=\operatorname{mod}(2x+1,4)\}$

**答えは右下に出るが、グラフ領域は空（5）**: 14 ⚙「ブール代数として読む」の $F(A,B,C)=AB+BC+CA$ ／ 15 その $\frac{\partial F}{\partial A}$（答え $B\overline C+\overline BC$） ／ 16 $\frac{\partial^2}{\partial A\partial B}(ABC)$（答え $C$） ／ 17 $A\oplus B\oplus C$ ／ 18 $p\lor\lnot p$（恒真）

**読めない（17）**

| 番号 | 式 | 今 |
|---|---|---|
| 19 | $1\land0$ | 数の $\land$ が無い |
| 20 | $f(p,q)=p\oplus q$ と $f(1,0)$ | 「集合 q は定義されていません」 |
| 21 | $x\oplus y=1$ | 誤り |
| 22 | $f(0,y)\oplus f(1,y)$ | 誤り |
| 23 | $f(x,y)\oplus f(x\oplus1,y)$ | 誤り |
| 24 | ⚙ の行の $F(0,B,C)\oplus F(1,B,C)$ | 「閉じ括弧 ) が要ります」 |
| 25 | ⚙ の行の $D_AD_B(ABC)$ | 誤り |
| 26 | $\{(x,y,z)\in\{0,1\}^3\mid x+y+z\ge2\}$ | 条件の中の $\{0,1\}^3$ が読めない（単独の行なら動く。$x,y\in\{0,1\}$ と書けば動く） |
| 27 | $2^{-3}\#\{(x,y,z)\in\{0,1\}^3\mid f(x,y,z)\ne f(1-x,y,z)\}$ | 同じ所 |
| 28 | $x\land y=\min(x,y)$（演算の定義のつもり） | 「集合 x は定義されていません」 |
| 29 | $\max\{z\in D\mid\gcd(4,z)\mid2\}$ | $\max$ の中の集合が読めない（$\sup$ なら動く） |
| 30 | $z=\max\{t\in[0,1]\mid\max(0,x+t-1)\le y\}$ | 同じ所 |
| 31 | $\forall a,b,c\in C\ (\max(0,a+b-1)\le c\Leftrightarrow b\le\min(1,1-a+c))$（$C$ は 5 個の数） | 13 秒かかって「条件が複雑すぎます」。5³ = 125 組を調べるだけで済む |
| 32 | $x_{n+1}=x_n\oplus1$ | 誤り（$1-x_n$・$\operatorname{mod}$ で書く形は、サンプルにも同じ形がある） |
| 33 | $B=(\{0,1\},\land,\lor,\lnot,0,1)$ | 「波括弧は集合です」 |
| 34 | $x\land_Ly$・$K\models p\lor\lnot p$ | 画面が読めない |
| 35 | $\forall x\in[0,1]\ (\max(x,1-x)=1)$ | $\forall$ の中の等式が描けない |

**答えや読みが違う・真偽が伝わらない（5）**

| 番号 | 式 | 今 | 直す所 |
|---|---|---|---|
| 36 | $f(x,y)=x\land y$ の下の $\frac{\partial f}{\partial x}$ | **誤りにならず 0 の平面** | BA1 |
| 37 | $\bigoplus_{k=1}^3k$ | 行列の直和と読んで列ベクトル | BA1 |
| 38 | $x\star y=\max(0,x+y-1)$（演算の定義のつもり） | $xy=\max(\dots)$ の曲線 | BA2 |
| 39 | $\forall x\in D\,\exists y\in D\ (\gcd(x,y)=1\land\operatorname{lcm}(x,y)=12)$（$D$ は 12 の約数。偽） | 「図形なし」 | 文書 31 の LF2 |
| 40 | $\forall x,y\in D\ (\gcd(x,\operatorname{lcm}(x,y))=x)$（真） | 画面の全部を塗る | 文書 31 の LF2 |

このほか記法の読みだけを 43 個見た。画面が読めないもの: `\models`・`\llbracket`・`\land_K`・`\le_K`・`\Diamond`・`\multimap`・`\hline`・`array` 環境・3 成分の $(a,b,c)\mapsto(\dots)$・$\bigoplus_{S\subseteq\dots}$。
**読みがぶつかるもの**: $[\![\varphi]\!]_K$ は同値類、$\Box P$ はダランベール演算子、$x\star y$ は積、$\overline x$ は共役。

**見えたこと**

1. 束・関係・集合・曲面の部品はもうある。足りないのは、**値としての演算**と、**演算をまとめて名前を付ける口**
2. 定義のまま書けない理由は少ない: $\{0,1\}^n$ の所属、$\max\{\dots\}$、組を渡る和、$\oplus$ の値。この 4 つで 19〜32 の大半が動く
3. 36 が一番悪い（黙って違う答え）。BA1 の最初に直す

## 2. 全体の作り

### 2.1 芯: 代数は 1 種類の「もの」

$$K=(B,\ \land,\ \lor,\ \lnot,\ 0,\ 1;\ E)$$

$B$ が台、$E\subseteq B$ が指定値（「真とみなす値」。省くと $\{1\}$）。**2 値・約数・部分集合・$[0,1]$・3 値・4 値を、全部これで書く**。名前ごとの分かれ道は作らない。

| 書く行 | 何か |
|---|---|
| $B=(\{0,1\},\land,\lor,\lnot,0,1)$ | 2 値 |
| $D=(\{1,2,3,5,6,10,15,30\},\gcd,\operatorname{lcm},x\mapsto\frac{30}{x},1,30)$ | 約数の束 |
| $P=(\mathcal P(\{1,2,3\}),\cap,\cup,{}^c,\varnothing,\{1,2,3\})$ | 部分集合 |
| $L=([0,1],\min,\max,x\mapsto1-x,0,1)$ | ファジィ |
| $K=(\{0,\frac12,1\},\min,\max,x\mapsto1-x,0,1;\{1\})$ | 3 値 |
| $M=(\{0,u,1\},T,S,N,0,1)$ と、演算表の行 $T=\dots$ | 札を元にして、表で決めた演算 |

- 演算に書けるもの: 記号・組み込みの名前（$\gcd$・$\min$）、名前の無い関数 $x\mapsto1-x$・$(x,y)\mapsto\max(0,x+y-1)$、利用者の関数の名前、見出しつきの演算表
- **演算を別の行で定義してもよい**（教科書の書き方）: $x\land_Dy=\gcd(x,y)$・$\lnot_Dx=\frac{30}{x}$・$a\Rightarrow_Db=\max\{z\in D\mid a\land_Dz\le_Db\}$。組の行と同じものになる
- 元の種類: 数・文字の札（$u$・$a$）・部分集合・数の組 $(1,0)$。元は番号 $0,1,\dots$ で持ち、見せるときだけ札に戻す
- JSON やデータの取り込みは作らない（行だけで書けるので）

### 2.2 同じ式を別の代数で読む

| 書き方 | 意味 |
|---|---|
| $x\land_Ky$・$x\lor_Ky$・$\lnot_Kx$ | $K$ の演算 |
| $x\le_Ky$ | $x\land_Ky=x$（定義。どちらで書いても同じ） |
| $[\![x\lor\lnot x]\!]_K$ | 式の全部の演算を $K$ で読んだ値 |
| $K\models x\lor\lnot x$ | 全部の割り当てで、値が $E$ に入る |
| $K\models s=t$ | 全部の割り当てで $s=t$ |
| $\varphi,\psi\models_K\chi$ | $\varphi,\psi$ が $E$ に入る割り当てでは、いつも $\chi$ も入る |
| ⚙「読む代数」 | 添字の無い $\land,\lor,\lnot$ を、選んだ代数で読む（書き方は変えない） |

$K\models\varphi$ は、定義の形 $\forall x\in B\ ([\![\varphi]\!]_K\in E)$ と**同じ計算**を通す（別の近道を作ると、答えが割れる）。

### 2.3 計算の道

- **台が有限**: 演算を番号の表にする。$x\land_Ky$ は表引き。法則・妥当・帰結は全部の割り当てを調べて「確かめた（$n$ 組の全部）」か、最初の反例
- **台が区間や式**: 文書 29 と同じ考えで、$\land_L$ を**ふつうの関数の定義に具体化**する（$x\land_Ly$ → $\min(x,y)$）。曲面・GPU・微分・スライダーは今の道のまま動く。法則は judge に渡す
- 具体化は演算の「形」だけで分ける。スライダーの値を変えても定義が増えず、GLSL も変わらない
- 答えの言い方は 3 つだけ: 「確かめた（全部の $n$ 組）」・「成り立つ／成り立たない（反例）」（judge）・「調べた $n$ 組では成り立つ（全部ではない）」。**格子で見ただけのものに「真」と書かない**

### 2.4 値としての $\land,\lor,\oplus,\lnot$

- 添字も代数の指定も無いときは、**0 と 1 だけの演算**。ほかの数が来たら値なしにして、「$[0,1]$ で読むなら代数を選んでください」と案内する（決めごと D1）
- 命題・条件・集合と読める所は今のまま。分け方は**左右の種類だけ**で決める: 両側が文（$x>0$・$P(x)$・$a\in S$）なら「かつ」、両側が集合なら今の読み、値（文字・数・$f(1,0)$）なら値の演算
- だから $x\land y=x$ は $(x\land y)=x$、$x>0\land y=x$ は「$x>0$ かつ $y=x$」。未定義の文字だけの行 $p\lor\lnot p$ は、今の命題論理の行のまま
- 強さの順は、今の論理式の行と同じ（`bool_notation.rs`）。新しい順は決めない
- 実数への拡張は $\sum_bf(b)\prod\dots$ の定義で作る。式の $\land$ を積に置き換えるだけだと $x\land x$ が $x^2$ になって違う関数になるので、**置き換えでは作らない**

### 2.5 短い名前と本来の定義（全ステップの完了の条件）

短い名前の行と、定義を書いた行が、**同じ答え・同じ絵**になること。1 組を「対」と呼び、`core/tests/data/boolean.tsv` に置く。

| 題材 | 短い | 本来の定義 | ステップ |
|---|---|---|---|
| ブール微分 | $\frac{\partial f}{\partial x}$・$D_xf$ | $f(0,y)\oplus f(1,y)$・$f(x,y)\oplus f(x\oplus1,y)$ | BA1 |
| 束の順序 | $x\le_Ky$ | $x\land_Ky=x$・$x\lor_Ky=y$ | BA2 |
| 妥当 | $K\models\varphi$ | $\forall x\in B\ ([\![\varphi]\!]_K\in E)$ | BA2 |
| 影響度 | $\operatorname{Inf}_x(f)$ | $2^{-n}\#\{x\in\{0,1\}^n\mid f(x)\ne f(x\oplus e_i)\}$ | BA3 |
| 代数標準形 | $\operatorname{anf}(f)$ | $\bigoplus_{S}a_S\prod_{i\in S}x_i$、$a_S=\bigoplus_{b\subseteq S}f(b)$ | BA3 |
| 多数決 | $\operatorname{maj}(x,y,z)$ | $(x\land y)\lor(y\land z)\lor(z\land x)$・$x+y+z\ge2$ | BA3 |
| Walsh 係数 | $\operatorname{walsh}(f)$ | $2^{-n}\sum_{x\in\{0,1\}^n}(-1)^{f(x)+S\cdot x}$ | BA4 |
| 確率への拡張 | $\operatorname{mle}(f)$ | $\sum_{b\in\{0,1\}^n}f(b)\prod_ix_i^{b_i}(1-x_i)^{1-b_i}$ | BA4 |
| 含意 | $a\Rightarrow_Kb$ | $\max\{z\in B\mid a\land_Kz\le_Kb\}$ | BA5 |
| 補元 | $\lnot_Kx$ | $x\land_Ky=0$ かつ $x\lor_Ky=1$ の $y$ | BA5 |
| 環の和 | $A\oplus B$・$A\triangle B$ | $(A\cap B^c)\cup(A^c\cap B)$ | BA6 |
| t ノルム | $\operatorname{luk}(x,y)$ | $\max(0,x+y-1)$ | BA7 |
| 双対 | $S=T^*$ | $1-T(1-x,1-y)$ | BA7 |
| 様相 | $\Diamond P$・$\Box P$ | 1 章の 6 番の 2 つの集合 | BA10 |

短い名前は、計算を別に持たず、**定義の行と同じ具体化に置き換える**のを第一にする。速さのために別に計算するもの（Walsh の速い変換など）は、対のテストが見張る。

### 2.6 新しいファイル

| ファイル | 中身 | ステップ |
|---|---|---|
| `core/src/value_logic.rs` | $\land,\lor,\oplus,\lnot$ を値の演算へ読む（論理の記号が無い行は、文字を見ただけで返す） | BA1 |
| `core/src/algebra.rs`・`algebra/{read,table,eval,laws}.rs` | 代数の行を読む・番号の表・式の値・法則 | BA2 |
| `core/fieldnum/src/{finite_algebra,cube,walsh,poset,congruence,tnorm,transition,waveform,bdd,kripke,edge_bits}.rs` | 計算の芯（式を知らない純粋な関数） | 各ステップ |
| `core/src/views/{algebra,cube,walsh,order,set_algebra,fuzzy,transitions,waveform,modal,edge_bits}.rs` | 行を見つけて絵にする | 各ステップ |
| `core/tests/bool_<機能>.rs`・`core/tests/data/boolean.tsv` | テストと、対の表 | 全部 |
| `web/src/lib/views/<機能>Settings.svelte`・`web/src/lib/samples/views/<機能>.ts` | ⚙ とサンプル | 各ステップ |

データの形（下書き）:

```rust
pub struct Algebra { pub name: String, pub carrier: Carrier, pub ops: Ops, pub designated: Designated }
pub enum Carrier { Finite(Vec<Elem>), Interval(f64, f64), Rule(SetE) }   // Elem: 数・札・部分集合・組
pub enum Op { Table(Vec<u32>), Rule(Lambda) }                             // 有限の台では、式も Table にそろえる
pub struct Ops { pub meet: Op, pub join: Op, pub not: Option<Op>, pub imp: Option<Op>, pub zero: Elem, pub one: Elem }
pub enum Verdict { Checked(u64), Counter(Vec<Elem>), Judge(judge::Answer) }
```

つなぐ所: `equation.rs` の `compile_row` の頭（`value_logic`）、`generic.rs` の種類の表（代数を引数に渡せるように 1 行）、`views/mod.rs` の表、`latex.ts` の添字つきの記号と `\models`・`\llbracket`。

### 2.7 グラフに描くもの

| 題材 | 2D | 3D |
|---|---|---|
| $f:\{0,1\}^2\to\{0,1\}$ | 正方形の 4 頂点の色 | 高さ $f$ の 4 点と、床の正方形 |
| $f:\{0,1\}^3\to\{0,1\}$ | 六角形に写した立方体 | 立方体の頂点の色（座標は本当の $(x,y,z)$） |
| $n=4$ | 大小 2 つの立方体（影） | 同じ |
| $n\ge5$ | 1 の個数で段に並べた図と、$2^{n/2}$ 角の色の表 | 同じ |
| ブール微分 | 値の変わる辺を光らせる。高階は面・立体 | 同じ |
| スペクトル | 棒（符号で 2 色。次数でまとめる） | 同じ |
| $[0,1]^2$ の演算 | 色と等高線 | 曲面と、角の 4 点（真理値表） |
| 有限の代数 | ハッセ図・色つきの演算表（⚙ で選ぶ） | ハッセ図 |
| 状態の動き | 矢印の図、$(x,v)$ の平面、時間を縦にした色の表 | 立方体の頂点の間の矢印 |
| 波形・決定図 | 段の線、上から下へ分かれる図 | 同じ |

色は役目だけを `Scene` に渡す。**色だけで区別しない**（1 は塗り、0 は輪郭だけ）。押した頂点・辺・マスの値を札で出す。

**変えないもの**: 真理値表・カルノー図・回路図・標準形・⚙「ブール代数として読む」の行の読みと答え（文書 9）。論理回路の表の置き場所と見た目も同じ。

### 2.8 共有のファイルの足し方

クラウドの作業者が同時に進めるので、共有の表は **BA0 が先に全部の行を足す**（文書 25 の FV0a と同じ）。

| ファイル | BA0 がすること | 後の作業者 |
|---|---|---|
| `core/src/views/mod.rs` | `pub mod` と、`VIEWS`・`SHAPES`・`CLAIMS`・`CALLS` の行。中身は `No` を返す空の関数 | 触らない |
| `core/fieldnum/src/lib.rs` | `pub mod` の行 | 触らない |
| `features.ts`・`panels.ts`・`viewNames.ts` | 機能の名前・部品・命令の名前とキーの行。`READY_FEATURES` には入れない | 自分のキーの中身と `READY_FEATURES` の 1 行だけ |
| `samples/views/index.ts` | import と `ALL` の行（空の `SAMPLES`） | 触らない（欄の数のテストは、機能のサンプルを引いて数えるので直さなくてよい） |
| `latex.ts` | 触らない | BA1・BA2 だけ。組 1・組 2 は、足りない読みを記録に書いて BA2 の担当か区切りへ |
| README・この文書の 0 章 | 見出しと、空の記録の節 | 自分の節だけ |

## 3. 決めてもらうこと

**全部、おすすめで進めてよい（待たない）**。利用者の答えが違ったら、書いてある所だけを直せばよいように作る。

| 番号 | 決めること | おすすめ | 理由 |
|---|---|---|---|
| D1 | 代数を選んでいない $0.3\land0.8$ | 値なし＋案内 | 黙って $\min$ にすると、積・$\max(0,x+y-1)$ の読みと区別できない。代数を 1 行書けば読める |
| D2 | $x\land y=x$ の読み | $(x\land y)=x$ | 束の順序の定義そのもの。両側が文のときだけ「かつ」 |
| D3 | $\frac{\partial f}{\partial x}$ を差分と読む条件 | $f$ がブール関数のときだけ（右辺が $\land,\lor,\oplus,\lnot$ だけ、または $f\colon\{0,1\}^n\to\{0,1\}$ の行がある） | $f(x,y)=xy$ の微分は今のまま $y$。どちらで読んだかを種類の文に書く |
| D4 | 含意が決まっていない代数の $a\Rightarrow_Kb$ | $\lnot a\lor b$ と $\max\{z\mid a\land z\le b\}$ が全部の組で同じならその値。違えば、2 つの定義の行を足すボタン | ブール代数では必ず同じ。3 値では $(\frac12,0)$・$(\frac12,\frac12)$ で違い、どちらも正しい流儀がある |
| D5 | ふつうの行の $\overline x$ | 共役のまま。$\land,\lor,\oplus,\lnot$ と同じ式の中、または代数を選んだ行でだけ否定 | 複素数の行を壊さない |
| D6 | $\bigoplus_k$ | 中身が値なら XOR の和、行列なら今までどおり直和 | 数の「直和」は、今も使い道の無い列ベクトル |
| D7 | $[\![\varphi]\!]_K$・$\Box P$・$x\star y$ | $K$ が代数の行なら値、$P$ が集合・命題なら様相、$\star$ の定義の行があればその演算。無ければ今までどおり | 定義のある名前だけで切り替わるので、前の行は変わらない |
| D8 | ⚙「ブール代数として読む」の行のグラフ | 空のまま。「立方体で描く」ボタンで、ふつうの行を足す | 回路は表でよい、という利用者の決定 |
| D9 | 変数の数 | 上限を付けない。全部調べ終わらないときは「途中まで」と知らせる。文書 9 の表の 8 変数はそのまま | 設定に上限を付けない決まり |
| D10 | 時期 | BA0〜BA5 を 2027-01-03 までに。BA6〜BA8 は進み具合しだい、BA9〜BA12 はその後 | 土台・微分・拡張・束で、要望の芯は満たせる。文書 31 の LF2〜LF6 が先 |

利用者の答えがあると助かるのは D8 と D10 だけ。

## 4. ステップの一覧

| ステップ | 担当 | 内容 | 前提 | 並べられるか |
|---|---|---|---|---|
| BA0 | C | 目標の対の表・空のファイル・共有の表の行 | なし | 1 人で先に |
| BA1 | A | 値としての演算・ブール微分・足りない書き方 | BA0 | 1 人で |
| BA2 | A | 代数の行・添字の演算・妥当と帰結・法則の検査 | BA1、文書 31 の LF2 の公開 | 1 人で |
| BA3 | B | 立方体・高階の差分・影響度・点を選んだ展開 | BA1 | **組 1** |
| BA4 | B | スペクトル・雑音・多重線形の拡張 | BA1 | **組 1** |
| BA5 | B | ハッセ図・演算表・補元・含意・演算から作れる関数 | BA2 | **組 1** |
| BA6 | A | 集合の代数・ブール環・イデアル・商・準同型・表現 | BA2 | **組 1** |
| BA7 | B | 多値・t ノルム・随伴・α 切断・合成・確率の区間 | BA2 | **組 1** |
| BA8 | B | 状態の図・更新の順番・可逆・セルの規則 | BA1 | **組 1** |
| BA9 | B | 波形・決定図 | BA1 | **組 2** |
| BA10 | B | 様相・開集合の代数・平面の部分空間 | BA2（絵は BA5） | **組 2** |
| BA11 | C | 格子の辺のビット・情報の量 | BA3 | **組 2** |
| BA12 | C | 全部の対・キーボードの棚卸し・サンプル・README | 全部 | 最後に 1 人で |

BA3・BA4・BA8 は BA2 を待たずに始められる。組 1 の 6 本は触るファイルが重ならない。

## 5. ステップごとの指示書

全ステップに共通（くり返して書かない）:

- `docs/cloud-notes.md` の「共通の決まり」に従う
- **完了の条件**: ①下の「対」が両方とも同じ答え・同じ絵 ②期待の値が全部合う ③自分の例 15 以上 ④`row_digest` で前の行が変わらない ⑤キーで入る式が本当に動く ⑥幅 390 ではみ出さない・⚙ を押しても位置がずれない ⑦絵を自分の目で見た
- **定義のほうが読めなかったら、短い名前だけで済みにしない**。読めるように直すのがそのステップの仕事。直せないときは「足りない口」に書き、0 章の状態を「一部」にする
- 下の数は、手元で確かめた（ほとんどは Python で全部の割り当てを数えた。BA10 の開集合と直線・BA11 の辺の性質は手計算）

### BA0 目標の対の表と、空のファイル

**担当 C**（決まった形を写す仕事）。

- `core/tests/data/boolean.tsv`: 1 行 = 番号・ステップ・短い行・定義の行（行は `;;` でつなぐ）・答え・理由。2.5 の表と、下の各ステップの対と期待の値で **60 組以上**。偽になる文・値なしになる式も 1/4 以上入れる
- 流し方は文書 31 の LF0 と同じ（web の変換 → 計算エンジン）。最初は通らないので、**今の通った数を下回らない**形で見張る
- 絵の比べ方: `Scene` の線・点・色の役目を文の並びにして比べる（題の文は除く）。`core/tests/common/view.rs` の `Sheet`
- 2.8 の表の行と、空のファイル
- 壊してはいけないもの: 全部のサンプルの `row_digest`（空の関数は `No` を返すだけ）

### BA1 値としての演算と、足りない書き方

**担当 A**（全部の行が通る所の読みを変えるため）。前半と後半でコミットを分ける。

**前半: 足りない書き方**（$\oplus$ と関係なく要るもの）

- $\{0,1\}^n$ を条件・$\forall$・$\sum$・$\#$ の範囲に: $(x,y,z)\in\{0,1\}^3$、$\sum_{(a,b)\in\{0,1\}^2}$、$v\in\{0,1\}^n$ と $v_i$
- $\max\{\dots\}$・$\min\{\dots\}$（最大の元があるときだけ値。無ければ「最大の元はありません」。$\sup$ と混ぜない）
- 3 成分以上の $(a,b,c)\mapsto(\dots)$

**後半: 値の演算**

- 組み込みの内側の関数 `band`・`bor`・`bxor`・`bnot`・`bimp`（0・1 以外は値なし。CPU・GLSL・厳密値の 3 つ）に、`value_logic.rs` が書き直す。`Expr` の種類は増やさない
- $f(x,y)=(x\land\lnot y)\lor\dots$ の定義、$f(1,0)$、$x\oplus y=1$（ふつうの行では $\{0,1\}^2$ の点。種類の文に「0・1 の値で」）、漸化式の中
- ブール関数の $\frac{\partial f}{\partial x}$・$D_xf$・$D_xD_yf$・$\frac{\partial^2f}{\partial x\partial y}$ を $f|_{x=0}\oplus f|_{x=1}$ に（D3）。⚙ の行の $F(0,B,C)$ と $D_AD_B$ も同じ意味に
- $\bigoplus_{k=1}^n$・$\bigoplus_{S\subseteq A}$（D6）

**対と期待の値**（$f(x,y,z)=(x\land\lnot y)\lor z$。**以下のステップでも同じ $f$**）

| 短い | 定義 | 答え |
|---|---|---|
| $\frac{\partial f}{\partial x}$ | $f(0,y,z)\oplus f(1,y,z)$、$f(x,y,z)\oplus f(x\oplus1,y,z)$ | $\lnot y\land\lnot z$（1 になるのは $y=z=0$ だけ） |
| $\frac{\partial f}{\partial z}$ | 同じ形 | $\lnot x\lor y$ |
| $D_xD_yf$ | $f(0,0,z)\oplus f(0,1,z)\oplus f(1,0,z)\oplus f(1,1,z)$ | $\lnot z$ |
| $x\oplus y$ | $(x\land\lnot y)\lor(\lnot x\land y)$、$\operatorname{mod}(x+y,2)$ | 0, 1, 1, 0 |
| $\{x\mid x\lor y=b\}$（$x\in\{0,1\}$） | $\{x\in\{0,1\}\mid\max(x,y)=b\}$ | $(y,b)=(0,1)$: $\{1\}$、$(1,0)$: $\varnothing$、$(1,1)$: $\{0,1\}$ |

- $f$ の値は $(x,y,z)=000,001,\dots,111$ の順に 0, 1, 0, 1, 1, 1, 0, 1
- $0.3\land0.8$ は値なしと案内。$f(x,y)=xy$ の $\frac{\partial f}{\partial x}$ は今のまま $y$
- 絵: BA3 が入るまでは点だけでよい
- キー: 論理の頁の $\land,\lor,\lnot,\oplus$ が値としても入る説明に。長押しに $\bigoplus$・$\{0,1\}^n$・$\frac{\partial f}{\partial x}$
- サンプル 2 個（真理値から作る関数・3 通りに書いた微分が重なる）
- 壊してはいけないもの: 条件の $\land,\lor$ で書いた領域、集合の $\cap,\cup$、行列の $\oplus,\otimes$、命題論理の行、$p\Rightarrow q$ の領域

### BA2 代数の行・指定値・妥当

**担当 A**（ほかの 5 ステップの土台で、種類の読み分けが難しい）。

- 2.1・2.2 の全部。見出しつきの演算表（`array` の `c|cc` と `\hline`、見出しのある `pmatrix`）。$\star,\otimes,\sqcap,\sqcup$ などの記号も、$x\star y=\dots$ の行があれば演算の名前になる
- 文書 31 の LF6（構造）と**読み手と型を共有する**。LF6 が先に済んでいればその上に、まだなら BA2 が作って LF6 が使う。群と束で別の読み手を作らない
- 法則の検査: 交換・結合・吸収・べき等・分配・単位元・補元・二重否定・ド・モルガン。代数の行の下の欄に ○・×と最初の反例。**法則は表の 1 行ずつ**にし、利用者が書いた $K\models s=t$ と同じ計算を通す
- 閉じているか（表・式の値が台に入るか）を最初に調べる。入らなければ、その組を言って止める
- 表になる代数の絵: 色つきの演算表（BA5 がハッセ図を足す口を空けておく）

**対と期待の値**

| 短い | 定義 | 答え |
|---|---|---|
| $K\models x\lor\lnot x$（$K$ は 3 値、$E=\{1\}$） | $\forall x\in\{0,\frac12,1\}\ (\max(x,1-x)\in\{1\})$ | 偽。反例 $x=\frac12$ |
| 同じ式、$E=\{\frac12,1\}$ | $\max(x,1-x)\in\{\frac12,1\}$ | 真（3 個の全部） |
| $x\land\lnot x\models_Ky$、$E=\{1\}$ | $\forall x,y\ (\min(x,1-x)\in E\Rightarrow y\in E)$ | 真（前提が満たされない） |
| 同じ、$E=\{\frac12,1\}$ | 同じ形 | 偽。反例 $x=\frac12,y=0$ |
| $D\models x\lor\lnot x=1$（30 の約数） | $\forall x\in D\ (\operatorname{lcm}(x,\frac{30}{x})=30)$ | 真（8 個の全部） |
| 36 の約数で $\lnot x=\frac{36}{x}$ | $\operatorname{lcm}(x,\frac{36}{x})=36$ | 偽。反例 $2$（ほかに 3, 6, 12, 18） |
| $L\models x\lor\lnot x=1$（$[0,1]$） | $\forall x\in[0,1]\ (\max(x,1-x)=1)$ | 偽（judge。反例の 1 つは $\frac12$） |
| $L\models x\land(y\lor z)=(x\land y)\lor(x\land z)$ | $\min$・$\max$ で書いた等式 | 真（judge） |

- 4 値: 台 $\{0,1\}^2$（賛成の証拠, 反対の証拠）、$(a,b)\land(c,d)=(\min(a,c),\max(b,d))$、$\lnot(a,b)=(b,a)$、$E=\{(1,0),(1,1)\}$。$x\lor\lnot x$ が $E$ に入らないのは $(0,0)$ だけ
- キー: 頁「分野」に「代数」のまとまり（組の行・$\models$・$[\![\ ]\!]$・添字の演算・演算表）
- サンプル 3 個（同じ式を 3 つの代数で・約数の束・自分で決める 3 値の表）
- 壊してはいけないもの: 点の行 $(1,2)$、行列、文書 27 の同値類、文書 29 の具体化、積の $\star$

### BA3 立方体とブール微分

**担当 B**。`views/cube.rs`・`fieldnum/cube.rs`・`tests/bool_cube.rs`・`CubeSettings.svelte`・`samples/views/cube.ts`。

- ブール関数の定義の行・$\operatorname{cube}(f)$ を立方体に。頂点を押すと値、辺を押すと両端の値と微分
- 微分の行は、その向きの辺を光らせる。$D_xD_yf$ は面（4 頂点の XOR が 1 の面を塗る）、3 階は立体
- 影響度: 向きごとに光る辺の割合。感度（1 つの頂点から値が変わる向きの数）を頂点の大きさで
- **点を選んだ展開**: 頂点 $a$ を選ぶと $f(a\oplus h)=f(a)\oplus\bigoplus_{S\ne\varnothing}D_Sf(a)\prod_{i\in S}h_i$ を書き、$h$ を 1 歩ずつ足す ▶
- 向き $v$ の差分 $D_vf(x)=f(x)\oplus f(x\oplus v)$（同時に反転）
- 逆: $\frac{\partial f}{\partial x}=g$ の $f$ は、$g$ が $x$ によらないときだけあり、全部の解は $x\land g(y,z)\oplus h(y,z)$

**期待の値**

| もの | 答え |
|---|---|
| $\operatorname{Inf}_x,\operatorname{Inf}_y,\operatorname{Inf}_z$（$f$） | $\frac14,\frac14,\frac34$（合計 $\frac54$） |
| 多数決 | 各 $\frac12$（12 本の辺のうち 6 本が光る） |
| $x\oplus y\oplus z$ | 各 $1$ |
| $\operatorname{anf}(f)$ | $x\oplus z\oplus xy\oplus xz\oplus xyz$ |
| $\operatorname{anf}$（多数決） | $xy\oplus yz\oplus zx$ |
| $x\lor y$ を $(1,0)$ で展開 | $1\oplus h_1\oplus h_1h_2$ |
| $\frac{\partial f}{\partial x}=\lnot y\land\lnot z$ の解の数 | $2^4=16$（$f$ もその 1 つ） |
| 積の微分 | $D(fg)=f\,Dg\oplus g\,Df\oplus Df\,Dg$（2 変数の $16\times16$ 組の全部で成り立つ） |

- 対: $\operatorname{Inf}$・$\operatorname{anf}$・$\operatorname{maj}$ は 2.5 の表。$e_i$ は基本ベクトル（$x\oplus e_1$ が読めること）
- キー: $\operatorname{cube}$・$\operatorname{Inf}$・$\operatorname{anf}$・$D_v$。サンプル 4 個（光る辺・面の 2 階・展開の ▶・4 変数の影）

### BA4 スペクトルと実数への拡張

**担当 B**。`views/walsh.rs`・`fieldnum/walsh.rs`・`tests/bool_walsh.rs` ほか。

- $\operatorname{walsh}(f)$: 棒の図。横は $S$（次数でまとめる）、符号で 2 色。押すと $(-1)^{S\cdot x}$ の市松を立方体に重ねる
- ▶ で係数を大きい順に足し、$(-1)^f$ に近づく様子（二乗和が 1 に近づく）
- 雑音安定性 $\operatorname{Stab}_\rho(f)=\sum_S\rho^{|S|}\hat f(S)^2$ を $\rho$ の曲線に。定義の側は $\mathbb E[(-1)^{f(x)}(-1)^{f(y)}]$（$y$ は $x$ の各成分を確率 $\frac{1-\rho}2$ で反転）を全部の組の和で
- $\operatorname{mle}(f)$: 多重線形の拡張。2 変数は曲面と角の 4 点、3 変数はスライダーの切り口。拡張の偏微分は $f|_{x=1}-f|_{x=0}$ の期待値で、**差分の XOR とは違う**（$+1$ と $-1$ が打ち消す）ことを、並べて見せる

**期待の値**

| もの | 答え |
|---|---|
| $f$ の係数（$\varnothing,x,y,z,xy,xz,yz,xyz$） | $-\frac14,\frac14,-\frac14,\frac34,\frac14,\frac14,-\frac14,\frac14$（二乗和 1） |
| 影響度との関係 $\operatorname{Inf}_i=\sum_{S\ni i}\hat f(S)^2$ | $\frac14,\frac14,\frac34$（BA3 と同じ） |
| 多数決の係数 | 1 次が各 $\frac12$、3 次が $-\frac12$ |
| $\operatorname{Stab}_{1/2}$ | $f$: $\frac{59}{128}$、多数決: $\frac{13}{32}$、$x\oplus y\oplus z$: $\frac18$ |
| $\operatorname{mle}(x\lor y)$・$\operatorname{mle}(x\oplus y)$ | $x+y-xy$（中心 $\frac34$）・$x+y-2xy$ |
| $\operatorname{mle}(f)$ | $x(1-y)+z-x(1-y)z$（中心 $\frac58$） |
| $\operatorname{mle}(x\land x)$ | $x$（$x^2$ ではない） |

- 確率の読み: 独立な入力なら $P(f=1)$。$x$ と $x$ のように同じ入力が 2 回出る式でも正しい、を試験に入れる
- 前からある周波数のスペクトル（`signal.rs` の `spectrum`）は変えない
- キー: $\operatorname{walsh}$・$\operatorname{mle}$・$\operatorname{Stab}_\rho$。サンプル 3 個

### BA5 束・補元・含意

**担当 B**。`views/order.rs`・`fieldnum/poset.rs`・`tests/bool_order.rs` ほか。

- 代数の行の絵にハッセ図（`diagram.rs` の `hasse`・`covers` を使う。新しい並べ方は作らない）。2 つの元を押すと $\land$・$\lor$ への道、原子・補元の組・$\{z\mid a\land z\le b\}$ の色
- 半順序だけからも作れる: $x\land y$ = 最大の下界、$x\lor y$ = 最小の上界。無い組があれば「束ではない」と、その組
- 分配・モジュラーの検査（反例の 3 つ組を図の上に）
- 含意 $a\Rightarrow b$ と擬補元 $\lnot a=(a\Rightarrow0)$。$\max$ は**束の順序での**最大の元。$\lnot\lnot a$ への矢印
- 演算の組から作れる関数の全部（$\{\land,\lor\}$ から始めて増えなくなるまで。段ごとに ▶）

**期待の値**

| もの | 答え |
|---|---|
| 12 の約数 | 6 元、図の線 7 本。補元の無い元 2, 6 |
| 30 の約数 | 8 元、線 12 本。全部の法則が成り立つ。$6\Rightarrow10$ は 10（定義も $\lnot6\lor10$ も同じ） |
| 36 の約数 | 9 元、線 12 本。$6\Rightarrow2=4$（$\operatorname{lcm}(\frac{36}{6},2)=6$ とは違う）、$\lnot6=1$、$\lnot\lnot6=36$ |
| 中段に 3 元の束（上下と合わせて 5 元） | $a\land(b\lor c)=a$、$(a\land b)\lor(a\land c)=0$。分配の反例 6 組、モジュラーの反例 0 |
| 五角形の束 | 分配の反例 2 組、モジュラーの反例 1 組 |
| $0<a<1$ の鎖の含意 | $\lnot a=0$、$\lnot\lnot a=1$、$a\lor\lnot a=a$ |
| 2 変数で作れる関数の数 | $\{\land,\lor\}$: 4、$\{\Rightarrow\}$: 6、$\{\land,\oplus\}$: 8、$\{\oplus,\lnot\}$: 8、否定つきの $\land$ だけ: 16 |

- 対: $\Rightarrow_K$・$\lnot_K$・$\le_K$（2.5）。$\{z\in D\mid\gcd(6,z)\mid2\}$ の行そのものも図の上に光る
- キー: $\Rightarrow_K$・$\operatorname{hasse}(K)$・$\operatorname{atoms}(K)$・$\operatorname{gen}(\land,\lor)$。サンプル 4 個
- 壊してはいけないもの: 関係の行のハッセ図（文書 13）と、その ⚙

### BA6 集合の代数・ブール環・商・表現

**担当 A**（元が集合・類・関数と 3 通りになり、番号と札の行き来が崩れやすい）。`views/set_algebra.rs`・`fieldnum/congruence.rs`・`tests/bool_set_algebra.rs` ほか。

- 札を元にした部分集合 $\mathcal P(\{a,b,c\})$（今は「変数 a は使えません」）。有限のほか、有限集合と補集合が有限の集合だけの代数は、条件で書いて judge と `lines.rs` の道へ
- ブール環 $x+y=(x\land\lnot y)\lor(\lnot x\land y)$、$xy=x\land y$。環から戻す式 $x\lor y=x+y+xy$ も対に
- イデアル・フィルター・超フィルターを、**定義の条件**（下に閉じる・$\lor$ に閉じる／上に閉じる・$\land$ に閉じる・$0$ を含まない・$x$ か $\lnot x$ が入る）で全部見つけ、ハッセ図に塗る
- 商: イデアル $I$ で $x\sim y\iff x\oplus y\in I$。類ごとに色を付け、類を 1 点にまとめた図へ動く ▶
- 直積・準同型: 写像を矢印で描き、$h(x\land y)=h(x)\land h(y)$・$\lor$・$\lnot$・$0$・$1$ を 1 つずつ調べる
- 表現: $x\mapsto\{\text{原子 }a\mid a\le x\}$。元の代数と部分集合の代数を並べ、1 対 1 で演算が保たれることを確かめる
- $n$ 個の文字の自由な代数 = 真理値表の全部（$2^{2^n}$ 元）。$n\le2$ は図、$n\ge3$ は段ごとの帯で

**期待の値**

| もの | 答え |
|---|---|
| $\mathcal P(\{a,b,c\})$ | 真のフィルター 7、超フィルター 3（各 4 元）、イデアル 8 |
| $I=\{\varnothing,\{b\}\}$ での商 | 4 類、各 2 元 |
| $h(S)=S\cap\{1,2\}$（$\mathcal P(\{1,2,3\})\to\mathcal P(\{1,2\})$） | 準同型。逆像は 4 つ、各 2 元 |
| $h(S)=S\cup\{3\}$ | 準同型でない。$h(\varnothing)=\{3\}\ne\varnothing$ |
| 30 の約数の表現 | $6\mapsto\{2,3\}$、$30\mapsto\{2,3,5\}$。$6\oplus10=15$ |
| 自由な代数の大きさ（$n=1,2,3$） | 4, 16, 256 |

- 言わないこと: 無限の場合の超フィルターの存在・表現定理の一般の証明。無限の集合で「最大の元が無い」は judge が答えられるときだけ言う。測度 0 の違いを無視する代数は、前からある $\lambda(A\triangle B)=0$ の文で書けるので、専用のものは作らない（サンプルだけ）
- キー: $\triangle$・$\operatorname{ideals}(K)$・$\operatorname{ultrafilters}(K)$・$K/I$。サンプル 4 個

### BA7 多値・ファジィ・確率の区間

**担当 B**。`views/fuzzy.rs`・`fieldnum/tnorm.rs`・`tests/bool_fuzzy.rs` ほか。

- $[0,1]^2$ の演算の曲面・色の図（角の 4 点に真理値表の値）。スライダーで 2 つの演算の間を動かす族も、ふつうの定義で書ける
- t ノルムの条件（交換・結合・単調・単位元 1）を 1 つずつ。区分的な多項式なら judge が正確に、そうでなければ「調べた $n$ 組では」
- 随伴 $T(a,b)\le c\iff b\le(a\Rightarrow c)$。含意は $\max\{z\in[0,1]\mid T(a,z)\le c\}$ から作る（最大の元が無い $T$ では $\sup$ と断る）
- $\alpha$ 切断 $\{x\mid\mu(x)\ge\alpha\}$ を、曲線と数直線の帯で。関係の合成 $\max_k\min(R_{ik},S_{kj})$ は、通る道を強調した表で
- 2 つの事象の確率の区間: $\max(0,p+q-1)\le P(A\cap B)\le\min(p,q)$。$(p,q)$ の平面に下と上の曲面、独立のときの $pq$ をその間に

**期待の値**

| もの | 答え |
|---|---|
| 中心 $(\frac12,\frac12)$ | $\min$: $\frac12$、積: $\frac14$、$\max(0,x+y-1)$: 0 |
| $\operatorname{luk}(0.6,0.6)$ | $0.2$ |
| $0.8\Rightarrow0.3$ | $\operatorname{luk}$: $0.5$、$\min$: $0.3$、積: $0.375$ |
| 5 個の数 $\{0,\frac14,\frac12,\frac34,1\}$ での随伴 | 正しい組み合わせは 125 組の全部。$\operatorname{luk}$ に $\min$ の含意を混ぜると反例 10 組（最初は $a=b=\frac14,c=0$） |
| $\operatorname{luk}$ と双対の和 | 補元は成り立つ。べき等・吸収・分配は成り立たない |
| 積と $x+y-xy$ | 補元・べき等・吸収・分配のどれも成り立たない |
| $\begin{pmatrix}0.4&0.9\\0.7&0.2\end{pmatrix}$ と $\begin{pmatrix}0.6&0.3\\0.5&0.8\end{pmatrix}$ の合成 | $\begin{pmatrix}0.5&0.8\\0.6&0.3\end{pmatrix}$ |
| $p=0.8,q=0.5$ | 交は $[0.3,0.5]$、和は $[0.8,1]$、独立なら $0.4$ |

- 1 章の 31 番は 1 秒以内に「確かめた（125 組）」になること
- **ファジィの値と確率を混ぜない**: $A$ と $A$ の交の確率は $p$ で、$p^2$ ではない。説明に 1 行入れる
- キー: $\operatorname{luk}$・$T^*$・$\Rightarrow_T$・$R\circ_{\max,\min}S$。サンプル 4 個

### BA8 状態の動き

**担当 B**。`views/transitions.rs`・`fieldnum/transition.rs`・`tests/bool_transitions.rs` ほか。

- $G\colon\{0,1\}^n\to\{0,1\}^n$ の図: 全部の状態と矢印。固定点・周期・そこへ流れ込む木を色分け。$n=2$ は平面、$n=3$ は立方体の上
- 書き方: $G(x,y)=(x\oplus y,x)$、$x_{t+1}=\dots,\ y_{t+1}=\dots$ の連立、$(x,y)\mapsto\dots$。どれも同じ図
- 更新の順番: ⚙ で「同時・$x$ から・$y$ から・1 つずつ（どれでも）」。1 つずつは矢印が枝分かれする
- 入力 $u_t$ のある式、可逆か（1 対 1 か。違えば同じ先へ行く 2 つの状態）
- セルの規則は、前からある格子の漸化式（`grid.rs`）の中で $\oplus$・$\lor$ が使えるようにするだけ。新しい格子は作らない
- 記憶素子の式（$Q'=T\oplus Q$、$Q'=J\lnot Q\lor\lnot KQ$）を同じ図で。文書 9 の順序回路の表はそのまま

**期待の値**

| もの | 答え |
|---|---|
| $(x,y)\mapsto(x\oplus y,x)$ | $00$ は固定点、$10\to11\to01\to10$ の 3 周期。可逆 |
| $(x,y)\mapsto(x\land y,x\lor y)$ | 固定点 $00,01,11$、$10\to01$。可逆でない。1 つずつなら $10$ から $00$ か $11$ |
| $x_{t+1}=x_t\oplus u_t$、$u=1,1,0$ のくり返し、$x_0=0$ | $0,1,0,0,1,0,0$（3 周期） |
| 同じ式、$u=1,0,0$ のくり返し | $0,1,1,1,0,0,0,1$（6 周期） |
| $a=1$ のとき $b$ と $c$ を入れ替える | $101$ と $110$ を交換。2 回で元に戻る |
| $a_{n+1}(i)=a_n(i-1)\oplus a_n(i)$、1 点から | 1 の数 1, 2, 2, 4, 2, 4, 4, 8 |
| $a_{n+1}(i)=a_n(i-1)\oplus(a_n(i)\lor a_n(i+1))$ | 1, 3, 3, 6, 4, 9, 5, 12 |
| $T=1,1,0,1$、$Q_0=0$ | $0,1,0,0,1$ |

- 対: $a\oplus b$ と $\operatorname{mod}(a+b,2)$ で同じ時空の図。$\operatorname{orbit}(G,\dots)$ と連立の漸化式で同じ道
- 確率で動く規則は、文書 30 の DF11（確率の推移）へ渡す。実数の拡散・減衰の漸化式は今の道で書けるので、サンプルだけ
- キー: $\operatorname{transitions}(G)$・連立の形。サンプル 4 個

### BA9 波形と決定図

**担当 B**。`views/waveform.rs`・`fieldnum/{waveform,bdd}.rs`・`tests/bool_waveform.rs` ほか。

- 0・1 の関数 $x(t)$ の式 $x(t)\land y(t)$、遅れ $x(t-d)$ を、段の線で上下に並べる。値が一瞬変わる所に印
- 決定図 $\operatorname{bdd}(f;x,y,z)$: 変数の順を渡す。定義 $f=(\lnot x\land f|_{x=0})\lor(x\land f|_{x=1})$ を 1 段ずつ開き、同じ部分をまとめる ▶。割り当てを選ぶと道が光る

**期待の値**

| もの | 答え |
|---|---|
| $(x\land y)\lor(\lnot x\land z)$、$y=z=1$、$t=0$ で $x$ が $1\to0$、$\lnot x$ だけ 2 遅れる | $[0,2)$ で 0。$y\land z$ を足すと、ずっと 1 |
| $f$ の節の数（0・1 の箱は数えない） | 順 $(x,y,z)$・$(z,x,y)$: 3、$(x,z,y)$: 4 |
| 多数決・$x\oplus y\oplus z$ | どの順でも 4・5 |
| $x_1x_2\lor x_3x_4\lor x_5x_6$ | 順 $1,2,\dots,6$: 6、順 $1,3,5,2,4,6$: 14 |

- 回路の欄の遅れや図は変えない。波形はふつうの行だけ
- キー: $\operatorname{bdd}$。サンプル 3 個

### BA10 様相・開集合の代数・部分空間

**担当 B**。`views/modal.rs`・`fieldnum/kripke.rs`・`tests/bool_modal.rs` ほか。

- $\Diamond_RP$・$\Box_RP$: 関係 $R$ の矢印の図の上で、成り立つ点を塗る。押すと理由の矢印。$\Box P=(\Diamond P^c)^c$ を対に
- 直観主義の読み: 前順序のある点の集まりで、上に閉じた集合の代数を BA2 の代数として作る。$\lnot U$・$U\Rightarrow V$ は BA5 の含意と同じ計算
- 数直線の開集合: $\lnot U=\operatorname{int}(\mathbb R\setminus U)$、$\lnot\lnot U=\operatorname{int}(\overline U)$ を `topology.rs` の上で。書けないのは名前つきの区間 $U=(-1,0)$ が点と読まれる所なので、使う側の種類で決める
- 有限の位相の閉包・内部も同じ代数で
- 平面の部分空間: 選んだ有限個の直線と $\{0\}$・$\mathbb R^2$ の表。$\land$ は交わり、$\lor$ は張る空間、$\lnot$ は直交する空間

**期待の値**

| もの | 答え |
|---|---|
| $R=\{(0,1),(1,2),(2,0),(2,3)\}$、$P=\{2,3\}$ | $\Diamond P=\{1,2\}$、$\Box P=\{1,3\}$（3 は行き先が無いので入る） |
| $0\le1$、$0\le2$ の 3 点、$p$ は 1 だけ | 上に閉じた集合は 5 個。$\lnot p=\{2\}$、$\lnot\lnot p=\{1\}$、$p\lor\lnot p$ も $\lnot p\lor\lnot\lnot p$ も点 0 で成り立たない |
| $U=(-1,0)\cup(0,1)$ | $\lnot U=(-\infty,-1)\cup(1,\infty)$、$\lnot\lnot U=(-1,1)\ne U$ |
| 違う 3 本の直線 $a,b,c$ | $a\land(b\lor c)=a$、$(a\land b)\lor(a\land c)=\{0\}$ |

- キー: $\Diamond$・$\Box$（長押しにダランベール演算子の説明）。サンプル 3 個

### BA11 格子の辺のビットと情報の量

**担当 C**（計算は短く、形が決まっている）。`views/edge_bits.rs`・`fieldnum/edge_bits.rs`・`tests/bool_edge_bits.rs` ほか。

- 格子の頂点に $\varphi(i,j)\in\{0,1\}$、辺に $\varphi(p)\oplus\varphi(q)$、四角に 4 辺の XOR。辺のビットを直接書く行 $e(p,q)=\dots$ も。頂点・辺を押すと反転
- 情報の量: 写像の出力の割合から $-\sum p\log_2p$。入力は等しい割合。定義の和でも $\operatorname{entropy}(f)$ でも

**期待の値**: 頂点から作った辺の XOR は、どの閉じた道でも 0。頂点を全部反転しても辺は同じ。1 つの頂点に集まる辺を全部反転しても四角の値は変わらず、内側の辺を 1 本だけ反転すると両側の 2 つの四角が変わる。$\lnot x$ は 1 ビット、いつも 0 なら 0 ビット、$x\oplus y$ は 1 ビット、$x\land y$ は $0.8113$ ビット。

- 言わないこと: 熱やエネルギーの量（この計算だけでは決まらない）
- キー: $\operatorname{entropy}$。サンプル 2 個

### BA12 区切り

**担当 C**。

- 対の表が全部通る。通らないものは、理由を付けて issue の案にする
- キーボードの棚卸し: 2 章・5 章に書いた記法が全部キーか長押しにある（`keyboardCoverage.test.ts`）
- サンプルの欄「ブール代数」を「論理」の隣に。似たものは減らし、題は「見て分かること」で書く。前からある道で書けるもの（差の漸化式と重根・共振、辺に沿った拡散、3 つの手の勝ち負けの色の表、関係の長さごとの到達）を 4 個まで
- **本体を止めた試験**: 計算エンジンを触らずに、定義の行だけで新しい代数・演算・微分の題材を 20 個書いて動かす。動かなかったものを「読めない・種類の不足・計算の不足」に分けて数える
- README、`docs/plan-math-notation.md` の表、サンプルの一巡（幅 390 と 1280）

## 6. 危ない所

- **読みの変化**: $\land,\lor$ は条件・命題・集合・行列の行で使われている。BA1 は「今は誤りの行」と 36・37 番だけを変える。全部のサンプルの `row_digest` と、論理の記号を含む前のテストを先に流す
- **黙って違う答え**: 微分の種類（D3）・否定（D5）・含意（D4）は、選んだ読みを必ず種類の文に書く
- **偽の「真」**: 有限の全部・judge・標本の 3 つの言い方を混ぜない。標本だけの代数の法則に ○ を付けない（「？」と数）
- **数の誤差**: $\frac12$・$0.1$ の表は有理数で持つ。$0.6+0.6-1$ と $0.2$ を f64 の等号で比べない
- **束の順序の最大と、数の最大**: 約数では一致するが、集合や札では数の大小が無い。含意は必ず $\le_K$ で
- **大きさ**: $2^n$・$2^{2^n}$・$|B|^k$ はすぐ大きくなる。時間で区切って続きを足し、途中なら「途中まで」と書く
- **クラウドの同時の作業**: `latex.ts` を触れるのは BA1・BA2 だけ。組 1・組 2 で足りない読みが出たら、中で小さく直さずに記録して、まとめて直す

## 7. ほかの計画との関係

- **文書 9**（論理回路）: 表・標準形・カルノー図・回路図・順序回路はそのまま。計算（`bool_props.rs` の `anf`・`derivative` など）は使い回す。8 変数を超える所だけ `fieldnum` で
- **文書 13**（関係）・**文書 25**（絵の部品）・**文書 26**（集合）・**文書 29**（関数・集合を渡す定義）: 部品を使う側。種類の表に「代数」を 1 行足す
- **文書 30**: 確率で動く規則は DF11 へ
- **文書 31**（土台）: LF9 はこの文書へ移した。座標の無い文・$\forall$ の中の等式（1 章の 35・39・40）は LF2 の judge が答える。構造の読み手は LF6 と 1 つ。定義の棚（LF8）には、この文書の定義の行を載せる
- **やらないもの**: JSON の取り込み（行で書ける）、証明器、無限の場合の存在の定理、回路の表の作り替え、確率の量と熱の対応
