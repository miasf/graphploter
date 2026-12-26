あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の実装の担当です。

# 仕事
**変数の属する所の宣言**（docs/plan-complex-nd.md の CN6）。$(z,w)\in\mathbb C^2$・$(x,y,z,w)\in\mathbb R^4$・$(z,t)\in\mathbb C\times\mathbb R$・$z\in\mathbb C$ だけの行を宣言として読み、同じ $w$ を「4 番目の実座標」と「複素数の座標」のどちらで使うかを決める。
触るのは core/src/（座標の名前・行の種類の判定）と、web/src/lib/types.ts の `Space`・latex.ts・宣言の行の説明。
同時に動いているほかの担当（触らない）: 本体が経路・線積分・∞ の和（core/src/implicit.rs・expand.rs の Σ と積分・expand/wide_sums.rs・contour*）、rs6 が残りの不具合、別の担当が多変数関数の行の画面（web の multiRow.ts・MultiStrip.svelte・ExpressionItem.svelte）。

# 始め方
`git fetch origin && git checkout -b claude/dc6 origin/claude/dc6`（この指示のファイルだけを足した枝。最後に docs/fix-dc6.md を消してから終わる）
まず docs/cloud-notes.md を全部読み、「共通の決まり」に従う。次に docs/plan-complex-nd.md（特に 3 章）・docs/ui-layout.md・README の「4次元以降」「複素数」の所、`Space` を使っている所を読む。

# 作るもの（この順に。1 件ごとにコミット、2 件ごとに push）
1. **先に固定する**: 宣言の無い一覧の今の読みをテストにする（$w$ を 4 番目の座標に使う陰関数、$w=z^2$ の複素の行、$w_1$・$w_2$、$x+iw$ の 6 座標のシート、真偽の行 $(1,2)\in\mathbb R^2$・$i\in\mathbb R$・$z\in\{1,2\}$・$x\in\mathbb Q$）。ここから先、これらは 1 つも変えない。
2. **段 1**: 中身がどこでも決まっていない文字だけの $(\dots)\in$ 台 を宣言と読む。決まった文字・数が 1 つでもあれば今までどおり所属の文。一覧に宣言が 1 つなら全体に効かせる。宣言の行の下に、何を決めたかを 1 行で書く（例:「z, w は複素数。この一覧の行で使います」）。
   - $(z,w)\in\mathbb C^2$ のとき $w^2=z^3-z$・$\lvert z\rvert^2+\lvert w\rvert^2=1$・$zw=1$ が、4 つの実座標（$\operatorname{Re}z,\operatorname{Im}z,\operatorname{Re}w,\operatorname{Im}w$）の中の図（影か断面。どちらかを必ず書く）になる。実の等式 1 つは 3 次元、複素の等式 1 つは 2 次元の図形。
   - $(x,y,z,w)\in\mathbb R^4$ のとき $z$・$w$ は実数。$\lvert z\rvert$ は絶対値。
   - $(z,t)\in\mathbb C\times\mathbb R$ のとき $\lvert z\rvert^2+t^2=1$ は 3 次元の中の球面。
   - $n$ 個の積の書き方 $\mathbb C\times\mathbb C$・$\mathbb R^2\times\mathbb C$ も同じ。
3. **段 2**: 同じ文字が 2 つの宣言に出たとき。メモの行で分けたまとまり（文書 38）ごとに、近い宣言を使う。どの宣言を使ったかを行の説明に添える。まとまりが分かれていない所での食い違いは、黙って選ばず誤りにする。
4. **段 3**: 宣言を消す・書きかえると、使っていた行が元の読みに戻る（ほかの同じ名前へ黙って結び直さない）。保存 → 読み直し・取り消しでも同じ。
5. サンプルを 1 つ、README の説明、docs/plan-complex-nd.md の状況の更新。台の記号は今のキーボードで打てるはずだが、無ければ入れ口を置く。

# 守ること
- 1 件ごとにテストを先に。式・名前・数・向き・開閉を変えた例を入れ、真の例と同じ数だけ偽の例を入れる。文字列を 1 つずつ見分けて答えを返さない。
- 誤った確定値・誤った真偽を出さない。決められなければ、何が足りないかを書いて断る。
- スイッチを押しても、説明が出ても、ほかの行の位置と絵が変わらないこと。幅 390 の画面でも見る。絵を撮って自分で見る。
- 始めから落ちているテストは直さず、名前だけ報告に書く。core の組み立ては 1 つずつ（先に `cargo build --profile fasttest --lib`）。
- push してよいのは claude/dc6 だけ。マージしない。
- 最後のコミットの本文に、できたこと・テストの結果・残りを書く。
