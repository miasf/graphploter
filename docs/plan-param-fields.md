# 計画: 数だけの欄にパラメータを書く

> この文書の群・欄の名前は、2026-12-25 の分け直しの前のもの。今の欄は [文書 38](plan-sample-regroup.md) の「5. 旧い欄と新しい欄の対応」で引く

文書 20（`docs/plan-roadmap.md`）。表示範囲・細かさ・回転の中心・断面の位置・色の設定・小窓の範囲など、今は値を数で持つ欄に `a`・`2a+1` のような式を書けるようにし、
スライダーを動かすと欄の値も付いていくようにする。式の欄と同じ「a のスライダーを追加」も出す。
不具合直しの段の BF23（`docs/plan-bugfix.md` の 3.3）で、式の欄には全部でボタンを出し、数だけの欄は説明の文（title）だけにした。その続き。
2026-12-16 に利用者が「別の段として計画して入れる」と決め、順番は式・概念集の後（2026-12-16）。

1 ステップ = 1 PR の指示書にする。ステップの名前は **PF0〜PF4**（param fields）。各ステップの「担当」は `docs/agent-tiers.md` の段階。
各ステップの「実装の土台」は関数の形・データの形・処理の流れの下書きで、**出発点であって命令ではない**。コードを読んで合わない所は直してよく、そのときは 0 章に「計画との違い」を書く。

**締め切り**: 2027-01-03（2026-12-18 の時点で残り約 16 日）。この文書は作業者の日数で約 3.75 日、2〜3 人で 2 日（4 章）。詰まったら PF3 を後へ回してよい。

**この文書の芯**

- **欄に書いた式は、式の行と同じ名前（スライダー・定義した関数）で計算する**。$a$ を動かすと、欄の値は今の set 関数を通って入る（欄を手で書き換えたのと同じ道）
- **計算エンジンには今までどおり数を送る**。式は画面の側で値にする（スライダーの範囲の式 `SliderStyle.bounds` と同じ作り）。`PlotRequest` も計算エンジンも変えない
- **保存は今の数をそのまま残し、式は別の欄に足す**。古い版で開いても、保存した時の数で開く
- 位置を動かさない（`docs/ui-layout.md`）・利用者の設定に上限を付けない・新しい記法は足さない（キーボードは今のまま）

## 0. 進み具合（実装の記録）

| ステップ | 状態 | メモ（計画との違い） |
|---|---|---|
| PF0 | **済み（2026-12-18。ブランチ pf0）** | 土台 `web/src/lib/fieldExprs.ts`（表・`applyRule`・`evalField`・`affected`・`validFieldExprs`・`valueLine`）、`NumberInput` の `expr`・`onExpr`・`exprState`、欄の下の 1 行の部品 `FieldExprLine.svelte`（新規。PF1・PF2 も使う）、App の `fieldExprs`・`fieldState`・`bindField`・`updateFieldExprs`・`evalFieldKeys`・`applyDomainExprs`、保存の `fieldExprs`（全体と式ごとの検査）、台本 `web/scripts/check-param-fields.mjs`（PC 1400×860・スマホ 390×844 で表示範囲の 6 欄が (1)〜(6) を通る・-a・a で a を 2 → −2 にしても逆にならない・2π は結ばない・古い保存は数で開く・console の誤り 0）。`check-sheet.mjs`・`check-tap-guard.mjs`・`check-keyboard.mjs` も通る。**時間**: 6 欄（PF0 で結べるのは表示範囲の 6 つだけ）を `a` の ▶ で動かし、1 回の中央値は計算 0.4 ms（3 回とも）・`setDomain` まで入れて 0.6〜3.7 ms（後者は型の検査と並べたときで、表示範囲を変える画面の仕事が揺れる。headless の Chrome。`performance.now` の刻みは 0.1 ms）。10 欄に直すと計算は約 0.7 ms で目安の 1 ms 以下。<br>**計画との違い**: (1) `affected(exprs, states, names)` は式のある鍵だけを見て、誤りの欄・まだ計算していない欄も返す（下書きの `errorKeys()` をまとめた）。`evalField(latex, evaluate)` は onReady を持たず、App の `evaluate` が `evalValue` の onReady（`refreshFieldExprs`。同じ関数で待ちを 1 つに）を包む。(2) `GLOBAL_SETTERS` の表は、鍵が動的（`group.${id}.…`）なので `globalField(key)` → `{ get, set }` の関数にした（PF0 では空。PF1 が足す。値が `get()` と同じなら set を呼ばない）。(3) 表示範囲は 6 つを組で入れる `applyDomainExprs`（式の欄は計算した値・ほかは今の値で組を作り、10³⁸・最小 ≥ 最大なら前の組のまま）。理由は欄ごとでなく 1 行の `domainExprNote`。打っている途中の描き直しは `setBound` と同じ 300 ms、a から来たら 0（D3）。(4) 3D のフラクタルに表示範囲を合わせる `fitDe` は、表示範囲を式で決めている間は合わせない（外さない）。表示範囲を決めるサンプル（`view`）は D4 のとおり外す。(5) 欄の下の誤りの行は、ボタンがあれば「（パラメータとして定義してください）」を省き、値の行と誤りの行を同じ高さ（24 px）にした（スマホでキーボードを出したまま下へ送ったカードの中で、ボタンを押すと行が縮んで中身が 6 px 動いたため）。(6) `EditableValue` に `field`・`fieldScope`（`FIELD_RULES` で丸め・そろえ）を足した。まだ使う欄は無い（PF1〜PF3 で欄をつなぐときに min・max・integer から替える）。C の欄の鍵（`de.*`・`paint.*`・`palette.stop.*`・`fractal.box.*` など）は仮の名前で、保存に書く所がまだ無いので PF3 で直してよい。(7) 座標 `x` を書いた欄は結ばず、今までどおり欄が赤くなるだけ（ボタンなし。D7 のとおり）。`f(a)+1`（定義した関数）は値になり、定義を書き換えると付いていく。複素数の値は「実数の値になりません」。(8) スマホでキーボードを出したままだと、欄の下の 1 行はカードの見えている所より下にある（今の `domainError` と同じ。カードの中を送ると見える）。`check-sheet.mjs` に足す 1 つは PF4（D9）。 |
| PF1 | **済み（2026-12-18。ブランチ pf1）** | A2〜A13 の欄に式: 設定のカードの細かさ・陰関数の細かさ・範囲で重ねる枚数・4 次元の遠近感・遠近感・切り口の位置・断面の値（`slice.k`）、回転のパネル（全体 `rot.ij`・`center.k`、グループ `group.<id>.…`、式だけの回転は `item.fieldExprs` の `rot.ij`・`center.k`）、座標系の移行 `coord.<id>.morph`、2D 断面の位置、小窓の範囲（`readPaneRange` が `evalValue` でパラメータと定義を使う）。式の間はスライダーと ▶ を使えなくし（つまみは値に付いていく。title「欄の式で決めています（欄に数を書くと式が外れます）」）、▶ の再生中に式を書くと止める。欄に数を書く・⟲・「回転をリセット」で外れる。グループ・座標系を消したとき・次元を減らしたときに持ち主の無い鍵を外す（`staleLayoutKeys`）。台本 `web/scripts/check-param-fields-pf1.mjs`（新規。`check-param-fields.mjs` から呼ぶ。単独でも流せる）で 13 欄が PC 1400×860・スマホ 390×844 で (1)〜(6) を通り、式だけの回転の ▶ が式で止まって ⟲ で外れる、小窓の範囲 `-c`・`c` に「c のスライダーを追加」・c を 1 → 3 で ±3、console の誤り 0。`check-sheet.mjs`・`check-tap-guard.mjs` も通る（PF2 を取り込んだ後）。**時間**: 10 欄（遠近感・4 次元の遠近感・切り口・断面の値 w・回転角 3 つ・中心 2 つ・座標系の移行）を `a` の ▶ で動かし、1 回の中央値は計算 0.5 ms（目安の 1 ms 以下）・set 関数まで入れて 1.3〜1.4 ms（PC・スマホ。headless の Chrome。回転・遠近感・切り口を画面に入れる仕事）。速い道: `a` の ▶ 3 秒で 2D 断面の位置が 157〜169 回・断面の値 w の速い道（`sliceFastSkips`）が 314〜338 回動き、その間の 4 次元の球の頼みは 0 回。細かさ・枚数のように全部の行を描き直す欄は、今の粗い描き方に乗る（`shapeChanging` に再生中のパラメータが入る。上限は付けない）。<br>**計画との違い**: (1) 回転角の鍵は組の番号でなく 2 つの座標の番号 `rot.ij`（`rot.01` は xy。次元を変えると組の番号がずれるため）。2D 断面の位置は平面ごとの鍵 `flat.pos.<平面>`・`flatCoord.<座標系>.pos.<座標>`（平面を替えると位置は平面ごとに覚えているので、式も平面ごと。`FIELD_RULES` の 2 つを替えた）。(2) 全体の欄は PF0 の `globalField(key)` に足し、回転は `rotationField(gid, key)` を全体・グループ・式だけで共通にした。式だけの回転は PF2 の `itemField` に 1 行足した。`evalFieldKeys` は PF2 の行の欄と同じく先に全部を計算してから set 関数を呼ぶ（時間の「計算」は式だけ）。パネルへの渡し方に `fieldExprs.ts` の `FieldBinding`・`FieldHost`（`of(key)`・`onAddSlider`・`listNote`）と、App の `fieldBinding`・`rotationFields`・`settingField`・`dropFieldKeys` を足した。(3) `FieldExprLine` に `twoLines`（誤りと値の行を同じ 2 行の高さにする）を足した。回転・次元・座標系のパネルと設定のカードは狭く、誤りの行が 2 行に折れてボタンを押すと 1 行に縮み、下の操作が動く・下まで送ったカードの中身が送り直されたため。欄の下の 1 行はパネルの一番下（回転は「回転をリセット」の下）にまとめた（角の行のすぐ下に出すと、行が出入りするたびに下の角が動く）。(4) 小窓の範囲のボタンは PF2 の `onFieldAddSlider(名前, false)`（⚙ の欄なので一覧の一番上。D5）。(5) 式だけの回転の 1 行は PF2 の D10 の「a のスライダーは式の一覧にあります」を付ける。式がグループに入ったら、その式だけの回転の式は外す（回転を使わなくなるため）。(6) 台本の位置の比べは、送りの入れ物の中の位置で比べ、送りの差は 1 px まで許す（スマホで下まで送ったカードで、高さに端数（548.56 px）があると、押した後の描き直しで送りが 1 px 戻る。中身の高さは同じ）。(7) 台本は PF0・PF2 と行がぶつからないよう別のファイルにした。 |
| PF2 | **済み（2026-12-18。ブランチ pf2）** | 式ごとの欄の作り: `item.fieldExprs`（保存）・`item.fieldState`（保存しない）、App の `itemField`（鍵 → 今の値と set 関数。⚙ の on… と同じ道）・`evalItemFieldKeys`・`bindItemField`・`addFieldSlider`、`ExpressionItem` の `onFieldExpr`・`onFieldAddSlider` と B の 16 種類の欄（`fieldProps`）・欄の下の 1 行（`fieldLineRows`）、`fieldExprs.ts` の `savedItemFieldExprs`・`itemFieldPlace`・`itemFieldLabel`、単体テスト `fieldExprsItem.test.ts`（新規。PF0 の `fieldExprs.test.ts` と行がぶつからないよう分けた）、台本 `check-param-fields.mjs` の `ITEM_FIELDS`（B の 17 欄。色の範囲は両端・色のずれは脱出時間と敷き詰めの 2 か所。場面を保存の形で開き直して流す。`--part b` でそれだけ）。PC 1400×860・スマホ 390×844 で全部の欄が (1)〜(6) を通る（x₀ は (4) の代わりに「開き直すと式が無い」）。面の濃さ `10a` で a を 3 → 8 にすると面の `uFillOpacity` が 0.3 → 0.8、リーマン和の n に `100a` で a = 5 → 400 と「1〜400 にそろえました」、行を足して消しても面の行の式が残って a に付いていく、console の誤り 0。`check-sheet.mjs`（1 回目は最初の読み込みで「Execution context was destroyed」で止まり、流し直して通った）・`check-tap-guard.mjs`・PF0 の表示範囲（`--part a1`）も通る。**時間**: 1 つの行の 10 個の欄を a の ▶ で動かし、1 回の中央値は計算 0.2〜0.3 ms・値を入れるまで 0.5〜0.6 ms（PC・スマホの幅で 3 回。headless の Chrome。`performance.now` の刻みは 0.1 ms）。目安の 1 ms 以下。<br>**計画との違い**: (1) 下書きの `ITEM_SETTERS` の表は、PF0 の `globalField` と同じく `itemField(it, key)` → `{ get, set }` の関数にした（鍵が `slice.<名前>`・`grid.spacing.<軸>` と動的なため）。set が文を返したら値を入れなかった・変えた理由として 1 行に足す（色の範囲で最小 ≥ 最大は前の範囲のまま、格子線の間隔の「表示範囲の 1/400 にそろえました」）。行の欄は先に全部を計算してから入れる（色の範囲の両端を同じ a の組で入れる。表示範囲と同じ）。(2) B1（x₀）の「別の覚え」は作らず、`item.fieldExprs` に入れて保存するときに落とす（`savedItemFieldExprs`。`UNSAVED_ITEM_FIELDS`）。(3) B1〜B3（x₀・n・この式の断面の値）は ⚙ でなく行の中の欄なので、1 行は行の中の操作のすぐ下に出し、「a のスライダーを追加」は行のエラーのボタンと同じく行のすぐ上に足して（`addSlider`）、押した行が画面の同じ高さに残るよう一覧を送る（`stepRow` と同じ。`noteLayoutShift`）。PC で一覧が短く送れないときは、足した行の分だけ行が下がる（台本は PC の行の中の欄だけ、行の中の並びが同じことを確かめる。スマホは位置そのものが同じ）。⚙ の欄は D5 のとおり一番上（⚙ の間は一覧が隠れている）。D10 の文は ⚙ の欄だけ（`FieldExprLine` に `listNote` を足した）。(4) 1 行はタブ（見た目・格子線）の下の端に、式で決めている欄の数だけ並べ、`keepTallest` の箱に入れた（誤りの行はボタンが折り返して 2 段、値の行と高さが違い、下の端まで送った ⚙ の中身がボタンを押すと 12 px 下がったため。欄を外したときだけ縮む）。(5) 欄が式の間、その欄の range と ▶（x₀・n）を止め、title「欄に式を書いています（欄に数を書くと式が外れます）」。n の ▶ の再生中に式を書いたら止める・x₀ は App の `bindItemField` で止める。この式の断面の値の ×・色の範囲の「自動に戻す」は式も外す（⟲ と同じ）。(6) B の `EditableValue` は `min`・`max`・`integer` をやめて `field`・`fieldScope="item"`（`FIELD_RULES`）にした（部品と App が同じ表）。面の集まり（媒介変数 4 つ以上）の分割数は u・v を同じにするので鍵を `grid.division.uv` にした。(7) PF0 の `updateFieldExprs` の頭の「全体の式が無ければ戻る」を外し、行ごとの欄も回すようにした（関数の形は同じ）。行の複製・消した行を戻したときも結果を作り直す。(8) 行が自分のパラメータを使う式は誤り（`evalItemFieldKeys` が自分のパラメータを除いて計算。パラメータの行には ⚙ が無いので画面では起きにくい）。(9) 確かめ用に `?framestats` の `window.__itemField(行の番号, 鍵)`（欄と同じ単位の今の値）と `__view2d().fields.items` を足した。 |
| PF3 | **済み（2026-12-22。ブランチ pf3）** | C の 21 種類（`ExpressionItem` の C1〜C10、`DePaint` の 4 つ、`FractalPaint` の 6 つ、`PaletteStrip` の止まりの位置）の `type=number` を `EditableValue`（`field`・`fieldScope="item"`）に替え、PF2 の `itemField` に C の鍵の get・set（今の on… と同じ道: `setNestStage`・`setConformalGrid`・`setFractal`・`setIfsPoints`・`setSetTerms`・`setRiemannSheets`・`setBasin`・`setFtle`）を足した。部品へは `fieldExprs.ts` の `ItemFieldHost`（`props`・`move`）で渡す（ExpressionItem の `itemFields`）。単体テスト `fieldExprsC.test.ts`（新規。決まりの表・0 より大きい値だけの欄・名前・保存・止まりの並べ直しと鍵の付け替え）。台本 `check-param-fields.mjs` の `ITEM_FIELDS` に C の 22 欄（始めの点の範囲は x₀ と y₁、`c: true`。`--part c` でそれだけ、`--extras-only` で下の確かめだけ）と `checkCExtras`。PC 1400×860・スマホ 390×844 で全部の欄が (1)〜(6) を通る。脱出半径 `2a` で a を 1 → 2 にすると R が 2 → 4 になり、その行の頼み（`__view2d().requests`）が 1 回増える。配色の止まり（0・0.3・0.6・1）の 2 番目を `a/10` にして a を 8 にすると 0.6 を追い越し、式は 3 番目の止まりに付いていく（a = 1 で 2 番目に戻る）。止まりを消すと付いていき、別の配色を選ぶと外れる。吸引域の時間 `10a` で a = −1 は前の値のまま理由。段 m の ▶ は式を書くと止まり、式の間は ▶ と range を使えない、チェックを外すと式も外れる。console の誤り 0。`check-keyboard.mjs`（320・390・1280）・`check-sheet.mjs`・`check-tap-guard.mjs` も通る。**前後の位置**: 台本（リポジトリの外。PF3 の前のコードを別のポートで立てて比べた）で、C の欄のある 15 の場面の ⚙ の見た目のタブの最初の操作・‹ 式一覧・タブ・シートの上端が、PC とスマホで前と同じ（配色の帯の編集を開いた中は、止まりの行の高さが欄の高さで少し変わる）。**時間**: 1 つの行（脱出時間・罠で塗る）の C の 10 個の欄を a の ▶ で動かし、1 回の中央値は計算 0.5〜0.6 ms（目安の 1 ms 以下）・値を入れるまで 2.4〜2.9 ms（PC・スマホ。headless の Chrome）。値を入れる所が PF2（0.5 ms）より長いのは、色の欄ごとに `setFractal` が `viewer.setStyle` を呼ぶのと、脱出半径が行の頼み（粗い描き方）を出すため（今の欄を手で打つのと同じ道。まとめはしない）。<br>**計画との違い**: (1) C の鍵は欄ごとにし、PF0 の仮の名前を直した: DePaint は `de.period`・`de.bands`（罠の帯の数）・`de.shift`・`de.steps`（段の数）、FractalPaint は `paint.period`・`paint.steps`・`paint.rgb.k`・`paint.trap.k`・`paint.bands`・`paint.stripe`、止まりは配色ごとに `palette.stop.k`・`insidePalette.stop.k`・`divergePalette.stop.k`（同じ `FractalOptions` の値でも欄の決まりが違う: DePaint の色のずれは 0〜1 に回し、B の `fractal.shift` は 0〜1 にそろえる）。(2) もとの欄が 0 以下を受けずに前の値のままだった欄（時間・周期・帯の数・RGB の倍率）は、決まりに下限を書かず（下限 0 にそろえると使えない 0 になる）、`POSITIVE_ONLY` の欄は App が入れずに理由「0 より大きい値にしてください（前の値のままです）」を 1 行に足す。手で打つ欄も同じく受けない。ほかの欄は決まりの表でそろえる（IFS の点の数・始めの点の数の 0 は前は無視、今は 1 にそろえる）。(3) 止まりは位置で並べ直すので、並びが変わったら式の鍵を付け替える（`sortStops`・`moveKeys`。App の set と `PaletteStrip` の編集の両方。App の `moveItemFields`・ExpressionItem の `onFieldMove`）。止まりを消すとその式は外れ、別の配色（用意した・保存した）を選ぶと止まりの式は全部外れる。止まりに式を書くと、先に今の配色をこの式の配色として書く（既定・借りている内側の配色でも App が止まりを持てるように）。(4) 使えない間の欄（段 m の極限・始めの点の範囲の自動・罠の形が点でない）は `EditableValue` の `disabled`（新規。`inert` で薄く、同じ所・同じ大きさ）。段 m は前は欄を空にすると極限だったが、極限は左のチェックだけで選ぶ（欄は極限の間 1 を薄く出す）。外す: 段 m のチェックを外す・始めの点の範囲を自動にする・罠の点を既定に戻す・止まりの式は上の (3)。(5) 段 m の ▶ の再生中に式を書いたら止める（`bindItemField`）。式の間は段 m の range と ▶ を使えない。(6) ブラウザの上下の矢印は無くなった。入れ子の段・リーマン面の枚数は range（段 m）・欄に数を書けば足りるので、利用者に聞くことは無い（2 の 2）。(7) 罠の点の「罠の点を既定に戻す」と「（今は既定）」は、既定の間も場所を取ったまま（ボタンは押せない）にした。「a のスライダーを追加」で罠の点が決まるとボタンが出て、下まで送った ⚙ の中身が 30 px 上へずれた（スマホ。前から数を書いたときも同じだった）。 |
| PF4 | **済み（2026-12-22。ブランチ pf4）** | 区切り。(1) 台本 `check-param-fields.mjs` を全部の欄で流した（対象 50 種類: A1〜A13・B・C。PC 1400×860・スマホ 390×844。表示範囲 6・全体の設定の残り 13（PF1 の台本）・式の ⚙ と行の中の欄の B・C の 37 種類のほか、2π は結ばない・-a・a・古い保存が数で開く・▶ の再生中に式を書くと止まる・小窓の範囲・脱出半径の頼みの数・配色の止まりの付け替えなど）。console の誤り 0。(2) `check-sheet.mjs` に 6 番を足した（スマホで設定のカードの表示範囲の欄に `a` を書き、「a のスライダーを追加」を押す前後で、シートの上端とカードの上端が同じ。D9）。`check-tap-guard.mjs`・`check-keyboard.mjs` も通る。(3) サンプル（D11）: 群「断面」の最後（12 個目）に「断面の位置を a で — 球の切り口の円と、半径 √(4 − a²) が一緒に動く」。`Sample.fieldExprs?`（鍵 → 式。この例は `flat.pos.2` = `a`）を足し、`addSample` が式を結んでから a の ▶ を始める。サンプルの数は 786。台本の `checkSample`（`--part sample`）で、a を止めて −1.6・0・1.2・1.9 にし、切り口の円の頂点（描いた線の頂点）の原点からの距離の平均と √(4 − a²) の差が 10⁻³ 以内（測った平均は 5 けたまで一致、頂点のばらつきは 3×10⁻⁵ 以内）、値の行の値も 10⁻³ 以内。保存して開き直すと式が残り、別の断面のサンプルを開くと式は外れる。(4) A14 の文: 計算エンジンの `plane_of` の誤りの文を「面の式には数だけを使ってください。動かすときは、位置の欄に a などのパラメータを書けます」に直した（`core/src/equation.rs` の `NO_PARAMS`・`core/tests/slices.rs`）。(5) README: 「数の欄にパラメータを書く」の段落を 1 つ足した。前の段落の「文書 20 の PF0〜PF2」は使う人の文でなくなるので消した。台本の使われていない変数 `st`（2 か所）を消した（`openPaletteEditor` は使われていた）。<br>**時間**（▶ の間の 1 回。headless の Chrome。中央値）: サンプルの位置の式 1 つは計算 0.2 ms・値を入れるまで 0.3 ms（PC・スマホ。円の 1 回の計算は 5〜6 ms）。表示範囲 6 欄は計算 0.4〜0.5 ms・値を入れるまで 0.8〜0.9 ms、全体の設定 10 欄は計算 0.5 ms・値を入れるまで 1.3〜1.5 ms、式ごとの欄 10 欄は計算 0.3 ms・値を入れるまで 0.5〜0.6 ms、C の 10 欄は計算 0.6〜0.7 ms・値を入れるまで 2.8〜3.6 ms（C の欄は配色・フラクタルの材質を入れる仕事が重い）。計算だけなら 10 欄でも 1 ms 以下。<br>**計画との違い・見つけたこと**: (1) **不具合を直した**: 2D の切り口で、パラメータだけの定数の行（`√(4 − a²)` など。値の行）が、使ったパラメータを報告せず（`used_params` が空）、a を動かしても値と図を計算し直さなかった（3D・切り口でない 2D は正しい。サンプルの値の行が付いていかなかった）。原因は `slice_into_plane`（縦の座標に 0 を入れて数だけになる行を、数で判定して「空」か「平面全体」に置き換える）が、数にした行の式から a が消えるのに使ったものに数えなかったこと。数にした行で `expand::note_names` を呼ぶようにした（`core/src/equation.rs`）。`core/tests/slices.rs` の `constant_row_in_slice_reports_its_params`（位置 0・0.5、切り口あり・なし、3 つの式）で防ぐ。(2) サンプルは「断面」の中ほどでなく最後に置いた（`samples.test.ts` が番号でサンプルを指しているため）。`samples.test.ts`・`sampleTopics.test.ts` の数を 11 → 12 に直した。(3) 前の断面のサンプルの位置の式が次のサンプルに残らないよう、`prepareSampleSlice` が `flat.pos.*`・`flatCoord.*` の式を外す。(4) 台本は部分で流せるようにした（`--part sample`、`--field 鍵` で b・c の欄を 1 つだけ）。(5) 全部を続けて流すと PC・スマホで 1 時間ほどかかり、スマホの後半で**揺れ**が出た: 1 回目は `phone domain.zmin` で欄が見つからず（再現せず）、2 回目は `phone nestStage` の (6) で、ボタンを押す前後に ⚙ の中の欄だけ 88 px 上へ動いた（シートとタブは同じ。キーボードを閉じる動き・スクロール位置の揺れと見ている）。同じ欄を 1 つだけで 7 回流すと全部通った。続きの欄・サンプルも分けて流して通った（`phone nestStage`〜`paint.rgb.0`、`paint.trap.0`〜最後と C の extras、B の extras、サンプル）。全部を 1 回で通した記録は無い。揺れの原因の確かめはしていない（スマホの長い通しだけで出る）。(6) `check-sheet.mjs` の 6 番は、つまみだけに縮めたシート（4 番の終わり）の中で流すため、カードの上端はシートより上（カードの最低の高さ 170 px）。シートと同じ所かではなく、押す前後で同じかを見ている。 |

## 1. 調べた結果（2026-12-18）

### 1.1 確かめ方

- コード: 作業ツリー `gp-iv0`（本線 0a1f872）の `web/src/lib/NumberInput.svelte`・`EditableValue.svelte`・`evalExpr.ts`・`params.ts`・`types.ts`・`persist.ts`・`App.svelte`・
  `ExpressionItem.svelte`・`SpacePanel.svelte`・`RotationPanel.svelte`・`FlatSliceBar.svelte`・`CoordPanel.svelte`・`FractalPaint.svelte`・`DePaint.svelte`・`PaletteStrip.svelte`・`LimitLesson.svelte`、
  `core/src/lib.rs` の `eval_range`・`plane_of`、`core/src/equation.rs` の `eval_constant_with`
- 画面: `npm run wasm -- --fast` の WASM、vite を 5195 番、Chrome 1400 × 860（PC の幅）。台本は playwright-core で自分で書いた（リポジトリの外。コミットしていない）
- **確かめていないこと**: スマホの幅の画面（コードの読みだけ）、欄の式を計算する時間（PF0 で測る）、パラメータを定義した状態での小窓の範囲の欄（コードの読みだけ。1.4 の 6）

### 1.2 BF23 がしたこと（式の欄のボタン）

- 計算エンジンの誤り「変数 'a' はここでは使えません」から、`evalExpr.ts` の `noteMissing`（WASM の `missing_names`）・`missingOf` が足りない名前を集め、
  `params.ts` の `missingParams`（`paramNameOk`。x・y・z・e・i・w… は除く）・`addButtons` がボタンにする（スライダーの名前はまとめて 1 つ「a, b のスライダーを追加」、
  呼び出しの形の名前は「f(x) の定義を追加」を 1 つずつ）
- ボタンは `addSlider`（行の上に足す）か `addSliderTop`（一覧の一番上に `a=1` の行を足す。設定の欄から）を呼ぶ
- ボタンが出る所: 式の行（`ExpressionItem`）・スライダーの範囲と刻み（`ParamControl`）・座標の「範囲で重ねる」（`SpacePanel`）
- 数の欄（`NumberInput`）は、名前の誤りのときに title を「この欄は数と π などの定数で書きます（a などの文字・スライダーは使えません）」にするだけ。ボタンは無い
- 3.3 の決め（2026-12-16）: 数の欄は別の段（この文書）。ほかの誤りが先に出る行（ボタンを出さない）はそのまま

### 1.3 数の欄の今の作り

- `NumberInput`（props: `value`・`label`・`onChange`・`autofocus`・`onDone`・`format`・`plain`）は、打つたびに `evalNumber(text)` → `evaluate(latex, {}, onReady)` →
  WASM の `eval_range` を**パラメータ無し**（`{}`）で呼ぶ。数だけの式（`2\pi`・`1/3`・`\sqrt2`）は今でも書ける
- 欄から出たとき（`finish`）、読めない・値が端にそろえられたなら、欄の文字を今の値 `show(value)` で書き直す。**式のまま残す作りにはなっていない**（6 章）
- `EditableValue` は `NumberInput plain` を包み、`prefix`・`suffix`・`min`・`max`・`integer`・`chars` を持つ。丸めと端へのそろえは `change()`（部品の中）でする。
  幅は `chars`（無ければ値の桁数）で決まり、欄の文字の長さでは変わらない
- 式を書ける欄の前例: スライダーの範囲 `SliderStyle.bounds?: [string, string]` は、数の `min`・`max` と並べて式を持ち、`paramsChanged` の頭の `updateSliderBounds()` が
  今のパラメータ（`currentParams()`）と定義（`currentDefinitions()`）で `evalBounds` し直す。座標の範囲 `space.ranges` は、`persist.isState` で数から文字に移した
- 計算エンジンの `eval_range(source, names, values)` は `eval_constant_with` で実数の値を返す。複素数の値は NaN と「実数の値になりません」。使った名前は `last_used_params()`・`last_used_defs()`
- 2D 断面の面の式（`FlatSliceBar` の文字の欄）は計算エンジンの `plane_of` が、パラメータを「面の式には数だけを使ってください（動かすなら位置のスライダー）」で拒む
- 動かしている間: `shapeChanging()`（App ~2007）は、スライダー・再生中のパラメータ・回転・断面・2D 断面が動いている間 true。その間の頼みは粗く（`PLOT_NO_REFINE`）、止まったら細かくする

### 1.4 画面で確かめた今の動き（2026-12-18）

1. 行 `a=2`・`z=x^2+y^2`、設定 → 表示範囲の「x の最小値」に `a`・`-a`・`2a+1`: どれも赤い枠、title は上の BF23 の文、**「スライダーを追加」のボタンは無い**。`-2\pi` は通り、軸が −6.283185307 になった
2. 全体の設定のカードを開いた PC の画面（カード x = 1008・幅 380）で、左の一覧の a のスライダー（88, 208）は見えたまま。カードと一覧は同時に使える
3. 設定 → 細かさ「曲面の細かさ」に `10a`: 1 と同じ（赤い枠・同じ title）
4. 式の ⚙（見た目）「面の濃さ（%）」に `10a`: 1 と同じ。**PC では式の ⚙ を開くと一覧が「式 2 の設定」に替わり、a のスライダーは見えない**（撮った絵で確かめた）
5. 3D の球 $x^2+y^2+z^2=4$ を 2D の切り口にし、「断面の位置 z」に `a`: 1 と同じ。面の式の欄に `x+y+z=a` と Enter: 「面の式には数だけを使ってください（動かすなら位置のスライダー）」
6. 行 `a=1`・`b=1`・`(a,b)`・`y=ax^2+b`、点の行の ⚙「この点で小窓を動かす」、小窓の範囲の欄に `-c`・`c`・`-2`・`2`: 欄の下に
   「小窓の表示範囲: 変数 'c' はここでは使えません（パラメータとして定義してください）（今は設定の表示範囲）」、ボタンは無い。
   **この文は誤り**: `readPaneRange`（App ~6266）は `evalNumber`（パラメータ無し）なので、定義した `a` を書いても同じ誤りになる（コードで確かめた。画面では試していない）
7. どの場合も console の誤り 0

### 1.5 棚卸し: 数だけの欄

「道」は値を変えたときに動く仕事。「難しさ」は式にするときの手間（小: 欄と set 関数をつなぐだけ、中: 動かしている間の重さか、速い道・特別な決まりがある）。
数え方は「設定の種類」（表示範囲の 6 欄・回転の組ごとの欄は 1 種類）で、**A 14・B 16・C 21 の 51 種類**。対象は A14 を除く 50 種類（D1）。

**A. 全体の設定（14 種類。`App.svelte` と設定のパネル）**

| # | 欄 | 場所 | 値の持ち方・保存 | 道 | 難しさ |
|---|---|---|---|---|---|
| A1 | 表示範囲 x・y・z の最小・最大（6 つ） | 設定 → 表示範囲（App ~10827 の `NumberInput`） | `domain`（数）。保存の `domain` は `validDomain` で数を確かめる | `setBound`（~10058）: $10^{38}$ 以上は前の値のまま理由・最小 ≥ 最大は誤り・2D は画面の横・縦なら画面を合わせる・`replotAll(300)` | 中（全部の行。最小と最大が同じ $a$ で動くと途中で最小 ≥ 最大） |
| A2 | 曲面の細かさ | 設定 → 細かさ（~10856 の `EditableValue`） | `resolution` | 全部の行 | 中（重い） |
| A3 | 陰関数・立体の細かさ | 同 | `implicitResolution` | 全部の行 | 中（重い） |
| A4 | 範囲で重ねる枚数 | 設定 → 次元 | `space.samples` | 全部の行 | 中 |
| A5 | 4 次元の遠近感 | 設定 → 次元 | `space.perspective` | 全部の行 | 小 |
| A6 | 遠近感（3D） | 設定 → 見た目 | `perspective` | カメラだけ | 小 |
| A7 | 切り口の位置 | 設定 → 切り口（~11038） | `cut.pos` | ふたを作り直すだけ（`setCut` ~10029） | 小 |
| A8 | 表示しない座標の断面の値（w など） | 次元の設定（`SpacePanel`: range ＋ `EditableValue` ＋ ▶ ＋ ⟲） | `space.slice[k]` | `setSlice`（~8818）: GPU の速い道（`setGpuSlice`）→ `paramsChanged([coordName(k)])` | 中（速い道を通す） |
| A9 | 回転角（全体・グループ・式ごと） | `RotationPanel`（range ＋ `EditableValue` ＋ ▶ ＋ ⟲） | `space.rotation[p]`・`RotationGroup.rotation[p]`・`item.rotation[p]` | 回転の速い道（PLOT_LOCAL） | 中（3 か所で持ち主が違う） |
| A10 | 回転の中心（3 か所） | `RotationPanel` の `NumberInput` | `center[k]`（同じ 3 か所） | 同 | 小 |
| A11 | 座標系の移行 s | `CoordPanel`（`EditableValue` 0〜1 ＋ ▶） | `coordSystems[].morph` | 画面だけ（`setMorph` ~7682） | 小 |
| A12 | 2D 断面の位置 | `FlatSliceBar`（`EditableValue` ＋ range ＋ ▶ ＋ 速さ ＋ ⟲） | `space.flatPos`・座標面は `flatCoordState` | `setFlatPos`（~9237）: 速い道。`flatPlaneText` を消す | 中 |
| A13 | 小窓の表示範囲（4 つ） | 点の行の ⚙（ExpressionItem ~4770 の `MathInput`） | `item.pane.range`（**もう文字**） | `readPaneRange` が `evalNumber`（パラメータ無し） | 小（パラメータと定義を渡すだけ） |
| A14 | 2D 断面の面の式 | `FlatSliceBar` の文字の欄 | `flatPlaneText` | 計算エンジンの `plane_of` が拒む | 対象外（D1） |

**B. 式の ⚙ の `EditableValue`（16 種類。`ExpressionItem.svelte`）**

| # | 欄（行の番号は ~） | 値・保存 | 道 |
|---|---|---|---|
| B1 | 累積関数の x₀（2066） | `item.accumAt`（保存しない） | 積分の図だけ |
| B2 | リーマン和の n（2128） | `item.riemann.n` | `setRiemann`（App ~5192）が 1〜400 にそろえる → 積分の図 |
| B3 | 式ごとの断面の値（2454） | `item.slice[名前]` | `setItemSlice`（~7179）→ その行 |
| B4・B5 | 線の太さ（3233）・面の濃さ（3387） | `style.lineWidth`・`style.opacity` | `viewer.setStyle` だけ |
| B6 | 層の数（3415） | `item.layers` | `setLayers`（~5832）→ その行 |
| B7〜B9 | フラクタルの色の周期（3702）・ずらし（3663・3740・3799）・薄れ（3772） | `fractal.*` | 画面だけ |
| B10〜B12 | タイル張りの縁（3829）・周期（3842）・ずらし（3850） | `fractal.*` | 画面だけ |
| B13 | 塗る値の範囲（4335・4337） | `style.paintRange` | `setPaintRange` → `setStyle` だけ |
| B14〜B16 | 格子の分け方（4838）・間隔（4868）・太さ（4891） | `grid.*` | `setGrid`（~7238）→ `setStyle` だけ |

**C. `<input type="number">`（21 種類。数式キーボードでなく端末の数字キーボード・ブラウザの上下の矢印）**

| # | 欄 | 場所 | 道 |
|---|---|---|---|
| C1〜C8 | 入れ子の段（3123）・等角写像の線の数（3268）・脱出の半径（3677）・IFS の点の数（3868）・集合の項の数（3967）・リーマン面の枚数（4457）・吸引域の時間（4579）・FTLE の時間（4613） | `ExpressionItem` | その行を描き直す |
| C9・C10 | フラクタルの箱（4 つ。1495）・格子（2 つ。1516） | `ExpressionItem` | その行 |
| C11〜C14 | 段の周期・罠の帯・ずらし・段の数 | `DePaint.svelte` | 画面だけ |
| C15〜C20 | 周期・段・RGB（3 つ）・罠の点（2 つ）・帯・縞 | `FractalPaint.svelte` | 画面だけ |
| C21 | 色の帯の止まりの位置（0〜1） | `PaletteStrip.svelte` | 画面だけ |

**対象外にする数（D1）**

- D. 学びのパネル（`LimitLesson.svelte`）の ε・δ・N（`PositiveStepper`）・L（`type=number`）: パネルの中だけの値で保存しない
- E. 数の欄の無いスライダー（約 20）: 積分の図の曲面・持ち上げ・平らに・広げる・進み具合、等角写像の s（2500）、線形写像の s（2530）、iterate の t（2584）、LIC の長さ、矢印・流線の数、
  帯、霧の濃さ、体積の濃さ、FTLE の流れの割合、2D 断面の傾き θ・φ（range だけ）など。欄が無いので書く所が無い
- 深い拡大の中心（文字）・juliaC（複素数）・A14 の面の式

### 1.6 もう式とパラメータを書ける欄（触らない）

スライダーの範囲・刻み（`ParamControl`）、回転角の範囲、座標の「範囲で重ねる」（`SpacePanel`）、座標系の写像と範囲（`CoordPanel`）、積分の範囲の欄、
常微分方程式の初めの値と $t_0$、集合の調べの点と ε、測地線、ポアンカレ断面・吸引域の的・FTLE の中心の文字（計算エンジンに文字で渡す）。

## 2. 全体の決めごと

### 2.1 作り

1. 欄に書いた LaTeX を、まず今の `evalNumber`（パラメータ無し）で読む。値が出れば（数・π・e だけ）**今までどおり数の欄**で、式は持たない（結び付けを外す）
2. 名前の誤り（「変数 'a' はここでは使えません」）のときだけ、欄の**式**として App に渡す。App は `evalValue(latex, currentParams(), onReady, currentDefinitions())` で値にし、
   使ったパラメータの名前（`lastUsedParams()`）を覚え、値を**その欄の今の set 関数**で入れる（`setBound`・`setSlice`・`setFlatPos` …）
3. パラメータが変わったら（`paramsChanged` の頭。`updateSliderBounds` の隣）、使った名前が重なる欄だけ計算し直し、値が変わった欄だけ set 関数を呼ぶ。
   定義が変わったら（`defsChanged` の頭）全部の欄を計算し直す（`evalExpr.ts` は使った定義の名前を返さない。定義を書き換えるのは打つときだけで、動かし続けることは無い）
4. 欄が画面に無くても（⚙ を閉じていても）値は付いていく。計算は App がする（部品の中でしない）
5. 丸め・端へのそろえ（`EditableValue` の `min`・`max`・`integer`）は、欄の決まりの表（`fieldExprs.ts` の `FIELD_RULES`）に移し、部品と App が同じ表を読む

### 2.2 実装の土台（全体の作り）

| 場所 | 足すもの | ステップ |
|---|---|---|
| `web/src/lib/fieldExprs.ts`（新規）・`fieldExprs.test.ts`（新規） | 欄の鍵・決まりの表・名前の重なり・保存の検査・欄の計算（計算は差し替えられる形にして node のテストで試す） | PF0 |
| `NumberInput.svelte`・`EditableValue.svelte` | 式の持ち方（`expr`・`onExpr`・`exprState`） | PF0 |
| `App.svelte` | `fieldExprs`・`fieldState`（全体）、`item.fieldExprs`（式ごと）、set 関数の表、`updateFieldExprs(names)`、`snapshot`・`restore`、欄の下の 1 行 | PF0〜PF3 |
| `persist.ts`・`persist.test.ts` | `SavedState.fieldExprs?`・`SavedItem.fieldExprs?`（`Record<string, string>`）と検査 | PF0 |
| `SpacePanel`・`RotationPanel`・`FlatSliceBar`・`CoordPanel` | 欄が式のときの range・▶ の止め（`bound`）と ⟲ で外す | PF1 |
| `ExpressionItem`・`FractalPaint`・`DePaint`・`PaletteStrip` | B・C の欄 | PF2・PF3 |
| `samples.ts` | `Sample.fieldExprs?`（D11） | PF4 |

```ts
// web/src/lib/fieldExprs.ts（下書き）
/** 全体の欄の鍵: 'domain.xmin' … 'domain.zmax' | 'resolution' | 'implicitResolution' | 'space.samples' | 'space.perspective'
 *  | 'perspective' | 'cut.pos' | `slice.${k}` | `rot.${p}` | `center.${k}` | `group.${id}.rot.${p}` | `group.${id}.center.${k}`
 *  | `coord.${id}.morph` | 'flat.pos' | `flatCoord.${名前}.pos`
 *  式ごとの欄の鍵（item.fieldExprs）: `rot.${p}` | `center.${k}` | `slice.${名前}` | 'lineWidth' | 'opacity' | 'layers' | 'riemann.n'
 *  | 'paintRange.0' | 'paintRange.1' | 'grid.division' | … | 'fractal.period' | … */
export type FieldExprs = Record<string, string>
export interface FieldRule { min?: number; max?: number; integer?: boolean; label: string }
export const FIELD_RULES: { pattern: RegExp; rule: FieldRule }[]   // 今の EditableValue の min・max・integer を写す
export function ruleOf(key: string): FieldRule | null
export function applyRule(rule: FieldRule, v: number): { value: number; note?: string }   // 丸め・そろえ。そろえたら note
export type FieldState = { value: number; uses: string[]; note?: string } | { error: string; missing: string[] }
/** 欄の式を計算する。evaluate は evalExpr.evalValue を渡す（テストでは偽物） */
export function evalField(latex: string, evaluate: Evaluate, onReady: () => void): FieldState | null
/** names（変わったパラメータ・定義）に関係する鍵 */
export function affected(states: Record<string, FieldState>, names: string[]): string[]
/** 保存データの検査: 文字の値で、鍵の形が合うものだけ残す（無ければ undefined） */
export function validFieldExprs(x: unknown, scope: 'global' | 'item'): FieldExprs | undefined
```

```ts
// NumberInput に足す props（下書き）
expr?: string                         // 式で決めているときの式。あれば欄にはこれを出し、value で書き換えない
onExpr?: (latex: string | null) => void  // 名前を使う式を書いた（latex）・数に戻した（null）。無い欄は今までどおり
exprState?: FieldState                // App が計算した結果。誤りなら赤い枠と title、値なら title に「= 値（a で動きます）」
// run(): evalNumber で値 → expr があれば onExpr(null)、今までどおり onChange
//        名前の誤り かつ onExpr → onExpr(text)（赤くしない。App の結果を待つ）
// finish(): expr があるときは欄を書き直さない
```

```ts
// App.svelte（下書き）
let fieldExprs = $state<FieldExprs>({})                   // 全体の欄の式
let fieldState = $state<Record<string, FieldState>>({})   // 計算した結果（保存しない）
const GLOBAL_SETTERS: Record<string, (v: number) => void> // 鍵 → 今の set 関数（'domain.xmin' → v => setBound('xmin', v) …）
function bindField(key: string, latex: string | null)     // 結ぶ・外す。結んだらすぐ 1 回計算して入れる
function updateFieldExprs(names?: string[])               // paramsChanged・defsChanged の頭、WASM の準備ができた時、restore の後
```

### 2.3 テストの決まり

- 純粋な所（鍵・決まりの表・名前の重なり・保存の検査・丸め）は `web/src/lib/fieldExprs.test.ts`。node のテストは WASM を読まない（今のテストも読まない）ので、`evalField` は偽物の計算を渡して試す
- 保存は `persist.test.ts` に足す（`fieldExprs` のある保存・無い保存・壊れた `fieldExprs`）
- 画面の動き（式が値になる・付いていく・ボタン・位置）は台本 `web/scripts/check-param-fields.mjs`（PF0 が作り、各ステップが欄を足す）。ブラウザは自分の台本が起こしたものだけ閉じる（**Chrome をまとめて止めない**）
- 作業者は触った所のテストだけ流し、全体はマージの後に 1 回（`CLAUDE.md`）。形だけのテスト（部品が描かれるか、だけ）は書かない

## 3. 決めたこと（2026-12-18、利用者。D1〜D11 は全部おすすめどおり）

| # | 決めること | おすすめ | 理由・ほかの案 |
|---|---|---|---|
| D1 | どの欄を対象にするか | **A1〜A13・B（16 種類）・C（21 種類）の 50 種類**。A14（面の式）・D（学びのパネル）・E（欄の無いスライダー）・深い拡大の中心・juliaC は対象外。A14 は誤りの文だけ「傾き・位置をパラメータで動かすときは、位置の欄に a を書けます」に直す（PF4） | A〜C は全部「数の欄」で、同じ部品（`NumberInput`）に寄せれば 1 つの作りで済む。A14 は面の式を計算エンジンが解く（`plane_of`）ので、式の道が別。ほかの案: (b) A だけ（全体の設定。B・C は後で。PF2・PF3 を外せば 1.5 日短い）、(c) D・E も（E は欄を新しく置くので配置が変わる） |
| D2 | 式をどこで値にするか | **画面の側で、WASM の `evalValue` に今のパラメータと定義を渡して値にし、計算エンジンには数を送る** | スライダーの範囲の式（`updateSliderBounds`）と同じ作りで、`PlotRequest`・計算エンジン・速い道（GPU の断面・回転）を変えない。1 つの欄は短い式 1 つの計算。ほかの案: 頼みに式を入れて計算エンジンで値にする（頼みの形・保存・速い道を全部変える。得が無い） |
| D3 | $a$ を動かしている間の重さ | **使った名前が重なる欄だけ計算し直し、値が変わった欄だけ set 関数を呼ぶ。動かしている間は今の粗い描き方（`shapeChanging`）に任せ、上限・間引きは付けない**。表示範囲を $a$ から変えたときは `replotAll` の待ちを 300 ms でなく 0 にする（$a$ を使う行と同じ時に頼む） | 下の表のとおり、重いのは「全部の行」の欄だけで、それはもう粗く描く道がある。利用者の設定に上限を付けない約束（細かさに $1000a$ を書くのも今 1000 を書くのと同じ）。ほかの案: 指を離したときだけ欄を変える（「付いてくる」にならない） |
| D4 | 欄の見せ方 | **欄には書いた式を出したまま**（`a`・`2a+1`）。今の値は title と、まとまりの下の 1 行「式で決めている欄: x の最小 = −2（a で動きます）」。欄が式の間、その欄の range・▶ は使えなくし（つまみは値に付いていく）、title に「欄に数を書くと式が外れます」。**外れるのは**: 欄に数・定数を書く、⟲、「表示範囲をリセット」「今の画面を表示範囲にする」、サンプルを開く・グラフを読み込む（読み込んだ式になる） | 書いた式が見えないと、なぜ値が動くのか分からない。range を触ると式が黙って消えるのは避ける。欄の幅（`chars`）は今のまま（長い式は欄の中で横に送る）。ほかの案: 入力中だけ式、ふだんは値（式があることが見えない）・range を動かすと外れる（気づかずに式を失う） |
| D5 | 誤りと「スライダーを追加」 | **誤りなら前の値のまま**、赤い枠、まとまりの下の 1 行に理由と BF23 の `addButtons`（「a のスライダーを追加」・「f(x) の定義を追加」）。ボタンは `addSliderTop`（一番上に `a=1`）。値が決まりの外（`FIELD_RULES`）なら今の欄と同じく丸め・そろえて入れ、1 行に「1〜400 にそろえました」。表示範囲で最小 ≥ 最大になる値は入れず、前の組のまま理由（$a$ が 0 を通る `-a`・`a` のとき） | 式の行・設定の「範囲で重ねる」と同じボタンと文。動かしている途中の一瞬の誤りで、画面が空になったり範囲が逆になったりしない。ほかの案: 誤りでも値を NaN にする（全部の行が誤りになる） |
| D6 | 保存 | **数は今の所に今の値で残し、式は新しい `fieldExprs?: Record<string, string>`（`SavedState` と `SavedItem`）に足す**。`version` は 1 のまま。開いたら WASM の準備の後に 1 回計算し直す | 古い版は `fieldExprs` を使わず（`restore` は全体の欄を名前で読む。式の行は `...si` で写すので項目は付いてくるが、読む所が無い）、保存した時の数で開く。`validDomain` などの数の検査も今のまま。ほかの案: 数の欄を文字にする（`space.ranges` と同じ移し替え。型と検査を全部変え、古い版で開けなくなる） |
| D7 | 欄に書ける名前 | **式の行と同じ**: スライダー（今の値）と定義した関数・定数。座標（x・y・z・w…）・媒介変数は誤り（ボタンなし）。複素数の値は「実数の値になりません」。範囲で重ねるパラメータは今のスライダーの値（スライダーの範囲の式と同じ） | 1 つの値しか持てない欄に、重ねる値の全部は入れられない。ほかの案: 範囲で重ねるパラメータは誤りにする |
| D8 | キーボード | **新しいキー・記法は足さない**。C の欄を `NumberInput` に替えるので、端末の数字キーボードからサイトの数式キーボードに替わる（A・B と同じ） | 書くのは今ある文字と式だけ（`keyboard-for-new-features` は新しい関数・記法の約束で、当たらない）。$a$ はキーボードの文字のページにある |
| D9 | スマホ | **文書 24 のとおり**: 欄を触ってキーボードが開くのはきっかけ (2)。設定のカードはシートに重なったまま。ボタン「a のスライダーを追加」・欄の下の 1 行の出入りではシートもカードも動かさない。`check-sheet.mjs` に 1 つ足す | 新しい動くきっかけを作らない（`docs/ui-layout.md` の 21〜25 行） |
| D10 | 式の ⚙ の中でスライダーを動かす手段 | **足さない**。式の ⚙ の欄の下の 1 行に「a のスライダーは式の一覧にあります」とだけ書く | PC では式の ⚙ を開くと一覧が隠れる（1.4 の 4）が、全体の設定のカードは一覧と並ぶ（1.4 の 2）。⚙ の中に小さなスライダーを置くと配置が変わり、同じパラメータの操作が 2 か所になる。ほかの案: ⚙ の中に使った名前のスライダーを出す |
| D11 | サンプル | **1 つ足す**: 「断面の位置を a で: 球の切り口と半径 $\sqrt{4-a^2}$ の円」（行 `a=0`（−2〜2）・$x^2+y^2+z^2=4$・値の行 $\sqrt{4-a^2}$、2D の切り口の位置の欄に `a`、a の ▶）。そのため `Sample.fieldExprs?` を足す | 「断面の位置と式の値を同じ a で動かす」ことが 1 つの絵で分かる。ほかの案: サンプルは足さない（`Sample` の形も変えない） |

**D3 の重さの見積もり**（$a$ が 1 回動いたときの仕事。計算エンジンの仕事は今 $a$ を使う行の描き直しに足される分）

| 欄 | 例 | 仕事 |
|---|---|---|
| 画面だけ | B4〜B5・B7〜B16・C11〜C21・A6・A7・A11 | `setStyle`・カメラ・ふた・移行。計算エンジンを呼ばない |
| 1 行 | B1〜B3・B6・C1〜C10 | その行（積分の図）だけ描き直す |
| 速い道 | A8・A9・A10・A12 | GPU の uniform・PLOT_LOCAL（今 range を動かすのと同じ） |
| 全部の行 | A1〜A5 | 全部の行を粗く → 止まったら細かく（今の表示範囲・細かさの欄を打つのと同じ） |

## 4. ステップの一覧

| # | 内容 | 前提 | 大きさ | 担当 |
|---|---|---|---|---|
| PF0 | 土台（`fieldExprs.ts`・`NumberInput` の式・App の計算と保存・欄の下の 1 行・台本）と最初の欄 A1（表示範囲） | — | 中 | B |
| PF1 | 全体の設定の残り A2〜A13（パネルの range・▶ の止め、速い道、小窓の範囲にパラメータ） | PF0 | 中 | B |
| PF2 | 式の ⚙ の B（16 種類） | PF0 | 小 | B |
| PF3 | C（21 種類）の `type=number` を `NumberInput` に替えて式も書けるように | PF2 | 中 | B |
| PF4 | 区切り: 全部の欄を流す台本・スマホの台本・サンプル（D11）・A14 の文・README | PF1・PF3 | 小 | C |

**おすすめの順番**: PF0 → (PF1・PF2) → PF3 → PF4。括弧の中は並べてよい（2 人）。

- PF0 が先: 作り（式の持ち方・計算の時・保存）を 1 か所で決めないと、欄ごとに作りが割れる
- PF1 と PF2 は触るファイルがほぼ分かれる（PF1 は `App.svelte` の設定のパネルと 4 つのパネル、PF2 は `ExpressionItem.svelte`）。`App.svelte` の set 関数の表はどちらも足すので、マージの後に表の重なりを grep する
- PF3 は PF2 の後（同じ `ExpressionItem.svelte` の ⚙ を触り、PF2 の式ごとの欄の作りをそのまま使う）
- **締め切りが詰まったら後へ回してよい**: PF3（C の欄は数字キーボードの欄のまま。式を書く人が少ない欄が多い）。PF4 の台本は PF3 の欄を外して流す

**見積もり**: 作業者の日数で 3.75 日（PF0 1.25・PF1 1・PF2 0.5・PF3 0.5・PF4 0.5）。2〜3 人で 2 日（1 日目 PF0、2 日目 PF1・PF2 → PF3・PF4）。

## 5. ステップごとの指示書

共通の決まり: コメントと README は日本語。アプリのコードの道は 2.1 のとおり（欄の式は App が計算し、今の set 関数で入れる）。
「位置が同じ」は `getBoundingClientRect` の左上が 0.5 px 以内。台本は 1400 × 860（PC）と 390 × 844（スマホ）の 2 つの幅で流す。

### PF0: 土台と表示範囲

- **担当**: B（理由: 今ある仕組み（スライダーの範囲の式・BF23 のボタン・保存）に乗せる中くらいの機能。ただし後の全部の欄の作りを決めるので、2.1 を崩さないこと）
- **目的**: 1 つの欄（表示範囲の 6 つ）で、書く → 値になる → 付いていく → ボタン → 保存 → 外す、の全部を通す
- **触るファイル**: `web/src/lib/fieldExprs.ts`（新規）・`fieldExprs.test.ts`（新規）・`NumberInput.svelte`・`EditableValue.svelte`・`App.svelte`（`paramsChanged`・`defsChanged`・`snapshot`・`restore`・
  `setBound`・`resetDomain`・`useViewAsDomain`・表示範囲の欄 ~10827）・`persist.ts`・`persist.test.ts`・`web/scripts/check-param-fields.mjs`（新規）
- **やること**
  1. `fieldExprs.ts`（2.2 の下書き）。`FIELD_RULES` に、今の `EditableValue` の `min`・`max`・`integer` を全部の欄の分だけ写す（PF1〜PF3 の欄も、ここで表だけ作る）
  2. `NumberInput` に `expr`・`onExpr`・`exprState`。`onExpr` の無い欄は今と同じ動き（BF23 の title）。`EditableValue` は 3 つを渡すだけ（幅の `chars` は変えない）
  3. App: `fieldExprs`・`fieldState`・`GLOBAL_SETTERS`・`bindField`・`updateFieldExprs`。`paramsChanged` の頭（`updateSliderBounds` の前）で `updateFieldExprs(names)`、`defsChanged` の頭で `updateFieldExprs()`。
     WASM の準備ができた時と `restore` の後に `updateFieldExprs()`（全部）。`evalValue` が null（準備待ち）なら onReady で呼び直す
  4. 表示範囲: 6 つの欄を結ぶ。$a$ から変わった値は `setBound` と同じ確かめ（$10^{38}$・最小 < 最大）で、だめなら前の組のまま（D5）。2D の画面合わせ（D12 の `fit`）は今のまま、
     `replotAll` の待ちは $a$ から来たとき 0（D3）。`resetDomain`・`useViewAsDomain` は表示範囲の 6 つの式を外す
  5. 欄の下の 1 行（設定 → 表示範囲の今の `domainError` の所）: 結んだ欄の「x の最小 = −2（a で動きます）」か、誤りの理由と `addButtons`（→ `addSliderTop`）。
     値と誤りの行は 1 行の高さで、ボタンは BF23 と同じ小さなボタン
  6. 保存: `snapshot` に `fieldExprs`（空なら書かない）、`restore` で `validFieldExprs` を通して読む。`persist.isState` は壊れた `fieldExprs` を捨てる（ほかは今のまま）
  7. 台本 `check-param-fields.mjs`: 欄ごとに (1) `a` を書く → 赤い枠とボタン (2) ボタン → 一番上に `a=1`、欄が値 1 になる (3) $a$ の range を 3 回動かす → 欄の値が付いていく
     (4) 保存して読み直す → 式が残り値も同じ (5) 欄に数を書く → 外れる (6) ボタンを押す前後で欄と同じまとまりの操作の位置が同じ。PF1〜PF3 は欄を足すだけにできる形（欄の表）にする
  8. 時間を測る: 結んだ欄 10 個で $a$ を ▶ にし、`updateFieldExprs` の 1 回の合計（`performance.now()`）の中央値を 0 章に書く
- **実装の土台**: 2.2 のとおり。`updateFieldExprs` は次の形でよい

  ```ts
  function updateFieldExprs(names?: string[]) {
    const params = currentParams(), defs = currentDefinitions({} as PlotItem)
    const keys = names ? affected(fieldState, names).concat(errorKeys()) : Object.keys(fieldExprs)  // 誤りの欄は名前が増えたかもしれないので全部
    for (const key of keys) {
      const s = evalField(fieldExprs[key], (l) => evalValue(l, params, () => updateFieldExprs(), defs), () => updateFieldExprs())
      if (!s) continue                         // 準備待ち
      fieldState[key] = s
      if ('value' in s) GLOBAL_SETTERS[key]?.(applyRule(ruleOf(key)!, s.value).value)
    }
  }
  ```
- **やらないこと**: 計算エンジン・`PlotRequest` を変える。`DOMAIN_DRAW_MAX`・`validDomain` を変える。PF1 の欄をつなぐ（表だけ）
- **完了の条件**: `fieldExprs.test.ts`（鍵の形・`affected`・`applyRule`・`validFieldExprs` で 10 件以上）と `persist.test.ts` が通る。台本で表示範囲の 6 欄が (1)〜(6) を全部通る（PC とスマホの幅）。
  `-a`・`a` を x の最小・最大にして $a$ を 2 → −2 に動かしても、表示範囲が逆にならず（$a \le 0$ の間は前の組と理由）、console の誤り 0。測った時間を 0 章に書く（目安は欄 10 個で 1 ms 以下。超えたら 0 章に理由）
- **壊してはいけないもの**: 数・`2\pi` を書いた欄の今の動き（結ばない）。`-2\pi` が −6.283185307 になること。BF23 の式の行・`ParamControl`・`SpacePanel` のボタン。保存の形（`fieldExprs` を足すだけ）
- **README**: 表示範囲の段落に「欄に a などのパラメータの式を書くと、スライダーに付いて動く」

### PF1: 全体の設定の残り（A2〜A13）

- **担当**: B（理由: 欄の数が多く、速い道（断面・回転・2D 断面）と 3 か所の回転の持ち主を正しくつなぐ。パネル 4 つの range・▶ も触る）
- **目的**: 設定のカードと次元・回転・座標系・2D 断面のパネルの数の欄を、PF0 と同じ作りで式にする
- **触るファイル**: `App.svelte`（設定のカードの欄 ~10856〜10953・~11038、`setSlice`・`setFlatPos`・`setMorph`・回転の set 関数、`readPaneRange`・`paneRangeState`）、
  `SpacePanel.svelte`・`RotationPanel.svelte`・`FlatSliceBar.svelte`・`CoordPanel.svelte`、`check-param-fields.mjs`（欄を足す）
- **やること**
  1. A2〜A7: 設定のカードの `EditableValue` に `expr`・`onExpr`・`exprState`。set 関数を `GLOBAL_SETTERS` に。A2・A3・A4 は値が変わったときだけ全部の行（D3）
  2. A8（断面の値）・A12（2D 断面の位置）: `setSlice`・`setFlatPos` を通す（速い道をそのまま使う）。A12 の座標面は `flatCoordState` の名前ごとの鍵
  3. A9・A10（回転角・中心）: 全体は `rot.p`・`center.k`、グループは `group.<id>.…`、式ごとは `item.fieldExprs` の `rot.p`・`center.k`。グループを消したら、その鍵も消す
  4. A11（移行 s）: `coord.<id>.morph`。座標系を消したら鍵も消す
  5. パネル: 欄が式の間、その欄の range・▶ を `disabled` にし、つまみは値に付いていく。⟲ は式を外して今の既定に戻す。title に「欄に数を書くと式が外れます」。
     **▶ の再生中に式を書いたら再生を止める**（欄と ▶ が同じ値を取り合わない）
  6. A13（小窓の範囲）: `readPaneRange` を `evalValue(text, currentParams(), …, currentDefinitions())` にする（もう文字なので式の欄は要らない）。誤りの文の「（パラメータとして定義してください）」は、
     定義した名前でも出ていた誤りなので、BF23 の `addButtons` を付けた 1 行にする。$a$ が動いたら `paneRangeRev` を進めて読み直す
  7. 欄の下の 1 行: 各パネルの今の誤りの所（`SpacePanel` の `rangeErrors` と同じ所・`FlatSliceBar` の `.plane-error` の上の行）。パネルごとに 1 行
- **やらないこと**: A14（面の式）を変える（PF4 で文だけ）。2D 断面の傾き θ・φ（欄が無い）。速い道の中身
- **完了の条件**: 台本で A2〜A13 の全部の欄（回転は全体・グループ・式ごとの 3 か所、断面は 4 次元の w）が (1)〜(6) を通る。
  A8・A12 を `a` で決めて $a$ を ▶ にしたとき、欄を手で動かしたときと同じ速い道を通る（A8 は `?bench=1` の報告の `sliceFastSkips` が増える、A12 は `setFlatPos` を通り、画素ごとに描けている式を動かしている間は頼まない）。
  小窓の範囲に `-a`・`a`・`-2`・`2` を書いて $a$ を 1 → 3 にすると、小窓の横の範囲が ±3 になる。console の誤り 0
- **壊してはいけないもの**: range・▶・⟲ の今の動き（欄が数のとき）。速い道（`setGpuSlice`・PLOT_LOCAL）。`check-sheet.mjs`・`check-tap-guard.mjs` が今どおり通る
- **README**: 回転・断面・2D 断面の段落に一言

### PF2: 式の ⚙ の欄（B）

- **担当**: B（理由: 式ごとの欄の作り（`item.fieldExprs`・行の set 関数の表・行を消したときの後始末）を決めるステップ。欄は決まった形）
- **目的**: 式の ⚙ の `EditableValue` 16 種類を式にする
- **触るファイル**: `ExpressionItem.svelte`（1.5 の B の行）、`App.svelte`（`ITEM_SETTERS`・`updateFieldExprs` の式ごとの分・`snapshot`・`restore`）、`check-param-fields.mjs`
- **やること**
  1. `item.fieldExprs`（保存する）・`item.fieldState`（保存しない）。`ITEM_SETTERS`: 鍵 → `(item, v) => setOpacity(item, v)` など、今 ⚙ が呼ぶ関数をそのまま
  2. `updateFieldExprs` で、式ごとの欄も同じく使った名前で選ぶ。行が自分のパラメータを使う式は誤り（スライダーの範囲と同じく自分は使えない）
  3. 欄の下の 1 行は ⚙ のタブごとに 1 行（タブの下の端。今の説明の文の後）。D10 の「a のスライダーは式の一覧にあります」を値の行の後ろに
  4. B1（accumAt）は値を保存しないので、式も保存しない（`item.fieldExprs` に入れない別の覚え）
  5. B2（リーマン和の n）は今の `setRiemann` の 1〜400 のそろえをそのまま通し、そろえたら 1 行に書く（D5）
- **やらないこと**: ⚙ の中にスライダーを置く（D10）。`setRiemann` の 400 を変える（この文書の範囲外）
- **完了の条件**: 台本で B の 16 種類が (1)〜(6) を通る（B7〜B12 はフラクタル・タイル張りの行、B13 は値の塗り、B14〜B16 は格子の行で）。
  面の濃さを `10a` にして $a$ を 3 → 8 にすると、`viewer` の材質の不透明度が 0.3 → 0.8。行を消して作り直しても、ほかの行の式が残る。console の誤り 0
- **壊してはいけないもの**: ⚙ のタブを開閉したときの位置（`docs/ui-layout.md` の 7 行）。数を書いた欄の今の動き
- **README**: 式の ⚙ の段落に一言

### PF3: 数字の欄（C）を `NumberInput` に

- **担当**: B（理由: 端末の数字キーボードの欄を数式キーボードの欄に替え、幅・整数・範囲の決まりを PF0 の表に寄せる。スマホのキーボードの動きが変わる）
- **目的**: `type=number` の 21 種類を `EditableValue`（か `NumberInput`）にして、B と同じく式を書けるようにする
- **触るファイル**: `ExpressionItem.svelte`（C1〜C10）、`FractalPaint.svelte`・`DePaint.svelte`・`PaletteStrip.svelte`（props で `expr`・`onExpr`・`exprState` を受ける）、`App.svelte`（`ITEM_SETTERS`）、`check-param-fields.mjs`
- **やること**
  1. 欄ごとに今の `min`・`max`・`step`・整数かを `FIELD_RULES` に写し（PF0 で表はある）、`EditableValue`（`chars` は今の欄の幅に合う数）に替える
  2. ブラウザの上下の矢印（`type=number` の小さな ▲▼）は無くなる。範囲が狭い整数の欄（入れ子の段・リーマン面の枚数）で困るなら、0 章に書いて利用者に聞く（今の欄の横の部品は足さない）
  3. 鍵は `fractal.box.0` など。行の set 関数は今の `on…` をそのまま
- **やらないこと**: E のスライダーに欄を足す。色の帯の止まりの並べ替え
- **完了の条件**: 台本で C の 21 種類が (1)〜(6) を通る。替えた前後で、⚙ の各タブの最初の操作と閉じるボタンの位置が同じ（1400・390 の幅）。
  `check-keyboard.mjs` が通る。脱出の半径に `2a` を書いて $a$ を 1 → 2 にすると、その行が描き直される（`schedule` の回数で数える）
- **壊してはいけないもの**: 今の値の範囲（例: 止まりの位置 0〜1）。保存の形（数の欄は今の所）
- **README**: 無し（PF4 でまとめる）

### PF4: 区切り

- **担当**: C（理由: 決まった台本を流す・サンプルを 1 つ足す・文を直す・README）
- **触るファイル**: `check-param-fields.mjs`（全部の欄を流す形に）、`check-sheet.mjs`（1 つ足す）、`samples.ts`・`App.svelte` の `addSample`（`Sample.fieldExprs?`）、
  `FlatSliceBar.svelte` か計算エンジンの `plane_of` の文（A14）、README
- **やること**
  1. 台本を全部の欄で流す（PC・スマホの幅）。古い保存（`fieldExprs` の無い保存）が今どおり開くこと、新しい保存から `fieldExprs` を消したものが数で開くこと（古い版で開いたのと同じ）
  2. `check-sheet.mjs`: スマホで設定のカードの表示範囲の欄に `a` を書き、「a のスライダーを追加」を押す前後で、シートの上端とカードの上端が同じ（D9）
  3. `check-tap-guard.mjs`・`check-keyboard.mjs` が今どおり通る
  4. サンプル（D11）: 群「断面」に 1 つ。`Sample.fieldExprs` は全体の鍵の式で、`addSample` が式を結んでから a の ▶ を始める。`samples.test.ts`・`sampleClash.test.ts` が通る
  5. A14 の文: 「面の式には数だけを使ってください。動かすときは、位置の欄に a などのパラメータを書けます」（D1）
  6. README: 「数の欄にパラメータを書く」の段落を 1 つ（書ける欄・外し方・保存）
- **完了の条件**: 台本で対象の 50 種類（A1〜A13・B・C）が全部通る（PF3 を後へ回したら 29 種類）。サンプルを開くと、$a$ の ▶ で 2D の切り口の円と値の行 $\sqrt{4-a^2}$ が一緒に動き、円の半径と値の差が $10^{-3}$ 以内（台本で円の頂点から測る）。
  console の誤り 0。`npm run check` 0 件・`npm test` が通る
- **壊してはいけないもの**: ほかのサンプルの開き方（サンプルの数は 1 つ増える）

## 6. 危ない所

- **`NumberInput` の `finish()`**: 今は欄を出ると、読めない文字を今の値で書き直す。式の欄でこれが動くと、書いた式が消える。`expr` があるときは書き直さない（PF0）。
  外から値が変わったときの `$effect` も同じ（式の欄は value で書き直さない）
- **欄の幅**: `EditableValue` の幅は `chars` か値の桁数で決まる。式の文字で幅を変えると、同じ行の range・▶ の位置が動く（`docs/ui-layout.md`）。幅は変えず、欄の中で横に送る
- **丸め・そろえ**: 今は `EditableValue` の中（`change()`）でしている。欄が画面に無いとき（⚙ を閉じている）も App が同じ決まりで値を入れるので、決まりを `FIELD_RULES` の 1 か所にし、部品もそれを読む。2 か所に書くと食い違う
- **重い欄を ▶ で動かす**: 細かさ・表示範囲を $a$ で決めて $a$ を ▶ にすると、毎コマ全部の行を頼む。動かしている間の粗い描き方（`shapeChanging`）に乗っているかを PF0・PF1 で確かめる（乗っていなければ、乗せる。上限・間引きは付けない）
- **`paramsChanged` の順番と二重の頼み**: 欄の値は、行を頼む前（`paramsChanged` の頭）に入れる。表示範囲の `replotAll` と、$a$ を使う行の `schedule` が同じ行を 2 回頼まないか（`schedule` が同じ行の頼みをまとめるかを読む）
- **回転の持ち主が 3 か所**: 全体・グループ・式ごとで鍵が違う。グループ・座標系・行を消したときに鍵を残すと、知らない所の値を動かそうとする（`GLOBAL_SETTERS` が無い鍵は飛ばし、保存のときに捨てる）
- **切り口の軸を替えたとき**: 切り口の位置（A7）を式で決めたまま軸を替えると、同じ式の値を新しい軸の位置にする（外さない）。表示範囲の外なら今の切り口と同じそろえ
- **パラメータの名前を変えた・消した**: 欄の式は書いたまま残り、誤り（「a のスライダーを追加」）になる。値は前のまま（D5）
- **小窓の範囲の誤りの文**: 今の「（パラメータとして定義してください）」は、定義しても同じ誤りになる（1.4 の 6）。PF1 で式の欄と同じ文とボタンにする
- **`validDomain` は数のまま**: 保存の `domain` に式を入れない（古い版・壊れた保存の守り）
- **2D の表示範囲を $a$ で決めたとき**: $a$ が動くたびに画面を表示範囲に合わせる（D12 の `fit`）ので、手で動かした 2D の画面は次の $a$ の動きで戻る。欄の下の 1 行に書く
- **ほかの作業者**: #371・#372 は計算エンジンの直し（閉円板の共通部分の角・特殊関数の 2 乗の速さ）で、この文書の触る所と重ならない

## 7. ほかの計画との関係

- 不具合直しの段（`plan-bugfix.md`）の BF23・3.3: 式の欄のボタンの作り（`missingParams`・`addButtons`・`addSliderTop`）をそのまま使う。数の欄の title の文は PF0 で「式を書くとスライダーに付いて動きます」に替わる
- 文書 24（`plan-mobile-layout.md`）: 設定のカードはシートに重ねる・シートの動くきっかけ 2 つ・`tapGuard.ts`。PF4 で `check-sheet.mjs` に 1 つ足す
- 文書 21 の RD15（キーボードの棚卸し）: 記法を足さないので、キーは要らない（D8）
- 文書 18 の PP3（小窓の範囲の欄）: 文字で持つ作りをそのまま使い、パラメータと定義を渡すだけ（PF1）
- 文書 10 の SL（2D 断面・`FlatSliceBar`）: 位置の速い道をそのまま使う。面の式（A14）は変えない
- 文書 23（サンプル）: サンプルの数は 785 → 786（PF4）
- スライダーの範囲の式（`SliderStyle.bounds`・`updateSliderBounds`）: 同じ作りの前例。`updateFieldExprs` は `updateSliderBounds` の隣に置く
