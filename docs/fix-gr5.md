あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の実装の担当です。

# 仕事
文書 42（docs/plan-structures.md。集合・位相・代数の構造）の **ST5 部分群・剰余類・置換・軌道**。$\mathbb Z/n\mathbb Z$ と $S_n$ と、演算を行に書いた有限の群の中で、部分群・剰余類・正規・準同型・軌道を教科書の書き方のまま。
触るのは core/src/textbook/ の新しいファイルと permutations.rs、群の表と図を今作っている所（`群`・`部分群` を grep して探す）、README・キー・サンプル。
同時に動いているほかの担当: qt7 が文書 42 の ST7（同値関係と商。core/src/textbook/quotients.rs・classes.rs・class_sums.rs・core/src/views/quotient/）、st2 が文書 42 の ST3・ST2（写像の宣言・像と逆像・添字の付いた族）、op6 が文書 43 の残り（自分で決めた演算の図と公理。core/src/operations.rs・core/src/structure/）、tp6 が文書 42 の ST6（有限の位相）、rg8 が文書 42 の ST8（環・有限体・加群。core/src/textbook/residue_sets.rs と新しいファイル）。その受け持ちは変えない。latex.ts・core/src/textbook.rs・core/src/views/mod.rs・core/src/exact/mod.rs・viewNames.ts は何人も触るので、自分の口をつなぐ数行だけ足し、前からある関数の並べ替え・整形をしない。本体（取り込みと公開の担当）は実装をしない。

# 始め方
`git fetch origin && git checkout -b claude/gr5 origin/claude/gr5`（この指示のファイルだけを足した枝。最後に docs/fix-gr5.md を消してから終わる）
まず docs/cloud-notes.md を全部読み、「共通の決まり」に従ってください。次に 文書 42 の全部（とくに D2・D3・D7）、core/src/textbook/permutations.rs・residue_sets.rs の頭と、そのテスト（core/tests/residue_sets.rs）、docs/plan-operations.md（文書 43。自分で決めた演算の法則の判定）、群の前の記録（docs/plan-roadmap.md の表から「群」を探す）、docs/ui-layout.md を読む。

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
| $G=\mathbb Z/6\mathbb Z$ を台に $f(x)=2x$、$f:\mathbb Z/6\mathbb Z\to\mathbb Z/6\mathbb Z$ と書いた後の $\ker f$ | **$\{0\}$（ℝ の中。誤り。正しくは $\{0,3\}$）** |
| $G=\mathbb Z/12\mathbb Z$、$H=\{0,4,8\}$ の後の $\forall a,b\in H\ a-b\in H$ | 偽（反例 $a=0,b=4$）。$H$ を整数の集合として読んだ。$H\subseteq G$・$H\le G$ と書いた一覧では $G$ の中で計算するか、どちらで読んだかを行に出す |
| 同じ一覧の $H\le G$・$G/H$・$\{g+H\mid g\in G\}$ | 「波括弧は集合です。ベクトルは…」・「集合 H は式の中では使えません」。$1+H$ は $\{1,5,9\}$ |
| $H=\langle4\rangle$・$\langle(1\ 2),(1\ 2\ 3)\rangle$ | 「⟨X⟩ は 2 つの内積だけ読めます」・内積として読む誤り |
| $\sigma=(1\ 2\ 3)$、$\tau=(1\ 2)$ の後の $\sigma\tau$・$\sigma\circ\tau=\tau\circ\sigma$ | $(1\ 3)$（右から合成）・偽（正しい。変えない） |
| $S_3$・$\{\sigma\in S_4\mid\sigma(1)=1\}$・$\lvert S_4\rvert$ | 6 個・6 個・24（正しい） |
| $H=\{e,(1\ 2)\}$ の後の $H\trianglelefteq S_3$ | 「\trianglelefteq はまだ使えません」 |
| $\operatorname{ord}((1\ 2\ 3))$・$\operatorname{Sub}(\mathbb Z/12\mathbb Z)$・$A_4$・$D_4$ | 読めない |

# 作るもの（この順に。1 件ごとにコミット）
1. **誤りから**: 台が剰余の集合・有限の群と宣言された写像の $\ker f$・$\operatorname{im}f$ を、その台の中で（ℝ の中の答えを黙って出さない）。準同型か（$f(a+b)=f(a)+f(b)$）を反例つきで、代表元の選び方によらないかも。第一同型定理 $G/\ker f\cong\operatorname{im}f$ の対応の図
2. 部分群: $H\le G$ を、空でない・積・逆元の 1 つずつの真偽と反例で。$\langle a\rangle$・$\langle a,b\rangle$・$\langle(1\ 2),(1\ 2\ 3)\rangle$（$\langle a,b\rangle$ の内積と見分けるのは、元が置換か、台が群と宣言されているとき。迷う行は今のまま内積で、書き方を案内）。$\operatorname{ord}(a)$、$\operatorname{Sub}(G)$ の全部を数えて出し、包含の束の図
3. 剰余類: $gH$・$Hg$・$a+H$、$G/H$、$[G:H]$、$\lvert G\rvert=[G:H]\,\lvert H\rvert$。定義の $\{gh\mid h\in H\}$・$\{gH\mid g\in G\}$ と対で。左と右が違う例を図で（色分けした群の表・ケイリー図。スライダーで $g$ を動かす）
4. 正規: $H\trianglelefteq G$・$gHg^{-1}$・$\forall g\in G\ \forall h\in H\ ghg^{-1}\in H$ の対と反例。商群 $G/N$ の表。共役類、中心 $Z(G)$、中心化群、交換子 $[G,G]$（$[\ ,\ ]$ の区間・類と見分ける）。$A_n$・$D_n$・四元数群・直積を名前と定義の両方で
5. 作用: 群 $G$ が集合 $X$ に作用する行（$g\cdot x$ の決め方を自分で書く形も）。軌道・固定群・不動点・軌道と固定群の個数の関係・バーンサイドの数え上げ。正多角形の頂点を回す・裏返す図で、軌道が色で分かれる
6. 置換の残り: 巡回の書き方の逆・べき・共役、偶奇と符号の準同型 $\operatorname{sgn}$ の核が $A_n$ であること。元が多すぎるとき（$S_7$ 以上の部分群の全部など）は、数を言って断る
7. サンプル 4 つまで（剰余類の色分け・正規でない部分群・第一同型定理・軌道）

# 気を付けること
- **指示書や計画の例の行だけを見分けて答えを返さない**。式・台・名前・数を変えた例を同じ数だけ試す
- 答えの照らし合わせは別の道で（手計算・定義どおりの行・数値）。左右のうち片方からもう片方を作って「真」と言わない
- 短い書き方を足したら、教科書の定義のまま書いた行でも同じ答えになる対のテストを置く。独自の名前を足すときも同じ
- 前に正しい答え・絵が出ていた行を変えない。サンプルの行と対の表のテストを流して見る。同じ字を前から使っている読みは、相手の種類・自分で決めた行があるかで見分ける
- 計算できないものは、何が足りないかを言って断る。ほかの意味で計算した値を黙って出さない
- 長押しの候補は 1 つのキーに 8 個まで。候補に置くのは入力の部品だけで、例の全文はサンプルに置く
- 値は 1 行 1 秒以内を目安に。間に合わない計算は、止めて「計算が大きすぎる」と言う
