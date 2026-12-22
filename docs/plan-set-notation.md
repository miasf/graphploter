# 計画: 集合の表記の拡充

文書 26（`docs/plan-roadmap.md`）。2026-12-22 の利用者の要望から始まる。

> 「集合表記の拡充。この md を参考にして」

渡された md の 140 例を、本物の画面で試した下調べがある（1 章）。この文書は、それを**汎用の直し**に束ねた指示書。1 つの例だけに効く特例は作らない。

1 ステップ = 1 PR。ステップの名前は **SN1〜SN22**（set notation）。「担当」は `docs/agent-tiers.md` の段階。
「実装の土台」は出発点であって命令ではない。コードを読んで合わない所は直してよく、そのときは 0 章の自分の見出しに「計画との違い」を書く。
行番号は b3c2e50a のもの。ずれていたら**関数の名前で探す**。

**締め切り**: 2027-01-03。4 章で「締め切りの組」（SN1〜SN14。12-31 までに全部マージ）と「後の組」（SN15〜SN22）に分ける。

**この文書の芯**

- **黙って違う図を先に直す**。誤りの文が出る行は、利用者が気づける。0 点・1 点だけ・余分な点の図は気づけない。
- **同じ意味の書き方は、同じ集合になる**。$\{x\mid\dots\}$・$\exists$・像 $\{f(t)\mid t\in S\}$・$\bigcup$ を、1 つの読み方（2.1）と 1 つの所属の計算（2.3）に寄せる。
  例ごとの正しさのほかに、「書き方を替えても答えが変わらない」ことを性質のテストにする（2.5）
- **数に上限を付けない**。番号や範囲が多いときは、時間で区切って「どこまで調べたか」を知らせる
- 渡された md は公開しない。例との対応の表はリポジトリの外（`catalog-work/sets26/steps.json`）にあり、この文書には**数と、自分たちで作った例**だけを書く。PR・コミットの文も同じ

## 0. 進み具合（実装の記録）

| ステップ | 状態 | メモ（計画との違い） |
|---|---|---|
| SN1（口） | 済み（2026-12-22） | 記録は下の「#### SN1」 |
| SN2（量化の端と、割れない所） | まだ | |
| SN3（束縛の名前） | 済み（2026-12-22） | 記録は下の「#### SN3」。残り 1 つ（$i\in$ 区間 の像）は `views/family.rs` の 1 行 |
| SN4（数直線の芯） | まだ | |
| SN5（有限集合・区間の読み） | まだ | |
| SN5a（数の集合の行） | 済み（2026-12-22、手元 `sn5a`） | 利用者の依頼（12-22） |
| SN6（所属） | まだ | |
| SN7（量化の範囲の種類） | まだ | |
| SN8（縁に乗る曲線・領域と点の和） | まだ | |
| SN9（有限・整数の入力の像、複素数の要素） | まだ | |
| SN10（式の族） | まだ | |
| SN11（曲線の像の端の ○） | まだ | |
| SN12（包含と等しさ） | まだ | #387 のマージの後 |
| SN13（最小・最大の開いた端） | まだ | |
| SN14（区切り） | まだ | |
| SN15〜SN22 | まだ | 後の組 |

### 記録（計画との違い・足りない口・測った数）

表の「状態」はマージのときに本体が直す。作業者は**自分の見出しの下だけ**に書く（並べて進めても同じ行でぶつからないように）。

#### SN1

2026-12-22・クラウド。型と口だけで、図も文も変わっていない（下の「比べた数」）。

**できた口**

| 口 | 場所 | 使う人 |
|---|---|---|
| `Formula::Quant { exists, var, range: Option<Box<SetE>>, body }`（`None` は $\mathbb R$）。範囲の中の名前は量化の**外**の名前（$t$ の作用域は中身だけ） | `parser.rs` | 全員 |
| 文 `@exists(t∈S) 中身`。$S$ は `∈` の右と同じ書き方: `(0,1]`・`[0,∞)`・`⦃0,1,2⦄`・`[0,1]∪(2,3)`・`ℤ`・`ℤ∩[0,5]`・`A`・`∅`・`⦃t∣…⦄`・`[0,2x]`。今までの `@exists(t,0,1)`・`@exists(t)` もそのまま | `Parser::quantifier` | SN2・SN7（`latex.ts` はこの文を出すだけ） |
| 組の範囲 `@exists((a,b)∈S) 中身`。直積なら名前ごとの入れ子、分けられない集合（関係の名前など）は $\exists a\,\exists b\,((a,b)\in S\land\varphi)$・$\forall a\,\forall b\,((a,b)\in S\Rightarrow\varphi)$ に直す | 同上 | SN7 |
| `SetE::closed(lo, hi)`、`Eliminator::quant(…, range: Option<&SetE>, …)` | `parser.rs`・`logic.rs` | SN2・SN7 |
| `bound::names(point, cond, outer)`・`bound::declared(cond, known, out)`（中は今の決まり）・`bound::fresh(k, name)`（` 3:t`）・`bound::shown(name)`（文に出す元の名前） | `bound.rs` | SN3・SN6・SN9・SN10 |
| `Span`（`is_empty`・`is_point`・`contains`）・`LineSet`（`empty`・`contains`） | `line_set.rs` | SN2・SN4・SN7・SN11・SN12 |

**計画との違い**

- 組の範囲は、計画では `latex.ts` が入れ子にすることになっていた。直積に分けられない集合（$\exists(a,b)\in R$）も同じ文で書けるように、計算エンジンの読み方に入れた。`latex.ts` は組のまま渡せばよい
- `bound.rs` に、計画の `names` のほかに `declared`・`fresh`・`shown` を足した。`declared` は `set_image.rs` の `declared_inputs` の中身を移したもの（呼ぶ側はそのまま）。SN10 の族は要素の式が無いので、`names` でなく `declared` を使う
- `names` を呼ぶ所はまだ無い（`substitute_set`・`image_builder` につなぐのは SN3）
- `line_set.rs` は型と、端の開閉どおりの所属だけ。`solve`・`union`・`inter`・`complement`・`map` は無い（SN4）。`complement` と `solve` には範囲 `dom` が要る

**後の人への注意**

- 開いた端は、まだ閉じた端と同じ図になる。`latex.ts` がまだこの文を出さないので、画面からは届かない。`set_common.rs` の `open_ends_are_still_closed`（SN2）と `other_ranges_are_errors_until_sn7`（SN7）は**今の動きを留めているだけ**なので、直したら正しい答えのテストに替える
- 範囲を開閉どおりに見る所は 2 つ: `Eliminator::quant`（`logic.rs`）と `quantified`（`equation.rs`。行の先頭の量化）。`quantified` は `compile_logic` より先に**行の文のまま**受けるので、SN3 の付け替えを `compile_logic` の初めだけに入れると、行の先頭の量化に効かない
- `@exists(i∈⦃1,2⦄)` は誤り（$i$ は虚数単位の字句）。直すなら `Parser::quantifier`（SN3。SN2 も同じ関数を触るので、小さく）
- `exists_over`（合成・像）は、$A$ が開区間でも閉じた範囲を渡す。所属の条件を中身に入れてあるので、答えは正しい

**テストの道具**（`core/tests/common/sets.rs`。例は `core/tests/set_common.rs` の終わり）

```rust
#[path = "common/sets.rs"]
mod sets;
let s = Sets::new();                                  // 箱 ±5・2D。.half(12.0)・.def("A=⦃…⦄")・.slider("a", 2.0)・.solid()・.fineness(60)
s.member("⦃x∣x^2<4⦄", &[0.0, 1.9], &[2.0]);          // 入る点・入らない点（数・組 (x, y)・文字列 "1/3"）
s.same("⦃x∣@exists(t,0,2) x=t^2⦄", "⦃x∣0<=x<=4⦄");   // 描いた形が同じ（点・線の端・○●・長さ・面積）
s.same_at("A∖B", "⦃x∣0<=x<1⦄", &[0.0, 1.0]);         // 点ごとの所属が同じ
s.names("⦃($,$^2)∣0<=$<=1⦄", &["t", "s", "k"]);      // 名前を替えてもビットまで同じ
s.steady("⦃(k,k^2)∣k∈⦃0,1,2⦄⦄");                    // 細かさ 6 通りで、点・線の端・○● の数が同じ
for (range, lo_open, hi_open) in openings("0", "1") {} // 端の開閉の 4 通り
let g = s.shape("⦃x∣0<x<=1⦄");                       // g.points・g.ends・g.holes・g.marks・g.solid・g.dashed・g.area・g.kind
```

所属は、画面と同じ「点 ∈ 集合」の行の答えで見る（消せない量化のある集合は誤りの文で落ちる）。

**比べた数**（変更前後の図の比べ。`core/examples/row_digest.rs` と `web/scripts/sample-rows.mjs`。後の人も使える）

| 比べた行 | 数 | 変わった行（文・点・三角形・線・○ の数） | 座標のビットまでの違い |
|---|---|---|---|
| 集合・量化・関係・論理のサンプル（同じサンプルのほかの行も） | 178 | **0** | 変更前どうしでも違う 1 行だけ（「粗い升で解いたポアソン方程式」の 2 行目 $z=g(x,y)$） |
| `core/tests` に書いてある集合・論理の式（誤りの文も） | 826 | **0** | 0 |
| 全部のサンプルの全部の行（上の 178 を含む） | 1,533 | **0** | 変更前どうしでも違う 124 行だけ（3D の面が多い。変更の前後で違う行も、この同じ 124 行） |

サンプルのうち論理の 3 行（`minterms`・全加算器）は、この台本では読めず、前後の誤りの文が同じことだけを見た（画面では別の道で描く行）。

```sh
cd web && node --experimental-strip-types --no-warnings scripts/sample-rows.mjs rows.tsv --tests   # --all で全部の行
cd core && cargo run --profile fasttest --example row_digest -- rows.tsv 出力.tsv                   # 前と後で流して diff。1,004 行で 10〜20 秒
```

#### SN2

2026-12-22・クラウド（ブランチ `claude/sn2`）。手元の確かめ待ち。

**直したこと**

- `latex.ts` の ∃・∀ の頭: 有限の端が開いていれば `@exists(t∈(0,1])`。閉じた端・無限の端だけなら今までの文、両端が無限なら `@exists(t)`
- `solve.rs`: `Root { value: Option<Expr>, conds: Vec<(Expr, RootCond)> }`（`Ge0`・`Gt0`・`Ne0`・`Eq0`）。割るときの「≠ 0」と「どの $t$ でもよい」枝。係数が 0 にならないと分かれば
  （数・スライダー・$e^x$・$x^2+1$。`coefficient`）足さない。負のべき・$1/t$ が 0 にならないことも。$x\ln t=y$ の「どの $t$ でも」の枝には $t>0$ が付く
- `logic.rs`: 範囲は `Span`。端の値が取られるかを、下の順で決める（閉じた端だけの範囲は、今までの式のまま）

| 形 | 関数 | 中身 |
|---|---|---|
| 等式・係数が数の 2 次以下 | `polynomial_image` | 値域の端（取られれば $\le$、取られなければ $<$） |
| 等式・係数が座標の 2 次以下 | `quadratic_equation` | 端の符号の変化・谷の底・全部 0。√ と割り算を使わないので、縁の線が原点の近くまで正確 |
| 不等式 1 本・2 次以下 | `quadratic_exists` | 2.2 の $g(lo)<0\lor g(hi)<0\lor\dots$ |
| 1 次の不等式の組 | `linear_exists` | 端の厳密さに開閉 |
| $\lvert u\rvert$・$\max$・$\min$ のある不等式 | `split_extreme` | 「かつ」「または」に分けてから上へ |
| $x=\sin t$・$x\ge\sin t$ など | `continuous_image`・`taken_inside` | 最小・最大が開いた端のほかでも取られるか（端の近くの単調さを微分の区間演算で確かめ、残りの範囲と比べる） |
| それ以外 | 今までの等分点 | 注記「開いた端でだけ成り立つ点は確かめられていません」 |

- $\forall$ に $<$ があって端が開いていれば $\neg\exists\neg$ で
- `equation.rs` の `quantified`: 開いた端・座標の名前は論理式の道へ

**計画との違い**

- 等式の「代入を先に」は、2 次以下では値域と符号の変化に替えた。√ の根で書くと、縁（判別式 0 の所）に偽の ○● が並んだため
- 「どの $t$ でもよい」点は、等式 $e=0$ でなく $\lvert e\rvert\le0$ で持つ（`zero_lit`）。領域と等式の点の「または」は、今の描き方では縁の線が消える（SN8）か
  「曲線と曲面が混ざる」の誤りになるため。曲線と一緒のときと、点だけのときは等式に戻す（`settle_points`）
- 行の先頭の曲線 $\exists t\in(0,\pi),\ x=\cos t,\ y=\sin t,\ z=0$ と $y=\sin(tx)$ は $t$ を消せないので、今までの道で描いて「t の範囲の開いた端の点は描き分けていない」と注記
- $\exists t\in[-1,1],\ t/x=y$ のように、閉じた範囲でも分母が座標なら「≠ 0」を付けた（$x=0$ の線が余分に入っていた）
- 触った関数は 4 章の表の SN2 の行と、`eliminate` の終わりの 1 か所。README の「端の開き閉じは数値では区別しない」も直した

**足りない口**

- 曲線の端の ○: $\{(x,y)\mid\exists t\in(0,1),\ x=t,\ y=t^2\}$ は $0<x<1\land y=x^2$ になるが、この条件をじかに書いても端に ○ が無い（SN11・SN8。`set_image.rs`・`lib.rs`）
- 開いた端で値の無い関数（$\exists t\in(0,1),\ x=t+\ln t$）は、今までどおり「解けません」の誤り。端の極限が要る（SN4 の `limit` の計算が使えるはず）
- 内側の量化が等式を残し、外側で √ を使って解く形（$x=s+t,\ y=st$）は、判別式 0 の縁に細かい ○● が残る
- $\forall$ の中の等式・組でない $\ne$ は今の誤りのまま

**比べた数**: `sample-rows.mjs --all --tests` の 3,014 行（サンプルの全部の行 1,885・テストの式 1,129）で、**変わった行 0**。
変更前どうしの 2 回でも違う 133 行は、座標のビットだけの違い（種類の文・点・線・三角形・○ の数は同じ）。サンプルに開いた端の量化は無い。
測った時間: 全部の行を描いて前 101 秒・後 98 秒（2 つ並べて。差は揺れの中）

**手元で見る式**（箱 ±5・2D）

| 式 | 見え方 |
|---|---|
| $\{(x,y)\mid\exists t\in(0,1),\ x^2+y^2\le t\}$ | 単位円板。縁は破線 |
| $\{(x,y)\mid\exists t\in(0,1),\ (x-t)^2+y^2\le1\}$ | 長丸。上下の辺は実線、両側の半円は破線、継ぎ目の 4 点に ○ |
| $\{(x,y)\mid\exists t\in(0,1],\ y=tx\}$ | $y=x$ と $y=0$ の間の 2 つのくさび。$y=x$ は実線、$y=0$ は破線、原点に ● |
| $\{(x,y)\mid\exists t\in\mathbb R,\ y=tx\}$ | 全体から $y$ 軸を抜いた形（破線）。原点に ● |
| $\{x\mid\exists t\in(0,1),\ x=t^2-t\}$ | $[-\frac14,0)$。○ は 0 だけ |
| $\forall t\in(0,1),\ x>t$ | $x\ge1$。縁は実線 |

**テスト**: `core/tests/set_quant_ends.rs`（節の表の全部・端の 4 通り・名前・空・細かさ・節に無い例）。実装の前は 11 個のうち 10 個が落ちた（残る 1 個は閉じた端が変わらない確かめ）。
SN1 が今の動きを留めていた `set_common.rs` の `open_ends_are_still_closed` は、正しい答えの `open_ends_change_only_the_edge` に替えた。
全体: core（nextest）2,532 個通過・飛ばした 121、`fieldnum` 22 個通過、`npm run check` 誤り 0、`npm test` 124 ファイル通過。
WASM の組み立てと同時に流した 1 回目だけ `multilimit` の `sampled_ridge_along_a_cubic` が落ちた（量化を使わないテスト。単独で 3 回と、静かなときの全体では通った）。
クラウドの Chrome（SwiftShader）で上の表の 2〜5 行目を開き、console の誤り 0

#### SN3

2026-12-22・クラウド。5 章の表は全部通る（`core/tests/set_bound_names.rs`・`web/src/lib/latexSetNames.test.ts`）。

**作ったもの**

| もの | 場所 |
|---|---|
| `bound::names`（決まり 1〜4）・`names_under`（外の $\bigcup$ の番号も見る）・`declared`（片側の不等式・$\lvert v\rvert\le1$・等式も宣言） | `bound.rs` |
| `bound::freshen(f, params, coords)`: 外の名前とぶつかる束縛だけを ` 0:s` に付け替える。`with_written_names` が、説明・注記・誤りの文を書いた名前に戻す | `bound.rs`。呼ぶのは `compile_logic` |
| `bound::scopes`: 字句の上の束縛の作用域。`Parser::bound_product`・`bound_tail` が $\cos bk$・$\cos k\pi$・$\cos k\pi/3$ を全部引数に読む | `bound.rs`・`parser.rs` |
| `substitute_set`: 番号を要素にも入れる。入れる式が束縛の名前を使うなら、束縛の側を改名する | `logic.rs` |
| `placeholders` の通し番号・`exists_over(&qs, …)`（自分の仮の名前だけを改名） | `logic.rs` |

**決めたこと・計画との違い**

- 付け替えは、**ぶつかる名前だけ**（スライダー・定義・外の番号と同じ要素の名前、座標・定義と同じ $\exists$ の変数）。全部を付け替えると、名前を見て道を選ぶ所（点の列・関係の判定など）で今の図が変わるため
- 名前の集合 $A$ は、定義の中にぶつかる名前があるときだけ、付け替えた定義に開く（`set_def` は触っていない）
- 条件だけに出る名前は、宣言の形でもスライダーのまま（$\{(x,y)\mid x^2+y^2<a,\ a>0\}$ の $a$）。束縛の候補は、2.1 のとおり要素の名前だけ
- 外の $\bigcup$ の番号は、宣言した名前がほかにあれば外の名前（$\bigcup_n\{(n,k)\mid0\le k\le n\}$ の $n$）、宣言が 1 つも無い組 $\{(p,q)\mid p^2+q^2<1\}$ では束縛
- 括弧の無い引数: 座標に着く積は今までどおり全体（$\bigcup_n\{(x,y)\mid y=\sin nx\}$）。着かない積は**最後の**束縛の名前まで（$\cos nk$ は $\cos(nk)$）。数の分母は、π のある積だけ。
  座標の文字 $x,t,s,\dots$ なら π が後ろに続くときだけで、$\cos t/2$・$\cos2\pi t/3$ は今までどおり割り算が外。文字の分母（$\cos2\pi k/n$）も今までどおり外なので、`\frac` か括弧で書く
- 仮の名前の番号は行の初めに 0 に戻していない（図・文に出ない）

**替えた今までのテスト**（3 つ。どれも前の動きを留めていたもの）

- `quantifier_conditions.rs`: $x>0\land\exists y\in[0,1],\ x<y$ は「座標 y は使えません」の誤り → 領域 $0<x<1$
- `set_common.rs`: `@exists(i∈⦃1,2⦄)` は読めない → 変数 $i$ と読む
- `notation.rs`: $\{(s,as^2)\mid0\le s\le1,\ a>0\}$ の $a$ はスライダー → 束縛（D9）。新しい答えは `a_side_condition_binds`。**見え方が大きく変わる**: スライダーで動く 1 本の放物線 → 塗り

**変わった行**（前後の比べ。サンプルの全部の行 1,902 と、`core/tests` に書いてある式を足した 3,069 行）

- **サンプルの行: 0**。前どうしでも座標のビットが違う 133 行を除き、文・数・ビットまで同じ
- テストの式: 上の「替えた今までのテスト」の 3 行だけ（`@exists(i∈⦃1,2⦄)` は、範囲の種類の誤りに変わった。SN7 待ち）

**足りない口・残り**

- **$i\in$ 区間 の像** $\{(i,i^2)\mid i\in[-1,1]\}$ は、まだ誤り「この形の集合では、i は虚数単位と読みます」（黙って違う図ではない）。`views/family.rs` の `row` が先に受けて誤りにする。
  SN3 の後は `line.index_i` の誤りをやめて `Shaped::No` を返せばよいが、触る所の外なので残した。`#[ignore]` のテスト `arc_named_i` と、`view_family.rs` の `mistakes_are_explained` を合わせて直す。有限集合・不等式の $i$ は描ける
- 行の先頭の $\exists y\in[0,2],\ x=y^2-1$ と、行の先頭の $\exists$ の中の $\cos k\pi$ は、`quantified` が行の文のまま受けるので変わらない（SN2 が論理式の道へ渡した分から効く）
- 点の所属の行 $p\in\{(a,y)\mid\dots\}$ の、束縛でない $a$ は `member` がまだ束縛とみなす（SN6）
- 端の無い条件の束縛 $a>0$ は、像の入力を表示の箱（±5）までしか動かさない。$\{(s,as^2)\mid0\le s\le1,\ a>0\}$ は、箱の中の正しい面積 5 のうち 1.7 だけを塗る（像の入力の範囲。前からの作り）
- $\bigcup_{k}\{k-1\}$ のように、中が 1 要素の並びになる和は 0 点のまま（数直線の有限集合。SN4・SN5）
- 更新の知らせは書いていない（SN14）

**手元で見る式**: 表の 2・6・7 行目、スライダー $s$ を足す前後の $\{(s,s^2)\mid s\in[-1,1]\}$、$\{(s,as^2)\mid0\le s\le1,\ a>0\}$。
クラウドの Chrome（SwiftShader）では、$\{(\cos k\pi,k)\mid\dots\}$・三角形 $p+2q\le2$・スライダー $s,p$ のある弧と長方形・$\{(i,-i)\mid0\le i\le2\}$ が正しく出て、console の誤りは 0

**測った時間**: 1,457 行の比べ（1 行 1 プロセス・4 並び）が前 8.4・8.9 秒、後 9.4・9.1 秒（CPU の時間で 1 行 1〜2 ms の増え。前どうしの揺れも 1 ms ほどある）。
core 2,570 個が 235 秒で全部通過（飛ばした 123）、fieldnum 22 個、`npm run check` 誤り 0、`npm test` 125 ファイル（`curtain.test.ts` も通った）

#### SN4

まだ

#### SN5

まだ

#### SN5a

- **作ったもの**: `core/src/views/numbers.rs`（行・名前つきの定義・名前だけの行を読み、因子を軸の「線・点の列・詰まった点」にして、形の積を描く）。テストは `core/tests/view_numbers.rs` と `web/src/lib/latexSets.test.ts`。⚙ は `NumbersSettings.svelte`（$\mathbb Q$ のある行だけ: 分母の上限 `q`・閉包 `closure`）。印 `view.line` は `views/lineMark.ts`（打った・打ち直した・操作で足した行に付け、読み込んだ行と、入力欄が書き方だけを直した行には付けない）。キーボードは $\mathbb R$・$\mathbb Z$・$\mathbb N$ の長押し
- **名前**: $A=\mathbb Z\times\mathbb R$ は `Claim` で引き受け、$A=\{(x,y)\mid(x,y)\in\mathbb Z\times\mathbb R\}$ に書き直して今までの道に渡す。$(1,2)\in A$・$A\cap\{\dots\}$ がそのまま使える。$A=\mathbb R^4$ は、行は誤りでも所属には使える
- **計画との違い**
  - `latex.ts`・`equation.rs`・`logic.rs` は変えていない（`latex.ts` は前から $\mathbb R^2$ を `ℝ^(2)` にしていて、読めないのは計算エンジンだけだった）
  - 時間で区切る所は無い。点は間隔 2 px より詰まるか、数が画素の数を超えると薄い塗りになるので、数がいつも画素の数で抑えられる。1 画素の幅は、2D では画面が `px` で知らせ、3D では箱の辺を 400 画素とみなす
  - `Layer` に `sheets`（重なる面の枚数）を足した。$\mathbb R^2\times\mathbb Z$ の面が重なって真っ青になるので、画面が 1 枚を薄くする（全部重なって 0.6）
  - 保存した $A=(0,\infty)$ は、∞ を座標にした点の定義（何も見えない）だった。$x\in A$ は使えるようになったが、印の無い行の様子は変えない。この $A$ を点として計算する行（$A+(1,1)$。前は何も見えない点）だけは、誤りになる
- **確かめ**: サンプルの全部の行とテストの式（3,069 行）を `row_digest` で前後に比べ、変わった行は 0（前から流すたびに揺れる 133 行は、種類の文と数が同じ）
- **足りない口・残り**
  - 点の印の大きさと破線の役目が `Layer` に無い。大きさは、層の点の数（1000 個）で切り替わるのを使って決めている
  - $A=\mathbb Q^2$ の $(1,2)\in A$ は、今までどおり誤り（所属の $\mathbb Q$ は SN6）。$\mathbb C\times\mathbb R$ の所属は組 $(z,t)$ で、絵の 3 つの座標とは数が違う
  - 簡単な分数の近くを深く拡大すると、$\mathbb Q$ の点が 1 つになる（$\frac ab$ の隣の分数は $\frac1{bq}$ より離れるので、正しい。後ろの閉包の線は残る）
  - $\mathbb R_+$・`\R`・`\Z` の書き方は、まだ読めない（`latex.ts`）
- **手元で見るべき式**: $\mathbb R$・$\mathbb R^2$・$\mathbb R^3$・$\mathbb R^2\times\mathbb Z$・$\mathbb Q$（拡大と縮小）・$\mathbb Q^2$・$\mathbb R_{>0}^2$・$\mathbb Z$（大きく縮小）

#### SN6

まだ

#### SN7

2026-12-22・クラウド（ブランチ `claude/sn7`）。手元の確かめ待ち。

**作ったもの**

| もの | 場所 |
|---|---|
| 範囲を「区間と点の並び・整数」にする `Domain`（和・共通部分・補集合。整数を抜いた有限の区間も） | 新しい `core/src/logic/ranges.rs` |
| `over_set`（範囲の種類の振り分け）・`over_domain`（区間・点・整数ごとに消して ∃ は「または」・∀ は「かつ」） | 同上。`logic.rs` の `quant` から |
| 整数の範囲 `integer_clause`: 表示範囲で成り立ちうる整数を区間演算で漏れなく選んで代入（`possible_integers`）。範囲の分からない変数があれば、等式を解いて「その値が整数」（`integer_roots`） | 同上 |
| 端が座標の式の区間: 条件 $a\le t\le b$ として消す。近似になるか解けなければ $t=a+s(b-a)$（$s\in[0,1]$）と書き直す（`stretched`） | 同上 |
| 範囲の吸い上げ: 中身の、量化した変数だけの条件（2 次以下・$\lvert u\rvert$・整数・要素の並び）を範囲に。∃ は `hoist`、∀ は $0\le t\le1\Rightarrow\varphi$ の形を `narrowed` で | 同上。`exists_clause`・`forall` の頭 |
| 分母を払う `cleared`（$x=\frac t{1+t}$） | 同上 |
| かたまりが 64 個を超える図 `wide_union`: 数直線は区間と点にまとめ、平面・空間は点・領域・曲線に分けて描く | `equation.rs`（`eliminate_quantifiers` のすぐ後から呼ぶ） |
| `latex.ts` の `setRangeEnd`: 範囲を「項と演算の記号」の並びとして読み、項ごとに所属の右と同じ書き方で変える。区切りを省いた `\exists k\in\{0,1\}\left(…\right)` も | `latex.ts` の ∃ の頭 |

**計画との違い**

- $\exists n\in\mathbb Z$ は、計画では「等式を解いてその値が整数」だけだった。今の像集合の道は $\sin(\pi(x-1)/2)=0$ の点を描けない（0 点になる）ので、描くときは整数を選んで代入する。所属・合成の中のように
  変数の範囲が分からない所だけ、計画の形を使う
- 上限を超えたときは「枝ごとに描く」だったが、領域は 1 つの所属の式のまま描く（枝ごとだと、重なりの中に縁の線が出る）。点は点の並び、曲線は 64 個ずつ
- 範囲の吸い上げは `line_set::solve`（SN4）を待たずに、2 次以下の範囲だけを自分で解く。$e^t<2$・$\sin t\ge0$ は条件のまま残る（消えなければ今までの誤りか近似の注記）
- 触った関数は、4 章の行（∃ の頭・`quant`・`finite_domain`）のほかに、`eliminate_one`・`exists_clause`・`forall` の頭の呼び出し、`QuantOptions` の欄 `ranges`（座標ごとの表示範囲）、`compile_formula` の 3 行
- `MAX_FINITE_EXISTS`（128）は無くした
- 記録のために: 替えた今までのテストは 3 つ。`set_common.rs` の `other_ranges_are_errors_until_sn7`（読めることのテストに）、`set_quant_ends.rs`・`quantifier_conditions.rs` の「端が座標の範囲は誤り」（正しい答えに）

**足りない口・残り**

- `(@exists(t∈…) (中身))` のように、括弧の中の ∃ の中身が、また括弧で始まる形は、前から誤り（`parser.rs` の `paren_is_formula`）。画面では $x\le4\land(\exists t\in[0,1]\ (x=t))$。中身の括弧を外せば読める
- $\{x\mid x\in\mathbb Z\land x>0\}$ は、前から 0 の点も描く（$\exists n\in\mathbb Z,\ x=n\land x>0$ は正しい）。SN4 の整数の枝
- $\exists t\in[0,x],\ y=\sin t$（端が式で、中身も解けない等式）は「解けません」の誤りのまま。$\forall t\in S,\ y=t$ のような ∀ の中の等式も、$S$ が区間なら今の誤り（有限集合・整数なら描ける）
- 終わりの無い範囲の $\exists n\in\mathbb N,\ x=\frac1n$・$\forall n\in\mathbb N,\ x\le\frac1n$ は、調べた所までの図と注記（極限は取らない。SN17）
- 重なる円板がたくさんある領域は、描くほうが遅い（重なる 60 個で 0.4 秒・200 個で 0.9 秒。消すほうは 15 ms）

**変わった行**（`sample-rows.mjs --all --tests` の 3,413 行）

- **サンプルの行 1,977: 変わった行 0**。変更前どうしの 2 回でも違う 134 行は、座標のビットだけの違い
- テストの式は 11 行。前は誤りだったものが 8 行（範囲の種類・端が座標。うち 4 行は定義・スライダーが無い、という正しい誤りの文に）。残りの 3 行:

| 式 | 前 → 後 | 理由 |
|---|---|---|
| $\{(x,y)\mid\exists t\in(0,1),\ xt=y\land t>\frac12\}$ | 破線の点 603 → 482（塗り・○ の数は同じ） | $t>\frac12$ が範囲 $(\frac12,1)$ になり、要らない条件 $0<\frac yx$ が消えた |
| $\{x\mid\forall s\in(0,1)\ \exists t\in(0,2),\ x=st\}$ | 空のまま。近似の注記が消えた | $\forall\neg$ を $\neg\exists$ で正確に消す |
| $\{x\mid\forall s\in(1,2)\ \exists t\in(0,2),\ x=st\}$ | 「条件が複雑すぎます」→ $(0,2]$ | 同上 |

**手元で見る式**（箱 ±5・2D）

| 式 | 見え方 |
|---|---|
| $\exists k\in\{0,1,2\},\ (x-k)^2+y^2\le\frac1{16}$ | 円板 3 つ |
| $\{x\mid\exists n\in\mathbb Z,\ x=2n+1\}$ | 6 点 |
| $\{(x,y)\mid\exists t\in[0,2x],\ y=t\}$ | $0\le y\le2x$ のくさび。縁は実線 |
| $\{x\mid\exists k\in\{1,\dots,200\},\ x=\frac k{100}\}$ | 200 点 |
| $\exists n\in\mathbb Z,\ y=nx$ | 直線の束。説明に「n は −48 から 48 までの整数を調べた」 |
| $\{(x,y)\mid\exists t\in[0,x],\ (x-t)^2+y^2\le1\}$ | $x\ge0$ の幅 2 の帯 |
| スライダー $b$ を動かして $\{x\mid\exists t\in[0,1]\cup[b,b+1],\ x=2t\}$ | 2 本目の線が動く |

**測った時間**（1 行を描く時間。スライダー $a$ を 100 通りに動かした平均の、3 回の最小。1 並び）

| 行 | 前 | 後 |
|---|---|---|
| $\forall t\in[0,1],\ (x-at)^2+y^2\le4$ | 6.6 ms | 5.9 ms |
| $\exists t\in[0,1],\ (x-t)^2+(y-at)^2\le1$ | 6.9 ms | 6.7 ms |
| $\exists t\in[0,1],\ y<\sin(4t+a)+x$（等分点） | 20.0 ms | 19.8 ms |
| $\exists t\in(0,1),\ (x-at)^2+y^2\le1$ | 20.1 ms | 18.4 ms |
| $x>-4\land(\exists t\in[0,1],\ (x-at)^2+y^2\le1)$ | 8.9 ms | 8.7 ms |

差は揺れの中で、描いた結果はビットまで同じ。3,413 行の全部は前 39.2 秒・後 39.9 秒（4 並び）。

**テスト**: `core/tests/set_quant_ranges.rs`（節の表の全部・書き方・名前・空・細かさ・整数・組・端が式・3D・使ったスライダーと、節に無い例）。実装の前は 11 個の全部が落ちた。`latex.test.ts` に範囲の読み 15 個。
全体: core（nextest）2,723 個通過・飛ばした 123、`fieldnum` 33 個通過、`npm run check` 誤り 0、`npm test` 130 ファイル通過（`curtain.test.ts` も）。
クラウドの Chrome（SwiftShader）で上の表の 1〜5 行目を開き、図が合っていて console の誤り 0（スライダーを動かす確かめは手元で）


#### SN8

まだ

#### SN9

まだ

#### SN10

まだ

#### SN11

まだ

#### SN12

まだ

#### SN13

まだ

#### SN14

まだ

## 1. 調べた結果

### 1.1 数

| | 正しい | 黙って違う | 読めない（誤り） | 一部だけ | 点の図にならない題材 | 合計 |
|---|---|---|---|---|---|---|
| 例 | 23 | **12** | 75 | 21 | 9 | 140 |

重点の例を書き換えた 60 個（端の開閉・名前の付け替え・同名のスライダーなど）は、正しい 26・黙って違う 16・読めないか一部だけ 18。
**書き換えると、黙って違う割合が 9 % から 27 % に上がる**。1 つの書き方でだけ動く所が多い。

### 1.2 原因の束

「例」は 140 例のうち主な原因の数、「変形」は 60 個のうちの数。今の答えは、2026-12-22 に b3c2e50a の `latex.ts` と同じ日の WASM を Node から呼んで確かめたもの（箱 ±5・2D）。

| 束 | 例 | 変形 | 自分たちの例と、今の答え | ステップ |
|---|---|---|---|---|
| 0 自己参照で落ちる | — | — | #387 で先に直している | — |
| 1 量化の開いた端を閉じて読む | 2 | 11 | $0\in\{x\mid\exists t\in(0,1),\ x=t^2\}$ が**真** | SN2 |
| 2 割れない所を落とす | 1 | 3 | $\{x\mid\exists t\in\mathbb R,\ xt=3\}$ が 0 を含む | SN2 |
| 3 束縛の名前 | 4 | 5 | $\{(\cos k\pi,k)\mid k\in\{0,1,2,3\}\}$ の 1 つ目が $(3.14,0)$（$\cos(k)\cdot\pi$ と読む） | SN3 |
| 4 量化の範囲の種類 | 7 | 7 | $\exists k\in\{0,1,2\}$・$\exists t\in[0,1]\cup[2,3]$ が誤り | SN7 |
| 5 数直線の等式・退化した点 | 2 | 0 | $\{x\mid\cos x=0\}$・$\{x\mid 2^x=8\}$・$\{x\mid(x+2)^2\le0\}$ が **0 点** | SN4・SN8 |
| 6 $\mathbb Z$ の条件 | 3 | 0 | $\{x\in\mathbb Z\mid x^2<10\}$ が **0 の 1 点だけ**（正しくは 7 点） | SN4 |
| 7 数直線の集合の行・定義・演算 | 10 | 1 | $A=[0,1]$ が誤り、$A\setminus B$ が平面の帯 | SN5・SN15 |
| 8 有限集合の読み | 6 | 0 | 行 $\{2\}$ が誤り、$\{0,1\}\times\{0,1,2\}$ が外積の誤り | SN5・SN9 |
| 9 所属 | 14 | 1 | $\{x\mid\sqrt{x+1}\in\mathbb R\}$ が**数直線の全体**、像への $\in$・$\cap$ が誤り | SN6 |
| 10 曲線の端・穴の ○ | 5 | 1 | $\{(\cos t,\sin t)\mid0<t<\pi\}$ の端に ○ が無い | SN11 |
| 11 番号・点ごとの集合 $F_a$・$S_x$・$F(x)$ | 6 | 0 | 左辺に添字・引数のある集合の定義が誤り | SN16 |
| 12 $\bigcup$・$\bigcap$ の中身と添字 | 2 | 0 | $\bigcup_{n=1}^{3}\{(n,k)\mid k\in\{0,1\}\}$ の $n$ が中に届かない | SN3・FV21 |
| 13 無限の $\bigcup$・$\bigcap$、上極限、漸化式 | 10 | 0 | 誤り | SN17 |
| 14 式の族 {方程式 \| 範囲} | 5 | 2 | $\{y=ax\mid a\in[1,2]\}$ が誤り | SN10 |
| 15 複素数の集合 | 3 | 0 | $\{e^{it}\mid0\le t\le\pi\}$ が **点 1 つ** | SN9・SN19 |
| 16 集合の $=$・$\subseteq$ | 2 | 3 | $\{t^2\mid t\in[-1,1]\}=[0,1]$ が誤り | SN12 |
| 17 相対位相・数直線の位相・$\mathbb Q$ | 7 | 0 | 誤り | SN22 |
| 18 ミンコフスキー和・距離・argmin・dom・ノルム | 13 | 0 | 誤り（知らない名前がスライダーになる） | SN13・SN18 |
| 19 次元の混在・4 成分 | 5 | 0 | 誤り | SN20 |
| 20 集合の集合・行列 | 10 | 0 | 点の図にならないものが多い | SN21 |

### 1.3 コードで確かめた原因（黙って違う束）

| 束 | 場所 | 起きていること |
|---|---|---|
| 1 | `latex.ts` の `\exists` の頭（l.1746〜1800）、`parser.rs` の `quantifier`（l.3458）と `Formula::Quant`、`logic.rs` の `Eliminator::quant`〜`exists_clause`（l.1732〜1900）・`linear_exists`、`equation.rs` の `quantified`（l.3957） | 頭で開閉を捨てて `@exists(t,0,1)` にする。`Formula::Quant` に開閉の欄が無く、代入の後の範囲は `Op::Le` に固定。$(1,1)$ も 1 点とみなす |
| 2 | `solve.rs` の **`isolate_into`**（l.97）と `logic.rs` の `solve_for`（l.2297） | $u\cdot v=c$ を $v=c/u$ にするとき「$u\ne0$」を付けない。`Root.conds` は $\ge0$・$>0$ しか書けない。$u=0$ のとき（$xt=y$ の $x=y=0$ なら $t$ は何でもよい）の枝も無い |
| 3a | `parser.rs` の `coefficient_product`（l.2447） | 括弧の無い引数は、座標の文字（`is_coordinate_letter`）で終わる積だけをまとめる。束縛した $k$・$n$ は「係数」なので、$\cos bk$ は $\cos(b)\cdot k$、$\cos k\pi$ は $\cos(k)\cdot\pi$ |
| 3b | `logic.rs` の `PLACEHOLDER`・`placeholders`（l.502）・`exists_over`（l.520） | 合成・像の仮の名前がいつも `#q0` から始まる。入れ子にすると外の `#q0` まで一緒に改名され、$R\circ R\circ R$ が空になる |
| 3c | `logic.rs` の `substitute_set`（l.689） | 要素の式に出る名前を**全部**束縛とみなすので、$\bigcup_n$ の $n$ が $\{(n,k)\mid k\in\dots\}$ に入らない |
| 3d | `set_image.rs` の `compile`（l.153。`names.retain`）・`declared_inputs`（l.125）、`equation.rs` の `image_builder`（l.2758） | 同名のスライダーがあると束縛より勝ち、$\{(t,t^2)\mid0\le t\le1\}$ が 1 点になる。$s\ge0$ のような片側の条件は宣言とみなさない。$i$ は虚数単位のまま（$\{(i,i^2)\mid i\in\{1,2,3\}\}$ が 0 点） |
| 3e | `logic.rs` の `quant` の頭・`equation.rs` の `quantified` | $\exists y$ のように座標と同じ名前は誤り |
| 5・6 | `set_image.rs` の `compile`（入力 1 つのとき等式 $y=0$ を足す）→ `linear_bounds`・`source_domain`（l.584・l.638）、`system.rs` の `newton_onto_in`（l.96） | 縦の幅が ±0.00008 ほどにつぶれ、ニュートン法の歩幅がその幅で決まって、見つけた点を全部捨てる。多項式だけは厳密な解（`with_exact`）で救われる。$x^2<10\land x\in\mathbb Z$ も同じ道。**多項式でない等式だけが悪いのではない** |
| 6 | `set_image.rs` の `integer_branches`（l.492） | 整数の枝は 1 次の両端があるときだけ。$\ne$ は枝を作った後に足すので、消えるはずの点が残る |
| 5（平面） | `lib.rs` の 2D の等式 1 本と不等式（l.9793〜9812。`system::clip_segments`） | 曲線の点は 32 ビットに丸めてあり、縁の上に乗る線が $10^{-7}$ のずれで全部落ちる。$\{(x,y)\mid xy=0,\ 0\le x\le2,\ 0\le y\le2\}$ が**何も描かれない**（細かさしだいで出る） |
| 9 | `logic.rs` の `member` の `SetE::Numbers`（l.208〜の中） | $\in\mathbb R$ はいつも真。値が無い所（$\sqrt x$ の $x<0$）も入る |

**下調べと違っていた所**: 束 2 は `solve.rs` の `roots` でなく `isolate_into`。束 5 は「多項式でない等式を解けない」でなく、縦の幅のつぶれと、縁の上の丸めの 2 つ。束 3 の合成の誤りは消去の計算でなく仮の名前。

**ほかに見つかった黙って違うもの**: $\min_{t\in(0,1)}t$ が 0（最小値は無い。SN13）。領域と孤立点の和 $\{\lvert x\rvert\le1,\ \lvert y\rvert\le1\}\cup\{(3,3)\}$ は、三角形が 2,442 → 43,214 個に増え、**正方形の縁の線が消える**（SN8）。

## 2. 設計

### 2.1 読み方を 1 つに: 束縛と範囲

**束縛する書き方は 4 つ**: $\exists$・$\forall$ の変数、$\bigcup$・$\bigcap$ の添字、$\{\text{要素}\mid\text{条件}\}$ の要素の名前、式の族の名前（SN10）。どれも次の 1 つの決まりで扱う（`core/src/bound.rs`）。

**要素の名前のうち、どれが束縛か**（D9）:

1. 条件が**宣言している**名前。$v\in S$、または $v$ だけと数・スライダーの不等式（$0\le s\le1$・$s\ge0$・$\lvert a\rvert<1$・$v=2$）
2. 要素が**別々の名前だけの組**で、座標の名前が 1 つも無いときは、その全部（条件に出てくるもの）。$\{(p,q)\mid p^2+q^2<1\}$
3. 座標（$x,y,z,\dots$・表示中の座標）
4. それ以外は外の名前（スライダー・外の $\bigcup$ の番号・定義）。$\{(x,ax)\mid x\in[0,1]\}$ の $a$、$\{(a,y)\mid0\le y\le1\}$ の $a$ は今までどおりスライダー

**付け替え**: 描く・消す前に 1 回だけ、束縛した名前を利用者が書けない名前（空白で始まる ` 3:t`。後ろに元の名前を残し、説明の文では元の名前を出す）に替える。
座標・スライダー・定義・虚数単位と同じ名前でも、これでぶつからない。$\exists y\in[0,2],\ x=y^2-1$ も $i\in\{1,2,3\}$ もそのまま読める。

**量化の範囲は集合**: `Formula::Quant { exists, var, range: Option<Box<SetE>>, body }`（`None` は $\mathbb R$）。$\exists t\in S,\ \varphi$ は $\exists t\,(t\in S\land\varphi)$、$\forall t\in S,\ \varphi$ は $\neg\exists t\in S,\ \neg\varphi$ と**同じ意味に決める**。
計算エンジンの文は、閉区間は今の `@exists(t,0,1)` のまま、それ以外は `@exists(t∈(0,1))`・`@exists(k∈⦃0,1,2⦄)`・`@exists(n∈ℤ)`。空の範囲は $\exists$ が偽・$\forall$ が真（今と同じ）。

### 2.2 量化を消す計算

範囲を $\texttt{Span}\{lo, hi, lo\_open, hi\_open\}$ の並びにして、1 つずつ消す（$\exists$ は「または」で分かれる）。空は $lo>hi$、または $lo=hi$ でどちらかが開。

- **等式があるとき**: 開いた端があれば**代入を先に**試し、範囲の条件を開閉どおりの $<$・$\le$ で付ける。解けないときだけ中間値の定理。
  そのときの端は、最小・最大が**内側か閉じた端で取られるか**で決める（取られなければ $<$）。決められなければ「端の点は確かめられていません」と注記
- **解の枝**: `Root` を「値（どの $v$ でもよいときは無し）＋条件（$e\ge0$・$e>0$・$e\ne0$・$e=0$）」に広げる。$u\cdot v=c$ は「$u\ne0$ で $v=c/u$」と「$u=0\land c=0$ で $v$ は何でも」の 2 つ。$u/v=c$ には $v\ne0$ を付け、$v=u/c$ と解くときは「$c\ne0$ かつ $u\ne0$」と「$c=0$ かつ $u=0$ で $v\ne0$ は何でも」に分ける
- **不等式だけのとき**（$g$ が連続、範囲が $lo<t<hi$）: $\exists t\ g<0$ は開閉によらない。$\exists t\ g\le0$ は「$\min$ が内側か閉じた端で取られるなら $\min\le0$、取られないなら $\min<0$」。
  $t$ について 2 次以下（谷の形）なら、$g(lo)<0\lor g(hi)<0\lor(lo<t^*<hi\land g(t^*)\le0)$ で正確（閉じた端は $\le$）。1 次の組は `linear_exists` の端の厳密さに開閉を入れる
- **$\forall$**: $\forall t\in(lo,hi)\ g\le0$ は閉区間と同じ。$g<0$ は $\neg\exists\,(g\ge0)$ で上の規則に。だから $\{x\mid\forall t\in(0,1),\ x>t\}$ は $[1,\infty)$（**1 が入る**）

### 2.3 所属の計算を 1 つに

- $p\in\{f(t)\mid\varphi(t)\}$ は、いつも $\exists t\,(p=f(t)\land\varphi(t))$ に開く（`logic::member`）。今の「逆変換できる 1 次式」は、その消去が 1 回の代入で済む場合
- $e\in\mathbb R$ は「$e$ の値がある」条件。$\sqrt u$ は $u\ge0$、$\ln u$ は $u>0$、$1/u$ は $u\ne0$ を集める（`logic::defined(e)`。SN18 の $\operatorname{dom}f$ も同じ関数を使う）。$e\in\mathbb Z$・$\mathbb N$・区間も、値が無ければ偽（README の「値の無い条件は成り立たない」と同じ）
- $\bigcup$・$\bigcap$ は名前の定義の中でも開く

### 2.4 数直線の集合は 1 つの値

`core/src/line_set.rs`: 変数 1 つの条件を、**点と区間の並び**にする。図（線・点・○）も、像の端も、包含の主張も、同じ値から答える。

```rust
pub struct Span { pub lo: f64, pub hi: f64, pub lo_open: bool, pub hi_open: bool }  // lo == hi は点
pub struct LineSet { pub spans: Vec<Span>, pub complete: bool }  // 見えている範囲で。complete = false は「ほかにもあるかもしれない」
/// 選言標準形の条件（変数 1 つ）を、dom の中で解く
pub fn solve(clauses: &[Vec<Lit>], var: &str, params: &Params, dom: (f64, f64)) -> Result<LineSet, String>;
impl LineSet { pub fn union(..); pub fn inter(..); pub fn complement(..); pub fn map(&self, f: &Program) -> LineSet; pub fn contains(x: f64) -> bool }
```

解き方: 整数の条件があれば範囲の整数を数え上げて残りの条件を試す。無ければ、条件の両辺の差の**零点と、値の無い所**で数直線を切り、切った点と間の 1 点ずつを条件に入れる。
零点は、等分した小区間を区間演算で「符号が決まる・決まらない」に分け、決まらない所を二分する。符号の変わらない接点（$\sin x=1$・$(x+2)^2\le0$）は、小区間での $\lvert g\rvert$ の最小を微分の零点で求め、$\lvert g\rvert$ が丸めの大きさ以下なら零点とする。多項式は今の厳密な解を使う。

### 2.5 性質のテスト（どのステップも、自分のテストに入れる）

`core/tests/common/sets.rs`（SN1 が作る）の 2 つの道具: `points_of(rows, box)`（描いた点・線の端・○・実線と破線の長さ）と `inside(set, points)`（点ごとの所属の真偽）。

| 性質 | 決めること |
|---|---|
| **書き方** | 次の 4 つは、描いた形も所属も同じ: $\{x\mid\exists t\in S,\ x=f(t)\}$・$\{f(t)\mid t\in S\}$・$\bigcup_{t\in S}\{f(t)\}$（$S$ が有限のとき）・直接の条件（手計算の答え） |
| **端** | $S$ の端を開く・閉じるの 4 通りで、答えの端だけが変わる。塗り・線の長さは変わらない |
| **孤立点** | 点を 1 つ足すと、点が 1 つ増えるだけ（ほかの線・塗り・三角形の数が変わらない） |
| **名前** | 束縛の名前を $t,s,k,i,y,a$ に替えても、ビットまで同じ。同じ名前のスライダーを足しても同じ |
| **空** | 空の範囲の $\exists$・像・$\bigcup$ は空、$\forall$・$\bigcap$ は全体。誤りにしない |
| **細かさ** | 点の数・線の本数が、陰関数の細かさ 60・80・100・128・160・200 で変わらない |

### 2.6 今の図が変わる所

| 変わる図 | 前 → 後 | 扱い |
|---|---|---|
| $\exists$・$\forall$ の開いた端 | 実線・端の点 → 破線・○（$\forall$ は逆もある） | 正しい側に直し、更新の知らせに書く（D4） |
| 割り算の入る $\exists$ | 余分な線・点が消える | 同上 |
| 括弧の無い $\cos k\pi$・$\sin nx$ の、束縛した名前 | 違う点 → 正しい点 | 同上。$\sum$ の添字・ふつうの行の読みは**変えない** |
| 同名のスライダーがある像集合 | 1 点 → 曲線の全体 | D9。スライダーで動く 1 点を描きたいときは、点の行 $(t,t^2)$ と書く |
| $\mathbb R$・$\mathbb Z$・1 次元の差・補集合・$\cap$ の行 | 平面の帯・縦線 → 数直線 | **新しい行だけ**（D1）。保存した行は印が無いので今のまま |
| 行 $\{0,1\}\times\{2,3\}$ など 2 つ組の有限集合の積 | 外積の数・誤り → 点 | D2。3 つ組どうしも直積（9 点） |
| 0 点だった集合・縁が欠けた集合 | 何も無い → 正しい点・線 | 更新の知らせに書く |

保存した図の形は変えない。新しい行の印（D1）だけ `PlotItem.view` に入れる（文書 25 の FV0a の口。古い版で開くと無視される）。

### 2.7 文書 25 と重なる所の分け方

| 形 | やる人 | 相手が守ること |
|---|---|---|
| $\{(x,y)\in\mathbb Z^2\mid\text{等式・合同}\}$、番号つきの集合 $C_n=\{x\mid\dots n\dots\}$、表 | **FV5**（`views/table.rs`・`relation/finite.rs`） | SN は `relation/finite.rs` を**呼ぶだけ**で、中を変えない。$\mathbb Z$ 1 つ（数直線）は SN4 |
| $\bigcup_{k=0}^{n}$ と、残りが媒介変数の範囲だけの曲線の族（#385 の 1 つ目） | **FV21**（`views/family.rs`。正確な曲線で描く） | SN3 は番号を要素に届ける（`substitute_set`）だけ。FV21 が先に受けるので、描き方はぶつからない |
| 関数の**グラフ**の跳びの ○● | **FV20**（`holes.rs`・`lib.rs` の `explicit_curve_breaks`） | SN11 は集合の**像の端**だけ（`set_image.rs`）。`holes.rs` を触らない |
| 数の並び $L=[1,2,4]$ | **FV2**（`expand.rs` の `brace_list_line` の隣） | SN5 は波括弧の腕だけを変える |

## 3. 決めてもらうこと

**全部決まった（2026-12-22）**: D2 は (a)（いつも集合）、D5 は (a) に点・区間を選ぶボタンを足す、ほか（D1・D3・D4・D6〜D11）はおすすめどおり。細かい形:

- **D2 (a)**: 波括弧の並びは、行の全体でもいつも集合。行 $\{1,2,3\}$ は数直線の 3 点（矢印にしない）、$\{1,2,3\}\times\{4,5,6\}$ は直積の 9 点（外積にしない）。ベクトルは $(1,2,3)$ か縦の並びで書く。
  数との計算 $A+1$・$2A$・$f(A)$ は要素ごと（集合の像と同じ）。内積・外積・ベクトルどうしの和など、ベクトルとして使う所に波括弧の並びが来たら「波括弧は集合です。ベクトルは (1, 2, 3) と書いてください」の誤り。
  D1 と同じく**保存した行の絵は今のまま**（新しい行の印が無い行は、矢印・外積のまま）
- **D5**: 数 2 つの組だけの行 $(0,1)$ と、その定義 $A=(0,1)$ は、はじめは点。式の下の「スライダーを追加」のボタンと同じ所に**「点｜区間」の選択**を出し、区間を選ぶと開区間（数直線の線と両端の ○、定義なら集合）になる。選んだ値は行に保存する（`view.read = 'interval'`）。
  集合の位置では、選ばなくても区間。選択はその形の行にいつも出す（選ぶ前後でほかの項目が動かない）。左の数が右の数以上なら「区間」は空集合になると注で出す

| # | 決めること | 選べる形 | おすすめ | 決めないと始められないもの |
|---|---|---|---|---|
| D1 | 1 次元の集合だけの行（$\mathbb R$・$\mathbb Z$・$[0,1]\cup[2,3]$・$A\setminus B$・$A^c$）をどこに描くか | (a) 全部数直線 (b) **新しい行だけ数直線、保存した行は今のまま** (c) 今のまま平面の帯 | **(b)** | **SN5** |
| D2 | 波括弧の並びは集合かベクトルか | (a) 全部集合 (b) **並び $\{1,2,3\}$ だけの行の矢印は残し、集合の位置（$\cup$・$\in$・$\times$・定義の右辺）では集合。1 要素 $\{2\}$ は集合。3 つ組どうしの $\times$ だけ外積のまま** (c) 今のまま | **(a) に決定**（上の「細かい形」。もとのおすすめは (b)） | **SN5** |
| D3 | 式の族 $\{y=ax\mid a\in[1,2]\}$ | (a) **全部の曲線の和（塗り）** (b) スライダー $a$ の 1 本 (c) 何本かの線 | **(a)**。同名のスライダーがあっても変えない。何本かの線は FV21 の書き方で | **SN10** |
| D4 | 開いた端を直すと、保存した図の縁が実線から破線に変わる | (a) **正しい側に直し、更新の知らせに書く** (b) 保存した行は前のまま | **(a)** | なし |
| D5 | $(0,1)$ は点か区間か | (a) **単独の行は点、集合の位置（$\cup$・$\cap$・$\in$・$\subseteq$・$\exists t\in$ の隣）では区間** (b) いつも点 | **(a) に決定・点｜区間の選択を足す**。$A=(0,1)$ は点の定義のまま（区間は $A=\{x\mid0<x<1\}$ か、集合の位置で） | **SN5** |
| D6 | 円周 $C$ の $\operatorname{int}C$ | (a) **平面の中で考えて空**。「曲線の中での端を除く」は、注記つきの別の説明に (b) 曲線の中での内部（今） | **(a)** | なし（SN11 のうち、この 1 つだけ） |
| D7 | $A\oplus B$ | (a) **排他的論理和のまま。ミンコフスキー和は $A+B$**（SN18） (b) ミンコフスキー和に | **(a)** | なし（後の組） |
| D8 | $2\mid0$ | (a) **真**（$0=2\cdot0$） (b) 偽（今） | **(a)**。$\{n\in\mathbb Z\mid3\mid n\}$ に 0 が入る | なし（SN4 のうち、この 1 つだけ） |
| D9 | 要素の名前と同じ名前のスライダー | (a) **条件が宣言した名前は、いつも束縛**（2.1 の決まり） (b) スライダーが勝つ（今） | **(a)**。名前を付け替えただけで図が変わらない | なし（SN3 のマージの前） |
| D10 | 最小値が無いとき（$\min_{t\in(0,1)}t$） | (a) **値を出さず「最小値は無い（下限は 0。取られない）」** (b) 下限の値を注記つきで出す | **(a)**。$\inf$ は 0 を出す | なし（SN13 のマージの前） |
| D11 | 文書 25 と並べて進めるか | (a) **文書 25 の波 2・3 と並べる。クラウドは 2 つの文書を合わせて 6 人まで** (b) 文書 25 の締め切りの組が終わってから | **(a)**。(b) だと 12-30 からになり、締め切りに間に合うのは SN1〜SN4 まで | **始める日** |

## 4. ステップの一覧

「大きさ」は作業者の時間の見込み（小 = 2 時間・中 = 4 時間・大 = 7 時間。文書 25 の 4 章と同じ目安）。場所は、SN14 のほかは**クラウド**。手元の確かめは 1 本 45 分ほど。

| # | 内容 | 束 | 前提 | 大きさ | 担当 | 波 |
|---|---|---|---|---|---|---|
| **SN1** | 口: 量化の範囲を集合に（型だけ）・空のファイル・テストの道具 | — | — | 小 | B | 0 |
| **SN2** | 量化の開いた端・割れない所 | 1・2 | SN1 | 大 | A | 1 |
| **SN3** | 束縛の名前 | 3・12 | SN1 | 中 | A | 1 |
| **SN4** | 数直線の芯（等式・退化した点・$\mathbb Z$・像の端） | 5・6 | SN1 | 大 | A | 1 |
| **SN5** | 有限集合・区間・数直線の行の読み | 7・8 | D1・D2・D5 | 中 | B | 1 |
| **SN6** | 所属を 1 つに（像・$\in\mathbb R$・定義の中の $\bigcup$） | 9 | SN2・SN3 | 中 | A | 2 |
| **SN7** | 量化の範囲の種類 | 4 | SN2 | 中 | A | 2 |
| **SN8** | 縁に乗る曲線・領域と孤立点の和 | 5 | — | 中 | A | 2 |
| **SN9** | 有限・整数の入力の像、複素数の要素 | 8・15 | SN3・SN4 | 中 | B | 2 |
| **SN10** | 式の族 | 14 | SN7・D3 | 中 | B | 3 |
| **SN11** | 曲線の像の端の ○ | 10 | SN4・SN9 | 中 | B | 3 |
| **SN12** | 包含と等しさ | 16 | SN4・SN6・#387 | 小 | B | 3 |
| **SN13** | 最小・最大の開いた端 | 18 | SN2 | 小 | B | 3 |
| **SN14** | 区切り（サンプル・キー・README・一巡・時間） | — | 前の全部 | 中 | C・**手元** | 4 |
| SN15〜SN22 | 後の組（5 章の終わり） | 7・11・13・15・17〜20 | — | 中〜大 | — | 後 |

**並べ方**（同じ波の中は、触る関数が重ならない。新しいファイルとテストのファイルは 1 人 1 つ）

| 波 | クラウドで並べる | 今のファイルで触る所 |
|---|---|---|
| 0 | SN1 だけ（ほかは待つ） | `parser.rs`・`logic.rs`・`expand.rs`・`equation.rs` の `Formula::Quant` の腕の全部 |
| 1 | SN2・SN3・SN4・SN5（4 人） | SN2: `latex.ts` の ∃ の頭、`parser.rs` の `quantifier`、`logic.rs` の `Eliminator`（l.1551〜1990）・`linear_exists`・`solve_for`、`solve.rs` の `isolate`、`equation.rs` の `quantified`。SN3: `parser.rs` の `coefficient_product`、`logic.rs` の `placeholders`・`exists_over`・`substitute_set`、`set_image.rs` の `declared_inputs`、`equation.rs` の `image_builder`・`compile_logic` の 1 行。SN4: `set_image.rs` の `compile`・`integer_branches`・`linear_bounds`・`build` の像 1 成分の所、`equation.rs` の `named_point_set`、`parser.rs` の `logic_atom` の `∣` の腕。SN5: `latex.ts` の `braceList`・`intervalProductRow`・`bigIntervalRow` と波括弧の腕、`equation.rs` の `compile_row` の波括弧の所、`App.svelte` の行を作る所（新しい行の印） |
| 2 | SN6・SN7・SN8・SN9（4 人） | SN6: `logic.rs` の `member`・`resolve`、`equation.rs` の `constant_membership`、`expand.rs` の `set_def`。SN7: `latex.ts` の ∃ の頭、`logic.rs` の `quant`・`finite_domain`・`end_value`。SN8: `lib.rs` の 2D の等式と不等式の腕、`system.rs` の `clip_segments`、`equation.rs` の `compile_formula` の和の所。SN9: `set_image.rs` の `compile` の頭 |
| 3 | SN10・SN11・SN12・SN13（3〜4 人） | SN10: `parser.rs` の `set_factor`、`latex.ts` の `setBuilder`。SN11: `set_image.rs` の `boundary_of`・`boundary_lines`・`build` の曲線の所。SN12: `claim/sets.rs`。SN13: `latex.ts` の `\min`・`\max` の頭、`sweep.rs`・`expand.rs` の `@min`・`@max` |
| 4 | — | SN14: サンプルと `calcKeys.ts`・README |

- **クラウドの 1 本の流れ**は文書 25 の 4 章と同じ: 枝を切る → 自分のテストを先に書き、**通らないことを見てから**実装 → `cargo nextest run --cargo-profile fasttest --test <自分のテスト> --test sets_and_slices --test quantifier_conditions --test relations --test set_boundary`・`npm run check`・`npm test` → push（`test.yml`）→ 0 章に「手元の確かめ待ち」。
  `catalog-work/` は読めないので、要る式は 5 章に全部ある
- **手元**: 枝を取り込む → `--fast` の WASM → 5 章の「手元で見る式」と `steps.json` の自分のステップの行 → マージ
- **見積もり（見込み）**: 大 2・中 9・小 3 で 56 時間（クラウド 52・手元 4）。ほかに手元の確かめが 13 本 × 45 分 = 10 時間。波 0 が 12-23 の午前、波 1 が 12-24 まで、波 2 が 12-26、波 3 が 12-28、SN14 が 12-29。2 日の余りがある
- **時間が足りないとき**は後ろから落とす: SN13 → SN11 → SN10。SN2〜SN4・SN8 は落とさない（黙って違うもの）

## 5. ステップごとの指示書

**共通**: 作業ツリーは 1 人 1 つ。`git stash` を使わない。Chrome をまとめて止めない。2.5 の性質のうち、自分の範囲のものを必ずテストに入れる。
「答え」は手計算。点の並びは箱 ±5 で見えるもの。

### SN1: 口

- **担当**: B（型の付け替えで、**絵は 1 つも変わらない**のが完了の条件）。クラウド
- **やること**
  - `parser.rs` の `Formula::Quant` の `lo`・`hi` を `range: Option<Box<SetE>>` に。`quantifier` は、今の `@exists(t,0,1)`（閉区間）・`@exists(t)`（$\mathbb R$）と、新しい `@exists(t∈S)`（$S$ は `set_expr`）を読む
  - `logic.rs`・`expand.rs`・`equation.rs` の `Formula::Quant` の腕を全部直す。`substitute` は範囲の集合にも入れる（取り込みの改名は今のまま）。`Eliminator::quant` は `Interval` と `None` だけを受け、ほかは今の文の誤り。開いた端は**まだ閉じて扱う**
  - 空の口: `core/src/bound.rs`（`pub fn names(point: &Expr, cond: &Formula, outer: &dyn Fn(&str) -> bool) -> Vec<String>`。中は今の決まり）・`core/src/line_set.rs`（2.4 の型だけ）・`core/tests/common/sets.rs`（2.5 の道具）
- **テスト**: `core/tests/set_common.rs`。今の `@exists(t,0,1)` と `@exists(t∈[0,1])` の図・説明の文が同じ（10 組）。`npm test` の latex の期待は 1 つも変えない
- **壊してはいけないもの**: 今ある全部のテスト。行の文（`latexToText`）

### SN2: 量化の開いた端・割れない所

- **担当**: A（端の 1 点と「どの $t$ でもよい」枝は、見た目で気づきにくい）。クラウド
- **やること**: 2.2 のとおり
  - `latex.ts` の ∃ の頭: `bracketSpan` の開き・閉じの括弧を見て、閉区間なら今の形、それ以外は `@exists(t∈(0,1])`。両端が無限なら今の `@exists(t)`
  - `solve.rs` の `Root`: `value: Option<Expr>`・`conds: Vec<(Expr, RootCond)>`（`Ge0`・`Gt0`・`Ne0`・`Eq0`）。`isolate_into` の `Mul`・`Div` の腕で条件と枝を足す。係数が 0 でない数なら足さない（今の図の式を複雑にしない）。`solve_for` の 1 次・2 次の解も同じ（$a=0$ の枝）
  - `logic.rs`: `(lo, hi)` を `Span` に。`exists_clause`・`continuous_image`・`forall`・`extremum`・`linear_exists`。`value: None` の枝は、残りの条件で `exists_clause` をもう一度呼ぶ。$\ne$ が `exists_clause` に来たときの誤り（l.1880 の近く）は、等式で解いた後なら出ない
  - `equation.rs` の `quantified`: 開いた端・座標の名前なら `Ok(None)` を返して論理式の道へ（SN3 が入るまでは、座標の名前は今の誤りになる）
- **テスト**（`core/tests/set_quant_ends.rs`。答えは「入る / 入らない」の点）

| 式 | 答え | 入る | 入らない |
|---|---|---|---|
| $\{x\mid\exists t\in(0,1),\ x=3t\}$ | $(0,3)$ | $1.5$ | $0,\ 3$ |
| $\{x\mid\exists t\in[0,1),\ x=3t\}$ | $[0,3)$ | $0$ | $3$ |
| $\{x\mid\exists t\in(-1,2),\ x=t^2\}$ | $[0,4)$ | $0,\ 1$ | $4$ |
| $\{x\mid\exists t\in(0,1),\ x=t^2-t\}$ | $[-\frac14,0)$ | $-\frac14$ | $0$ |
| $\{x\mid\exists t\in(0,1),\ x\ge t+1\}$ | $(1,\infty)$ | $1.01$ | $1$ |
| $\{x\mid\forall t\in(0,1),\ x>t\}$ | $[1,\infty)$ | $1$ | $0.99$ |
| $\{(x,y)\mid\exists t\in(0,1),\ x^2+y^2\le t\}$ | 開いた単位円板（破線） | $(0.9,0)$ | $(1,0)$ |
| $\{(x,y)\mid\exists t\in(0,1),\ (x-t)^2+y^2\le1\}$ | 長丸。上下の辺 $0<x<1$ は実線、両側の半円は破線 | $(\frac12,1)$ | $(0,1),\ (-1,0),\ (2,0)$ |
| $\{(x,y)\mid\exists t\in(0,1],\ y=tx\}$ | $0<y/x\le1$ と原点 | $(0,0),\ (1,1),\ (-1,-\frac12)$ | $(1,0),\ (0,1)$ |
| $\{x\mid\exists t\in\mathbb R,\ xt=2\}$ | $x\ne0$ | $1$ | $0$ |
| $\{(x,y)\mid\exists t\in\mathbb R,\ y=tx\}$ | $x\ne0\lor y=0$ | $(0,0),\ (1,5)$ | $(0,1)$ |
| $\{(x,y)\mid\exists t\in\mathbb R,\ (x-1)/t=y\}$ | $(x\ne1\land y\ne0)$ と $(1,0)$ | $(3,2),\ (1,0)$ | $(1,2),\ (3,0)$ |
| $\{x\mid\exists t\in[0,1],\ x(1-t)=1\}$ | $[1,\infty)$ | $1$ | $0,\ \frac12$ |
| $\{x\mid\neg\exists t\in(0,1),\ x=t\}$ | $x\le0\lor x\ge1$ | $0,\ 1$ | $\frac12$ |
| $\{x\mid\exists t\in(2,2),\ x=t\}$ ／ $[2,2]$ | 空 ／ $\{2\}$ | — ／ $2$ | $2$ ／ $1$ |

- **手元で見る式**: 上の表の 7・8・11 行目（縁の線の種類と ○）、`\exists` のサンプル全部（縁の線の種類が、開いた端の行だけ変わる）
- **壊してはいけないもの**: 閉じた端の図（ビットまで同じ）、`\exists` を重ねる曲線の道（$x^2+y^2=t$ など）、消去の説明の文

### SN3: 束縛の名前

- **担当**: A（読み方の決まりを変えるので、ほかの行に広がらないことの確かめが重い）。クラウド
- **やること**: 2.1 のとおり
  - `bound.rs` の `names`（決まり 1〜4）と `freshen(f: &Formula, params) -> Formula`（付け替え。$i$ が束縛なら `Const(I)` も）。`compile_logic` の初めと `constant_membership` の前で 1 回呼ぶ
  - `substitute_set` の `Builder` の腕・`declared_inputs`・`image_builder` は、束縛の判定に `bound::names` を使う。これで $\bigcup$ の番号が要素に届く（`expand_big` は触らない）
  - `placeholders(n)` を通し番号に（`thread_local` の数え上げ。行の初めに 0 に戻す。`exists_over` は自分の番号だけを改名）
  - `parser.rs`: 行の字句を 1 回なめて束縛の名前を集め（`⦃…∣` の中の `v∈`・不等式、`@exists(v`、`@bigcup(v;`）、`Parser` の新しい欄 `bound` に。`coefficient_product` は `bound` の名前を**座標と同じに**（そこで積を終える）、**後ろに続く $\pi$ と数の分母も**引数に入れる（$\cos k\pi$・$\cos k\pi/3$・$\cos\frac{k\pi}3$ が同じ）。`bound` が空の行（ふつうの行・$\sum$ だけの行）は 1 文字も変わらない
- **テスト**（`core/tests/set_bound_names.rs`・`web/src/lib/latexSetNames.test.ts`）

| 式（スライダー $b=1$・$s=\frac12$） | 答え |
|---|---|
| $\{(\cos bk,\sin bk)\mid k\in\{0,1,2\}\}$ | $(1,0),\ (0.5403,0.8415),\ (-0.4161,0.9093)$ |
| $\{(\cos k\pi,k)\mid k\in\{0,1,2,3\}\}$ | $(1,0),(-1,1),(1,2),(-1,3)$ |
| $\{(\sin\frac{k\pi}2,k)\mid k\in\{0,1,2,3\}\}$ | $(0,0),(1,1),(0,2),(-1,3)$ |
| $\{(i,i^2)\mid i\in\{1,2,3\}\}$ | $(1,1),(2,4),(3,9)$ |
| $\{x\mid\exists y\in[0,2],\ x=y^2-1\}$ | $[-1,3]$ |
| $\{(s,s^2)\mid s\in[-1,1]\}$ | 放物線の弧。$(\pm1,1)$ が端 |
| $\{(p,q)\mid p\ge0,\ q\ge0,\ p+2q\le2\}$（$p$ のスライダーがあっても） | 面積 1 の三角形 |
| $\{(s,t)\mid s\ge0,\ t\ge0,\ s+t\le2\}$ | 面積 2 の三角形 |
| $R=\{(0,1),(1,2),(2,3),(3,4)\}$ の $R\circ R\circ R$ | $(0,3),(1,4)$ の 2 点。$(0,4)$ は入らない |
| $g=\{(x,y)\mid y=2x\}$ の $g\circ g\circ g$ | $(1,8)$ が入り、$(1,4)$ は入らない |
| $\bigcup_{n=1}^{3}\{(n,k)\mid k\in\{0,1\}\}$ | 6 点 |
| $\bigcup_{n=1}^{3}\{k/n\mid0\le k\le n,\ k\in\mathbb Z\}$ | $0,\frac13,\frac12,\frac23,1$ の 5 点 |

  2.5 の「名前」の性質: 上の表の像 5 つで、名前を 6 通りに替えて同じ。変えない確かめ: $y=\sin ax$・$\sin x\cos y$・$\sum_{n=1}^{5}\sin nx$・$\{(x,ax)\mid x\in[0,1]\}$・$\{(a,y)\mid0\le y\le1\}$ の文と図
- **手元で見る式**: 上の表の 2・6・7 行目。スライダー $s$ を足す前後で図が同じ
- **壊してはいけないもの**: `core/tests/bare_arguments.rs`（#377 の読み方）、`relation_*.rs`、点の名前の集合 $\{P\mid\lvert P-A\rvert=2\}$、複素数の行の $i$

### SN4: 数直線の芯

- **担当**: A（零点の見落としは 0 点の図になり、気づけない）。クラウド
- **やること**: 2.4 のとおり
  - `line_set.rs` の `solve`・`union`・`inter`・`complement`・`map`・`contains`。見えている範囲の外は解かないが、区間が範囲の縁まで続くときは今までどおり少し外まで描く（○ を付けない）
  - `set_image.rs` の `compile` で、**入力が 1 つ**なら（`sequence` の列は今のまま）、$y=0$ を足す道の代わりに `LineSet` を `Image` に持たせ、`build` で使う。要素が数 1 つなら `map` した `LineSet` から線・点・○ を作る。要素が 2 成分以上（曲線）なら、`LineSet` の区間ごとに今の細かさの点の列を作って写す
  - $\{f(t)\mid t\in\mathbb R\}$: 窓で切らない。$\pm\infty$ での極限は `limit` の計算（区間演算で囲めるとき）で求め、**取られない端**は ○（下の表の $\pm1$）
  - `named_point_set`: 条件が $n\in\mathbb Z$・$\mathbb N$・$\mathbb R$・区間と言っている名前は、平面の点にしない（$\{n\in\mathbb Z\mid3\mid n\}$ の今の誤り）
  - `logic_atom` の `∣`: $d\mid n$ を「$d\ge1$ かつ $n\bmod d=0$」に（D8。$n=0$ も入る。$d\le\lvert n\rvert$ は 0 のほかでは割り切れれば自動で成り立つ）
  - $\sin\frac1x=0$ のように零点が無限にある集合は、時間で区切り「ほかにもあるかもしれません」（`complete = false`）
- **テスト**（`core/tests/set_line.rs`。計算だけのテストは `line_set.rs` の中にも）

| 式 | 答え | 式 | 答え |
|---|---|---|---|
| $\cos x=0$ | $\pm\frac\pi2,\pm\frac{3\pi}2$ の 4 点 | $x\in\mathbb Z\mid x^2<10$ | $-3,\dots,3$ の 7 点 |
| $\sin x=1$（接する） | $\frac\pi2,-\frac{3\pi}2$ の 2 点 | $x\in\mathbb Z\mid x^2\ne4$ | 9 点（$\pm2$ が無い） |
| $\lvert x-1\rvert=2$ | $-1,\ 3$ | $x\in\mathbb Z\mid\sin x>0$ | $-5,-4,1,2,3$ |
| $2^x=8$ | $3$ | $x\in\mathbb N\mid x<4$ | $1,2,3$ |
| $(x+2)^2\le0$ | $-2$ | $n\in\mathbb Z\mid3\mid n$ | $-3,0,3$ |
| $x^2(x-3)\ge0$ | $0$ と $[3,\infty)$ | 像 $t^2\mid-1<t<2$ | $[0,4)$、○ は 4 だけ |
| $x^2(x-1)^2>0$ | $0,1$ を除く全体。○ 2 つ（今は 1 つ） | 像 $\frac t{\sqrt{1+t^2}}\mid t\in\mathbb R$ | $(-1,1)$、○ 2 つ |
| $\sqrt{x-1}\le1$ | $[1,2]$ | 像 $\frac t{1+t^2}\mid t\in\mathbb R$ | $[-\frac12,\frac12]$、○ なし |
| $\frac1x>0$ | $(0,\infty)$、○ は 0 | 像 $\frac1{1+t^2}\mid t\in\mathbb R$ | $(0,1]$、○ は 0 |
| $x^2<0$ | 空 | 像 $\frac1t\mid0<t\le1$ | $[1,\infty)$ |

  2.5 の「細かさ」: 上の全部で、細かさ 6 通りの点の数が同じ。零点の位置は $10^{-12}$（倍精度のまま。32 ビットにするのは最後だけ）
- **手元で見る式**: 左の列の 1・2・6・7 行目、右の列の 1・6・7 行目。拡大して $\cos x=0$ の点が動かない。時間（前と比べて 1 行 1 ms 以内の増え）
- **壊してはいけないもの**: 点の列 $\{(1/n,0)\mid n\in\mathbb N\}$ と集積点（文書 11 の PT3）、$[a,b)$ の白丸、`\{x \mid …\}` の 2 つの和、数列の図

### SN5: 有限集合・区間・数直線の行の読み

- **担当**: B（読み分けの表に沿う）。クラウド。決定は 3 章の「細かい形」（**D2 はいつも集合**・D5 は点｜区間の選択つき）
- **やること**
  - **D2**: 新しい行の波括弧の並びは、行の全体でも集合（$\{1,2,3\}$ は数直線の 3 点）、$\times$ はいつも直積。印の無い（保存した）行だけ、今の矢印・外積。ベクトルとして使う所に来たら誤りの文で $(1,2,3)$ を案内
  - **D5 の選択**: 数 2 つの組だけの行・その定義に「点｜区間」の選択（`ExpressionItem.svelte` の「スライダーを追加」のボタンの所。計算エンジンへは `view_settings` の `read=interval`）。はじめは点
  - `latex.ts` の `braceList`・波括弧の腕（l.1964・l.1990 の近く）: 要素 1 つの $\{2\}$・$\{(0,0)\}$ が**行の全体・定義の右辺・集合の演算の隣**なら `⦃…⦄`。$2\{x\}$ のような小数部分・括弧の代わりは今のまま。$\times$ の左右が波括弧か区間なら直積（3 つ組どうしも。D2）。区間は開閉どおり、3 つまで（$[-1,1]\times(0,3]\times\{0\}$。今の `intervalProductRow` は閉区間だけ）
  - 有限集合の要素の見分けは、丸める前の値（有理数で読めるとき）で: $S=\{2,\ 2+10^{-18}\}$ は 2 個。図では 1 点に重なるので、説明の数で分かるように
  - 行の全体が 1 次元の集合（$\mathbb R$・$\mathbb Z$・区間の $\cup$・$\{1,3\}\cup\{5\}$・名前どうしの $\cap$・$\setminus$・$\triangle$・補集合）なら `⦃x∣x∈…⦄` にする関数 `lineSetRow`（`intervalProductRow` の隣）。**新しい行だけ**（D1）: 画面が `view.line = true` を行に付け、`view_settings` で渡す。計算エンジンの側で、印のある行だけ平面の帯を数直線に替える
  - 定義 $A=[0,1]$・$A=[0,1]\cup\{3\}$・$A=\{2\}$ を集合の定義に（`equation.rs` の `compile_row` の `brace_list_line` の所と、`compile_prepared` の「A の値にリストは使えません」の前）。$A=\{2\}$ は、式の位置では今までどおり数 2
  - $m,n\in S\land\dots$（#385 の 4 つ目）: `latex.ts` が $m\in S\land n\in S\land\dots$ に。今は `,` のときだけ動く
  - 知らない `\mathcal P(\dots)` は、だまってスライダーを足さず「集合の集合は点の図にできません」
- **テスト**（`core/tests/set_reading.rs`・`web/src/lib/latexSets.test.ts`）: 行 $\{2\}$ は点 1 つ／$A=\{2\}$ で $2\in A$ 真・$3\in A$ 偽・$A+1$ は 3／$\{(0,0)\}\cup\{(x,y)\mid(x-2)^2+y^2<1\}$ は左右を替えても同じ／$\{0,1\}\times\{0,1,2\}$ は 6 点／$\{0,2\}\times[0,1]$ は長さ 1 の縦の線 2 本／$[-1,1]\times(0,3]$ は下の辺だけ破線の長方形／$S=\{2,2+10^{-18}\}$ は「2 個」／$\{1,2,3\}\times\{4,5,6\}$ は 9 点（印の無い行は外積 $(-3,6,-3)$ のまま）／行 $\{1,2,3\}$ は数直線の 3 点（印の無い行は矢印）／$A=\{1,2,3\}$ の $A+1$ は $\{2,3,4\}$・$A\cdot(1,0,0)$ は案内つきの誤り／$\{1,3\}\cup\{5\}$ は数直線の 3 点／$[0,1]\cup[2,3]$ は線 2 本・○ なし／$A=[0,2]$, $B=[1,3]$ で $A\setminus B=[0,1)$・$A\triangle B=[0,1)\cup(2,3]$・$A\cap B=[1,2]$・$A^c$ は $(-\infty,0)\cup(2,\infty)$／$\{(m,n)\mid m,n\in\{0,1,2\}\land m\ne n\}$ は 6 点／印の無い行は今の図のまま（5 本）／行 $(0,1)$ は点・`read=interval` なら長さ 1 の線と ○ 2 つ・$A=(0,1)$ を区間にすると $0.5\in A$ 真・$0\in A$ 偽／$(3,1)$ を区間にすると空集合の注
- **手元で見る式**: 上の全部と、保存した図（12-22 より前のもの）を開いて変わらないこと
- **壊してはいけないもの**: Desmos の範囲の波括弧 $y=x^2\{0<x\le1\}$、小数部分 $\{x\}$、印の無い行の `brace_list` の矢印（FN0）、`core/tests/catalog_reading_rd5.rs`

### SN5a: 数の集合だけの行（$\mathbb R$・$\mathbb C$・$\mathbb Q$・$\mathbb Z$・$\mathbb N$ と、その冪・積）

利用者の依頼（2026-12-22）: $\mathbb R$ は $x$ 軸、$\mathbb R^2$ は $xy$ 平面、$\mathbb R^3$ は空間そのもの。ほかの数の集合も、単体の行も同じ考えで。SN5 より先に手元で作る。

**今の様子**（`c96d9e9b` で画面を見た）: $\mathbb R$・$\mathbb C$ は 2D で全面を塗り、3D では三角形 0 個で何も出ない。$\mathbb Z$・$\mathbb N$ は縦線（3D は面）。$\mathbb Q$ は「描けません」。$\mathbb R^2$・$\mathbb R^3$・$\mathbb Z^2$・$\mathbb C^2$・$\mathbb R\times\mathbb Z$・$\mathbb Z\times\mathbb N$ は「ここで式が終わるはずです」、$A=\mathbb R^2$ は「ここに値が必要です」。

**決めごと**

- 行の全体が、数の集合（略記 $\mathbb R_{>0}$・$\mathbb R_{\ge0}$・$\mathbb R^{\pm}$・$\mathbb Z_{\ge0}$・$\mathbb Z^+$・$\mathbb N_0$ なども）の、自然数の冪と $\times$ の積だけのとき。因子を左から $x,y,z$ の軸に置く。$\mathbb C$ は軸 2 本（実部・虚部）。余った軸は 0
- 因子 1 つの形は 3 種類: **線**（$\mathbb R$・半直線。含まない端は ○・含む端は ●）、**点の列**（$\mathbb Z$・$\mathbb N$）、**詰まった点**（$\mathbb Q$）。積の絵は形の積で決まる

| 行 | 絵 |
|---|---|
| $\mathbb R$・$\mathbb R_{>0}$・$\mathbb R_{\ge0}$ | $x$ 軸の上の太い線・半直線（原点に ○・●）。2D でも 3D でも |
| $\mathbb R^2$・$\mathbb C$ | $xy$ 平面。2D は薄い塗り、3D は $z=0$ の薄い面 |
| $\mathbb R^3$・$\mathbb C\times\mathbb R$ | 表示範囲の箱をごく薄く塗った立体。2D は $z=0$ の切り口（平面の全体）と注 |
| $\mathbb Z$・$\mathbb N$・$\mathbb N_0$ | $x$ 軸の上の点。$\mathbb N$ は 1 から（説明に「1 から」と書く） |
| $\mathbb Z^2$・$\mathbb Z^3$・$\mathbb Z\times\mathbb N$ | 格子の点 |
| $\mathbb R\times\mathbb Z$・$\mathbb Z\times\mathbb R$ | 水平の線の列・垂直の線の列 |
| $\mathbb R^2\times\mathbb Z$・$\mathbb Z\times\mathbb R^2$ | 平行な面の列 |
| $\mathbb Z^2\times\mathbb R$ | 平行な柱の線 |
| $\mathbb Q$・$\mathbb Q^2$・$\mathbb Q\times\mathbb Z$・$\mathbb Q\times\mathbb R$ | 分母が $q$ 以下の点（$\times\mathbb R$ は線）を出し、その後ろに詰まり方を示す薄い線・面（閉包）。⚙ で分母の上限（はじめは表示範囲で決める）と「閉包を重ねる」の入り切り。説明に「どの区間にも詰まっている。描いたのは分母 $q$ 以下の $n$ 個」 |

- 軸が 4 本以上（$\mathbb C^2$・$\mathbb R^4$）は、誤りの文で「4 次元なので、そのままは描けません」と言い、書き方を案内する
- 点が多い表示範囲（$\mathbb Z^3$ の広い箱・$\mathbb Q^2$ の大きい分母）でも数に上限を付けず、時間で区切って描き足す。点の間隔が画面で 2 px より詰まるときは、間引かずに薄い塗りに替えて「点の間隔が画面より細かい」と書く
- 表示範囲を動かしたら、無限に続くように描き直す。線・面・箱の縁は表示範囲で切れているだけで、端の印を付けない
- **保存した行は今のまま**（D1 の (b)）。$\mathbb R$・$\mathbb C$・$\mathbb Z$・$\mathbb N$ と 1 つの略記だけの行は、新しい行の印 `view.line`（SN5 が使うのと同じ印。ここで先に作る。新しく書いた行・打ち直した行に付き、読み込んだ行には付けない）がある行だけ新しい絵。今は誤りになる行（$\mathbb Q$・冪・積）は印が無くても新しい絵
- 名前つきの $A=\mathbb R$・$A=\mathbb R^2$・$A=\mathbb Z\times\mathbb R$ も同じ絵。ほかの行の $x\in A$・$(x,y)\in A$・$A\cap\{\dots\}$ は今までどおり（$\mathbb R^2$ などの積の名前も使えるように）
- $x\in\mathbb R$ の行・$\{(x,y)\in\mathbb R^2\mid\dots\}$・$\mathbb R/\mathbb Z$・$\mathbb R^2/\mathbb Z^2$・$f\colon\mathbb R\to\mathbb R$ は変えない。$\mathbb R\setminus\mathbb Z$ などの演算は SN5

**触る所**: 新しい `core/src/views/numbers.rs`（`Scene` を返す。`views/mod.rs` の表に行を足す）、`latex.ts` の行の全体の冪・積の読み、`equation.rs`・`logic.rs` は名前の定義の右辺の所だけ、`web/src/lib/views/` の ⚙ 1 つ、印は `App.svelte`・`ExpressionItem.svelte` の行を作る・打つ所。SN2（`bound.rs`・量化）と SN4（`line_set.rs`・`set_image.rs`）が触る関数は触らない

**テスト**（`core/tests/view_numbers.rs`・`web/src/lib/latexSets.test.ts`）: 表の全部の行で、線・面の位置と点の座標を手で数えた値と比べる（$\mathbb Z$ は $[-3,3]$ で 7 点、$\mathbb N$ は 3 点、$\mathbb N_0$ は 4 点、$\mathbb Q\cap[0,1]$ の分母 8 以下は 23 点で 0 と 1 は 1 回ずつ・$\frac24$ は $\frac12$ と同じ点、$\mathbb Z^2$ は $[-2,2]^2$ で 25 点）／2D と 3D の両方／$\mathbb R\times\mathbb Z$ と $\mathbb Z\times\mathbb R$ は違う絵／$\mathbb R_{>0}$ は ○・$\mathbb R_{\ge0}$ は ●／表示範囲が負だけのとき $\mathbb N$ は 0 点で、注が出る／$A=\mathbb R^2$ の後の $(1,2)\in A$ は真／印の無い $\mathbb R$・$\mathbb Z$ は今の絵のまま／上の「変えない」の行が全部、前と同じ

### SN6: 所属を 1 つに

- **担当**: A（すべての集合の道が通る `member` を変える）。クラウド
- **やること**: 2.3 のとおり
  - `member` の `Builder`: 要素が名前の並び・可逆な 1 次式なら今の道、ほかは $\exists$（束縛は `bound::names`、範囲は `None`。条件が範囲を言っているので SN7 の吸い上げが効く）。成分の数だけ等式を作り、消去は `Eliminator` に任せる
  - `member` の `Numbers('ℝ')`: `defined(p)`（値がある条件）。`expand.rs` の関数の定義は開いてから。わからない関数は今までどおり真にし、注記
  - `resolve` の `Big` の「内部エラー」: `set_def` が返す定義を `expand_big` に通す。定義の行 $A=\bigcup_{k}\{\dots\}$（今は誤り）も読む
  - `constant_membership`: 量化の残る条件を通す。値の無い数 $\frac10\in\mathbb R$・$\sqrt{-1}\in\mathbb R$ は偽（「左辺に値がありません」）。今は「表示中の座標を使ってください」の誤り
  - 消せない像（$x=t+\sin t$ など）は、数値で確かめて「数値で確かめた」と注記。点の所属なら `line_set::solve` で $t$ を探す
- **テスト**（`core/tests/set_membership.rs`）: $9\in\{t^2\mid t\in[0,4]\}$ 真・$-1$ 偽・$16\in\{t^2\mid t\in[0,4)\}$ 偽／$(1,1)\in\{(t,t^2)\mid t\in\mathbb R\}$ 真・$(1,2)$ 偽／$(0,1)\in\{(\cos t,\sin t)\mid0\le t<\pi\}$ 真・$(-1,0)$ 偽・$(0,-1)$ 偽／$\frac1{10}\in\{\frac1n\mid n\in\mathbb N\}$ 真・$\frac27$ 偽・$0$ 偽／$\{t^2\mid t\in[0,2]\}\cap[1,9]=[1,4]$（線の端）／$\{x\mid\sqrt{x+1}\in\mathbb R\}$ は $[-1,\infty)$・$\frac1{x-2}\in\mathbb R$ は ○ 1 つ・$\ln(x-1)\in\mathbb R$ は $(1,\infty)$／$A=\bigcup_{k=0}^{2}\{x\mid2k\le x\le2k+1\}$ で $1,5\in A$ 真・$1.5,6$ 偽／$\frac10\in\mathbb R$ 偽・$\sqrt{-1}\in\mathbb C$ 真。2.5 の「書き方」の性質を、$f(t)=3t,\ t^2,\ t^2-t$ と 4 通りの端で
- **手元で見る式**: 上の $\cap$ と $\in\mathbb R$ の 4 本
- **壊してはいけないもの**: `relation_*.rs`・`set_boundary.rs`・`topology.rs` の全部。関係の判定の時間（`relation_judge`）

### SN7: 量化の範囲の種類

- **担当**: A。クラウド
- **やること**
  - `latex.ts` の ∃ の頭: 範囲が括弧 1 組でなければ、区切り（深さ 0 の `,`・`:`）までを集合として渡す（`\{0,1,2\}`・`[0,1]\cup[2,3]`・`\mathbb Z`・`\mathbb N`・`A`・`(0,\infty)`）。組 $\exists(a,b)\in[0,1]\times[0,1]$ は名前ごとの入れ子に
  - `quant`: 範囲を `Span` の並びか番号の並びに直す。有限集合・整数と有限の範囲は代入の「または」（`finite_domain`）。`MAX_FINITE_EXISTS = 128` と選言標準形 64 個の上限に当たる数のときは、束ねずに枝ごとに描き、時間で区切る。$\exists n\in\mathbb Z$（範囲なし）は、等式を $n$ について解いて「その値が整数」に直す（$x=2n+1$ → $\frac{x-1}2\in\mathbb Z$）
  - 端が式の範囲 $\exists t\in[0,2x]$: 代入できるときは、範囲を条件 $0\le t\le2x$ として付ける
  - **範囲の吸い上げ**: $\exists t\in\mathbb R$ の中身に $t$ だけの条件（$0\le t\le\pi$・$\lvert t\rvert\le1$・$t\in S$）があれば `line_set::solve` で範囲にする。SN6 の像と SN10 の族はこの形で来る
- **テスト**（`core/tests/set_quant_ranges.rs`）: $\exists k\in\{0,1,2\},(x-k)^2+y^2\le\frac1{16}$ は円板 3 つ（面積 $\frac{3\pi}{16}$）／$\exists t\in[0,1]\cup[2,3],x=2t$ は $[0,2]\cup[4,6]$／$\exists n\in\mathbb Z,x=2n+1$ は 6 点／$\exists t\in[0,2x],y=t$ は $0\le y\le2x$／$A=\{1,4\}$ の $\exists a\in A,x^2=a$ は $\pm1,\pm2$／$\forall k\in\{1,2,3\},x\ge\frac k{k+1}$ は $[\frac34,\infty)$／$\exists t\in(0,\infty),x=\frac t{1+t}$ は $(0,1)$／$\exists(a,b)\in[0,1]\times[0,1],x=a+b$ は $[0,2]$／$\exists t\in\mathbb R,0\le t\le\pi\land x=\sin t$ は $[0,1]$／$\exists a,b\in\{0,1,2\},(x,y)=(a,b)$ は 9 点／$\exists k\in\emptyset$ は空・$\forall k\in\emptyset$ は全体／$\exists k\in\{1,\dots,200\},x=\frac k{100}$ は 200 点（誤りにしない）
- **手元で見る式**: 1・3・4・12 個目
- **壊してはいけないもの**: 入れ子の量化、`quantifier_conditions.rs`、#286・#291 の道の文

### SN8: 縁に乗る曲線・領域と孤立点の和

- **担当**: A（丸めの幅の決め方を間違えると、狭義の条件で余分な線が出る）。クラウド（絵は手元）
- **やること**
  - `lib.rs` の 2D の「等式 1 本と不等式」: 曲線の点は倍精度のまま切り取りに渡すか（`implicit_curve_2d_parts` の 32 ビットの丸めの前）、点を $\lvert g\rvert\le\varepsilon\lvert\nabla g\rvert$（$\varepsilon$ は位置の丸めの大きさ）の帯に入れば「縁の上」と判定する。縁の上の点は、`strict` でない条件なら**残し**、狭義なら**落とす**。線分の全体が縁の上のときも同じ
  - 等式 2 本の点（`points_inside`）と、像の入力側（`set_image.rs` はこの道を呼ぶだけ）にも効くことを確かめる
  - `equation.rs` の `compile_formula` の和の枝: 領域の枝と、等式のある枝（点・曲線）が混ざるとき、今は全体が像集合の道に行き、三角形が増えて縁の線が消える。領域は所属の条件の道（`planar_condition`）、点・曲線は添え（#121 の道）に分けて重ねる。縁の線の種類は**和の全体の所属**で決める（孤立点が縁の開いた所に乗れば、○ でなく点）
- **テスト**（`core/tests/set_on_edge.rs`）: $xy=0,0\le x\le2,0\le y\le2$ は長さ 4 の線（細かさ 6 通りの全部で）／$xy=0,0<x\le2,0\le y\le2$ は長さ 2／$y=x,x\le y$ は直線の全体／$y=x,x<y$ は空／$x^2+y^2=1,x\ge1$ は $(1,0)$ の 1 点（今のまま）／$x^2+y^2=1,y\ge0$ は長さ $\pi$・端は $(\pm1,0)$ から $10^{-4}$ 以内／$\{\lvert x\rvert\le1,\lvert y\rvert\le1\}\cup\{(3,3)\}$ は、三角形の数と縁の線が正方形だけの図と同じで点が 1 つ増える／同じ正方形 $\cup\{(0,0)\}$ は正方形と同じ図／開いた円板 $\cup\{(1,0)\}$ は破線の縁に ● 1 つ／開いた円板 $\cup$ 直線 $y=2$ は両方
- **手元で見る式**: 上の 1・7・9 個目。拡大（幅 $10^{-3}$）しても線が欠けない
- **壊してはいけないもの**: `set_boundary.rs` の全部、サンプルの陰関数の曲線、#206・#121・#380 の図

### SN9: 有限・整数の入力の像、複素数の要素

- **担当**: B。クラウド
- **やること**（`set_image.rs` の `compile` の頭。ほかの関数は触らない）
  - 入力の全部が有限集合か有限の整数の範囲で宣言されていれば、選言標準形にせずに入力の組を数え上げ、残りの条件を試して点を並べる（`relation::finite::enumerate` を呼ぶ）。重なる点は 1 つにし、「入力 121 組 → 点 121 個」。数に上限を付けず、時間で区切る。今は 64 個を超えると誤り（#385 の 5 つ目）
  - 一部だけが有限（$m\in\{0,1,2\}$ と $t\in[0,1]$）なら、有限の側ごとに枝を分けて今の道へ
  - 要素が虚数単位を含む式 1 つなら、$(\operatorname{Re},\operatorname{Im})$ の 2 成分の像にする。平面の図になり、説明に「複素平面」。実数だけの式は今のまま
- **テスト**（`core/tests/set_image_discrete.rs`）: $\{(m+n,n)\mid m,n\in\{-5,\dots,5\}\}$（箱 12）は 121 点／$\{mn\mid m,n\in\{1,2,3\}\}$ は $1,2,3,4,6,9$／$\{\frac mn\mid m,n\in\{1,2,3,4\}\}$ は 11 点／$\{(k,k^2)\mid k\in\mathbb Z,\lvert k\rvert\le2\}$ は 5 点／$\{(a,b)\in\{0,1,2\}\times\{0,1,2\}\mid a<b\}$ は 3 点／$\{2^k\mid k\in\{0,\dots,10\}\}$（箱 1100）は 11 点／$\{(m,t)\mid m\in\{0,1,2\},t\in[0,1]\}$ は長さ 1 の縦の線 3 本／$\{(mt,t)\mid m\in\{-1,0,1\},t\in[0,1]\}$ は原点から 3 本／$\{e^{it}\mid0\le t\le\pi\}$ は上半分の円（長さ $\pi$）／$\{s+ti\mid s\ge0,0\le t\le1\}$ は幅 1 の帯で $(2,\frac12)$ が入り $(-1,\frac12)$ は入らない／$\{r e^{i\theta}\mid0\le r\le1,0\le\theta\le\frac\pi2\}$ は面積 $\frac\pi4$
- **手元で見る式**: 1・8・9・10 個目
- **壊してはいけないもの**: 点の列の順番の線と色、`finite_members` の数の文、複素数の設定（`complexZ`）の行

### SN10: 式の族

- **担当**: B（意味は $\exists$ に直すだけ）。クラウド。**D3 が決まってから**
- **やること**: `set_factor` で `⦃` の後の式に比較の記号が続いたら、$\{\varphi\mid\psi\}$ を $\{(x,y)\mid\exists a\,(\varphi\land\psi)\}$ に直す（座標は表示の次元。$\varphi$ か $\psi$ に $z$ があるか 3D 表示なら $(x,y,z)$）。$a$ は `bound::names` の決まり 1 で $\psi$ が宣言した名前。宣言が 1 つも無ければ、今の誤りの文に「$\{\text{方程式}\mid a\in[0,1]\}$ のように範囲を書いてください」を足す。
  行の説明に「$a\in[1,2]$ の全部の和」。`latex.ts` の `setBuilder` は、区切りの左に比較の記号があるときもそのまま渡す（今も通る）
- **テスト**（`core/tests/set_family.rs`）: $\{y=ax\mid a\in[1,2]\}$ に $(1,1),(1,\frac32),(-1,-\frac32),(0,0)$ が入り $(1,3),(0,1)$ は入らない／$\{y=x+c\mid\lvert c\rvert<1\}$ は破線の帯／$\{x^2+y^2=r^2\mid1\le r\le2\}$ は面積 $3\pi$ の輪／$\{(x-k)^2+y^2=1\mid k\in\{0,3\}\}$ は円 2 つ／$\{x\cos a+y\sin a=1\mid0\le a<2\pi\}$ は $x^2+y^2\ge1$（縁は実線）／$\{y\ge ax\mid a\in\{0,1\}\}$ は $y\ge0\lor y\ge x$／$\{y=a\mid a\in\emptyset\}$ は空／$a$ のスライダーがあっても同じ図／3D の $\{z=c\mid0\le c\le1\}$ は厚さ 1 の板／所属 $(1,\frac32)\in\{y=ax\mid a\in[1,2]\}$ 真／$\exists$ で書いた行とビットまで同じ
- **手元で見る式**: 1・3・5・9 個目
- **壊してはいけないもの**: Desmos の範囲 $y=x^2\{0<x\le1\}$、有限集合の誤りの文

### SN11: 曲線の像の端の ○

- **担当**: B。クラウド
- **やること**: `set_image.rs` の曲線（入力 1 つ・要素 2 成分以上）の端に、`LineSet` の開いた端の像が**像のほかの所に無いとき**だけ ○（和の行なら、和の全体で見る）。ほかの所にあるかは SN6 の所属（数値なら $10^{-9}$ の大きさ）で決める。閉じた端・無限に延びる端には付けない。
  $\{(x,y)\mid y=x^2,\ 0<x<1\}$ のような条件の曲線も同じ（`boundary_of` が等式のときに `None` を返す所）。途中に値の無い 1 点があるとき（$\frac{t^2-4}{t-2}$ の $t=2$ のように、両側の極限が同じ）も、その極限に ○。D6 が (a) なら `topology_formula` の内部で、面積の無い集合を空に（説明は「平面の中で、内部は空」）
- **テスト**（`core/tests/set_curve_ends.rs`）: $(\cos t,\sin t)$ の $0<t<\pi$ は ○ が $(\pm1,0)$／$0\le t<2\pi$ は ○ なし／$0<t<2\pi$ は $(1,0)$ に 1 つ／$(t,t^2)$ の $0<t\le1$ は $(0,0)$ だけ／$y=x^2,0<x<1$ は 2 つ／$(t^2,t^3)$ の $-1<t<1$ は $(1,\pm1)$／$(\sin t,\sin2t)$ の $0<t<\pi$ は原点に 1 つ・$0<t<2\pi$ は ○ なし（$t=\pi$ で通る）／$(\frac1t,t)$ の $0<t<1$ は $(1,1)$ だけ／$\{(t,0)\mid0<t<1\}\cup\{(0,0)\}$ は $(1,0)$ だけ／$(t,\frac{t^2-4}{t-2})$ の $t\in\mathbb R$ は $(2,4)$ に 1 つ／閉包 $\overline{\{\dots\}}$ は今のまま
- **手元で見る式**: 1・2・7 個目。○ が線の上に正しく重なる（2D と 3D）
- **壊してはいけないもの**: 領域の角の ○●、FV20 の跳びの ○●

### SN12: 包含と等しさ

- **担当**: B。クラウド。**#387 のマージの後**（孤立点・端・角を調べに入れ、「証明できていない真」を分ける直しが入る）
- **やること**: `claim/sets.rs` の `shape`・`subset`: 両辺が 1 次元なら `LineSet` で**端まで正確に**比べる（`complete` でなければ「見えている範囲で」）。平面は #387 の形のまま、有限集合・像の点を調べに足す。行の全体が「集合 $=$ 集合」（両辺が集合の形。片方が名前 1 文字だけの定義の行は今のまま）なら、2 つの包含で確かめる主張に（`subset_row` の頭と、`latex.ts` の定義の行の見分け）
- **テスト**（`core/tests/set_claims.rs`）: $\{t^2\mid t\in[-1,1]\}=[0,1]$ 真／$\{x\mid x^2<4\}=(-2,2)$ 真／$(-2,2)=[-2,2]$ 偽（反例 $\pm2$）／$\{0\}\cup(0,1)=[0,1)$ 真／$\{x\mid x^2=4\}\subseteq\mathbb Z$ 真／$\{x\mid x^2=2\}\subseteq\mathbb Z$ 偽／$\{x\in\mathbb Z\mid x^2\le2\}=\{-1,0,1\}$ 真／$\{2k\mid k\in\mathbb Z\}\subseteq\mathbb Z$ 真・逆は偽（反例 1）／$[0,1)\subseteq[0,1]$ 真／$\emptyset\subseteq[0,1]$ 真／$\{x\mid\cos x=0\}\subseteq\{x\mid\sin^2x=1\}$ は「見えている範囲で真」／$A=\{1,2\}$ は定義のまま
- **手元で見る式**: 3・8・11 個目の文
- **壊してはいけないもの**: RD14 の主張の文、定義の行

### SN13: 最小・最大の開いた端

- **担当**: B。クラウド
- **やること**: `latex.ts` の `\min`・`\max` の頭も開閉を渡す（`@min(t∈(0,1))`。`\inf`・`\sup` は別の印）。`expand.rs`・`sweep.rs` で、最小が内側か閉じた端で取られるかを決め、取られなければ値を出さず文で言う（D10）。範囲は $\mathbb R$・$(0,\infty)$ も。
  不等式の中の $\min_{t\in(0,1)}f<c$ は下限で読む（同じ集合になる）。$\le c$ は SN2 の規則
- **テスト**（`core/tests/set_extremum.rs`）: $\min_{(0,1)}t$ 無し・$\inf$ 0／$\max_{[0,1)}t$ 無し・$\sup$ 1／$\min_{(-1,2)}t^2=0$・$\max$ 無し・$\sup$ 4／$\min_{(0,1]}\frac1t=1$・$\sup$ は $\infty$／$\inf_{\mathbb R}e^t=0$・$\min$ 無し／$\min_{\mathbb R}(t^2-2t)=-1$／$\max_{\mathbb R}\frac t{1+t^2}=\frac12$／$\min_{[0,1]}t=0$（今のまま）／$\{x\mid\min_{t\in(0,1)}(x+t)<1\}$ は $x<1$／$\{x\mid\min_{t\in[0,1]}(x+t)\le1\}$ は $x\le1$
- **手元で見る式**: 1・3・5 個目の文
- **壊してはいけないもの**: 閉区間の $\min$・$\max$ の値と図、凸解析のサンプル

### SN14: 区切り

- **担当**: C。**手元**
- **キーボード**（決まり: 新しい記法には、キーか入れ口を必ず置く）。`calcKeys.ts` の頁「集合」に足し、`keyboardCoverage.test.ts` が守る

| 新しく読める形 | 入れ口 |
|---|---|
| $\exists t\in(0,1)$・$\exists k\in\{\dots\}$・$\exists n\in\mathbb Z$ | 論理の ∃・∀ のキーの長押しに `\exists #?\in\left(#?,#?\right),\ #?` と `\exists #?\in\left\{#?\right\},\ #?` |
| $\{x\mid\dots\}$・$\{n\in\mathbb Z\mid\dots\}$ | `{xy\|}` のキーの長押しに `\left\{x\mid#?\right\}`・`\left\{n\in\mathbb{Z}\mid#?\right\}` |
| 像 $\{f(t)\mid t\in S\}$ | 新しいキー `{f(t)\|}` = `\left\{#?\mid t\in\left[#?,#?\right]\right\}` |
| 式の族 | 同じキーの長押しに `\left\{y=#?\mid a\in\left[#?,#?\right]\right\}` |
| 有限集合・区間 $(a,b)$ | 新しいキー `{ , }` = `\left\{#?,#?\right\}`、`[a,b)` の長押しに $(a,b)$・$(a,b]$ |

- **サンプル**（新しいファイル `web/src/lib/samples/sets26.ts`。欄は大分類「論理」の中に「集合の書き方」）: 自分たちの例で 12 個。どれも**同じ集合を 2 通り以上で書いて重ねる**か、スライダーで端・番号が動くもの（例: 直線の族 $\{y=ax\mid a\in[1,b]\}$ と扇形／$\exists$ と像と条件で書いた $[0,4)$／$\cos x=0$ の点とグラフ／整数の点と $\sin x>0$／円板の和 $\exists k\in\{0,\dots,n\}$）。渡された md の題名・例は使わない
- **確かめ**: `steps.json` の全部（140 例と変形 60）を画面で流し直す。**黙って違うが 0**、悪くなったもの 0。サンプルの一巡（`check.cjs`）で誤り・console・WebGL 0、集合・論理・関係・位相の欄は前の絵と並べて見る。時間（WASM の大きさ・行ごとの速さ）を 0 章に
- **README**: 集合の書き方の節に、2.1 の決まり（どの名前が束縛か）・開いた端・式の族・有限の像を足す。`\{5\}` の説明を直す（今は「今までどおり数」）。更新の知らせに 2.6 の表を短く
- **issue**: #385 の 1・4・5 つ目、#145 に結果を書く（閉じるかは本体が決める）

### 後の組（SN15〜SN22）

締め切りの後。始めるときに、下を 5 章の形に広げてから出す。

- **SN15 数直線の集合の演算の残り**（束 7。中・B）: 平面の集合と混ぜた演算の文、3 つ以上の名前の式 $A\cup(B\setminus C)$ の数直線の段を 1 枚に並べる見せ方（⚙）、長さ（測度）を説明に。芯は SN4 の `LineSet`。前提 SN5。例: $A=[0,2]$, $B=[1,3]$, $C=\{1.5\}$ で $A\cap B\setminus C$ は ○ 1 つの区間、長さ 1
- **SN16 番号・点ごとの集合**（束 11。大・A）: 左辺に添字・引数のある集合の定義 $F_a=\{(x,y)\mid\dots a\dots\}$・$S_x=\{y\mid(x,y)\in S\}$・$F(x)=[0,x]$。FV5 の `table::claim`（番号つきの $C_n$）を広げ、`set_def` が引数つきで引けるようにする。今は $F_2$ が黙って数のスライダーになるので、**少なくとも誤りにする所だけ先に出してよい**。
  グラフ $\{(x,y)\mid y\in F(x)\}$・$\bigcup_{a\in[0,1]}F_a$ は SN7・SN10 の道へ。例: $F_a=\{(x,y)\mid y\ge ax^2\}$ で $(1,1)\in F_1$ 真・$(1,1)\in F_2$ 偽
- **SN17 無限の $\bigcup$・$\bigcap$、上極限・下極限、集合の漸化式**（束 13。大・A）: $\bigcup_{n=1}^{\infty}$ は $\exists n\in\mathbb N$、$\bigcap$ は $\forall n\in\mathbb N$ として SN7 の道へ。端が単調な区間の列は、極限で端と開閉を決める（$\bigcap_{n}(-\frac1n,2+\frac1n)=[0,2]$・$\bigcup_n[\frac1n,n]=(0,\infty)$）。
  解けないときは「$n\le N$ まで」の図と知らせ。漸化式 $C_{n+1}=\frac14C_n\cup(\frac34+\frac14C_n)$ は段の番号で開く。上極限は $\bigcap_m\bigcup_{n\ge m}$ に開く
- **SN18 集合の計算**（束 18。大。2〜3 本に分ける）: (a) $\operatorname{dom}f$ は SN6 の `defined`。(b) $A+B=\{a+b\mid\dots\}$・$cA$ は像、点と集合の距離と $\varepsilon$ 近傍は SN13 の下限（今は、線分までの距離を $\min$ で書いた不等式が 30 秒で落ち着かない。線分・有限集合・円板は閉じた形で）。
  (c) $\operatorname{argmin}$ は「下限と等しい点」を `LineSet` で。(d) $\lVert(x,y)\rVert_p$・$\lVert\cdot\rVert_\infty$、$\operatorname{conv}$。例: $\{(0,0),(2,0)\}+\{(x,y)\mid x^2+y^2\le1\}$ は円板 2 つ
- **SN19 複素数の集合の残り**（束 15。中・B）: $\{z\in\mathbb C\mid\lvert z-1\rvert<\lvert z+1\rvert\}$、$z^n=1$ の解の点、$w=f(z)$ の像の領域。今の複素数の設定（`complexZ`）と読み分けを 1 つに。例: $\{z\in\mathbb C\mid z^4=1\}$ は 4 点
- **SN20 次元の混在・4 成分**（束 19。大・A）: $\{(x,y,0)\mid\dots\}\cup\{(0,0,z)\mid\dots\}$ のような面と線と点の和を 1 行で、4 成分の要素は表示中の座標の切り口か影で（`plan-stage7b-mixed-dimensions.md`・文書 16 の道に乗せる）。例: 円板と、その中心を通る長さ 2 の線分
- **SN21 集合の集合・行列**（束 20。大・P が先）: $\mathcal P(\{0,1\})$ は要素の並び（4 個）と包含のハッセ図（文書 13 の部品）、行列の集合は成分の平面に。点の図にならない 9 例は、図でなく**説明と判定**（要素の数・真偽）で答える
- **SN22 相対位相・数直線の位相・有理数**（束 17。大・A）: $\operatorname{int}_{Y}A$・部分空間の中での開閉、$\{x\mid\dots\}$ の $\partial$・閉包・内部を数直線の中で（`LineSet` の端の付け替えで正確に）、$\mathbb Q$ の稠密さ（$\overline{\mathbb Q\cap[0,1]}=[0,1]$・内部は空）。例: $\{x\mid0<x\le1\}$ の $\partial$ は $\{0,1\}$

## 6. 危ない所

- **開閉は 1 点の違い**: 数値の確かめ（$10^{-9}$ の許し）では見分けられない。端の答えは、式の計算（$<$ か $\le$）で決め、数値で決めたときは文に出す
- **束縛の決まりを広げすぎない**: ふつうの行・$\sum$・積分・関数の定義の読みは変えない。SN3 のテストの「変えない確かめ」と、全サンプルの行の文（`latexToText`）の前後の比べが守り
- **条件の数が増える**: 割れない所の枝・開いた端の場合分けで、選言標準形が 2〜3 倍になる。係数が 0 でない数のとき・閉じた端のときは増やさない。上限 64 に当たったら、枝ごとに描く道（SN7）へ
- **`LineSet` の見落とし**: 零点の探し方は「見つからなかった」を「無い」と言わない。区間演算で無いと言えた所だけ `complete`
- **#387 とぶつかる**: 自己参照の守り（定義を開く回数）は #387 の形を使う。SN6 の `set_def` の変更は、その後に取り込む
- **行の種類が変わる**: $\{2\}$・$A=[0,1]$ が集合になると、使うほかの行（$A+1$・$\operatorname{fit}(A,\dots)$）の読みが変わりうる。式の位置では要素ごとの計算（D2）

## 7. ほかの計画との関係

- 文書 11（集合の境界）: 縁の線・○● の決まりは変えない。SN8・SN11 はその入り口を増やす
- 文書 13（関係）: 有限の台の判定・合成・像の道はそのまま。SN3 の仮の名前と SN6 の `member` が下を支える
- 文書 21（読み取り）・文書 22（描画の正しさ）: 読み分けの表に SN5 の分を足す
- 文書 25（分野ごとの見方）: 重なりは 2.7。FV5・FV21 が先に受けて `No` を返した行だけが、この文書の道に来る
