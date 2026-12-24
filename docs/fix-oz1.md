あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の実装の担当です。

# 仕事
**漸化式の項に付いた ∀n・∃n・lim・有界の条件**（マンデルブロ集合を $\{c\in\mathbb C\mid\forall n\in\mathbb N,\ \lvert z_n\rvert\le2\}$ と定義どおりに書いた行が、30 秒以上かかる・終わらない）と、**ちょうど 0 の積分の真偽**（$\int_{-1}^{1}(x^3+10^{-12})dx=0$ を真と言う誤り）の 2 つを、下の設計に沿って最後まで作る。先に後ろの誤りの直し（設計の 0 と 2）、次に漸化式（設計の 1）。
触るのは core/src/claim.rs の値を比べる所・core/src/exact（積分の道）・logic.rs の `term_by_term` のまわり・views/complex_sets・逃げる時間の計算を使う所。judge.rs の証拠（ε–δ の担当）・views/evidence*・views/neighborhood*・claim/shapes（数の集合の形）は変えない。

# 始め方
`git fetch origin && git checkout -b claude/oz1 origin/claude/oz1`（この指示のファイルだけを足した枝。最後に docs/fix-oz1.md を消してから終わる）
まず docs/cloud-notes.md を全部読み、「共通の決まり」に従ってください。次に docs/plan-textbook-input.md（文書 33）の TI10〜TI15 の記録、docs/plan-number-sets.md（文書 34）の NS2・NS4 の記録、docs/ui-layout.md、触る所のコードと、その頭の説明を読む。

# 進め方
1. 下の「下調べ」は、少し前の版で試した結果。行の番号はずれているので、名前で探す。答えの値は手計算で確かめ直してから使う。
2. 1 件ごとに、テストを先に書く。名前・数・向き・開閉を変えた例を入れ、真の例と同じ数だけ偽の例を入れる。文字列を 1 つずつ見分けて答えを返す直し方はしない。
3. 途中までの調べで「真」「偽」と言わない。
4. **スイッチを押した前後・スライダーを動かしている間に、ほかの物の位置が変わらない**こと（docs/ui-layout.md）。Chrome で前後の位置を測って比べる。
5. 図は、開いてすぐ何の図か分かり、つかんで・スライダーで・▶ で動かせるものに。文字や線の重なりが無いか、絵を撮って自分で見る。幅 390 の画面でも見る。
6. 1 件終わるごとにコミットし、3 件ごとに一度 push する。始めから落ちているテストは直さず、名前だけ報告に書く。

# 大事なこと
- 設計は少し前の版で書いた。先に下の表の例を今の版で確かめ、もう直っているものは外す（NS2・NS3・NS4 が後から入った。番号つきの ∀・∃ は core/src/logic/endless.rs が先に取ることがある）
- 小数を書いた数は、丸めた値とみなして $10^{-9}$ の割合の差を許す（$0.3333333333333=\frac13$ は真。core/tests/claim.rs にある決めごと。変えない）。$10^{-12}$ のように累乗・分数で書いた数はちょうどの数
- 有限の回数しか調べていないのに「すべての $n$ で成り立つ」と言わない。逃げると分かった点・$\lvert z\rvert\le2$ に閉じ込められると証明できた点・決まっていない点（途中の回数）を分け、注に回数を書く
- 定義どおりに書いた行と、短い名前（`escape` など）の行の絵が、同じ回数なら同じになること。係数や次数の違う漸化式（$z^3+c$・共役・実数の $rx(1-x)$）でも動くこと
- 画面を止めない（1 回の仕事に上限。拡大したら、その範囲で細かく計算し直す）

# 設計
2026-12-24。見た repo は `gp-vw0`（9849f63a ＋ 未コミット）。コードは変えていない。行番号はこの版のもの。
「試した」は zp3.exe で確かめたもの。「見積もり」「推測」は測っていない。入力は同じフォルダの `prep-orbit-zero-*.txt`。

## 0. 先に直すべき誤り（試した。答えが間違っている）

| 入力 | 出た答え | 正しい答え |
|---|---|---|
| $\int_{-1}^{1}(x^3+10^{-12})\,dx=0$ | 成り立つ（真） | 偽（値は $2\cdot10^{-12}$） |
| $\int_{-1}^{1}(x^3+10^{-12})\,dx>0$ | 成り立たない（偽）（左 0.000000000001999…、右 0） | 真 |
| $\int_{-1}^{1}(\sin(x^3)+10^{-13})\,dx=0$ | 成り立つ（真） | 偽（値は $2\cdot10^{-13}$） |
| $\int_{-1}^{1}(\sin(x^3)+10^{-13})\,dx>0$ | 成り立たない（偽） | 真 |
| $\int_{-1}^{1}(x^2+10^{-13})\,dx=\frac23$ | 成り立つ（真） | 偽（差は $2\cdot10^{-13}$） |

- 同じ中身を ∃ の文に入れると（`@exists(x∈ℝ) @int(t,-1,1)(t^3+10^(-12)) =0`）正しく「偽」。誤りは量化の無い行の道だけ。
- 原因（コードを読んだ結論）: `core/src/claim.rs` の、行を `Link` にする所（219 行）が `crate::expand::expand` した式だけを持つ。積分はそこで f64 の数になる。`exact_order`（522 行）はその数を受け、`Converter::term` の「小数」の印（`exact/convert.rs` 176 行）で None を返し、`holds` の許す差 $10^{-9}$ に落ちる。
- 直し方は 2.3 の (C)。

---

## 1. 漸化式の項に ∀n・∃n・lim・有界の付いた集合

### 1.1 今の流れ

1. `views/complex_sets.rs` 370 行 `builder`: 条件の中の `Quant` を `logic::term_by_term` で番号ごとに開く（座標が $z_n$ の中に隠れて見えないため）。
2. `logic.rs` 1047 `indexed_terms`: 番号の集合は有限集合か ℕ だけ。ℕ は $1,\dots,60$（`TERMS`）。1070 `term_by_term`: 60 本の「かつ」（∃ は「または」）。
3. 複素数でない集合は `logic.rs` 2413 の `quant` から同じ `term_by_term`。
4. `expand.rs` 3888 `term` → `term_value` → `resolve_term`: 項ごとに、初項からの式を丸ごと作る。
5. `condition.rs` 266 `relation`: 式の大きさの見積もりが `SPLIT_LIMIT`（141 行、4000）を超えると、実部と虚部に分けず複素数のまま計算する。
6. `equation.rs` 3536 `compile_clauses`: 60 本の原子の領域。`gpu2d.rs` の `MAX_CUTS` = 8 を超えるので GPU の画素ごとの道に入らず、CPU の格子（`mesh::implicit_curve_2d`）と `boundary/outline.rs` の縁になる。
7. `value_logic/extent.rs` 19 `first_index`（$\min\{n\mid\lvert z_n\rvert>2\}$）も、番号ごとに式を作る。

試した結果:

| 行 | 結果 |
|---|---|
| Mandelbrot、$n\in\{1..6\}$ | 描ける「不等式の領域（6 本）」0.28 秒 |
| Mandelbrot、$\exists n\in\mathbb N,\ \lvert z_n\rvert>2$ | 20 秒で終わらない |
| 実数 $a_0=x,\ a_{n+1}=a_n^2-y$、$\forall n\in\{1..8\}\ \lvert a_n\rvert\le3$ | **20 秒で終わらない**（8 項だけ） |
| 2 つ組 $(u_n,v_n)$、$n\in\{1..5\}$ | 描ける 0.17 秒 |
| $\lim z_n=0$、$\lim\lvert z_n\rvert=\infty$ | 誤り「変数 'c' はここでは使えません」 |
| $\exists M\in\mathbb R\ \forall n\in\mathbb N\ \lvert z_n\rvert\le M$ | 誤り「表示中の座標のどれかを使った式に…」 |

33 秒（∀n∈ℕ）と 11 秒（$n\le30$）は `docs/plan-textbook-input.md` 159 行の記録で、自分では測っていない。

遅い理由: 項 $n$ を初めから計算し直すので、規則の計算が点ごとに $1+2+\dots+60=1830$ 回（進めれば 60 回）。さらに原子が 60 本で、縁の候補の線も 60 組。
縁が粗い・「開でも閉でもない」の理由（**推測**）: 原子の値 $\lvert z_{60}\rvert-2$ は遠くで $10^{100}$ を超える。格子の線形の補間がずれ、`boundary.rs` の許し $\varepsilon$（表示範囲での $\lvert g\rvert$ の最大 × $10^{-6}$）も巨大になる。

### 1.2 直し方の中心: 番号を進める 1 つの命令 `Op::Orbit`

`sweep.rs` の `SweepMin`（`Op::Sweep`、節 `#sweep_min`）と同じ組み込み方で、節 `#orbit` と命令 `Op::Orbit` を足す。集合の名前・文字列は見ない。60 本の原子が 1 本になる。

**節の形**

`Expr::Binder { op: "#orbit", var: 番号の文字, args: [向き, 初めの番号, 調べる番号の並び, 成分の数, 初項…, 規則…], body: 余裕 g }`

- 状態の成分は `#s0, #s1, …`（どれも実数）。複素数の数列は成分 2 つ。規則と初項を `set_image::complex::parts` で**1 回分だけ**実部と虚部に分ける（1 回分なので膨らまない）。これで `eval_batch_real`・区間演算・実数の GLSL がそのまま使える。
- 規則・初項が `args` に見えるので、座標 `c`・`x`・`y` が `collect_vars`・`substitute`・座標の回転から見える（今の「z の中に隠れている」問題が消える）。
- `body` は番号 $n$ の条件の余裕 $g_n$（$g_n\le0$ か $g_n<0$ が「成り立つ」）。$\lvert z_n\rvert\le2$ は $u^2+v^2-4$（今の `squared` と同じ）。

**値**

$m_n=\dfrac{g_n}{1+\lvert g_n\rvert}$ として、∀ は $\max_n m_n$、∃ は $\min_n m_n$。原子は「値 $\le0$」か「値 $<0$」。

- 符号は変わらず、値は $[-1,1]$ に収まる。上の $\varepsilon$ と補間の問題が起きない。
- 「初めて破れた番号で止めた値」にしないこと。番号の変わり目で値が飛び、破れているのに 0 に触れる所ができて、偽の線が出る。$m_n$ が 1 に十分近くなった点から外すのはよい。

**規則の取り出し**（新しい `core/src/recurrence_rule.rs`。`views/family/orbit.rs` の 40〜70 行と `expand.rs` 1359 `rule_parts` の共通の形）

- 条件に出る数列から始め、規則の中の数列をたどって集める（$u$ が $v$ を使う組も自動で）。`rule_parts` は組を利用者が並べる形なので、そのままは使えない。
- 前の $r$ 項を使う規則は、成分を $r$ 倍にして持つ。規則の中の番号 $n$ そのものも許す（`orbit.rs` は `" n"` で済み）。
- 受けない形（None で今の道へ）: 場合分け・偶数項と奇数項で別の規則・$a_{2n}$ のような番号・番号が 1 段でない・成分が 8 を超える・規則の中の Σ や ∫。
- 本体の番号は $n+d$（$d$ は定数）だけ。$\lvert z_{n+1}-z_n\rvert$ は、ずれの分だけ前の状態を持つ。
- 条件が等式・≠ を含むとき、本体に別の量化があるときは None。
- 本体の「かつ」は ∀ なら節を分け、「または」は 1 つの番号の中で $\min$ にする。< と ≤ が混じる「または」は None。

**開く場所**

- `logic::term_by_term` の初めで `orbit_atom(exists, var, range, body)` を試し、できれば 1 本の `Chain` を返す。3 つの呼び出し元（`complex_sets.rs`・`logic.rs`・`extent.rs` は別関数）のうち前の 2 つは変えずに済む。
- 座標を使わない数列（`first_known_term` があり、規則・初項に座標も集合の変数も無い）は今の道のまま。
- 番号が少なく式が軽いとき（$n\le6$ など）も新しい道でよい。ただし前の項の 1 次式は今の道のほうが正確で速い（`orbit.rs` 74 行と同じ判定）。
- `condition.rs` の `relation`: 節を含む式は分けずに `chain(a, rel, b)` を返す。`set_image/complex.rs` 161 `always_real` に節を足す。`SPLIT_LIMIT` はほかの式のために残す。
- `expand.rs` 3521 の隣に「展開済みの節はそのまま」を足す。

**計算**（`core/src/orbit.rs`。`fractal.rs` の `Batch`・`escape_loop` と同じ、生きている点だけ詰める形）

- 点の塊ごとに、初項 → 規則 1 回 → 余裕、をくり返す。
- 桁あふれ（有限の大きな値から ±∞・NaN）は、そこで止めてそれまでの max/min を使う。NaN だから「成り立たない」とはしない（$\forall n\ \lvert z_n\rvert\ge1$ は、飛んでいく点で真のまま）。
- 規則の値が無い点（$0/0$ など、大きくない値からの NaN）は、その番号から先の項が無いので、∀ は成り立たない（$m=1$）、∃ はそれまでの min。
- 区間演算: 状態の箱を進め、$g_n$ の下限が正になった番号があれば ∀ は「全部外」。状態の箱が広がりすぎたら $[\text{今の下限},1]$ を返す（狭めすぎない）。

**GPU（縁をなめらかに）**

- `eval/glsl.rs` 199 行は `Op::Sweep` を断る。`Op::Orbit` は断らず、規則・初項・余裕を下請けの関数にして、値・二重数（勾配）・区間の 3 つとも `for` で回す。回数は uniform（`fractalMaterial.ts` 196 行と同じで、ループを展開させない）。
- これで `gpu2d.rs` の `Scene2d` に 1 本の不等式として入り、画素ごとに塗りと縁が出る。表示範囲を拡大しても縁が粗くならない。
- `iterateMaterial.ts` は点の群を動かす材質なので使わない。脱出時間の材質（`fractalMaterial.ts`）は行の全体が 1 つの図のときだけの物で、∪・∩・∖ と合わせられないので、これも使わない。使うのは「回数を uniform にしたループ」の書き方だけ。
- GLSL に移せない関数は、CPU の格子のまま。

**開閉**

余裕が状態の連続な式で、規則・初項が多項式なら、式の形で決める。≤ だけの ∀ は閉、< だけで有限個の ∀ は開、< だけの ∃ は開、有限個で ≤ だけの ∃ は閉。縁の折れ線の型からは決めない。$\forall n\in\mathbb N$ で ≤ だけのとき、本当の集合も閉（閉集合の共通部分）なので「閉集合」と言ってよい。< の ∀n∈ℕ と ≤ の ∃n∈ℕ は、本当の集合の開閉を言わない。

### 1.3 有界・極限を同じ節に直す

| 書き方 | 直した条件 | 言えること |
|---|---|---|
| $\exists M\ \forall n\ \lvert z_n\rvert\le M$、$\sup_n\lvert z_n\rvert<\infty$ | $\forall n\le N\ \lvert z_n\rvert\le R$ | 外れた点は有界でない（証明あり） |
| $\lim\lvert z_n\rvert=\infty$ | $\exists n\le N\ \lvert z_n\rvert>R$ | 入った点は本当に入る |
| $\lim z_n=L$ | 下の 3 段 | 入った点は本当に入る |

**逃げる半径 $R$（点ごと）**: 規則が前の項の多項式 $\sum_{k\le d}a_kz^k$（$a_k$ は座標の式）で $d\ge2$、$a_d\ne0$ なら

$$R=\max\Bigl(1,\ \frac{2+\sum_{k<d}\lvert a_k\rvert}{\lvert a_d\rvert}\Bigr).$$

$\lvert z\rvert\ge R$ なら $\lvert p(z)\rvert\ge\lvert z\rvert^{d-1}\bigl(\lvert a_d\rvert\lvert z\rvert-\sum_{k<d}\lvert a_k\rvert\bigr)\ge2\lvert z\rvert$ なので、必ず ∞ へ行く。$z^2+c$ では $R=2+\lvert c\rvert$。
$d=1$ で $\lvert a_1\rvert>1$ なら $R=\frac{\lvert a_0\rvert}{\lvert a_1\rvert-1}$ より外（厳密に大きい）で成り立つ。
番号 $n$ が係数に入る規則・2 つ組・2 項の漸化式・有理式・超越関数には、この証明が無い。$R=10^6$ として「大きくなったので、有界でないとみなした近似」と言う。

**$\lim z_n=L$**（$L$ は数か座標の式）

1. 規則が連続なら $L$ は不動点でなければならない。$f(L)=L$ がいつも成り立つ式でなければ、条件に等式 $f(L)=L$ を足す（Mandelbrot の $\lim z_n=0$ は $c=0$ の 1 点）。
2. $L$ が数で、区間演算で $\sup_{\lvert z-L\rvert\le r}\lvert f'\rvert\le q<1$ となる $r$ が見つかれば（$r$ を半分ずつ小さく）、$\exists n\le N\ \lvert z_n-L\rvert<r$ に直す。入った点は必ず $L$ へ行く。
3. 見つからない（中立・反発する不動点、番号の入る規則）ときは「この方法では決められません」。

**番号の上限 $N$**: 既定は 100（脱出時間の `AUTO_ESCAPE_STEPS` と同じ）。⚙ で自由に変えられ、上限は付けない。今の 60 から変わるので、README 3797 行の「60 項まで」も直す。

### 1.4 有限の番号までで決めたことの文

$S$ を書いた集合、$S_N$ を描いた集合とする。∀ では $S\subseteq S_N$、∃ では $S_N\subseteq S$。

- ∀n∈ℕ: 「n = 1〜100 を調べた。塗っていない点は、条件を破る番号が見つかった点。塗った点は 100 番目までは成り立つ（その先は調べていない）」
- ∃n∈ℕ: 「n = 1〜100 を調べた。塗った点は、条件に合う番号が見つかった点。塗っていない点は 100 番目までに見つからなかった」
- 有界（$R$ の証明あり）: 「塗っていない点は、100 番目までに逃げる半径を超えた（必ず ∞ へ行く）。塗った点は 100 番目までに超えなかった」
- 番号が有限集合: 注は付けない（全部調べた）。
- 点の所属・面積・包含の答えも同じ向きで。∀n∈ℕ の「入る」は「100 番目までは入る」、「入らない」はそのまま言い切る。面積は「上から近づく値」。計算は f64 なので、境目の丸めの近くの点は言い切らない。

### 1.5 変えるファイル

| ファイル | 変えること |
|---|---|
| 新 `core/src/recurrence_rule.rs` | 規則・初項・成分の取り出し、逃げる半径 |
| 新 `core/src/orbit.rs` | 節、命令の計算（点・区間） |
| `core/src/logic.rs` | `term_by_term` の初めで節に。番号の集合に $\{n\in\mathbb N\mid n\ge k\}$ も |
| `core/src/views/complex_sets.rs`・`complex_sets/condition.rs`・`set_image/complex.rs` | 節を分けずに通す |
| `core/src/eval.rs`・`eval/pieces.rs`・`eval/glsl.rs`・`eval/glsl_complex.rs` | `Op::Sweep` のある腕すべてに `Op::Orbit`（eval.rs だけで 14 か所ほど） |
| `core/src/expand.rs` | 展開済みの節をそのまま通す |
| `core/src/value_logic/extent.rs` | $\min\{n\mid\dots\}$ を「初めて成り立つ番号」の命令に（`Op::Orbit` の 3 つ目の向き） |
| `core/src/views/family/orbit.rs` | 規則の取り出しを共通のものに（動きは変えない） |
| `core/src/equation.rs`・`lib.rs` | 開閉を式の形で。回数の uniform |
| `web/src/lib/gpu2dMaterial.ts` と ⚙ の欄 | 回数 $N$ |

段: OZ1 規則の取り出しと CPU の命令 → OZ2 開閉と文 → OZ3 GLSL → OZ4 有界・極限 → OZ5 `first_index`。OZ1 だけでも 33 秒は消える見込み。

### 1.6 計算の量（見積もり。測っていない）

- 規則の計算: 点ごとに 1830 回 → 60 回（約 30 分の 1）。原子は 60 本 → 1 本。
- 格子 $512^2$ ≈ 26 万点 × 60 回 × 規則と余裕で 10 命令ほど ≈ $1.6\times10^8$ 命令。1 命令 1 ns とみて 0.2 秒ほど。早く飛ぶ点を外せば減る。縁の型調べ（線の点ごとに 3 点）が同じくらい足される。目標は CPU だけで 1 秒以内。
- $N=100$ で 1.7 倍、$N=1000$ で 17 倍（飛ばない点だけ）。
- GPU: 画素ごとに $N$ 回 × 3 種（値・勾配・区間）。脱出時間の図の数倍。

### 1.7 テストの例 12 個（ℕ は 1 から。答えは手計算。番号の回数は小さい Python で確かめた）

1. $z_{n+1}=z_n^2+c,\ z_0=0$、$\forall n\in\mathbb N\ \lvert z_n\rvert\le2$: $c=-2$ は入る（$-2,2,2,\dots$ で等号）。$c=\frac14$・$c=i$ も入る。$c=1$ は $1,2,5$ で外れる。
2. 同じ集合で $c=0.26$ は $n=30$ で初めて破れる: $N=20$ なら塗る、$N=60$ なら塗らない。$c=0.251$ は $n=97$: $N=60$ なら塗る、$N=100$ なら塗らない。
3. $\exists n\in\mathbb N\ \lvert z_n\rvert>2$: $c=1$ は入る（$n=3$）、$c=-2$ は入らない。1 の補集合と一致する。
4. 番号が $\{1,\dots,6\}$: $c=\frac12$ は $0.5,0.75,1.0625,1.629,3.153$ で $n=5$ に破れるので入らない。$\{1,\dots,4\}$ なら入る。今の道の図と一致し、注は無い。
5. 半径 1: $\forall n\ \lvert z_n\rvert\le1$: $c=-1$ は入る（$-1,0,-1,\dots$）。$c=0.3$ は $n=10$ で外れる。$c=-1.1$ は $n=1$ で外れる。
6. 3 次 $z^3+c$、半径 2: $c=1$ は $1,2,9$ で外れる。$c=0.3$ は入る（不動点 $\approx0.339$）。$c=i$ は $i,0,i,\dots$ で入る。
7. 実数 $a_0=x,\ a_{n+1}=a_n^2-y$、$\forall n\ \lvert a_n\rvert\le3$: $(2,2)$ は入る（ずっと 2）。$(2.1,2)$ は $2.41,\ 3.81$ で外れる。$y=0$ の上は $\lvert x\rvert\le1$。
8. 数直線 $a_0=\frac12,\ a_{n+1}=xa_n(1-a_n)$、$\forall n\ 0\le a_n\le1$: ちょうど $[0,4]$（$a_1=\frac x4$。その後は $[0,1]$ から出ない）。
9. 2 つ組（エノン）$u_{n+1}=1-1.4u_n^2+v_n,\ v_{n+1}=0.3u_n$、$(u_0,v_0)=(x,y)$、有界: $(0,0)$ は入る。$(3,0)$ は $u_1=-11.6$ から飛んで外れる。文に「近似」と出る。
10. 初項の平面 $z_0=x+iy,\ z_{n+1}=z_n^2$、$\lim z_n=0$: 開いた円板 $\lvert z\rvert<1$。$0.99$ は入る（$0.99^{1024}\approx3.4\cdot10^{-5}$）。$1$ と $i$ は入らない。Mandelbrot の形の $\lim z_n=0$ は 1 点 $c=0$。
11. $\lim\lvert z_n\rvert=\infty$: $c=0.26$ は入る、$c=\frac14$ は入らない（$z_n\to\frac12$）。$\exists M\ \forall n\ \lvert z_n\rvert\le M$ の補集合と一致する。
12. 前の 2 項 $a_0=x,\ a_1=y,\ a_{n+1}=a_n+a_{n-1}$、$\forall n\in\{1,\dots,5\}\ \lvert a_n\rvert\le1$: $a_2=x+y,\ a_3=x+2y,\ a_4=2x+3y,\ a_5=3x+5y$。$(1,-0.6)$ は $-0.6,0.4,-0.2,0.2,0$ で入る。$(1,0)$ は $a_4=2$ で外れる。

桁あふれの検査を 1 つ足す: $\forall n\ \lvert z_n\rvert\ge\frac12$ で $c=3$ は入る（$3,12,147,\dots$）。NaN を「成り立たない」とすると落ちる。

### 1.8 落とし穴

- ℕ はこのアプリでは 1 から。$z_0$ の条件は調べない（7 で $\lvert x\rvert\le3$ を足さない）。
- 余裕を 2 乗してよいのは、両辺が 0 以上と分かるときだけ（$\lvert z_n\rvert\le x$ で $x<0$ は空）。
- 複素数の規則の `conj`・`abs`・`Re` は `parts` で扱えるが、逃げる半径の多項式の判定からは外す。
- スライダーが規則・初項・半径に入る。`used_params` を集めないと、動かしても計算し直さない。GPU の uniform にも。
- 節を命令の共有のキーに入れるとき、番地だけでなく引数も（`OpKey::Sweep` と同じ）。
- `Op` の `match` は網羅なので、漏れは組み立てで分かる。`_ =>` のある腕だけ手で探す。
- 式の恒等性を数で見る所（`condition.rs` `vanishes`・`claim.rs` `identity`）が節を通ると、遠くで全部 1 になり「同じ式」に見えうる。節を含む式は恒等式と判定しない。
- 1 点だけ・線だけの集合（$\lim z_n=0$ の $c=0$、$N\to\infty$ のフィボナッチの直線）は、塗りでは見えない。1.3 の等式の道が要る。

---

## 2. 値がちょうど 0 の積分

### 2.1 今の流れ

- **量化のある文**: `judge.rs` `decide` → `judge/build.rs` 1055 `expand` → `judge/integral.rs` 19 `closed`（原始関数で開く。TI15）→ `expand_exactly`（`expand.rs` 2372）。残った積分は `mark_numeric` が立つので `No::Unknown`。
  - `integral.rs` `primitive` が受けるのは、多項式・中が 1 次の sin/cos/exp/sinh/cosh・その定数倍と和。`slope` は整数の数だけなので、$\sin mx$ の $m$ が文字だと開けない。積 $\sin mx\cos nx$ も開けない。
- **量化の無い行**: `claim.rs` 318 → `exact_order`（522）→ だめなら `holds`（許す差 $10^{-9}$）。0 章の誤りはここ。
- **値の計算**: `expand.rs` 5818 `integral` → `closed_integral_value`（6661）→ `quad.rs` `integrate_split`。`quad.rs` 230 行は「誤差 > 10³ × 目標 × |合計|」で `rough` を立てる。合計が 0 なら、丸めだけの誤差でも必ず立つ。$a_n=\frac1\pi\int_{-\pi}^{\pi}t\cos nt\,dt$ の和が遅く「目標に届いていません」と出るのはこのため。
- **厳密値**: `exact/convert.rs` 863 `integral_handler` → `exact/definite.rs` 662 `definite`。奇関数の判定 `is_odd`（656）は既にある。

試した結果:

| 行 | 結果 |
|---|---|
| $\int_{-1}^1x^3e^{x^2}dx=0$・$\int_{-1}^1\frac{\sin x}{1+x^2}dx=0$・$\int_0^\pi\frac{\cos x}{2+\sin x}dx=0$ | 真（正しい。ただし、0 に近い値でも真と言う道を通りうる） |
| $m=2,\ n=3$ の $\int_{-\pi}^{\pi}\sin mx\cos nx\,dx=0$ | 真 |
| $\forall n\in\mathbb N\ \int_{-\pi}^{\pi}\sin nx\cos3x\,dx=0$、$\forall m,n$ の形 | 20 秒で終わらない |
| $\forall m\in\mathbb N\ \int_{-\pi}^{\pi}\sin mx\,dx=0$、$[0,2\pi]$ でも | 決められません |
| $\forall n\ \int_{-\pi}^{\pi}x^2\sin nx\,dx=0$ | 決められません（8 秒） |
| $\forall a\ \int_{-a}^{a}\sin(x^3)dx=0$、$\int_{-a}^{a}x^3e^{x^2}dx=0$ | 決められません |
| $\forall a\ \int_{-a}^ax^3dx=0$ | 真 |
| $\forall m\in\mathbb Z\ \sin m\pi=0$ | 「調べた 241 個の値では成り立つ」止まり |
| $\sum_{n=1}^5a_n\cos nx$（$a_n$ は上の 0 の積分） | 描けるが 1.3 秒、「目標に届いていません」 |
| $\int_{-1}^1\frac{dx}x=0$、$\int_{-2}^{2}\tan x\,dx=0$ | 発散と出る（正しい。壊さないこと） |

### 2.2 正確に 0 と言える条件

新しい `core/src/exact_zero.rs`（式 `Expr` の上の計算。数の近似は使わない）。

**(Z1) 対称性**。次の 2 つがそろえば $\int_a^bf\,dt=0$。

1. $c=\frac{a+b}2$ として $t=c+s$ と置いた式が、$s$ の奇関数。端は文字でもよい（$[-a,a]$）。
2. $f$ が積分の範囲で連続（下の「連続の確かめ」）。

奇偶は式の形で決める（`parity(e, s)`）: $s$ は奇、$s$ を含まない式は偶、和は両方同じときだけ、積と商は掛け合わせ、整数乗は偶奇で、偶関数の中身はどの関数でも偶、奇の中身は sin・tan・sinh・tanh・arctan・arcsin・sign・奇数乗根が奇、cos・cosh・|·| が偶。それ以外は「分からない」。

和は項ごとに見て、奇の項だけを落とす。$\int_{-1}^1(x^3+10^{-12})dx$ は $\int_{-1}^110^{-12}dx=2\cdot10^{-12}$ になり、0 にはならない。項を落とすのは、すべての項がそれぞれ連続なときだけ。

中心が 0 でないとき、$\sin(k(c+s)+\varphi)$ は $kc+\varphi$ が $\frac\pi2$ の整数倍なら $\pm\sin ks$・$\pm\cos ks$ に直してから見る（$[0,2\pi]$ の $\sin x$、$[0,\pi]$ の $\cos x$）。$\pi$ の倍数は有理数で持ち、f64 で比べない。

**(Z2) 三角関数の積の積和**。$f=\sum_jp_j\prod_i\{\sin,\cos\}(k_it+\varphi_i)$（$p_j$ は $t$ を含まない）を積和で 1 次の和に直す。各項の周波数 $k$ について

$$\int_a^b\cos(kt+\varphi)\,dt=\begin{cases}(b-a)\cos\varphi&k=0\\[2pt]\dfrac{\sin(kb+\varphi)-\sin(ka+\varphi)}k&k\ne0\end{cases}$$

$k$ が整数で $b-a\in2\pi\mathbb Z$ なら、$k\ne0$ の側はちょうど 0。$k=m-n$ のように 0 になりうる文字の式は場合分け（`Func::Piece`。条件は $k\ge0$ と $-k\ge0$、残りが $k\ne0$）で返す。`judge/build.rs` 1310 `pieces` が読める形。

「$k$ が整数」は、量化の範囲から分かるときだけ（`Builder::scope` の `Kind::Int`。係数も整数）。$m\in\mathbb R$ なら使わず、$k\ne0$ の側は分数の式のまま残す。

**(Z3) 整数倍の角**。整数 $k$ について $\sin k\pi=0$、$\cos k\pi=(-1)^k$、$\sin2k\pi=0$、$\cos2k\pi=1$。原始関数の端の値に要る（$\int_{-\pi}^{\pi}t\sin nt\,dt=-\frac{2\pi(-1)^n}n$）。$(-1)^n$ は `modulus`（1016 行）が偶奇に分ける。積分の無い文 $\forall m\in\mathbb Z\ \sin m\pi=0$ も決まるようになる。

**(Z4) 原始関数**。`exact/definite.rs` の答え（`Term`）が構造で 0（`Term::is_zero`）か、`exact/zero_test.rs` `is_zero` が `Verdict::Zero` のとき。`ball::is_zero` の「256 ビットと 1024 ビットの両方で 0 を含む」（823 行）は**証明ではない**ので、「真」と言い切る根拠にしない。

**連続の確かめ**（これが無いと $\int_{-1}^1\frac{dx}x=0$ と言ってしまう）

- 式の形で全部の実数で連続: 多項式・sin・cos・exp・sinh・cosh・tanh・arctan・|·|・奇数乗根と、その和・積・合成。商は、分母が「正の定数 ＋ 偶数乗や |·| や exp の和」か、$\alpha+\beta\sin u$（$\lvert\alpha\rvert>\lvert\beta\rvert$、数）のとき。
- 端が数でほかの文字が無ければ、区間演算 `eval_interval_dec` の飾りが $[a,b]$ の全部で `Dac` 以上（分けて調べてよい）。
- どちらでもなければ使わない（今の道へ）。$\operatorname{sign}(x)\lvert x\rvert^{-1/2}$ のような広義積分は、今の道に任せる。
- 端に ∞ があるときも使わない（$\int_{-\infty}^{\infty}x\,dx$ は発散）。

### 2.3 組み込み方

- **(A) `Expander::integral`**（5818 行）: `mark_numeric()` の**前**で、中身を展開して (Z1) と、数だけの (Z2) を試す。0 なら `Expr::Num(0.0)` を返す。数値の印が立たないので、`expand_exactly` を通る文の判定・値・グラフ・部分和の全部に効く。奇の項が落ちただけなら、残った積分を続ける。
- **(B) `judge/integral.rs` `closed`**: 引数に整数の文字の並びを足し（呼び出しは `build.rs` 1062 の 1 か所）、(Z1) → (Z2) → 今の `primitive` の順。(Z3) は端の値を作るときと、`build.rs` の Sin・Cos（1494・1498 行）の両方で。$\forall m,n$ が終わらないのは、数を入れて調べる `Search::look` が毎回数値積分するためとみられる。(A)(B) で初めの `attempt` で決まれば通らない。決まらない式のために、`look` の中の積分にも回数の上限を。
- **(C) `claim.rs`**: `Link` に展開する前の両辺を足し、`exact_order` は初めにそれを `Converter` に渡す（0 章の誤りの直し）。だめなら今の展開した式。展開した式が数値の積分・極限・無限和を使い（`numeric_used`）、差が許しの中で、厳密に決まらないときは、「成り立つ（真）」と言わず「数値では差が $10^{-9}$ より小さい（等しいかは確かめていません）」とする。`<`・`>` も同じで、差が許しの中なら偽と言い切らない。
- **(D) `quad.rs`**: `rough` の判定の相手を |合計| だけでなく $\int\lvert f\rvert$ にも（`err > 1e3·rel·max(|total|, 10^{-3}∫|f|)` の形。係数は試して決める）。値は近似のまま。0 とは言わないが、「目標に届いていません」の誤った注と、上限まで分ける遅さが消える。

順番: (C) → (A) → (D) → (B)。(C) は今の答えの誤りなので先に。

変えるファイル: 新 `core/src/exact_zero.rs`、`core/src/expand.rs`、`core/src/judge/integral.rs`、`core/src/judge/build.rs`、`core/src/claim.rs`、`core/src/quad.rs`、`core/src/lib.rs`（mod の行）。`exact/definite.rs` の `is_odd` は (Z1) に替えられるが、後でよい。

### 2.4 計算の量（見積もり）

- (Z1) は式を 1 回たどるだけ。積分 1 つに数十 µs。0 になれば数値積分（1〜20 ms、座標入りは 100 ms 以上）が無くなる。
- (Z2) は積の数 $p$ で $2^{p-1}$ 項。積は 6 個、項は 64 個までで止める。
- (C) は `RECHECK_WORK` の仕事の上限の中。ただし、これまで降りていた行も厳密の道を通るので、少し増える。

### 2.5 テストの例 12 個（答えは手計算）

1. $\forall m,n\in\mathbb N\ \int_{-\pi}^{\pi}\sin mx\cos nx\,dx=0$: 真（奇関数）。
2. $\forall m,n\in\mathbb N\ \int_{-\pi}^{\pi}\cos mx\cos nx\,dx=0$: 偽。反例 $m=n=1$（値 $\pi$）。
3. $\forall m,n\in\mathbb N\ (m\ne n\Rightarrow\int_{-\pi}^{\pi}\cos mx\cos nx\,dx=0)$: 真。$\frac12\int(\cos(m-n)x+\cos(m+n)x)$ で両方 0。sin と sin も真。
4. $\forall n\in\mathbb N\ \int_{-\pi}^{\pi}\sin^2nx\,dx=\pi$: 真。$\frac12(1-\cos2nx)$。
5. $\forall m\in\mathbb N\ \int_0^{2\pi}\sin mx\,dx=0$: 真。$\forall m\in\mathbb R$ なら偽: $m=\frac12$ で $[-2\cos\frac x2]_0^{2\pi}=4$。
6. $\forall a\in\mathbb R\ \int_{-a}^{a}\sin(x^3)\,dx=0$: 真。$\forall a\ \int_{-a}^{a}x^2dx=0$: 偽（$a=1$ で $\frac23$）。
7. $\int_{-1}^1(x^3+10^{-12})dx=0$: 偽。$>0$: 真。$=2\cdot10^{-12}$: 真。
8. $\int_{-1}^1(\sin(x^3)+10^{-13})dx=0$: 偽。$>0$: 真（値 $2\cdot10^{-13}$）。
9. $\int_{-1}^1\frac{dx}x=0$、$\int_{-2}^{2}\tan x\,dx=0$: どちらも真と言わない。今の「発散します」のまま。
10. $\int_0^\pi\frac{\cos x}{2+\sin x}dx=0$: 真（中心 $\frac\pi2$ で $-\frac{\sin s}{2+\cos s}$。原始関数 $\ln(2+\sin x)$ の両端は $\ln2$）。
11. $a_n=\frac1\pi\int_{-\pi}^{\pi}t\cos nt\,dt$: $a_3$ はちょうど 0、$S_5=\sum a_n\cos nx$ は 0 の直線で、注は無い。$b_n=\frac1\pi\int_{-\pi}^{\pi}t\sin nt\,dt=\frac{2(-1)^{n+1}}n$、$b_1=2$、$b_2=-1$。
12. $\int_{-1}^{1}(x^3+x^2)\,dx=\frac23$: 真（奇の項だけ落ちる）。$\int_{-1}^{2}x^3dx=0$: 偽（$\frac{15}4$。対称でない区間）。

### 2.6 落とし穴

- $m\in\mathbb Z$ では $\int_{-\pi}^{\pi}\cos mx\,dx$ が $m=0$ で $2\pi$。$k=0$ の場合を落とさない。$m,n\in\mathbb Z$ の $m\ne n$ でも、$m=-n$ なら $\cos mx\cos nx$ の積分は $\pi$（3 は ℕ だから真）。
- 端の $\pi$ を f64 にしてから $a+b=0$ を見ると、$[-3.141592653589793,\pi]$ も対称に見える。式のまま比べる。
- 積分の変数と同じ名前の文字が端にあるとき（$\int_{-x}^{x}x^3dx$）、端の $x$ は外の文字。$t=c+s$ の置き換えは中身だけに。
- 奇数乗根と $x^{1/3}$ の読み方（負で実数か）は `surd` だけを奇にする。一般の $x^{p}$（$p$ が整数でない）は「分からない」。
- `floor`・`mod`・場合分け・乱数は「分からない」。`sign` は $s=0$ で飛ぶので、連続の確かめを通らない（$\int_{-1}^1\operatorname{sign}x\,dx=0$ は今の道に任せる）。
- スライダーのある式は、値が変わっても形で決まるときだけ 0。数値で奇関数に見えるだけでは使わない。
- 複素数の値の中身・複素数の端・デルタ関数・主値（PV）は対象外。
- (C) で文が変わる行（数値の無限和・極限の等式など）は、今のテストが「成り立つ（真）」を見ている所がある。変えた文に合わせて直す前に、厳密の道で決まるかを 1 つずつ見る。

---

## 3. 確かめていないこと

- 1.1 の「縁が粗い・開でも閉でもない」の理由は推測。OZ1 の後に画面で見る。
- 1.6・2.4 の時間は見積もり。
- GLSL の区間の版を `for` で回したときの、Windows（Direct3D）の組み立ての時間。
- `Op::Orbit` を 3D 表示（$x,y,z$ の規則）で使ったときの速さ。

push するのは claude/oz1 だけ。記録は 文書 33 の記録の節に「漸化式の ∀n と、ちょうど 0 の積分」の見出しで書く。README の該当する節・サンプル・キーボードの入れ口も足す。core の全体のテスト・`npm run check`・`npm test` を最後に流し、結果を見るまで返事を終えず、最後に、作ったもの・テストの数・残したものと理由・流していないものを短く報告してください。
