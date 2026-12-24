# 計画: 線形写像の図（行列で図形を写す）

> この文書の群・欄の名前は、2026-12-25 の分け直しの前のもの。今の欄は [文書 38](plan-sample-regroup.md) の「5. 旧い欄と新しい欄の対応」で引く

文書 14（`docs/plan-roadmap.md`）。行列 $A$ で格子・単位正方形・単位円（と利用者の図形）を写す動き、行列式と面積の倍率と裏返り、固有ベクトル、特異値、
階数が落ちて潰れる様子（核と像）、3D（$3 \times 3$）、合成と逆行列を、1 ステップずつ（1 ステップ = 1 PR）の指示書にする。
`plan-hard-tasks.md` 10.1 で「行列（`pmatrix` など）の描き方は未定」だった所のうち、`plan-math-notation.md` の M7 が埋めなかった「**写す動きを 1 行で見せる**」を埋める。
ステップの名前は **LX0〜LX8**（`LM` は文書 8 が使っている）。
各ステップの「担当」は `docs/agent-tiers.md` の段階。各ステップの「実装の土台」は、関数の形・データの形・処理の流れの下書き。
**土台は出発点で、命令ではない**。コードを読んで合わない所があれば直してよく、そのときは 0 章の表に「計画との違い」を書く。

**実装は、`plan-roadmap.md` 0 章の大きな区切りの後**（この文書は指示書だけを先に書いたもの）。

**この文書の芯**

- **写すこと自体は、もう動く**（1.2）。行列の定義の行の ⚙「この行列を座標系として使う」（M7）で、ほかの式が $A$ で写り、移行のスライダーで $(1-s)\,\mathbf q + s\,A\mathbf q$ と動く。
  足りないのは、(a) 1 行書けば格子・単位正方形・単位円・基底が出ること、(b) 行列から読める数（行列式・固有値・特異値・階数）が図の上と式の下に出ること
- **線形だから、行き先は行列 1 つで持てる**。今の移行は、頂点ごとの行き先の配列（`target`）を計算エンジンが作り、画面が混ぜる。線形写像では、画面が
  $K(s) = (1-s)I + sA$ を頂点に掛ければ同じ絵になる。こうすると、行列の成分のスライダーを動かしても**写される式を計算し直さない**、合成の「順に写す」は**行列を並べるだけ**、
  行列式・裏返り・潰れる瞬間は**画面が $s$ ごとに計算できる**（2.2）
- **回転を含む行列は、回転として動かす**（D2。2026-12-03 に利用者が見栄えを優先して決めた）。$\det A > 0$ なら極分解 $A = QS$ で $Q$ を角度で回し、$S$ をまっすぐ伸ばす道を選べ、
  回転を含む行列ではそれが既定（LX9）。$\det A \le 0$ と、ほかの行列は今までどおりまっすぐ
- **図の部品は小さい**。直線は線形写像で直線へ移るので、格子の線は 2 点、単位正方形は 4 点で足りる（等角写像の格子のような細分は要らない）

## 0. 進み具合（実装の記録）

| ステップ | 状態 | メモ（計画との違い） |
|---|---|---|
| LX0 | 済み（2026-12-11。0a8b5e3（ブランチ lx0）。`core/tests/linear_map.rs` 9 本（時間の 1 本は `--features timing`）） | `Kind` は中に数を持つ形にした（`Rotation { angle, axis }`・`Reflection { normal }`・`RotationScale`・`LowRank(r)`。`RankOne` は `LowRank(1)`）。`Analysis` に `matrix` を足した。潰れる $s$ は `collapse_of(因子)`（`analyze` は 1 段として埋める）。種類の文は表から少し変えた: $0 < k < 1$ は「$k$ 倍の縮小」、3D の $kI$（$k < 0$）は「原点についての点対称」、対角は「x 軸の向きへ 2 倍、y 軸の向きへ 3 倍」、射影は「x 軸への直交射影」「x 軸への射影（直線 y = −x に沿って）」、せん断は「せん断（x 軸の向きにずらす）」、対称は「対称（直交する向き (1, 1) へ 3 倍、(1, −1) へ 1 倍）」。`Matrix::eigenvalues` に止め方（多項式の値が丸め誤差の程度）と重根の磨き（(k−1) 回微分のニュートン法）を足した（重根で 2000 回回り `analyze` が 0.14 ms だった → 0.1 ms 以内）。`singular_values` は `svd().s`（min(行, 列) 個） |
| LX1 | 済み（2026-12-12。ブランチ lx1。`core/tests/linear_map.rs` に 4 本（時間の 1 本は `--features timing`）、`linearKeys.test.ts`、`latex.test.ts` に 16 件） | `Plot::Linear { map, step }`（格子の間隔は行の値に持たせた）。$3 \times 3$ は「まだ描けません」の誤り、x, y, z をそのまま表示していないときは説明だけ（`Plot::Multi` が空）。部品の線の太さは、格子が式の線の半分・基底が 1 太い（線が多く読みにくいため）。基底の先の点は `PointsMaterial` の丸。役・形・⚙ の組・基底の色・`LINEAR_ROW` は three.js を使わない `linearKeys.ts` に置いた。移行の値は `Viewer.setLinearMorph`（`setMorph` は 0〜1 に丸めるので別にした。LX7 で段の数まで広げる）。回転として動かす道（LX9）は `linearKeys.ts` の `stageKey` に足す形にした。ついでに、等角写像の行の ⚙「極の格子・線の本数」が曲線の枝に無く出ていなかったのを直した |
| LX2 | 済み（2026-12-12。ブランチ lx2。`core/tests/linear_map_det.rs` 2 本、`linearText.test.ts`（新規）、`linearShow.test.ts` の期待に F の字のビット） | 文と色は `linearText.ts`（`detAt`・`linearLine`・`collapseMarks`・`linearCollapseText`・`squareFillColor`・`complementColor`・`linearDetValue`）。`linearLine` の第 3 引数 `collapse` は形だけ（潰れる所の印と文は `linearCollapseText` に分けた）。潰れている判定は $10^{-9}\max(1, \lVert K\rVert_{\max})^n$（LX9 と同じ $n$ 乗）。最後の $s$ は計算エンジンの値（止まった文の「= 3」「≈ 0」を `linearDetValue` で読む）。「裏返す（裏返る前に 1 度潰れる）」は計算エンジンの `texts` が、負と言い切れる行列式のときだけ足す。潰れる所の印は最後（$s = k$）を除く。F の字は `mark_part`（単位正方形の中の折れ線）で、⚙ の既定で出さないチェック（`LINEAR_OPTIONAL`）。補色は色相を 180° 回す（$\max + \min$ から引く）。動く 1 行は折り返さない 1 行（長さが変わっても下の行が動かない）。`PlotItem.linearDet`（潰れる $s$ と行列式の値。保存しない）。LX9 の申し送り（写す式にも行の `path`）を直した（`mappedLinearKeys`。⚙ で動かし方を変えたときも渡し直す）。2026-12-15 に本線 bdba20e（LX4 を含む）を取り込み、テストの期待を LX4 の階数の文（「単射・全射。逆行列がある」）に合わせた。潰れる所の印はスライダーの升の中に収めた（下の行列式の行に重ならない） |
| LX3 | 済み（2026-12-12。ブランチ lx3。`core/tests/linear_map.rs` に 3 本、`linearShow.test.ts`（新規）） | 部品は `eigen_parts`・`singular_parts`（`parts` の最後で足す。固有の直線の長さは格子の箱の角まで）。既定で出さない部品は `PlotItem.linear.show` のビット（`linearKeys.ts` の `LINEAR_OPTIONAL`・`linearHiddenBits`。⚙ のチェックは同じ `onLinearHidden` で、App が hide と show を分ける）。固有値・特異値の文は LX0 の `Texts.eigen`・`singular` を LX3 の形に替えた（`eigen_text`・`singular_text`。LX0 のテストの期待も替えた）。チェックを入れると説明の中の文だけを入れ替える（`swapLinearInfo`。計算し直さない）。特異値が重なる判定は「ほかの特異値と $10^{-9}\sigma_1$ 以内で重ならない軸だけ描く」（3×3 で一部が重なる場合にも使える形）。階数 1 の特異値の文は「単位円 → 長さ 10 の線分」、零行列は「単位円が原点に潰れる」 |
| LX4 | 済み（2026-12-12。ブランチ lx4。`core/tests/linear_map_kernel.rs` 6 本、`web/src/lib/linearRank.test.ts`） | テストは LX3・LX9 とぶつからないよう別のファイル。核の平行な線は「核に直交する向きへ step ごと」でなく、**核の向きに交わる座標軸の上の step ごとの点を通す**形にした（移行 0 で方眼の交点を通り、向きを整数のベクトル・端の媒介変数を 2⁻¹⁰ の倍数にすると、成分が整数の行列で端の点が f32 でちょうど表せ、$s = 1$ の広がりが 0 になる。単位ベクトルの向きだと f32 の丸めで 10⁻⁵ 程度広がった）。核の部品は 2 つ（原点を通る線が先＝太い破線、平行な線の族が後＝細い破線）。階数 0 は核の線を出さず（全部が原点へ縮む）、像は原点の点。階数の文は `rank_text` にまとめ、LX0 のテストの階数の文の期待を新しい文に直した（`階数 2（単射・全射。逆行列がある）` など）。⚙ の「核と像」は `LINEAR_GROUPS` に足さず別の定数 `LINEAR_RANK_GROUP`（結果に核か像の部品があるときだけ。`item.linearRoles`）。種類の名前「階数 1（平面が直線に潰れる）」と階数の文が説明の中で重なる（そのままにした） |
| LX5 | 済み（2026-12-12。ブランチ lx5。`core/tests/linear_map_mapped.rs` 2 本、`web/src/lib/linearMove.test.ts`、`coords.test.ts` に 8 件） | テストは LX3・LX9 と同じファイルの末尾がぶつからないよう、別のファイルにした（`linear_map_mapped.rs`・`linearMove.test.ts`）。「2 つの道が同じ絵」は、座標系の道が写した先の長さで頂点を足す（`refine_mapped`）ので頂点の数が 2 つの道で違う（円で 2,216 と 2,316 点）。写す前の位置が同じ頂点ごとの差（$1.2 \times 10^{-7}$）と、絵（曲線は互いの折れ線への距離、面は面積の和）で比べた。線形写像の行かは `item.linearLabel`（結果に鍵が来た行。名前は送る式 `@linear(…)` から `coords.ts` の `linearCoordLabel`）、恒等の座標系の依頼は `linearCoordRequest`（`coord.linear` の印で、計算担当が行き先を捨てる。`plotClient.ts` も印を通す）。Viewer は `setLinearKeys`・`keyed`（基準点 K0 のある頂点も `applyKeyFrom` で移す）。写される式に渡す鍵は線形写像の行の結果の `keys` と同じもの（LX9 の `path` をその物に入れれば写される式も同じ道で動く。別の物にするなら `setLinearKeys` で渡し直す）。恒等の座標系でも `refine_mapped` が弦の上に点を足す（`y=\sin x` で 401 → 1,190 点。絵は同じ） |
| LX6 | 済み（2026-12-15。ブランチ lx6。`core/tests/linear_map_3d.rs` 9 本（時間の 1 本は `--features timing`）、`linearSpace.test.ts`（新規）、`matrixEdit.test.ts` に 6 件） | テストは LX2・LX7 とぶつからないよう別のファイル。3 次元の部品は `parts3`（`map.cols == 3`。3×3・2×3）、3×2 は 2D の部品（`parts`）のまま像だけ空間の `image3_parts`。役 `Planes = 14`（x = 0・y = 0 の平面の格子。いつも返して画面で隠す。`LINEAR_OPTIONAL_BITS` に入れたので `linearShow.test.ts` の既定の期待に足した）。⚙ の部品の組は結果の役で決める（`linearGroups`。立方体か球があれば「床の格子・単位立方体・単位球・基底」）、⚙ の説明は大きさで変える（`linearHint`）。3D の核: 直線なら原点を通る線と、核にいちばん交わる座標平面の **2 本の軸の上だけ** を通る平行な線（空間いっぱいの格子の点を通すと数千本で読めないため）。平面なら平面の中の格子（どれも 1 点に潰れる）。像が平面なら表示範囲の箱で切った多角形の縁（太線）と中の線 5 本ずつ（細線）。体積・面積の倍率は止まった文（`det_rank`）に「体積 2 倍」「面積 1.73205 倍（√det(AᵀA) = σ₁σ₂）」（**2×2 には足さない**。LX2 の動く行は今の 2D の「面積」のまま。LX2 を入れるときに 3D では「体積」にすること）。正方でない行列の単射・全射は「単射。全射でない」「全射。単射でない」。3D の核の文は「の向き（直線）」「の平面」。種類の文に 3×2「平面を空間の中へ写す…」・2×3「空間を平面へ写す…」を足した。2D 表示で 3 次元の行列は `linear_built` で説明だけ（`Space` は 2D かを知らないため。`linear_line` の「まだ描けません」は消し、LX1 のテストのその 1 行を「描ける」に替えた）。元の行列の大きさを `MeshResult::linear_size` で返し（`Keys.size`）、正方でない行列の「回転として」を選べない理由を出す。行列の定義の行の大きさは `matrixShape`（`matrixDefinition` は正方だけのまま。「座標系として使う」は正方だけ）。特異値の文: 単位球が平面へ潰れる（2×3・3×3 の階数 2）は「単位球 → 半軸 a と b の楕円の内側」（「円のまま」と誤らないように）。図形の無い結果（3 次元の行列を 2D 表示で）では移行のスライダーと ⚙ の部品を出さない（`item.linearRoles` が無いとき）。部品の点の合計は 3×3 階数 2 で 6,000 以下、`plot` は 2 ms 以内。LX2 との組み合わせ（本線 69f559c を取り込み）: 止まった文の裏返りは LX2 の 1 つだけ（3×3 は「裏返す（鏡に映した形になる。裏返る前に 1 度潰れる）」、体積の文に「裏返し」を重ねない）。動く 1 行（`linearLine`）は 3×3 で「体積」、正方でない行列では出さない（3×2 の面積の倍率は止まった文に）。3×2 は裏返らず潰れる印も出さない（鍵 [A | 0] の行列式は平面の図の潰れと関係ない）。2×3 の潰れる印は鍵そのものの写像なので残す。3D の裏返りの補色は塗りが無いので単位立方体の辺に付ける。F の字（Mark）は平面の図（2×2・3×2）だけに置き、3D では ⚙ の「F の字」を出さない。固有ベクトルのチェックは正方の行列だけ（`linearOptional`）。LX7 との組み合わせ（本線 6f1fccf を取り込み）: 3×3 の積は段に分ける（因子は 3×3。部品は parts3 のまま、固有・特異値・核と像は `staged_parts` で外す。文は「det(AB) = det A · det B = 1 × (−2) = −2 · 体積 2 倍 · 裏返す（…） · 階数 3」）。正方でない因子の積（3×2 と 2×3、3×2 と 2×2）は `stage_factors` が因子を大きさ n の正方行列に限るので分けず、「順に写す」は出ない（`core/tests/linear_map_3d.rs` の `staged_products_in_space`） |
| LX7 | 済み（2026-12-15。ブランチ lx7（本線 69f559c を取り込み済み）。`core/tests/linear_map_compose.rs` 8 本、`web/src/lib/linearCompose.test.ts`（新規）） | 因子への分け方は `linear_map::stage_factors`（`from_expr_grouped` から。写す順の (名前, 行列)）。構文木では括弧が消えて `(A B) C` と `A B C` が同じ形になるので、**いちばん左の括弧でくくった積だけ** `equation.rs` の `linear_lead` が元の文字から因子の数を数えて渡す（右側の括弧 `A (B C)` は構文木の形で分かる。定義した名前の後の括弧 `A (B A)` は呼び出し `Apply` に読まれるので積として読む）。分けたときも全体の行列を先に作って誤り（逆行列が無い → 「（潰れた向きは戻せません）」を足す）を出す。因子の名前は `LinearMap.stages`（「順に写す」を外していても入れる。画面が ⚙ のチェックを出すかに使う）→ `MeshResult::linear_stages`。行列を直に書いた因子は「M1」「M2」。段が多いとき（7 段以上）は 1 段にまとめ、止まった文に「段が多いので、まとめて写します（7 段）」。段が 2 つ以上のときの部品・文・潰れる $s$ は `staged_parts`・`staged_texts`・`collapse_for`（`lib.rs` の `linear_built` で 1 行ずつ。`parts`・`texts` は触らない）。行列式の文は「det(AB) = det A · det B = 2 × 3 = 6」（負は括弧）。段の補間は今の `linearKeys.ts` の `keyAt` → `stageKey`（LX9 が道を足す 1 か所）のまま。再生は文書 12 の `integralStory.ts` が積分の図の 6 段に決め打ちなので使わず、`linearCompose.ts` の `stagePlayAt`・`stagePlayTime`（1 段 4 秒・境で 0.4 秒）。スライダーの下の段の名前の行は、分けられる式ならいつも出す（「順に写す」を外すと書いた順の名前 1 つ。切り替えで行の高さが変わらない）。⚙ の補足（段に分けている間は固有ベクトル・特異値の軸を出さない）も分けられる式ならいつも出し、段が 2 つ以上の間は固有ベクトル・特異値の軸のチェックを押せなくした。「順に写す」の既定はオン（保存は外したときだけ `staged: false`）。LX4・LX9 との組み合わせ: 回転として動かす道は因子ごと（`turns_of(&factors)`。段ごとに自動の判定）。「動かし方」の文は段の名前で「動かし方: B 回転として（…）、A まっすぐ」（`linearPathText` に名前。数が合わなければ今までの「1 段目 …」）。選べない理由は、段が 2 つ以上なら全部掛けた行列の det ではなく「どの段の因子（B、A）も det ≤ 0 …」（鏡映 2 つの積は det > 0 だが、どの段も回転として動かせないため）。核と像の部品は段に分けている間は出さない（固有・特異値と同じ）。⚙ の「核と像」のチェックは、全部掛けた行列の階数が落ちていれば段に分けている間も出したまま押せなくする（`linearCompose.ts` の `stagedRankDrop`。「順に写す」の切り替えでチェックが出入りして位置がずれないように）。⚙ の補足の文は「動かし方」より上に置いた（下の選べない理由の文は「順に写す」で出入りするため）。LX2 との組み合わせ: 動く 1 行（`linearLine`）と潰れる所の印（`collapseMarks`）は s を 0〜段の数で扱うのでそのまま。潰れる $s$ は段ごと（`collapse_for`）。段の名前・境の目盛りの位置は LX2 の印と同じ式（`calc(10px + (100% - 20px) * 割合)`）にそろえた。印はスライダーの升に重ね、段の名前はその下の行なので重ならない。止まった文は先頭の行列式だけを「det(AB) = det A · det B = …」に替え、後ろの「裏返す（裏返る前に 1 度潰れる）」と階数は残す（どの道でも det は正から負へ移る前に 0 を通る）。`linearDetValue` は段のある文の最後の値（「= −2」「≈ 0」）を読む |
| LX8 | 済み（2026-12-15。ブランチ lx8。`core/tests/linear_map_compose.rs` に 1 本、`samples.test.ts` に群の検査、`tools/visual/cases.tsv` に 7 行） | 群「線形写像」は 14 個（field は「式と計算」。群「ベクトル・行列」の次）。**行列の定義の行は隠せない**（`visible: false` の定義は使われず「A は行列ではありません」の誤りになる）ので、薄い灰色（opacity 0.3）で見せた（列ベクトルの矢印が基底の行き先と重なる）。動く絵は `Sample.playLinear`（開いたら線形写像の行の移行 s の ▶ を 0 から始める。`App.svelte` の `addSample`）、せん断だけ `play: 'a'`。⚙ の既定で出さない部品は `options.linear.show` のビット（F の字 = 1 << 7・固有ベクトル = 1 << 8・特異値の軸 = 1 << 9）。写す式は `mapRow`（座標系に線形写像の行を選ぶ）。行の種類の名前を上付きにした（`linear_map::display_label`。`x ↦ A⁻¹A x`・`A²B x`。止まった文の「det (A^−1A)」の名前は今のまま）。3D（2×3）の ⚙ に固有ベクトルのチェックが無く、説明が単位球・楕円体の言い方なのを画面で確かめた。`?bench=1&set=samples` の掃引で 14 個とも誤り 0。LX10 のサンプル（2 次形式）は LX10 で足した（15 個目） |
| LX9 | 済み（2026-12-12。ブランチ lx9。`core/tests/linear_map.rs` に 8 本（`mod lx9`）、`linearTurn.test.ts`（新規）） | 極分解は `turn_of(m, a)`・`turns_of`（`from_expr` が埋める）。3D の角は arccos でなく atan2(‖w‖/2, (tr Q − 1)/2)（0・π の近くの精度のため）、π の近くの軸は Q + I のいちばん長い列を反対称の部分の向きにそろえる。潰れの許しは $10^{-9}\max(1, \lVert M\rVert_{\max})^n$（計画は 2 乗。3×3 で次元をそろえた）。Rust にも画面の `keyAt` と同じ `key_at_path`・`Path`（テストの正解。LX5 で比べるときに使える）。画面は `linearKeys.ts` に `turnAt`・`stagePath`・`canTurn`・`collapseOnPath`（LX2 で使う）・`linearPathText`・`linearPathReason`（`linearText.ts` はまだ無いのでここ）。テストは衝突を避けて別のファイル。`PlotItem.linearTurn`（鍵と行列の名前。保存しない）で ⚙ の選べるか・理由を出す。⚙「動かし方」は部品のチェックと説明の後ろの選択（det ≤ 0 では「回転として」を選べず、理由はその後ろ）。切り替えると式の下の「動かし方: …」だけを差し替える（計算し直さない）。合成の段の名前は LX7 の前なので「1 段目・2 段目」。keyAt（3×3・回転として）は約 0.4 µs。**LX5 で写す式にも行の `item.linear.path` を渡すこと**（`keyAt` に `path` を入れる。`LinearLayer.setPath` と同じ） |
| LX10 | 済み（2026-12-15。ブランチ lx10。`core/tests/quadratic_form.rs` 8 本、`latex.test.ts` に 9 件、`samples.test.ts` の群の検査を 15 個に） | 読み分けは `equation.rs` の `parse_expanded_forms`（定義を展開する前に、積 `{vec_x}^(T) M {vec_x}`・`{vec_x} M {vec_x}` の左右の $\vec x$ を、$M$ の大きさの行ベクトル `⟦x,y⟧`・列ベクトル `⟦x;y⟧` に置き換える。成分で書いた形とまったく同じ式になるので、点は同じ。$M$ が 2×2・3×3 でなければ置き換えない）。`latex.ts` は変えていない（`\top`・`\intercal` はもう `^(T)` になっていた）。分類・文・主軸は新しい `core/src/quadratic_form.rs`（linear_map.rs が大きいので分けた）。固有値と固有ベクトルは LX0 の `analyze` でなく**対称行列のヤコビ法**（`sym_eigen`。重なった固有値でも正規直交）。文は種類の文として説明に出す（`set_kind`。「2 次形式 · 楕円（…） · 固有値 3, 1」。不等式は「境界: 」、対称でなければ「½(A + Aᵀ) の固有値 … · A は対称でないので ½(A + Aᵀ) で考える（同じ 2 次式になる）」）。関係 1 つで片側が 2 次形式だけ・もう片側が数とパラメータだけのときだけ文と主軸を出す（係数を掛けた $3\mathbf x^\top A\mathbf x$・1 次の項のある式は描くだけ）。半軸の端の点は楕円・楕円面だけでなく、右辺を正にそろえて $\lambda > 0$ の主軸ぜんぶ（双曲線の頂点・一葉双曲面のくびれ・二葉双曲面の頂点。どれも曲線・曲面の上）。主軸の向きが 1 つに決まらない（固有値が $10^{-9}\max\lvert s_{ij}\rvert$ 以内で重なる）向きは直線も点も描かない（円・球。回転楕円面は軸の 1 本だけ）。双曲線の文は漸近線の傾き（縦の線は「∞（縦）」で後ろ）、3D は「軸 (…)」。部品は役 `Axis = 15`（紫。動かさない）で `MeshResult::quadratic_axes_index`・`take_quadratic_axes_points`、画面は線形写像の層（`LinearLayer`）に単位行列の鍵で渡す（`quadraticLayerData`）。⚙「主軸」（既定はオン）は `item.linear.hide` のビット（線形写像の行と同じ `setLinearHidden`。計算し直さない）。主軸のある行は形を使い回さない（`shape`・`local` を返さない）。2D 表示の 3×3 は切り口を描き、主軸は描かず説明に「（2D 表示はその切り口）」、3D 表示の 2×2 は柱で「（空間では z の向きに伸びた柱）」。x, y, z をそのまま表示していない・座標系を選んだ式では主軸を描かない（文は出す）。サンプルは群「線形写像」の最後に 1 つ（$A = \begin{pmatrix}2&b\\b&1\end{pmatrix}$、b を再生。楕円 → 平行な 2 直線 → 双曲線で主軸が回る） |

## 1. 調べた結果（2026-12-03）

### 1.1 今ある部品

| 部品 | 場所 | この計画での使い道 |
|---|---|---|
| 行列の記法と計算（M6） | `web/src/lib/latex.ts`（`pmatrix`・`bmatrix` → `⟦a,b;c,d⟧`、`vmatrix` → `@det`）、`core/src/expand/linalg.rs`（`Mat` の `times`・`det`・`inverse`・`power`。成分が式のまま計算する）、`expand.rs` の `matrix_value(e, params) -> Option<(rows, cols, items)>`・`numbers(items, params)` | 行列の式（`A`・`A B`・`A^{-1}`・`2A`）を数の行列にする入口。新しい計算は要らない |
| 数値の線形代数（M7・#123・#124） | `core/src/linalg.rs` の `Matrix`（`reduce_judged`・`RankHow`（階数を正確に決めたか、特異値で 0 とみなしたか）・`null_space_basis_tol`・`column_space`・`singular_values`（**値だけ**。片側ヤコビ法）・`char_poly`・`eigenvalues`（`Eigenvalue { re, im, mult }`）・`shifted`）、`exact_det`・`det_rounding`、`orthonormalize` | LX0 の解析の材料。特異値分解の $U$・$V$ だけ足す |
| 行列を描く行（M7） | `equation.rs` の `matrix_line`（913 行あたり）: 定義 `A = (…)` は列ベクトルの矢印（`Plot::Arrows`。回転・4 次元では `segments`）、`@det(A)` は平行四辺形・平行六面体と値、`@ker(A)`・`Im(A)` は部分空間、`@eig(A)` は固有値の説明と実数の固有ベクトルの矢印（`eigen`。1143 行あたり） | 止まった絵は今のまま残す。LX3・LX4 の説明の文の書き方（`span_formula`・`subspace_formula`・`det_text`）をそのまま使う |
| 厳密値（文書 8 の LA0・LA1） | `core/src/exact/matrix.rs`・`exact/eigen.rs`。`\det A`・`\operatorname{eig} A`・`\operatorname{diagonalize} A` などの行の右下に厳密な答え | この文書は数値だけ（D5）。厳密な値が欲しい人は今の行を並べて書く |
| 座標系と移行（S36〜S39） | `core/src/coords.rs` の `CoordMap`（`apply`・`apply_line`・`refine_mapped`・`trim_to_domain`）、`lib.rs` の `coord_system(map, names)`（1620 行あたり）・`coord_grid`（612 行あたり）。画面は `types.ts` の `CoordSystem`、`CoordPanel.svelte`（移行のスライダーと ▶）、`App.svelte` の `useMatrixAsCoord`（3112 行あたり。式は `A_{1,1}x+A_{1,2}y` の形）・`setMorph`（3147 行あたり） | LX5 の比べる相手（「行き先の配列」の道）。残す |
| 画面の移行 | `Viewer.ts` の `setMorph`（2080 行あたり。値を 0〜1 に丸める）・`morphed`（2137 行あたり。位置・縁の線・添えの線・穴・印・粗い版を `mixPositions` で混ぜ、面の法線を `vertexNormals` で作り直す）、`coords.ts` の `mixPositions` | LX5 で「行列を掛ける」道を同じ所に足す |
| 写像の行（文書 4 の C0〜C2） | `latex.ts` の `convertLatex`（3503 行あたり。`z\mapsto 式` → `@conformal(式)`、`f\colon x\mapsto …` → 関数の定義）、`equation.rs` の `compile_with` の `@conformal` の枝（717 行あたり）・`Plot::Conformal`、`lib.rs` の `conformal_built`（2444 行あたり）・`conformal_style`、画面は `item.conformal = { polar, lines, morph }`・`setConformalMorph`・`togglePlayConformal`（`App.svelte` 2565〜2610 行）・`ExpressionItem.svelte` の「移行 s」（1230 行あたり）、ほかの式を写す `mapCoord`・`mapOf`・`mapRowsFor`・`mapRequest`（3183〜3225 行）・`coords.ts` の `mapCoordLabel`・`savedMapRow`・`restoredMapCoord` | LX1・LX5 の手本（行の書き方・スライダーと ▶・座標系の一覧に自動で入れる・保存） |
| 1 行から、式の一覧に出ない行を作る仕組み | 積分の図（`types.ts` の `integralOf`・`integralRole`、`latex.ts` の `integralDisplay`） | 今回は使わない（部品が小さいので、行 1 つの結果に全部入れる。2.3） |
| 行列の反復 | `\operatorname{orbit}(A,(1,2),N)`（`expand::matrix_orbit`。README「数列」） | LX8 のサンプルで、べき $A^n$ の段と並べる |
| 数を渡す設定の道 | `#[wasm_bindgen] pub fn conformal_style(…)` などの「次の `plot` の 1 回だけ効く」設定（`plot` の 25 個の引数はテストが位置で渡すので増やさない）。キャッシュの鍵は `plot.worker.ts` の `shapeKey` の `base`（155 行あたり） | `linear_style`（LX1） |
| 使っているビット | `flags` のビット 0〜14（使用中か、ほかの文書が予約済み。`plan-roadmap.md` 2 章） | **この文書はビットを使わない** |
| サンプル | `web/src/lib/samples.ts` の群「ベクトル・行列」（538 行あたり。せん断で円を変形 `A(\cos t,\sin t)`）・「座標系」・「等角写像」 | LX8 の新しい群「線形写像」 |

### 1.2 計算エンジンと画面で確かめた今の動き

`core/tests/` に一時的なテストを置いて確かめた（デバッグ用のビルドなので、時間は書かない）。行列は定義の行で渡し、座標系の式は
今の「座標系として使う」と同じ `(A_(1,1) x + A_(1,2) y, A_(2,1) x + A_(2,2) y, z)`。2D 表示、表示範囲 $[-3, 3]^2$。

| 入れたもの | 結果 |
|---|---|
| 定義 `A = ⟦2,1;1,2⟧`（2D・3D）、`⟦1,0,0;0,2,0;0,0,3⟧` | 「A の定義（列ベクトル）」。矢じりの三角形と軸の線 |
| $A = \begin{pmatrix}2&1\\1&2\end{pmatrix}$ を座標系にして `x^2+y^2=1` | 描ける。移した先は楕円（$A^{-1}$ で戻すと単位円から $7.7 \times 10^{-5}$ 以内。陰関数の曲線の精度） |
| 同じ座標系で `x^2+y^2<1` | 描ける（頂点 104,588）。元の面積 3.1410、移した先の符号つきの面積 **9.4229**（$= 3 \times$。$\det A = 3$） |
| 同じ座標系で `0<x<1, 0<y<1` | 描ける（頂点 49,580）。面積 1.0000 → **3.0000** |
| $\begin{pmatrix}0&1\\1&0\end{pmatrix}$（鏡映）で `x^2+y^2<1` | 符号つきの面積 3.1410 → **−3.1410**（裏返りは三角形の向きで分かる。画面は色を変えていない） |
| $\begin{pmatrix}1&2\\2&4\end{pmatrix}$（階数 1）・零行列で `x^2+y^2<1`・`x^2+y^2=1` | 落ちない。面積 0.0000（直線・点に潰れた形がそのまま返る） |
| $3 \times 3$ の $\begin{pmatrix}2&0&0\\0&1&1\\0&0&1\end{pmatrix}$ を座標系にして `x^2+y^2+z^2=1`・`<1`・単位立方体 | 描ける（頂点 58,712〜75,118）。階数 2 の行列でも落ちない |
| 座標系の式の書き方 | $3 \times 3$ なら `A (x, y, z)`・`A^(-1) (x, y, z)`・`A B (x, y, z)`・`(A B) (x, y, z)`・`@inv(A) (x, y, z)` が**そのまま通る**。$2 \times 2$ の `(A (x, y), z)`・`A (x, y)` と、式の成分 `(A B)_(1,1)` は通らない |
| `@eig(A)`（$\begin{pmatrix}2&1\\1&2\end{pmatrix}$） | 「A の固有値 ／ λ = 1: E(1) = span{(1, −1)}、… ／ λ = 3: E(3) = span{(1, 1)}、…」と矢印 2 本 |
| `@eig` の $\begin{pmatrix}0&-1\\1&0\end{pmatrix}$ | 「λ = ±i（実数でないので固有空間は描かない）」。図形なし |
| `@eig` の $\begin{pmatrix}1&1\\0&1\end{pmatrix}$ | 「λ = 1（2 重）: …（固有空間は 1 次元で、重複度より小さい。対角化できない）」 |
| `@ker`・`@im` の $\begin{pmatrix}1&2\\2&4\end{pmatrix}$ | 「ker A = span{(2, −1)}、…（1 次元。直線）」「Im A = span{(1, 2)}、…」 |
| `@det(A)` | 「det = 3（列ベクトルが張る平行四辺形。面積は \|det\|）」 |
| `A^(-1)`・`A A`・`A^(T) A` だけの行 | 「行列の列ベクトル」（計算した行列の列ベクトル）。階数 1 の `A^(-1)` はエラー |
| `@svd(A)` | エラー（無い）。`Matrix::singular_values` は $[3, 1]$ を返す |
| `coord_grid`（6 等分） | 元の位置と移した先が 910 点ずつ |
| `latex.ts`: `\vec{x}\mapsto A\vec{x}`・`\mathbf{x}\mapsto A\mathbf{x}`・`\left(x,y\right)\mapsto A\left(x,y\right)` | 「\mapsto はまだ使えません」（**空いている書き方**） |
| `latex.ts`: `x\mapsto Ax` | 「写像の行は z ↦ f(z) の形で書いてください」 |
| `latex.ts`: `z\mapsto z^2`・`T\colon\vec{x}\mapsto A\vec{x}` | `@conformal(z^(2))`・「\colon はまだ使えません」 |

**分かったこと**

- 写す・潰す・裏返すは、今の座標系の道で数まで合う。新しく要るのは見せ方と数の表示
- ただし今の道は、(1) 行列の定義 → ⚙ のボタン → 図形の式を書く → その式の ⚙ で座標系を選ぶ → 座標系の設定を開いてスライダー、と手数が多い。
  (2) 単位正方形 1 つに頂点が約 5 万個（不等式の領域のメッシュ）。(3) 行列の成分を変えるたびに、写される式を全部計算し直す

### 1.3 無いもの

- 1 行で出る線形写像の図（格子・単位正方形・単位円・基底）と、その行の移行のスライダー・▶
- 今の $s$ での行列式（面積の倍率）・裏返りの色・途中で潰れる所の表示
- 動きの中の固有ベクトル（線の上にとどまる向き）、特異値分解（$U$・$V$）と楕円の軸
- 潰れる向き（核）と残る所（像）を、動きの中で見せること
- 合成を段に分けて順に写すこと

## 2. 全体の決めごと

### 2.1 書き方と行の種類

- 線形写像の行は `\vec{x}\mapsto A\vec{x}`（D1）。`latex.ts` が `@linear(A)` に直し、計算エンジンは新しい `Plot::Linear` にする。
  右辺の行列は式でよい（`AB`・`A^{-1}A`・`2A`・`\begin{pmatrix}…\end{pmatrix}` をじかに）。成分は数とパラメータだけ（座標・媒介変数があればエラー。`@ker` と同じ決まり）
- 行列の定義の行 `A = (…)` は今のまま（列ベクトルの矢印）。線形写像の行は別の行で、定義の行の ⚙ のボタンから 1 回で足せる
- 大きさは $2 \times 2$・$3 \times 3$（LX6 で $3 \times 2$・$2 \times 3$）。それ以外は「線形写像の図は 2×2・3×3 の行列で描けます（今は 2×4）」
- $x, y, z$ をそのまま表示しているときだけ描く（表示する軸を替えた・回転がある・4 次元以上・複素数の座標のときは、説明に
  「線形写像の図は、x, y, z を表示しているときに描けます」。`Plot::Arrows` と同じ条件。`equation.rs` 1097 行あたり）

### 2.2 動きは「鍵の行列」で持つ

- 行列を $3 \times 3$ の**鍵** $K$ にそろえる。$2 \times 2$ の $A$ は $K = \begin{pmatrix}A & 0\\ 0 & 1\end{pmatrix}$（$z$ はそのまま。2D 表示でも 3D 表示でも同じ）
- 段が 1 つのとき: $K_0 = I$、$K_1 = K$。画面は $s \in [0, 1]$ で $K(s) = (1-s)K_0 + sK_1$ を、部品と写される式の頂点に掛ける
- 合成（LX7）: 右の因子から順に $M_1, M_2, \dots, M_k$ として $K_j = M_j \cdots M_1$。$s \in [0, k]$、$j = \lfloor s\rfloor$、$\tau = s - j$ で
  $K(s) = (1-\tau)K_j + \tau K_{j+1} = \bigl((1-\tau)I + \tau M_{j+1}\bigr)K_j$
- 計算エンジンは鍵（数 $9k$ 個）と、動かす前の部品を返すだけ。$s$ を動かしても計算し直さない（今の移行と同じ）
- 今の「行き先の配列」（`target`）の道は残す（等角写像・用意した座標系・M7 の「座標系として使う」）。同じ行列なら 2 つの道が同じ絵になることを、LX5 のテストで確かめる
  （`target` の道はまっすぐだけ。比べるのは $s = 1$ の絵か、動かし方を「まっすぐ」にしたとき）
- **この形が合わなければ**（`Viewer.ts` の作りと合わないなど）、`target` の道に戻してよい: `compile_coord_map` に `@linear(…)` の枝を足し（`@conformal` の枝と同じ形。`equation.rs` 2823 行あたり）、
  計算エンジンが $A\mathbf q$ を `target` に入れる。そのときは、成分を変えるたびに写される式を計算し直すこと・合成の途中の段に配列がもう 1 組要ることを、0 章に書く

**段の動かし方は 2 つ**（D2。LX9）。段ごと（因子 $M = M_{j+1}$ ごと）に選ぶ。

- **まっすぐ**: $P(\tau) = (1-\tau)I + \tau M$、$K(s) = P(\tau)K_j$（上の式）。どの行列でも使える
- **回転として**（$\det M > 0$ のときだけ）: 極分解 $M = QS$（$Q$ は回転 $\det Q = 1$、$S$ は対称で正定値）。特異値分解 $M = U\Sigma V^\top$ から $Q = UV^\top$、$S = V\Sigma V^\top$。
  $P(\tau) = R(\tau\theta)\bigl((1-\tau)I + \tau S\bigr)$、$K(s) = P(\tau)K_j$。$R(\varphi)$ は $Q$ の回転を角度 $\varphi$ にしたもの（2D は $\theta = \operatorname{atan2}(q_{21}, q_{11}) \in (-\pi, \pi]$、
  3D は $Q$ の軸と角 $\theta \in [0, \pi]$ でロドリゲスの式）。$\tau = 1$ で $P = QS = M$ なので、段の終わりの鍵 $K_{j+1}$ はまっすぐと同じ
- **既定は「自動」**: $\det M > 0$ で、$M$ に**実数でない固有値か負の実数の固有値**がある（＝回転を含む。回転・回転と拡大・$-I$・$\operatorname{diag}(-1,-2)$ など）なら回転として、
  ほか（固有値が全部正の実数: 対称で正定値・正の対角・せん断など）はまっすぐ。$\det M \le 0$ はいつもまっすぐ（回転として、は選べない）
- 選んだ道は画面が持つ（⚙「動かし方」）。計算エンジンは段ごとに極分解の数（$\theta$・軸・$S$）を返しておくので、切り替えても計算し直さない

**使う式**（完了の条件の正解は、ここから出す）

- **回転として** の道: $\det K(s) = \det\bigl((1-\tau)I + \tau S\bigr)\det K_j = \prod_i (1 - \tau + \tau\sigma_i)\det K_j$（$\sigma_i > 0$ は $M$ の特異値）なので、**途中で潰れない**。
  回転（$S = I$）なら $P(\tau) = R(\tau\theta)$ で、**縮まずに回る**（90° も $-I$ の 180° も）。対称で正定値の $M$ は $Q = I$ なので、2 つの道は同じ絵。
  この道では固有ベクトルの直線は途中では保たれない（最後に重なる）。下の固有ベクトル・潰れる $s$ の式は**まっすぐの道のもの**
- $A$ の固有値を $\lambda_i$ とすると、$K(s) = (1-s)I + sA$ の固有値は $1 - s + s\lambda_i$ で、固有ベクトルは $A$ と同じ。だから
  **実数の固有ベクトルの向きの直線は、動きの間ずっと自分の上にとどまる**
- $\det K(s) = \prod_i (1 - s + s\lambda_i)$。$2 \times 2$ なら $(1-s)^2 + s(1-s)\operatorname{tr}A + s^2\det A$
- 途中で潰れる（$\det K(s) = 0$）のは、$A$ に**負の実数の固有値** $\lambda$ があるときで、$s^\ast = \dfrac{1}{1 - \lambda} \in (0, 1)$。$\lambda = 0$ なら $s^\ast = 1$。
  $2 \times 2$ で $\det A < 0$ なら固有値は正と負の実数なので、**裏返る前に必ず 1 度潰れる**（$\det > 0$ の行列と $\det < 0$ の行列は、潰れずにはつなげない）
- 実数でない固有値 $\lambda = re^{\pm i\theta}$ の組は $\lvert 1 - s + s\lambda\rvert^2 > 0$ なので潰れない。回転（$r = 1$）なら $\det K(s) = 1 - 2s(1-s)(1 - \cos\theta)$ で、
  $s = \tfrac12$ のとき最小の $\cos^2\tfrac\theta2$（90° の回転は途中で面積が半分まで縮む）
- 面の法線は、余因子行列 $\operatorname{cof}K = (\det K)\,K^{-\top}$ で $\mathbf n' \parallel (\operatorname{cof}K)\,\mathbf n$。$\det K < 0$ なら三角形の回る向きも法線も一緒に反転するので、表裏の関係は保たれる
- 特異値分解 $A = U\Sigma V^\top$: 単位円（球）の像は、半軸が $\sigma_i\mathbf u_i$ の楕円（楕円体）。$A\mathbf v_i = \sigma_i\mathbf u_i$、$\lvert\det A\rvert = \prod\sigma_i$

### 2.3 図の部品と役

計算エンジンは部品を全部返し、画面が ⚙ のチェックで出し入れする（チェックを変えても計算し直さない。部品は全部で数千点まで）。
部品には「役」と「形」があり、画面は役ごとに色と太さを決める（D12）。

| 役 | 中身（動かす前） | 形 | 既定 | 足すステップ |
|---|---|---|---|---|
| 格子（2 つの族） | $x$ 一定・$y$ 一定の直線。間隔は表示の方眼と同じ、範囲は表示範囲の $f$ 倍（D6） | 線（1 本 2 点） | 出す | LX1 |
| 単位正方形 | $(0,0), (1,0), (1,1), (0,1)$。塗りと縁 | 三角形 2 枚と線 | 出す | LX1（裏返りの色は LX2） |
| 単位円 | 半径 1 の円（128 点） | 折れ線 | 出す | LX1 |
| 基底 | $\mathbf e_1, \mathbf e_2$（原点からの線分と先の点）。行き先は列ベクトル | 線と点 | 出す | LX1 |
| 向きの分かる図形 | 単位正方形の中の「F」の字（裏返ると鏡文字になる） | 折れ線 | 出さない | LX2 |
| 固有ベクトル | 実数の固有値ごとに、原点を通る直線と、その上の長さ 1 の点（行き先は $\lambda$ 倍） | 線と点 | 出さない（D3） | LX3 |
| 特異値の軸 | $\mathbf v_1, \mathbf v_2$（単位円の上の直交する 2 本。行き先は楕円の半軸 $\sigma_i\mathbf u_i$） | 線と点 | 出さない（D3） | LX3 |
| 核 | $\ker A$ の向きの直線（原点を通る 1 本と、平行な線の族。どの線も 1 点に潰れる） | 線 | 階数が落ちたら出す | LX4 |
| 像 | $\operatorname{Im}A$ の直線（**動かさない**。行き先の側に置く） | 線 | 階数が落ちたら出す | LX4 |
| 3D の部品 | 床の格子・単位立方体の辺・単位球の円・$\mathbf e_3$（D8） | 線 | 出す | LX6 |

- 部品は線と点が中心で、塗るのは 2D の単位正方形だけ。陰の付いた面（楕円体など）が欲しいときは、ふつうの式を写す（LX5）
- 部品の頂点は「動かす前の位置」だけを返す。行き先は $K(s)$ を掛けて作る。「動かさない」印の付いた部品（像の線）は掛けない

### 2.4 数の出し方と、言い切り方

- 式の下の 1 行（文書 13 の目安と同じ: 結果は図の上か、式の下の 1〜2 行。別の窓は作らない）:
  **動く部分**（画面が $s$ から計算。LX2）「$s = 0.50$: $\det K(s) = 1.75$（面積 1.75 倍）」と、**止まった部分**（計算エンジンが 1 回作る文）
  「$\det A = 3$ · 階数 2（単射・全射）· 対称（直交する向きへ 3 倍と 1 倍）」
- 数値で決める判定は、今の行列の行と同じ言い切り方にする（`equation.rs` の `det_text`・`rank_note`。#123・#124）:
  成分が有限桁の小数なら行列式・階数は正確（「=」）、そうでなく丸め誤差の見積もりより小さい行列式は「≈ 0」、
  丸め誤差より大きい特異値を 0 とみなした階数（`RankHow::Approx`）は「≈」と基準を書く
- 固有値・特異値は数値（有効 6 桁）。厳密な形（$\frac{1\pm\sqrt5}{2}$ など）は出さない（文書 8 の LA1 の行 `\operatorname{eig} A` を並べて書けば、右下に出る。D5）

### 2.5 2D・3D

| 行列 | 2D 表示 | 3D 表示 |
|---|---|---|
| $2 \times 2$ | 平面の図（主な使い方） | 縦 0 の平面に同じ図。写される式は $z$ をそのまま（$z = x^2 + y^2$ を写すと、せん断された放物面） |
| $3 \times 3$（LX6） | 図形なし。説明に「3×3 の線形写像は 3D 表示で描きます」 | 床の格子・単位立方体・単位球・基底 3 本 |
| $3 \times 2$・$2 \times 3$（LX6） | 図形なし（同じ説明） | $3 \times 2$: 平面を空間の中へ。$2 \times 3$: 空間を床の平面へ |

### 2.6 実装の土台（全体の作り）

**新しいファイル**

| ファイル | 中身 |
|---|---|
| `core/src/linear_map.rs` | 行列の式 → 鍵（LX0・LX7）、解析（行列式・階数・種類・固有・特異値・潰れる $s$。LX0）、部品（LX1〜LX4・LX6） |
| `core/tests/linear_map.rs` | 物差し |
| `web/src/lib/linearKeys.ts`・`linearKeys.test.ts` | 鍵の補間・頂点に掛ける・行列式・余因子（three.js を使わない純粋な関数。LX1・LX5） |
| `web/src/lib/linearText.ts`・`linearText.test.ts` | 式の下の文（`topologyText.ts` と同じ形。LX2） |
| `web/src/lib/linearLayer.ts` | 部品を描く層（線・点・2D の塗り。役ごとの色。LX1） |

**データの形（下書き）**

```rust
// core/src/linalg.rs に足す
pub struct Svd { pub u: Matrix /* m×m */, pub s: Vec<f64> /* 大きい順。min(m, n) 個 */, pub v: Matrix /* n×n */ }
impl Matrix { pub fn svd(&self) -> Svd; } // 今の singular_values と同じ片側ヤコビ法で、回した回転を V にためる

// core/src/linear_map.rs
pub type Key = [f64; 9]; // 3×3 を行ごと。2×2 は左上に入れ、右下は 1
pub struct LinearMap {
    pub rows: usize, pub cols: usize, // 元の行列の大きさ（2 か 3）
    pub factors: Vec<Matrix>,         // 写す順（右の因子から）。段が 1 つなら 1 個
    pub keys: Vec<Key>,               // K_1 … K_k（K_0 = I は入れない）
    pub turns: Vec<Option<Turn>>,     // 段ごとの「回転として」の数（D2。LX9）。det ≤ 0 なら None
    pub label: String,                // 説明に出す名前（「A」「A B」）
}
pub struct Turn { pub angle: f64, pub axis: [f64; 3] /* 2D は (0,0,1) */, pub stretch: Key /* S */, pub auto: bool /* 自動で回転として動かすか */ }
pub struct EigenDir { pub re: f64, pub im: f64, pub mult: usize, pub vectors: Vec<[f64; 3]> } // vectors は実数の固有値だけ
pub enum Kind { Zero, Identity, Scale(f64), Rotation(f64), Reflection(f64), RotationScale(f64, f64), Axes, Shear, Projection { orthogonal: bool }, Symmetric, RankOne, General }
pub struct Analysis {
    pub det: Option<f64>,             // 正方のときだけ
    pub rank: usize, pub rank_how: RankHow,
    pub kind: Kind,
    pub eigen: Vec<EigenDir>,
    pub svd: Svd,
    pub kernel: Vec<[f64; 3]>, pub image: Vec<[f64; 3]>, // 正規直交の基底
    pub collapse: Vec<f64>,           // 途中で潰れる s（段をまたいで小さい順）
}
#[repr(u8)] pub enum Role { GridU, GridV, Square, Circle, Basis1, Basis2, Basis3, Mark, Eigen, Singular, Kernel, Image, Cube, Sphere }
#[repr(u8)] pub enum Shape { Lines /* 2 点ずつ */, Strip /* 折れ線。NaN で切る */, Fill /* 3 点ずつ */, Tips /* 点 */ }
pub struct Part { pub role: Role, pub shape: Shape, pub fixed: bool /* 動かさない */, pub points: Vec<f32> }

pub fn from_expr(e: &Expr, params: &Params, staged: bool) -> Result<LinearMap, String>;
pub fn analyze(m: &Matrix) -> Analysis;                    // 合成では、全部掛けた行列を渡す
pub fn key_at(keys: &[Key], s: f64) -> Key;
pub fn det_at(keys: &[Key], s: f64) -> f64;
pub fn parts(map: &LinearMap, a: &Analysis, dom: Domain, step: f64, flat: bool) -> Vec<Part>;
pub fn texts(map: &LinearMap, a: &Analysis) -> Texts;      // 種類・行列式と階数・固有値・特異値の文

// core/src/lib.rs
#[wasm_bindgen] pub fn linear_style(step: f64, staged: bool); // 次の plot の 1 回だけ。格子の間隔（0 なら 1）と「順に写す」
// MeshResult に足す（raster_info・take_raster と同じ形）
//   linear_keys() -> Vec<f64>        [n（2 か 3）, k, K_1 の 9 個, …, K_k の 9 個]。線形写像の行でなければ空
//   linear_collapse() -> Vec<f64>    まっすぐの道で潰れる s（回転として動かす段の分は画面が除く）
//   linear_turns() -> Vec<f64>       段ごとに 15 個 [有無, 自動, 角, 軸 3 個, S の 9 個]（LX9）
//   linear_part_index() -> Vec<u32>  部品ごとに [役, 形, 動かさないか, 始まり, 点の数]
//   take_linear_points() -> Vec<f32> 全部の部品の点（3 つずつ）
//   linear_texts() -> String         文を \n で区切ったもの（種類／行列式と階数／固有値／特異値）
```

```ts
// web/src/lib/linearKeys.ts
export interface Keys { n: 2 | 3; k: number; m: Float64Array; turns?: Float64Array; path?: 'auto' | 'straight' | 'turn' } // m は 9k 個、turns は 15k 個（LX9）
export function keyAt(keys: Keys, s: number): Float64Array        // 9 個。s は 0〜k に丸める。段ごとに path と turns で、まっすぐか回転として（2.2）
export function applyKey(q: Float32Array, K: ArrayLike<number>): Float32Array // NaN（線の切れ目）はそのまま
export function det3(K: ArrayLike<number>): number
export function cofactor(K: ArrayLike<number>): Float64Array
export function moveNormals(n: Float32Array, K: ArrayLike<number>): Float32Array | null // 潰れていたら null

// web/src/lib/types.ts
//   MeshData.linear?: { keys: Keys; collapse: number[]; parts: { role: number; shape: number; fixed: boolean; start: number; count: number }[]; points: Float32Array; texts: string[] }
//   PlotItem.linear?: { morph?: number /* 無ければ段の数（最後まで写した絵） */; path?: 'auto' | 'straight' | 'turn' /* 無ければ auto。LX9 */; hide?: number /* 出さない役のビット */; show?: number /* 既定で出さない役のうち出すもの */; staged?: boolean }
//   PlotRequest.linear?: { step: number; staged: boolean }
```

**画面までの道**

1. `latex.ts` の `convertLatex`: `\vec{x}\mapsto A\vec{x}` → `@linear(A)`（LX1 の 1）
2. `parser.rs`: `linear` を関数の言葉に足す（363 行あたりの `OpKind::Func` の並び）。`equation.rs` の `compile_with` の `match head.trim()`（717 行あたり）に
   `"@linear" => return linear_line(source, params, space)`。`linear_line` は `Expr::Op { op: "linear", args }` を `linear_map::from_expr` に渡して `Plot::Linear(Box<LinearMap>)`
3. `lib.rs` の `build`: `Plot::Linear` → `linear_built`（`conformal_built` の隣）。`Built` に `linear: Option<LinearOut>`（鍵・潰れる $s$・部品・文）。本体のメッシュは空、`curve: true`
4. `MeshResult` のフィールドと getter（上）。`plot.worker.ts` が `MeshData.linear` に詰め、`req.linear` を `shapeKey` の `base` に足す。`plot` の前に `linear_style` を呼ぶ（`conformal_style` の呼び出しの隣。425 行あたり）
5. `Viewer.ts`: `setPlot` で `mesh.linear` があれば `linearLayer.ts` の層を作る（`setCoordGrid`・`setExtras` と同じく、式の図形とは別に置く）。`setMorph(id, s)` で層の頂点を $K(s)$ で作り直す
6. `App.svelte`・`ExpressionItem.svelte`: 行の下に「移行 s」のスライダーと ▶（写像の行の `.integral-sweep` と同じ見た目）、⚙ に部品のチェック。`persist.ts` に `linear`

## 3. 決めたこと（2026-12-03。D2 以外は全部おすすめの案で決まった。D2 は利用者が別の案（見栄えを優先）に決めた）

| # | 内容 | おすすめ | 理由・ほかの案 | 決定（2026-12-03） |
|---|---|---|---|---|
| D1 | 線形写像の図の書き方 | **新しい行 `\vec{x}\mapsto A\vec{x}`**（`\mathbf{x}\mapsto A\mathbf{x}`・`\left(x,y\right)\mapsto A\left(x,y\right)` も同じ）。行列の定義の行の ⚙ に「線形写像の図を足す」ボタン（この行を 1 つ下に足す） | 文書 4 の `z\mapsto f(z)`、文書 13 の `x\mapsto x^2` と同じ形。合成・逆行列を `\vec{x}\mapsto AB\vec{x}`・`A^{-1}A` と式で書ける。定義の行の今の絵（列ベクトル）を変えない。今は「\mapsto はまだ使えません」なので空いている（1.2）。ほかの案: 定義の行の ⚙ のチェックだけ（書くものは減るが、合成の入口が別に要る） | おすすめどおり |
| D2 | $I$ から $A$ への道 | **まっすぐ $(1-s)I + sA$ だけ**（2026-12-03 の会話のとおり） | 点がまっすぐ動くので分かりやすく、固有ベクトルの直線が動きの間ずっと保たれる（2.2）。欠点: 回転は途中で縮み、180° の回転（$-I$）は $s = \tfrac12$ で 1 点に潰れる。説明と README に書く。ほかの案: 「伸ばしてから回す」（極分解 $A = QS$ の 2 段。回転の段は角度で補間）は、後の候補（7 章） | **別の案: 見栄えを優先して、回転として動かす道を最初から入れる**（LX9。LX1 の直後）。段ごとに「まっすぐ $(1-s)I + sA$」と「回転として」（$\det A > 0$ のときだけ。極分解 $A = QS$ で $Q$ を角度で回し、$S$ をまっすぐ伸ばす。2.2）。⚙「動かし方」は **自動（既定）／まっすぐ／回転として**。自動は、$A$ に実数でない固有値か負の実数の固有値がある（回転を含む）なら回転として、ほか（固有値が全部正の実数）はまっすぐ。$\det A \le 0$ では「回転として」は選べず、理由を説明に出す。理由: 回転・$-I$ が途中で縮む・潰れるのは見た目が悪い（利用者の方針は見栄え優先）。固有値が全部正の実数の行列（対称・せん断）はまっすぐのほうが固有ベクトルの直線が保たれ、対称で正定値なら 2 つの道は同じ絵。$\exp(s\log A)$ は採らない（負の実数の固有値が奇数個の $\operatorname{diag}(-1,-2)$ には実数の対数が無く、$-I$ の対数は 1 つに決まらない。極分解は $\det A > 0$ ならいつも決まる） |
| D3 | 既定で出す部品 | **格子・単位正方形・単位円・基底**。階数が落ちたら**核と像を自動で**。固有ベクトル・特異値の軸・F の字は ⚙ のチェック（サンプルではオンにしておく） | 全部出すと線が多すぎて読めない。チェックは計算し直さないので、切り替えは軽い | おすすめどおり |
| D4 | 裏返りの見せ方 | $\det K(s) < 0$ の間、**単位正方形の塗りを別の色（式の色の補色）に**し、式の下に「裏返し」。基底の色（$\mathbf e_1$ から $\mathbf e_2$ へ回る向きが逆になる）でも分かる。F の字は ⚙ | 正方形と円は左右対称なので、形だけでは裏返りが見えない。色と文の 2 つで伝える | おすすめどおり |
| D5 | 式の下に出す数 | 動く 1 行（今の $s$ の $\det K(s)$・面積の倍率・裏返し・潰れている）と、止まった 1 行（$\det A$・階数と単射／全射・種類の名前）。固有値・特異値の文は、そのチェックがオンのときだけ足す。**数値だけ**（厳密値は出さない） | 文書 13 の「図の上か、式の下の 1〜2 行」の目安。厳密値は `\det A`・`\operatorname{eig} A` の行の右下にもうある（LA0・LA1） | おすすめどおり |
| D6 | 格子の間隔と範囲 | 間隔は**表示の方眼と同じ**（$s = 0$ で背景の方眼に重なる）。範囲は表示範囲の $f$ 倍、$f = \min\bigl(8, \max(1, 1/\sigma_{\min})\bigr)$。族ごとに 200 本を超えたら間隔を 2 倍にする | 縮む写像（$\tfrac12 I$ など）でも、写した後の格子が画面を埋める。背景の方眼（動かない）と比べられる | おすすめどおり。2026-12-15 の区切りの直し（組 B）: $f$ は最後の $A$ でなく**移行の道の全体**で決める（まっすぐの道で途中に縮む回転 $b = 2.6$ の $s = 0.5$ で、格子が画面の中ほどだけだった）。段ごとにまっすぐと回転として（LX9）の**両方**を調べて大きいほう（⚙「動かし方」の切り替えは計算し直さないため）。正方の行列は、表示範囲の角を $K(s)^{-1}$ で戻した点が格子の箱に入る最小の倍率（$1/\sigma_{\min}$ だけでは、横長の画面を 90° 近く回すときと、表示範囲の中心が原点でないときに足りない）。正方でない行列は道の上の $1/\sigma_{\min}$。まっすぐの道で潰れる所を通る・階数が落ちるなら 0 で割らず上限 8（8 倍なら幅 20 ほどの表示範囲と間隔 1 で族ごとに 161 本と 200 本に収まり、$s = 0$ の格子が方眼に重なる）。回転として動かす道では要る範囲より広くなるが、画面の外の線が増えるだけ（`linear_map::grid_factor`） |
| D7 | ほかの式を写す入口 | 線形写像の行があると、式の ⚙「座標系」の一覧に**「線形写像: x ↦ A x」が自動で入る**（文書 4 の D4 と同じ）。移行の値は行と共有。M7 の「この行列を座標系として使う」は**残す** | 残すのは、保存したデータと、座標系の式を自分で直したい人のため。README では新しい入口を先に書く | おすすめどおり |
| D8 | 3D の既定の部品 | **床（$z = 0$）の格子・単位立方体の辺・単位球の円（3 つの大円と緯線 4 本）・基底 3 本**。面は塗らない。⚙ で 3 つの座標平面の格子 | 空間いっぱいの格子は線が重なって読めない。陰の付いた楕円体は `x^2+y^2+z^2=1` を写せば出る（LX5） | おすすめどおり |
| D9 | 正方でない行列 | **$3 \times 2$・$2 \times 3$ を入れる**（LX6 の後半。重ければ LX6 を 2 つの PR に分ける） | 「空間を平面へ潰す（核は直線）」「平面を空間の中へ入れる（像は平面）」は、核と像の例としていちばん分かりやすい。鍵の行列に 0 を入れるだけで同じ仕組みに乗る | おすすめどおり |
| D10 | 合成と逆行列の書き方 | **積の因子ごとに 1 段**（右の因子から。`\vec{x}\mapsto AB\vec{x}` は $B$、次に $A$）。スライダーは $s \in [0, k]$、▶ は段の境で少し止まる。⚙ の「順に写す」を外すと 1 段。べき $A^n$（$2 \le n \le 6$）は $n$ 段。逆行列は `\vec{x}\mapsto A^{-1}A\vec{x}`（行って戻る）。「戻す」専用のボタンは作らない | 「$AB$ は $B$ が先」と $AB \ne BA$ が、書いた式のまま見える。戻すだけならスライダーを 0 へ引けばよい | おすすめどおり |
| D11 | 実数でない固有値の見せ方 | 説明に「固有値 $re^{\pm i\theta}$: 回転 $\theta$ と $r$ 倍（実数の固有ベクトルは無い）」。図には足さない。$3 \times 3$ で実数の固有値が 1 つなら、その直線を「回る軸」として描く | 線を足さなくても、基底と格子の動きで回転は見える | おすすめどおり |
| D12 | 色 | 格子と単位円は式の色（格子の 2 つ目の族は明るく。写像の行と同じ）、単位正方形は式の色の薄い塗り。基底は決まった色（$\mathbf e_1$ 赤 `#c74440`・$\mathbf e_2$ 青 `#2d70b3`・$\mathbf e_3$ 緑 `#388c46`）、固有ベクトルは紫 `#6042a6`、特異値の軸は橙 `#fa7e19`、核は灰色の破線、像は黒（暗い画面では白）の太線 | 役が色と線の種類の両方で分かるようにする（色だけに頼らない）。色は式の色の表（`App.svelte` の `PALETTE`）にある色 | おすすめどおり |

## 4. ステップの一覧

| # | 内容 | 前提 | 大きさ | 担当 |
|---|---|---|---|---|
| LX0 | 数値の土台（鍵の行列・特異値分解・種類の名前・潰れる $s$） | — | 中 | B |
| LX1 | 写像の行 `\vec{x}\mapsto A\vec{x}` と基本の図（格子・単位正方形・単位円・基底。移行と ▶） | LX0 | 大 | B |
| LX2 | 行列式: 面積の倍率・裏返りの色・途中で潰れる所 | LX1、LX9 | 小〜中 | B |
| LX3 | 固有ベクトルと特異値の軸 | LX1 | 中 | B |
| LX4 | 階数が落ちると潰れる: 核と像 | LX1 | 中 | B |
| LX5 | ほかの式を写す（座標系の一覧に入れる。行列は画面が掛ける） | LX1 | 中 | B |
| LX6 | 3D（$3 \times 3$）と、正方でない行列（$3 \times 2$・$2 \times 3$） | LX1（LX2〜LX4 の済んだ分を 3D にも） | 中〜大 | B |
| LX7 | 合成と逆行列（順に写す） | LX1、LX5 | 中 | B |
| LX8 | サンプル（群「線形写像」）・README | 済んだステップ | 小 | C |
| LX9 | 回転として動かす道（極分解。⚙「動かし方」。D2。番号は後から足したため。順番は LX1 の直後） | LX1 | 小〜中 | B |
| LX10 | 2 次形式 $\mathbf x^\top A\mathbf x = c$（書き方の読み分け・主軸・楕円／双曲線の文。2D と 3D） | LX3 | 中 | B |

**おすすめの順番**: LX0 → LX1 → LX9 → LX2 → LX5 → LX3 → LX4 → LX7 → LX6 → LX8。

- LX1 までで「1 行で図が出て動く」。LX9 をすぐ後にするのは、回転の行列が最初から縮まずに回るように（D2。見栄え優先）と、LX2 の文（潰れる所・面積の倍率）を 2 つの道の両方で一度に作るため。LX2 は小さく、裏返りと面積の話がすぐ使える
- LX5 を早めにする（自分の図形を写せると、使い道が一気に広がる。LX7 の前提でもある）
- LX6（3D）は最後のほう。2D で部品と文が固まってから、同じ形で 3D に広げる
- 段階 A のステップは無い（新しいアルゴリズムは特異値分解の $U$・$V$ だけで、正解と比べられる）

## 5. ステップごとの指示書

共通の決まり: コメントと README は日本語。`core/` で `cargo test --release`、`web/` で `npm test` と `npm run check` が通ること。
テストのエラーの中身は WASM 以外では読めない（`JsError` を作るとパニックする）ので、計算エンジンの内側の関数（`Result<_, String>` を返すもの）を
テストから呼ぶか、`std::panic::catch_unwind` で成功・失敗を見る。新しい記法は `latex.ts` が構造を写すだけで、意味は計算エンジンで決める。
新しい `*.test.ts` は `web/src/lib/` に置くだけで `npm test` に入る（`web/scripts/test.mjs`。2026-12-03 から一覧に足さない）。

### LX0: 数値の土台

- **担当**: B（理由: 定型の数値計算だが、特異値が重なる・階数が落ちる・固有値が実数と複素数の境にある、という端の場合を落としやすい）
- **目的**: 行列の式から鍵を作り、図と文に要る数（行列式・階数・種類・固有・特異値・潰れる $s$）を 1 か所で求める。図はまだ描かない
- **触るファイル**: `core/src/linalg.rs`（`svd`）、`core/src/linear_map.rs`（新規）、`core/src/lib.rs`（`pub mod linear_map`）、`core/tests/linear_map.rs`（新規）
- **やること**
  1. `Matrix::svd`: 今の `singular_values`（片側ヤコビ法）を、回転を $V$ にためる形にする。$\sigma_i > 0$ の列は $\mathbf u_i = A\mathbf v_i/\sigma_i$、残りの $\mathbf u$ は
     `orthonormalize` で直交する向きを足して埋める。大きい順に並べ替える。`singular_values` は `svd().s` を返すだけにしてよい（今のテストが通ること）
  2. `from_expr`: 式を `expand::matrix_value` と `expand::numbers` で数の行列にする（`matrix_line` の `numeric` と同じ。使った名前は `note_names` で報告されるので、
     成分のスライダーを動かすと行が描き直される）。大きさ・成分の誤りは 2.1 の文。`staged` のときの因子への分け方は LX7（LX0 では因子 1 つ）
  3. `analyze`: 行列式（`exact_det` があれば正確な値）、階数（`reduce_judged`）、核と像（`null_basis_of`・`pivot_columns_of` を `orthonormalize`）、
     固有値（`eigenvalues`）と実数の固有値の固有ベクトル（`shifted(λ).null_space_basis_tol(1e-7)`。`equation.rs` の `eigen` と同じ決まり）、`svd`
  4. 潰れる $s$: 段 $j$ の因子 $M$ の実数の固有値 $\lambda \le 0$ ごとに $s^\ast = j - 1 + \dfrac{1}{1 - \lambda}$。$10^{-9}$ 以内の重なりは 1 つにまとめる
  5. 種類の名前（$2 \times 2$。許す誤差は成分の最大の絶対値 $\times 10^{-9}$。上から順に当てはめる）

     | 条件 | 名前（説明に出す文） | 例 |
     |---|---|---|
     | 全部 0 | 零写像（全部が原点へ） | $\begin{pmatrix}0&0\\0&0\end{pmatrix}$ |
     | $A = I$ | 恒等写像（動かない） | |
     | $A = kI$ | $k$ 倍の拡大（$k < 0$ なら「180° の回転と $\lvert k\rvert$ 倍」） | $2I$ |
     | $A^\top A = I$、$\det = 1$ | 回転 $\theta$（$\theta = \operatorname{atan2}(a_{21}, a_{11})$。度で） | $\begin{pmatrix}0&-1\\1&0\end{pmatrix}$ → 回転 90° |
     | $A^\top A = I$、$\det = -1$ | 鏡映（向き $\tfrac12\operatorname{atan2}(a_{21}, a_{11})$ の直線について） | $\begin{pmatrix}0&1\\1&0\end{pmatrix}$ → 直線 $y = x$ |
     | $a_{11} = a_{22}$、$a_{12} = -a_{21} \ne 0$ | 回転 $\theta$ と $r$ 倍 | $\begin{pmatrix}0&-2\\2&0\end{pmatrix}$ → 90° と 2 倍 |
     | 階数 1、$A^2 = A$ | 射影（対称なら「直交射影」） | $\begin{pmatrix}1&0\\0&0\end{pmatrix}$ → $x$ 軸への直交射影 |
     | 階数 1 | 階数 1（平面が直線に潰れる） | $\begin{pmatrix}1&2\\2&4\end{pmatrix}$ |
     | 対角 | 軸の向きへ $a_{11}$ 倍と $a_{22}$ 倍 | $\begin{pmatrix}2&0\\0&3\end{pmatrix}$ |
     | $(A - I)^2 = 0$ | せん断 | $\begin{pmatrix}1&1\\0&1\end{pmatrix}$ |
     | 対称 | 直交する 2 つの向きへ $\lambda_1$ 倍と $\lambda_2$ 倍（向きも書く） | $\begin{pmatrix}2&1\\1&2\end{pmatrix}$ → $(1, 1)$ へ 3 倍、$(1, -1)$ へ 1 倍 |
     | そのほか | 名前なし（文を出さない） | |

     $3 \times 3$ は、零・恒等・$k$ 倍・回転（$A^\top A = I$、$\det = 1$。軸と角）・鏡映・対角・対称・階数ごと、だけ
- **実装の土台**: 2.6 の `Svd`・`LinearMap`・`Analysis`・`Kind`。`texts` は、行列式を `det_text`、階数を `rank_note`（どちらも `equation.rs`。`pub(crate)` にして使う）と同じ書き方にする
- **やらないこと**: 図・記法（LX1）。厳密値。$4 \times 4$ 以上
- **完了の条件**（`core/tests/linear_map.rs`）
  - 特異値分解: 成分が $-3$〜$3$ の乱数の $2 \times 2$・$3 \times 3$・$3 \times 2$・$2 \times 3$ を各 250 個。$\lVert U\Sigma V^\top - A\rVert_{\max} \le 10^{-12}\lVert A\rVert_{\max}$、
    $U^\top U$・$V^\top V$ が単位行列から $10^{-12}$ 以内、$\sigma$ は大きい順で 0 以上
  - $\begin{pmatrix}2&1\\1&2\end{pmatrix}$: $\sigma = (3, 1)$、$\mathbf v_1 = \pm\tfrac{1}{\sqrt2}(1, 1)$。$\begin{pmatrix}1&1\\0&1\end{pmatrix}$: $\sigma = (1.6180340, 0.6180340)$（$10^{-7}$ 以内）。
    $\begin{pmatrix}1&2\\2&4\end{pmatrix}$: $\sigma = (5, 0)$、$\mathbf u_1 = \pm\tfrac{1}{\sqrt5}(1, 2)$、$\mathbf u_2 \perp \mathbf u_1$。零行列: $\sigma = (0, 0)$ で $U$・$V$ は直交行列
  - `det_at`: 回転 90° で $s = 0.5$ のとき 0.5。$\begin{pmatrix}0&1\\1&0\end{pmatrix}$ で $1 - 2s$（$s = 0.25$ で 0.5、$s = 0.5$ で 0）。
    $\begin{pmatrix}2&1\\1&2\end{pmatrix}$ で $\prod_i(1 - s + s\lambda_i) = 1 + 2s$（$s = 0.5$ で 2）。どれも $10^{-12}$ 以内
  - 潰れる $s$: $\begin{pmatrix}0&1\\1&0\end{pmatrix}$ → $[0.5]$、$\begin{pmatrix}1&0\\0&-2\end{pmatrix}$ → $[\tfrac13]$、$-I$ → $[0.5]$（1 つにまとまる。そのとき $K = 0$）、
    $\begin{pmatrix}1&2\\2&4\end{pmatrix}$ → $[1]$、$\begin{pmatrix}2&1\\1&2\end{pmatrix}$・回転 90° → 空、$\operatorname{diag}(1, -1, -3)$ → $[0.25, 0.5]$
  - 種類の名前: 上の表の「例」の列が、その名前になる。回転 30°（$\cos$・$\sin$ を f64 で入れたもの）が「回転 30°」
  - 階数の言い切り方が、今の `@rank` の行と同じ（`reduce_judged` をそのまま使う）。3 つの場合を 1 つずつ: $\begin{pmatrix}1&2\\2&4\end{pmatrix}$（`Exact`。「階数 1」）、
    $\begin{pmatrix}\sqrt2&2\\1&\sqrt2\end{pmatrix}$（`Rounding`。「階数 1」）、$\begin{pmatrix}\sqrt2&2\\1&\sqrt2 + 10^{-10}\end{pmatrix}$（`Approx` の見込み。「階数 ≈ 1」と `rank_note` の文）。
    どの場合になるかは、テストを書くときに `reduce_judged` を呼んで確かめてから期待する値にする
  - 時間: `analyze` 1 回が 0.1 ms 以内（$3 \times 3$）
- **壊してはいけないもの**: `linalg.rs` の今のテスト、`@rank`・`@ker`・`Im`・`@eig` の行の説明（文が 1 文字も変わらない。`core/tests/notation.rs`・`stage7.rs` が変更なしで通る）
- **README**: 無し（LX1 で書く）

### LX1: 写像の行 `\vec{x}\mapsto A\vec{x}` と基本の図

- **担当**: B（理由: 新しい行の種類と画面の層だが、形は文書 4 の写像の行（C0）と同じ道）
- **平たい説明**: 行列 $A$ は、平面の点 $\mathbf x$ を点 $A\mathbf x$ へ移す。方眼・1 辺 1 の正方形・半径 1 の円が、どう形を変えるかを見ると、$A$ が何をする行列かが分かる。
  基底 $\mathbf e_1 = (1, 0)$、$\mathbf e_2 = (0, 1)$ の行き先が、$A$ の 1 列目と 2 列目
- **触るファイル**: `web/src/lib/latex.ts`・`latex.test.ts`、`core/src/parser.rs`・`equation.rs`・`linear_map.rs`・`lib.rs`、`web/src/lib/types.ts`・`plot.worker.ts`・`linearKeys.ts`（新規）・`linearLayer.ts`（新規）・
  `Viewer.ts`・`ExpressionItem.svelte`・`persist.ts`・`matrixEdit.ts`、`web/src/App.svelte`、`core/tests/linear_map.rs`
- **やること**
  1. `latex.ts` の `convertLatex`（`z\mapsto` の判定の前）: 左辺が `\vec{名前}`・`\mathbf{名前}`・`\boldsymbol{名前}`・`\left(x,y\right)`・`\left(x,y,z\right)` で、右辺が**同じ左辺で終わる**なら、
     その前の部分を `@linear(…)` にする。右辺が同じ左辺で終わらなければ「線形写像の行は x ↦ A x の形（右辺は 行列 × 同じベクトル）で書いてください」。
     行列が無い（`\vec{x}\mapsto\vec{x}`）なら「行列を書いてください」。左辺の名前は束縛する文字なので、同じ名前のベクトルの定義があっても見ない
  2. 計算エンジン: 2.6 の「画面までの道」の 2・3。`linear_built` は `analyze` と `parts`（格子・単位正方形・単位円・基底）を作る
  3. 格子: 間隔は `linear_style` の `step`（画面が 2D の方眼の間隔を渡す。3D 表示や方眼が無いときは 1）。範囲は D6。直線 1 本は端の 2 点。
     原点を通る 2 本（軸）も入れる（写した後の軸が見えるように）
  4. 説明（`kind`）: 「線形写像 x ↦ A x（2×2）」。その後ろに `linear_texts` の止まった文（LX0 の `texts`）を画面が足す
  5. 画面の層（`linearLayer.ts`）: 役ごとに `LineSegments2`（線）・点・塗り（`THREE.Mesh`、`depthWrite: false`、線より奥）を作る。色は D12、太さは式の線の太さ。
     `update(s)` は `keyAt` と `applyKey` で頂点を作り直すだけ。表示範囲で切る（`clippingPlanes`。`setCoordGrid` と同じ）。カーソルの下の図形の判定（`raycast`）には入れない
  6. 行の下に「移行 s」のスライダー（0〜1、刻み 0.005）と ▶（`togglePlayConformal` と同じ速さ。1 にいるときは 0 から）。既定は 1。値は `item.linear.morph`
  7. ⚙ に部品のチェック（格子・単位正方形・単位円・基底）。外すと `item.linear.hide` のビットが立ち、層がその役を消す（計算し直さない）
  8. 行列の定義の行（$2 \times 2$。`matrixEdit.ts` の `matrixDefinition`）の ⚙「座標系」に「線形写像の図を足す」ボタン: すぐ下に `\vec{x}\mapsto 名前\vec{x}` の行を足す（同じ行がもうあれば、そこへ移る）
  9. 本体のメッシュが空なので、式の下に「0 個の三角形」などを出さない（`@surface` の行と同じ扱い。`App.svelte`）
  10. 保存: `persist.ts` に `linear`（`conformal` と同じ形）。共有リンクでも戻る
- **実装の土台**

  ```rust
  // linear_map.rs
  pub fn parts(map: &LinearMap, a: &Analysis, dom: Domain, step: f64, flat: bool) -> Vec<Part> {
      // f = min(8, max(1, 1 / σ_min))（σ_min = 0 なら 8）。範囲 = 表示範囲の中心から f 倍
      // 格子: for 族 in [x 一定, y 一定] { step の整数倍ごとに 2 点。200 本を超える間は step を 2 倍 }
      // 単位正方形: Fill（三角形 2 枚）と Strip（縁の 5 点）。単位円: Strip（129 点）。基底: Lines と Tips
  }
  ```

  ```ts
  // linearLayer.ts
  export class LinearLayer {
    constructor(data: NonNullable<MeshData['linear']>, style: { color: string; lineWidth: number; flat: boolean }, clip: THREE.Plane[])
    readonly group: THREE.Group
    setHidden(bits: number): void
    update(s: number): void          // 役ごとの頂点 = applyKey(動かす前, keyAt(keys, s))。fixed の部品はそのまま
    dispose(): void
  }
  ```

- **やらないこと**: 回転として動かす道（LX9。LX1 ではまっすぐだけ）、行列式の文と裏返りの色（LX2）、固有・特異値（LX3）、核と像（LX4）、ほかの式を写す（LX5）、$3 \times 3$（LX6。LX1 では「まだ描けません」）、合成（LX7。LX1 では積も 1 段）
- **完了の条件**
  - `latex.test.ts`: `\vec{x}\mapsto A\vec{x}`・`\mathbf{x}\mapsto A\mathbf{x}`・`\left(x,y\right)\mapsto A\left(x,y\right)` → `@linear(A)`。
    `\vec{x}\mapsto\begin{pmatrix}2&1\\1&2\end{pmatrix}\vec{x}` → `@linear(⟦2,1;1,2⟧)`。`\vec{x}\mapsto A\vec{y}` は上の文のエラー。
    `z\mapsto z^2` → `@conformal(z^(2))`、`f\colon x\mapsto x^2` → 関数の定義（**今と同じ**）
  - `core/tests/linear_map.rs`: `@linear(⟦2,1;1,2⟧)`（2D、表示範囲 $[-3, 3]^2$、間隔 1）: 鍵が 1 つで $\begin{pmatrix}2&1&0\\1&2&0\\0&0&1\end{pmatrix}$。
    単位正方形の 4 点に鍵を掛けると $(0,0), (2,1), (3,3), (1,2)$。単位円の点に鍵を掛けたものを $A^{-1}$ で戻すと単位円から $10^{-6}$ 以内
    （今の座標系の道は $7.7 \times 10^{-5}$。1.2）。格子の線は全部 2 点ずつ、$f = 1$ なので族ごとに 7 本。部品の点の合計が 2,000 以下
  - $\tfrac14 I$ で $f = 4$、零行列で $f = 8$。間隔 0.01 でも族ごとに 200 本以下
  - 成分に座標のある行列・$2 \times 4$ は、2.1 の文のエラー。定義した $A$ の成分のパラメータ $a$ が `used_params` に入る
  - 時間: `plot` 1 回が 1 ms 以内（ネイティブ）
  - `linearKeys.test.ts`: `keyAt` が $s = 0$ で単位行列、$s = 1$ で鍵、$s = 0.5$ で平均（まっすぐの段。回転として動かす道は LX9）。`applyKey` が NaN の点をそのまま返す
  - 手で確認: $s$ を 0 から 1 へ動かすと方眼・正方形・円・基底が連続に動き、その間、計算の時間の表示が変わらない。$A = \begin{pmatrix}1&a\\0&1\end{pmatrix}$ の $a$ を動かすと図が追従する。
    チェックを外すと部品が消える。保存して開き直すと $s$ とチェックが戻る
- **壊してはいけないもの**: 写像の行 `z\mapsto f(z)` と関数の定義 `f\colon x\mapsto …`、行列の定義の行の列ベクトル、「この行列を座標系として使う」
- **README**: 「ベクトルと行列」に「線形写像の図」の段落（書き方・部品・移行・⚙ のボタン）。「行列の描き方」の表に 1 行

### LX2: 行列式（面積の倍率・裏返り・途中で潰れる所）

- **担当**: B（理由: 画面だけの小さな仕事だが、0 の近くの言い切り方に決まりがある）
- **平たい説明**: 行列式 $\det A$ は、$A$ で写したときに面積が何倍になるかを表す。負なら図形が裏返る（鏡に映した形になる）。0 なら面積が 0、つまり平面が直線か点に潰れる
- **触るファイル**: `web/src/lib/linearText.ts`・`linearText.test.ts`（新規）、`linearLayer.ts`、`ExpressionItem.svelte`、`core/src/linear_map.rs`（F の字の部品）
- **やること**
  1. `linearText.ts` の `linearLine(keys, s, collapse)`: 「s = 0.50: det = 1.75（面積 1.75 倍）」。負なら「（面積 2 倍・裏返し）」。
     $\lvert\det K(s)\rvert \le 10^{-9}\max(1, \lVert K\rVert_{\max}^2)$ なら「潰れている（面積 0）」。数は有効 3 桁。$s$ が段の終わり（整数）のときは、計算エンジンの止まった文（`det_text` の言い切り方）を使う
  2. 途中で潰れる所: `collapse`（回転として動かす段の分を除いたもの。LX9）があれば、スライダーの下にその位置の小さな印と、「途中の s = 0.33 で 1 度潰れます」。▶ は潰れる所で止まらない
  3. 裏返りの色（D4）: `LinearLayer.update` で $\det K(s) < 0$ なら、単位正方形の塗りを補色にする。F の字（役 `Mark`）は ⚙ のチェックで出す
  4. $\det A < 0$ のとき、止まった文に「裏返す（裏返る前に 1 度潰れる）」を足す。180° の回転（$-I$）を「まっすぐ」で動かして潰れるときは「途中で 1 点に潰れます（まっすぐ動かすため。動かし方を『回転として』にすると潰れません）」（自動では回転として動くので出ない。LX9）
- **実装の土台**

  ```ts
  // linearText.ts
  export function detAt(keys: Keys, s: number): number // det3(keyAt(keys, s))。n = 2 なら左上の 2×2 と同じ値。keyAt が段ごとの道（LX9）を見るので、どちらの道でも同じ関数
  export function linearLine(keys: Keys, s: number, collapse: number[], finalText: string): string
  ```

- **やらないこと**: 厳密な行列式（D5）、体積（LX6 で「面積」を「体積」に替える）
- **完了の条件**（`linearText.test.ts`）
  - $\begin{pmatrix}2&1\\1&2\end{pmatrix}$: $s = 0.5$ で「det = 2」「面積 2 倍」、$s = 1$ で「det = 3」
  - $\begin{pmatrix}0&1\\1&0\end{pmatrix}$: $s = 0.25$ で 0.5、$s = 0.5$ で「潰れている」、$s = 0.75$ で「det = −0.5」「裏返し」、$s = 1$ で「det = −1」「面積 1 倍・裏返し」
  - 回転 90°（動かし方「まっすぐ」）: $s = 0.5$ で 0.5、「裏返し」も「潰れている」も出ない。同じ行列の自動（回転として）: $s = 0.5$ で「det = 1」
  - $-I$: 自動で潰れる所の印も文も出ない。「まっすぐ」で $s = 0.5$ に「潰れている」と上の文
  - 塗りの色を決める関数が、$\det K(s) < 0$ のときだけ補色を返す（上の 2 つの行列で $s = 0, 0.25, 0.5, 0.75, 1$）
  - 手で確認: 鏡映の行列で ▶ を押すと、$s = 0.5$ で正方形が線になり、その後、色が変わる。F の字が鏡文字になる
- **壊してはいけないもの**: LX1 の図と時間
- **README**: 「線形写像の図」に、行列式・裏返り・「まっすぐで動かすと、回転は途中で縮む（既定の自動では回転として動く）」の 3 行

### LX3: 固有ベクトルと特異値の軸

- **担当**: B（理由: 数は LX0 にある。部品と文を足す。重なった固有値・重なった特異値の扱いに注意が要る）
- **平たい説明**: **固有ベクトル**は、写しても向きが変わらないベクトル（$A\mathbf v = \lambda\mathbf v$。長さが $\lambda$ 倍になるだけ）。その向きの直線の上の点は、動き（まっすぐの道）の間ずっとその直線の上を動く（回転として動かす道では途中で外れ、最後に戻る。LX9）。
  **特異値**は、単位円を写した楕円の半軸の長さ。どんな行列も「回す → 軸の向きへ伸び縮み → 回す」に分けられる（特異値分解）ので、円は必ず楕円になる
- **触るファイル**: `core/src/linear_map.rs`、`web/src/lib/linearLayer.ts`・`ExpressionItem.svelte`・`types.ts`、`core/tests/linear_map.rs`
- **やること**
  1. 固有ベクトルの部品（役 `Eigen`）: 実数の固有値の固有ベクトル $\mathbf v$（長さ 1）ごとに、$\pm$ 格子の範囲までの直線（`Lines`）と、点 $\mathbf v$（`Tips`。行き先は $\lambda\mathbf v$）
  2. 固有空間が全体（$A = kI$）なら線は出さず、文「どの向きも固有ベクトル（$k$ 倍）」。固有空間の次元が重複度より小さければ「固有ベクトルは 1 本だけ（対角化できない）」（今の `@eig` と同じ文）
  3. 実数でない固有値（D11）: 文「固有値 $re^{\pm i\theta}$: 回転 $\theta$ と $r$ 倍（実数の固有ベクトルは無い）」。線は出さない
  4. 特異値の軸（役 `Singular`）: $\mathbf v_1, \mathbf v_2$ を原点からの線分と点で。行き先が楕円の半軸になる。$\sigma_1 = \sigma_2$（$10^{-9}\sigma_1$ 以内）なら軸が決まらないので出さず、文「単位円は半径 $\sigma$ の円のまま」
  5. 文: 「固有値 1: (1, −1) の向き ／ 固有値 3: (1, 1) の向き」「特異値 3, 1（単位円 → 半軸 3 と 1 の楕円）」。ベクトルは `nice_vector`（`equation.rs`）で見やすくする
  6. ⚙ のチェック「固有ベクトル」「特異値の軸（楕円の軸）」。既定はオフ（D3）。文は、チェックがオンのときだけ式の下に足す
- **実装の土台**

  ```rust
  // linear_map.rs（parts から呼ぶ）
  fn eigen_parts(a: &Analysis, reach: f64) -> Vec<Part>; // 実数の固有値の固有ベクトル v ごと: Lines（−reach·v 〜 reach·v）と Tips（v）
  fn singular_parts(a: &Analysis) -> Vec<Part>;          // σ が重なれば空。Lines（0 〜 v_i）と Tips（v_i）
  ```

- **やらないこと**: 対角化の図（基底を取り替えて見る。7 章の後の候補）、複素数の固有ベクトル、途中の $s$ での楕円の軸（$\mathbf v_i$ の像が楕円の軸になるのは $s = 1$ だけ。6 章）
- **完了の条件**
  - $\begin{pmatrix}2&1\\1&2\end{pmatrix}$: 固有の直線が 2 本（向き $(1, 1)$・$(1, -1)$）。$s = 0, 0.25, 0.5, 0.75, 1$ で、点 $K(s)\mathbf v$ が元の直線から $10^{-6}$ 以内。$s = 1$ で長さ 3 と 1
  - $\begin{pmatrix}1&1\\0&1\end{pmatrix}$: 直線 1 本（$x$ 軸）と「対角化できない」。回転 90°: 線なしで「回転 90° と 1 倍」。$3I$: 線なしで「どの向きも固有ベクトル（3 倍）」
  - 特異値の軸: $\mathbf v_1 \cdot \mathbf v_2$ が $10^{-12}$ 以内で 0、$A\mathbf v_1 \cdot A\mathbf v_2$ が $10^{-9}\sigma_1^2$ 以内で 0、$\lVert A\mathbf v_i\rVert = \sigma_i$。
    $\begin{pmatrix}1&1\\0&1\end{pmatrix}$ で半軸 1.618034 と 0.618034。回転では軸なしで「円のまま」
  - 手で確認: $\begin{pmatrix}2&1\\1&2\end{pmatrix}$ で ▶ を押すと、紫の直線の上の点だけが直線の上を動く。橙の 2 本が、最後に楕円の長い軸と短い軸に重なる
- **壊してはいけないもの**: `@eig` の行（図も文も今のまま）
- **README**: 「線形写像の図」に、固有ベクトルと特異値の 2 段落（平たい説明つき）

### LX4: 階数が落ちると潰れる（核と像）

- **担当**: B（理由: 数は LX0 にある。0 とみなす基準と文の言い切り方を、今の `@ker`・`Im` の行とそろえる）
- **平たい説明**: 行列式が 0 の行列は、平面を直線か点に潰す。潰れた後に残る所が**像** $\operatorname{Im}A$、原点へ潰れる向きが**核** $\ker A$。
  核に平行な直線の上の点は、全部同じ 1 点へ移る（だから元に戻せない = 逆行列が無い）
- **触るファイル**: `core/src/linear_map.rs`、`web/src/lib/linearLayer.ts`・`ExpressionItem.svelte`、`core/tests/linear_map.rs`
- **やること**
  1. 階数（`reduce_judged`）が列の数より小さいとき、核の部品（役 `Kernel`）: 原点を通る核の直線（太い破線）と、それに平行な直線の族（細い破線。間隔は格子の間隔、範囲は格子と同じ）
  2. 像の部品（役 `Image`。動かさない）: $\operatorname{Im}A$ の直線を表示範囲いっぱいに。階数 0 なら原点の点
  3. 文: 「階数 1: 平面が直線 Im A = span{(1, 2)} に潰れる。ker A = span{(2, −1)} の向きが 1 点に潰れる（単射でも全射でもない）」。
     式の書き方は今の `subspace_formula` に合わせる。階数 2 なら「階数 2（単射・全射。逆行列がある）」だけ
  4. 丸め誤差より大きい特異値を 0 とみなしたとき（`RankHow::Approx`）は「階数 ≈ 1」と基準を書く（今の `rank_note` の文）。`Exact`・`Rounding` は「階数 1」と言い切る。
     どの場合も、階数が落ちていれば核と像の部品を出す
  5. 階数が落ちていないときは、核と像の部品も ⚙ のチェックも出さない。落ちたら自動で出し、⚙ のチェックで消せる
- **実装の土台**

  ```rust
  // linear_map.rs（parts から呼ぶ）
  fn kernel_parts(a: &Analysis, dom: Domain, step: f64, f: f64) -> Vec<Part>; // 核の直線と、核に直交する向きへ step ごとに並べた平行な線（どれも Lines）
  fn image_parts(a: &Analysis, dom: Domain) -> Vec<Part>;                    // fixed = true。表示範囲の対角線の長さ ± の線分（階数 0 なら原点の Tips）
  ```

- **やらないこと**: 連立一次方程式 $A\mathbf x = \mathbf b$ の解の図（M7 にある）、最小二乗
- **完了の条件**
  - $\begin{pmatrix}1&2\\2&4\end{pmatrix}$: 階数は正確に 1。核の向き $\pm\tfrac{1}{\sqrt5}(2, -1)$、像の向き $\pm\tfrac{1}{\sqrt5}(1, 2)$。$s = 1$ で、動かす部品の全部の点が直線 $2x - y = 0$ から $10^{-6}$ 以内。
    核に平行な線 1 本ごとに、$s = 1$ の点の広がりが $10^{-6}$ 以内（1 点に潰れる）
  - 零行列: 「階数 0: 全部が原点に潰れる」。$\begin{pmatrix}1&2\\2&4.000001\end{pmatrix}$: 階数 2 で、核と像の部品が無い
  - $\begin{pmatrix}2&1\\1&2\end{pmatrix}$: 核と像の部品が 0 個
  - 手で確認: 階数 1 の行列で ▶ を押すと、破線の 1 本 1 本が縮んで点になり、全部が黒い線の上に並ぶ
- **壊してはいけないもの**: `@ker`・`Im`・`@rank` の行
- **README**: 「線形写像の図」に、核と像の段落

### LX5: ほかの式を写す

- **担当**: B（理由: 画面の移行の道（`morphed`）に手を入れる。面の法線・裏返り・粗い版を取りこぼすと、見た目がおかしくなる）
- **目的**: 利用者の図形（`y = \sin x`・`x^2 + y^2 < 1`・媒介変数の曲線・3D の曲面）を、線形写像の行の行列で写す。行列の成分を動かしても、写される式は計算し直さない
- **触るファイル**: `web/src/lib/Viewer.ts`・`linearKeys.ts`・`coords.ts`・`ExpressionItem.svelte`・`persist.ts`・`plot.worker.ts`、`web/src/App.svelte`、`web/src/lib/linearKeys.test.ts`・`coords.test.ts`、`core/tests/linear_map.rs`
- **やること**
  1. 座標系の一覧に「線形写像: x ↦ A x」を自動で入れる（D7）。`mapRowsFor` が、等角写像の行に加えて線形写像の行（結果に `mesh.linear` がある行）も返す。
     **説明の文字列を正規表現で読んで判定しない**（`mapCoordLabel` のやり方は増やさず、行の種類を `item` に覚える）
  2. 写される式の依頼（`mapRequest`）: 線形写像の行を選んだ式は、**恒等の座標系** `(x, y, z)` で頼む。作る範囲は表示範囲（追従）。
     こうすると今の計算エンジンのまま、(a) 2D・3D の画素ごとの描き方（GPU）を使わずメッシュで作る（`lib.rs` の `plot` の終わりの `gpu2d: if coord.is_some() …`・`gpu3d_of(…, coord.is_some(), …)`。1393・1474 行あたり）、
     (b) 作る範囲の箱で切る（`coords::trim_to_domain`）、(c) 立体の印 `solid` を立てない（1423 行あたり）、が効く。
     依頼の中身が行列によらないので、**行列を変えてもキャッシュが当たり、計算し直さない**
  3. 恒等の座標系が返す `target` は位置と同じ配列なので、`plot.worker.ts` で捨てて送らない（線形写像を選んだ式のときだけ）
  4. `Viewer.ts`: `setLinearKeys(id, keys | null)`（写される式の id に鍵を覚える）。`morphed` は、鍵があれば `mixPositions(q, target, s)` の代わりに `applyKey(q, keyAt(keys, s))` を使う
     （位置・粗い版・縁の線・破線・添えの線・穴・印・極限の印の全部。今の `mix` の 1 か所を差し替える）。`setMorph` の 0〜1 の丸めを、鍵があるときは 0〜$k$ にする
  5. 面の法線: `moveNormals`（余因子行列を掛けて正規化。2.2）。潰れていて 0 になった法線があれば、今の `vertexNormals` で作り直す。`weldNormals` は要らない（線形写像は継ぎ目を作らない）
  6. `App.svelte`: 線形写像の行の結果が来たら、その行を選んでいる式の全部に `viewer.setLinearKeys`。行の $s$ を動かしたら、その式にも `viewer.setMorph`（`setConformalMorph` と同じ形）
  7. 行を消した・誤りになったとき: 選んでいた式は直交座標に戻り、説明に「線形写像の行が消えたので、直交座標で描きます」（文書 4 の C2 の 3 と同じ）
  8. 保存: 文書 4 の C2 と同じく、行の id ではなく並びの位置で覚える（`savedMapRow`・`restoredMapCoord` をそのまま使う）
  9. 裏返っている間（$\det K(s) < 0$）、2D の領域の塗りを補色にするのは、線形写像の行の単位正方形だけ（写される式の色は変えない。式の色は利用者が決めたもの）
- **実装の土台**

  ```ts
  // Viewer.ts
  private linearKeys = new Map<number, Keys>()
  setLinearKeys(id: number, keys: Keys | null) { /* 覚えて、morphSources があれば applyPlot し直す */ }
  // morphed の中
  const K = keys ? keyAt(keys, s) : null
  const move = (q?: Float32Array, t?: Float32Array) => (K && q ? applyKey(q, K) : q && t ? mixPositions(q, t, s) : q)
  ```

- **やらないこと**: 画素ごとの描き方（GPU）のまま写すこと（逆行列を画素の座標に掛ければできるが、潰れる所で破綻する。7 章の後の候補）、
  M7 の「座標系として使う」を鍵の道に替えること（残す。D7）
- **完了の条件**
  - `linearKeys.test.ts`: 半径 1 の円板の三角形（中心と円周 64 点）に $\begin{pmatrix}2&1\\1&2\end{pmatrix}$ の鍵を掛けると、符号つきの面積が 3 倍。$\begin{pmatrix}0&1\\1&0\end{pmatrix}$ で $-1$ 倍。$\begin{pmatrix}1&2\\2&4\end{pmatrix}$ で 0（$10^{-6}$ 以内）
  - `moveNormals`: $K = \operatorname{diag}(2, 1, 1)$ で $\tfrac{1}{\sqrt2}(1, 1, 0)$ → $\tfrac{1}{\sqrt5}(1, 2, 0)$。$K = \operatorname{diag}(1, 1, 0)$ で $(1, 0, 0)$ は `null`（作り直しへ）
  - 2 つの道が同じ絵: `core/tests/linear_map.rs` で、`x^2+y^2=1` を (a) 今の座標系 `(A_(1,1) x + A_(1,2) y, A_(2,1) x + A_(2,2) y, z)` で描いた `target` と、
    (b) 恒等の座標系で描いた位置に鍵を掛けたものが、頂点ごとに $10^{-5}$ 以内（$A = \begin{pmatrix}2&1\\1&2\end{pmatrix}$。作る範囲を同じにして比べる）
  - 恒等の座標系で `x^2+y^2<1` を頼むと、GPU の式（`gpu2d`）が返らない（メッシュで作る）
  - 時間: 頂点 $10^5$ 個の `applyKey` が 2 ms 以内（node）
  - 手で確認: $A = \begin{pmatrix}1&a\\0&1\end{pmatrix}$、`y=\sin x` を「線形写像: x ↦ A x」で描き、$a$ のスライダーを動かす。曲線が追従し、その間、`y=\sin x` の計算の時間の表示が変わらない。
    3D で `z = x^2 + y^2` を写して、面の陰がおかしくならない（$\det < 0$ の行列でも、潰れる瞬間でも）。保存して開き直すと、選んだ座標系が戻る
- **壊してはいけないもの**: 用意した座標系・自作の座標系・自動の極座標・等角写像を座標系にした式（`target` の道）。`core/tests/coords.rs`・`conformal.rs` が変更なしで通る
- **README**: 「線形写像の図」に「ほかの式を写す」。「線形変換を座標系として使う」（M7）の段落に、新しい入口への案内を 1 行

### LX6: 3D（$3 \times 3$）と、正方でない行列

- **担当**: B（理由: LX1〜LX4 を 3 次元に広げる。場合の数（階数 0〜3、実数の固有値 1 つか 3 つ）が増える）
- **平たい説明**: $3 \times 3$ の行列は空間を写す。行列式は体積の倍率。階数 2 なら空間が平面に、階数 1 なら直線に潰れる。
  $2 \times 3$ の行列は空間を平面へ（影を落とすように）、$3 \times 2$ の行列は平面を空間の中へ写す
- **触るファイル**: `core/src/linear_map.rs`、`web/src/lib/linearLayer.ts`・`linearText.ts`・`matrixEdit.ts`・`ExpressionItem.svelte`、`core/tests/linear_map.rs`、`web/src/lib/linearText.test.ts`
- **やること**
  1. $3 \times 3$ の鍵は行列そのもの。3D 表示のときだけ描く（2.5）
  2. 部品（D8）: 床の格子（$z = 0$。2 つの族）、単位立方体の 12 本の辺（役 `Cube`）、単位球の円（$xy$・$yz$・$zx$ の大円と、緯線 $z = \pm0.5, \pm0.866$。役 `Sphere`）、基底 3 本。
     ⚙ のチェック「3 つの座標平面の格子」で $x = 0$・$y = 0$ の平面の格子も
  3. 文: 「面積」を「体積」に。$\det < 0$ は「裏返し（鏡に映した形）」。潰れる $s$ は LX0 のまま
  4. 固有（LX3 が済んでいれば）: 実数の固有値ごとの直線。固有空間が 2 次元なら、その平面の中の直交する 2 本と文「平面の中のどの向きも固有ベクトル」。
     実数の固有値 1 つと複素数の組なら、その直線を「回る軸」と書く（D11）。特異値の軸は 3 本（行き先は楕円体の半軸）
  5. 核と像（LX4 が済んでいれば）: 階数 2 は核が直線・像が平面（像は、表示範囲で切った四角の縁と、中の線 5 本ずつ）。階数 1 は核が平面（その平面の中の格子を破線で）・像が直線。
     文「階数 2: 空間が平面 Im A に潰れる。ker A の向き（直線）が 1 点に潰れる」
  6. 正方でない行列（D9）: $3 \times 2$ は鍵を $\begin{pmatrix}A & \mathbf 0\end{pmatrix}$（3 列目が 0）、$2 \times 3$ は $\begin{pmatrix}A\\ \mathbf 0^\top\end{pmatrix}$（3 行目が 0）にする。
     $3 \times 2$ の部品は床の格子・単位正方形・単位円・基底 2 本（平面の図が空間の中の平面へ動く）、$2 \times 3$ は $3 \times 3$ と同じ部品（床へ潰れる）。
     行列式は無いので、文は「面積 $\sqrt{\det A^\top A} = \sigma_1\sigma_2$ 倍」（$3 \times 2$）、「階数 2（全射。単射でない）: ker A の向きが潰れる」（$2 \times 3$）。
     途中の $K(s)$ の行列式（体積）は出さない
  7. `matrixDefinition`（`matrixEdit.ts`）を $3 \times 3$・$3 \times 2$・$2 \times 3$ に広げ、「線形写像の図を足す」ボタンを出す
  8. ほかの式を写す（LX5 が済んでいれば）: そのまま動く（鍵が $3 \times 3$ なだけ）。確かめるだけ
- **実装の土台**

  ```rust
  // linear_map.rs
  fn key_of(m: &Matrix) -> Key; // 2×2: 右下が 1。3×3: そのまま。3×2: 3 列目が 0。2×3: 3 行目が 0
  fn parts3(map: &LinearMap, a: &Analysis, dom: Domain, step: f64, planes: bool) -> Vec<Part>; // 床の格子・立方体・球・基底（planes なら 3 つの座標平面）
  ```

  「3 つの座標平面の格子」は部品を増やすので、`linear_style` に引数を足すか、いつも返して画面で隠す（部品の点の上限 6,000 に収まるほう）

- **やらないこと**: 4 次元以上、回転のある表示・表示する軸を替えた表示（2.1 の説明を出す）
- **完了の条件**
  - $\begin{pmatrix}2&0&0\\0&1&1\\0&0&1\end{pmatrix}$: $\det = 2$、文に「体積 2 倍」。立方体の 8 つの角に鍵を掛けると、$A$ を掛けた値と $10^{-6}$ 以内（角 $(1, 1, 1)$ は $(2, 2, 1)$）。球の円の点を $A^{-1}$ で戻すと単位球から $10^{-6}$ 以内
  - $\begin{pmatrix}1&0&0\\0&1&0\\1&1&0\end{pmatrix}$（階数 2）: $s = 1$ で、動かす部品の全部の点が平面 $x + y - z = 0$ から $10^{-6}$ 以内。核は $z$ 軸。文に「平面に潰れる」
  - $z$ 軸まわりの 90° の回転: 種類「回転 90°（軸 (0, 0, 1)）」、固有の直線は $z$ 軸の 1 本で「回る軸」
  - $\begin{pmatrix}1&0\\0&1\\1&1\end{pmatrix}$（$3 \times 2$）: $s = 1$ で全部の点が平面 $x + y - z = 0$ の上、文に「面積 1.73205 倍」（$\sqrt3$）。
    $\begin{pmatrix}1&0&0\\0&1&0\end{pmatrix}$（$2 \times 3$）: $s = 1$ で全部の点の $z$ が 0、核は $z$ 軸、文に「全射。単射でない」
  - 2D 表示で $3 \times 3$ の行: 図形なしで、2.5 の説明
  - 部品の点の合計が 6,000 以下、`plot` 1 回が 2 ms 以内
- **壊してはいけないもの**: $2 \times 2$ の図（LX1〜LX4 のテストが変更なしで通る）、3D 表示での $2 \times 2$ の図（縦 0 の平面）
- **README**: 「線形写像の図」に 3D と正方でない行列の段落

### LX7: 合成と逆行列（順に写す）

- **担当**: B（理由: 鍵を並べるだけで動くが、式を因子に分ける決まりと、段をまたぐ再生・文の出し方を決める必要がある）
- **平たい説明**: $AB$ は「先に $B$ で写し、次に $A$ で写す」こと。順番を替えた $BA$ は、ふつう違う写像になる。$A^{-1}$ は $A$ で写したものを元へ戻す写像で、潰す行列（$\det A = 0$）には無い
- **触るファイル**: `core/src/linear_map.rs`・`equation.rs`、`web/src/lib/linearKeys.ts`・`linearText.ts`・`linearLayer.ts`・`ExpressionItem.svelte`、`web/src/App.svelte`、`core/tests/linear_map.rs`、`web/src/lib/linearKeys.test.ts`
- **やること**
  1. `from_expr` の `staged`: 式のいちばん外の積（`Expr::Bin(BinOp::Mul, …)` の並び）を因子に分け、それぞれ `matrix_value` で形を調べる。行列の因子が 2 つ以上なら、右から $M_1, M_2, \dots$。
     数の因子（$2A$ の 2）は、すぐ右の行列に掛ける。いちばん外がべき $A^n$（$2 \le n \le 6$ の整数）なら $A$ を $n$ 段。括弧でくくった積 `(AB)`・$n \ge 7$ のべき・和は、分けずに 1 段。因子の中の `A^{-1}` は 1 つの因子として計算する
  2. 段は 6 つまで（超えたら 1 段にまとめ、説明に「段が多いので、まとめて写します」）
  3. スライダーは $0$〜$k$。段の境（整数）に目盛りと、段の名前（「B」「A」）。▶ は段の境で 0.4 秒止まる。既定の $s$ は $k$（最後まで写した絵）
  4. 文: 動く 1 行は今の $s$ の $\det K(s)$（LX2 と同じ式で出る）。止まった行に「$\det(AB) = \det A \cdot \det B = 2 \times 3 = 6$」（因子ごとの値と積）
  5. 逆行列: `A^{-1}A` は因子 $A$ と $A^{-1}$ の 2 段。$K_2$ が単位行列になる。$A$ が潰す行列なら、今の $A^{-1}$ のエラーをそのまま出す（文に「潰れた向きは戻せません」を足す）
  6. 固有ベクトル・特異値の軸・核と像の部品（LX3・LX4）は、段が 1 つのときだけ出す。段が 2 つ以上のときは、チェックの所に「合成を 1 つの行列として調べるには、⚙ の『順に写す』を外します」
  7. ⚙ のチェック「順に写す」（既定はオン。因子が 1 つなら出さない）。外すと `linear_style` の `staged` が false になり、1 段
  8. 写される式（LX5）も同じ $s \in [0, k]$ で動く
  9. 再生の部品: 段のある移行（$s \in [0, k]$、境で止まる）は、文書 12 の「通して再生」と同じ形。先に作ったほうの部品を、もう一方が使う（7 章）
- **実装の土台**

  ```rust
  // linear_map.rs（from_expr から呼ぶ）
  /// いちばん外の積・べきを因子に分ける。返すのは写す順（右の因子から）。分けないときは 1 個
  fn factors(e: &Expr, params: &Params) -> Result<Vec<Matrix>, String>;
  // keys[j] = factors[j] × keys[j − 1]（keys[−1] = I）
  ```

- **やらないこと**: 「戻す」専用のボタン（D10）、行列の和・スカラー倍を段に分けること。段ごとの動かし方（まっすぐ／回転として）は LX9 の決まりのまま（因子ごとに選ぶ）
- **完了の条件**
  - $A = \begin{pmatrix}1&1\\0&1\end{pmatrix}$、$B = \begin{pmatrix}0&-1\\1&0\end{pmatrix}$: `@linear(A B)` の鍵が $K_1 = B$、$K_2 = AB = \begin{pmatrix}1&-1\\1&0\end{pmatrix}$。`@linear(B A)` は $K_2 = \begin{pmatrix}0&-1\\1&1\end{pmatrix}$。
    `keyAt` が $s = 1.5$ で $\tfrac12(K_1 + K_2)$
  - `@linear(A^(-1) A)`: $K_1 = A$、$\lVert K_2 - I\rVert_{\max} < 10^{-12}$。$A$ が $\begin{pmatrix}1&2\\2&4\end{pmatrix}$ ならエラー
  - `@linear(A^3)`: 鍵が $A, A^2, A^3$。`@linear(A^7)`・`@linear((A B))`・`@linear(2A)`: 鍵は 1 つ。`staged = false` の `@linear(A B)`: 鍵は 1 つで $AB$
  - 潰れる $s$: $B$ が鏡映 $\begin{pmatrix}0&1\\1&0\end{pmatrix}$、$A$ が $\begin{pmatrix}1&0\\0&-2\end{pmatrix}$ の `@linear(A B)` で $[0.5, 1 + \tfrac13]$
  - 手で確認: $AB$ と $BA$ の行を別の色で並べて ▶ を押すと、1 段目の終わりで形が違い、最後も違う。$A^{-1}A$ は行って戻る。写される式が段をまたいで滑らかに動く
- **壊してはいけないもの**: 1 段の図（LX1〜LX6 のテストが変更なしで通る）
- **README**: 「線形写像の図」に、合成・べき・逆行列の段落

### LX8: サンプル（群「線形写像」）・README

- **担当**: C
- **やること**: 群「線形写像」（済んだステップの分だけ）
  - せん断 $\begin{pmatrix}1&a\\0&1\end{pmatrix}$（$a$ のスライダー。面積が変わらない: $\det = 1$）
  - 回転 $\begin{pmatrix}\cos\theta&-\sin\theta\\ \sin\theta&\cos\theta\end{pmatrix}$（$\theta$ のスライダー。動かし方は自動 = 回転として、縮まずに回る）と、同じ行列を「まっすぐ」にした行（途中で縮む。2 行を別の色で並べて比べる）
  - $-I$（自動で 180° 回る。「まっすぐ」なら $s = 0.5$ で 1 点に潰れる）
  - 鏡映 $\begin{pmatrix}0&1\\1&0\end{pmatrix}$（裏返り。$s = 0.5$ で潰れる。F の字をオン）
  - 固有ベクトル $\begin{pmatrix}2&1\\1&2\end{pmatrix}$（固有ベクトルをオン）、特異値 $\begin{pmatrix}1&1\\0&1\end{pmatrix}$（円 → 楕円。特異値の軸をオン）
  - 階数 1 $\begin{pmatrix}1&2\\2&4\end{pmatrix}$（核と像）
  - 自分の図形を写す（`y=\sin x` と `x^2+y^2<1`。LX5）
  - $AB$ と $BA$（せん断と 90° の回転。2 行を別の色で）、$A^{-1}A$（行って戻る）、べき $\begin{pmatrix}1&1\\1&0\end{pmatrix}^5$ と `\operatorname{orbit}`（固有ベクトルの向きへ寄っていく）
  - $3 \times 3$（立方体と球。`x^2+y^2+z^2=1` を写して陰つきの楕円体）、$2 \times 3$（空間を床へ）、$3 \times 2$（平面を空間へ）
- **完了の条件**: 全部のサンプルが、エラー無く描ける（`?bench=1&set=samples`。`tools/visual` の掃引に足す）。`▶` の付くサンプルは `play` を付ける
- **README**: 例の一覧。「行列の描き方」の表を、止まった絵（今の行）と動く絵（線形写像の行）に分けて書き直す

### LX9: 回転として動かす道（極分解）

（2026-12-03 に D2 の決定で足した。番号は後から足したためで、**順番は LX1 の直後**）

- **担当**: B（理由: 数は LX0 の特異値分解から出る。角の向き（$\pm 180°$）・3D の軸・潰れに近い行列の端の場合に決まりが要る）
- **平たい説明**: 回転の行列を「まっすぐ」動かすと、点が弦の上を動くので途中で図形が縮み、180° の回転は途中で 1 点に潰れる。
  どんな $\det A > 0$ の行列も「伸び縮み $S$ のあとに回転 $Q$」（極分解 $A = QS$）に分けられるので、回転は角度で回し、伸び縮みはまっすぐ進めれば、回転は縮まずに回る
- **触るファイル**: `core/src/linear_map.rs`・`lib.rs`（`linear_turns`）、`web/src/lib/linearKeys.ts`・`linearKeys.test.ts`・`linearText.ts`・`linearLayer.ts`・`types.ts`・`plot.worker.ts`・`ExpressionItem.svelte`・`persist.ts`、`core/tests/linear_map.rs`
- **やること**
  1. 極分解（`linear_map.rs` の `turn_of(m: &Matrix) -> Option<Turn>`）: $\det M \le 10^{-9}\max(1, \lVert M\rVert_{\max}^2)$（LX2 の「潰れている」と同じ許し）なら None。
     そうでなければ `svd` から $Q = UV^\top$、$S = V\Sigma V^\top$。$\det Q$ が数値で $-1$ になったら（$\det M$ が 0 に近く符号が揺れるとき）None
  2. 角: 2D は $\theta = \operatorname{atan2}(q_{21}, q_{11})$。$\lvert\theta\rvert > \pi - 10^{-9}$ なら $\theta = \pi$（**180° は左回りに決める**）。
     3D は $\theta = \arccos\bigl(\operatorname{clamp}((\operatorname{tr}Q - 1)/2, -1, 1)\bigr)$。$\theta < 10^{-9}$ なら回転なし（軸は $(0,0,1)$）。
     $\pi - \theta < 10^{-6}$ なら軸は $Q + I$ のいちばん長い列を正規化したもの（$\sin\theta$ で割らない）。ほかは $(q_{32} - q_{23}, q_{13} - q_{31}, q_{21} - q_{12})/(2\sin\theta)$
  3. 自動の判定（`Turn::auto`）: LX0 の `analyze` の固有値に、実数でないもの（虚部 $> 10^{-9}\lVert M\rVert_{\max}$）か負の実数のものがあれば true
  4. 合成（LX7）では因子ごとに `turn_of`。`linear_turns` は段ごとに 15 個（2.6）。`linear_collapse` は今までどおりまっすぐの道の値を返し、画面が回転として動かす段の分を除く
  5. 画面の `keyAt`: 段 $j$ の道 = `path` が `straight` ならまっすぐ、`turn` で `turns` があれば回転として、`auto` なら `turns` の自動の印。
     回転として: $P(\tau) = R(\tau\theta)\bigl((1-\tau)I + \tau S\bigr)$、$K(s) = P(\tau)K_j$（2.2。$R$ は 2D は $z$ 軸まわり、3D はロドリゲスの式）。$\tau = 1$ では $K_{j+1}$ をそのまま返す（丸めの差で段の終わりがずれないように）
  6. ⚙「動かし方」: 自動（既定）／まっすぐ／回転として。値は `item.linear.path`（無ければ自動。`persist.ts`）。切り替えても計算し直さない（鍵の作り直しだけ）。
     `turns` が無い段だけのとき（$\det A \le 0$）は「回転として」を選べなくし、その下に理由: 「$\det A = -1 \le 0$: 回転だけでは裏返せない（$\det$ が正から負へ移るには、途中で面積 0 を通る）ので、まっすぐ動かします」
     （$\det A = 0$ なら「潰す行列なので、回転の向きが 1 つに決まりません」）
  7. 説明: 止まった文に「動かし方: 回転として（回転 90° と伸び縮み 1, 1。自動）」「動かし方: まっすぐ」。合成で段ごとに違えば段の名前ごとに
- **実装の土台**

  ```rust
  // linear_map.rs
  pub fn turn_of(m: &Matrix, a: &Analysis) -> Option<Turn>; // 1〜3。a は m の analyze（自動の判定に固有値を使う）
  ```

  ```ts
  // linearKeys.ts
  export function turnAt(turn: Float64Array /* 15 個 */, tau: number, n: 2 | 3): Float64Array // P(τ)。9 個
  export function stagePath(keys: Keys, j: number): 'straight' | 'turn'                          // path・turns・自動の印から段の道を決める
  ```

- **やらないこと**: $\exp(s\log A)$ の道（D2 で採らない）。$\det A \le 0$ の行列を「回転＋鏡映」として動かすこと（途中で必ず潰れるか不連続になる）。M7 の「座標系として使う」（`target` の道）を回転として動かすこと（まっすぐのまま）。正方でない行列（LX6）はまっすぐだけ
- **完了の条件**（`core/tests/linear_map.rs`・`linearKeys.test.ts`）
  - 回転 90°・回転 30°・回転 $-120°$・$-I$（全部「自動」）: $s = 0, 0.05, \dots, 1$ の全部で $\lVert K(s)^\top K(s) - I\rVert_{\max} \le 10^{-12}$ と $\det K(s) = 1$（$10^{-12}$ 以内）。**途中で縮まない・潰れない**。
    $K(0.5)$ は順に回転 45°・15°・$-60°$・**90°（左回り）**。`linear_collapse` から画面が除いたあとの潰れる $s$ が空
  - 回転 90° と 2 倍 $\begin{pmatrix}0&-2\\2&0\end{pmatrix}$: $K(s) = (1 + s)R(90s°)$、$\det K(s) = (1+s)^2$。$\operatorname{diag}(-1,-2)$（自動で回転として）: 全部の $s$ で $\det K(s) \ge 1$
  - $\begin{pmatrix}2&1\\1&2\end{pmatrix}$: 自動はまっすぐ。「回転として」を選んでも $K(s)$ がまっすぐと $10^{-12}$ 以内で同じ（$Q = I$）。せん断 $\begin{pmatrix}1&1\\0&1\end{pmatrix}$: 自動はまっすぐ
  - 鏡映 $\begin{pmatrix}0&1\\1&0\end{pmatrix}$・$\begin{pmatrix}1&2\\2&4\end{pmatrix}$: `turns` が無く、「回転として」が選べず、上の理由の文が出る
  - 段の終わり: 回転として動かしても $K(1)$ が鍵 $K_1$ とビットまで同じ。合成 `@linear(A B)`（$B$ 回転 90°、$A$ せん断）で 1 段目が回転として、2 段目がまっすぐ、$K(1) = B$、$K(2) = AB$
  - 3D: 置換の行列 $\begin{pmatrix}0&0&1\\1&0&0\\0&1&0\end{pmatrix}$（軸 $(1,1,1)$ まわり 120°）で、全部の $s$ で $K(s)(1,1,1)^\top = (1,1,1)^\top$ と直交・$\det = 1$。
    $\operatorname{diag}(-1,-1,1)$ で $K(0.5)$ が $z$ 軸まわり 90°（軸の求め方の $\pi$ の近くの枝を通る）
  - 端の場合: 回転 $179.99999999°$ と $180°$ で回る向きが同じ（左回り）。$\det M = 10^{-12}$ の行列で `turns` が無い（パニックしない）
  - 時間: `keyAt` 1 回が 2 µs 以内（$3 \times 3$。毎コマ呼ぶため）
  - 手で確認: 回転 90° で ▶ を押すと、正方形と円が形を変えずに回る。⚙ で「まっすぐ」にすると、前の動き（途中で縮む）に戻る。保存して開き直すと動かし方が戻る
- **壊してはいけないもの**: LX1 のテスト（$\begin{pmatrix}2&1\\1&2\end{pmatrix}$ は自動でまっすぐなので、そのまま通る）、まっすぐを選んだときの絵と時間
- **README**: 「線形写像の図」に「動かし方」の段落: 回転を含む行列は回転として動かす（既定）、まっすぐにすると点がまっすぐ動き、固有ベクトルの直線が保たれるが、回転は途中で縮む。$\det A \le 0$ ではまっすぐだけ

### LX10: 2 次形式（$\mathbf x^\top A\mathbf x = c$ の楕円・双曲線と主軸）

（2026-12-12 に利用者が足した。7 章の「後の候補」の (4)。順番は文書 14 の区切りの後・文書 18 の PP8 の前）

- **担当**: B（理由: 数は LX0・LX3 にある（固有値・固有ベクトル）。書き方の読み分けと、分類の端の場合（固有値 0・$c \le 0$）に注意が要る）
- **平たい説明**: $\mathbf x^\top A\mathbf x$ は、行列 $A$ で決まる「$x, y$ の 2 次式」。たとえば $A = \begin{pmatrix}2&1\\1&2\end{pmatrix}$ なら $2x^2 + 2xy + 2y^2$。
  $= 1$ の曲線は、$A$ の固有ベクトルの向き（**主軸**）にそろった楕円か双曲線になる。固有値 $\lambda$ の向きの半軸の長さは $1/\sqrt{\lambda}$。
  固有値が両方正なら楕円、正と負なら双曲線、片方 0 なら平行な 2 直線（または無し）。$A$ が対称でないときは、$\tfrac12(A + A^\top)$ と同じ式になる
- **今の動き（2026-12-12 に画面で確かめた）**
  - $\begin{pmatrix}x&y\end{pmatrix}A\begin{pmatrix}x\\y\end{pmatrix}=1$ は陰関数の曲線として描ける（楕円が出る）。主軸・種類の文は無い
  - $\vec{x}^{T}A\vec{x}=1$ は「2×2 の行列どうしの等式は描けません（成分ごとに書いてください）」と誤る。$\vec x$ を 1 つの数 $x$ と読み、左辺が $x \cdot A \cdot x$（$2 \times 2$）になるため
    （`equation.rs` の `split_vector_relations`）。`ᵀ` は `^T` として読める（`parser.rs`）
- **触るファイル**: `core/src/equation.rs`（読み分けと文）・`core/src/linear_map.rs`（分類と主軸の部品。LX0 の `analyze` と LX3 の固有ベクトルを使う）、`web/src/lib/latex.ts`（`\top`・`\intercal` を `^T` に）、
  `web/src/lib/ExpressionItem.svelte`（⚙ のチェック）、`core/tests/quadratic_form.rs`（新規）、`web/src/lib/latex.test.ts`
- **やること**
  1. 書き方: `\vec{x}^{T}A\vec{x}`・`\vec{x}^{\top}A\vec{x}`・`\mathbf{x}^\top A\mathbf{x}`・`\vec{x}\cdot A\vec{x}`（内積の形）を、$A$ の大きさ（$2 \times 2$ なら $(x, y)$、$3 \times 3$ なら $(x, y, z)$）の列ベクトルに置き換えて読む。
     関係は `=`・`<`・`\le`・`>`・`\ge`（不等式は領域。今の陰関数の不等式と同じ）。右辺は数・スライダー・式でよい。$A$ は名前（定義の行）でも、直に書いた行列でもよい。
     LX1 と同じく、左辺の $\vec x$ は束縛する文字として読み、`\vec{x}` の定義は見ない（6 章「名前のぶつかり」）
  2. 描く物は今の陰関数の曲線・曲面のまま（式を成分の 2 次式に展開して渡す）。その上に、⚙ のチェック「主軸」（既定はオン）で、
     対称部分 $S = \tfrac12(A + A^\top)$ の固有ベクトルの直線（原点を通る。役 `Eigen` と同じ紫）と、楕円・楕円面のときは半軸の端の点（$\pm\mathbf v_i/\sqrt{\lambda_i/c}$）を足す
  3. 種類の文（式の下。$c$ は右辺の値。許す誤差は LX0 と同じ $\max\lvert s_{ij}\rvert \times 10^{-9}$）:

     | 条件（2×2。$\lambda_1 \ge \lambda_2$） | 文 |
     |---|---|
     | $c > 0$、$\lambda_2 > 0$ | 楕円（主軸 $(1, 1)$ の向きに半軸 $0.577$、$(1, -1)$ の向きに半軸 $1$） |
     | $c > 0$、$\lambda_1 > 0 > \lambda_2$ | 双曲線（主軸 …。漸近線の傾き …） |
     | $c > 0$、$\lambda_1 > 0 = \lambda_2$ | 平行な 2 直線 |
     | $c > 0$、$\lambda_1 \le 0$ | 点が無い（左辺はいつも 0 以下） |
     | $c = 0$ | 原点だけ／交わる 2 直線／1 本の直線／平面全体（固有値の符号で） |
     | $c < 0$ | $-A$ と $-c$ に直して上と同じ |

     $3 \times 3$ は、楕円面・一葉双曲面・二葉双曲面・楕円柱・双曲柱・平行な 2 平面・点が無い、を同じ考えで。ベクトルは `nice_vector` で見やすくし、数は 2.4 の言い切り方
  4. 固有値の文（「固有値 3, 1」）も添える。$A$ が対称でないときは「$A$ は対称でないので $\tfrac12(A + A^\top)$ で考える」と 1 行
- **やらないこと**: 主軸の向きへ回して標準形に直す動き（線形写像の行と組み合わせればできる。サンプルで見せる（LX8 の後なら README だけ））、
  1 次の項のある 2 次曲線（$\mathbf x^\top A\mathbf x + \mathbf b \cdot \mathbf x = c$。平行移動が要る）、$4 \times 4$ 以上
- **完了の条件**（`core/tests/quadratic_form.rs`）
  - $\vec{x}^{T}A\vec{x}=1$（$A = \begin{pmatrix}2&1\\1&2\end{pmatrix}$）が、$\begin{pmatrix}x&y\end{pmatrix}A\begin{pmatrix}x\\y\end{pmatrix}=1$ と同じ点の集まりになる（陰関数の点の差が $10^{-9}$ 以内）。`\top`・`\mathbf`・内積の形も同じ
  - 文: 上の $A$ で「楕円」と半軸 $1/\sqrt3$ と $1$、主軸 $(1, 1)$・$(1, -1)$。$\operatorname{diag}(1, -1)$ で「双曲線」。$\operatorname{diag}(1, 0)$ で「平行な 2 直線」。$-I$ で「点が無い」。
    $\begin{pmatrix}0&1\\0&0\end{pmatrix}$（対称でない。$xy = 1$）で双曲線と「対称でないので」の文。$\operatorname{diag}(1, 2, 3)$ で楕円面、$\operatorname{diag}(1, 1, -1)$ で一葉双曲面、$\operatorname{diag}(1, -1, -1)$ で二葉双曲面
  - 主軸の点が曲線の上に乗る（陰関数の値が $10^{-9}$ 以内で $c$）
  - $\vec x$ を定義した行があっても、2 次形式の行の読み方は変わらない
  - 手で確認: 成分のスライダーを動かすと、楕円が双曲線に変わる所で文が変わり、主軸が回る。2D と 3D の両方。⚙「主軸」を切り替えても位置がずれない
- **壊してはいけないもの**: 今の陰関数の曲線（$\begin{pmatrix}x&y\end{pmatrix}A\begin{pmatrix}x\\y\end{pmatrix}=1$ の書き方の点の位置）、行列の等式の誤りの文（2 次形式でない形）、`\vec{x}\mapsto A\vec{x}`（LX1）、`@eig`、内積 `\cdot` のほかの使い方（`notation.rs`・`stage7.rs` が変更なしで通る）
- **README**: 「線形写像の図」の後に「2 次形式」の段落（平たい説明つき。楕円の半軸が $1/\sqrt\lambda$ になる理由を 1 文）。サンプルは LX8 の群に 1 つ足す（LX8 が先に済んでいれば、ここで足す）

## 6. 危ない所

- **途中で潰れるのは間違いではない**: $\det A < 0$ の $2 \times 2$ は、裏返る前に必ず 1 度直線に潰れる（2.2）。180° の回転 $-I$ は 1 点に潰れる。
  「壊れた」と思われやすいので、式の下の文（LX2 の 2・4）と README で先に伝える
- **回転が縮んで見える**: 「まっすぐ」で動かしたとき（D2）。90° の回転は $s = 0.5$ で面積が半分。既定（自動）は回転を含む行列を回転として動かすので起きない（LX9）。「まっすぐ」を選んだときは、行列式の動く行（LX2）に「まっすぐ動かすため」と添える
- **回転として動かす道の向きの跳び**: 角は $(-\pi, \pi]$ の短いほうへ回るので、成分のスライダーで回転が 180° をまたぐと、回る向きが左回りから右回りへ急に変わる（ちょうど 180° は左回りに決める。LX9 の 2）。間違いではないが、README に書く。$\det A$ が 0 に近い行列は極分解の $Q$ が数値で揺れるので、許しより小さければ回転として、を選べなくする（LX9 の 1）
- **2 つの道で固有ベクトルの絵が違う**: 回転として動かすと、固有ベクトルの直線（LX3）の上の点は途中で直線から外れる。自動では固有値が全部正の実数の行列はまっすぐなので、対称・せん断の例では起きない。$\operatorname{diag}(-1,-2)$ のような行列で固有ベクトルの動きを見たいときは「まっすぐ」を選ぶ、と LX3 の README に書く
- **`\mapsto` の読み分け**: 今は `f\colon x\mapsto …`（関数の定義）と `z\mapsto …`（等角写像）の 2 つ。ここに `\vec{x}\mapsto A\vec{x}` を足し、文書 13 が `f\colon A\to B,\ x\mapsto …` を足す。
  判定は「左辺の形」で決め、順番は (1) 名前つき（`\colon`）、(2) 左辺がベクトル（`\vec`・`\mathbf`・組）、(3) 左辺が 1 文字、にする。`latex.test.ts` に、今の 2 つが変わらないことを必ず入れる
- **表と裏**: $\det K(s) < 0$ のとき、三角形の回る向きが逆になる。法線は余因子行列で一緒に反転するので面の陰は保たれるはず。立体の表裏の決め方
  （`plan-hard-tasks.md` の S14 の `signed_volume` と、表裏を入れ替える `uniform`）は、座標系を選んだ式では `solid` が立たない（`lib.rs` 1423 行あたり）ので働かない見込みだが、
  食い違うと中と外の色が入れ替わる。LX5 の手での確認に、$\det < 0$ の行列で写した立体（`x^2+y^2+z^2<1`）を入れる
- **潰れた瞬間の法線**: $K(s)$ が潰れていると余因子行列を掛けた法線が 0 になる。`moveNormals` が `null` を返し、`vertexNormals` で作り直す。それでも面積 0 の三角形の法線は 0 なので、
  潰れた面は暗く見えうる（線として見えていれば問題ない）
- **図形の端が見える**: 写される式は表示範囲の箱で作るので、縮む行列では、箱の端で切れた所が画面の中に入ってくる（今の座標系と同じ。作る範囲を追従させている）。
  部品の格子は $f$ 倍に広げて作る（D6）ので起きない。README に「写される式は、表示範囲の中の部分だけ」と書く
- **2 つの入口**: M7 の「この行列を座標系として使う」（`target` の道）と、LX5 の「線形写像: x ↦ A x」（鍵の道）が並ぶ。同じ絵になることを LX5 のテストで守り、README で使い分けを 1 行で書く
  （ふつうは新しいほう。座標系の式を自分で書き換えたいときだけ古いほう）
- **特異値の軸は $s = 1$ でだけ楕円の軸**: 途中の $K(s)$ の特異ベクトルは $A$ のものと違うので、橙の 2 本は途中では楕円の軸から外れ、最後に重なる。間違いではない（LX3 の README に書く）
- **固有値が実数と複素数の境**: 判別式が 0 に近い行列（せん断に近い回転など）は、固有値の数値の誤差で「実数 2 つ」と「複素数の組」が入れ替わる。今の `eigenvalues` のまとめ方（近い根を重複度にする）をそのまま使い、
  線の本数が成分のスライダーでちらつくのは許す。文は数値なので「≈」の言い切り方を守る（2.4）
- **名前のぶつかり**: `\vec{x}` というベクトルを定義している人がいる。線形写像の行の左辺は束縛する文字として読み、定義は見ない（LX1 の 1）。右辺の行列の名前は定義を使う
- **キャッシュの鍵**: `req.linear`（間隔・順に写す）を `shapeKey` の `base` に足し忘れると、「順に写す」を切り替えても絵が変わらない
- **押した点の値（N4）**: 写される式の「押すと値」は、動かした後の位置で当たりを取る（`notePickData` に `morphed` の結果を渡している）。出る値が元の座標か写した先かは、今の座標系と同じ扱いのままにする（この文書では変えない）

## 7. ほかの計画との関係

| 計画 | 関係 |
|---|---|
| `plan-hard-tasks.md` 10.1 の「行列（`pmatrix` など）の描き方は未定」 | M7（`plan-math-notation.md` 3.4）が止まった絵（列ベクトル・平行四辺形・核と像・連立一次方程式）と「座標系として使う」を入れた。この文書が、動く絵（写す・潰す・裏返す）を足して埋める |
| `plan-math-notation.md` の M6・M7 | 行列の計算（`expand/linalg.rs`）と数値の掃き出し（`linalg.rs`）をそのまま使う。行列の定義の行・`@det`・`@ker`・`Im`・`@eig` の行は変えない。M7 の「座標系として使う」は残す（D7） |
| 文書 8（`plan-exact-areas.md`）の LA0・LA1 | 厳密な行列式・逆行列・固有値・対角化は、今の行の右下に出る。線形写像の行は数値だけ（D5）。将来、線形写像の行の止まった文を厳密値に替えるなら、LA0 の `EMat` と LA1 の `eigen` を使う（別の計画） |
| 文書 4（`plan-visual-extras.md`）の C0〜C2 | 行の書き方（`\mapsto`）・移行のスライダーと ▶・座標系の一覧に自動で入れる・保存の仕方を、同じ形にする。違いは、行き先を配列（`target`）でなく行列（鍵）で持つこと（2.2）。等角写像の側は変えない |
| 文書 12（積分の見せ方。持ち上げる・幕を広げる） | どちらも `setMorph`・`morphed` の道に乗る移行。文書 12 の「持ち上げる」は線形でない（$z = \lambda f$）ので `target` の道、こちらは鍵の道。`morphed` の同じ所（`mix`）を触るので、後から実装するほうが先の形に合わせる。段のある再生（文書 12 の「通して再生」と LX7 の 3）は、先に作ったほうの部品を使う |
| 文書 13（二項関係と写像） | **重なる所が多い**。(1) 書き方: 文書 13 の `f\colon A\to B,\ x\mapsto …` と、ここの `\vec{x}\mapsto A\vec{x}`。読み分けは 6 章の順番。成分で書いた $(x, y)\mapsto(2x + y, x + 2y)$ は文書 13 の 2D の写像で、1 次式（定数の項なし）と分かったら、文書 13 がこの文書の図（`linear_map::analyze`・部品）を呼べる。(2) 像: 「図形を写す」（LX5）は文書 13 の像 $f[A]$ の線形の場合。(3) 逆像: 核に平行な線が 1 点に潰れる絵（LX4）は、逆像 $f^{-1}[\{\mathbf y\}]$ と、$\mathbf x \sim \mathbf x' \iff A\mathbf x = A\mathbf x'$ の同値類そのもの。文書 13 の「逆像の個数の色分け」を線形写像に使うと、0 個（像の外）・1 個（可逆）・無限（潰れる）になる。(4) 単射・全射: LX4 の文（階数から決める）と、文書 13 の判定の行の言葉をそろえる（「単射」「全射」。数値で決めたものは「≈」）。(5) 同値類から商へ: $\mathbb R^2/\ker A \cong \operatorname{Im}A$ は、文書 13 の 5 の例になる。先に実装したほうの言葉と式の下の行の形に、もう一方が合わせる |
| 文書 10（2D 表示の拡充） | 格子の間隔は表示の方眼の間隔を使う（D6）。文書 10 が目盛り・方眼の決め方を変えたら、`linear_style` に渡す値もそれに合わせる |
| 文書 11（集合の境界） | 可逆な線形写像では、像の境界は境界の像（$\partial(AS) = A(\partial S)$）。`\partial V` の行も、ほかの式と同じく LX5 で写せる（特別な扱いは無い） |
| 文書 1（`plan-riemann-topology.md`）の U1 | 関係なし（商の図は文書 13 経由） |
| 文書 3（`plan-fractal-hyperbolic.md`）の IFS | IFS のアフィン写像 $\mathbf x \mapsto A\mathbf x + \mathbf b$ は、線形写像に平行移動を足したもの。この文書は平行移動を扱わない（下の「後の候補」）。IFS の写像の入力の形（行列とベクトル）は文書 3 が決める |
| 文書 5（性能） | 関係なし（部品は数千点。写される式は計算し直さない） |
| 後の候補（この文書ではやらない） | (1) （D2 の決定で LX9 に入れた。極分解の「回転として動かす」道）。(2) アフィン写像 $A\mathbf x + \mathbf b$（鍵を $3 \times 4$ に）。(3) 基底の取り替えの図（$P^{-1}AP$。固有ベクトルの格子で見ると、軸の向きへの伸び縮みになる）。(4) 2 次形式 $\mathbf x^\top A\mathbf x = 1$ の楕円・双曲線と固有値。(5) $\dot{\mathbf x} = A\mathbf x$ の相図を固有値で分類（鞍・結節・渦。常微分方程式の行と流れの絵はもうある）。(6) 画素ごとの描き方（GPU）のまま写す（画素の座標に $K(s)^{-1}$ を掛ける）。(7) 4 次元以上 |
