# 計画: 積分の見せ方の拡充（帯の色・持ち上げる・幕を広げる・薄切り・累積関数・対象の積分を選ぶ）

> この文書の群・欄の名前は、2026-12-25 の分け直しの前のもの。今の欄は [文書 38](plan-sample-regroup.md) の「5. 旧い欄と新しい欄の対応」で引く

文書 12（`docs/plan-roadmap.md`）。「∫ 積分を描く」の図に、段階の色（帯）、平面から曲面へ持ち上げる動き、線積分の幕を弧長の軸の上に広げる動き、
2 重積分の薄切り、面積分の曲面を媒介変数の平面へ広げる動きを足す。GitHub の issue #167（上端を動かしたときの面積と累積関数）と
#198（1 行に複数の積分があるとき対象を選ぶ）も、この文書で扱う。1 ステップ = 1 PR の指示書にする。ステップの名前は **IV0〜IV9**。
各ステップの「担当」は `docs/agent-tiers.md` の段階。各ステップの「実装の土台」は、関数の形・データの形・処理の流れの下書き。
**土台は出発点で、命令ではない**。コードを読んで合わない所があれば直してよく、そのときは 0 章の表に「計画との違い」を書く。

**この文書の芯**: 足すものは多いが、決まりは 3 つだけ。

- **動きは画面で作る**（2.1）: 今の進み具合のスライダーは、0.08 秒ごとに計算エンジンで図形を作り直している。持ち上げる・広げるは、
  計算エンジンが 1 回返した形を、画面が毎コマ動かす（計算し直さない）。持ち上げは 3D オブジェクトの縦の拡大、広げるは節の列からの組み立て直し
- **幕は「節の列と高さ」から画面が作る**（2.4）: 今の幕は像集合の曲面（半円の幕で 57,517 頂点）で、頂点がどの媒介変数の値なのかが分からない。
  同じ式を「値の色の曲線」として頼むと、節の位置と高さが返る（今ある道）。これから帯の形の幕を作れば、軽く、弧長が分かり、広げられる
- **広げ方は「長さを変えない」**（2.4）: 幕の底の曲線を、線分の長さをそのままに、曲がりだけを $(1-\mu)$ 倍にして伸ばす。
  動いている間ずっと、幕の面積 = 積分の値のまま。位置を 1 次式で混ぜる方法（`setMorph`）は、途中で幕がつぶれる形があるので使わない

きっかけ（スカラー場の線積分の説明の GIF。① 平面を帯の色で塗る → ② 曲線を引く → ③ 平面が持ち上がって曲面になる → ④ 曲面が消えて幕が残る →
⑤ 幕を弧長の軸の上に広げる → ⑥ 平面に戻る）は、IV2〜IV6 を合わせると 1 つの ▶ で再生できる。

## 0. 進み具合（実装の記録）

| ステップ | 状態 | メモ（計画との違い） |
|---|---|---|
| IV0 | 済み（2026-12-03。`85ce628`） | `latex.ts` の `integralPositions`（積分の位置と字句の終わり。丸ごと内側の累次積分は `nestedIntegralChain` で外側に含める。`classifyIntegral` も同じ関数で累次の深さを数え、`skip` の引数は無くした）・`integralTargets`・`integralAt`、`integralDisplay`・`riemannDisplay` の `which`、`IntegralView.target`。`types.ts` の `PlotItem.integralTarget`（保存する）・`auxTarget`、`IntegralViewInfo.target`・`whole`、`persist.ts`、`App.svelte`（`setIntegralTarget`・`fillIntegral`・`setLatex` で範囲に収める・`savedIntegral`）、`ExpressionItem.svelte`（チップ「∫₁」「∫₂」…・値の行・「∫₂ の近似」）、`latex.test.ts`（完了の条件の 3 つの式ほか。27 の確かめ）、README。計画との違い: (1) **式全体の値は、行の値の表示を使わず、画面で計算する**（`updateIntegralValue` が、積分が 2 つ以上で進み具合 1 のときだけ `evalValue(item.latex)` も計算し `whole` に入れる）。積分だけの式は図を出すと行が非表示になり（`onlyIntegral`）、保存して開き直すと非表示の行は値を計算しないので、行の値では「（式全体 = …）」が開き直した後に消えていた。値が数でない式（`y = …`）では出さない。(2) 書いている途中で読めない積分（d が無いなど）も、積分記号ごとに 1 つと数える（1 つ目が読めないときに、選んでいる番号が 2 つ目にずれて図が入れ替わらないように。`integralKinds` の行は今までどおり読めないものを出さない）。(3) チップは、図を出す前から出す（先に選んでから描ける）。(4) `label` は字句を `joinToks` で戻した形（`\int _0^1t\,dt`。括弧で囲んだ $P\,dx + Q\,dy$ は括弧ごと）。(5) チップを押したら、前の積分の値・近似の値を消してから計算し直す（新しい番号と古い値が一緒に見えないように）。(6) 値の行の「（t を動かすと…）」の案内は、積分が 2 つ以上でも残す |
| IV1 | 済み（2026-12-04。`d609d14`） | やること 0 の確かめ: `F\left(x\right)=\int_0^x\sin t\,dt` の行は、今の画面で `y = F(x)` として描かれ（2D は曲線、3D は曲面 y = F(x, z)）、「∫ 積分を描く」は `y=` の形と同じ「積分の変数でない x があるので描けません」。`integralDisplay` は式全体の字句から積分を探すので、定義の行の右辺はもう届いていた（取り出す所は足さない）。作ったもの: `latex.ts` の `singleView`（1 変数の定積分の図をここに分けた。符号の色分け・上端 < 下端・累積関数）・`accumulates`・`putAt`・`putLetter`・`rowDrawsIntegral`、`integralDisplay(…, which, at, xRange)`・`riemannDisplay(…, which, at)`、`IntegralView.parts`・`accum`（`IntegralAccum`）、役 `negative`・`integrand`・`accum`・`guide`（`IntegralRole`）、`types.ts` の `PlotItem.accumAt`（保存しない）・`auxAccum`・`auxParts`、`IntegralViewInfo.parts`・`accum`、`App.svelte`（`accumAt`・`setAccumAt`、▶ は x₀ を左の端から右の端まで、正の部分・負の部分の値）、`ExpressionItem.svelte`（x₀ のスライダー・欄・▶、F(x₀)・F′(x₀) の行、正の部分・負の部分・合計の行）、`core/src/expand.rs` の `interior_poles`（変数の端の積分の、区間の中の極）、`core/tests/integral_views.rs`、`latex.test.ts`、README。計画との違い: (1) **符号の色分けは、集合を入れ替えて色を固定**: 図の行はいつも正の寄与（杏〜紅 `#e8703f`）、添えの行 `negative` はいつも負の寄与（青 `#3f7fcc`）。向きが逆なら、図の行の集合を $\{f \le y \le 0\}$ にする（色を入れ替える代わり）。(2) 正の部分・負の部分は、図に合わせて進み具合の途中までの値（進み具合 1 なら範囲全体）。主値 PV は出さない。(3) $F(x_0)$・$F'(x_0)$・$f$ は `evaluate` で数にして点・接線・縦の線の式に入れる（`evaluate` が無い呼び出しでは点を式のまま）。$F(x_0)$ が NaN なら図の式を空にして、説明と値の行に「定義されません」（値の行は計算エンジンの理由も添える）。(4) 縦の線は「上の端での高さ」（上の端が $x^2$ なら $t = x_0^2$ の高さ）。(5) **3D 表示では、図を出すときに行（曲面 y = F(x, z) の縦の壁）を非表示にする**（積分だけの行と同じ扱い。壁が xz 平面の幕と曲線を隠すため）。(6) 累積関数の曲線の媒介変数 t と重ならないよう、曲線の中の積分の変数は付け替える（`\int_0^{X(t)}\sin s\,ds`）。(7) 極の調べの範囲は、端の式を表示範囲の全部の軸を合わせた範囲で動かした値（座標が 2 つまでは 65 点ずつ）。積分できる特異点（$1/\sqrt{\lvert t\rvert}$）は極にしない。(8) x₀ の既定は表示範囲の 3/4 の所で、表示範囲を変えても決めた x₀ は動かさない（スライダーの範囲は x₀ を含むように広げる） |
| IV2 | 済み（2026-12-04） | 作ったもの: `web/src/lib/bands.ts`（`bandStep`・`bandValue`・`bandEdges`・`bandT`・段の数の既定 8 と 4〜16）・`bands.test.ts`、`surfaceMaterial.ts`（`uBandStep`・`gBand`・`gBandIn`。`uValue` の枝と `uHeat` の枝）、`Viewer.ts`（`applyBands`: `setStyleInner`・`setDomain` で色の範囲から段の幅を決める。`colorCurve` も同じ置き換え）、`types.ts` の `PlotStyle.bands`・`PlotItem.integralBands`・`IntegralViewInfo.bands`、`persist.ts`・`App.svelte`（保存する。開くときは 4〜16 の整数に収める。`setBands`・`setIntegralBands` は `setStyle` だけで、計算し直さない）、`ExpressionItem.svelte`（⚙ の「色の段: なめらか / 帯」と「段の数」、積分の図の「色: なめらか / 帯」、段にした色の帯と境の目盛り）、README。計画との違い: (1) `gBand` は段の幅を引数に取る（対数の目盛りの $t$ の $N$ 等分にも同じ関数を使うため）。(2) **色の範囲の外では境の線を引かない**（`gBandIn`）: 2D の $z = x^2 - y^2$（±5）で、範囲の外（$z$ が 25 まで）は端の色 1 色なのに境の線だけが何十本も並んで読みにくかった。範囲の端の境は内側の半分だけ残る。(3) 積分の図の段の設定は元の式の行に `integralBands`（保存する）として持ち、`fillIntegral` で図の行の `bands` に写す（図の行は保存しないため）。積分の図ではチップだけで、段の数は既定の 8（段の数のスライダーは ⚙ の側だけ）。(4) ⚙ に出すのは、2D の `z = f` の塗り分け（複素数の色分けをしていないとき）・3D の曲率の色・表示していない座標の「等値面を何枚も」「断面の塗り分け」。IV3 の高さの色は IV3 で足す。(5) 段にした色の帯は、両端の $\pm q$ の数字の代わりに段の境の値を出す（7 個を超えたら 0 を残して 1 つおき）。(6) 表示していない座標の色の対応表で turbo を選んでいても、段は付けられる（選択肢から外さない。D6 は「新しい選択肢に入れない」）。(7) `tools/visual` の掃引は流していない（`uBandStep = 0` では `gBand` が値をそのまま返し、線の濃さが 0 で、等値線の式も前と同じになる作り） |
| IV3 | 済み（2026-12-04。`9b12e20`） | 作ったもの: `core/src/lib.rs` の `integral_view_style(tall)`（`plot` の最初に取り出す。その 1 回だけ効く）・`Ctx.tall`、`core/src/mesh.rs` の `explicit_surface_tall`（縦の範囲を基準の高さ $z_0$ を中心に `tall` 倍に広げて作る。段差・細かくする量の目安は表示範囲の高さのまま）、`core/tests/integral_views.rs` の `lift_widens_height_clamp`、`web/src/lib/lift.ts`（`liftBase`・`liftScale`・`heightRange`）・`lift.test.ts`、`surfaceMaterial.ts`（`uHeightMap`。`uHeat` の枝で対応表に入れ、発散型は値 0 の線）、`Viewer.ts`（`applyHeat`: 塗り方・色の範囲（D7）・色の段をまとめて入れる。`heightRangeOf`・`setLift`・`applyLift`。押して値を見るのは持ち上げ中の行を探さない）、`types.ts` の `PlotStyle.heightColor`・`heightRangeOf`・`lift`、`PlotItem.integralLift`・`auxLift`、`IntegralViewInfo.lift`・`liftPlaying`、`PlotRequest.integralView`、`plotClient.ts`・`plot.worker.ts`（`integral_view_style` と `shapeKey`）、`latex.ts` の `IntegralView.lift`、`persist.ts`・`App.svelte`（`setHeightColor`・`liftOf`・`tallFor`・`setLift`・`setIntegralLift`・`togglePlayLift`）、`ExpressionItem.svelte`（⚙ の「高さの色」「持ち上げ」と ▶、積分の図の「持ち上げ」と ▶）、README。計画との違い: (1) `integral_view_style` は `tall` だけ（`keep_source` は IV8 で足す）。(2) **`setLift(id, λ)` は $z_0$ を引数に取らない**: Viewer が表示範囲から `liftBase` で決め、λ を覚えておいて、作り直した図形・表示範囲の変更・2D ⇔ 3D の切り替えのたびに入れ直す（2D 表示では 1）。App は届いた結果ごとに `setLift(id, liftOf(item, res.kind))` を呼ぶ（種類が `z = f(x, y)` でなくなったら持ち上げない）。(3) **切り詰めの幅は「基準の高さを中心に tall 倍」**: 縦の範囲 $[lo, hi]$ を $[z_0 + 16(lo - z_0), z_0 + 16(hi - z_0)]$ にして作り、その外を今までどおり切る（±5 なら ±80。$\lambda \ge 1/16$ の間は箱の中に見える所が全部ある）。形が急に変わる所を細かくするのは表示範囲の高さの中だけ（広げた所まで細かくすると三角形が何十倍にもなった。`z = x^2+y^2-3` は 966 → 3,200 個、`z = x^2/5 + y/2` は 3,069 → 3,200 個。テストで 4 倍以下を確かめる）。(4) **tall を頼むのは `lift` を一度でも動かした `z = f` の行だけ**（3D 表示）。初めて動かしたときに 1 回だけ作り直す（その後は依頼 0 回）。積分の図の行は幕・立体で陽関数の曲面ではないので頼まない（IV6 の被積分関数の曲面で頼む）。(5) 積分の図で持ち上げを出すのは、`latex.ts` が `lift: true` を付けた図（1 変数の定積分の幕・2 重積分の立体・平面の曲線の幕・等式で書いた平面の曲線の幕）の 3D 表示だけ。斜めの平面・$z = c$ の平面の上の空間の曲線の幕、面積分・3 重積分は付けない。**図の行と添えの行の全部に同じ λ を渡す**（高さ 0 の経路・区間・場の矢印は、$z_0 = 0$ なので動かない。累積関数の点・接線も曲線と一緒に動く。点の球は縦につぶれる）。(6) 積分の図の持ち上げにも ▶（0 → 1 を 4 秒）を付けた。(7) やること 5（光線で描く行をメッシュに）は要らなかった: 光線で描くのは陰関数だけで、持ち上げは `z = f(x, y)` と積分の図にしか付かない。(8) 高さの色を選べるのは 2D の塗り分けと 3D の `z = f(x, y)`（複素数の色分けをしていないとき）。2D で「選ばない」は今の塗り方（式の色の明暗・縦の表示範囲）のまま。積分の図（幕）の高さの色は IV4〜IV6（幕を節の列から作った後）。(9) 式の下の色の帯（目盛り）は高さの色には出していない。(10) 穴の印（`holeMarks`）は持ち上げで動かない（曲面の子ではない） |
| IV4 | 済み（2026-12-04。`0b322b9`） | 作ったもの: `web/src/lib/curtain.ts`（`buildCurtain`・`curtainLayout`（float64。テストと IV5 の確かめ用）・`curtainMesh`（Float32 に直接書く）・`planeBasis`・`wrapAngle`）・`curtain.test.ts`、`latex.ts` の `IntegralView.curtain`（`e`・`length`・`inPlane`）・`latex.test.ts`、`types.ts` の `PlotStyle.curtain`・`PlotItem.auxCurtain`・`auxPartial`・`auxCurtainArea`、`Viewer.ts`（`setPlot` で値の色の曲線を幕に組み立てる `curtainData`・`curtains`・`curtainArea`・`heightScale`）、`App.svelte`（`fillIntegral`・`curtainApprox`）、`core/tests/integral_views.rs` の `curtain_nodes_of_value_curve`、README。計画との違い: (1) やること 0: **等式で書いた曲線の「値の色」は、順に並んだ節の列ではなく、2 点ずつの線分のばらばらの集まりで返る**（陰関数の曲線の作り）。つなぎ直すのは IV4 の外なので、`implicitView` は今の像集合の幕のまま（色も式の色のまま。高さの色にしていない）。(2) **媒介変数の曲線の節の列は、$u$ の小さい順の 94 本ほどの続きで、続きの中は $u$ の大きい方から小さい方へ並ぶ**（計算エンジンの作り。計画は前の続きの終わり = 次の始まりを考えていた）。`buildCurtain` は端の点がどちら向きでも同じならつなぎ、向きは後ろに足した・前に足した回数の多い方にそろえる（1 本だけの走りは全体の多数決、閉じた曲線は最後につないだ側）。(3) `buildCurtain` に `stride` を足した（`complexValues` は 3 つずつで 1 つ目が値）。(4) $10^{-12} L$・$10^{-9}$ の条件は Float32 では測れないので、float64 の `curtainLayout` で確かめる（`curtainMesh` は同じ計算 `place` で Float32 に書く。$\mu = 0$ の底は Float32 でも入力と一致）。節 2,000 個で 0.17 ms ほど（$\mu = 0$ は三角関数を使わない・格子の座標と三角形の番号は節の数が同じなら使い回す）。(5) **`inPlane` は「横の軸（x）が曲線の平面に平行か」**: 2D・$z = c$・$y = c$ の平面で真、$x = c$ の平面と斜めの平面は偽（始点の接線の向きに広げる。計画の型の注は「座標の平面か」）。(6) `length` は `\int_{lo}^{hi}\left|\frac{d}{dt}\mathbf r\right|dt`（進み具合の途中なら上端も途中の値）、媒介変数の無い範囲は `\int_{範囲}1\,ds`。(7) 格子線: 媒介変数を渡さない曲面なので、間隔は式の格子の設定の x・z（縦の線が弧長の目盛り、横の線が高さの等高線）。(8) 境目の線は底の縁・上の縁・走りの両端の縦の辺（2D 表示で平ら（`flat`）なら底だけ。上から見ると曲線が式の色で見える）。今までの幕の縁は添えの行で IV3 の持ち上げで動かなかったが、今は曲面の子なので一緒に持ち上がる。(9) 色は高さの色（`heightColor: 'signed'`）、式の下の色の帯の目盛りは `heightScale`（色の範囲の $\max\lvert\cdot\rvert$）。色の段（IV2）も効く。(10) 足したもの: 幕の面積（台形の和）が積分の値と $10^{-3}\max(1, \lvert 値\rvert)$ を超えてずれたら、注記に「幕は近似です…」を足す（`curtainApprox`。同じ式・同じ途中までの積分のときだけ比べる。半円の上の $\sin 5000y + 1$ で出る。$\sin 1000y + 1$ では出ない）。(11) 計算エンジンは変えていない。`integral_views.rs` に、値の色の曲線の節の列の形（続きの端が向きを問わず重なる・節ごとの値・長さ $\pi$・面積 $\pi/2+2$）と `length` の式の値（$\pi$・$2\pi$）のテストを足した。(12) 手で確かめた数（Chrome）: 半円の幕は節 1,233 個・三角形 2,464 個（前は 112,266 個）・長さ 3.141592・面積 3.570794、進み具合 50 % で長さ $\pi/2$・面積 1.785398。円の $x\,ds$ は符号の変わり目に節を 2 個足して面積 0、$\mathbf F \cdot d\mathbf r$ は $2\pi$、$y = x$ の平面の上の $(t, t, t^2)$ は $\mathbf e = (0.7071, -0.7071, 0)$ で面積が積分の値と同じ |
| IV5 | 済み（2026-12-04。`ab13d42`） | 作ったもの: `curtain.ts` の `unrollTarget`（広げた先）・`curtain.test.ts`（IV5 の節）、`Viewer.ts`（`setCurtain(id, μ, upTo)`・`unrolls`（作り直した図形にも入れる）・`rebuildCurtain`・`curtainOutline`・`curtainLineColors`・`applyCurtainClip`・`openPlanes`、表示範囲が変わったら広げた先を決め直す、広げている行は押して値を見るときに探さない）、`types.ts` の `PlotStyle.curtain.inPlane`・`PlotItem.integralUnroll`（保存しない）・`IntegralViewInfo.unroll`、`App.svelte`（`unrollOf`・`setIntegralUnroll`・`togglePlayUnroll`。▶ は持ち上げと同じ `playSlider`。`updateIntegralValue` が $L$ も求める）、`ExpressionItem.svelte`（「広げる」のスライダーと ▶、「曲線の長さ L」の行と、$\mu = 1$・途中の説明）、`latex.ts`（`inPlane`）・`latex.test.ts`（楕円の長さの式）、`core/tests/integral_views.rs`（楕円の $L = 9.688448$）、README。計画との違い: (1) **切り取り面は外さず、箱の面を何も切らない遠くの面（定数 $10^{30}$）に置き換える**（`openPlanes`。面の数が同じなのでシェーダーを作り直さない。`compileAsync` で先に組み立てる手間が要らない。切り口の面はそのまま）。つかんだ瞬間（入力 → 2 コマ）は 33 ms。(2) `setCurtain` は `applyPlot` を通さず、節の数が同じなら位置と法線の配列だけを書き換える（三角形・格子用の座標は IV4 の使い回しの配列）。違えば形を作り直す。縁の線は作り直す。(3) **`inPlane` の意味を「曲線が座標の平面の上か」にした**（IV4 は「横の軸 x が平面に平行か」で、$x = c$ の平面は始点の接線の向きだった）。画面で見ると、$x = c$ の平面の上の半円 $(0, \cos t, \sin t)$ は始点の接線が真上で、広げると縦に立った帯になり、軸の目盛りも読めなかった。$x = c$ の平面は **y 軸の上に向き ŷ** で並べる（幕は x の向きに寝た形）。$z = c$・$y = c$ の平面と 2D は x 軸の上。始点の幕を立てる向きの座標は曲線の平面の高さ（$B_0 \cdot \mathbf e$）、残りの座標は 0 を表示範囲に収めた値。斜めの平面（$y = x$ など）は計画どおり始点の接線の向き（$\mathbf e$ が水平なので、広げると床に寝た板。それで読める）。(4) 広げた先は表示範囲（`domain`）から決める（2D の画面に合わせた範囲（VW2）は使わない。動かすたびに図が動かないように）。(5) **2D の $\mu = 0$ は、幕の縁の線を高さの値の色（発散型。面と同じ範囲・色の段）で塗る**（値の色の曲線に見える）。$\mu > 0$ の 2D は上の縁と両端の辺も引く（同じく値の色）。3D の縁の線は式の色のまま。(6) 値の行の説明: $\mu = 1$ は「広げた図: 横は曲線に沿った長さ s（0〜L）…面積 = 積分の値」、途中は 3D なら「途中も面積 = 積分の値・箱で切らない」、2D なら「途中の形の面積は積分の値ではない」。(7) 等式で書いた曲線（`implicitView`）の幕は IV4 のまま像集合の曲面で、スライダーを出さない（色も式の色のまま。節の列をつなぎ直すのは別の PR）。(8) 手で確かめた数（Chrome。半円・節 1,233 個）: `setCurtain` 1 回 0.6 ms（最大 1.1 ms）、▶ の間のコマの間隔の真ん中 18 ms（止まっている間も 18 ms）、`plot` の依頼は 3D・2D とも 0 回。円 $(2\cos t, 2\sin t)$ の幕は $x$ の最大 12.566（箱は ±10）で切れない。半円を広げた図は `\int_0^{\pi}\cos^2 s+\sin s\,ds` の 3D の図と輪郭が重なる。進み具合 50 % で $L = 1.5708$。開き直すと $\mu = 0$（保存しない） |
| IV6 | 済み（2026-12-04。`9574084`） | 作ったもの: `web/src/lib/integralStory.ts`（`storyState`・`storyLength`・`storyStages`・段の名前・速さ）・`integralStory.test.ts`、`latex.ts` の `IntegralView.surface`（`integrandSurface`: 変数を立体と同じく外側から x・y に読み替えた `z=f`）・`story`・`latex.test.ts`、`types.ts` の `PlotStyle.behind`・`PlotItem.integralSurface`・`integralStorySpeed`・`auxSurface`・`auxStory`・`auxSurfaceRow`、`IntegralViewInfo.surface`・`story`、`App.svelte`（`applySurface`・`setIntegralSurface`・`storyOf`・`togglePlayStory`・`applyStory`・`stopStory`・`storyReady`・`storyUpTo`・`pendingPlot`、`tallFor` に曲面の行）、`ExpressionItem.svelte`（「通して再生」の ▶・速さのチップ・今の段、「曲面」の濃さのスライダー、曲面のある 2 重積分にも「色: なめらか / 帯」）、`Viewer.ts`、README、debug-log。計画との違い: (1) **`IntegralView.story`（`'scalarLine' \| 'vectorLine' \| 'double'`）を足した**（2 重積分と等式で書いた曲線は、どちらも幕が無く持ち上げがあるので、画面だけでは見分けられない）。空間の曲線の幕・媒介変数そのものを使う中身・$P\,dx$ の形は `vectorLine`（①④ を飛ばす）。(2) **持ち上げを使えない図（2D 表示・空間の曲線の幕）は ③ も飛ばす**（`storyState` の 4 つ目の引数 `lift`。2D の scalarLine は 7.5 秒）。(3) **2 重積分の ② は、経路の割合 `upTo` を「領域（経路の行）と立体の濃さ」に使う**（立体は持ち上げ 0 では領域そのもの）。幕の図の ①② は、経路・今の点・接線の行を隠し、幕の底の縁（`setCurtain` の `upTo`）が経路を引く。行の設定は書き換えず、Viewer に渡す見た目だけを変える。(4) **曲面の濃さは不透明度の上限 0.85 に掛け、いつも半透明のまま**（1 ⇔ 1 未満で材質の透明の切り替え = シェーダーの作り直しが起きないように）。曲面の行は格子線を引かない（線は不透明で残り、④ で「幕だけ残る」にならない）。曲面の縁（箱で切った所）の線も濃さに合わせて薄くする。(5) **曲面を線・幕より奥に描く（`PlotStyle.behind`。polygonOffset 4・16）**: 持ち上げ 0 で平らになった曲面（$10^{-3}f$ の高さ）が、高さ 0 の経路・幕の底の縁を隠して、② の経路が見えなかった。(6) 曲面を出している間（濃さ > 0）だけ、幕・立体が曲面の行の高さの色の範囲を借りる（`heightRangeOf`）。2 重積分の立体も、その間だけ高さの色（発散型）。2D の幕の縁の線は、借りている間は式の色（曲面と同じ色では見えない）。(7) 濃さ 0 で隠した曲面の行も計算しておく（`replot` の例外。濃さを上げても作り直さない）。曲面の行は、濃さを初めて動かしたとき・通して再生を初めて押したときに作る。(8) 通して再生を始めると、進み具合を 1 にする（進み具合の ▶ も止める）。再生中に進み具合の ▶ を押しても、通して再生は止めない。持ち上げ・広げる・曲面の濃さ・進み具合のスライダーと、持ち上げ・広げるの ▶ に触ると止める（止めた所の値のまま・経路は全部出す）。対象の積分・図形と値の色を変えたときも止める。(9) 見つけた不具合: `upTo = 0` で作り直した幕は縁の線の物ができず、② の間ずっと経路が見えなかった（`curtainData` で空の縁にも NaN 1 点の線を渡す）。(10) 手で確かめた数（Chrome・表示範囲 ±2.5・縦 ±3）: 半円の再生は待ち 0.1〜0.4 秒（曲面を初めて計算するとき）・再生 9.0 秒、1 コマの間隔は中央値 16.7 ms・最大 17 ms（3D・2D・2 重積分・F · dr。2D で画面を撮った瞬間だけ 33〜50 ms）、再生中の `plot` の依頼は 0 回。`setStyle` は 1 回 0.5 ms 以下、`setCurtain` は 0.2 ms（最大 1.9 ms）。終わった後は持ち上げ 1・広げる 1・曲面 0.08、値の行は $L = 3.14159$ と 3.5708。濃さ 0（既定）では行の数が今と同じ。開き直すと曲面 0・広げる 0（保存しない） |
| IV7 | 済み（2026-12-04。`f25db04`） | 作ったもの: `latex.ts` の `sectionOf`・`IntegralSection`（`variable`・`at`・`range`・`area(x)`・`formula`・`cannot`。出せない範囲は `error`）・`IntegralView.section`・役 `section`・`SECTION_COLOR`、`findSweep` の `parts`（範囲を書いた条件の番号）、`web/src/lib/sectionGraph.ts`（`sectionXs`・`sectionAt`・`fillArea`・`miniGraphShapes`）・`sectionGraph.test.ts`、`web/src/lib/MiniGraph.svelte`、`types.ts` の `PlotItem.auxSection`・`PlotStyle.front`・`IntegralViewInfo.section`、`App.svelte`（`updateSection`・`sectionValue`・`sectionCurves`・`sectionNumbers`。1 コマ 8 点）、`ExpressionItem.svelte`（「断面積 A(x₀) = …」の行と小さなグラフ）、`Viewer.ts`（`front` の深さのずらし）、`core/src/expand.rs`、`core/tests/integral_views.rs` の `section_areas`、`latex.test.ts`、README、debug-log。計画との違い: (1) **断面積の式は、累次積分なら $\int_c^d$、集合で書いた領域なら集合のまま** $\int_{\{y \mid 残りの条件\}}$（$x$ の範囲の条件だけを外し、残りに $x_0$ を入れる）。集合は $c > d$ の所が空（断面積 0）で、累次積分は向きのまま（全体の値と同じ約束）。(2) やること 5 の確かめ: 計算エンジンは $x$ に数を入れた 1 変数の集合の積分を計算できる（`1 \le 2 \le y, y \le 3` で 5、条件の形でない $0.5^2 + y^2 \le 1$ も可）。ただし `1 \le x \le y,\ y \le 3` は進み具合が $x$ を「$1 \le x \le 1 + p(y - 1)$」と縮める形で、進み具合の位置が 1 枚の断面にならないので、**$x$ の範囲の端が数（か `evaluate` で数になるパラメータ）でない範囲は「この範囲は断面積を出せません（内側の範囲を c ≤ y ≤ d の形で書くと出せます）」**にした（どの点も計算エンジンが誤りを返したときも同じ文）。(3) **見つけて直した計算エンジンの誤り**: `@intset` で端が数の範囲の下の端 > 上の端（$\{y \mid 2 \le y \le 1\}$）が 0 でなく逆向きの積分になっていた（`region_integral`。端が変数の式のときだけ `max` で空にしていた）。断面 $\{y \mid x_0^2 \le y \le x_0\}$ の $x_0 > 1$ が負の断面積になった。端の値が数で下 > 上のときだけ上の端を下の端にする（端の式は変えない）。(4) **断面は不透明（濃さ 1）で、立体の面より手前に描く**（`PlotStyle.front`: polygonOffset −4・−16）。濃さ 0.9 の半透明では、ちょうど重なる立体の $x = x_0$ の面と混ざって、断面の色が見えなかった。色は濃い紫 `#5a1e5c`。(5) 小さなグラフは進み具合の変数があるとき、進み具合 0・1 でも出す（1 で塗りの面積 = 体積）。断面（図の行）だけを 0・1 で出さない。値の行の式 `A\left(x_0\right)=\int_{0}^{x_0}x_0y\,dy` は MathLive で出す。(6) 65 点の値は `evalValue` の結果を式（パラメータ・定義を含む）ごとに覚え（`sectionNumbers`）、進み具合を動かしても求め直さない（A(x₀) だけ 1 点求める）。式・パラメータが変わったら古い予定を捨てる。(7) 手で確かめた数（Chrome・PC がほかの作業者のビルドで混んでいる中）: 3D・2D とも 65 点の $A(x)$ は $x^3/2$・$2x + 2$ と差 0（一時的に値を出した）、進み具合 50 % で $A(0.5) = 0.0625$・3、100 % で 0.5（全体 0.125）。小さなグラフが出るまで 0.2〜0.4 秒（1 コマの計算 1〜4 ms）。ただし「∫ 積分を描く」の直後に three.js のシェーダーの組み立てで主の糸が 2 秒止まることがあり、その回は 2.2〜2.8 秒（IV7 の前の版でも同じ止まり: debug-log）。進み具合の ▶ の間、コマの間隔は中央 18.0 ms・最大 19.0 ms、点は 52 か所を動いた。保存して開き直すと断面積の行とグラフが同じ値で出る。console のエラーは 0 件（403 を除く） |
| IV8 | 済み（2026-12-04。`ed81837`） | 作ったもの: `core/src/lib.rs` の `integral_view_style(tall, keep_source)`・`Ctx.keep_source`（`plot` の最初に取り出す。その 1 回だけ効く）、`core/src/set_image.rs`（`finite_triangles` に入力側の位置を渡し、残した頂点ごとに $(u, v, 0)$ を `Mesh::target` に入れる。部分をつなぐときも同じ順に）、`core/tests/integral_views.rs` の `surface_flatten_keeps_source`、`web/src/lib/flatten.ts`（`placeFlat`・`stretchMax`・`valueKindOf`・`savedValueKind`）・`flatten.test.ts`（latex.ts の作り分けもここで確かめる）、`latex.ts` の `IntegralView.flatten`（`stretch`・`kind`）・`IntegralValueKind`・`integralDisplay` の `valueKind`、`types.ts` の `PlotRequest.integralView.keepSource`・`PlotItem.integralFlatten`（保存しない）・`integralValueKind`（保存する）・`auxFlatten`、`IntegralViewInfo.flatten`、`plotClient.ts`・`plot.worker.ts`（`integral_view_style` と `shapeKey`）、`persist.ts`、`App.svelte`（`flattenOf`・`flatMesh`・`setIntegralFlatten`・`setIntegralValueKind`・`togglePlayFlatten`、`tallFor` に `keepSource`）、`ExpressionItem.svelte`（「色: f / 伸び J / f · J」・J の viridis の帯・「平らに広げる」のスライダーと ▶・値の行の説明）、README。計画との違い: (1) **`target` のつなぎは `mesh::merge` を変えず、`set_image.rs` の中で同じ順に並べる**（`merge` が移した先を持ち越すようにすると、写像の行・座標系を含む「集合の和」などの今の振る舞いが変わりうる）。(2) **`keep_source` を頼むのは、平らに広げるを一度でも動かした図の行だけ**（IV3 の `tall` と同じ形。初めて動かしたときに 1 回だけ作り直す: 依頼は粗い版と本番の 2 回。その後は 0 回）。動かしていなければ依頼も見た目も今と同じ。(3) **色の種類の既定は「選んでいなければ f、平らに広げるを一度でも動かした後は f · J」**（D15 の「広げている間の既定は f · J」を $s > 0$ の間だけにすると、0 をまたぐたびに色の式が変わって作り直しが要る。初めて動かしたときの作り直しで 1 回だけ変える）。チップで選んだ種類は保存し、選ばずに f · J になったものは保存しない（開き直すと f）。(4) Viewer.ts は変えていない（`setPlot` が `target` のある図を混ぜる元として覚え、`setMorph` で混ぜる今の道のまま）。(5) 長方形の向き: `target` の x が計算エンジンの 1 つ目の入力（式の中で先に出てくる媒介変数 = `latex.ts` の `params[0]`）。置き場所は、届いた $(u, v)$ の範囲の真ん中を表示範囲の真ん中へ（進み具合で範囲が縮むと、長方形も真ん中を中心に縮む）。(6) J の色は、画面で `diverging` を外し色の範囲を $[0, \max J]$（有限な値の最大）にして viridis で塗る（計算エンジンの説明の「色は値: 青 −q 〜…」は変えていない。式の下の色の帯は 0・半分・最大）。(7) 座標の形 $\iint f\,dx\,dy$ には出さない（伸びが符号付きの $(\mathbf r_u \times \mathbf r_v)_z$ で、$f \cdot \lvert\mathbf r_u \times \mathbf r_v\rvert$ の合計が積分の値にならない）。(8) 手で確かめた数: テストの球（細かさ 40）は頂点 60,861・三角形 119,850、平らな側の面積 19.739210、J の和 12.56618、f · J の和 4.18860。Chrome（表示範囲 ±5）の 3D は頂点 24,953 で `setMorph` 1 回 2.2 ms（p95 2.6・最大 18.8）、▶ の間のコマの間隔の真ん中 16.7 ms（最大 17）。2D（投影）は頂点 56,612 で `setMorph` 4.7 ms（p95 5.3・最大 53）、コマの間隔の真ん中 16.7 ms（最大 50 が 1 回）。▶ の間の `plot` の依頼は 3D・2D とも 0 回。色を J にすると、長方形の両端（$u = 0, \pi$）が暗く真ん中が明るい。途中（$s = 0.5$）の極の近くも乱れは見えなかった。開き直すと平らに広げるは 0、色の種類は選んだもの（J）。2D の切り口の表示では曲面が線になるので、`target` は無く動かない |
| IV9 | 済み（2026-12-04。`f0a1d56`） | 作ったもの: `samples.ts` の群「積分の見せ方」（11 の例）・`IntegralViewSetting`（`Sample.integralView`: `target`・`bands`・`lift`・`unroll`・`surface`・`accumAt`・`flatten`・`valueKind`・`story`・`play`）・`Sample.playLift`、`App.svelte` の `openIntegralView`（`addSample` の積分の所の直後。計算し直す設定を先に、動かすだけの設定を後に入れる）、`integralSamples.test.ts`、README。計画との違い: (1) 半円の幕は、既定の範囲 ±10 では小さく薄いので表示範囲を指定し（x −1.5〜3.5・y・z ±1.5）、曲面の濃さは 0.6（1 だと曲面が幕を隠す）。`story: true` は付けず（▶ を押す前の状態で開く。`story` の設定は用意した）。(2) 円と F の 2 例は広げる 1 の状態、折れ線は `play: 'unroll'` で開いて広げる、累積関数の sin は `play: 'accum'`。(3) 値の行は 4 桁で一致（半円 3.5708・円と (−y, x) 6.28319・円と (1, 0) 0・折れ線 3.77124・対象 2（式全体 2.5）・薄切りの途中 0.0078125・球 4.18879）。(4) 掃引は `?bench=1&set=samples` で足した 11 の誤り 0（全体で誤り 1 件は「コーヒーカップ → トーラス」のぶれ。debug-log）。`tools/visual` の掃引（メッシュの比較）は計算エンジンを変えないので足していない |

## 1. 調べた結果（2026-12-03。版 `d5a95d9`）

### 1.1 今ある部品

| 部品 | 場所 | この計画での使い道 |
|---|---|---|
| 積分の図を作る式 | `web/src/lib/latex.ts` の `integralDisplay` → `integralView(toks, i, …)`（`i` は積分記号の字句の位置）。結果は `IntegralView`（`latex`・`note`・`sweep`・`partial`・`extras`・`valueColor`・`colorChoice`） | IV0 は `i` を選べるようにするだけ。IV1・IV4・IV6・IV7・IV8 は `IntegralView` に項目を足す |
| 積分の分類（出てきた順。入れ子の累次積分は 1 つにまとめる） | `latex.ts` の `integralKinds`・`classifyIntegral`（`skip` に内側の積分の位置を入れる） | IV0 の「対象の一覧」は同じ数え方 |
| 定積分の近似 | `latex.ts` の `riemannDisplay`（最初の積分だけ。上下の端が逆でも描く: #179） | IV0 で対象を選べるようにする |
| 進み具合のスライダーと ▶ | `App.svelte` の `fillIntegral`・`setIntegralProgress`・`togglePlayIntegral`（0.08 秒ごとに作り直す。`INTEGRAL_PLAY_SECONDS = 6`）、`updateIntegralValue`（途中までの値。80 ms か前の計算の 2 倍の間をあける）、`ExpressionItem.svelte` の `.integral-sweep` | 今のまま残す。新しいスライダーは同じ場所に並べる |
| 添えて描く行 | `IntegralExtra`（`role`: path・field・point・tangent・normal・vector・component・riemann）、`App.svelte` の `EXTRA_COLORS`・`integralExtras` | 役を足す（IV1・IV6・IV7） |
| 値の色 | flags のビット 9（`PLOT_VALUE_COLOR = 512`）、`core/src/set_image.rs` の `set_value_color`・`build`（像集合 `{(r, 値) ∣ 条件}` の最後の成分を色の値にする。曲線は節ごと、曲面は頂点ごと）、`MeshResult::complex_values`（3 つずつの 1 つ目が値）・`value_range`（$\pm q$）・`diverging` | **幕の節の列の出どころ**（IV4）。IV8 の色 |
| 色の対応表 | `web/src/lib/surfaceMaterial.ts` の `COLORMAP_GLSL`（viridis・turbo・shade（式の色の明暗）・vivid・diverge・signed）と `colormap(t, which, base)`、JS 版 `colormapColor`。`FRAGMENT_APPLY` に 3 つの塗り方: `uValue`（表示していない座標・積分の値の色。`uColormap` で対応表を選ぶ。signed は $q/4$ ごとの等値線）、`uComplex`、`uHeat`（2D の `z = f(x, y)` の塗り分け） | IV2 の帯は `FRAGMENT_APPLY` に足す。IV3 の高さの色は `uHeat` を広げる |
| 格子線（等高線） | `surfaceMaterial.ts` の `gridLine`（`vGridPos`・`uGridSpacing`。`fwidth` で太さを画素にそろえる） | 帯の境の線は同じ書き方 |
| 位置を混ぜる動き | `Viewer.ts` の `setMorph`・`morphed`（`mesh.target` があれば $(1-s)q + sT(q)$。CPU で混ぜ、法線を作り直す）、`coords.ts` の `mixPositions`・`vertexNormals`、`core/src/coords.rs` の `CoordMap`・`Mesh::target`、`MeshResult::take_target` | IV8（曲面を $(u, v)$ へ）が使う。IV3・IV5 は使わない（2.3・2.4） |
| 3D オブジェクトに 1 次式を掛ける | `Viewer.ts` の `setPlotTransform`（回した陰関数。`group.children[0]` の行列） | IV3 の持ち上げは、その外側の `group` の拡大にする |
| 幕を立てる向き | `latex.ts` の `integralView`（平面の曲線は $z$、座標の平面の上の空間の曲線はその平面に垂直な軸、斜めの平面は `curvePlane` が数値で法線を求める。どれも $\mathbf e \perp \mathbf r'$） | IV4 の幕の向き $\mathbf e$ |
| 弧長・積分の値 | `core/src/quad.rs`（適応型のガウス・クロンロッド）、`expand.rs`。画面からは `evalValue`（`App.svelte`）で LaTeX の式の値を求める | $L = \int_a^b \lvert\mathbf r'\rvert\,dt$ は式を作って `evalValue` に渡すだけ |
| 設定を数で渡す道 | `lib.rs` の `conformal_style`・`flow_style` など（`plot` の前に呼ぶ。その 1 回だけ効く）と、`plot.worker.ts` の `shapeKey`（155 行）の `base`（キャッシュの鍵） | IV3・IV8 の設定（2.6）。**flags のビットは使わない** |
| サンプルで積分の図を出す | `samples.ts` の `integral?: number`・`riemann`、`App.svelte` の `sample.integral` の所 | IV9 |

### 1.2 確かめた今の動き

画面の式は `latex.ts` を node で直接呼び、計算エンジンは `core/tests/` に一時的なテストを置いて確かめた（テストは消した。時間はデバッグ版なので書かない）。

**#198（1 行に複数の積分）**

- `\int_0^1t\,dt+\int_0^2t\,dt` は、計算エンジンでは `@int(t,0,1)(t) + @int(t,0,2)(t)` で、値は 2.5
- `integralDisplay` は `toks.findIndex(INTEGRALS)` で最初の積分だけを見る。図は $0 \le t \le 1$、`partial` は 1 つ目の積分（値 0.5）。
  `riemannDisplay` も同じ（`exact` は `\int_{0}^{1}t\,dt`）。積 `2\int_0^1 t\,dt\cdot\int_0^2 t^2\,dt` でも 1 つ目だけ
- `integralKinds` は 2 つとも「定積分」と出す。`\int_0^1 x\left(\int_0^x y\,dy\right)dx`（内側が中身の一部）も 2 つと数える（丸ごと内側の累次積分だけ 1 つにまとめる）
- 式の下の「範囲全体の積分 = 0.5」は、どの積分の値か書いていない（行の値は 2.5）

**#167（上端が座標の積分）**

- `y=\int_0^x\sin t\,dt` は `y= @int(t,0,x)(sin t)` で、2D 表示では曲線 `y = f(x)`（401 点。$1 - \cos x$ との差は最大 $2.4 \times 10^{-7}$ = f32 の丸め）、
  3D 表示では曲面 `y = f(x, z)`。説明に「変数の端の積分は近似です」が付く
- `y=` の無い `\int_0^x\sin t\,dt` は `z = f(x, y)` として読まれ、2D 表示では平面の塗り分けになる（累積関数の曲線にはならない）
- `F\left(x\right)=\int_0^x\sin t\,dt` は関数の定義の行で、README のとおり `y = F(x)` として描く（`equation.rs` の定義の行の道。`plot` を直接呼ぶ一時テストでは `Err` になり、
  理由は WASM 以外では読めなかった。**確かめていない**: 画面で今どう描かれるかは、IV1 の最初に確かめる（IV1 のやること 0））
- 「∫ 積分を描く」は、どの形でも「範囲か中身に、積分の変数でない x があるので描けません（x が数なら描けます）」。`riemannDisplay` も同じ誤り
- 上端がパラメータ（`\int_0^a\sin t\,dt` と $a$ のスライダー）なら図が出て、進み具合も動く。ただし面積と累積関数の点を一緒には出せない
- 値: $\int_0^{-2}\sin t\,dt = 1.416146836547143$（$= 1 - \cos 2$。上端 < 下端でも値は正しい）。
  `@at(@diff(x) ( @int(t,0,x)(sin t)),x,1)` $= 0.8414709848078965 = \sin 1$、上端が $x^2$ なら $1.682941969615793 = 2\sin 1$（**上端についての微分は、連鎖律も含めて計算エンジンでもう求められる**）
- 穴: `@int(t,1,x)(1/t)` は $x = -1, -0.5, 0$ で値なし（発散）、$x = 0.5$ で $-0.693\ldots$。`@int(t,0,x)(tan t)` は $x = 2, 3$ で値なし。
  曲線 `y= @int(t,0,x)(1/(t-2)^2)` は $x < 2$ だけ描かれる（最大の $x$ は 1.9956）
- **見つけた誤り**: 曲線 `y= @int(t,1,x)(1/t)` に、$x = -1$ の点が 1 つだけ出る（$(-1, 9.7 \times 10^{-14})$。同じ積分を定数として計算すると値なしなのに、
  曲線の道では特異点 $t = 0$ の両側が打ち消し合って 0 になる）。IV1 で直す
- **見つけた誤り**: `\int_1^0 x\,dx` の図は、条件が $1 \le x \le 0$（空の集合）になり、何も描かれない（近似の図は #179 で直してあるが、図そのものは直っていない）。
  累積関数で上端を下端より左へ動かすと、ここに当たる。IV1 で直す

**幕・値の色**

- 平面の曲線の線積分 `\int_{\{(\cos t,\sin t)\mid 0\le t\le\pi\}}x^2+y\,ds` の図（3D 表示）は `⦃(cos u, sin u, v((cos u)^2+(sin u)))∣0<=u<=π, 0<=v<=1⦄`（像集合）。
  **57,517 頂点・112,266 三角形**（動かしている間の粗い版で 6,699 頂点）。`grid_coords` は空で、頂点の媒介変数の値は返らない。
  三角形の面積の和は 3.5705（積分の値は $\pi/2 + 2 = 3.5708$）
- 2D 表示では同じ式を押しつぶすので、幕は面積の無い三角形（線にしか見えない）
- 「値の色」（`⦃(cos u, sin u, 値)∣0<=u<=π⦄` に flags 512）は曲線で、**1,538 個の節と、節ごとの値**が返る（粗い版は 462 個）。
  節の列は **154 本の続きに分かれて返る**（間に NaN。隣の続きの端は同じ点）。節を折れ線としてつなぐと長さは 3.1415919（差 $7.7 \times 10^{-7}$）、
  台形の面積 $\sum \tfrac12(h_k + h_{k+1})\ell_k$ は 3.5707944（差 $2.0 \times 10^{-6}$。粗い版は差 $1.3 \times 10^{-4}$）
- 同じことをほかの形で: 直線の上の $\sin 20u$（$0 \le u \le 3$。1,230 節）は面積の差 $3.4 \times 10^{-5}$、$\mathbf F \cdot \mathbf T$（円。2,154 節）は差 $2.9 \times 10^{-6}$、
  折れ線 $(u, \lvert u\rvert)$ は長さの差 $10^{-14}$、平面 $z = 1$ の上の空間の曲線も節の $z$ は 1 のままで値が付く
- 広げた先を式で書く案（点の成分に $\int_0^u\lvert\mathbf r'\rvert\,dt$ を入れた像集合）は、頂点は出るが**三角形が 0 個**で、時間もデバッグ版で 90 秒を超えた。採らない
- 曲線の長さは値として求まる: `@int(t,0,π)(abs(@diff(t)(cos t, sin t)))` $= 3.1415926535897922$、楕円 $(2\cos t, \sin t)$ は 9.688448220547674

**曲面・立体**

- 3D の `z = x^2/5 + y/2` は 1,772 頂点。`grid_coords` は空（格子線・色は頂点の位置から）
- **高さの切り詰め**: 3D の `z = x^2+y^2-3`（表示範囲 $\pm 5$）は、頂点の高さの最大が 15.0（= 縦の上の端 + 箱の高さ）で止まり、三角形は 966 個（切り詰めの無い式は 3,069 個）。
  本当の最大は 47。箱の外は切り取り面で見えないので今は困らないが、持ち上げ（縦を縮める）では外の部分が箱の中へ入ってくる（IV3）
- 2D の `z = f(x, y)`（塗り分け）は `mesh::flat_map`: 41 × 41 の格子で、位置は平面、`grid_coords` の 3 つ目が値。色は `uHeat`（**式の色の暗い色 → 明るい色の 1 種類だけ**。色の範囲は縦の表示範囲）
- 2 重積分の立体 `⦃(x,y,z)∣0<=x<=1, 0<=y<=x, min(0,xy)<=z<=max(0,xy)⦄` は「不等式の領域（6 本）」のメッシュ（3,454 頂点）
- 立体の切り口 `⦃(x,y,z)∣x=0.5, 0<=y<=x, min(0,xy)<=z<=max(0,xy)⦄` は「x = f(y, z)（不等式で切り取り）」として描ける（455 頂点。全部の頂点で $x = 0.5$）。
  断面積 `@int(t,0,0.5)(0.5 t)` $= 0.0625$
- 面積分の値の色（球 `⦃(sin u cos v, sin u sin v, cos u, (cos u)^2)∣…⦄` に flags 512）は 57,055 頂点。`grid_coords` は空。
  色の値に面積の伸び $\lvert\mathbf r_u \times \mathbf r_v\rvert$ の式を入れても描ける（色の範囲は $\pm 0.997$ の発散型。0 以上の量でも負の側の色が残る）
- 像集合は、入力側（媒介変数の平面）の図形を作ってから写す（`set_image.rs` の `build` の `inner.positions` が $(u, v)$）。写した後は入力側の位置を捨てている

### 1.3 無いもの

- 対象の積分を選ぶ仕組み、表示中の値がどの積分かの表示（#198）
- 端に座標のある積分の図、面積と累積関数の点・接線を一緒に動かす仕組み（#167）
- 帯の色（どの塗り方にも無い）、3D の曲面を高さで塗る設定（3D の `z = f(x, y)` は式の色 1 色）
- 平面 ⇔ 曲面の動き、幕を広げる動き、被積分関数の曲面を積分の図に添えること、段を通して再生すること
- 薄切り（断面の強調と断面積のグラフ）、曲面を媒介変数の平面へ広げる動き

### 1.4 `plan-roadmap.md` の 3 章の記述と違った所

- 「`z = f(x, y)` の 2D 表示の塗り分け（viridis・turbo・式の色の明暗）」とあるが、選べる 3 種類は**表示していない座標の値の色**（`HiddenStyle.colormap`）で、
  2D の塗り分けは式の色の明暗だけだった。IV3 で、2D の塗り分けにも対応表の選択を足す
- 「広げるは `setMorph`・`extra_target` と同じ形で作れる見込み」は、幕の頂点の媒介変数の値が返らないことと、1 次式の混ぜ方では幕がつぶれる形があること（2.4）から、
  別の作り（節の列から画面が組み立てる）にした。`setMorph` を使うのは IV8（曲面を $(u, v)$ へ）だけ

## 2. 全体の決めごと

### 2.1 動きは画面で作る（計算し直さない）

| 動き | 何を動かすか | 計算エンジンを呼ぶか |
|---|---|---|
| 進み具合（今ある） | 積分の範囲を縮めた式を作り直す | 呼ぶ（今のまま。0.08 秒ごと） |
| 帯の入り切り・段の数（IV2） | シェーダーの uniform | 呼ばない |
| 持ち上げ $\lambda$（IV3） | 3D オブジェクトの縦の拡大 | 呼ばない |
| 広げる $\mu$（IV5） | 節の列から頂点を組み立て直す（画面。節 2,000 個で 0.2 ms 以下） | 呼ばない |
| 曲面の濃さ（IV6） | 材質の濃さ | 呼ばない |
| 通して再生（IV6） | 上の 4 つを時間の関数で動かす | 呼ばない（値の文字だけ、今の間のあけ方で計算する） |
| 上端 $x_0$（IV1）・断面 $x_0$（IV7） | 式を作り直す（進み具合と同じ道） | 呼ぶ（進み具合と同じ） |
| 曲面を $(u, v)$ へ（IV8） | `setMorph`（位置を混ぜる） | 呼ばない |

完了の条件に「動かしている間、計算の時間の表示が変わらない・`plot` の依頼が 0 回」を入れる。

### 2.2 色は「値 → 帯 → 対応表」の順

- 帯は、色の対応表に入れる前の**値**を段の真ん中の値に置き換えるだけ（シェーダーの `floor`）。対応表・色の範囲・計算した形は変えない
- 段の境は**きりの良い値**（$1, 2, 2.5, 5 \times 10^k$ の倍数。D5）。境に細い線を引く（`gridLine` と同じ `fwidth` の書き方）。式の下の色の帯も同じ境で段にし、境の値を目盛りに出す
- **虹色の対応表は足さない**（文書 4 の D17）。高さの色に使えるのは viridis・式の色の明暗・発散型（signed。0 が白）。今ある turbo（表示していない座標の色の選択肢）は消さないが、
  新しい選択肢には入れない（D6）
- 曲線の値の色は頂点ごとの色（JS の `colormapColor`）なので、JS でも同じ置き換えをする（`bands.ts` の `bandValue`）。境は線分 1 本ぶんぼやける（節が細かいので許す）

### 2.3 持ち上げは、縦の拡大

持ち上げの割合 $\lambda \in [0, 1]$ で、点 $(x, y, z)$ を $(x, y, z_0 + \lambda(z - z_0))$ に描く。$z_0$ は基準の高さ（D8: 縦の表示範囲に 0 が入っていれば 0、入っていなければ近いほうの端）。

- 作り: `Viewer.ts` の図形の `group` に `scale.z = max(λ, 10⁻³)`・`position.z = (1 − λ) z₀` を入れる。頂点は書き換えない。法線は three.js が逆転置で直す
- 色と等高線は `gridCoord`（拡大の前の座標）から決まるので、$\lambda$ を動かしても変わらない。$\lambda = 0$ の平面は、2D の塗り分けを 3D で見たものになる
- 切り取り面（表示範囲の箱）は表示の座標のままなので、$\lambda < 1$ では、箱の外にあった高い所が箱の中へ入ってきて見える（それでよい。平面では全部が見える）。
  ただし計算エンジンが高さを切り詰めている（1.2）ので、持ち上げを使う行は、切り詰めの幅を広げて作る（IV3 の 4）
- `setMorph`（`mesh.target` に平らな位置を入れて混ぜる）にしない理由: 毎コマ CPU で頂点と法線を作り直す（幕の今の形は 5 万頂点）、境目の線・粗い版にも移した先が要る、
  座標系の道（`coord_system`）に乗せると注目する点・位相・切り口のふたが止まる。拡大なら 1 行で、子の線も一緒に動く
- 光線で描く層（`gpu3d`）は拡大が効かない。持ち上げが 1 未満の間は、その行をメッシュで描く

### 2.4 幕は節の列から作り、長さを変えずに広げる

**幕の形**: 積分の図の行を、今の像集合の曲面の式ではなく、**値の色の曲線の式**（今の「値の色」と同じ `{(\mathbf r(u), h(u)) \mid a \le u \le b}` に flags 512）で頼む。
返った節 $B_k$（位置）と $h_k$（値 = 高さ）から、画面が帯の形のメッシュを作る: 底の頂点 $B_k$、上の頂点 $B_k + h_k\mathbf e$（$\mathbf e$ は幕を立てる向きの単位ベクトル）。

- 続きをつなぐ: 返る列は NaN で区切られた続きに分かれている（1.2）。前の続きの終わりと次の続きの始まりが同じ点（距離が全体の長さの $10^{-6}$ 倍以下）ならつなぐ。
  離れていれば別の走り（場合分けの経路・定義されない所）
- 高さの符号が変わる区間には、1 次式で求めた $h = 0$ の節を足す（1 つの四角形に正と負が混ざらない）
- 弧長は折れ線の長さの累積 $s_k = \sum_{j<k}\ell_j$（$\ell_j = \lvert B_{j+1} - B_j\rvert$）。画面に出す長さ $L$ は、式 $\int_a^b\lvert\mathbf r'\rvert\,dt$ を `evalValue` で求めた値（折れ線の長さは確かめに使う）
- 幕の面積（符号付き）は $S = \sum_k \tfrac12(h_k + h_{k+1})\ell_k$。積分の値と比べられる（1.2 の差は $2 \times 10^{-6}$）

**広げ方**（$\mu \in [0, 1]$。0 が元の幕、1 がまっすぐ）: 底の曲線は平面 $\Pi$（法線 $\mathbf e$）の上にある。$\Pi$ の中の直交する単位ベクトル $\mathbf d_1, \mathbf d_2$ を取り、
区間 $k$ の向きを角度 $\theta_k = \operatorname{atan2}(\Delta_k \cdot \mathbf d_2,\ \Delta_k \cdot \mathbf d_1)$（$\Delta_k = B_{k+1} - B_k$）で表す。
角度は続けて巻き戻す（$\theta_k \leftarrow \theta_{k-1} + \operatorname{wrap}(\theta_k - \theta_{k-1})$、$\operatorname{wrap}$ は $(-\pi, \pi]$ へ）。広げた先の軸の始点を $\mathbf p^*$、向きの角度を $\theta^*$ として

$$\theta_k^{\mu} = (1-\mu)\,\theta_k + \mu\,\theta^*,\qquad P_0^{\mu} = (1-\mu)\,B_0 + \mu\,\mathbf p^*,\qquad P_{k+1}^{\mu} = P_k^{\mu} + \ell_k\left(\cos\theta_k^{\mu}\,\mathbf d_1 + \sin\theta_k^{\mu}\,\mathbf d_2\right)$$

底の頂点は $P_k^{\mu}$、上の頂点は $P_k^{\mu} + h_k\mathbf e$。

- どの $\mu$ でも線分の長さは $\ell_k$ のまま。$\mathbf e$ は $\Pi$ に垂直なので、四角形の面積 $\tfrac12(h_k + h_{k+1})\ell_k$ も変わらない。**動いている間ずっと、幕の面積 = 積分の値**
- 曲がり（となりの区間との角度の差）が $(1-\mu)$ 倍になる。円は、半径が $1/(1-\mu)$ 倍の弧になりながら開く。角のある経路（折れ線）は、角が $(1-\mu)$ 倍に開く
- $\mu = 1$ で、$\mathbf p^*$ から向き $\theta^*$ の線分（長さ $\sum\ell_k$）の上に、高さ $h_k$ が並ぶ。弧長 $s$ の関数 $g(s) = f(\mathbf r(s))$ のグラフの下の面積 $\int_0^L g(s)\,ds$ の図
- 走りが 2 本以上あるときは、$\mu = 1$ で前の走りの長さの分だけ先から続けて並べる（$j$ 本目の始点は $(1-\mu)B_0^{(j)} + \mu(\mathbf p^* + S_j\mathbf d^*)$、$S_j$ は前の走りの長さの和）
- 位置を 1 次式で混ぜる方法 $(1-\mu)\mathbf r(t) + \mu(\mathbf p^* + s(t)\mathbf d^*)$ を採らない理由: 軸と逆向きに進む所（行って戻る経路・軸と逆向きの線分）で、途中の幕の幅が 0 につぶれる。
  面積も途中で変わる

**広げた先**（D10）: 表示の横の軸の上に、原点から（3D 表示では点 $(s, 0, h)$、2D 表示では $(s, h)$）。今の 1 変数の定積分の 3D の図（横の軸の上に立てた幕）と同じ場所・同じ向きなので、
広げ終わった図は $\int_0^L g(s)\,ds$ の図そのもので、軸の目盛りがそのまま $s$ と値になる。原点が表示範囲の外なら、左の端・$y$ は範囲に入る 0 に近い値から。
座標の平面でない平面の上の曲線は、その平面の中で、始点を動かさず始点の接線の向きに広げる（$\mathbf p^* = B_0$・$\theta^* = \theta_0$）。

**2D 表示**（D12）: 真上から見ると幕は線なので、底の曲線は同じ式で動かし、高さは平面の中で底に垂直な向き $\mathbf n_k^{\mu}$ に $\mu$ 倍して出す（上の頂点 $P_k^{\mu} + \mu h_k\mathbf n_k^{\mu}$）。
$\mu = 0$ は曲線、$\mu = 1$ はグラフの下の面積。途中の面積には意味が無い（説明に書く）。

### 2.5 どの積分か（対象）を、全部の機能の入口にする

積分の図・途中の値・近似・この文書で足すもの全部が、行ごとの「対象の積分」（`integralTarget`。0 から数える）を見る。
数え方は `integralKinds` と同じ（丸ごと内側の累次積分は外側に含める）。式の下に、対象を選ぶチップと、選んだ積分の式・値を出す（IV0）。

### 2.6 実装の土台（全体の作り）

**新しいファイル**

| ファイル | 中身 |
|---|---|
| `web/src/lib/bands.ts`・`bands.test.ts` | 段の幅・段の真ん中の値・境の一覧（IV2） |
| `web/src/lib/curtain.ts`・`curtain.test.ts` | 節の列をつなぐ・帯のメッシュ・広げる・途中まで・面積と長さ（IV4） |
| `web/src/lib/integralStory.ts`・`integralStory.test.ts` | 通して再生の時間 → 状態（IV6） |
| `web/src/lib/MiniGraph.svelte` | 式の下の小さなグラフ（IV7。文書 10 の断面の積分のグラフと同じ部品にする） |
| `core/tests/integral_views.rs` | 物差し（IV1 の値・穴、IV3 の切り詰め、IV8 の入力側の位置） |

**データの形（下書き）**

```ts
// latex.ts
export interface IntegralTarget { index: number; label: string /* チップと値の行に出す、その積分だけの LaTeX */; kind: string }
export function integralTargets(latex: string, regions?: Record<string, string>): IntegralTarget[]
export function integralDisplay(latex, progress = 1, scale = 1, flat = true, color = false, evaluate?, which = 0, at?: number): IntegralView | { error: string } | null
export function riemannDisplay(latex, method, n, which = 0, at?: number): RiemannView | { error: string } | null

export interface IntegralView {
  // …今の項目…
  target?: { index: number; count: number; label: string }                       // IV0
  accum?: { variable: string; at: number; reversed: boolean;                      // IV1: 端に座標のある積分
            value: string /* F(x₀) の LaTeX */; slope: string /* F′(x₀) の LaTeX */; integrandAt?: string /* F′ = f と言えるときの f(x₀) */ }
  curtain?: { e: [number, number, number]; length: string /* ∫|r′|dt の LaTeX */; inPlane: boolean /* 座標の平面か（広げた先を横の軸にできる） */ } // IV4
  surface?: string                                                                 // IV6: 被積分関数の曲面 z = f(x, y) の LaTeX
  section?: { variable: string; at: number; area: (x: number) => string }         // IV7: 断面積 A(x) の LaTeX を作る関数
  flatten?: { stretch: string /* |r_u × r_v| の LaTeX */ }                         // IV8
}
// IntegralExtra['role'] に足す: 'negative'（負の寄与）・'accum'（累積関数の曲線）・'guide'（縦の線）・'integrand'（被積分関数の曲線・曲面）・'section'（断面）

// bands.ts
export function bandStep(lo: number, hi: number, n: number): number      // きりの良い段の幅
export function bandValue(v: number, step: number): number               // 段の真ん中の値 (floor(v/step) + ½) step
export function bandEdges(lo: number, hi: number, step: number): number[]

// curtain.ts
export interface CurtainRun { base: Float64Array /* 3K 個 */; h: Float64Array /* K 個 */; s: Float64Array /* K 個。折れ線の長さの累積 */ }
export interface Curtain { runs: CurtainRun[]; e: [number, number, number]; length: number; area: number /* 符号付き */ }
export function buildCurtain(points: ArrayLike<number>, values: ArrayLike<number>, e: [number, number, number]): Curtain
export interface UnrollTarget { origin: [number, number, number]; dir: [number, number, number] } // p* と d*。null なら始点の接線
export function curtainMesh(c: Curtain, mu: number, target: UnrollTarget | null, flat: boolean, upTo = 1):
  { positions: Float32Array; indices: Uint32Array; gridCoords: Float32Array /* (s, 0 か 1, 高さ) */; top: Float32Array; bottom: Float32Array }
```

```ts
// types.ts（PlotStyle に足す。どれも無ければ今と同じ）
bands?: number                                   // およその段の数。0・無しはなめらか
heightColor?: 'viridis' | 'shade' | 'signed'     // 高さ（縦の座標）で塗る
heightRangeOf?: number                           // 色の範囲を借りる行の id（幕と曲面で色をそろえる）
lift?: number                                    // 持ち上げ λ（無ければ 1）
curtain?: { e: [number, number, number] }        // 値の色の曲線を、帯の幕として描く
// PlotItem に足す（積分の式の側）
integralTarget?: number; accumAt?: number; integralLift?: number; integralUnroll?: number
integralSurface?: number /* 被積分関数の曲面の濃さ。無ければ出さない */; integralFlatten?: number; integralValueKind?: 'f' | 'stretch' | 'both'
```

```rust
// lib.rs（plot の前に呼ぶ。その 1 回だけ効く。flags のビットは使わない）
/// tall: 陽関数の曲面の高さの切り詰めを、箱の高さの何倍まで広げるか（0 なら今のまま = 1 倍）。IV3
/// keep_source: 像集合の曲面で、入力側の位置 (u, v, 0) を Mesh::target に入れる。IV8
#[wasm_bindgen] pub fn integral_view_style(tall: f64, keep_source: bool);
```

**画面までの道**

1. `latex.ts`: `integralDisplay` が `IntegralView` に項目を足す（幕なら `latex` を値の色の曲線の式にし、`curtain` を付ける）
2. `App.svelte` の `fillIntegral`: `view.valueColor = true`・`view.curtain = { e }`・`view.heightColor`・`view.bands` を入れ、添えの行を足す。
   スライダーの値（`integralLift`・`integralUnroll`）は `viewer.setLift`・`viewer.setCurtain` に渡すだけで、`schedule` しない
3. `plot.worker.ts`: `req.integralView?: { tall?: number; keepSource?: boolean }` を `integral_view_style` に渡し、`shapeKey`（155 行）の `base`（キャッシュの鍵）に足す。
   `MeshData` は今のまま（曲線の `positions` と `complexValues`、曲面の `target`）
4. `Viewer.ts`: `setPlot` で `style.curtain` があれば、曲線のメッシュを `buildCurtain` → `curtainMesh` で曲面のメッシュにしてから `applyPlot`（`morphed` と同じ場所。元の節は覚えておく）。
   `setCurtain(id, mu, target, upTo)` は覚えた節から組み立て直して形だけ差し替える。`setLift(id, λ, z0)` は `group` の拡大
5. `surfaceMaterial.ts`: `uBandStep`・`uHeightMap`（高さの色の対応表の番号 + 1。0 は今の `uHeat` の塗り方）を `GridUniforms` と `FRAGMENT_HEADER`・`FRAGMENT_APPLY` に足す
6. `ExpressionItem.svelte`: 式の下の積分の欄に、対象のチップ（IV0）、色の段（IV2）、持ち上げ・広げる・曲面の濃さのスライダーと「通して再生」（IV3・IV5・IV6）。
   `IntegralViewInfo` に値を足す

### 2.7 保存・共有

行の設定（対象の積分・色の段・高さの色・`z = f` の行の持ち上げ・値の色の種類）は保存する。動かして見るための値（進み具合・上端 $x_0$・図の持ち上げ・広げる・曲面の濃さ・再生の位置）は、
今の進み具合と同じく保存しない（D16）。古い保存データは、どの項目も無いので今と同じに開く。

## 3. 決めたこと（2026-12-03。全部おすすめの案で決まった）

| # | 内容 | おすすめ | 理由・ほかの案 | 決定（2026-12-03） |
|---|---|---|---|---|
| D1 | #198: 対象の選び方 | 積分が 2 つ以上ある行の「∫ 積分を描く」の横に、チップ「∫₁ ∫₂ …」を出し、**1 つだけ選ぶ**（既定は 1 つ目。保存する）。図・途中の値・近似は選んだ積分に当てる | 全部を同時に描く案は、色・凡例・スライダーが積分の数だけ要り、図が重なる。まず 1 つずつ | おすすめどおり |
| D2 | #198: 値の出し方 | 値の行を「**∫₂: $\int_0^2 t\,dt$ = 2**（式全体 = 2.5）」の形にする。積分が 1 つの行は今の文のまま | どの積分の値かを、番号と式の両方で出す。行全体の値と並べると、足して 2.5 になることも読める | おすすめどおり |
| D3 | #167: この文書で扱うか・見せ方 | **扱う**（IV1）。端に横の座標がある積分（`y=\int_a^x f(t)\,dt`・`F(x)=…`・`y=` の無い形）で、スライダー $x_0$ を出し、$a$ から $x_0$ までの面積・累積関数の点 $(x_0, F(x_0))$・接線（傾き $F'(x_0)$）・値を一緒に動かす | 図の式の $x$ に数を入れれば今の道で描ける。$F'$ も計算エンジンでもう求まる（1.2）。グラフの上で点をつかんで動かすのは、文書 6 の N4（点のドラッグ）の後 | おすすめどおり |
| D4 | 1 変数の定積分の図の、符号の色分け | **する**。正の寄与（杏〜紅）と負の寄与（青）を 2 色に分け、値の行に「正の部分・負の部分・合計」を出す。上端 < 下端なら色が入れ替わる。累積関数の図だけでなく、1 変数の定積分の図ぜんぶで | #167 の「$x < 0$・被積分関数が負の区間を比べる」には色が要る。今は 1 色で、説明の文だけが「軸より下は負」。前の見た目に戻す切り替えは作らない | おすすめどおり |
| D5 | 帯の境の決め方 | **きりの良い値**で区切る（およその段の数を選ぶ。既定 8。段の幅は $1, 2, 2.5, 5 \times 10^k$ から近いもの。0 は必ず境） | 色の範囲を $N$ 等分する案は、境が半端な値（$\pm 1.37$ の 1/8 など）になり、色の帯の目盛りが読めない。対数の目盛りのときだけ $N$ 等分 | おすすめどおり |
| D6 | 高さの色の対応表 | viridis・式の色の明暗・発散型（0 が白）の 3 つ。**虹色（turbo）は選択肢に入れない**。積分の図の既定は発散型（今の値の色と同じ色）、`z = f` の行の既定は viridis | 文書 4 の D17 と同じ方針。GIF の色は虹色に近いが、まねない。今ある turbo（表示していない座標の色）は消さない | おすすめどおり |
| D7 | 高さの色の範囲 | **図形の値の範囲**（表示範囲に入っている高さの最小〜最大。発散型は $\pm$ 最大）。幕と被積分関数の曲面は同じ範囲を使う。高さの色を選ばない 2D の塗り分けは、今のまま縦の表示範囲 | 縦の表示範囲（$\pm 5$）のままだと、値が $\pm 1$ ほどの式で色が薄い。自動だと、式のスライダーを動かしたとき色の範囲も動く（動きの間は形を作り直さないので変わらない） | おすすめどおり |
| D8 | 持ち上げの基準の高さと、使える所 | 基準は $z = 0$（縦の表示範囲に入っていなければ近い端）。`z = f(x, y)` の行の ⚙（3D 表示）と、積分の図（幕・立体・被積分関数の曲面を同じ $\lambda$ で） | 幕も立体も高さ 0 から立つので、0 が基準だと底が動かない | おすすめどおり |
| D9 | 幕の広げ方 | **長さを変えない広げ方**（2.4。曲がりを $(1-\mu)$ 倍に）。位置を 1 次式で混ぜる方法は採らない | 途中もずっと面積 = 積分の値。1 次式は、行って戻る経路で幕がつぶれる。計算は節の数に比例するだけで軽い | おすすめどおり |
| D10 | 広げた先 | **表示の横の軸の上に、原点から**（2.4）。座標の平面でない平面の上の曲線は、始点の接線の向きに | 軸の目盛りがそのまま $s$ と値になり、今の 1 変数の定積分の図と同じ場所になる。始点の接線の向きに広げる案（始点が動かない）は、向きが経路ごとに違い、グラフとして読みにくい | おすすめどおり |
| D11 | 広げた図が表示範囲より長いとき | **縮めない・切らない**（広げている間は、その図だけ表示範囲の箱で切らない）。値の行に「曲線の長さ $L$ = …」を出す | 縮めると面積が積分の値でなくなる。半径 2 の円は $L = 4\pi \approx 12.6$ で、$\pm 5$ の箱からはみ出すが、視点を引けば見える | おすすめどおり |
| D12 | 2D 表示での「広げる」 | **動かす**（2.4。底は同じ式、高さは $\mu$ 倍で開く）。持ち上げは 3D 表示だけ | 広げ終わった図（グラフの下の面積）は 2D がいちばん見やすい。3D だけにする案は、作りは減るが 2D で何も出ない | おすすめどおり |
| D13 | 通して再生の段と時間 | 6 段を各 1.5 秒（計 9 秒）: ① 平面を塗る → ② 経路を引く → ③ 持ち上げる → ④ 曲面を薄くする → ⑤ 広げる → ⑥ 止まる（**広げた図で止める**。もう一度 ▶ で最初から）。速さは ½・1・2 倍 | GIF は 6 秒で繰り返すが、学習には速い。最後は結論の図（面積）で止めるほうが読める。繰り返しは作らない | おすすめどおり |
| D14 | 2 重積分の薄切り | **入れる**（IV7）。進み具合の変数の値 $x_0$ の断面を強調し、断面積 $A(x_0)$ と、式の下の小さなグラフ（$A(x)$ の曲線・今の $x_0$ の印・そこまでの面積）を出す。**立体を並べ替える動きはやらない** | 断面の形を、面積を保ったまま棒に変える自然な動きが無い。図は「断面 ⇔ グラフの 1 点」の対応で足りる。小さなグラフは文書 10 の $A(c)$ と同じ部品 | おすすめどおり |
| D15 | 面積分の曲面を $(u, v)$ の平面へ広げる | **入れる**（IV8）。スライダーで曲面 → 長方形。色は「被積分関数 $f$」「面積の伸び $J = \lvert\mathbf r_u \times \mathbf r_v\rvert$」「$f \cdot J$」から選ぶ（広げている間の既定は $f \cdot J$） | 長方形の上で $f \cdot J$ を $du\,dv$ で足すと面積分になる、が見える。曲面は平らに広げると面積が変わるので、幕と違い「面積 = 値」にはならない（説明に書く）。`setMorph` に乗るので小さい | おすすめどおり |
| D16 | 保存・共有リンクに残すもの | 行の設定（対象・色の段・高さの色・`z = f` の持ち上げ・値の色の種類）だけ。動かして見る値（進み具合・$x_0$・図の持ち上げ・広げる・濃さ・再生）は残さない | 今の進み具合と同じ扱い。サンプルは、開いたときの値を `samples.ts` で指定する（IV9） | おすすめどおり |
| D17 | 2D ⇔ 3D の切り替えのときに、自動で持ち上げる演出 | **入れない** | 2D と 3D は別のメッシュで、切り替えのたびに作り直す。演出のために 3D のメッシュを待つと切り替えが遅くなる。持ち上げのスライダーと ▶ で同じものが見える | おすすめどおり |
| D18 | 曲面（被積分関数 $z = f$）の濃さの決め方（GIF の ④「曲面が消えて幕だけ残る」） | **濃さのスライダー**（0〜1。0 で出さない。既定 0 = 今の積分の図と同じ）。ボタン「幕だけ」は作らない | スライダーなら、通して再生（D13）の ④ で 1 → 0.08 と徐々に薄くでき、利用者も「薄く残す」を選べる。ボタンの案は表示・非表示の 2 つしかなく、④ の動きを作れない。既定 0 なのは、今の積分の図の見た目と行の数を変えないため | おすすめどおり |
| D19 | #167・#198 をどのステップで閉じるか | **#198 は IV0、#167 は IV1 で閉じる**（おすすめの順番の先頭に置く） | どちらも利用者から来た issue で、ほかのステップに依らずに閉じられる。IV1 は IV0 の「対象の積分」（`which`）の上に乗る（積分が 2 つある行の累積関数も、選んだ 1 つに当てる）。#167 の「$F'(x)$ の接線」も IV1 に入れる（計算エンジンで $F'$ がもう求まるので小さい） | おすすめどおり |

## 4. ステップの一覧

| # | 内容 | 前提 | 大きさ | 担当 |
|---|---|---|---|---|
| IV0 | 対象の積分を選ぶ（#198） | — | 小〜中 | B |
| IV1 | 累積関数の図: 上端を動かす・面積と点と接線・符号の色分け（#167） | IV0 | 中 | B |
| IV2 | 段階の色（帯） | — | 小〜中 | B |
| IV3 | 高さの色と、持ち上げる | IV2 | 中 | B |
| IV4 | 幕を節の列から作る・長さを変えずに広げる計算（`curtain.ts`） | — | 中 | A |
| IV5 | 幕を広げる（画面: スライダー・▶・$L$・2D 表示） | IV4 | 中 | B |
| IV6 | 被積分関数の曲面・濃さ・通して再生 | IV3, IV5 | 中 | B |
| IV7 | 2 重積分の薄切り（断面と $A(x)$ の小さなグラフ） | IV0 | 中 | B |
| IV8 | 面積分の曲面を $(u, v)$ の平面へ広げる | — | 小〜中 | B |
| IV9 | サンプル（群「積分の見せ方」）・README | 済んだもの | 小 | C |

**おすすめの順番**: IV0 → IV1（issue を先に閉じる）→ IV2 → IV3 → IV4 → IV5 → IV6（ここで GIF の流れが通る）→ IV8 → IV7 → IV9。

- IV0・IV2・IV4・IV8 は互いに独立なので、並べて進められる。IV4 は画面に出ない計算だけなので、最初に始めてもよい
- IV7 の小さなグラフは、文書 10 の断面の積分のグラフと同じ部品。文書 10 が先に作っていれば、それを使う（7 章）
- 3 章は 2026-12-03 に全部おすすめどおりに決まった（D1〜D4・D19 が IV0・IV1、D5〜D8 が IV2・IV3、D9〜D13・D18 が IV4〜IV6、D14 が IV7、D15 が IV8、D16・D17 が全体）

## 5. ステップごとの指示書

共通の決まり: コメントと README は日本語。`core/` で `cargo test --release`、`web/` で `npm test` と `npm run check` が通ること。
新しい `*.test.ts` は `web/src/lib/` に置くだけで `npm test` に入る（`web/scripts/test.mjs`。2026-12-03 から一覧に足さない）。テストのエラーの中身は WASM 以外では読めないので、`std::panic::catch_unwind` で成功・失敗だけ見るか、
計算エンジンの内側の関数を呼ぶ。開発サーバーは 5173 以外のポート。時間の条件はネイティブの `--release` と、手元の Chrome。
「`plot` の依頼が 0 回」は、`plot.worker.ts` への依頼を数えて確かめる（Playwright で `performance.mark` か、依頼の数を `window` に出す一時的なコード。コミットしない）。

### IV0: 対象の積分を選ぶ（#198）

- **担当**: B（理由: `latex.ts` の入口に番号を 1 つ通し、画面にチップを足す。今ある仕組みの上で、正解が値で決まる）
- **目的**: 1 行に積分がいくつあっても、図・途中の値・近似を当てる積分を選べて、出ている値がどの積分のものか分かる
- **平たい説明**: $\int_0^1 t\,dt + \int_0^2 t\,dt$ のように積分が 2 つある式は、図にできる面積も 2 つある。今は 1 つ目だけを黙って描いている。
  「∫₁」「∫₂」のチップでどちらの面積を見るかを選び、出ている値が「2 つ目の積分の値 2（式全体は 2.5）」のように、どれの値かが分かるようにする
- **触るファイル**: `web/src/lib/latex.ts`・`latex.test.ts`、`web/src/lib/types.ts`、`web/src/App.svelte`、`web/src/lib/ExpressionItem.svelte`、`web/src/lib/persist.ts`、README
- **やること**
  1. `integralTargets(latex, regions)`: 式の中の積分を、`integralKinds` と同じ数え方（丸ごと内側の累次積分は外側に含める）で並べる。
     `label` はその積分だけの LaTeX（積分記号から $d$ の文字まで。曲線の上の `P\,dx+Q\,dy` は続く項も）。`classifyIntegral` の `skip` と字句の範囲を共有する関数に分けて、二重に数えない
  2. `integralDisplay(…, which = 0)`・`riemannDisplay(…, which = 0)`: `findIndex` の代わりに `which` 番目の積分の位置を使う。`which` が範囲の外なら 0。
     結果の `IntegralView` に `target: { index, count, label }` を入れる
  3. `PlotItem.integralTarget?: number`（保存する。`persist.ts`）。式を書き換えて積分の数が減ったら、範囲に収める
  4. 画面: 積分が 2 つ以上のときだけ、「∫ 積分を描く」の横にチップ「∫₁」「∫₂」…（選んでいるものを強調。`title` にその積分の式）。押すと `integralTarget` を変えて `updateIntegral`。
     進み具合は 1 に戻す。近似の方法と分割数はそのまま
  5. 値の行（D2）: 積分が 2 つ以上なら「∫₂: （`label` を小さく描く）= 2（式全体 = 2.5）」。途中のときは「∫₂ の途中まで = …」。近似の行も「∫₂ の近似」。
     式全体の値は、行の値（今の表示）をそのまま使う
  6. 積分が 1 つの行は、見た目も文も今と同じ
- **実装の土台**

  ```ts
  /** 式の中の積分の位置（字句の番号）。丸ごと内側の累次積分は入れない */
  function integralPositions(toks: Token[], regions: Record<string, string>): { at: number; end: number }[]
  export function integralTargets(latex, regions = REGIONS): IntegralTarget[] {
    // toks = tokenize(latex); integralPositions(toks).map((p, k) => ({ index: k, label: joinToks(toks.slice(p.at, p.end)), kind: classifyIntegral(…)?.kind ?? '' }))
  }
  // integralDisplay: const at = integralPositions(toks)[which]?.at ?? toks.findIndex(INTEGRALS) → integralView(toks, at, …)
  ```

- **やらないこと**: 全部の積分を同時に描く（D1）。積分記号を入力欄の中で強調する（MathLive の中の色付けは別の話）。内側が中身の一部の積分（`\int_0^1 x(\int_0^x y\,dy)dx` の内側）の図（選べるが、描けない理由を出す。端に座標のある形は IV1）
- **完了の条件**（`latex.test.ts`）
  - `\int_0^1t\,dt+\int_0^2t\,dt`: `integralTargets` が 2 つ。`which = 1` の図の条件が `0\le t\le 2`、`partial` の値が 2、`riemannDisplay(…, 'left', 4, 1)` の `exact` が `\int_{0}^{2}t\,dt` で、`sum` の値が 1.5（値は画面で確かめる。計算エンジンでは式全体 2.5・1 つ目 0.5・2 つ目 2）
  - `2\int_0^1t\,dt\cdot\int_0^2t^2\,dt`: 2 つ。2 つ目の `partial` の値が $8/3$
  - `\int_0^1\int_0^x xy\,dy\,dx+\int_0^1x\,dx`: 2 つ（3 つではない）。1 つ目は 2 重積分の立体、2 つ目は 1 変数の図
  - `which` を省いた今の呼び出しの結果が、全部変わらない（今の `latex.test.ts` が通る）
  - 手で確認: 2 つ目を選ぶと図が $0 \le t \le 2$ になり、値の行が「∫₂: … = 2（式全体 = 2.5）」。保存して開き直すと 2 つ目のまま
- **壊してはいけないもの**: 積分が 1 つの行の見た目と文、進み具合・近似・値の色の切り替え、積分の分類の行（`integralKinds`）、範囲の欄（`regionsUsed`）
- **README**: 「∫ 積分を描く」の「式に積分がいくつもあるときは、最初の 1 つだけを描く」を、選べることと値の出方に書き換える

### IV1: 累積関数の図（#167）

- **担当**: B（理由: 図は、端の座標に数を入れて今の道で描く。値と微分は計算エンジンでもう求まる。直す誤りが 2 つあり、どちらも正解が値で決まる）
- **平たい説明**: $F(x) = \int_a^x f(t)\,dt$ は「$a$ から $x$ までの、曲線 $y = f(t)$ と軸の間の符号付きの面積」。$x$ を右へ動かすと面積が増え（$f > 0$ の所）、
  増える速さがちょうど高さ $f(x)$ なので、$F$ のグラフの接線の傾きは $f(x)$（微積分の基本定理）。$x$ を $a$ より左へ動かすと、向きが逆なので面積の符号が逆になる
- **触るファイル**: `latex.ts`・`latex.test.ts`、`types.ts`、`App.svelte`、`ExpressionItem.svelte`、計算エンジンの変数の端の積分（`core/src/expand.rs`・`quad.rs` のうち、曲線の点ごとに積分する所）、`core/tests/integral_views.rs`（新規）、README
- **やること**
  0. **最初に確かめる**（計画を書くときに確かめきれなかった所。1.2）: `F\left(x\right)=\int_0^x\sin t\,dt`（関数の定義の行）が、今の画面でどう描かれ、
     「∫ 積分を描く」がどの誤りを出すか。定義の行の右辺が `integralDisplay` に届くか（届かなければ、定義の行から右辺を取り出して渡す所を足す）。
     結果は 0 章のメモに書く
  1. 見分け: 対象の積分（IV0）の上下の端に、積分の変数でない表示中の横の座標（ふつうは $x$）が 1 つだけあり、ほかの座標が無い → 累積関数の形。
     今の誤り「積分の変数でない x があるので描けません」の代わりに、`accum` を付けた図を返す。中身にも $x$ がある形（$\int_0^x f(x, t)\,dt$）も同じに描く（下の 5 の文だけ変える）
  2. 図: `integralDisplay(…, which, at = x₀)` が、端と中身の $x$ に数 $x_0$ を入れて、今の 1 変数の図を作る（2D 表示は曲線と軸の間、3D 表示は軸の上の幕）。
     **上端 < 下端のときは、範囲を小さいほうから大きいほうまでにする**（1.2 の誤り。`riemannDisplay` の #179 と同じ扱いを `integralView` にも入れる。定数の端の `\int_1^0` も直る）
  3. 符号の色分け（D4）: 図を 2 つの集合に分ける。正の寄与 $\{0 \le y \le f\}$ は図の行（色は `SIGNED_STOPS` の杏）、負の寄与 $\{f \le y \le 0\}$ は添えの行（役 `negative`。青）。
     上端 < 下端なら色を入れ替える（寄与の符号 = $f$ の符号 × 向き）。1 変数の定積分の図ぜんぶに入れる。値の行に「正の部分 … ・負の部分 … ・合計 …」
     （$\int \max(0, f)$・$\int \min(0, f)$ を `evalValue` で）
  4. 添えの行: 被積分関数の曲線 $y = f(x)$ 全体（役 `integrand`。細い線）、累積関数の曲線（役 `accum`。行が `y = …`・`F(x) = …` でもう描いているなら足さない。`y=` の無い形では足す）、
     点 $(x_0, F(x_0))$（役 `point`）、接線（役 `tangent`。点を通る傾き $F'(x_0)$ の線分。長さは今の矢印と同じ `arrowScale`）、縦の線 $(x_0, 0)$〜$(x_0, f(x_0))$（役 `guide`）。
     $F(x_0)$ と $F'(x_0)$ は `evaluate`（`NumberEval`）で数にして式に入れる（$F'$ は `\left.\frac{d}{dx}(\text{行の右辺})\right|_{x = x_0}`。連鎖律も計算エンジンが求める: 1.2）
  5. 値の行: 「$F(x_0) = \int_0^{x_0}\sin t\,dt = 1.4161$　$F'(x_0) = f(x_0) = 0.9093$（接線の傾き = 曲線の高さ）」。「$= f(x_0)$」と書くのは、上端がちょうど座標で、中身に座標が無いときだけ。
     それ以外は「$F'(x_0) = …$」だけ。上端 < 下端なら「上端が下端より左なので、面積の符号が逆」を添える
  6. スライダー: 進み具合の代わりに「$x_0$」（範囲は横の表示範囲。既定は範囲の 3/4 の所。▶ は左の端から右の端まで 6 秒）。動かし方・値の計算の間のあけ方は進み具合と同じ（`setIntegralProgress` の道）。
     `PlotItem.accumAt`（保存しない）。近似（リーマン和）も同じ $x_0$ で出す（`riemannDisplay(…, which, at)`）
  7. 定義されない $x_0$: $F(x_0)$ が値なし（発散・定義域の外）なら、面積・点・接線を出さず、値の行に「この $x_0$ では積分が定義されません（$a$ から $x_0$ の間に、積分できない所があります）」
  8. 計算エンジンの直し: 曲線 `y= @int(t,1,x)(1/t)` の $x = -1$ の点（1.2）。変数の端の積分を点ごとに求める道でも、定数の積分と同じ特異点の調べ（区間の中の極で発散）を通す
- **実装の土台**

  ```ts
  // integralView の中: 端に座標があるとき
  const coord = accumVariable(lim, body, names)            // 'x' など。無ければ今の道
  if (coord && at === undefined) throw new LatexError(…)   // 画面は必ず at を渡す（古い呼び出しは今の誤りのまま）
  const put = (ts: Token[]) => ts.flatMap((t) => (t === coord ? tokenize(numTex(at)) : [t]))   // bareLetters と同じく、添字の中は変えない
  // 端と中身に put → 今の names.length === 1 の道。上下が逆なら lo・hi を入れ替えて reversed = true
  ```

- **やらないこと**: グラフの上で点をつかんで動かす（文書 6 の N4 の後に足す。7 章）。$F$ の厳密な形（$1 - \cos x$。文書 8 の IG）。端に座標が 2 つ以上ある形・多重積分の端の座標。下端と上端の両方が座標の形（$\int_x^{2x}$）は描くが、文は「$F'(x_0) = …$」だけ
- **完了の条件**
  - `core/tests/integral_views.rs`: $\int_0^{\pi}\sin t\,dt = 2$、$\int_0^{-2}\sin t\,dt = 1 - \cos 2 = 1.4161468365$（どちらも $10^{-9}$）。
    $F'(1) = \sin 1 = 0.8414709848$、上端 $x^2$ で $2\sin 1 = 1.6829419696$（$10^{-8}$）。
    `@int(t,1,x)(1/t)` は $x = -1, -0.5, 0$ で値なし。**曲線 `y= @int(t,1,x)(1/t)` に、$x \le 0$ の有限な頂点が無い**（今は 1 個）。
    曲線 `y= @int(t,0,x)(1/(t-2)^2)` に $x \ge 2$ の有限な頂点が無い。`@int(t,0,x)(tan t)` は $x = 1.5$ で $2.6487836540$、$x = 2$ で値なし
  - `latex.test.ts`: `y=\int_0^x\sin t\,dt` の `at = 3.14159265359` の図の条件に `0\le t\le 3.14159265359`、`at = -2` の図の条件が $-2 \le t \le 0$ で `accum.reversed`。
    `\int_1^0x\,dx` の図の条件が $0 \le x \le 1$（今は $1 \le x \le 0$）。`\int_0^{2\pi}\sin x\,dx` の正の部分・負の部分の集合が別々に出て、値が $2$ と $-2$
  - 手で確認（2D 表示）: `y=\int_0^x\sin t\,dt` の $x_0$ を動かすと、面積・点・接線が一緒に動き、$x_0 = \pi/2$ で接線の傾きが 1、$x_0 = \pi$ で 0。$x_0 < 0$ で色が入れ替わる。
    `y=\int_1^x\frac{1}{t}\,dt` は $x_0 \le 0$ で「定義されません」。`F\left(x\right)=\int_0^x\sin t\,dt` の行でも同じ図が出る
  - $x_0$ を動かしている間の 1 回の作り直しが、進み具合と同じ間隔（0.08 秒）で追いつく
- **壊してはいけないもの**: 端がパラメータの積分（`\int_0^a` とスライダー）の図と進み具合、多重積分の「積分の変数でない x」の誤り（累積関数の形でないもの）、主値（`\PV`）の図、近似の図の #179 の扱い
- **README**: 「まだ描けないもの: … 積分の変数でない座標が残る積分」を直し、累積関数の図の節（平たい説明・書き方・$x_0$ のスライダー・符号の色・定義されない所）を足す

### IV2: 段階の色（帯）

- **担当**: B（理由: シェーダーに `floor` と線を足し、画面に切り替えを足す。計算エンジンは触らない）
- **平たい説明**: なめらかな色だと「この辺りは 2 くらい」としか読めない。色を 1 刻み・0.25 刻みなどの段に分け、段の境に細い線を引くと、
  地図の等高線のように「ここから先は 2 以上」と読める。計算した形はそのままで、色の付け方だけを変える
- **触るファイル**: `web/src/lib/bands.ts`・`bands.test.ts`（新規）、`surfaceMaterial.ts`、`Viewer.ts`（`setStyle`・`colorCurve`）、`types.ts`、`ExpressionItem.svelte`、`App.svelte`（積分の図の行へ渡す）、`persist.ts`、README
- **やること**
  1. `bands.ts`: `bandStep(lo, hi, n)` は、$(hi - lo)/n$ にいちばん近い（比の対数で）きりの良い値（$1, 2, 2.5, 5 \times 10^k$）。`bandValue`・`bandEdges`（2.6）
  2. シェーダー: `GridUniforms` に `uBandStep`（0 ならなめらか）。`FRAGMENT_HEADER` に関数 `gBand(v, out line)`（段の真ん中の値と、境の線の濃さ）。
     `FRAGMENT_APPLY` の `uValue` の枝と `uHeat` の枝で、対応表に入れる前の値を `gBand` に通し、色に `1 − 0.2·line` を掛ける。
     `uValue` で発散型（`uColormap > 4.5`）のとき、帯が入っていれば今の $q/4$ ごとの等値線は引かない（境の線と重なる）。値 0 の線は残す
  3. 対数の目盛り（`uValueLog`）のときは、0〜1 に直した後の $t$ を $N$ 等分する（`uBandStep` に $-N$ を入れて区別する、など）
  4. 曲線の値の色（`Viewer.ts` の `colorCurve`）: `valueT` に入れる前に `bandValue`
  5. 段の幅は、色の範囲が決まる所で `bandStep(範囲, style.bands)` を計算して uniform に入れる（`applyValueRange`・`uHeatRange` を入れる所・`setStyle`）
  6. 画面: 色の付く見せ方（2D の `z = f` の塗り分け・表示していない座標の値の色・曲率の色・IV3 の高さの色）の ⚙ に「色の段: なめらか / 帯」と、およその段の数（4〜16。既定 8）。
     積分の図（値の色）は、式の下の「図: 図形 / 値の色」の並びに「色: なめらか / 帯」
  7. 式の下の色の帯（`color-scale`）: 帯のときは `bandEdges` の境で段にし（CSS の `linear-gradient` を段ごとの色で）、境の値を目盛りに出す（多ければ 1 つおき）
- **実装の土台**

  ```glsl
  uniform float uBandStep;
  // 値 v を、段の真ん中の値にする。line は境の線の濃さ（0〜1）
  float gBand(float v, out float line) {
    line = 0.0;
    if (uBandStep <= 0.0) return v;
    float c = v / uBandStep;
    float w = max(fwidth(c), 1e-6);
    float d = abs(fract(c - 0.5) - 0.5) / w;              // いちばん近い境までの距離（画素）
    line = (1.0 - smoothstep(0.35, 1.25, d)) * (1.0 - smoothstep(0.15, 0.5, w));
    return (floor(c) + 0.5) * uBandStep;
  }
  ```

- **やらないこと**: 霧（伝達関数）・画像の層（吸引域・FTLE・LIC）・複素数の色分けの帯（`rasterMaterial.ts` に同じ関数を足せば後で入る。7 章）。虹色の対応表。段ごとに色を選ぶ機能
- **完了の条件**
  - `bands.test.ts`: `bandStep(-5, 5, 8) = 1`、`bandStep(0, 1.25, 8) = 0.2`、`bandStep(-1.25, 1.25, 8) = 0.25`、`bandStep(0, 300, 8) = 50`。
    `bandValue(0.3, 0.25) = 0.375`、`bandValue(-0.3, 0.25) = -0.375`、`bandValue(0, 0.25) = 0.125`。`bandEdges(-1.25, 1.25, 0.25)` が 0 を含む 11 個
  - 手で確認: 2D の `z = x^2 - y^2` を帯にすると、色が段になり、段の境が $z$ の等高線（格子線の $z$ の線）と重なる（表示範囲 $\pm 5$・既定の段で境は整数）。
    面積分の値の色を帯にすると、式の下の色の帯も同じ段になる。切り替え・段の数を変えても、計算の時間の表示が変わらない（`plot` の依頼が 0 回）
  - 拡大・縮小しても境の線の太さが画面の上で変わらない。段が 1 画素より細かい所は、線で真っ黒にならない（`gridLine` と同じ薄め方）
- **壊してはいけないもの**: 帯を選ばない式の見た目（`uBandStep = 0` で今と同じ色。`tools/visual` の掃引の絵が変わらない）、発散型の等値線、対数の目盛り、ベクトル場の矢印の色
- **README**: 色の付く見せ方の説明に「色の段」を足す（虹色を使わない理由を 1 行）

### IV3: 高さの色と、持ち上げる

- **担当**: B（理由: 色は今の `uHeat` を広げ、持ち上げは 3D オブジェクトの拡大。計算エンジンは高さの切り詰めの幅だけ）
- **平たい説明**: 2 変数の関数 $f(x, y)$ は、平面の点ごとの値として色で見る方法（塗り分け）と、高さ $z = f(x, y)$ の曲面として見る方法がある。
  スライダーで高さを 0 倍から 1 倍へ動かすと、色の付いた平面がそのまま盛り上がって曲面になり、2 つが同じものだと分かる
- **触るファイル**: `surfaceMaterial.ts`、`Viewer.ts`、`types.ts`、`App.svelte`、`ExpressionItem.svelte`、`persist.ts`、`plot.worker.ts`、`core/src/lib.rs`（`integral_view_style`）・`core/src/mesh.rs`（高さの切り詰め）、`core/tests/integral_views.rs`、README
- **やること**
  1. 高さの色: `PlotStyle.heightColor`。`uHeat` の枝を「`uHeightMap` が 0 なら今の塗り方、1 以上なら `colormap(t, uHeightMap − 1, base)`」にする（$t$ は `vGridPos.z` を色の範囲で 0〜1 に）。
     3D の曲面にも効かせる（今は 2D の塗り分けだけ `mesh.heat`）。IV2 の帯を通す。発散型のときは、IV2 と同じく値 0 の線を引く
  2. 色の範囲（D7）: `Viewer.ts` が、メッシュの高さ（`gridCoords` の 3 つ目。無ければ位置の $z$）のうち縦の表示範囲に入るものの最小〜最大を求めて `uHeatRange` に入れる（発散型は $\pm$ 最大）。
     `heightRangeOf` があれば、その id の行の範囲を使い、その行が描き直されたら追従する。`heightColor` の無い 2D の塗り分けは今のまま
  3. 持ち上げ: `Viewer.setLift(id, λ, z0)`（2.3）。`z = f(x, y)` の行（3D 表示）の ⚙ に「持ち上げ」のスライダー（0〜1。既定 1）と ▶（0 → 1 を 4 秒。`PARAM_PLAY_SECONDS`）。
     積分の図にも「持ち上げ」のスライダー（`integralLift`）: 図の行（幕・立体）と添えの行のうち、高さのあるもの（IV6 の曲面）に同じ $\lambda$ を渡す。経路・区間（高さ 0）は動かない
  4. 高さの切り詰め: `integral_view_style(tall, …)` を足し、持ち上げを使う行（`lift` が 1 未満になりうる行 = ⚙ で一度でも動かした行・積分の図の曲面）は `tall = 16` で頼む。
     計算エンジンは、陽関数の曲面の高さを切り詰めている所（1.2。`z = x^2+y^2-3` の最大が 15.0）の幅を、箱の高さの `tall` 倍にする
  5. 光線で描く行（`gpu3d`）は、持ち上げが 1 未満の間メッシュで描く（`render` を一時的に `mesh` として扱う）
  6. 押して値を見る（`notePickData`）は、持ち上げの間も元の高さの値を出す（位置だけ拡大の後。ずれるなら、持ち上げが 1 未満の間は押しても点を出さない）
- **実装の土台**

  ```ts
  /** 持ち上げの基準の高さ（D8） */
  export function liftBase(zmin: number, zmax: number): number { return Math.min(zmax, Math.max(zmin, 0)) }
  setLift(id: number, lambda: number, z0: number) {
    const p = this.plots.get(id); if (!p) return
    const l = Math.max(1e-3, Math.min(1, lambda))
    p.group.scale.z = l; p.group.position.z = (1 - l) * z0   // 子の線（境目・上の縁）も一緒に動く
    this.dirty = true
  }
  ```

- **やらないこと**: 陰関数・媒介変数の曲面の持ち上げ（縦に縮むだけで意味が無い。高さの色は使える）。2D ⇔ 3D の切り替えの演出（D17）。$x$・$y$ の向きの持ち上げ（`y = f(x, z)`）
- **完了の条件**
  - `core/tests/integral_views.rs`: `integral_view_style(16.0, false)` の後の `z = x^2+y^2-3`（表示範囲 $\pm 5$）で、頂点の高さの最大が $47 \pm 0.01$（今は 15.0）、三角形が 3,000 個以上（今は 966 個）。
    設定を呼ばなければ今と同じ（最大 15.0）。次の `plot` には効かない
  - `liftBase(-5, 5) = 0`・`liftBase(2, 8) = 2`・`liftBase(-8, -2) = -2`（`coords.test.ts` か新しいテスト）
  - 手で確認（3D 表示）: `z = x^2/5 + y/2` を viridis・帯にして持ち上げを 0 → 1。0 では色の付いた平面（色は 2D の塗り分けを同じ対応表にしたものと同じ）、動かす間に色と等高線が面の上で動かない。
    動かしている間、計算の時間の表示が変わらず、`plot` の依頼が 0 回。1 コマの時間が動かす前と変わらない（60 fps の端末で 60 fps）
  - `z = x^2+y^2-3` の持ち上げ 0.2 で、面が途中で平らに切れて見えない（高さ 25 までの所が箱の中に見える）
  - 保存して開き直すと、高さの色・色の段・持ち上げの値が戻る
- **壊してはいけないもの**: 2D の塗り分けの今の見た目（`heightColor` が無ければ同じ）、回した陰関数の `setPlotTransform`（`group` の子の行列。持ち上げは `group` に入れるので混ざらない）、切り口・ふた、回転の残像、粗い版への切り替え
- **README**: `z = f(x, y)` の説明に「高さの色」「持ち上げ」を足す

### IV4: 幕を節の列から作る・長さを変えずに広げる計算

- **担当**: A（理由: 続きのつなぎ方・角度の巻き戻し・符号の変わり目・平面の中の向きを間違えると、「だいたい合っているが少しずれた」幕になり、見た目では気づきにくい。面積と長さが変わらないことを数で確かめながら作る）
- **目的**: 2.4 の計算を、画面にも計算エンジンにも依らない関数（`curtain.ts`）として作り、今の幕（像集合の曲面）をこれで置き換える（$\mu = 0$ の見た目は今と同じ）
- **平たい説明**: 幕は、曲線の上に点を細かく並べ、各点に高さ $f$ の柱を立てて、となりの柱の間を板でつないだもの。板の幅（点の間の長さ）と高さだけを覚えておけば、
  板の並びを曲げたまま置いても、まっすぐに並べ直しても、板の面積の合計（= 積分の値）は変わらない。このステップは、その「板の並び」を作って並べ直す計算だけを作る
- **触るファイル**: `web/src/lib/curtain.ts`・`curtain.test.ts`（新規）、`latex.ts`（幕の式を値の色の曲線の式にして `curtain` を付ける）・`latex.test.ts`、`types.ts`、`App.svelte`（`fillIntegral`）、`Viewer.ts`（`setPlot` で幕に組み立てる）
- **やること**
  0. **最初に確かめる**（計画を書くときに確かめていない所）: 等式で書いた曲線の線積分（`implicitView` の道。例 `\int_{\{(x,y)\mid x^2+y^2=1,\ y\ge0\}}x^2+y\,ds`）の
     「値の色」が、媒介変数の曲線と同じく「NaN で区切られた節の列と節ごとの値」で返るか。返るなら 7 で同じ道に乗せ、返らないなら今の幕のまま残す。結果は 0 章のメモに書く
  1. `buildCurtain(points, values, e)`: NaN で区切られた続きを、端が同じ点（距離が全体の長さの $10^{-6}$ 倍以下）ならつなぐ。同じ点が続く節は 1 つにする。
     高さの符号が変わる区間に $h = 0$ の節を足す。走りごとに $s$ を求め、全体の `length`・`area` を出す
  2. `curtainMesh(c, mu, target, flat, upTo)`: 2.4 の式で底の点を求め、節ごとに底と上の 2 頂点、区間ごとに 2 つの三角形。`gridCoords` は $(s,\ 0 \text{ か } 1,\ 高さ)$
     （横の格子線が弧長の目盛り、縦の格子線が高さの等高線、IV3 の高さの色がそのまま効く）。`top`・`bottom` は縁の線（NaN で走りを区切る）
  3. $\mathbf d_1, \mathbf d_2$: $\mathbf e$ が縦の軸なら $\mathbf d_1 = \hat{\mathbf x}$・$\mathbf d_2 = \hat{\mathbf y}$。そうでなければ $\mathbf d_1$ は $\hat{\mathbf x}$ を平面に射影して長さ 1 にしたもの（つぶれるなら $\hat{\mathbf y}$ から）、$\mathbf d_2 = \mathbf e \times \mathbf d_1$
  4. `target` が null（座標の平面でない平面・D10）なら $\mathbf p^* = B_0$・$\theta^* = \theta_0$。`mu = 0` は入力の位置をそのまま使う（式を通さない。丸めで動かさない）
  5. `flat`（2D 表示）: 上の頂点を $P_k^{\mu} + \mu h_k\mathbf n_k^{\mu}$（$\mathbf n_k^{\mu}$ は、となりの 2 区間の向きの平均を左へ 90° 回したもの）
  6. `upTo`（0〜1）: 弧長の割合 `upTo` までで切る（切り口に、1 次式で求めた節を足す）。IV6 の「経路を引く」で使う
  7. `latex.ts`: 幕を描く形（平面の曲線・平面の上の空間の曲線。スカラーも $\mathbf F \cdot d\mathbf r$ も）で、`latex` を今の「値の色」の式（`colored(height, …)` と同じ）にし、
     `curtain: { e, length, inPlane }`・`valueColor: true` を付ける。「図: 図形 / 値の色」の切り替えは、`curtain` を使うかどうかの違いになる
  8. `Viewer.ts`: `style.curtain` のある曲線のメッシュを、`setPlot` の中で `curtainMesh(…, 0, …)` の曲面のメッシュにして `applyPlot`。節（`Curtain`）を id ごとに覚える。
     面の濃さ・色は今の幕と同じ（濃さ 0.55。IV3 が済んでいれば高さの色）。上の縁と底の縁を境目の線（`outline`）として描く
  9. 動かしている間の粗い版（節 462 個）は面積の差が $10^{-4}$ ほど（1.2）。そのまま使う
- **実装の土台**

  ```ts
  function unrollRun(run: CurtainRun, d1: V3, d2: V3, mu: number, start: V3, thetaStar: number): Float64Array {
    // θ_k を巻き戻して求める（1 回だけ。run に覚えておく）→ θ = (1 − μ) θ_k + μ θ* → P_{k+1} = P_k + ℓ_k (cos θ d1 + sin θ d2)
  }
  // 走り j の始点: (1 − μ) B₀⁽ʲ⁾ + μ (p* + S_j d*)。target が null なら走りごとに自分の始点と向き
  ```

- **やらないこと**: 画面のスライダー（IV5）。平面の上に無い空間の曲線（らせん）の幕（立てる向きが決まらない。今のまま値の色）。計算エンジンの変更（節が足りない形が見つかったら、0 章に書いて、値の変化でも細かくする直しを別の PR にする）
- **完了の条件**（`curtain.test.ts`。節はテストの中で式から作る。計算エンジンは呼ばない）
  - つなぐ: 半円を 154 本の続き（端を重ねる）に分けて渡すと、走りが 1 本。途中に離れた所を 1 つ入れると 2 本
  - 半円（節 1,538 個・$h = \cos^2 u + \sin u$）: `length` が $\pi$ と $10^{-5}$ 以内、`area` が $\pi/2 + 2 = 3.5707963$ と $10^{-5}$ 以内
  - $\mu = 0, 0.25, 0.5, 0.75, 1$ のどれでも（3D）: 全部の区間の長さが $\ell_k$ と $10^{-12} L$ 以内、三角形の面積の和（符号付き）が `area` と $10^{-9}$ 以内
  - $\mu = 0$ の底の頂点が入力の節と一致（差 0）。$\mu = 1$ で、底の頂点が全部 $\mathbf p^* + s_k\mathbf d^*$ と $10^{-9}$ 以内、上の頂点がそこから $h_k\mathbf e$
  - 円（1 周）の $\mu = 0.5$: となり合う 3 節の外接円の半径が、元の 2 倍 $\pm 10^{-3}$。折れ線 $(u, \lvert u\rvert)$ の角（90°）が、$\mu$ で $90°(1-\mu)$
  - 符号: 直線の上の $h = \sin 20u$（$0 \le u \le 3$）で、正と負が混ざる四角形が 0 個、`area` が $(1 - \cos 60)/20 = 0.0976206$ と $10^{-4}$ 以内
  - 2 本の走り: $\mu = 1$ で、2 本目の底が 1 本目の長さの所から始まる。`upTo = 0.5` の底の長さが $L/2 \pm 10^{-9}$
  - 時間: 節 2,000 個の `curtainMesh` が 0.2 ms 以内（node）
  - `latex.test.ts`: 半円の線積分の図の `latex` が値の色の曲線の式で、`curtain.e` が $(0, 0, 1)$、`curtain.length` の値が $\pi$。平面 $z = 1$ の上の曲線は $\mathbf e = (0, 0, 1)$、$y = x$ の平面の上の曲線は `inPlane` が偽
  - 手で確認: 半円・円（$\mathbf F \cdot d\mathbf r$）・$y = x$ の平面の上の曲線の幕が、置き換えの前と同じ場所・同じ形に見える。幕の三角形が節の数の 2 倍ほど（今は 112,266 個）で、
    進み具合の再生が前より軽い
- **壊してはいけないもの**: 「値の色」の曲線の見た目、進み具合・今の点・接線・$\mathbf F$ の矢印、等式で書いた曲線の幕（`implicitView`。やること 0 で確かめた結果に従う）、2D 表示の線積分の図
- **README**: 「∫ 積分を描く」の線積分の幕の説明に、幕の作り（節の列から作る・格子線が弧長と高さ）を 2 行

### IV5: 幕を広げる（画面）

- **担当**: B（理由: 計算は IV4。画面に値を通し、切り取り面と軸の置き場所を決める）
- **平たい説明**: 線積分 $\int_C f\,ds$ は、曲線 $C$ の上に立てた幕（高さ $f$）の面積。幕を、長さを変えずにまっすぐに伸ばすと、横軸が曲線に沿った長さ $s$、高さが $f$ のふつうのグラフになり、
  線積分はその下の面積 $\int_0^L f(\mathbf r(s))\,ds$（$L$ は曲線の長さ）。伸ばしている間、幕の面積は変わらない
- **触るファイル**: `Viewer.ts`（`setCurtain`）、`App.svelte`、`ExpressionItem.svelte`、`types.ts`、README
- **やること**
  1. `Viewer.setCurtain(id, mu, upTo)`: 覚えてある節から `curtainMesh` を作り直し、形だけ差し替える（`applyPlot` の「同じ種類なら材質はそのまま」の道。法線は `vertexNormals`）
  2. 広げた先（D10）: `curtain.inPlane` なら `target = { origin, dir }`（横の軸の上。原点が横の表示範囲に入っていれば原点から、入っていなければ左の端から。$y$ は 0 を表示範囲に収めた値。高さの基準は曲線の平面）。
     そうでなければ null。表示範囲が変わったら作り直す
  3. 切り取り面（D11）: $\mu > 0$ の間、その図の材質の `clippingPlanes` を外す（面と縁の線）。**外す・戻すでシェーダーが 1 回作り直される**ので、スライダーをつかんだとき・▶ を押したときに先に済ませる（6 章）
  4. 画面: 幕の図のとき、式の下に「広げる」のスライダー（0〜1）と ▶（0 → 1 を 4 秒。1 のとき押すと 0 から）。`PlotItem.integralUnroll`（保存しない）。
     値の行に「曲線の長さ $L$ = 3.1416」（`curtain.length` を `evalValue` で）。$\mu = 1$ のとき「広げた図: 横は曲線に沿った長さ $s$（0〜$L$）、面積 = 積分の値」
  5. 進み具合との関係: 進み具合を動かすと幕が作り直され（今の道）、今の $\mu$ で組み立てる。今の点・接線の矢印は元の経路の上に残す（経路の行も動かさない。元の場所と広げた図の両方が見える）
  6. 2D 表示（D12）: `curtainMesh(…, flat = true)`。$\mu = 0$ は曲線（幕を選んでいても線に見えるので、2D では値の色で塗った曲線として描く）、$\mu = 1$ はグラフの下の面積
  7. 図を「値の色」にしているとき・平面の上に無い曲線は、スライダーを出さない
- **実装の土台**

  ```ts
  // Viewer.ts（IV4 で id ごとに覚えた Curtain を使う）
  private curtains = new Map<number, { c: Curtain; mu: number; upTo: number; target: UnrollTarget | null; flat: boolean }>()
  setCurtain(id: number, mu: number, upTo = 1) {
    const k = this.curtains.get(id); const style = this.styles.get(id); if (!k || !style) return
    if (k.mu === mu && k.upTo === upTo) return
    k.mu = mu; k.upTo = upTo
    const m = curtainMesh(k.c, mu, k.target, k.flat, upTo)          // 節 2,000 個で 0.2 ms 以下（IV4）
    this.applyPlot(id, toMeshData(m), style)                         // 同じ種類なので材質はそのまま。法線は vertexNormals
    this.setClipping(id, mu > 0 ? 'none' : 'box')                    // D11。材質は前もって compileAsync しておく（6 章）
  }
  /** 広げた先（D10）。横の表示範囲 [xmin, xmax]・奥行きの範囲 [ymin, ymax] から */
  export function unrollTarget(inPlane: boolean, xmin: number, xmax: number, ymin: number, ymax: number, z0: number): UnrollTarget | null {
    if (!inPlane) return null
    const x = xmin <= 0 && 0 <= xmax ? 0 : xmin
    const y = Math.min(ymax, Math.max(ymin, 0))
    return { origin: [x, y, z0], dir: [1, 0, 0] }
  }
  // App.svelte: integralUnroll が変わったら viewer.setCurtain(id, μ)。schedule は呼ばない。表示範囲が変わったら unrollTarget を作り直して setCurtain
  ```

- **やらないこと**: カメラを自動で動かす（roadmap の「やらない」）。広げた軸に専用の目盛りを描く（横の軸の目盛りがそのまま $s$。平面の上の曲線は目盛り無し）。平面の上に無い曲線を広げる（7 章）
- **完了の条件**
  - 値: 半円で $L = \pi$、楕円 $(2\cos t, \sin t)$ で $L = 9.688448$（$10^{-6}$）
  - 手で確認（3D 表示・表示範囲 $\pm 5$）: `\int_{\{(\cos t,\sin t)\mid 0\le t\le\pi\}}x^2+y\,ds` を広げると、$\mu = 1$ で幕が $x$ 軸の上の $0 \le x \le \pi$ に立ち、
    高さが $x = \pi/2$（曲線の点 $(0, 1)$）で 1。別の行に `\int_0^{\pi}\cos^2 s+\sin s\,ds` の図（3D）を出すと、ぴったり重なる（$s$ で書いた半円は $(\cos s, \sin s)$）
  - 円の $\mathbf F \cdot d\mathbf r$（$\mathbf F = (-y, x)$）: 広げると高さ 1 の長方形（$0 \le x \le 2\pi$）。$\pm 5$ の箱からはみ出しても切れない
  - 動かしている間: 計算の時間の表示が変わらず、`plot` の依頼が 0 回。1 コマの時間が動かす前と変わらない。スライダーをつかんだ瞬間の止まりが 0.1 秒以内
  - 2D 表示: $\mu = 1$ の図が、同じ式の 3D の図を正面から見たものと同じ形（面積が積分の値）
  - 進み具合 50% で広げると、長さ $L/2$ の図になる
- **壊してはいけないもの**: 幕の $\mu = 0$ の見た目（IV4）、切り口（切り口の面は外さない。外すのは表示範囲の箱だけ）、ほかの式の切り取り、透明な面の重ね（`SurfaceTransparency`）
- **README**: 「幕を広げる」の節（平たい説明・長さを変えない広げ方・$L$・表示範囲からはみ出すこと・2D 表示）

### IV6: 被積分関数の曲面・濃さ・通して再生

- **担当**: B（理由: 添えの行を 1 つ足し、今あるスライダーを時間の関数で動かす。時間 → 状態は表でテストできる）
- **平たい説明**: 線積分 $\int_C f\,ds$ の説明は、「平面の各点に値 $f$ がある（色）→ 曲線 $C$ を引く → 値を高さにする（曲面）→ 曲線の真上の部分だけを幕として残す →
  幕をまっすぐに伸ばすと、ふつうの定積分の面積になる」という順の話。IV2〜IV5 の部品を 1 つの ▶ でこの順に動かし、説明の動画のように見せる
- **触るファイル**: `latex.ts`・`latex.test.ts`、`web/src/lib/integralStory.ts`・`integralStory.test.ts`（新規）、`App.svelte`、`ExpressionItem.svelte`、`Viewer.ts`、`types.ts`、README
- **やること**
  1. 被積分関数の曲面: 被積分関数が平面の点の関数になる形（平面の曲線のスカラーの線積分・2 重積分。被積分関数に媒介変数そのものが無いもの）で、`IntegralView.surface` に `z = f(x, y)` の式を入れる。
     画面は添えの行（役 `integrand`）として描く: 高さの色（幕・立体と同じ範囲: `heightRangeOf`）・帯・`tall = 16`・持ち上げは図と同じ $\lambda$。式の下に「曲面の濃さ」のスライダー（0〜1。0 で出さない。既定 0 = 今と同じ。D18）
  2. 濃さ 0 では行を非表示にする（描かない）。濃さを動かしても作り直さない（`setOpacity`）
  3. `integralStory.ts`: 時間 → 状態の関数（下の表）。段は図の種類で決まる（曲面の無い $\mathbf F \cdot d\mathbf r$ は ①④ を飛ばす、2 重積分は ⑤ を飛ばす）
  4. 「通して再生」の ▶（幕・2 重積分の図のとき）。再生中は、持ち上げ・濃さ・広げる・経路の割合（`setCurtain` の `upTo`）を毎コマ `Viewer` に渡すだけ。スライダーのつまみも動く。
     進み具合は 1 にしてから始める。終わったら ⑤ の状態で止まる（D13）。途中でスライダーに触ったら止める。速さのチップ（½・1・2 倍）
  5. 始める前に、要る行（曲面・幕）が描けているのを待つ（描けていなければ、描けてから始める）。切り取り面を外す用意（IV5 の 3）もここで済ませる

  | 段 | 時間（速さ 1） | 動かすもの |
  |---|---|---|
  | ① 平面を塗る | 0〜1.5 秒 | 曲面の濃さ 0 → 1（持ち上げ 0・帯）。幕は出さない（`upTo = 0`） |
  | ② 経路を引く | 1.5〜3 秒 | `upTo` 0 → 1（持ち上げ 0 なので、平面の上に経路が伸びる） |
  | ③ 持ち上げる | 3〜4.5 秒 | 持ち上げ 0 → 1（曲面・幕・上の縁が一緒に上がる） |
  | ④ 曲面を薄くする | 4.5〜6 秒 | 曲面の濃さ 1 → 0.08（幕だけ残る） |
  | ⑤ 広げる | 6〜7.5 秒 | 広げる 0 → 1 |
  | ⑥ 止まる | 7.5〜9 秒 | 何も動かさない（値の行に $L$ と積分の値）。9 秒で再生を終える |

  どの段も、段の中の割合を $3u^2 - 2u^3$（始めと終わりをゆっくり）に通す。

- **実装の土台**

  ```ts
  export interface StoryState { stage: 1 | 2 | 3 | 4 | 5 | 6; lift: number; unroll: number; surface: number; upTo: number; done: boolean }
  export type StoryKind = 'scalarLine' | 'vectorLine' | 'double'
  export function storyState(kind: StoryKind, seconds: number, speed = 1): StoryState
  export function storyLength(kind: StoryKind, speed = 1): number   // scalarLine 9 秒、vectorLine 6 秒（②③⑤⑥）、double 7.5 秒（①②③④⑥。② は領域の境目を出す）
  ```

- **やらないこと**: 繰り返しの再生・逆向きの再生（D13）。カメラの動き。動画・GIF の書き出し。被積分関数が媒介変数そのものを使う形・空間の曲線の上の積分の曲面
- **完了の条件**
  - `integralStory.test.ts`: `scalarLine` で 0 秒は `{ stage 1, lift 0, unroll 0, surface 0, upTo 0 }`、2.25 秒は `upTo = 0.5`、3.75 秒は `lift = 0.5`、6.75 秒は `unroll = 0.5`、9 秒は `done`。
    どの値も時間について減らない・増えないが段ごとに決まっていて（`surface` は ① で増え ④ で減る）、0〜1 の外に出ない。速さ 2 で長さが半分
  - `latex.test.ts`: 半円の線積分の `surface` が `z=x^2+y`。$\mathbf F \cdot d\mathbf r$ には `surface` が無い。`\int_0^1\int_0^x xy\,dy\,dx` の `surface` が `z=xy`
  - 手で確認: 半円の線積分で「通して再生」を押すと、6 段が切れ目なく進み、最後に $x$ 軸の上の面積の図で止まる。再生中、`plot` の依頼が 0 回、1 コマの時間が 60 fps の端末で 17 ms 以内。
    幕の上の縁が、持ち上がった曲面の上にぴったり乗っている（色も縁で一致する）
  - 曲面の濃さ 0（既定）では、積分の図の見た目・行の数が今と同じ
- **壊してはいけないもの**: 進み具合の ▶、近似の ▶、パラメータの再生、回転の再生（同時に動いても互いに止めない）
- **README**: 「通して再生」の節（6 段の説明。線積分の定義の説明として読める文に）

### IV7: 2 重積分の薄切り

- **担当**: B（理由: 断面は等式 1 つの集合として今の道で描ける（1.2）。断面積は内側の積分の値）
- **平たい説明**: 立体の体積は、薄く切った板の体積の和。$x = x_0$ で切った断面の面積を $A(x_0)$ とすると、体積は $\int A(x)\,dx$（カヴァリエリの考え方。累次積分の外側の積分）。
  $x_0$ を動かすと、立体の中の断面と、$A(x)$ のグラフの上の点が一緒に動く
- **触るファイル**: `latex.ts`・`latex.test.ts`、`web/src/lib/MiniGraph.svelte`（新規）、`App.svelte`、`ExpressionItem.svelte`、README
- **やること**
  1. 使える形: 変数の組で書いた 2 重積分（累次積分・`\{(x, y) \mid 条件\}`）で、進み具合の変数（`sweep`）がある形。進み具合の位置 $x_0$ がそのまま断面の位置
  2. 断面（役 `section`）: 立体の式の条件に `x = x₀` を足した集合（1.2 の形）。色は立体と違う濃い色、濃さ 0.9。進み具合が 0 か 1 のときは出さない
  3. 断面積: `section.area(x)` が、内側の積分 $\int f(x_0, y)\,dy$（条件に $x = x_0$ を入れた 1 変数の積分）の LaTeX を返す。値の行に「断面積 $A(x_0)$ = …」
  4. 小さなグラフ（`MiniGraph.svelte`。式の下・幅は式の欄・高さ 72 px）: $x$ の範囲を 64 等分した 65 点の $A(x)$ の折れ線、今の $x_0$ の縦の線と点、$a$ から $x_0$ までの塗り（= 途中までの積分の値）。
     値は `evalValue` で 1 点ずつ求め、式・パラメータごとに覚える（`integralNumbers` と同じ覚え方）。1 コマに 8 点ずつ求めて、画面を止めない
  5. 最初に確かめる: 条件が端の形でない集合（`1 \le x \le y,\ y \le 3`）で、$x$ に数を入れた 1 変数の集合の積分が計算できるか。できない形は「この範囲は断面積を出せません（内側の範囲を $c \le y \le d$ の形で書くと出せます）」
- **実装の土台**

  ```svelte
  <!-- MiniGraph.svelte -->
  <script lang="ts">
    let { xs, ys, at, label }: { xs: number[]; ys: (number | null)[]; at: number; label: string } = $props()
    // SVG: 折れ線（null は切る）・at までの塗り・at の点。縦の範囲は ys の最小〜最大に 0 を含める
  </script>
  ```

- **やらないこと**: 立体を板に切って並べ替える動き（D14）。3 重積分の薄切り（断面の 2 重積分。文書 10 の断面のスライドの役目）。媒介変数で書いた領域（極座標）の薄切り。小さなグラフの拡大・目盛りの細かい設定
- **完了の条件**
  - `latex.test.ts`: `\int_0^1\int_0^x xy\,dy\,dx` の進み具合 0.5 で、断面の条件に `x=0.5` があり、`section.area(0.5)` の値が $0.0625$（$= x^3/2$）
  - 手で確認: 65 点の $A(x)$ が $x^3/2$ と $10^{-9}$ 以内（一時的に値を出して確かめる）。$\iint_{[0,1]\times[0,2]}x+y\,dA$ で $A(x) = 2x + 2$
  - 進み具合を動かすと、断面とグラフの点が一緒に動く。グラフの塗りの面積が「途中までの積分」の値と合う（$x_0 = 1$ で $1/8$）
  - 小さなグラフが出るまで 0.5 秒以内（上の 2 つの例）。出るまでの間も進み具合のスライダーが止まらない
- **壊してはいけないもの**: 進み具合の図と値、2 重積分でない図（グラフを出さない）、式の一覧の高さ（グラフは薄切りを使う行だけ）
- **README**: 2 重積分の図の説明に「断面と断面積のグラフ」を足す

### IV8: 面積分の曲面を $(u, v)$ の平面へ広げる

- **担当**: B（理由: 位置を混ぜる動きは `setMorph` がそのまま使える。計算エンジンは、捨てている入力側の位置を返すだけ）
- **平たい説明**: 曲面 $\mathbf r(u, v)$ の上の面積分は、$(u, v)$ の長方形の上の 2 重積分 $\iint f(\mathbf r(u, v))\,\lvert\mathbf r_u \times \mathbf r_v\rvert\,du\,dv$ に直して計算する。
  $\lvert\mathbf r_u \times \mathbf r_v\rvert$ は、長方形の小さな升が曲面の上で何倍の面積になるか（面積の伸び）。曲面を長方形へ平らに戻すと、どこが伸びていたかが色で分かる
- **触るファイル**: `core/src/set_image.rs`・`core/src/lib.rs`（`integral_view_style` の `keep_source`）、`core/tests/integral_views.rs`、`latex.ts`・`latex.test.ts`、`plot.worker.ts`、`App.svelte`、`ExpressionItem.svelte`、`Viewer.ts`（置き場所）、README
- **やること**
  1. 計算エンジン: `keep_source` のとき、像集合の曲面（入力が 2 つ）の `Mesh::target` に、入力側の位置 $(u, v, 0)$ を頂点ごとに入れる（`build` の `inner.positions`。細かくした後の頂点も）
  2. 画面: `target` を、表示範囲の真ん中に長方形の真ん中が来るように平行移動してから `setPlot`（高さは持ち上げの基準 $z_0$。拡大はしない: $(u, v)$ の 1 が表示の 1）。
     「平らに広げる」のスライダー（0〜1）と ▶ は `viewer.setMorph(id, s)`（`integralFlatten`。保存しない）
  3. 色の種類（D15。`integralValueKind`）: 「被積分関数 $f$」（今と同じ）・「面積の伸び $J$」・「$f \cdot J$」。`latex.ts` が色の値の式を作り分ける（$J$ は今ある `cross` の式の絶対値。$\mathbf F \cdot d\mathbf S$ は $f = \mathbf F \cdot \mathbf n$）。
     $J$ は 0 以上なので、発散型でなく viridis・範囲 0〜最大で塗る
  4. 値の行: 広げているとき「長方形の上で $f \cdot J$ を $du\,dv$ で足すと、面積分の値」。色が $f$ のままなら「平らに広げると面積が変わるので、色の合計は積分の値になりません（$f \cdot J$ を選ぶと合います）」
  5. 等式で書いた曲面（媒介変数が無い）にはスライダーを出さない
- **実装の土台**

  ```rust
  // set_image.rs の build（443 行〜）。曲面の枝（`finite_triangles(mapped, indices, colors)` の所、570 行ほど）
  // inner.positions は入力側の (u, v, 0)。finite_triangles が頂点を捨て・並べ直すなら、同じ並べ直しを入力側にも当てる
  let mut mapped = finite_triangles(mapped, indices, colors.as_deref());
  if ctx.keep_source && image.inputs == 2 {
      mapped.target = source_positions_for(&mapped, &inner.positions);   // 頂点ごとに (u, v, 0)。長さは mapped.positions と同じ
  }
  // lib.rs: integral_view_style(tall, keep_source) で立てた値を、次の plot の Ctx に入れて 1 回で戻す（conformal_style と同じ形）
  ```

  ```ts
  // App.svelte: 届いた target を、表示範囲の真ん中に長方形の真ん中が来るよう平行移動し、z を持ち上げの基準 z0 にしてから setPlot
  // integralFlatten が変わったら viewer.setMorph(id, s)。schedule は呼ばない
  // latex.ts: integralValueKind で、像集合の最後の成分（色の値）を f・|r_u × r_v|・f·|r_u × r_v| に作り分ける
  ```

- **やらないこと**: 面積を保つ広げ方（球は平面に、面積も長さも保っては広げられない）。曲線の上の幕（IV5）。媒介変数 3 つの立体
- **完了の条件**
  - `core/tests/integral_views.rs`: `keep_source` の球（`⦃(sin u cos v, sin u sin v, cos u, (cos u)^2)∣0<=u<=π, 0<=v<=2π⦄` に flags 512）で、`take_target` の長さが位置と同じ。
    全部の頂点で、`target` の $(u, v)$ を式に入れた点が位置と $10^{-5}$ 以内。`target` の三角形の面積の和が $2\pi^2 = 19.739$（$\pm 10^{-3}$）。
    色を $J$ にして、平らな三角形ごとの（色の値の平均 × 面積）の和が $4\pi = 12.566$（$\pm 10^{-2}$）、$f \cdot J$（$f = z^2$）で $4\pi/3 = 4.18879$（$\pm 10^{-2}$）
  - 設定を呼ばなければ `target` は空（今と同じ）
  - 手で確認: 球をスライダーで広げると長方形になり、色を $J$ にすると、両端（$u = 0, \pi$）が暗く真ん中が明るい（$J = \sin u$）。動かしている間 `plot` の依頼が 0 回
- **壊してはいけないもの**: 座標系の移行（`setMorph` のほかの使い方）、値の色の今の見た目（色の種類が $f$・広げない、が既定）、面積分の進み具合と法線・$\mathbf F$ の矢印
- **README**: 面積分の図の説明に「平らに広げる」「面積の伸びの色」を足す

### IV9: サンプル（群「積分の見せ方」）・README

- **担当**: C（理由: 決まった式をサンプルの表に並べ、開いたときの値を渡すだけ。新しい仕組みは作らない。渡し方の形はほかのステップが済んだ時点で決まっている）
- **平たい説明**: この文書で足した見せ方を、1 回押せば見られる例として並べる。サンプルを開くと、色の段・持ち上げ・広げるなどが見どころの状態で始まる
- **触るファイル**: `web/src/lib/samples.ts`、`App.svelte`（サンプルが開いたときの値を渡す所）、`tools/visual`（掃引に足す）、README
- **やること**: 群「積分の見せ方」。済んだステップの分だけ入れる
  - 線積分の幕を広げる: `\int_{\{(\cos t,\sin t)\mid 0\le t\le\pi\}}x^2+y\,ds`（帯・曲面の濃さ 1・通して再生できる状態で開く）
  - ベクトル場の線積分を広げる: 円と $\mathbf F = (-y, x)$（高さ 1 の長方形になる）、円と $\mathbf F = (1, 0)$（正と負が打ち消す。符号の色）
  - 折れ線の経路（角が開く）: $\{(t, \lvert t\rvert) \mid -1 \le t \le 1\}$ の上の $x^2 + 1$
  - 持ち上げる: `z=\sin x\cos y`（viridis・帯・持ち上げを再生）
  - 累積関数: `y=\int_0^x\sin t\,dt`（$x_0$ を再生）、`y=\int_1^x\frac{1}{t}\,dt`（穴）、`y=\int_0^x\cos\left(t^2\right)dt`（フレネル積分。式で書けない累積関数）
  - 対象を選ぶ: `\int_0^1t\,dt+\int_0^2t\,dt`（2 つ目を選んだ状態）
  - 薄切り: `\int_0^1\int_0^x xy\,dy\,dx`（進み具合 0.5）
  - 平らに広げる: 球の上の $z^2$（色は $f \cdot J$）
  - サンプルの項目に、開いたときの値（`integralTarget`・`bands`・`heightColor`・`unroll`・`surface`・`story: true` など）を足す
- **実装の土台**

  ```ts
  // samples.ts（今の integral?: number・riemann の並びに足す。どれも無ければ今と同じ）
  integralView?: { target?: number; bands?: number; heightColor?: 'viridis' | 'shade' | 'signed'; lift?: number;
                   unroll?: number; surface?: number; accumAt?: number; flatten?: number; valueKind?: 'f' | 'stretch' | 'both'; story?: boolean }
  // App.svelte: sample.integral を処理している所の直後で、PlotItem の integralTarget・integralLift… に写す（story は描けてから ▶ を押した状態にする）
  ```

- **やらないこと**: 新しい見せ方・設定を足す（足りないものは 0 章に書いて、そのステップへ戻す）。今の群「積分」のサンプルの並べ替え・書き換え。サンプルの説明文の多言語化
- **完了の条件**: 全部のサンプルが誤り無く描ける（`?bench=1&set=samples` と `tools/visual` の掃引。console のエラー 0 件）。各サンプルを開いた直後の値の行が、正解（半円の線積分 $\pi/2 + 2 = 3.5708$、
  円と $\mathbf F = (-y, x)$ で $2\pi = 6.2832$、円と $\mathbf F = (1, 0)$ で 0、対象を選ぶ例で 2（式全体 2.5）、球の上の $z^2$ で $4\pi/3 = 4.1888$）と 4 桁で一致
- **壊してはいけないもの**: 今の群「積分」のサンプル、`?bench=1&set=samples` のほかのサンプルの時間（足したサンプルの分を除いて変わらない）
- **README**: 「∫ 積分を描く」に、足した機能の一覧と、各サンプルの式を例として足す

## 6. 危ない所

- **IV4 の角度の巻き戻し**: `atan2` の値をそのまま使うと、$\pm\pi$ をまたぐ所で $2\pi$ 飛び、広げる途中で幕が 1 回転する。必ず前の区間からの差を $(-\pi, \pi]$ に直して足す。
  円（1 周）と、左向きに始まる経路をテストに入れる。ちょうど折り返す角（差が $\pm\pi$）は、どちらへ開くか決まらない（$+\pi$ にそろえる。README に書かない程度の細かい話）
- **IV4 の続きのつなぎ**: 像集合の曲線は 154 本の続きで返る（1.2）。つなぐ許し幅が小さすぎると 154 本の別々の幕になり（広げると 154 本が同じ所から伸びる）、大きすぎると離れた経路がつながる。
  走りの数を説明かテストに出して、半円で 1 本であることを確かめる。計算エンジンの側で続きの分け方が変わっても気づけるように、`core/tests/integral_views.rs` に「半円の値の色の曲線の節を折れ線でつなぐと長さが $\pi \pm 10^{-5}$」を入れる
- **幕の節が足りない形**: 節は曲線の形で細かくなり、高さの変化では細かくならない。確かめた例（直線の上の $\sin 20u$）は差 $3.4 \times 10^{-5}$ だったが、もっと速く振動する高さでは面積がずれる。
  幕の面積と積分の値（`evalValue`）の差が $10^{-3}$ を超えたら、説明に「幕は近似です」を出す
- **IV5 の切り取り面**: 材質の `clippingPlanes` の数を変えると three.js がシェーダーを作り直す（面・線の材質を初めて使うときの 0.25〜0.6 秒の止まり: `docs/debug-log.md`）。
  動かし始める前に、切り取り面を外した材質を先に組み立てる（`compileAsync`）。半透明の面は途中の画像に描く別のシェーダーも要る（同じ debug-log の「半透明の面があると…数秒固まる」）ので、両方を済ませる
- **IV3 の拡大と法線**: $\lambda = 0$ ちょうどでは逆行列が無く、法線が 0 になって面が真っ黒になる。$10^{-3}$ で止める。拡大は `group` に入れる（`children[0]` の行列は回した陰関数が使う）
- **IV3 の高さの切り詰め**: 幅を 16 倍にしても、16 倍より高い所は平らな台になる（持ち上げが 1/16 より小さい間だけ箱の中に見える。ほぼ平らなので目立たない）。
  極のある式（$1/(x^2+y^2)$）は、台が広く見える。値が飛ぶ所の壁（`walls`）も一緒に縮むので、$\lambda$ が小さいと壁が平面の上の線になる（それでよい）
- **IV3・IV6 の色の範囲**: 幕と曲面で範囲がずれると、縁で色が合わない。必ず同じ行（曲面）の範囲を使う（`heightRangeOf`）。曲面を出していないときは幕の高さの範囲
- **IV1 の符号の入れ替え**: 上端 < 下端で、範囲の入れ替え（図）と色の入れ替え（符号）を両方入れ忘れやすい。$\int_0^{-2}\sin t\,dt = +1.416$（$\sin$ は負、向きも逆で、寄与は正 → 軸より下の面が「正の色」）を手で確かめる
- **IV1 の定義されない所の近く**: $x_0$ が特異点に近いと、積分の計算が遅くなり、値が大きく振れる。値の計算は今の間のあけ方（前の計算の 2 倍）に任せ、図は値を待たずに描く
- **IV0 の数え方**: `integralKinds`（分類の行）と `integralTargets`（チップ）の数がずれると、チップの番号と分類の行が合わない。同じ関数（`integralPositions`）から作る
- **IV6 の再生中の作り直し**: 再生中に表示範囲・式・パラメータが変わると図が作り直される。作り直しが届いたら、今の状態（$\lambda$・$\mu$・`upTo`）で組み立て直す（`setPlot` の中で、覚えている値を使う）。
  再生は止めない
- **IV7 の点ごとの計算**: 65 点 × 内側の積分を一度に求めると、重い式で画面が止まる。1 コマ 8 点ずつに分け、式が変わったら捨てる
- **IV8 の端のつぶれた頂点**: 球の極（$u = 0$）では、入力側の 1 辺が 1 点に写る。平らな側（長方形）の三角形は正しいが、混ぜる途中の法線が乱れやすい（`setMorph` の `weldNormals` が $s = 1$ でだけ効く）。極の近くの見た目を確かめる

## 7. ほかの計画との関係

| 計画・issue | 関係 |
|---|---|
| GitHub #198（1 行に複数の積分） | IV0 で閉じる |
| GitHub #167（上端を動かしたときの面積と累積関数） | IV1 で閉じる。$x < 0$・被積分関数が負の区間は符号の色分け（D4）、穴は「定義されません」の表示と、曲線の余分な点の直し |
| 文書 10（`plan-2d-view.md`。2D 表示・断面のスライド） | 断面の積分のグラフ $A(c)$ と IV7 の小さなグラフは同じ部品（`MiniGraph.svelte`。先に作ったほうを、もう一方が使う）。3 重積分の薄切りは文書 10 の断面のスライドの役目。「スライドの間、色の範囲を固定する」は、この文書の動き（作り直さないので範囲が変わらない）と同じ考え。2D の表示範囲が画面に合わせて変わるようになったら、IV5 の広げた先（横の軸の上）は、そのときの画面の範囲で決める |
| 文書 11（`plan-set-boundary.md`。境界の上の積分） | $\oint_{\partial D}\mathbf F \cdot d\mathbf r$ の境界の曲線が節の列（値付き）で返るなら、IV4 の幕・IV5 の広げるにそのまま乗る（閉じた曲線は 1 周ぶんが開く）。向きの矢印は文書 11 |
| 文書 14（`plan-linear-maps.md`） | roadmap には「$I \to A$ の補間は、文書 12 の持ち上げると同じ仕組み」とあるが、この文書の持ち上げは 3D オブジェクトの縦の拡大（2.3）。行列の補間 $(1-t)I + tA$ は 1 次式なので、同じく行列を掛ける作り（`setPlotTransform`）か `setMorph` のどちらでも作れる。文書 14 を書くときに選ぶ |
| 文書 4（`plan-visual-extras.md`）の C0（`setMorph`）・D17（虹色を使わない） | IV8 が `setMorph` を使う。IV2・IV3 の色は D17 の方針。画像の層（吸引域・FTLE・LIC）の帯は、`rasterMaterial.ts` に `gBand` を足せば入る（この文書ではやらない） |
| 文書 6（`plan-locus-complex-integral.md`）の N4（点のドラッグ）・Z（複素積分） | N4 の後に、累積関数の点 $(x_0, F(x_0))$ と断面の位置を、グラフの上でつかんで動かせるようにする（スライダーの入口は同じ）。複素積分の経路の図（Z）は、被積分関数が複素数なので幕にしない |
| 文書 2（`plan-analysis.md`）の V0（近似値の表示） | 値の行の数の書き方（桁）は V0 の `valueText` にそろえる |
| 文書 8（`plan-exact-areas.md`）の IG（積分の厳密値） | $F(x) = 1 - \cos x$ のような厳密な形・$L$ の厳密値は IG の役目。ここは数値と図 |
| `plan-stage2b-integrals.md`（定積分の数値計算） | IV1 の「曲線の道でも特異点の調べを通す」は、その計画の定数の積分の調べ（`quad.rs` の `integrate_split`）を、変数の端の積分にも使う直し |
| `plan-math-notation.md` の N2（曲率の色分け） | 曲率の色にも IV2 の帯が使える（発散型。0 が境） |
| やらない（後の候補） | カメラを自動で回す演出、虹色の対応表、動画の書き出し、全部の積分を同時に描く、平面の上に無い曲線（らせん）を広げる（幕が立てられないので、広げた先のグラフ $g(s)$ だけを出す形なら作れる）、立体を板に並べ替える動き、霧・画像の層・複素数の色分けの帯 |
