# 計画: 解析（近似値の表示・方向微分・多変数の極限）

文書 2（`docs/plan-roadmap.md`）。式の横に値を出す（Desmos のように）、方向微分 $D_{\mathbf u} f$、多変数の極限と、
広義積分・級数の収束・発散の判定を、1 ステップずつ（1 ステップ = 1 PR）の指示書にする。
ステップの名前は、近似値の表示が **V0〜V1**、方向微分が **W0〜W2**、極限が **X0〜X7**（X5〜X7 は、3 章を決めたときの利用者の要望で足した）。
各ステップの「担当」は `docs/agent-tiers.md` の段階。各ステップの「実装の土台」は、関数の形・データの形・処理の流れの下書き。
**土台は出発点で、命令ではない**。コードを読んで合わない所があれば直してよく、そのときは 0 章の表に「計画との違い」を書く。

**この文書の芯**: 数値で言えることと言えないことを分ける。

- 値は**近似値**として出す（f64）。厳密値はやらない（利用者が将来、自分でアルゴリズムを作る。7 章）。ただし、後で厳密値を足せる形にしておく（2.2）
- 極限は、数値では「**存在しない**」（違う値に近づく 2 つの経路）は示せるが、「**存在する**」とは言えない。言葉は 2.3 の表に決める

## 0. 進み具合（実装の記録）

| ステップ | 状態 | メモ（計画との違い） |
|---|---|---|
| V0 | 済み（2026-12-01） | `core/src/value.rs`（`Approx`・`Shown`・`Shape`・`Values`・`of_exprs`・`real`・`flatten`・`remember`・`take`）、`equation.rs` の `compile_with` の最後（`= ` の無い 1 つの式を覚える）、`expand.rs` の `NUMERIC`・`numeric_used`・`mark_numeric`（定積分・極限・∞ までの和で立てる）、`diff.rs` の `numeric_partial`（表の無い関数の差分の導関数で立てる）、`lib.rs` の `MeshResult::values`（2.5 の並び。射影し直す `Shape` にも持たせた）、`core/tests/values.rs`（10 個）。計画との違い: (1) 式を覚えるのは `compile_chains` ではなく `compile_with` の最後（`compile_chains` は集合・∃・ker などの中からも呼ばれ、内部の式を拾ってしまうため）。`±` の行は 2 つの値のリスト、定義の行（`v = (1, 2)` など）は値を出さない。(2) 定数かどうかは「範囲で重ねるパラメータを除いたパラメータだけでコンパイルできるか」で決める（座標・媒介変数の名前の一覧は見ない）。(3) `10^(-50)` は、整数乗が `powi`（2 乗の繰り返し）なので相対 $5 \times 10^{-15}$ ずれる（計画の $10^{-15}$ に届かない）。計算の道は描画の速さとビットの一致に関わるので変えず、テストは $10^{-14}$ にした。(4) 組のリスト `[(1,2),(3,4)]` だけの行は今は描けない（誤り）ので、テストは組の中のリスト `([1,2], 3)` で確かめた。(5) 常微分方程式の解を定数の式で使う道が今は無いので、常微分方程式では印を立てない。(6) 画面（`plot.worker.ts`・`types.ts` の `ShownValue`）は V1 でつなぐ |
| V1 | 済み（2026-12-01） | `web/src/lib/valueText.ts`（`formatNumber`・`formatApprox`・`formatComplex`・`valueText`・`shownValue`）、`valueText.test.ts`（`npm test` に追加。計画の表の 13 行 + 書式・並びの読み取り）、`types.ts` の `ShownValue`（`PlotItem.value`・`PlotResponse.value`）、`plot.worker.ts`（`r.values()` を読んで返す）、`App.svelte`、`ExpressionItem.svelte`（右下の `<output class="value">`）、README「値の表示」。計画との違い: (1) 値の欄は、厳密値が見つかった行（`item.exact` が found・guess）では出さない（`ExactValue.svelte` が近似値を持つため。見つからない・計算中・存在しないときは出す）。(2) 「=」か「≈」は 10 桁で決め、押して 17 桁にしても記号は変えない（計画の表の「$\sqrt2$ を押した後 `≈ 1.4142135623730951`」）。(3) 17 桁は `toPrecision(17)` ではなく `String(v)` の最短の表し方（`0.1` が `0.10000000000000001` にならない）。そのため `ExactValue.svelte` の 17 桁の近似値も同じ書き方になった。(4) 長押し（0.5 秒）でコピー、押すと桁の切り替え（`pointerdown` の打ち時間で決める）。(5) 「値が表示範囲の外なので、見えません」は、エンジンの f64 の値（実数 1 つ）と縦の表示範囲（`domain.zmin`〜`zmax`）で決める（`10^{50}` でも正しい。以前は f32 の頂点から読んでいた）。頂点の座標から値を読む `finiteHeights`・`formatValue`・`complexPointText` は消した。(6) 複素平面の点は、値があれば説明の行に位置を出さず（右下の値に任せる）、値が無く曲線でもないときだけ「(表示範囲の外か、値が計算できません)」。曲線（`e^{it}` など）は今までの「点」。(7) 極限のパネル（`limitNumber`）は同じ書式（`formatNumber`）。無限大は今までどおり `+∞`・`−∞`。積分の図の下の `formatValue`（6 桁）は値の欄ではないので、そのまま |
| W0 | 済み（2026-12-04、コミット: 2f1fe32） | `web/src/lib/latex.ts` の `directional`・`isTupleText`（`D_{\mathbf u}`・`D_{\vec u}`・`D_{\boldsymbol u}`・`D_{(1,2)}` → ` @ddir(U) `、直後が「1 文字の名前 + 括弧の引数 2〜3 個」なら `@at(@ddir(U) f,x,a,y,b)`）、`parser.rs` の `OpKind::Directed`（`ddir`）、`expand.rs` の `directional`、`core/tests/directional.rs`（5 個）、`latex.test.ts`（15 行。`D_n`・`D_{u}`・`D_{n+1}`・`D_{1,2}`・`D_{(n)}` が今のままも）、README「方向微分」。計画との違い: (1) `parser.rs` は `Binder` を広げず、新しい種類 `OpKind::Directed` にした（`Expr::Op { op: "ddir", args: [向き, 中身] }`）。(2) 微分は `diff` でなく `diff_n_marked`（`@diff` と同じ。折れ目の印が付き、`@at` の `check_kinks_at` が効く）。(3) 向きの長さが 1 から 4 ulp 以内なら単位ベクトルとして割らず、説明も出さない（$(0.6, 0.8)$ の長さが 1 から 1 ulp ずれるため）。成分にスライダー・座標を含む向きは長さを式のまま割り、説明は常に出す。(4) 中身が組（ベクトル場）なら「スカラーの式（関数）に使ってください」の誤り。(5) 厳密値の道（`exact/convert.rs`）は `@ddir` を知らず、点での値は近似値だけ（`debug-log.md` に書いた）。(6) 点での値にする関数の名前は 1 文字なら何でもよく、`x`・`y`・`z` も除いていない（`D_{(1,1)} x(1,2)` は `@at` になる） |
| W1 | 済み（2026-12-04、コミット: 1306ddd） | `core/src/directional.rs`（新規。`check`・`DirReport`・`Along`・`Side`・`Shown`・`Broken`・`same`・`AGREE`）、`expand.rs` の `directional_at`・`directional_parts`・`DIRECTIONAL`・`directional_report`（`@at(@ddir(u) f, x, a, y, b)` で点と向きがどれも数なら、`check_kinks_at` の代わりに定義の極限でも確かめる）、`lib.rs` の `MeshResult::ddir_report`・`ddir_name`（射影し直す `Shape` にも持たせた）、`web/src/lib/valueText.ts` の `directionalReport`・`directionalNotes`（説明の文。`valueText.test.ts` に 15 行）、`types.ts` の `DirectionalReport`（`PlotItem.directional`・`PlotResponse.directional`）、`plot.worker.ts`・`App.svelte`・`ExpressionItem.svelte`（値の欄の下に説明）、`core/tests/directional.rs`（W1 の 13 個。計画の表の 6 行と、言い過ぎないことの確かめ）、README「方向微分」。1 つの点（8 方向を含む 1 行のコンパイル）は release で 0.37 ms。計画との違い: (1) **「微分可能ではない」の言い方**: 計画は「記号の値 $S$ と定義の極限 $L$ が食い違えば微分可能ではない」だが、$S$ は場合分けの境目の点で点の側の式の導関数を使い（原点だけ 0 と書いた $x + y$ は微分可能なのに $S = 0$）、0 割りで計算できないこともある（$\sqrt[3]{x^3}$）ので、$S \ne L$ だけでは言わない。言うのは数値で示せる理由があるときだけ: 方向微分が有限でない・偏微分（これも定義の極限）から作った $\nabla f \cdot \hat{\mathbf u}$ と $L$ が違う・8 方向が 1 次でない・ほかの向き（$\theta = k\pi/4$、3 変数は軸）で両側の方向微分が無い。$S \ne L$ で理由が無ければ、値は $L$ で「記号微分の ∇f·û ≈ S が定義の極限と合わないので、定義の極限で計算しました」。$S = L$ でも 1 次でなければ「値は定義の極限と一致しますが、この点で f は微分可能ではありません」。(2) 極限の標本に `removable_quotient` を使わない（Taylor 係数は記号微分と同じ計算なので、微分可能でない点で $S$ と同じ値を返して食い違いを隠す）。(3) 8 方向は $\theta = 0, \pi/4, \pi/2, 3\pi/4$ の 4 回の両側の極限から作る（反対の向きの両側の極限はちょうど −1 倍）。(4) 同じとみなす幅は全部 $10^{-6} \max(1, \lvert a\rvert, \lvert b\rvert)$（`limit.rs` の外挿の確かさ $10^{-9}$ の 1000 倍。2.3 の「誤差の見積もりの 100 倍」）。1 次の判定の残りも、計画の $10^{-6} \max_k \lvert L(\theta_k)\rvert$ に下限 1 を足した（勾配 0 の点で、丸め誤差 $10^{-15}$ ほどの $L$ を「1 次でない」と言わないため）。左右の極限が同じかも、`limit.rs` の $10^{-9}$ でなくこの幅。(5) `ddir_report` は計画の 6 個 `[S, 両側の状態, L, 右の状態, 右の値, 1 次か]` の後に `[出した値, 理由, 偏微分からの ∇f·û, 理由の向き, 変数の数]` を足した 11 個（両側の状態は 0 判定できない・1 有限・2 無限・3 振動・4 左右が違う・5 f(a) が定義されない）。(6) 計画に無かった場合: 定義の極限が振動 → 値なし「方向微分はありません」。判定できない → $S$ があれば $S$ と「定義の極限を数値で確かめられませんでした」、$S$ も無い・微分可能でないと分かっているなら値の欄を出さず「判定できません」。$L = \pm\infty$ → 値 ∞ と「方向微分が有限ではありません」。(7) 値なしは式の値を NaN にする（V1 の値の欄は「定義されません」）。(8) 3 変数は 1 次の判定をしないが、軸の向きの偏微分から作った $\nabla f \cdot \hat{\mathbf u}$ とはくらべる。(9) 説明の行は 1 行に最初の `@at(@ddir…)` 1 つ分。点を決めない方向微分（曲面）・点が座標の式では確かめない（`ddir_report` は空）。(10) W0 の心配のうち、未定義の向き `D_{\mathbf v} f`（「方向微分の向きのベクトル v が定義されていません」）と、未定義の関数（W0 では黙って値 0。「f は定義されていません」）を直した。厳密値の道は触らない（`debug-log.md`）。(11) 場合分けの条件に ≠ が書けないので、表の 3 つ目の例は `x^2+y^2>0` で書いた（`debug-log.md`）。(12) 説明の文の「f」は中身の関数の名前にする（`D_u g(0, 0)` なら「この点で g は…」「∇g·û」。式に掛けたときは f。`MeshResult::ddir_name`） |
| W2 | 済み（2026-12-04、コミット: d0ea722） | `core/src/directional.rs` の `Lesson`・`lesson`・`set_lesson`・`lesson_radius`（と `check` を `quotient`・`limit_along` に分けた。`DirReport` に `partials`・`lesson`）、`expand.rs` の `directional_at`（ビット 1024 のとき、行の最初の 2 変数の点での方向微分だけ標本を作る）、`lib.rs` の `FLAG_DIRECTIONAL`・`MeshResult::ddir_lesson`、`web/src/lib/directionalLesson.ts`（`lessonData`・`withReport`・`slopeAt`・`rightSlopeAt`・`sectionCurve`・`tangentSegments`・`sectionPlane`・`lessonFeatures`・`slopeGraph`）と `directionalLesson.test.ts`、`DirectionalLesson.svelte`（新規）、`types.ts` の `PLOT_DIRECTIONAL = 1024`（ほかで使われていないことを確かめた）・`DirectionalLessonData`、`plot.worker.ts`（標本を読む・形を覚える鍵にビットを足す）、`App.svelte`（`placeLesson`・`setDirectionalLesson`・`setLessonTheta`・保存）、`ExpressionItem.svelte`（⚙ の項目とパネル）、`Viewer.ts` の `setDirectionalLesson`、`persist.ts`、`core/tests/directional.rs`（W2 の 6 個）、README「方向微分」。1 次でない点（72 の向きの定義の極限）の標本は release で 2.7 ms。計画との違い: (1) **出し方**: 計画は「極限のパネルと同じ形（`<details>`）で、開いている間だけビット 1024」だが、⚙ の「方向微分の学習表示」で入れる式の設定にした（保存して開き直しても残る。向き θ も保存する）。入れている間はいつもビット 1024 を立てる。(2) **標本の並び**: 計画の `[R, f(a), 72 × 65, 72 の L]` に、点 a・式の向き û・形（1 次か）・A, B・向きと点の数、72 の片側（h → 0⁺）の傾きを足した（`[R, a₁, a₂, f(a), û₁, û₂, 形, A, B, 72, 65, f の値 …, 両側の傾き …, 片側の傾き …]`）。(3) **A cos θ + B sin θ の形を使う条件**: W1 で 8 方向が 1 次と確かめ、微分可能でない理由が無いときだけ（計画の「微分可能なら」は数値では言えないので）。(A, B) は記号微分の偏微分が定義の極限の偏微分と合えば記号微分の値、合わなければ定義の極限の値（原点だけ 0 と書いた x + y のような場合分けの境目）。このときは 72 の向きの極限を求めず、最大・0 の所は式から正確に出す（勾配の向き・等高線の向き）。そうでなければ 72 の向きの両側・片側の定義の極限で、印は 5° ごとの標本から（「目安」と書く。勾配の向き・等高線の向きという言葉は使わない。W1 で理由が言える点だけ「微分可能ではない」と書く）。(4) **両側の方向微分が無い向き**（|x| + |y|）: グラフは片側の傾きを点線で描き、3D の接線は片側ずつの半分の線 2 本（r ≥ 0 は D⁺(θ)、r ≤ 0 は D⁺(θ + π)）。(5) 式に書いた向きでは、標本の補間でなく W1 の定義の極限の値を使う（値の欄と食い違わないように。`withReport`）。標本の間の値には「補間した値」と添える。(6) 3D の切り口の曲線と接線は奥行きで比べず、面の手前に描く（曲線は曲面のちょうど上にあり、半分ほど面に隠れたため）。縦の平面の高さは表示範囲の z の範囲。2D 表示では 3D の図を出さず、パネルに「3D 表示で出ます」。(7) いちばん大きい向きが 1 つに決まらないとき（|x| + |y| の 45°・135°・…、cos²θ sin θ の 35° と 145°）は「ほか n 個の向きでも同じ値」と添える。(8) θ を動かしても計算担当への依頼が増えないことは、画面（`?framestats` の `__view2d().requests`）で確かめた。テストは計算の部分（`directionalLesson.test.ts`）と、ビット 1024 を立てても図形・値・確かめの結果が同じこと（`lesson_does_not_change_the_rest`） |
| X2 | 済み（2026-12-04、コミット: 7dd8ee9） | `core/src/convergence.rs`（新規。`PartialSums`・`partial_sums`・`MAX_TERMS`）、`expand.rs` の `partial_sum_limit`（`limit_expression` の数列の極限で、中身が `@sum(k, a, n) 項` で項と下の端が n を使わないとき）、`limit.rs` の `partial_sums`（添字 $2^{20}$ までの `sequence_through`）・`logarithmic`・`series_extrapolate`、`core/tests/convergence.rs`（新規。6 個。時間の 1 個は `timing` の feature のときだけ）、README「数列の極限」。計画との違い: (1) 部分和は $S_n$ の表を持たず、4,096 項ごとの途中の和（チェックポイント）を覚え、聞かれた添字は近いチェックポイントから足す（項は 1 回ずつ計算。同じブロックの中の続く添字は続きから足す）。(2) **対数の速さの発散**は `growing` を変えず、数列の道（`sequence_through` の `divergent`）に `logarithmic`（増分 $d_j$ を 2 つの列で `finite_estimate` して $c > 10^{-3}\max(1,\lvert S\rvert)$）を並べた（関数の極限の `from_side` は今のまま。$\ln x$ のような関数は $2^{47}$ まで調べるので今の条件で足りる）。数列の道全部に効く（項の符号が交互の列は、続く添字の区間の符号の確かめで今までどおり除く）。(3) **計画に無かった外挿**: $\sum k^{-1.5}$ は $S_N = L - 2N^{-1/2} + \tfrac12 N^{-3/2} + \cdots$ で、1 回の Aitken の Δ²（`finite_estimate`）でも 1/n の整数べきの外挿でも $10^{-9}$ でそろわず「確認できません」になった。部分和の道だけ、Δ² を 2 回重ねる `series_extrapolate`（最後の 8 個から 4 個ずつ、2 つの列の値が相対 $10^{-9}$ でそろうときだけ）を足した。ゆっくり発散する $\sum 1/(k\ln k)$ は値がそろわないので収束と言わない（テストで確かめた）。(4) 式の計算で $1/\infty$ が NaN になるので（$1/2^k$ の $k \ge 1024$、$1/k!$）、項が和の $10^{-17}$ 倍以下になって 64 項たった後の実数でない項は飛ばす。それ以外の実数でない項の先の部分和は NaN。(5) 下の端が 0 や負でも上の端 $2^{20}$ まで足せるように、1 つの部分和の項の数の上限は $2^{21}$。(6) 項が n を使う和（$\sum_{k=1}^{n}\frac{1}{n+k}$）は今の道のままで、今も「確認できません」（`debug-log.md`）。(7) 時間（release の `plot` 1 行）: $\sum 1/k^2$ 6.9 ms、$\sum k^{-1.5}$ 32 ms、$\sum 1/k$ 15 ms、$\sum(-1)^k$ 16 ms（`partial_sums_are_fast`）。画面（wasm、ほかの組み立てが動いている中）では $\sum k^{-1.5}$ の行が 89〜144 ms（$2^{20}$ 回の `powf`）。項の重い式（特殊関数）では $2^{20}$ 項が長くかかりうる（項の数を時間で減らす仕組みは入れていない。結果が機械で変わらないように） |
| X3 | 済み（2026-12-04、コミット: 55c4094） | `core/src/convergence.rs`（`Hint`・`Convergence`・`series`・`improper`・`series_hints`・`end_power`・`power`・`settle_partial_sums`・`Accumulated`・`End`・`end_limit`）、`limit.rs`（`Report` に `convergence`・`accumulated`）、`expand.rs` の `convergence_line`・`clear_notes`（と `partial_sum_limit` の振動の見直し）、`equation.rs` の `compile_with`（今までの道 `compile_plain` が誤りのときだけ `convergence_line`。種類の名前「級数（部分和の極限）」「広義積分（積分の端の極限）」）、`lib.rs` の `convergence`・`convergence_index`、`core/tests/convergence.rs`（X3 の 7 個。時間の 1 個は `timing` の feature のときだけ）、`web/src/lib/convergenceText.ts`（新規。目安の文）・`convergenceText.test.ts`（新規）、`latex.ts` の `partialLatex`（$\sum_{k=1}^{n}$・$\int_1^R$ の式）、`types.ts`・`plot.worker.ts`・`ExpressionItem.svelte`（極限のパネルに「理由」「目安」の欄）、README「級数・広義積分の収束」。計画との違い: (1) **目安の並び**は `[1 級数 / 2 積分, R にした端（1 上・−1 下）, 分けた点, 目安の数, (種類, p（近い範囲）, p（遠い範囲）, 安定, 向き（1 収束・−1 発散・0 決まらない）, 端) × 目安の数]` と `convergence_index()`（和の添字・積分の変数の名前）。`ConvergenceReport` は作らず、`Report` に `convergence` を持たせて `Plot::Limit` をそのまま使う。(2) **べきの安定**は「2 つの $p$ の差 ≤ 0.02」に加えて、収束の目安を出すときは「差 ≤ $\lvert p - 1\rvert/4$」も求める（$\sum \frac{1}{k \ln^{0.2} k}$ は差 0.007 でも $p$ が 1 へずれていく。発散する級数に収束の目安を出さないため）。両対数の直線からの残差が 0.05 を超えれば $p$ を出さない。(3) **符号の確かめ**: 計画の点（$2^j$・$\frac32 2^j$）は全部偶数なので $(-1)^k$ を見落とす。$k = 2^{10}, 2^{15}, 2^{20}$ の続く 64 項の窓でも符号を見て、符号が変わる項は $p \le 1$ でも発散の目安にしない（$\sum (-1)^k/k^{0.01}$ は収束する）。(4) **項が 0 に近づかない**は、`limit::sequence` の $\lvert a_k\rvert$ の極限に加えて、256 項の窓の $\max\lvert a_k\rvert$ が遠くで縮んでいないことも求める（$\sin k / k^{0.01}$ の $\lvert a_k\rvert$ は「振動」と出るが 0 に近づく）。これが出たら、ほかの目安は出さない。(5) **ライプニッツ**は $\lvert a_k\rvert \to 0$ が数値で決まるときだけ確かな理由にする（$(-1)^k/\ln(k+1)$ は「0 に近づくかは数値で確かめられません」）。(6) **振動の判定を弱めた**: 部分和・$F(R)$ の振れ幅（256 個の窓）が遠くで 0.99 倍以下に縮んでいれば「振動」でなく「判定できない」。X2 の数列の極限の部分和（`partial_sum_limit`）にも入れた（X2 では $\lim \sum (-1)^k/\ln(k+1)$ が「振動」だった）。(7) **積分の $R$**: 計画の $a + 2^j$ でなく、X2 の数列の道（`sequence_through`、添字 $n$ を $2^{20}$ まで）をそのまま使うため $R = m + h n$（$h = 0.8734\ldots \max(1, \lvert m\rvert)$）、有限の端 $c$ は $R = c + (m - c)\cdot 0.8734\ldots/n$。$F(R)$ は近いチェックポイントから、自前の適応ガウス・クロンロッド 7–15 点（$\int \lvert f\rvert$ に対する相対 $10^{-13}$。`quad::integrate` は相対誤差だけで止めるので、値が 0 に近い区間で止まらない）で足す。計算が 300 万回を超えたら添字 $2^{12}$・$2^9$ に落とす。あふれ（$\int_{-\infty}^0 e^{-x}$）は $\pm\infty$ にする。(8) **両端が広義**（$\int_0^\infty \frac{dx}{x}$）は途中の点で分け、悪い方の端（$\pm\infty$ > 振動 > 判定できない > 収束）を出す。両方収束するなら、出した端の値に他方の端の値を足す。(9) **今までの誤りのまま**: 区間の中の特異点（$\int_{-1}^1 \frac{dx}{x}$）、$2^{20}$ 項までに実数でない項がある級数（$\sum \frac{1}{k-5}$）、項が n を使う和。(10) **変数の名前**: 部分和は $S_n$（ε–N の学習表示の $N$ と重ならないように小文字。$n$ を使っていれば $m$）、積分は $F(R)$。積分の行は学習表示を出さない。(11) 今までの道が失敗したときの注記（「積分の誤差の見積もりが…」）が種類の名前に残らないように消す。(12) 時間: ネイティブ（release）で 1 行は級数 95〜118 ms・積分 0.5〜149 ms（`convergence_lines_are_fast`。上限 200 ms）。X3 の部分は級数 17〜41 ms・積分 1 ms 以下で、残りは値を出す道が失敗するまでの時間。**計画に無かった変更**: `expand.rs` の `sum_to_infinity` は、オイラー・マクローリンの 1 回目（N = a + 1024）が数にならなければ 2 回目を計算しない（結果は同じ。発散する級数で 200〜250 ms → 100 ms ほど）。画面（WASM）では値を出す道が重く、200 ms を超える行がある（$\int_1^\infty x^{-1.01}dx$ で 844 ms。`docs/debug-log.md`）|
| X7 | 済み（2026-12-05、コミット: d1d6b0e） | `core/src/pointwise.rs`（新規。`PointwiseLimit`・`Point`・`Counts`・`count`・`OP`・`SURFACE_N`・`surface_resolution`。点ごとの近づく先と標本の位置を並べ、全部の点の標本を 1 回の `eval_batch` で計算してから点ごとに判定する。結果は座標のビットで覚え（`Mutex`。命令列はスレッドで分け合えるままにする）、同じ塊の同じ点は 1 回だけ計算）、`eval.rs`（命令 `Op::Limit`・`Program::has_pointwise`・`pointwise_coords`。実数の道で計算し、区間演算・GPU には載せない）、`eval/glsl.rs`・`eval/pieces.rs`（`Op::Limit` を GLSL・区分の式にしない）、`expand.rs`（`LimitForm`・`LimitLine`・`limit_line`・`limit_value`・`limit_body`・`limit_form`・`free_names`・`pointwise_body_error`。中身か近づく先が束縛していない座標を使えば点ごとの極限の命令にする。近づく先に外の極限の変数が入るときは、中の極限の変数を別の名前にする。D15 の束縛、`\lim_{x\to x}` は誤り）、`equation.rs`（`limit_line` に `Space`。座標を使う極限の行は陽関数 `y = …`・`z = …` として描く）、`limit.rs`（`STEPS`・`side_inputs`・`side_samples`・`sequence_inputs`・`Outcome`・`Report::outcome`・`smooth_estimate`・`pointwise_analyze`・`pointwise_sequence`・`POINTWISE_FIRST`・`POINTWISE_LAST`）、`lib.rs`（`MeshResult::pointwise`、説明の「格子の 401 点のうち、極限が無い点 268 個は描かない」、再生・ドラッグ中の 2D は最初の 401 点だけ、2 つの座標を使う極限の曲面は最初の格子を 1 辺 41 点まで）、`mesh.rs`（点ごとの極限の式の重い所を省く: `explicit_surface_in` の `heavy`、`find_jumps_with` の `quick`、`clip_to_height_range` の二分 8 回）、`Cargo.toml`（feature `timing`）、`core/tests/limit_forms.rs`（新規。10 個。多変数の 1 個は ignore、時間の 1 個は `timing` のときだけ）、README「極限」。時間（release のネイティブ、ほかの作業ツリーのビルド中、3 回の最短）: 2D の曲線 14〜54 ms、3D の曲面 $z = 2xy$ は 220〜238 ms（再生・ドラッグ中 93〜108 ms）、`z = \lim \frac{\sin t - \sin x}{t - x}` は 14 ms。画面（WASM）は、軽めのときの 2D の曲線 27〜82 ms、3D の 1 つの座標の曲面 110 ms。2 つの座標の $z = 2xy$ はビルド中の CPU 100% でしか測れず 0.9〜4.5 秒（`docs/debug-log.md`）。計画との違い: (1) 描かない点の数は、命令の `eval` に `Counts` を渡すのでなく、描いた後で最初の格子の点を数え直す（`pointwise::count`。結果を覚えているので軽い。入れ子の極限の中の命令は数えない）。(2) 判定は `analyze` のままだと、極限が 0 に近い所（$x \approx \pm\pi/2$ での $\cos x$）で Aitken が決まらず・振動と出て、曲線の途中に穴が並んだ。$h$ の整数べきを消す Richardson の外挿 `smooth_estimate`（窓の元の標本に同じ値が 2 つあれば使わない。丸めの刻みに乗った偽の値 18 を拾ったため）で調べ直し、有限の値が出た側も外挿の値と一致すれば置き換える（$f(x) = x^3$ の差分商が $x = -0.105$ で相対 $1.2 \times 10^{-8}$ ずれたため）。左右が一致しなくなるなら置き換えない。(3) 数列は添字 4,096 で有限の値が出なければ $2^{20}$ まで（$0.999^n$）。初めから $2^{20}$ にしないのは、$(1 + x/n)^n$ の $x = 0.015$ で丸めの雑音が振動に見えるため。$\lvert a_n\rvert$ が大きくなり続ける符号の入れ替わる列（$x < -1$ の $x^n$）は「極限が無い」。(4) 再生・ドラッグ中は、2D は最初の 401 点（`build_2d_inner` の別の枝）、3D は最初の格子で段差も探さない。止まった後も、格子より細い山・谷・極は探さず、段差の探索は最初の一巡でなめらかな辺を外し、表示範囲の上下の切り口の二分は 8 回（30 回では $z = 2xy$ の切り口だけで 7,000 点ほど計算していた）。(5) 中身に座標と極限の変数を両方使う積分・Σ は「まだ書けません」（標本ごとに積分する道は 1 つの数の極限だけ。`docs/debug-log.md`）。(6) 時間だけを測るテストの feature `timing` は、この作業ツリーに無かったので `Cargo.toml` に足した。(7) X2・X3 の作業で化けていた文字（README の `\f`、`convergence.rs` の 745 行、この表の X2 の行）を直した。(8) 多変数の点ごと（やることの 5）は X0 の後（ignore のテスト）→ X0（adac309）で書けるようにし、ignore を外した。(9) 2 つの座標を使う点ごとの極限の曲面は、最初の格子を 1 辺 41 点（`SURFACE_N`）までにした。画面の既定の細かさ（150）のままでは、$z = 2xy$ の例が WASM で 2.2 秒かかった（1 つの座標だけを使う極限は、同じ座標の点を 1 回だけ計算するので設定のまま） |
| X0 | 済み（2026-12-08、コミット: adac309） | `core/src/multilimit.rs`（新規。`PathKind`（直線・べき。`light`・`describe`）・`paths`（2 変数 72 本・3 変数 50 本、点ごとの極限は 16 本・26 本）・`radius`・`push_samples`・`judge_path`・`judge`・`verdict`・`evaluate`・`analyze`・`PathState`・`Verdict`・`MultiReport`（`value`・`describe`・`texts`・`flatten`）・`MultiLimit`（`drawn`・`path_lines`・`marks`）・`num`・`same`）、`parser.rs`（`mlim`・`multi_limit`・`MLIM`・`MLIM_INNER`・`unroll_mlim`）、`expand.rs`（`multi_limit_value`・`multi_limit_form`・`multi_limit_line`・`MultiForm`・`MultiPanel`・`MultiLine`）、`equation.rs`（`Plot::MultiLimit`・`multi_limit_line`。種類の名前「多変数の極限」）、`lib.rs`（`MeshResult::multi_limit`・`multi_limit_vars`・`multi_limit_paths`・`take_multi_paths`・`take_multi_path_values`・`MultiMesh`・`multi_limit_built`。値の欄（V0）は「近づいて見える」ときだけ）、`limit.rs`（`behavior_of`・`same_value`・`smooth_estimate_within`。`from_side` を標本と判定に分けた）、`pointwise.rs`・`eval.rs`（座標を使う多変数の極限: `OP_MULTI`・`MULTI_SURFACE_N`・`PointwiseLimit::new_multi`・`compute_multi`・`Program::pointwise_multi`）、`core/tests/multilimit.rs`（新規。9 個。時間の 1 個は `timing` のときだけ。`multilimit.rs` の中にも 4 個）、`core/tests/limit_forms.rs`（X7 の ignore の `multivariable_pointwise_after_x0` を外した）、`web/src/lib/latex.ts`（`multiLimitApproach`・`LIMIT_VARIABLE`）、`multiLimitText.ts`（新規。`multiLimitInfo`・`multiLimitSummary`・`pathValueText`・`approachText`）・`multiLimitText.test.ts`（新規）、`MultiLimitPanel.svelte`（新規）、`ExpressionItem.svelte`、`Viewer.ts`（`setMultiPaths`。`PlotObject.faint` で曲面を 0.45 倍の濃さに）、`types.ts`（`MultiLimitResult`・`MultiLimitPath`・`MeshData.multiPaths`・`multiPathValues`・`faint`）、`plot.worker.ts`、`App.svelte`、`latex.test.ts`（14 行）、README「多変数の極限」。計画との違い: (1) `mlim` は新しい種類の演算子にせず、`parser.rs` の `multi_limit` で入れ子の束縛（外 `mlim`・内 `#mlim`）に読む。束縛と隠し方は今の `Binder` のまま（D15）。(2) `analyze` は `analyze(body: &Program, vars, point) -> MultiReport`。経路ごとに式を書き直して `limit::analyze` を呼ぶのでなく、中身を 1 回だけ命令列にし、全部の経路の標本（経路ごとに 2 列 × 48）を 1 回の `eval_batch` で計算して、経路ごとに 1 変数の判定（`limit::behavior_of`。右からと同じ）をする。判定できない・振動と出た経路は X7 と同じく Richardson の外挿（`smooth_estimate`。1e-9 で出なければ 1e-7）で調べ直す（振動は「存在しない」の根拠なので、桁落ちの雑音を振動と言わないため）。違う有限の値の経路があれば、有限の値の経路を全部外挿の値にして判定し直す（`judge`。全微分の定義の式の点ごとで、`finite_estimate` の値が 10⁻⁶ ほどずれて「存在しない」と出たため）。(3) 経路の点を丸めなしに表す: 2 変数の直線は 15° ごとでなく、傾き $0, \pm\frac14, \pm\frac12, \pm1, \pm2, \pm4$ と縦の 24 本（向きの成分が 2 のべきの分数。15° ごとの向きは成分を丸めても外挿の値が 0.2499985 のようにずれた）、$s$ は $R \cdot 2^{-k}$ と $1.5 R \cdot 2^{-k}$（`limit.rs` の 181/128 でなく 3/2。べきのずれ $c s^3$ の仮数を短くするため）。点 + ずれが相対 10⁻¹² を超えて丸められる標本は NaN にして使わない（丸めた点は別の経路の上にあり、違う値を拾うため）。(4) 3 変数のべきは 12 本でなく 24 本（座標の組 6 通り × $c = \pm1$ × 両側）。3 変数の直線は x 軸の正の向きから並べる（根拠の経路が「y = 0, z = 0（x > 0）」になるように）。(5) 「差が誤差の見積もりの 100 倍以上」は、W1 の `directional::same`（相対 10⁻⁶、0 の近くは絶対 10⁻⁶）で同じ値かを見る（`behavior_of` は誤差の見積もりを返さない）。値は中央値で、経路の値の散らばりが値より大きければ 0（$x^2y^2/(x^2+y^2)$ の経路の外挿が 0 と 10⁻⁴⁵ に散らばるため）。経路ごとの値も、標本の大きさの 10⁻⁹ 倍以下なら 0（一覧に「≈ −1.2 × 10⁻¹¹」と出ないように）。全部同じ値と出ても、浅い窓の外挿の値の判定と食い違えば「判定できません」（近づく先のすぐそばの偽の値にそろった疑い）。(6) X1 の円の上の判定は、X1 がまだなので足していない。(7) 結果は `Plot::Limit` に付けず、新しい `Plot::MultiLimit`。経路の式（「y − 2 = x − 1（x > 1）」「h = −½(k − 1)³（k < 1）」「y = ¼x（x > 0）」）はエンジンで作り、画面は値の書式だけ（2.1）。(8) 図: 3D の 2 変数だけ元の関数の曲面（`compile_chains` で `z = 中身`。回転・座標の複素数化・座標系の名前を変えた空間では描かない）。描く経路は全部（72 本）でなく、軽い組（16 本・3 変数 26 本）と根拠の経路だけ（全部では点の周りが線で埋まった）。経路の線は表示範囲の小さいほうの辺の 0.45 倍の長さで、$s = R (j/64)^2$ と点の近くの 6 点。値の色は viridis（いちばん小さい値が紫、大きい値が黄、値の無い経路は灰色）、線は面の手前に描く（`depthTest: false`）。白丸は経路の行き先の値（違う値ごと、24 個まで）。2D・3 変数は経路の線（2D は平面の上）と近づく点の白丸。(9) 座標を使う多変数の極限（X7 のやることの 5）もここで書けるようにした: 経路は軽い組（2 変数 16 本・3 変数 26 本）、3D の曲面の最初の格子は 1 辺 24 点まで（`MULTI_SURFACE_N`）。時間で打ち切らない（結果が決まるように）。(10) 6 章の「再生・ドラッグ中は前の結果を残す」はしていない（▶ の間も毎回全部の経路を計算する。返事 1 回の計算は中央 5 ms・最大 38 ms ほどで、一覧を閉じていれば 1 コマは極限なしの同じ曲面と同じ）。▶ の間に、経路の線の材質を毎回作り直してシェーダーを作り直していたのを、同じ材質を使い回すようにした（`setMultiPaths`）。経路の一覧（72 行）は、続けて変わる間は 0.2 秒に 1 回だけ書き換える（`MultiLimitPanel.svelte`。結論の文はすぐ変わる）。(11) 書けないもの（誤り）: `\lim_{x\to0,y\to0}`（D8 の文）、片側の向き、4 変数以上、→ の左の式（X5）、近づく先の ∞、中身に極限の変数を使う積分・Σ・数列の項（X4）、近づく先に極限の変数。時間（release のネイティブ、`--features timing`、3 回の最短。ほかの作業ツリーのビルド中で rustc が 20 本ほど動いているとき）: $\frac{xy}{x^2+y^2}$ 6.3 ms、$\frac{x^2y}{x^4+y^2}$ 82.6 ms、$\frac{\sin(x^2+y^2)}{x^2+y^2}$ 10.2 ms、点 (1, 2) 65.4 ms、3 変数 0.7 ms（上限 150 ms・300 ms。曲面を描く時間を含む）。テスト: `cargo test --release --no-fail-fast` 1,024 通過・4 失敗・39 無視（失敗は時間のテストだけで、X0 の触らない所: `flow_pictures` の `basin_duffing_512_is_fast`・`duffing_256_squared_is_fast`、`scalar_slices` の `density_paint_is_fast`、`set_boundary` の `boundary_integral_times`。ほかの作業ツリーのビルド中。流し直していない）、`--features timing --test multilimit` 9 個通過（`--test limit_forms` の X7 の `pointwise_limits_are_fast` は 352.7 ms（上限 300 ms）で 1 回落ちた。ビルド中）、`npm run check` 誤り 0・警告 0、`npm test` 43 ファイル全部通過。画面（Chrome、5186。ビルド中で、何も描かない行でも 1 コマ 18 ms）: $\frac{xy}{x^2+y^2}$ は「極限は存在しません」と y = 0（x > 0）の 0・y = x（x > 0）の 0.5、$\frac{x^2y}{x^4+y^2}$ は y = x² の 0.5、$\frac{x^2y^2}{x^2+y^2}$・$\frac{\sin(x^2+y^2)}{x^2+y^2}$ は「どの経路でも 0・1 に近づいて見えます」と ≈ 0・≈ 1、$\frac{1}{x^2+y^2}$ は +∞、3 変数・点 (1, 2) の 2D・式に組み込む形・全微分の定義の点ごと（z = 0 の平面）・誤りの文・1 変数の極限も正しい。経路の線の色と一覧の値を目で確かめた。保存して開き直して同じ（3 場面）。▶ の 1 コマは一覧を閉じていれば 18 ms（極限なしの同じ曲面と同じ）、一覧を開くと 1 割ほどのコマが 36 ms（`docs/debug-log.md`）。console のエラーなし |
| X6 | 済み（2026-12-08、ブランチ feat-x6） | `core/src/vectorlimit.rs`（新規。`Part`（1 変数の `limit::Report` か多変数の `MultiReport`）・`State`（有限・発散・振動・違う値・判定できない）・`VectorLimit`（`value`・`values`・`flatten`・`texts`・`curve_points`・`mark`）。中に 2 個）、`expand.rs`（`LimitForm::Vector`・`LimitLine::Vector`・`MultiForm::Vector`・`MultiLine::Vector`・`vector_limit`・`vector_variable`・`vector_value`・`POINTWISE_VECTOR`。`limit_form` で展開した中身が組なら成分ごとに `limit_form` を呼び直す。`multi_limit_form` は中身が組なら成分ごとに `multilimit::analyze`、変数がベクトルの名前 1 つなら組の形に読み替えて呼び直す）、`parser.rs`（`multi_limit`: 左がベクトルの名前 `{vec_x}` なら変数 1 つの `mlim` の節）、`equation.rs`（`Plot::VectorLimit`。種類の名前「ベクトルの極限」）、`lib.rs`（`MeshResult::vector_limit`・`vector_limit_vars`・`vector_limit_texts`、`take_limit_source` が曲線も返す、値の欄（V0）は組）、`core/tests/limit_forms.rs`（X6 の 4 個）、`web/src/lib/latex.ts`（`\lim_{\mathbf x\to …}` → ` @mlim({vec_x},…) `）・`latex.test.ts`（6 行）、`vectorLimitText.ts`（新規。`vectorLimitInfo`・`partText`・`behaviorText`・`vectorLimitHeadline`）・`vectorLimitText.test.ts`（新規）、`VectorLimitPanel.svelte`（新規）、`ExpressionItem.svelte`、`types.ts`（`VectorLimitResult`・`VectorLimitPart`）、`plot.worker.ts`、`App.svelte`、README「ベクトルの極限」。**`multilimit.rs` は触っていない**（同時に進む X1 とぶつからないように。使うのは `analyze`・`MultiReport::value` だけ）。計画との違い: (1) 結果は新しいファイル `vectorlimit.rs` の `VectorLimit` と `Plot::VectorLimit`（`multilimit.rs` に足さない）。(2) 土台の `Val::V` は無い（組は `Val::S(Expr::Tuple)`）。中身が組かは `limit_form` の展開の後で見て、成分ごとに `limit_form` を呼び直す（部分和・標本ごとの積分の道もそのまま使える。展開できない組（成分に極限の変数を使う積分）は、書いた組の成分ごと）。(3) ベクトルの名前の変数: `latex.ts` は 1 変数の極限の読み取り（`limitApproach`）で左が `{vec_x}` なら ` @mlim({vec_x},近づく先) `（`\vec{x}` も同じ）。`\mathbf{0}` は今までどおり `0` に変わるので、エンジンは近づく先 0 を零ベクトルと読み、成分の数を中身の `f(𝐱)` の `f` の引数の数から決める。左のベクトルの名前が定義されていても誤りにせず隠す（1 変数の極限の変数と同じ）。中身がほかに x・y・z を使えば変数の名前は x₁・x₂・x₃。(4) やることの 3（`f(𝐱)` を `f(x, y)` に広げる）は今の `Expander::apply` で済んでいた（変更なし）。(5) 名指しする成分は、極限が無いと言える成分（発散・振動・違う値）を判定できない成分より先に。片側でも ±∞ なら「発散」（$1/t$ は左 −∞・右 +∞）。多変数の違う値で根拠の経路の片方が ±∞ なら「発散」。(6) 図の曲線: $t \in a \pm 4\max(1, \lvert a\rvert)$（近づく先の近くを細かく）、$\pm\infty$ は $\lvert t\rvert \in [1/8, 2^{20}]$、数列は $n = 1..256$ の点。1 変数の極限の「元の関数」の点線（`limitSource`・表示の切り替え `limitSourceHidden`）をそのまま使い、極限の点は白丸（`holes`）。`Viewer.ts` は変えていない。2D 表示の 3 成分は xy に落とす。回転・座標系・座標の複素数化では描かない。(7) 多変数の中身が組の行のパネルは `VectorLimitPanel.svelte`（`MultiLimitPanel.svelte` は触らない）で、成分ごとの結論と、存在しない成分の根拠の経路と値の文。経路の一覧・経路の線は出さない。(8) 書けないもの（誤り）: 座標を使うベクトルの極限（点ごと）、組の中の組、片側の向きのベクトルの名前の変数。時間（画面の WASM、5183）: 1 変数の行 1〜14 ms、多変数の行 2〜3 ms。テスト: `cargo test --release --no-fail-fast` 1,210 通過・0 失敗・74 無視、`npm run check` 誤り 0・警告 0、`npm test` 56 ファイル全部通過。画面（Chrome、5183）: 指示書の 7 例の結論・成分の行・値の欄（≈ (1, 0) など）・2D と 3D の曲線と白丸を確かめた。保存して開き直して同じ（時間の数字のほか）。console の誤り 0。気づいたこと: $\lim_{t\to\infty} 1/t$ は WASM で ≈ 7.1 × 10⁻¹⁵ になる（1 変数の極限のパネルも同じ。今までの `limit.rs` の外挿。ネイティブのテストは 10⁻⁹ で通る）ので、ベクトルの値も「≈ (7.105427358 × 10⁻¹⁵, 0, 1)」と出る |
| X1 | 済み（2026-12-08、コミット: da66053） | `core/src/multiradial.rs`（新規。`Radial`・`RadialState`・`radial`・`add_radial`・`trace`・`shape`・`golden`・`Angle`・`Circle`・`Peak`・`traced_offsets`・`describe_traced`・`LEVELS`・`ANGLES`。中にテスト 2 個）、`multilimit.rs`（新しい関数は足さず、枝と呼び出しだけ: `PathKind::Traced` と `offsets`・`light`・`flatten`・`describe` の枝、`MultiReport::radial`、`analyze` の最後で `add_radial`、`MultiLimit::path_lines` の 1 つの枝）、`lib.rs`（`MeshResult::multi_limit_radial`・`take_multi_radial_grid`）、`core/tests/multilimit.rs`（X1 の 7 個。時間の 1 個は `timing` のときだけ）、`web/src/lib/MultiLimitRadial.svelte`（新規。色の図と $M(r)$ の両対数の図）、`MultiLimitPanel.svelte`（閉じた欄「極座標の図（円の上の差）」）、`multiLimitText.ts`（`multiRadialInfo`・`radialNote`、結論の理由の文）・`multiLimitText.test.ts`、`types.ts`（`MultiLimitRadial`、経路の種類 `traced`）、`plot.worker.ts`、README「多変数の極限」。計画との違い: (1) X6 と同時に `multilimit.rs` を触るので、円の上の計算は新しいファイル `multiradial.rs` に置いた。`analyze` の引数は今のままで、2 変数ならいつも計算して `MultiReport` の `radial` に入れる。(2) 段は 41 でなく 48（$r_j = R\,2^{-j}$、$j = 0, \dots, 47$。X0 の経路の標本と同じ `STEPS`）。傾きと比は「最後の 10 段」でなく「使えた段の最後の 10 段」: 丸めの雑音（半径を $1 + 2^{-20}$ 倍した格子・角度を $2^{-20}$ ずらした格子との差の中央値の小さいほう）が $10^{-3} M$ を超えた段、$M \le 10^{-13}\lvert L\rvert$（計算の精度の下限。ここまで来れば縮んだ扱い）、値の出る格子の点が最初の段の半分より少ない段、追っていた山が丸めで見えなくなった段から先は使わない（$\frac{e^{x+y} - 1 - x - y}{\sqrt{x^2+y^2}}$ は $r \approx 10^{-6}$ より先が雑音で、使うと $p$ が 0 や負になった。半径だけずらすと $(x^2+y^2)\sin\frac{1}{x^2+y^2}$ の位相が変わって雑音に見えたので、角度もずらして小さいほうを取る）。(3) 山の追跡: 角度を $\theta$ のまま持つと $x^5 y$ の山（幅 $r^4$。$r = 2^{-40}$ で $10^{-48}$ ほど）を $10^{-14}$ まで詰めても表せない。角度を「いちばん近い軸 $k\pi/2$ とそこからのずれ $\delta$」で持ち、前の段の山からは $\ln\lvert\delta\rvert$ の上の黄金分割（$[\ln\lvert\delta\rvert - 12\ln 2,\ \ln\lvert\delta\rvert + 2\ln 2]$、60 回）、格子（720 点）の極大は上位 12 個を $\pm\pi/360$ の区間で黄金分割。山は 8 個残し、どの前の山から来たか（親）を覚える。点 + ずれが相対 $10^{-6}$ より丸められる標本は使わない。(4) 追った経路: 最後に使えた段の最大の山から親をたどった点の列（8 段以上）を 1 つの経路にし、2 列目（$1.5\,r_j$ の円の上の山。前後の段の山の間で黄金分割）と合わせて X0 の `judge_path` で値を出す。形は最後の 10 段の $\ln\lvert v\rvert = \ln c + m \ln u$（$u$ は軸の向きのずれ、$v$ は直交する向きのずれ。残差が 0.05 を超えれば形を出さず「円の上の最大を追った点の列」）。3D の経路の線は X0 の `path_lines` にそのまま載る（`Viewer.ts` は触らない）。(5) **完了の条件の 1 行目は計画と違った**: $\frac{x^3 y}{x^6 + y^2}$ は X0 のべきの経路 $y = x^3$ で既に「存在しない」（計画の「X0 の経路では全部 0」ではない）。X0 が見落とす例は $\frac{x^5 y}{x^{10} + y^2}$（72 本が全部 0）で、追った経路で「存在しない」になる。$x^3 y$ でも追跡は判定と関係なく行い、テストで値と形を確かめた。(6) 「縮まない」は使えた段が 8 以上で比が全部 0.9 を超えるとき。ゆっくり縮む式（$\lvert x\rvert^{0.1}\operatorname{sgn} y$。比 0.93・$p = 0.1$）は両方に当たるので、追った経路が違う値でなければ「縮む」にした。どちらでもなければ「確かめられません」。(7) 結論の変え方: X0 が「近づいて見える」でも、円の上で縮まない・確かめられないなら「判定できません」（2.3 の「近づいて見えます」は円の上の最大も縮むときだけ）。追った経路の値が $L$ と違えば「存在しない」（X0 の「判定できません」も）。X0 が「存在しない」「振動」「∞」のときは結論を変えず、文を添えるだけ。(8) $L$ は X0 の値（違う値・判定できないときは、比べた経路の値）。比べる有限の値が無い（∞・振動）、3 変数のときは計算しない（計画の「無ければ $g(r_{40}, \cdot)$ の中央値」は使わない）。(9) 原点でない点は表せるずれに限りがある: (1, 2) の $\frac{(x-1)^3(y-2)}{(x-1)^6+(y-2)^2}$ は追えて 0.5・$m = 3$、$(x-1)^5$ の形は山が表せる幅より細くなり「判定できません」。(10) 図は閉じた `<details>`（既定で閉じ、閉じている間は描かない）。色は $g - L$ を使えた段の $M$ の最大で割った発散型、使わない段は灰色をかぶせて点線の下、黒い点は追った頂上。山が格子の 1 目盛り（0.5°）より細い段は色に写らないので、そのときだけ一言添える。$M(r)$ は両対数（使えた段は青、使わない段は灰色、縮むときは当てはめた線）。開いても欄の見出しより上の位置は変わらない（開く前後で比べた）。(11) 6 章の「再生・ドラッグ中は前の結果を残す」はしていない（▶ の間も毎回計算する）。時間（release のネイティブ、`--features timing`。X0 の経路と曲面を描く時間を含む）: $\frac{x^5 y}{x^{10}+y^2}$ 103.1 ms、$\frac{x^3 y}{x^6+y^2}$ 83.2 ms、$\frac{x^2y^2}{x^2+y^2}$ 15.7 ms、$\frac{xy}{\sqrt{x^2+y^2}}$ 7.4 ms、$\frac{\sin(x^2+y^2)}{x^2+y^2}$ 10.5 ms、$\frac{xy}{x^2+y^2}$ 9.7 ms（`radial_is_fast`。上限 400 ms）、点 (1, 2) 45.8 ms。円の上の分は 1 行 5〜15 ms ほど。テスト: `cargo test --release --no-fail-fast` 1,212 通過・0 失敗・75 無視、`--features timing --test multilimit` 16 個通過、`npm run check` 誤り 0・警告 0、`npm test` 55 ファイル全部通過。画面（Chrome、5186）: $\frac{x^5 y}{x^{10}+y^2}$ は「極限は存在しません」と「y = 0（x > 0） に沿うと 0、y ≈ 1.00 x^5.00（x > 0） に沿うと 0.5」、$\frac{xy}{x^2+y^2}$・$\frac{x^3 y}{x^6+y^2}$ は X0 の理由に「円の上の差の最大 M(r) が ≈ 0.5 のまま縮みません（山の頂上を追った経路: …）」、$\frac{\sin(x^2+y^2)}{x^2+y^2}$ は「M(r) ≈ 0.167 r^4.00 で縮んで見えます」、$\frac{x^2y^2}{x^2+y^2}$ は「0.250 r^2.00」、$\frac{e^{x+y}-1-x-y}{\sqrt{x^2+y^2}}$ は「0.998 r^1.00」。色の図・$M(r)$ の図を目で確かめた。保存して開き直して同じ（4 行）。▶（近づく先をスライダーで動かす $\frac{(x-a)^3 y}{(x-a)^6+y^2}$）の 1 コマは図を閉じても開いても中央 18 ms・長いタスク 0（主スレッドのスクリプトは閉じて 171 ms/秒、開いて 531〜552 ms/秒）。console のエラーなし |
| X5 | 済み（2026-12-08、ブランチ feat-x5） | `core/src/preimage.rs`（新規。`Dest`・`Branch`・`Found`・`preimages_1d`・`MAX_DESTS`・`preimages_nd`・`MAX_DESTS_ND`・`Equations`（`residuals`・`jacobians`・`solve_from`・`snap`・`isolated`・`at_infinity`）・`BranchLimit`・`PreimageLimit`（`value`・`flatten`・`texts`・`branch_text`・`curve_points`・`marks`））、`parser.rs`（`multi_limit`: `@mlim` の左が名前の組でなければ新しい節 `#plim`（`PLIM`・`PLIM_PAIR`・`preimage_limit`）。片側の印（3 つ目）はこの形だけ）、`expand.rs`（`preimage_limit_value`・`preimage_limit_form`・`preimage_limit_line`・`PreimagePanel`）、`equation.rs`（`Plot::PreimageLimit`・`preimage_limit_line`。種類の名前「極限（→ の左が式）」）、`lib.rs`（`MeshResult::preimage_limit`・`preimage_limit_vars`・`preimage_limit_texts`・`preimage_built`。値の欄（V0）。`MultiMesh` の辺りは触っていない）、`vectorlimit.rs`（`State::code`・`State::value`・`Part::detail`・`Part::sides` を `pub(crate)` にしただけ）、`core/tests/limit_forms.rs`（X5 の 5 個。時間の 1 個は `timing` のときだけ）、`web/src/lib/latex.ts`（`limitApproach`・`multiLimitApproach`: → の左に式を許す）・`latex.test.ts`（10 行）、`preimageLimitText.ts`（新規。`preimageLimitInfo`・`branchText`・`preimageLimitHeadline`・`preimageTargetText`）・`preimageLimitText.test.ts`（新規）、`PreimageLimitPanel.svelte`（新規）、`ExpressionItem.svelte`、`types.ts`（`PreimageLimitResult`・`PreimageLimitBranch`）、`plot.worker.ts`、`App.svelte`、README「極限」の「→ の左に式」。**`multilimit.rs` は触っていない**（使うのは `analyze`・`verdict`・`MultiReport::value`・`num`）。計画との違い: (1) `@mlim` の今の節（X0・X6）は変えず、左が式のときだけ別の節 `#plim`（外の束縛に近づく先と片側、内の `#plim_pair` に左の成分と中身）。`expand.rs` の `limit_expression` でなく、新しい `preimage_limit_form`。(2) `Branch` は `sides: Vec<i8>` でなく `side: i8`（−1 左・0 両側・1 右）。両側の行き先で左右の値が違えば、判定では左右を別の近づき方に数える（$\lim_{x^2\to0}\frac{\lvert x\rvert}{x}$ は「x → 0⁻ で −1、x → 0⁺ で 1」）。判定は X0 の `multilimit::verdict` に近づき方ごとの状態を渡す。(3) `preimages_1d` は誤りを返さず `Found { branches, truncated }`（行き先が無ければ `expand.rs` が「… に近づくような x の近づき方が見つかりません（行き先がありません）」）。格子の点は 2 のべきの分数（½ はちょうど乗る）。接するだけの解は $g'$（記号微分）の二分法、作れなければ黄金分割で詰め、$\lvert g - a\rvert \le 10^{-12}\max(1, \lvert a\rvert)$ なら解。(4) **計画に無かった除外**: 丸めでちょうど $a$ になった所（$e^x$ の $x < -745$ のアンダーフロー、$1 + e^x$ の $x < -37$）が解に見えたので、0 の続く所の端は隣の値が丸めの大きさ（$1024\varepsilon\lvert a\rvert + 10^{-290}$）より大きいときだけ、極小も値が丸めの大きさより大きいときだけ調べる。1 つだけの 0 も、両隣が丸めの大きさなら解にしない（画面の WASM では $x = -710, \dots, -744$ の整数の所だけ $e^x$ がちょうど 0 になり、$\lim_{e^x\to0}$ に 35 個の偽の行き先が出た。ネイティブのテストでは出ない）。格子の端で 0 が続く所の端も解にしない。(5) 64 個を超えたら、1 つ内側の尺度で見つけた分までにして「行き先が多すぎます（\|x\| ≤ 64 の 41 個で調べました）」の形（$\lim_{\sin x\to0}\cos x$。最初の尺度で超えたら 0 に近い 64 個）。(6) 多変数: 計画のニュートン法でなく、減衰つきのガウス・ニュートン法（レーベンバーグ・マーカート）を全部の初めの点でまとめて進める（線に並ぶ解・接するだけの解でヤコビ行列が退化しても止まらないため）。初めの点は尺度 $4^k$（$k = 0..5$）の 2 変数 7 × 7・3 変数 5 × 5 × 5 の格子を少しずらしたもの。解は 2⁻¹⁰ の倍数に寄せる（(1, 1) が 1 + 2⁻⁵² にならないように）。孤立の確かめは、小さな円・球の上の最小でなく、ヤコビ行列式（行の大きさの積の 10⁻⁸ 倍より大きければ孤立）、退化していれば ε ずらした点から解き直して別の解に着かないか。無限遠の確かめは半径 $2^4 \sim 2^{20}$ の円（720 の向き）・球（2,074 の向き）の上の最小が縮むか。無限遠を孤立より先に調べる（$(e^x, y) \to (0, 0)$ はアンダーフローの所が線に並ぶ解に見えるため）。行き先は 16 個まで（`MAX_DESTS_ND`。1 つごとに X0 の経路を全部調べるので）。(7) 束縛（D15）: 左の文字は構文の段階で束縛し（定義の名前は除く）、展開でパラメータを除く（`a` がスライダーなら $\lim_{ax\to1}$ の変数は $x$。使ったパラメータに `a` が入る）。近づく先に変数を使えば「近づく先にも使っています」。(8) 図: 1 変数は元の関数の点線（`limitSource` の欄をそのまま使う）と、行き先ごとの極限の白丸 $(x_0, L)$。2 変数は 3D で中身の曲面（薄く）と、近づいて見える行き先の上の白丸。2D・3 変数は行き先の点の白丸。回転・座標系・座標の複素数化では描かない。(9) パネル: 計画の「x → 1（x² → 1）: 1」の括弧の中は行ごとに同じなので、見出しの下に 1 回だけ「→ の左の式が 1 に近づく近づき方（行き先）ごとの極限」と出し、行は「x → 1」と「≈ 1」（多変数は「どの経路でも 1 に近づいて見えます」か根拠の経路）。打ち切ったら知らせの行。(10) 書けないもの（誤り）: 近づく先の ∞、座標を使う形（点ごと）、中身・左の成分の組、中身に極限の変数を使う積分・Σ、数列の条件 n ∈ ℕ、組の左の片側。気づいたこと: 左の文字を構文の段階で束縛するので、定義の引数を → の左に書く形（`F(a)=\lim_{ax\to1}…`）は、引数 `a` も極限の変数になる。README の「多変数の極限」の「書けないもの」の「→ の左の式」は、X1 を取り込んだ後に消して「→ の左に式」へ案内した（1 行だけ）。1 変数の $\lim_{x\to0}x^2$ は今までの道（`limit.rs`）でも WASM で ≈ 3.16 × 10⁻³⁰ になり、$\lim_{x^2\to0}x^2$ も同じ値になる。時間（release のネイティブ、`--features timing`、3 回の最短。ほかの作業ツリーのビルド中）: 1 変数 0.6〜2.3 ms（$\sin x \to 0$ が 2.3 ms）、多変数 1.8〜9.9 ms（上限 50 ms・500 ms）。画面（WASM、5183）: 1 変数の行 1〜18 ms、2 変数は 2D で 18 ms・3D で 114〜173 ms（中身の曲面と、X1 の円の上の判定を行き先ごとに含む）、3 変数 4 ms。X1（5e3e3b9）を取り込んだ（ぶつかったのは `lib.rs` の `pub mod` の 1 行だけ）。テスト: `cargo test --release --no-fail-fast` 1,222 通過・0 失敗・76 無視、`--features timing --test limit_forms preimage` 5 個通過、`npm run check` 誤り 0・警告 0、`npm test` 57 ファイル全部通過。画面（Chrome、5183）: 1 変数 10 行（指示書の例と $e^x \to 0$・$\sin x \to 0$・`y=1+\lim_{2x\to1}x^2`・スライダー `a` の `\lim_{ax\to1}x^2`）、多変数 4 行、2D の 3 行の結論・行き先の行・値の欄、2D の $x^3$ の点線と (1, 1)・(−1, −1) の白丸、2 変数の 2D の (±1, 0) の白丸と 3D の薄い曲面の上の白丸を確かめた。保存して開き直して同じ（3 場面）。console の誤り 0 **直し（2026-12-09、コミット 61707c4、ブランチ fix-x5-bind。12/9 に利用者が「おすすめどおり」で決定）**: 上の「気づいたこと」の、定義の引数を → の左に書く形 $F(a)=\lim_{ax\to1}x^2$ で引数 $a$ も極限の変数になるのを直した。前: $F(2)$ は「近づける変数が決まりません（→ の左の変数 a, x の数と、成分の数 1 が違います）」、同じ名前のスライダー $a = 5$ があるとスライダーの値で $\frac1{25}$。後: $F(2) = \frac14$（$x \to \frac12$）、スライダー $a$ があっても引数が優先（今の定義の決まりと同じ。使ったパラメータに $a$ は入らない）。直し方: 定義を読むとき（`expand.rs` の `Defs::parse`）に `#plim` の束縛から引数を外す（`free_preimage_arguments`。引数と同じ名前を束縛し直す内側の節（$\sum_{a=1}^2$）の中は外さない。左の文字が全部引数なら印 `parser::PLIM_NONE` を置き、「近づける変数が決まりません」）。展開（`preimage_limit_form`）は引数（`#0`）を使う形を「数に決まっていない」誤り（`PLIM_ARGUMENT`）にし、呼び出し $F(2)$ で引数を数にしてから求め直す（1 変数の極限が使う `apply_at_limit_sample` の道）。定義の行そのもの（$y = F(x)$）は「座標を使う、→ の左が式の極限は、まだ書けません（F は F(2) のように、引数に数を入れて使ってください）」（前は上の誤りの文。内部の名前 `#0` は見せない）。変わらないもの: $G(a)=\lim_{x\to a}x^2$ の $G(3) = 9$（スライダー $a$ があっても 9）、ふつうの定義、定義でない $\lim_{ax\to1}x^2$（スライダー $a = 5$ なら 0.04、無ければ誤り）。テスト: `core/tests/limit_forms.rs` の `preimage_definition_arguments`（$F(2)$・$1 + F(4)$・スライダー $a$・ほかのスライダー $b$・近づく先と中身の引数・多変数 $K(a)=\lim_{(ax+y,\,x-y)\to(2,0)}xy$ の $K(1) = 1$・定義の中から $Q(b) = F(b) + 1$・定義の行の誤り・左が引数だけ・Σ で束縛し直す形・$G$・ふつうの定義）。`cargo test --release --no-fail-fast` 1,271 通過・0 失敗・74 無視、`npm run check` 誤り 0・警告 0、`npm test` 62 ファイル全部通過（1 回目は cargo のビルド中に `curtain.test.ts` の時間の確かめが落ち、流し直して通過）。画面（Chrome、5183、WASM）: $F(2)$ ≈ 0.25、$F(4)+1$ ≈ 1.0625、$K(1)$ ≈ 1、$Q(2)$ ≈ 1.25、$G(3) = 9$、$H(2) = 5$、スライダー $a = 5$ を足しても同じ。console の誤り 0 |
| X4 | 済み（2026-12-08、ブランチ feat-x4） | `core/src/sampled.rs`（新規。`Sampler`（標本の求め方・残りの計算量）・`deepen`（2 つの列を浅い所から求め、確かめ 12・16・20・24・32・40・48 個のうち続く 2 回で同じ値なら残りを求めない。求めない所は NaN で埋めて `STEPS` 個にする）・`analyze`（1 変数の標本の道。図の標本を残りの計算量で間引く）・`ONE_VARIABLE_BUDGET` 12,000・`MULTI_BUDGET` 24,000・`MULTI_DEADLINE_MS` 2,000・`BUDGET`）、`multilimit.rs`（`Sampling`（命令列・標本ごと・打ち切り）と `MultiReport::sampling`、`flatten` の最後に 1 つ、`value` の打ち切りの文、`sampled_paths`（2 変数は 45° ごとの直線 8 本と $y - b = (x - a)^2$・$x - a = (y - b)^2$ の両側 4 本、3 変数は直線 8 本・べき 4 本）、`analyze_sampled`、`push_samples` から `path_point` を分け、`judge` から `settle` を分けた、`verdict` の離れ方の比べ方）、`expand.rs`（`BodySampler`、`limit_samples_at`（変数いくつでも）、`sampled_multi_limit`・`multi_limit_point`、`limit_form` の標本の道を `sampled::analyze` に、入れ子の内側・Σ の目印、`arithmetic_sample_error` に Σ の 2 つ、`SAMPLED_DRAWING_NODES`）、`lib.rs`（`mod sampled`、`multi_limit_built` で標本ごとの極限の曲面を 1 辺 40 点まで）、`core/tests/multilimit.rs`（X4 の 4 個。時間の 1 個は `timing` のときだけ）、`web/src/lib/multiLimitText.ts`（`sampling` を読む・打ち切りの理由・標本ごとの添え書き）・`multiLimitText.test.ts`・`types.ts`（`MultiLimitResult.sampling`）、README「極限」「多変数の極限」。**`limit.rs` は触っていない**（gp-iv0 の作業とぶつからないように。使うのは `side_inputs`・`behavior_of`・`same_value`・`Report` の欄）。計画との違い: (1) 新しいファイル `sampled.rs` に標本の配り方を置いた（計画は `expand.rs` の `limit_samples` の上限と `multilimit.rs` だけ）。1 変数の標本の道（極限の変数を使う積分の中身すべて）も浅い所で止まるようにした（入れ子の 1 変数の極限を時間内にするため。`limit::analyze` は変えず、同じ位置・同じ判定の写しを `sampled::analyze` に置いた）。(2) 計画の「`finite_estimate` が収束を決めたら残りを計算しない」は、浅い所までの列（残りは NaN）の `behavior_of` が続く 2 回の確かめで同じ値（同じ符号の ∞）なら止める、にした（1 回だけで止めると、浅い所の Aitken の偶然の一致を拾いうる）。`limit.rs` の判定は列の長さが 48 の前提（`oscillates` が後ろの 24 個を見る）なので、NaN で埋めて渡す。(3) 標本の上限の配り方: 多変数の極限の行は 24,000（1 変数の行は今までどおり 12,000）。まだ調べていない経路に残りを等分して配り（使い残しは次の経路へ）、経路の途中で分け前を使い切った経路は「判定できない」。中身が組なら、標本ごとに調べる成分に計算量と時間を等分する。入れ子の内側の極限の標本も同じ数に数える（内側が上限に届いたら外側の標本の求め方も止まる）。(4) 時間の打ち切り（2 秒）は多変数の極限だけ（1 変数は今までどおり標本の数だけで決める。結果が機械で変わらないように）。打ち切ったら、どの経路でも同じ値・同じ ∞ と出ても「判定できません（計算量の上限…）」にし、違う値・振動の経路が見つかっていれば「存在しません」のまま（見つけた 2 本は確かな根拠なので）。結果の並びの最後の数（0 命令列・1 標本ごと・2 打ち切り）で画面が理由の文を出す。(5) **計画に無かったこと**: 標本ごとに計算する多変数の極限は X1 の円の上の差の最大を調べない（1 段 720 点 × 48 段の積分は重すぎる）。だから「近づいて見えます」は経路 12 本だけの判定で、パネルに「経路を減らし、円の上の差の最大は調べていません」と添える。(6) **計画に無かった目印**: 中身の $\sum^\infty$ の項が極限の変数だけを使う形（$\lim_{x\to0}\frac1x\sum\frac{x^k}{k}$）は、今まで 400 項で打ち切った和の式にして描いていて、1 行に 3.8 秒（ほとんどが 400 項の多項式の曲線）、$|x| \ge 1$ の発散する所にも値を出していた。極限の中身を調べている間は標本ごとの目印にして、点ごとに ∞ までの和（`sum_to_infinity`）を計算する。その点で発散する・項が実数にならない（「Σ が収束しないようです」「Σ の項が実数の値になりません」）標本は NaN（`arithmetic_sample_error`）。座標を使う形は今までどおり打ち切った和。(7) 入れ子 $\lim_{x\to0}\lim_{y\to0}\frac{1}{xy}\int_0^{xy}\cos t\,dt$ は、今は「計算量の上限」でなく、X7 の後の「座標を使う極限の中身に…まだ書けません」になっていた（内側の極限が外側の変数を座標と見ていた）。外側の中身を調べている間に、内側の極限が外側の極限の変数（`#` で始まる内部の名前）だけを使うなら、目印の誤りで外側を標本ごとにし、外側の標本ごとに内側を数として求める（多変数の極限の内側も同じ）。(8) 1 変数の図の標本（学習表示 128 点・曲線 129 点）は、近づく所を調べた後の残りの計算量と、外側の標本 1 つあたりの計算量から、1・2・4・8・16 個に 1 つに間引く（入れ子でなければ今までどおり全部）。(9) 図: 標本ごとの多変数の極限の曲面と経路の線の高さは、積分を決まった点の和にした式（`probing_limit` を立てない展開）で描く。節が 20,000 を超える式（∞ までの和を打ち切った式）・作れない式（入れ子の極限）は描かない（そのときの「打ち切り」の注意は説明に出さない）。曲面は最初の格子を 1 辺 40 点まで（150 のままでは WASM で 3.7 秒）。(10) `multilimit::verdict` の「いちばん離れた経路」は、離れ方の違いが `same` の中なら先の経路を選ぶ（標本ごとの積分で y = x の 0.5 と y = −x の −0.5 が 10⁻¹⁰ ほど違い、根拠が「y = −x（x < 0）」になった。命令列の道の結果は変わらない）。(11) X5（→ の左が式）は今までどおり中身に極限の変数を使う積分・Σ は誤り（行き先が 64 個・16 個までありうるので、行き先ごとに標本の道を回すと 2 秒に収まらない。配るなら行き先ごとの分け前が要る）。X6 の成分ごとの道（1 変数）は今の `limit_form` のままで、標本ごとの成分も新しい道を通る。時間（release のネイティブ、`--features timing`、3 回の最短。ほかの作業ツリーのビルド中）: 表の 1 行目 57.7 ms、2 行目 131.5 ms、3 行目 72.4 ms、4 行目 87.9 ms（上限 2 秒・1 秒・2 秒・2 秒）、中身が組の行 11.0 ms、打ち切る行（入れ子の多変数）467.4 ms。画面（Chrome、5183、WASM）: 1 行目 684〜770 ms（ほとんどが曲面。1 辺 40 点にする前は 3.6〜3.8 秒）、2 行目 188〜230 ms、3 行目 133〜631 ms、4 行目 83〜126 ms、組 15 ms、打ち切る行 337〜414 ms、$\lim_{(x,y)\to(0,0)}\frac{1}{x+y}\sum\frac{(x+y)^k}{k}$ 403 ms（1 に近づいて見える。y = −x の 2 本は定義されない）。テスト: `cargo test --release --no-fail-fast` 1,225 通過・0 失敗・77 無視、`--features timing --test multilimit` 20 個通過（`notation`・`limit_forms`・`improper`・`convergence`・`values` も `timing` で全部通過）、`npm run check` 誤り 0・警告 0、`npm test` 57 ファイル全部通過。画面で確かめたこと: 表の 4 つの式の結論・値の欄（≈ 1、存在しない式は値なしで「y = 0（x > 0） に沿うと 0、y = x（x > 0） に沿うと 0.5」）、標本ごとの添え書き、打ち切りの理由の文、3D の曲面（$\sin(xy)/(xy)$ の形）と経路の線。console の誤り 0 **2026-12-09 の直し（ブランチ fix-x4-circle、コミット: efa2c0d。区切りの質問 (1)、利用者「おすすめどおり」）**: (5) の円の上の差の最大を、間引いて調べるようにした。`multiradial.rs`: `coarse_radial`・`add_coarse_radial`・`SampledCircle`（標本ごとの円の上の中身。上限・時間に届いたら `stopped`）・`Probe`（`Circle` と共通の形）・`circle_points`・`decide`（`radial` の判定を分けた）・`Levels`・`near`・`Angle::grid_of`・`COARSE_ANGLES` 48・`COARSE_LEVELS` 12・`COARSE_PEAKS` 2・`COARSE_GRID_PEAKS` 2・`COARSE_STEPS` 14・`COARSE_TIE`、`Radial::angles`（並びの K。今まで `ANGLES` 固定）、`trace` の `refine`（粗い山を ln|δ| の ±ln 2 で 60 回詰め直してから経路の値と形を出す）、`highest` の `tie`。`multilimit.rs` の `analyze_sampled` の最後で `add_coarse_radial`。2 変数で経路 12 本が「近づいて見える」ときだけ、経路の残りの計算量と同じ 2 秒の中で、格子 48 点 × 12 段まで、段ごとに格子の極大 2 個と前の段の山 2 個を 14 回の黄金分割で詰める（前の段の山は、前々段からの ln|δ| の動きで次の位置を見込み ±1.5 ln 2 を探す。見込めなければ [−6 ln 2, +2 ln 2]）。X1 の丸めの雑音（半径・向きをずらした格子）は見ない代わりに、$M(r)$ が最初の段の $10^{-11}$ 倍か $10^{-13}\lvert L\rvert$ 以下で精度の下限、最後の 3 段続けて 0.6 倍より速く縮めば 4 段目でやめる（表の 1 行目は 48 点 × 4 段、$p = 4.00$）。判定の見直しは X1 と同じ（縮まない → 追った経路が違う値なら「存在しません」、縮むか分からない → 「判定できません」）。縮んで見えても結論は「近づいて見えます」のまま、パネルに「円の上の差の最大は粗く調べました（48 点 × 4 段）。M(r) ≈ 0.0417 r^4.00 で縮んで見えます」（`multiLimitText.ts` の `radialNote`）、標本ごとの添え書きは「（経路を減らしています）」（円の上を調べなかった行は今までの文）。極座標の図の「1 目盛り」の角度を格子の点の数から（`MultiLimitRadial.svelte`。48 点なら 7.5°）。違う値・振動の経路が見つかった行・打ち切った行は円の上を調べない（判定が変わらないので計算を足さない。表の 3 行目の時間は変わらない）。前後の判定: $\frac{y\int_0^{x^3}e^{-t^2}dt}{x^6+y^2}$・$\frac{1}{x^6+y^2}\int_0^{x^3y}\cos t\,dt$・$\frac{x^3y}{x^6+y^2}\sum_{k\ge0}(xy)^k$ と点 (1, 2) に移した形は、経路 12 本がどれも 0 で「どの経路でも 0 に近づいて見えます」だった → 「極限は存在しません（y = 0（x > 0） に沿うと 0、y ≈ 1.00 x^3.00（x > 0） に沿うと 0.5）」（cos の形は、負の山がわずかに高く「y ≈ −1.00 x^3.00（x > 0） に沿うと −0.5」）。$y = x^2$ の形（$x^2y/(x^4+y^2)$ を包んだ式）は前から経路で「存在しません」。時間（release のネイティブ、`--features timing`、3 回の最短。前 → 後。ほかの作業ツリーのビルド中）: 表の 1 行目 33.7 → 40.3 ms（1.20 倍）、3 行目 53.1 → 52.7 ms、2 行目 85.9 → 88.5 ms、4 行目 64.8 → 65.5 ms、組の行 8.9 → 12.3 ms、打ち切る行 300.1 → 313.8 ms、新しい例 81.1・290.6・748.6 ms（上限 2 秒）。画面（Chrome、5185、WASM。新しいページに 1 行、計算担当の中の時間 3 回）: 1 行目 257〜315 ms、3 行目 202〜216 ms、$e^{-t^2}$ の例 349〜470 ms、cos の例 1,272〜1,684 ms。極座標の図（48 点 × 4 段・12 段）と 3D の追った経路の線を見た。console の誤り 0。テスト: `core/tests/multilimit.rs` に `sampled_ridge_along_a_cubic`（3 つの形と点 (1, 2)、近づく 2 つの式の $p$、違う値の行は調べない）、`integral_inside_multivariable_limit` を「間引いて調べて縮む」に、時間のテストに新しい例 3 行、`multiradial.rs` の `grid_angles` に 48 点。 全体: `cargo test --release --no-fail-fast` 1,271 通過・0 失敗・74 無視、`--features timing --test multilimit` 21 個通過、`npm run check` 誤り 0・警告 0、`npm test` 62 ファイル全部通過。 |

## 1. 調べた結果（2026-11-25）

### 1.1 今ある部品

| 部品 | 場所 | この計画での使い道 |
|---|---|---|
| 定数の式の値の表示 | `web/src/App.svelte` の「陽関数の高さ」の所（1359 行あたり）。頂点の縦の座標（**f32**）の最小 = 最大なら `値 ${formatValue(…)}`（有効 6 桁。1393 行の `formatValue`） | V1 で置き換える |
| 複素平面の点の値の表示 | 同 1396 行の `complexPointText`（頂点の f32 から有効 4 桁） | V1 で置き換える |
| 定数の値をエンジンで計算する入口 | `core/src/lib.rs` の `eval_constant`・`eval_range`（実数だけ。定義は `eval_range` だけが使う）、`equation.rs` の `eval_constant_with`（3321 行） | V0 で、複素数・組・リストも返す形にする |
| `=` の無い式の振り分け | `equation.rs` 1565 行あたり（`chain.exprs.len()` が 1 の所）: 組 → `parametric`・`field`、`complex_plane`（座標も媒介変数も使わず、`i` か複素数のパラメータを使えば点）、それ以外は「縦の座標 = 式」の陽関数 | V0 で「座標も媒介変数も使わない式」をここで拾う |
| 1 変数の極限 | `core/src/limit.rs`（`analyze`・`sequence`・`finite_estimate`・`growing`・`oscillates`・`removable_quotient`）、`expand.rs` の `limit_expression`（2038 行あたり）・`limit_samples`（標本の上限は 12,000。1159 行） | W1・X0〜X7 の 1 本ずつの経路の極限 |
| 極限の結果パネル | `MeshResult::limit_values`（`lib.rs` 270 行）→ `plot.worker.ts` の `limitResult` → `types.ts` の `LimitResult` → `ExpressionItem.svelte` 603 行の `limit-result`・`LimitLesson.svelte`（ε–δ・ε–N。canvas に描く） | X0〜X3 の結果パネルの手本。X3 はそのまま使う |
| ∞ までの和 | `expand.rs` の `sum_to_infinity`（4424 行。そのまま足す → 交代級数の加速 → オイラー・マクローリン） | X3 で、値が出ないときの判定に回す |
| 広義積分 | `integrate.rs`・`quad.rs`。テストは `core/tests/improper.rs`（発散の理由の文に「発散」「収束しません」が入る） | X3。`eval_constant` の挙動は変えない |
| 記号微分・勾配 | `diff.rs` の `diff`・`add`・`mul` など、`expand.rs` の `vector_operator`（2717 行。$\nabla$ は座標 x, y, z だけ） | W0 |
| 点での値 | `@at(式, x, a, y, b)`（`expand.rs` 1416 行。LaTeX は `\left.式\right|_{x=a}`） | W0 の $D_{\mathbf u} f(a, b)$ |
| ベクトルの名前 | `\mathbf{u}`・`\vec{u}` → `{vec_u}`（`latex.ts` 865 行あたり） | W0 の向き |
| ⚙ の項目を足す道（手本は曲率の色分け N2） | `types.ts` のビットの定数 → `plot.worker.ts` 137 行の `req.flags & (…)`（キャッシュの鍵）→ `lib.rs` の `plot` の中、`build` の直後 → `MeshResult` のフィールドと getter → `ExpressionItem.svelte` | W2 |
| 使っているビット | `flags` のビット 0〜9 が使用中（8・9 は `PLOT_PREVIEW`・`PLOT_VALUE_COLOR`）、13（8192）・14（16384）は文書 1 | この文書は **10（1024）** を W2 に使う |

### 1.2 計算エンジンで確かめた今の動き

`core/tests/` に一時的なテストを置き、`plot`（3 次元、表示範囲 $[-3, 3]^3$）と `eval_constant` で確かめた（終わったので消した）。

**近似値の表示**

| 式（エンジンの文字列） | `eval_constant`（f64） | `plot` の頂点の縦（f32） | 画面に今出るもの |
|---|---|---|---|
| `1+2` | 3 | 3 | 値 3 |
| `1/3` | 0.333333333333333315 | 0.33333334 | 値 0.333333（6 桁） |
| `π 10^(8)` | 314159265.358979 | **9**（表示範囲の 3 倍で止めている。`mesh.rs` 416 行の `clamp`） | **値 9**・表示範囲の外（**間違い**） |
| `10^(50)` | $10^{50}$ | **9** | **値 9**（間違い） |
| `10^(-50)` | $10^{-50}$ | **0**（f32 で 0 になる） | **値 0**（間違い） |
| `sin(π)` | $1.2246 \times 10^{-16}$ | $1.2246 \times 10^{-16}$ | 値 1.22465e−16 |
| `1+2i`・`e^(i π/3)` | 誤り「実数の値になりません」 | 複素平面の点 | 点の値（4 桁） |
| `ln(-1)`（値は $\pi i$） | 誤り | 縦が NaN（点にならない） | 何も出ない |
| `[1,2,3]`・`[1,2,3]^2` | 誤り | 平面 3 枚（`z = f(x, y) × 3`） | 何も出ない（最小 ≠ 最大） |
| `(1,2,3)`・`(1,2) + (3,4)` | 誤り | 媒介変数表示の曲線（長さの無い点） | 「点」 |
| `f(2)`（定義 `f(x) = x^2`） | 誤り（`eval_constant` は定義を使わない） | 4 | 値 4 |
| `g(1,2)`（`g(x,y) = x y`） | 誤り | 2 | 値 2 |
| `@int(t,0,1) t^2`・`@sum(k,1,∞) 1/k^2`・`@lim(x,0) sin(x)/x` | 正しい値 | 正しい値（f32） | 値（6 桁） |
| `1/0`・`0/0` | 誤り | NaN | 何も出ない |
| 2D 表示の定数 | — | 線（`mesh.curve`） | **何も出ない**（`App.svelte` が `!res.mesh.curve` の時だけ読む） |

**方向微分**: 記法は無い。`D_{\mathbf{u}}f` は `latex.ts` で `D_({vec_u})f`（数列 D の項 × f）になる。`\nabla_{\mathbf u}` は差分の記号として誤り。
内積の形 `(@grad(x^2 y))(cos(1), sin(1), 0)` を `@at` で点に入れると $3.0026802\ldots$ で正しい（$\nabla$ は x, y, z の 3 成分）。
`\frac{\partial f}{\partial x}\left(1,2\right)` は `@diff(x) f (1,2)` になり、点での値にならない（関数 × 組）。**W0 で同じ落とし穴を避ける**

**多変数の極限**: `\lim_{(x,y)\to(0,0)}` は `latex.ts` で誤り（「lim の下に x → a の形で」）。`\lim_{x\to0,y\to0}` も誤り。
繰り返しの極限（`@lim(x,0) (@lim(y,0) …)`）と、経路を代入した 1 変数の極限は今でも正しく求まる:

| 式 | 結果 |
|---|---|
| $\lim_{x\to0}\lim_{y\to0} \dfrac{x^2-y^2}{x^2+y^2}$ / 順番を逆 | $-1$ / $1$ |
| $\dfrac{xy}{x^2+y^2}$ を $y = mx$ で（$m = 0, 1, 2$） | $0,\ 0.5,\ 0.4$ |
| $\dfrac{x^2 y}{x^4 + y^2}$ を $y = c x^2$ で（$c = \tfrac12, 1, 2$）/ $y = 0.5x$ で | $0.4,\ 0.5,\ 0.4$ / $0$ |
| $\dfrac{h^2 \cos^2 1 \cdot h \sin 1}{h^2} / h$（$\tfrac{x^2 y}{x^2+y^2}$ の原点での方向微分の定義） | $\cos^2 1 \sin 1 = 0.2456477482\ldots$ |
| $(\lvert h\cos 1\rvert + \lvert h \sin 1\rvert)/h$、$h \to 0$ / $h \to 0^+$ | 「左極限と右極限が一致しません」/ $1.3817732907$ |

1 つの極限の計算は 0.1 ms ほど（初等関数）。積分を含む繰り返しの極限 `@lim(x,0) (@lim(y,0) (@int(t,0,x y) cos t)/(x y))` は
「極限の標本の計算量が上限に達しました」（47 ms）。

**広義積分・級数**

| 式 | 今の結果 | 正しくは |
|---|---|---|
| $\sum_{k=1}^\infty 1/k^2$、$\sum k/2^k$、$\sum k!/k^k$、$\sum (-1)^{k+1}/k$ | 値（0.2〜4 ms） | 同じ |
| $\sum 1/k$、$\sum (-1)^k$ | 誤り「Σ が収束しないようです」 | 発散・振動 |
| $\sum 1/k^{1.01}$（$\approx 100.58$）、$\sum 1/\left(k \ln(k+1)^2\right)$（収束） | 同じ誤り（88 ms） | 収束するが、数値では値を出せない |
| $\sum_{k \ge 2} 1/(k \ln k)$ | 同じ誤り | 発散（とても遅い） |
| $\int_1^\infty 1/x$、$\int_0^1 1/x$ | 誤り（発散の理由つき） | 発散 |
| $\int_1^\infty x^{-1.01}$（$= 100$） | 誤り「収束しないようです」（41 ms） | 収束 |
| $\int_0^\infty \sin x$ / $\int_0^\infty \frac{\sin x}{x}$ | 誤り「振動が小さくならない」/ $\pi/2$ | 同じ |
| $\lim_{x\to\infty} \int_1^x \frac{dt}{t}$ | 右の極限 $+\infty$（極限のパネル） | 同じ |
| $\lim_{n\to\infty}\sum_{k=1}^{n} \frac{1}{2^k}$ | 1 | 同じ |
| $\lim_{n\to\infty}\sum_{k=1}^{n} \frac{1}{k^2}$ | **「極限の収束を数値計算で確認できません」** | $\pi^2/6$ |
| $\lim_{n\to\infty}\sum_{k=1}^{n} \frac1k$ | 「確認できません」 | $+\infty$ |
| $\lim_{n\to\infty}\sum_{k=1}^{n} (-1)^k$ | 振動 | 同じ |

部分和の極限が弱いのは、数列の標本の添字が 4,096 まで（$\Sigma$ の項が 2,000 を超えると 512 まで）で、`@sum(k,1,n)` を添字ごとに展開し直しているため（`limit.rs` の `sequence`）。
対数の速さの発散の検出（`growing` の `logarithmic`）は、倍にするごとの増分が $10^{-6}$ の相対差で一定であることを求めるので、
$S_{2N} - S_N = \ln 2 + O(1/N)$ の調和級数は $N = 4096$ では通らない。

**極限の書き方の広さ**（X5〜X7 のために確かめた）

| 式 | 今の結果 |
|---|---|
| `\lim_{2x\to1}`・`\lim_{x^2\to0}`（→ の左が式） | `latex.ts` で誤り「lim の下に x → a の形で」（左は変数の名前だけ） |
| $\lim_{t\to x} \frac{\sin t - \sin x}{t - x}$、$\lim_{h\to0} \frac{\sin(x+h) - \sin x}{h}$、$\lim_{t\to\infty}(1 + x/t)^t$（中身・近づく先に座標） | 誤り「変数 'x' はここでは使えません」（2D でも 3D でも） |
| `z = @lim(h,0) ((x+h)^2 y - x^2 y)/h` | 同じく描けない。極限の結果を式に組み込めるのは、極限そのものが定数のときだけ（`z = @lim(t,0) sin(t)/t + x` は描ける） |
| $\lim_{t\to a} t^2$（$a$ はスライダー） | スライダーなら使える。未定義の $a$ は誤り |
| $\lim_{t\to0} \left(\frac{\sin t}{t}, \frac{1 - \cos t}{t}\right)$（中身がベクトル） | 誤り「組 (a, b, c) は式の中では使えません」 |

### 1.3 無いもの

- f64 の値を画面に返す道（今は f32 の頂点から読んでいて、表示範囲の外・とても小さい値・2D 表示・複素数・リスト・組で間違うか、出ない）
- 方向微分の記法と、定義の極限で確かめる仕組み
- 多変数の極限の記法・経路・極座標の図
- 部分和を累積で計算する道、収束の判定の目安
- → の左を式にする書き方（$\lim_{2x\to1}$）、ベクトルの極限、座標を使う極限（結果が座標の関数になるもの）

## 2. 全体の決めごと

### 2.1 値はエンジンが f64 で出し、画面は書式だけを受け持つ

頂点の座標（f32、しかも表示範囲で止めている）から値を読むのをやめる。エンジンが**展開した後の式**を f64 で計算して数で返し、
画面（`web/src/lib/valueText.ts`、新規）が文字列にする。表示の向き・回転・2D/3D・座標系に関係なく、同じ式なら同じ値を出す。

### 2.2 厳密値を後で足せる形

値の 1 つ 1 つを「近似値」と「厳密値（この計画では常に無し）」の組で持つ。画面は「厳密値があれば先に出し、近似値を ≈ で添える」と書いておく
（今は厳密値が無いので近似値だけ）。将来の厳密値の計画は、エンジンで `exact` を埋めるだけで画面に出る。

```text
= √2          ← 将来（厳密値あり）: 厳密値 ＋ 小さく「≈ 1.414213562」
≈ 1.414213562 ← この計画
```

### 2.3 数値で言えることの言葉

| 状況 | 出す言葉 | 出さない言葉 |
|---|---|---|
| 2 つの経路で違う有限の値に近づく、ある経路で発散・振動する | **極限は存在しません**（経路と値を添える） | — |
| 調べた経路が全部同じ値 $L$、極座標の円の上の $\lvert f - L\rvert$ の最大も縮む | **どの経路でも $L$ に近づいて見えます**（数値では、存在するとは言い切れません） | 「存在します」「$= L$」 |
| 経路の極限が求まらない（計算できない・振動の判定ができない） | **判定できません** | — |
| 級数・広義積分の値が数値で出た | 収束（値 ≈ …）※今と同じ | — |
| 値が出ず、項の大きさが $k^{-p}$ の形に見える | **収束の目安**／**発散の目安**（$p \approx 1.01$） | 「収束します」 |
| 方向微分で、記号の値（$\nabla f \cdot \hat{\mathbf u}$）と定義の極限が食い違う | **この点で $f$ は微分可能ではありません**（理由を添える） | — |
| 座標の関数としての極限（X7）で、ある点の極限が判定できない・存在しない | その点は描かない（穴）。説明に「判定できない点 12 個・極限が無い点 40 個」 | — |
| → の左が式（X5）で、行き先（$g(x) = a$ の解）ごとに違う値 | **極限は存在しません**（「$x \to 1$ では 1、$x \to -1$ では $-1$」） | — |
| 記号の値と定義の極限が一致 | 値だけ | 「微分可能です」（全方向で 1 次でも、微分可能とは限らない。6 章） |

「存在しない」「微分可能ではない」は、数値の誤差を見込んでも言える場合だけ（違いが誤差の見積もりの 100 倍以上）。
判定に使った数（経路の式と値、$p$ など）は必ず添える。

### 2.4 方向微分の 2 つの求め方

$$D_{\mathbf u} f(\mathbf a) = \lim_{h \to 0} \frac{f(\mathbf a + h\hat{\mathbf u}) - f(\mathbf a)}{h}, \qquad \hat{\mathbf u} = \frac{\mathbf u}{\lVert\mathbf u\rVert}$$

が定義。$f$ が $\mathbf a$ で微分可能なら $D_{\mathbf u} f(\mathbf a) = \nabla f(\mathbf a) \cdot \hat{\mathbf u}$。

- **式（点を決めない）**: $\nabla f \cdot \hat{\mathbf u}$ を記号微分で作る（W0）。曲面・曲線として描ける
- **点での値**: 記号の値に加えて、定義の極限（1 変数の極限 `limit::analyze`）でも求め、食い違えば知らせる（W1）。
  さらに 8 方向で極限を求め、$\theta \mapsto D_{(\cos\theta, \sin\theta)} f(\mathbf a)$ が $A\cos\theta + B\sin\theta$ の形でなければ「$\mathbf u$ について 1 次でない」と知らせる

### 2.5 実装の土台（全体の作り）

**新しいファイル**

| ファイル | 中身 |
|---|---|
| `core/src/value.rs` | 定数の式の値（V0）。`Values`・`Shown` |
| `core/src/directional.rs` | 方向微分の点での確かめ（W1）、学習表示のための標本（W2） |
| `core/src/multilimit.rs` | 多変数の極限: 経路（X0）、極座標の円の上の最大と経路の追跡（X1） |
| `core/src/convergence.rs` | 部分和の累積（X2）、収束の判定の目安（X3） |
| `core/src/preimage.rs` | → の左が式の極限の行き先（$g(\mathbf x) = \mathbf a$ の解と ±∞）を求める（X5） |
| `core/src/pointwise.rs` | 座標の関数としての極限を、点ごとにまとめて計算する命令（X7） |
| `web/src/lib/valueText.ts`・`valueText.test.ts` | 値の書式（V1） |
| `web/src/lib/DirectionalLesson.svelte` | 方向微分の学習表示（W2） |
| `web/src/lib/MultiLimitPanel.svelte` | 多変数の極限の結果パネルと極座標の図（X0・X1） |
| `core/tests/values.rs`・`directional.rs`・`multilimit.rs`・`convergence.rs`・`limit_forms.rs` | 物差し |

**データの形（下書き）**

```rust
// value.rs
pub enum Approx { Real(f64), Complex(f64, f64) }
/// 画面に出す数 1 つ。exact は将来の厳密値（LaTeX）。この計画では常に None
pub struct Shown { pub approx: Approx, pub exact: Option<String> }
pub enum Shape { Scalar, Tuple, List, ListOfTuples }
pub struct Values {
    pub shape: Shape,
    pub items: Vec<Vec<Shown>>,  // Scalar: [[v]]、Tuple: [[v1, v2, v3]]、List: [[v1], [v2], …]
    pub total: usize,            // リストの全部の個数（items は先頭 64 個まで）
    pub numeric: bool,           // 積分・極限・∞ の和・差分の微分・常微分方程式を通ったか（V1 で「≈」にする）
}

// multilimit.rs
pub enum PathKind { Line { theta: f64 }, Power { c: f64, k: f64, swap: bool }, Traced }
pub struct PathResult { pub kind: PathKind, pub behavior: crate::limit::Behavior, pub samples: Vec<[f64; 3]> }
pub enum Verdict { NotExist { a: usize, b: usize }, Diverges { path: usize }, LooksLike(f64), Unknown }
pub struct MultiReport {
    pub vars: Vec<String>, pub point: Vec<f64>,
    pub paths: Vec<PathResult>, pub verdict: Verdict,
    pub radial: Option<Radial>,   // X1（2 変数のときだけ）
}
pub struct Radial { pub r: Vec<f64>, pub sup: Vec<f64>, pub power: Option<f64>, pub grid: Vec<f32> /* θ × log r の g の値 */ }
```

**画面までの道**

1. 値（V0）: `MeshResult` に `values: Vec<f64>`（下の並び）と getter。ビットは使わない（定数の式でだけ計算し、計算は 1 回の `eval_batch`）
   `[形 (0 なし, 1 数, 2 組, 3 リスト, 4 組のリスト), 個数, 1 個の長さ, numeric (0/1), 全部の個数, (re, im) × 個数 × 長さ]`
2. `plot.worker.ts`: `values` を読んで `PlotResponse` の `value?: ShownValue` に入れる（`limitResult` と同じ所）
3. `App.svelte`: `item.value = res.value`。「陽関数の高さ」の値の行を消す（V1）
4. `ExpressionItem.svelte`: 式の行の右下に値（Desmos と同じ位置）
5. 方向微分の学習表示（W2）だけ新しいビット `PLOT_DIRECTIONAL = 1024`（パネルを開いている間だけ標本を作る）
6. 多変数の極限（X0・X1）・収束の判定（X3）は、その行の目的そのものなのでビットを使わない。`MeshResult` に `multi_limit: Vec<f64>`・`convergence: Vec<f64>` と getter

## 3. 決めたこと（2026-11-25。D1〜D11 は全部おすすめの案で決まった。D12〜D15 は利用者の要望から決めた）

| # | 内容 | 決まったこと |
|---|---|---|
| D1 | 値の桁数 | **有効 10 桁**（末尾の 0 は消す）。値を押すと 17 桁（f64 を正確に戻せる桁）に切り替わり、もう一度押すと戻る |
| D2 | 「=」と「≈」 | 数値の手続き（積分・極限・∞ の和・差分の微分・常微分方程式）を通った値と、10 桁に丸めた値は「**≈**」、それ以外（10 桁で f64 がそのまま戻る）は「**=**」 |
| D3 | 値を出す場所 | 式の行の**右下**（Desmos と同じ）。今の説明の行（種類・三角形の数・時間）とは分ける |
| D4 | 定数の式の図形 | **今のまま描く**（3D は平面 $z = c$、2D は直線。README にある決まり） |
| D5 | 方向微分の書き方 | `D_{\mathbf u} f`・`D_{\vec u} f`・`D_{(1, 2)} f`（**太字・矢印・組だけ**）。`D_u` は今までどおり数列 $D$ の $u$ 番目の項 |
| D6 | 向き $\mathbf u$ の長さ | **単位ベクトルに直して計算**し、説明に「$\hat{\mathbf u} = \mathbf u / \lVert\mathbf u\rVert$ で計算」と出す |
| D7 | 定義の極限 | **両側**（$h \to 0$）。両側が無く片側（$h \to 0^+$）だけあるときは、その値も添える |
| D8 | 多変数の極限の書き方 | `\lim_{(x,y)\to(a,b)}`（**組**。3 変数まで）と、ベクトルの名前 `\lim_{\mathbf x\to\mathbf a}`（D13）。`\lim_{x\to a,\ y\to b}` は「組で書いてください」の誤り。**2026-12-08 に利用者が改めた（コンマの極限は組の極限と読む）**: 名前を並べた `\lim_{x,y\to0}` は `\lim_{(x,y)\to(0,0)}`、`\lim_{x,y\to(a,b)}` は `\lim_{(x,y)\to(a,b)}` と同じ（略した書き方の Q5。`web/src/lib/latex.ts` の `listedLimitApproach`）。別々に近づける形 `\lim_{x\to a,\ y\to b}` は今までどおり誤り |
| D9 | 多変数の極限の図 | 3D: 元の関数の曲面（点の近く、薄く）と、経路を曲面の上の線で描く（値で色分け）。パネル: 極座標 $g(r, \theta)$ の色の図と $\max_\theta \lvert g - L\rvert$ の線 |
| D10 | 広義積分・級数の判定を出す場所 | 1 行に $\sum^{\infty}$・広義積分だけを書いた行で、**値が出ないときに**極限と同じ結果パネル（部分和の点・部分積分の線・判定・目安）を出す。値が出るときは今と同じ（値だけ） |
| D11 | 判定の目安（比・べき $p$） | 「目安」と書いて出す。確かな理由（項が 0 に近づかない）とは分けて書く |
| D12 | → の左を式にする（$\lim_{2x\to1}$・$\lim_{x^2\to0}$。多変数は $\lim_{(x+y,\,x-y)\to(2,0)}$） | 意味は「$g(x)$ が $a$ に近づくような $x$ の近づき方の全部」。$g(x) = a$ の解（と、$g \to a$ になる $\pm\infty$）を全部求め、**行き先ごとに**今の極限を求める。全部で同じ値ならその値、違えば「存在しません」（行き先と値を添える）。片側 $g(x) \to a^{+}$ は、各行き先の近くで $g(x) > a$ になる側から。多変数は成分の数 = 変数の数で、解が孤立した点のときだけ（解が線に並ぶなら誤り） |
| D13 | ベクトル | **中身がベクトル**なら成分ごとの極限（全部の成分が収束すれば、そのベクトル。1 つでも発散・振動・判定できなければ、その成分を名指しする）。**ベクトルの名前の変数** `\lim_{\mathbf x\to\mathbf a} f(\mathbf x)` は $\mathbf x = (x, y)$ か $(x, y, z)$（成分の数は $\mathbf a$ から。$\mathbf a$ が `\mathbf 0` なら $f$ の引数の数から） |
| D14 | 近づく先・中身に座標（$\lim_{t\to x}$・$\lim_{h\to0}\frac{f(x+h)-f(x)}{h}$） | 結果は**座標の関数**として描く（2D は曲線、3D は曲面。式の中に組み込んでもよい）。点ごとに極限を求め、判定できない点・極限が無い点は描かない（穴）。数を説明に出す |
| D15 | どの文字が極限の変数か | **→ の左に出てくる文字**（パラメータ・定義の名前を除く）が極限の変数（束縛される）。右と中身のそれ以外の文字は、座標・パラメータのまま。左の文字の数と成分の数が合わなければ「近づける変数が決まりません」。`\lim_{x\to x}` は誤り |

## 4. ステップの一覧

| # | 内容 | 前提 | 大きさ | 担当 |
|---|---|---|---|---|
| V0 | エンジンが定数の式の値を f64 で返す（複素数・組・リスト・定義した関数・極限の行） | — | 中 | B |
| V1 | 値の表示（書式・場所・「=」と「≈」・17 桁）。f32 から読む道を消す | V0 | 小〜中 | C |
| W0 | 方向微分の記法 $D_{\mathbf u} f$ と、記号微分での展開 | — | 中 | B |
| W1 | 点での方向微分を定義の極限でも求め、微分可能でない点を知らせる | W0, V0 | 中 | A |
| W2 | 学習表示（$\mathbf u$ を回すと切り口と接線が動く・$\theta$ の関数のグラフ） | W1 | 中 | B |
| X2 | 部分和の列を累積で計算し、対数の速さの発散も見分ける | — | 中 | B |
| X3 | 広義積分・級数を極限の仲間として出す（判定と目安） | X2 | 中〜大 | A |
| X0 | 多変数の極限の記法と、経路の極限 | — | 大 | A |
| X1 | 極座標の図 $g(r, \theta)$ と、円の上の最大・経路の追跡 | X0 | 大 | A |
| X4 | 極限の中の積分・級数（多変数の極限でも時間内に） | X0, X2 | 中 | B |
| X5 | → の左を式にする（$\lim_{2x\to1}$、多変数 $\lim_{(x+y,\,x-y)\to(2,0)}$） | X0 | 中〜大 | A |
| X6 | ベクトルの極限（中身がベクトル・`\lim_{\mathbf x\to\mathbf a}`） | X0 | 中 | B |
| X7 | 近づく先・中身に座標を置く（結果が座標の関数） | X2 | 大 | A |

**おすすめの順番**: V0 → V1 → W0 → W1 → W2 → X2 → X3 → X7 → X0 → X1 → X6 → X5 → X4。
X7（座標の関数としての極限）は 1 変数でも効果が大きい（$\lim_{h\to0}\frac{f(x+h)-f(x)}{h}$ が導関数のグラフになる）ので、多変数より先にする。多変数の部分（2 変数の点ごと）は X0 の後に足す。
V は全部の土台（値の書式は W・X のパネルでも使う）。X2・X3 は今の極限のパネルに乗るので、多変数（X0・X1）より先にすると早く効果が出る。

## 5. ステップごとの指示書

共通の決まり: コメントと README は日本語。`core/` で `cargo test --release`、`web/` で `npm test` と `npm run check` が通ること。
テストのエラーの中身は WASM 以外では読めない（`JsError` を作るとパニックする）ので、計算エンジンの内側の関数（`Result<_, String>` を返すもの）を
テストから呼ぶか、`std::panic::catch_unwind` で成功・失敗を見る。`plot` を通すテストは `core/tests/notation.rs` の `run_flags` と同じ形。

### V0: エンジンが定数の式の値を f64 で返す

- **担当**: B（理由: 計算は 1 回の評価だが、どの図形の種類（陽関数・複素平面の点・リスト・組・極限）でも同じ値を拾う所を間違えやすい）
- **目的**: 1.2 の表の「間違い」「何も出ない」を、全部 f64 の値にする
- **触るファイル**: `core/src/value.rs`（新規）、`core/src/equation.rs`（振り分けの所）、`core/src/expand.rs`（数値の手続きの印）、
  `core/src/lib.rs`（`MeshResult::values`）、`core/tests/values.rs`（新規）
- **やること**
  1. `=` の無い式の振り分け（`equation.rs` 1565 行あたり、`chain.exprs.len()` が 1 の所）で、展開した後の式 `e` が**座標も媒介変数も使わない**なら、
     `e` を thread_local（`LAST_EXPLICIT` と同じ形の `LAST_VALUE`）に入れる。リスト `[…]`・組 `(…)`・複素数の点も、ここを通る前に入れる
     （組は `parametric` に、点は `complex_plane` に行く前）。**展開した後の式かどうかを実装時に確かめる**（積分・極限が数になっていること）
  2. 極限だけの行（`Plot::Limit`）は、`report.value()` を値にする（有限・$\pm\infty$。求まらなければ値なし）
  3. `lib.rs` の `plot` の中で `value::of_expr(&e, &consts)` を呼び、`MeshResult` の `values` に 2.5 の並びで入れる。座標を使う式（`x + 1`）は空
  4. 数値の手続きの印: `expand.rs` に thread_local の `NUMERIC_USED: Cell<bool>` を置き、積分・極限・∞ の和・差分で微分した関数（表の無い関数の導関数）・
     常微分方程式の所で立てる。`plot` の始めに倒す（`expand::used_params` を空にする所と同じ）
  5. 値が NaN・$\pm\infty$ もそのまま返す（書式は V1）
- **実装の土台**

  ```rust
  pub fn of_expr(e: &Expr, params: &Params) -> Result<Option<Values>, String> {
      // 1. 形を決める: Expr::List(items) → List（中身が組なら ListOfTuples）、Expr::Tuple(items) → Tuple、それ以外 → Scalar
      //    リストは先頭 64 個だけ計算し、total に全部の数（リストの展開を先にするなら、展開の上限 256 個のまま）
      // 2. 成分ごとに Program::compile_with(&item, &[], params)?、eval_batch(&[], &mut out) で 1 回だけ計算
      // 3. 値 z: im == 0 なら Approx::Real(z.re)、そうでなければ Complex(z.re, z.im)（as_real は使わない。ln(−1) を NaN にしないため）
      // 4. numeric = expand::numeric_used()
  }
  pub fn flatten(v: &Values) -> Vec<f64> { /* 2.5 の並び。Real は (re, 0) */ }
  ```

- **やらないこと**: 行列の値（M7 の描き方がある）、厳密値、パラメータの定義の行 `a = 2`（スライダーが値を出している）
- **完了の条件**（`core/tests/values.rs`。$\epsilon$ は f64 の 1 ulp）

  | 式 | 値 |
  |---|---|
  | `1+2` | 3（ちょうど）、numeric = false |
  | `sqrt(2)` | `std::f64::consts::SQRT_2` と 1 ulp 以内 |
  | `π 10^(8)` | 314159265.35897931（相対 $10^{-15}$）※表示範囲の外でも |
  | `10^(50)`・`10^(-50)` | $10^{50}$・$10^{-50}$（相対 $10^{-15}$） |
  | `1+2i`・`e^(i π/3)`・`ln(-1)` | $1 + 2i$、$0.5 + 0.8660254037844386i$、$\pi i$（$10^{-15}$） |
  | `[1,2,3]^2` | リスト $[1, 4, 9]$ |
  | `(1,2) + (3,4)`・`@at(@grad(x^2 y), x, 1, y, 2)` | 組 $(4, 6)$・$(4, 1, 0)$ |
  | `f(2)`（`f(x) = x^2`）・`g(1,2)`（`g(x,y) = x y`） | 4・2 |
  | `@int(t,0,1) t^2`・`@sum(k,1,∞) 1/k^2`・`@lim(x,0) sin(x)/x` | $1/3$・$\pi^2/6$（$10^{-11}$）・1、numeric = true |
  | `1/0` | 値は非有限（NaN か $\infty$） |
  | `x + 1`・`e^(i t)` | 値なし |
  | 2D 表示（`flat = true`）・回転したときの `1+2` | 3 |

  `bench.rs` の時間が増えない（定数でない式では何もしない）
- **壊してはいけないもの**: 描き方（定数の平面・点・リストの平面は今のまま。D4）、`eval_constant` の挙動
- **README**: V1 でまとめて書く

### V1: 値の表示

- **担当**: C（理由: 書式の表が決まっていて、テストの表を写せばよい）
- **触るファイル**: `web/src/lib/valueText.ts`・`valueText.test.ts`（新規）、`types.ts`（`ShownValue`）、`plot.worker.ts`、`App.svelte`、`ExpressionItem.svelte`、README
- **やること**
  1. 書式（D1・D2）。数 1 つ:
     - 0 は `0`。NaN は「定義されません」、$\pm\infty$ は `∞`・`−∞`
     - $10^{-4} \le \lvert v\rvert < 10^{10}$ は `toPrecision(10)` から末尾の 0 と小数点を消す。それ以外は仮数 10 桁と `× 10⁻¹⁶` のような上付きの指数
     - 負の符号は `−`（今の `formatValue` と同じ）
     - 複素数は `a + bi`・`a − bi`（虚部が 0 なら実数だけ、実部が 0 なら `bi`。$\pm1$ は `i`・`−i`）
     - 組は `(a, b, c)`、リストは `[a, b, c]`（10 個まで。それより多ければ先頭 10 個と `…（全 200 個）`）
     - 「=」か「≈」: `numeric` なら「≈」。そうでなければ、出した文字列を `Number()` で読み戻して元の f64 と全部一致すれば「=」、1 つでも違えば「≈」
     - 押すと 17 桁（`String(v)` の最短の表し方）と切り替え
  2. `ExpressionItem.svelte`: 式の行の右下に `<output class="value">`（D3）。押すと桁を切り替え、長押しでコピー（端末の決まりに合わせる）
  3. `App.svelte`: 「陽関数の高さ」の所の `値 ${formatValue(…)}` と `complexPointText` の値の部分を消す。
     「値が表示範囲の外なので、見えません」は、V0 の f64 の値（実数 1 つ）と縦の表示範囲から判定し直す（`10^{50}` で正しく出る）
  4. 極限のパネルの数（`limitNumber`）も同じ書式にする
  5. README: 「値の表示」の段落（書式の表の抜粋と、「近似値です。厳密値は出しません」）
- **実装の土台**

  ```ts
  // types.ts
  export interface ShownValue {
    shape: 'scalar' | 'tuple' | 'list' | 'listOfTuples'
    items: { re: number; im: number }[][]
    total: number
    numeric: boolean
    exact?: string[][]   // 将来の厳密値（LaTeX）。この計画では使わない
  }
  // valueText.ts
  export function formatNumber(v: number, digits = 10): string
  export function formatComplex(z: { re: number; im: number }, digits = 10): string
  export function valueText(v: ShownValue, full = false): { relation: '=' | '≈' | ''; text: string }
  ```

- **完了の条件**（`valueText.test.ts`）

  | 値（f64） | numeric | 表示 |
  |---|---|---|
  | 3 | いいえ | `= 3` |
  | $\sqrt2$ | いいえ | `≈ 1.414213562` |
  | 0.30000000000000004（`0.1+0.2`） | いいえ | `≈ 0.3` |
  | 314159265.35897931 | いいえ | `≈ 314159265.4` |
  | $10^{50}$（f64 の最近値） | いいえ | `= 1 × 10⁵⁰` |
  | $1.2246467991473532 \times 10^{-16}$ | いいえ | `≈ 1.224646799 × 10⁻¹⁶` |
  | $-2.5$ | いいえ | `= −2.5` |
  | $1 + 2i$ / $0.5 + 0.8660254037844386i$ / $\pi i$ | いいえ | `= 1 + 2i` / `≈ 0.5 + 0.8660254038i` / `≈ 3.141592654i` |
  | リスト $[1, 4, 9]$ / 組 $(4, 1, 0)$ | いいえ | `= [1, 4, 9]` / `= (4, 1, 0)` |
  | 1〜200 のリスト | いいえ | `= [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, …]（全 200 個）` |
  | $1/3$ | はい | `≈ 0.3333333333` |
  | 2（積分の値がちょうど 2） | はい | `≈ 2` |
  | NaN | — | `定義されません` |
  | $\sqrt2$ を押した後 | いいえ | `≈ 1.4142135623730951` |

  画面: `10^{50}` の行に「値 9」が出ない。2D 表示でも値が出る
- **壊してはいけないもの**: 説明の行（種類・三角形の数・時間）、複素平面の点の「表示範囲の外か、値が計算できません」の知らせ、極限のパネル

### W0: 方向微分の記法と、記号微分での展開

- **担当**: B（理由: 記法の読み分け（数列の項 $D_n$ と、関数の点での値 $f(1, 2)$）に注意が要る。計算は既存の記号微分）
- **平たい説明**（README にも書く）: $D_{\mathbf u} f$ は、点から向き $\mathbf u$ に進んだときの $f$ の増え方（坂の傾き）。
  $\mathbf u = (1, 0)$ なら $\partial f / \partial x$、$\mathbf u = (0, 1)$ なら $\partial f / \partial y$
- **触るファイル**: `web/src/lib/latex.ts`（`D_{…}` の読み分け）、`core/src/parser.rs`（演算子 `ddir`）、`core/src/expand.rs`（展開）、
  `core/tests/directional.rs`（新規）、`web/src/lib/latex.test.ts`、README
- **やること**
  1. `latex.ts`: `D_{\mathbf{u}}`・`D_{\vec{u}}`・`D_{\boldsymbol{u}}`・`D_{\left(a,b\right)}` のあと（D5）:
     - 直後が「1 文字の名前 + 括弧の引数」（`f\left(1,2\right)`）なら `@at(@ddir(U) f, x, 1, y, 2)`（引数 3 つなら z まで）。**関数の点での値**（$f'(2)$ と同じ読み方）
     - それ以外は ` @ddir(U) ` を前に置く（直後の項に掛かる。$\frac{d}{dx}$ と同じ）
     - 下付きが太字・矢印・組でない `D_{u}`・`D_{n}` は今のまま（数列の項）
  2. `parser.rs`: `ddir` を「括弧の中は式 1 つ、中身は直後の項」の演算子として足す（今の `Binder` は 1 つ目が変数の名前でないといけないので、
     新しい種類 `OpKind::Directed` を足すか、`Binder` の読み方を広げる。合う方でよい）
  3. `expand.rs` の展開（下の土台）。向きが定数で長さ 0 なら「向きのベクトルが 0 です」。次元と関数の引数の数が合わなければ
     「f は 2 変数ですが、向きは 3 次元です」
  4. 説明に「$\hat{\mathbf u} = \mathbf u / \lVert\mathbf u\rVert$ で計算」（D6。$\mathbf u$ が単位ベクトルなら出さない）
- **実装の土台**

  ```rust
  /// D_u f = Σ_i (∂f/∂x_i) u_i / |u|（座標は x, y, z の先頭 n 個。n は u の成分の数 = 2 か 3）
  fn directional(&mut self, u: &Expr, body: &Expr) -> Result<Expr, String> {
      const XYZ: [&str; 3] = ["x", "y", "z"];
      let comps = match self.val(u)? { Val::S(Expr::Tuple(c)) if (2..=3).contains(&c.len()) => c, _ => return Err("向きは 2 つか 3 つの成分のベクトルで書いてください".into()) };
      let n = comps.len();
      let f = match self.val(body)? {
          Val::S(s) => s,
          Val::Fn { arity, body } if arity == n => apply_body(&body, &XYZ[..n].iter().map(|c| Expr::Var((*c).into())).collect::<Vec<_>>()),
          Val::Fn { arity, .. } => return Err(format!("関数は {arity} 変数ですが、向きは {n} 次元です")),
      };
      let norm = sqrt(Σ comps[i]^2);           // 定数なら値を確かめ、0 なら Err
      Σ_i mul(diff(&f, XYZ[i])?, div(comps[i], norm))
  }
  ```

- **やらないこと**: 4 変数以上、座標系（極座標など）での方向微分、$\nabla_{\mathbf u}$（今は差分の記号）
- **完了の条件**（`core/tests/directional.rs` と `latex.test.ts`）
  - `D_{\left(1,1\right)}\left(x^2y\right)` の曲面が $z = (2xy + x^2)/\sqrt2$ と表示範囲の格子で $10^{-12}$ 以内
  - `D_{\mathbf{u}}f\left(1,2\right)`（`f(x,y) = x^2 y`、`\mathbf{u} = (3, 4)`）の値が $16/5 = 3.2$（$10^{-12}$。V0 の値）
  - `D_{\left(1,1,1\right)}f\left(1,2,3\right)`（`f(x,y,z) = xyz`）が $11/\sqrt3$
  - `D_{\left(0,0\right)}f` は「向きのベクトルが 0 です」、`D_{n}` を使う数列の式（`D_{n} = 1/n`）は今と同じ
  - `latex.test.ts`: 上の 3 つの変換結果の文字列
- **README**: 「方向微分」の段落（書き方・平たい説明・単位ベクトルに直すこと）

### W1: 点での方向微分を定義の極限でも求める

- **担当**: A（理由: 記号の値と極限の値の食い違いの判定を間違えると、「微分可能ではない」を黙って言い間違える）
- **目的**: $\nabla f \cdot \hat{\mathbf u}$ が使えない点（微分可能でない点）で、正しい値か、無いことを出す（2.3・2.4）
- **触るファイル**: `core/src/directional.rs`（新規）、`core/src/expand.rs`（`@at(@ddir…)` を見つけたとき）、`core/src/lib.rs`（`ddir_report`）、
  `web/src/lib/ExpressionItem.svelte`（説明）、`core/tests/directional.rs`
- **やること**
  1. 点での値（`@at(@ddir(u) f, …)` で点がどれも定数）のとき、記号の値 $S$ に加えて、$q(h) = \dfrac{f(\mathbf a + h\hat{\mathbf u}) - f(\mathbf a)}{h}$ の
     $h \to 0$ の極限を `limit::analyze`（両側）で求める
  2. 判定（2.3 の言葉）:
     - $f(\mathbf a)$ が定義されない → 値なし「$f(\mathbf a)$ が定義されていないので、方向微分はありません」
     - 両側の極限 $L$ があり、$\lvert S - L\rvert \le 10^{-6} \max(1, \lvert L\rvert)$ → 値 $S$
     - 両側の極限 $L$ があり、$S$ と違う（か $S$ が NaN）→ 値 $L$、説明「この点で $f$ は微分可能ではないので、$\nabla f \cdot \hat{\mathbf u}$ は使えません（定義の極限で計算）」
     - 両側が無い（左右の極限が違う）→ 値なし「両側の方向微分はありません」、右の極限があれば「$h \to 0^+$ なら …」（D7）
  3. 2 変数なら 8 方向 $\theta_k = k\pi/4$ でも $L(\theta_k)$ を求め、$A\cos\theta + B\sin\theta$ に最小二乗で合わせた残りが
     $10^{-6} \max_k \lvert L(\theta_k)\rvert$ を超えたら「方向微分は $\mathbf u$ について 1 次ではありません（だから微分可能ではありません）」
  4. 結果は `MeshResult::ddir_report()`: `[S, 両側の状態, L, 右の状態, 右の値, 1 次か (0 いいえ / 1 はい / 2 不明)]`。画面は値（V1）の下に説明
- **実装の土台**

  ```rust
  pub struct DirReport { pub symbolic: f64, pub two_sided: Behavior, pub right: Behavior, pub linear: Option<bool> }
  pub fn check(f: &Expr, vars: &[&str], a: &[f64], u_hat: &[f64], params: &Params) -> Result<DirReport, String> {
      // q(h) を Expr で作る: (f(a + h û) − f(a)) / h（f に a_i + h û_i を代入。h は利用者が打てない名前 "#h"）
      // Program::compile_with(&q, &["#h"], params) → limit::program_samples を標本にして limit::analyze(…, 0.0, 0, None, false)
      // removable_quotient（Taylor 係数）は q の分母 h で効くので、そのまま渡してよい
  }
  ```

- **やらないこと**: 微分可能であることの判定（言わない。6 章）、3 変数での 1 次かの判定（方向が球面になるので、まず 2 変数だけ）
- **完了の条件**（`core/tests/directional.rs`）

  | $f$、点、$\mathbf u$ | 期待 |
  |---|---|
  | $x^2 y$、$(1, 2)$、$(3, 4)$ | 値 3.2、記号と極限が $10^{-8}$ で一致、1 次 |
  | $\sin x \, e^y$、$(0, 0)$、$(1, 1)$ | 値 $1/\sqrt2$ |
  | $\begin{cases} \frac{x^2 y}{x^2 + y^2} & (x, y) \ne (0, 0) \\ 0 & \text{それ以外} \end{cases}$、原点、$(\cos 1, \sin 1)$ | 値 $\cos^2 1 \sin 1 = 0.24564774821694$（$10^{-8}$）、「微分可能ではない」、1 次でない |
  | $\lvert x\rvert + \lvert y\rvert$、原点、$(\cos 1, \sin 1)$ | 値なし（両側なし）、$h \to 0^+$ なら $\cos 1 + \sin 1 = 1.3817732907$ |
  | $\sqrt{x^2 + y^2}$、原点、$(1, 0)$ | 値なし、$h \to 0^+$ なら 1 |
  | $1/x$、$(0, 1)$ | 「$f(\mathbf a)$ が定義されていない」 |

  1 つの点で 20 ms 以内（8 方向を含む）
- **README**: 「方向微分」の段落に、微分可能でない点の例（上の表の 3 つ目）

### W2: 方向微分の学習表示

- **担当**: B（理由: ⚙ のビットと新しいパネル。計算は W1 の部品）
- **平たい説明**: 曲面 $z = f(x, y)$ を、点 $\mathbf a$ を通り向き $\mathbf u$ の縦の平面で切ると、切り口は 1 本の曲線になる。
  その曲線の $\mathbf a$ での傾きが $D_{\mathbf u} f(\mathbf a)$。$\mathbf u$ を回すと傾きが変わり、勾配 $\nabla f$ の向きでいちばん急（値 $\lVert\nabla f\rVert$）、
  それと直角な向きで 0（等高線の向き）になる
- **触るファイル**: `web/src/lib/DirectionalLesson.svelte`（新規）、`ExpressionItem.svelte`、`types.ts`（`PLOT_DIRECTIONAL = 1024`）、
  `plot.worker.ts`（137 行のキャッシュの鍵にビットを足す）、`Viewer.ts`（切り口の平面・曲線・接線）、`core/src/directional.rs`・`lib.rs`
- **やること**
  1. 2 変数の点での方向微分の行に、極限のパネルと同じ形の「向きを回して見る」を出す。開いている間だけビット 1024 を立てる
  2. エンジンは 1 回だけ、点の周りの標本を返す: $f(\mathbf a + r(\cos\theta_j, \sin\theta_j))$（$\theta_j = 5° \times j$、72 本。
     $r$ は $[-R, R]$ を 65 点。$R$ は表示範囲の横の幅の $1/4$）と、W1 の $L(\theta_j)$（微分可能なら $\nabla f \cdot (\cos\theta_j, \sin\theta_j)$ の式の値）
  3. パネル: $\theta$ のスライダー（▶ で回し続ける）、$\hat{\mathbf u} = (\cos\theta, \sin\theta)$ と値、canvas に $\theta \mapsto D_{\hat{\mathbf u}} f(\mathbf a)$ のグラフ
     （$[0, 2\pi]$、今の $\theta$ の印、最大・最小・0 の所の印と「勾配の向き」「等高線の向き」の言葉）
  4. 3D: 縦の平面（半透明の長方形）、切り口の曲線、点 $(\mathbf a, f(\mathbf a))$、傾き $D_{\hat{\mathbf u}} f$ の接線。
     $\theta$ を動かしても**エンジンに頼まない**（2 の標本を、隣の $\theta_j$ の間で線形に補間）
  5. 微分可能でない点（W1）では、グラフが $A\cos\theta + B\sin\theta$ の形にならないことが見える（説明も出す）
  6. 3 変数では値だけ（「図は 2 変数だけ」）
- **実装の土台**

  ```rust
  /// 学習表示の標本: [R, f(a), 72 × 65 の f の値 …, 72 個の L(θ_j) …]
  pub fn lesson_samples(f: &Program, a: [f64; 2], radius: f64, slopes: &[f64; 72]) -> Vec<f64>;
  ```

  ```ts
  // DirectionalLesson.svelte: θ から、両隣の j と重み w を求めて
  // 切り口の点 k: (a + r_k û, (1 − w) F[j][k] + w F[j+1][k])、接線: z = f(a) + g(θ) r（g も同じ補間。微分可能なら ∇f·û の式で正確に）
  ```

- **完了の条件**
  - $f = x^2 y$、$\mathbf a = (1, 2)$: グラフの最大が $\sqrt{17} = 4.1231056256$（$\theta = \operatorname{atan2}(1, 4) = 0.2449786631$）、
    0 になる所が $\theta = 1.8157749899$ と $4.9573676435$（どれも $10^{-6}$）
  - 切り口の点が曲面の上（標本の $\theta_j$ で $\lvert z - f\rvert < 10^{-12}$）。接線の傾きがパネルの値と $10^{-9}$ で一致
  - $\theta$ のスライダーを動かしている間、計算担当への依頼が増えない（`plotClient` の依頼の数で確かめる）
  - ビット 1024 を立てないとき、結果が今と同じ
- **README**: 「方向微分」の段落に学習表示

### X2: 部分和の列を累積で計算する

- **担当**: B（理由: 今の `limit::sequence` に標本の作り方を足すだけ。判定の言葉は今のまま）
- **目的**: $\lim_{n\to\infty}\sum_{k=1}^{n} a_k$ を、項 $2^{20}$ 個まで速く調べる（1.2 で、$1/k^2$ が「確認できません」になっている）
- **触るファイル**: `core/src/convergence.rs`（新規）、`core/src/expand.rs`（`limit_expression`）、`core/src/limit.rs`（`growing`）、`core/tests/convergence.rs`（新規）
- **やること**
  1. `limit_expression` で、数列の極限の中身が「上の端が極限の変数の $\Sigma$」（`@sum(k, a, n) 項`。項は $n$ を使わない）なら、
     項の `Program` を 1 つ作り、$k = a, a+1, \dots$ の値を 4,096 個ずつ `eval_batch` して**累積**（Neumaier の補償つき和。`sum_to_infinity` と同じ）し、
     $S_n$ の表から `sequence` の標本を返す。添字の上限を $2^{20}$ にする（今は 4,096）
  2. 対数の速さの発散: $d_j = S_{2^{j+1}} - S_{2^j}$ の列が正の定数 $c$ に近づく（$d_j$ を `finite_estimate` で外挿して $c > 10^{-3} \max(1, \lvert S\rvert)$）なら
     $+\infty$（負なら $-\infty$）。`growing` の `logarithmic` の条件（相対 $10^{-6}$ で一定）を、この外挿に替えるか、並べて使う
  3. 項が $n$ を使う式（$\sum_{k=1}^{n} \frac{1}{n + k}$）は今の道のまま
- **実装の土台**

  ```rust
  /// 項 term(k)（k = start, start+1, …）の部分和 S_n を、n = 添字の一覧（昇順）の所だけ返す
  pub fn partial_sums(term: &Program, start: i64, at: &[u64]) -> Result<Vec<f64>, String> {
      // k を 4096 個ずつ増やしながら eval_batch → 補償つきで足し、at の次の添字に来たら記録。項が NaN なら、それ以降は NaN
      // 上限 2^20 項。時間は初等関数の項で 30 ms ほどのはず（実装時に測る）
  }
  ```

- **完了の条件**（`core/tests/convergence.rs`。`plot` で極限だけの行として）

  | 式 | 結果 | 時間 |
  |---|---|---|
  | $\lim_{n\to\infty}\sum_{k=1}^{n} \frac{1}{k^2}$ | $\pi^2/6$（$10^{-8}$） | 100 ms 以内 |
  | $\lim_{n\to\infty}\sum_{k=1}^{n} \frac{1}{k^{1.5}}$ | $\zeta(1.5) = 2.612375348685488$（$10^{-6}$） | 同 |
  | $\lim_{n\to\infty}\sum_{k=1}^{n} \frac1k$ | $+\infty$ に発散 | 同 |
  | $\lim_{n\to\infty}\sum_{k=1}^{n} (-1)^k$ | 振動 | 同 |
  | $\lim_{n\to\infty}\sum_{k=1}^{n} \frac{1}{2^k}$、$\lim_{n\to\infty} (1 + 1/n)^n$ | 1、$e$（今と同じ） | — |

  `notation.rs` の数列の極限のテストが全部通る
- **README**: 「数列の極限」の段落に「部分和は $2^{20}$ 項まで」

### X3: 広義積分・級数を極限の仲間として出す

- **担当**: A（理由: 判定の目安（$p$ の推定）がずれると、発散する級数に「収束の目安」と出してしまう。$\sum 1/(k \ln k)$ が落とし穴）
- **平たい説明**（README にも書く）: $\sum_{k=1}^\infty a_k$ は部分和 $S_N = \sum_{k=1}^N a_k$ の $N \to \infty$ の極限、
  $\int_a^\infty f\,dx$ は $F(R) = \int_a^R f\,dx$ の $R \to \infty$ の極限。だから、極限と同じパネルで、$S_N$ や $F(R)$ がどう動くかを見せる
- **触るファイル**: `core/src/convergence.rs`、`core/src/equation.rs`（1 行に $\sum^\infty$・広義積分だけの行）、`core/src/lib.rs`（`convergence`）、
  `web/src/lib/ExpressionItem.svelte`（極限のパネルに「判定の目安」の欄）、`core/tests/convergence.rs`、README
- **やること**
  1. 1 行に `@sum(k, a, ∞) 項` か広義積分（∞ の端、または端で中身が発散する積分）だけがあり、**値が出ないとき**（今は誤りになる所。D10）、
     誤りの代わりに `Plot::Limit` を作る: 級数は X2 の部分和を `Graph::Sequence`、積分は $F(R)$（$R$ は ∞ の端なら $a + 2^j$、有限の端 $c$ なら $c \pm 2^{-j}$）を `Graph::Sampled`
  2. 判定は今の `Report`（収束・$\pm\infty$・振動・判定できない）
  3. 「判定の目安」（D11。値が出なかったときだけ）: 級数
     - **項の極限**: $\lim a_k$（`limit::sequence`）が 0 でない有限の値か振動 → 「項が 0 に近づかないので発散（第 $n$ 項判定法）」（確かな理由として出す）
     - **比**: $\rho = \lim \lvert a_{k+1}/a_k\rvert$。$\rho < 1$「収束の目安」、$\rho > 1$「発散の目安」、$\rho = 1$「比では決まりません」
     - **べき**: $\lvert a_k\rvert \approx C k^{-p}$ を、$k \in [2^{10}, 2^{15}]$ と $[2^{15}, 2^{20}]$ の 2 つの範囲で両対数の傾きから推定。
       2 つの $p$ の差が $0.02$ 以下なら、$p > 1$「収束の目安（$p \approx 1.01$）」、$p \le 1$「発散の目安」。差が大きければ「項は $k^{-p}$ の形ではありません」
     - **交代**: 符号が交互で $\lvert a_k\rvert$ が単調に減って 0 に近づく → 「交代級数なので収束（ライプニッツ）」
     積分は、∞ の端で $\lvert f\rvert \approx C x^{-p}$（同じ 2 つの範囲）、有限の端 $c$ で $\lvert f\rvert \approx C\lvert x - c\rvert^{-p}$（$p < 1$ で収束の目安）
  4. `eval_constant` は今のまま誤りを返す（`core/tests/improper.rs` の `refused` を壊さない）。変わるのは `plot` の 1 行だけの道
- **実装の土台**

  ```rust
  pub enum Hint { TermNotZero, Ratio(f64), Power { p: f64, stable: bool }, Alternating, EndPower { at: f64, p: f64, stable: bool } }
  pub struct ConvergenceReport { pub report: crate::limit::Report, pub hints: Vec<Hint> }
  pub fn series(term: &Program, start: i64) -> Result<ConvergenceReport, String>;
  pub fn improper(f: &Program, a: f64, b: f64) -> Result<ConvergenceReport, String>;
  /// 両対数の傾き: log|a_k| を log k に最小二乗で合わせる（k は範囲の中の 2 のべき 6 点と、その 3/2 倍の点）
  fn power(values: &[(f64, f64)]) -> Option<f64>;
  ```

  `MeshResult::convergence()`: `[目安の数, (種類, 値, 安定 0/1) × 目安の数]`。画面は種類ごとに決まった文を組み立てる
- **完了の条件**（`core/tests/convergence.rs`）

  | 式 | 判定 | 目安 |
  |---|---|---|
  | $\sum_{k=1}^\infty \frac1k$ | $+\infty$ に発散 | $p \approx 1.00$（発散の目安） |
  | $\sum_{k=1}^\infty (-1)^k$ | 振動 | 項が 0 に近づかない |
  | $\sum_{k=1}^\infty \frac{1}{k^{1.01}}$ | 判定できない（値は出ない） | $p = 1.01 \pm 0.005$（収束の目安） |
  | $\sum_{k=2}^\infty \frac{1}{k \ln k}$ | 「収束」と出さない | 「$k^{-p}$ の形ではありません」か発散の目安。**収束の目安を出さない** |
  | $\sum_{k=1}^\infty \frac{1}{k (\ln(k+1))^2}$ | 「収束」と出さない（値が出ない） | 収束の目安を出してよいが、$p$ の安定は求めない |
  | $\sum_{k=1}^\infty \frac{(-1)^{k+1}}{k}$ | 値 $\ln 2$（今と同じ。パネルは出さない） | — |
  | $\int_1^\infty \frac{dx}{x}$・$\int_0^1 \frac{dx}{x}$ | $+\infty$ に発散 | $p \approx 1$ |
  | $\int_1^\infty x^{-1.01}\,dx$ | 判定できない | $p \approx 1.01$（収束の目安） |
  | $\int_0^\infty \sin x\,dx$ | 振動 | — |
  | $\sum \frac{1}{k^2}$・$\int_0^\infty \frac{\sin x}{x}\,dx$ | 値（今と同じ。パネルは出さない） | — |

  1 行 200 ms 以内。`core/tests/improper.rs` が全部通る
- **README**: 「級数・広義積分の収束」の段落（平たい説明、判定と目安の違い、目安は証明ではないこと）

### X0: 多変数の極限の記法と、経路の極限

- **担当**: A（理由: 経路の選び方と判定の言葉（2.3）を誤ると、存在しない極限に値を出してしまう）
- **平たい説明**（README にも書く）: 1 変数では左右の 2 方向から近づくだけだが、平面では近づき方が無数にある（直線・放物線・らせん…）。
  2 つの近づき方で違う値になれば、極限は存在しない。全部の近づき方を数値で試すことはできないので、「存在する」とは言わない
- **触るファイル**: `web/src/lib/latex.ts`（`\lim_{(x,y)\to(a,b)}`）、`core/src/parser.rs`（`mlim`）、`core/src/multilimit.rs`（新規）、`core/src/expand.rs`・`equation.rs`・`lib.rs`、
  `web/src/lib/MultiLimitPanel.svelte`（新規）・`ExpressionItem.svelte`・`Viewer.ts`、`core/tests/multilimit.rs`（新規）、README
- **やること**
  1. `latex.ts`: `\lim_{\left(x,y\right)\to\left(a,b\right)}` → ` @mlim((x,y),(a,b)) `（3 変数も同じ。変数の数と点の成分の数が違えば誤り）。
     `\lim_{x\to a, y\to b}` は「多変数の極限は (x, y) → (a, b) の形で書いてください」（D8）。
     この形は X5（左が式）・X6（ベクトルの名前）でもそのまま使う
  2. `parser.rs`: `mlim` は、括弧の中は式 2 つ（左の組と近づく先）、中身は直後の項（W0 の `ddir` と同じ種類の演算子）。
     束縛する変数は、左の組の中の文字（D15）。この段では左は変数の名前だけを許す（式は X5）
  3. 経路（2 変数。点 $(a, b)$ からのずれを $s \to 0^+$ で）:
     - 直線 $(a + s\cos\theta_k,\ b + s\sin\theta_k)$、$\theta_k = k\pi/12$（24 本）
     - べき $y - b = c\,(x - a)^m$ と $x - a = c\,(y - b)^m$（$m = 2, 3$、$c = \pm\tfrac12, \pm1, \pm2$、$x - a = \pm s$ の両側）
     3 変数は、直線 26 本（立方体の面・辺・頂点の向き）と、$z - c_0 = (x - a)^2$ など座標の組ごとのべき 12 本
  4. 経路ごとに 1 変数の極限（`limit::analyze`、右から）。標本が全部 NaN の経路（定義されない所を通る）は数えない
  5. 判定（2.3）: 2 本が違う有限の値（差が誤差の見積もりの 100 倍以上）→ 存在しない。1 本でも $\pm\infty$・振動で、ほかに有限の値の経路がある → 存在しない。
     全部 $+\infty$ → 「どの経路でも $+\infty$ に発散して見えます」。全部同じ有限の値 $L$ → 「どの経路でも $L$ に近づいて見えます」（X1 の円の上の判定を足す）
  6. 結果の値（V0）は「近づいて見える」ときだけ $L$（≈）。存在しないときは値なし
  7. 画面（D9）: パネルに結論・違う値の 2 本の経路の式と値（例「$y = 0$ に沿うと 0、$y = x$ に沿うと 0.5」）・経路の一覧（折りたたみ）。
     3D に元の関数の曲面（点の周り、薄く）と経路の線（曲面の上。値で色分け）、経路の行き先の値に白丸
- **実装の土台**

  ```rust
  pub fn analyze(body: &Expr, vars: &[String], point: &[f64], params: &Params, sampler: &mut Sampler) -> Result<MultiReport, String> {
      // 経路ごとに、s の式で中身を書き直す（vars[i] に point[i] + path_i(s) を代入）→ Program（変数 "#s"）
      // → limit::program_samples を標本に limit::analyze(&mut sample, "s", 0.0, 1, removable, false)
      // 中身に積分などがあって Program にできないときは、expand の limit_samples の道（X4）
      // 経路の線（画面用）: s = R·2^{-j}（j = 0..40）の点 (x, y, f) を samples に
  }
  ```

- **やらないこと**: 4 変数以上、記号的な証明（はさみうちの式を作る）、極座標以外の変数変換
- **完了の条件**（`core/tests/multilimit.rs`）

  | 式 | 点 | 結論 | 根拠に出る経路 |
  |---|---|---|---|
  | $\frac{xy}{x^2 + y^2}$ | $(0, 0)$ | 存在しない | 値 0 の経路と 0.5 の経路（$y = x$） |
  | $\frac{x^2 y}{x^4 + y^2}$ | $(0, 0)$ | 存在しない | 直線は全部 0、$y = x^2$ で 0.5 |
  | $\frac{(x-1)(y-2)}{(x-1)^2 + (y-2)^2}$ | $(1, 2)$ | 存在しない | — |
  | $\frac{x^2 y^2}{x^2 + y^2}$ | $(0, 0)$ | 0 に近づいて見える | — |
  | $\frac{\sin(x^2 + y^2)}{x^2 + y^2}$ | $(0, 0)$ | 1 に近づいて見える | — |
  | $\frac{1}{x^2 + y^2}$ | $(0, 0)$ | どの経路でも $+\infty$ | — |
  | $\frac{xy + yz + zx}{x^2 + y^2 + z^2}$ | $(0, 0, 0)$ | 存在しない | 軸で 0、$x = y = z$ で 1 |

  初等関数の式で、2 変数 150 ms・3 変数 300 ms 以内
- **README**: 「多変数の極限」の段落

### X1: 極座標の図と、円の上の最大・経路の追跡

- **担当**: A（理由: 細い山（$y = x^3$ の上だけ値が大きい）を、$r$ を小さくしながら見失わずに追う所がいちばん難しい）
- **平たい説明**: 点を中心に半径 $r$ の円を描き、円の上での $f$ と $L$ の差の最大 $M(r)$ を見る。極限が $L$ であることは、
  $r \to 0$ で $M(r) \to 0$ になることと同じ。$M(r)$ が縮まなければ、円の上に必ず $L$ から離れた点があり、それをつなぐと「違う値に近づく経路」ができる
- **触るファイル**: `core/src/multilimit.rs`、`web/src/lib/MultiLimitPanel.svelte`、`core/tests/multilimit.rs`
- **やること**（2 変数だけ）
  1. $g(r, \theta) = f(a + r\cos\theta,\ b + r\sin\theta)$、$r_j = R \cdot 2^{-j}$（$j = 0, \dots, 40$）、$L$ は X0 の経路の値（無ければ $g(r_{40}, \cdot)$ の中央値）
  2. 各 $r_j$ で $M(r_j) = \max_\theta \lvert g(r_j, \theta) - L\rvert$ を求める: $\theta$ を 720 等分した格子の極大と、**前の $r$ で見つけた山の位置**の両方から、
     黄金分割で山の頂上を $10^{-14}$ まで詰める（山の幅は $r$ とともに細くなるので、前の $r$ の山から続けて追う）
  3. 判定: 最後の 10 段で $M$ が縮んでいく（両対数の傾き $p > 0.05$）→ 「円の上の差の最大も $M(r) \approx C r^{p}$ で縮んで見えます」。
     縮まない（$M(r_{j+1}) / M(r_j) > 0.9$ が最後の 10 段で続く）→ 山の頂上の点の列を経路として 1 変数の極限を求め、値 $L'$ を出して「存在しない」。
     経路の形を $y - b \approx c\,(x - a)^m$ に合わせて（両対数）、「$y \approx 1.0\,x^{3.0}$ に沿うと 0.5」のように添える
  4. 図（D9）: パネルに $g(r, \theta)$ の色の図（横 $\theta \in [0, 2\pi]$、縦 $\log_2 r$、色は $g - L$ を 0 を中心にした発散型の色の表）と、山の頂上の線、
     $M(r)$ の両対数の線。3D に追った経路の線
- **実装の土台**

  ```rust
  pub fn radial(g: &impl Fn(f64, f64) -> f64, radius: f64, limit: f64) -> Radial {
      let mut peaks: Vec<f64> = Vec::new();   // 前の r で見つけた山の θ
      for j in 0..=40 {
          let r = radius * 0.5f64.powi(j);
          // 1. 格子 720 点の |g − L| の極大の θ と、peaks の θ を候補に
          // 2. 候補ごとに、幅 (前の山の幅) の区間で黄金分割（区間の幅が 1e-14 になるまで）
          // 3. 近い候補をまとめ、値の大きい順に 8 個まで peaks に残す。M(r) = 最大値
          // 4. grid に g − L を 720 点（色の図用。f32）
      }
      // 最後の 10 段の傾きと比で判定（やること 3）
  }
  ```

- **完了の条件**（`core/tests/multilimit.rs`）

  | 式 | 期待 |
  |---|---|
  | $\frac{x^3 y}{x^6 + y^2}$（X0 の経路では全部 0） | 存在しない。$M(r) \to 0.5 \pm 0.01$、追った経路の値 $0.5 \pm 10^{-3}$、形 $y \approx x^{m}$ で $m = 3 \pm 0.05$ |
  | $\frac{x^5 y}{x^{10} + y^2}$ | 存在しない（山の幅が $r^4$ でも見失わない）、$m = 5 \pm 0.1$ |
  | $\frac{x^2 y^2}{x^2 + y^2}$ | $p = 2 \pm 0.05$ |
  | $\frac{xy}{\sqrt{x^2 + y^2}}$ | $p = 1 \pm 0.05$ |
  | $\frac{\sin(x^2 + y^2)}{x^2 + y^2}$ | $p = 4 \pm 0.1$（$L = 1$。差は $r^4/6$） |

  2 変数で 400 ms 以内（X0 と合わせて）
- **README**: 「多変数の極限」の段落に、極座標の図の読み方

### X4: 極限の中の積分・級数

- **担当**: B（理由: 今の標本の道（`limit_samples`）の計算量の配り方の仕事）
- **目的**: 利用者の答え (a)「極限の式の中に積分・級数が入る場合」を、多変数でも時間内に
- **触るファイル**: `core/src/expand.rs`（`limit_samples` の上限）、`core/src/multilimit.rs`、`core/tests/multilimit.rs`
- **やること**
  1. 中身を `Program` にできない（積分の端・級数の項が極限の変数を使う）式は、経路の数を減らす（直線 8 本、べき 4 本）
  2. 標本の上限（今は 1 行で 12,000）を、経路ごとに等分して配る。多変数の極限では全体を 24,000 にし、時間は 2 秒で打ち切る（打ち切ったら「判定できません（計算量の上限）」と、調べた経路だけの結果）
  3. 経路の上の標本は $s = R \cdot 2^{-j}$ の 48 点を基本にし、`finite_estimate` が収束を決めたら残りを計算しない
- **完了の条件**

  | 式 | 期待 | 時間 |
  |---|---|---|
  | $\lim_{(x,y)\to(0,0)} \frac{1}{xy}\int_0^{xy} \cos t\,dt$ | 1 に近づいて見える | 2 秒以内 |
  | $\lim_{x\to0} \frac1x \sum_{k=1}^{\infty} \frac{x^k}{k}$ | 1（1 変数。今の道） | 1 秒以内 |
  | $\lim_{(x,y)\to(0,0)} \frac{\int_0^{x} e^{-t^2}dt \cdot y}{x^2 + y^2}$ | 存在しない（$y = x$ で 0.5、$y = 0$ で 0） | 2 秒以内 |
  | $\lim_{x\to0}\lim_{y\to0} \frac{1}{xy}\int_0^{xy} \cos t\,dt$（今「計算量の上限」） | 1 | 2 秒以内 |

- **README**: 「多変数の極限」の段落に、積分・級数を含む式は遅いこと

### X5: → の左を式にする

- **担当**: A（理由: 行き先（$g(x) = a$ の解）を見落とすと、存在しない極限に値を出してしまう。接するだけの解（$x^2 \to 0$）と、無数の解（$\sin x \to 0$）に注意が要る）
- **平たい説明**（README にも書く）: $\lim_{2x \to 1}$ は「$2x$ が 1 に近づくように $x$ を動かす」こと、つまり $x \to \tfrac12$。
  $\lim_{x^2 \to 1}$ では $x$ は 1 にも $-1$ にも近づけるので、両方で同じ値になるときだけ極限がある
- **触るファイル**: `web/src/lib/latex.ts`（→ の左に式を許す）、`core/src/preimage.rs`（新規）、`core/src/expand.rs`（`limit_expression`）、`core/src/multilimit.rs`、
  `ExpressionItem.svelte`（行き先ごとの結果の表）、`core/tests/limit_forms.rs`（新規）、README
- **やること**（D12・D15）
  1. `latex.ts`: → の左が変数の名前 1 つなら今の ` @lim(x,a) `。式なら ` @mlim((2x),(1)) `、片側なら ` @mlim((x^2),(0),1) `。組なら X0 と同じ形
  2. 束縛する変数: 左の式に出てくる文字のうち、パラメータ・定義の名前でないもの。1 変数なら 1 つ、組なら成分の数と同じ数（D15）
  3. 1 変数の行き先（`preimage::preimages_1d`）:
     - $g(x) - a$ を $\lvert x\rvert \le 2^k$（$k = 2, 4, \dots, 20$）の 4,096 点ずつで調べ、符号の変わる所は二分法、$\lvert g - a\rvert$ の極小で値がほぼ 0 の所
       （接するだけの解。$x^2 \to 0$）は $g'$ のニュートン法で詰める。近い解はまとめる
     - $x \to \pm\infty$ で $g \to a$ なら（`limit::analyze`）、$\pm\infty$ も行き先
     - 64 個を超えたら打ち切り、「行き先が多すぎます（$\lvert x\rvert \le R$ の 64 個で調べました）」
     - 行き先ごとに、両側の近くの $g - a$ の符号を調べ、使う側を決める（両側の極限なら $g \ne a$ の側、$g \to a^+$ なら $g > a$ の側）。使える側が無い行き先は数えない
  4. 行き先・側ごとに中身の極限を求め（今の `limit::analyze`）、2.3 の言葉で結論。値（V0）は全部が同じ値のときだけ
  5. 多変数の行き先（`preimage::preimages_nd`）: $G(\mathbf x) = \mathbf a$ を、格子から始めたニュートン法で解く（尺度 $2^k$ を広げながら）。
     解 $\mathbf p$ が孤立しているか（$\mathbf p$ を囲む小さな円・球の上で $\lVert G - \mathbf a\rVert$ の最小が 0 でない）を確かめ、線に並ぶなら
     「近づく先が線の上に並ぶので、点に決まりません」。無限遠でも $G \to \mathbf a$ なら「無限遠への近づき方は、まだ使えません」。
     孤立した解ごとに X0 の多変数の極限を求める（解の近くで $0 < \lVert G - \mathbf a\rVert < \delta$ の所は、$\mathbf p$ の周りの穴あきの近所と同じなので）
  6. パネル: 行き先ごとの表（「$x \to 1$（$x^2 \to 1$）: 1」「$x \to -1$: $-1$」）
- **実装の土台**

  ```rust
  pub enum Dest { At(Vec<f64>), PlusInf, MinusInf }
  pub struct Branch { pub dest: Dest, pub sides: Vec<i8> }   // 1 変数: 使う側（−1・+1）。多変数は空
  pub fn preimages_1d(g: &Program, a: f64, side: i8) -> Result<(Vec<Branch>, bool /* 打ち切った */), String>;
  pub fn preimages_nd(g: &[Program], a: &[f64]) -> Result<Vec<Vec<f64>>, String>;
  // expand.rs: @mlim の左が変数の組でなければ、左の式の Program と行き先を求め、行き先ごとに今の極限の道へ
  ```

- **やらないこと**: 無限遠への多変数の近づき方、解が線・面に並ぶ場合（$\lim_{x + y \to 0}$ のような、変数より成分が少ない形）
- **完了の条件**（`core/tests/limit_forms.rs`）

  | 式 | 期待 |
  |---|---|
  | $\lim_{2x\to1} x^2$ | $1/4$（行き先 $x \to \tfrac12$） |
  | $\lim_{2x\to0} \frac{\sin 2x}{2x}$ | 1 |
  | $\lim_{x^2\to1} x^3$ | 存在しない（$x \to 1$ で 1、$x \to -1$ で $-1$） |
  | $\lim_{x^2\to1} (x^2 + 1)$ | 2 |
  | $\lim_{x^2\to0} \frac{\lvert x\rvert}{x}$ | 存在しない（接するだけの解 $x = 0$ を見落とさない） |
  | $\lim_{x^2\to1^{-}} x$ | 存在しない（$x \to 1^-$ で 1、$x \to -1^+$ で $-1$） |
  | $\lim_{e^x\to0} x e^x$ | 0（行き先 $x \to -\infty$） |
  | $\lim_{1/x\to0^+} x\sin\frac1x$ | 1（行き先 $x \to +\infty$） |
  | $\lim_{\sin x\to0} \cos x$ | 存在しない（$x = k\pi$ で $\pm 1$。打ち切りの知らせ付き） |
  | $\lim_{(x+y,\,x-y)\to(2,0)} xy$ | 1 に近づいて見える（行き先 $(1, 1)$） |
  | $\lim_{(x^2,\,y)\to(1,0)} (x + y)$ | 存在しない（$(1, 0)$ で 1、$(-1, 0)$ で $-1$） |
  | $\lim_{(x+y,\,2x+2y)\to(0,0)} x$ | 誤り「線の上に並ぶ」 |

  1 変数 50 ms・多変数 500 ms 以内
- **README**: 「極限」の段落に「→ の左に式」

### X6: ベクトルの極限

- **担当**: B（理由: 成分ごとに今の極限（と X0）を呼ぶだけ。記法 `\mathbf x` の読み替えに注意）
- **触るファイル**: `web/src/lib/latex.ts`（`\lim_{\mathbf{x}\to\mathbf{a}}`）、`core/src/expand.rs`・`multilimit.rs`、`ExpressionItem.svelte`・`Viewer.ts`、`core/tests/limit_forms.rs`、README
- **やること**（D13）
  1. **中身がベクトル**（組・ベクトルの名前・ベクトル場の式）: 成分ごとに極限を求める。全部が有限なら結果はその組（V0 の `Tuple`）。
     1 つでも発散・振動・判定できなければ「2 つ目の成分が発散するので、極限はありません」のように成分を名指しする。
     今は「組 (a, b, c) は式の中では使えません」の誤りになる所（1.2）
  2. **ベクトルの名前の変数** `\lim_{\mathbf{x}\to\mathbf{a}}`: `latex.ts` は ` @mlim({vec_x},{vec_a}) `。エンジンは、左が**定義されていない**ベクトルの名前なら
     $(x, y)$ か $(x, y, z)$ と読み、中身の `{vec_x}` をその組に置き換える。成分の数は右から（`\mathbf{0}` なら、中身の $f(\mathbf x)$ の引数の数。決まらなければ
     「成分の数が決まりません。(0, 0) と書いてください」）
  3. 関数に組を 1 つ渡したとき（$f(\mathbf x)$）、成分を引数に広げる（$f(x, y)$）。**今の動きを実装時に確かめ**、広げられないなら足す
  4. 図: 1 変数で 2〜3 成分なら、$t \mapsto \mathbf F(t)$ の曲線（近づく先の前後。点線で「元の関数」）と、極限の点（白丸）。多変数は図なし（パネルだけ）
  5. パネル: 成分ごとの行（今の極限のパネルの行を成分の数だけ）
- **実装の土台**

  ```rust
  // limit_expression の中身が Val::V(items) なら:
  let reports: Vec<Report> = items.iter().map(|c| self.limit_expression(op, var, args, c, false).map(|(_, r)| r)).collect::<Result<_, _>>()?;
  // 全部の report.value() が有限 → Values::Tuple。そうでなければ、最初に失敗した成分の番号と理由
  // 多変数（@mlim）も同じく成分ごとに multilimit::analyze
  ```

- **完了の条件**（`core/tests/limit_forms.rs`）

  | 式 | 期待 |
  |---|---|
  | $\lim_{t\to0} \left(\frac{\sin t}{t}, \frac{1-\cos t}{t}\right)$ | $(1, 0)$（値「≈ (1, 0)」） |
  | $\lim_{t\to\infty} \left(\frac1t, e^{-t}, \frac{t}{t+1}\right)$ | $(0, 0, 1)$ |
  | $\lim_{t\to0} \left(t, \frac1t\right)$ | 存在しない（2 つ目の成分が発散） |
  | $\lim_{\mathbf x\to(0,0)} f(\mathbf x)$（$f(x, y) = \frac{xy}{x^2+y^2}$） | 存在しない（X0 と同じ経路） |
  | $\lim_{\mathbf x\to(0,0,0)} \frac{\sin\lVert\mathbf x\rVert}{\lVert\mathbf x\rVert}$ | 1 に近づいて見える |
  | $\lim_{(x,y)\to(0,0)} \left(\frac{\sin x}{x}, \frac{xy^2}{x^2+y^2}\right)$ | $(1, 0)$ に近づいて見える |
  | $\lim_{(x,y)\to(0,0)} \left(x, \frac{xy}{x^2+y^2}\right)$ | 存在しない（2 つ目の成分） |

- **README**: 「極限」の段落に「ベクトルの極限」

### X7: 近づく先・中身に座標を置く

- **担当**: A（理由: 点ごとの判定の失敗が、グラフの穴や偽の値として散らばる。収束の遅い所（$x^n$ の $x \approx 1$）で間違えやすく、計算量も大きい）
- **平たい説明**（README にも書く）: $\lim_{h\to0} \frac{\sin(x+h) - \sin x}{h}$ は、$x$ ごとに 1 つの数になるので、$x$ の関数（ここでは $\cos x$）になる。
  それをグラフに描く。$\lim_{n\to\infty} x^n$ のように、$x$ によって収束したりしなかったりする式では、収束する所だけが描かれる
- **触るファイル**: `core/src/pointwise.rs`（新規）、`core/src/eval.rs`（点ごとの極限の命令）、`core/src/expand.rs`（`limit_expression` で座標を使う式を誤りにしない）、
  `core/src/lib.rs`（判定できない点の数）、`core/tests/limit_forms.rs`、README
- **やること**（D14・D15）
  1. 中身か近づく先が、束縛していない座標（表示中の x, y, z など）を使うとき、今は誤り（1.2）。代わりに、**点ごとの極限の命令**を持つ式にする:
     命令は中身の `Program`（入力は座標と極限の変数）と、近づく先の `Program`（入力は座標）を持つ
  2. `eval_batch` で $n$ 点ぶんを頼まれたら、点ごとに近づく先 $a_i$ を計算し、標本の位置 $a_i \pm h_k$（`limit::analyze` が使う距離の表。数列なら添字の表）を
     **全部の点ぶんまとめて 1 回の `eval_batch`** で計算してから、点ごとに `analyze` の判定だけをする。判定が表に無い位置を頼んだら、その点だけ直接計算する
  3. 極限が有限ならその値、それ以外（$\pm\infty$・振動・左右が違う・判定できない）は NaN（穴）。数を数え、説明に「判定できない点 12 個・極限が無い点 40 個」
  4. 区間演算・GPU には対応しない（`supports_interval` は false。陰関数・GPU の道は今の決まりでメッシュに回る）。式の中に組み込める（$z = x + \lim\ldots$）
  5. 多変数の極限（`@mlim`）の点ごと（例: 微分可能の定義の式）は、X0 の後に足す。経路の数が多いので、1 辺 24 点の格子まで・2 秒で打ち切り（説明に出す）
  6. 再生・ドラッグ中（`PLOT_NO_REFINE`）は粗い格子だけ
- **実装の土台**

  ```rust
  /// 点ごとの極限。body の入力は [座標…, 極限の変数]、target の入力は [座標…]
  pub struct PointwiseLimit { body: Program, target: Program, side: i8, sequence: bool }
  impl PointwiseLimit {
      pub fn eval(&self, coords: &[&[f64]], out: &mut [C], misses: &mut Counts) {
          // 1. a_i = target(coords_i)。距離の表 hs（limit.rs の STEPS × 2 系列。a が大きいときの「丸めなしで表せる幅」もここで）
          // 2. 入力を (点 i, 距離 k) の順に並べ、body.eval_batch を 1 回
          // 3. 点ごとに limit::analyze(&mut |xs| 表から読む(i, xs), …) → 値か NaN。NaN の理由を misses に数える
      }
  }
  ```

- **完了の条件**（`core/tests/limit_forms.rs`。`plot` で描いて、格子の点の値を比べる）

  | 式 | 期待 |
  |---|---|
  | $\lim_{t\to x} \frac{\sin t - \sin x}{t - x}$（2D） | $y = \cos x$（$10^{-8}$） |
  | $\lim_{h\to0} \frac{f(x+h) - f(x)}{h}$（$f(x) = x^3$） | $3x^2$（相対 $10^{-8}$）。記号微分の $f'$ と比べる |
  | $\lim_{n\to\infty} \left(1 + \frac{x}{n}\right)^n$ | $e^x$（$\lvert x\rvert \le 3$ で相対 $10^{-6}$） |
  | $\lim_{t\to0} \frac{\sin(xt)}{t}$ | $y = x$ |
  | $\lim_{n\to\infty} x^n$ | $\lvert x\rvert \le 0.999$ で 0、$x = 1$ で 1、$\lvert x\rvert > 1$ と $x = -1$ は穴（数が説明に出る） |
  | $z = \lim_{h\to0} \frac{(x+h)^2 y - x^2 y}{h}$（3D） | $z = 2xy$（$10^{-8}$） |
  | $\lim_{(h,k)\to(0,0)} \frac{\sin(x+h)\cos(y+k) - \sin x \cos y - h\cos x\cos y + k \sin x \sin y}{\sqrt{h^2 + k^2}}$ | どの点でも 0 に近づいて見える（X0 の後） |
  | $\lim_{t\to a} t^2$（$a$ はスライダー）・$z = \lim_{t\to0}\frac{\sin t}{t} + x$ | 今と同じ |

  時間: 2D の曲線 100 ms・3D の曲面（1 辺 41 点）300 ms 以内（1 変数の極限）。多変数の点ごとは 2 秒以内
- **README**: 「極限」の段落に「座標を使う極限は、座標の関数として描く」と、$\lim_{n\to\infty} x^n$ の例（各点ごとの収束）

## 6. 危ない所

- **f32 から値を読む**: 頂点の座標は f32 で、しかも表示範囲の 3 倍で止めてある（`mesh.rs` 416 行）。V1 の後、値をメッシュから読む所を残さない
- **「=」の主張**: 「=」は「10 桁の文字列から f64 がそのまま戻る」意味でしかない（`10^{50}` は数学の $10^{50}$ ではなく、その f64 の最近値）。
  README に「値は近似値」と書く。$\sin\pi = 1.22 \times 10^{-16}$ を 0 に丸めない（正直に出す）
- **「存在する」と言わない**: 経路の数・円の上の格子は有限なので、細い山を見落としうる（X1 は追跡で減らすが、無くならない）。言葉は 2.3 の表だけを使う
- **方向微分が全部 1 次でも、微分可能とは限らない**: 例えば放物線 $y = x^2$（原点を除く）の上だけ 1、ほかは 0 の関数は、原点でどの向きの方向微分も 0（1 次）だが、連続でもない。
  だから W1 は「微分可能です」とは言わない
- **$p$ の推定のずれ**: $\sum 1/(k \ln k)$ の項は $k^{-1 - 1/\ln k}$ のように見え、1 つの範囲では $p > 1$ と推定される。2 つの範囲で $p$ が合うことを必ず求める（X3）
- **記法の衝突**: `D_n` は数列の項（今の記法）。方向微分は太字・矢印・組の下付きだけ（D5）。`\frac{\partial f}{\partial x}(1,2)` が点での値にならない今の落とし穴を、`D_{\mathbf u} f(1,2)` で繰り返さない（W0 の `@at` に直す）
- **計算量**: 多変数の極限は経路の数だけ 1 変数の極限を計算する。積分を含む式は標本ごとに積分するので、X4 の上限と時間の打ち切りを必ず入れる
- **行き先の見落とし（X5）**: 符号が変わらない解（$x^2 \to 0$ の $x = 0$）は、$\lvert g - a\rvert$ の極小からも探す。無数の解（$\sin x \to 0$）は打ち切ったことを必ず知らせる
- **束縛の読み違い（D15）**: $\lim_{t\to x}$ の $x$ は座標のまま、$\lim_{x\to1}$ の $x$ は束縛（今と同じ）。左に出る文字だけを束縛する決まりを、latex.ts とエンジンの両方で守る
- **点ごとの極限（X7）の境目**: $\lim_{n\to\infty} x^n$ の $x \approx 1$ のように収束がとても遅い所では、点ごとの判定がまちまちになり、穴と値が混ざる。
  テストは境目から離れた所だけで比べ、README に「収束の境目の近くは判定がずれる」と書く
- **スライダーを動かしている間**: 値（V）は描くたびに出る。多変数の極限・収束の判定は重いので、再生・ドラッグ中（`PLOT_NO_REFINE`）は前の結果を残して、止まってから計算し直す

## 7. ほかの計画との関係

| 計画 | 関係 |
|---|---|
| 厳密値 | **文書 7（`plan-exact-core.md`）・文書 8（`plan-exact-areas.md`）で計画した**（数のライブラリは dashu、アルゴリズムは自分で作る）。厳密値は別の Worker で計算し、V1 の値の場所に画面で重ねる（文書 7 の EX5。V1 が先）。X3 の「判定の目安」は文書 8 の SR0 で「判定（証明つき）」になる |
| `plan-math-notation.md` 7.3 の N4（点を押すと値・極値に印） | 値の書式（V1 の `valueText.ts`）を使う。文書 6 で軌跡の L2 と一緒のステップになる |
| `plan-locus-complex-integral.md` の Z（複素積分・留数） | 留数・積分の値の表示に V（複素数の書式）を使う |
| `plan-stage2b-integrals.md`（広義積分）・`core/tests/improper.rs` | X3 は `eval_constant` の誤りを変えず、1 行だけの式の `plot` の道で判定を足す |
| `core/src/limit.rs`（1 変数の極限・ε–δ） | W1・X0〜X7 の 1 本ずつの経路の計算。X2 で `growing` の対数の発散の条件を見直す |
| 文書 1（`plan-riemann-topology.md`） | ビット 8192・16384 は文書 1（計画では 256・512 だったが使用中だった）、1024 はこの文書（W2） |
| 文書 5 の N10（特殊関数の精度の検証） | V で 10 桁を出すので、特殊関数の誤差が見えやすくなる。N10 の表で、10 桁を信じてよい関数を確かめる |
| 文書 4（等角写像など） | 関係なし |
| `plan-math-notation.md` の M3（記号微分） | X7 の $\lim_{h\to0}\frac{f(x+h)-f(x)}{h}$ を、記号微分の $f'$ と比べるテストに使う |
