あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の実装の担当です。

# 仕事
文書 33 の **TS2 ε–δ の対話の絵** と、文書 31 の **LF5 反例と証拠の絵**。2 つは同じ部品を使うので、続けて 1 人で作る。順は、①証拠の値 `explain`・形の見分け・入口 `views/evidence.rs`、②TS2 の絵と ⚙、③LF5 の残りの形（1 変数の不等式・数直線・平面の点）。③の途中で終わってもよいが、①②は最後まで仕上げる。
触るのは core/src/judge.rs（証拠を返す所だけ）・core/src/views/evidence*（新）・core/src/views/neighborhood*・画面の ⚙ の部品。量化の消し方（core/src/logic）・`judge/build.rs`・所属（belongs.rs）・claim/sets.rs・views/set_of_sets は、ほかの担当が直しているので変えない。judge.rs の中も、ほかの担当が小さく足しているので、関数の並べ替えや整形はしない。

# 始め方
`git fetch origin && git checkout -b claude/ts2 origin/claude/ts2`（この指示のファイルだけを足した枝。最後に docs/fix-ts2.md を消してから終わる）
まず docs/cloud-notes.md を全部読み、「共通の決まり」に従ってください。次に docs/plan-textbook-input.md（文書 33）の 0〜2 章と TS1〜TS7 の章、docs/plan-foundation.md（文書 31）の LF4・LF5 の章、docs/ui-layout.md、触る所のコードと、その頭の説明を読む。

# 進め方
1. 下の「下調べ」は、少し前の版で試した結果。行の番号はずれているので、名前で探す。答えの値は手計算で確かめ直してから使う。
2. 1 件ごとに、テストを先に書く。名前・数・向き・開閉を変えた例を入れ、真の例と同じ数だけ偽の例を入れる。文字列を 1 つずつ見分けて答えを返す直し方はしない。
3. 途中までの調べで「真」「偽」と言わない。
4. **スイッチを押した前後・スライダーを動かしている間に、ほかの物の位置が変わらない**こと（docs/ui-layout.md）。Chrome で前後の位置を測って比べる。
5. 図は、開いてすぐ何の図か分かり、つかんで・スライダーで・▶ で動かせるものに。文字や線の重なりが無いか、絵を撮って自分で見る。幅 390 の画面でも見る。
6. 1 件終わるごとにコミットし、3 件ごとに一度 push する。始めから落ちているテストは直さず、名前だけ報告に書く。

# 先に 1 つ直す（TS2 で定義のままの行を書くのに要る）
$\sup\{\delta>0\mid\forall x\,(0<\lvert x-2\rvert<\delta\Rightarrow\lvert x^2-4\rvert<\frac12)\}$ や $\{d>0\mid\dots\}$: 縦棒の左の不等式の範囲（$\delta>0$・$0<d\le1$・$n\ge3$）が、集合の中で読めない。`latex.ts` の `comparedRange`（∀・∃ だけに効く）と同じ読みを、内包の左にも。

# 大事なこと
- **ε と δ を定義どおりに書いた文でも、$\operatorname{Cont}(f,2)$ のように名前を付けた文でも、極限の行の ⚙「ε と δ」でも、同じ δ・同じ絵になる**こと。写して 2 つ目を作らず、`neighborhood` の部品を引数を取る形に直して使う
- 答えの文（成り立つ・成り立たない）は、⚙ の前後で変わらない
- 名前（$\varepsilon$・$\delta$・$x$）は何でもよい。$<$ と $\le$、$\lvert L-R\rvert$ と $\lvert R-L\rvert$ のどちらでもよい

# 下調べ
## 1. TS2 と LF5 で共有する部品（先に 1 人が作る）

**今あるもの**
- ⚙「ε と δ」= `core/src/views/neighborhood.rs`（入口 38 `row`、行の読み 95 `read`、1 変数の絵 309〜460 `One`、帯 470 `draw_band`、幅 496 `draw_reach`、曲線 511 `trace`）。使える最大の $\delta$ の探し方と区間演算の証明は `neighborhood/delta.rs`（`Search::side`・`covered`）、数列は `sequence.rs`（`least`）、2 変数は `plane.rs`、一様は `uniform.rs`
- これは**極限・関数・数列の行だけ**に出る。$\forall\varepsilon\exists\delta$ の文の行には出ない（画面の `web/src/lib/views/neighborhoodRow.ts` 19 `neighborhoodKind`、エンジンの `read` のどちらも受けない）
- 判定は `core/src/judge.rs`: 45 `statement_row` → 63 `statement` → 172 `decide` → 132 `report`。証拠は 405 `evidence` が**文字の並び** `Vec<(String, String)>` で返す。数・範囲・中身の文は捨てている

**足りないこと**: 証拠を値で返す形。今の証拠は、外側から続く**同じ向き**の量化だけ。だから偽の $\forall\varepsilon\exists\delta\forall x$ は「反例 ε = 1」で止まり、どの $x$ が外れるかを返さない。

**作るもの 1: 証拠の値**（`judge.rs` に足す。答えの文は変えない）

```rust
pub(crate) enum Given { Exact(Expr), Near(f64), Set(SetE) }
pub(crate) struct Step { pub exists: bool, pub var: String, pub range: Option<SetE>, pub value: Option<Given> }
pub(crate) struct Evidence { pub truth: bool, pub steps: Vec<Step>, pub body: Formula /* 値を入れた後の、量化の無い中身 */ }
/// `fixed`: 利用者が決めた値（ε の棒）。残りの量化は、答えの側が選ぶ
pub(crate) fn explain(f: &Formula, params: &Params, fixed: &[(String, f64)]) -> Option<Evidence>;
```

- 中身は `evidence`・`first_value`・`put` の組み替え。`evidence` は `explain` の結果を文字にするだけにする
- `Near` の値は、近い分数（$1$・$-\frac12$）を試して `attempt` で確かめ、合えば `Exact` に。今は $\forall x\ x^2>2x-1$ の反例が「x ≈ 1」、$x^2$ の単射の反例が「b ≈ −1」と出る
- `decide` の結果を（文・スライダーの値・定義）の鍵で 1 つ覚える。絵と答えで 2 回計算しないため（$\sin\frac1x$ の文は 1 回 480 ms、距離の三角不等式は 4,130 ms かかった）

**作るもの 2: 文の形の見分け** `views/evidence/shape.rs`（純粋な関数。名前に頼らない）

| 形 | 条件 | 描く道 |
|---|---|---|
| 近づく | 中身が $G\Rightarrow\lvert L-R\rvert<\varepsilon$、$G$ に $\lvert x-a\rvert<\delta$（$0<$ が付いてもよい）、$\varepsilon$ と $\delta$ は量化かスライダー | `neighborhood` の `One` |
| 番号 | $\forall n\ge N$ と $\lvert a_n-L\rvert<\varepsilon$ | `sequence::draw` |
| 2 点 | $\lvert x-y\rvert<\delta\Rightarrow\lvert f(x)-f(y)\rvert<\varepsilon$ | `uniform::continuity` の部品 |
| 1 変数の不等式 | 残りの変数 1 つ、中身が $l(x)\mathrel{\square}r(x)$ | 2 本の曲線と、反例・証拠の点 |
| 1 変数の集合 | 中身が所属だけ（$p\in S$ など） | 数直線の点 |
| 平面の点 | $v\in\mathbb R^2$ か、実数 2 つ | 平面の点と、条件の領域 |
| ほか（整数・表・集合） | | 絵は無し。値を注に |

- 絶対値の中の $L-R$ の順、$\varepsilon$・$\delta$ の名前、$<$ と $\le$、$\lvert x-0\rvert=\lvert x\rvert$ に左右されないこと
- $\operatorname{Cont}(f,2)$ のような名前つきの文は、行を読む前にもう展開されている（`generic::open` が先。`generic::stated()` で見分ける）ので、特別な扱いは要らない

**作るもの 3: 入口** `core/src/views/evidence.rs`
- `views/mod.rs` の `SHAPES`（153 行〜）の `neighborhood` のすぐ後に `("evidence", evidence::row)`。⚙ `evon` が切ってあれば、字を見ただけで `Shaped::No`
- 返すのは `Shaped::Over(scene)`。答えの文は今までの道が書くので、スイッチの前後で変わらない（`Shaped::Scene` にすると、`value_logic::finite::statement` が先に答える文で種類の文が変わりうる）
- `neighborhood` の中の `One`・`Band`・`draw_band`・`draw_reach`・`trace`・`sequence::draw` を `pub(super)` から `pub(in crate::views)` へ。`One` は ⚙ の値（`nbeps` など）を読むので、$\varepsilon$ と $\delta$ を引数で渡す形に直す。**写して 2 つ目を作らない**

**分担**: 値はエンジン（`explain`）、座標もエンジン（`Scene`）、画面は `sceneLayer.ts` が今のまま描く。画面で新しく要るのは ⚙ の部品と行の見分けだけ。

## 2. TS2: ε–δ の対話の絵

**触る所**
- `core/src/judge.rs`、`core/src/views/evidence.rs`（新）、`core/src/views/evidence/shape.rs`（新）、`core/src/views/neighborhood.rs`・`neighborhood/{delta,sequence,uniform}.rs`、`core/src/views/mod.rs`（mod の行と `SHAPES`）
- `web/src/lib/views/evidenceRow.ts`・`EvidenceSettings.svelte`（新。`neighborhoodRow.ts`・`NeighborhoodSettings.svelte` を手本に）、`features.ts`（17 の表と 95 の switch）、`panels.ts`（84 の表。`neighborhood` のすぐ下）、`samples/views/evidence.ts` と `samples/views/index.ts`
- 行の見分けは、LaTeX に `\forall`・`\exists` があるか、種類の文が `App.svelte` 3435 の `STATEMENT_KIND` に合うか。`STATEMENT_KIND` は `evidenceRow.ts` へ移して共有。名前だけの行は種類の文でしか分からない

**画面の案**（⚙ を開いた所。上から順に固定）

```
 式 3   ∀ε>0 ∃δ>0 ∀x (0<|x−2|<δ ⇒ |x²−4|<ε)          [⚙]
 ┌ 見た目 ────────────────────────────┐
 │ [✓] 証拠・反例を図に出す                         │ ← いちばん上。押しても動かない
 │  ε  ──●─────────  0.5                       │
 │  δ  (•) 使える最大   ( ) 自分で選ぶ              │ ← 入れたときだけ、下に出る
 │     ─────●──────  0.12                      │ ← 「使える最大」のときは薄く、場所は残す
 └──────────────────────────────┘
 図:   L+ε ┄┄┄┄┄┄╱┄┄┄   横の帯（ε）と縦の帯（δ）
        L  ────●╱────   帯に入る曲線は濃く
       L−ε ┄┄┄╱┄┄┄┄┄   外れる点は赤い点
              |←δ→|
 式の下: 成り立つ（真）
        ε = 0.5 のとき、使える最大の δ = 0.12132（区間演算で確かめました）
```

- 偽の文: $\varepsilon$ の初めの値は反例の値（$\varepsilon=1$ など）。どの $\delta$ でも外れる点を、$a$ へ近づく並びで赤く出す（`One::scene` の `failed` の枝がもうある）
- $\delta$ を自分で選んで外れたとき: $\lvert x-a\rvert<\delta$ の中の外れる点を 1 つと「$x=2.125$ で $0.5156\ge0.5$」
- $\varepsilon$・$\delta$ がスライダーの行なら、棒はそのスライダーの値を見せるだけにし、つかんだ点は `Write::Param` で書く
- 注の行数は、式の下の説明の欄の中で変わる。⚙ を開いている間は縮まない（`ExpressionItem.svelte` 1246〜1262 の `statusMin`）。$\varepsilon$ の棒は ⚙ の中にだけ置き、式の下に置かない
- $a$ が無い文（$\operatorname{UC}(f)$）は「調べる区間」が要る。`RANGE_ENDS` を使い回す

**テストの例と手計算の答え**（1・2・3・6 は `view_neighborhood.rs` に同じ値の極限の行のテストがある。文の行でも同じになること）

| # | 文 | $\varepsilon$ | 答え |
|---|---|---|---|
| 1 | $x\to2$, $x^2\to4$ | 0.5 | $\delta=\sqrt{4.5}-2=0.121320$ |
| 2 | $x\to1$, $\frac1x\to1$ | 0.5 | $\delta=\frac13$（左で決まる。右は 1 まで） |
| 3 | $x\to0$, $\sin x\to0$ | 0.5 | $\delta=\frac\pi6=0.523599$ |
| 4 | $x\to2$, $x^2\to4$ | 1.5 | $\delta=\sqrt{5.5}-2=0.345208$ |
| 5 | $x\to0$, $x\sin\frac1x\to0$ | 0.5 | $\frac{\sin u}u=\frac12$ の $u=1.895494$ で $\delta=\frac1u=0.527567$ |
| 6 | $x\to1$, $2x\to2$ | 0.5 | $\delta=\frac14$ |
| 7 | $x\to2$, $x^2\to5$（偽） | 1 | どの $\delta$ でも外れる。外れるのは**左だけ**（$x<2$ で $5-x^2>1$） |
| 8 | $H(x)\to1$（$x\ge0$ で 1、$x<0$ で 0。偽） | 1 | 左だけ外れる。右はどの $\delta$ でもよい |
| 9 | $\frac n{n+1}\to1$ | 0.1 | $\frac1{n+1}<0.1$ なので $N=10$ |
| 10 | $\varepsilon=0.5$・$\delta=0.2$ のスライダーで $x^2\to4$（偽） | 0.5 | 反例 $x=\frac{17}8$: $\lvert\frac{289}{64}-4\rvert=\frac{33}{64}=0.515625$（試した答えと同じ） |
| 11 | $[0,1]$ の上の $x^2$ の一様連続 | 0.5 | $2\delta-\delta^2=0.5$ から $\delta=1-\frac1{\sqrt2}=0.292893$ |

判定だけなら、1〜10 の形の文は今も正しく答える（試したのは 1・2 と同じ形・3・5・7・8・9・10 の文としての真偽）。最大の $\delta$ を定義で書いた $\sup\{d\mid d>0\land\forall x(\dots)\}$ は、$x^2$ で 0.12132 が出るが 0.5 秒かかり、$\sin$ では「範囲の中に見つかりません」になる。だから絵の $\delta$ は `delta.rs` から出す。

**落とし穴**
- `Reach::Upto` の証明は「開いた幅の中なら帯の中」。$\le\varepsilon$ の文では、最大の $\delta$ の端の扱いが変わる
- `One::ways` は両側。$\forall x\in(0,1)$ のように範囲のある文は、範囲の外の点を外れる点に数えない（`uniform.rs` の `Domain` を使う）
- 中身に `\varepsilon` が 2 回出る文（$<\frac\varepsilon2$）は「近づく」の形にしない
- 座標系を選んだ行に重ねる絵があると誤りになる（`lib.rs` 3262）。文の行で座標系を選べるなら、スイッチで誤りに変わる

## 3. LF5: 反例と証拠の絵（TS2 の残りの形）

**触る所**: TS2 と同じ `evidence.rs`。形ごとに `views/evidence/{curves,line,plane}.rs`。

**画面の案**

```
 ∀x x² > 2x−1        成り立たない（偽）。反例: x = 1
 図:  ╲      ╱╱       左辺と右辺の 2 本の曲線（凡例「左辺」「右辺」）
       ╲    ╱╱        反例の x に縦の点線、2 つの値に点
        ╲__●╱         札「x = 1: 1 > 1 は成り立たない」
 ∀v∈ℝ² (‖v‖≤1 ⇒ v₁+v₂≤1)   図: 円板（前提）と半平面（結論）、反例の点
```

- 真の $\forall$ には証拠の点が無い。2 本の曲線だけを描き、「全部で成り立つので、反例はありません」と書く
- 平面の偽の文は、今は反例の値を出さないことがある（下の 9・10）。`points()`（judge.rs 362）の候補が 0・±1・½ だけのため。$\bigl(\frac35,\frac45\bigr)$ のような点と、成分ごとに `witness` を順に解く道を足す

**テストの例**（1〜8 は試した答えが手計算と合う。9・10 は、今は値が出ない）

| # | 文 | 答えと絵の点 |
|---|---|---|
| 1 | $\forall x\ x^2\ge2x-1$ | 真。$(x-1)^2\ge0$。点なし |
| 2 | $\forall x\ x^2>2x-1$ | 偽。$x=1$（今は「≈ 1」） |
| 3 | $\forall x\in[0,1]\ x(1-x)<\frac14$ | 偽。$x=\frac12$ |
| 4 | $\exists x\ x^2=2$ | 真。$x=\pm\sqrt2$ のどちらか（今は $-1.414214$） |
| 5 | $\forall x,y\ (x^2+y^2\le1\Rightarrow x+y\le1)$ | 偽。$(\frac12,\frac35)$: $0.61\le1$、和 $1.1$ |
| 6 | $\operatorname{Open}([0,1))$ | 偽。$p=0$（左の $-\frac r2$ が外） |
| 7 | $\operatorname{Dense}(\mathbb Z)$ | 偽。$a=\frac12$, $r=\frac12$ |
| 8 | $(0,1)\cup(2,3)$ が凸 | 偽。$\frac12$ と $\frac52$ の中点 $\frac32$ |
| 9 | $\forall v\in\mathbb R^2\ (\lVert v\rVert\le1\Rightarrow v_1+v_2\le1)$ | 偽。例 $(\frac35,\frac45)$ で $\frac75$ |
| 10 | $\forall x\ x\sin x\le3$ | 偽。例 $x=\frac{5\pi}2$ で $7.854$ |

push するのは claude/ts2 だけ。記録は 文書 33 の「TS2」と文書 31 の「LF5」の行と、それぞれの記録の節に書く。README の該当する節・サンプル・キーボードの入れ口も足す。core の全体のテスト・`npm run check`・`npm test` を最後に流し、結果を見るまで返事を終えず、最後に、作ったもの・テストの数・残したものと理由・流していないものを短く報告してください。
