あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の実装の担当です。

# 仕事
文書 32（docs/plan-boolean-algebra.md。ブール代数とその拡張）の、**BA3・BA4・BA8 の前の共通の下準備と、ブール関数の行の誤りの直し**。BA3・BA4・BA8 の本体（立方体の絵・スペクトルの絵・状態の図）は、この後に別の 3 人が並んで作るので、作らない。代数の行（BA2）も作らない。
触るのは core/src/value_logic・core/fieldnum/src/cube.rs・core/src/parser.rs・core/src/views/{steps,cube,walsh,transitions,mod}.rs の入口・core/src/expand.rs の向きつき微分（directional）・core/src/relation/finite.rs の組の等式。ほかの担当が、文の判定（core/src/judge・core/src/claim）・厳密値の道（core/src/exact・limit.rs）・latex.ts と微分の点での値を直しているので、そこは変えない（directional は、ブール関数の分かれ道だけを足す）。

# 始め方
`git fetch origin && git checkout -b claude/bp1 origin/claude/bp1`（この指示のファイルだけを足した枝。最後に docs/fix-bp1.md を消してから終わる）
まず docs/cloud-notes.md を全部読み、「共通の決まり」に従ってください。次に docs/plan-boolean-algebra.md の 0〜3 章と BA1・BA3・BA4・BA8 の章、core/src/value_logic の頭の説明を読む。

# 進め方
1. 下の行番号は少し前の版のもの。誤りは、まず自分で再現し、原因を確かめてから直す。
2. 1 件ごとに、テストを先に書く（正しい答えは手計算）。同じ原因の、名前・式・変数の数を変えた例を 3 つ以上足す。1 つの式だけの分かれ道にしない。
3. 0 と 1 でない値を取る関数（$f(x,y)=x+y$）を、黙ってブール関数と読まない。
4. 今あるサンプルの図と種類の文が変わらないこと（変わるなら、全部が良くなる向きかを見て、記録に数を書く）。core/tests/data/boolean.tsv の「まだ」の行が通るようになったら「通る」に直す。
5. 1 件終わるごとにコミットし、3 件ごとに一度 push する。

# 1. 下準備（先に。①〜⑤が済んだら一度 push する）
① **添字つきの命令が読めない**: $\operatorname{Inf}_x(f)$ は `{Inf}_(x)(f)`、$\operatorname{Stab}_{1/2}(f)$ は `{Stab}_(((1)/(2)))(f)` で届くが、`parser.rs` 1774 は名前の直後が `(` のときしか命令と読まない。
  - 今の答え: `{Inf}_(x)(f)` →「変数 'Inf' は使えません」、`{Inf}_(x)(f)=1/4` →**「Inf の定義（関数の列）」**（`views/steps.rs` 1130 `claim`→1072 `any_rule` が引き受ける）、`{Stab}_(…)(f)` →「Stab が定義されていません」
  - 直し方の案: `parser.rs` 1774 の条件に「名前が `Inf`・`Stab`（表を 1 つ）で、直後が `_(`」を足し、`Expr::Op{ op, args:[添字, …] }` にする。`steps.rs` 1130 は `views::named(&r.name)` なら `None`
  - $\operatorname{Inf}_1(f)$ は `{Inf}_1(f)` で、`Inf1` × (f) と読まれている（誤り「f は関数です」）。数の添字も同じ所で
② **$\operatorname{walsh}(f)(0,0,1)$**（表の 55〜57 番）: `views::call` が「1 行にそれだけを書いてください」と答える。`CALLS` に `("walsh", walsh::value)` を 1 行足し、`Val::Fn{arity:n}` を返すのが近い（後ろの `(0,0,1)` の適用まで通るかは未確認）
③ **真理値の表を作る共通の関数**: 「名前 $f$ → 変数の数と 0・1 の表（値なしなら理由）」を 3 人とも要る。`Expander::def_value(f)` → `Val::Fn{arity, body}`（仮引数は `#0`,`#1`,…）→ `apply_body`（`expand.rs` 2553）→ `Program` で $2^n$ 組。**値が 0・1 でなければ誤り**（$f(x,y)=x+y$ を黙って読まない）。置き場所の案: `core/src/value_logic/table.rs`
④ **n 次元の立方体の頂点の置き場所と辺**: BA3 の本体、BA4 の「市松を重ねる」、BA8 の $n=3$ が使う。`fieldnum/src/cube.rs` に `place(n, code, flat) -> [f64;3]`・`edges(n)` を先に置く

⑤ `web/src/lib/views/viewNames.ts` の `READY_FEATURES` に、cube・walsh・transitions の 3 行をコメントで入れる（3 人が、それぞれ自分の行を外すだけにする）。`SHAPES` の順は cube → walsh → transitions のままで、「値が 1 つの関数は cube、値が組の写像は transitions、walsh は命令だけ」を `mod.rs` の説明に書く。

使える部品:
| 部品 | 場所 | 使い方 |
|---|---|---|
| 絵の層 | `core/src/scene.rs`（`Layer`・`Role`・`Arrow`・`Label`・`Frames`・`MiniSeries`・`Action`） | 全部入りの見本は `views/probe.rs` 28–127 |
| 1 = ●・0 = ○ の点と値の札 | `value_logic/draw.rs` 286 `scene` | `Role::Closed`／`Role::Open` で「塗り／輪郭」。同じ役目で描く |
| 丸と矢印の有向の図（輪・曲げ・札・つまむ点） | `views/chain/draw.rs` 87 `Board::new`・`route`・`shaft`・`graph`・`discs`（`chain` の中だけの `pub(super)`） | BA8 の図の手本。そのまま呼べない |
| 丸の置き方 | `diagram.rs` 251 `digraph`・542 `hasse`・571 `hasse_places` | `digraph` は円に並べる |
| 真理値の計算 | `exact/bool_props.rs` 16 `anf`・70 `derivative`（`u16` の最小項の並び） | 変数の先頭が最上位ビット（`bit(n,k)` = 2^(n−1−k)）。16 変数まで |
| 反復の歩み | `views/steps.rs` 499 `orbit` | `orbit(G,(1,0),3)` は今も動く |
| 有限の全部を分数で調べる | `value_logic/finite.rs` 530 `statement`・459 `listed` | |
| 今ある Mealy・フリップフロップ | `exact/sequential.rs` 364 `next`（T・JK の式） | 回路の欄。変えない |
| 格子の漸化式 | `views/grid.rs` 162 `claim`・1316 `row` | ⚙ の鍵は `i0`・`i1`（広さ）。BA8 は新しく作らない |

「立方体」の部品は `linear_map.rs` 1545（単位立方体の 12 辺）だけで、線形写像専用。**n 次元の立方体の図は新しく作る**。


# 2. 誤りの直し（上から順に）
1. **黙って違う答え**: ブール関数の向きつき差分 `g(x,y,z)= @ddir((1,1,0)) f ; g(1,0,0)`（$D_{(1,1,0)}f$）→ **1.414…**。正しくは $f(100)\oplus f(010)=1$。`g(0,0,0)` は 0.707…（正しくは $f(000)\oplus f(110)=0$）。$f(x,y)=x\land y$ の $D_{(1,1)}f(0,0)$ は 0（正しくは $f(00)\oplus f(11)=1$）。
   偏の XOR に単位ベクトルを掛けて足している。`expand.rs` 7267 `directional`。**ここで直す**（本体がブール関数で向きが 0・1 の組なら $f(x)\oplus f(x\oplus v)$ に。向きに 0・1 でない数があれば誤り）
2. **表の 47〜49・54 番の「定義の行」が落ちる理由**: `{count}(⦃v∣(v∈⦃0,1⦄^(3))∧(f(v)≠f(v⊕e_1))⦄)` →「変数 'e1' はここでは使えません」。切り分け（どれも $n=3$）:
   - 落ちる: `f(v)=f(v⊕e_1)`、`f(v)⊕f(v⊕e_1)=1`、`v_1=f(v⊕e_1)`、`(f(v)=1)∧(f(v⊕e_1)=0)`。$n=2$ も落ちる
   - 動く: `f(v⊕e_1)=1`（5）・`f(v⊕e_1)≠1`（3）、**$n=4,5$ なら同じ形が動く**（$6$、$18$）、`@sumset` と `@forall` の中（$\frac18\sum_v(f(v)\oplus f(v\oplus e_1))=\frac14$）、成分で書いた `f(p,q,r)≠f(p⊕1,q,r)`（2）
   - 集合だけの行は「0 個・境目で決められない点 8 個」になる。疑う所: `value_logic/vectors.rs` 209 `open` と、2・3 成分だけが通る `relation/finite.rs` 686 `members`（727 行の `uses_logic`→`listed`）。原因の行までは決めていない
3. `f(v⊕(1,0,0))`（基本ベクトルを組で書く）は、$\sum$ の中で「片側が組なら…」、`{count}` の中で「数値では決められません」。`vectors.rs` 109 `open_range` が、成分 `part` を取るときに組 `(1,0,0)` を成分に分けていない
4. `e_(i)`（番号が文字）: `@sum(i,1,3) @sumset(v; …) (f(v)⊕f(v⊕e_(i)))` が誤り「条件には、x < 1 のように…（1文字目）」。`v_(i)` は動くので、`vectors.rs` 141–146 の `@cases(1,i=1;0,i≠1)` の形を疑う。$\sum_i\operatorname{Inf}_i$ を定義で書くのに要る
5. **固定点が定義で出ない**: `G(x,y)=(x∧y,x∨y) ; ⦃(x,y)∣((x,y)∈⦃0,1⦄^(2))∧(G(x,y)=(x,y))⦄` →「0 個。境目で決められない点 4 個」（正しくは 3 個）。$\min,\max$ で書いた $G$ でも同じなので、**組どうしの等式**の問題。成分で書いた `x∧y=x,x∨y=y` は 3 個で正しい（`relation/finite.rs` 686・142）
6. `@forall(…) G(G(G(x,y)))=(x,y)`（$G=(x\oplus y,x)$。真）→「決められません（−1 が入っています）」。`(y,¬x)` の 4 回も同じ。`(y,1-x)` なら真と出る。`value_logic/finite.rs` 530 `statement` が組の等式を読めず、ほかの判定へ落ちる
7. 値のある点に、余計な案内が付く: `G(x,y)=(x⊕y,x) ; G(1,0)` → 値 $(1,1)$ は正しいが「0 と 1 の数どうしだけで決まります（ほかの数が入っています）」。`value_logic.rs` 172 `explain_value`: 組の値は `expand::numbers` が `None` を返し、`is_none_or` が真になると見える
8. 写像の合成の定義 `H(x,y)=G(G(x,y)) ; H(1,1)` →「G(x, y) の文字は 2 個です」。`(y,1-x)` でも同じ（ブールに限らない前からの不足）。直に書いた `G(G(G(1,0)))` は動く
9. 逆変換の文 `@forall(x,y,z) Σ_s w(s)(-1)^(s·x) = (-1)^(f(x,y,z))` →「図形なし（どの点も解（0 = 0））」。真偽が伝わらない。$|g(1,y)-g(0,y)|=f(0,y)\oplus f(1,y)$ の ∀ も「決められません」


push するのは claude/bp1 だけ。記録は文書 32 の記録の終わりに「**組 1 の前の下準備（日付）**」の段を 1 つ足し、次の 3 人が使う関数の名前と使い方を短く書く。README も、読み方が変わった所を直す。core の全体のテスト・`npm run check`・`npm test` を最後に流し、結果を見るまで返事を終えず、最後に、直した前と後の表・テストの数・残したものと理由・流していないものを短く報告してください。
