あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の実装の担当です。

# 仕事
**検算: 微分・ベクトル解析・微分形式・外積代数**。前の検算の道具（`core/scripts/qa_logic/`・`core/tests/qa_logic.rs`・`core/examples/row_answers.rs`）と同じ作りで、`core/scripts/qa_forms/` と `core/tests/qa_forms.rs` に置く。
- 答えを別の方法で作った行を 800 以上（python の sympy・mpmath・fractions・numpy か、自分で書いた素直な総当たり）。画面の LaTeX をエンジンの文に直す道（`qa_logic/to_text.mjs`）も通す。真の主張と、少しだけ違う偽の主張を必ず対に。
- 食い違いを「違う答え」「決められるのに断る」「読めない」に分け、**違う答え・逆の真偽**を全部、土台で直す。次に、10 行以上まとまって読めない形。
- 食い違ったときは、まず別の方法の側が正しいかを手計算で確かめる（枝・定義の違い・丸め）。
- 分野の広げ方: 高階・合成・逆関数・陰関数・媒介変数・偏微分の値と恒等式、勾配・発散・回転・ラプラシアン（直交曲線座標でも）、線積分・面積分・ガウスとストークスの両辺、テイラー展開の係数、$d(\alpha\wedge\beta)$・引き戻し・$\star$・内部積・リー微分の恒等式と成分、外積の値・行列式との関係・分解できるか・クリフォード積、極値と判定・ラグランジュの未定乗数。
- 直した形は、名前・数・次元を変えた対のテストに。答えが変わった行は、変わった理由を書く。

同じころに動いている担当（ぶつからないように、読みと中身は担当ごとの**新しいファイル**に置き、並びへの追加は 1 行にする）: ブロック行列の形の推論と、区切りの違う積（tb1）／添字つきテンソルの値（土台）（tn1）／テンソルの階数・分解・超行列式（tk1）／縮約の順とテンソルネットワークの図（tc1）／テンソル場・計量・接続・曲率・主軸（tf1）／テンソルの応用（量子の分割・応力・注意の重み）（ta1）／共有する添字の平面の費用と、数論的テンソル幾何・p 進の大きさ（tg1）／テンソルの見せ方（成分の格子・断面・寄与・2 枚の行列の混ぜ方）（tv1）／集合の書き方の残り（se1）／数の集合と商の書き方の残り（nq1）／複素数・四元数・高い次元の宣言の残り（cx7）／細かい記法の残り（2 つの番号の漸化式・微分の作用素の行・離散フーリエ変換）（nt2）／検算: 数論・群・環・体・多項式（qa9）／検算: 微分方程式・漸化式・確率・統計（q10）／検算: 複素解析・級数・特殊関数・厳密値（q11）／検算: 微分・ベクトル解析・微分形式・外積代数（q12）／式の値の計算（eval）の無駄を減らす（全ビット同じ）（pf1）／写像の図の検査（mp1）／位相の残り（tp7）／関数の空間（fs3）／自由に決めた演算（op7）／確率の残り（pr2）／微分の残り（de5）／立体の細い穴（th1）／検算 4 本（qa5〜qa8）。複素数の宣言・範囲で動かした影（`core/src/declare*`・`core/src/shadow.rs`・`core/src/complex_shadow/`）と、画面の［計測］・［通過範囲］のまわり（`App.svelte`・`NdMode.svelte`・`Viewer.ts`）は本体で作っているので触らない。

# 始め方
`git fetch origin && git checkout -b claude/q12 origin/claude/q12`（この指示のファイルだけを足した枝。最後に docs/fix-q12.md を消してから終わる）
まず docs/cloud-notes.md を全部読み、「共通の決まり」に従う。直す前に、どの行が今どう答えるかを自分で流して確かめる（もう直っている行もあるはず）。

# 守ること
- 行を 1 つずつ見分けて答えを返さない。**土台を足して、同じ形の行がまとめて通る**ようにする。名前・式・変数・次元を変えた自分の例を、正しい主張と間違った主張の対で 15 以上足す。
- 優先の順: 間違った値・真偽 → 読めない行 → 見せ方。答えは手計算か別の方法で確かめる。
- 決められないものを「真」「偽」「0」「空」と言わない。何が足りないかを書いて断る。近似は近似と書く。
- 新しい名前の命令を足しても、教科書の定義の式をそのまま書いた行で同じ答えになること。
- 今正しく答えている行の答えを変えない（`…_right` のテストと、`core/examples/row_digest.rs` で前後を比べる）。
- 数に上限を付けない（時間の守りだけ）。時計に頼るテストを書かない。スライダーを動かしたときに説明の行の数が変わって下が揺れないようにする。
- core の組み立ては 1 つずつ（先に `cargo build --profile fasttest --lib`）。始めから落ちているテストは直さず、名前だけ報告に書く。最後に core の全体のテストを 1 回流す。
- 1 まとまりごとにコミットし、push する。push してよいのは claude/q12 だけ。マージ・PR・issue・コメントはしない。
- README の対応する所を直す。最後のコミットの本文に、できたこと（直った行の数と残りの数）・テストの結果・残りと理由・画面で確かめる式を書く。
- 途中のコミットを push するときは、コミットの題の終わりに ` [skip ci]` を付ける（たくさんの担当が動くので、CI の順番待ちを減らす）。**最後の 1 回だけ付けずに push** する。その前に、既定の枝でなく `origin/claude/q12` に push しているかを確かめる。
- 仕事が一通り終わっても時間があれば、同じ範囲で自分の例を増やして弱い所を探し、直してよい（上限は 6 時間ほど）。

# 途中の様子（2026-12-28 21:40 JST。本体の知らせで止めた）

検算の台本は `core/scripts/qa_forms/`（`gen.py`・`more.py` が 66 組、`algebra.py` が形式とクリフォード積の素直な計算、`./run.sh 種 1組の数 [組…]`。`pip install sympy numpy mpmath` と `web/` の `npm ci` が要る）。
文への変換と突き合わせは `qa_logic/` のものを使う（`compare.py` に「恒等式としては偽」の注を偽と数える 1 か所を足した）。

直す前は、始めの 45 組の 1080 行のうち 964 行が合い、5 行が違う答え。後から足した 21 組は 504 行のうち 439 行が合い、7 行が違う答え（うち 3 行は比の微分の直しで直った後に残った分）。
止めた時点では、66 組の 924 行のうち 889 行が合い、機械の判定で「違う」は 0 行。ただし、真の主張を「いつでも成り立つ式ではありません（偽）」と言う 2 行が「真偽でない」に入っていた（その後に直し、その組は流し直して合った。全体は流し直していない）。

## できたこと

- `\frac{df}{dx}g(x)`・`\frac{\partial r}{\partial u}\times\frac{\partial r}{\partial v}` が、後ろの積まで微分していた（値が違う）。`web/src/lib/latexClosedDerivative.ts`
- `x(t)`・`y(t)` の行がある `\frac{d^2y}{dx^2}` が 0、同じ一覧の `f(x,y)` の `\frac{\partial f}{\partial x}` が別の値。`derivatives/ratio.rs`
- `\frac d{dt}|\gamma(t)|^2=2\gamma\cdot\gamma'` を偽と言っていた（数を入れてから微分していた）。`discrete/letters.rs`
- `(\operatorname{div}X)\,dx\wedge dy\wedge dz` を 0 次と読んで偽。`forms/read.rs`
- `\nabla f\times\nabla g`・`\Delta f\cdot g`・`\Delta f\Delta g` の結びつきと、`F(\nabla\cdot G)`。`parser/at_point.rs`
- 読めるようにした形: `r_u\times r_v`・`f_xg_y-f_yg_x`（`derivatives/uncalled.rs`）、曲面の行の `\frac{\partial z}{\partial x}|_{(a,b,c)}`（`generic/dependent.rs`）、`\frac{d^n}{dx^n}`、`(fg)^{(4)}(1)`
- 1 変数の `f'(x)=\dots` と `\nabla f=(\dots)` などの等式に、恒等式としての真偽（`views/identities.rs`）

確かめたこと: サンプルの行 2376 個で、種類の文と図の数（頂点・三角形・線）が変更の前後で同じ（`row_digest`）。座標のハッシュは比べていない。
**まだ流していない**: core の全体のテスト、`npm run check`、画面での確かめ。

## 残り（次にすること）

1. `core/tests/qa_forms.rs` と `core/tests/data/qa_forms.tsv`（まだ無い。直した形を、名前・数・次元を変えた対で）と、`latexClosedDerivative` の web のテスト、README
2. `f_{xx}(1,2)>0\land\dots`: 点での偏微分のある ∧・∨・¬ が誤りか図になる（`parser.rs` の `collect_vars` で `@at` の文字を束縛にしたが、まだ直っていない）
3. 絶対値の付いた外積 `|a\wedge b|`（4 次元から）・`|a\wedge b\wedge c|`・`\langle a\wedge b,c\wedge d\rangle` が値にならない
4. `(F^*\omega)_{(1,2)}(u,v)`（`@falling` と読む）、`\int_{[0,1]^2}F^*\omega`（引き戻しの写像の名前が `)` になる）、`\int_{(0,1)\to(2,1)}\omega`（名前の形式だと変換で断る）
5. `\mathcal L_X(f\alpha)=(Xf)\alpha+f\mathcal L_X\alpha`（形式の係数の `Xf`）
6. グリーン・ガウスの等式の一部が「数値では決められません」、`\frac d{dx}\int_0^{x^2}f(t)\,dt=2xf(x^2)` が図だけ、`F(x)=\int_x^{x^2}\dots` の `F''(2)` が 10 秒を超える
7. `\nabla\cdot(F\times G)=\dots`・`\nabla\times(fF)=\dots` の偽の主張に、外れる点の注が付かない
8. 直した後、種を変えて組ごとに 60 行以上で流し直す

組み立て: `CARGO_PROFILE_DEV_OPT_LEVEL=0 CARGO_PROFILE_DEV_DEBUG=0 cargo build --example row_answers` なら、直すたびの組み立てが 80〜100 秒（fasttest は 7 分以上）。
