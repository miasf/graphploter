あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の実装の担当です。

# 仕事
文書 42（docs/plan-structures.md。集合・位相・代数の構造）の **ST8 環・体・加群**。$\mathbb Z/n\mathbb Z$ と有限体と多項式の商環で、零因子・単元・イデアル・剰余の計算を、教科書の書き方のまま。
触るのは core/src/textbook/residue_sets.rs（ST4。剰余の集合を代表元の集合にし、等号を法の合同に読みかえる口）と core/src/textbook/ の新しいファイル、体 $\mathbb F_p$ を今読んでいる所・README・キー・サンプル。
同時に動いているほかの担当: 本体が文書 42 の ST7（点の関係・はり合わせ・類の計算。core/src/textbook/class_sums.rs・core/src/views/quotient/）と全体の合わせ、st2 が文書 42 の ST3・ST2（写像の宣言・像と逆像・添字の付いた族。core/src/views/ と core/src/textbook/ の新しいファイル）、op6 が文書 43 の残り（自分で決めた演算の図と公理。core/src/operations.rs・core/src/structure/）、tp6 が文書 42 の ST6（有限の位相。$(X,T)$ の行と core/src/views/ の位相の図）。その受け持ちは変えない。latex.ts・core/src/views/mod.rs・core/src/exact/mod.rs・viewNames.ts は何人も触るので、自分の口をつなぐ数行だけ足し、前からある関数の並べ替え・整形をしない。

# 始め方
`git fetch origin && git checkout -b claude/rg8 origin/claude/rg8`（この指示のファイルだけを足した枝。最後に docs/fix-rg8.md を消してから終わる）
まず docs/cloud-notes.md を全部読み、「共通の決まり」に従ってください。次に 文書 42 の全部（とくに D3・D7）、core/src/textbook/residue_sets.rs の頭の説明と core/tests/residue_sets.rs、core/src/algebra/ の頭、$\mathbb F_p$ の係数の体の記録（docs/plan-roadmap.md の表から「有限体」を探す）、docs/ui-layout.md を読む。

# 進め方
1. 下の「下調べ」は、枝の始まりの版で試した結果。行の番号はずれることがあるので、名前で探す。答えの値は手計算で確かめ直してから使う。
2. 1 件ごとに、テストを先に書く。名前・数・向き・開閉を変えた例を入れ、真の例と同じ数だけ偽の例を入れる。文字列を 1 つずつ見分けて答えを返す直し方はしない。
3. 途中までの調べで「真」「偽」と言わない。
4. **スイッチを押した前後・スライダーを動かしている間に、ほかの物の位置が変わらない**こと（docs/ui-layout.md）。Chrome で前後の位置を測って比べる。
5. 図は、開いてすぐ何の図か分かり、つかんで・スライダーで・▶ で動かせるものに。文字や線の重なりが無いか、絵を撮って自分で見る。幅 390 の画面でも見る。
6. 1 件終わるごとにコミットし、2 件ごとに一度 push する。始めから落ちているテストは直さず、名前だけ報告に書く（サンプルを足したら `FRAMED_WRITE=1 npm test -- sampleMarks`、README の個数は `node --experimental-strip-types --no-warnings scripts/sample-counts.mjs --write`）。
7. core の組み立ては 1 つで 10 GB 使う。先に `cargo build --profile fasttest --lib` を終えてからテストを流す。2 つ同時に流さない。

# 下調べ（枝の始まりの版で流した結果）
| 行 | 今の答え |
|---|---|
| $R=\mathbb Z/12\mathbb Z$ の後の $\{a\in R\mid\exists b\in R\,(b\ne0\land ab=0)\}$・$\{4r\mid r\in R\}$・$R^\times$・$\lvert R\rvert$ | 枝の始まりの版で読めるようになった（residue_sets.rs）。まず流して確かめる |
| $I=(4)$ | 数 4 のパラメータ |
| $R/(4)$ | 「R（商の行の名前）は、この式の中ではまだ使えません」 |
| $\mathbb F_2[t]/(t^2+t+1)$ | 「係数の体 𝔽₂[t] は、ℝ・ℚ・ℂ か、素数 p の 𝔽ₚ にしてください」 |
| $K=\mathbb F_2[t]/(t^2+t+1)$・$a=[t]$ の後の $a^2=a+1$ | 「表示中の座標のどれかを使った式にしてください」 |
| $\{x\in\mathbb F_5\mid x^2=4\}$・$\{(x,y)\in\mathbb F_5^2\mid y^2=x^3+x+1\}$ | 「条件には、x < 1 のように…」 |
| $\forall a\in\mathbb F_5\,(a\ne0\Rightarrow a^4=1)$ | 真（正しい） |
| $\mathbb F_7^\times$ | 「 を、空間の元の式として読めません」 |
| $\mathbb Z[i]$・$(1+i)\mathbb Z[i]$ | 平面の格子の図（正しい。変えない） |
| $\mathbb Z/2\mathbb Z\times\mathbb Z/3\mathbb Z$ | 6 個の類の図（正しい。変えない） |

# 作るもの（この順に。1 件ごとにコミット）
1. $\mathbb F_p$（$p$ は素数。スライダーも）を、$\mathbb Z/p\mathbb Z$ と同じ道で集合の条件・個数・∀∃・$\mathbb F_p^\times$・$\mathbb F_p^2$ の点の集合に。$p$ が素数でなければ、そう言って断る。曲線 $y^2=x^3+ax+b$ の点の数を、定義の集合の個数と対で。割り算と逆元 $a^{-1}$・$\frac ab$ は、単元のときだけ計算し、単元でない組が出たらそう言う（$\mathbb Z/n\mathbb Z$ でも）
2. 環の性質: 零因子・べき零元・べき等元・単元の集合を定義の行のまま。整域・体かを、反例つきで。イデアル $(a)$・$(a,b)$・$I+J$・$IJ$・$I\cap J$・根基（数の括弧 $(4)$ と見分けるのは、相手が環のとき、$I\trianglelefteq R$・$I=(4)\ \text{in}\ R$ と書いたとき、$R/(4)$ の中だけ。迷う行は数のままにして書き方を案内する）。$R/I$ の類と演算表、イデアルの全部の束の図。素イデアル・極大イデアルの判定と、$R/I$ が整域・体であることとの対
3. $\mathbb F_p[t]/(f)$: 元の一覧（$p^{\deg f}$ 個を先に言う。多ければ個数だけ）、$a=[t]$ と置いた計算 $a^2=a+1$・$a^{-1}$・$a^{7}$ の標準形、$f$ が既約か（因数を出す）、体かどうか、単元の群の生成元と、累乗でめぐる円の図。既約でないときの零因子を反例に。$\mathbb Q[t]/(f)$・$\mathbb R[t]/(t^2+1)$（$\mathbb C$ と同じ計算）も、剰余の標準形だけは同じ部品で
4. 加群: $M=\mathbb Z/12\mathbb Z$ の $M[n]=\{m\in M\mid nm=0\}$、$nM$、短い書き方と定義の対。自由でない理由（ねじれ）。整数の行列の像で割った $\mathbb Z^2/A\mathbb Z^2$ の個数 $\lvert\det A\rvert$ と基本の領域の図（$\det A=0$ なら無限）
5. $\mathbb Q(\sqrt d)$: $a+b\sqrt d$ の積・逆元・共役・ノルム・トレースを厳密な値で。$d$ が平方数のときは断る。$V_K(f)$（体を変えると根の集合が変わる）を $\mathbb Q$・$\mathbb R$・$\mathbb C$・$\mathbb F_p$ で並べる図

# 気を付けること
- **指示書や計画の例の行だけを見分けて答えを返さない**。式・台・名前・数を変えた例を同じ数だけ試す
- 答えの照らし合わせは別の道で（手計算・定義どおりの行・数値）。左右のうち片方からもう片方を作って「真」と言わない
- 短い書き方を足したら、教科書の定義のまま書いた行でも同じ答えになる対のテストを置く。独自の名前を足すときも同じ
- 前に正しい答え・絵が出ていた行を変えない。サンプルの行と対の表のテストを流して見る。同じ字を前から使っている読みは、相手の種類・自分で決めた行があるかで見分ける
- 計算できないものは、何が足りないかを言って断る。ほかの意味で計算した値を黙って出さない
- 長押しの候補は 1 つのキーに 8 個まで。候補に置くのは入力の部品だけで、例の全文はサンプルに置く
- 値は 1 行 1 秒以内を目安に。間に合わない計算は、止めて「計算が大きすぎる」と言う
