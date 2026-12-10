# 計画: フラクタル・深い拡大・双曲幾何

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

**おすすめの順番**: F0 → F1 → F2 → F3 → F4 → I0 → I1 → I4 → I3 → Y0 → Y1 → Y2 → I2 → Y3 → K1 → K2 → K3 → K4。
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
