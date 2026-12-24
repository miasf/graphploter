# 計画: 軌跡の問題と、複素積分

> この文書の群・欄の名前は、2026-12-25 の分け直しの前のもの。今の欄は [文書 38](plan-sample-regroup.md) の「5. 旧い欄と新しい欄の対応」で引く

軌跡の問題（動く点がえがく図形・条件をみたす点の集合・包絡線・通過領域）と、複素積分（$\oint_C f(z)\,dz$・留数）を、
ほかの計画と同じ形の指示書にまとめる。実装担当には 1 ステップずつ（1 ステップ = 1 PR）渡す。
ステップの名前は、軌跡が **L0〜L7**、複素積分が **Z0〜Z5**（`plan-hard-tasks.md` の S・G・H、`plan-math-notation.md` の M・N と重ならないように）。
点を押す・ドラッグする **N4**（`plan-math-notation.md` 7.3 の N4 の残り）も、軌跡の L2 と一緒にこの文書で扱う。

各ステップの「担当」は `docs/agent-tiers.md` の段階。各ステップの「実装の土台」は、関数の形・データの形・処理の流れの下書き。
**土台は出発点で、命令ではない**。コードを読んで合わない所があれば直してよく、そのときは 0 章の表に「計画との違い」を書く。
（担当・N4・実装の土台は、2026-11-25 に文書 6（`docs/plan-roadmap.md`）として足した）

## 0. 進み具合（実装の記録）

| ステップ | 状態 | メモ（計画との違い） |
|---|---|---|
| L0 | 済み（2026-12-01） | `core/tests/locus.rs`。表の 7 行（通過領域の行は、境目の正解を L6 のテストの説明に書いた）を `Case` にし、今描ける 1・3・4 行目を確かめる。計画との違い: (1) 曲線のずれの目安は計画の $10^{-9}$ ではなく、頂点が f32 なので**表示範囲の幅の $10^{-6}$**（媒介変数の曲線）。陰関数の描き方で描く行（L3）は、今の陰関数の精度に合わせて $10^{-4}$。(2) 見落としは頂点までの距離で測るので $5 \times 10^{-3}$（陰関数は頂点が粗いので $1.5 \times 10^{-2}$）。(3) `same_poly` は係数を読む代わりに、決まった 24 点の値の比が一定かで比べる（定数倍は同じ）。方程式・除く所・通過領域のテスト（L4〜L6）は、画面への道（getter）ができてから中身を書く |
| L1 | 済み（2026-12-01） | `core/src/expand/geometry.rs`（`call`・`mid`・`divide`・`foot`・`reflect_line`・`rotate`・`meet`・`circumcenter`（3 次元は 3 点の平面の中）・`incenter`・`orthocenter`・`angle3`）、`parser.rs` の `op_kind`、`expand.rs`（`Expr::Op` の分岐）、`latex.ts`（`GEOMETRY_FUNCTIONS`）、`calcKeys.ts`（「行列」タブの最後の段）。計画との違い: (1) `mid` と打つと m·i·d と読まれるので、関数の呼び出しではなく**演算子** `@mid(A, B)`（`\operatorname{mid}` → `@mid`）にした。(2) 利用者の定義が先（`{mid}(x) = …` を定義すれば `@mid(…)` もそちらを使う）。(3) `\angle APB`（大文字 3 つ）を `@angle(A,P,B)` に写す（L3 のため。2 つのベクトルの `\angle(u, v)` は今のまま）。手で書いた式との一致は $10^{-12}$（`geometry_functions_match_hand_formulas`） |
| L2 | 済み（2026-12-04、コミット ea1f917） | `core/src/locus.rs`（`locus_line`・作図の点と線分を定義の式の木から集める `Walk`）、`equation.rs`（`Plot::Locus` と `@locus` の振り分け）、`lib.rs`（`locus_built`、`MeshResult` の `locus_now`・`locus_named`・`locus_names`・`locus_segments`・`construction`・`locus_ts`）、`mesh.rs`（`parametric_curve_nd_ts`）、`Viewer.ts`（今の点・作図の点と線・`recordParamTrail`）、`locusTrail.ts`（残像の点の列と薄さの段）、`ExpressionItem.svelte`（⚙ の「残像」「残像を消す」「作図の線」）。計画との違い: (1) `Plot::Locus` は中に `Plot::Curve` を持たず、曲線の成分の `sets` を直接持つ（範囲を引数で上書きするため、`build` の頭で自分で曲線を作る）。(2) 作図の点・今の点は、スライダーが無ければ範囲の始めの値で描く（今の点だけはスライダーがあるときだけ）。(3) 残像の記録は `paramsChanged` の所ではなく、描き直しの結果が届いた所（今の点は計算エンジンが出すので）。今の点に媒介変数の値を 4 つ目として付け、同じ値なら足さない（ほかのスライダーだけ動いたとき）。回転・表示する軸・2D/3D が変わったら残像は初めから（記録の鍵）。(4) ⚙ の「残像」「作図の線」は既定でオン（消したときだけ保存）。`foot`・`reflect(P,A,B)` は AB だけを結ぶ（足や対称点は名前が無いので）。(5) `(A+P)/2` と書いた定義では作図の点だけで、線分は無い（線分は図形の関数と 2 点の差からだけ決める） |
| N4 | 済み（2026-12-04、コミット bd176a3） | `core/src/pick.rs`（`onto`: 陰関数は `newton_onto_in`、媒介変数の曲線・軌跡は 256 点の格子 → ニュートン法、曲面は 32 × 32 → ガウス・ニュートン法。2D の投影（縦の座標を使う陰関数）は寄せない）、`core/src/locus.rs`（`handles_of`・`encode_handles`）、`lib.rs`（`pick_onto`・`pick_vars`・`drag_handles`）、`web/src/lib/dragPoints.ts`（`valuesFor`・`decodeHandles`・`odeFieldHandle`）、`evalExpr.ts`（`pickOnto`・`dragHandleData`）、`Viewer.ts`（取っ手の輪・当たり判定・`onDragHandle`）、`App.svelte`（`handlePick` で陽関数の道の前に `pick_onto`、`refreshHandles`・`dragHandle`、`isCoarse` に `draggingHandle`）、`core/tests/pick.rs`・`dragPoints.test.ts`。計画との違い: (1) 取っ手は `MeshResult` の `handles` ではなく、画面のスレッドの WASM（`drag_handles`）で、描き直しの結果が届くたび・スライダーが増えたときに求める（スライダーの範囲を計算担当へ送らずに済み、キャッシュの鍵も変えない。1 点の計算で軽い）。(2) 常微分方程式の初期値の「欄」の取っ手は、欄の文字と状態の名前から画面側（`odeFieldHandle`）で作る（欄が数だけか空のとき・回していない画面だけ）。**測地線の始点の欄のドラッグはまだ**（始点が (u, v) の曲面では画面の点から欄への写しが要る。debug-log）。(3) 曲線に沿う点の枝の選び方: 今の値の前後 1/8 の中の一番近い点が、全体で一番近い点より 2 画素以上遠くなければそちら（計画の「2 画素以内ならそちら」を含む。カーソルが曲線から少し外れても交点で飛ばない）。(4) 取っ手の輪は 2D・3D とも画面の大きさ一定の平らな円（式の色の 15 px の丸に白い縁。深さを比べず手前に描く）。動かさずに離したら、押したことにする（札）。(5) 動かせない点の札は、パラメータが 4 つ以上でも同じ文。押した点の媒介変数の値は `pickNum`（6 桁）。(6) 定義の行の点（`P=(\cos t,\sin t)`・`M=\operatorname{mid}(A,P)`）も、スライダー 1 つで決まれば曲線に沿って動く（軌跡の図では P・M・今の点の 3 つが動かせる）。(7) 50 ms の条件は `core/tests/pick.rs` の `drag_update_is_fast`（取っ手と粗い描画）と画面（pointermove から今の点が届くまで、中央値 41 ms）で確かめた |
| L3 | 済み（2026-12-01） | `equation.rs` の `named_point_set`（`compile_formula` の最初）。点の名前が座標・媒介変数・パラメータ・定義のどれでもなければ、条件の中の定義した点の成分の数で $(x, y)$ か $(x, y, z)$ に置き換える。$\angle APB = \frac{\pi}{2}$ は内積 0 に直す（右辺は数値で $\frac{\pi}{2}$ と比べる）。アポロニウスの円と、∠APB = π/2 の単位円を確かめた。除く所（$P \ne A, B$）は L5 の後 |
| L4 | 済み（2026-12-05、コミット 357181b） | `core/src/eliminate.rs`（新規。`rationalize`: 点の成分を 1 文字 $u$ の有理関数に、`ideal`・`reduced_basis` で消去、`map_degree`・`vanishes_exactly`・`by_coefficients`・`fits_points` で確かめ、`equation_of`・`alt_form` で LaTeX と読みやすい形、`recall`・`remember` で覚えた答え）、`groebner.rs`（変数の数を const generic の `N` に、`reduced_basis`・`Limits`）、`locus.rs`（`Locus` の `exprs`・`consts`、`point_items_given`）、`lib.rs`（ビット 4096 の `FLAG_LOCUS_EQUATION`、`LocusEquation`、getter の `locus_equation_state`・`locus_equation`・`locus_equation_text`・`locus_equation_note`）、`types.ts`・`persist.ts`・`plot.worker.ts`・`App.svelte`・`ExpressionItem.svelte`（式の下の「軌跡の方程式」と、⚙ の「方程式を求める」）、`core/tests/locus.rs`・`bench.rs`、README。計画との違い: (1) D1 の `bigint.rs` は作らない（EX12 から `dashu` の多倍長の整数・有理数を使っていて、交点の計算も同じ）。(2) `groebner.rs` の単項式は `[u16; 4]` ではなく const generic の `[u16; N]`（交点は $N = 3$、消去は $w, u, x, y, z$ の $N = 5$）。打ち切りは手間（`Budget`）・基底の長さ・時計（組ごと）。(3) ラビノビッチの変数 $w$ は、分母が定数でないときだけ $w \cdot \operatorname{lcm}(Q_k) - 1$ を 1 つ。(4) **2 変数の因数分解はしない**: 分母が 0 の所を除いたイデアルは素なので、消去の結果は既約。余分な因子・重なりは、厳密な代入（$u$ の有理関数として 0）と次数 $(\deg_x f, \deg_y f) = (\deg Y / k, \deg X / k)$（$k$ は写像の次数 $[\mathbb{Q}(u) : \mathbb{Q}(X, Y)]$）で見つけ、合わなければその次数の箱の未定係数で作り直す（余分な因子を捨てるのと同じ）。さらに元の式（三角関数のまま）の曲線の 48 点を代入して相対 $10^{-9}$ 以内を確かめる。(5) 三角関数は周波数の最大公約数 $g$ で $\theta = g t$ とし、$(1 + i s)^{2k} / (1 + s^2)^k$ で $\cos k\theta$・$\sin k\theta$ にする（倍角の公式を別に使わない）。位相は $\frac{\pi}{2}$ の整数倍まで。$e^{at}$・$\cosh$・$\sinh$・$\tanh$ も $u = e^{gt}$ で方程式にする（計画では諦める式）。(6) ビット 4096 は ⚙ がオンの軌跡の行ならいつも立て、動かしている間（ビット 0）は覚えた答え（式と値で 16 個）だけを引く。無ければ「まだ」（状態 3）で、画面は前の答えを薄く出したまま（▶ で $t$ を動かしても方程式は消えない）。(7) 方程式は `@locus` の行だけ（L0 の表の 1・3・4 行目は `@locus` の形でテストした）。(8) 読みやすい形は円の平方完成のほか、楕円・双曲線の標準形、$y = \dots$・$x = \dots$。空間の曲線は連立（`,\quad` で区切る）。(9) スライダーの値は、有限桁の小数 → 分母 $10^4$ までの分数 → 元に戻る一番短い小数の表記、の順で分数にする。15 桁以上の小数（▶ の後の `1.0750500000000003`・`2.8784999999940437`）は足し算の誤差とみて、11 桁に丸めて 9 桁以下になる小数（1.07505）か、分母 $10^4$ までの分数を先に使う（近いものが無い 17 桁の値も方程式になるが、係数は大きい）。(10) 時間（`bench.rs` の `bench_elimination`、ネイティブ）: L0 の 1 行目 0.17 ms・5 行目 0.06 ms・アステロイド 9.9 ms・リサージュ 3:2 33 ms、7:11 は 0.46 秒で諦める（Chrome の計算担当では 1.1〜1.2 秒。基底の計算は組ごと・簡約の 32 回ごとに時計を見る）。交点（新しい `bench_algebra`）は 0.013・0.004・108・29・0.83 ms（変える前 0.013・0.004・146・44・0.85 ms） |
| L5 | 済み（2026-12-05、コミット bc43b2c） | `core/src/eliminate/excluded.rs`（新規。`excluded`: 媒介変数の円の上の弧で、届く所 R と除く所 E = 補集合を求め、点線の部分・孤立した点・白抜きの丸・文章にする）、`eliminate.rs`（`Equation` に有理関数の成分と写像の次数 `Param`、`null_vector` を切り出し、除く所の覚えた答え `recall_excluded`・`remember_excluded`）、`groebner.rs`（`real_roots` を crate に、特異点の連立 `solve_terms`（時刻で打ち切り））、`parser.rs`（`locus_arg`: 範囲の関係の連鎖・`t ∈ ℝ`）、`equation.rs`（`@locus (…)` の中の `∈` を論理の記号と見ない）、`locus.rs`（`Locus` の `open`・`range_chain`・`curve_ts`・`t_at`）、`mesh.rs`（`parametric_curve_nd_ts_warped`・`curve_with`）、`lib.rs`（`draw_excluded`、getter の `locus_excluded_text`・`locus_excluded_note`・`locus_excluded_pending`・`locus_excluded`・`locus_excluded_lines`）、`types.ts`・`plot.worker.ts`・`App.svelte`・`ExpressionItem.svelte`（式の下の除く所の文章）、`Viewer.ts`（式の色の点線、材質を次に描いた後で捨てる）、`core/tests/locus.rs`・`latex.test.ts`、README。計画との違い: (1) **陰関数の点の列を点ごとに調べる道（二分法）は使わない**。媒介変数 $u$（$\mathbb{R} \cup \{\infty\}$。三角関数は $u = \tan\frac{\theta}{2}$、指数関数は $u = e^{gt}$）を角 $\tau$（$u = \tan\frac{\tau}{2}$、$\tau = \pi$ が $u = \infty$。計画の「$t = \pi$ の点」）の円にし、範囲を弧にする。写像の次数 $k \ge 2$（$(t^2, t^4)$ など）は、リューロスの分解 $\varphi = \psi \circ h$（$h$ は 2 つのファイバーの多項式の比、$\psi$ は未定係数の連立 1 次方程式）で $v = h(u)$ の円に移し、届く所 R = $h$(範囲) を単調な区間ごとに求める。除く所はその補集合なので、短い除外部分・端の点も見落とさない（数値は弧の端の角だけ）。(2) 孤立した点は、L4 の因子からではなく、方程式の特異点（$f = f_x = f_y = 0$ を `solve_terms` で。次数 3〜8）のうち実数の媒介変数を持たない点。結び目（別の $t$ で届く点）は逆像を解いて確かめ、除かない。次数 9 以上・解けないときは「孤立した点は調べられませんでした」と添える。(3) 文章は、届く所の $x$（か $y$）の像の範囲 $J$ と、除く部分の像が $J$ の外にあるかで決める（端が除く部分の閉じた端の 1 点だけで触れるときは「ただし $y \ge 0$ の部分（点 $(\frac12, 0)$ を除く）」）。数は整数・分数（分母 $10^4$ まで）・平方根、読めなければ小数 4 桁と「…」。(4) 範囲の書き方は `0<t<\pi`・`0\le t<\pi`・`\pi>t>0`・`t\ge 0`（片側。もう片側は $\pm\infty$）・`-\infty<t<\infty`・`t\in\mathbb{R}`・`-\infty,\infty`（4 引数）。無限の範囲の曲線は $t = \tan\tau$ で描く。範囲の欄（引数で書かない）は端を含む有限の区間のまま。**L0 の表の 3〜5 行目は実数全体の範囲で書いてテストした**（範囲の欄の有限の区間では、頂点の軌跡は「ただし $-3 \le x \le 3$ の部分」のように有限の答えになる）。(5) `locus_excluded` の種類に 2（白抜きの丸）を足した。点線は `setOutlines` ではなく `LocusData.excluded`（`setLocus` の式の色の点線）、白抜きの丸は今の `holes`。(6) 計算担当で 0.5 秒で打ち切り、動かしている間は覚えた答え（範囲ごと）だけ。範囲の端をスライダーで動かしている間は前の文章を薄く出し（`excludedPending`・`excludedStale`）、点線は止まってから。空間の曲線・リストの点は調べない。時間（ネイティブ、方程式と合わせた 1 回目）: 中点の半円 1.2 ms、アステロイド 10 ms、リサージュ 3:2 32 ms（除く所だけは 1 ms 未満）。(7) 計画に無い直し: `Viewer.ts` で、軌跡の印・白抜きの丸・残像・取っ手・曲線の点の材質を、次に描いた後で捨てる（`retired`）。▶ で結果が届くたびにシェーダーを組み立て直し、2D の 1 コマが中央値 33 ms になっていた（L4 の debug-log の件）のが 16.7 ms に。(8) LaTeX から変えた式は `@locus (…)` と空白を挟むので、`equation.rs` の `logic_outside_integrals` は名前と `(` の間の空白を飛ばす |
| L6 | 済み（2026-12-05、コミット 1f308b1） | `core/src/eliminate/envelope.rs`（新規。`Family`: 族 $F(x, y, a)$ を L4 の置き換え $u$（そのまま・$\tan\frac{ga}{2}$・$e^{ga}$）で $N(u; x, y) / L(u)$ にし、$x, y$ の多項式の係数を持つ。`Sweep`: 点 $p$ が通過領域に入るか = $N(u; p)$ が範囲の $u$ の区間（三角関数で $\tau = \pm\pi$ をまたぐ弧は $v = 1/u$ の逆順の多項式）に根を持つか、を端と臨界点の符号で正確に判定し、格子の三角形の行進・境目の二分法・角の細分で塗りと境目の線にする。`envelope_equation`: $\{N, N_u, wL - 1\}$ の簡約グレブナー基底から座標だけの元を取り、1 つで平方因子が無いときだけ答える）、`eliminate.rs`（`converter` を切り出し、`period`: 三角関数だけの族の周期）、`locus.rs`（`envelope_line`・`line_family`・`range_args`、`Locus` の `envelope`、`used_params` に媒介変数をいつも入れる）、`equation.rs`（`Plot::Solid` の `exact`・`Plot::Envelope`、`@envelope` の振り分け、`quantified` の等式 1 本の道で `Sweep` を作る）、`lib.rs`（通過領域の塗りと線、包絡線の方程式）、`parser.rs`・`pick.rs`、`latex.ts`・`calcKeys.ts`（「行列」タブの「軌跡」の後に「包絡線」）・`App.svelte`・`ExpressionItem.svelte`（「包絡線の方程式」）、`core/tests/locus.rs`・`latex.test.ts`、README。計画との違い: (1) **直線の族 $A(a)x + B(a)y + C(a) = 0$ は、消去ではなく接点 $(X(a), Y(a))$（クラメルの公式。$A = F_x$、$B = F_y$ は記号微分）の軌跡（`Plot::Locus`）として描く**。L4 の方程式・L5 の除く所・今の点・点を押す（N4）がそのまま使える。範囲を書かなければ実数全体、三角関数だけの周期的な族は 1 周期 $0 \le a \le \frac{2\pi}{g}$（同じ円を何周もしない）。平行な直線の族・1 点を通る直線の族は理由の誤り。(2) 直線でない族は消去で陰関数の曲線（`Plot::Envelope`）にする。**消せない族を $(x, y, a)$ の空間の曲線にして射影する数値の道は作っていない**（誤りで理由を出す。`debug-log.md`）。範囲は使わない（「族全体で求めます」と添える）。(3) **通過領域は「境目の曲線の和を描いて、かたまりごとに 1 点で判定」ではなく、点ごとの正確な判定（上の `Sweep`）を格子で行進させ、境目の点は二分法で 40 回**。包絡線・端の曲線を別に描かなくても、境目は自然にそれらの和の上に乗る（テストで $10^4$ 等分して重ねた図の境目と幅の $10^{-6}$ 以内）。対象は 2D・回転なし・有限の範囲・中身が等式 1 本の $x, y$ の多項式の族。ほかは今の近似のまま。▶ の間は格子を粗くし角を細分しない。(4) 時間（WASM）: 放物線の族の通過領域 0.1〜0.8 秒、三角関数の族 0.4〜0.7 秒（計算担当なので画面は固まらない。▶ の間の 1 コマは中央値 18 ms・95 % 18.2 ms で、ほかの作業者の rustc が 20 本ほど動いていた）。(5) 計画に無い直し: 式の行がスライダーの行より先に描かれると、軌跡・包絡線の今の点が出ないままになることがあったので、`Locus::used_params` に媒介変数をいつも入れた |
| L7 | 済み（2026-12-10、ブランチ feat-l7、コミット db6b40d） | `core/src/expand/geometry.rs`（`meet_with`: 引数は今までの 4 点か、曲線 2 つ（直線は 2 点か等式、円・2 次曲線は $x, y$ の 2 次の等式）。`equation_curve`: 係数 $a, b, c$（2 次）と $\partial F/\partial x$・$\partial F/\partial y$ を記号微分で取り出し、決まった列の値（`samples`）で 2 次式かを確かめる。`line_conic`: 直線 $p + sv$ を代入した $As^2 + Bs + C$ の根 $(-B \pm \sqrt{B^2 - 4AC})/(2A)$（$A \equiv 0$ なら 1 点 $-C/B$）。円どうしは 2 次の部分が比例するとき、引いた式（根軸）と円。`MEET_PLUS`・`MEET_MINUS`・`meet_sign`。図形の関数は点のリストの点ごと）、`expand.rs`（`@meet` の引数の等式を左辺 − 右辺にして `meet_with`、`meet+`・`meet-`、`has_vector_or_matrix` が `@meet` を点とみる）、`parser.rs`（`@meet` の引数を `locus_arg` で読み、括弧の中の = を許す）、`core/src/locus/branches.rs`（新規。`curve`: 枝の値の集合を R5 の `ValueFn`（点は $x + iy$）にし、まだどの枝にも入っていない値から `follow` で両向きに追う。値が無くなる・合流する所で止まった端どうしを、$t$ が同じ（$10^{-6}$）で描く細かさの 10 倍以内ならつなぎ、つないだ所に 2 つの端の真ん中（重解の点）を入れる。3 本以上なら近づく向きがなめらかに続く組から。追えない値（いつも接する直線で 2 つの値がいつも重なる所など）は枝の番号のまま結ぶ）、`locus.rs`（`Locus::branches`・`Locus::curve`、`meet_variants`・`inline_meets`・`choose_meets`）、`lib.rs`（`locus_built` が `Locus::curve`、今の点は値のある最初の枝、方程式の理由）、`core/tests/locus_branches.rs`（新規。10 個と時間 1 個）、`calcKeys.ts`（meet の長押しで `meet(F, G)`）、`latex.test.ts`、`samples.ts`（「曲面・曲線」に「円と直線 y = t の交点 Q の軌跡」）、README。**完了の条件**: `Q=@meet(x^2+y^2=1, y=t)`・`@locus(Q, t)` は、範囲 $[-2, 2]$・$[-1, 1]$（端でちょうど接する）・引数の $[-1.5, 1.5]$・$t \in \mathbb{R}$・LaTeX から変えた形・直線を 2 点で書いた形のどれも、切れ目の無い 1 本の閉じた折れ線で、頂点は円から幅の $10^{-6}$ 以内（f32 の桁）、見落とし $5 \times 10^{-3}$ 未満、$(0, \pm 1)$ を $t = \pm 1$（$10^{-6}$ 以内）で通る。$\lvert t\rvert \le 0.5$ では右と左の 2 本の弧のまま。ほかに確かめた形: $(0, 1)$ を通る傾き $t$ の直線（$t = 0$ で接して通り過ぎる。動く点の枝は $(0, 1)$ を通り抜け、動かない点は別の折れ線）、$(\lvert t\rvert, t)$・$(-\lvert t\rvert, t)$（並びの番号のままだと V の字。追うと直線 $x = \pm y$ 2 本）、`M=@mid(A,Q)`（中心 $(1, 0)$・半径 $\frac12$ の 1 つの円）、円どうし（中心 $(t, 0)$。$t = \pm 2$ で接し、$t = 0$ で重なる）、放物線と $(0, -1)$ を通る直線（$t = \pm 2$ の接点 $(\pm 1, 1)$ でつながる 2 本）。**計画との違い**: (1) 計画の `MeetSet { a, b, c }`（2 次方程式の係数の `ValueSet`）ではなく、**軌跡の行が、交点が 2 つある `@meet` を根の符号ごとの `meet+`・`meet-` に置き換えた式（2^k 通り。同じ引数の `@meet` は同じ符号、同じ式になる選び方は 1 つ）を枝の値の集合にする**。交点を使った点（`mid(A, Q)`・`Q` を使う定義）も同じ道で 2 つの値になる（中に `@meet` がある定義の名前は、定義の式に置き換える）。$A \to 0$ の近く（放物線の軸に平行に近い直線）では根の式の桁落ちがある（$\varepsilon\lvert B\rvert/\lvert A\rvert$ ほど。描く細かさでは見えない）。(2) 曲線は等式で書く（`@meet(x^2+y^2=1, y=t)`。直線は 2 点か等式。`<` などは誤り）。2 次曲線どうしは円どうし（$x^2, xy, y^2$ の係数が比例）だけで、一般の 2 次曲線どうし（交点 4 つ）は誤り。(3) 経路は $t$ の 400 等分と、枝ごとの適応サンプリングの点の和（描く細かさは今の媒介変数の曲線と同じ）。重解の点は 2 つの端の真ん中（$\sqrt{}$ で合流する所の誤差は区間の $2^{-24}$ ほど）。(4) 交点が 2 つある点は、点の行（`Q` とだけ書いた行）では描かない（2 つの点のリストで、今の「組 (a, b, c) は式の中では使えません」。点のリストの行を描かない今の決まりのまま）。定義の行 `Q = …`・`M = mid(A, Q)` は誤りにならない。今の点（スライダーの所の点）は値のある最初の枝の 1 つだけ（もう 1 つの交点は出さない）。方程式（L4）は求めず「交点が 2 つある点…なので、方程式は求めません」。作図の線は今までどおり（交点の点そのものは作図の点にならない）。**時間**（fasttest のネイティブ。式の展開を含む 1 回）: 円と直線 $y = t$ の軌跡 0.6〜7 ms（時間のテストでは範囲 $[-2, 2]$ で 1 回 2 ms ほど）、実数全体の範囲で 5〜7 ms。**画面**（見本、WASM）: 軌跡の行は「757 個の点 · 18 ms」と方程式を求めない理由、閉じた 1 つの円、直線 $y = 0.4$ と今の点 1 つ、コンソールの誤り 0 |
| Z5 | 済み（2026-12-10、ブランチ feat-z5、コミット fbc8116） | `core/src/contour/continued.rs`（新規。`along(c, f, var, params) -> Result<Option<Continued>, Failure>`: 中身の $z$ を $x + iy$（変数 `#zx`・`#zy`）に置き換えて R1 の `branch::enumerate`（範囲は経路を囲む四角）、経路を長さで `POINTS` = 4096 点（片ごとに t で等分、片ごとに 16 区間以上）に取り、出発点の主値から続けた値の表を作る（全部の枝を表の点でまとめて計算し、となりの点へは R5 の `follow` の 1 歩と同じ決め方で進む。1 歩で決まらない区間だけ `branch::follow`。打ち切った関数（log の仲間）は端の枝に来たら窓を動かす）。`Continued::integrand`（求積の点の値: 値の動きが小さい区間は両端の点の枝の式 1 つ、ほかは全部の枝を計算して表の近い点から 1 歩、決まらなければ弦の上で `follow`）・`seam`（片のつなぎ目の隙間の項の、続けた値の版）・`check_arcs`・`multivalued_names`・`Failure { why, at, names }`）、`contour.rs`（末尾に `pub mod continued`）、`branch.rs`（`Branches::recentered`: `ValueSet::recenter` の中身を、枝の式を持つ形で返す）、`expand.rs`（`complex_closed_by`（中身を関数で渡す形。`complex_closed` はこれを呼ぶ）、`contour_integral` で `continuation` → 片ごとに `continued_piece`、つなぎ目は `Continued::seam`、説明に「√ を経路に沿って続けました（出発は主値）」（名前は √・累乗根・log・累乗・arcsin などを「・」でつなぐ）、`contour_report`・`contour_partials` に `cont`（途中までの値も続けた値））、`samples.ts`（「複素数・特殊関数」に $\oint_{\lvert z\rvert=1}\sqrt z\,dz$）、`core/tests/complex_integral.rs`（`continued_multivalued_integrals`・`continued_with_poles`・`principal_value_when_no_cut_is_crossed`・`continued_errors`・`continued_report`・`continued_is_fast`（timing））、README。値（$10^{-10}$ 以内）: $\oint_{\lvert z\rvert=1}\sqrt z\,dz = -1.3333333333333335 - 4.7 \times 10^{-16} i$、$\oint \log z\,dz = 2\pi i$（2 周で $4\pi i$、$\sqrt z$ の 2 周は 0）、$\oint z^{1/3}dz = \frac34(e^{8\pi i/3} - 1)$、$\oint z^{\sqrt2}dz = \frac{e^{2\sqrt2\pi i} - 1}{1 + \sqrt2}$、$\oint \frac{dz}{\sqrt z} = -4$、$\oint_{\lvert z\rvert=2}\sqrt{z^2 - 1}\,dz = -\pi i$、$\oint \arcsin(2z)\,dz = 2\pi$、$\oint \lvert dz\rvert$・$\bar z$ を含む行・折れ線・媒介変数の経路も。$\oint \frac{\sqrt z}{z - a}dz$（$a = 0.5$・$0.999$）は手で媒介変数にして続けた形と $10^{-10}$・$10^{-8}$ で一致（Z2 の近くの極の区間分けはそのまま）。切れ目を通らない経路（$\int_0^{1+i}\sqrt z\,dz$・$\oint_{\lvert z-3\rvert=1}$）は今と同じ値で、説明も出ない。誤り（2.4）: 経路が分岐点の上を通る（$\oint_{\lvert z-1\rvert=1}\sqrt z\,dz$・$\int_{-1-i}^{1+i}\sqrt z\,dz$・折れ線 $1 \to 0 \to i$）→「経路が √ の分岐点の上（またはすぐ近く）を通ります（z ≈ 0）。そこから先へ続ける枝が 1 つに決まらないので、値を出しません（経路を少しずらしてください）」。弦と弧のあいだ（4096 点の単位円で幅 $3 \times 10^{-7}$）の分岐点も、`check_arcs` で同じ誤り。速さ（fasttest、30 回の最小）: 4096 点の追跡（`along`）は √ 1.5 ms・log 2.3 ms・$z^{1/3}$ 1.8 ms・$z^{\sqrt2}$ 2.7 ms・$\arcsin 2z$ 4.4 ms。行の値は Z5 の前 → 後で √ 1.3 → 3.9 ms・log 3.8 → 8.6 ms・$z^{1/3}$ 1.3 → 4.3 ms・$z^{\sqrt2}$ 1.5 → 5.4 ms・$\arcsin 2z$ 1.5 → 7.3 ms（$\sqrt{z^2-1}$ は 1.9 → 1.2 ms）。一価の行（$z^2$・$1/z$）は変わらない。計画との違い: (1) 計画の土台の「表の値から和を作る」ではなく、**表は続ける道しるべ**にして、今の適応型の求積（Z2 の区間分け・誤りの文言）に、点ごとに続けた値を渡す（端の分岐点・近くの極も今の精度のまま）。(2) 続けた値が全部の表の点で主値と同じ（切れ目を通らない）なら今までの道（結果は今と同じ。説明も出ない）。(3) 始めの点・終わりの点が分岐点なら、その点を除いて続ける（出発は 2 つ目の点の主値。$\int_0^{1+i}\sqrt z\,dz$ は今までどおり値を出す）。(4) 表の区間は弦として続けるので、値が大きく動く区間だけ弧の真ん中の値を両端から続けて比べる（違えば分岐点のすぐ近くの誤り）。(5) 続けた道では留数の札・留数定理の表を出さない（分岐点は留数定理の外）。途中までの値の軌跡は続けた値（Viewer.ts の `setContour` は変えていない）。(6) 手で媒介変数にした形（`\int_0^{2\pi}\sqrt{e^{it}}\,ie^{it}\,dt`）は実数の積分なので続けない（主値のまま）。(7) R1 が枝を作れない中身（$\sqrt{\bar z}$・$\sqrt{\lvert z\rvert}$ など）は何も言わずに主値の道。(8) 今まで値を出していた、分岐点の上を通る経路は、2.4 のとおり誤りになる。(9) 一般の t で分岐点の真上を通る経路（$\lvert z - 0.3 - 0.4i\rvert = 0.5$ は 0 を通る）は、表の弦が分岐点を $10^{-7}$ ほど外れるので見つからない（切れ目を通らないので主値の道で 0。今と同じ）。画面（Chrome、ポート 5185）で確かめた: 新しいサンプル → 値 $-1.333333333$ と説明「√ を経路に沿って続けました（出発は主値）」、図の紫の軌跡は中心 $-\frac23$・半径 $\frac23$ の円を 1.5 周して $-\frac43$ に着く（切れ目の所で飛ばない）。▶ を 55% で止めると $-0.35475 - 0.58911i$（続けた値の式 $\frac23(e^{3i\theta/2} - 1)$ の上）。$\oint_{\lvert z-1\rvert=1}\sqrt z\,dz$ は上の誤り、$\int_0^{1+i}\sqrt z\,dz$ は $\frac23(1+i)^{3/2}$、$\oint \ln z\,dz$ は $6.283185307i$ と説明。console のエラー 0 |
| Z4 | 済み（2026-12-09） | `core/src/contour.rs`（末尾に `Report`（`closed`・`path`・`partial: Vec<(γ, 途中までの値)>`・`marks: Vec<Mark { s, residue, index }>`・`value`・`theorem: Option<Theorem>`、`flatten`）・`inside_seeds`（経路を囲む長方形の 9 × 9 の格子と中心）・`uses_nonholomorphic`）、`expand.rs`（`CONTOUR` の記録（行の中で最初の、値の出た複素積分）と `contour_report()`、`contour_integral` の最後で `contour_report`（Z2 の `near_path` の結果と、閉じた経路なら `inside_seeds` を種にした `singularities` で特異点を集め、`winding`・`residue`・`residue::theorem`（Z3）で内訳を作る）と `contour_partials`）、`quad.rs`（`finite_c` を crate に）、`residue.rs`（`Theorem::latex` の項が 1 つで回転数 1 なら値に括弧を付けない）、`lib.rs`（`MeshResult::contour`・`residues`（`Theorem::flat`）・`residue_theorem`（`Theorem::latex`））、`web/src/lib/contourView.ts`（新規。並びを読む `contourData`、進み具合の所の値 `contourAt`、描く形 `contourDrawing`）、`plot.worker.ts`・`types.ts`、`App.svelte`（`item.contour`、`drawContour`、進み具合は描き直すだけ、2D・3D を切り替えたら図を作り直す、複素積分の行は図を出しても隠さない）、`Viewer.ts`（`setContour`: 経路・矢じり・今の点は元の式の色、途中までの値の軌跡と点は紫、特異点の × は文字の色、着く先は灰色の点、留数の札は HTML で点に付いていく）、`latex.ts`（`integralDisplay` が複素積分で `complexIntegralView`: 図の行は下敷き `z = f(x + iy)`（偏角の色・濃さ 0.35）、進み具合の変数 t。3D 表示では「2D 表示で描きます」）、`ExpressionItem.svelte`（行の下の留数定理の表と式、図の値の行）、`samples.ts`（「複素数・特殊関数」に 2 つ）、`core/tests/complex_integral.rs`（`contour_report_rows`・`contour_report_radius_jump`・`contour_report_semicircle`・`contour_report_without_table`）、`contourView.test.ts`・`latex.test.ts`、README。**Z3 から回された留数定理の内訳の表もここで**: 閉じた経路の複素積分の行の下に、特異点 $a_k$・$\operatorname{ind}_\gamma(a_k)$・$\operatorname{Res}_{z=a_k} f$ の表と `Theorem::latex`。和が積分の値と $10^{-7}$（値の大きさ、1 未満は 1 に対して）で合わなければ表を出さずに説明に「留数定理の和 … が積分の値と合いません。見つけられない特異点（真性特異点・分岐点など）がある可能性があるので、留数の表は出しません」。経路の中に極でない特異点が見つかれば「経路の中に極でない特異点（z ≈ 0）があるので、留数定理の内訳は出しません」（$\oint_{\lvert z\rvert=1} e^{1/z}\,dz$）。正則でない中身（$\bar z$・$\lvert z\rvert$ など）・弧長 $\lvert dz\rvert$・閉じていない経路は、説明なしで表を出さない。計画との違い: (1) **途中までの値の残像は L2 の `recordParamTrail` を使わない**。値の列（経路を長さで 256 個ほどに分けた区間ごとの適応型の積分を足したもの。片ごとに長さの割合で、近くの特異点の t で分ける）を行の計算のときに一度に作るので、進み具合のスライダー・▶ は計算エンジンに頼まずに、0 から今の所までの軌跡を線で描く（▶ の 1 コマは中央値 16.7 ms、長いタスク 0）。(2) 進み具合は計画の「経路の何割まで（t）」を**経路の長さの割合**にした（折れ線・名前の経路で片の t の範囲がそろわないため）。(3) `MeshResult` の `contour` に向きの矢印の位置は入れず、画面（`contourDrawing`）が経路の点の列から長さの 1/8・3/8・5/8・7/8 の所に矢じりを置く。(4) 印を付ける特異点は、経路の近くのものと、閉じた経路なら囲む長方形の格子から探したもの（長方形を縦横に半分ずつ広げた所の中だけ）。経路の外の極にも留数の札を付ける（回転数 0）。(5) 下敷きは別の式の行ではなく、計画どおり図の行そのもの（`z = f(x + iy)`、`complexMode` 'arg'）。(6) 3D 表示では描かない（説明だけ）。(7) 途中までの値の終点が積分の値と $10^{-8}$ で合わなければ、軌跡を描かず「途中までの値の列を出せませんでした」。(8) サンプルの円の半径のスライダーは `r` ではなく `a`（`r = 1` は極座標の曲線になる）。半円の経路は場合分けで書いた `\gamma(t)`（$0 \le t \le \pi$ が実軸の区間、$\pi \le t \le 2\pi$ が半円。定義の行は y = γ(x) を描くので隠す）。画面（Chrome）で確かめた: 「複素積分とコーシーの定理」（a = 1）→ 積分の値 $-3.141592654i$、表は $a = 0$・回転数 1・留数 $-0.5$、札「Res = −0.5」「Res = 1.5」「2πiΣRes = −3.142i」、40% で $1.5813666 - 1.5660413i$。a = 3 → $6.283185307i$、表は 0 と 2（留数 1.5）。「実積分…半円の経路」→ $\pi$、表は $a = i$・留数 $-0.5i$。$\oint_{\lvert z\rvert=4}\frac{dz}{\sin z}$ → 表は $-\pi, 0, \pi$（留数 $-1, 1, -1$）と $-6.283185307i$。▶ を途中で止め、保存して開き直して同じ値・同じ図。進み具合を変えても ⚙・∫・▶ の位置は変わらない。console のエラー 0 |
| Z3 | 済み（2026-12-09、コミット 32ce585） | `core/src/residue.rs`（新規。`residue(f, zvar, a, others, params) -> Result<Residue, String>`（`Residue { value, exact, radius }`）: 円周の台形則（N = 64 から倍、$2^{16}$ まで）。`laurent_residue`: 四則・整数のべき・`csc`・`cot` などを割り算にしたローラン級数（`series::taylor` の係数の割り算。分母の先頭の丸めの 0 を落として極の位数を数える）で確かめ、$10^{-10}$ 以内なら `exact`。`theorem(c, f, zvar, singular, params) -> Result<Theorem, String>`（`Theorem { rows: Vec<TheoremRow { at, residue, index }>, value }`、`flat()` は `[Re a, Im a, Re Res, Im Res, ind, …]`、`latex()` は $2\pi i\sum_k \operatorname{ind}_\gamma(a_k)\operatorname{Res}_{z=a_k} f = \dots$。回転数 0 の点は内訳に入れない））、`contour.rs`（末尾の 1 か所に `winding(c, a, params) -> Result<i64, String>`）、`parser.rs`（`res` は束縛の演算子 `@res(z, a) f`、`@ind(経路; a)` は `@intset` の範囲の読み取りを `region_args` に分けて使う）、`expand.rs`（`residue_value`・`winding_value`・`complex_constant`）、`latex.ts`（`\operatorname{Res}_{z=a}`・`\mathrm{Res}` → `@res(z,a)`、`\operatorname{ind}_{経路}(a)`・`Ind` → `@ind(経路; a)`。経路は積分の下と同じ書き方）、`core/tests/complex_integral.rs`（表の留数の 2 行の `engine` と `latex_forms_residue`、`residues`・`residue_errors`・`residue_rows`・`winding_numbers`・`winding_rows`・`residue_theorem`（8 行目 $-2\pi i$ を、特異点 $0, \pm\pi, \pm 2\pi$ を手で渡して確かめる））、`latex.test.ts`、README。計画との違い: (1) **Z2 と同時に進めたので、特異点の一覧は引数で受け取る**（`residue` の `others`・`theorem` の `singular`）。Z2 の特異点探しにはまだつないでいない。(2) 留数の半径は、計画の「ほかの特異点までの距離の半分、無ければ $10^{-2}$」ではなく、**1（一覧があればその距離の半分と小さい方）から半分にしていき、続く 2 つの半径で値がそろう所のうち、いちばん小さい半径の側の並びの、いちばん大きい半径の値**（$10^{-6}$ まで）。一覧が無くても、近くの極を囲んだ大きい円の値（$\frac{1}{z(z-0.3)}$ の $\rho = 1$ では 0）を採らない。$10^{-2}$ 決め打ちでは $e^{1/z}$ の項が $e^{100}$ になって桁落ちするため。(3) 確かめの道は有理関数に限らず、$P/Q$ の形（$\frac{1}{\sin z}$・$\cot z$・$\frac{e^{iz}}{(z^2+1)^2}$）でも使える。合わなければ台形則の値（`exact = false`。$e^{1/z}$・$z^2\sin\frac1z$ はいつもこちら）。(4) 回転数は、計画の「点を倍にしてやり直す」ではなく、**a から弦までの距離が弦と曲線の中点のずれの 3 倍より小さい区間だけ 2 つに分ける**（a が経路から $10^{-6}$ の所でも速い）。(5) 回転数の書き方は `@ind(経路; a)`（`,` で並べると `abs(z) = 1` の `=` が読めないので `@intset` と同じ範囲の読み取りに `;`）。(6) **Z2 とつなぐ所**（両方のマージの後）: (a) `expand.rs` の `residue_value` の `TODO(Z2)`: `a` のまわりの特異点を `contour::near_singularities` で探して `residue` の `others` に渡す。(b) 閉じた経路の複素積分（`contour_integral`）の下の表: 経路の中の特異点を探して `residue::theorem` に渡し、`MeshResult` に `residues: Vec<f64>`（`Theorem::flat`）と説明（`Theorem::latex`）を足して `ExpressionItem.svelte` で表にする（Z4 でもよい）。(c) `latex_forms_singular` の 8 行目（$\oint_{\lvert z\rvert=4}\frac{dz}{\sin z}$ の積分の値）は Z2 の適応型の求積で通る見込み。(7) 「数値の値」の説明は `Residue::exact` と `Theorem::latex` の「（数値）」までで、`@res` の行の説明には出していない（行の値は複素数の定数だけを返すため） 本体でマージしたとき（24bb0c5）に Z2 とつないだ: `residue_value` は、点 a のまわり（半径 1〜10⁻⁹ の円の種）で `contour::singularities` を探し、いちばん近いほかの特異点の 1/8 まで円を小さくできる（前は $\operatorname{Res}_{z=0}\frac{1}{z(z-10^{-6})}$ が黙って 0）。ローラン展開の値と円の値が $10^{-6}$ を超えて違えば誤り。テストは `residue_with_a_close_pole`。経路の中の特異点の留数定理の表（`residue::theorem` を `contour_integral` から呼んで画面に出す）は Z4 で |
| Z2 | 済み（2026-12-09、コミット 3c68888） | `core/src/quad.rs`（`integrate_split_c`・`finite_c`・`toward_end_c`: 値が複素数の適応型。区間の誤差は実部・虚部の QUADPACK の見積もりの大きい方。実数の道は変えていない）、`core/src/contour.rs`（**最後の 1 か所**に `near_path`・`singularities`・`seam_terms`・`Traced`・`Singularity`・`SingularKind`（`Pole(m)`・`Other`）・`NearSingularity`・`ON_PATH`。名前・引数・返す型は頭の説明。Z3 の回転数はここに足していない）、`expand.rs`（`closed_integral_value` で中身が複素数なら `complex_closed`、`contour_integral` の `contour_singularities`: 経路の上の極は誤り、近くの特異点の t を片ごとの区間を分ける点に）、`core/tests/contour_singularities.rs`（新規）、`complex_integral.rs` の Z2 の 3 つの `#[ignore]` を外した（`latex_forms_singular` は留数の行があるので Z3 のまま。表の 6〜8 行目の計算エンジンの文字列は `contour_singularities.rs` と、外した 3 つの手で媒介変数にした形で確かめる）。1 の確かめ: そのとおり（`integrate_split` が `Ok(NaN)`、`closed_integral_value` が None、`integral_checked` の決まった 8 区間 × 15 点の和で NaN か主値 πi）。計画との違い: (1) **「経路の近く」は表示範囲の幅ではなく経路の長さで測る**（区間を分けるのは長さの 1/4 以内、説明に書くのは 1/100 以内。表示範囲で決めると、拡大・縮小で積分の値の計算が変わる）。(2) 特異点探しは、z の平面の経路の積分と、**ふつうの定積分で中身が複素数のもの**（手で媒介変数にした `@int(s,0,2π)(…)`・$\int_{-1}^{1}\frac{dt}{t-\varepsilon i}$）の両方。後者は積分の変数を複素数にして、実軸の区間を経路にした同じ `near_path` で探す（文言は「積分の範囲の上に中身の特異点…（s ≈ 0）」）。(3) 種類を返す（Z3 のため）: 3 つの円（半径 r, r/4, r/16）の上の $\lvert f\rvert$ の比 $4^m$ で極と位数 m を確かめ、大きくならない点（$\sin z/z$ の 0）は捨てる。**経路の上の誤りは極だけ**。極でない特異点が経路の上なら区間を分けて端の検査に任せる（$\int_0^1 e^{it}/\sqrt t\,dt$ は値が出る。発散すれば誤り）。(4) ニュートン法の採る条件は計画の $\lvert g\rvert < 10^{-12}$ ではなく歩幅（$10^{-14}$ × 長さ）と円の確かめ（$\lvert g\rvert$ の大きさは f の倍率で変わる）。微分の幅 h は計画の $10^{-7}\lvert z\rvert + 10^{-9}$ ではなく直前の歩幅の $10^{-3}$ 倍の中心差分（位数 2 以上の極で、差分の誤差で歩みが止まらない）。位数が分かったら $m\,g/g'$ で詰め直す。真性特異点（$e^{1/z}$ の 0）・分岐点は、種がちょうど乗らない限り見つからない（ニュートン法が 0 に収束しない）。(5) **値を黙って返さない**: 端・分けた点で発散 → 「経路の上に特異点があります（z ≈ …）」、収束を確かめられない・誤差が目標（$10^{-10}$）に届かない・有限でない → 「経路の近くに特異点がある可能性があります」（見つけた特異点がすぐ近くにあれば「経路のすぐ近くに特異点 z ≈ …（1 位の極、距離 …）があり、…」）の誤り。実数の道のような「届いていません」の説明つきの値にはしない。(6) 計画に無い: **閉じた経路の丸めの隙間**。`fl(2π)` は $2\pi$ より $2.45 \times 10^{-16}$ 小さく、円の始めと終わりの間に隙間ができる。極が始点 z = 1 の近く（距離 δ）にあると $2.45 \times 10^{-16}/\delta$（2 位の極は $/\delta^2$）抜けていた（δ = 10⁻⁹ で 2.4 × 10⁻⁷、2 位の極 δ = 10⁻⁶ で 10⁻⁴ を黙って返した）。片のつなぎ目と閉じた経路の始めと終わり（隙間が長さの 10⁻¹² 倍以下）に f(中点) × 隙間を足す（`seam_terms`）。(7) 計画に無い: **t の丸めの誤差の目安** `rounding` = $4\lvert f(\gamma(t))\gamma'(t)\rvert\,\varepsilon\max(\lvert a\rvert, \lvert b\rvert)$（求積の点は片の端の大きさの ε 倍の間隔でしか置けない）。値の大きさ（1 未満は 1）の 10⁻⁴ 倍を超えれば誤り「…丸めの誤差（…）が大きすぎて値を確かめられません」、10⁻⁸ 倍を超えれば説明「値の誤差は ±… 程度です（丸めの限界）」（円 $\lvert z\rvert = 1$ の始点の近くの 1 位の極は 10⁻⁸ から、2 位の極は 10⁻⁴ から説明が出て、2 位の極 10⁻⁶ は誤り。途中（t ≈ π/3）の 10⁻⁹ の極は、誤差が目標に届かない誤り）。(8) 計画に無い: 止める条件に $10^{-3}\int\lvert f\rvert$ の下限（打ち消し合って 0 になる区間 $\int_{\pi/2}^{\pi} e^{4it}dt$ で、区間の数の上限まで分け続けて誤りにしない）。端の近くで $\lvert f\rvert$ がほぼ一定になったら、残りは等比級数ではなく直接積分する（端 2π では 10⁻¹² × 2π までしか分けないので、極 10⁻⁹ で 10⁻³ ずれた）。(9) 区間の一部だけ複素数の中身（$\int_{-1}^{1}\sqrt t\,dt$）も、33 点の確かめか、実数の道で複素数の点に当たったら複素数の道（前は 30 万回計算して失敗してから決まった点の和）。∞ までの複素数の積分・入れ子の積分・主値は今までの道のまま。(10) Z1 の debug-log の「極が経路から半径の半分の所でも定義されません」（$\oint_{\lvert z-0.5\rvert=1}\frac{dz}{z}$）も $2\pi i$ になった。(11) 中身が実数の定積分は、複素数かの確かめ（33 点の計算）が足されただけで、今の `integrate_split` のまま。画面（Chrome）で確かめた: $\oint_{\lvert z\rvert=1}\frac{dz}{z-0.999}$ → $1.2 \times 10^{-13} + 6.283185307i$（説明「経路のすぐ近くに特異点 z ≈ 0.999（1 位の極、距離 0.001）があります。その点で積分の区間を分けて計算しました」）、$\frac{1}{z-1}$ → 誤り「経路の上に特異点（1 位の極）があります（z ≈ 1）…」、$\oint_{\lvert z\rvert=4}\frac{dz}{\sin z}$ → $-6.283185307i$、$\frac{1}{(z-0.9999)^2}$ → $-3.7 \times 10^{-9}$（説明「値の誤差は ±5.6×10⁻⁷ 程度です（丸めの限界）」）、$\frac{1}{(z-0.999999)^2}$ → 誤り（丸めの誤差 5.6×10⁻³）。console のエラー 0 |
| Z1 | 済み（2026-12-08、コミット 1c4aec7） | `core/src/contour.rs`（新規。`Piece`・`Contour`・`Shape`、`circle`（$\lvert cz + d\rvert = r$ を $\gamma(t) = (re^{it} - d)/c$ に）・`polyline`・`param`・`piece`（$\gamma'$ は `diff::diff`）・`integrand`（`z` を $\gamma(t)$ に置き換えて $f(\gamma)\gamma'$、`|dz|` は $\lvert\gamma'\rvert$））、`expand.rs`（`region_integral` の頭で `{d_z}`・`{absd_z}` なら `complex_path` → `contour_integral`（片ごとに今の `integral`）、`integral` で端の値が実数でなければ線分）、`lib.rs`、`latex.ts`（`complexPathOf`: `0\to1\to1+i`・`[a,b,c]`・欄が空の名前、`arcDifferentialAt`: `|dz|`・`\left|dz\right|`、`fractionDifferentials`: 分子の `dz`、`classifyComplex`・`plainText`: 分類「複素積分」と経路の説明、`regionsUsed` の雛形、`integralDisplay`・`inlineRegions` は複素積分を描かない）、`core/tests/complex_integral.rs`（表の 1〜5 行目の `latex_forms`、`path_forms`・`path_errors`・`coordinate_z_is_unchanged`）、`latex.test.ts`、README。計画との違い: (1) **経路の読み取り（計画の `read_path`）は `contour.rs` ではなく `expand.rs` の `complex_path`**（定義・パラメータの値・`condition_pairs` が要るため）。`Piece` の端は `f64` ではなく式（スライダーの円 $\lvert z - a\rvert = b$ のため）、`Contour` は `closed`・`label` の代わりに形 `Shape`。(2) **名前の経路 `\oint_\gamma` の範囲は $0 \le t \le 2\pi$ 決め打ち**（関数の定義に範囲が無く、媒介変数の範囲の欄は式の値の計算に届かない）。範囲を変えるときは「γ =」の欄に `\{\gamma(t)\mid 0\le t\le 1\}`。(3) 2 点の `[a, b]` は latex.ts では区間のまま、計算エンジンが端の値が実数でないときに線分にする。折れ線は Z0 の表の `0\to1\to1+i` と 3 点以上の `[a,b,c]`（計算エンジンの文字列 `@intset([…]; {d_z})`）。(4) 弧長 `|dz|` の印は `{absd_z}`。中身の無い `\oint |dz|` は中身 1。(5) 計画に無い直し: 分子に d の文字がある分数（`\frac{dz}{z}`、実数の `\int_1^2\frac{dx}{x}` も）が誤りだったので、字句の段で `\frac{1}{z}\,dz` に直す（分母が d・∂ の微分は変えない）。(6) `App.svelte` は変えていない（D7 の V0・V1 がもうあり、値は式の行の値として複素数で出る。`integralValues` は積分の図にしか使わず、複素積分の図は Z4）。「∫ 積分を描く」は「複素積分の図…は、まだ描けません」、「範囲を表示」は出さない。(7) 複素積分にする文字は $z$ だけ。(8) 経路から半径の半分の所の極（$\oint_{\lvert z - 0.5\rvert=1}\frac{dz}{z}$）でも「定義されません」になる（Z1 の前からの決まった点数の求積の限界。Z2 で直る見込み。`debug-log.md`） |
| Z0 | 済み（2026-12-01） | `core/tests/complex_integral.rs`。表の 10 行に、LaTeX の形・計算エンジンの文字列（Z1 で書く）・手で媒介変数にした形を持たせた。計画との違い: **今通る手で媒介変数にした形は 1〜5 行目**（計画の「1・2 行目」より多い。$\bar z$・線分・折れ線も通る）。8 行目 $\oint_{\lvert z\rvert=4}\frac{dz}{\sin z}$ は今の決まった点数の求積で NaN になるので、極が近い行と一緒に Z2 の `#[ignore]` にした |
| Z6 | 済み（2026-12-10、ブランチ feat-z6・コミット 343fe7d） | `web/src/lib/latex.ts`（`complexZLatex`: `=` の無い f(z) の行を `z=\left(f({\left(x+iy\right)})\right)` に。Z4 の `complexIntegralView` の置き換えを `complexOfZ` に切り出して共通にした）、`App.svelte`（`setComplexZ`・計算エンジンに渡す文字列だけを書き換え（式の欄はそのまま）・保存と読み込み）、`types.ts`（`PlotItem` の `complexZ`・`complexZFrom`）、`persist.ts`（`SavedItem.complexZ`）、`ExpressionItem.svelte`（⚙ の「色」のすぐ下のチェック）、`samples.ts`（2 つ）、`complexZ.test.ts`（新規）、README。確かめたこと: `\frac{1}{1+z^2}` でオン → `z=\frac{1}{1+\left(x+iy\right)^2}` ＋「高さ |f|」と三角形の数・絵が同じ（3D 45,942、2D 101,250 の偏角の塗り）。`\sqrt{z^2-1}` でオン → リーマン面 → 2 枚・分岐点 ±1（e = 2）・∞ は分岐しない・種数 0。押す前後でチェックと上の項目の位置が同じ（1400 × 860 と 400 × 800。オン・オフとも）。開き直してもチェック・色分け・リーマン面が残る。計画との違い: (1) 今の `\frac{1}{1+z^2}`（z だけの = の無い式）は 3 変数の関数ではなく誤り「z を含む式は「… = 0」のように = を付けてください」。外すとこの誤りに戻る（今と同じ）。(2) チェックを出す行は、**座標の x・y を使わない**行に限った（`x^2+y^2+z^2` などの 3 変数の関数 f(x, y, z) は z を複素数として読む意味が無いので出さない）。和・積（`\sum`・`\prod`）は出す。積分・写像 `z \mapsto f`・組・集合・関係の行は出さない。(3) チェックの有無は式の欄の文字だけで決める（入れると式の説明が変わるので、結果で決めると押した後に消える）。チェックは「色」のすぐ下（下に出し入れのある「断面の積分のグラフ」「複素数として評価」より上）。(4) 外したときに戻す色分け `complexZFrom` は保存しない（開き直してから外すと「しない」に戻る。z だけの行は今は誤りなので、前の色分けは事実上いつも「しない」）。(5) サンプルの √(z² − 1) は、2 枚が重ならないよう色分けを「高さ Re f」にした（「高さ |f|」だと ±√ が同じ高さ） |

## 1. 調べた結果（2026-11-25。計算エンジンに直接式を入れて確かめた）

### 1.1 軌跡

| 確かめたこと | 結果 |
|---|---|
| 名前付きの点の定義 `A=(2,0)`、`P=(cos(t),sin(t))`、`M=(A+P)/2` を定義の行にして `M` を描く | **描ける**（文書 6 を書くときに確かめ直した: 媒介変数表示の曲線、頂点 1,203 個）。`expand.rs` の `Def::Value`（右辺にベクトルがある行）が、ほかの定義の名前を使える。$t$ を媒介変数とする曲線になる |
| `(A+P)/2` を直接描く | 描ける（同じ曲線） |
| ベクトルの長さ | **`abs(A-(3,4))` が組の長さ**（$\sqrt{17} = 4.1231…$）になる（確かめ直した）。`norm(…)` は式の中では「組は使えません」、`|…|` は計算エンジンの文字列には無い（LaTeX の `\left|…\right|` が `abs` になる）。L1 の `dist` は `abs` に落とせばよい |
| 動かしている点の残像 | **回転の残像だけある**（`Viewer.ts` の `rotationTrails`・`RotationSurfaceTrail.ts`）。スライダーを動かしたときの残像は無い |
| 媒介変数を消して方程式を出す | **無い**。`groebner.rs` は交点を解く用途だけ。係数は `i128` の分数で、あふれたら諦める。変数は 2 つか 3 つ |
| $\exists$（通過領域） | ある（`equation.rs` の `quantified`）。中身が等式なら範囲で重ねる。不等式は範囲を 32 等分した点で見る**近似** |
| `orbit` | 写像を繰り返す離散的な軌道（数列・行列・分岐図）。連続な媒介変数で動く点の軌跡とは別物 |
| `@locus`・`@mid`・`@envelope`・`@res` | どれも「その演算子はありません」（まだ無い。確かめ直した） |

### 1.2 複素積分

| 確かめたこと（エンジンの文字列） | 結果 |
|---|---|
| `@int(s,0,2*pi)((1/e^(i*s))*i*e^(i*s))`（$\oint_{\lvert z\rvert=1}\frac{dz}{z}$ を手で媒介変数にしたもの） | $2\pi i$（f64 で `6.283185307179586i`、実部 $2 \times 10^{-17}$）。**値が複素数の 1 変数の積分は、もう正しく計算できる** |
| `@int(s,0,2*pi)((e^(2e^(i*s))/(2e^(i*s)-1))*2i*e^(i*s))`（$\oint_{\lvert z\rvert=2}\frac{e^z}{z-1}dz$） | $17.0794684453…i$ $= 2\pi i e$（正しい。文書 6 で足した確かめ） |
| `@int(s,0,2*pi)((1/(e^(i*s)-0.5)^2)*i*e^(i*s))` | $0$（正しい。2 位の極の留数は 0） |
| 極が経路から 0.001 の所 `1/(e^(i*s)-0.999)` | **NaN**（正しくは $2\pi i$）。**0.01 の所（`-0.99`）でも NaN**（文書 6 で確かめた） |
| 極が経路の上 `1/(e^(i*s)-1)` | **$\pi i$ を黙って返す**（本当は発散。主値にあたる値になっている） |
| NaN になる理由（文書 6 でコードを読んだ） | 値が複素数の中身は、`eval::as_real` が NaN にするので、適応型の求積（`expand.rs` の `closed_integral_value` → `quad::integrate_split`）を通らない。代わりに `integral_checked`（端に点を集める置き換えの後、決まった 8 区間 × 15 点のガウス・クロンロッドの和の式。$\lvert K - G\rvert > 10^{-5}(1 + \lvert K\rvert)$ の所は NaN）で計算される。極が近いと点が足りず NaN |
| `@intset(( cos t, sin t),0<=t<=2 pi; {d_x})(1/(x+i*y)) + …{d_y}(i/(x+i*y))`（$dz = dx + i\,dy$ に分けて書いたもの） | $2\pi i$。**媒介変数で書いた経路なら、今でも書き方を工夫すれば計算できる** |
| 同じものを、経路を等式 `x^2+y^2=1` で書く | エラー（`implicit.rs` の、点と重みを数値で求める道が、値が複素数の被積分関数に対応していない） |
| `\oint_{|z|=1}\frac{1}{z}\,dz`（LaTeX の変換は `@intset((z),abs(z)=1; {d_z})(…)`） | エラー「等式の数が変数の数と同じなので、範囲が点になります」（$z$ を 1 つの実数の変数と読んでいる） |
| `\oint_{\{e^{it}\mid 0\le t\le 2\pi\}}\frac{1}{z}\,dz`（変換は `@intset(e^(it),…; {d_z})(…)`） | エラー「積分の dz の文字が、範囲の変数（t, x）にも、ds・dS・dA・dV にもなっていません」 |
| 留数 `\operatorname{Res}` | 無い |
| 積分の値の画面への道 | `App.svelte` の `integralValues`（`value?: number`）と `evalValue`（`evalExpr.ts`）は**実数だけ**。複素数の値は画面に出せない（文書 2 の V0 が複素数を返す形にする） |

**まとめ**: 複素積分は、積分そのものの計算は今の求積で足りる。足りないのは (1) $dz$ と複素平面の経路の書き方、(2) 特異点が経路に近い・経路の上にあるときの扱い（今の複素数の道は点の数が決まっている）、(3) 留数と、描き方、(4) 複素数の値を画面に出す道。

### 1.3 点を押す・ドラッグ（N4）の今（文書 6 で調べた）

`plan-math-notation.md` 7.3 の N4 は、**前半がもう入っている**（コミット `4b3a2b3`・`9a6edba`・`6b758d5`）:

| 機能 | 状態 | 場所 |
|---|---|---|
| グラフを押すと、一番近い曲線の点・曲面の点に印と座標の札 | 済み（⚙ 設定 →「操作」の「グラフを押したら値を出す」。既定はオフ） | `Viewer.ts` の `setupPick`・`pickAtScreen`・`showPick`、`App.svelte` の `handlePick` |
| 押した点を式の上へ戻す | **陽関数の行だけ**（押した横・奥の座標で式を計算し直す）。陰関数・媒介変数は、画面の折れ線・三角形の上の点のまま | `App.svelte` の `handlePick` の後半 |
| 陽関数の注目する点（極大・極小・零点・切片・鞍点） | 済み（`flags` のビット 4 = `PLOT_POI`。止まっているときだけ求める） | `critical.rs` の `points_of_interest`、`lib.rs` の `last_poi`、`plot.worker.ts` 499 行 |
| 停留点の分類 `\operatorname{crit} f` | 済み（`sin(x) cos(y)` の極値が全部見つかるテストあり。N4 の完了の目安は満たしている） | `critical.rs` の `find`、`equation.rs` の `critical_line`、`core/tests/learning.rs` |
| グラフの上で点をドラッグする（動く点・`A=(a,b)` の点・常微分方程式の初期値・測地線の始点） | **無い**。ドラッグは全部、視点の操作になる | — |

**残り**（この文書の N4 ステップ）: 陰関数・媒介変数で押した点を式の上へ戻すことと、点のドラッグ。

### 1.4 つなぐ所（実装の土台の元。行番号は 2026-11-25 の目安）

| 部品 | 場所 | 使うステップ |
|---|---|---|
| 行の種類の振り分け（特別な行を順に試す） | `equation.rs` の `compile_with` の中、665〜700 行（`quantified` → `perp_line` → `@cobweb` → `@orbit` → `sequence_line` → `ode_line` → `critical_line` → `matrix_line`） | L2・L6（`locus_line`・`envelope_line` をここに足す） |
| 記法の展開（演算子ごとの分岐） | `expand.rs` の 1369〜1440 行（`Expr::Op { op, .. } if op == "intset"`・`"taylor"` など）、ベクトルの演算は 1509 行の `"norm"` の辺り | L1・Z1・Z3 |
| 定義の値 | `expand.rs` の `Def::Value`（66 行の `enum Def`、1191 行で展開） | L1・L2・N4 |
| 線積分・面積分 | `expand.rs` の `region_integral`（3371 行。`; {d_…}` の印を取り出す）→ `parametric_integral`（2767 行） | Z1 |
| 1 重の積分 | `expand.rs` の `integral`（2176 行）→ 実数なら `closed_integral_value`（2452 行。`breakpoints::find` と `quad::integrate_split`）、そうでなければ `integral_checked` | Z1・Z2 |
| 多項式・グレブナー基底 | `groebner.rs`（`Rat` は 20 行の `i128` の分数、`Mono = [u16; 3]` は 109 行、`solve` は 407 行、`polynomial_integral` は 391 行） | L4 |
| 記号微分 | `diff.rs` の `diff`（292 行）・`diff_n`（403 行） | L6・Z1 |
| べき級数（複素数の中心も可） | `series.rs` の `taylor(e, var, a: C, n, value)`（133 行） | Z3 |
| 面へ寄せるニュートン法 | `system.rs` の `newton_onto`・`newton_onto_in`（91 行） | N4 |
| 量化子 | `equation.rs` の `quantified`（1732 行） | L6 |
| 集合の書き方 | `latex.ts` 1252 行（`{点 | 条件}` → `⦃点∣条件⦄`）、`logic.rs` の `parse_formula` | L3 |
| 回転の残像 | `Viewer.ts` の `rotationTrails`（190 行）・`recordRotationTrail`（1748 行）・`RotationSurfaceTrail.ts` | L2・Z4 |
| 押した点 | `Viewer.ts` の `setupPick`（470 行）・`pickAtScreen`（500 行）・`grabPlane`・`rayAt`（788 行） | N4 |
| スライダーの値を変える入口 | `App.svelte` の `setParam(item, re, im)`（1762 行。刻み・条件の行で止める処理も入っている）、動かしている間の粗い描画は `isCoarse`（880 行） | N4 |
| 積分の分類・図 | `latex.ts` の `integralKinds`（2194 行）・`integralDisplay`（2390 行）、`\oint` は 1041 行 | Z1・Z4 |
| ⚙ の項目を足す道（手本は曲率の色分け N2） | `types.ts` のビットの定数 → `plot.worker.ts` 137 行の `req.flags & (…)`（**キャッシュの鍵。新しいビットはここに足す**）→ `lib.rs` の `plot` の中、`build` の直後 → `MeshResult` のフィールドと getter → `ExpressionItem.svelte` | L2・L4 |
| 使っているビット | `flags` のビット 0〜9 が使用中（8・9 は `PLOT_PREVIEW`・`PLOT_VALUE_COLOR`）。13（8192）・14（16384）は文書 1、10（1024）は文書 2、11（2048）は文書 3 が予約 | この文書は **12（4096）** を L4・L5 に使う |

## 2. 全体の決めごと

### 2.1 軌跡は `orbit` に混ぜず、`\operatorname{locus}` を新しく作る

`orbit` は「写像を $N$ 回繰り返す」離散的な軌道で、引数は開始項と回数。軌跡は「媒介変数を連続的に動かす」もので、引数は点と媒介変数と範囲。
1 つの命令に入れると引数の意味が場合で変わるので、分ける。`orbit` は今のまま（README の説明に「連続な軌跡は `locus`」と 1 行足す）。

### 2.2 軌跡の答えは「図」「方程式」「除く所」の 3 つ

高校の軌跡の問題の答えは「方程式」と「ただし … を除く」。図だけでなく、式の下に次の 2 つを出す（L4・L5）:

- **軌跡の方程式**: 媒介変数を消した多項式の等式（多項式で書けるときだけ。書けなければ「方程式は求められません（図だけ）」）
- **除く所**: 方程式の図形のうち、媒介変数の範囲では届かない点・部分（点なら「ただし点 $(-1, 0)$ を除く」、部分なら「ただし $x \ge 0$ の部分」）

方程式は「媒介変数がすべての複素数を動いたとき」の図形（ザリスキ閉包）なので、範囲の制限から生まれる除外は、消去だけでは出ない。
L5 はこの差を数値で調べる。**これを自動で出せることが、この計画の売り**。

### 2.3 複素積分は「経路を媒介変数にして、1 変数の積分に落とす」

$$\oint_C f(z)\,dz = \int_a^b f(\gamma(t))\,\gamma'(t)\,dt$$

$\gamma'$ は記号微分（M3）で作る。求積は今の 1 変数の積分（値が複素数でも動くことは 1.2 で確かめた）。
積分の中の $z$ は**積分の変数**（束縛変数）として扱い、3 次元の座標 $z$ とは別にする（`\int … dx` の $x$ と同じ扱い）。

### 2.4 経路の上の特異点は、エラーにする

経路の上に極があると積分は発散する。今は $\pi i$（主値）を黙って返している。**エラー「経路の上に特異点があります（z = 1 の近く）」にする**。
主値がほしい場合は、あとで `\operatorname{PV}` を足す（この計画ではやらない）。

### 2.5 ドラッグは「点 → スライダーの値」に直して、今の入口から動かす

グラフの上で点をつかんで動かしても、**式の文字は変えない**。動かした結果は、その点を決めているスライダー（パラメータ）の値として
`App.svelte` の `setParam` に渡す（刻みへの丸め・条件の行で止める処理・共有リンクへの保存が、今のまま効く）。
どの点が、どのスライダーで、どう動くかは、計算エンジンが「ドラッグの取っ手」（2.6 の `Handle`）として返す。画面側は式を読まない。

### 2.6 実装の土台（全体の作り）

**新しいファイル**

| ファイル | 中身 |
|---|---|
| `core/src/expand/geometry.rs` | 図形の関数（L1） |
| `core/src/locus.rs` | `locus` の行（L2）、作図の線の組、ドラッグの取っ手（N4） |
| `core/src/bigint.rs` | 自前の多倍長の整数と分数（D1。L4） |
| `core/src/eliminate.rs` | 媒介変数の消去（L4）、除く所（L5）、包絡線（L6） |
| `core/src/contour.rs` | 複素平面の経路（Z1）、経路の近くの特異点（Z2）、回転数（Z3） |
| `core/src/residue.rs` | 留数（Z3） |
| `core/src/pick.rs` | 押した点を式の上へ戻す（N4） |
| `web/src/lib/dragPoints.ts`・`dragPoints.test.ts` | 取っ手の一覧と、カーソル → スライダーの値（N4） |
| `core/tests/locus.rs`・`core/tests/complex_integral.rs`・`core/tests/pick.rs` | 物差し |

**データの形（下書き）**

```rust
// locus.rs
pub struct Locus {
    pub point: Vec<Expr>,          // M の成分（定義を展開した後。媒介変数 var を含む）
    pub var: String,               // 媒介変数の名前（t）
    pub range: (f64, f64),         // 範囲
    pub open: (bool, bool),        // 端を含まないか（L5 で使う）
    pub named: Vec<(String, Vec<Expr>)>,  // 作図の点（A, P …）の成分
    pub segments: Vec<(usize, usize)>,    // named の番号の組（結ぶ線分）
}
/// ドラッグの取っ手（N4）。画面の点の位置と、動かしたときに変えるスライダー
pub struct Handle {
    pub at: [f64; 3],              // 今の位置（表示中の座標）
    pub kind: HandleKind,
}
pub enum HandleKind {
    /// 1 つのパラメータで決まる点: その値を変えると曲線の上を動く。curve は (値, 点) を細かく取った列
    Along { param: String, curve: Vec<(f64, [f64; 3])> },
    /// 2 つ（3D は 3 つ）のパラメータの 1 次式で決まる点: p = p0 + J (a − a0)。J を解いて a を出す
    Free { params: Vec<String>, jacobian: Vec<f64> /* 3 × k */ },
    /// 欄の値（常微分方程式の初期値・測地線の始点）。画面側が欄を書き換える
    Field { which: String },
}

// eliminate.rs
pub struct Equation { pub poly: BigPoly, pub latex: String, pub completed: Option<String> /* 平方完成した形 */ }
pub enum Excluded { Point([f64; 2]), Part { pts: Vec<[f64; 2]>, text: Option<String> } }

// contour.rs
pub struct Piece { pub gamma: Expr, pub dgamma: Expr, pub var: String, pub a: f64, pub b: f64 }
pub struct Contour { pub pieces: Vec<Piece>, pub closed: bool, pub label: String }
```

**画面までの道**

1. `MeshResult` に足すもの（どれも getter を付ける。無いときは空）:
   - `locus_now: Vec<f64>`（今の点 3 つの座標）、`locus_ts: Vec<f32>`（曲線の頂点ごとの媒介変数の値。N4 のドラッグで使う）、`construction: Vec<f32>`（作図の線分の端の組。線分ごとに 6 個）
   - `locus_equation: String`（LaTeX。L4）、`locus_excluded: Vec<f64>`（`[種類, 点の数 n, x₀, y₀, …]` を続けて。種類 0: 孤立した点、1: 部分）・`locus_excluded_text: String`（L5）
   - `handles: Vec<f64>`（`[x, y, z, 種類, 名前の番号, …]`）と `handle_names: String`（N4）
   - `contour: Vec<f64>`（経路の点の列・向き・特異点と留数。Z4）
2. ビット 12（4096）`PLOT_LOCUS_EQUATION`: 方程式と除く所（L4・L5。1 秒かかることがある）を、**止まっているとき・式の ⚙ の「方程式を求める」がオンのときだけ**求める。`plot.worker.ts` 137 行のキャッシュの鍵にも足す
3. 取っ手（N4）は軽いので、ビットを使わずいつも返す
4. 複素数の値の表示は、文書 2 の V0（`core/src/value.rs` の `Values`）・V1（`valueText.ts`）を使う（D7）

## 3. 決めたこと（2026-11-25。全部おすすめの案で決まった）

| # | 内容 | 決まったこと |
|---|---|---|
| D1 | 消去法の係数の大きさ（`i128` ではあふれやすい） | **自前の小さな多倍長整数**（加減乗除と最大公約数だけ。300 行ほど）。依存を増やさない |
| D2 | 軌跡の命令の名前 | `\operatorname{locus}(M, t)`（範囲は媒介変数の範囲の欄。`\operatorname{locus}(M, t, 0, \pi)` でも書ける）。キーの名前は「軌跡」 |
| D3 | 除く所の出し方 | 図では**白抜きの丸（点）と点線（部分）**、式の下に文章 |
| D4 | 経路の上の特異点 | エラー（2.4） |
| D5 | ドラッグできる点（文書 6 で足した。おすすめの案） | (1) 1 つのパラメータで決まる点（`locus` の今の点、`P=(\cos a, \sin a)`）は、その曲線に沿って動く。(2) 2 つ（3D は 3 つ）のパラメータの 1 次式で決まる点（`A=(a,b)`・`(a+1, 2b)`）は自由に動く。(3) 常微分方程式の初期値・測地線の始点の欄が数だけなら、その欄を書き換える。それ以外の点は動かせない（押すと札に「動かせません（a と b の両方を使う曲がった式のため）」） |
| D6 | ドラッグの有効・無効（文書 6 で足した。おすすめの案） | 「グラフを押したら値を出す」の設定と関係なく、いつも有効。動かせる点は白い縁の輪で示し、輪の 12 画素以内で押し始めたときだけドラッグ（それ以外は今の視点の操作） |
| D7 | 複素積分の値の表示（文書 6 で足した。おすすめの案） | 文書 2 の V0・V1（複素数の値と書式）を先に入れ、Z1 はその上に乗せる。V0 が無いまま Z1 をやるなら、`integralValues` に虚部を足す最小限だけを Z1 に入れ、0 章に書く |

D5〜D7 は、`plan-roadmap.md` の「文書 6 は決めることを全部おすすめで決定済み」に従って、おすすめの案で決めた。違う案にしたいときは、この表を書き換えてから実装する。

## 4. ステップの一覧

| # | 内容 | 前提 | 大きさ | 担当 |
|---|---|---|---|---|
| L0 | 軌跡の物差し（テストの表） | — | 小 | C |
| L1 | 図形の関数（中点・内分・垂線の足・対称点・回転・2 直線の交点・重心など） | — | 小〜中 | C |
| L2 | `\operatorname{locus}`: 軌跡の曲線・今の点・残像・作図の線 | L1 | 中 | B |
| N4 | 点を押す・ドラッグする（押した点を式の上へ戻す、動く点・スライダーの点・初期値のドラッグ） | L2（ドラッグの (2)(3) と押した点は L2 の前でもよい） | 中 | B |
| L3 | 条件で決まる軌跡（`\{P \mid |P-A| = 2|P-B|\}`） | L1 | 小 | C |
| L4 | 媒介変数を消して、軌跡の方程式を出す | L2 | 大 | A |
| L5 | 除く所の判定 | L4 | 大 | A |
| L6 | 包絡線と、通過領域の境目を正確に | L4, M3 | 中〜大 | B |
| L7 | 交点で決まる点（値が複数ある点）の枝の追跡 | 文書 1 の R5 | 大 | A |
| Z0 | 複素積分の物差し | — | 小 | C |
| Z1 | $dz$ と複素平面の経路の書き方 | 文書 2 の V0（D7） | 中 | B |
| Z2 | 経路の近く・上の特異点 | Z1 | 中 | A |
| Z3 | 留数と回転数 | Z1 | 中 | B |
| Z4 | 描き方（経路の向き・特異点と留数・途中までの積分の値の軌跡） | Z1, Z3 | 中 | B |
| Z5 | 多価関数を経路に沿って続ける（$\oint \sqrt z\,dz$ を枝の切れ目で飛ばさない） | 文書 1 の R5 | 中 | A |
| Z6 | ⚙「z を複素数 x + iy として読む（複素関数 f(z)）」（2026-12-10 に利用者の要望で足した） | Z4 | 小 | B |

担当の理由は、各ステップの「担当」の行に 1 行で書いた。

**おすすめの順番**: L0 → L1 → L2 → N4 → L3（ここまでで「動く点の軌跡」が使えて、点をドラッグできる）→ Z0 →（文書 2 の V0）→ Z1 → Z2 → Z3 → Z4 → L4 → L5 → L6 →（文書 1 の R0〜R5）→ L7・Z5。Z6 は Z4 の後ならいつでもよい（2026-12-10 に足した。文書 1 の区切りの後にすぐ）。

Z を L4 より先にするのは、Z1〜Z4 が今の求積の上に乗る中くらいの大きさで、すぐ使えるようになるから。L4・L5 は多倍長の土台（D1）が要る大きい仕事。
L7 と Z5 は、N8 の「となりの点に一番近い枝を選ぶ」追跡と同じ仕組みなので、文書 1（`plan-riemann-topology.md`）の R5 で公開される `branch::continue_along` を使う。R0 の試作で N8 を止めると決まったら、L7・Z5 もやらない。

## 5. ステップごとの指示書

共通の決まり（`plan-math-notation.md` の 2.7 と同じ）: コメントと README は日本語。`cargo test --release`（`core/`）と `npm test`・`npm run check`（`web/`）が通ること。
新しい記法は `latex.ts` が構造を写すだけで、意味は計算エンジン（`expand.rs`・`equation.rs`）で決める。README の機能の一覧に、使い方と例を足す。
テストのエラーの中身は WASM 以外では読めない（`JsError` を作るとパニックする）ので、計算エンジンの内側の関数（`Result<_, String>` を返すもの。
`equation::compile`・`expand::expand`・`eval::Program`）をテストから呼ぶか、`std::panic::catch_unwind` で成功・失敗を見る（`core/tests/learning.rs` の `run`・`error_of` が手本）。

### L0: 軌跡の物差し

- **担当**: C（理由: 正解は手で決まっている表を、テストの形に写すだけ）
- **目的**: 以降のステップの完了の条件を、数で確かめられるようにする
- **触るファイル**: `core/tests/locus.rs`（新規）
- **やること**: 次の表を、正解と一緒にテストにする（初めは `#[ignore]` を付け、各ステップで外す）

  | 問題 | 正解（方程式） | 除く所 |
  |---|---|---|
  | $A(2,0)$、$P$ が単位円の上、$AP$ の中点 $M$ | $(x-1)^2 + y^2 = \frac14$ | なし |
  | 同じ。ただし $0 < t < \pi$ | 同じ | $y \le 0$ の部分（端の 2 点 $(\frac12, 0)$・$(\frac32, 0)$ を含む） |
  | $\left(\frac{1-s^2}{1+s^2}, \frac{2s}{1+s^2}\right)$、$s \in \mathbb R$ | $x^2 + y^2 = 1$ | 点 $(-1, 0)$ |
  | $(t^2, t^4)$ | $y = x^2$ | $x < 0$ の部分 |
  | 放物線 $y = x^2 + 2ax + a$ の頂点（$a$ が動く） | $y = -x^2 - x$ | なし |
  | $PA : PB = 2 : 1$（$A(0,0)$、$B(3,0)$） | $(x-4)^2 + y^2 = 4$ | なし |
  | 直線 $y = 2ax - a^2$ の包絡線 | $y = x^2$ | なし |
  | 同じ直線の、$0 \le a \le 1$ での通過領域 | 境目は $y = x^2$（$0 \le x \le 1$）、$y = 0$、$y = 2x - 1$ | — |

  曲線の比べ方: 描いた点の列のどの点も、正解の曲線から $10^{-9}$（表示範囲の幅に対する比）以内。正解の曲線を細かく取った点から見ても同じ（見落としが無い）。
- **実装の土台**

  ```rust
  // core/tests/locus.rs
  struct Case { src: &'static str, defs: &'static str, equation: &'static str /* 正解の多項式（計算エンジンの文字列） */,
                truth: fn(f64, f64) -> f64 /* 正解の陰関数 */, excluded: &'static [Excl] }
  enum Excl { Point(f64, f64), Part(fn(f64, f64) -> bool /* 除く部分の条件 */) }
  /// 描いた頂点が正解の曲線の上にあるか: |truth(p)| / |∇truth(p)| ≤ 1e-9 × 表示範囲の幅（勾配は中心差分）
  fn on_curve(pos: &[f32], truth: fn(f64, f64) -> f64, width: f64) -> f64 /* 最大のずれ */;
  /// 見落とし: 正解の曲線を 2000 点に取り（媒介変数で書ける正解は媒介変数で）、各点から描いた折れ線までの距離の最大
  fn coverage(pos: &[f32], truth_pts: &[[f64; 2]]) -> f64;
  /// 方程式の比べ方（L4 で外す）: 両方を有理数の係数の多項式にし、一番大きい次数の係数で割って全部の係数が一致
  fn same_poly(got_latex: &str, want: &str) -> bool;
  ```

  `run` は `core/tests/learning.rs` の `run` を写す（`plot` の 25 個の引数は位置で渡す）。範囲の欄は `plot` の `ranges` 引数（今の `&[0.0, 5.0]` の所）で渡す
- **やらないこと**: 実装
- **完了の条件**: 表がテストになっていて、今の状態で描けるもの（1 行目の曲線だけ。定義の行 `M=(A+P)/2` を `M` で描く）は通る
- **README**: 変えない

### L1: 図形の関数

- **担当**: C（理由: どの関数も教科書の式が決まっていて、手で書いた式と比べるだけで確かめられる）
- **目的**: 作図の言葉で点を定義できるようにする
- **触るファイル**: `core/src/expand/geometry.rs`（新規）、`core/src/expand.rs`（関数の名前の分岐）、`web/src/lib/latex.ts`、`web/src/lib/names.ts`、数式キーボードの定義
- **やること**: 展開の段で、ふつうの式（成分の組）に落とす関数を足す。すべて 2 次元と 3 次元の点で動く（回転と垂線の足は 2 次元だけでもよい）
  - `\operatorname{mid}(A,B)`、内分 `\operatorname{divide}(A,B,m,n)` $= \frac{nA + mB}{m+n}$（外分は $n$ を負に）、重心 `\operatorname{centroid}(A,B,C)`
  - `\operatorname{dist}(A,B)` と `|A-B|`（今の `abs` が組の長さになる。1.1）
  - 垂線の足 `\operatorname{foot}(P,A,B)`（直線 $AB$ へ）、対称点 `\operatorname{reflect}(P,A,B)`（直線 $AB$ について）・`\operatorname{reflect}(P,A)`（点 $A$ について）
  - 回転 `\operatorname{rotate}(P,A,\theta)`（$A$ の周りに $\theta$。2 次元）
  - 2 直線の交点 `\operatorname{meet}(A,B,C,D)`（直線 $AB$ と $CD$。平行なら値が無い点）
  - 外心・内心・垂心 `\operatorname{circumcenter}`・`\operatorname{incenter}`・`\operatorname{orthocenter}`
- **実装の土台**

  ```rust
  // core/src/expand/geometry.rs。どれも成分の式の Vec<Expr>（2 か 3 個）を受け取り、成分の式を返す（数値にしない。媒介変数 t を含んだまま）
  pub fn mid(a: &[Expr], b: &[Expr]) -> Vec<Expr>;                   // (a + b) / 2
  pub fn divide(a: &[Expr], b: &[Expr], m: &Expr, n: &Expr) -> Vec<Expr>; // (n a + m b) / (m + n)
  pub fn foot(p: &[Expr], a: &[Expr], b: &[Expr]) -> Vec<Expr>;      // a + ((p−a)·(b−a) / |b−a|²)(b−a)
  pub fn reflect_line(p: &[Expr], a: &[Expr], b: &[Expr]) -> Vec<Expr>; // 2 foot − p
  pub fn rotate(p: &[Expr], a: &[Expr], th: &Expr) -> Result<Vec<Expr>, String>; // 2 次元だけ
  pub fn meet(a: &[Expr], b: &[Expr], c: &[Expr], d: &[Expr]) -> Result<Vec<Expr>, String>;
      // 2 次元: クラメルの公式。分母 det = (b−a)×(d−c) が 0 になる所は、式の値が NaN（割り算のまま残せば自然にそうなる）
  pub fn circumcenter(a: &[Expr], b: &[Expr], c: &[Expr]) -> Vec<Expr>; // 3 次元は a,b,c の平面の中で
  pub fn incenter(..) -> Vec<Expr>;    // (|bc| a + |ca| b + |ab| c) / (|bc| + |ca| + |ab|)
  pub fn orthocenter(..) -> Vec<Expr>; // a + b + c − 2 × 外心（オイラー線）
  ```

  つなぐ所: `expand.rs` の、関数の名前で分ける所（1509 行の `"norm"` と同じ並び）に `"mid" | "divide" | …` を足し、引数を `self.mat(&args[k], &what)` で成分の列にして、上の関数を呼んで組（`Expr::Tuple`）で返す。
  **利用者の定義が先**: `expand.rs` で定義（`Def`）を引く所が先に当たるようにし、`mid(x) = …` を定義したら、そちらを使う（テストを 1 つ）。
  LaTeX は `\operatorname{mid}` を `@mid` ではなく関数の呼び出し `mid(…)` に写す（今の `\operatorname{tr}` などと同じ扱いか、`latex.ts` の演算子の表を見て合わせる）
- **やらないこと**: 円と直線の交点（値が 2 つある。L7）
- **完了の条件**: それぞれの関数の値が、手で書いた式と一致（$10^{-12}$。点を数で入れて比べる）。`M = \operatorname{mid}(A,P)` で L0 の 1 行目が描ける
- **壊してはいけないもの**: 同じ名前の利用者の定義（`mid(x) = …` を定義したら、そちらを優先する）
- **README**: 機能の一覧に「図形の関数」の段落

### L2: `\operatorname{locus}`

- **担当**: B（理由: 新しい行の種類を、計算エンジンの判定から画面の残像・作図の線まで通す。今の仕組み（定義・回転の残像）に乗る）
- **目的**: 動く点の軌跡を「曲線・今の点・残像・作図の線」として見せる
- **触るファイル**: `core/src/locus.rs`（新規）、`core/src/equation.rs`（行の種類の判定）、`core/src/lib.rs`、`web/src/lib/Viewer.ts`（残像。`rotationTrails` の仕組みを、スライダーの値が変わったときにも使えるようにする）、`web/src/lib/ExpressionItem.svelte`
- **やること**
  1. `\operatorname{locus}(M, t)`・`\operatorname{locus}(M, t, a, b)`: $t$ の範囲（省略時は媒介変数の範囲の欄）で $M$ を曲線にする
  2. $t$ がスライダーでもあるとき（同じ名前のパラメータがある）、スライダーの値の所の $M$ を点で描き、▶ で動かすと残像を残す（⚙ に「残像」のチェックと「消す」）
  3. ⚙ の「作図の線」: $M$ の定義に出てくる名前付きの点（$A$・$P$）を点で描き、定義の式に出てくる 2 点の組を線分で結ぶ（例: $AP$）。どの組を結ぶかは、L1 の関数の引数から決める（`mid(A,P)` なら $AP$）
  4. 2D 表示と 3D 表示の両方
- **実装の土台**

  ```rust
  // equation.rs の 665〜700 行の並び（critical_line の前）に:
  //   if let Some(p) = crate::locus::locus_line(source, params, space)? { return Ok(p); }
  // Plot に足す: Locus { curve: Box<Plot> /* Plot::Curve */, now: Option<[f64; 3]>, named: Vec<[f64; 3]>, segments: Vec<(usize, usize)>, ts: Vec<f64> }

  pub fn locus_line(source: &str, params: &Params, space: &Space) -> Result<Option<Plot>, String> {
      // 1. `@locus(` で始まる行だけ。引数は (点, 変数) か (点, 変数, a, b)
      // 2. 点が名前（M）なら、定義を引いて「定義の式の木」を残す（作図の線のため）。expand は木の写しにかけ、展開した成分を Locus.point に
      // 3. 作図の線: 定義の式の木をたどり、L1 の関数の引数と、2 つの名前付きの点の差（P − A）に出てくる名前の組を segments に（重複は除く）。
      //    名前付きの点は、その定義を展開した成分を named に。媒介変数を含んでよい（t の今の値で計算する）
      // 4. 曲線: 今の媒介変数の曲線と同じ道（Plot::Curve）。範囲は引数か、範囲の欄
      // 5. 今の点: params に var と同じ名前があれば、その値で point を計算（無ければ None）
      // 6. ts: 曲線の頂点ごとの媒介変数の値（N4 のドラッグで使う）。曲線を作る所で、頂点と同じ順に記録する
  }
  ```

  画面側:
  - `MeshResult` の `locus_now`・`construction`・`locus_ts`（2.6）を `types.ts` の `MeshData` に足し、`Viewer.ts` で今の点（太い点）と作図の線（細い灰色の線分）を描く
  - 残像: `recordRotationTrail` と同じ形の `recordParamTrail(id, value)` を足す。`App.svelte` で、`locus` の媒介変数と同じ名前のスライダーが変わったら（`paramsChanged` の所）、その式の `locus_now` を記録する。
    残像は点の列（古いものほど薄く）。⚙ の「残像」がオフなら記録しない、「消す」で `clearParamTrail(id)`
- **やらないこと**: 方程式（L4）、ドラッグ（N4）
- **完了の条件**: L0 の 1・2 行目の曲線が正しい（除く所は無視）。▶ で 1 周させたときに、残像と曲線が重なる（残像の点が、曲線の折れ線から 1 画素（表示範囲の幅の $\frac{1}{1000}$）以内）。作図の線の組が `mid(A,P)` で $\{AP\}$、`meet(A,B,C,D)` で $\{AB, CD\}$
- **壊してはいけないもの**: `orbit`・回転の残像
- **README**: 「軌跡」の段落。`orbit` の説明に「連続な媒介変数の軌跡は `locus`」

### N4: 点を押す・ドラッグする

- **担当**: B（理由: 画面の操作（視点の操作との区別）と計算エンジンの両方を触るが、どれも今ある押す仕組み・スライダーの入口に乗る）
- **目的**: `plan-math-notation.md` 7.3 の N4 の残り。押した点を、陰関数・媒介変数でも式の上の正確な点にする。動く点をグラフの上でつかんで動かせるようにする（Desmos の動かせる点）
- **前提**: 押した点（やること 1）とドラッグの (2)(3)（D5）は、L2 の前でもできる。`locus` の今の点のドラッグ（D5 の (1)）は L2 の後
- **触るファイル**: `core/src/pick.rs`（新規）、`core/src/locus.rs`（取っ手）、`core/src/lib.rs`（`pick_onto`・`handles`）、`web/src/lib/dragPoints.ts`・`dragPoints.test.ts`（新規）、`web/src/lib/Viewer.ts`、`web/src/App.svelte`、`web/src/lib/evalExpr.ts`、`core/tests/pick.rs`（新規）
- **やること**
  1. **押した点を式の上へ戻す**（今は陽関数だけ。1.3）:
     - 陰関数（2D の曲線 $F(x, y) = 0$・3D の面 $F(x, y, z) = 0$）: 押した点から `system::newton_onto` で面へ寄せる。寄せた点が押した点から 3 画素より遠ければ、元の点のまま（別の枝へ飛んだ）
     - 媒介変数の曲線 $\mathbf r(t)$: $\lvert \mathbf r(t) - \mathbf p\rvert^2$ を最小にする $t$ を、粗い格子（256 点）で一番近い所から始めてニュートン法で詰める。札に「$t = 1.0472$」も出す
     - 媒介変数の曲面 $\mathbf r(u, v)$: 同じことを 2 変数で（格子 32 × 32 → ガウス・ニュートン法）。札に $(u, v)$
     - 計算は 1 点なので、画面のスレッドの WASM（`evalExpr.ts` が使っているもの）で `pick_onto` を呼ぶ（計算担当のスレッドへは送らない）
  2. **ドラッグの取っ手**（D5）を、計算エンジンが図形と一緒に返す（`MeshResult` の `handles`）:
     - 点の行・点の定義の行（`A=(a,b)`）で、成分が使うパラメータを調べる。1 つなら「曲線に沿って」（そのパラメータをスライダーの最小〜最大で 256 点動かした点の列を `curve` に）、
       2〜3 個で成分がパラメータの 1 次式なら「自由」（ヤコビ行列を記号微分で作り、定数か確かめる）、それ以外は取っ手なし
     - `locus` の今の点: 「曲線に沿って」。`curve` は L2 の曲線の頂点と `locus_ts`
     - 常微分方程式の初期値・測地線の始点: 欄の式が数だけのとき「欄」
  3. **ドラッグの操作**（D6）: `Viewer.ts` に取っ手の一覧を持たせ、白い縁の輪で描く。`pointerdown` が輪の 12 画素以内なら、視点の操作（OrbitControls）を止めてドラッグにする。
     `pointermove` ごとに、カーソルの下の点（2D は表示の平面、3D は `grabPlane` と同じ面）を求め、`onDragHandle(id, k, point)` で画面側に知らせる
  4. 画面側（`dragPoints.ts`）で、点 → スライダーの値に直して `setParam` に渡す:
     - 曲線に沿って: `curve` の折れ線のうち、**今の値の近くから順に**探して一番近い所の値（自分と交わる曲線で、交点の向こうの枝へ飛ばないため。今の値の前後 $\frac{1}{8}$ の範囲で 2 画素以内の点があればそこを使い、無ければ全体から）。線分の中は直線で補間
     - 自由: $\mathbf a = \mathbf a_0 + J^{+}(\mathbf p - \mathbf p_0)$（$J^{+}$ は擬似逆行列。2D で 2 つのパラメータなら $J$ の逆行列）
     - 欄: 欄の文字を、刻み（表示範囲の幅の $10^{-3}$ に丸めた数）で書き換える
  5. ドラッグしている間は粗い描画（`isCoarse` に `draggingHandle` を足す。`PLOT_NO_REFINE`・注目する点を求めない）、離したら細かく描き直す
- **実装の土台**

  ```rust
  // core/src/pick.rs
  pub enum Onto { Implicit, Curve { t: f64 }, Surface { u: f64, v: f64 } }
  /// 押した点 p（表示中の座標）を、source の図形の上へ戻す。戻せなければ None（画面側は元の点のまま）
  pub fn onto(source: &str, params: &Params, space: &Space, p: [f64; 3], tol: f64) -> Result<Option<([f64; 3], Onto)>, String> {
      // 1. equation::compile_with で Plot を作り、種類で分ける
      // 2. Implicit { prog, .. }: system::newton_onto_in(&[&prog], &[p], h, dims)。|q − p| > tol なら None
      // 3. Curve { sets, .. }: 各成分の Program で t の格子 256 点の距離 → 最小の所から
      //    t ← t − g'(t)/g''(t)（g = |r(t) − p|²。微分は中心差分で十分。1 点だけなので）を 30 回まで。範囲の外へ出たら端に止める
      // 4. Surface: 同じことを (u, v) で
  }
  #[wasm_bindgen] pub fn pick_onto(source: &str, param_names: &str, param_values: &[f64], p: &[f64]) -> Vec<f64>;
      // [x, y, z, 種類, t または u, v]。戻せなければ空

  // core/src/locus.rs（取っ手）
  pub fn handles_of(plot: &Plot, defs: &Defs, params: &Params, sliders: &[(String, f64, f64)]) -> Vec<Handle>;
  ```

  ```ts
  // web/src/lib/dragPoints.ts（画面に依らない純粋な関数。テストしやすくする）
  export type Handle =
    | { kind: 'along'; param: string; curve: Float64Array /* [値, x, y, z, …] */ }
    | { kind: 'free'; params: string[]; at: [number, number, number]; jacobian: number[] /* 3 × k */; values: number[] }
    | { kind: 'field'; which: string }
  /** カーソルの下の点 p から、新しいパラメータの値。動かせなければ null */
  export function valuesFor(h: Handle, p: [number, number, number], now: Record<string, number>, pixel: number): Record<string, number> | null
  ```

  つなぐ所:
  - `Viewer.ts`: `poiData` と同じ形の `handleData = new Map<number, Float64Array>()`、`setupPick` の `pointerdown` の前に取っ手の当たり判定を足す（当たれば `controls.enabled = false` にして、`pointerup` で戻す）。当たり判定は `pickAtScreen` の注目する点の探し方（画面の距離）を使う
  - `App.svelte`: `viewer.onDragHandle = (id, k, p) => { const v = valuesFor(…); for (…) setParam(item, v, 0) }`。`handlePick` の後半（陽関数で計算し直す所）の前に、陰関数・媒介変数なら `pick_onto` を呼ぶ
- **やらないこと**: 2 つの式の交点を注目する点にすること（別の計画）。陰関数・媒介変数の曲線の注目する点（接線が水平・垂直の点）。点の行の式そのものを書き換えるドラッグ（`A=(1,2)` の数を書き換える。式の文字を変えない、2.5）
- **完了の条件**（`core/tests/pick.rs` と `dragPoints.test.ts`）
  - 陰関数 $x^2 + y^2 = 4$ の線の近く（$(1.43, 1.41)$）を押すと、戻した点で $\lvert x^2 + y^2 - 4\rvert < 10^{-12}$、押した点からのずれが表示範囲の幅の $\frac{1}{200}$ 以内
  - 球 $x^2 + y^2 + z^2 = 4$ の面の点でも同じ
  - 媒介変数の曲線 $(\cos t, \sin 2t)$ で $(\cos 1, \sin 2)$ の近くを押すと $t = 1$（$10^{-10}$）
  - ドラッグ（`valuesFor` の単体テスト）: `A=(a,b)` の取っ手を $(1.5, -0.5)$ に動かすと $a = 1.5$、$b = -0.5$。`(a+1, 2b)` なら $a = 0.5$、$b = -0.25$。
    `P=(\cos a, \sin a)`（$a \in [0, 2\pi]$）を $(-1, 0)$ に動かすと $a = \pi$（$10^{-2}$。折れ線の補間）
  - 自分と交わる曲線 $(\sin 2a, \sin 3a)$ の取っ手を、交点（原点）を通るようにまっすぐ動かしても、$a$ が連続に変わる（1 回の動きで $\frac{1}{8}$ 周より大きく飛ばない）
  - ドラッグの 1 回の更新（`pointermove` から描き直しまで）が、L0 の 1 行目の軌跡で 50 ms 以内（デスクトップ。粗い描画）
- **壊してはいけないもの**: 視点の操作（取っ手の輪の外で押したとき）、「グラフを押したら値を出す」がオフのときの動き（取っ手のドラッグは D6 でいつも有効だが、印と札は出さない）、陽関数の注目する点
- **README**: 「点を押すと値が出る」の段落に、陰関数・媒介変数の値と、「点をドラッグする」の段落（動かせる点の 3 種類と例）
- **終わったら**: `plan-math-notation.md` の 0 章に N4 の行を足し、7.3 の N4 を「済み」にする

### L3: 条件で決まる軌跡

- **担当**: C（理由: 今の集合の書き方の読み替えを 1 つ足すだけで、正解の円が決まっている）
- **目的**: 「〜をみたす点 $P$ の軌跡」を、点の名前のまま書けるようにする
- **触るファイル**: `core/src/expand.rs`、`core/src/logic.rs`、`web/src/lib/latex.ts`（1252 行の集合の変換）
- **やること**: 集合の書き方 `\{P \mid |P-A| = 2|P-B|\}` で、$P$ を表示中の座標の点 $(x, y)$（3D なら $(x, y, z)$）に読み替える（今は `\{(x,y) \mid …\}` の形。点の名前 1 文字だけの形を足す）。`|P-A|` は L1 の長さ。角の条件 `\angle APB = \frac{\pi}{2}` は、内積で `(A-P)\cdot(B-P) = 0` に落とす（ただし $P \ne A, B$ を除く所として出す。L5 の後）
- **実装の土台**

  ```rust
  // logic.rs の parse_formula（⦃点∣条件⦄ を読む所）で、点が 1 つの名前（Var）で、その名前が定義にも座標にも無いときだけ:
  //   名前 P を、表示中の座標の組 (x, y)（3D は (x, y, z)）に置き換えた条件を作る（Expr::substitute で Var("P") → Tuple(座標)）。
  //   P が定義済みの点の名前なら、今までどおり（定義の点が条件をみたすか）にし、置き換えない
  // ∠APB は latex.ts で @angle(A, P, B) に写し、expand.rs で acos((A−P)·(B−P) / (|A−P||B−P|)) にする。
  //   「= π/2」の等式だけは、割り算の無い (A−P)·(B−P) = 0 に直す（P = A・B で 0/0 にならないように）
  ```

- **完了の条件**: L0 の 6 行目（アポロニウスの円）が描ける。`\{P \mid \angle APB = \frac{\pi}{2}\}`（$A(-1,0)$、$B(1,0)$）が単位円になる
- **README**: 「軌跡」の段落に足す

### L4: 媒介変数を消して、軌跡の方程式を出す

- **担当**: A（理由: 消去・因数分解・余分な因子の捨て方を間違えても、それらしい式が出てしまい、見た目では気づきにくい）
- **目的**: 軌跡の方程式を、正確な多項式で出す
- **触るファイル**: `core/src/bigint.rs`（新規。D1）、`core/src/groebner.rs`（多倍長の係数・変数の数を 4 まで）、`core/src/eliminate.rs`（新規）、`core/src/lib.rs`（ビット 4096）、`web/src/lib/types.ts`・`plot.worker.ts`・`ExpressionItem.svelte`（式の下の表示と ⚙ の「方程式を求める」）
- **やること**
  1. D1 の多倍長の有理数を入れ、`Rat` を置き換える（今の交点の計算も同じものを使う。あふれて諦める場合が減る）
  2. $x - X(t) = 0$、$y - Y(t) = 0$（3D なら $z$ も）を、有理数係数の多項式にする。三角関数は $s = \tan\frac t2$ で $\cos t = \frac{1-s^2}{1+s^2}$、$\sin t = \frac{2s}{1+s^2}$ に置き換えて分母を払う（$\cos 2t$ などは倍角の公式で先に $\cos t$・$\sin t$ の多項式にする）。$e^t$ などが残る式は諦める
  3. $t$（または $s$）を先頭にした辞書式順序で基底を求め、$t$ を含まない元を取り出す（消去定理）。2 つ以上あれば、平面の曲線では最大公約数、空間の曲線では全部を連立にする
  4. 結果を因数分解（有理数の範囲。重根の部分を除く）し、軌跡に乗らない因子（曲線の点を代入して 0 にならない因子）を捨てる
  5. スライダーの値は、そのときの値（有限桁の小数）を分数にして使う。式の下に「軌跡の方程式: $4x^2 - 8x + 4y^2 + 3 = 0$」と、平方完成できる 2 次式なら「$(x-1)^2 + y^2 = \frac14$」も出す
  6. ⚙ の「方程式を求める」（既定はオン）。ビット 4096 は、これがオンで、止まっているときだけ立てる（動かしている間は求めない。`PLOT_POI` と同じ考え）
- **実装の土台**

  ```rust
  // core/src/bigint.rs（D1。依存を増やさない）
  #[derive(Clone, PartialEq, Eq)] pub struct BigInt { neg: bool, mag: Vec<u32> /* 下の桁から。0 は空 */ }
  impl BigInt { pub fn from_i128(v: i128) -> Self; pub fn add(&self, o: &Self) -> Self; pub fn sub(..); pub fn mul(..);
               pub fn divrem(&self, o: &Self) -> (Self, Self) /* 筆算（クヌースの D） */; pub fn gcd(..) /* ユークリッド */; pub fn to_f64(&self) -> f64; }
  #[derive(Clone, PartialEq, Eq)] pub struct BigRat { n: BigInt, d: BigInt /* d > 0、既約 */ }
  // groebner.rs: Rat の演算（add・mul・div・is_zero・from_f64 の連分数）を BigRat で同じ名前に実装し、型だけ置き換える。
  //   Mono を [u16; 4] にし（t, x, y, z）、lex を「消したい変数が先頭」の順にする。今の solve は 4 つ目を 0 のまま使う
  //   計算の打ち切り: 係数の桁数（mag の長さ）の合計と、経った時間（timing の時計）で、1 秒を超えたら None

  // core/src/eliminate.rs
  pub fn eliminate(coords: &[Expr], var: &str, params: &Params, budget_ms: f64) -> Result<Option<Equation>, String> {
      // 1. trig_to_rational: 式の木の中の cos(k t)・sin(k t) を、倍角の公式で cos t・sin t の多項式にし、
      //    さらに cos t → (1−s²)/(1+s²)、sin t → 2s/(1+s²)。t がほかの形（e^t・t そのものと三角関数の混在）で残れば Ok(None)
      //    （t そのものだけ・多項式だけなら置き換えない）
      // 2. 各成分 X_k(s) = P_k(s)/Q_k(s) にして、多項式 Q_k(s)·x_k − P_k(s) と、分母が 0 にならない条件 w·Π Q_k − 1（ラビノビッチの変数 w。
      //    変数が 5 つになるときは、分母が全部同じなら 1 つだけ）を作る
      // 3. groebner(lex: w > s > x > y (> z)) → s・w を含まない元を集める。平面なら最大公約数を 1 つの多項式に
      // 4. 因数分解: 有理数の範囲で、無平方分解（f / gcd(f, ∂f)）と、1 変数に代入した因数を持ち上げる簡単な方法。
      //    曲線の点（t の格子 64 点で計算した (x, y)）を代入して |値| が 1e−8（正規化した係数で）を超える因子を捨てる
      // 5. latex: 項を次数の高い順、x の次数の高い順に。2 次式なら平方完成を試す（x²・y² の係数が等しい・xy の項が無い）
  }
  ```

  つなぐ所: `lib.rs` の `plot` の中、`build` の直後で `if flags & FLAG_LOCUS_EQUATION != 0 { if let Plot::Locus { .. } = &plot { … } }`。結果は `MeshResult` の `locus_equation`。
  `bench.rs` に、L0 の 1 行目と 5 行目の消去の時間を 1 行ずつ足す
- **やらないこと**: 媒介変数が 2 つ以上（曲面の軌跡）。消去に 1 秒以上かかる式（打ち切って「方程式は求められません」）
- **完了の条件**: L0 の方程式の列が、L3 の条件の行を除いて全部一致（定数倍を除いて係数が同じ）。どの式も 200 ms 以内（`bench.rs` に 1 行）
- **壊してはいけないもの**: 今の交点の計算（`groebner::solve`）の結果と時間（`bench.rs` の交点の行が 1.2 倍を超えて遅くならない）
- **README**: 「軌跡」の段落に「方程式」。多項式に直せる式の範囲を書く

### L5: 除く所の判定

- **担当**: A（理由: 数値で点ごとに調べるので、短い除外部分・端の点の見落としが起こりやすく、正しいかを見た目で判断できない）
- **目的**: 方程式の図形のうち、範囲の制限で届かない所を出す
- **触るファイル**: `core/src/eliminate.rs`、`core/src/lib.rs`（`locus_excluded`）、描画（`Viewer.ts` の白抜きの丸・点線）
- **やること**
  1. L4 の方程式の曲線を、今の 2D の陰関数の道で点の列にする
  2. 曲線の点 $\mathbf p$ ごとに、$X(t) = p_x$、$Y(t) = p_y$ をみたす実数の $t$ が範囲の中にあるかを調べる（L4 の基底で $t$ の多項式にし、`groebner.rs` の実根の求め方で根を出す）
  3. 届く・届かないが変わる所を二分法で詰め、届かない部分を「部分」（点線）と「孤立した点」（白抜きの丸）に分ける。$s = \tan\frac t2$ で抜ける $t = \pi$ の点は、別に代入して調べる
  4. 文章にする: 孤立した点は「ただし点 $(-1, 0)$ を除く」、部分は、座標 1 つの不等式で書けるなら「ただし $x \ge 0$ の部分」、書けなければ「点線の部分を除く」
- **実装の土台**

  ```rust
  pub fn excluded(eq: &Equation, coords: &[Program] /* X(t), Y(t) */, var_basis: &[BigPoly] /* L4 の基底（t を含む元） */,
                  range: (f64, f64), open: (bool, bool), dom: Domain) -> Vec<Excluded> {
      // 1. 曲線の点: eq.poly を Program にして、今の 2D の陰関数の道（mesh の 2D 曲線）で折れ線にする（点の間隔は表示範囲の 1/400）
      // 2. reach(p) -> bool: 基底の元に (x, y) = p を代入して t（または s）の 1 変数の多項式にし、実根を出す。
      //    s のときは t = 2 atan s に戻す。根のどれかが範囲の中（open なら端を除く）にあれば true。
      //    s = ∞（t = π）は別に: X(π), Y(π) が p と一致し、π が範囲の中なら true
      // 3. 折れ線の点ごとに reach。true と false が入れ替わる線分で二分法（40 回）
      // 4. false の連続した区間 → Part（点の数が 1 つだけなら Point）。孤立した点の候補は別にも出す:
      //    t → ±∞・s → ∞ の極限の点（X, Y の分子と分母の次数から）と、L4 で捨てなかった因子の孤立した実点。それぞれ reach で確かめる
      // 5. 文章: Part の点が全部 x ≥ c（または ≤・y について）をみたし、残りがみたさないなら「x ≥ c の部分」。c は端の点の座標
  }
  ```

  開区間: 範囲の欄は `\le` だけなので、`\operatorname{locus}(M, t, 0, \pi)` の後ろに `open` の印を書ける形（`\operatorname{locus}(M, t, 0 < t < \pi)`）を足す
- **完了の条件**: L0 の「除く所」の列が全部一致
- **危ない所**: 端の点が含まれるかどうか（開区間・閉区間）は、範囲の欄の `<` と `\le` から決める。範囲の欄が `\le` しか書けないなら、`locus` の引数で開区間を書けるようにする
- **README**: 「軌跡」の段落に「除く所」

### L6: 包絡線と、通過領域の境目

- **担当**: B（理由: 消去（L4）と今の $\exists$ の上に乗る組み合わせで、新しいアルゴリズムは境目の和だけ）
- **目的**: 直線や曲線の族が動いてできる包絡線と通過領域を、正確な境目で描く
- **触るファイル**: `core/src/equation.rs`（`quantified`・`envelope_line`）、`core/src/eliminate.rs`
- **やること**
  1. `\operatorname{envelope}(F, a)`（$F(x, y, a) = 0$ の族）: $F = 0$ と $\partial_a F = 0$（M3 の記号微分）から $a$ を消す（L4）。消せない式は、2 つの等式の連立として $(x, y, a)$ の空間の曲線を描いて、$(x, y)$ に射影する
  2. `\exists a \in [a_0, a_1],\ F(x,y,a) = 0` の領域（通過領域）の境目は、包絡線のうち $a$ が範囲に入る部分と、端の曲線 $F(x, y, a_0) = 0$・$F(x, y, a_1) = 0$ の和に含まれる。境目をこの和から作り、塗る所は今の近似（32 等分）を、境目で分けた小さな領域ごとに 1 点で判定し直す
- **実装の土台**

  ```rust
  // equation.rs の行の振り分けに envelope_line（@envelope(F, a) だけの行）を足す
  fn envelope_line(source: &str, params: &Params, space: &Space) -> Result<Option<Plot>, String> {
      // F と Fa = diff::diff(F, a) を作り、eliminate::eliminate_system(&[F, Fa], a, params, 1000.0) で a を消す
      //   （L4 の eliminate の「x − X(t)」の代わりに、多項式の等式をそのまま渡す版）
      // 消せたら Plot::Implicit（2D の曲線）。消せなければ (x, y, a) の 2 つの等式の連立（今の連立の道）を描き、a の座標を落として射影
  }
  // quantified（1732 行）の、中身が等式で範囲が [a0, a1] の場合に:
  //   boundary = 包絡線の a が範囲に入る部分（L5 の reach と同じく、点ごとに a を解いて範囲を見る）∪ F(x, y, a0) = 0 ∪ F(x, y, a1) = 0
  //   境目の曲線を描き、塗りは、境目で区切られた画素のかたまり（2D の格子の連結成分）ごとに代表の 1 点で ∃ を判定し直す
  ```

- **完了の条件**: L0 の 7・8 行目。通過領域の境目が、$a$ を $10^4$ 等分して重ねた図の境目と $10^{-6}$ 以内
- **README**: 「$\exists$」の段落の「近似が混ざる」を、多項式の族では正確になると書き直す

### L7: 交点で決まる点の枝の追跡

- **担当**: A（理由: 枝の取り違え・合流点の扱いを間違えると、つながり方の違う曲線が見た目にはそれらしく描けてしまう）
- **目的**: 「$P$ を通る直線が放物線と交わる点 $Q$」のように、値が 2 つ以上ある点の軌跡を、枝ごとにつながった曲線で描く
- **前提**: 文書 1 の R0 で N8 を続けると決まり、R5 の `branch::continue_along` が使えること
- **R5 からの申し送り（2026-12-10。文書 1 の 0 章の R5 の行）**: 入口は `graph_core::branch::follow(vs: &dyn ValueSet, path: &[C], start: C) -> Followed`（値の列だけなら `continue_along`）。
  交点の集合は `branch::ValueFn { sheets: 2, f }` で書ける（`f(xs, ys)` が点ごとに 2 つずつ値を並べ、実の交点が無ければ NaN で埋める。$t$ は `xs`、`ys` は 0。経路は実の $t$ の格子を `C::new(t, 0.0)` にした列）。
  出発の値ごとに 1 回ずつ呼ぶ。空の所からは出発できないので、値のある $t$ から両向きに続ける。値が無くなる・合流する所（判別式の零点）では止まり、
  `stop` に詰めた最後の点 `z`・値 `w`（区間の 2⁻²⁴ まで）と理由（`Vanished` か `Ambiguous`。どちらも判別式の零点で起きる）が入って、先の値は NaN。
  同じ向きの 2 本の `stop.w` が同じ点なら、そこで 1 本につなぐ（`core/tests/riemann_follow.rs` の `meet_points_vanish_past_the_tangent` が単位円と $y = t$ の例）。
  注意: 出発の点で 2 つの値が重なっている（判別式がちょうど 0）と出発できない（`StopWhy::Start`）。並びの番号では追わないので、`f` が返す 2 つの順番は点ごとにばらばらでよい
- **やること**: `\operatorname{meet}` に円・2 次曲線を足し、$t$ を細かく動かしながら、前の $t$ の値に一番近い解を選んで枝をつなぐ。枝が合流する所（重解）では分けて描く
- **実装の土台**

  ```rust
  // 円と直線の交点は、2 次方程式の解の集合 {q₊(t), q₋(t)}。これを branch.rs の ValueSet として渡す:
  struct MeetSet { a: Vec<Program>, b: Vec<Program>, c: Vec<Program> /* 2 次方程式の係数（t の式） */ }
  impl ValueSet for MeetSet { fn values(&self, t: C) -> Vec<C>; } // 判別式が負の所は空（実の交点が無い）
  // 曲線は、実の t の格子の上で continue_along を呼び、値の集合の大きさが 2 → 0 に変わる所（判別式の零点）で枝を閉じる。
  // 判別式の零点では 2 つの枝が出会うので、そこで 2 本の折れ線を 1 本につなぐ（円の「t = ±1」の所）
  ```

- **完了の条件**: 単位円と直線 $y = t$ の交点 2 つが、$t = \pm 1$ でつながった 1 つの円として描ける

### Z0: 複素積分の物差し

- **担当**: C（理由: 正解は教科書で決まっている表を、テストの形に写すだけ）
- **触るファイル**: `core/tests/complex_integral.rs`（新規）
- **やること**: 次の表をテストにする（初めは `#[ignore]`）

  | 積分 | 正解 |
  |---|---|
  | $\oint_{\lvert z\rvert=1} \frac{dz}{z}$ | $2\pi i$ |
  | $\oint_{\lvert z\rvert=2} \frac{e^z}{z-1}\,dz$ | $2\pi i e$ |
  | $\oint_{\lvert z\rvert=1} \bar z\,dz$ | $2\pi i$（正則でない例） |
  | $\int_0^{1+i} z^2\,dz$（線分） | $\frac{(1+i)^3}{3}$ |
  | 折れ線 $0 \to 1 \to 1+i$ の $\int z^2\,dz$ | 同じ（経路によらない） |
  | $\oint_{\lvert z\rvert=1} \frac{dz}{z-0.999}$ | $2\pi i$（極が経路に近い） |
  | $\oint_{\lvert z\rvert=1} \frac{dz}{z-1}$ | エラー（経路の上の極） |
  | $\oint_{\lvert z\rvert=4} \frac{dz}{\sin z}$ | $-2\pi i$（中の極 $0, \pm\pi$ の留数 $1, -1, -1$ の和が $-1$） |
  | $\operatorname{Res}_{z=i} \frac{1}{1+z^2}$ | $-\frac i2$ |
  | $\operatorname{Res}_{z=0} e^{1/z}$ | $1$（真性特異点） |

  誤差の目安は $10^{-10}$（経路に近い極は $10^{-8}$）
- **実装の土台**

  ```rust
  // 値は、展開してから Program で計算した複素数で比べる（1.2 の確かめと同じ道。エラーの中身も Result<_, String> で読める）
  fn cval(src: &str, defs: &str) -> Result<C, String> {
      let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &Default::default()));
      let e = graph_core::expand::expand(&graph_core::parser::parse(src).map_err(|e| e.to_string())?, &Default::default())?;
      let p = graph_core::eval::Program::compile_with(&e, &[], &Default::default())?;
      let mut o = [C::new(0.0, 0.0)];
      p.eval_batch(&[], &mut o);
      Ok(o[0])
  }
  // 表の行は、LaTeX の形（`\oint_{|z|=1}\frac{1}{z}\,dz`）を latex.ts が写した計算エンジンの文字列で書く。
  // 写し方が決まるのは Z1 なので、L0 と同じく #[ignore] を付けて置き、Z1 で文字列を確かめてから外す。
  // 今でも書ける「手で媒介変数にした形」（@int(s,0,2*pi)(…)）の行を、各行の隣に 1 つずつ置く（今の値を守るため。1・2 行目は今も通る）
  ```

- **完了の条件**: 表がテストになっている。手で媒介変数にした形の 1・2 行目は、今の状態で通る

### Z1: $dz$ と複素平面の経路の書き方

- **担当**: B（理由: 今の `@intset` の展開と記号微分に乗せる。新しいのは経路の読み取りと、$z$ を束縛変数にする判定）
- **目的**: `\oint_C f(z)\,dz` を、そのまま書いて計算できるようにする
- **前提**: 文書 2 の V0・V1（複素数の値の表示。D7）
- **触るファイル**: `core/src/contour.rs`（新規）、`core/src/expand.rs`（`region_integral` の振り分け）、`web/src/lib/latex.ts`（`integralKinds` の分類の表示）、`web/src/App.svelte`（`integralValues` を V0 の値にする）
- **やること**
  1. `@intset(…; {d_z})` で、次のどれかなら複素積分にする:
     - 経路が複素数の式 1 つと媒介変数の範囲（`\{e^{it} \mid 0 \le t \le 2\pi\}`）→ $\gamma(t)$
     - 経路が円の条件 `|z-a| = r` → $\gamma(t) = a + r e^{it}$、$0 \le t \le 2\pi$（反時計回り）
     - 定積分の端が複素数 `\int_{a}^{b} f(z)\,dz` → 線分 $\gamma(t) = a + t(b - a)$
     - 折れ線 `\int_{[a, b, c]}`（点の並び）→ 線分の和
     - 名前で定義した経路 `\gamma(t) = …` を `\oint_{\gamma}` で使う
  2. 展開: $\int f(\gamma(t))\,\gamma'(t)\,dt$。$\gamma'$ は M3 の記号微分。被積分関数の $z$ を $\gamma(t)$ に置き換える（座標の $z$ ではない。`\int … dx` の $x$ と同じく束縛変数）。`\bar z`・`\operatorname{Re} z`・`|z|` もそのまま置き換える
  3. `|dz|`（弧長）は $\lvert\gamma'(t)\rvert\,dt$
  4. 分類の表示: 「複素積分（経路: 円 $\lvert z\rvert = 1$、反時計回り）」
- **実装の土台**

  ```rust
  // core/src/contour.rs
  pub fn read_path(vars_e: &Expr, chains: &[Expr], params: &Params) -> Result<Option<Contour>, String> {
      // 振り分け（どれにも当たらなければ Ok(None) で今までの道）:
      //   (a) vars_e が Var("z") で、chains が 1 つの等式 abs(z − a) = r → Circle。a・r は定数かパラメータの式（Program で値を確かめ、r > 0）
      //   (b) vars_e が z 以外の式（e^(i t)）で、chains が媒介変数の範囲 1 つ → Param
      //   (c) 点の並び（Expr::List）→ 折れ線
      //   (d) 名前 → 定義の関数 γ(t) を引く。範囲は定義の範囲か、媒介変数の範囲の欄
      // 各片で dgamma = diff::diff(&gamma, var)
  }
  pub fn integrand(c: &Contour, body: &Expr, arc: bool /* |dz| */) -> Vec<(Expr /* f(γ(t))·γ'(t) */, String, f64, f64)> {
      // body の Var("z") → gamma、conj(z)・re(z)・abs(z) はそのまま置き換えれば式の意味が合う。
      // arc なら γ' の代わりに abs(γ')
  }
  ```

  つなぐ所: `expand.rs` の `region_integral`（3371 行）の先頭、`diffs` に `"z"` があり（`{d_z}`）、`contour::read_path` が `Some` を返したら、
  片ごとに `Expr::Binder { op: "int", var: t, args: [a, b], body: integrand }` を作って足し、それを `self.integral` に渡す（今の 1 重の積分の道）。
  `\int_a^b f(z)\,dz` の端が複素数のときは、`integral`（2176 行）の中で端の値が実数でないことを見て、線分の経路にする。
  **座標の $z$ との区別**: 経路が上の (a)〜(d) のどれかに当たったときだけ、$z$ を束縛変数にする。`\iiint … dz` の今の形は、`diffs` に `x`・`y` も並ぶので当たらない
- **やらないこと**: 経路を等式の曲線（`x^2+y^2=1`）で書く形の複素数版（円は上の `|z-a|=r` で足りる。ほかの形は需要を見て）
- **完了の条件**: Z0 の表のうち、極が経路に近い・上にある行と留数の行を除いて通る。値が画面に複素数で出る（V1 の書式）
- **壊してはいけないもの**: 3 次元の座標 $z$ を使う今の積分（`\iiint … dz` など。`d_z` の意味は、経路が複素数のときだけ変える）。`core/tests/notation.rs` の積分の行
- **README**: 積分の段落に「複素積分」

### Z2: 経路の近く・上の特異点

- **担当**: A（理由: 特異点の探し方と、経路の上か近くかの判定の閾値を間違えると、正しくない値を黙って返す）
- **目的**: 極が経路に近くても正しく、経路の上ならエラーにする
- **触るファイル**: `core/src/contour.rs`、`core/src/quad.rs`（複素数の版）、`core/src/expand.rs`（`closed_integral_value` の複素数の道）
- **やること**
  1. まず NaN の原因を確かめる（1.2 の調べでは、値が複素数の中身は `as_real` で NaN になり、適応型の求積を通らずに決まった点の数の `integral_checked` に落ちている。そのとおりか確かめる）
  2. 値が複素数の 1 重の定積分にも、適応型の求積の道を作る: 実部と虚部を同時に積む `quad::integrate_split_c`（分割は 2 つの誤差の大きい方で決める）
  3. 被積分関数の特異点を、複素平面で探す（下の土台）。経路からの距離が小さければ、その点に一番近い $t_0$ で区間を分け（`integrate_split_c` の `cuts`）、端に点を集める
  4. 距離がほぼ 0（経路の上）ならエラー「経路の上に特異点があります（$z \approx 1$）」
  5. 特異点を探せない式（特殊関数・場合分け）は、今の適応型の求積のまま。値が有限でなければエラー「経路の近くに特異点がある可能性があります」
- **実装の土台**

  ```rust
  // quad.rs
  pub fn integrate_split_c(f: &mut dyn FnMut(&[f64], &mut [C]), a: f64, b: f64, cuts: &[f64], tol: Tol, budget: &Budget) -> Result<C, Trouble>;
  // integrate_split と同じ形。区間ごとの誤差は max(|K−G| の実部, 虚部)。今の integrate_split を、値の型だけ違う共通の中身にしてもよい

  // contour.rs
  /// f（z の式）の特異点のうち、経路の近く（表示範囲の幅の 1/10 以内）にあるもの
  pub fn near_singularities(f: &Expr, c: &Contour, params: &Params) -> Vec<C> {
      // 1. z を x + i·y に置き換えた式の 1/f を Program（変数 x, y）にする
      // 2. 種: 経路の上の 512 点のうち |f| が両隣より大きい点と、そこから法線の向きに ±(経路の長さの 1/64) ずらした点
      // 3. 各種から、g = 1/f の零点を複素数のニュートン法で: z ← z − g(z) / g'(z)、g' は (g(z + h) − g(z)) / h（h = 1e−7 |z| + 1e−9。
      //    正則なら向きによらない）。30 回まで。|g| < 1e−12 になったら採用
      // 4. 近い点（1e−9）はまとめる
  }
  /// 点 s に一番近い経路の点の (片の番号, t, 距離)
  pub fn closest(c: &Contour, s: C) -> (usize, f64, f64);
  // 距離 < 1e−10 × 経路の長さ → エラー（経路の上）。それ以外 → その t を cuts に入れる
  ```

  つなぐ所: `closed_integral_value`（2452 行）の中、`Program::compile_with(&g, …)` の後で中身が複素数になる（`as_real` が NaN の点がある）とき、
  `integrate_split_c` の道へ分ける。Z1 から来た積分なら、`contour::near_singularities` の結果の $t$ を `found.points` に足す
- **完了の条件**: Z0 の 6・7 行目。極を $10^{-1}$ から $10^{-6}$ まで経路に近づけて（`1/(z - (1 - 10^{-k}))`）、どれも $2\pi i$ と $10^{-8}$ 以内
- **壊してはいけないもの**: 実数の定積分の値と時間（`bench.rs`。中身が実数なら今の `integrate_split` のまま）

### Z3: 留数と回転数

- **担当**: B（理由: 留数は円周の台形則という確実な方法があり、Z2 の特異点探しを使うだけ。正確な値の道は確かめに使う）
- **触るファイル**: `core/src/residue.rs`（新規）、`core/src/contour.rs`（回転数）、`core/src/expand.rs`、`latex.ts`
- **やること**
  1. `\operatorname{Res}_{z=a} f`: $\frac{1}{2\pi i}\oint_{\lvert z-a\rvert=\rho} f\,dz$。$\rho$ は、ほかの特異点までの距離の半分より小さく取る（Z2 の零点探しで近くの特異点を探す。見つからなければ $\rho = 10^{-2}$）。有理関数なら、極の位数を数えて正確な値を出す（ローラン展開の係数。`series.rs` を使えるか確かめる）
  2. 回転数 `\operatorname{ind}_{\gamma}(a)`（$\frac{1}{2\pi i}\oint_\gamma \frac{dz}{z-a}$）
  3. 閉じた経路の複素積分の下に、経路の中の特異点・留数・回転数の表と、留数定理の値 $2\pi i \sum_k \operatorname{ind}_\gamma(a_k) \operatorname{Res}_{z=a_k} f$ を出す（積分の値と並べる）
- **実装の土台**

  ```rust
  // core/src/residue.rs
  pub fn residue(f: &Expr, a: C, params: &Params) -> Result<C, String> {
      // 1. ρ: contour::near_singularities を a の周り（半径 1 の円を経路にして）で探し、a 以外で一番近いものまでの距離の 1/2（無ければ 1e−2）
      // 2. 円周の台形則: Res ≈ (ρ/N) Σ_k f(a + ρ e^{iθ_k}) e^{iθ_k}、θ_k = 2πk/N。周期関数なので指数的に収束する。
      //    N = 64 から倍にしていき、続く 2 回の差が 1e−12 (1 + |値|) 以下で止める（N は 2^16 まで。届かなければ Err）
      //    真性特異点（e^{1/z}）もこの方法で同じく求まる
      // 3. 確かめ（有理関数のとき）: 分母の a での零点の位数 m を数え、(1/(m−1)!) d^{m−1}/dz^{m−1}[(z−a)^m f] の a での値を
      //    series::taylor（中心が複素数でよい）で求める。2 と 1e−10 以内で合わなければ、2 の値を採って説明に「数値の値」と書く
  }
  // contour.rs
  pub fn winding(c: &Contour, a: C) -> Result<i64, String> {
      // 経路を細かく取った点 γ_k について arg(γ_{k+1} − a) − arg(γ_k − a) を (−π, π] に直して足し、2π で割って丸める。
      // 丸める前の値が整数から 1e−6 より離れれば、点を倍にしてやり直す。a が経路の上（距離 1e−10 以下）なら Err
  }
  ```

  つなぐ所: `expand.rs` の演算子の分岐に `"res"`（`@res(z, a)(f)`）と `"ind"`（`@ind(γ, a)`）。値は複素数の数（`Expr` の複素数の定数）にして返す。
  積分の下の表は、Z1 の積分の行の `MeshResult` に `residues: Vec<f64>`（`[Re a, Im a, Re Res, Im Res, ind, …]`）を足し、`ExpressionItem.svelte` で表にする
- **完了の条件**: Z0 の留数の行と 8 行目
- **README**: 「留数」の段落

### Z4: 描き方

- **担当**: B（理由: 今の複素数の色分け・曲線・L2 の残像を組み合わせる画面側の仕事）
- **触るファイル**: `web/src/lib/Viewer.ts`、`latex.ts` の `integralDisplay`、`web/src/lib/samples.ts`、`core/src/lib.rs`（`contour`）
- **やること**
  1. 経路を、複素平面（横が実部・縦が虚部）に向きの矢印付きで描く。下に被積分関数の定義域の色分け（今の複素数の色分け）を薄く敷く
  2. 特異点に印を付け、留数を文字で出す
  3. 積分の進み具合のスライダー（今の ▶）で、途中までの積分 $\int_a^s f(\gamma(t))\,\gamma'(t)\,dt$ の値を、複素平面の点として動かし、その軌跡を描く（L2 の残像の仕組みを使う）。閉じた経路なら、終点が $2\pi i \sum \operatorname{Res}$ に着くのが見える
  4. サンプル: 経路を半径のスライダーで広げ、極をまたぐ所で値が飛ぶ（コーシーの定理）。実積分 $\int_{-\infty}^{\infty} \frac{dx}{1+x^2} = \pi$ を半円の経路で求める例
- **実装の土台**
  - `integralDisplay`（2390 行）の今の「進み具合 `progress`」を、複素積分では「経路の何割まで」に使う。途中までの積分の値は、経路を 256 個に分けた区間ごとの積分を足していった列を、計算エンジンで一度に作る
    （`MeshResult` の `contour` に、経路の点の列・向きの矢印の位置・特異点と留数・途中までの値の列 `[Re, Im] × 257` をまとめる）
  - 途中までの値の点は、L2 の `recordParamTrail` で残像にする（▶ のときだけ）
  - 色分けの下敷きは、被積分関数を `z = x + iy` の陽関数として、今の複素数の色分け（`complex_mode` の 4: arg）で薄く描く（別の式の行を作らず、同じ結果の中の 2 つ目の図形）
- **完了の条件**: サンプル 2 つが描ける。途中までの積分の値の終点が、積分の値と一致（$10^{-8}$）
- **README**: 「複素積分」の段落に描き方

### Z5: 多価関数を経路に沿って続ける

- **担当**: A（理由: 解析接続の枝の取り違えは、値がそれらしいまま間違う）
- **前提**: 文書 1 の R5（`branch::continue_along`）
- **R5 からの申し送り（2026-12-10。文書 1 の 0 章の R5 の行）**: `branch::enumerate(&被積分関数（z を x + i y に置き換えた式）, &["x", "y"], &params, 枚数, &範囲)` の `Branches` をそのまま
  `continue_along(&br, &経路の点, 主値)` に渡す（主値は枝 0 の値 `br.values(&[x], &[y])[0]`。`values` は trait `ValueSet` の関数）。点のあいだは線分として扱い、
  あいまいな所は自動で二分する（返す値は経路の点の上だけ。求積の点を経路の点に入れておく）。$\log$ の仲間は窓の端の枝に来ると窓を動かすので、何周しても続けられる（枚数 1 でもよい）。
  経路が分岐点・極の上を通ると止まり、先の値は NaN になる（場所は `follow` の `stop`）ので、2.4 のとおりエラーにする。`enumerate` の範囲は重複を除く標本点を取る所なので、経路を含む四角を渡す。
  $\oint_{\lvert z\rvert=1}\sqrt z\,dz = -4/3$ は `core/tests/riemann_follow.rs` の `contour_integral_of_the_continued_square_root`（4096 点・シンプソン則で $10^{-8}$ 以内）
- **やること**: 被積分関数に $\sqrt{\ }$・$\log$・累乗がある複素積分では、主値で計算すると枝の切れ目で値が飛ぶ。経路に沿って、となりの点の値に一番近い枝を選ぶ（解析接続）。$\oint_{\lvert z\rvert=1} \sqrt z\,dz$ は、出発の枝を決めれば $-\frac43$（1 周で別の枝に移る）
- **実装の土台**

  ```rust
  // 1. 被積分関数の木に多価の関数があるか（文書 1 の R1 の branch::enumerate で枝が 2 つ以上になるか）。無ければ今の道
  // 2. 経路を細かく（4096 点。求積の点もこの中から取れるように、ガウス・ルジャンドルの点を区間ごとに）取り、
  //    出発点の値は主値、そこから continue_along(&枝の集合, &経路の点, 主値) で続けた値の列を作る
  // 3. 求積は、続けた値の列を点の値として使う（式を Program にして毎回計算するのではなく、点の値の表から和を作る）。
  //    説明に「√ を経路に沿って続けました（出発は主値）」
  ```

- **完了の条件**: 上の値が $10^{-8}$ 以内。経路が枝の切れ目を通らない式の結果は、今と同じ

### Z6: z を複素数として読む ⚙（複素関数 $f(z)$ の色分け）

- **担当**: B（理由: 今ある複素数の色分け・Z4 の下敷きの書き換えを、行の ⚙ から使えるようにする画面側の仕事。計算エンジンはほぼ触らない）
- **出どころ**: 2026-12-10 に利用者が要望（「複素積分の下敷きの虹色を、`1/(1+z^2)` と入力したときにも、設定で複素関数と認識させて出したい」）。
  決めたこと（おすすめどおり）: **⚙ の切り替えにする（既定はオフ）**。「z があれば複素数」と自動で見分けると、今の 3 変数の関数 $f(x, y, z)$ の行（文書 10 の D4）の意味が変わるのでしない。
  $w = f(z)$ のような新しい書き方も足さない
- **触るファイル**: `web/src/lib/types.ts`（`PlotItem` に切り替えの欄）・`persist.ts`（共有リンクに保存）・`ExpressionItem.svelte`（⚙ のチェック）・
  `App.svelte`（計算エンジンに渡す式を作る所）・`latex.ts`（`complexIntegralView` の z の置き換え `putLetter` を共通にする）・`samples.ts`・README
- **やること**
  1. ⚙ のチェック「z を複素数 x + iy として読む（複素関数 f(z)）」を、**`=` の無い式で z を使う行**（媒介変数・定義・積分だけの行は除く）に出す
  2. オンなら、行の式を計算エンジンに渡す前に $z = f(x + iy)$ に書き換える（Z4 の `complexIntegralView` と同じ: z を `{\left(x+iy\right)}` に置き換え、全体を `z=\left(…\right)`）。
     式の欄に見える文字は書き換えない（渡す文字列だけ）
  3. オンにしたとき、複素数の色分けが「しない」なら「高さ |f|」にする（色は偏角＝虹色。2D 表示では高さが無いので、Z4 の下敷きと同じ偏角の色の塗りになることを確かめる）。
     オフに戻したら、色分けを元に戻す
  4. オンの行では、複素数の色分けの選択・文書 1 のリーマン面（「全部の枝をつなげて描く」・log の枚数）・分岐点と種数の表が、`z = f(x + iy)` と書いたときと同じに使える
  5. サンプル（「複素数・特殊関数」の群）: `\frac{1}{1+z^2}`（2D・極 ±i）と `\sqrt{z^2-1}`（3D・リーマン面オン）
- **完了の条件**
  - `\frac{1}{1+z^2}` でチェックを入れると、`z=\frac{1}{1+\left(x+iy\right)^2}` ＋ 色分け「高さ |f|」と同じ絵（2D・3D）。外すと今の 3 変数の関数・断面に戻る
  - `\sqrt{z^2-1}` でチェック → リーマン面オン → 2 枚・分岐点 ±1・種数 0 の表
  - チェックを押しても、チェックと ⚙ のほかの欄の位置が変わらない（`docs/ui-layout.md`。押す前後の位置を比べる）。保存して開き直しても残る
  - チェックを入れない行は、今の描き方と完全に同じ（今のテストが全部通る）
- **README**: 「複素数の色分け」の段落に 1〜2 行（「z を使う式は、⚙ の『z を複素数として読む』で複素関数 f(z) として色分けできる」）

## 6. 危ない所

- **L4 の消去の時間と大きさ**: 辞書式順序のグレブナー基底は、式によって係数と項の数が爆発する。1 秒で打ち切り、図だけ出す。三角関数の置き換えで次数が 2 倍になるので、$\cos 3t$ のような式は特に重い
- **L4 の `Rat` の置き換えで交点の計算が遅くなる**: 多倍長は `i128` より遅い。係数が小さいうちは `i128` のまま計算し、あふれたときだけ多倍長に移す形（列挙型で 2 つを持つ）も考える。`bench.rs` の交点の行で決める
- **L5 の判定の正しさ**: 数値で点ごとに調べるので、とても短い除外部分は見落とす。孤立した点は、L4 の因数と $t = \pm\infty$・$s = \infty$ の極限から候補を出して、別に確かめる
- **Z1 の $z$ の意味**: 座標の $z$ と積分の変数の $z$ が同じ文字。経路が複素数のときだけ束縛変数にする判定を間違えると、今の 3 重積分が壊れる。テスト（`notation.rs` の積分の行）を必ず通す
- **Z2 の零点探し**: 分母が初等関数でない（特殊関数・場合分け）と零点が探せない。そのときは今の適応型の求積のまま、値が有限でなければエラー「経路の近くに特異点がある可能性があります」
- **N4 のドラッグと視点の操作の取り合い**: 取っ手の輪の当たり判定が広すぎると、グラフを回そうとして点を動かしてしまう。12 画素（タッチは 20 画素）で始め、スマートフォンで試してから決める。2 本指の操作は、取っ手の上で始まっても視点の操作にする
- **N4 の GPU で描いた曲線**: 画素ごと（G4・G5）で描いた 2D の陰関数の曲線・3D の面は、メッシュの線・三角形が隠れているか無いことがある。押した点の探し方（`pickAtScreen` は `curvePts`・三角形を見る）で拾えるかを確かめ、拾えなければ、`pick_onto` を押した画面の点の近く（視線の上）から始める道を足す
- **L7・Z5 は N8 次第**: 枝の追跡が破綻するなら（文書 1 の R0 の判断）、どちらもやらない

## 7. ほかの計画との関係

| 計画 | 関係 |
|---|---|
| N8（リーマン面）＝ 文書 1（`plan-riemann-topology.md`） | L7・Z5 と同じ「枝の追跡」。R0 の試作の結果で、この 2 つをやるか決める。やるなら R5 の `branch::continue_along`・`ValueSet` を使う |
| N4（点を押すと値が出る、`plan-math-notation.md` 7.3） | 前半（押すと値・陽関数の注目する点・`\operatorname{crit}`）は済み（1.3）。残りはこの文書の N4 ステップ（L2 の今の点のドラッグと一緒） |
| N3（測地線）・M9（常微分方程式） | N4 のドラッグの「欄」（D5 の (3)）で、始点・初期値をグラフの上で動かす |
| 文書 2（`plan-analysis.md`）の V0・V1 | Z1・Z3 の複素数の値と書式（D7） |
| 文書 5（`plan-performance.md`）の Q4 | カーソルの下の点を GPU の深度で求める案。N4 の押した点・取っ手の当たり判定が重くなったら、同じ道を使う |
| 数値から閉じた式を推定する案（未計画） | L4 は推定ではなく正確な消去。推定を入れるなら、Z3 の留数の値の表示に使える |
| M3（記号微分） | Z1 の $\gamma'$、L6 の $\partial_a F$、N4 の取っ手のヤコビ行列 |
| 12 章（画素ごとの GPU） | Z4 の定義域の色分けは、今の色分けを使う。N4 の押した点は、GPU で描いた図形でも拾えるか確かめる（6 章） |
| `flags` のビット | この文書は 12（4096。L4・L5 の方程式と除く所）を使う。N4 は今のビット 4（`PLOT_POI`）の考え方（止まっているときだけ）に合わせ、取っ手はビットを使わない |
