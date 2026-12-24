# 計画: フラクタル・深い拡大・双曲幾何

> この文書の群・欄の名前は、2026-12-25 の分け直しの前のもの。今の欄は [文書 38](plan-sample-regroup.md) の「5. 旧い欄と新しい欄の対応」で引く

文書 3（`docs/plan-roadmap.md`）。式から描くフラクタル（脱出時間・ニュートン法）、フラクタルを作りやすくする道具（L システム・IFS・用意した例・3D・次元）、
深い拡大（摂動法と、ふつうのグラフの相対座標 N9）、双曲幾何（ポアンカレ円板・メビウス変換・敷き詰め・アポロニウスのガスケット）を、
1 ステップずつ（1 ステップ = 1 PR）の指示書にする。ステップの名前は、式から描くフラクタルが **F0〜F3**、作りやすくする道具が **I0〜I4**、
深い拡大が **K0〜K4**、双曲幾何が **Y0〜Y3**。
各ステップの「担当」は `docs/agent-tiers.md` の段階。各ステップの「実装の土台」は、関数の形・データの形・処理の流れの下書き。
**土台は出発点で、命令ではない**。コードを読んで合わない所があれば直してよく、そのときは 0 章の表に「計画との違い」を書く。

**この文書の芯**: フラクタルは「点ごとに同じ計算を何百回もくり返す」ので、今の式の道（式を展開して 1 つの長い式にする・メッシュを作る）には乗らない。

- くり返しは**くり返しのまま** GPU の画素ごとの計算にする（12 章の G 系と同じ「Rust の基準の実装 → GLSL に移して画素ごとに突き合わせる」の決まり）
- 点・線で描くもの（L システム・IFS・アポロニウス・測地線）は、今の点と線の道（`Plot::Points`）に乗せる
- 深い拡大は、f64 では足りない所（幅 $10^{-13}$ より細かい所）だけ、高い精度の 1 本の軌道と、そこからの差（摂動）で描く

## 0. 進み具合（実装の記録）

| ステップ | 状態 | メモ（計画との違い） |
|---|---|---|
| F0 | 済み（2026-12-10。ブランチ feat-f0） | `core/src/fractal.rs`（`EscapeRule`・`escape_rule`・`escape_rule_of_line`・`escape_values`・`escape_raster`・`escape_at`・`degree`）、`expand.rs` の `escape_parts`（規則の取り出し。$z_n$ を `#u + i #v` に置き換えた式を 1 つだけ作り、項は展開しない）・座標を使う初項（`Defs` の `starts`）・記号の項の深さ（`MAX_SYMBOLIC_TERM_DEPTH = 500`）、`equation.rs` の `@escape` と初項の行、`parser.rs`・`latex.ts`、`core/tests/fractal.rs`（12 個。時間の 1 個は `timing` の印）。マンデルブロ集合（$N = 1000$・$R = 2$）は $c = -1$・$-0.1 + 0.1i$・$0.25$ が脱出しない、$c = 0.26$ は $n = 30$、$c = 1$ は $n = 3$。$256 \times 256$ 画素の面積は 15,816 画素で $1.50833$（C で数えた値と同じ）。次数は $z^2 + c$ で 2・$z^3 + c$ で 3・$z^2 + 0.5z^5 + c$ で 5・$e^z + c$ で 0。$800 \times 600$ 画素・$N = 256$ で 504 ms（release・ネイティブ。上限 2 秒）。$z_{1000}$ は「添字が大きすぎます（500 まで。くり返しの図は escape を使ってください）」。計画との違い: (1) 次数は 1 点の比 $\dfrac{\ln\lvert f(Z)\rvert}{\ln\lvert Z\rvert}$ ではなく、同じ偏角の 2 つの半径 $10^6$・$10^7$ の傾き（1 点の比は係数の分だけずれ、$0.5z^5$ で $4.95$ になって $10^{-2}$ の幅に入らないため）。`degree(step)` は、スライダーを命令列に畳んであるので `params` を取らない。(2) 回数は $z_N$ まで調べる（$0 \le n \le N$。$N$ 回くり返した値まで見る）。F2 の材質も同じにする（2.4 の GLSL の下書きは $z_{N-1}$ まで）。(3) 画像の型は `EscapeRaster`（文書 4 の `crate::raster::Raster` と紛れるため）。画素 $(i, j)$ は `nu[j * w + i]`、$j = 0$ が下端の行。(4) `escape_rule(start, steps, params)` は、入れた定義（`expand::install`）を使う（ほかの数列の関数と同じ）。行からは `escape_rule_of_line`。(5) 座標を使う初項（D2）は、escape だけでなく項の展開（$\lvert z_5\rvert = 2$ の陰関数）でも使う（ジュリア集合の縁をメッシュでも描ける）。orbit は 1 点から始めるので「軌道の初項 z_0 は座標を使っています（…点ごとの図は escape で描けます）」の誤りにした。初項にするのは右辺が座標を使う行だけ（数の初項は今までどおりスライダー）。座標 $z$ と同じ名前の数列では、`z0`（添字の `_` 無し）は $z \cdot 0$ と読まれるので、初項は `z_0` と書く（画面の `z_0` はこの形で来る）。(6) $z_{1000}$ は、計画を書いた後に項の展開が積み上げの形（`resolve_term`）になって、ネイティブのテストでは落ちなくなっていた（3.4 秒かかって描けた）。WASM のスタックでは深い式の木が危ないので、計画どおり誤りにした。深さは「記号のまま残る項（座標を含む項）の連なり」で数える（数になる項は今までどおり 10,000 項まで。`notation.rs` の $a_{1500}$ はそのまま通る）。(7) F0 では `@escape` の行は図を描かず、説明「脱出時間（z の漸化式・N 回まで・次数 2）（図の表示はまだできません）」だけを出す（画素ごとの材質は F2） |
| I0 | 済み（2026-12-10。ブランチ feat-i0） | `core/src/lsystem.rs`（`LSystem`・`LSystem::new`・`counts`・`expand`・`turtle`・`segment_count`・`lsystem_of_line`・`lsystem_line`）、`parser.rs` の文字列（字句 `Tok::Str`・節 `Expr::Text`・`@lsystem` の名前）、`equation.rs`（`compile_with` の頭で `@lsystem` を受ける）、`expand.rs`（`TEXT_HERE`「文字列はここでは使えません（文字列は lsystem の引数でだけ使えます）」・`Defs::parse` で `@lsystem` の行を外す）、`latex.ts`（`lsystemStrings`）・`autoNames.ts`（`lsystem` の自動変換）、`core/tests/fractal.rs`（I0 で 9 個）、`latex.test.ts`、README。コッホ曲線 $n = 4$ で線分 256 本・両端の距離 81（誤差 $10^{-9}$）、ドラゴン曲線 $n = 10$ で線分 1,024 本・重なり無し、ヒルベルト曲線 $n = 5$ で $32 \times 32$ の格子の点を 1 回ずつ、コッホ曲線 $n = 15$ は数えるだけで誤り（1 秒以内。$n = 9$ の 262,144 本までは描ける）、$\sin 30^{\circ} = 0.5$（誤差 $10^{-15}$）。計画との違い: (1) 度（`60^{\circ}`・`60^\circ`・`60°`）は文書 11 の BD3 で `^(°)` として入っていた（底が数なら $\cdot\pi/180$）ので、テストだけ足した。(2) `\text{…}` を `"…"` にするのは `\operatorname{lsystem}` より後だけ（`latex.ts` の `lsystemStrings`。字句に分けた直後）。ほかの所の `\text{…}` は名前の書体（`\text{Re}`）・言葉（`\text{かつ}`・`\text{otherwise}`）・微分の `\text{d}` に使われていて、全部を文字列にすると壊れるため。エンジンは `"…"` をどこでも字句にし、`@lsystem` の外では展開の段で「文字列はここでは使えません」。文字列の中の MathLive の命令（`\textendash` → `--`・`\textbar` → `\|`・`\lbrack` → `[` など）は文字に戻し、ほかの命令は「L システムの文字列に使えない文字があります（…）」。(3) 規則の文字列に `=`・`,`・`[`・`\|` が入るので、`@lsystem` の行は `compile_with` の頭（極限・論理式・定義の道より前）で受け、定義の一覧（画面は描く行も入れて渡す）からも外す。(4) 向きは「角度の何回分」と「半周の何回分」の整数で持ち、回るたびの丸めの誤差をためない。(5) 長さと線分の数は、文字ごとの数を 1 段ずつ数えて（文字列を作らずに）先に調べる。説明は「L システム（4 回・線分 256 本）」 |
| Y2 | 済み（2026-12-01） | `core/src/apollonius.rs`（`start`・`gasket`・`outline`・`gap`）、`equation.rs` の `apollonius_line`（`@apollonius`）、`parser.rs`・`latex.ts`、`core/tests/hyperbolic.rs`。新しい円は、平方根の式ではなく 2 つの根の和（Vieta）$k' = 2(k_a + k_b + k_c) - k_d$、$k'z' = 2(k_a z_a + k_b z_b + k_c z_c) - k_d z_d$ で作る（曲率が整数のまま・± を選ばなくてよい）。$(-1, 2, 2, 3)$ で深さ 1 の曲率 $\{3, 6, 6, 15\}$、深さ 6 まで整数、円の数 $2 + 2 \cdot 3^n$、接している組の数が $6 + 3 \times$（新しい円の数）を確かめた。計画との違い: (1) 初めの 4 つ目の円の中心は、複素数のデカルトの定理の平方根ではなく、外の円と 2 つ目に接する位置（2 円の交点の計算）から選ぶ（$(-2, 3, 6)$ のように判別式が 0 の例で、平方根の桁落ちが $10^{-8}$ になったため）。(2) 小さい円を止める目安は、行の段では表示範囲が分からないので、表示範囲の幅ではなく**外の円の半径の $10^{-4}$**。(3) I4 の次元の確かめ（$1.3057 \pm 0.05$）は I4 で足す |
| F1 | 済み（2026-12-10、ブランチ `feat-f1`、d62273d） | `core/src/eval/glsl_complex.rs`（`Program::to_glsl_complex(&GlslOptions) -> Result<GlslComplex, String>`・`glsl_complex_bundle`。1 命令 1 行の `vec2 F(float p[N])`、入力は `vec2(p[k], 0.0)`、パラメータは実数の道と同じ uniform の `uParam`）、`core/tests/glsl_complex.rs`（文字列の形・表に無い関数の誤り・主値の切れ目の Rust 側の値・実数の GLSL のスナップショット）、`core/examples/glsl_complex_fixture.rs` と `tools/gpu-g3/complex.cjs`（`npm run test:gpu` に足した。誤差の表は下の 0.1）。計画との違い: (1) 関数の表を広げた: 指示書の表に、`sec`・`csc`・`cot`・逆三角関数・逆双曲線関数・`log`・`sinc`・`floor`・`ceil`・`round`・`sign`・`min`・`max`・`mod`・`surd` を足した（実数の道の `glsl_fn1` と同じ範囲 + `arg`）。表に無いのは特殊関数・場合分け・点ごとの極限で、`Err("… は GPU の描き方では使えません")`。(2) 実数にしか意味の無い関数は、指示書の「虚部が 0 の所だけ実数」ではなく、Rust の複素数の評価器の今の動き（`Func::call`）に合わせた: `floor`・`ceil`・`round` は実部・虚部をそれぞれ丸める、`min`・`max` は実部で比べる、`mod` は両方が実数なら実数の余り・それ以外は $a - b\lfloor a/b\rfloor$（成分ごとの $\lfloor\,\rfloor$）、`sign` は $z/\lvert z\rvert$。(3) 整数乗は、指数が 16 以下なら 2 乗と掛け算の入れ子、17〜1024 はループ（`gc_powi`。Rust の `pow` が `powi` にする範囲と同じ。負の指数は Rust と同じく先に逆数）。それ以外の累乗も Rust の `pow` と同じ場合分け（0 以上の実数の実数乗は実数の `pow`、0 の累乗、$e^{b \operatorname{Log} a}$、実数どうしで虚部が $10^{-9}$ 未満なら定義しない）。(4) 主値の切れ目: `ln`・`sqrt`・`arg`・累乗は、虚部が 0 なら符号によらず上側（偏角 $(-\pi, \pi]$）。Rust は関数の引数の虚部の $-0$ を $+0$ にそろえ、GPU の符号付きの 0 は当てにならないため。逆三角関数・逆双曲線関数は `num_complex` の中の式が途中で $-0$ を作り、切れ目の上の値が上側とは限らない（`asin` は $(1, \infty)$ で下側）ので、切れ目の上の点を Rust と同じ側へ $10^{-30}$ ずらしてから計算する（側は `inverse_functions_cut_side` で Rust を確かめた）。指示書の「`atan(y, x)` の $x < 0$・$y = \pm 0$ を Rust と比べるテスト」は、偏角で組み込みの `atan(y, x)` を使わず $y = 0$ を先に分けたので、`test:gpu` の切れ目のちょうど上（$+0$・$-0$）の点で比べた。(5) 32 ビットの工夫（値は Rust と同じ式）: 偏角は組み込みの `atan(y, x)` の代わりに Cephes の `atanf` の多項式（RTX 2060・D3D11 で組み込みだと `ln` の相対誤差 $1.1 \times 10^{-5}$・`z^z` で $4.5 \times 10^{-5}$、多項式で $10^{-7}$ 台）、`tan`・`tanh` は分母を $\cos 2x + \cosh 2y = 2(\cos^2 x + \sinh^2 y)$ にして極の近くの桁落ちを防ぐ（$4.2 \times 10^{-5} \to 2.5 \times 10^{-7}$）、割り算・絶対値は大きいほうの成分で割ってから（$\lvert b\rvert^2$ のあふれ）、`sqrt` は桁落ちしない代数の式、`sinh` は $\lvert x\rvert < 0.5$ で級数、`sin`・`cos` は実数の道の `gp_sc`。(6) 道具: 手元には `playwright`（ブラウザつき）が無く `playwright-core` だけで、`test:gpu` の最初の `check.cjs` が `require('playwright')` で止まっていた。`tools/gpu-g3/browser.cjs`（`playwright-core` なら手元の Chrome を画面ありで開く。`GPU_ANGLE=swiftshader` でソフトウェアの WebGL）を足し、`check.cjs` もこれを使う。これで G3 の 65 式も手元の RTX 2060 で全部合格した。G4・G5・SL4 の道具は `require('playwright')` のままなので、`test:gpu` の全体は G4 で `Cannot find module 'playwright'` で止まる（F1 の持ち場の外なので直していない）。(7) 実数の GLSL は 1 文字も変えない: `glsl.rs` の変更は下請けの表などを `pub(super)` にしただけ。`core/tests/data/glsl_real_snapshot.txt`（G3 の 65 式・誤りの文・`glsl_prelude_all`・`glsl_bundle` の 72 項目の FNV-1a）を F1 の前の出力で作り、`real_glsl_unchanged` で比べる |
| F2 | 済み（2026-12-10、ブランチ `feat-f2`、78b4496・道具の直し 8d00142） | `core/src/fractal.rs`（`escape_line`・`escape_gpu`・`escape_gpu_of_line`・`EscapeGpu`・`take_scene`・`fallback_size`・`escape_count_at`・`DEFAULT_RADIUS`）、`equation.rs` の `@escape` の行、`lib.rs` の `MeshResult` の `fractal_info`（$[0, N, R, d]$）・`fractal_glsl`・`fractal_params`・`fractal_values`・`fractal_raster_info`・`take_fractal_raster` と `fractal_style(radius)`・`escape_pick`、`core/tests/fractal.rs`（F2 の 5 個。合わせて 17 個）、`core/examples/escape_fixture.rs` と `tools/gpu-f2/check.mjs`（`npm run test:gpu` の最後に足した。結果は下の 0.2）、`web/src/lib/fractalMaterial.ts`（`FRACTAL_ESCAPE`・`FRACTAL_FRAGMENT`・`fractalMaterial`・`needsNewFractalMaterial`・`setFractalUniforms`・`setFractalLook`）、`fractalStyle.ts`（⚙ の既定値と保存）と `fractalStyle.test.ts`、`Viewer.ts`（脱出時間の層）、`ExpressionItem.svelte`（⚙ の見た目のタブに 脱出半径・色の周期・色のずれ・内側の色）、`App.svelte`（押した点の回数）、`plot.worker.ts`・`types.ts`・`persist.ts`・`evalExpr.ts`、README の「フラクタル」の段落。マンデルブロ集合（$N = 256$・$160 \times 120$ 画素）の GPU の整数の回数 $n$ は基準の実装と 99.83%（$R = 2$）・99.82%（$R = 256$）で同じ。$1920 \times 1080$ 画素・$N = 1000$ の 1 こまは GPU の時間で 4.4〜8.3 ms（1 標本）・12.5〜15.5 ms（4 標本）（2 回測った幅。上限 30 ms）。スライダーを動かしても GLSL は作り直さない（材質を作った回数を `fractalBuilds` で数える。`test:gpu` でもプログラムの数 = GLSL の種類の数）。計画との違い: (1) `Plot::Fractal` は作らない。`@escape` の行は今までどおり空の `Plot::Multi` を返し、図の中身（規則・次数・GLSL か誤り）は `set_kind`・`add_note` と同じスレッドローカルの横の道（`EscapeScene`、`take_scene`）で `plot` に渡す。`MeshResult` に `fractal` を足し、取り出しは getter（`fractal_info` など）。(2) 複素数のスライダー $c$ は、GLSL の中では `#re c + i #im c` に書き換えて実数の uniform 2 つ（名前は `c`・`c.im`）にする。実数のスライダーは 1 つ。$N$ は GLSL に入れず uniform の `uMaxIter`（$N$ を変えても作り直さない）。次数 $d$ も uniform。(3) GPU に移せない式の予備の画像は、決まった $400 \times 300$ ではなく、範囲の縦横の比に合わせた約 12 万画素（`fallback_size`）。同じ材質を `#define F_TEXTURE` で使い、範囲の外は描かない。範囲が変わると作り直す（範囲はキャッシュのキーに入っている）。(4) 押した点の値は、Worker ではなく画面のスレッドの WASM（`escape_pick`。`pick_onto` と同じ）で、押したときに 1 点だけ数える。指でなぞる間の値は出さない。(5) 重いときに 4 つに分けて描く仕組みは作らない（$1920 \times 1080$・$N = 1000$ で 1 標本 8.3 ms 以下・4 標本 15.5 ms 以下と十分速いため）。(6) 脱出半径 $R$ は GPU では uniform だけで変わるが、予備の画像と押した点の値のために計算エンジンにも `fractal_style(radius)` で渡す（Worker のキャッシュのキーにも入る）。(7) 4 標本は止まっているときだけ。視点を動かしている間と、スライダーを動かして描き直している間は 1 標本。(8) 基準と比べるときのパラメータは 32 ビットに丸めた値（GPU と同じ点の漸化式にするため）。ジュリア集合 $c = -0.8 + 0.156i$ は 98.77% で、細い樹の形の集合で 32 ビットの丸めの差が軌道で広がるため参考の扱い（合格の条件はマンデルブロ集合）。(9) ⚙ の「面の濃さ」は脱出時間の行では出さない。押した点は `pickAtScreen` の最後に $z = 0$ の平面と交わる所を見る。(10) 道具: G4・G5・SL4 の `check.mjs` も `tools/gpu-g3/browser.cjs` でブラウザを開くようにした（別のコミット 8d00142）。これで `npm run test:gpu` が最後まで通る |
| I1 | 済み（2026-12-10。ブランチ feat-i1、b20c812） | `core/src/ifs.rs`（`Ifs`・`Ifs::weights`・`Ifs::start`・`chaos_game`・`level_points`・`similarity_ratios`・`ifs_of_line`・`ifs_line`・`set_points`）、`expand.rs` の `function_arity`（`f(x, y) = …` も合成 `k = f ∘ g` も）、`equation.rs`（`@ifs`）・`parser.rs`・`latex.ts`、`lib.rs` の `ifs_style(points)`、画面の ⚙「点の数」（`types.ts`・`persist.ts`・`App.svelte`・`plot.worker.ts`（キャッシュの鍵にも）・`ExpressionItem.svelte`）、`autoNames.ts` に `escape`（F0）・`ifs`・`apollonius`（Y2）（`autoNames.test.ts` で本物の表を確かめる）、`core/tests/fractal.rs`（I1 で 10 個。時間の 1 個は `timing` の印）、`latex.test.ts`、README。シェルピンスキーの三角形の深さ 6 で 729 点が全部 $\sum_k v_{i_k}/2^k$（誤差 $10^{-12}$。重なり無し）、カオス・ゲームの 10 万点が全部三角形の中（誤差 $10^{-9}$）で真ん中の穴に入らない、同じ式で 2 回描いて点の列がビットまで同じ、シダの 10 万点で 7.6 ms（release・ネイティブ。上限 100 ms）。シダの重みは行列式 $0, 0.7241, 0.1038, 0.1088$ に比例し茎は最小 1%。カントール集合（1 次元）の深さ 5 で 32 点・3 進の 1 の桁が無い、シェルピンスキーの四面体（3 次元）の点が四面体の中、相似の判定（三角形 $r = 1/2$・回転つき $1/\sqrt2$・シダと非線形は None）、深さ 13（$3^{13}$ 点）はすぐ誤り・12（531,441 点）は描ける。計画との違い: (1) 点の数の設定は `fractal_style(radius, points)` ではなく、別の `ifs_style(points)`（F2 が同時に `fractal_style` を作るので、名前と引数がぶつからないように。F2 のマージの後も別のままにする。2026-12-10 に本体が決めた）。(2) カオス・ゲームは、1 本の鎖で 100 点を捨てて引き寄せる集合の上に入った後、続く 1,024 点から 1,024 本の鎖に分かれ、1 回ごとに同じ写像を選んだ鎖をまとめて `eval_batch_real` で計算する（1 点ずつ命令列を呼ぶと 10 万点で 100 ms に収まらないため。どの点も 1 本の鎖のカオス・ゲームの点と同じく集合の上）。(3) 始点が飛んでいくか（座標が $10^{12}$ を超える）を見て「IFS の始点が求まりません」にし、座標が $10^{12}$ を超えた点は除く（$3x + 1$ のような縮まない写像で、50 回では有限のまま $10^{23}$ になったため）。(4) 深さ $n$ は 0〜64 の整数（写像が 1 個だと $m^n$ が増えないので、回数の上限も置いた）。(5) 写像を選ぶ確率のヤコビ行列は中心差分（幅 $10^{-5}$）で、3 次元は原点と 3 つの単位の点。(6) 説明は「IFS（写像 3 個・カオス・ゲーム 100000 点）」「IFS（1 次元・写像 2 個・深さ 5・32 点）」（2 次元のときは次元を書かない）。⚙ の「点の数」はこの説明の行だけに出す。(7) 相似次元（I4）はまだ出さない（`similarity_ratios` だけ用意）。(8) 最後の引数が決まっていない名前なら「変数 'n' はここでは使えません（IFS の深さ n ならスライダーに、写像なら n(x, y) = (x/2, y/2) のように定義してください）」（画面の「＋ n のスライダーを追加」がこの文で出る。写像の打ち間違いとは区別できないので、両方を書いた）。(9) 式の行の「… 個の点」は、点だけの図（数列の点と同じく 1 点を 9 個の数で送る）として数える（`App.svelte`。直す前は 3 倍の 300,000 と出ていた）。手元のブラウザ（5187）: シェルピンスキーの三角形 10 万点 89 ms・シダ 10 万点 17 ms・⚙ で 100 万点 71 ms、深さ n のスライダー、誤りの文（深さ 13・引数の数の違い）、console の誤り 0。写像の定義の行 `f(x, y) = (x/2, y/2)` は今までどおりベクトル場の矢印も描く（I2 のサンプルでは定義の行を隠す） |
| F3 | 済み（2026-12-10。ブランチ feat-f3） | `core/src/fractal.rs`（`newton_rule_of_line`・`NewtonRule`・`newton_roots`・`newton_values`・`NewtonValues`・`newton_raster`・`newton_fallback`・`newton_at`・`newton_gpu_of_line`・`newton_line`・`set_view_rect`・`NEWTON_EPS`・`MAX_ROOTS`。GLSL の組み立ては `escape_gpu` の中身を `fractal_gpu` に分けて共有）、`equation.rs`（`@newton`）・`parser.rs`・`latex.ts`・`autoNames.ts`、`lib.rs`（`plot` の頭で表示範囲を渡す 1 行・`fractal_info` のニュートン法の形 $[1, N, \varepsilon, 0, m, \text{根}_1 \text{の Re}, \text{Im}, \ldots]$・予備の画像・`newton_pick`）、`web/src/lib/fractalMaterial.ts`（`#define F_NEWTON` の `fNewton`・`uRoots[16]`・`uRootCount`・`uEps`・`uFade`、予備の画像は 2 チャンネル）、`Viewer.ts`（層の種類）・`plot.worker.ts`・`types.ts`・`fractalStyle.ts`（⚙ の `fade`）・`evalExpr.ts`（`newtonPick`）・`App.svelte`（押した点「根 1 に 6 回で着く（ν = 5.22）」・点の数）・`ExpressionItem.svelte`（⚙ の見た目のタブに 明るさ・色のずれ・着かない点。面の濃さは出さない）、`core/tests/fractal.rs`（F3 の 9 個。合わせて 45 個）、`core/examples/newton_fixture.rs` と `tools/gpu-f3/check.mjs`（`npm run test:gpu` の最後に足した。結果は下の 0.3）、`fractalStyle.test.ts`・`latex.test.ts`・`autoNames.test.ts`、README の「フラクタル」の段落。$z^3 - 1$ の根は 3 つ（$1$・$e^{\pm 2\pi i/3}$。誤差 $10^{-10}$ 以内。表示範囲 $[-2, 2]^2$・$[-0.1, 0.1]^2$・$[0.5, 3] \times [-1, 1]$・$[0.9, 1.1] \times [-0.1, 0.1]$・$[99, 101] \times [-1, 1]$ のどれでも）、正の実軸の 2,003 点は全部 1 に着く、$240 \times 240$ 画素を $120^\circ$ 回した点の根の番号の対応 100.000 %（99 % 以上が条件）、`test:gpu` の根の番号の一致は 8 図で 99.86〜100 %。$(z - 1)^3 (z + 1)$ の重根は 1 つにまとまる、$\sin z$ の $[-100, 100] \times [-1, 1]$ は中心に近い 16 個、$e^z$ は根なし、$z^3 - 2z + 2$ の 0 の近くは着かない。手元のブラウザ（5188）: $z^3 - 1$ の図（材質を作った回数 1）、押した点、⚙ の明るさを変えても作り直さない、開き直すと明るさ 3 が残る、3D 表示の説明「ニュートン法の図は 2D 表示で描きます」、$h(z) = z^4 - a$ のスライダー $a$ を 2 → 5 にしても作り直さず根だけ変わる、誤差関数の予備の画像（2.7 秒）、console の誤り 0。計画との違い: (1) 根を探す始点は、表示範囲の $64 \times 64$ に、表示範囲によらない $[-4, 4]^2$ の $32 \times 32$ を足した（表示範囲だけだと、1 つの根の引き込みの中を拡大したとき（$z^3 - 1$ の $[0.9, 1.1]^2$）根が 1 つしか見つからず、色相の割り当て（番号 / 根の数）が変わって拡大で色が変わるため）。(2) 根の条件は $\lvert f\rvert < 10^{-10}$ に、最後の 1 回の変化が $\varepsilon \max(1, \lvert z\rvert)$ 未満を足した（$e^z$ では実軸を左へ 1 ずつ進み続ける点が $\lvert f\rvert < 10^{-10}$ を満たして根に数えられたため）。まとめる距離は $10^{-6} \max(1, \lvert z\rvert)$（大きな根でも同じ桁で）。収束しきった点は外し、値が有限でなくなった点は元の値のまま。実部・虚部の $10^{-12} \max(1, \lvert z\rvert)$ 未満は 0 にそろえる（実軸の根の偏角が $\pm\pi$ で揺れて色が入れ替わらないように）。(3) 16 個を超えたときの「近い順」は、表示範囲の中心に近い順。(4) 表示範囲は `equation.rs` からは見えないので、`lib.rs` の `plot` が `fractal::set_view_rect` で渡す（F2 と同じく `Plot::Fractal` は作らず、`EscapeScene` に `roots` を足して `take_scene` の横の道）。根の点は `Plot::Points` で返す。(5) 規則は脱出時間と同じ形（初項 $z_0 = x + iy$・規則 $z - f/f'$）にし、GLSL の `fStart`・`fStep` も F2 と同じ組み立て（2.5 の「`fStep` だけ」ではなく `fStart` も作る。材質の芯は同じ）。回数の数え方も F0 と同じ $0 \le k \le N$（$z_0$ から調べる。始点がちょうど根なら $k = 0$）。(6) 明るさは、$k$ をなめらかにした $\nu = k - \log_2 \dfrac{\ln\lvert z_k - r\rvert}{\ln\varepsilon}$（$[\max(k - 1, 0), k]$ に収める。2 次の収束で $\varepsilon$ をまたぐ所で続く）で $0.25 + 0.75 \cdot 2^{-\nu/\text{fade}}$。⚙ に「明るさ」（fade。何回で半分ほどか、既定 8）を足した（脱出時間の「色の周期」の既定 32 では暗くならず、同じ `period` を既定を変えて使い回すと保存の既定の判定が壊れるため、別の項目 `fade` にした）。ニュートン法の行の ⚙ は 明るさ・色のずれ（根の色相を回す）・着かない点の色で、脱出半径・色の周期・面の濃さは出さない。(7) $f$ に使えないもの: $z$ で微分できない関数（`conj`・`abs`・`Re`・`Im`・`arg`・`floor` など。誤り「ニュートン法の f に conj は使えません（z で微分できる関数（多項式・exp・sin など）で書いてください）」）、座標 $x, y$、定数の関数。$f'$ は `diff.rs` の `diff`（利用者の微分の印 `diff_n_marked` は使わない）。(8) 押した点の値は、先に探した根の一覧を使わず、その点の列をさらに 100 回まで進めて行き着いた根で数える（画面のスレッドは表示範囲を知らないため。根の一覧に入る値と同じ）。(9) GPU に移せない $f$ の予備の画像は、F2 の決まった約 12 万画素ではなく、縦横 1/4 で時間を測り、約 1 秒に収まる画素の数にする（`newton_fallback`。着かない画素は毎回 $N$ 回まで回るので、誤差関数の $f$ では 12 万画素で 12.6 秒かかった。直した後は 2.7 秒で、残りは根を探す CPU の計算）。画素ごとに [根の番号, ν] の 2 つで、材質は RG のテクスチャで読む。(10) 2D 表示の定義の行 `f(z)=z^3-1` は今までどおり $y = f(x)$ の曲線も描く（I1 の写像の定義の行と同じ。I2 のサンプルでは定義の行を隠す）。(11) 1 コマの時間は条件に無いので参考: $1920 \times 1080$・$N = 50$ の $z^3 - 1$ で GPU の時間 2.1〜4.7 ms（1 標本）・7.4〜8.8 ms（4 標本）（3 回測った幅） |
| I4 | 済み（2026-12-10。ブランチ feat-i4、98ae461） | `core/src/boxdim.rs`（`BoxDim`・`box_dimension_points`・`box_dimension_segments`・`box_dimension_mesh_curve`・`moran`・`escape_boundary`・`escape_size`・`escape_dimension`）、`lib.rs` のビット 11（`FLAG_DIMENSION = 2048`。`types.ts` の `PLOT_DIMENSION`。ビット 2048 は今も空いていた）・`MeshResult` の `dimension()`（$[D, 段の数, R^2, \varepsilon_{\min}, \varepsilon_{\max}, 相似次元, 境目の画素数]$）・`dimension_note`・`dimension_available`・`measure_dimension`、`ifs.rs` の `take_last`（最後の行の写像の並び）と `similarity_ratios` の縮小率を単位の差 $f(e_b) - f(0)$ で（中心差分のままだと $2 \times 10^{-12}$ ずれ、相似次元を $10^{-12}$ で確かめられなかった）、画面の ⚙「次元を測る（ボックス計数）」（`ExpressionItem.svelte`・`App.svelte`・`plot.worker.ts`（キャッシュの鍵にも）・`persist.ts`）と式の下の行（`dimensionText.ts`・`dimensionText.test.ts`）、`core/tests/fractal.rs`（I4 で 10 個）、`boxdim.rs` の中のテスト 5 個、README。測った値（正しい次元との差）: コッホ曲線 $n = 7$ が 1.2833（$+0.021$）、シェルピンスキーの三角形（カオス・ゲーム 100 万点）1.5756（$-0.009$）、カーペット（深さ 5）1.9223（$+0.030$）、カントール集合（深さ 12）0.6276（$-0.003$）、円（ジュリア集合 $c = 0$ の境目）1.0093（$+0.009$）、アポロニウスのガスケット（深さ 8）1.3336（$+0.028$。Y2 の行の確かめ）、ヒルベルト曲線 $n = 7$ が 2.0000。相似次元はシェルピンスキーで $\log 3/\log 2$ と $10^{-12}$ 以内、シダは出さない。ビット 2048 が無ければ点の並びがビットまで同じで、`dimension()` は空。計画との違い: (1) 箱の格子を斜めに $0$・$L/3$・$2L/3$ ずらした 3 通りの平均にし（$2^k/3$ の小数部が $1/3$・$2/3$ なので、どの段でも 3 通りになる）、はみ出した分は反対の端に回して数える（周期的な格子）。1 通りの格子では、コッホ曲線が 1.299（$+0.037$）・ガスケットが 1.358（$+0.053$）で外れた。はみ出した分を新しい箱にすると、ヒルベルト曲線が 1.82・カーペットが 1.78 になった（$(2^k+1)^2$ 個）。(2) 当てはめは $k = 2$ から全部ではなく、数えた段のうち細かい方の最大 6 段（粗い段は図形の外形で決まり、ガスケット・円で傾きを上げる）。(3) 点の段の上限は箱の数が点の数の $1/4$ ではなく $1/8$（カオス・ゲームの乱数の点は、$1/4$ では一番細かい段で箱の 1 割ほどに点が入らず、三角形が 1.554 になった）。線分は $1/4$ のまま。(4) 点の箱の番号は HashSet ではなく、一番細かい段（$2^{21}$ 等分）の Z 順の番号をずらし方ごとに 1 回並べ替え、上の桁で全部の段を数える（100 万点で速い）。線分は段ごとに格子をたどる（DDA）。(5) 脱出時間の境目は、隣と違う画素の両側ではなく、脱出しない側の 1 画素だけ（両側だと 2 画素の太さを数えて円が 1.09）で、箱は 8 画素以上。画像は表示範囲を覆う正方形ではなく、先に $256 \times 256$ の粗い画像で境目のある所を探し、それを両側に 1/8 広げた正方形（表示範囲の中）を $1024 \times 1024$ に（画面の既定の 2D 表示ではマンデルブロ集合が小さく、表示範囲の正方形では 0.615 と出た）。回数の上限 $N > 256$ では画素を $1024\sqrt{256/N}$（256 まで）に減らす（$N = 1000$ で 512。手元の WASM で $N = 100$ の 1024 画素が約 2 秒）。(6) 2D の曲線（メッシュ）は、線分の数の $1/4$ では円で段が 2 つしか残らないので、表示範囲の $1/512$ の箱まで数え、枠は外接正方形を両側に 1/8 広げたもの（接する所が周期の継ぎ目で重なると 1.10 になった）。小さすぎる曲線は「拡大してください」。数列の点 $(n, a_n)$ は測らない。(7) `moran` は `Option<f64>`（縮まない写像があれば None）。手元のブラウザ（5187）: コッホ曲線 1.283・シェルピンスキーの三角形 1.581（10 万点）と相似次元 1.585・シダ 1.728（相似次元なし）・マンデルブロ集合の境目 1.257（$N = 100$）・ジュリア集合 $c = 0$ 0.982・ガスケット 1.334・小さすぎるコッホ曲線と円は「細かさが足りません」。⚙ の入り切りで、戻るボタン・式・タブ・チェック・図の位置が同じ。保存して開き直しても同じ文。console の誤り 0 **2026-12-11 に利用者が決めた**: ⚙ の「次元を測る」は、点・線・脱出時間の図に加え、2D の曲線（陽関数・陰関数）の全部に出す（今のまま） |
| Y0 | 済み（2026-12-10。ブランチ feat-y0） | `core/src/hyperbolic.rs`（`Model`・`set_model`・`model`・`Geodesic`・`geodesic`・`dist`・`angle`・`to_origin`・`from_origin`・`automorphism`・`to_upper_half`・`from_upper_half`・`nearest_to_origin`・`segment_points`・`line_points`・`circle`・`circle_upper`・`polygon_info`・`PolygonInfo`・`hyperbolic_line`・`expand_value`・`complex_point`・`STEP`・`LINE_REACH`）、`equation.rs`（`@hline`・`@hseg`・`@hpolygon`・`@hcircle` の振り分けと、定数の式の `real_by_construction`）、`expand.rs`（`@hdist`・`@hangle` を式に書き換える・描く 4 つを式の中で使うと誤り）、`parser.rs`・`latex.ts`（`HYPERBOLIC_FUNCTIONS`）・`autoNames.ts`、`lib.rs` の `hyperbolic_style(model)`（`plot` の頭で `set_model`）、画面の ⚙「双曲平面の模型」（`ExpressionItem.svelte`・`App.svelte`・`plot.worker.ts`（キャッシュの鍵にも）・`types.ts`・`persist.ts`）、`core/tests/hyperbolic.rs`（Y0 で 8 個。合わせて 12 個）、`hyperbolic.rs` の中のテスト 2 個、`latex.test.ts`・`autoNames.test.ts`、README の「双曲幾何」。確かめた値: `hdist(0, 0.5)` が $\ln 3$ と $10^{-14}$ 以内（関数・値の行・組の点・複素数のスライダー）、自己同型で写した乱数の 1,000 組の距離の差が $10^{-10}$ 未満（写した線分の点も写した先の測地線の上。$10^{-9}$）、乱数の 1,000 組の測地線の円で $\lvert\|\text{中心}\|^2 - 1 - \text{半径}^2\rvert < 10^{-12}\max(1, \|\text{中心}\|^2)$、乱数の三角形 30 個で角の和 $< \pi$ と $\pi - (\text{角の和})$ が、頂点を原点に移して極座標でガウス・ルジャンドルで $\dfrac{4\,dA}{(1 - \|z\|^2)^2}$ を足した面積と $10^{-4}$ 以内（角は接線（中心からの半径に垂直）で別に求めた角と $10^{-9}$）、`hcircle` の 360 点が中心から双曲的な距離 $r$、上半平面で `hdist(i, 2i)` が $\ln 2$・`hline(i, 2i)` が縦の線、2D の `hdist(0, x + iy) = 1` が半径 $\tanh\frac12$ の円。計画との違い: (1) `hdist`・`hangle` は描く行の関数ではなく、展開の段（`expand.rs`。図形の関数 `@dist` と同じ所）で、点の式から複素数の式に書き換える（スライダー・座標を含む式でも使える。`hdist(0, x + iy)` の塗り分け・等高線、Y3 の「角の和を式の下に」）。距離は $2\operatorname{artanh}\|w\|$ ではなく、$1 - \|w\|^2 = \dfrac{(1 - \|p\|^2)(1 - \|q\|^2)}{\|1 - \bar p q\|^2}$ を使った $2\ln\dfrac{\|1 - \bar p q\| + \|p - q\|}{\sqrt{(1 - \|p\|^2)(1 - \|q\|^2)}}$（縁の近くで桁が落ちない）。角は $\left\|\arg\dfrac{T_b(c)}{T_b(a)}\right\|$（$T_b(z) = \frac{z - b}{1 - \bar b z}$ は $b$ での向きを変えない）。円板の外の点は、数の点なら誤り「双曲平面の点は \|p\| < 1 にしてください（\|1.2\| = 1.2）」、座標を含む点なら NaN（`Guard` で描かない）。値はいつも実数なので `Re` で包み、i・複素数のスライダーを使った定数の式でも「複素平面の点」にせず値を出す（`equation.rs` の `complex_plane` に `real_by_construction` を足した。`abs`・`Re`・`Im`・`arg` とその和・差・積・商も同じく値になる。`+0i` を足す「複素数として評価」は今までどおり点）。(2) 測地線の円は 3 点を通る円の計算ではなく、$\|c\|^2 = 1 + r^2$ と $\|c - p\| = r$ から出る 1 次の式 $\operatorname{Re}(\bar c p) = \frac{1 + \|p\|^2}{2}$ を $p$・$q$ で連立（行列式 $\operatorname{Im}(\bar p q)$）。直径の判定は行列式 $< 10^{-12}\|p\|\|q\|$（相対）。(3) 弧の点は角度 $1^\circ$ ごとではなく、双曲的な長さ $\pi/180$ ごと（$T_a^{-1}(e^{i\alpha}\tanh\frac s2)$）。弧の角度の進みは双曲的な長さ以下なので、円板でも上半平面でもどこでも $1^\circ$ 以下になり、縁の近くは自然に細かい。測地線全体は、原点にいちばん近い点から両側へ双曲的な距離 14.5 まで（約 1,660 点）。(4) 円は点ごとの写しではなく、ふつうの円の中心と半径を式で出して等分（円板 $\frac{c(1 - \rho^2)}{1 - \rho^2\|c\|^2}$・$\frac{\rho(1 - \|c\|^2)}{1 - \rho^2\|c\|^2}$、上半平面 $\operatorname{Re} w_0 + i \operatorname{Im} w_0 \cosh r$・$\operatorname{Im} w_0 \sinh r$。360 等分）。$r > 40$ は誤り。(5) 説明に数を出す: 「双曲線分（長さ 1.0986）」・「双曲多角形（3 角形・角の和 2.4662 = 141.3°・面積 0.6754）」（辺が交わる多角形は、クラインの模型で線分の交わりを調べて「辺が交わる」だけ）・「双曲円（半径 1・周 7.384・面積 3.4123）」・「測地線（ポアンカレ円板）」。(6) 点は複素数のほか組 `(x, y)` も読む。模型は `plot` の 1 回だけ効く thread_local（`ifs_style` と同じ形）で、上半平面では `hdist`・`hangle` も上半平面の式（$2\ln\frac{\|p - \bar q\| + \|p - q\|}{2\sqrt{\operatorname{Im} p \operatorname{Im} q}}$ など）で読む。(7) 単位円（上半平面では実軸）は自動では描かない（`x^2+y^2=1` の行を足す。Y3 のサンプルで入れる）。手元のブラウザ（5187）: 2D で 4 つの描く行（測地線 1,663 点・線分「長さ 2.1882」・三角形「角の和 2.4662 = 141.3°・面積 0.6754」・円）、`hdist(0, 0.5)` ≈ 1.098612289、`hangle(0.5, 0, 0.5i)` ≈ 1.570796327（値。直す前は複素平面の点として (π/2, 0) に点を描いていた）、円板の外の点の誤り。⚙ の模型を上半平面にすると「測地線（上半平面）」で実軸に直角な半円になり、選ぶ前後で戻るボタン・式・タブ・選択の位置が同じ（選択の項目は線の行（`isCurve`）の枝の外に置いた。中に置くと線の行に出なかった）。上半平面の外の点（$q = -0.5i$）は「上半平面の模型の点は Im w > 0 にしてください」。開き直しても模型と全部の行の文が同じ。絵を撮って確かめた。console の誤り 0 |
| F4 | 済み（2026-12-10。ブランチ feat-f4・7f01ac9） | `core/src/fractal.rs`（F4 の区切り: `julia_ready`・`julia_ready_of_line`・`julia_values`・`julia_raster`・`escape_fallback`。`EscapeScene` に `julia`、`escape_values` の芯を `escape_loop` に分けた、予備の画像の画素の数の下請け `timed_fallback`（F3 の `newton_fallback` と共有））、`lib.rs`（`FractalOut` の `julia`・getter `fractal_julia`・脱出時間の予備の画像を `escape_fallback` に）、`web/src/lib/juliaWindow.ts`（新規。`JuliaWindow`・`juliaSize`・`juliaRange`・`zoomJuliaView`）と `juliaWindow.test.ts`、`fractalMaterial.ts`（`#define F_JULIA`・`uJulia`）、`Viewer.ts`（小窓の描画・カーソルの追従・`juliaStats`・押した点の `touch`）、`dragPoints.ts`（取っ手の種類 `julia`）、`App.svelte`（小窓の枠・$c$ の値・×・ホイール・ダブルクリック、押して固定、取っ手のドラッグ）、`ExpressionItem.svelte`（⚙ の「ジュリア集合の小窓」）、`fractalStyle.ts`（`julia`・`juliaC` の保存）・`types.ts`・`plot.worker.ts`、`core/tests/fractal.rs`（F4 の 4 個。合わせて 49 個。時間を見る所は `timing` の印のときだけ）、`core/examples/julia_fixture.rs` と `tools/gpu-f4/check.mjs`（`npm run test:gpu` の最後に足した。結果は下の 0.4）、README の「ジュリア集合の小窓」の段落。小窓の $J_c$ は基準の実装（`julia_raster`）と回数の一致 100.00 %（$c = -1$）・100.00 %（$c = -0.123 + 0.745i$）・99.78 %（$c = 0.285 + 0.01i$）。小窓の 1 コマ（$240 \times 180$・$N = 1000$・4 標本）は GPU の時間 0.50 ms（上限 2 ms。画素密度 2 の $480 \times 360$ でも 1.37〜1.70 ms）。$c$ を 5 点動かす・印をドラッグする間の材質の作り直しは 0 回（`fractalBuilds`。小窓の材質は元の行の GLSL が変わったときだけ作る）。基準の実装でも、マンデルブロ集合の規則の座標を $c$ にした図はジュリア集合の行（`z_{n+1}=z_n^2+c`・`z_0=x+iy`）の図とビットまで同じ、$c$ が集合の中なら臨界点 0 は脱出しない（地図になっている）。手元のブラウザ（5188）: ⚙ を入れると右下に小窓、カーソルを動かすと $c$ と小窓が変わる・クリックで固定（「（固定）」と印）・もう一度クリックで追従、印のドラッグ、小窓の中のホイールで拡大（グラフの視点は動かない）・ダブルクリックで戻す、開き直すと同じ $c$、3D 表示では小窓も枠も出さない、マルチブロ集合 $z^3 + c$ でも三つ葉の $J_c$、⚙ の切り替え・× で閉じる前後で、ボタン・図・⚙ の項目の位置が同じ、狭い画面（$390 \times 844$・指）で押した所に固定・印の指のドラッグ、console の誤り 0。計画との違い: (1) 計算エンジンは小窓のための GLSL を作らない。元の行の `fStep(z, q)` に $q = c$ を渡すのは材質の `#define F_JULIA` で行い、使える行かの印だけを `fractal_julia()` で返す（`fractal_info` の長さを確かめる F2・F3 のテストを変えないように別の getter にした）。GPU に移せない規則（粗い画像で描く行）には小窓を出さない（$c$ が動くたびに CPU で描き直すと間に合わないため）。(2) 小窓の中の 1 点の値（押した点の回数）は作らない（基準の実装の `julia_values` は `test:gpu` の比べと Rust のテストに使う）。(3) 固定した $c$ の印と指のドラッグは、点の取っ手（文書 6 の N4。`dragPoints.ts`）に種類 `julia` を足して使う（輪の当たり判定・つかむ・離すがそのまま使える）。マウスは押すたびに固定 ⇄ 追従、指は押すたびにそこへ固定（指には追従が無いため）。印をドラッグしたら、前に押した点の札は消す。(4) 小窓の表示範囲（拡大縮小）は保存しない（保存するのは入り切り `julia` と固定した $c$ の `juliaC` だけ）。追従を始める前の $c$ は $-0.123 + 0.745i$（兎）。狭い画面の小窓は $160 \times 120$。SL7 の隅の図が出る場面では、その上に置く（隅の図を畳んでも動かない）。(5) 小窓を出す式は、⚙ で入れた見えている行の最初の 1 つ。(6) 本体の後に `setViewport`・`setScissor` で小窓だけに描く（SL7 の隅の図と同じ形）。小さな絵・ベンチマークの絵は小窓なしで描くので、次のコマで描き直す印を立てる（立てないと、自動保存の後に小窓が消えたままになっていた）。(7) ついでの直し（F3 の作業者の報告）: F2 の脱出時間の粗い画像も、F3 の `newton_fallback` と同じく時間で画素の数を決める（`escape_fallback`）。あわせて試しの画像を縦横 1/4 から 1/16 にし、残りの時間で本番の画素の数を決める（誤差関数を含む規則・$N = 4000$・内側が半分の範囲では、1/4 の試しだけで 2.7 秒、12 万画素なら 43 秒かかった。直した後は約 1 秒）。F2 のテスト `escape_plot_fallback_image` の「約 12 万画素」は「12 万画素以下・縦横の比」に直した **2026-12-11 に利用者が決めた**: 小窓の拡大（ホイール）は保存しない（一時的な操作。保存するのは固定した $c$ だけ） |
| F5 | 済み（2026-12-11。ブランチ feat-f5） | `core/src/fractal.rs`（F5 の区切り: `IterShape`・`IterMap`（状態は複素数の「レーン」の並び。F5 は 1 レーン、F6・F7 で増やせる）・`iterate_parts`・`iterate_rule_of_line`・`iterate_gpu_of_line`・`iterate_line`・`iterate_path`・`iterate_grid`・`iterate_positions`・`default_iterate_box`・`MotionStyle`・`MotionPath`・`motion_path`・`ITERATE_DEFAULT_GRID`。`EscapeScene` に `iterate`、`newton_steps` の芯を `iter_count` に分けた）、`parser.rs`・`equation.rs` の `@iterate`、`lib.rs`（`FractalOut` の `iterate`・`motion`、`iterate_style`、getter `fractal_motion_info`・`take_fractal_motion`、`fractal_info` の種類 2）、`web/src/lib/iterateMaterial.ts`（新規。`ITERATE_CORE`・`ITERATE_VERTEX`・`iterateMaterial`・`iterateTexture`・`setIterateLook`・`setIterateGrid`）と `iterateMaterial.test.ts`、`Viewer.ts`（点の群の層 `syncIterate`・`styleIterate`・`placeIterate`・`iterateStats`、見せ方の切り替えで計算し直さずに層を作り直す `lastFractal`、`onIterateFail`）、`ExpressionItem.svelte`（⚙ の「見せ方」・点の色・範囲・横・縦の数、行の「回数 $t$」と ▶）、`App.svelte`（再生・点の数を戻す `iterateFailed`）、`fractalStyle.ts`（`motion`・`t`・`color`・`box`・`grid` の保存）・`fractalMaterial.ts`・`types.ts`・`plot.worker.ts`・`latex.ts`・`autoNames.ts`、`core/tests/fractal.rs`（F5 の 9 個。合わせて 68 個）、`core/examples/iterate_fixture.rs` と `tools/gpu-f5/check.mjs`（`npm run test:gpu` の最後に足した。結果は下の 0.5）、README の「反復の写像で点の群を動かす」の段落（脱出時間・ニュートン法の段落にも 1 行）。$z^3 - 1$・$[-1, 1]^2$・$256^2$ 点・$t = N = 40$ で根から $10^{-6}$ 以内の点 99.99 %、固定の見せ方で着いた画素 99.99 %。GPU と基準の実装の点の位置の一致（表示範囲の $10^{-4}$ 以内）は 99.93〜100 %、1 コマ（$256^2$ 点・$t = 40$）は GPU の時間 0.56〜1.13 ms（根の色 0.74〜1.52 ms。上限 4 ms）、$t$ を動かす・▶ の再生の間の材質の作り直し 0 回。手元のブラウザ（5188）: ニュートン法 $z^3 - 1$ の固定 ⇄ 動き（⚙ の「見せ方」・色のずれの位置は切り替えの前後で同じ）、▶ の再生と止める（GIF の例 $[-1, 1]^2$・偏角の色で $t = 0, 1, 3, 40$ の絵を見た）、点の色（根の色は固定の図と同じ塗り分け）、範囲と点の数（$2000 \times 1000$ で「重くなることがあります」を出して描く）、開き直すと見せ方・色・範囲・数・$t$ が同じ、3D 表示では説明を出して描かない（2D に戻ると描く）、脱出時間の行の動き、`\operatorname{iterate}(g, 40)`・エノン写像、GPU に移せない写像（誤差関数を含む。$256^2$ 点 × 20 回を Worker で 0.7 秒・「計算中」）、WebGL の文脈を失わせると点の数を前の値に戻して理由を出す、console の誤り 0。計画との違い: (1) 根の色は CPU で前もって求めて属性にせず、GPU の道では頂点シェーダーで F3 の `fNewton` を回して求める（属性の配列が要らず、範囲・数を変えても計算し直さない。CPU の道だけ `newton_values` の根の番号を軌道の後ろに付ける）。(2) 頂点のバッファを持たず、始めの点は頂点の番号（`gl_VertexID`）と範囲・横・縦の数の uniform から作る。数は `setDrawRange`。だから GPU の道では範囲・数・色・$t$ のどれを変えても材質も配列も作り直さない。(3) 偏角は原点からではなく、始めの点の範囲の中心から見た向き（範囲を動かしても色の環が範囲の中に収まる。既定の $[-1, 1]^2$ では同じ）。(4) `iterate` の 1 回は F2 の `fStart`・`fStep` をそのまま使い、`vec4` の状態の包み（`iStart`・`iStep`。F7 の組の状態は `#define I_STATE4`）で呼ぶ。平面の写像は $\operatorname{Re} X + i \operatorname{Re} Y$ にまとめて複素数 1 つの状態に乗せる。(5) 範囲の既定は「表示範囲に入る中心の正方形」で、⚙ の「始めの点の範囲を表示範囲に入る正方形にする」が入っている間は表示範囲に付いていく（外すと今の範囲を数で固定）。(6) GPU に移せない写像は、点 × 回数の位置を `Float32Array` で返し、頂点の書き換えではなく RG32F のテクスチャ（幅 4096）で渡す。メモリ（`try_reserve_exact`）・テクスチャの大きさの上限・WebGL の文脈が失われたときは、点の数を前の値に戻して理由を出す（文脈が失われたときは、点の数を変えたばかりの行だけ戻し、ほかの行は理由だけ）。(7) ⚙ は「見せ方」の選択を一番上に、色のずれ（両方に共通）をそのすぐ下に置き、その下を見せ方ごとに入れ替える（切り替えても上の項目は動かない）。(8) 表示範囲の 4 倍の外の点を描かないのは頂点シェーダーで行う。(9) 見せ方と範囲・数は `fractal_style` の引数を増やさず、別の関数 `iterate_style` で計算エンジンに渡す（F2〜F4 の呼び出しを変えないため）。(10) 開き直すと $t$ も戻す（保存する）。(11) 計算エンジンの名前は計画の `iterate_rule` ではなく `iterate_rule_of_line`（F3 の `newton_rule_of_line` と揃えた）。保存は `persist.ts` ではなく `fractalStyle.ts` の `savedFractal`（F2〜F4 と同じ所） |
| K0 | 済み（2026-12-11。ブランチ feat-k0・5cd11cb） | `core/src/origin.rs`（`choose`・`axis`・`Scope::enter`/`param`・書く側の `pos32`/`p32`/`xy32`/`xy2`/`seg2`/`seq32`/`screen32`・読み戻す `abs64`/`abs3`・`force`/`forced`・`GPU_REASON`）、`MeshResult::origin()`（f32 の座標の配列は全部これからの相対。poi・矩形・アフィン・`setAccumulation`・軌跡の `now` などの f64 は絶対のまま）。書く所 98 か所・読み戻す所 64 か所を直した（`as f32` の数え直し: mesh.rs 59→40、lib.rs 38→14、core/src 全体 211→127。残りは座標でない値）。画面は `web/src/lib/origin.ts`（同じ決まり）と、Viewer の `plotOrigins`・`atOrigin`（本体のメッシュ・曲線・切り口・外の線・測地線・穴の点・多重極限・流れの塊・軌跡・近傍・回転の跡）、見かけの輪郭（切り口の帽子 `setCap`）・ステンシルの四角・カーテン・点（`placeDots` の目の位置）・注目点・床の格子と軸の線・`gpu2dQuad`・`rasterMesh`（フラクタルの材質と同じ四角の置き方）・切り口の小窓（`sliceInset`）・熱の色の範囲（`heatShift`）・持ち上げ（`applyLift`）・累積の帯。数: `y = (x - 1000000)^2`（2D・幅 $10^{-3}$）は頂点 401・横の座標 401 通り・高さの誤差 $7.1 \times 10^{-12}$ 幅（f32 のままだと $10^6$ の近くの刻みは $2^{-4}$ で、401 個が 1 つにつぶれる）。3D の `z = (x - 10^6)^2 + y^2` は頂点 1681・横の座標 41 通り・誤差 $3.5 \times 10^{-11}$ 幅。ふつうの表示範囲は 52 個の式の出力の指紋（`core/tests/data/k0_bits.txt`）が 1 ビットも変わらない。画面: 目盛りは `999999.9996`・`1000000.0002` のように出る。`?bench=1&set=samples` は 223 個でエラー 0。計画との違い: (1) 基準点は中心そのものではなく、$q = 10^{\lceil \log_{10} w \rceil + 1}$ の倍数に丸めた中心（$\lvert c_k \rvert > 10^3 w_k$ の軸だけ。平らなら $o_z = 0$）。小さく動かしても基準点が変わらず、足し算がちょうどになる。(2) 基準点は表示範囲ごとではなく描いた結果ごと（`plot` を `Scope` で包み、`MeshResult::origin()` で返す）。局所のメッシュ・`Shape::local_mesh`・`transform()` は Scope の外で、基準点 0・絶対の座標のまま。集合の像は `Scope::param`/`screen32`。(3) 計画の「カメラなどを $\mathbf o$ を引いた座標にし、群をずらさない（f32 の行列の問題）」はやめた。three.js は物の位置と行列を JS の f64 で合成し、カメラからの相対の modelView だけを GPU に送るので、カメラは絶対のまま、core の配列から作る物の `position` に $\mathbf o$ を置けばよい（設計 B）。JS が絶対の値から作る f32 の形（四角・床の格子・点）は `chooseOrigin` を引いて `position` に戻す（ふつうは 0 で今と同じ）。(4) 基準点が 0 でないとき（無理にずらしたときを除く）は GPU の画素ごと・光線の描き方を止めてメッシュで描く（理由は `GPU_REASON`）。脱出時間のフラクタルの GLSL はそのまま（深い拡大は K1〜K4）。(5) 足し忘れ探し: 基準点を無理に [2.5, −1.5, 0.75] にして、座標の配列がちょうど $\mathbf o$ だけずれ、ほかの配列が同じかを 52 個の式で調べるテスト（`forced_origin_shifts_every_coordinate`・投げ直しと帽子も）。これで outline の `chain`（2 回ずらし）・`faces.rs` の三角形の枠・`probe` の距離・touches/cracks/crossings/multilimit の読み戻しの漏れが見つかった。画面は `?k0origin=x,y,z`（worker の名前で渡し `debug_force_origin`）で同じ比べ方をし、2D・3D の 6 場面で違う画素は 0.008〜0.036%（線のふちの f32 の丸め）。残り（見た目だけ・まれ）: 3D の壁の格子のシェーダー（`vWallPos` が f32 の `modelMatrix`）・`uGridWorld`・体積と光線の材質は世界座標のまま、曲面の回転の跡は絶対の f32、座標の格子（core で基準点 0）・近傍の球と点・授業・取っ手・手書きは基準点なし、熱のずらしは `gridCoords` が空のときだけ、跡の途中で基準点が変わる場合は扱わない。 **マージのときの注（本体、2026-12-11）**: F5 の点の群（`iterateMaterial.ts`）は K0 より先に入ったので、基準点の `uOrigin` は 0 のまま（GPU で f32 の絶対の座標から反復する）。遠い表示範囲では反復そのものが f32 で粗いので、脱出時間の GLSL と同じく K1〜K4 で扱う |
| F6 | 済み（2026-12-11。ブランチ feat-f6） | `core/src/fractal.rs`（ニュートン法: `NewtonRule` に `plain`（$a = 1$ の規則）・`relax`、`newton_parts` が `newton(f, N, a)`・`newton((X, Y), N, a)` を読む、`attracting`（根が $a$ を入れた規則で点を引き付けるか）・`ATTRACT_ITER`、`newton_at` の仕上げ、`newton_line` の説明と 2 変数の曲線の重ね、`set_newton_curves`。F6 の区切り: `ConvergeRule`・`ConvergeInfo`・`Attractors`・`converge_rule_of_line`・`converge_gpu_of_line`・`converge_targets`・`converge_values`・`converge_raster`・`converge_fallback`・`converge_at`・`converge_line`・`MAX_PERIOD`。`EscapeScene` に `converge`）、`expand.rs`（`escape_parts` の芯を `rule_parts(…, what)` に分けて `converge` でも使う）、`parser.rs`・`equation.rs` の `@converge`、`lib.rs`（`fractal_info` の種類 3・`FractalOut` の `converge`・`newton_style`・`converge_pick`）、`web/src/lib/fractalMaterial.ts`（`uRootHue[16]`・`uSelf`・`rootHues`）・`iterateMaterial.ts`（根の色を `uRootHue` で）・`plot.worker.ts`（`newtonCurves`・種類 3）・`types.ts`・`fractalStyle.ts`（`curves: false` の保存）・`ExpressionItem.svelte`（⚙ の「X = 0・Y = 0 の曲線と根（交点）を重ねる」・収束の行の ⚙）・`App.svelte`（収束の行の押した点・`newtonCurves`）・`evalExpr.ts`（`convergePick`）・`latex.ts`・`autoNames.ts` とそのテスト、`core/tests/fractal.rs`（F6 の 10 個。合わせて 78 個、うち時間の 2 個は `timing` の印）、`core/examples/f6_fixture.rs` と `tools/gpu-f6/check.mjs`（`npm run test:gpu` の最後。結果は下の 0.6）、README の「一般化ニュートン法」「収束の図」。数: $z^3 - 1$ の根の番号の GPU と基準の一致は $a = 1.7$ で 99.90 %・$a = 0.7 + 0.9i$ で 99.34 %、$a = 2.5$ で「根に着く点がありません（|1 − a| = 1.5 ≥ 1）」。$(z-1)^2(z+1)$ の $z = 1$ の近くの点の回数の合計は $a = 1$ で 81・$a = 2$ で 18（4 分の 1 ほど）。$(x^3 - 3xy^2 - 1,\ 3x^2y - y^3)$ と $z^3 - 1$ の塗りの一致 100.000 %（CPU）・100 %（GPU）。$(x^2 + y - 1,\ y^2 - x)$ の根 2 個 = 交点 2 個。Nova $z - \frac{z^3-1}{3z^2} - 0.4$ は不動点 2 個と周期 2 の軌道 1 個、GPU と基準の一致 99.99 %（座標を使う形は 99.95 %）。$1920 \times 1080$ 画素・$N = 100$ の GPU の時間 7.2 ms。手元のブラウザ（5188）: $z^3 - 1$ の $a$ のスライダーを 1 → 1.3 → 1.7 → 2.5 と動かして説明が切り替わり、材質の作り直し 0 回（`fractalBuilds` は 1 のまま）、$a = 2.5$ で「根に着く点がありません」、$a$ 付きで F5 の動きの見せ方（65,536 点）、⚙ の「見せ方」の位置が切り替えの前後で同じ、開き直すと $a$・見せ方・$t$ が同じ。2 変数の例で 2 色の引き込み領域・$X = 0$・$Y = 0$ の曲線・根の 2 点（⚙ のチェックを外すと消え、チェックの位置は前後で同じ）。Nova の `converge`（3 色の塗り・押した点「点 −0.96071 − 0.68058i に 30 回で着く（ν = 29.95）」・開き直して同じ絵）。console の誤り 0。計画との違い: (1) 根は $a$ を入れた規則で回して探すのではなく、$a = 1$ のニュートン法で探し（F3 と同じ）、$a$ を入れた規則が根の近くの 4 点（$\delta = 10^{-3}\max(1, |r|)$）を5,000 回以内に引き付ける根だけを残す（$a$ の規則は 1 次の収束で遅く、$|1 - a|$ が 1 に近いと 500 回では着かないため。重根も $|1 - a/m| < 1$ で正しく残る）。押した点の値（`newton_at`）は $N$ 回の後に $a = 1$ の規則で 100 回まで仕上げてから根を決める。(2) $a$ を省くと GLSL は F3 と同じ（`a` の uniform を作らない）。$a$ にスライダーを書くと uniform、数を書くと GLSL の定数。$a = 0$・座標を使う $a$ は誤り。(3) 2 変数は $J^{-1}(X, Y)$ を複素数 $\Delta x + i\Delta y$ に詰め、$z - a\Delta$ にする（複素数の $a$ は $\Delta$ を回す。実数の $a$ なら計画の式と同じ）。曲線は `0 = X(x, y)` の陰関数で描く（`X(x, y) = 0` は定義の行に読まれる）。⚙ の切り替えは `newton_style`（F5 の `iterate_style` と同じ、描く間だけのスレッドの値）。(4) `converge` は F3 の材質（`F_NEWTON`）を使い回し、根の代わりに集めた収束先（表示範囲の $64 \times 64$ と $[-4, 4]^2$ の点から 500 回、続く 64 回で周期を調べる。点は 16 個まで）を渡す。同じ周期軌道の点は同じ色にするため、色相の表 `uRootHue[16]` を足した（ニュートン法は $k/n$ で今までと同じ色）。規則が座標を使う形（Nova のマンデルブロ集合の形）は収束先が点ごとに違うので、$|z_{n+1} - z_n| < \varepsilon$ の回数で塗る（`uSelf`。行の説明に一言）。(5) 割線法は F7 の 1（2 項の漸化式）の後に回した（完了の条件 3 の割線法も F7）。塗り分けの種類（F8 の 2）は今の収束先ごとの色・回数の明るさ・着かない点の色まで。(6) 正則でない 2 変数の系 $(x^2 + y - 1,\ y^2 - x)$ の GPU と基準の一致は 92.51 % で、0.6 の表の参考にした（$\det J = 0$ の曲線の近くの点が遠くへ飛び、32 ビットの丸めで着く・着かないが分かれる。カオス的な所の差）。(7) $|1 - a| < 1$ の縞は、$\nu$ がほぼ整数 $k$ になって段にはなるが、明るさ $0.25 + 0.75 \cdot 2^{-\nu/\text{fade}}$ の 1 段の差が回数 20 回ほどで数 % しかなく、薄く見える（段の輪郭を強めるのは F8 の 6）。(8) 2D では 2 変数の定義の行（`X(x,y)=…`）が $z = X(x, y)$ の面として描かれ、図全体を覆う（行の色の丸で隠すと見える）。F7 の 2（フラクタルの行で使う定義を描かない）に 2 変数の面も入れた |
| K1 | 済み（2026-12-11。ブランチ feat-k1・43e303c） | `core/src/bigfloat.rs`（`BigFloat`・`parse`・`to_decimal`・`from_parts`・`add`/`sub`/`mul`/`sqr`/`neg`/`cmp`・`to_f64`・`to_fexp`・`bits_for_width`・`move_center`・`format_center`）、`lib.rs` の `DeepView`・`deep_view`（worker が描く前に渡す）・`deep_move`・`deep_format`、`core/tests/deep_zoom.rs`（6 本）。画面は `web/src/lib/deepView.ts`（`deepStep`・`rebaseRect`/`rebasePoint`・`deepTickText`・`deepWidthText`・`deepZoomLimits`・`savedDeep`）と `deepView.test.ts`、Viewer の `setDeep`・`setDeepKeep`・`rebaseFlat`、App の `deepFrame`（入る・出る・中心の作り直し・隅の表示・共有リンクの `deep`）、`persist.ts`・`types.ts`・`plot.worker.ts`・`evalExpr.ts`（`deepMove`・`deepFormat`・`warmWasm`）。数: WASM は 10,136,017 B → 10,161,543 B（+25,526 B、+0.25%。dashu-float は文書 7 の EX5 で入っていたので、依存は増えず、増えたのは K1 のコードの分）。四則は乱数の 1 万組（100〜2,000 ビット。桁の落ちる引き算 1,000 組以上を含む）が、`IBig` の正確な整数の計算を自分で切り捨てた答えと最後のビットまで一致。10 進 → 数 → 10 進は乱数 2,000 個が指定の桁まで戻る（$0.1$ は 55 桁まで正確な 2 進の値）。単体テストで、$10^{-11}$ の所の 100 回の拡大縮小で切り替わり 0 回（ふつうの座標・深い座標の両方）、小さな移動 1 万回で中心の文字列が正確な和と一致。画面（手元の Chrome、マンデルブロ集合）: $10^{-11}$ の所で拡大縮小 10 往復して切り替わり 0、$1.8 \times 10^{-13}$ で入り $1.2 \times 10^{-26}$ まで拡大、右に 200 画素ずらすと中心の実部が 197 画素ぶん（慣性の手前で止めた量）だけ減り虚部は同じ、共有リンクで開き直すと隅の中心の桁が同じ、縮小で出てふつうの目盛りとほかの式が戻る、console のエラー 0。**K0 の基準点との関係（決定）**: 2 つは別の層。深い拡大の間、Viewer の 2D の世界の座標は $(\text{絶対} - c)/10^{k}$（$c$ は中心の文字列、$k$ は幅の位）で、止まるたびに $p \mapsto (p - c')\,f + t$ で付け替える（`rebaseFlat`。カメラ・慣性・表示範囲の監視・予備の画像の四角を同じ写像で）。この座標は原点の近くで幅が 1 ほどなので、K0 の基準点は 0 のまま（`origin::active()` にならない）。深い拡大の前（K0 の基準点が 0 でない遠い所）と深い拡大の間は、脱出時間・ニュートン法を f64 の CPU の画像（`escape_fallback`・`newton_fallback`）で描く（GLSL は捨てずに持つ）。計画との違い: (1) `BigFloat` は自前の `{neg, exp, mant}` ではなく `FBig<Zero, 2>` を包む型（指示どおり）。dashu の足し算・引き算は 1 桁多い結果を返すことがあるので、`fit` で $p$ ビットに切り直す。(2) ビット数は $\lceil \log_2 (\max(\lvert c\rvert, 1)/w) \rceil + 64$（中心が 1 より大きいと $\log_2 (1/w)$ では足りない）を 64〜4,096 に収める。(3) この段の絵は「F2 の材質で f64 の基準点からの差」ではなく、絶対の範囲を f64 の CPU で数えた画像（GPU の f32 では $10^{-7}$ ほどで崩れる）。画像は時間で画素の数を決めるので、$N$ が大きいと粗い。深さは f64 の限り（$10^{-13}$ ほど）で、その先は K2・K3。小窓のジュリア集合は深い拡大の間は出さない。(4) 出るときの付け替えは WASM を待たず JS の f64 で計算する（共有リンクで開いた直後に WASM が無くても出られる）。(5) 目盛りは「$+3.2 \times 10^{-40}$」の形で、軸の名前は Δx・Δy、中心の線は格子の色（色の付いた軸は無い所に出ない）。拡大の下限は幅 $10^{-300}$。(6) 予備の画像の四角は `uQShift`（JS の f64 で引いてから f32 に）で置く。`fractalTex`（GLSL が無いか画像があるとき）で材質を作り直す。(7) 中心の表示は幅の位 + 3 桁（`deep_format`）、文字列として持つのは + 6 桁。残り: ほかの式を隠すのは入ったときの脱出時間の行の組で決める（入った後に足した式は隠れない）。定義の行は深い座標でも計算する（隠すだけ）。脱出時間の動きの描き方（F5 の点の群）は深い拡大を考えていない。幅 $10^{-300}$ の中心の文字列は 300 桁を超える（写す道具は K4）。 |
| K2 | 済み（2026-12-11。ブランチ feat-k2・1912df0） | `core/src/perturb.rs`（新規。`poly_rule`・`PolyRule`・`QC`（ガウスの有理数）・`BigC`・`BigPoly`・`BigStep`・`direct_count`・`reference_orbit`・`Orbit`・`delta_poly`・`DeltaPoly`・`CExp`（指数を分けた数）・`Delta`・`perturb_pixel`・`PixelOut`・`Deep`・`deep_raster`・`deep_fallback`）、`eval.rs` の `OpView`・`Program::view`（命令列を読むだけの窓）、`lib.rs` の `pub mod perturb`・深い拡大の予備の画像・`FractalOut::deep_ok`・`fractal_deep`、`core/tests/deep_zoom.rs`（`poly_rule_reads_polynomials`・`perturbation_matches_direct`・`perturbation_is_fast`（`timing`）・`perturbation_deeper_than_300`（`#[ignore]`。重い測定）、K1 の `deep_view_draws_with_f64_image` を `deep_view_draws_with_perturbation_image` に）。画面は `types.ts` の `noDeep`・`plot.worker.ts`・`App.svelte` の `noDeepIds`（`deepCapable` で外す）。数は 0.7。WASM は 10,161,543 B → 10,336,687 B（+175,144 B、+1.72%。係数を正確に持つ有理数 `RBig` の計算が新しく入った分が大きい）。**深い拡大の間の予備の画像を、K1 の f64 の画像から K2 の摂動法の CPU の画像に替えた**（`lib.rs` の数行。理由: 基準の軌道を作って画素ごとに回すだけで、画素の数の決め方（時間で約 1 秒）も K1 と同じにでき、K1 の「深さは f64 の限り（$10^{-13}$ ほど）」がそのまま外れるため。GPU にするのは K3）。多項式でない規則は、深い拡大に入らない（画面の `deepCapable`）。共有リンクなどで深い拡大のまま開いたときは、f64 の画像と「深い拡大は、多項式の漸化式（z_{n+1} = z_n^2 + c など）だけで使えます」。計画との違い: (1) 多項式の判定は構文木ではなく、スライダーを畳んだ命令列（`Program`）を、$u = \frac{z + \bar z}{2}$、$v = \frac{z - \bar z}{2i}$（$x, y$ も $c$ で同じ）と置いて $(z, \bar z, c, \bar c)$ の多項式にガウスの有理数で**正確に**展開し、$\bar z$・$\bar c$ の項が残れば多項式でないとした（共役・$\lvert\operatorname{Re} z\rvert$・$e^z$・$1/z$・$z^{2.5}$・次数 17・$x$ だけを足す $z^2 + x$ が多項式でない）。命令は `eval.rs` の中に閉じていたので、読むだけの `OpView` を足した。`fractal.rs` は触っていない（F7 と重ならないように）。(2) `perturb_pixel` の `julia` の引数は無くし、初項 $S(c)$ も多項式にして $\delta_0 = S(C + e) - S(C) = \sum_{q \ge 1} \sigma_q e^q$（マンデルブロ集合は $0$、ジュリア集合は $e$）。(3) リベースの条件は $\lvert z - Z_0\rvert < \lvert\delta\rvert$ に広げ、$Z_m - Z_0$ を高い精度で引いてから丸めて持つ（ジュリア集合は $Z_0 = C \ne 0$ なので、f64 で引くと桁が落ちる）。(4) 基準の軌道は脱出した値まで持ち、画素がそこへ来たらリベース（軌道の終わり）。リベースを切る物差しでも、軌道の終わりの取り替えはする（しないと続けられない）。(5) 物差しの場所: $c = -2$ は $32 \times 32$ 画素で違う $n$ が 7〜8 通りしか作れない（実軸の線の周りだけで、回数は $-2$ からの距離でほぼ決まる）ので下限を 5 に、ジュリア集合は 18 通りなので下限を 15 にした。代わりに「ミニブロの脇」（実軸の上の周期 $p$ のミニブロの中心（$f_c^{\,p}(0) = 0$ の実根を二分法で）から虚部の向きに 0.4 幅ずらした点。$p = 10, 27, 85, 251$）を各深さに足した（違う $n$ が 139〜534 通り）。(6) **リベースの効き目**: $c = i$・$c = -2$・ジュリア集合では、切っても 100% のまま（画素の軌道が基準から離れるまで 0 に近づかないので、リベースの要る場面が無い）。ミニブロの脇（基準の点がミニブロの中心から外れ、ミニブロに近い画素の軌道が基準より 0 にずっと近づく）では、切ると 99.02%・85.74%・70.31%・71.00% に下がる。(7) (b) のビット数は「2 倍にしても全部の画素の $n$ が変わらない」所まで倍にしていく（ジュリア集合は $z_1 = e^2 + c$ なので、$\log_2 (1/w)$ の 2 倍ほど要り 328 ビット）。(8) 時間の条件（1 秒以内）は、ふだん飛ばす `timing` の印のテスト `perturbation_is_fast` に分けた。(9) 指数を分けた数 `CExp` は「f64 の複素数の仮数 + 共有の `i64` の指数」（K3 の `vec2` + `int` と同じ形）。幅 $10^{-290}$ より細かいと、ずれを全部この形で持つ（途中で f64 に切り替える工夫は K3 で）。浅い所（$10^{-30}$・$10^{-100}$）でも通して、f64 の道と同じ答えになることを確かめた。(10) K1 のマージで、`App.svelte` の F4 の `if (res.mesh.fractal) … else if (…) item.juliaAvailable = false` の `else` が K1 の塊の `if` に付いていた（脱出時間の行かどうかが変わった回に小窓の目印が消えない）ので、元の位置に戻した。**深さの範囲（K4 の上限 $10^{-300}$ を決める材料）**: 指数を分けた数そのものに深さの限りは無く、幅 $10^{-600}$（$c = i$・ミニブロの脇 $p = 500$）・$10^{-1000}$（$c = i$）でも (a) と (b) が 100% 一致（(a) は 150 ms・873 ms・232 ms）。限りは中心の精度の上限 `bigfloat::MAX_BITS` = 4,096 ビット（幅でおよそ $10^{-1213}$）と、画面の側の K1 の限り（`deepZoomLimits` の幅 $10^{-300}$・`savedDeep` の $k \ge -310$）。残り: D9（深さに合わせて $N$ を増やす）は K4。予備の画像は 1 本の Worker で約 1 秒の画素の数なので、深い所・$N$ の大きい所は粗い（K3 で GPU に）。 |
| F7 | 済み（2026-12-11。ブランチ feat-f7） | `core/src/expand.rs`（`rule_parts(starts, …)` が初項 1〜4 個を読む: `StateForm`（`One`・`Pair`・`Tuple(n)`・`TwoTerm`）・`STATE4_VARS`・`EscapeParts` に `wide`・`form`・`first`。組は成分ごとに `Index` を状態の変数に置き換え、実数の 2 本は $\operatorname{Re}U + i\operatorname{Re}V$ に詰めて 1 レーン、3〜4 本と 2 項の漸化式は 2 レーン）、`core/src/fractal.rs`（`EscapeRule` に `wide`・`hold`・`dim`、`compile_parts`・`tuple_rule_parts`・`form_label`・`rule_degree`・`parts_gpu`、`fractal_gpu` の 2 レーンの道（`fpStep`・`fpStep2`・`fpStart`・`fpStart2` と `vec4 iStart`・`iStep`・`#define F_STATE4`・`I_STATE4`。1 レーンの GLSL は今までと同じ文字列）、CPU の芯を `Batch`（レーンの並び・留まり `held`）にまとめ `escape_values`・`julia_values`・`newton_values`・`converge_targets`・`converge_values`・`converge_at`・`iterate_states` を載せ替え、`iterate_sequence_line`・`iterate_sequence_parts`（`iterate(z_0, N)`・`iterate(u_0, v_0, N)`）、臨界点の `CriticalHint`・`Critical`・`critical_points`（`rule_poly`・`poly_roots`・`root_clusters`・`critical_at`・`small_fraction`・`linear_tex` など）、`EscapeScene` に `critical`、`set_fractal_defs`・`fractal_def`）、`equation.rs`（`definition_source` がフラクタルの行だけで使う定義と複素数の値の定義（`complex_definition`・`real_by_construction_in`）を描かない）、`lib.rs`（`fractal_defs`・`fractal_critical`・`FractalOut` の `critical`・`escape_pick` の次数）、`web/src/lib/fractalMaterial.ts`（`F_STATE`・`F_BEGIN`・`F_NEXT` の包みで `fEscape`・`fNewton` が vec4 の状態も回す・`FractalInfo` の `critical`）・`plot.worker.ts`（`fractal_defs`・`criticalOf`）・`types.ts`（`fractalDefs`・`CriticalHint`）・`App.svelte`（`fractalOnly`・`fractalDefsChanged`・`setCriticalStart`）・`ExpressionItem.svelte`（臨界点の案内とボタン `critical-pick`）、`core/tests/fractal.rs`（F7 の 10 個。合わせて 88 個、うち 2 個は無視の印）、`core/examples/f7_fixture.rs` と `tools/gpu-f7/check.mjs`（`npm run test:gpu` の最後。結果は下の 0.8）、`core/examples/iterate_fixture.rs`・`tools/gpu-f5/check.mjs` に F7 の 3 つの式と `strict`（参考の印）、README の脱出時間の段落。数: 組 $u_{n+1} = -|u_n|u_n - v_n^2 + x$・$v_{n+1} = 2u_nv_n + y$ と書き直した 1 本の式の $\nu$ は CPU で $200 \times 150$ 画素の全部がビットまで同じ、GPU で $160 \times 120$ 画素の回数 $n$ が全部同じ（基準との一致は両方 99.77 %）。割線法 $z^3 - 1$（$z_0 = q$・$z_1 = q + 0.01$）は表示範囲の点の 94.5 % が 3 つの根に着く（残りは収束しない周期の軌道。`iterate` で $t = 60$ に $[-0.6, 0.6]^2$ の点の 22 % が原点の近く）。臨界点の案内は $z^2 + cz$ で $-\frac{c}{2}$（ボタンの文字は「z₀ = -(x + iy)/2」）、$z^3 - 3z + c$ で $\pm 1$、$\frac{z^6}{6} - 0.8z^5 + z^4 + c$ で $0$（重なり 3）と $2$（重なり 2）。手元のブラウザ（5188）: 2 変数のニュートン法 `X(x,y)=x^2+y-1`・`Y(x,y)=y^2-x`・`newton((X,Y),50)` で X・Y の行は 0 個の三角形（「X の定義（フラクタルの行で使う定義）」）で図が隠れない、`f(z)=z^3-1` と `newton(f,40)` で f の行は 0 個、`B(z)=|Re z|+i|Im z|` だけで「B の定義（複素数の値）」の 0 個、`f(x)=x^2` は今まで通り 401 点、組の脱出時間（バーニング・シップの形）、割線法の `converge`（3 色）と `iterate`（▶ で $t = 60$ まで）、臨界点のボタン（スライダーの行 `z_0=1` を `z_0=-\frac{x+iy}{2}` にして二重のマンデルブロ集合の形になり、案内が消える。押した所より上の行の位置は前後で同じ）、console の誤り 0。計画との違い: (1) 「フラクタルの行だけが使う定義」は画面が各行の `usedDefs` から決め、`fractal_defs` で計算エンジンに渡す（計算エンジンだけではほかの行が使うかを知らない）。使う行が変わると、その定義の行を描き直す。(2) 複素数の値の定義は式の形で決める（$i$・Re・Im・arg・共役・複素数のスライダーを使い、座標を実数として実数になると言えない式）。値を計算して確かめない。(3) 実数の 2 本の組は 1 レーンに詰めるので、ジュリア集合の小窓と F3〜F6 の材質がそのまま使える。3〜4 本と 2 項の漸化式だけ vec4（`iStart`・`iStep` を計算エンジンが作り、F5 の包みを `I_STATE4` で外す）。vec4 の行はジュリア集合の小窓を出さない。(4) 組の成分は実部をとる（複素数の値を入れても実部だけ）。脱出・押した点の値・次数は最初の 2 成分で決める。(5) 2 項の漸化式は初項 2 つ（$z_0$・$z_1$）を要り（無いと「前の 2 項を使う漸化式には、初項が 2 つ要ります」）、状態 $(z_1, z_0)$ から数える。前の 2 項が同じ点で式の値が出ない（割線法の $0/0$）ときはその点に留まる（`hold`。CPU と GPU で同じ決まり。これが無いと着いた点が次の回で消える）。(6) `iterate` の行にも初項で書く形を足した（`iterate(z_0, N)`・`iterate(u_0, v_0, N)`。組は平面の点として動かす）。(7) F0・F6 のテストで「2 項の漸化式は誤り」としていた所を、3 項（$z_{n-2}$）の誤りに変えた。(8) 臨界点は記号微分ではなく、単位円の 64 点の離散フーリエ変換で $R$ の係数を求め（2 点で多項式であることを確かめる）、$R'$ の根を Durand–Kerner 法で求めて重なりをまとめ、重なりの $(m-1)$ 階の導関数のニュートン法で仕上げる。$c$ の 1 次式かは 3 点で確かめ、1 次式なら小さな分数にそろえて $c$ の式（$c = x + iy$）、そうでなければ表示範囲の中心の $c$ での値（「（表示範囲の中心の c での値）」と書く）。初項がどれかの臨界点なら出さない。(9) 案内はボタンにし、押すと初項の行を書き換える（スライダーの行なら先にスライダーを外す。初項の行が無ければ脱出時間の行の前に足す）。(10) 割線法の `iterate` の GPU と基準の位置の一致は $t = 10$ で 98.32 % で、F5 の検査では参考にした（収束しない周期の軌道の近くで 32 ビットの丸めの差が広がる）。代わりにカオス的でない 2 項の漸化式を合否に入れた（100 %） |
| F8 | 済み（2026-12-11。ブランチ feat-f8） | `core/src/fractal.rs`（F8 の区切り: `OuterPaint`（Count・Trap・Stripe・Binary）・`InnerPaint`（Solid・Modulus・Arg・Period）・`TrapShape`・`Paint`・`escape_colors`・`newton_colors`・`trap_seed`・`find_periods`・`linear_smooth`・`REGION_OUT`/`IN`/`CONV`/`UND`・`PERIOD_TOL`・`DIVERGE_RADIUS`・`ROOT_NEAR`・`LINEAR_FLOOR`）、`lib.rs`（`FractalOut` の `trap`・`fractal_trap`）、`web/src/lib/fractalColor.ts`（新規。用意した配色 `PALETTE_PRESETS` 13 個・256 × 4 の配色の表 `lutData`/`lutTexture`・塗りの uniform `paintUniforms`/`setPaintUniforms`・GLSL の `FRACTAL_PAINT`（`fEscapeP`・`fNewtonP`・`fRecord`・`fShade`）と同じ計算の TS `shadeRecord`・配色の棚 `loadPalettes`/`savePalette`/`removePalette`（ブラウザの `graphploter:palettes`））、`FractalPaint.svelte`・`PaletteStrip.svelte`（新規。⚙ の塗り方・色見本の帯・配色を作る欄）、`fractalMaterial.ts`（`#define F_PAINT`・画素の色を `fRecord` → `fShade` に）・`Viewer.ts`（`fractalPaint`。塗り方の種類が変わったときだけ材質を作り直す）・`juliaWindow.ts`・`iterateMaterial.ts`（F5 の点の群も配色の表で）・`plot.worker.ts`（`trapOf`）・`types.ts`・`fractalStyle.ts`（`savedPaint`）・`ExpressionItem.svelte`、`fractalColor.test.ts`、`core/tests/fractal.rs`（F8 の 9 個。合わせて 97 個）、`core/examples/f8_fixture.rs` と `tools/gpu-f8/check.mjs`（`npm run test:gpu` の最後。結果は下の 0.9）、README の「色の付け方」、絵は `docs/visual/f8/`。数: `test:gpu` の 18 図で色の差 2/255 以内が 99.61〜100 %、罠の点 0 の距離の差 $10^{-5}$ 以内が 99.44 %、周期の一致 100 %（内側 3,860 画素）、Nova の $\nu_1$ の差 0.01 以内が 99.55 %（マンデルブロ集合の形は 99.48 %）、シェーダーの組み立ては 18 図で 8 回（種類の数と同じ）。周期: $c = 0$ → 1・$c = -1$ → 2・$c = -0.1226 + 0.7449i$ → 3（CPU のテスト）。$z^3 - 2z + 2$ の $0$ の近くは「別の軌道」（周期 2）。手元のブラウザ（5188）: 13 個の配色を順に押して材質の作り直し 0 回（`fractalBuilds` は 1 のまま）、外側の塗り方を回数 → 罠 → 縞 → 2 色 → RGB → 回数と切り替えて「ずれ」・塗り方の選択・色見本・「向きを逆に」の位置が全部同じ、作り直しは F_PAINT の出入りのときだけ（罠で 2、RGB で 3、内側の周期で 4、単色に戻して 5）、写し方を変えて作り直し 0 回、「✎ 作る・変える」を開いて ✎ の位置が同じ、12 個の止まりの配色を保存して `graphploter:palettes` に入る、開き直して塗り方と保存した配色が選ばれている、棚を空にした別のページで共有リンクを開いて「試しの配色（この式だけ）」・画面の画像のバイトが同じ、Nova の「収束の回数」で選択の位置が同じ、「領域の種類で塗り分ける」のチェックの位置が同じ。console の誤り 0。計画との違い: (1) `escape_colors` は RGB ではなく画素ごとの記録 $(\text{領域}, \nu, v, w)$ を返し、色は `fractalColor.ts` の `shadeRecord`（GLSL の `fShade` と同じ式）で付ける（配色の表・写し方を CPU と GPU で 1 つの計算にするため。`test:gpu` は記録を GPU と比べ、色も両方で付けて比べる）。(2) GLSL は「塗り方の種類」ごとではなく、`F_PAINT` の入り切りの 2 通りだけ（中の塗り方は uniform の `uOuter`・`uInner` などで選ぶ）。回数・根の色・RGB の周期は今までの軽いループのまま、罠・縞・2 色・内側・収束の回数・領域の種類で `F_PAINT` のループ（周期を調べる 64 回まで）に入る。(3) 1 次の収束のなめらかな回数は $\nu_1 = k - 1 + \frac{\ln d_{k-1} - \ln\varepsilon}{\ln d_{k-1} - \ln d_k}$（$[k-1, k]$ に収める）。距離の 2 乗は $10^{-12}$ を下限にした（32 ビットでは小さすぎる距離の対数が CPU と違い、輪郭つきで一致が 94.9 % だった。下限で 99.98 %）。(4) 周期の判定は $\lvert z_{N+p} - z_N\rvert < 10^{-3}\max(1, \lvert z_N\rvert)$（$p \le 64$）。ニュートン法・収束の図の「飛んでいく点」は $\lvert z\rvert > 10^6$、根の近く（$10^{-2}\max(1, \lvert r\rvert)$ 以内）で見つかった軌道は「決まらない点」（$N$ 回で着き切らなかっただけ。`converge` では周期 1 は収束先そのものなので周期 2 以上だけを別の軌道にする）。(5) 決まらない点は単色だけ（配色は選べない。計画の「それぞれ配色か単色」の決まらない点の部分）。(6) 粗い画像（GPU に移せない規則）と深い拡大は、回数・根の色・RGB の周期と配色・写し方だけ（ν の画像しか無いので罠・縞・周期は塗れない）。ほかの塗り方を選んでいると、⚙ の塗り方の選択のすぐ下に「回数と根の色だけで塗ります」・「深い拡大の間は、回数の塗り方で描きます」と出す（追加のコミット。この一言の場所は画像で塗る間ずっと空けておき、見えるのは使えない塗り方のときだけなので、切り替えても項目が動かない。内側の塗り方を選んでいても、画像で塗る間の内側は内側の色にした）。(7) IFS の点の色（追加のコミット。計画の 7 の「配色は全部のフラクタルの行で共通」の抜けを埋めた）: 計算エンジンが点ごとの色の位置を `ifs_shades` で返し（`ifs.rs` の `chaos_game_shaded`・`level_points_shaded`・`take_shades`。写像 $k$ を当てるたびに $s \leftarrow \frac{1}{2}\left(s + \frac{k}{m-1}\right)$）、画面が主の配色の表で点の印を塗る（`fractalColor.ts` の `pointColors`・`Viewer.ts` の `colorIfsDots`。2D の平らな円は点ごとの色、3D の球は `instanceColor`）。⚙ の「点を配色で塗る」（`ifsPaint`。既定は式の色）・配色の帯・「配色の向きを逆に」。シェルピンスキーの三角形 10 万点で、入れると点の色が 60〜70 通り（間引いて数えた）、切り替えても ⚙ の項目の位置が同じ、2D ⇄ 3D・開き直し・共有リンクで同じ色、切ると式の色 1 色。テスト `f8_ifs_point_shades`（カントール集合で色の位置が $x$ と同じ順、両端が $\frac{1}{2}\cdot 2^{-6}$ と $1 - \frac{1}{2}\cdot 2^{-6}$）。絵は `docs/visual/f8/ifs-hue.jpg`・`ifs-magma.jpg`。(8) 用意した配色は 13 個（計画の 12 個ほど + 色相の環）。(9) 周期 $p$ の色の位置は $0.382\,p$（黄金比で回す。$p - 1$ だと周期 1 が配色の端（多くの配色で黒）になり、主カージオイドが外と見分けにくかった）。(10) 罠の点の既定（$z_0 = 0$ から 1000 回回した点）は計算エンジンが `fractal_trap` で返し、規則が座標を使う形（マンデルブロ集合の形）では $0$。(11) 案として残したもの（作っていない）: 記事 71 の「絶対値の適用回数で塗る」（式の中の分岐を数える仕組みが要る）・距離の見積もりで塗る（$d \approx \frac{\lvert z\rvert \ln \lvert z\rvert}{\lvert dz/dc\rvert}$）・法線で陰影を付ける（どちらも反復に $\frac{dz}{dc}$ を足して `fRecord` の空いた成分に入れれば作れる） |
| K3 | 済み（2026-12-11。ブランチ feat-k3） | `core/src/perturb.rs`（GPU の材料: `DeltaShape`・`delta_shape`（係数が構造で 0 でない項だけ）・`delta_coefs`・`delta_glsl`（`fDelta`・`fDelta0`（ふつうの数）と `xDelta`・`xDelta0`（指数を分けた数）・`D_PLAIN_EXP`・`uBeta`・`uSigma`）・`gpu_orbit`（RGBA32F、1 回あたり 3 テクセル）・`DeepGpu`・`deep_gpu`。`Orbit` に `zx`・`dx`（$Z_m$ と $Z_m - Z_0$ を高い精度から丸めた `CExp`）、`Deep` に `center`、係数の計算を `CoefAt` にまとめた）、`lib.rs` の `deep_gpu`（worker が描く前に渡す。1 回だけ効く）・`MeshResult` の `fractal_deep_glsl`・`fractal_deep_info`・`fractal_deep_coefs`・`take_fractal_orbit`、`core/tests/deep_zoom.rs` に 4 本（`delta_glsl_follows_shape_not_center`・`delta_coefs_match_delta_poly`・`gpu_orbit_layout`・`deep_view_returns_gpu_material`）、`core/examples/k3_fixture.rs` と `tools/gpu-k3/check.mjs`（`npm run test:gpu` の最後。結果は 0.10）。画面は `web/src/lib/deepGpu.ts`（新規。`deepComputeSource`・数え上げ・前の絵の合成・赤の重ね・`DeepChunk`・`DeepGpu`）、Viewer の `syncDeep`・`stepDeep`・`deepPixelMap`・`drawDeepRed`・`deepGpuOk`・`deepStats`（`rebaseFlat` で `DeepGpu.rebase`）、`fractalMaterial.ts`（`FractalInfo.deep` と、まだの画素 $\nu = -2$ を塗らない 1 行・`fractalTex`）、`plot.worker.ts`・`types.ts`（`deepGpu`）、App の進み具合の行（`deep-progress`）。WASM は 10,384,203 B → 10,404,075 B（+19,872 B、+0.19%。本線の作業ツリーのビルドと比べた）。数: `test:gpu` は K2 の場所と幅（$10^{-300}$ を除く）の 160 × 120 画素で 99.19〜100 %（0.10）。1 コマ 2,000 回と 37 回で全部の画素が同じ。実機（手元の Chrome・RTX 2060・2020 × 1200 画素・$N = 20{,}000$・幅 $10^{-100}$）: $c = i$ の近くは 0.1 秒（式の形が初めてのときは 0.55 秒）、周期 85 のミニブロの脇は 0.9〜1.4 秒（$N = 100{,}000$ で 4.4〜4.8 秒）で描き終わる。画面: 共有リンクで $c = i$ の $10^{-30}$・$10^{-100}$ を開いて細かい絵（樹の形）、「深い拡大を計算中 32%」→「80%」→「描き終わり（0.9 秒）」、ドラッグの間は前の絵が付いて動き、新しく見えた所から埋まる、`?deepcpu` で「GPU で描けないので、CPU で粗く描きます」と同じ形の粗い絵、`?debug=1` で「リベース 1,000 回超え 235,536 画素」と赤、console のエラー 0。計画との違い: (1) ふつうの数（vec2）か指数を分けた数かは幅で決めず、画素ごとに $\lvert\delta\rvert$ で決める（$2^{D}$ より小さいと指数を分けた数、$D = -\lfloor 120/p \rfloor$（$p$ は差の式の最高次。$z^2$ なら $-60$）、4 ビットの幅を持たせて戻る）。幅 $10^{-30}$ で切ると、ジュリア集合（$\delta_1 = e^2$ が f32 で 0 になる。0 %）と $10^{-100}$ のミニブロの脇（画素の軌道が 0 に近づくと f32 で消える。34.88 %）が崩れたため。(2) 指数を分けた数は `vec2` + `int` ではなく `vec3`（xy が仮数で大きい方の絶対値が $[1, 2)$、z が指数を float で。0 は指数 $-10^{30}$）。GLSL ES 3.00 に frexp・ldexp が無いので `floatBitsToInt`・`intBitsToFloat` で正規化する。指数を float で持つので $2^{\pm 2^{24}}$ ほどまで（$10^{-1000}$ でも 100 %）。(3) 軌道は RG32F ではなく RGBA32F の 1 回あたり 3 テクセル（ふつうの数の $Z_m$・$Z_m - Z_0$ と、それぞれの仮数と指数）。幅 4,096 で折り返す。(4) 差の式の GLSL は項の形（構造で 0 でない係数の組）だけから作り、係数 $\beta$・$\sigma$ は uniform（中心が変わっても描き方を組み立て直さない）。(5) 1 コマの回数は上限 2,000 回で、コマの間隔（目標 30 ms。45 ms を超えたら 0.6 倍、24 ms より短ければ 1.4 倍 + 1）で増減。回数の上限 + 1 回進めたら描き終わり。(6) 進み具合は 32 × 32 の区画ごとに数えた画像を PBO と同期の印で非同期に読む。three.js の `readRenderTargetPixelsAsync` は重い計算を積んだ後のタイマーで `getBufferSubData` を呼ぶので、ANGLE（D3D11）で 30〜160 ms 待った。次のコマの計算を積む前に、印を過ぎたものだけを読むようにした。(7) 前の絵は、描き直しのたびに「前の絵 + 今の状態の描き終わった画素」を R32F の 1 枚にまとめ、同じ材質の別の四角で定数の α（0.45）で下に敷く。(8) 中心を作り直したとき（K1 の `rebaseFlat`）は、新しい軌道が届くまで、今の画面の座標を前の軌道の座標に写して（$a p + b$）描き続ける。(9) K2 の潜んでいた誤り: `CExp::of_big` が片方の成分がちょうど 0 のとき指数を 0 以上にしていた（小さい値が 0 になる）。もう片方の指数を使うように直した（`gpu_orbit_layout` で確かめる）。(10) K1 の誤り: 深い拡大のまま共有リンクで開くと、初項のスライダー `z_{0}=1` が計算前に「スライダーの行」と見なされず（`latexParamName` が添え字の名前を読めない）、脱出時間の行が「変数 'z0' はここでは使えません」になって絵が出なかった。数の添え字の名前（`z_{0}` → `z0`）を読むようにした（App の 3 行）。(11) 見つけたが直していないもの: 脱出時間の回数は 1〜100,000 の上限がある（「escape の回数は 1〜100000 にしてください」。K4 の D9 で決める）。残り: 式の形が初めてのときは、GPU の描き方を作るので 1 コマだけ 230〜330 ms 止まる（`compileAsync` は済んでいるが、ANGLE が最初に使うときに待つ。同じブラウザでは 2 回目から 20 ms ほど）。ミニブロの脇のような重い所では、描いている間のコマの間隔が時々 140〜190 ms（多くは 50 ms 以内。GPU の仕事が 1〜2 コマ遅れて見えるので、回数の増減が行き過ぎる。目標を 20 ms にすると描き終わりが 6〜19 秒に延びたので戻した）。ドラッグの間は毎コマ描き直し（初めの数十回だけ）になり、コマの間隔は 45〜50 ms（$c = i$）・40〜130 ms（ミニブロの脇）。 |
| K4 | 済み（2026-12-11。ブランチ feat-k4） | `core/src/perturb.rs`（`deep_iterations`（D9）・`Orbit::cut`・`ORBIT_MAX_POINTS`・`reference_orbit_upto`・`orbit_cut_note`、`DeepGpu::cut`）、`lib.rs` の `deep_auto_iter`（worker が描く前に渡す。既定オン）と `fractal_deep_info` の 7 番目（軌道を打ち切ったか）、`expand.rs`・`fractal.rs` の回数の確かめ（下限 1 だけ。上限は u32）、`bigfloat.rs` の `MAX_BITS` と `parse`、`core/tests/deep_zoom.rs` に 4 本（`deep_iterations_follow_width`・`deep_view_raises_iterations`・`deep_view_beyond_old_limits`・`cut_orbit_counts_until_the_end`。重い測定 `perturbation_deeper_than_300` に $c = i$ の $10^{-1500}$）、`core/tests/fractal.rs`（回数の文言・$N = 200{,}000$・$2^{32} - 1$）。画面は `deepView.ts`（`deepZoomLimits` と `savedDeep` の深さの限度を外した・`DEEP_HEAVY_DIGITS`）、`fractalStyle.ts`（`fractalZoom`・`zoomWidth`・`ZOOM_PLAY_PER_SECOND`）、`deepGpu.ts`（`zoomingIn`・軌道の終わり `uCut`・回数を GLSL の int の範囲に）、`fractalMaterial.ts`・`fractalColor.ts`・`iterateMaterial.ts`（ループの上限 100,000 → `GLSL_INT_MAX`）、`plot.worker.ts`・`types.ts`（`deepIter`・`FractalZoom`）、App（枠の $N$・桁数・中心の短縮表示・「中心を写す」・重さの知らせ、拡大の再生 `zoomTo`・`zoomHere`・`zoomFollow`）、ExpressionItem の ⚙（「深い拡大で、回数 N を深さに合わせて増やす」・「拡大の再生 / 今の画面から作る / 外す」）、`samples.ts` の群「フラクタル」（深い拡大の名所 3 つ）、テスト `deepGpu.test.ts`（新規）・`deepView.test.ts`・`fractalStyle.test.ts`。WASM は 10,407,900 B → 10,407,109 B（−791 B。本線の作業ツリーのビルドと比べた）。**上限を外した（利用者の決定）**: 深さの下限 $10^{-300}$ と中心の精度 64〜4,096 ビットの範囲を外し、回数 $N$ の上限 100,000 を外した（下限 1 は残す）。残した守りは止まらないためだけ: 精度は $2^{30}$ ビット（大きさの計算があふれない）、書いた指数は $\pm 10^7$、$N$ は $2^{32} - 1$（回数を u32 で数える）、GLSL のループと uniform は $2^{31} - 2$、基準の軌道は $2^{21}$ 点（メモリ。下の (4)）。中心が 300 桁以上なら枠に「中心の桁が 1,504 桁あります。描くのに時間がかかります」。数（手元の Chrome・RTX 2060・2020 × 1200 画素。詳しくは 0.11）: $c = i$ の $10^{-400}$・$10^{-1000}$・$10^{-1500}$ で絵が出る（$N$ は 85,170・212,732・319,034、GPU の時間 72・216・274 ms、$d$ を変えてから描き終わりまで 1.2〜1.3 秒（測る側の待ちの下限 1.2 秒））。ふつうの画面の $N = 200{,}000$ は描ける（止まった画面で 1 コマ 18 ms、拡大縮小の間は毎コマ描き直しで平均 137 ms・最大 484 ms）。再生（タツノオトシゴの谷、$d = 0 \to 30$）は 742 コマ・平均 18 ms・最大 63 ms で止まらない。共有リンクで開き直すと 3 つの名所とも枠の中心・幅・$N$ が同じで、違う画素は 0.005 %（$10^{-1500}$ は URL 1,063 文字・0.003 %）。`?bench=1&set=samples` は 226 個でエラー 0・console の誤り 0。計画との違い: (1) D9 の式は指示書のまま $N_{\text{実際}} = \max(N, \lceil 64(1 + \log_2(3/\text{幅})) \rceil)$ を core（`deep_iterations`）で深い拡大の間だけ使い、⚙ のチェックで切れる（`deep_auto_iter(false)` で $N$ のまま。既定オンなので保存には切ったときだけ `deepIter: false`）。幅 $10^{-30}$・$10^{-100}$・$10^{-1500}$ で 6,544・21,426・319,071 回。(2) 枠は「深い拡大　幅 1.0 × 10⁻⁵⁰　N = 10,759」「中心 0.0000…（頭 36 文字…終わり 8 文字）（54 桁）」と「中心を写す」（中心の全部の桁と幅を写す。押すと 1.5 秒「写しました」、ボタンの幅は固定）。(3) **拡大の再生**は指示書の「中心と幅の列」ではなく、⚙ の「今の画面から作る」でスライダー $d$（幅 $10^{-d}$）を脱出時間の行に結び付ける形（`fractal.zoom = {re, im, param}`。中心は 10 進の文字列そのもの）。$d$ を動かすか ▶ で、その中心に向かって拡大する（▶ は 1 秒に 1.5 桁。範囲の端で 0 に戻る）。再生の間は深い拡大の座標のまま、単位 $10^k$ は 3 桁ずれるごとに置き直す（`rebaseFlat`）。共有リンク・保存はスライダーと `zoom` をそのまま持つ。(4) **基準の軌道は $2^{21} = 2{,}097{,}152$ 点で打ち切る**（$N$ が数百万を超えると軌道の配列（GPU は 1 回 3 テクセル・48 B）が大きすぎるため）。打ち切った軌道の終わりに来た画素はリベースではなく内側の色にし、説明を出す（終わりでリベースすると $Z_m + \delta$ の f64 の足し算で δ が消え、テストで 576 画素が全部違った）。(5) DeepGpu は、拡大の途中（画素の数が同じ・軸に平行・新しい範囲が前の範囲の内側で 1/3 倍まで）なら描き直さずに計算を続ける（再生の間、毎コマ描き直すと 1 コマも描き終わらず灰色のままだった）。(6) 名所 3 つ: $c = i$ の渦（$10^{-50}$）、$c = -2$（$10^{-30}$）、タツノオトシゴの谷（$10^{-10}$。▶ で $10^{-30}$ まで）。**タツノオトシゴの谷は指示書の座標をやめ**、$6.8 \times 10^{-4}$ 離れた前周期 24・周期 2 のミシュレヴィッチ点（mpmath のニュートン法で 56 桁）にした（指示書の座標は $10^{-23}$・$N \approx 5{,}000$ で画面の全部が内側（真っ黒）だった）。(7) 群「フラクタル」は I2 より先にこのステップで作った（I2 の名所はこの群に足す）。(8) 深い拡大のまま開いた共有リンクの深さの限度（$k \ge -310$）も外した（$k$ は 0 以下の安全な整数）。残り（利用者の判断が要る所）: ふつうの画面（F2）の脱出時間の GLSL は 1 コマで全部の回数を回すので、$N$ が数百万を超えると 1 コマが GPU の時間切れ（Windows の TDR、約 2 秒）を超え、WebGL の文脈が失われる。戻ると同じ $N$ で描き直すので、失う・戻るを繰り返すおそれがある（深い拡大の GPU は 1 コマの回数を半分にして続けるので大丈夫）。脱出半径の上限 $10^6$・色の周期の上限 100,000 などの、回数以外の設定の上限は残っている。$c = -2$ の絵は一様に近い（実軸の線の周りだけが変わる）。再生の間の進み具合は「計算中 0 %」が多い（描き終わる前に次の拡大が来る）。 |
| I3 | 済み（2026-12-11。ブランチ feat-i3、08c3228） | `core/src/fractal3d.rs`（新規。`Shape3`（`Menger`・`Mandelbulb`）・`Distance`・`menger_distance`・`menger_distance_lod`・`menger_inside`・`mandelbulb_distance`・`mandelbulb_inside`・`box_range`・`march`・`Hit`・`menger_mesh`・`menger_triangles`・`distance_line`・`label`・`BAILOUT`・`MAX_STEPS`・`MAX_WORK`・`HIT`・`MESH_TRIANGLES`・`GPU_DEPTH`・`DEFAULT_ITERS`）、`equation.rs` の `Plot::Distance` と `@menger`・`@mandelbulb` の振り分け、`parser.rs`、`lib.rs`（`build` の `Plot::Distance`（メンガーのメッシュ）・`MeshResult` の `fractal3d`・getter `fractal3d_info`・押した点の `de_ray`）、`core/tests/fractal.rs`（I3 の 7 個。合わせて 104 個）、`core/examples/i3_fixture.rs` と `tools/gpu-i3/check.mjs`（`npm run test:gpu` の最後。結果は下の 0.12）。画面は `web/src/lib/deGlsl.ts`（新規。import の無い GLSL: `deMenger`・`deBulb`・`deMarch`・`deNormal`・`DE_STILL`/`DE_MOVING`・`DeInfo`）・`deMaterial.ts`（新規。`deMaterial`・`deMesh`・`deBox`・`dePixel`・`deRayRange`・`setDeInfo`）と `deMaterial.test.ts`、`Viewer.ts`（層 `syncDe`・`styleDe`・`removeDe`・`applyDeBudget`・`applyDeCut`・押した点の `deHit`）、`App.svelte`（押した点の札「5 回で脱出（N = 10）・光線 31 歩」「光線 $k$ 歩で当たった」・三角形の数を出さない）、`evalExpr.ts`（`deRay`）・`plot.worker.ts`・`types.ts`（`MeshData.de`）・`ExpressionItem.svelte`（格子線のタブと面の濃さを出さない）・`latex.ts`・`autoNames.ts` とそのテスト、README の「フラクタル」の段落。数: メンガーの $100^3$ 点の中の割合 × 8 が $n = 0$〜3 で 8.0000・5.8545・4.3057・3.1903（$8 \cdot (20/27)^n$ との差 0・−1.21・−1.91・−1.88 %。距離の符号は 3 進の桁で数えた中・外と全部の点で同じ）。マンデルバルブ（$p = 8$・$N = 10$）の表面の近く（見積もり 0.002〜0.05）の外の 1,000 点で、見積もり ÷ 二分法で求めた本当の表面までの距離（球の上の 400 の向きで初めて入る距離の最小）が中央 0.342・最大 0.596。メッシュの三角形 $4 \cdot 20^n + 8 \cdot 8^n$（深さ 3 で 36,096 個）・閉じた面の体積（発散定理）が $8 \cdot (20/27)^n$ と $10^{-5}$ 以内。GPU と CPU の光線（$160 \times 120$）は当たり・外れが 4 つの図で 100 % 同じ、当たった距離の差が 1 画素以内 99.97 % 以上。$1920 \times 1080$ の 1 コマは GPU の時間でメンガー（$n = 5$）1.2〜1.6 ms・マンデルバルブ（$p = 8$・$N = 10$）4.8〜17.7 ms（RTX 2060。上限 30 ms。回によって差がある。0.12）。アプリの中（1540 × 1080 画素、図が画面の大半）でコマの間隔の中央はどちらも 18.0 ms。**計画との違い**: (1) **マンデルバルブの微分の大きさに、写像の一番大きい伸び $\max(1, \lvert\sin p\theta/\sin\theta\rvert)$ を掛けた**（$\mathrm dr \leftarrow p r^{p-1} \max(1, \lvert\sin p\theta / \sin\theta\rvert)\,\mathrm dr + 1$）。指示書の式（よく使われる $p r^{p-1}$ だけ）では、完了の条件の 1,000 点のうち 5 点で見積もりが本当の距離の最大 3.90 倍になった（脱出の判定を 50 回にしても 3.20 倍、脱出半径を 16・256 にしても同じ。点の軌道が極の近くを通ると、$\varphi$ の向きの伸び $p r^{p-1} \sin p\theta/\sin\theta$（最大 $p$ 倍）を見落とすため）。伸びを入れると最大 0.596 で、歩幅は中央で 2 割ほど小さくなる（0.440 → 0.342）。(2) メンガーの距離（Quilez の式）は指示書の「正確」ではなく小さめの見積もり（深さ 2 の外の 2,000 点で、本当の距離 − 見積もり の最大 0.10。本当の距離を超える点は無い）。(3) 穴の大きさ $2/3^{m+1}$ が当たった所の 1 画素の $\frac14$ より小さい深さは計算しない（画面に出ず、32 ビットの数でも見分けられない。$160 \times 120$ では深さ 3 と 5 の絵が同じ）。CPU の光線も同じ。(4) 深さ $n$・回数 $N$ に上限を付けない（利用者の決まり）。代わりに 1 画素の計算の量（距離の見積もりの中で回した数 + 1 の合計）を止まっているとき 16,384・動かしている間 4,096 までにして、GPU が固まらないようにした。歩数・計算の量の上限で止まった光線は、距離が 2 画素以内なら当たり。知らせ: 深さ 14 から「穴が GPU の 32 ビットの数の刻みより小さく、絵は深さ 13 とほぼ同じ」、$N > 100$ で「回数 N が大きいほど光線が重くなります」。(5) **書き出し用のメッシュの「深さ 3 まで」を、三角形の数の目安（100 万個）にした**（深さ 4 の 672,768 個まで作る。深さ 5 は 1,306 万個で、Worker から送るだけで数百 MB になるので作らず、説明の行に「深さ 5 の面のメッシュは三角形が約 1,306 万個になるので作らず、GPU の光線だけで描きます」）。アプリに書き出しの機能は無いので、メッシュは GPU（WebGL2）が使えないとき・シェーダーを組み立てる間の面。光線の層が出ている間は隠す。(6) マンデルバルブを書き出せない理由は、⚙ ではなく説明の行（「マンデルバルブは面のメッシュを作らず、GPU の光線だけで描きます」）。(7) 光線の箱は $[-h, h]^3$ と表示範囲の重なり。$h$ はメンガー 1.2、マンデルバルブは $1.1 \cdot 2^{1/(p-1)}$ を 1.2〜2 に収めた値（$p = 8$ で 1.215。$p$ が小さいとバルブは大きい）。表示範囲そのものは変えない（I2 のサンプルで合わせる）。(8) 押した点は Worker ではなく画面のスレッドの WASM（`de_ray`。F2 の `escape_pick` と同じ道）。読み込みは光線の層を作るときに始める（初めて押したときに準備待ちで外れないように）。(9) 格子線は引かず、⚙ の格子線のタブ・面の濃さは出さない（不透明な光線の面。格子線・回転・座標系のタブは灰色で押せない）。色は式の色、歩数で $\mathrm{clamp}(1 - \text{歩数}/120, 0.25, 1)$ 倍に暗くする。切り口の平面で切れる（切り口から始まってすぐ当たった所は、切り口の向き）。回転（表示する座標の入れ替え・4 次元の回転）は使わず、表示中の $x, y, z$ に描く。(10) `mandelbulb(p)` は $N = 10$。$p \le 1$・$n < 0$・$N < 1$・整数でない $n$・$N$ は誤り。決まっていない名前は「変数 'n' はここでは使えません」のまま返す（画面がスライダーを足すボタンを出す）。(11) F8 の配色で面を塗る選び方（歩数・軌道の罠）は足していない（既定の光の当て方だけ） |
| Y1 | 済み（2026-12-11。ブランチ feat-y1） | `core/src/hyperbolic.rs`（Y1 の区切り: `Curvature`・`Tiling`（`new`・`fold`・`move_to`/`move_from`・`lambda`・`dist0`・`inside`・`edge_gap`・`lattice`・`inradius`・`edge_length`）・`Fold`・`wedge`・`FOLD_LIMIT`・`FLAT_EDGE`・`TilingScene`（`pixel`・`info`）・`take_tiling`・`TilePolygon`・`tiling_polygons`・`tiling_edges`・`TILING_REACH`・`TILING_MAX_POLYGONS`・`tiling_label`・`tiling_scene`・`tiling_line`。点を読む所を `read_value`・`read_complex` に分けた）、`equation.rs`（`@tiling` の振り分け 1 行）・`parser.rs`・`expand.rs`（式の中で使ったときの文言）、`lib.rs`（`MeshResult` の `tiling`・`tiling_info`（20 個の数）、wasm の `tiling_pick`）、`core/tests/hyperbolic.rs`（Y1 で 8 個。合わせて 20 個）、`core/examples/tiling_fixture.rs` と `tools/gpu-y1/check.mjs`（`npm run test:gpu` の最後。結果は下の 0.13）。画面は `web/src/lib/tilingMaterial.ts`（新規。GLSL の `tRecord`・塗りの `TILING_FRAGMENT`・`tilingMaterial`・`setTilingUniforms`・`tilingLook`/`setTilingLook`）・`tilingInfo.ts`（新規。three を読まない `tilingInfo`。worker 用）・`tilingMaterial.test.ts`（新規）、`fractalMaterial.ts`（`FractalInfo` の `kind: 'tiling'` と最後の `tiling` の 2 か所だけ）、`Viewer.ts`（フラクタルの層で敷き詰めの材質を作る・塗りを変える）、`plot.worker.ts`、`types.ts`・`fractalStyle.ts`（`tileFill`・`edge`・`tilePeriod` の保存）、`latex.ts`・`autoNames.ts`（とテスト）、`evalExpr.ts`・`App.svelte`（図の点を押すと、その点の多角形の中心までの距離・折り返しの回数・偶奇）、`ExpressionItem.svelte`（⚙ の塗り方・辺の太さ・配色の帯・色の周期・ずれ・向き。模型の選択に `tiling` を足した。面の濃さは出さない）、README の「双曲幾何」、絵は `docs/visual/y1/`。数: 辺の双曲的な長さ $\ell$ が $\cosh(\ell/2) = \dfrac{\cos(\pi/p)}{\sin(\pi/q)}$ と $10^{-9}$ 以内（$\{7,3\}$・$\{4,5\}$・$\{5,4\}$・$\{8,8\}$。幅優先の多角形は原点から双曲的な距離 5 以内で 449・373・311・49 枚）、どの頂点にも $q$ 枚・角の和が $2\pi$（$10^{-9}$）、乱数の 1 万点（$\lvert z\rvert < 0.99$）が全部基本の三角形に入る（折り返しの回数の最大 6・5・5・2。入った先の三角形が幅優先の多角形のどれかと $10^{-8}$ で合う）、外接円・内接円の半径が式と $10^{-9}$（幅優先の全部の多角形の頂点も $10^{-7}$）、$\{7, 200\}$・$\{200, 7\}$・$\{3, 1000\}$ でも回数 40 未満（$q$ に依らない）、球（面の数 4・8・6・20・12、$\{p, 2\}$ は 2 枚・$\{2, q\}$ は $q$ 枚）と平面（辺 0.5・頂点に $q$ 枚・遠くの点も 20 回未満）。`test:gpu`（RTX 2060）: 10 図で三角形の偶奇の一致 99.70〜100 %（$\{7,3\}$ は 99.98 %）、灰色（上限まで折り返しても入らない画素）0、シェーダーの組み立て 1 回、1920 × 1080 の 1 コマ GPU 2.7 ms（画素の中の点 1）・4.3 ms（4）。手元のブラウザ（5187）: $\{7,3\}$ の円板・配色の塗り方・上半平面の $\{4,5\}$・平面の $\{6,3\}$・球の $\{3,5\}$・3D の $\{7,3\}$（0.13）。console の誤り 0。計画との違い: (1) `Plot::Fractal` は使わず、`tiling_line` が thread_local の `TilingScene` を置き、`plot` の終わりで `MeshResult.tiling` に移す（GLSL を式から作らないので、20 個の数 `tiling_info` で足りる）。worker は `fractal: {kind: 'tiling', glsl: '', tiling}` にしてフラクタルの層（Viewer の `fractals`）に載せる。材質は `fractalMaterial.ts` のループではなく新しい `tilingMaterial.ts`（I3 が同じ時期に `fractalMaterial.ts` を触るので分けた。`fractalMaterial.ts` には型の 2 か所だけ）。(2) 折り返しは鏡に 1 回ずつ映すのではなく、原点の扇（幅 $\pi/p$）と頂点 $v$ の扇（$T_v$ で原点に移して幅 $\pi/q$）の折り返しを閉じた式で交互に当てる（何番目の扇か $k$ を偏角から出し、偶奇は $k$ の偶奇）。1 回あたりの手間も回数も $q$ に依らない（鏡を 1 枚ずつなら頂点の周りだけで $q$ 回ほど要る）。平面は先に格子の平行移動で原点の近くに寄せる（平行移動は偶数回の鏡映）。(3) 辺までの距離を画素に直すのは、反転の微分を掛け合わせるのではなく、移した先の距離 × 計量の比 $\lambda(z')/\lambda_{\text{画面}}$（折り返しは等長なので、移した先の点だけで決まる。$\lambda(z) = \dfrac{2}{1 + g\lvert z\rvert^2}$、$g = -1, 0, 1$ で双曲・平面・球。上半平面は $1/\operatorname{Im} w$）。(4) 3 つの場合を 1 つの式に: 等長写像は $T_a(z) = \dfrac{z - a}{1 + g\bar a z}$。球では根号の中の符号を変え、円の鏡の中心も負 $d = -\dfrac{\cos(\pi/q)}{\sqrt{\sin^2(\pi/p) - \cos^2(\pi/q)}}$（正にすると中心の三角形が大きすぎる別の絵になった。外接円の半径を確かめるテスト `tiling_polygon_radii` を足した）。(5) 平面には決まった大きさが無いので、辺の長さを 0.5 に決めた（`FLAT_EDGE`）。(6) 3 つ目の引数 $a$ は原点の多角形の中心を $a$ に移す（画素に $T_a$ を当ててから折り返す）。双曲は Y0 の点（模型の点）、球・平面は複素数（回転・平行移動）。上半平面の模型は双曲だけで、球・平面で選ぶと説明に一言。(7) $p, q$ は 2 以上の整数（$\{2, q\}$ の月形・$\{p, 2\}$ の 2 枚も描く）。上の限りは $9 \times 10^{15}$（f64 で整数のまま数えられる所まで。止まらないための守り）。双曲・平面・球は $pq$ と $2(p + q)$ を u128 で比べて分ける。折り返しの上限 200 は利用者の設定ではない内部の数（(2) で多くて数十回。上限で入らなかった画素は灰色）。(8) 2D は画素の層だけ（辺も材質で描く）。`Plot::Points` の辺は 3D のときだけ返す（2D で両方描くと線が二重になる）。幅優先は 3 次元のベクトル（双曲面・球面・平面）で、頂点と辺の中点で映し、中心で同じ多角形を除く。双曲は距離 5、球・平面は 10 まで、または 2,000 枚まで。辺は測地線を長さ $\pi/90$ ごと。(9) 色: 既定は行の色から作った 2 色の市松（偶奇）と行の色の辺。⚙ の「塗り方: 配色」で F8 の配色（`lutData`・`PaletteStrip`）を使う: 多角形の中心の原点からの距離 /（2 × 内接円の半径）/ 周期で配色を引き、奇数の三角形は 0.82 倍で暗く（2 色の塗り方には配色が無いので、F8 の塗り方の種類（`OuterPaint` など）は使わない）。辺の太さは画面の px（既定 1.5、0 で線なし、欄は上限なし）。不透明の画素の層なので「面の濃さ」は出さない。(10) 図の点を押すと（`tiling_pick`）「多角形の中心まで … ・折り返し … 回・偶奇」。円板の外は「双曲平面の外」。(11) 単位円は描かない（Y3 のサンプルで入れる。利用者の決定）。上半平面の模型を球・平面で選ぶと説明に「上半平面の模型は双曲平面の敷き詰めだけに効きます（平面・球の敷き詰めはそのまま描きます）」。残り: $\{3, 1000\}$ のように頂点が縁に近いと（$1 - \lvert v\rvert < 10^{-5}$）、説明に「p・q が大きく頂点が円板の縁に近いので、GPU（32 ビット）では頂点の近くが粗く・灰色になります」と出す（GPU の偶奇の一致は 99.70 %、多角形の中心の距離の一致は 68.74 %。参考の図）。図を押したときの表示は、ブラウザでは確かめていない（数は wasm の関数とテストの `Tiling::fold` が同じ計算） |
| I2 | 済み（2026-12-11。ブランチ feat-i2、84be333） | `web/src/lib/samples.ts` の群「フラクタル」に 23 個（I2 の表の 17 個と、F4〜F8・I3 の働きを見せる 6 個。K4 の深い拡大の名所 3 つは最後のまま。数列の群の「マンデルブロ集合の縁」も残した）: コッホ雪片・シェルピンスキーの三角形（IFS）・矢じり曲線・カーペット・カントール集合・ドラゴン曲線・ヒルベルト曲線・バーンズリーのシダ・マンデルブロ集合・ジュリア集合・マンデルブロ集合の点 $c$ とジュリア集合・ニュートン法 $z^3 - 1$・点が根へ動く・一般化ニュートン法・2 変数のニュートン法・Nova・割線法・バーニング・シップ・ジュリア集合を軌道の罠で塗る・縞の平均・次元を測る・メンガーのスポンジ・マンデルバルブ。どれも自分の表示範囲を持つ（`view`）。⚙ の **面の塗り方**（3D のフラクタル。`DePaint.svelte`（新規）・`deMaterial.ts` の `setDePaint`・`deGlsl.ts` の `deTrap`・`types.ts` の `FractalOptions.paint3d`・`fractalStyle.ts`・`Viewer.ts`）: 「単色（今の見た目。既定）」「光線の歩数」「軌道の罠」を F8 の配色（`fractalColor.ts` の `paintLook`・`lutData`・`lutTexture`）で塗る。逆向き・端で止める・対数（歩数）・周期（既定 128 歩）・帯の数・ずれ・段の数。光の陰はそのまま掛ける。**3D の表示範囲を合わせる**（`deFit.ts`（新規）・`App.svelte` の `fitDe`）: メンガー・マンデルバルブを打ち込んだだけでも、表示範囲が既定の $[-10, 10]$ のままなら光線の箱 $[-h, h]^3$（$h$ を 0.1 刻みに切り上げ）に合わせる。L システム（`core/src/lsystem.rs`）: 5 番目の引数「1 歩の長さ」（$3^{-n}$ などで大きさをそろえる）、$n$ の上限 15（`MAX_N`）を外し、計算の量の守り（`MAX_WORK` = 1,600 万。途中の長さも `MAX_LEN` で見る）に。テスト: `core/tests/fractal.rs` に I2 の 4 本（23 個のスライダーの両端で `plot` が通る・図の細かい確かめ（コッホの外接の箱 $[0,1]\times[-\sqrt3/2, \sqrt3/6]$、ドラゴン $n = 16$ が 65,536 本、カーペット 32,768 点、カントール 4,096 点、次元 $1.585 \pm 0.03$ と相似次元 $\log 3/\log 2$、3D の $h$）・上の端の時間（`timing`）・1 歩の長さと $n$ の上限なし）、`latex.test.ts` に 25 個（サンプルの行ごと）、`samples.test.ts`（群の並び・名前・表示範囲・3D の $h$・面の塗り方を使うサンプル）、`deMaterial.test.ts`（`setDePaint`・`deFitDomain`）、`juliaWindow.test.ts`。README の「フラクタル」の段落に「用意したフラクタル」の一覧。数: 上の端の時間（release・`timing`）は全部 1 秒未満で、最大は次元を測る（100 万点）240 ms・Nova 56 ms・割線法 26 ms・シダ 20 ms、ほかは 11 ms 以下。手元のブラウザ（5188）で 23 個を開いて絵を見た（0.14）。`?bench=1&set=samples` は 249 個でエラー 0・console の誤り 0。**計画との違い**: (1) L システムに 5 番目の引数（1 歩の長さ）を足した。$n$ が増えると図が $3^n$ 倍などに広がり、スライダーを動かすたびに表示範囲から外れるため。(2) $n \le 15$（`MAX_N`）を外した（表のドラゴン曲線 $n = 16$ と、利用者の決まり「上限を付けない」）。代わりに、文字列の長さの合計の積み上げが 1,600 万を超えるか途中の長さが上限を超えたら、すぐ誤りにする（巡回する規則・とても大きい $n$ で固まらない）。(3) ヒルベルト曲線のスライダーは 1〜8（$n = 0$ は線分 0 本で何も出ない）。(4) 矢じり曲線は角を $60^\circ \cdot (-1)^n$ にした（$n$ が奇数で裏返るのを止める）。(5) 2 変数のニュートン法は $X = x^2 + y - 1,\ Y = y^2 - x$（README の例）にした。円と双曲線の交わりでは、引き込む領域が 4 つの象限に分かれただけで、カオスの縞が出なかった。(6) F4〜F8 のサンプルの選び方（働きごとに、見て違いが分かるもの）: F4（ジュリア集合の小窓）は「マンデルブロ集合の点 $c$ とジュリア集合」（点を動かすと小窓の形が変わる）、F5（点の群を動かす）は根へ集まるのが見える「点が根へ動く」（開くと ▶ が始まる。`Sample.playIterate` を足した）、F6 は一般化ニュートン法（$a$ のスライダーで模様が変わる）・2 変数のニュートン法・Nova（`converge` で、ニュートン法では描けない形）、F7 はバーニング・シップ（組の状態 $(u, v)$ と絶対値）と割線法（2 項の漸化式。初項 2 つ）、F8 は軌道の罠（十字の罠のジュリア集合）と縞の平均、配色はカーペット（viridis）・バーニング・シップ（fire）、I4 は次元を測る（相似次元と並べて見える）、I3 はメンガー（歩数で塗る）とマンデルバルブ（罠で塗る）。点の数（100 万）・反復の回数などは、上の端でも 1 秒以内に収まる値。(7) 3D の表示範囲は、**ほかの式があれば変えない**（描く行（パラメータ・定義・空の行・誤りの行・3D のフラクタルの行を除く、見えている行）が 1 つでもあるとき）。利用者が表示範囲を動かした後（既定でも前に合わせた範囲でもない）も変えない。サンプルは自分の `view` を持つ。(8) メンガーのスポンジの軌道の罠は、各段の $\lVert (3^k p \bmod 2) - 1\rVert$ の最小にした（バルブは $\lvert z_k \rvert$ の最小）。(9) サンプルの写像・数列の名前は $S_1$・$a_1$・$k_1$・$f_1$・$q$・$s$ などにして、ほかのサンプルや 4 次元の $w$ と重ならないようにした。隠した行の写像の定義が IFS に渡らなかったので、App の `DEF_HEAD` が `S_1(x,y)=` の形を読むように直した（`S_1` は `S1` として渡す）。(10) F8 の ジュリア集合の小窓（`juliaWindow.ts`）が写す uniform の名前に古い `uSteps` が残っていて、小窓を開くと `render` で毎コマ誤りになっていた（`uLevels` に直し、写す名前が全部あるかのテストを足した）。残り（利用者の判断が要る所）: IFS の点の数は、画面（⚙ の入力）と engine（`ifs_style`）の両方に 100 万の上限が残っている（利用者の決まりと合わない。外すのがおすすめ）。 |
| Y3 | 済み（2026-12-11。ブランチ feat-y3） | `web/src/lib/samples.ts`（群「双曲幾何」12 個。群は「等角写像」の後（I2 の群「フラクタル」と離した）。部品 `DISK_VIEW`・`RIM`・`REAL_AXIS`・`angleSum`・`GRID_T`・`pointSliders`・`pointRow`・`pt`・`DISK_RANGE`・`keepInDisk`・`MOVE`・`moveItems`・`tilingSample`）、`core/src/hyperbolic.rs` の `read_complex`（名前の点を先に展開して読む直し）、`core/tests/hyperbolic.rs`（`y3_samples_draw_at_slider_ends`。合わせて 21 個）、`latex.test.ts`（Y3 の 1 件）、`core/tests/complex_point_list.rs`（新規。#273 の ignore のテストと、今も正しい形のテスト 1 個）、README の「双曲幾何」（名前の点・図の上でドラッグする書き方・サンプルの表）、`docs/debug-log.md`。サンプル: 円板の中の三角形（3 点をドラッグ。式の下に角の和と面積 $\pi - (\text{角の和})$）・自己同型で動かす（$T(z) = \frac{z + s}{1 + \bar s z}$ で写した測地線の格子 10 本）・敷き詰め $\{7,3\}$・$\{4,5\}$・$\{6,4\}$（点 $s$ で動かす）・平面の $\{4,4\}$・球の $\{3,5\}$・$\{8,8\}$ と穴 2 個のトーラス（真ん中の正八角形を `hpolygon` で重ね、U1 の `surface` を並べる）・上半平面の模型の三角形・上半平面の $\{7,3\}$・$\{p,q\}$ を変える・アポロニウスのガスケット。数: テストで 12 個の全部の描く行・値の行を、スライダーを 1 つずつ端に・点を範囲の 4 隅に（$\{p, q\}$ は $\{3,3\}$〜$\{12,12\}$ の 4 隅も）置いて描き、誤り 0。円板の三角形の角の和 1.724 ＋ 面積 1.4175 ＝ $\pi$（$10^{-12}$）、上半平面の三角形も ＝ $\pi$、$\{8,8\}$ の八角形は角の和 $2\pi$・面積 $4\pi = -2\pi\chi$。手元のブラウザ（5187）: 12 個を開いて絵を撮った。A を (0.2, 0.65) へドラッグして角の和 1.724 → 1.7732、C を円板の外へ引っ張ると条件の行で縁の手前で止まり誤りなし（角の和 1.5033 ＋ 面積 1.6383 ＝ $\pi$）、上半平面の点を実軸の下へ引っ張っても止まる、$s$ のドラッグで敷き詰め・格子・平面・球が動く。console の誤り 0。計画との違い: (1) 点は複素数のスライダーではなく、実数のスライダー 2 つの組の点の行 `\left(a_1,a_2\right)`（図の上の取っ手は実数のスライダーの 1 次式の点だけで、複素数のスライダーの点はつかめない。複素数のスライダーはスライダーの欄の複素平面で動く）。動かす $a$ も `s_1+s_2i` と点の行 $(s_1, s_2)$。(2) ドラッグは範囲の外へも動くので、円板の外・実軸の下へは条件の行（`a_1^2+a_2^2<0.98`・`k_2>0.02`）で止める（出すと描く行が誤り）。スライダーの範囲 $\pm 0.69$ は目安（4 隅でも $\lvert z\rvert \approx 0.976$）。(3) 点の定義の行 `A=\left(a_1,a_2\right)` は原点からの矢印で描かれ、円板では直径（測地線）に見えて紛らわしく、隠すと定義も使われないので、描く行・値の行に組を直接書いた。名前の点を描く行で読めなかった（`hangle` は読めた）のは直した。(4) 自己同型の関数の名前は $f$・$g$ でなく $T$・$S$（前に開いたサンプルの隠れた `f(x)=…` があると、後の `f(z)=…` が定義にならず方程式になり、測地線が前の $f$ で描かれた。$\varphi$・$\psi$ は座標の名前と重なり関数にできない）。格子は実軸・虚軸に直角な測地線を $t = 0, \pm 0.2, \pm 0.4$ で（原点からの距離 $d$ で $\sinh^2 d < 1$ なら縦と横が全部交わる。$\pm 0.75$ では外側どうしが交わらず格子に見えなかった）。(5) $\{8,8\}$ の八角形の頂点は $\omega(k) = 2^{-1/4} e^{(2k+1)\pi i/8}$（$\cosh R = \cot^2\frac{\pi}{8}$ から $\tanh\frac R2 = 2^{-1/4}$。敷き詰めの原点の多角形の辺とちょうど重なる）。U1 の `surface` はあったので並べた（2D なので標準の形は描かない）。(6) 境の行は円板の 7 個と上半平面の 2 個。平面・球の敷き詰めは境が無く、ガスケットは外の円が単位円なので入れない。(7) 計画の一覧に足した: 上半平面の $\{7,3\}$、$\{p,q\}$ のスライダー（3〜12。目安）。(8) 表示範囲: 円板 $\pm 1.2$、平面 $\pm 2$、球 $\pm 3$、上半平面 $[-1.5, 3.5] \times [-0.4, 2.8]$・$[-3, 3] \times [-0.3, 3.7]$。残り: #273（複素数のリスト `[1+2i, 3+4i]` が実部と虚部の直積の 4 点で描かれる。三角形を 1 行で描こうとして見つけた）。I2 と同じ時期なので、`samples.ts`・README・この表はマージで合わせる |

### 0.1 F1 の `test:gpu` の誤差（2026-12-10）

`node ../tools/gpu-g3/complex.cjs`（`npm run test:gpu` の 2 つ目）。GPU は ANGLE (NVIDIA, NVIDIA GeForce RTX 2060 (0x00001F08) Direct3D11 vs_5_0 ps_5_0, D3D11)（手元の Chrome を画面ありで）。相対誤差は $\lvert \mathrm{GLSL} - \mathrm{Rust}\rvert / \max(1, \lvert\mathrm{Rust}\rvert)$（複素数の絶対値）。乱数の点は円板 $\lvert z\rvert \le 4$ の中で一様（$z = u + iv$。ほかの変数 $x, y$ は $[-2, 2]$、パラメータ $a = 1.3$）、切れ目の点は切れ目の線分の上の 40 点ずつで、すぐ上・下は切れ目に垂直に $\pm 10^{-6}$、ちょうど上は $+0$ と $-0$。「同じ側」は誤差 $10^{-2}$ 未満の点の数（反対側の値とは $\pi$ や $2\sqrt{\lvert x\rvert}$ ほど離れる）。53 式全部で外れ 0。同じ fixture を SwiftShader（`GPU_ANGLE=swiftshader`。ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver)）で流しても 53 式全部で合格（乱数の点の誤差の最大 1.7e-06）。

| 式 | 乱数の点の相対誤差の最大 | 外れ | 切れ目の上下（±1e-6）の相対誤差の最大 | 同じ側 | 切れ目の上（±0）の相対誤差の最大 |
|---|---|---|---|---|---|
| `z^2 + 0.3 - 0.5*i` | 1.1e-7 | 0/1000 | - | - | - |
| `z^3 - 2*z + 1` | 3.5e-7 | 0/1000 | - | - | - |
| `(z^2 - 1)/(z^2 + 1)` | 2.2e-7 | 0/1000 | - | - | - |
| `1/z` | 1.2e-7 | 0/1000 | - | - | - |
| `z^5 - z^(-2)` | 2.6e-7 | 0/1000 | - | - | - |
| `z^16` | 6.8e-7 | 0/1000 | - | - | - |
| `z^17` | 9.1e-7 | 0/1000 | - | - | - |
| `z^(-3)` | 4.7e-7 | 0/1000 | - | - | - |
| `z^0.5` | 2.0e-7 | 0/1000 | 1.3e-7 | 80/80 | 1.2e-7 |
| `z^(1/3)` | 1.9e-7 | 0/1000 | 2.0e-7 | 80/80 | 1.3e-7 |
| `z^2.5` | 8.4e-7 | 0/1000 | 5.2e-7 | 80/80 | 4.3e-7 |
| `z^i` | 3.8e-7 | 0/1000 | 3.3e-7 | 80/80 | 7.0e-9 |
| `z^(1+i)` | 5.8e-7 | 0/1000 | 3.7e-7 | 80/80 | 5.2e-8 |
| `2^z` | 1.8e-7 | 0/1000 | - | - | - |
| `z^z` | 8.6e-7 | 0/1000 | 2.5e-7 | 80/80 | 1.3e-7 |
| `exp(z)` | 2.6e-7 | 0/1000 | - | - | - |
| `ln(z)` | 1.5e-7 | 0/1000 | 6.3e-8 | 80/80 | 4.7e-8 |
| `ln(-z)` | 2.1e-7 | 0/1000 | 6.3e-8 | 80/80 | 4.7e-8 |
| `log(z)` | 1.5e-7 | 0/1000 | 9.8e-8 | 80/80 | 6.2e-8 |
| `sqrt(z)` | 1.4e-7 | 0/1000 | 6.6e-8 | 80/80 | 6.6e-8 |
| `sqrt(z^2 - 1)` | 1.5e-7 | 0/1000 | 1.0e-7 | 320/320 | 1.0e-7 |
| `sin(z)` | 2.5e-7 | 0/1000 | - | - | - |
| `cos(z)` | 2.9e-7 | 0/1000 | - | - | - |
| `tan(z)` | 2.5e-7 | 0/1000 | - | - | - |
| `sec(z)` | 2.0e-7 | 0/1000 | - | - | - |
| `csc(z)` | 2.8e-7 | 0/1000 | - | - | - |
| `cot(z)` | 2.7e-7 | 0/1000 | - | - | - |
| `sinh(z)` | 2.6e-7 | 0/1000 | - | - | - |
| `cosh(z)` | 2.7e-7 | 0/1000 | - | - | - |
| `tanh(z)` | 2.4e-7 | 0/1000 | - | - | - |
| `asin(z)` | 1.5e-6 | 0/1000 | 4.7e-7 | 160/160 | 4.7e-7 |
| `acos(z)` | 1.1e-6 | 0/1000 | 6.0e-7 | 160/160 | 6.0e-7 |
| `atan(z)` | 1.6e-7 | 0/1000 | 8.8e-8 | 160/160 | 8.6e-8 |
| `asinh(z)` | 1.6e-6 | 0/1000 | 4.7e-7 | 160/160 | 4.7e-7 |
| `acosh(z)` | 3.0e-7 | 0/1000 | 3.5e-7 | 80/80 | 2.9e-7 |
| `atanh(z)` | 1.5e-7 | 0/1000 | 8.8e-8 | 160/160 | 8.6e-8 |
| `conj(z) + Re(z) - Im(z)*i` | 0.0e+0 | 0/1000 | - | - | - |
| `abs(z) + arg(z)*i` | 1.6e-7 | 0/1000 | 7.1e-8 | 80/80 | 5.9e-8 |
| `sign(z)` | 2.2e-7 | 0/1000 | - | - | - |
| `sinc(z)` | 3.3e-7 | 0/1000 | - | - | - |
| `floor(z) + ceil(z)*i` | 0.0e+0 | 0/1000 | - | - | - |
| `round(2*z)` | 0.0e+0 | 0/1000 | - | - | - |
| `mod(z, 1.5)` | 5.9e-8 | 0/1000 | - | - | - |
| `mod(u, 1.5) + mod(v, -0.7)*i` | 8.0e-8 | 0/1000 | - | - | - |
| `min(z, 1+i) + max(z, -1)` | 5.9e-8 | 0/1000 | - | - | - |
| `surd(u, 3) + surd(v, 2)` | 2.1e-7 | 0/1000 | - | - | - |
| `((z^2 + 0.3*i)^2 + 0.3*i)^2 + 0.3*i` | 4.6e-7 | 0/1000 | - | - | - |
| `z - (z^3 - 1)/(3*z^2)` | 1.9e-7 | 0/1000 | - | - | - |
| `exp(-z^2) * sin(3*z)` | 1.7e-6 | 0/1000 | - | - | - |
| `z^2 + x + y*i` | 1.1e-7 | 0/1000 | - | - | - |
| `exp(z) + x*z + y*i` | 2.3e-7 | 0/1000 | - | - | - |
| `z^2 + a*i` | 1.1e-7 | 0/1000 | - | - | - |
| `sin(a*z) + a` | 7.1e-7 | 0/1000 | - | - | - |

### 0.2 F2 の `test:gpu` の結果（2026-12-10）

`node ../tools/gpu-f2/check.mjs`（`npm run test:gpu` の最後）。GPU は ANGLE (NVIDIA, NVIDIA GeForce RTX 2060 Direct3D11, D3D11)（手元の Chrome を画面ありで）。$160 \times 120$ 画素の中心で、GPU の整数の回数 $n$ を基準の実装（`escape_raster`）と比べる。合格の条件は「厳しく」の行が 99% 以上。

| 図 | 厳しく | 回数の一致 |
|---|---|---|
| マンデルブロ集合（$N = 256$・$R = 2$） | ○ | 99.83% |
| マンデルブロ集合（$N = 256$・$R = 256$） | ○ | 99.82% |
| マンデルブロ集合の縁の拡大（$[-0.80, -0.70] \times [0.05, 0.125]$） | ○ | 99.57% |
| 初項 $z_0 = 0.3$ | ○ | 99.91% |
| ジュリア集合 $c = -0.8 + 0.156i$ | 参考 | 98.77% |
| ジュリア集合 $c = 0.285 + 0.01i$ | ○ | 99.70% |
| $z^3 + c$（$N = 128$） | ○ | 99.92% |
| $e^z + c$ | 参考 | 99.91% |

シェーダーのプログラムを作った回数は 4 で、GLSL の種類の数（4）と同じ（スライダーと $N$・$R$ だけが違う図では作り直さない）。$1920 \times 1080$ 画素・$N = 1000$（マンデルブロ集合の全体）の 1 こま: 1 標本で GPU の時間（timer query）4.4 ms・8.3 ms（`gl.finish` まで 4.9 ms・12.9 ms）、4 標本で 12.5 ms・15.5 ms（13.2 ms・15.1 ms）。2 回測った値で、同じ GPU でも 2 倍ほど揺れる。


### 0.3 F3 の `test:gpu` の結果（2026-12-10）

`node ../tools/gpu-f3/check.mjs`（`npm run test:gpu` の最後）。GPU は ANGLE (NVIDIA, NVIDIA GeForce RTX 2060 Direct3D11, D3D11)（手元の Chrome を画面ありで）。$160 \times 120$ 画素の中心で、GPU の根の番号（着かない画素は $-1$）を基準の実装（`newton_values`。根は `newton_roots` で表示範囲から探したもの）と比べる。合格の条件は根の番号の一致が 99 % 以上。回数 $k$ の一致と $\nu$ の差は参考（$\nu$ は根との距離の対数を使うので、32 ビットで $\lvert z_k - r\rvert$ が $10^{-7}$ ほどで止まる分だけずれる）。

| 図 | 根の数 | 根の番号が同じ画素 | 着く・着かないが違う画素 | 回数 $k$ が同じ画素 | $\nu$ の差の最大 |
|---|---|---|---|---|---|
| $z^3 - 1$（$N = 50$） | 3 | 99.99 % | 0 | 99.98 % | 0.20 |
| $z^3 - 1$ の境目の拡大（$[-0.85, -0.75] \times [-0.0375, 0.0375]$） | 3 | 99.97 % | 2 | 99.90 % | 0.61 |
| $z^3 - a$（$a = 1$） | 3 | 99.99 % | 0 | 99.98 % | 0.20 |
| $z^3 - a$（$a = 8$。同じ GLSL） | 3 | 99.99 % | 0 | 99.95 % | 0.21 |
| $z^5 - 1$（$N = 80$） | 5 | 99.86 % | 4 | 99.66 % | 0.19 |
| $z^3 - 2z + 2$ | 3 | 100.00 % | 0 | 99.99 % | 0.19 |
| $z^3 - c$（複素数のスライダー $c = 1 + i$） | 3 | 100.00 % | 0 | 100.00 % | 0.21 |
| $\sin z$ | 7 | 100.00 % | 0 | 100.00 % | 0.23 |

シェーダーのプログラムを作った回数は 6 で、GLSL の種類の数（6）と同じ（スライダーと根だけが違う図では作り直さない）。

### 0.4 F4 の `test:gpu` の結果（2026-12-10）

`node ../tools/gpu-f4/check.mjs`（`npm run test:gpu` の最後）。GPU は ANGLE (NVIDIA, NVIDIA GeForce RTX 2060 (0x00001F08) Direct3D11 vs_5_0 ps_5_0, D3D11)（手元の Chrome を画面ありで）。小窓の材質（`#define F_JULIA`）で、$160 \times 120$ 画素の中心の GPU の整数の回数 $n$ を、基準の実装（`julia_raster`。初項 $z_0 = $ 画素・規則の座標 $= c$。$c$ は 32 ビットに丸めた値）と比べる。表示範囲は小窓の既定 $[-2, 2] \times [-1.5, 1.5]$。合格の条件は 99 % 以上。

| 図（小窓の $J_c$） | $n$ が同じ画素 | 脱出する・しないが違う画素 | $n$ が同じ画素の $\nu$ の差の最大 |
|---|---|---|---|
| $c = -1$（$N = 256$） | 100.00 % | 0 | 2.2e-3 |
| $c = -0.123 + 0.745i$（同じ GLSL） | 100.00 % | 0 | 1.1e-1 |
| $c = 0.285 + 0.01i$（同じ GLSL） | 99.78 % | 0 | 4.8e-1 |
| $c = 0.5$（外の点。粉のようにばらばら） | 100.00 % | 0 | 9.3e-5 |
| $c = -1$ の拡大（$[-0.5, 0.5] \times [-0.375, 0.375]$） | 100.00 % | 0 | 6.1e-4 |
| マルチブロ $z^3 + c$・$c = 0.4i$（$N = 128$） | 100.00 % | 0 | 2.9e-3 |
| トリコーン $\bar z^2 + c$・$c = -0.6 + 0.3i$（$N = 128$） | 100.00 % | 0 | 1.2e-3 |

シェーダーのプログラムを作った回数は 3 で、GLSL の種類の数（3）と同じ（$c$ だけが違う図では作り直さない）。小窓の 1 コマ（$N = 1000$。GPU の時間は timer query の 9 回の中央値）:

| 小窓 | $c$ | 1 標本 | 4 標本 |
|---|---|---|---|
| $240 \times 180$ | $-1$ | 0.11 ms | 0.50 ms（上限 2 ms） |
| $240 \times 180$ | $-0.123 + 0.745i$ | 0.14 ms | 0.50 ms（上限 2 ms） |
| $480 \times 360$（画素密度 2） | $-1$ | 0.33 ms | 1.37 ms |
| $480 \times 360$（画素密度 2） | $-0.123 + 0.745i$ | 0.43 ms | 1.70 ms |

### 0.5 F5 の `test:gpu` の結果（2026-12-11）

`node ../tools/gpu-f5/check.mjs`（`npm run test:gpu` の最後）。GPU は ANGLE (NVIDIA, NVIDIA GeForce RTX 2060 (0x00001F08) Direct3D11 vs_5_0 ps_5_0, D3D11)（手元の Chrome を画面ありで）。点の群の材質の芯（`ITERATE_CORE`）で点の位置を RGBA32F の画像に書き出し、基準の実装（`iterate_path`。パラメータと始めの点は 32 ビットに丸めた値）と比べる。合格の条件は、差が表示範囲の幅の $10^{-4}$ 以内の点が 99 % 以上。

| 写像 | 点 | $t = 0$ | $t = 1$ | $t = 2$ | $t = 5$ | $t = 10$ | 差の最大（$t = 10$。表示範囲の幅に対して） |
|---|---|---|---|---|---|---|---|
| ニュートン法 $z^3 - 1$（$[-1, 1]^2$） | 16,384 | 100 % | 100 % | 100 % | 100 % | 99.93 % | 3.0e-4 |
| `iterate`・$g(z) = z^2 - 1$ | 15,000 | 100 % | 100 % | 100 % | 100 % | 100 % | 9.8e-5 |
| `iterate`・$g(z) = z^2 + a$（$a = -1$。スライダー） | 15,000 | 100 % | 100 % | 100 % | 100 % | 100 % | 9.8e-5 |
| エノン写像 $(1 - 1.4x^2 + y, 0.3x)$（平面の写像） | 8,192 | 100 % | 100 % | 100 % | 100 % | 99.99 % | 1.5e-4 |

描く・描かない（NaN・無限大）が違う点は 0。シェーダーのプログラムを作った回数は 4 で、GLSL の種類の数（4）と同じ（$t$ だけが違う図では作り直さない）。
1 コマ（$256^2$ 点・$N = t = 40$。描画用の頂点シェーダー `ITERATE_VERTEX`。GPU の時間は timer query の中央値）: 偏角の色 0.56〜1.13 ms・根の色 0.74〜1.52 ms（2 回の実行の幅。上限 4 ms）。

### 0.6 F6 の `test:gpu` の結果（2026-12-11）

`node ../tools/gpu-f6/check.mjs`（`npm run test:gpu` の最後）。GPU は ANGLE (NVIDIA, NVIDIA GeForce RTX 2060 (0x00001F08) Direct3D11 vs_5_0 ps_5_0, D3D11)（手元の Chrome を画面ありで）。基準は `core/examples/f6_fixture.rs`（CPU の `newton_values`・`converge_values`）。F3 と同じく、画素ごとに着いた根（収束先）の番号を比べ、合格の条件は 99 % 以上。

| 式 | 一致 |
|---|---|
| $z^3 - 1$・$a = 1.7$（複素数のスライダー・$N = 100$） | 99.90 % |
| $z^3 - 1$・$a = 0.7 + 0.9i$（同じ GLSL・$N = 400$） | 99.34 % |
| $(z-1)^2(z+1)$・$a = 2$ | 100 % |
| 2 変数 $(x^3 - 3xy^2 - 1,\ 3x^2y - y^3)$ | 100 % |
| 2 変数 $(x^2 + y - 1,\ y^2 - x)$・$N = 50$（参考。合否に入れない） | 92.51 %（$N = 200$ で 88.73 %） |
| Nova $z - \frac{z^3-1}{3z^2} - 0.4$ の `converge` | 99.99 % |
| Nova のマンデルブロ集合の形（$+ x + iy$・$z_0 = 1$。座標を使う形） | 99.95 % |

シェーダーのプログラムを作った回数は 6 で、GLSL の種類の数（6）と同じ（$a$ のスライダーだけが違う図では作り直さない）。Nova の `converge`・$1920 \times 1080$ 画素・$N = 100$ の GPU の時間は 7.2 ms（1 標本）・8.5〜8.8 ms（4 標本。2 回の実行の幅）。

### 0.7 K2 の物差しの結果（2026-12-11）

`core/tests/deep_zoom.rs` の `perturbation_matches_direct`（`cargo test --profile fasttest --test deep_zoom -- perturbation --nocapture` で表を出す）。$32 \times 32$ 画素（半画素ずらした格子。幅 = 高さ）・$N = 10{,}000$・$R = 256$。(a) は摂動法（基準の軌道を含む時間。fasttest のネイティブ）、(b) は全部の画素を高い精度で直接計算した正解（ビット数は 2 倍にしても全部の $n$ が変わらない値）。「違う画素」はどの場合も 0 だった（違うときは (b) で回数が $N$ に近い画素だけであることをテストで確かめる）

| 場所 | 幅 | (a) と (b) で $n$ が同じ | リベースを切ると | 違う $n$ の数 | (a) の時間 | 1 画素のリベースの最大 | (b) のビット | ずれの数 |
|---|---|---|---|---|---|---|---|---|
| $c = i$ | $10^{-10}$ | 100 % | 100 % | 20 | 6 ms | 8 | 98 | f64 |
| $c = i$ | $10^{-30}$ | 100 % | 100 % | 22 | 7 ms | 9 | 164 | f64 |
| $c = i$ | $10^{-100}$ | 100 % | 100 % | 21 | 10 ms | 10 | 397 | f64 |
| $c = i$ | $10^{-300}$ | 100 % | 100 % | 21 | 80 ms | 9 | 1,061 | 指数を分けた数 |
| $c = -2$ | $10^{-10}$ | 100 % | 100 % | 7 | 5 ms | 4 | 99 | f64 |
| $c = -2$ | $10^{-30}$ | 100 % | 100 % | 8 | 8 ms | 4 | 165 | f64 |
| $c = -2$ | $10^{-100}$ | 100 % | 100 % | 7 | 14 ms | 4 | 398 | f64 |
| $c = -2$ | $10^{-300}$ | 100 % | 100 % | 7 | 77 ms | 4 | 1,062 | 指数を分けた数 |
| ミニブロの脇（$p = 10$） | $10^{-10}$ | 100 % | 99.02 % | 139 | 71 ms | 999 | 99 | f64 |
| ミニブロの脇（$p = 27$） | $10^{-30}$ | 100 % | 85.74 % | 142 | 15 ms | 370 | 165 | f64 |
| ミニブロの脇（$p = 85$） | $10^{-100}$ | 100 % | 70.31 % | 327 | 25 ms | 117 | 398 | f64 |
| ミニブロの脇（$p = 251$） | $10^{-300}$ | 100 % | 71.00 % | 534 | 314 ms | 39 | 1,062 | 指数を分けた数 |
| ジュリア集合（$c = i$・$z = 0$ の近く） | $10^{-30}$ | 100 % | 100 % | 18 | 7 ms | 8 | 328 | f64 |

指数を分けた数の道を浅い所でも通したもの（f64 の道と同じ答え）: $c = i$・$c = -2$・ミニブロの脇・ジュリア集合の $10^{-30}$・$10^{-100}$ で全部 100 %（時間は f64 の道の 2〜6 倍。ミニブロの脇の $10^{-100}$ で 132 ms）。
`perturbation_is_fast`（`--features timing`）: (a) の時間はどれも 1 秒以内（最大はミニブロの脇の $10^{-300}$ で 312 ms）。

$10^{-300}$ より深い所（`perturbation_deeper_than_300`。`#[ignore]` の重い測定）:

| 場所 | 幅 | 同じ | リベースを切ると | 違う $n$ の数 | (a) の時間 | (b) のビット |
|---|---|---|---|---|---|---|
| $c = i$ | $10^{-600}$ | 100 % | 100 % | 21 | 150 ms | 2,058 |
| $c = i$ | $10^{-1000}$ | 100 % | 100 % | 23 | 232 ms | 3,386 |
| ミニブロの脇（$p = 500$） | $10^{-600}$ | 100 % | 100 % | 601 | 873 ms | 2,059 |

### 0.8 F7 の `test:gpu` の結果（2026-12-11）

`node ../tools/gpu-f7/check.mjs`（`npm run test:gpu` の最後）。GPU は ANGLE (NVIDIA, NVIDIA GeForce RTX 2060 (0x00001F08) Direct3D11 vs_5_0 ps_5_0, D3D11)（手元の Chrome を画面ありで）。基準は `core/examples/f7_fixture.rs`（CPU の `escape_raster`・`converge_values`）。脱出時間は画素ごとの整数の回数 $n$、収束の図は根の番号を比べ、合格の条件は 99 % 以上。

| 式 | 状態 | 一致 |
|---|---|---|
| 組 $u_{n+1} = -\lvert u_n\rvert u_n - v_n^2 + x$・$v_{n+1} = 2u_nv_n + y$（$N = 100$） | vec2（1 レーン） | 99.77 % |
| 同じ写像を実部・虚部で書き直した 1 本の式 | vec2 | 99.77 % |
| 4 本の組 $(a, b, c, d)$（$N = 100$） | vec4 | 99.94 % |
| 2 項の漸化式 $z_{n+1} = z_n^2 + 0.3z_{n-1} + c$（$N = 100$） | vec4 | 99.99 % |
| 割線法 $z^3 - 1$ の `converge`（$N = 60$） | vec4 | 99.95 % |

組と書き直した 1 本の式は、GPU の回数 $n$ が $160 \times 120$ 画素の全部で同じ（19,200 / 19,200）。
F5 の検査（`tools/gpu-f5/check.mjs`）に足した `iterate` の点の位置（表示範囲の幅の $10^{-4}$ 以内）は、2 項の漸化式 $0.6z_n - 0.3z_{n-1} + 0.2z_n^2$ が $t = 0$〜$10$ で 100 %、組 $(-\lvert u\rvert u - v^2 + 0.4,\ 2uv - 0.6)$ が 99.99〜100 %、割線法（参考）は $t \le 5$ で 99.82 % 以上・$t = 10$ で 98.32 %。

### 0.9 F8 の `test:gpu` の結果と絵（2026-12-11）

`node ../tools/gpu-f8/check.mjs`（`npm run test:gpu` の最後）。GPU は ANGLE (NVIDIA, NVIDIA GeForce RTX 2060 (0x00001F08) Direct3D11 vs_5_0 ps_5_0, D3D11)（手元の Chrome を画面ありで）。
基準は `core/examples/f8_fixture.rs`（CPU の `escape_colors`・`newton_colors` の記録に、`fractalColor.ts` の `shadeRecord` で色を付けたもの）。GPU は同じ図の記録（`fRecord`）と色（`fShade`）を 32 ビットの浮動小数のテクスチャに描く。
色は sRGB の 8 ビットにして各成分の差が 2 以内の画素の割合、合格の条件は 99 % 以上（罠の十字は参考）。

| 図 | 色の差 ≤ 2/255 | 値の確かめ |
|---|---|---|
| 回数・色相の環（既定） | 99.69 % | — |
| 回数・淡い青・対数・端で止める | 99.96 % | — |
| 回数・炎・段 6・逆・輪郭 | 99.69 % | — |
| 回数・自分の配色（3 色） | 99.74 % | — |
| RGB の周期（1, 2, 3・周期 256） | 99.78 % | — |
| 軌道の罠・点 0 | 99.92 % | 罠の距離の差 ≤ $10^{-5}$ が 99.44 %（15,132 画素） |
| 軌道の罠・十字・帯 3 | 99.90 % | 罠の距離の差 ≤ $10^{-5}$ が 98.61 %（参考） |
| 縞の平均 $s = 5$ | 99.84 % | — |
| 偏角で 2 色 | 99.80 % | — |
| 内側 $\lvert z_N\rvert$ | 99.63 % | — |
| 内側 偏角 | 99.61 % | — |
| 内側 周期 | 99.69 % | 周期が同じ 100 %（内側 3,860 画素） |
| ジュリア集合 $c = -0.12 + 0.75i$・罠の点は既定（$z = 0$ から回した点） | 100 % | 罠の距離の差 ≤ $10^{-5}$ が 100 % |
| ニュートン法 $z^3 - 1$・根の色（既定） | 99.99 % | — |
| ニュートン法 $z^3 - 1$・森・段の輪郭 | 99.98 % | — |
| ニュートン法 $z^3 - 2z + 2$・領域の種類（周期 2 の軌道） | 100 % | — |
| Nova $z - \frac{z^3-1}{3z^2} - 0.4$・収束の回数・淡い青 | 99.89 % | $\nu_1$ の差 ≤ 0.01 が 99.55 % |
| Nova のマンデルブロ集合の形・領域の種類 | 99.78 % | $\nu_1$ の差 ≤ 0.01 が 99.48 % |

シェーダーの組み立ては 18 図で 8 回（(GLSL, `F_PAINT`, ニュートン法) の種類の数と同じ。配色・写し方・塗り方の選択は uniform と配色の表だけを変えた）。
罠の点 0 の外れ（0.56 %）は主に集合の境目の近くの画素（32 ビットの丸めで軌道が CPU と分かれる所）。十字は実軸・虚軸の両方との距離の小さい方なので、外れが少し増える。

**Nova の絵**（`converge` の $z - \frac{z^3-1}{3z^2} - 0.4$。「収束の回数」・淡い青。記事 https://note.com/108hassium/n/n9e0be28a480b の図と見比べた）:
吸い込まれる点のすぐ近くが濃い青の点になり、境目（ジュリア集合）に近いほど回数が多く白〜淡い黄に光る。記事の図の銀色の世界と同じ見え方。右は「段の輪郭」を足したもの（回数の整数の所が細い線になる）。
根の色（今まで）の絵と並べる。

| 根の色（今まで） | 収束の回数・淡い青 | ＋ 段の輪郭 |
|---|---|---|
| ![](visual/f8/nova-root.jpg) | ![](visual/f8/nova-paleblue.jpg) | ![](visual/f8/nova-paleblue-outline.jpg) |

**用意した配色**（マンデルブロ集合 $z^2 + c$・$N = 256$。外側の回数の塗り）:

| 色相の環 | 淡い青 | 炎 | 海 | 森 |
|---|---|---|---|---|
| ![](visual/f8/palette-01.jpg) | ![](visual/f8/palette-02.jpg) | ![](visual/f8/palette-03.jpg) | ![](visual/f8/palette-04.jpg) | ![](visual/f8/palette-05.jpg) |

| 夕焼け | 金属 | ネオン | パステル | 白黒 |
|---|---|---|---|---|
| ![](visual/f8/palette-06.jpg) | ![](visual/f8/palette-07.jpg) | ![](visual/f8/palette-08.jpg) | ![](visual/f8/palette-09.jpg) | ![](visual/f8/palette-10.jpg) |

| 虹 | viridis | magma |
|---|---|---|
| ![](visual/f8/palette-11.jpg) | ![](visual/f8/palette-12.jpg) | ![](visual/f8/palette-13.jpg) |

**塗り方**（マンデルブロ集合）:

| 軌道の罠（点） | 縞の平均 | 偏角で 2 色 | RGB の周期 | 内側を周期で | 自分で作った配色 |
|---|---|---|---|---|---|
| ![](visual/f8/outer-trap.jpg) | ![](visual/f8/outer-stripe.jpg) | ![](visual/f8/outer-binary.jpg) | ![](visual/f8/outer-rgb.jpg) | ![](visual/f8/inner-period.jpg) | ![](visual/f8/custom.jpg) |

内側を周期で塗ると、主カージオイド（周期 1）・左の円（周期 2）・上下の芽（周期 3）・さらに小さい芽が別の色になる。
$z^3 - 2z + 2$ のニュートン法を「領域の種類で塗り分ける」にすると、$0$ の近くの周期 2 の軌道に吸い込まれる領域が灰色（別の軌道の配色）になる:

![](visual/f8/newton-regions.jpg)

IFS の点の色（シェルピンスキーの三角形・カオス・ゲーム 10 万点。左は色相の環、右は magma。写像の番号の並びで色を決める）:

| 色相の環 | magma |
|---|---|
| ![](visual/f8/ifs-hue.jpg) | ![](visual/f8/ifs-magma.jpg) |

### 0.10 K3 の `test:gpu` の結果（2026-12-11）

`node --experimental-strip-types --no-warnings ../tools/gpu-k3/check.mjs`（`npm run test:gpu` の最後）。GPU は ANGLE (NVIDIA, NVIDIA GeForce RTX 2060 (0x00001F08) Direct3D11 vs_5_0 ps_5_0, D3D11)（手元の Chrome を画面ありで）。基準は `core/examples/k3_fixture.rs` の K2 の CPU の摂動法（`Deep::pixel`）。$160 \times 120$ 画素・$N = 10{,}000$・$R = 256$。合格の条件は回数 $n$（脱出しない画素は $-1$）が同じ画素が 98 % 以上。どの場合も、1 コマ 2,000 回で描いたものと 1 コマ 37 回（何百コマにも分ける）で描いたものが全部の画素で同じ。

| 場所 | 幅 | 一致 |
|---|---|---|
| $c = i$ | $10^{-10}$ | 100 % |
| $c = i$ | $10^{-30}$ | 100 % |
| $c = i$ | $10^{-100}$ | 99.99 % |
| $c = -2$ | $10^{-10}$・$10^{-30}$・$10^{-100}$ | 100 % |
| ミニブロの脇（$p = 10$） | $10^{-10}$ | 99.19 % |
| ミニブロの脇（$p = 27$） | $10^{-30}$ | 99.82 % |
| ミニブロの脇（$p = 85$） | $10^{-100}$ | 99.55 %（リベースの最大 117。K2 と同じ） |
| ジュリア集合（$c = i$） | $10^{-30}$ | 100 % |
| 指数を分けた数だけで（$c = i$） | $10^{-30}$ | 100 % |
| 指数を分けた数だけで（ミニブロの脇 $p = 27$） | $10^{-30}$ | 99.82 % |

参考（合否に入れない。$10^{-300}$ より深い所は K4 で画面の下限を外す材料）:

| 場所 | 幅 | 一致 |
|---|---|---|
| $c = i$ | $10^{-300}$ | 100 % |
| $c = -2$ | $10^{-300}$ | 100 % |
| ミニブロの脇（$p = 251$） | $10^{-300}$ | 99.64 %（リベースの最大 39。K2 と同じ） |
| $c = i$ | $10^{-600}$ | 99.99 % |
| $c = i$ | $10^{-1000}$ | 100 % |

時間（同じ検査の中で、画面と同じ回数の決め方。$1920 \times 1080$・$N = 20{,}000$・幅 $10^{-100}$）: $c = i$ は 251 ms・15 コマ・コマの間隔の最大 18.1 ms、ミニブロの脇（$p = 85$）は 351 ms・20 コマ・最大 18.1 ms（回数の上限 + 1 回で終わり。内側の画素が 2.2 %）。
アプリの中（2020 × 1200 画素。0 章の K3 の行）では、同じ場所がそれぞれ 0.1 秒・0.9〜1.4 秒（画素が 17 % 多い分と、画面の合成・前の絵・進み具合の読み戻し・初めての描き方の準備が入る分、遅い）。

### 0.11 K4 の上限を外した確かめ（2026-12-11）

手元の Chrome（ANGLE・RTX 2060・2020 × 1200 画素）。時間は `node web/scripts/check.cjs` の中で、スライダー $d$ を変えてから枠が「描き終わり」になるまで（基準の軌道を作る時間を含む。測る側が 1.2 秒ごとに見るので 1.2 秒が下限）。GPU の時間は枠の「描き終わり（… 秒）」。

| 場所 | 幅 | $N$（D9） | $d$ を変えてから描き終わりまで | GPU の時間 | コマの間隔の最大 |
|---|---|---|---|---|---|
| $c = i$ | $10^{-50}$ | 10,759 | — | 0.4〜0.5 秒（初めて開いたとき） | — |
| $c = i$ | $10^{-100}$ | 21,389 | 1,205 ms | 89 ms | 18 ms |
| $c = i$ | $10^{-400}$ | 85,170 | 1,306 ms | 72 ms | 18 ms |
| $c = i$ | $10^{-1000}$ | 212,732 | 1,295 ms | 216 ms | 56 ms |
| $c = i$ | $10^{-1500}$ | 319,034 | 1,272 ms | 274 ms | 81 ms |
| タツノオトシゴの谷 | $10^{-10}$ | 2,255 | — | 0.45 秒 | — |
| タツノオトシゴの谷 | $10^{-30}$ | 6,507 | — | 0.16 秒 | — |

$c = i$ は軌道が周期に入るので軽い場合（ミニブロの脇のような重い所は 0.10 の K3 の数）。$10^{-1500}$ の中心は 1,504 桁で、枠に「中心の桁が 1,504 桁あります。描くのに時間がかかります」。core の重い測定 `perturbation_deeper_than_300`（`--ignored`）に $c = i$ の $10^{-1500}$ を足した: 中心の精度 5,047 ビット（K1 の上限 4,096 を超える）で、K2 の (a)・(b) とも 100 %、CPU の画像 432 ms（$10^{-600}$・$10^{-1000}$ も 100 %）。

回数 $N$（ふつうの画面、マンデルブロ集合の全体、拡大縮小の間は毎コマ描き直し）:

| $N$ | 止まった画面の 1 コマ | 拡大縮小の間の 1 コマ（平均・最大） |
|---|---|---|
| 1,000 | 18 ms | 18 ms・19 ms |
| 100,000 | 18 ms | 72 ms・302 ms |
| 200,000 | 18 ms | 137 ms・484 ms |

拡大の再生（タツノオトシゴの谷、$d = 0 \to 30$、1 秒に 1.5 桁、20 秒）: 742 コマ・平均 18 ms・最大 63 ms。途中（$d \approx 23$）も絵が画面の全体に出る。30 で 0 に戻って続く。

共有リンク（保存・共有のリンクで開き直し、枠と絵を比べる）: 3 つの名所とも枠の中心・幅・$N$ が同じ、違う画素 0.005 %。$c = i$ の $10^{-1500}$ は URL 1,063 文字・違う画素 0.003 %。

⚙ と枠の位置（`docs/ui-layout.md`）: 「深い拡大で、回数 N を深さに合わせて増やす」を切る・入れる、「今の画面から作る」を押す（スライダーの行が上に足される）、「外す」を押す、の前後で、押したものの位置は同じ（「外す」は「今の画面から作る」の右に出る）。枠の「中心を写す」も押す前後で位置・幅・枠の大きさが同じ。チェックを切ると枠の $N$ は 10,759 → 1,000、入れ直すと 10,759。

### 0.12 I3 の `test:gpu` の結果（2026-12-11）

`node --experimental-strip-types --no-warnings ../tools/gpu-i3/check.mjs`（`npm run test:gpu` の最後）。GPU は ANGLE (NVIDIA, NVIDIA GeForce RTX 2060 (0x00001F08) Direct3D11 vs_5_0 ps_5_0, D3D11)。基準は `cargo run --profile fasttest --example i3_fixture`（`core/src/fractal3d.rs` の `march`）。視点はメンガー $(2.2, -2.6, 1.8)$・マンデルバルブ $(1.6, -2, 1.3)$ から原点へ、縦の画角 45°。

| 図 | 画素 | 当たり・外れが同じ | 当たりの画素 | 距離の差が 1 画素以内 | 歩数の差の中央 | 合格 |
|---|---|---|---|---|---|---|
| メンガーのスポンジ（$n = 3$） | $160 \times 120$ | 100.00 % | 9,971 | 100.00 % | 0 | ○ |
| メンガーのスポンジ（$n = 5$） | $160 \times 120$ | 100.00 % | 9,971 | 100.00 % | 0 | ○ |
| マンデルバルブ（$p = 8$・$N = 10$） | $160 \times 120$ | 100.00 % | 10,475 | 99.97 % | 0 | ○ |
| マンデルバルブ（$p = 3$・$N = 12$） | $160 \times 120$ | 100.00 % | 9,074 | 99.99 % | 0 | ○ |

合格の線は、当たり・外れが同じ画素 99 % 以上、両方とも当たった画素で距離の差が（その距離での）1 画素以内 99 % 以上。メンガーの $n = 3$ と $n = 5$ が同じ数なのは、$160 \times 120$ では深さ 4・5 の穴が $\frac14$ 画素より小さく、どちらも計算しないため（0 章の I3 の行の (3)）。

1 コマの時間（$1920 \times 1080$。法線と歩数の暗さまで。上限 30 ms）:

| 図 | GPU（timer query） | `gl.finish` まで |
|---|---|---|
| メンガーのスポンジ（$n = 5$） | 1.2 ms | 1.3 ms |
| マンデルバルブ（$p = 8$・$N = 10$） | 4.8 ms | 5.5 ms |

同じ日の前の回（作業の途中）はメンガー 1.6 ms・マンデルバルブ 17.7 ms で、回によって差がある（どちらも上限の内）。アプリの中（1540 × 1080 画素、図が画面の大半）では、コマの間隔の中央がどちらも 18.0 ms（画面の合成と、軸・格子などほかの面を含む）。

### 0.13 Y1 の `test:gpu` の結果と絵（2026-12-11）

`tools/gpu-y1/check.mjs`（`npm run test:gpu` の最後）。基準は `core/examples/tiling_fixture.rs`（CPU の `TilingScene::pixel`）。GPU は画面と同じ `TILING_GLSL` の `tRecord` を、記録（状態・偶奇・多角形の中心の距離・辺までの px）として読み出して比べる。比べる画素は、双曲の円板は $\lvert z\rvert < 0.95$、上半平面は円板に戻して同じ、球・平面は全部。合格は偶奇の一致 99 % 以上（参考の図は数だけ）。手元の Chrome（ANGLE・RTX 2060）。

| 図 | 画素（比べる画素） | 偶奇が同じ | GPU で止まった（灰色） | 基準で止まった | 中心の距離が $10^{-3}$ 以内 |
|---|---|---|---|---|---|
| $\{7, 3\}$（円板） | 400 × 400（113,424） | 99.98 % | 0 | 0 | 100.00 % |
| $\{4, 5\}$（$a = 0.3 - 0.2i$） | 300 × 300（63,764） | 99.98 % | 0 | 0 | 100.00 % |
| $\{5, 4\}$（円板） | 300 × 300（63,764） | 100.00 % | 0 | 0 | 100.00 % |
| $\{8, 8\}$（円板） | 300 × 300（63,764） | 99.72 % | 0 | 0 | 100.00 % |
| $\{3, 1000\}$（円板・$q$ が大きい。参考） | 300 × 300（63,764） | 99.70 % | 0 | 0 | 68.74 % |
| $\{7, 3\}$（上半平面・$a = 2i$） | 300 × 200（58,466） | 99.99 % | 0 | 0 | 100.00 % |
| $\{3, 5\}$（球・正二十面体） | 300 × 300（90,000） | 99.99 % | 0 | 0 | 100.00 % |
| $\{4, 3\}$（球・立方体・$a = 0.5$） | 300 × 300（90,000） | 99.98 % | 0 | 0 | 100.00 % |
| $\{6, 3\}$（平面・$a = 0.1 + 0.2i$） | 400 × 300（120,000） | 99.77 % | 0 | 0 | 100.00 % |
| $\{4, 4\}$（平面・広い範囲） | 300 × 300（90,000） | 100.00 % | 0 | 0 | 100.00 % |

違う画素は鏡（三角形の辺）の上だけ（f32 と f64 で、鏡のどちら側かが分かれる）。$\{4, 4\}$ の広い範囲は、初め範囲を $[-500, 500]$ のきりのよい数にしたら画素の中心がちょうど鏡の上に並び 69.85 % になった。範囲を半端な数（$[-497.31, 502.93] \times [-501.77, 498.11]$）にして 100 %（描き方の違いではなく、比べ方の問題）。$\{3, 1000\}$ は頂点が縁にごく近く（$1 - \lvert v\rvert < 10^{-5}$）、f32 では多角形の中心の距離がずれる（偶奇は合う）。説明に「GPU（32 ビット）では頂点の近くが粗く・灰色になります」と出す。

シェーダーの組み立ては 10 図で 1 回（$p$・$q$・$a$・模型・曲がり方は uniform だけ）。1 コマの時間（$\{7, 3\}$・1920 × 1080）: 画素の中の点 1 で GPU 2.7 ms（timer query。前の回は 1.1 ms）、4 で 4.3 ms（上限 30 ms の確かめは点 1 で）。

手元のブラウザ（5187。`node web/scripts/check.cjs`）。どれも console の誤り 0、材質の組み立て（`fractalBuilds`）は 1。

- `\operatorname{tiling}(7, 3)`（2D）: 行の文「敷き詰め {7, 3}（双曲平面・ポアンカレ円板。正 7 角形の辺の長さ 0.5663・面積 1.0472）」。頂点ごとに 3 枚、縁に向かって小さくなる（`docs/visual/y1/disc-7-3.jpg`）
- ⚙ の塗り方を「配色」に（`disc-7-3-palette.jpg`）: 押す前後で「塗り方」(53, 296)・「辺の太さ」(63, 329)・「色の周期」(72, 487)・「色のずれ」(67, 526)・「模型」(107, 739) の位置が同じ。材質の作り直し 0 回
- 模型を上半平面にして `tiling(4, 5, 2i)`: 「敷き詰め {4, 5}（双曲平面・上半平面。正方形の辺の長さ 1.2537・面積 1.2566）」、実軸に直角な半円の辺（`upper-4-5.jpg`）
- `tiling(6, 3, 0.3 + 0.1i)`: 平面の正六角形（`flat-6-3.jpg`）
- `tiling(3, 5)`: 「敷き詰め {3, 5}（球を立体射影・正二十面体）」。原点の周りに小さい三角形、どの頂点にも 5 枚、辺は円（`sphere-3-5.jpg`。円の鏡の中心の符号を直す前は、中心の三角形が大きすぎる別の絵だった）
- 3D の `tiling(7, 3)`: 「42,140 個の点」で円板（$z = 0$）の中に辺の線

### 0.14 I2 のサンプルの確かめ（2026-12-11）

**時間**（`core/tests/fractal.rs` の `i2_samples_are_fast_at_the_top`。release・`--features timing`。スライダーの上の端で `plot` 1 回）: 全部 1 秒未満。重いものは次元を測る（カオス・ゲーム 100 万点とボックス計数）240 ms、Nova（$N = 100$）56 ms、割線法 26 ms、バーンズリーのシダ 20 ms。ほかの 19 個は 11 ms 以下（ドラゴン曲線 $n = 16$・コッホ雪片 $n = 7$・カーペット $n = 5$ を含む。脱出時間・ニュートン法の絵は GPU で描くので、ここは CPU の下ごしらえの時間）。

**手元のブラウザ**（Chrome・RTX 2060・開発サーバー 5188、`npm run wasm` の後）:

- 23 個を全部開いて絵を見た。直した所: 2 変数のニュートン法（円と双曲線では 4 つの象限に分かれただけ → README の $X = x^2 + y - 1,\ Y = y^2 - x$ でカオスの縞）、メンガーの歩数の塗り（magma のままではほとんど黒 → 逆向き・端で止める・周期 64）、マンデルバルブの罠の帯（3 → 1）、点が根へ動く（$N = 12$ では根に着かない点が多い → 20）。
- `?bench=1&set=samples` は 249 個でエラー 0・console の誤り 0。初めは、隠した行の IFS の写像（$S_1(x, y) = \dots$）が定義として渡らない誤りと、ジュリア集合の小窓の `render` の誤り（uniform `uSteps`）が出た（どちらも直した。0 章の I2 の行の (9)・(10)）。
- ⚙ の「面の塗り方」を 3 通りに切り替えて、設定の 34 個の項目（タブ・欄・チェック・説明）の位置と大きさが全部同じ。保存して開き直すと選んだ塗り方（軌道の罠）のまま。
- 3D で `menger(3)` だけを打ち込むと、表示範囲が $[-1.2, 1.2]^3$ になる。その後に $z = x$ を足しても表示範囲は変わらない（ほかの式があるときは合わせない。後から足したときも動かさない）。
- 「点が根へ動く」は開くと ▶ が始まり、点が 3 つの根に集まる。

**`npm run test:gpu`**（G3 の直し 47f9d7a を取り込んだ後）: 全部の項目で合格。I3 の 1 コマ（1920 × 1080）はメンガー（$n = 5$）GPU 1.2 ms・マンデルバルブ（$p = 8$・$N = 10$）4.9 ms（上限 30 ms）。I3 の検査は既定の単色で描くので、面の塗り方の GLSL は `deMaterial.test.ts`（uniform の値）と手元のブラウザの絵で確かめた。

## 1. 調べた結果（2026-11-25）

### 1.1 今ある部品

| 部品 | 場所 | この計画での使い道 |
|---|---|---|
| 漸化式（複素数・座標を含むもの） | `expand.rs` の `sequence_head`・`term_value`（項を式として展開する）・`sequence_terms`。README の「数列」 | F0 の脱出時間の規則として読む。**項を展開せず**、規則の式だけを取り出す |
| 軌道・点群・分岐図・階段図 | `equation.rs` の `orbit_line`（678 行の振り分け。`@orbit`・`@orbitpoints`）・`bifurcation_line`、`expand.rs` の `orbit_points`（反復 512 回まで、点だけなら 8,192 回）・`bifurcation_points` | I1 の点群の出し方の手本。分岐図・軌道はそのまま残す |
| 関数の定義（組を返す関数も） | `expand.rs`（M1）。`f(x, y) = (x/2, y/2)` のような組の値も、合成 `f ∘ g` も使える | I1 の IFS の写像、F3 のニュートン法の $f$ |
| 記号微分 | `diff.rs` の `diff(e, var)`（式の木の規則なので、複素数の係数の式にも使える） | F3 の $f'(z)$ |
| 命令列（同じ部分式の共有・定数の畳み込み） | `eval.rs` の `Program`・`Op`（`Const`・`Var`・`Neg`・`Bin`・`Call1`・`Call2`・`CallN`）。`code.real` が偽なら複素数の計算 | F0 の CPU の基準の実装、F1 の GLSL |
| 命令列 → GLSL | `eval/glsl.rs` の `to_glsl`（値・二重数・飾り付きの区間）。**実数だけ**（`code.real` が偽なら「複素数を使う式は GPU の描き方では使えません」）。パラメータは uniform の `uParam` | F1 で複素数の値（`vec2`）の道を足す |
| 2D の画素ごとの材質 | `web/src/lib/gpu2dMaterial.ts`（画素 → 平面の座標を `uQ0`・`uC`・`uDx`・`uDy` で渡す。拡大縮小で作り直さない）、`Viewer.ts` の `gpu2d` の層（2007 行あたり。`this.flat` のときだけ） | F2 の脱出時間の材質・Y1 の敷き詰めの材質の手本 |
| 3D の光線の材質 | `raycastMaterial.ts`（`gl_FragDepth`・光の当て方・格子線）・`raycastGlsl.ts` | I3 のメンガーのスポンジ・マンデルバルブ（距離の見積もりで進む光線）の手本 |
| 複素数のスライダー（平面でドラッグ） | `plot` の引数 `complex_params`、`ComplexPad.svelte`、サンプル「複素平面の点 c, c², 1/c（c をドラッグ）」 | ジュリア集合の $c$、Y0・Y1 の点・円板の自己同型の $a$ |
| 点・線の描画 | `Plot::Points { points, line, .. }`（NaN で線を切る決まり）、`Viewer.ts` の `THREE.Points`（大きさ 3 画素） | I0・I1・Y0・Y2 の出力 |
| サンプルの仕組み | `web/src/lib/samples.ts`（`SAMPLE_GROUPS`。群「数列」にロジスティック写像の分岐図・マンデルブロ集合の縁 $\lvert z_{20}\rvert = 2$ など） | I2 の新しい群「フラクタル」、Y3 の群「双曲幾何」 |
| ⚙ の項目を足す道（手本は曲率の色分け N2） | `types.ts` のビットの定数 → `plot.worker.ts` 137 行の `req.flags & (…)`（**キャッシュの鍵。新しいビットはここに足す**）→ `lib.rs` の `plot` の中、`build` の直後 → `MeshResult` のフィールドと getter → `ExpressionItem.svelte` | I4（次元を測る） |
| 使っているビット | `flags` のビット 0〜9 が使用中（8・9 は `PLOT_PREVIEW`・`PLOT_VALUE_COLOR`）、13（8192）・14（16384）は文書 1、10（1024）は文書 2 が予約 | この文書は **11（2048）** を I4 に使う |
| 数を渡す設定の道 | `lib.rs` の `#[wasm_bindgen] pub fn geodesic_spec(src)`・`field_style(…)`（`plot` の前に呼んで thread_local に入れる。`plot` の 25 個の引数は増やさない） | F2 の脱出半径、I1 の点の数 |

### 1.2 計算エンジンで確かめた今の動き

`core/tests/` に一時的なテストを置き、`plot`（2D は `flat = true`）と `equation::compile` で確かめた（終わったので消した）。
規則は `definitions` に `z_(n+1)=z_(n)^2+x+i*y`、初項は `z0 = 0` のスライダーとして渡した（画面のサンプルと同じ形）。

**漸化式で書いたマンデルブロ集合**（2D、表示範囲 $[-2, 1] \times [-1.5, 1.5]$、細かさ 80）

| 式 | 結果 | 時間 |
|---|---|---|
| $\lvert z_{10}\rvert = 2$・$\lvert z_{20}\rvert = 2$ | 陰関数の曲線（メッシュ）。**GPU の描き方に乗らない**（「複素数を使う式は GPU の描き方では使えません」） | 4.4・5.4 ms |
| $\lvert z_{50}\rvert = 2$ | 頂点 6 個だけ（ほとんど消える。$z_n$ があふれて $\infty$・NaN になる所は零点を探せない） | 9.8 ms |
| $\lvert z_{100}\rvert = 2$ | 頂点 0 個（何も出ない） | 22.6 ms |
| $\lvert z_{19}\rvert < 2$〜$\lvert z_{40}\rvert < 2$ | 不等式の領域（2D）で頂点 0 個（何も出ない。細かさ 200 でも同じ） | 7〜15 ms |
| $\lvert z_{300}\rvert < 2$ | 頂点 5,931 個（あふれた所の境目だけが残る） | 132 ms |
| $\lvert z_{1000}\rvert < 2$ | **計算エンジンのスタックがあふれてテストのプロセスごと落ちた**（項の式を再帰で展開するため） | — |
| 3D の `z = z_(20)`（複素数の色分け）・`z = abs(z_(20))` | 陽関数として描ける | 360〜375 ms |

- 初項に座標を書けない: `w_0 = x + iy`（ニュートン法の図・ジュリア集合の始点）を定義の行に書いても初項にならない（「変数 'w1' はここでは使えません（初項 w_1 を定義してください）」）
- `f^{(3)}(z)` は**累乗** $f(z)^3$（$f(z) = z^2 - 0.75$ で $f^{(3)}(0) = -0.421875 = (-0.75)^3$）。合成のくり返し $f \circ f \circ f$ は `(f∘f∘f)(…)` と書けば描けるが、回数を数で書く方法は無い
- 実数の 2 本の漸化式で書いたマンデルブロ集合（`a_(n+1)=a_(n)^2-b_(n)^2+x`・`b_(n+1)=2*a_(n)*b_(n)+y`、$a_{20}^2 + b_{20}^2 = 4$）は、**1.3 秒かかって描けなかった**（展開した式が大きくなる）
- 点群 `@orbitpoints(a_0,b_0,8192)`（エノン写像）: 81 ms。分岐図 `@bifurcation(F,0.2,2.5,4)`: 6,409 点・2 ms

**画素ごとの CPU の計算の速さの目安**（ネイティブ。WASM はこの 1.5〜2 倍）: $z^2 + c$ を $800 \times 600$ 画素・最大 256 回（合計 2,285 万回）で 80 ms（1 回 3.5 ns）。
命令列（`Program`）の解釈で同じことをすると、上の $\lvert z_{20}\rvert = 2$ の時間から 1 回 40 ns ほど（同じ画素数で 1 秒ほど）。**CPU は基準の実装と予備の道にし、画面は GPU で描く**

**深い拡大**（2D、`y = (x - 1000000)^2`、表示範囲の幅 $10^{-3}$、中心 $x = 10^6$）: 頂点の横の座標が f32 で全部 `1000000.0` になり、曲線が縦の線につぶれる（N9 の問題）。
エンジンの計算（f64）は正しく、頂点を f32 にする所で失う

### 1.3 無いもの

- くり返しを、展開せずにくり返しのまま計算する道（脱出時間・ニュートン法）。複素数の GLSL
- 画素ごとに色を塗る 2D の材質（今の `gpu2dMaterial.ts` は 1 色の線と領域だけ）
- 文字列（L システムの規則）・角度の「度」（`60^\circ`）
- IFS（写像の並びの点群）、よく見るフラクタルの例、3D のフラクタル、次元を測る仕組み
- f64 より細かい表示範囲（中心の座標を高い精度で持つ・摂動法）、頂点の相対座標（N9）
- 双曲幾何の道具（測地線・距離・敷き詰め・アポロニウスのガスケット）

## 2. 全体の決めごと

### 2.1 描き方は 3 つの道のどれかに乗せる

| 道 | 使うもの | 出力 | 書き出し・カーソルの下の点 |
|---|---|---|---|
| **画素ごと（2D の GPU）** | 脱出時間（F2）・ニュートン法（F3）・敷き詰めの塗り（Y1）・深い拡大（K3） | 計算エンジンが GLSL を作り、画面の材質が画素ごとに計算して塗る | 画素の値（反復の回数・どの根か）を、Worker の CPU の基準の実装で 1 点だけ計算して出す |
| **点と線** | L システム（I0）・IFS（I1）・測地線と多角形（Y0）・敷き詰めの辺（Y1）・アポロニウス（Y2） | `Plot::Points`（線は NaN で切る） | 今と同じ |
| **3D の距離の見積もり（GPU の光線）** | メンガーのスポンジ・マンデルバルブ（I3） | 用意した GLSL（式からは作らない） | Worker で 1 本の光線を CPU で計算 |

### 2.2 計算エンジンは「数」を返し、色は画面が付ける

脱出時間は、画素ごとに**なめらかにした反復の回数** $\nu$（実数。脱出しなければ $-1$）を作り、色はそこから画面のシェーダーが付ける。
色の周期・ずれ・内側の色を変えても、計算し直さない（uniform を変えるだけ）。$\nu$ の式（$d$ は写像の次数、$R$ は脱出半径、$n$ は $\lvert z_n\rvert > R$ になった最初の回数）:

$$\nu = n + 1 - \log_d\!\left(\frac{\ln\lvert z_n\rvert}{\ln R}\right)$$

次数 $d$ は、計算エンジンが $\lvert Z\rvert = 10^6$ の 8 点で $\dfrac{\ln\lvert f(Z)\rvert}{\ln\lvert Z\rvert}$ を求め、8 点が $10^{-3}$ 以内でそろい、整数に $10^{-2}$ 以内なら、その整数。
そろわなければ（$e^z + c$ など）$d = 0$ とし、画面は $\nu = n$（整数の回数）で塗る。

### 2.3 くり返しは展開しない。基準の実装を先に作る

- 漸化式の規則 $z_{n+1} = R(z_n, x, y, \text{パラメータ})$ を、**項を展開せず**に取り出す。$z_n$ を 2 つの実数の変数 $u + iv$ に置き換えた式を、変数 $(u, v, x, y)$ の `Program` にする
  （`Program` の変数は実数なので、複素数の変数はこの形で入れる）
- 先に Rust で画素ごとの基準の実装（`core/src/fractal.rs`）を作ってテストし、GLSL はそれを移す。GLSL の結果は `npm run test:gpu` で画素ごとに突き合わせる（12 章の G3・G5 と同じ決まり）
- 基準の実装は、テスト・カーソルの下の点の値・次元を測る（I4）・GLSL に移せない関数を使う式の予備の道（解像度を下げた画像）に使う

### 2.4 実装の土台（全体の作り）

**新しいファイル**

| ファイル | 中身 |
|---|---|
| `core/src/fractal.rs` | 脱出時間・ニュートン法の基準の実装（F0・F3）、次数の見積もり、GLSL の組み立て（F2） |
| `core/src/eval/glsl_complex.rs` | 命令列 → 複素数の値の GLSL（F1） |
| `core/src/lsystem.rs`・`core/src/ifs.rs` | L システム（I0）・IFS（I1） |
| `core/src/boxdim.rs` | ボックス計数の次元・相似次元（I4） |
| `core/src/bigfloat.rs`・`core/src/perturb.rs` | 高い精度の浮動小数点数（K1）、摂動法の基準の実装（K2） |
| `core/src/hyperbolic.rs` | 測地線・距離・角・敷き詰め・アポロニウス（Y0〜Y2） |
| `web/src/lib/fractalMaterial.ts` | 2D の画素ごとの塗りの材質（F2・F3・Y1・K3 で共有） |
| `web/src/lib/deMaterial.ts` | 3D の距離の見積もりの光線（I3） |
| `web/src/lib/deepView.ts` | 深い拡大の表示の状態（中心の文字列・幅の指数）（K1・K4） |
| `core/tests/fractal.rs`・`core/tests/deep_zoom.rs`・`core/tests/hyperbolic.rs` | 物差し |

**データの形（下書き）**

```rust
// fractal.rs
pub enum FractalKind { Escape, Newton, Tiling }
pub struct Fractal {
    pub kind: FractalKind,
    pub glsl: String,              // F1 の複素数の GLSL を中に入れた、決まった名前の関数（2.5）
    pub params: Vec<String>,       // uniform にしたスライダーの名前（G3 と同じ）
    pub values: Vec<f64>,
    pub max_iter: u32,             // 式の N（スライダーなら uniform で変わる）
    pub radius: f64,               // 脱出半径 R（D3）
    pub degree: u32,               // 2.2 の d（0 なら整数で塗る）
    pub roots: Vec<C>,             // ニュートン法の根（F3）
    pub cpu: Option<Raster>,       // GLSL に移せない式の予備の画像（2.3）
}
pub struct Raster { pub w: usize, pub h: usize, pub rect: [f64; 4], pub nu: Vec<f32> }
```

**画面までの道**（12 章の G4 の 2D の層と同じ形）

1. `core/src/equation.rs`: 678 行の振り分けに `"@escape"`・`"@newton"`・`"@tiling"`（→ 新しい `Plot::Fractal(Box<Fractal>)`）、
   `"@lsystem"`・`"@ifs"`・`"@hline"` など（→ 今の `Plot::Points`）、`"@menger"`・`"@mandelbulb"`（→ 新しい `Plot::Distance`）。`parser.rs` 355 行の `OpKind::Func` の名前の一覧にも足す
2. `core/src/lib.rs`: `MeshResult` に `fractal_glsl: String`・`fractal_info: Vec<f64>`（`[種類, max_iter, R, d, 根の数, 根₁ の Re, Im, …]`）・`fractal_params`・`fractal_values`・
   `fractal_raster: Vec<f32>`（予備の画像。無ければ空）と getter。脱出半径などの数は `#[wasm_bindgen] pub fn fractal_style(radius: f64, points: u32)`（`geodesic_spec` と同じ形）
3. `web/src/lib/plot.worker.ts`: 結果に `fractal` を入れる。`fractal_style` の値をキャッシュの鍵（137 行の `base`）に足す
4. `web/src/lib/Viewer.ts`: `gpu2d` の層（2007 行あたり）と同じ形で `fractal` の層（`fractalMaterial.ts`）。2D 表示のときだけ。拡大縮小で作り直さない
5. `web/src/lib/ExpressionItem.svelte`: フラクタルの式の ⚙ に「脱出半径」「色の周期」「色のずれ」「内側の色」。色の 3 つは画面だけの値（共有リンクに入れる）

### 2.5 2D の画素ごとの材質の決まった名前

計算エンジンが作る GLSL は、決まった名前の関数だけを持つ。材質（`fractalMaterial.ts`）は種類ごとのループを持ち、この関数を呼ぶ:

| 種類 | エンジンが作る関数 | 材質のループ |
|---|---|---|
| 脱出時間 | `vec2 fStart(vec2 q)`（初項 $z_0$。`q` は画素の平面の座標）・`vec2 fStep(vec2 z, vec2 q)`（規則） | `z = fStart(q); for n < uMaxIter: if dot(z,z) > R² break; z = fStep(z, q)` → $\nu$ |
| ニュートン法 | `vec2 fStep(vec2 z, vec2 q)`（$z - f/f'$）・根の一覧は uniform | `z = q; for k: z = fStep(z, q); 一番近い根との距離 < ε なら break` → 根の番号と $k$ |
| 敷き詰め | 無し（材質が持つ） | Y1 の折り返し |
| 深い拡大 | `vec2 fDelta(vec2 Z, vec2 d, vec2 e)`（K2 の差の式） | K3 |

## 3. 決めたこと（2026-11-25。全部おすすめの案で決まった）

| # | 内容 | 決まったこと |
|---|---|---|
| D1 | 脱出時間の書き方 | 今の漸化式の行（`z_{n+1}=z_n^2+x+iy`・`z_0=0`）と、新しい行 `\operatorname{escape}\left(z_0,100\right)`（$z_0$ から 100 回まで）。`\operatorname{orbit}\left(z_0,N\right)` と同じ形で、$N$ はスライダーにできる。関数で書く形（`\operatorname{escape}\left(f,N\right)`）は作らない |
| D2 | ジュリア集合・ニュートン法の始点（初項に座標） | 定義の行 `z_0=x+iy` を許す。`escape`・`orbit` から使われるときだけ意味を持ち、行そのものは描かず「初項（座標を使う）」と出す |
| D3 | 脱出半径と色 | 脱出半径 $R$ は既定 256（⚙ で変えられる）。2.2 のなめらかな色は $R$ が大きいほどむらが少ない。回数の数え方は $R = 2$ と少しずれる（README に書く）。色は色相の環を $\nu$ で回す（周期は ⚙。既定 32 回で 1 周）、脱出しない点は黒 |
| D4 | L システムの書き方 | `\operatorname{lsystem}\left(\text{F},\ \text{F=F+F--F+F},\ 60^{\circ},\ n\right)`（初めの文字列・規則・角度・回数）。規則が複数なら 1 つの `\text{}` の中に `,` で並べる。角度はラジアン（今の式と同じ）で、新しく `60^{\circ}` を $60 \cdot \pi/180$ と読む（ほかの式 `\sin 30^{\circ}` でも使える） |
| D5 | IFS の書き方 | 写像を関数で定義し（`f(x,y)=(x/2,y/2)` など）、`\operatorname{ifs}\left(f,g,h\right)`（カオス・ゲームの点群）・`\operatorname{ifs}\left(f,g,h,n\right)`（深さ $n$ の点。$m^n$ 個）。行列で書く形は足さない（関数なら非線形の写像も書ける） |
| D6 | よく見るフラクタルの用意の仕方 | サンプル（L システム・IFS・脱出時間の式で書いた例。式を直して遊べる）。式で書けない 3D の 2 つだけ名前の関数 `\operatorname{menger}\left(n\right)`・`\operatorname{mandelbulb}\left(p,N\right)` |
| D7 | 深い拡大の対象と深さ | 多項式の漸化式だけ（マンデルブロ・$z^d + c$・ジュリア・ほかの多項式。摂動法の差の式（K2）が式で作れるのは多項式だけ）。完了の条件は幅 $10^{-100}$、動くのは $10^{-300}$ まで（より深いと基準の軌道の計算が遅すぎる） |
| D8 | 深い拡大に入る条件と、ほかの式 | 2D 表示で、脱出時間の式があり、表示範囲の幅が $10^{-12}$ より細かくなったら自動で深い拡大に入る（f64 で画素の位置が分からなくなる手前）。その間、フラクタル以外の式は描かず「深い拡大の間は、フラクタルの式だけを描きます」と出す |
| D9 | 深い拡大での反復の回数 | ⚙ の「深さに合わせて増やす」（既定オン）で $N_{\text{実際}} = \max\!\left(N,\ 64\left(1 + \log_2 \dfrac{3}{\text{幅}}\right)\right)$。幅 $10^{-100}$ で約 21,000 回。止めたいときは ⚙ で切る |
| D10 | 双曲平面の模型 | ポアンカレ円板を既定にし、⚙ で上半平面（ケイリー変換 $w = i\dfrac{1+z}{1-z}$）も。点は複素数（スライダーで平面をドラッグ）。計算は全部円板で行い、描く直前に写す |
| D11 | 敷き詰めの書き方 | `\operatorname{tiling}\left(p,q\right)`（正 $p$ 角形が頂点に $q$ 個）。3 つ目の引数に複素数 $a$ を書くと、円板の自己同型 $z \mapsto \dfrac{z - a}{1 - \bar a z}$ で動かす。$\frac1p + \frac1q = \frac12$（平面）・$> \frac12$（球。立体射影で円板に）も同じ書き方で描く |
| D12 | 次元の出し方 | ⚙ の「次元を測る（ボックス計数）」（既定オフ）。オンなら式の下に「次元 ≈ 1.262（ボックス計数。7 段で当てはめ）」。相似変換だけの IFS なら「相似次元 1.585（重なりが無ければ）」も |

## 4. ステップの一覧

| # | 内容 | 前提 | 大きさ | 担当 |
|---|---|---|---|---|
| F0 | 脱出時間の基準の実装（CPU）と書き方 `escape`・初項の座標 | — | 中 | B |
| F1 | 命令列 → 複素数の GLSL | — | 中 | B |
| F2 | 2D の画素ごとの脱出時間の材質・色・⚙ | F0, F1 | 中 | B |
| F3 | ニュートン法の図 `newton` | F2 | 小〜中 | B |
| F4 | マンデルブロ集合の点 $c$ のジュリア集合を小窓に（2026-12-10 に利用者の要望で追加） | F2 | 中 | B |
| F5 | 反復の写像で点の群を動かす（ニュートン法・脱出時間・`iterate`。2026-12-10 に利用者の要望で追加） | F3 | 中 | B |
| F6 | 一般化ニュートン法（緩和係数 $a$・2 変数）と収束で塗る一般の反復 `converge`（2026-12-10 に追加） | F5 | 中 | B |
| F7 | 漸化式の広げ方（組の状態・2 項の漸化式・定義の行を描かない・臨界点の案内。2026-12-10 に追加） | F6 | 中 | B |
| F8 | 色の付け方を増やす（RGB の周期・グラデーション・領域の種類と周期・軌道の罠・内側・縞の平均。2026-12-10 に追加） | F7 | 中 | B |
| I0 | L システム（文字列 `\text{}`・角度の `^\circ` も） | — | 中 | B |
| I1 | IFS（カオス・ゲームと深さ $n$） | — | 小〜中 | B |
| I2 | 用意したフラクタル（サンプルの群「フラクタル」と、再帰の深さのスライダー） | F2, F3, I0, I1, I3 | 小 | C |
| I3 | 3D: メンガーのスポンジ・マンデルバルブ（距離の見積もりの光線） | — | 中 | B |
| I4 | 次元を測る（ボックス計数・相似次元） | I0, I1（F0 があれば脱出時間の境目も） | 小〜中 | B |
| K0 | N9: ふつうのグラフの頂点を相対座標で送る | — | 中 | B |
| K1 | 高い精度の数と、深い拡大の表示の状態 | F2 | 中 | B |
| K2 | 摂動法の基準の実装（CPU）と深さの物差し | K1 | 大 | A |
| K3 | 摂動法を GPU に（指数を分けた数・少しずつ描く） | K2 | 大 | A |
| K4 | 深い拡大の画面（反復の回数・中心の表示・共有リンク・名所） | K3 | 小〜中 | B |
| Y0 | 双曲幾何の道具（測地線・線分・多角形・円・距離・角） | — | 中 | B |
| Y1 | 敷き詰め $\{p, q\}$（画素ごとの塗りと辺の線） | Y0, F2 | 中 | A |
| Y2 | アポロニウスのガスケット | — | 小 | C |
| Y3 | サンプル（群「双曲幾何」）・README | Y0〜Y2 | 小 | C |

**おすすめの順番**: F0 → F1 → F2 → F3 → F4 → F5 → F6 → F7 → F8 → I0 → I1 → I4 → I3 → Y0 → Y1 → Y2 → I2 → Y3 → K1 → K2 → K3 → K4。
**K0（N9）はほかと独立**なので、いつ始めてもよい（文書 5 の性能の改善とも関係しない）。深い拡大（K1〜K4）がいちばん大きく、F2 の材質の上に作るので最後にする。

## 5. ステップごとの指示書

共通の決まり: コメントと README は日本語。`core/` で `cargo test --release`、`web/` で `npm test` と `npm run check` が通ること。
テストのエラーの中身は WASM 以外では読めない（`JsError` を作るとパニックする）ので、計算エンジンの内側の関数（`Result<_, String>` を返すもの）を
テストから呼ぶか、`std::panic::catch_unwind` で成功・失敗を見る。GPU の結果は `npm run test:gpu`（CI では回さない。12 章と同じ）で Rust の結果と比べ、表を PR に貼る。

### F0: 脱出時間の基準の実装と書き方

- **担当**: B（理由: 今の漸化式の仕組みから規則を取り出すだけだが、項を展開する今の道に入らないように注意が要る）
- **平たい説明**（README にも書く）: 平面の点ごとに、同じ規則で何度も計算する。値がどんどん大きくなって飛んでいく点は、何回目で飛んだかで色を付ける。
  いつまでも飛ばない点は黒。マンデルブロ集合は $z_0 = 0$・$z_{n+1} = z_n^2 + c$ で $c = x + iy$ を点ごとに変え、ジュリア集合は $c$ を決めて $z_0 = x + iy$ を点ごとに変える
- **触るファイル**: `core/src/fractal.rs`（新規）、`core/src/expand.rs`（規則の取り出し・初項の座標）、`core/src/equation.rs`（`@escape` の行）、`core/src/parser.rs`（名前）、
  `web/src/lib/latex.ts`（`\operatorname{escape}` → `@escape`）、`core/tests/fractal.rs`（新規）
- **やること**
  1. `@escape(z_0, N)`（D1）: 数列 $z$ の規則と初項を定義から探す。規則は 1 項前だけを使う形（$z_{n+1} = R(z_n, \ldots)$）に限る。2 項前を使う規則・場合分けの規則は
     「escape は z_{n+1} = (z_n の式) の形の漸化式で使えます」
  2. 初項の座標（D2）: 定義の行 `z_0 = x + iy` を、`escape`・`orbit` から使われる初項として受け付ける。その行そのものは描かず、種類の説明に「初項（座標を使う）」
  3. 規則と初項を、$z_n \to u + iv$ に置き換えた式にして、変数 $(u, v, x, y)$ の `Program` にする（2.3）
  4. 画素ごとの計算（基準の実装）: 全部の画素を並べ、`eval_batch` で 1 回ずつ進め、脱出した画素を外す（まだの画素だけを詰めて次の回へ）。2.2 の $\nu$ と次数 $d$
  5. ついでに直す: $z_{1000}$ のような大きな添字の項を式に展開しようとしてスタックがあふれる（1.2）。展開の深さが 500 を超えたら
     「添字が大きすぎます（500 まで。くり返しの図は escape を使ってください）」の誤り
- **実装の土台**

  ```rust
  pub struct EscapeRule { pub step: Program, pub start: Program } // どちらも変数 (u, v, x, y)。パラメータは compile_with で
  pub fn escape_rule(name: &str, defs: &Defs, params: &Params) -> Result<EscapeRule, String>;
  /// 表示範囲 rect = [x0, x1, y0, y1] を w × h 画素に分け、画素の中心で ν を計算する（2.2）
  pub fn escape_raster(rule: &EscapeRule, rect: [f64; 4], w: usize, h: usize, max_iter: u32, radius: f64, degree: u32) -> Raster {
      // active: まだ脱出していない画素の番号。u, v: その画素の z の実部・虚部
      // for n in 0..max_iter {
      //     rule.step.eval_batch(&[&u, &v, &xs, &ys], &mut out);      // 詰めた配列で計算
      //     脱出（|z|² > R²）した画素は ν を書いて外す。NaN・∞ になった画素は「脱出した」とみなす（n で塗る）
      // }
  }
  pub fn degree(step: &Program, params: &Params) -> u32; // 2.2（u + iv = 10^6 e^{iθ}、x = y = 0.1 の 8 点）
  ```

- **やらないこと**: GPU（F2）、深い拡大（K）、周期の検出で内側を速く打ち切ること
- **完了の条件**（`core/tests/fractal.rs`）
  - マンデルブロ集合（$N = 1000$、$R = 2$、$d$ を使わず整数の $n$）: 点 $c = -1$・$-0.1 + 0.1i$・$0.25$ は脱出しない。$c = 0.26$ は $n = 30$、$c = 1$ は $n = 3$
    （$z_1 = 1$、$z_2 = 2$、$z_3 = 5$ で、初めて $\lvert z_n\rvert > 2$。$n$ の数え方を README に書く。どの数もこの計画を書くときに C の短いプログラムで確かめた）
  - $256 \times 256$ 画素の $[-2, 0.5] \times [-1.25, 1.25]$ で、脱出しない画素の数 × 画素の面積が $1.5083 \pm 0.002$（C で数えた値。本当の面積の推定 $1.5066$ より大きいのは、$N = 1000$ 回では脱出しきらない点を含むため。
    $512 \times 512$ でも $1.5102$ で、$N$ を決めた数え方の値に近づく）
  - $d$: $z^2 + c$ で 2、$z^3 + c$ で 3、$z^2 + 0.5z^5 + c$ で 5、$e^z + c$ で 0
  - $800 \times 600$ 画素・$N = 256$ で 2 秒以内（ネイティブ）。$z_{1000}$ の展開が誤りの文になり、落ちない
- **壊してはいけないもの**: 漸化式・`orbit`・`cobweb`・`bifurcation`（`notation.rs` のテストがそのまま通る）、マンデルブロ集合の縁 $\lvert z_{20}\rvert = 2$ のサンプル
- **README**: まだ変えない（F2 で書く）

### F1: 命令列 → 複素数の GLSL

- **担当**: B（理由: G3 の実数の道と同じ作りで、関数の表を足すだけ。ただし主値の取り方（対数・平方根の枝）を Rust とそろえる注意が要る）
- **触るファイル**: `core/src/eval/glsl_complex.rs`（新規）、`core/src/eval/glsl.rs`（共通の部分を使う）、`tools/gpu-g3`（比べるテストに複素数を足す）
- **やること**
  1. `Program::to_glsl_complex(opts) -> Result<String, String>`: 命令列を 1 命令 1 行の `vec2` の GLSL にする（`x` が実部、`y` が虚部）。値だけ（二重数・区間は作らない）
  2. 移す関数の表: 四則、整数の累乗（くり返しの掛け算。指数が 16 以下）、それ以外の累乗（$e^{b \operatorname{Log} a}$）、`exp`・`ln`（主値）・`sqrt`（主値）・`sin`・`cos`・`tan`・`sinh`・`cosh`・`tanh`、
     `conj`・`Re`・`Im`・`abs`・`arg`。実数の値にしか意味の無い関数（`floor`・`mod` など）は、引数の虚部が 0 の所だけ実数として計算する（Rust と同じ）。
     表に無い関数は `Err("… は GPU の描き方では使えません")`（呼び出し側は予備の画像の道へ）
  3. 主値の切れ目: `ln` と `sqrt` の偏角を $(-\pi, \pi]$ にする（Rust の `num_complex` と同じ）。`atan(y, x)` の $x < 0$・$y = \pm 0$ の扱いを Rust と比べるテストを入れる
- **実装の土台**

  ```rust
  // 下請け（使うものだけ前に置く）: vec2 cmul(vec2 a, vec2 b) { return vec2(a.x*b.x - a.y*b.y, a.x*b.y + a.y*b.x); }
  //   vec2 cdiv(vec2 a, vec2 b) { float d = dot(b, b); return vec2(dot(a, b), a.y*b.x - a.x*b.y) / d; }
  //   vec2 cexp(vec2 a) { return exp(a.x) * vec2(cos(a.y), sin(a.y)); }  vec2 clog(vec2 a) { return vec2(log(length(a)), atan(a.y, a.x)); }
  // 命令ごと: Op::Bin(Mul, a, b) → "vec2 r7 = cmul(r3, r5);"、Op::Var(k) → "vec2 r0 = vec2(p[k], 0.0);"（入力は実数の配列）
  pub fn to_glsl_complex(code: &Code, nvars: usize, name: &str, params: &[usize]) -> Result<String, String>;
  ```

- **完了の条件**: `npm run test:gpu` で、1,000 個の乱数の点（$\lvert z\rvert \le 4$）の値が Rust と相対誤差 $10^{-4}$ 以内（`exp`・三角関数は $\lvert z\rvert \le 4$ の範囲で）。
  主値の切れ目のすぐ上・下（虚部 $\pm 10^{-6}$）で、Rust と同じ側の値になる
- **壊してはいけないもの**: 実数の GLSL（`to_glsl`）の出力が 1 文字も変わらない（スナップショットのテスト）

### F2: 2D の画素ごとの脱出時間の材質

- **担当**: B（理由: G4 の 2D の層と同じ形。新しいのは色を塗る材質と ⚙）
- **触るファイル**: `core/src/fractal.rs`（GLSL の組み立て・予備の画像）、`core/src/lib.rs`（`MeshResult`・`fractal_style`）、`web/src/lib/fractalMaterial.ts`（新規）、
  `Viewer.ts`・`plot.worker.ts`・`types.ts`・`ExpressionItem.svelte`、`README.md`
- **やること**
  1. エンジン: F0 の規則と初項を F1 で GLSL にし、2.5 の `fStart`・`fStep` を作る。スライダーは uniform（$c$ を動かしても作り直さない）。
     GLSL に移せない式は、予備の画像（$400 \times 300$。表示範囲が変わるたびに Worker で作り直す）
  2. 材質: 画素の平面の座標 $q$（`gpu2dMaterial.ts` と同じ `uQ0`・`uC`・`uDx`・`uDy`）、ループの回数の上限は uniform（展開させない）。
     $\nu$ から色: $t = \nu / \text{周期} + \text{ずれ}$ の小数部で色相の環（複素数の色分けと同じ色の作り方）、脱出しない点は内側の色（既定は黒）
  3. 画素の中の 4 点の平均（止まっているときだけ。動いている間は 1 点）。重いとき（1 コマが 30 ms を超えた）は、画面を 4 分割して 4 コマで描く（12.6 の 3 と同じ）
  4. ⚙（D3）: 脱出半径（既定 256）・色の周期（既定 32）・色のずれ（0〜1）・内側の色。周期・ずれ・内側の色は計算し直さない
  5. カーソルの下の点: Worker で基準の実装を 1 点だけ計算し、「$n = 37$（$\nu = 36.42$）」または「脱出しない（$N$ 回まで）」
  6. 3D 表示では描かず、「脱出時間の図は 2D 表示で描きます」と出す
- **実装の土台**

  ```glsl
  // fractalMaterial.ts の断片シェーダーの芯（脱出時間）
  vec2 q = uQ0 + (gl_FragCoord.xy - uC).x * uDx + (gl_FragCoord.xy - uC).y * uDy;
  vec2 z = fStart(q); float nu = -1.0;
  for (int n = 0; n < 100000; n++) {
    if (n >= uMaxIter) break;
    float r2 = dot(z, z);
    if (r2 > uR2 || isnan(r2)) { nu = uDegree > 1.0 ? float(n) + 1.0 - log(log(r2) * 0.5 / log(uR)) / log(uDegree) : float(n); break; }
    z = fStep(z, q);
  }
  gl_FragColor = nu < 0.0 ? uInside : palette(fract(nu / uPeriod + uShift));
  ```

- **完了の条件**
  - `npm run test:gpu`: マンデルブロ集合（$N = 256$、$160 \times 120$ 画素）で、GPU の整数の回数 $n$ が基準の実装と同じ画素が 99% 以上（違うのは境目の 32 ビットの丸めだけ）
  - 実機（デスクトップ）で $1920 \times 1080$・$N = 1000$ のマンデルブロ集合が 1 コマ 30 ms 以内。スマートフォンの数字も PR に貼る（判断はしない）
  - $c$ のスライダーを動かしても GLSL を作り直さない（作り直しの回数を数えるテスト）
- **壊してはいけないもの**: 2D の陰関数・不等式の画素ごとの描き方（`gpu2d` の層）、メッシュで描くマンデルブロ集合の縁のサンプル
- **README**: 機能の一覧に「フラクタル（脱出時間）」の段落（F0 の平たい説明、書き方、色の決め方、$R = 256$ で数え方が少しずれること）

### F3: ニュートン法の図

- **担当**: B
- **平たい説明**: 方程式 $f(z) = 0$ の解をニュートン法 $z_{k+1} = z_k - \dfrac{f(z_k)}{f'(z_k)}$ で探すと、始点によってどの解にたどり着くかが変わる。
  始点ごとに、たどり着いた解で色を分け、何回で着いたかで明るさを変える。色の境目がフラクタルになる
- **触るファイル**: `core/src/fractal.rs`、`equation.rs`（`@newton`）、`latex.ts`、`fractalMaterial.ts`、`core/tests/fractal.rs`
- **やること**
  1. `\operatorname{newton}\left(f,N\right)`: $f$ は 1 変数の関数の名前（定義の行 `f(z)=z^3-1`）。$f'$ は `diff.rs` で作る（微分できない関数を含めば、その旨の誤り）
  2. 根を先に求める: 表示範囲の $64 \times 64$ の始点から CPU でニュートン法を 100 回まで回し、$\lvert f\rvert < 10^{-10}$ で止まった点を、距離 $10^{-6}$ でまとめる（16 個まで。超えたら近い順に 16 個）
  3. 材質: $z_0 = q$ から `fStep` をくり返し、どれかの根との距離が $\varepsilon = 10^{-4}$ 未満になったら止める。根の番号で色相（根を偏角の順に並べて色相を等分）、
     回数 $k$ で明るさ（$k$ が大きいほど暗い）。$N$ 回で着かなければ内側の色
  4. 根の位置に小さな点を描く（`Plot::Points` を一緒に返す）
- **完了の条件**: $f(z) = z^3 - 1$ で根が 3 つ（$1$・$e^{\pm 2\pi i/3}$。誤差 $10^{-10}$）。実軸の上の正の始点は全部 $1$ に着く。図が $120^\circ$ 回転で同じ（基準の実装で、
  画素を $120^\circ$ 回した画素と根の番号が対応する割合が 99% 以上）。`npm run test:gpu` で根の番号が基準の実装と 99% 以上同じ
- **README**: 「フラクタル」の段落にニュートン法

### F4: マンデルブロ集合の点 $c$ のジュリア集合を小窓に

2026-12-10 に利用者の要望で足した（「小さい画面で点を動かすと、もう一方の図が変わるもの」）。I2 のサンプル「マンデルブロ集合の点 $c$ とジュリア集合」は、
この小窓を使う形に変える（2 つの式を切り替えて見比べるのではなく、同時に見る）。

- **担当**: B（理由: 新しいのは画面の小窓と点の操作。GLSL は F2 の材質をそのまま使い、$c$ を uniform で渡すだけ）
- **平たい説明**（README にも書く）: マンデルブロ集合は、ジュリア集合の地図。マンデルブロ集合の 1 点 $c$ ごとに、同じ規則 $z_{n+1} = z_n^2 + c$ で
  「$c$ を決めて、初項 $z_0$ を画素ごとに変えた図」（ジュリア集合 $J_c$）がある。$c$ がマンデルブロ集合の中なら $J_c$ はつながった 1 つの形、外なら粉のようにばらばら。
  縁の近くの $c$ では、$J_c$ がその辺りのマンデルブロ集合の模様に似る
- **触るファイル**: `core/src/fractal.rs`（ジュリア集合の版の GLSL・1 点の値）、`web/src/lib/fractalMaterial.ts`、`Viewer.ts`（小窓）、`ExpressionItem.svelte`（⚙ の入り口）、
  `persist.ts`（保存）、`README.md`、`docs/ui-layout.md` の確かめ
- **やること**
  1. 使える行: 初項が座標を使わず（`z_0=0` など）、規則が座標を使う `escape` の行（マンデルブロ集合の形）。規則の座標 $(x, y)$ を $c$ に置き換え、初項を画素の座標にすると、
     ジュリア集合の版になる（GLSL は F2 の `fStep(z, q)` に $q = c$ を渡し、`fStart` の代わりに $z_0 = q_{\text{画素}}$）。初項が座標を使う行（ジュリア集合そのもの）には出さない
  2. ⚙ に「ジュリア集合の小窓」（既定は切）。入れると、2D 表示の右下に小窓（既定 240 × 180 画素の CSS 寸法。高い画素密度ではその倍）を出し、小窓の中に $J_c$ を描く。
     小窓の表示範囲は $[-2, 2] \times [-1.5, 1.5]$ に固定（小窓の中のホイールで拡大縮小・ダブルクリックで戻す）。$N$・脱出半径・色は元の行と同じ
  3. 点 $c$: PC はカーソルの位置（マンデルブロ集合の図の上を動かすと追従）、クリックで固定（もう一度クリックで追従に戻す）。タッチはドラッグで動かし、離した所で固定。
     固定した $c$ は図の上に小さな印で示し、小窓の上に値（$c = -0.745 + 0.113i$）を書く。$c$ は uniform だけで渡し、GLSL を作り直さない
  4. 小窓が右下の目盛り・ボタン・押した点の値の表示と重ならないこと（`docs/ui-layout.md`。小窓を出し入れしても、ほかの部品の位置が動かない）。3D 表示では小窓を出さない
  5. ⚙ の入り切りと固定した $c$ を保存・共有リンクに入れる
- **完了の条件**
  - $c$ を動かしている間、GLSL の作り直しが 0 回（F2 の作り直しの回数のテストと同じ数え方）。小窓の 1 コマが、$N = 1000$ で 2 ms 以内（手元の Chrome、本物の GPU。測った数を 0 章に）
  - 小窓の $J_c$ が、`escape_raster` を初項 $z_0 = $ 画素・規則の座標 $= c$ で計算した基準の画像と、回数の一致 99% 以上（$c = -1$・$-0.123 + 0.745i$・$0.285 + 0.01i$。`test:gpu`）
  - 画面で: マンデルブロ集合の上でカーソルを動かすと小窓が変わる・クリックで固定・保存して開き直すと同じ $c$・小窓を出し入れしても目盛りやボタンが動かない・スマートフォンの幅でドラッグできる
- **壊してはいけないもの**: F2 の図・押した点の回数・⚙ の項目
- **README**: 「フラクタル」の脱出時間の段落に、上の平たい説明と小窓の使い方。**地図になるのは初項が臨界点（$f_c'(z) = 0$ の点）のときだけ**と一言書く（$z^d + c$・トリコーン・バーニング・シップは `z_0=0` で地図になる。$z^2 + cz$ の臨界点は $-\frac{c}{2}$ なので、`z_0=0` では絵は出るが「中なら $J_c$ がつながる」は成り立たない。マルチブロ集合などでも小窓が動くことを完了の条件の画面の確かめに 1 つ足す）

### F5: 反復の写像で点の群を動かす（動きの見せ方）

2026-12-10 に利用者の要望で足した（「ニュートン法の今の見せ方を固定のモードとして、点が実際に解の所へ移っていくのを見られるモードも。GIF のように」「他にも応用できそう」）。
例の GIF: 正方形 $[-1, 1]^2$ の点を、始めの位置の偏角で色相を付けて並べ、反復で動かす。

- **担当**: B（理由: 新しいのは点の群の動きの材質と ⚙ の切り替え。1 回の反復の GLSL は F1・F2 の `fStep` を使い回す）
- **平たい説明**（README にも書く）: 固定の見せ方は「どの根に着くか」を始めの点の場所に塗る。動きの見せ方は、始めの点そのものを並べて、反復のたびに動かす。
  ニュートン法なら点は根へ吸い込まれ、境目の近くの点は大きく跳ぶ（だから境目がフラクタルになる）。$f'(z) \approx 0$ の近くの点は 1 回で遠くへ飛ぶ
- **入れ口は一般の「反復の写像」**: ニュートン法専用にしない。1 回の反復 $z \mapsto g(z)$ と始めの点の群があれば、どの行でも同じ材質で動かす。
  F5 で入れるのは次の 3 つ。ほかは 7 章の「応用」で、後のステップ
  1. ニュートン法の行（F3）: $g(z) = z - f(z)/f'(z)$。⚙ の「見せ方」で **固定**（今の塗り）と **動き** を切り替える
  2. 脱出時間の行（F2）: 規則 $z_{n+1} = \text{rule}(z_n, q)$ を、画素の座標 $q$ を点ごとに固定して動かす（ジュリア集合の形なら点が飛び去る・残る様子、マンデルブロ集合の形なら $z_n$ の動き）
  3. 一般の行 `\operatorname{iterate}\left(g,N\right)`: 定義した複素関数 $g$（`g(z)=z^2-1` など）か、平面の写像 $g(x, y) = (\dots, \dots)$（エノン写像など）を動かす
- **決めたこと（2026-12-10。4 つともおすすめどおりに決定（利用者「おすすめどおりで」））**
  1. 動き方: $z_n \to z_{n+1}$ の間を直線でつなぐ（本当の反復の跳びが見える）。連続のニュートンの流れ $\dot z = -f/f'$ は離散の反復と別の動きなので、後で切り替えとして足す
  2. 色: 始めの位置の偏角（GIF のとおり。どこから来たかが分かる）を既定、行き着く根の色（固定の見せ方と同じ）に切り替えられる。脱出時間と一般の行は偏角だけ
  3. 点の範囲と数: 既定は表示範囲の中の正方形、1 辺 256（約 6.5 万個）。⚙ で範囲（$[a, b] \times [c, d]$。長方形も・表示範囲の外も）と、横・縦の数を自由に変えられる。
     **上限は決めない**（2026-12-10 に利用者が決めた: 既定以外の設定ができるようにし、それで失われる速さは利用者の機械に任せる）。ただし止まらないための守りは入れる:
     100 万点を超えたら欄の下に「重くなることがあります」と一言出す（止めない）。GPU のバッファが取れない・WebGL の文脈が失われたときは、前の数に戻して理由を出す。
     CPU で軌道を前もって計算する道（GLSL に移せない式）も数を減らさず、Worker で計算して「計算中」を出す（画面は止めない）
  4. はみ出す点: 表示範囲の 4 倍の外へ出た点は描かない（戻れば描く）。NaN・無限大になった点は以後描かない
- **触るファイル**: `core/src/fractal.rs`（反復の写像の取り出し `iterate_rule`・1 点の軌道の基準 `iterate_path`）、`equation.rs`（`@iterate`）、`latex.ts`（`\operatorname{iterate}`）、
  `web/src/lib/iterateMaterial.ts`（新規。点の群の材質）、`Viewer.ts`、`ExpressionItem.svelte`（⚙ の見せ方・範囲・色）、`types.ts`・`persist.ts`（保存）、`README.md`、`core/tests/fractal.rs`
- **実装の土台**
  ```ts
  // iterateMaterial.ts: 点 1 つ = 頂点 1 つ（属性は始めの点 z0）。uniform: uT（回数。小数で間をつなぐ）・範囲・色の種類・式のパラメータ
  // 頂点シェーダーで z0 から floor(uT) 回 fStep を回し、もう 1 回で次の点を出して fract(uT) で直線につなぐ。
  // uT を変えるだけで描き直す（材質は作り直さない）。N ≤ 256 なら 6.5 万点 × 256 回でも GPU は 1 コマに収まる見込み（測る）
  ```
  - 回数の $t$ は、行のスライダー（0〜$N$。▶ で再生。既定の速さは 1 回あたり 0.5 秒）。固定の見せ方の $N$ と同じ値を上限にする
  - GLSL に移せない式は、CPU で軌道を前もって計算して（点 × 回数の配列）、頂点の位置を書き換える。点の数は利用者の設定のまま（決めたこと 3。自動では減らさない）
  - 行き着く根の色は、F3 の `newton_roots` の根の番号を CPU で点ごとに前もって求めて属性にする
- **完了の条件**
  - CPU の基準 `iterate_path` と GPU の点の位置が、$t = 0, 1, 2, 5, 10$ で一致（$z^3 - 1$・$z^2 - 1$・エノン写像。差は表示範囲の $10^{-4}$ 以内が 99% 以上。`test:gpu`）
  - $z^3 - 1$ の正方形 $[-1, 1]^2$ の点のうち、$t = N = 40$ で根から $10^{-6}$ 以内にあるものの割合が、固定の見せ方で「着いた」と塗る画素の割合と ±1% で一致
  - $t$ を動かしている間、材質の作り直しが 0 回。1 コマが 6.5 万点・$N = 40$ で 4 ms 以内（手元の Chrome。測った数を 0 章に）
  - 画面で: 固定 ↔ 動きの切り替え・▶ の再生と止める・色の切り替え・範囲の変更・保存して開き直す・切り替えても ⚙ の項目の位置が動かない（`docs/ui-layout.md`）・3D 表示での扱い（説明を出す）
- **壊してはいけないもの**: F2・F3 の固定の見せ方・押した点の値・`orbit` の行
- **README**: ニュートン法と脱出時間の段落に動きの見せ方、`iterate` の段落（`orbit` は 1 つの初項の軌道、`iterate` は範囲いっぱいの初項の群、と並べて書く）

### F6: 一般化ニュートン法と収束の図

2026-12-10 に利用者の要望で足した（参考: 108hassium「ニュートンフラクタルと仲間たち」https://note.com/108hassium/n/n9e0be28a480b ・
「多変数関数のニュートンフラクタル」https://note.com/108hassium/n/nf1edee39c1cb ）。F5 の後（同じファイル）。中の順番は 1 → 2 → 3。

- **担当**: B（理由: 1 と 2 は F3 の根・GLSL の作りの延長。3 は書き方の設計が要るが、根の見つけ方は F3 と同じ）
- **やること**
  1. **緩和係数 $a$**: `\operatorname{newton}\left(f,N,a\right)`（$a$ は省略で 1。複素数・スライダー可）。規則 $z_{n+1} = z_n - a\,\dfrac{f(z_n)}{f'(z_n)}$。$a$ は uniform で渡し、動かしても GLSL を作り直さない。
     式の下に一言: 単根 $r$ では $g'(r) = 1 - a$ なので、$a = 1$ で 2 次の収束、$0 < \lvert 1 - a\rvert < 1$ で誤差が 1 回ごとに $\lvert 1 - a\rvert$ 倍の 1 次の収束（縞が出る）、
     $\lvert 1 - a\rvert \ge 1$ では根が点を引き付けない。$m$ 重根では $g'(r) = 1 - a/m$ で、$a = m$ なら 2 次の収束に戻る（重根の修正ニュートン法）。根を探すときは $a$ を入れた規則で回し、着かなければ「根に着く点がありません（$\lvert 1-a\rvert \ge 1$）」
  2. **2 変数のニュートン法**: `\operatorname{newton}\left(\left(X,Y\right),N,a\right)`（$X(x, y)$・$Y(x, y)$ は定義した 2 変数の関数）。
     $\mathbf{x}_{n+1} = \mathbf{x}_n - a\,J(\mathbf{x}_n)^{-1} \begin{pmatrix} X \\ Y \end{pmatrix}$（$J$ はヤコビ行列。計算エンジンの記号の微分で作る）。$\det J = 0$ の点は着かない点。
     $X = 0$・$Y = 0$ の曲線と根（交点）を重ねる切り替え（⚙。既定は入）。$X + iY$ が正則なら 1 変数の図と同じになる
  3. **収束で塗る一般の反復** `\operatorname{converge}\left(z_0,N\right)`: 漸化式の行（`z_{n+1}=…`。F7 の組の漸化式も）を回し、収束先で塗る（F3 の塗りと同じ。根の代わりに、最後の点を集めて見つけた吸引的な点・周期軌道）。
     Nova（$z - a\frac{f}{f'} + c$）・簡易ニュートン法・ハレー法・ハウスホルダー法・q-ニュートン法・割線法（F7 の 2 項）はこの書き方で書ける（I2 のサンプル）。塗り分けの種類は F8 の 2 を使う
- **完了の条件**
  - 1: $z^3 - 1$ で $a = 1.7$・$0.7 + 0.9i$ の根の番号が CPU の基準と GPU で 99% 以上一致（`test:gpu`）。$a = 2.5$（$\lvert 1-a\rvert = 1.5$）で「根に着く点がありません」。$(z-1)^2(z+1)$ の $z = 1$ への収束の回数が $a = 2$ で $a = 1$ の半分以下
  - 2: $(x^3 - 3xy^2 - 1,\ 3x^2y - y^3)$ の根と塗りが 1 変数の $z^3 - 1$ と 99% 以上一致。$(x^2 + y - 1,\ y^2 - x)$ の根の数が $X = 0$ と $Y = 0$ の交点の数と同じ
  - 3: Nova $z - \frac{z^3-1}{3z^2} - 0.4$ の収束先が CPU と GPU で 99% 以上一致。割線法（F7 の後）で $z^3 - 1$ の根に着く
- **README**: ニュートン法の段落に $a$ と $\lvert 1-a\rvert < 1$ の説明、2 変数、`converge`

### F7: 漸化式の広げ方（組の状態・定義の行・臨界点）

2026-12-10 に利用者の要望で足した（参考: 108hassium の「今週のフラクタル」・「バーニングシップフラクタルと仲間たち」の連載。$(x, y) \mapsto (X + a,\ Y + b)$ の組で書く写像が大きな系列）。F6 の後。

- **担当**: B（理由: 漸化式の読み取りと GLSL の状態を広げる。材質の作りは F2 のまま）
- **2026-12-10 に試した今の動き**: 1 変数の $f(z) + c$（有理関数・共役・符号・絶対値・定義した関数 $B(z)$）は描ける。組の写像は実部・虚部で 1 つの複素数の式に書き直せば描ける。
  `u_{n+1}=…`・`v_{n+1}=…` の 2 本と `\operatorname{escape}\left(u_0,v_0,N\right)` は「escape(z_0, 100) のように…」の誤り。定義の行 `B(z)=…` は図に「$y = B(x)$」の曲線を重ねる
- **やること**
  1. **組の状態**: `\operatorname{escape}\left(u_0,v_0,N\right)`（`converge`・F5 の `iterate` も同じ）。2〜4 本の漸化式を同時に回す（GLSL の状態は `vec4` まで）。脱出の判定は状態のユークリッドの長さ。
     **前の 2 項を使う漸化式**（割線法 $z_{n+1} = z_n - f(z_n)\frac{z_n - z_{n-1}}{f(z_n) - f(z_{n-1})}$）も、内部で $(z_n, z_{n-1})$ の組に直して同じ道で回す（初項は 2 つ: `z_0`・`z_1`）
  2. **定義の行を描かない**: 脱出時間・ニュートン法・収束・`iterate` の行から使われている関数の定義（`f(z)=…`・`B(z)=…`）は、図に曲線を描かない（行の文に「（フラクタルの行で使う定義）」）。
     ほかの行からも使われていれば今までどおり描く。**複素数の値になる定義**（$i$・`Re`・`Im`・`conj`・`arg` や複素数のスライダーを含み、実数の $x$ で値が実数にならないもの）は、
     フラクタルの行から使われていなくても $y = f(x)$ として描かない（2026-12-11 に利用者が決めた）。行の文は「f の定義（複素数の値）」。実数の値の定義（`f(x)=x^2`）は今までどおり描く
     **2 変数の定義**（F6 の 2 変数のニュートン法の `X(x,y)=…`・`Y(x,y)=…`）も同じ: 2D では $z = X(x, y)$ の面が図全体を覆うので、フラクタルの行で使うなら描かない（F6 で見つけた。今は行の色の丸で隠すと見える）
  3. **臨界点の案内**: 脱出時間の行で、規則が $z$ について微分できるなら、臨界点（$\partial_z \text{rule} = 0$ の点。$c$ を含むなら式で、数値なら表示範囲の中心の $c$ で）を求め、
     初項がどれとも違えば「初項が臨界点ではありません。マンデルブロ集合の形の地図にするなら $z_0 = 0$・$z_0 = \frac{c}{2}$ など」と候補を出す（押すと初項の行に入る）。F4 の小窓の注意と同じ考え。臨界点が 2 つ以上あれば全部並べる
- **完了の条件**
  - 1: `u_{n+1}=-|u_n|u_n-v_n^2+x`・`v_{n+1}=2u_nv_n+y` の脱出の回数が、実部・虚部で書き直した 1 本の式と画素ごとに同じ（`test:gpu` と CPU の両方）。割線法で $z^3 - 1$ の根に着く（F6 の 3）
  - 2: `f(z)=z^3-1` と `newton(f,40)` だけの画面で、曲線の線が 0 本。`B(z)=|\operatorname{Re}(z)|+i|\operatorname{Im}(z)|` だけの行も線が 0 本。`f(x)=x^2` だけの行は今までどおり描く。`X(x,y)=x^2+y-1`・`Y(x,y)=y^2-x`・`newton((X,Y),50)` の 2D の画面で面が 0 枚
  - 3: $z^2 + cz$ で候補に $-\frac{c}{2}$、$z^3 - 3z + c$ で $\pm 1$、$\frac{z^6}{6} - 0.8z^5 + z^4 + c$ で $0$ と $2$（重なりの度数つき）
- **README**: 脱出時間の段落に組の書き方・2 項の漸化式・臨界点の案内

### F8: 色の付け方を増やす

2026-12-10 に利用者の要望で足した（「この人のサイトのように、色々な色の表示の仕方もあるみたいだから参考に」）。F7 の後。
参考にしたもの: 108hassium「ミャクミャクジュリア集合」（https://note.com/108hassium/n/n99992bef01e7 。Processing のコードで、脱出の回数の RGB の周期の塗り・軌道の罠・背景の内側）、
「ニュートンフラクタルと仲間たち」（q-ニュートン法の領域の塗り分け: 根ごとの色・別の値への収束は黒・カオスはノイズ・発散は虹色）、
「ジュリア集合の回転対称性」（https://note.com/108hassium/n/ncc3ff8c4263e 。収束先ごとの色・黒は非周期の軌道）、95・「ちょっと珍しい有理関数」（吸引的な周期軌道ごとの色）。
記事の多くは色の決まりを書いていないので、一般に使われる塗り方も足した。

- **担当**: B（理由: 材質の色の部分を増やす。判定は CPU の基準と GPU で同じにする）
- **やること**（⚙ の「色」の選び方に足す。既定は今までどおり）
  1. **脱出の回数の色の写し方**: 今の色相の環に、RGB の周期の塗り（3 つの成分に別の周期。記事のコードの $\mathrm{cr}(t) = \lfloor (t \bmod 256)(256 - t \bmod 256)/65\rfloor$ を $(\mathrm{cr}(k), \mathrm{cr}(2k), \mathrm{cr}(3k))$ に使う形を一般にしたもの）と、
     2〜5 色のグラデーション（色を ⚙ で選ぶ）を足す。対数の目盛り（$\log(1 + \nu)$）の切り替え
  2. **領域の種類で塗り分ける**（収束と発散が混ざる図。F6 の 3・有理関数）: 点ごとに「吸引的な点・周期軌道に収束（どれか・周期 $p$）」「発散」「どちらでもない（$N$ 回で決まらない）」を決め、
     収束は軌道ごとの色＋速さで明るさ、発散は虹色（回数）、決まらないものは黒。周期の見つけ方: 最後の $M$ 回の点で $\lvert z_{n+p} - z_n\rvert < \varepsilon$ となる最小の $p \le 64$。
     軌道の見分けは F3 の根と同じく先に CPU で集める。**周期で塗る**（マンデルブロ集合の内側を、吸い込まれる周期軌道の周期 $p$ で塗る）も選べる（記事の「◯周期」の図）
  3. **軌道の罠**: 点の罠（罠の点 $d$ は ⚙ で入力。既定は記事と同じく「$z_0 = 0$ から十分回した点」）・線の罠（実軸・虚軸）・十字。軌道が罠に最も近づいた距離で色を付ける（帯の数と色は ⚙）
  4. **内側の塗り方**: 単色（今まで）・最後の $\lvert z_N\rvert$・偏角 $\arg z_N$・周期（2 と同じ）
  5. **縞の平均**（stripe average）: $\frac{1}{n}\sum \frac{1}{2}(1 + \sin(s \arg z_k))$ で外側に縞を入れる（$s$ は ⚙）。**偏角で 2 色に分ける**（binary decomposition。外の角度の網目）
  6. **収束の回数だけで塗る**（収束先を分けない。2026-12-11 に利用者が挙げた Nova の図 https://note.com/108hassium/n/n9e0be28a480b の塗り方。画像を見て確かめた）:
     $\lvert z_{n+1} - z_n\rvert < \varepsilon$ になった回数 $n$ をなめらかにした $\nu$（2 次の収束なら $\nu = n - \log_2 \frac{\ln\lvert z_{n+1}-z_n\rvert}{\ln \varepsilon}$、1 次なら比の対数で割る）をグラデーションに写す。
     境目（ジュリア集合）の近くほど回数が多く明るく光り、吸引的な点のすぐ近くは濃い点になる。段の輪郭を薄く残す切り替え（なめらかにしない）も
  7. **配色（色のバリエーション。2026-12-11 に利用者「色のバリエーションはあってほしい」）**: 配色は全部のフラクタルの行で共通の部品にする（脱出時間・ニュートン法の根の色・収束の回数・F5 の点の群・IFS）。
     - **用意した配色を 12 個ほど**: 色相の環（今まで）・淡い青（紺 $\#1f3366$ → 水色 $\#5aa8e0$ → 白 → 淡い黄 $\#f4f7a8$。Nova の図）・炎（黒 → 赤 → 橙 → 黄 → 白）・海（濃紺 → 青緑 → 白）・森（深緑 → 黄緑 → 淡い黄）・
       夕焼け（紫 → 赤 → 橙 → 淡い黄）・金属（黒 → 灰 → 白 → 灰。銀色の照り）・ネオン（黒地に紫・水色・桃）・パステル・白黒・虹・知覚の均一な配色（viridis・magma の形。色覚の多様性に配慮し、明るさが単調に増える）。
       ⚙ では色見本の帯を並べて押して選ぶ（名前の一覧にしない）
     - **自分で作る**: 色の止まり（2 個以上・上限なし。F5 の点の数と同じく、利用者の設定に上限を付けない）を足す・消す・動かす・色を選ぶ。用意した配色から始めて変えられる
     - **写し方の設定**（どの配色にも）: 周期（何回で 1 周）・ずれ・向きを逆に・繰り返し／端で止める・対数の目盛り・なめらか／段（段の数）
     - **領域ごとに別の配色**: 外側（脱出）・内側（脱出しない）・収束（軌道・根ごと）・決まらない点を、それぞれ配色か単色で選べる
     - **自分で作った配色を残す**: ブラウザに保存して、どのグラフでも使える（文書 17 の自分のサンプルの棚と同じ考えで、グラフの保存とは別）。グラフに保存・共有リンクに入れるのは、その行が使っている配色の中身（相手の手元に無くても同じ色で開く）
- **やらないこと**: 記事 71 の「絶対値の適用回数で塗る」は式の中の分岐を数える仕組みが要るので、0 章に案として書くだけ。距離の見積もりで塗る（$d \approx \frac{\lvert z\rvert \ln \lvert z\rvert}{\lvert dz/dc\rvert}$。白地に細い枝）・法線で陰影を付ける（浮き彫り）も、反復に $\frac{dz}{dc}$ を足せば作れるので、0 章に案として書く
- **完了の条件**
  - 各塗り方で、CPU の基準（`escape_raster` を広げた `escape_colors`）と GPU の色が画素ごとに一致（RGB の差 2/255 以内が 99% 以上。`test:gpu`）。色を変えても GLSL の作り直しは「塗り方の種類」を変えたときだけ
  - 2: マンデルブロ集合 $z^2 + c$ の内側で、周期が分かっている成分の中心 $c = 0$（主カージオイド・周期 1）・$c = -1$（左の円・周期 2）・$c = -0.1226 + 0.7449i$（上の大きな芽・周期 3）の周期が正しい。$z^3 - 2z + 2$ のニュートン法で、$0$ の近くの周期 2 の軌道を「別の軌道に収束」として別の色
  - 3: 罠の点を $0$ にした $z^2 + c$ で、罠の距離の最小値が CPU と GPU で一致（$10^{-5}$ 以内）
  - 6・7: Nova $z - \frac{z^3-1}{3z^2} - 0.4$ を「収束の回数」「淡い青」で描いた絵を撮り、0 章に置く（記事の図と見比べる）。$\nu$ が CPU と GPU で 0.01 以内が 99% 以上。
    用意した配色を全部、マンデルブロ集合で 1 枚ずつ撮って 0 章に並べる。配色・写し方を変えても GLSL を作り直さない（配色は 256 色の表を uniform のテクスチャで渡す）。自分で作った配色を保存して別のグラフで使える・共有リンクで同じ色で開く
  - 画面で: ⚙ の色の選び方を切り替えても項目の位置が動かない（`docs/ui-layout.md`）・保存して開き直す
- **README**: 脱出時間の段落に色の選び方の一覧と、参考にした記事

### I0: L システム

- **担当**: B（理由: 新しい文字列の型を構文木に足す。展開の段・名前の判定に影響しないように）
- **平たい説明**: 文字の置き換えをくり返して長い文字列を作り、亀（タートル）が文字の命令どおりに進んで線を引く。
  `F` は前に進んで線を引く、`+`・`-` は向きを変える、`[`・`]` は今の位置と向きを覚える・戻る。コッホ曲線は `F` を `F+F--F+F` に置き換えるのをくり返す
- **触るファイル**: `core/src/parser.rs`（`Expr::Text`）、`web/src/lib/latex.ts`（`\text{…}` を `"…"` に、`^{\circ}` を `*(π/180)` に）、`core/src/lsystem.rs`（新規）、
  `equation.rs`（`@lsystem`）、`core/tests/fractal.rs`
- **やること**
  1. 文字列: `\text{F+F--F+F}` を計算エンジンの `"F+F--F+F"` にする。今の `\text{suchthat}`・`\text{かつ}` などの言葉（`latex.ts` 394 行）は今のまま先に読む。
     文字列は `@lsystem` の引数でだけ使え、ほかの所では「文字列はここでは使えません」
  2. 度: `60^{\circ}`・`60^\circ`・`60°` を `60*(π/180)` に（D4）
  3. `\operatorname{lsystem}\left(\text{初め},\ \text{規則},\ \text{角度},\ n\right)`。規則は `F=F+F--F+F` を `,` で並べる（`X=X+YF+,Y=-FX-Y`）。
     命令: `F`・`G`（進んで線を引く）、`f`（進むだけ）、`+`（左に回る）、`-`（右に回る）、`|`（向きを反対に）、`[`・`]`。ほかの文字（`X`・`Y`）は何もしない
  4. 上限: 文字列の長さが 400 万を超える・線分が 50 万本を超えるなら「L システムの線が多すぎます（n を小さく）」。$n$ は 0〜15 の整数
  5. 出力は 2D の線（`Plot::Points { line: true }`）。全体を表示範囲に合わせず、1 歩の長さ 1 で描く（表示範囲は利用者が決める。サンプルでは表示範囲も設定する）
- **実装の土台**

  ```rust
  pub struct LSystem { pub axiom: String, pub rules: [Option<String>; 128], pub angle: f64 }
  pub fn expand(ls: &LSystem, n: u32, max_len: usize) -> Result<Vec<u8>, String>; // 1 段ずつ置き換え、長さを先に数えて打ち切る
  pub fn turtle(cmds: &[u8], angle: f64, max_segments: usize) -> Result<Vec<[f64; 3]>, String> {
      // 位置 p・向き θ・スタック。連続した F は 1 本の折れ線にまとめ、f・] で NaN を入れて線を切る
  }
  ```

- **完了の条件**: コッホ曲線（`F`、`F=F+F--F+F`、$60^\circ$、$n = 4$）の線分が $4^4 = 256$ 本、両端の距離が $3^4 = 81$（誤差 $10^{-9}$）。
  ドラゴン曲線（`FX`、`X=X+YF+,Y=-FX-Y`、$90^\circ$）の $n = 10$ で線分 $2^{10} = 1024$ 本、自分と重なる線分が無い（同じ線分を 2 回通らない）。
  ヒルベルト曲線（`A`、`A=+BF-AFA-FB+,B=-AF+BFB+FA-`、$90^\circ$）の $n = 5$ で、点が $32 \times 32$ の格子の点を 1 回ずつ通る。
  $n = 15$ のコッホ曲線が誤りの文になり、固まらない（1 秒以内に返る）。`\sin 30^{\circ} = 0.5`（誤差 $10^{-15}$）
- **README**: 「フラクタル」の段落に L システム（命令の表）、「数式の書き方」に `\text{}` と `^{\circ}`

### I1: IFS（写像の並びの点群）

- **担当**: B
- **平たい説明**: 図形を縮める写像を何個か決め、点に写像を次々に当てると、点がある図形の上に集まる。シェルピンスキーの三角形は「3 つの頂点のどれかへ半分だけ近づく」のくり返し
- **触るファイル**: `core/src/ifs.rs`（新規）、`equation.rs`（`@ifs`）、`latex.ts`、`lib.rs`（`fractal_style` の点の数）、`core/tests/fractal.rs`
- **やること**
  1. `\operatorname{ifs}\left(f,g,h\right)`（D5）: 写像は定義した関数（引数 1〜3 個・値も同じ数の組。2D なら $(x, y) \mapsto (x', y')$）。数の違う関数が混ざれば誤り
  2. カオス・ゲーム: 始点は $f$ の不動点の近く（原点から $f$ を 50 回）。初めの 100 点は捨てる。写像の選び方の重みは、各写像のヤコビ行列式の絶対値（原点・$(1,0)$・$(0,1)$ の平均）に比例
     （最小 1%。バーンズリーのシダの茎のように行列式が小さい写像も選ばれる）。乱数は種を固定（同じ式なら同じ絵）。点の数は ⚙（既定 10 万、上限 100 万）
  3. 深さ $n$（`\operatorname{ifs}\left(f,g,h,n\right)`）: 始点の 1 点に全部の写像を $n$ 回当てた $m^n$ 個の点（$m$ は写像の数）。$m^n > 10^6$ なら「点が多すぎます（深さ n を小さく）」
  4. 1 次元（数直線。カントール集合）と 3 次元（シェルピンスキーの四面体）も同じ。1 次元は横の座標に置く
  5. 相似次元の材料（I4 で使う）: 各写像が相似変換か（ヤコビ行列が「定数 × 回転・鏡映」と $10^{-9}$ で一致し、3 点で同じ）と、その縮小率 $r_i$ を一緒に返す
- **実装の土台**

  ```rust
  pub struct Ifs { pub maps: Vec<Vec<Program>>, pub dim: usize } // 写像ごとに成分の Program（変数は x, y, z の先頭 dim 個）
  pub fn chaos_game(ifs: &Ifs, points: usize, seed: u64) -> Vec<[f64; 3]>;
  pub fn level_points(ifs: &Ifs, n: u32) -> Result<Vec<[f64; 3]>, String>; // 1 段ずつ、全部の点に全部の写像を eval_batch
  pub fn similarity_ratios(ifs: &Ifs) -> Option<Vec<f64>>;                 // 全部が相似変換のときだけ
  ```

- **完了の条件**: シェルピンスキーの三角形（3 つの写像 $p \mapsto (p + v_k)/2$）の深さ 6 で 729 点、全部が正しい三角形の 729 個の頂点の位置（誤差 $10^{-12}$）。
  カオス・ゲームの 10 万点が全部、三角形の中（誤差 $10^{-9}$）。同じ式で 2 回描いて点の列がビットまで同じ。10 万点で 100 ms 以内（ネイティブ）
- **README**: 「フラクタル」の段落に IFS

### I2: 用意したフラクタル（サンプルの群「フラクタル」）

- **担当**: C（理由: 式は決まっていて、サンプルと説明が中心）
- **触るファイル**: `web/src/lib/samples.ts`（新しい群「フラクタル」。今の群「数列」のマンデルブロ集合の縁は残す）、`README.md`
- **やること**: サンプル（D6。どれも深さ $n$ の整数刻みのスライダーを付け、表示範囲も設定する）

  | サンプル | 書き方 | $n$ の範囲 |
  |---|---|---|
  | コッホ雪片 | L システム `F--F--F`、`F=F+F--F+F`、$60^\circ$ | 0〜7 |
  | シェルピンスキーの三角形 | IFS 3 つの写像（深さ）と、L システムの矢じり曲線 `F`、`F=G-F-G,G=F+G+F`、$60^\circ$ の 2 つ（線を引く文字は `F`・`G` だけなので、矢じり曲線もこの 2 文字で書く） | 0〜8 |
  | シェルピンスキーのカーペット | IFS 8 つの写像（$1/3$ に縮めて 8 か所へ。深さ） | 0〜5 |
  | カントール集合 | IFS 1 次元 $x \mapsto x/3$・$x \mapsto x/3 + 2/3$（深さ） | 0〜12 |
  | ドラゴン曲線 | L システム（I0 の完了の条件の式） | 0〜16 |
  | ヒルベルト曲線 | L システム（I0 の完了の条件の式） | 0〜8 |
  | バーンズリーのシダ | IFS 4 つのアフィン写像（カオス・ゲーム） | 点の数（⚙） |
  | マンデルブロ集合 | `z_0=0`・`z_{n+1}=z_n^2+x+iy`・`\operatorname{escape}\left(z_0,N\right)` | $N$: 50〜2000 |
  | ジュリア集合（$c$ をドラッグ） | `z_0=x+iy`・`z_{n+1}=z_n^2+c`（$c$ は複素数のスライダー） | 同上 |
  | マンデルブロ集合の点 $c$ とジュリア集合 | マンデルブロ集合の行で ⚙ の「ジュリア集合の小窓」を入れたもの（F4） | — |
  | ニュートン法 $z^3 - 1$ | `f(z)=z^3-1`・`\operatorname{newton}\left(f,N\right)` | $N$: 10〜100 |
  | メンガーのスポンジ | `\operatorname{menger}\left(n\right)`（3D） | 0〜5 |
  | マンデルバルブ | `\operatorname{mandelbulb}\left(p,N\right)`（3D） | $p$: 2〜12 |

- **完了の条件**: 全部のサンプルが描け、スライダーの端で誤りにならない。サンプルを確かめるテストは今は無いので、`core/tests/fractal.rs` に、
  サンプルと同じ式を計算エンジンの文字列（`latex.ts` の変換の結果）で並べ、スライダーの下端・上端で `plot` が成功することを 1 件ずつ確かめる。
  LaTeX → 文字列の変換は `web/src/lib/latex.test.ts` に 1 件ずつ。$n$ の上限で 1 秒以内に描ける
- **README**: 「フラクタル」の段落にサンプルの一覧

### I3: 3D のフラクタル（メンガーのスポンジ・マンデルバルブ）

- **担当**: B（理由: 距離の見積もりの式は決まっている。光線の材質は G5 の作りを使い回せる）
- **平たい説明**: メンガーのスポンジは、立方体を 27 個に分けて真ん中と面の中心の 7 個を抜くのをくり返した立体。マンデルバルブは、マンデルブロ集合の $z^2$ を
  3 次元の「極座標で角度を $p$ 倍・長さを $p$ 乗する」計算に替えたもの
- **触るファイル**: `core/src/fractal.rs`（CPU の距離の見積もり）、`equation.rs`（`@menger`・`@mandelbulb` → `Plot::Distance`）、`web/src/lib/deMaterial.ts`（新規）、`Viewer.ts`、`core/tests/fractal.rs`
- **やること**
  1. 距離の見積もり（式からは作らず、GLSL を用意する）:
     - メンガー: 立方体 $[-1, 1]^3$ の距離と、深さ $n$ 回の「$3$ 倍して $[-1, 1]$ に折り返し、十字の穴の距離を取る」の最大（Quilez の式）。この距離は正確（見積もりでない）
     - マンデルバルブ: $r = \lvert\mathbf z\rvert$、$\theta = \arccos(z_z / r)$、$\varphi = \operatorname{atan2}(z_y, z_x)$、
       $\mathbf z \leftarrow r^p (\sin p\theta \cos p\varphi,\ \sin p\theta \sin p\varphi,\ \cos p\theta) + \mathbf c$、$\mathrm{d}r \leftarrow p\, r^{p-1}\, \mathrm{d}r + 1$ を $N$ 回（$r > 2$ で止める）、
       距離 $\approx \dfrac{1}{2} \dfrac{r \ln r}{\mathrm{d}r}$
  2. 光線: 距離の分だけ進む（球の追跡）。距離が「1 画素の大きさ × 0.5」より小さくなったら当たり。上限 256 歩（動いている間は 64 歩）。法線は距離の中心差分。
     光の当て方・`gl_FragDepth`・表示範囲の箱は `raycastMaterial.ts` と同じ。影の代わりに歩数で暗くする（凹みが見える）
  3. カーソルの下の点・書き出し: CPU で同じ光線を 1 本だけ。書き出し用のメッシュは、メンガーの深さ 3 まで（立方体 8,000 個。内側どうしで接する面を除く）。マンデルバルブは書き出せない（⚙ に理由）
  4. 表示範囲の箱はスポンジ・バルブが収まる大きさを自動で（$[-1.2, 1.2]^3$）
- **完了の条件**: CPU の距離の見積もりで、メンガーの深さ $n$ の体積の推定（$100^3$ 点の中の割合 × 8）が $8 \cdot (20/27)^n$ と 2% 以内（$n = 0〜3$）。
  マンデルバルブ（$p = 8$）の距離が、二分法で求めた本当の表面までの距離の 1 倍以下（見積もりが大きすぎない。表面の近くの 1,000 点）。
  実機（デスクトップ）で $1920 \times 1080$ が 1 コマ 30 ms 以内（メンガー $n = 5$・マンデルバルブ $N = 10$）
- **README**: 「フラクタル」の段落に 3D

### I4: 次元を測る（ボックス計数・相似次元）

- **担当**: B（理由: 当てはめに使う箱の大きさの範囲の選び方で、数が大きくずれる）
- **平たい説明**: 図形を一辺 $\varepsilon$ の箱で覆うのに要る箱の数 $N(\varepsilon)$ が $\varepsilon^{-D}$ のように増えるとき、$D$ が次元。線なら箱を半分にすると数が 2 倍（$D = 1$）、
  面なら 4 倍（$D = 2$）。コッホ曲線は $\frac13$ にすると 4 倍で、$D = \dfrac{\log 4}{\log 3} \approx 1.262$
- **触るファイル**: `core/src/boxdim.rs`（新規）、`lib.rs`（ビット 2048・`MeshResult` の `dimension: Vec<f64>`）、`types.ts`（`PLOT_DIMENSION = 2048`）、`plot.worker.ts`（キャッシュの鍵）、
  `ExpressionItem.svelte`、`core/tests/fractal.rs`
- **やること**
  1. 対象: 点と線（I0・I1・Y2 の出力と、2D の曲線）、脱出時間の境目（基準の実装で $1024 \times 1024$ の画像を作り、隣と「脱出する・しない」が違う画素の中心を点にする）
  2. 箱の大きさ: 図形の外接正方形の一辺 $L$ に対し $\varepsilon_k = L / 2^k$。当てはめに使うのは、$k = 2$ から、箱の数が点の数の $1/4$ を超える手前まで（細かすぎる箱は、点の間隔を数えてしまう）。
     線は点ではなく線分で数える（線分が通る箱を全部数える。線分の長さが箱より長くても抜けない）
  3. $\log N(\varepsilon_k)$ を $\log(1/\varepsilon_k)$ に最小二乗で当てはめた傾きが $D$。段の数が 4 未満なら「細かさが足りません」
  4. 相似次元: I1 で全部の写像が相似変換なら、$\displaystyle\sum_i r_i^{\,s} = 1$ を二分法で解いた $s$（モランの式）。「重なりが無ければ」を必ず添える（重なりは確かめない）
  5. ⚙ の「次元を測る（ボックス計数）」（D12）。結果は式の下に 1 行
- **実装の土台**

  ```rust
  pub struct BoxDim { pub d: f64, pub levels: usize, pub r2: f64, pub eps: (f64, f64) }
  pub fn box_dimension_points(p: &[[f64; 3]], dims: usize) -> Result<BoxDim, String>;
  pub fn box_dimension_segments(p: &[[f64; 3]], dims: usize) -> Result<BoxDim, String>; // NaN で切れた折れ線
  // 箱の番号は (floor((x − x0)/ε), floor((y − y0)/ε)) の組を u64 にまとめて HashSet。線分は、通る箱を DDA でたどる
  pub fn moran(r: &[f64]) -> f64; // Σ r_i^s = 1 を s ∈ [0, 10] で二分法
  ```

- **完了の条件**

  | 図形 | 正しい次元 | 許す誤差 |
  |---|---|---|
  | コッホ曲線 $n = 7$（線分） | $\log 4 / \log 3 = 1.2619$ | $\pm 0.03$ |
  | シェルピンスキーの三角形（カオス・ゲーム 100 万点） | $\log 3 / \log 2 = 1.5850$ | $\pm 0.05$ |
  | シェルピンスキーのカーペット（深さ 5 の点） | $\log 8 / \log 3 = 1.8928$ | $\pm 0.05$ |
  | カントール集合（深さ 12 の点） | $\log 2 / \log 3 = 0.6309$ | $\pm 0.03$ |
  | 円（脱出時間の境目。ジュリア集合 $c = 0$） | 1 | $\pm 0.05$ |
  | アポロニウスのガスケット（Y2、深さ 8） | $1.3057$ | $\pm 0.05$ |
  | ヒルベルト曲線 $n = 7$ | 2 | $\pm 0.05$ |

  相似次元: シェルピンスキーで $\log 3/\log 2$（誤差 $10^{-12}$）、バーンズリーのシダ（相似変換でない）は出さない
- **壊してはいけないもの**: ビット 2048 が立っていないときの結果は今と同じ
- **README**: 「フラクタル」の段落に次元（平たい説明と表）

### K0: N9 — ふつうのグラフの頂点を相対座標で送る

- **担当**: B（理由: 考え方は単純だが、頂点・カメラ・目盛り・切り口・カーソルの下の点・GPU の 1 次式を全部同じ基準にそろえる所を漏らしやすい）
- **目的**: `plan-math-notation.md` 7.3 の N9。中心が大きく幅が小さい表示範囲（1.2 の `y = (x - 1000000)^2`・幅 $10^{-3}$）で、図形がつぶれないようにする。式の計算の桁落ちは対象外
- **触るファイル**: `core/src/lib.rs`（`plot` の初めに基準点を決める・`MeshResult::origin`）、`core/src/mesh.rs` ほか頂点を f32 にする所（`as f32` が `mesh.rs` に 53 か所、`lib.rs` に 23 か所、
  `system.rs`・`field.rs`・`holes.rs`・`coords.rs`・`expand.rs` にも）、`web/src/lib/Viewer.ts`（カメラ・目盛り・切り口・カーソルの下の点）、`gpu2dMaterial.ts`・`raycastMaterial.ts`（1 次式の定数項）
- **やること**
  1. 基準点 $\mathbf o$: 表示範囲の中心 $\mathbf c$ と幅 $w$ で、$\lvert c_k\rvert > 10^3 w_k$ の座標だけ $o_k = c_k$、それ以外は $o_k = 0$。**ふつうの表示範囲では $\mathbf o = \mathbf 0$ で、今と 1 ビットも変わらない**
  2. 頂点を f32 にする所を、全部 `pos32(v, k) = (v - o_k) as f32` に替える（thread_local の基準点。`plot` の初めに入れ、終わりに戻す）
  3. 画面: 図形の群を $\mathbf o$ だけずらして置くのではなく（f32 の行列で同じ桁落ちが起きる）、カメラ・表示範囲の箱・切り口の平面・目盛りの位置を、全部 $\mathbf o$ を引いた座標で持つ。
     目盛りの数字・カーソルの下の点の座標は、f64 で $\mathbf o$ を足して表示する
  4. GPU の描き方（`gpu2d`・光線）: 画素の座標 $q$ から式の座標への 1 次式の定数項に $\mathbf o$ を足す（式の座標そのものは f32 なので、$10^6$ の中心で幅 $10^{-3}$ は GPU の描き方では描けない。
     そのときは自動でメッシュに回し、⚙ に「表示範囲が細かすぎて GPU の描き方では描けません」）
- **完了の条件**: `y = (x - 1000000)^2`（2D・幅 $10^{-3}$）の頂点の横の座標が全部違い、曲線の高さの誤差が幅の $10^{-4}$ 以下。3D の `z = (x - 10^6)^2 + y^2` も同じ。
  中心が 0 の表示範囲で、全部のテスト（`notation.rs`・`shape.rs` ほか）の頂点がビットまで今と同じ。画面: 目盛りの数字が `1000000.0001` のように正しく出る（Playwright の画像で確かめる）
- **README**: 「描画を軽くする工夫」の近くに 1 行（「中心が大きく幅が小さい表示範囲では、表示範囲の中心からの座標で頂点を送る」）

### K1: 高い精度の数と、深い拡大の表示の状態

- **担当**: B（理由: 四則の正しさは乱数のテストで確かめられる。表示の状態は App の作りに沿う）
- **平たい説明**（README の「深い拡大」）: ふつうの数（倍精度）は 16 桁ほどしか持てないので、幅 $10^{-13}$ より細かく拡大すると、隣の画素の座標が同じ数になって絵が崩れる。
  深い拡大では、表示範囲の中心を何百桁の数で持つ
- **文書 7 との関係（2026-11-25 に決定）**: 高い精度の数は自作せず、文書 7（`plan-exact-core.md`）の D1 のとおり **dashu-float の `FBig`** を使う。
  下の `BigFloat` は `FBig` を包む薄い型にしてよい。dashu を入れるのが文書 7 の EX1 より先なら、このステップで入れて WASM の大きさを測る
- **触るファイル**: `core/src/bigfloat.rs`（新規）、`lib.rs`（`deep_move`・`deep_format`）、`web/src/lib/deepView.ts`（新規）、`App.svelte`（2D の表示範囲）、`persist.ts`（共有リンク）、`core/tests/deep_zoom.rs`（新規）
- **やること**
  1. 高い精度の浮動小数点数: 符号・指数（`i64`）・仮数（`u32` の並び。上位から）。足し算・引き算・掛け算・2 乗・比べる・10 進の文字列との変換・f64 への変換（指数を分けた形 $(m, e)$ も）。
     割り算は使わない（多項式の漸化式には要らない）。精度は桁数で決める: 表示範囲の幅 $w$ に対し $\left\lceil \log_2 \dfrac{1}{w} \right\rceil + 64$ ビット
  2. 深い拡大の表示の状態（D8）: 中心の実部・虚部を 10 進の文字列、幅を「仮数 × $10^{\text{指数}}$」で持つ。2D 表示で脱出時間の式があり、幅が $10^{-12}$ より細かくなったら入り、
     $10^{-10}$ より粗くなったら出る（行き来しないよう間を空ける）。移動・拡大は、画面がずらした量（画素 → f64 の幅の何倍か）を `deep_move` に渡して中心の文字列を作り直す
  3. 深い拡大の間は、フラクタル以外の式を描かず、説明を出す（D8）。目盛りは中心からのずれ（「$+3.2 \times 10^{-40}$」）、中心の座標は画面の隅に必要な桁数だけ
  4. 共有リンクに中心の文字列と幅を入れる
  5. この段では、絵はまだ f64 の基準点からの差で描く（F2 の材質。深さは $10^{-13}$ ほどまで）。摂動法は K2・K3
- **実装の土台**

  ```rust
  #[derive(Clone)] pub struct BigFloat { neg: bool, exp: i64, mant: Vec<u32> } // 値 = ±0.mant × 2^exp
  impl BigFloat {
      pub fn parse(s: &str, bits: usize) -> Result<Self, String>; pub fn to_decimal(&self, digits: usize) -> String;
      pub fn add(&self, o: &Self) -> Self; pub fn sub(&self, o: &Self) -> Self; pub fn mul(&self, o: &Self) -> Self; pub fn sqr(&self) -> Self;
      pub fn to_f64(&self) -> f64; pub fn to_fexp(&self) -> (f64, i64); // 仮数 [0.5, 1)・指数
  }
  /// 中心を (dx, dy)（幅を 1 とした f64）だけ動かした中心の文字列。digits は幅から決めた桁数
  #[wasm_bindgen] pub fn deep_move(re: &str, im: &str, width_mant: f64, width_exp: i32, dx: f64, dy: f64) -> Vec<String>;
  ```

- **完了の条件**: 乱数の 1 万組（100〜2,000 ビット）で、四則の結果が「割り算以外の有理数の正確な計算」（テストの中で `u128` の分数か、桁を分けた手計算）と最後のビットまで一致（丸めは切り捨てで統一）。
  10 進の文字列 → 数 → 文字列で、指定した桁まで元に戻る。表示: 幅 $10^{-12}$ を境に入る・出るが、行き来しない（$10^{-11}$ の所で 100 回拡大縮小しても切り替わりは 0 回）。共有リンクで同じ中心に戻る
- **README**: 「深い拡大」の段落（平たい説明・入る条件・ほかの式を描かないこと）

### K2: 摂動法の基準の実装（CPU）と深さの物差し

- **担当**: A（理由: 摂動法は、差の式・基準の軌道の取り替え（リベース）・桁のあふれのどれを間違えても、もっともらしい絵が出て気づきにくい）
- **平たい説明**: 画面の中心の 1 点だけを高い精度で計算し（基準の軌道 $Z_n$）、ほかの画素は「中心の軌道からのずれ $\delta_n$」だけをふつうの精度で計算する。
  ずれは小さいので、ふつうの精度でも桁が足りる
- **触るファイル**: `core/src/perturb.rs`（新規）、`core/src/fractal.rs`（多項式の判定）、`core/tests/deep_zoom.rs`
- **やること**
  1. 多項式の判定（D7）: 規則 $R(z, c)$ を $z$ と $c$（$= x + iy$。ジュリア集合なら $c$ は使わず、ずれは初項に入る）の多項式 $\sum a_{jk} z^j c^k$（係数は複素数の定数。スライダーの値で決まる）に展開する。
     次数は合わせて 16 まで。多項式でなければ「深い拡大は、多項式の漸化式（z_{n+1} = z_n^2 + c など）だけで使えます」で、深い拡大に入らない
  2. 差の式: $\delta_{n+1} = R(Z_n + \delta_n, C + e) - R(Z_n, C) = \sum_{(p, q) \ne (0, 0)} b_{pq}(Z_n)\, \delta_n^{\,p}\, e^{q}$、
     $b_{pq}(Z) = \sum_{j \ge p,\ k \ge q} a_{jk} \binom{j}{p} \binom{k}{q} Z^{j-p} C^{k-q}$。$\delta$ も $e$ も含まない項は**式の上で**消す（引き算で消すと桁が落ちる）。
     マンデルブロ集合なら $\delta_{n+1} = 2 Z_n \delta_n + \delta_n^2 + e$
  3. 基準の軌道: 中心 $C$（K1 の高い精度）で $Z_n$ を計算し、f64 に丸めて並べる。脱出したらそこまで
  4. 画素ごと: $e$ = 画素と中心の差（f64 で足りる。幅の何倍か × 幅）。$\delta_0 = 0$（ジュリア集合は $\delta_0 = e$、$e$ を式から外す）。
     毎回 $z = Z_m + \delta$ を作り、$\lvert z\rvert > R$ なら脱出。**リベース**（Zhuoran 2021）: $\lvert z\rvert < \lvert\delta\rvert$ になったか、$m$ が基準の軌道の終わりに来たら、$\delta \leftarrow z$、$m \leftarrow 0$
  5. 指数を分けた数: 幅が $10^{-290}$ より細かいと $\delta$ が f64 で 0 になるので、$\delta$ と $e$ を「f64 の仮数 + `i64` の指数」で持つ形も作る（ここでは CPU で、K3 の GPU の形を先に確かめる）
  6. 物差し `deep_report`: 下の場所と幅で、$32 \times 32$ 画素の整数の回数 $n$ を、(a) 摂動法と、(b) 全部の画素を高い精度で直接計算したもの（正解）で比べる
- **実装の土台**

  ```rust
  pub struct DeltaPoly { pub terms: Vec<(u32 /* p */, u32 /* q */, Vec<C> /* b_pq の Z の多項式の係数 */)> }
  pub fn delta_poly(rule: &Expr, z: &str, c: &str, center: (C, C) /* C の f64 の近似。係数の計算用 */) -> Result<DeltaPoly, String>;
  pub fn reference_orbit(rule_big: &BigPoly, c: &(BigFloat, BigFloat), z0: &(BigFloat, BigFloat), max_iter: u32, radius: f64) -> Vec<C>;
  pub fn perturb_pixel(orbit: &[C], dp: &DeltaPoly, e: C, julia: bool, max_iter: u32, radius: f64) -> (u32 /* n */, f64 /* ν */, u32 /* リベースの回数 */);
  ```

- **完了の条件**（`core/tests/deep_zoom.rs`）
  - 場所: **ミシュレヴィッチ点** $c = i$（$z$ は $0, i, -1+i, -i, -1+i, \ldots$ と周期に入る）と $c = -2$（集合の左端）を中心にする。この 2 点の周りは、どの深さに拡大しても形が続く。
    適当な点（有名な座標を 30 桁ほどで切ったもの）を深く拡大すると、全部の画素が同じ回数の一色になって比べる意味が無いので使わない。
    画素の格子は半画素ずらす（$c = -2$ で実軸の上の画素を作らない。実軸の上の軌道は脱出せず、正解の計算に桁が要りすぎる）
  - 比べ方: $32 \times 32$ 画素の整数の回数 $n$ を、(a) 摂動法と (b) 全部の画素を高い精度で直接計算したもの（正解）で比べる。(b) の精度は、ビット数を 2 倍にしても
    全部の画素の $n$ が変わらないことを確かめた値を使う。どの場合も、32 × 32 画素の中に違う $n$ が 20 通り以上あること（一色でないこと）を先に確かめる

  | 幅 | $N$ | (a) と (b) で $n$ が同じ画素の割合 |
  |---|---|---|
  | $10^{-10}$ | 10,000 | 99% 以上 |
  | $10^{-30}$ | 10,000 | 99% 以上 |
  | $10^{-100}$ | 10,000 | 99% 以上 |
  | $10^{-300}$（指数を分けた数） | 10,000 | 98% 以上 |

  (a) の時間はどれも 1 秒以内（ネイティブ。基準の軌道を含む）。違う画素は、(b) で回数が $N$ に近いもの（脱出するかどうかの境目）だけであることを、表で PR に貼る。
  リベースを切ると割合が下がる（リベースが効いている証拠）ことも表に入れる。
  ジュリア集合（$c = i$ のジュリア集合を $z = 0$ の近くで拡大）でも、$10^{-30}$ で同じ比べ方をする
- **やらないこと**: 級数近似（SA）・双線形近似（BLA）で回数を飛ばすこと（速くなるが、誤差の管理が別の大きな仕事。K3 の時間が足りなければ、文書 5 の性能の改善で扱う）
- **README**: まだ変えない

### K3: 摂動法を GPU に

- **担当**: A（理由: 32 ビットの GPU で、指数を分けた数と、何コマにも分けて描く状態の受け渡しを正しくするのが難しい）
- **触るファイル**: `core/src/perturb.rs`（GLSL の差の式）、`web/src/lib/fractalMaterial.ts`（深い拡大のループ）、`Viewer.ts`・`plot.worker.ts`（基準の軌道の受け渡し）、`tools/gpu-k3`（比べるテスト。新規）
- **やること**
  1. 基準の軌道は Worker で計算し、浮動小数点のテクスチャ（`RG32F`、$4096 \times \lceil N/4096 \rceil$）で渡す。32 ビットに丸めた $Z_n$ で十分（$Z_n$ は 1 ほどの大きさで、差の式の係数にしか使わない）
  2. 差の式の GLSL（2.5 の `fDelta`）を K2 の `DeltaPoly` から作る
  3. 幅が $10^{-30}$ より粗いときは、$\delta$ と $e$ を `vec2` のまま。細かいときは「`vec2` の仮数 + `int` の指数」（指数を分けた数）にし、毎回、仮数を $[1, 2)$ の大きさにそろえ直す。
     $\lvert\delta\rvert$ が $10^{-30}$ を超えたらふつうの `vec2` に切り替える
  4. 少しずつ描く: 回数が多い（$N > 5000$）ときは、画素ごとの状態（$\delta$・$n$・$m$・指数）を 2 枚の浮動小数点のテクスチャに書き、1 コマで 2,000 回ずつ進める（2 枚を交互に読み書きする）。
     終わった画素から色を付け、まだの画素は前の絵を薄く見せる。進み具合を画面の隅に「深い拡大を計算中 37%」
  5. リベースの回数が 1 画素で 1,000 を超えた画素は、`?debug=1` で赤く塗って数える
- **完了の条件**: `npm run test:gpu` で、K2 の場所と幅（$10^{-300}$ を除く）の $160 \times 120$ 画素で、GPU と K2 の基準の実装の $n$ が同じ画素が 98% 以上（$10^{-30}$ より細かい所は指数を分けた数の道で）。
  実機（デスクトップ）で、幅 $10^{-100}$・$N = 20{,}000$・$1920 \times 1080$ が 10 秒以内に描き終わり、描いている間も 1 コマ 50 ms 以内（操作が固まらない）
- **README**: 「深い拡大」の段落に仕組み（基準の軌道とずれ・リベース）と、深さの目安・時間

### K4: 深い拡大の画面

- **担当**: B
- **触るファイル**: `deepView.ts`・`App.svelte`・`ExpressionItem.svelte`・`samples.ts`・`README.md`
- **やること**
  1. 反復の回数（D9）: ⚙ の「深さに合わせて増やす」（既定オン）
  2. 中心の座標を画面の隅に（必要な桁数。押すと写せる）。共有リンクに中心・幅
  3. 名所のサンプル（群「フラクタル」に「深い拡大」）: ミシュレヴィッチ点 $c = i$ の周りの渦（幅 $10^{-50}$）、$c = -2$ の周り（幅 $10^{-30}$）、
     タツノオトシゴの谷（$-0.7436438870371587 + 0.1318259042053120\,i$ の近く、幅 $10^{-10}$。座標は実装のときに、形の見える深さを確かめて決める）。拡大を再生するスライダー（幅の指数）
  4. 深さの上限（D7）: $10^{-300}$ より細かくしようとしたら止め、「これより深い拡大はできません（10^{-300} まで）」
- **完了の条件**: 名所のサンプルが全部描け、共有リンクで同じ絵に戻る。再生で幅 $10^{0}$ から $10^{-30}$ まで、止まらずに拡大できる（各コマで少しずつ描く）
- **README**: 「深い拡大」の段落に使い方

### Y0: 双曲幾何の道具

- **担当**: B（理由: 式は決まっている。点が直径の上にある・円板の縁にあるときの場合分けに注意）
- **平たい説明**（README の「双曲幾何」）: ポアンカレ円板では、円板の中が無限に広い平面で、縁は無限に遠い。「まっすぐな線」（測地線）は、縁に直角に交わる円の弧（中心を通るなら直径）。
  縁に近いほど同じ長さが短く見える。三角形の角の和は $\pi$（180°）より小さい
- **触るファイル**: `core/src/hyperbolic.rs`（新規）、`equation.rs`（`@hline` など）、`latex.ts`・`parser.rs`（名前）、`core/tests/hyperbolic.rs`（新規）
- **やること**（点は複素数。円板の外の点は誤り「双曲平面の点は |p| < 1 にしてください」）
  1. `\operatorname{hline}\left(p,q\right)`（測地線全体。縁から縁まで）、`\operatorname{hseg}\left(p,q\right)`（線分）、`\operatorname{hpolygon}\left(p_1,\ldots,p_k\right)`（多角形の辺）、
     `\operatorname{hcircle}\left(c,r\right)`（中心 $c$・双曲的な半径 $r$ の円。円板の中ではふつうの円だが、中心がずれる）
  2. `\operatorname{hdist}\left(p,q\right) = 2 \operatorname{artanh}\left\lvert\dfrac{p - q}{1 - \bar p q}\right\rvert`（値）、`\operatorname{hangle}\left(a,b,c\right)`（$b$ での角。2 本の測地線の接線のなす角）
  3. 測地線の作り方: $p$・$q$・$1/\bar p$（$p$ の単位円についての反転）を通る円。$p$・$q$・$0$ がほぼ一直線（行列式 $< 10^{-12}$）なら直径。$p = 0$ なら $q$ を通る直径
  4. 動かす: 円板の自己同型 $\varphi(z) = e^{i\theta} \dfrac{z - a}{1 - \bar a z}$ は、`f(z)=…` と定義すれば今の関数で書ける。点に当てて `\operatorname{hline}\left(f(p),f(q)\right)` と書けば、測地線は測地線に写る（README の例）
  5. 模型（D10）: ⚙ の「双曲平面の模型: 円板・上半平面」。上半平面ではケイリー変換 $w = i\dfrac{1+z}{1-z}$ で写してから描く（点の入力も上半平面の点として読む）
  6. 出力は線（`Plot::Points { line: true }`）。弧は角度 $1^\circ$ ごと、ただし縁の近くは細かく（弧の上の双曲的な長さで等分）
- **実装の土台**

  ```rust
  pub enum Geodesic { Diameter { dir: C }, Arc { center: C, radius: f64 } }
  pub fn geodesic(p: C, q: C) -> Geodesic;
  pub fn dist(p: C, q: C) -> f64;
  pub fn angle(a: C, b: C, c: C) -> f64; // b での接線どうしの角（円の弧なら接線は中心からの半径に垂直）
  pub fn segment_points(p: C, q: C, max_hyp_step: f64) -> Vec<C>;
  pub fn to_upper_half(z: C) -> C; pub fn from_upper_half(w: C) -> C;
  ```

- **完了の条件**: `hdist` が $0$ と $0.5$ で $2 \operatorname{artanh} 0.5 = \ln 3$（誤差 $10^{-14}$）。自己同型で写した 2 点の距離が変わらない（乱数の 1,000 組で $10^{-10}$）。
  測地線の円が単位円と直角に交わる（$\lvert\text{中心}\rvert^2 = 1 + \text{半径}^2$、$10^{-12}$）。三角形の角の和が $\pi$ より小さく、$\pi - (\text{角の和}) = $ 面積と、
  ガウス・ボンネの面積を別の計算（三角形を細かく分けて $\dfrac{4\,dA}{(1 - \lvert z\rvert^2)^2}$ を足す）で確かめ $10^{-4}$ 以内
- **README**: 「双曲幾何」の段落（平たい説明・道具の一覧・自己同型で動かす例）

### Y1: 敷き詰め $\{p, q\}$

- **担当**: A（理由: 鏡映をくり返す画素ごとの計算は、基本の三角形の取り方と、ループの打ち切り・縁の近くの精度を間違えると、見た目では気づきにくい欠けが出る）
- **平たい説明**: 正 $p$ 角形を、どの頂点にも $q$ 枚が集まるように敷き詰める。ふつうの平面では $\{4, 4\}$（正方形）・$\{3, 6\}$・$\{6, 3\}$ しか無いが、
  双曲平面では $\frac1p + \frac1q < \frac12$ ならいつでもできる（$\{7, 3\}$ など）。円板の縁に近いほど小さく見えるが、全部同じ大きさ
- **触るファイル**: `core/src/hyperbolic.rs`（基本の三角形・辺の線・CPU の基準の実装）、`equation.rs`（`@tiling`）、`fractalMaterial.ts`（敷き詰めのループ）、`core/tests/hyperbolic.rs`
- **やること**
  1. 基本の三角形（角 $\pi/p$ が原点、$\pi/q$、$\pi/2$）: 原点を通る 2 本の直線（偏角 $0$ と $\pi/p$）と、中心 $(d, 0)$・半径 $r$ の円
     $$r = \frac{\sin(\pi/p)}{\sqrt{\cos^2(\pi/q) - \sin^2(\pi/p)}}, \qquad d = \frac{\cos(\pi/q)}{\sqrt{\cos^2(\pi/q) - \sin^2(\pi/p)}}$$
     （この計画を書くときに数で確かめた: $\{7,3\}$・$\{4,5\}$・$\{6,4\}$・$\{8,8\}$ で、頂点の角が $\pi/q$、内接円の半径・外接円の半径・辺の半分の長さが下の式と $10^{-15}$ で一致）
  2. 画素ごと（材質）: 画素の点 $z$ を、3 本の鏡（2 本の直線と円）の外側にあれば鏡に映す、をくり返して基本の三角形に入れる（上限 200 回）。映した回数の偶奇で 2 色の市松模様、
     辺（円の鏡からの距離が 1 画素の大きさより近い）に線。距離は、映した先での距離に、映したときの縮み（反転の微分の大きさ）を掛けて画素の大きさに直す
  3. 平面・球（D11）: $\frac1p + \frac1q = \frac12$ なら円の鏡を直線に、$> \frac12$ なら球の基本の三角形を立体射影で円板に写したもの（円の鏡の中心と半径の式の符号が変わる）。同じループで描く
  4. 動かす: 3 つ目の引数 $a$（複素数のスライダー）。画素の点に $\varphi_a^{-1}$ を当ててから折り返す
  5. 辺の線（`Plot::Points`）: 書き出し・3D 表示用に、多角形を幅優先で広げ（双曲的な距離が原点から 5 以内、または 2,000 枚まで）、辺を Y0 の線分で返す
  6. 模型の ⚙（Y0 の上半平面）も効く
- **完了の条件**: CPU の基準の実装で、
  - 辺の長さ: 幅優先で作った全部の辺の双曲的な長さ $\ell$ が $\cosh(\ell/2) = \dfrac{\cos(\pi/p)}{\sin(\pi/q)}$ と $10^{-9}$ で一致（$\{7, 3\}$・$\{4, 5\}$・$\{5, 4\}$・$\{8, 8\}$）
  - 頂点の角: どの頂点にも $q$ 枚が集まり、角の和が $2\pi$（$10^{-9}$）
  - 乱数の 1 万点（$\lvert z\rvert < 0.99$）が、上限の回数の中で全部、基本の三角形に入る
  - `npm run test:gpu` で、$\{7, 3\}$ の市松模様の色が基準の実装と 99% 以上同じ（$\lvert z\rvert < 0.95$ の画素）
- **README**: 「双曲幾何」の段落に敷き詰め

### Y2: アポロニウスのガスケット

- **担当**: C（理由: デカルトの円の定理の式で決まる）
- **平たい説明**: 互いに接する 3 つの円の隙間に、3 つ全部に接する円を入れる。できた新しい隙間にまた円を入れる、をくり返す
- **触るファイル**: `core/src/hyperbolic.rs`（または `fractal.rs`）、`equation.rs`（`@apollonius`）、`core/tests/hyperbolic.rs`
- **やること**
  1. `\operatorname{apollonius}\left(n\right)`（外の円の曲率 $-1$、内の円 $2, 2, 3$ の、曲率が全部整数になる例）と、`\operatorname{apollonius}\left(k_1,k_2,k_3,n\right)`（外の円の曲率 $k_1 < 0$ と、内の 2 つ）
  2. デカルトの円の定理: 曲率 $k_4 = k_1 + k_2 + k_3 \pm 2\sqrt{k_1 k_2 + k_2 k_3 + k_3 k_1}$、中心（複素数）$z_4 = \dfrac{z_1 k_1 + z_2 k_2 + z_3 k_3 \pm 2\sqrt{k_1 k_2 z_1 z_2 + k_2 k_3 z_2 z_3 + k_3 k_1 z_3 z_1}}{k_4}$。
     ± のうち、すでにある円でない方。新しい円ごとに 3 つの新しい隙間（深さ $n$ まで。半径が表示範囲の幅の $10^{-4}$ より小さい円は止める）
  3. 出力は円の線（`Plot::Points`。円ごとに半径に応じた点の数、最低 16）。円が 10 万個を超えたら「円が多すぎます（n を小さく）」
- **完了の条件**: $(-1, 2, 2, 3)$ で、深さ 1 で増える円の曲率が $\{3, 6, 6, 15\}$、深さ 6 まで全部の曲率が整数（$10^{-9}$）、円の数が深さ $n$ で $2 + 2 \cdot 3^n$。
  隣どうしの円が接している（中心の距離と半径の和・差の差 $10^{-9}$）。I4 の次元が $1.3057 \pm 0.05$
- **README**: 「フラクタル」の段落にアポロニウスのガスケット（双曲幾何とのつながり: メビウス変換で写しても同じ形の仲間になる）

### Y3: サンプルと README（双曲幾何）

- **担当**: C
- **触るファイル**: `web/src/lib/samples.ts`（新しい群「双曲幾何」）、`README.md`
- **単位円（上半平面では実軸）**: Y0 の描く行は境の円を自動で描かない（行を重ねると同じ円が何本も重なるため）。Y3 のサンプルには、境の円の行（`x^2+y^2=1`）を入れておく（2026-12-11 に利用者が決めた）
- **やること**: サンプル（どれも 2D 表示）
  - 円板の中の三角形（3 点をドラッグ。角の和と面積 $\pi - (\text{角の和})$ を式の下に）
  - 自己同型で動かす（$a$ をドラッグすると、測地線の格子が流れる）
  - 敷き詰め $\{7, 3\}$・$\{4, 5\}$・$\{6, 4\}$（$a$ で動かす）、平面の $\{4, 4\}$・球の $\{3, 5\}$（正二十面体を立体射影）
  - $\{8, 8\}$ の敷き詰めと、穴 2 個のトーラスの基本の八角形（文書 1 の U1 の `\operatorname{surface}\left(aba^{-1}b^{-1}cdc^{-1}d^{-1}\right)` と並べる。U1 が無ければ八角形だけ）
  - 上半平面の模型
  - アポロニウスのガスケット
- **完了の条件**: 全部のサンプルが描け、スライダーの端で誤りにならない（I2 と同じく、`core/tests/hyperbolic.rs` と `latex.test.ts` に 1 件ずつ）
- **README**: 「双曲幾何」の段落にサンプルの一覧

## 6. 危ない所

- **F2 の 32 ビットの精度**: GPU は f32 なので、幅 $10^{-5}$ ほどからマンデルブロ集合の画素の座標が粗くなる（f64 の基準の実装と違う絵）。K1 の深い拡大に入る幅（$10^{-12}$）との間は、
  画素の座標を「f32 の基準点 + f32 のずれ」の 2 つに分けて渡して延ばす（df64 と同じ考え）。それでも足りなければ、深い拡大に入る幅を $10^{-5}$ に上げる（K2 の摂動法は浅くても正しい）
- **F0 の展開の道との混同**: `escape` の規則を、今の数列の展開（`term_value`）で $z_N$ にしてしまうと、1.2 のとおり遅く、深いとスタックがあふれる。規則の式だけを取り出す
- **K2 のもっともらしい間違い**: 摂動法の誤り（リベース漏れ・差の式の桁落ち）は「少し違うがきれいな絵」になる。必ず直接計算の正解（K2 の物差し）と比べ、割合を PR に貼る
- **K3 の GPU が止まる**: 回数の多い画素が 1 コマに入りきらないと、ブラウザが WebGL の文脈を失う。1 コマの回数の上限（2,000 回）を守り、文脈を失ったら上限を半分にして描き直す
- **I0・I1 の数の爆発**: L システムは段ごとに長さが何倍にもなり、IFS の深さは $m^n$ 個になる。作る前に数を数えて打ち切る（固まらない）
- **Y1 の縁の近く**: $\lvert z\rvert \to 1$ で、鏡映の回数が増え、32 ビットで $1 - \lvert z\rvert$ の桁が落ちる。上限の回数で止まった画素は縁の色（灰色）にし、欠けを黒い穴にしない
- **I4 の次元の数字の信じすぎ**: ボックス計数は、当てはめる箱の大きさの範囲で数が変わる。「≈」と段の数を必ず出し、README に「目安」と書く

## 7. ほかの計画との関係

| 計画 | 関係 |
|---|---|
| `plan-math-notation.md` 7.3 の N9 | この文書の K0 で置き換える |
| `plan-hard-tasks.md` 12 章（G 系） | F1 は G3 の GLSL の作りに複素数を足す。F2・Y1 の材質は G4 の 2D の層と同じ形。I3 の光線は G5 の材質の見た目を使い回す |
| 文書 1（`plan-riemann-topology.md`） | Y3 の $\{8, 8\}$ のサンプルは、U1 の `surface` の分類（穴 2 個のトーラス）と並べる。双曲平面の敷き詰めは、種数 2 以上の曲面の見せ方につながる |
| 文書 4（そのほかの見せ方） | 等角写像の格子の変形は、Y0 の自己同型（メビウス変換）の例と重なる。常微分方程式の吸引域は、F2 の画素ごとの材質（色を塗る 2D の層）を使える |
| 文書 5（性能の改善） | K3 の速さが足りなければ、級数近似・双線形近似（BLA）を文書 5 で扱う。F0 の命令列の解釈の速さは Q5（JIT）・Q6（SIMD）が効く |
| 数列（README）の `orbit`・`bifurcation`・`cobweb` | そのまま残す。F0 の初項の座標（D2）は `orbit` からも使える |
| F5 の応用（後のステップ。2026-12-10 に書き留めた） | 反復の写像で点の群を動かす材質は、ほかにも使える: IFS（I1）の写像を 1 回ずつ当てて点が引き付け集合に寄る様子、文書 14 の線形写像を繰り返す（固有ベクトルの向きへ寄る）、漸化式の `orbit` の初項を範囲に広げる、ロジスティック写像などの実数の写像（数直線の点の群）、勾配法（$z \mapsto z - \eta \nabla f$）。ベクトル場の流れ（文書 4 の流れの絵）は連続の流れなので別の道 |
