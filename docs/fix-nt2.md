あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の実装の担当です。

# 仕事
**細かい記法の残り**（読みは `core/src/textbook/` の新しいファイル）。
| 形 | 正しくは |
|---|---|
| 2 つの番号の漸化式 $c_{i+1,j+1}=c_{i,j}+c_{i,j+1}$, $c_{i,0}=1$, $c_{0,j}=0\ (j\ge1)$・スターリング数・格子の道の数・動的計画法の $\max$ の漸化式 | 値 $c_{6,3}=20$、表（升の図）。初めの値が足りなければ何が足りないかを言う |
| 作用素の行 $D=\frac{d}{dx}$ と $(D^2-3D+2)y=0$・$D(x^3)$・$(xD)^2f$・$[D,x]=1$ | 微分方程式の解・値・恒等式の真偽（$xD\ne Dx$） |
| 命題の書き方 $p\leftrightarrow q$・$p\to q$・$p\supset q$・$\neg p\lor q$（$p,q$ は命題の文字） | 真理表・恒真か。関数の $f:A\to B$・集合の $A\supset B$ と混ぜない |
| 離散フーリエ変換 $\hat x_k=\sum_{n=0}^{N-1}x_ne^{-2\pi ikn/N}$ と `\operatorname{dft}(x)`・逆変換・たたみ込み $(x*y)_n=\sum_mx_my_{n-m}$・並びの多項式の積 | 定義の和と同じ値を厳密に（$N=4$ なら $1,-i,-1,i$ の式）。巡回と、そうでないたたみ込みを区別 |
| 範囲を書かない $\oint_C\frac{dz}{z-a}$（$C$ は別の行の曲線）・$\oint_{\partial D}$ | 曲線の行をさがす。$a$ が内か外かで値が違うことを場合で |
| 差分 $\Delta a_n=a_{n+1}-a_n$・$\nabla a_n$・$E a_n$・和分 $\sum_{k<n}$・下降階乗 $n^{\underline3}$ | $\Delta n^{\underline3}=3n^{\underline2}$。$\Delta f$ のラプラシアンは変えない |
| $\min_{x\in A}\max_{y\in B}f(x,y)$・$\operatorname*{argmin}$・ラグランジュの双対 | 値と取る点。順を替えた値との大小 |
| アインシュタインの略記でない、教科書の並べ書き $a_1+a_2+\cdots+a_n$・$a_1a_2\cdots a_n$・$x_1<x_2<\cdots<x_n$ | $n$ を決めた値で |

同じころに動いている担当（ぶつからないように、読みと中身は担当ごとの**新しいファイル**に置き、並びへの追加は 1 行にする）: ブロック行列の形の推論と、区切りの違う積（tb1）／添字つきテンソルの値（土台）（tn1）／テンソルの階数・分解・超行列式（tk1）／縮約の順とテンソルネットワークの図（tc1）／テンソル場・計量・接続・曲率・主軸（tf1）／テンソルの応用（量子の分割・応力・注意の重み）（ta1）／共有する添字の平面の費用と、数論的テンソル幾何・p 進の大きさ（tg1）／テンソルの見せ方（成分の格子・断面・寄与・2 枚の行列の混ぜ方）（tv1）／集合の書き方の残り（se1）／数の集合と商の書き方の残り（nq1）／複素数・四元数・高い次元の宣言の残り（cx7）／細かい記法の残り（2 つの番号の漸化式・微分の作用素の行・離散フーリエ変換）（nt2）／検算: 数論・群・環・体・多項式（qa9）／検算: 微分方程式・漸化式・確率・統計（q10）／検算: 複素解析・級数・特殊関数・厳密値（q11）／検算: 微分・ベクトル解析・微分形式・外積代数（q12）／式の値の計算（eval）の無駄を減らす（全ビット同じ）（pf1）／写像の図の検査（mp1）／位相の残り（tp7）／関数の空間（fs3）／自由に決めた演算（op7）／確率の残り（pr2）／微分の残り（de5）／立体の細い穴（th1）／検算 4 本（qa5〜qa8）。複素数の宣言・範囲で動かした影（`core/src/declare*`・`core/src/shadow.rs`・`core/src/complex_shadow/`）と、画面の［計測］・［通過範囲］のまわり（`App.svelte`・`NdMode.svelte`・`Viewer.ts`）は本体で作っているので触らない。

# 始め方
`git fetch origin && git checkout -b claude/nt2 origin/claude/nt2`（この指示のファイルだけを足した枝。最後に docs/fix-nt2.md を消してから終わる）
まず docs/cloud-notes.md を全部読み、「共通の決まり」に従う。直す前に、どの行が今どう答えるかを自分で流して確かめる（もう直っている行もあるはず）。

# 守ること
- 行を 1 つずつ見分けて答えを返さない。**土台を足して、同じ形の行がまとめて通る**ようにする。名前・式・変数・次元を変えた自分の例を、正しい主張と間違った主張の対で 15 以上足す。
- 優先の順: 間違った値・真偽 → 読めない行 → 見せ方。答えは手計算か別の方法で確かめる。
- 決められないものを「真」「偽」「0」「空」と言わない。何が足りないかを書いて断る。近似は近似と書く。
- 新しい名前の命令を足しても、教科書の定義の式をそのまま書いた行で同じ答えになること。
- 今正しく答えている行の答えを変えない（`…_right` のテストと、`core/examples/row_digest.rs` で前後を比べる）。
- 数に上限を付けない（時間の守りだけ）。時計に頼るテストを書かない。スライダーを動かしたときに説明の行の数が変わって下が揺れないようにする。
- core の組み立ては 1 つずつ（先に `cargo build --profile fasttest --lib`）。始めから落ちているテストは直さず、名前だけ報告に書く。最後に core の全体のテストを 1 回流す。
- 1 まとまりごとにコミットし、push する。push してよいのは claude/nt2 だけ。マージ・PR・issue・コメントはしない。
- README の対応する所を直す。最後のコミットの本文に、できたこと（直った行の数と残りの数）・テストの結果・残りと理由・画面で確かめる式を書く。
- 途中のコミットを push するときは、コミットの題の終わりに ` [skip ci]` を付ける（たくさんの担当が動くので、CI の順番待ちを減らす）。**最後の 1 回だけ付けずに push** する。その前に、既定の枝でなく `origin/claude/nt2` に push しているかを確かめる。
- 仕事が一通り終わっても時間があれば、同じ範囲で自分の例を増やして弱い所を探し、直してよい（上限は 6 時間ほど）。

# 途中の様子（2026-12-28 21:20 JST。docs/PAUSE.md の知らせで止めた）

**できたこと**（読みは `core/src/textbook/short_rows.rs` と `short_rows/`。入口は `generic::open` の、複素解析の段のすぐ後）

| ファイル | 中身 |
|---|---|
| `double_index.rs` | 2 つの番号の漸化式（添字・引数・1 行に並べた形・条件 $j\ge1$・$C(n,n)=1$・場合分けの動的計画法）。値は分数のまま。足りない初めの値を言う。図は `views/grid.rs` か、自分の表 |
| `differential.rs` | $D=\frac d{dx}$ と多項式の作用素、交換子、関数への適用、$Ly=g$ を微分方程式へ。$D$ の行が無い $(D^2-3D+2)y=0$ も |
| `number_lists.rs` | $\hat x_k=\sum\dots$・`dft`・`idft`・`\ast`・`\circledast`・$(x*y)_n=\dots$・$(a*b)_2$（前は下降階乗の 992） |
| `contours.rs` | 決めた曲線・$\partial D$ の上の積分で、決めていない $a$（2 文字まで）の場所ごとの値 |
| `minimax.rs` | $\min\max$ の厳密な値・取る点・順を替えた値、`argmin_x f`・`argmin … = 数` |
| `shifts.rs`・`open_sums.rs` | $E,\Delta,\nabla$ の式。$\sum_{k<n}$ の始まりで真偽が変わる等式を「偽」と言わない |
| `listed_terms.rs` | $a_1+\cdots+a_n$ の $n$ を並びの個数に、$x_1<\cdots<x_n$、座標と同じ字の並び `x=(1,2,3)` の $x_k$ |
| `propositions.rs`・web の `propositionArrows.ts` | $p\supset q$・$p\to q$・$p\leftrightarrow q$・$\equiv$ |

- 画面で、名前の無い行（漸化式の初めの値など）を使う行に渡す所: `web/src/lib/views/shortRows.ts`（`complexRows.ts` から呼ぶ）
- テスト: `core/tests/short_rows.rs` の 31 本は通過（dev の組み立て）。`web/src/lib/propositionArrows.test.ts` も通過

**まだ流していない・確かめていない**

- core の全体のテスト、`row_digest` の前後比較（前の版は `f0378b0f`）、`npm run check`・`npm test`、wasm の組み立て、Chrome での確かめ。
  今正しい行の答えを変えていないかは、`…_right` のテストの分しか確かめていない

**残り・次にすること**

1. `row_digest` を `f0378b0f` の版と比べる（`node scripts/sample-rows.mjs rows.tsv --all --tests` は 15,928 行。1 回 2 分ほど）。変わった行を見る
2. core の全体のテスト → 落ちたら直す。min max の行は、近似の注が消えて厳密な値の注に替わるので、文を見るテストに注意
3. `npm run check`・`npm test`・wasm・Chrome で確かめる。とくに、漸化式の行を分けて打ったとき（行の受け渡し・計算し直し）、表の図、スライダーを動かしたときに説明の行の数が変わらないか（min max の注は、値が等しくなると文の長さだけ変わる）
4. キー: `dft`・`idft`・`\circledast`・`p\to q`・`p\leftrightarrow q` の入れ口がまだ無い（`calcKeys.ts` の「方程式」「数論」か論理の段の長押し）。README も未着手
5. 弱い所: $\frac1{D-1}e^{2x}$・$e^{hD}$ は断る。$\min\max$ は中の文字について 2 次までの多項式だけ厳密で、ほかは今までの近似。
   文字の番号の等式 $c_{n,k}=\binom nk$ は、調べた範囲だけを言う。$\nabla^2$ は latex.ts がラプラシアンと同じ文にするので、
   $E,\nabla$ の式では $\Delta$ と読み違える（$\nabla^2=(1-E^{-1})^2$ を偽と言いうる。latex.ts で分けるか、断ること）

**台本**: `docs/fix-nt2/`（終わったら、この指示と一緒に消す）。`rows-*.txt` は 1 行に ` ;; ` で行を並べた LaTeX（`$n=5` はスライダー）、
`conv.mjs` はそれを `row_answers` の文にする（`web/` で `node --experimental-strip-types --no-warnings ../docs/fix-nt2/conv.mjs 入.txt 出.src`、
続けて `row_answers 出.src 出.tsv 4 60`）。`cargo build --example row_answers`（dev）なら、直した後の組み立ては 1 分半
