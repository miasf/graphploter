# 計画: 不具合直しの段（BF）

GitHub の open な不具合の issue（#257〜#355）を全部直す段と、利用者が 2026-12-16 に決めた変更 8 つ（3.1）の指示書。
1 ステップ = 1 PR = 作業者 1 人が 1 回で終えられる大きさ。ステップの名前は **BF1〜BF20**（BF0 は済み）。各ステップの「担当」は `docs/agent-tiers.md` の段階。
各ステップの「直し方」は、issue の本文と今のコード（本線 750a6cd）を読んで書いた**下書きで、出発点であって命令ではない**。
コードを読んで合わない所は直してよく、そのときは 0 章に「計画との違い」を書く。行番号は 750a6cd での目安。

**この段の芯**: 直す順番は、(1) **誤った値を正しそうに出すもの**（見た目で気づけない。値・判定・図が黙って違う）→ (2) **止まらないもの**（固まる・何秒もかかる）→
(3) **「分からない」と言うもの**（誤りの文・見つからない・判定できない）→ (4) **画面の見た目**。ステップは、(1) を多く含むものほど前に置いた。
直すときは「正しい答えを出す」より先に「誤った答えを出さない」を守る。正しく出せない所は値を出さずに理由を言う（「判定できません」「見つかりません」）のが、誤った値よりよい。

## 0. 進み具合（実装の記録）

| ステップ | 状態 | メモ（計画との違い） |
|---|---|---|
| BF0 | 済み | 不具合予想の確かめで再現したものの ignore テスト: #297〜#316 の 20 件（c33eef9）・#317〜#329 の 13 件（3c5b6a5）。**#330〜#355 の ignore テストは gp-sl0 で入れている途中**（本線にはまだ無い。テストの名前は入ってから `#[ignore = "#N: …"]` を grep で探す） |
| BF1 | 済み | 6 件とも直した。計画との違い: (1) #324 は 0 の項を数えないだけでは $\sum_m \frac{1}{(9m+1)^2}$ と Π の例が「収束しないようです」になる（和公式は floor の式の整数でない点を使うので合わない）。0 の項が周期 p（2〜64）でくり返す和は、p 項ずつまとめた和の部分和の外挿（`product::log_sum_extrapolated`）にした（`zero_period`）。13 万項の後ろ ¾ が全部 0 なら有限個の和（Σ C(5,k) = 32）、初めから 256 項以上 0 の後のあふれは 0（Σ 0·2^k。厳密値の答えと同じ）。(2) #326 の守りは `hiprec` の Neville でなく、$k - a = 10^4〜10^{10}$ の |項| の Aitken の外挿（`alternating_limit`）。0 でない値に近づくと決まれば「Σ の項が 0 に近づかないので発散します」（Σ(−1)^k・Σ(−1)^k(1+1/k) もこの文に変わった。前は「収束しないようです」）、決まらなければ CVZ を使わない。(3) #293 の等比の判定は「窓の比 ρ₁・ρ₂・ρ₃ が増えていかない（ρᵢ₊₁ ≤ 1.05ρᵢ）」にした（等比 × 多項式の Σ C(k,4)xᵏ も、比が減るので残りを多めに見積もって描かない）。残りは |項| の和で見積もるので、x < 0 の側は少し広く描かない。Σ xᵏ の描かない所は |x| ≥ 0.9993 から x ≤ −0.9569, 0.9661 ≤ x に（`el8_divergent_points_of_power_series` の期待を変えた。説明の文も「収束しない・収束が遅い所として描きません」に）。(4) #294 の原因は命令列の複素数の掛け算（0.5 × ∞ の虚部が 0 × ∞ = NaN）。`product.rs` の `Term::raw` で (±∞, NaN) を ±∞ にした。(5) #296 は `product_to_infinity` の中で、値にならない項・項の極限が求まらないときに遠くの 6 点の項が全部 1 から離れていれば「項が 1 に近づかない」（`PointProduct::far_away` を `far_from_one` にして定数の行でも使う）。前後の比べ（`core/tests/` の ∞ の Σ・Π の式 213 個と曲線 20 本）で変わったのは issue の式と上の Σ(−1)^k の 4 つの文と Σ xᵏ・Σ C(k,4)xᵏ の |x| が 1 の近くだけ。Σ sin(kx)/k・Σ xᵏ/k!・ワイエルシュトラウス関数・x Π(1 − x²/(k²π²)) などの頂点はビットまで同じ。`exact_finite_prod.rs` の `wallis_limit_of_the_closed_form` は通ったので ignore を外した |
| BF2 | 済み | #350〜#355 を直し、ignore を 6 つ外した。**計画との違い**: (1) 成分の有理数は `Matrix` に持たせた（`Matrix::from_items` が成分の式を `rational_value` で有理数にする。数・スライダーの値は `literal_rat`＝整数と有効 14 桁までの小数だけ）。式の分からない行列（積・数倍）は値が整数・短い小数のときだけ有理数とみなす。`exact_det` も同じ道（i128 の Bareiss をやめて有理数の掃き出し）。段に分けた合成の積は因子の有理数を掛けて持つ。(2) 計画の「触るファイル」の外の `equation.rs` も少し直した（行列を作る `numeric`・`Im` の行・`det_text`・`@gramschmidt` の 1 次結合の判定）。(3) #352 は許し幅を成分の最大の相対 10⁻⁴ にし、まとめた実数の重根で `A − λI` の核が空なら許し幅を 1/10 にしてまとめ直す。零行列は先に 0（n 重）。(4) #353 の寄せる許し幅は 10⁻⁷|v| + 64nε·成分の最大。(5) #354 の捨てる判定は 16·次元·ε·元の長さ。成分が有理数なら `independent_rows` で正確に（`exact/eigen.rs` の照らし合わせも）。**変わった値**（`core/tests` の行列 180 個の @eig・@ker・@rank・@det・Im・@gramschmidt と線形写像の文を前後で比べた）: issue の式のほか、ほとんど平行な列の @gramschmidt（`⟦1,1;1,1+10^(-12)⟧`・`⟦100000001,…⟧`・`⟦sqrt(2),1;2,sqrt(2)+10^(-12)⟧` など）が 2 本目を残す。小さい固有値を 0 に寄せない（`⟦1,1;1,1.00000001⟧` の 5×10⁻⁹・`⟦1000000,…,1000000.000001⟧` の 5×10⁻⁷・`⟦1,2;2,4.000001⟧` の 2×10⁻⁷ と固有ベクトル。前は「0 次元」）。`⟦0.000001,0.000001;0.000001,0.000001000000000001⟧` の固有値が「2 重・0 次元」から 0 と 2×10⁻⁶ に、Im が ℝ² の「1 次元」から「2 次元」に。`⟦1/2,1/3;1/4,1/5⟧` の det が有理数の値に（最後の桁）。**残り**: 10⁻¹² ほどの固有値は f64 の固有多項式の根の精度（相対 10⁻⁵ ほど）と `format_number` で「固有値 0」と書く（`⟦1,0;0,0.000000000001⟧`。前から同じ）|
| BF3 | 済み | #330・#331・#332・#333・#337 を直した（ignore を外して通る）。計画との違い: (1) 常微分方程式の行の早い振り分け（`equation.rs` の `ode_line`・`exact/ode.rs`・`exact/ode_linear.rs` の `parse`）が字句の `'` を探していたので、`y^((4))=y` が素通りした。`parser::may_have_derivative`（`^((` も見る）に置き換えた（触るファイルの外。各 1 行）。(2) `latex.ts` は書き換えなかった（`^{(2)}`・`^{\left(-1\right)}` はもう `^((…))` で届く。`latex.test.ts` に確かめだけ足した）。(3) `!!` は字句が隣り合うときだけ（`5! !` は (5!)!）。書いた数が整数なら Γ の厳密な形、式なら実数への延長 2^{n/2+c}Γ(n/2+1)/π^c（c = (1−cos πn)/4。Wolfram の Factorial2 と同じ）。(4) ψ の定義は名前 `psi` で持ち、定義があると `digamma(x)` と書いた所も定義の ψ になる（字句で綴りを区別できないため）。(5) 括弧つきの −1 は sin・cos・tan・sinh・cosh・tanh だけ逆関数にし、ほかの関数（ln など）は黙って逆数にせず誤りで知らせる。残り（後のステップへ）: 関数でない名前の `x^((2))` は x'' になり、`y=x^((2))` は「連立の常微分方程式は、行ごとに x' = 式 の形で…」の分かりにくい誤りになる（MathQuill で x^(2) と打つと出る。文の改善は `equation.rs` の ODE の側） |
| BF6 | 済み | #339〜#343 を直し、ignore を 5 つ外した。**計画との違い**: (1) #339 は `isolate01` の側で守る: 左の端が根（0 の根の隣も）か右の端 f(1) が根の区間は、根が 1 つでも返さず半分に分ける（`Interval` の「端は根でない」を作る所で守る。`refine`・`real_roots_f64` の二分は変えない）。(2) #340 は `Solutions.families` を (b, p, `NRange`) にした（n の下限・上限・除く n）。`verify` で族を n = −16〜16 と ±2⁵〜±2³⁰ で元の式に入れ（偶数乗根の中が負・対数の中が 0 以下は外。`in_real_domain`。積の 0 で消える前に見る）、成り立つかが変わる標本の間は二分で境目を探す（`n_runs`）。成り立つ n が 3 つ以下の範囲は点に、両側に続いて抜けが 3 つまでなら「n ≠ …」。表示は族ごとに $\left(n\in\mathbb{Z},\ n\ge 0\right)$（制限の無い族だけなら今までどおり）。範囲のある族のまとめ（2πn と π+2πn → πn）は、まとめた族を調べ直して 1 つの範囲になるときだけ。限界: 標本の間で 2 回以上変わる定義域と、2³⁰ 周期より外の境目は見落としうる。例: √x sin x = 0 → πn (n ≥ 0)、sin x/(x+π) = 0 → πn (n ≠ −1)、√(1−x²) sin x = 0 → 0, ±1、√(x−100) sin x = 0 → 100 と πn (n ≥ 32)。(3) #343 は `linear_term`（係数が符号の決まる数の式）を三角関数の道だけで使う。指数の道（`solve_exponentials`）は今までどおり有理数の係数。(4) 族の表示を「底 + 周期·n」の順にした（sin(πx) = 1/2 が 2n+1/6 でなく 1/6+2n。前からの表の表示は変わらない）。(5) #342 の 2 つ目の例 x⁴+4x³+6x²−x−3 は分解方程式 8m³−8m−25 に有理数の根が無い（Wolfram）ので、Rejected から NotFound「根号で表せません」に変わる（正しい値は後。フェラーリの一般形は入れていない）。(6) #341 は計画の `isolate`（RL3。もう ± だった）でなく `roots` の `solve_into` の偶数乗。z⁴ = r のほか z⁻² なども ±。関係の y⁴ = x なども y² と同じく枝が 2 つになる。流したテスト: exact_solve・exact（表）・exact_eigen・exact_recurrence・exact_ode・exact_ode_linear・systems・textbook_regions・relations・set_boundary ほか、lib の exact::roots・solve |
| BF7 | 済み | #305・#306・#307 を直し、ignore を 3 つ外した。**触った関数**（BF8 へ）: `expand.rs` は `reduced_region`・`general_region`（冒頭の `closed` の所）と、新しい `split_piecewise`（`region_programs` と `general_region` の間）だけ。`region.rs` は `sections`（`MAX_RUNS` を消した）、`implicit.rs` は `nodes`・`coarse`。**計画との違い**: (1) #305 は計画どおり定数かを式で決める（`Program::uses_var_index`）だけでは足りなかった。中身の中で値が跳ぶ・折れる（max・⌊⌋）と、適応型の積分が計算の回数の上限（600 万回）に届き、粗い求積（`region::quadrature`）に黙って戻って max は 0.15%・⌊⌋ は 5% 違う値になった（2 重積分の ∬⌊(x²+y²)/30⌋ も前から 0.8% 違っていた）。そこで `split_piecewise` を足した: 値が定数になる領域の積分で、中身が積分の変数を含む max・min・⌊⌋・⌈⌉ を含むとき、式が 1 つになる所（max(a,b) は b ≤ a と a < b、⌊u⌋ は k ≤ u < k+1）に領域を分けて足す。k の範囲は領域を囲む箱（`region::extent`）の上の u の区間演算。分けた部分には箱の端を条件として足す（空の部分を 0 にする）。部分は 64 個まで（超えれば分けない）。(2) 分けた部分は球殻（r² ≥ 25）になり、`reduced_region` が使えず遅く不正確だったので、`reduced_region` に「v² の係数が正の条件」（2 つの根の外側）を 1 つまで足した: 外側の 2 変数の領域を判別式の符号で 2 つに分け、判別式 ≥ 0 の側では内側の区間から (r₁, r₂) を抜く。(3) #307 は種（`coarse`）の格子を 2 倍ずつ細かくする（平面の曲線は 384 個まで・箱を広げるたび、曲面と空間の曲線は 4 倍まで・最初の箱だけ）。細かくして見つけた図形は、箱が図形の大きさほどになるまで詰め直す（求積の標本は細かくしない）。半径 0.01 の球面は見つからない（20 → 80 個四方の種では届かない。空の集合の時間を守るため上限を上げなかった）。(4) #306 は `sections` の区間の数の上限を消しただけ（数は標本の数の半分まで。手間は `budget` が決め、上限に届けば値は採られない）。**変わった値**（`core/tests` の `@intset` 299 個を前後で比べた）: issue の式のほか、球殻 ∭_{1≤r²≤4} 1 が 29.32153165 → 29.321531433240（正しくは 28π/3 = 29.3215314335。前は相対 7×10⁻⁹ ずれていた）だけ。ほかはビットまで同じ。**足した確かめ**（`textbook_regions.rs` の `piecewise_constant_integrand_in_ball`）: ∬⌊(x²+y²)/30⌋ = 120π・∭min(x,y) = −4√2π・∬⌈x⌉⌊y⌋ = 6・球殻 2 つ。**残り**: 箱（`extent` の粗い格子）より外に細く伸びる所は、分けた部分で落ちうる。分けるのは値が定数になる積分だけ（座標を含む積分は今までの求積）。⌊⌋ の 3 重積分は数秒かかる（空の部分も箱の中で探すため）。流したテスト: textbook_regions・set_boundary・notation・integral_views・exact_multiple・multiplicity・abbrev・abbrev_named・complex_integral・contour_singularities、lib の region・implicit |
| BF4〜BF20 | まだ | |

## 1. 調べた結果（2026-12-16。本線 750a6cd）

### 1.1 issue の数と分け方

`gh issue list --state open` の #257〜#355 は 92 件。そのうち #271 は機能の要望（1.4）なので不具合は 91 件で、

- **直してあって閉じるだけ**: 20 件（1.2）。直したコミットはあるが「Fixes #N」が無く、開いたまま
- **この段で直す**: 71 件（4 章の BF1〜BF19）。#280・#282 は直し方を決めてもらう（3.2）

### 1.2 直してあって閉じるだけのもの（BF20 で全体のテストの後に一覧にし、閉じるのは利用者）

| issue | 直したコミット（本線にある） | テスト |
|---|---|---|
| #257 | 8f0e818（文書 8 の CF0） | `complex_integral_known.rs` の `sqrt_endpoint_with_complex_factor`（ignore なし） |
| #258 | 1121fe4（LM4） | `convergence.rs` の `sin_squared_over_x_squared_converges` |
| #259 | 5dfe6cb（本線では再現せず ignore を外した） | `convergence.rs` の `removable_end_with_cancellation_converges` |
| #260 | 7e5ade5 | `values.rs` の `long_finite_oscillatory_integral_is_not_called_divergent` |
| #261 | 6c9ad7c | `exact_infinite_sum.rs` の `zero_terms_sum_to_zero` |
| #262・#265・#272 | 6304f46・50b0f0d・5f1341b（画面） | 無し（画面で確かめた） |
| #263 | 2345225・ce18c84 | 無し（画面） |
| #264 | fde9e27 | `exact_diff.rs` の `same_infinite_limits_are_not_called_different` |
| #266・#267・#268 | ecb76b9・c4bcd51・55df95f | 無し（README・画面） |
| #270 | a5b8f5e・01afcd3 | `set_boundary.rs` の `neq_plane_in_3d_like_square_positive` |
| #273 | 0f1c0f9 | `complex_point_list.rs` の `complex_list_draws_one_point_per_item` |
| #274 | ae31417 | `complex_integral_known.rs` の `residue_with_cancelling_denominator` |
| #275 | 7934090 | `exact_hiprec.rs` の `fast_oscillating_limit_stops_within_budget` |
| #276 | d63e45e | `multilimit.rs` の `radial_shrinks_for_one_variable_body_off_origin` |
| #277・#278 | 8d1f45b・c2a8f42 | 無し（GPU の警告・画面） |

### 1.3 場所の見当の確かめ

issue の本文の「場所の見当」は全部、今のコードで関数があることを確かめた（5 章の各ステップに今の行番号）。ずれていたもの:

- #305: `expand.rs` の `reduced_region` は 6400 行 → **7174 行**（`fconst` は 7235 行）
- #297: `exact/integrate.rs` の `rule_weierstrass` は 107 行 → **938 行**（`TrigSub::Tan` は 1011 行のまま）
- #299: 「#263 と同じ根かもしれない」の #263 は直してある（1.2）。1 重の積分の今の文は再現して確かめる
- #282: 「極座標で描いています」の文は今のコードに無い（文が変わった）。r・θ を媒介変数にする所は `equation.rs` 5967 行の `polar`。場所は作業者が確かめる
- #294: 場所は issue の見込みだけ（確かめていない）。`product.rs` の項の対数の部品（`collect` 166 行）と点ごとの理由の数え方から見る

### 1.4 入れないもの（不具合でない機能の要望）

#126・#127・#128・#145・#166・#167・#180・#271

## 2. 全体の決めごと

### 2.1 直し方の決まり

- **誤った値をやめるのが先**: 正しい値まで届かなければ、値を出さずに理由を言う形で止めてよい（そのときは 0 章に「正しい値は後」と書き、issue は閉じない）
- **ビットを比べる**: 数値の道の芯（`sum_to_infinity_from`・`quad.rs`・`ode.rs`・`linalg.rs` など）を触るステップは、直す前と後で関係するテストの式の値を比べる。
  変わってよいのは issue の式と、正しい値に近づいたものだけ。変わったものは 0 章に書く
- **厳密値と数値の答えをそろえる**: 同じ式の厳密値の欄と数値の欄が違う答え（「発散します」と有限の値）を言わない
- **ほかのステップのファイルを触らない**: 5 章の「触るファイル」の外を直したくなったら、0 章に書いて後のステップに回す（同じ時に動く作業者とぶつけない）

### 2.2 作業者が守る決まり

1. 途中で流すのは、**触った所に関係するテストだけ**（`cargo test --profile fasttest --test <名前>`。lib のテストは `--lib <モジュール>`）。
   全体（`cargo test --profile fasttest --no-fail-fast`・`npm run check`・`npm test`）は流さない。**全体の確かめは、本線にマージした後に本体が 1 回**
2. 直した issue の ignore テストは **`#[ignore]` を外して通す**。外せなかったものは理由を 0 章に書く
3. コミットのメッセージに、直した issue ごとに **1 行ずつ「Fixes #N」**（本線は既定のブランチなので、push で閉じる）。直しきれなかった issue には書かない
4. 時間だけを測るテストは `#[cfg_attr(not(feature = "timing"), ignore = …)]` を付ける（`CLAUDE.md`）。メッシュを比べるテストは `mesh::set_fixed_timing(true)`
5. 値の正解は Wolfram（`WolframLanguageEvaluator`）か mpmath で確かめてからテストに書く（アプリには入れない）
6. LaTeX や `\` を含むスクリプト・文書は Write でファイルにしてから流す
7. push・マージはしない（本体がする）

### 2.3 止まらない守りの器（BF16。BF17・BF18 も使う）

決まり（2026-12-16）: **利用者の設定に上限を付けない。速さは利用者の機械に任せ、知らせと止まらない守りだけを付ける**。上限を付けず、時間で区切る。

- **計算エンジン**: 1 回の描画に使ってよい時間（作業の切れ目。既定 250 ms）を `timing.rs` に持つ（`set_work_slice(ms)`。`#[wasm_bindgen]` の設定関数。`plot` の引数は増やさない）。
  終わりの無い所（項を数で足す `many_terms`・リストの要素とリストの組み合わせ・素数の篩・ハッセ図と矢印図）は、時間を過ぎたらそこで止め、
  **途中の状態を式とパラメータの鍵で覚えて**、`timing::note_unfinished("k ≤ 3.2×10⁹ まで")` で知らせる。次の頼みは覚えた所から続ける
- **途中の値は途中と書く**: 値の欄・説明に「途中の値（k ≤ 3.2×10⁹ まで。計算中）」。途中の値を答えのように出さない（誤った値を正しそうに出すのと同じになる）。図は途中まで描き、説明に「要素 300 個のうち 180 個まで描きました（計算中）」
- **画面**: `MeshResult::unfinished()`（文。空なら終わり）を見て、行の説明に「· 計算中」を足し、同じ頼みをすぐもう一度出す（今の 2 段階の表示 `fineNext` と同じ流れ）。
  式・パラメータが変わったら鍵が変わって初めから。行を消す・隠すと頼みをやめる。終わるまで続け、回数の上限は付けない
- **テスト**: `set_fixed_timing(true)` のときは区切らない（今までどおり最後まで）。区切りのテストは作業の切れ目を小さくして、続けた結果が 1 回で計算したものとビットまで同じことを確かめる

### 2.4 入れ子の不動点（BF10）

自分に似た入れ子（文脈 $F$。$T_{j+1} = F(T_j)$）の点ごとの判定に、不動点 $T^*$ の道を足す。今の道（段を前から計算して、ビットが止まる・周期・あふれで決める）は残し、決まらないときに使う。

1. 文脈の式 $F(T)$ を穴 $T$ で記号の微分（`diff.rs`）して、$F'$ の命令列も作る（座標を含んでよい）
2. 前から $T_j$ を計算しながら、数段ごとに $T_j$ からニュートン法 $T \leftarrow T - \frac{F(T) - T}{F'(T) - 1}$ を数回。$\lvert F(T^*) - T^*\rvert$ が丸めの目安に入れば候補 $T^*$
3. **$\lvert F'(T^*)\rvert < 1$**: $T_j$ と $T^*$ の間で $\lvert F'\rvert \le q < 1$ を数点（できれば区間演算 `interval.rs`）で確かめ、確かめられたら「収束」と値 $T^*$。
   種によって行き先が変わる（D11）ので、**$T_j$ がもう縮む区間に入っていること**を確かめるまでは $T^*$ を答えにしない
4. **$\lvert F'(T^*)\rvert = 1$（中立。$\sin$ の 0・塔の $x = e^{1/e}$ と $e^{-e}$）**: $T^*$ の両側で $\lvert F(T) - T^*\rvert < \lvert T - T^*\rvert$（両側から吸い込む）かを数点で見て、$T_j$ が単調に $T^*$ へ近づいていれば
   「収束（とても遅い）」と値 $T^*$。説明に「収束がとても遅い（$m$ 段で誤差およそ …）」。吸い込まなければ「判定できません（収束がとても遅い）」で、範囲の文は出さない
5. **$\lvert F'(T^*)\rvert > 1$（反発）**: 列はそこへ行かない。今の道（周期・発散）に任せる
6. 番号が進む入れ子（C）は今のまま

これで点ごとの判定が数段〜数十段で決まり、止まった後の境目の絞り込み（`narrow`）が軽くなる。$\sin\sin\cdots x$ は $T_1 = \sin x \in [-1, 1]$ からどの $x$ でも 0 に収束（とても遅い）。

## 3. 決めたこと・決めてもらうこと

### 3.1 決めたこと（2026-12-16。利用者がおすすめどおりに決めた）

| # | 決めたこと | ステップ |
|---|---|---|
| 1 | 利用者の設定で上限を外した所に止まらない守り（2.3）: 「…」の略記の数の項の Σ とリストの組み合わせ、素数の篩の N（`primes.rs`）、ハッセ図・矢印図の要素 128 個（有向グラフ 24 個）の上限（外す）。時間で区切り、途中の値と「計算中」。図は途中まで描いて説明に書く | BF16（式）・BF18（図） |
| 2 | ⚙ の段 m が 2000 を超えると x を含む Σ・Π の行が「項が多すぎます（2000 個まで）」になる。点ごとに部分和・部分積を累積する道を足して制限を外す | BF17 |
| 3 | 入れ子（x の塔・#295 の $\sin\sin\cdots x$）: 不動点 $T^*$ をニュートン法で求め、$\lvert F'(T^*)\rvert<1$ で収束を判定（2.4）。止まった後の最初の 1 枚が 3.5 秒かかる問題と #295 を一緒に | BF10 |
| 4 | 止まった後の細分を 1 秒で打ち切る仕組み（今は積の曲線だけ）を、点ごとの極限の曲線にも広げる | BF10 |
| 5 | Γ(n) の表示で、引数が文字 1 つでも括弧を付ける | BF19 |
| 6 | 画面からの関係の判定の時間の上限を 50 ms から 200 ms に（画面からの判定だけ） | BF18 |
| 7 | `\nexists` を `¬∃` として読む | BF15 |
| 8 | 写像どうしの合成 `Q\circ P` の説明を「像集合（近似）」から「代入した関数」としての説明に | BF18 |

### 3.2 決めてもらうこと（おすすめ付き。決まるまで BF19 のその部分は飛ばす）

| # | 決めること | おすすめ |
|---|---|---|
| Q1 | #280: 同じ名前の定義を持つサンプル（線形写像の `A`）を続けて開くと、2 つ目の定義が使われない | **名前がぶつかるサンプルは新しいグラフで開く**（開く前に「新しいグラフで開きます」と知らせる）。名前の付け替えは行の中の参照を全部書き換える要があり、壊れやすい |
| Q2 | #282: 集合の書き方 `\{(r\cos\theta, r\sin\theta) \mid 0\le r\le 1, 0\le\theta\le 3\pi\}` の r・θ が極座標の読み方に取られる | **集合の書き方の中で r・θ が束縛されている（範囲の条件に出る）ときは、媒介変数の領域を優先する**。束縛されていない r・θ は今のまま |

## 4. ステップの一覧

「前提」の列: そのステップより先に済ませるもの。「並べない」に書いたステップとは同じ時に動かさない（同じファイルの同じ辺りを触る）。ほかとは 3 人まで並べてよい。

| # | 内容 | issue | 前提・並べない | 大きさ | 担当 |
|---|---|---|---|---|---|
| BF1 | ∞ の Σ・Π の数値（0 の項・交代の発散・収束半径の内側・積の点） | #293・#294・#296・#324・#325・#326 | 前提 —。並べない BF17 | 中 | B |
| BF2 | 行列（分数への戻し方・近い固有値・小さい値の文・回転の軸） | #350〜#355 | — | 中 | B |
| BF3 | 読み方 1（n 階導関数・二重階乗・添字の i・ψ の定義・括弧つきの −1） | #330・#331・#332・#333・#337 | 前提 —。並べない BF15 | 中 | B |
| BF4 | 数値の極限（同じ値のまとめ方・あふれ・遅いべきの発散・早止め） | #317〜#321 | 前提 —。並べない BF10 | 中 | A |
| BF5 | 数値の積分（偶数位の極・短い区間の端・傾き 0 の不定積分） | #299・#301・#302 | — | 中 | A |
| BF6 | 方程式の根（端の根・定義域の外の族・偶数乗・4 次・係数が π） | #339〜#343 | — | 中 | B |
| BF7 | 領域・曲線の上の積分（定数とみなす・区間の打ち切り・小さい円） | #305・#306・#307 | — | 小〜中 | B |
| BF8 | 微分（\|√x\|・場合分けの境目・差分の重さ・mod⌊x⌋・行列・Si′(0)） | #344〜#349 | —（`diff.rs` を触るのは BF8 だけ。BF9 は触らない） | 中 | B |
| BF9 | 常微分方程式（境界値問題・成分ごとの許し・刻みの下限・厳密値の基底・ラプラス） | #310〜#316 | — | 中〜大 | B |
| BF10 | 入れ子の不動点（2.4）と #295・点ごとの極限の細分を 1 秒 | #295・決めたこと 3・4 | 前提 BF1・BF4 | 中 | A |
| BF11 | 複素積分（ローラン展開の閾値・回転数・小さい留数の極） | #304・#308・#309 | — | 小〜中 | B |
| BF12 | 関係と写像 1（像の所属・範囲のすぐ外・名前の点・定義の中の写像） | #286・#288・#289・#290・#291 | 前提 —。並べない BF18 | 中 | B |
| BF13 | 厳密値の極限と級数（片側の定義域・負の下端・大きい下端・フルヴィッツ） | #322・#323・#327・#328・#329 | — | 中 | B |
| BF14 | 厳密値の定積分（置換の跳び・偶数位の 0・重根・近い端） | #297・#298・#300・#303 | — | 中 | A |
| BF15 | 読み方 2（場合分けの条件・× と ∘ の強さ・論理式の括弧・`\nexists`） | #334・#335・#336・#338・決めたこと 7 | 前提 BF3 | 中 | B |
| BF16 | 止まらない守りの器（2.3）と式の側（… の Σ・リスト・素数の篩） | 決めたこと 1 | 前提 —。並べない BF17 | 中 | B |
| BF17 | 座標を含む Σ・Π の項の多い所（段 m > 2000） | 決めたこと 2 | 前提 BF1・BF16 | 中 | B |
| BF18 | 関係と写像 2（図の上限を外す・判定 200 ms・写像の合成の説明） | 決めたこと 1・6・8 | 前提 BF12・BF16 | 中 | B |
| BF19 | 画面と表示（点の行の高さ・Γ(n) の括弧、決まったら #280・#282） | #281・決めたこと 5・#280・#282 | — | 小〜中 | B |
| BF20 | 区切りの確かめ（全体のテスト・残った ignore・閉じるものの一覧） | 1.2 の 20 件 | 前提 BF1〜BF19 | 小 | C |

**おすすめの順番（3 人ずつの組。組の中は触るファイルが重ならない）**:

| 組 | ステップ | 主に触るファイル | 中身 |
|---|---|---|---|
| 1 | BF1・BF2・BF3 | `expand.rs` の ∞ の Σ と `product.rs` / `linalg.rs`・`linear_map.rs` / `parser.rs`・`latex.ts` | 誤った値（黙って違う値・図・読み方）が多いもの |
| 2 | BF4・BF5・BF6 | `limit.rs`・`multilimit.rs`・`directional.rs` / `quad.rs`・`integrate.rs` / `exact/solve.rs`・`exact/roots.rs`・`solve.rs` | 誤った判定・値 |
| 3 | BF7・BF8・BF9 | `region.rs`・`implicit.rs` / `diff.rs` / `ode.rs`・`bvp.rs` | 誤った値と、止まらない #346・#316 |
| 4 | BF10・BF11・BF12 | `nest.rs`・`pointwise.rs` / `contour.rs`・`residue.rs` / `logic.rs`・`relation/` | #295・#308・#288 の誤り。BF10 は組 1・2 の後 |
| 5 | BF13・BF14・BF16 | `exact/limit.rs`・`exact/infinite_sum.rs` / `exact/definite.rs` / `timing.rs`・`primes.rs`・画面 | 止まらない #328 と決めたこと 1 |
| 6 | BF15・BF17・BF18 | `parser.rs`・`latex.ts` / `eval.rs` / `diagram.rs`・`relation/judge/` | 「分からない」と言うもの |
| 7 | BF19 → BF20 | 画面 | 見た目と区切り |

- `expand.rs` は大きく、組 1 の BF1（∞ の Σ）・組 3 の BF7（`reduced_region`）と BF8（`difference`）・組 4 の BF12（`Defs`）・組 6 の BF17（`sum_or_prod`）が別の関数を触る。
  同じ組の BF7 と BF8 は関数が離れているので並べてよい（マージで重なったら後のほうが合わせる）
- `equation.rs` は BF9（境界値問題の線形の判定 4910 行）・BF16（`expand_lists` 6180 行）・BF18（`SetE::Compose` 2182 行）が触るが、組が別
- `lib.rs` は BF10（9022 行の 1 か所）と BF16（getter）が触るが、組が別

## 5. ステップごとの指示書

各ステップの「外す ignore テスト」は 2.2 の 2、「Fixes #N」は 2.2 の 3。完了の条件は、外す ignore テストが通ることと、足す確かめが通ること。

### BF1: ∞ の Σ・Π の数値

- **担当**: B（理由: どれも再現の式と正解の値が決まっている。ただし和の道の芯 `sum_to_infinity_from` を触るので、今の ∞ の Σ・Π のビットを前後で比べる）
- **触るファイル**: `core/src/expand.rs`（`sum_to_infinity_from` 8439・`truncated_sum` 7899・`divergence_guard` 8018）、`core/src/product.rs`、要れば `core/src/pointwise.rs`（理由の数え方だけ）、`core/tests/infinite_product.rs`・`ellipsis.rs`
- **直し方**
  - #324: 1.（そのまま足す）の `small`（`t.abs() <= 1e-17 * (s + comp).abs()`）は t = 0 でいつも真。**ちょうど 0 の項は「小さい」に数えない**（0 でない小さい項が 8 つ続いたときだけ止める）。全部 0 の和（Σ 0）は今のまま 0。Π は項の対数の和をこの関数で求めるので同じに直る
  - #326: 2.（交代級数の CVZ）の前に、項が 0 に近づくかを確かめる。`hiprec::cvz_sum` の守り（$a_k \to 0$ を外挿で確かめる）と同じ形を f64 の道にも。0 に近づかなければ「項が 0 に近づかないので発散します」（厳密値の文と同じ）
  - #325: `truncated_sum` の `biggest == 0.0` で収束とするのをやめる。0 でない項を 1 つ見るまでは打ち切らない
  - #293: 打ち切った後の残りを見積もり、和の $10^{-6}$ 倍を超える点は描かない（EL8 の `Guard` に足す）。見積もるのは、後ろの窓の $\lvert$項$\rvert$ の比が等比の減り方（窓の長さで決まる比 $r^{\ell}$）と見なせる点だけ（$\lvert t_N\rvert\frac{r}{1-r}$）。
    べきで減る点（$\sum\frac{\sin kx}{k}$）は残りを測れないので今のまま描く（EL8 の作業者の調べ: 項の大きさだけで決めると遅い級数まで消える）
  - #294: 1 点ずつ（`p(0.3)`）なら実数の値が出るので、曲線の道（点をまとめて項の対数を作る所）が、底が負の $x^k$ と $a \ne 1$ の組で NaN を作っていないかから見る。$\lvert x\rvert \ge 1$ は「項が 1 に近づかない」
  - #296: 項の極限（EL10 の厳密値の道）が求まらないとき、遠くの $\lvert a_k\rvert$ が 0 か ∞ に向かう（f64 のあふれも含む）なら「Π の項が 1 に近づかないので…」。符号の交互（$(-1.2)^k$）は $\lvert a_k\rvert$ で見る
  - ついで: `exact_finite_prod.rs` の `wallis_limit_of_the_closed_form`（ignore「文書 19 の EL10」）を流し、通れば外す（EL10 は済んでいる）
- **外す ignore テスト**: `infinite_product.rs` の `terms_not_tending_to_one_say_so`（#296）・`zero_terms_do_not_stop_the_sum`（#324）・`alternating_terms_not_tending_to_zero_diverge`（#326）、
  `ellipsis.rs` の `el8_slow_points_near_radius_are_not_wrong`（#293）・`el16_bug_product_not_real_points`（#294）・`leading_zero_terms_do_not_stop_the_truncated_sum`（#325）
- **足す確かめ**: 一時的なテストで、`core/tests/` の ∞ の Σ・Π の式（EL15 の作業者が比べた 109 個と交代の積 12 個）の値を前後で比べ、変わったものを 0 章に。
  $\sum\frac{x^k}{k!}$・ワイエルシュトラウス関数・$\sum\frac{\sin kx}{k}$ の頂点が前後で同じ（EL8 の比べ方）
- **壊してはいけないもの**: `infinite_product.rs`・`convergence.rs`・`ellipsis.rs` の今の期待

### BF2: 行列

- **担当**: B（理由: 許し幅と分数への戻し方の直し。正解は決まっている。`Rat::from_f64` は消去・グレブナー基底も使うので、変えるのは線形代数の道だけにする）
- **触るファイル**: `core/src/linalg.rs`（`exact_det` 17・`reduce_exact` 259・`reduce_judged` 380・`orthonormalize` 412・`eigenvalues` 535 の `tol` 574・`snap` 611）、`core/src/linear_map.rs`（`rotation3` 701・固有値の文）、`core/src/exact/eigen.rs`（照らし合わせ 774）、成分を式から渡す所（`expand.rs` の行列の命令。要るときだけ）
- **直し方**
  - #350・#351: f64 の値から「有限小数」と推して分数にしない（`groebner.rs` の `Rat::from_f64` 84 は最短の 10 進表示が有限なら分数にするので、1/3 が $\frac{3333333333333333}{10^{16}}$、√5 が 14 桁で通る）。
    **成分を書いた式から厳密値の道で有理数にできるときだけ** `RankHow::Exact` で言い切る（1/3 は $\frac13$ で階数 1）。有理数にできない成分（√5）は `Rounding`（「0 かどうかは確かめられない」）。`Rat::from_f64` そのものは変えない
  - #352: `tol = 1e-4 * scale.max(1.0)` の `max(1.0)` をやめて値の大きさの相対に。まとめた重根で固有空間が 0 次元になったら、まとめずに別々の根として扱う（核が空なのは「まとめすぎ」の印）
  - #353: `snap` の許し幅 `1e-7 * scale.max(1.0)` を、寄せる値そのものの大きさの相対に（$10^{-6}$ を 0 に、0.500004 を 0.5 に寄せない）
  - #354: `orthonormalize` の捨てる判定（長さ ≤ $10^{-9}$·元の長さ）を丸めの目安（数 ulp）に。成分が有理数で書かれていれば正確に計算する（#350 と同じ道）
  - #355: `rotation3` で $\lVert w\rVert$ が小さいとき、角が 0 に近いか 180° に近いかをトレース $c$ で分ける。0 に近ければ $w$ の向きが軸（$10^{-7}$ rad でも成分の丸めより十分大きい）
- **外す ignore テスト**: #350〜#355 のテスト（gp-sl0 で入る。名前は後で）
- **足す確かめ**: #124 の √2 の行列（今のまま `Rounding`）、`⟦1/3,1;1,3⟧` の核 span{(3, −1)}、黄金比、`⟦1,0;0,1.00005⟧` の 2 つの固有ベクトル、3D の回転の軸
- **壊してはいけないもの**: 文書 14 の LX のテスト・`exact_eigen` の照らし合わせ・`linalg.rs` の lib のテスト

### BF3: 読み方 1

- **担当**: B（理由: 構文の小さな直し 5 つ。今の記法のテストが広く守っているので、壊さないことが大事）
- **触るファイル**: `core/src/parser.rs`（`after_primary` 1236・後置の `!` 1238・`has_i_token` 1986・`definition_head` 3111）、`web/src/lib/latex.ts`（#164 の書き換え 1343 あたり・`superscript`）、`core/tests/notation.rs`・`web/src/lib/latex.test.ts`
- **直し方**
  - #330: `^((n))`（括弧が 2 重で中が整数）の指数だけを $n$ 階導関数にする（`f^((2))(x)` → $f''(x)$、`y^((4))` → $y''''$）。`after_primary` の `exp = self.unary()` で括弧の情報が消えるので、`^` の直後の字句で見分ける。`sin^(2)(x)` = $\sin(x)^2$（`powers_of_function_calls`）は残す
  - #331: `!!` を 1 つの記号（二重階乗）にする。値は Γ の式（奇数 $n$: $\frac{n!}{2^{(n-1)/2}((n-1)/2)!}$、偶数: $2^{n/2}(n/2)!$）か新しい関数。厳密値の道も同じ値（5!! = 15・6!! = 48）。$(5!)!$ と書けば今のまま
  - #332: 「行全体が複素数の式か」を、束縛する変数（Σ・Π・∫ の添字）の i を数えずに決める。字句の段で決めきれなければ、`surd` を `Pow` に書き換えるのを構文木を作った後（i の使われ方が決まってから）にする
  - #333: `definition_head` で、先頭が `ψ(x) =`・`psi(x) =`（関数名の字句 + 括弧の引数 + `=`）なら定義の頭と読む（`phi` と同じ）。定義があれば定義が勝つ。定義が無い `\psi(x)` は今のまま digamma。ほかの関数名（Γ・ζ）は変えない
  - #337: 括弧つきの −1（`\sin^{(-1)}`・`sin^((-1))`）も逆関数（#164 と同じ）。#330 の「括弧 2 重の指数」と同じ所で読む
- **外す ignore テスト**: #330・#331・#332・#333・#337 のテスト（gp-sl0 で入る。名前は後で）
- **足す確かめ**: `notation.rs` に `sin^(2)(x)` が $\sin^2$ のまま、`y^((4))=y` が 4 階の常微分方程式の行、`\sqrt[3]{-8}+i` が今のまま、ψ の定義の行と定義の無い digamma。`latex.test.ts` に `^{(2)}`・`^{(-1)}`
- **壊してはいけないもの**: `notation.rs`（`powers_of_function_calls`・#164・#165）・`input_forms.rs`・`latex.test.ts`

### BF4: 数値の極限

- **担当**: A（理由: 「近づいて見えます」の許し幅と早止めの直し。許し幅を狭めると今の正しい判定（丸めの揺れ）を「違う」と言い出し、広げると誤った判定がそれらしく出る。どちらも見た目では気づかない）
- **触るファイル**: `core/src/directional.rs`（`AGREE` 28・`same` 184・`along`）、`core/src/multilimit.rs`（`verdict` 452 の `gap` 473）、`core/src/limit.rs`（`growing` 359・`WINDOW` 8）、`core/src/multiradial.rs`（`coarse_radial` 742 の早止め 856・`add_coarse_radial` 867）、`core/tests/convergence.rs`・`multilimit.rs`・`directional.rs`
- **直し方**
  - #317・#318: 「同じ値」を値の大きさの相対 $10^{-6}$（`AGREE`）でなく、**それぞれの値の推定の誤差の見積もり**（外挿の残り・標本の揺れ）と比べて決める。差が見積もりより十分大きければ違う値。
    見積もりの無い道は相対の目安を丸めの桁（$10^{-10}$ ほど）に下げ、今のテストが揺れで「違う」と言い出さないか確かめる。円（球）の上の確かめが無い 3 変数（#317）は、差の小さい経路の組が残れば「判定できません」に落とす
  - #319: `growing` は有限の標本が `WINDOW`（6）個に満たないと None。あふれた標本（∞）の前の有限の標本が同じ符号で増え続け、あふれた先も同じ符号の ∞ なら発散（EL3 の `overflowed` と同じ考え）。関数の極限と多変数（半径 0.25 で 3 個しか残らない）にも
  - #320: 最後の窓で $\log\lvert f\rvert$ と $\log(1/\text{距離})$ の傾き $p$ を推定し、$p > 0$ が窓ごとにそろえば ±∞（目安 $p \ge 0.1$。$x^{-1/3}$・$n^{0.45}$・$(x^2+y^2)^{-1/6}$ が入る）。$\ln n$ のような対数の発散は今のまま「判定できません」
  - #321: 粗い円の確かめは、最後の 3 段で縮んだだけで止めない。縮み方が 1 つのべき（p ≈ 2）にそろい、残りがその見積もりより小さいことを、命令列の道（48 段）に近い深さの半径まで時間の中で確かめる
- **やらないこと**: $x^{1/3}(2+\sin x)$ の「振動」（上下の包絡の発散）
- **外す ignore テスト**: `multilimit.rs` の `three_variables_small_differences_are_not_merged`（#317）・`overflowing_divergence_in_two_variables`（#319）・`slow_power_divergence_in_two_variables`（#320）・`sampled_narrow_ridge_under_a_smooth_bowl`（#321）、
  `directional.rs` の `small_one_sided_differences_are_not_merged`（#318）、`convergence.rs` の `overflowing_divergence_in_one_variable`（#319）・`slow_power_divergence_in_one_variable`（#320）
- **足す確かめ**: 丸めの揺れだけの式（$\frac{\sin x}{x}$ の 0・$x^2$ の (2,1)・$\frac{x^2y}{x^2+y^2}$ の 0）が今のまま「存在」。判定の文が変わった今のテストは 0 章に
- **壊してはいけないもの**: 文書 2 の X0〜X7 のテスト、#276 の `radial_shrinks_for_one_variable_body_off_origin`

### BF5: 数値の積分

- **担当**: A（理由: 求積の芯 `quad.rs` の端の扱いを触る。全部の積分に効き、正しい積分を「発散」と言い出しても気づきにくい）
- **触るファイル**: `core/src/quad.rs`（`toward_end_until` 371・`min_width` 413・`geometric_tail` 456〜489、複素数の版 725・766、累次の積分）、`core/src/breakpoints.rs`（`find`）、`core/src/integrate.rs`（`linear_slope` 22〜95）、`core/tests/improper.rs`・`notation.rs`
- **直し方**
  - #299: (a) 中身がちょうど ∞ になる点（$1-\cos x$・$(x-3)^2$ の 0）は、その点で区間を分けて端の発散の判定（`toward_end`）に回す。(b) 標本に乗らない偶数位の極（$(x^2-2)^2$ の √2）は、`breakpoints::find` が $\lvert f\rvert$ の局所的な山（両隣より桁で大きい）も分ける点の候補にする（符号が変わらないので、符号の変わり目では拾えない）。
    (c) 累次の積分は内側の発散を外へ伝える（今は有限の値を足している）
  - #302: 端からの距離の下限（`min_width = 1e-12·|a|`）を $\lvert a\rvert$ の ulp の数倍にする。殻が少ない（`n < 8`）ときも端のべき（傾き）を見るか、見られなければ値を出さない（「端の近くを調べられません」）。厳密値の欄の「発散します」と食い違わないこと
  - #301: 1 次式の傾きで割る原始関数（$\frac{\sin ax}{a}$・$\frac{e^{ax}}{a}$・$\frac{a^x}{\ln a}$）は、傾きがパラメータで 0 になりうるとき、傾き 0 の枝（$x f(0)$）を持つ場合分けで包む（65 行は指数 −1 だけを避けている）
- **外す ignore テスト**: `improper.rs` の `even_order_interior_poles_diverge`（#299）・`tiny_interval_far_from_origin_diverges`（#302）、`notation.rs` の `indefinite_with_degenerate_parameter`（#301）
- **足す確かめ**: `improper.rs`・`values.rs`・`convergence.rs` の積分の値を前後で比べる（変わってよいのは issue の式だけ）。$\int_{-1}^{1}\frac{dx}{x^2}$ の文が今のまま
- **壊してはいけないもの**: #258〜#260 のテスト、主値、$\int_0^\infty\frac{\sin x}{x}dx$

### BF6: 方程式の根

- **担当**: B（理由: どれも場所がはっきりした直し。#342 は 1 行の誤り。答えは厳密値の照らし合わせで確かめられる）
- **触るファイル**: `core/src/exact/roots.rs`（`refine` 169・`dyadic_sign` 226・`real_roots_f64` 242）、`core/src/exact/solve.rs`（`quartic_roots` 173・`quartic_all` 284・`linear` 385・`verify` 839・`merge_families` 892）、`core/src/solve.rs`（`Pow` の分かれ目 149）
- **直し方**
  - #339: 区間の端がちょうど根なら、両端とも取り除いてから区間の中の根を数え直す（`Interval` の「端は根でない」を守る。今は左の端だけ取り除き、`s_lo = 0` で二分法がいつも左に縮む）
  - #340: `verify` で族 $x = b + n\cdot$周期 を $n = 0, 1$ だけでなく、元の式の定義域の条件（√x の $x \ge 0$・分母 ≠ 0）で $n$ の範囲を決める（$n \ge 0$・$n \ne -1$）。決められなければ族を出さない
  - #341: `Pow` の偶数乗（2 以外も）は $\pm\mathrm{rhs}^{1/k}$ の 2 つ（$\mathrm{rhs} \ge 0$ の条件）。`relation.rs`・`holes.rs` も同じ関数を使うので、そちらのテストも流す
  - #342: `c.iter().cloned().chain([Rat::ONE])`（179・288 行）は、最高次の 1 を含む `monic().0` にもう 1 つ 1 を足している。足さない。`irreducible_roots` を使う固有値・漸化式・定数係数の微分方程式のテストも流す
  - #343: `linear` の係数を有理数（`a.as_rat()?`）に限らず、数の式（π・√2 を含む）でも受け、周期を式で作る
- **外す ignore テスト**: #339〜#343 のテスト（gp-sl0 で入る。名前は後で）
- **足す確かめ**: 3 次の係数のある 4 次（$x^4+4x^3+6x^2-x-3$ も）、`x^2+y^2+z^4\le1, x\le0.5` の境目の頂点が z の正負でほぼ同じ数
- **壊してはいけないもの**: `exact_solve.rs`・`exact_eigen`・`exact_recurrence.rs`・文書 11 の境界のテスト

### BF7: 領域・曲線の上の積分

- **担当**: B（理由: 3 つとも原因が分かっていて、直し方が素直）
- **触るファイル**: `core/src/expand.rs`（`reduced_region` 7174 の `fconst` 7235〜7266）、`core/src/region.rs`（`MAX_RUNS` 24・313、同じ打ち切りの `quadrature`・`extent`）、`core/src/implicit.rs`（種の格子 751 の `coarse_n(48, 20)` と、点が 0 個のとき箱を広げる 841〜871）
- **直し方**
  - #305: 中身が定数かを 3 点の値でなく記号で決める（座標を使わない式だけ定数）。max・floor のような区分的な式は 3 点の値が同じでも定数でない
  - #306: 1 本の線の上の区間を 6 個で打ち切って捨てない。区間の数は手間の上限（`budget`）で決め、上限に届いたら値を出さずに知らせる
  - #307: 種の格子に点が無いとき、箱を広げる前に格子を細かくする（48 → 96 → …）。半径 0.01 の円・球が見つかること
- **外す ignore テスト**: `textbook_regions.rs` の `piecewise_constant_integrand_in_ball`（#305）・`many_runs_on_a_line`（#306）、`notation.rs` の `small_implicit_circles`（#307）
- **足す確かめ**: $\frac{245000\pi}{3}$・6354.857・$40-6\pi$・$2\pi\cdot0.04$・球面 $4\pi\cdot0.0016$。`reduced_region` を通る今の値が前後で同じ
- **壊してはいけないもの**: `textbook_regions.rs`・`set_boundary.rs` の積分の期待

### BF8: 微分

- **担当**: B（理由: 微分の規則の直し。#345 の境目の点の扱いだけ考えることがあるが、正解は定義どおりの極限で決まる）
- **触るファイル**: `core/src/diff.rs`（`abs_base` 41・`off_integer` 85・`has_i` 177・導関数の表 247・249・`Piece` 337、行列の枝）、`core/src/exact/diff.rs`（|u| の微分）、`core/src/expand.rs`（`difference` 2885 の中の `taylor`・`check_kinks_at` 7673・`@diff` の行列）
- **直し方**
  - #344: |u| の速い形 sign(u)·u′ は、u が実数の値だけを返すと言えるとき（√x・ln x のように実数から複素数を返す関数を含まない）だけ。ほかは $\frac{\operatorname{Re}(\bar u u')}{\lvert u\rvert}$。`exact/diff.rs` も同じ
  - #345: 場合分けの境目の点 a の $f'(a)$ は、選ばれた枝の導関数でなく定義 $\lim_{h\to0}\frac{f(a+h)-f(a)}{h}$ で: f が a で連続でなければ「存在しません」、連続なら左右の枝の導関数の極限がそろえばその値（$\frac{e^x-1}{x}$ の 0 で $\frac12$）
  - #346: 多項式の差分は $f(x+1) - f(x)$ を展開した多項式で直接作る（64 階まで微分するテイラーの道を使わない）。多項式でないときは、1 階ごとに式の大きさを確かめる（`MAX_NODES` を途中で）
  - #347: floor・mod の微分の印 `jump(…, off_integer(…))` が、中身が区間で整数（$\lfloor x\rfloor/2$）だと区間ごと消す。印を付ける点を、中身の値が整数の所でなく、中身が跳ぶ所（中の floor の引数が整数になる所）にする
  - #348: `diff` に `Expr::Matrix` の枝（成分ごと）。変数を含まない行列は零行列（スカラーの 0 にしない）
  - #349: 導関数の表の Si → $\operatorname{sinc} u$（`Func::Sinc`）、Shi → 0 で 1 になる $\frac{\sinh u}{u}$ の形
- **外す ignore テスト**: #344〜#349 のテスト（gp-sl0 で入る。名前は後で）
- **足す確かめ**: issue の値（$f'(-4) = -\frac14$・$f'(0) = \frac12$・$g'(0)$ は存在しない・$\Delta_x (x^2+1)^{10}$ が 1 秒以内で x = 0 で 1023・Si′(0) = 1）。`grep -l '@diff' core/tests` の微分のテストが今のまま
- **壊してはいけないもの**: 折れ目の印（`kink`）・#264 のテスト・テイラー展開

### BF9: 常微分方程式

- **担当**: B（理由: 境界値問題と解法の許し幅の直し。#315 は全部の常微分方程式の絵のビットを変えるので、変わる所を測って 0 章に書く）
- **触るファイル**: `core/src/bvp.rs`（`options` 52・`end_state` 57・`shoot` 73〜102）、`core/src/equation.rs`（境界値問題の線形の判定 4910 あたり）、`core/src/ode.rs`（`scale` 169・刻みの下限 174・181）、`core/src/flowmap.rs`（305〜315 の同じ許し）、`core/src/exact/ode_linear.rs`（1896・1903）、`core/src/exact/laplace.rs`（727〜749）
- **直し方**
  - #310: 線形の判定（状態についての偏導関数が状態を含まない）で、sign・heaviside・floor などの導関数が 0 になる関数に状態が入っていれば非線形にする（`diff.rs` は触らない。BF8 と重ねない）。`bvp.rs` は線形として決めた s で $y(b) = \beta$ を確かめ、合わなければ非線形として撃ち直す
  - #311: 退化の判定 $\lvert h(b)\rvert > 10^{-5} h_{\text{big}}$ を解法の精度（$10^{-9}$ ほど）に合わせる。$y(\pi)$（f64 の π で $\sin = 1.2\times10^{-16}$）は今のまま「解は無数」、$y(3.1416)$ は解が 1 つ
  - #312: 線形の撃ちは斉次解の大きさ $10^{12}$ で止めない（途中で大きさをそろえる）
  - #313: 条件の点で基底が定義されなくても一般解は出す（初期値問題の `no_particular` と同じ形）。できれば有界な解 $y = x^2$ も
  - #314: 照らし合わせの点を $\lvert F(s_0)\rvert < 10^{-6}$ で捨てない。許しを相対に（$\lvert$厳密 − 数値$\rvert \le 10^{-7}\max(\lvert$厳密$\rvert, \lvert$数値$\rvert)$ と小さい絶対の床）
  - #315: 誤差の許しを成分ごと（$10^{-9} + 10^{-6}\lvert y_i\rvert$）。`flowmap.rs` の写しも
  - #316: 刻みの下限を $\max(10^{-14}\,\mathrm{span}, \text{数 ulp}(t))$ にし、$t + h = t$ なら止める（特異点の手前で止まる）
- **外す ignore テスト**: `ode_conditions.rs` の `step_functions_are_not_linear`（#310）・`near_resonance_has_one_solution`（#311）・`linear_bvp_with_fast_growth`（#312）、
  `exact_ode_linear.rs` の `euler_bvp_at_singular_point_keeps_general_solution`（#313）・`laplace_of_small_coefficients`（#314）、`flow_pictures.rs` の `small_component_keeps_accuracy`（#315）・`time_keeps_moving_far_from_origin`（#316）
- **足す確かめ**: `ode_conditions.rs`・`flow_pictures.rs`・`exact_ode*.rs` を流し、#315 で変わった頂点・値は正しい値に近づいたかを確かめてから期待を直す（0 章に）
- **壊してはいけないもの**: `plan-ode-conditions.md` の 3 つの例（解が 1 つ・無数・無し）、流れの絵（文書 4 の B）のテスト

### BF10: 入れ子の不動点と点ごとの極限の細分（決めたこと 3・4、#295）

- **担当**: A（理由: 収束の判定の作り直し。不動点が反発・中立のとき、種で行き先が変わるとき（D11）に落とし穴が多く、誤った「収束」は見た目で気づかない）
- **前提**: BF1（`pointwise.rs` の理由の数え方）・BF4（`limit.rs`。BF10 は `limit.rs` を触らない）
- **触るファイル**: `core/src/nest.rs`、`core/src/ellipsis/nest.rs`（文脈の式から $F'$ を作る所）、`core/src/pointwise.rs`（`nest_points` 617・`NARROW_MS` 750・`narrow` 774・`nest_summary` 806）、`core/src/lib.rs`（9022 行の `prog.pointwise_product()` の条件だけ）、`core/tests/ellipsis.rs`
- **直し方**
  1. 2.4 の不動点の道を `Nest`（B の文脈）に足す。値と判定は点ごと（`nest_points`）と定数の行（数列の極限のパネル）の両方
  2. #295: $\sin\sin\cdots x$ は中立の不動点 0 で、どの x でも「収束（とても遅い）」と値 0。範囲の文は「どの x でも 0 に収束（とても遅い）」
  3. 止まった後の最初の 1 枚（塔の 401 点で 3.4〜3.7 秒）: 点ごとの判定が軽くなったうえで、`narrow` の 1 回の絞り込みの途中でも時間（1.5 秒）を見て止める。目安は 1 秒以内
  4. 決めたこと 4: `lib.rs` の細分を 1 秒で打ち切る条件（今は `prog.pointwise_product()`。座標を含む ∞ の積だけ）を、点ごとの極限を持つ曲線全部（`prog.has_pointwise()`。X7 の点ごとの極限・入れ子・積）に広げる
- **外す ignore テスト**: `ellipsis.rs` の `el4_iterated_sine_converges_everywhere`（#295）
- **足す確かめ**: 塔の x = 1.2・0.5・0.1・1.44 の値（$10^{-9}$）と境目 $e^{-e}$・$e^{1/e}$ の文が今のまま、$x = 0.05$ の周期 2 が今のまま、種で値が変わる `\sqrt{\sqrt{\cdots}}` の文が今のまま。
  時間（timing）: 止まった後の最初の 1 枚（`el4_tower_curve_is_fast` に足す）・$\sin\sin\cdots x$ の曲線・点ごとの極限の曲線（`y=\lim_{n\to\infty}x^n` など）の細分が 1 秒の内
- **壊してはいけないもの**: EL3〜EL6 のテスト（ビットが変わった値は 0 章に）、文書 2 の X7

### BF11: 複素積分

- **担当**: B（理由: 3 つとも原因の場所が分かっている。#308 の 256 の倍数の理由だけ先に確かめる）
- **触るファイル**: `core/src/residue.rs`（`over` 224〜227）、`core/src/contour.rs`（`classify` 377・`winding` 532 の 590〜607）
- **直し方**
  - #304: 分母の先頭の係数を丸めの 0 とみなす閾値（全部の係数の最大の $10^{-12}$ 倍）を、その係数を作った計算の大きさ（次数ごと。$e^{50z}$ なら $\frac{50^k}{k!}$ の並び）に対する相対にする
  - #308: 1 区間で曲線が何周もするのを見逃さない。中点 1 つのずれでなく、曲線の速さ $\lvert\gamma'\rvert$ から 1 区間の偏角の変化が $\frac{\pi}{4}$ 以下になる刻みを先に決める。256 の倍数で「閉じていない」になる理由（`param` の標本とそろう見込み）を確かめてから直す
  - #309: 極かを $\lvert f\rvert$ の比 $4^m$ でなく、遠くの値（定数の項）を引いた $\lvert f - c\rvert$ で見るか、小さい円の台形則の留数とローラン展開の留数がそろうかで決める。経路の上の `1+10^{-3}/(z-1)` も「1 位の極」
- **外す ignore テスト**: `complex_integral.rs` の `residue_with_fast_growing_denominator`（#304）・`winding_many_turns`（#308）・`small_residue_pole_in_theorem`（#309）
- **足す確かめ**: $e^{20z}$ の留数・700 以下の回転数・`10^{-3}/(z-0.5)` だけの表が今のまま
- **壊してはいけないもの**: `complex_integral*.rs`（#257・#274 のテスト）、文書 6 の Z のテスト

### BF12: 関係と写像 1

- **担当**: B（理由: 文書 13 の仕組みに乗せる直し。#286 は今ある等分点＋区間の囲い込みを使う）
- **触るファイル**: `core/src/logic.rs`（`arity` 56・像の所属 375・∃ の消去 1657）、`core/src/relation/judge.rs`（範囲の外の探し 1349・1518・1603・`plane_wide` 1682）、`core/src/expand.rs`（`Defs` 165〜374）、`core/src/relation/order.rs`（`open_points` 360 を共通に）
- **直し方**
  - #286: $y \in f[A]$ で A が閉区間・f が連続なら $\min_A f \le y \le \max_A f$（中間値の定理）。最小・最大は等分点と区間の囲い込み（`sweep.rs` の `Op::Sweep` と同じ）で、注記つきの近似
  - #291: 有限集合の上の ∃ は、要素ごとに代入した「または」（要素の数だけ）に開いてから消去する
  - #288: 範囲の外の探しを、範囲の端のすぐ外（範囲の幅の $\frac{1}{64}$）から始めて等比で広げる（今は範囲の長さ 1 つ分離れた所から）
  - #289: 波括弧の並びの中の名前の点を組に開く（`open_points` を `logic::arity` と所属の処理でも使う）
  - #290: `Defs` が関数の定義の中身を読むとき、集合の写像の名前を呼べる名前として渡す（行に直接書いた `f(f(1))` と同じ）
- **外す ignore テスト**: `relation_image_gaps.rs` の `image_membership_of_non_polynomial_map`（#286）・`image_membership_of_finite_relation`（#291）、`relation_wide_gaps.rs` の `band_relation_has_partners_near_the_edge`（#288）、
  `finite_point_gaps.rs` の `named_point_in_finite_set`（#289）、`relation_call_gaps.rs` の `set_map_called_inside_function_definition`（#290）
- **足す確かめ**: issue の値（$[\sin4, 1]$・$[-0.3849, 60]$・$\{0, 1\}$）
- **壊してはいけないもの**: 文書 13 の RL・FN・PO・MP のテスト（`grep -l relation core/tests`）

### BF13: 厳密値の極限と級数

- **担当**: B（理由: どれも 1 か所の直し。#328 は手間の数え方を足すだけ）
- **触るファイル**: `core/src/exact/limit.rs`（`split_log` 74・`by_series` 392・`limit` 460）、`core/src/exact/gruntz.rs`（`sign_inner` 238）、`core/src/exact/infinite_sum.rs`（`geometric_rational` 156〜169・`factorial_series` 199〜278）、`core/src/exact/values.rs`（`hurwitz` 384）
- **直し方**
  - #322: 片側の展開の係数が実数でない（$c_0 = -\ln(-1)$ の虚部）なら、その側は定義域の外として、もう片側の値を答える（`ln x` の今の扱いと同じ）。`gruntz.rs` の `sign_inner` も
  - #323: 片側の展開が失敗（Err）しても、その側が定義域の外と分かれば（$(-h)^{-1/2}$ の係数が虚数）、もう片側の値で答える。`arcsin`・`arccos` の 1 の理由を内部の言葉でなく「照らし合わせの相手がありません」に
  - #327: 下端が負なら $\sum_{k=lo}^{-1}$ の項を足す
  - #328: ループ（`for kk in 0..lo_i`・`for m in 0..start`・`while n < start`）に手間の数え（`charge`・`exhausted()`）を入れて「時間切れ」にする。$(2k)!$ の枝の $n!$ は前の値に掛けていく
  - #329: $\zeta(s, b) = b^{-s} + \zeta(s, b+1)$ で b を正にずらす（`digamma_rational` と同じく 10,000 まで）
- **外す ignore テスト**: `exact_limit.rs` の `outside_the_domain_is_not_a_real_side`（#322）・`one_sided_divergence_when_the_other_side_fails`（#323）、
  `exact_infinite_sum.rs` の `geometric_with_negative_lower_end`（#327）・`large_lower_end_returns_quickly`（#328）・`hurwitz_with_negative_shift`（#329）
- **足す確かめ**: $\lim_{x\to0}\frac{\ln x}{x^2}$・$\lim\ln x$ が今のまま、#328 の 3 つの式が 1 秒以内に答えるか断る
- **壊してはいけないもの**: `exact_limit.rs`・`exact_gruntz.rs`・`exact_infinite_sum.rs`（#261 のテスト）

### BF14: 厳密値の定積分

- **担当**: A（理由: 原始関数の跳びと偶数位の 0 は、見落とすと発散する積分に有限の値を作る。照らし合わせの相手が無い所（発散）では捨てられずに残りうる）
- **触るファイル**: `core/src/exact/definite.rs`（`split_points` 64・`zeros_inside` 121〜169・`definite` 331〜339・デルタ関数 435）。読むだけ: `exact/integrate.rs`（`rule_weierstrass` 938・`TrigSub::Tan` 1011）、`exact/poly.rs`（`rational_roots` 240）
- **直し方**
  - #297: 原始関数に $\tan\frac{x}{2}$・$\tan x$ の置換が入ったら、その極（$x = \pi + 2\pi n$ など）でも区間を分け、区間ごとに片側の極限で端の値を取る。冒頭のコメント（置換は使わない）を今のコードに合わせて直す
  - #298: 分母の 0 を符号の変わり目だけでなく偶数位の 0 も探す。多項式は平方の因子（`rest_poly` の重根）、$1-\cos x$ のような三角関数は 0 の族を方程式の道で求めて区間の中のものを拾う。その 0 で端の極限が ±∞ なら「存在しません（発散します）」
  - #300: `rational_roots` は重根を 1 回しか返さないので、割るときに重複度の分だけ割る（`definite.rs` の側で。`poly.rs` は変えない）。見逃しを許す幅 `(hi-lo).min(1.0)*4/400`（164 行）を標本の刻みに合わせる
  - #303: 端の等しさを `to_f64` でなく厳密な項で比べる（`lo == hi` の前に $a - b$ が 0 かを式で）。デルタ関数の位置（435）・122 行も同じ
- **外す ignore テスト**: `exact_integrate.rs` の `definite_across_tangent_substitution_jump`（#297）・`definite_even_order_interior_zero_diverges`（#298）・`definite_rational_double_root_long_interval`（#300）・`definite_ends_closer_than_f64`（#303）
- **足す確かめ**: π をまたがない $[0, 3]$・$[0, \pi]$ と $[-2, 2]$ の $\ln x^2$ が今のまま
- **壊してはいけないもの**: `exact_integrate.rs`・`exact.rs`（例の表 `tools/exact/cases.py` の定積分の行）

### BF15: 読み方 2（決めたこと 7 を含む）

- **担当**: B（理由: 構文の結び方の直し。今の記法（集合の合成 `S∘R`・外積 `a×b`・#145 の論理式）を壊さないことが大事）
- **前提**: BF3（`parser.rs`・`latex.ts`）
- **触るファイル**: `core/src/parser.rs`（`@cases` の条件 1568〜1613・積の段の `×`・`∘` 1191・`paren_is_formula` 2501）、`web/src/lib/latex.ts`（`exists`・`forall` 1284）
- **直し方**
  - #334: 場合分けの条件に `Tok::Sym` の関係（≠・∈・∨・∧・¬）も受ける（行の条件と同じ論理式として読む）
  - #335: × を · より強く結ぶ（$p\cdot q\times s = p\cdot(q\times s)$。教科書の慣習）。スカラーどうしの × は今のまま掛け算
  - #336: ∘ の右辺が関数の呼び出し `g(x)` なら $(f\circ g)(x)$ と読む。集合の合成 `S∘R`（文書 13）は今のまま
  - #338: `paren_is_formula` で、関係が深さ 2 以上（`((x<1))`）でも式と見る。文字の ° は論理の記号に数えない
  - 決めたこと 7: `\nexists` を `¬∃` にする（`\nexists a\in[0,1], …` → $\neg$ のついた `@exists(a,0,1) …`。作用域は ∃ と同じ）
- **外す ignore テスト**: #334・#335・#336・#338 のテスト（gp-sl0 で入る。名前は後で）
- **足す確かめ**: `latex.test.ts` に `\nexists` の 2 行（範囲あり・なし）、`notation.rs` に `a\times b`・`(f\circ g)(x)`・`S\circ R`・#145 の式が今のまま
- **壊してはいけないもの**: `notation.rs`・`input_forms.rs`・`latex.test.ts`・文書 13 の RL3 のテスト

### BF16: 止まらない守りの器と式の側（決めたこと 1）

- **担当**: B（理由: 画面と計算エンジンの両方を触る中くらいの仕組み。新しい計算は無い）
- **触るファイル**: `core/src/timing.rs`（作業の切れ目・`note_unfinished`）、`core/src/expand.rs`（`many_terms` 8189・`arithmetic_list` 8224）、`core/src/equation.rs`（`expand_lists` 6180）、`core/src/primes.rs`（区間ごとの篩・`total`）、`core/src/lib.rs`（`MeshResult::unfinished`）、
  `web/src/lib/plot.worker.ts`・`types.ts`・`web/src/App.svelte`（「計算中」と続きの頼み。3716 行の 2 段階の表示の近く）
- **直し方**: 2.3 のとおり。続きの状態は、`many_terms` は（鍵, 次の k, `accurate::Sum`・`Product` の中身）、素数は（鍵, 次の区間, 部分和）、リストは（鍵, 作った要素）。
  素数の N（`set_limit`）・リストの要素の数には今までどおり上限を付けない。説明の文は「途中の値（k ≤ 3.2×10⁹ まで。計算中）」「素数 ≤ 2³⁴ まで（計算中）」
- **外す ignore テスト**: 無し
- **足す確かめ**: 作業の切れ目 50 ms で `\sum_{k=1}^{10^{12}}\frac{1}{k^2}` が 1 回目に途中の値と知らせを返し、続けると知らせが消えて値が出る。切れ目を大きくして 1 回で計算した値とビットまで同じ。
  素数の N = $2^{30}$・リストの組み合わせ $2^{20}$ 個も同じ形。`set_fixed_timing(true)` では区切らない。画面: 「· 計算中」が出て、終わると消える（`check.cjs`）。説明の行が増えて下の行が動かないこと（`docs/ui-layout.md`）
- **壊してはいけないもの**: 文書 19 の D15（`el2_no_term_limit_for_numbers`）・EL14 の素数の値・2 段階の表示

### BF17: 座標を含む Σ・Π の項の多い所（決めたこと 2）

- **担当**: B（理由: 点ごとに累積する命令を足す。器は EL11 の `#prodinf` と同じ形があり、m ≤ 2000 の今の道とそろえる所に注意すればよい）
- **前提**: BF1・BF16（`expand.rs` の Σ の同じ辺り）
- **触るファイル**: `core/src/expand.rs`（`sum_or_prod` 8121 の `(b - a) >= MAX_TERMS` の枝・`partial_series`）、`core/src/eval.rs`（点ごとの累積の命令）、`core/src/pointwise.rs`（器を使うなら）、`core/tests/ellipsis.rs`
- **直し方**: 項に座標が入る Σ・Π で項が 2,000 を超えるとき、式に展開せず、項の命令列を別に持って点ごとに k = a..b を回して `accurate::Sum`・`Product` で足す・掛ける命令にする（EL11 の (1)。`pointwise::OP` の Binder → `Op::Limit` の器に入れる）。
  「項が多すぎます（2000 個まで）」の誤りは消す。点の数 × 項の数が重い行は BF16 の守り（途中の曲線と「計算中」）
- **外す ignore テスト**: 無し
- **足す確かめ**: ⚙ の段 m = 5000 の `y=\sum_{k=1}^{\infty}\frac{x^k}{k}` と $\prod$ の行が描け、m = 2000 では今の式の道と同じ点の値が $10^{-12}$ 以内。`y=\sum_{k=1}^{10^4}\frac{\sin kx}{k}` が描ける
- **壊してはいけないもの**: m ≤ 2000 の今の道（頂点のビット）、EL11 の `el11_stage_m_for_series`

### BF18: 関係と写像 2（決めたこと 1 の図・6・8）

- **担当**: B（理由: 今の図と判定の仕組みに乗せる。時間の守りは BF16 の器を使う）
- **前提**: BF12（`relation/judge.rs`）・BF16（器）
- **触るファイル**: `core/src/diagram.rs`（`MAX_NODES` 27・`MAX_HASSE` 29・`SIFT_WORK` 504）、`core/src/diagram/arrows.rs`（`MAX_COLUMN` 19・146）、`core/src/relation/judge.rs`（`BUDGET_MS` 34）・`relation/judge/screen.rs`（`show_on` 77）、`core/src/equation.rs`（`SetE::Compose` 2182）・`core/src/set_image.rs`（`label` 85）
- **直し方**
  - 決めたこと 1: ハッセ図・矢印図の 128 個と有向グラフの 24 個の上限を外す（誤り・格子の点への切り替えをやめる）。被覆関係・配置・交差を減らす並べ替えは BF16 の時間の守りで区切り、途中まで描いて説明に「要素 300 個のうち 180 個まで描きました（計算中）」。
    128 個を超える台の判定は今の標本の判定（#287。`relation/finite.rs` の `FULL` は判定の全数の境目なので残す）
  - 決めたこと 6: 画面からの判定（`show_on` が呼ぶ `super::judge`）だけ 200 ms（`SCREEN_BUDGET_MS = 200.0`）。`judge()`・テストの 50 ms は今のまま
  - 決めたこと 8: 式で解ける写像どうし（RL2）の合成 `Q\circ P` は、代入した関数 $y = Q(P(x))$ の行として描き、説明「写像の合成 Q ∘ P（P を Q に代入した関数 y = 2(x + 1)）」。解けない写像・関係の合成は今のまま像集合（近似）
- **外す ignore テスト**: 無し
- **足す確かめ**: 整除の関係の 1〜200 のハッセ図が描ける（時間の守りの途中の文も）、30 個の有向グラフ、`Q\circ P` の説明、`x-y\in\mathbb Z` の画面の判定が 200 ms を使う
- **壊してはいけないもの**: 文書 13 の FN1〜FN3 のテスト、#287 の標本の判定、`samples.ts` の `Q\circ P` のサンプル（1101 行）

### BF19: 画面と表示

- **担当**: B（理由: 画面の位置の確かめ（`docs/ui-layout.md`。押す・動かす前後の位置を比べる）が要る）
- **触るファイル**: `web/src/lib/exactReserve.ts`・`ExpressionItem.svelte`（点の行の値）、`core/src/exact/latex.rs`（856 行の `short`）。3.2 が決まったら `web/src/App.svelte`（`addSample` 8194。#280）、`core/src/equation.rs`（r・θ の読み分け。#282）
- **直し方**
  - #281: PP8 の「見えない写しで高さを先に取る」形（`exactReserve.ts`）を、パラメータを使う点の行の値（近似 22.5 px と厳密値 18.94 px）にも使う
  - 決めたこと 5: `exact/latex.rs` で引数が短いときに括弧を省く所で、Γ はいつも括弧（`Dirac` と同じ扱い）。$\Gamma\left(n\right)$。今の期待の文字列が変われば直す
  - #280・#282: 3.2 の Q1・Q2 が決まってから
- **外す ignore テスト**: 無し（画面）
- **足す確かめ**: 厳密値の LaTeX のテスト（$\prod_{k=2}^{n}(k-1) = \Gamma\left(n\right)$）。群「パラメータの平面」の例 A で、動かしている間と止まった後の点の行の下の行の位置が同じ（`check.cjs`）
- **壊してはいけないもの**: `exact_finite_prod.rs`（EL12 の Γ の書き方）・`latex.test.ts`

### BF20: 区切りの確かめ

- **担当**: C（理由: 決まった手順の確かめと一覧づくり）
- **前提**: BF1〜BF19
- **やること**
  1. 全体のテスト（`cargo test --profile fasttest --no-fail-fast`・`npm run check`・`npm test`）と、静かなときに `cargo test --release --features timing`
  2. `grep -rn 'ignore = "#' core/tests` で、`#N` つきの ignore が残っていないか。残るものは理由を 0 章と `docs/debug-log.md` に
  3. `?bench=1&set=samples` の掃引（誤り・console・時間）
  4. 閉じるものの一覧: 1.2 の 20 件と、「Fixes」で閉じなかったもの（`gh issue list` で確かめるだけ。**issue には書き込まない**。閉じるのは利用者）を `debug-log.md` と報告に

## 6. 危ない所

- **許し幅の両側**: 「同じ値」「0 とみなす」「分数に戻す」の許し幅（BF2・BF4・BF11）は、狭めると丸めの揺れを「違う」と言い、広げると誤りを隠す。直す前に、丸めだけの式（逆向きの確かめ）を必ずテストに置く
- **数値の芯のビット**: BF1（`sum_to_infinity_from`）・BF5（`quad.rs`）・BF9（`ode.rs` の許し）は、issue と関係の無い値も少し動かしうる。前後で比べて 0 章に
- **厳密値と数値の食い違い**: BF5 と BF14（偶数位の極）、BF4 と BF13（片側の極限）は同じ式を 2 つの道が見る。両方が直った後に、同じ式で答えがそろうかを BF20 で確かめる
- **途中の値**: BF16〜BF18 の途中の値を答えのように見せない（2.3）。値の欄にも「途中」と書く
- **種と不動点**: BF10 のニュートン法の $T^*$ は、種からの列の行き先と限らない（√2 の塔の 4 は反発）。縮む区間に入ったことを確かめるまで答えにしない
- **構文の副作用**: BF3・BF15 は、今まで別の意味で読んでいた入力の意味を変える（`f^{(2)}`・`5!!`・`p\cdot q\times s`）。README の「数式の書き方」に書き足す

## 7. ほかの計画との関係

| 計画 | 関係 |
|---|---|
| 文書 19（`plan-ellipsis.md`） | BF1 は EL8・EL11・EL16 の残り（#293・#294・#296）、BF10 は EL4 の入れ子の点ごとの判定（#295・止まった後の 3.5 秒）、BF16 は D15（上限なし）の守り、BF17 は D28（段 m）の 2,000 項の制限 |
| 文書 13（`plan-relations.md`） | BF12 は RL4・RL5・RL9・FN3・PO0 で見つけた不具合、BF15 の `\nexists` は RL3、BF18 は FN2・FN3 の上限・RL7 の時間・RL4 の合成の説明（`docs/debug-log.md` の質問 1・3・4・7） |
| 文書 14（`plan-linear-maps.md`） | BF2 は線形写像の行の文（階数・固有値・回転の軸）、BF19 の #280 は線形写像のサンプル |
| 文書 18（`plan-param-plane.md`） | BF19 の #281 は PP8 の `exactReserve.ts` の形を点の行に |
| 文書 2（`plan-analysis.md`） | BF4 は X0・X1（多変数の極限）と方向微分、BF10 の細分は X7（点ごとの極限）の曲線にも効く |
| 文書 6（`plan-locus-complex-integral.md`） | BF11 は Z2〜Z4（留数・回転数・留数定理の表） |
| 文書 7・8（`plan-exact-core.md`・`plan-exact-areas.md`） | BF13・BF14 は LM・SR・IG、BF6 は SC、BF8 の #344 は DF、BF9 の #313・#314 は OD |
| `plan-ode-conditions.md` | BF9 の境界値問題（#310〜#312）。3 つの例（解が 1 つ・無数・無し）を壊さない |
| 文書 11（`plan-set-boundary.md`） | BF6 の #341 は境目の面（`holes.rs`・`relation.rs` も `solve.rs` を使う） |
| `docs/ui-layout.md` | BF16 の「計算中」の文、BF19 の #281 |
| 式・概念集（利用者が渡す md） | この段の後。BF3・BF15 の記法（n 階導関数・二重階乗・`\nexists`・スカラー三重積）は概念集の式でもよく使う |
