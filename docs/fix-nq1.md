あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の実装の担当です。

# 仕事
**数の集合・同値関係・商の、まだ読めない書き方**（`core/src/views/quotient/`・`core/src/relation/`・`core/src/views/numbers/`）。
| 形 | 正しくは |
|---|---|
| 類の上の写像 $f([a])=[5a]$（$\mathbb Z/7\mathbb Z$・$\mathbb R/\mathbb Z$） | 代表の取り方によらないか（反例つき）、全単射か、位数 |
| $\mathbb Z[\frac12]/\mathbb Z$・$\mathbb Q/\mathbb Z$ の元と位数 | $[\frac38]$ の位数 8。2 べきの位数だけ |
| $\mathbb C^\times/(z\sim3z)$・$\mathbb C/(z\sim-z)$・$\mathbb C/(\mathbb Z+i\mathbb Z)$ | 代表の範囲（円環 $1\le\lvert z\rvert<3$・半平面・四角）と、できる図形（トーラス・円すいの形・トーラス）。$z\mapsto z^2$ が $\mathbb C/\pm$ を平面にする |
| $\mathbb{CP}^1=(\mathbb C^2\setminus\{0\})/\mathbb C^\times$、$[z:w]$ の等しさ | $[1:i]=[i:-1]$ 真。球面の点への写し |
| 小数部分の集合 $\{[\frac{3n}7]\mid n\in\mathbb N\}\subset\mathbb R/\mathbb Z$ | 7 個。無理数なら無限個（ちゅう密は定理として） |
| 生成 $\langle6,10,15\rangle_{\mathbb Z}=\mathbb Z$・$\langle4,6\rangle=2\mathbb Z$ | 真 |
| 整数を自然数の組の商で作る $(a,b)\sim(c,d)\iff a+d=b+c$ の上の足し算・掛け算、有理数を $(p,q)\sim(r,s)\iff ps=qr$ で | 代表によらないことの確かめ・$[(1,3)]$ は $-2$ |
| 商からの写像 $F:\mathbb R^2/\mathbb Z^2\to\mathbb R$, $F([x,y])=\sin2\pi x+\cos2\pi y$ | well-defined。$F([x,y])=x$ は反例つきで違う |
| $\exists t\in\mathbb R,\ x=\tanh t$・$\varphi(\frac13)$（$\varphi$ は決めた写像）・格子の点 | 定義どおり |
どれも、図と、真と偽の対の行で。

同じころに動いている担当（ぶつからないように、読みと中身は担当ごとの**新しいファイル**に置き、並びへの追加は 1 行にする）: ブロック行列の形の推論と、区切りの違う積（tb1）／添字つきテンソルの値（土台）（tn1）／テンソルの階数・分解・超行列式（tk1）／縮約の順とテンソルネットワークの図（tc1）／テンソル場・計量・接続・曲率・主軸（tf1）／テンソルの応用（量子の分割・応力・注意の重み）（ta1）／共有する添字の平面の費用と、数論的テンソル幾何・p 進の大きさ（tg1）／テンソルの見せ方（成分の格子・断面・寄与・2 枚の行列の混ぜ方）（tv1）／集合の書き方の残り（se1）／数の集合と商の書き方の残り（nq1）／複素数・四元数・高い次元の宣言の残り（cx7）／細かい記法の残り（2 つの番号の漸化式・微分の作用素の行・離散フーリエ変換）（nt2）／検算: 数論・群・環・体・多項式（qa9）／検算: 微分方程式・漸化式・確率・統計（q10）／検算: 複素解析・級数・特殊関数・厳密値（q11）／検算: 微分・ベクトル解析・微分形式・外積代数（q12）／式の値の計算（eval）の無駄を減らす（全ビット同じ）（pf1）／写像の図の検査（mp1）／位相の残り（tp7）／関数の空間（fs3）／自由に決めた演算（op7）／確率の残り（pr2）／微分の残り（de5）／立体の細い穴（th1）／検算 4 本（qa5〜qa8）。複素数の宣言・範囲で動かした影（`core/src/declare*`・`core/src/shadow.rs`・`core/src/complex_shadow/`）と、画面の［計測］・［通過範囲］のまわり（`App.svelte`・`NdMode.svelte`・`Viewer.ts`）は本体で作っているので触らない。

# 始め方
`git fetch origin && git checkout -b claude/nq1 origin/claude/nq1`（この指示のファイルだけを足した枝。最後に docs/fix-nq1.md を消してから終わる）
まず docs/cloud-notes.md を全部読み、「共通の決まり」に従う。直す前に、どの行が今どう答えるかを自分で流して確かめる（もう直っている行もあるはず）。

# 守ること
- 行を 1 つずつ見分けて答えを返さない。**土台を足して、同じ形の行がまとめて通る**ようにする。名前・式・変数・次元を変えた自分の例を、正しい主張と間違った主張の対で 15 以上足す。
- 優先の順: 間違った値・真偽 → 読めない行 → 見せ方。答えは手計算か別の方法で確かめる。
- 決められないものを「真」「偽」「0」「空」と言わない。何が足りないかを書いて断る。近似は近似と書く。
- 新しい名前の命令を足しても、教科書の定義の式をそのまま書いた行で同じ答えになること。
- 今正しく答えている行の答えを変えない（`…_right` のテストと、`core/examples/row_digest.rs` で前後を比べる）。
- 数に上限を付けない（時間の守りだけ）。時計に頼るテストを書かない。スライダーを動かしたときに説明の行の数が変わって下が揺れないようにする。
- core の組み立ては 1 つずつ（先に `cargo build --profile fasttest --lib`）。始めから落ちているテストは直さず、名前だけ報告に書く。最後に core の全体のテストを 1 回流す。
- 1 まとまりごとにコミットし、push する。push してよいのは claude/nq1 だけ。マージ・PR・issue・コメントはしない。
- README の対応する所を直す。最後のコミットの本文に、できたこと（直った行の数と残りの数）・テストの結果・残りと理由・画面で確かめる式を書く。
- 途中のコミットを push するときは、コミットの題の終わりに ` [skip ci]` を付ける（たくさんの担当が動くので、CI の順番待ちを減らす）。**最後の 1 回だけ付けずに push** する。その前に、既定の枝でなく `origin/claude/nq1` に push しているかを確かめる。
- 仕事が一通り終わっても時間があれば、同じ範囲で自分の例を増やして弱い所を探し、直してよい（上限は 6 時間ほど）。

## 途中の様子（2026-12-28 21:20 JST、いったん停止）

### できたこと

- 土台 `core/src/views/quotient/sheet.rs` と `sheet/`（change・space・map・plane・torsion・pairs・spans・shapes・picture）。`generic::install` から 1 回だけ呼ぶ
- web の読み `web/src/lib/numberQuotients.ts` とキーの長押し、README の項「商の間の写像と、ℂ の商・位数・組から作る数」
- 上の表の行は、手元の確かめで、ほぼ全部が正しく答える（始めは約半分が誤り）
- ついでに直した既存の誤り: `algebra/rewrite.rs` の `substitute`。括弧の無い引数 `sin 2 pi x` に値を入れると、`sin(2π)·値` と読まれていた
- 通ったテスト（最適化なしの組み立て）: number_quotients 16・quotient_classes・class_arithmetic・integer_quotients・quotient_keys。web は numberQuotients と keyboardCoverage

### まだ確かめていないこと（次にすること。この順）

1. fasttest で組み立て（`CARGO_INCREMENTAL=0`。増分つきや 2 つ重ねるとメモリ不足で落ちた。8〜14 分）
2. `row_digest` で、始め（`988bdc5c`）と今の答えを比べる。**今正しい行の答えが変わっていないことは、まだ全体では見ていない**（始めの控えは、容器と一緒に消えていれば取り直す。時間で変わる行は、始めの版を 2 回流して見分ける）
3. core の全体のテスト（`--lib` と `--test '*'` に分ける）
4. web: `npm run wasm -- --fast`・`npm run check`・`npm test`（wasm の無い状態では classText・latexCatalog・latexOperators・wasmNames だけ落ちた。wasm を作って確かめる）
5. Chrome で絵を見る: `\mathbb C^\times/(z\sim 3z)`、`\mathbb C/(z\sim -z)`、`f([a])=[5a]`、`F([x,y])`、`\mathbb{CP}^1`、`\{[3n/7]\}`、`(\mathbb N\times\mathbb N)/\sim`
6. README に足す: 番号の範囲が有限の類の集まり、ℂ/{1,i,−1,−i}、値の決まらない点のある写像、比の類の上の写像
7. `docs/nq1-work/` とこのファイルを消し、最後のコミット（` [skip ci]` なし）

### 残すもの（この仕事の外か、決められないもの）

3 つ以上の引数の gcd、⊕、ℂ²/(p∼−p)、ℂ^×/ℝ_{>0}、丸括弧の斉次座標 (1:i)、`z∼w⇔w=±z` だけの行（始めから誤り）、1 次式でない円の写像のうち巻き付く数が ±1 のものの単射（決められないと言う）

### 台本

`docs/nq1-work/`（途中だけ置く）: 例の表 `a.tex`（上の表）・`b`・`d`・`g`・`k`、LaTeX をエンジンの文に直す `conv.mjs`、答えを並べる `run.sh ファイル.tex`（中の道は、置き場所に合わせて直す）

# 続きから始めるときの追記（2026-12-29）
- 最初に `git fetch origin` と `git merge origin/integ-1229e` で本体の新しい版を取り込み、ぶつかった所は両方の働きが残るように合わせてから始める（本体で名前や作りが変わっていれば、本体の作りに合わせる）。`git log` で自分の前の続きを確かめる。
- **一番大事な確かめ**: 足した分野ごとに、(1) 短い書き方、(2) 教科書の定義の式そのまま（∀・∃・Σ・∫・場合分けのまま）、(3) 名前・次元・数を変えた例、の 3 通りが同じ答えになること。真の行と偽の行を必ず対にし、テストに入れる。手本は `core/tests/written_out.rs`。
- 仕上げのコミットの本文に、この 3 通りで何行確かめ、何行が答えられなかったか（とその理由）を書く。
