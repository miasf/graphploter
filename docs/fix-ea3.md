あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の実装の担当です。

# 仕事
文書 40（docs/plan-exterior-algebra.md） の **EA3 途中の次数**。小行列式の行列・階数・平面に戻す・パフィアンを、ほかの行へ渡せる値として計算する。
触るのは core/src/exterior/・core/src/exterior.rs・core/tests/exterior_algebra.rs・README・キー・サンプル。
同時に動いているほかの担当: ln7 が文書 37 の LN7（数列・多項式・関数の作用素。core/src/views/operators.rs）、cg5 が文書 41 の CG5（確率積分）、cg6 が文書 41 の CG6（ベクトル・行列の積分と積の積分）、cg8 が文書 41 の CG8（足し算でない積分）、wf7 が文書 39 の WF7（行列値の形式。core/src/forms/ の新しいファイル）、wf3 が文書 39 の WF3（鎖と境界）、wf4 が WF4（計量と星）、wf6 が WF6（複素の形式）。その受け持ちは変えない。latex.ts・core/src/views/mod.rs・core/src/exact/mod.rs・viewNames.ts は何人も触るので、自分の口をつなぐ数行だけ足し、前からある関数の並べ替え・整形をしない。

# 始め方
`git fetch origin && git checkout -b claude/ea3 origin/claude/ea3`（この指示のファイルだけを足した枝。最後に docs/fix-ea3.md を消してから終わる）
まず docs/cloud-notes.md を全部読み、「共通の決まり」に従ってください。次に 文書 40 の全部（特に 2 章と、5 章の EA1・EA2 の記録の「まだ無いもの」）、core/fieldnum/src/exterior.rs の頭、文書 37 の LN2（大きさが文字の行列。core/src/family.rs）の記録、docs/ui-layout.md を読む。

# 進め方
1. 下の「下調べ」は、少し前の版で試した結果。行の番号はずれているので、名前で探す。答えの値は手計算で確かめ直してから使う。
2. 1 件ごとに、テストを先に書く。名前・数・向き・開閉を変えた例を入れ、真の例と同じ数だけ偽の例を入れる。文字列を 1 つずつ見分けて答えを返す直し方はしない。
3. 途中までの調べで「真」「偽」と言わない。
4. **スイッチを押した前後・スライダーを動かしている間に、ほかの物の位置が変わらない**こと（docs/ui-layout.md）。Chrome で前後の位置を測って比べる。
5. 図は、開いてすぐ何の図か分かり、つかんで・スライダーで・▶ で動かせるものに。文字や線の重なりが無いか、絵を撮って自分で見る。幅 390 の画面でも見る。
6. 1 件終わるごとにコミットし、3 件ごとに一度 push する。始めから落ちているテストは直さず、名前だけ報告に書く。

# 下調べ（今の版で流した結果。例は自分で選び直し、最初に自分でも流して確かめる）
$\Lambda^kA$ を行列として出す所は EA2 で作ってある。符号の計算は芯 `core/fieldnum` の `exterior`（`compound`・`pfaffian`・`factors`・`derivation`）だけに置く。
- （正しくは値） $A=\begin{pmatrix}1&2&0\\0&1&3\\4&0&1\end{pmatrix}$ を前の行に、$\Lambda^2A$
  → `Ok("Λ² の写像 Λ²(ℝ³) → Λ²(ℝ³)（基底 e_I についての 3×3 の行列）")  [2 ms]`
- （正しくは値） $A=\begin{pmatrix}1&2&0\\0&1&3\\4&0&1\end{pmatrix}$ を前の行に、$\operatorname{rank}\Lambda^2A$
  → `Ok("rank = 3（高さがこの値の平面）") 値 [3.0, 0.0]  [2 ms]`
- （正しくは真） $A=\begin{pmatrix}1&2&0\\0&1&3\\4&0&1\end{pmatrix}$ を前の行に、$\det(\Lambda^2A)=(\det A)^2$
  → `Ok("成り立つ（真）")  [2 ms]`
- （正しくは偽） $A=\begin{pmatrix}1&2&0\\0&1&3\\4&0&1\end{pmatrix}$ を前の行に、$\det(\Lambda^2A)=\det A$
  → `Ok("成り立たない（偽）。数の部分の差（左 − 右）が 600。左は 625、右は 25")  [1 ms]`
- （正しくは真） $A=\begin{pmatrix}1&2\\3&4\end{pmatrix}$ を前の行に、$\operatorname{tr}\Lambda^1A=5$
  → `Ok("成り立つ（真）: 左辺は 5、右辺は 5")  [9 ms]`
- （正しくは値） $A=\begin{pmatrix}1&2&0\\0&1&3\\4&0&1\end{pmatrix}$ と $B=\Lambda^2A$ を前の行に、$\operatorname{rank}B$
  → `Err("外積代数の元を使ったこの書き方は、まだ読めません（∧・⊗・+・−・数の倍・Λ^k T・= が使えます）")  [0 ms]`
- （正しくは値） $A=\begin{pmatrix}0&2&1&0\\-2&0&0&3\\-1&0&0&5\\0&-3&-5&0\end{pmatrix}$ を前の行に、$\operatorname{Pf}(A)$
  → `Err("4×4 の行列だけの行は描けません（A = … と名前を付けるか、ベクトルに掛けてください）")  [0 ms]`
- （正しくは真） $A=\begin{pmatrix}0&2&1&0\\-2&0&0&3\\-1&0&0&5\\0&-3&-5&0\end{pmatrix}$ を前の行に、$\operatorname{Pf}(A)^2=\det A$
  → `Err("4×4 の行列とスカラーは、掛け算・割り算だけが使えます（単位行列は I か E: A − 3I）")  [4 ms]`
- （正しくは真） $A=\begin{pmatrix}1&2&0\\0&1&3\\4&0&1\end{pmatrix}$ を前の行に、$\operatorname{tr}\Lambda^2A=\frac{(\operatorname{tr}A)^2-\operatorname{tr}A^2}{2}$
  → `Ok("成り立つ（真）: 左辺は 3、右辺は 3")  [2 ms]`
- （正しくは値） $\xi=e_1\wedge e_2+e_3\wedge e_4$ を前の行に、$\xi\wedge\xi$
  → `Ok("4 次の外積の元 2 e₁∧e₂∧e₃∧e₄")  [1 ms]`
- （正しくは偽） $\xi=e_1\wedge e_2+e_3\wedge e_4$ を前の行に、$\exists u,v\in\mathbb R^4,\ \xi=u\wedge v$
  → `Err("外積代数の元を使ったこの書き方は、まだ読めません（∧・⊗・+・−・数の倍・Λ^k T・= が使えます）")  [0 ms]`
- （正しくは真） $\xi=e_1\wedge e_2+e_1\wedge e_3$ を前の行に、$\exists u,v\in\mathbb R^3,\ \xi=u\wedge v$
  → `Err("外積代数の元を使ったこの書き方は、まだ読めません（∧・⊗・+・−・数の倍・Λ^k T・= が使えます）")  [0 ms]`

# 作るもの（この順に。1 件ごとにコミット）
1. $\Lambda^kA$ を行列の値として、名前に付ける・$\operatorname{rank}$・$\operatorname{tr}$・$\det$・固有値・積・転置に渡す。$k=0$ は $(1)$、$k>n$ は大きさ 0 と言う。長方形の行列も
2. 等式: $\Lambda^k(AB)=\Lambda^kA\,\Lambda^kB$・コーシー–ビネ・$\det\Lambda^kA=(\det A)^{\binom{n-1}{k-1}}$・固有多項式の係数 $\operatorname{tr}\Lambda^kA$・$\operatorname{rank}A\ge k\iff\Lambda^kA\ne0$。文字の成分でも
3. 微分としての作用（$\Lambda^k$ とは別の名前。教科書の定義 $v_1\wedge\dots\wedge Tv_i\wedge\dots\wedge v_k$ の和で書いた行と同じ答え）
4. 分解できるか: $\xi=u\wedge v$ となる $u,v$ を 1 組出すか、戻せない理由（0 にならない関係式の係数）。$\exists u,v\in\mathbb R^n,\ \xi=u\wedge v$ の真偽。4 次元の 2 次だけの近道（$\xi\wedge\xi=0$）をほかの次数に使わない
5. $\operatorname{Pf}(A)$ と $\operatorname{Pf}(A)^2=\det A$・$\operatorname{Pf}(B^{\mathsf T}AB)=\det B\operatorname{Pf}A$・定義の行 $\omega^{\wedge n}=n!\operatorname{Pf}(A)\,e_1\wedge\dots\wedge e_{2n}$ と同じ答え
6. 5 章の「まだ無いもの」のうち短いもの: $f:V\times V\to\mathbb R$ だけの宣言・$V^\vee$・双対の基底 $e^i$・$\xi^2$ の案内
7. サンプル 3 個（3 枚の壁への影の面積・平面に戻せない元・行列式が 2 乗の形になる表）

# 気を付けること
- **指示書や計画の例の行だけを見分けて答えを返さない**。式・次元・名前・数を変えた例を同じ数だけ試す。真の例と同じ数だけ偽の例（符号・係数を 1 つ変えたもの）を置く
- 答えの照らし合わせは別の道で（手計算・定義どおりの行・数値）。左右のうち片方からもう片方を作って「真」と言わない。近い数だから「真」とも言わない
- 短い書き方を足したら、教科書の定義のまま書いた行でも同じ答えになる対のテストを、演算ごとに置く。独自の名前を足すときも同じ
- 前に正しい答え・絵が出ていた行を変えない。サンプルの行と対の表のテストを流して見る。同じ字を前から使っている読みは、相手の種類・自分で決めた行があるかで見分ける
- 計算できないものは、何が足りないかを言って断る。ほかの意味で計算した値を黙って出さない
- 文字 $n$ の族は、数の例からの当て推量で「真」と言わない
- 値は 1 行 1 秒以内を目安に。間に合わない計算は、止めて「計算が大きすぎる」と言う
- 1 つのまとまりに 60 分より長くかかる見込みなら、分かったことと残りを記録に書いて次へ進む
- サンプルの題は、習い始めた人が押してみたくなる文に。説明のテキスト行（web/src/lib/samples/notes/）も。キーは今ある同じ分野のキーの長押しへ（「f(x)」のタブの頁は 16 で上限。頁を増やさない。web/src/lib/keyboardCoverage.test.ts が見張る）。サンプルを足したら web/src/lib/samples/placement.ts の表の合う欄にも題を書く（欄は 25 個まで。samplePlacement.test.ts が見張る）

push するのは claude/ea3 だけ。記録は 文書 40（docs/plan-exterior-algebra.md） の表の自分の行を「済み」（残りがあればそれも）にし、「5. 記録」に節を足して、作ったもの・計画との違い・残したもの・確かめ方を書く。 README の該当する節も足す。core の全体のテスト・`npm run check`・`npm test` を最後に流す。**背景で流したまま返事を終えない**（終えると再開しない）: 手前で流して、結果を見てから、作ったもの・テストの数・残したものと理由・流していないものを短く報告してください。
