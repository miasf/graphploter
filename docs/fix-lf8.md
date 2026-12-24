あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の実装の担当です。

# 仕事
文書 31（docs/plan-foundation.md）の **LF8 定義の棚**。分野ごとの数学の定義を、**定義の行だけ**で 40 個以上、開いて書き換えられるサンプルにする。途中で見つけた「定義どおりに書いたのに読めない・決められない・誤る」ものは、原因を 1 つずつ分け、一般の形で直せるものは直す。
触るのは web/src/lib/samples/views/definitions.ts（新）・samples/views/index.ts・README.md・core/tests/data/definitions.tsv（新）・core/tests/named_statements.rs。エンジンの直しは core/src/generic/（名前つきの文・引数）に限り、小さく。core/src/judge・logic は漸化式の担当と ε–δ の担当、core/src/claim は積分の担当、views/algebra.rs は BA2 の担当が直しているので変えない（そこが原因なら、原因の行を添えて報告し、issue にせず文書 31 の記録に並べる）。

# 始め方
`git fetch origin && git checkout -b claude/lf8 origin/claude/lf8`（この指示のファイルだけを足した枝。最後に docs/fix-lf8.md を消してから終わる）
まず docs/cloud-notes.md を全部読み、「共通の決まり」に従ってください。次に docs/plan-foundation.md（文書 31）の 0〜2 章と LF2・LF8 の章、docs/plan-general-arguments.md があればその GA7、docs/ui-layout.md、触る所のコードと、その頭の説明を読む。

# 進め方
1. 下の「下調べ」は、少し前の版で試した結果。行の番号はずれているので、名前で探す。答えの値は手計算で確かめ直してから使う。
2. 1 件ごとに、テストを先に書く。名前・数・向き・開閉を変えた例を入れ、真の例と同じ数だけ偽の例を入れる。文字列を 1 つずつ見分けて答えを返す直し方はしない。
3. 途中までの調べで「真」「偽」と言わない。
4. **スイッチを押した前後・スライダーを動かしている間に、ほかの物の位置が変わらない**こと（docs/ui-layout.md）。Chrome で前後の位置を測って比べる。
5. 図は、開いてすぐ何の図か分かり、つかんで・スライダーで・▶ で動かせるものに。文字や線の重なりが無いか、絵を撮って自分で見る。幅 390 の画面でも見る。
6. 1 件終わるごとにコミットし、3 件ごとに一度 push する。始めから落ちているテストは直さず、名前だけ報告に書く。

# 大事なこと
- 1 つのサンプル = 定義の行 1 つ・真の例 1 行・偽の例 1 行（偽の例は、反例が出るもの）。題は、初めて見る人が読んで面白いと思う文に
- 分野: 微分積分（連続・極限・微分・一様連続・リプシッツ・有界変動でない例など）・数列・関数の性質・集合と位相・線形代数・代数（演算を引数で渡す）・整数・確率（離散）・順序と同値関係
- 足す候補（まだ試していない）: 有界関数・単調減少・区間への全射・最大元・上極限の点・同値関係・半順序・全順序・直交・固有ベクトル・正規直交・素数・完全数・全微分・コンパクト（数直線の有界閉集合として）
- 同じ定義を、名前を付けずに量化のまま直に書いた行でも、同じ答えになることをテストに入れる
- 名前の注意: \operatorname{Bd} は境界と読まれる。\operatorname{Open}・Inj・Cont は大丈夫

# 下調べ
## 8. LF8: 定義の棚

**エンジンを触らずに動くと試せた定義 35 個**（どれも真偽が手計算と合う）:
Cont・Lim・Der・UC・Lip・Inj・Surj・Inc・Even・Per・Cvx・Fix・Conv（数列）・Cauchy・Unif・Bdd・UB・IsSup・Open・Dense・Acc・Conn（凸）・Div・Pr・Cop・Sym・PD・Ind・Orth・Lin・Assoc・Comm・Hom・Metr・Gr

- 目標の 40 個まであと少し。足す候補（未確認）: 有界関数・単調減少・像の全射（区間へ）・最大元・下極限の点・同値関係・半順序・全順序・可算でない例は不可・直交・固有ベクトル・正規直交
- 動かないもの: 事象の独立 Indep（P0-4）、孤立点（決められない）、反射・推移を記号 $\sim$ で渡す形、$\{2,\dots,n-1\}$ を使う素数の定義（$d\mid n\Rightarrow d=1\lor d=n$ なら動く）、開集合族を使う位相
- 名前の注意: `\operatorname{Bd}` は境界 $\partial$ と読まれ、文の定義にならない。`\operatorname{Open}`・`Inj`・`Cont` は大丈夫

**触る所**: `web/src/lib/samples/views/definitions.ts`（新。分野ごとの欄）、`samples/views/index.ts`、`README.md`、`core/tests/data/definitions.tsv`（新。`statements.tsv` と同じ 5 列）と `core/tests/named_statements.rs`。棚の画面はサンプルの棚（`SampleBrowser.svelte`）を使い、新しい画面を作らない。1 つのサンプル = 定義の行 1 つ、真の例 1 行、偽の例 1 行。

**テストの例 10 個**: `Inj(x³)` 真・`Inj(x²)` 偽（$1,-1$）・`Surj(x³−x)` 真・`Cvx(x³)` 偽・`Lip(3x+1,2)` 偽・`UC(x²)` 偽・`IsSup((0,1),2)` 偽・`Der(|x|,0,1)` 偽・`PD((1,2;2,1))` 偽（$(1,-1)$ で $-2$）・`Cop(4,6)` 偽

push するのは claude/lf8 だけ。記録は 文書 31 の「LF8」の行と記録の節に書く。README の該当する節・サンプル・キーボードの入れ口も足す。core の全体のテスト・`npm run check`・`npm test` を最後に流し、結果を見るまで返事を終えず、最後に、作ったもの・テストの数・残したものと理由・流していないものを短く報告してください。
