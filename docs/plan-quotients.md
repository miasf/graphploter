# 計画: 数の集合と商の行

文書 27（`docs/plan-roadmap.md`）。2026-12-22 の利用者の要望から始まる。

> 「集合の ℝ に関して。ℝ だったら x 軸、ℝ² だったら xy 平面、ℝ³ だったら空間そのものになるようにして」「他の集合（ℂ、ℚ、ℤ、ℕ など）でも試して」「単体の場合も」「（渡した md）これ参考にして」

渡された md の 69 例のうち、書き方の種類ごとに選んだ 58 行を本物の画面に入れて調べた（1 章）。渡された md は公開しない。この文書には数と、自分たちで作った例だけを書く。

1 ステップ = 1 PR。名前は **NQ1〜NQ6**（number sets and quotients）。担当は `docs/agent-tiers.md` の段階。

## 0. 進み具合

| ステップ | 状態 | 記録 |
|---|---|---|
| NQ1（数の集合の行） | 済み（2026-12-22） | 文書 26 の **SN5a** と同じもの。指示書と記録はそちら |
| NQ2（群で割った商） | 済み（2026-12-22、クラウド `claude/nq2`） | 下の「記録」 |
| NQ3（同一視で割った商） | 済み（2026-12-22、クラウド `claude/nq3`） | 下の「記録」 |
| NQ4（見方の間で点を動かす） | まだ | NQ2 の後（NQ3 と並べてよい） |
| NQ5（数の集合の計算・詰まった商） | 済み（2026-12-22、クラウド `claude/nq5`） | 下の「記録」 |
| NQ6（サンプル・キー・README） | まだ | 前の全部の後 |

### 記録

#### NQ2

- **作ったもの**: `core/src/views/quotient.rs`（商の行・名前つきの商 $T=\mathbb R/\mathbb Z$・類 $[a]_{X/\Lambda}$・2 つの類の比べ $[a]_{X/\Lambda}=[b]_{X/\Lambda}$）、格子の計算の芯 `core/fieldnum/src/lattice.rs`（基底を縮める・いちばん近い格子点の全部・平らな距離・整数の格子の決まった形と群の形）、⚙ `QuotientSettings.svelte`（見方・点 $a$・$+k$ の矢印・$\mathbb Q$ の分母の上限）、行どうしのつながり `views/quotientFollow.ts`、`latex.ts` の `quotientRow`、サンプル 7 個。キーは $\mathbb Z$ の長押し
- **考え方**: どの商も「軸の並び（$\mathbb R$・$\mathbb Z$・$\mathbb Q$）と、基底 1〜2 本」にそろえ、点は基底の座標 $(s,t)$ で持つ。見方は $(s,t)$ を置く場所の違いだけ。同じ類かは、厳密値の道の式（分数・$\pi$・根号・スライダーの小数）のまま $B^{-1}(p-q)$ が整数かで決める。厳密に計算できない数だけ小数で比べ、行の説明にそう書く
- **計画との違い**
  - 「同じ類か」の判定は `fieldnum` でなく `quotient.rs` にある（分数・$\pi$ の計算が core の厳密値の道にあるため。`fieldnum` は依存を足せない）。`fieldnum` にあるのは `f64` と整数の計算
  - $\mathbb R\times\mathbb Z$ の商（輪の列・縦の線）と、$\mathbb R/\mathbb Z\times\mathbb R$（円柱）も同じ仕組みで描ける
  - 分数の形 $\frac{\mathbb R}{\mathbb Z}$ も読む（入力欄で / を打つと分数になるため）。`latex.ts` の分数の変換は変えず、計算エンジンが読む。$\frac{\mathbb R^2}{2\mathbb Z^2}$ だけは $2\mathbb Z\times\mathbb Z$ と同じ文で届くので、書き方を案内する誤りにした
  - 割る側の冪は `ℤ×ℤ` に開かず `ℤ^(2)` のまま渡す。このため `latexSets.test.ts` の $\mathbb R^2/\mathbb Z^2$ の期待の文を `ℝ^(2)/ℤ×ℤ`（どこにも読めなかった）から `ℝ^(2)/ℤ^(2)` に直した
  - `App.svelte` を少し触った（計画の「触る所」に無い）: 類の行に、同じ図の商の行の見方を `follow` で送る所と、貼る動き ▶ を同じ商の行で一緒に進める所
- **足りない口・残り**
  - 絵の札（`Label`）は ▶ で動かない。$\mathbb Z/n\mathbb Z$ の番号は、長さ 0 の矢印の字で代えた
  - 画面で重なる 2 つの違う類（$0$ と $10^{-20}$）は、後の点が前の点の下に隠れる（説明の文では区別が出る）
  - 2D の $yz$・$zx$ 平面と、回した座標での表示範囲は、$xy$ 平面のつもりで決めている。$\mathbb Q$ とほかの集合の積の商・3 次元以上は誤りの文
  - 円は周の長さが $L$ なので、はじめの表示範囲（±10）では $\mathbb R/\mathbb Z$ が小さい（Q2 の決めごとのとおり。サンプルは範囲を合わせてある）
- **確かめ**: サンプルの全部の行（1,940）とテストの式（1,345）を `row_digest` で前後に比べ、サンプルで変わった行は 0。変わったのはテストの式 `ℝ/ℤ`（描ける）と `ℝ^(2)/ℤ×ℤ`（誤りの文）の 2 つだけ（流すたびに揺れる 134 行は、種類の文と数が同じ）
- **手元で見るべき式**: $\mathbb R^2/\mathbb Z^2$（3D で ▶）・$\mathbb R/L\mathbb Z$ と $[a]_{\mathbb R/L\mathbb Z}$（見方を 3 つとも）・$\mathbb C/(\mathbb Z+\tau\mathbb Z)$（$\tau$ を複素数のスライダーで）・$\mathbb Z/12\mathbb Z$（$+k$）・$\mathbb Q/\mathbb Z$・$\mathbb Z^2/\langle(2,1),(0,3)\rangle$
- **測った時間**（クラウド・WASM・ソフトウェアの描画）: トーラス 140〜220 ms（▶ の 49 コマを全部作る）、円 10〜30 ms、類の行 1〜40 ms

#### NQ3

- **作ったもの**: `core/src/views/quotient/` の 3 つのファイル（`identify.rs` = 書き方を読む・貼り方・同じ類、`shapes.rs` = 平らな形から貼る途中の形、`glued.rs` = 3 つの見方の絵と、$S^n$・$D^n$ の行）、
  `topology::classify_with_boundary`（1 回だけの文字を縁として数える）、`latex.ts` の `gluedText`（$\{0,1\}$ を組と読まない・類の下付きの中でも読む）、「図に合わせて拡大」のボタン（`scene::Act::Zoom`・`ViewNotes.svelte`・`App.svelte` の `zoomToFigure`）、サンプル 6 個
- **考え方**: 貼り方は、式の文字に数を入れた**厳密な値**から決める（文字の名前・左右の順・同じ名前のスライダーによらない）。4 辺の文字列に直して名前・$\chi$・縁・向きを出す。同じ類かは、厳密値のまま貼る相手を全部たどって決める（角は 4 つまで）。
  貼る途中の形は、進み具合 $q$ と点について連続な 1 つの式（メビウスの帯は半回転ねじりながら輪に、クラインの壺は筒の芯の向きを曲げて瓶に、射影平面は円板 → 半球 → クロスキャップ $(2xz,2yz,z^2-x^2)$）
- **計画との違い**
  - `classify` は変えず、縁を数える口を別に足した。1 回だけの文字を誤りにすることを、今までのテスト（`classify_rejects_letters_not_twice`。`surface(…)` の行の誤りの文）が留めているため
  - 今のサンプルの貼る式は、円柱・トーラスのほかは使わなかった。サンプルのクラインの壺は 4 次元か 8 の字の形なので、よく知られた瓶の形を新しく作った
  - 計画に無いもの: 正方形の縁を 1 点に（$[0,1]^2/\partial[0,1]^2$）、角を挟む辺どうし（$(0,t)\sim(t,0)$。2 組で球面）、折る所の違う $x\sim2-x$、ずらす $x\sim x+1$（$\mathbb R/\mathbb Z$ と同じ道）
  - $S^1\times S^1$ は $\mathbb R^2/(2\pi\mathbb Z)^2$ として描く。見方の切り替え・▶ も使える
  - 触る所に無いファイルを触った: `App.svelte`・`types.ts`・`ViewNotes.svelte`・`scene.rs`（拡大のボタン）、`quotientFollow.ts`・`viewNames.ts`（類の行・名前つきの商）
- **足りない口・残り**
  - 角を挟む辺を逆向きに貼る形（$(0,t)\sim(1-t,0)$ など）と、1 組だけの円板は、貼った形の式が無いので基本の領域を出す（名前と $\chi$ は出る）
  - 描けないもの（誤りの文を出す）: $\mathbb R^2$ の同一視、点どうしの同一視、辺の一部だけの貼り合わせ、1 次式でない貼り方、片側の開いた区間、$D^2$ の縁だけの $p\sim-p$、同一視の商どうしの積
  - 式の中の値としての $S^1$（$x\in S^1$ など）は読まない。行だけ
- **確かめ**: サンプルの今までの行（2,040）とテストの式（1,692）を `row_digest` で前後に比べ、サンプルで変わった行は 0（ハッシュの違う 139 行は、元の版どうしでも同じ 139 行が違い、種類の文と数は同じ）。変わったテストの式 53 は全部、同一視の行。core 2,828 個・fieldnum 44 個・web 130 ファイルが通過。拡大のボタンは、押す前・押した後・戻した後で、左の欄のボタンと式の欄（999 個）の位置が 1 つも動かない
- **手元で見るべき式**: $K=[0,1]^2/((0,v)\sim(1,v),(u,0)\sim(1-u,1))$（3D で ▶。筒の端が横から入る所）・$S^2/(p\sim-p)$ と $[(0,\cos c,\sin c)]_P$・$[0,1]\times[-1,1]/((0,t)\sim(1,kt))$（$k=\pm1$）・$D^2/\partial D^2$・$\mathbb R/\mathbb Z$ の「図に合わせて拡大」
- **測った時間**（クラウド・WASM・ソフトウェアの描画）: クラインの壺 710〜1,970 ms・射影平面（正方形から）600 ms・メビウスの帯 450〜780 ms・$S^2/(p\sim-p)$ 300〜380 ms・$D^2/\partial D^2$ 270〜710 ms（▶ の 49 コマを全部作る。サンプルを開いた直後の最初の計算）、円・半直線 13〜110 ms、類の行 1〜140 ms

#### NQ5

- **作ったもの**

  | もの | 場所 |
  |---|---|
  | $2\mathbb Z$・$3\mathbb Z+1$・$a\mathbb N$・$\mathbb Z+i\mathbb Z$・$(1,0)\mathbb Z+(\frac12,\frac{\sqrt3}2)\mathbb Z$・$\mathbb Z[\sqrt2]$ の読みと行、定義 $A=2\mathbb Z$、数だけの所属 | `core/src/views/numbers/scaled.rs` |
  | 等間隔の点の $\cap$・$\cup$・$\setminus$・$\triangle$・補集合（中国の剰余定理） | `core/src/views/lines/steps.rs` |
  | 有理数の上の 1 次独立・群の基底・整数の係数で書けるか、詰まった商 $\mathbb R/\mathbb Q$・$\mathbb R/(\mathbb Z+\sqrt2\mathbb Z)$ | `core/src/views/quotient/dense.rs` |
  | $t\in\mathbb Q$・$t\notin\mathbb Q$ の像 | `core/src/set_image/rational.rs`（点の計算は `discrete.rs` の `listed`） |
  | 分母・係数の上限を増やす ▶ | `core/src/views/numbers/grow.rs` |

  サンプル 5 個（「数論と保型形式」3・「位相幾何」1・「点集合位相」1）、テスト `core/tests/number_sets.rs`（25 個）
- **考え方**
  - 詰まるかは、数を「有理数 ×（$\sqrt n$ と $\pi$ か $e$ の一方のべきの積）」の和に分けて決める。この形だけなら 1 次独立が分かっているので、「有理数でない」「整数の係数で書けない」を断定できる。$\sin1$・$\pi+e$ などは「判定できません」。小数で代えた数からは断定しない
  - 演算・条件の中の $2\mathbb Z$ は $\{k\mid\frac{k-0}2\in\mathbb Z\}$ に書き直す。解析器と `logic.rs` は変えていない。数直線の演算の行はこの形を見て整数で計算し、$x-y\in2\mathbb Z$ のような行は今までの道が読む
  - 詰まって見えるかは、答えの点の間隔で決める（$101\mathbb Z\cap103\mathbb Z$ は 10403 おき。$2\mathbb Z\cap(2\mathbb Z+1)$ は縮小しても空）
- **計画との違い**
  - $t$ がどんなに大きくても像が見えている形（円の媒介変数）は、分子の大きさも分母と同じ上限で止める。$(\cos t,\sin t)$ のように行き先の決まらない像は $\lvert t\rvert\le16$ まで。どちらも行にそう書く
  - 稠密と書くのは、式が連続で、条件が不等式（$\le$ は 1 次だけ）と $\ne$ だけのとき。等式の条件では書かない
  - `latex.ts` で変えたのは、係数の付いた冪 $2\mathbb Z^2$ だけ（`2ℤ×ℤ` → `2(ℤ×ℤ)`。$2\mathbb Z\times\mathbb Z$ と同じ文になっていた）
  - 触る所に無いファイル: `equation.rs` の 1 行（$\cup$ の中の有理数の像を、点だけにする）、`views/mod.rs` の `matching` を見えるように、⚙ の 2 つの部品、`viewNames.ts`
- **替えた今までのテスト**: `view_quotient.rs` の「$\mathbb R/\mathbb Q$ は、まだ描けません」と、`set_line.rs` の「$\{n\mid n\in\mathbb Q\}$ は誤り」。どちらも、このステップで描けるようにした式。新しい答えを確かめる形にした
- **確かめ**: サンプルの今までの行（2,159）とテストの式（2,021）を `row_digest` で前後に比べ、サンプルで変わった行は 0（ハッシュの違う 137 行は、元の版どうしでも違い、種類の文と数は同じ）。
  変わったテストの式は 4: 誤りから絵になった $\mathbb R/\mathbb Q$・$\mathbb R/(\mathbb Z+\sqrt2\mathbb Z)$・$\{n\mid n\in\mathbb Q\}$ と、3 秒で調べた組の数を文に書く行 1 つ（元の版でも流すたびに変わる）。core 2,926 個（飛ばした 124）・fieldnum 44 個・web 130 ファイル（`curtain.test.ts` も）が通過、`npm run check` 誤り 0。クラウドの Chrome（SwiftShader）でサンプル 5 個と、3D の格子・薄い曲線を見た
- **足りない口・残り**
  - 集合の演算 $\mathbb Q\cup[0,1]$・$2\mathbb Z=\mathbb Z$ のような等しさ（SN12）・$\mathbb N$ どうしの和・3 成分の格子・$f(2\mathbb Z)$ は、まだ読めない。$x\in\mathbb Q$ の所属も SN6 のまま
  - 有理数の文字が 2 つの像 $\{(s,t)\mid s,t\in\mathbb Q\}$ は、案内の誤り
  - 詰まった商は 1 次元の $\mathbb R$ だけ。$\mathbb R/2\mathbb Q$・$\mathbb R^2/\mathbb Q^2$・$\mathbb C/\mathbb Q$ は「まだ描けません」のまま
  - 詰まった集合の名前（$A=\mathbb Z+\sqrt2\mathbb Z$）は、数だけの所属には使えるが、$\cap$・$\cup$ には使えない
  - $2\mathbb Z$ を条件に入れた行（$4\in A\land\dots$・$x-y\in2\mathbb Z$）の判定は、今までの $\sin\pi x=0$ の道
  - 重なった点は、上の行が手前に出る（$a\mathbb Z\cap4\mathbb Z$ を目立たせるには、上に書く）
  - 長押しのキーは足していない（NQ6）。書いた記号（$\mathbb Z$・$\mathbb Q$・$\cap$・$\setminus$・$\mid$・$\in$・$\notin$）はどれも今の数式キーボードにある
- **手元で見るべき式**: $2\mathbb Z$ と $\mathbb Z\setminus2\mathbb Z$（大きく縮小）・$\mathbb Z+(p+qi)\mathbb Z$（スライダー）・$\mathbb Z+\sqrt2\mathbb Z$ と $\mathbb R/\mathbb Q$（▶。2 色の小さい点の見分け）・円の有理点（▶ と ⚙ の分母の上限）・$\{(t,t^2)\mid t\notin\mathbb Q\}$
- **測った時間**（クラウド。最適化した版の計算だけ）: $a\mathbb Z+b$・演算・格子 0.03〜0.3 ms、詰まった集合 0.1〜0.5 ms（深く拡大して 12 ms）、有理数の像 0.5〜2 ms。クラウドの Chrome では 1 行 1〜130 ms

## 1. 調べた結果（2026-12-22、`c96d9e9b`）

| 種類 | 例 | 今 |
|---|---|---|
| 数の集合だけの行 | $\mathbb R$・$\mathbb Z$ | 平面の塗り・縦線。3D では $\mathbb R$ が何も出ない → NQ1 |
| 冪・積 | $\mathbb R^2$・$\mathbb R\times\mathbb Z$ | 全部誤り → NQ1 |
| **群で割った商** | $\mathbb R/\mathbb Z$・$\mathbb R^2/\mathbb Z^2$・$\mathbb Z/12\mathbb Z$・$\mathbb Q/\mathbb Z$・$\mathbb C/(\mathbb Z+i\mathbb Z)$ | **全部誤り**（「ここで式が終わるはずです」）→ NQ2 |
| **同一視で割った商** | $[0,1]\times[-1,1]/((0,t)\sim(1,-t))$・$S^2/(p\sim-p)$・$D^2/\partial D^2$ | **全部誤り** → NQ3 |
| 類 1 つ | $[\frac14]_{\mathbb R/\mathbb Z}$ | 誤り（関係の下付き $[a]_\sim$ は動く）→ NQ2 |
| 数の集合の計算 | $2\mathbb Z$・$\mathbb Z+i\mathbb Z$・$\mathbb Z\cap[-3,3]$・$\mathbb R\setminus\mathbb Q$ | 誤り → NQ5（$\cap$・$\setminus$ は文書 26 の SN5） |
| 有理数を動かす像 | $\{(\frac{1-t^2}{1+t^2},\frac{2t}{1+t^2})\mid t\in\mathbb Q\}$ | 誤り「$\mathbb Q$ は描けません」→ NQ5 |
| 整数を動かす像 | $\{m(1,0)+n(\frac12,\frac{\sqrt3}2)\mid m,n\in\mathbb Z\}$ | 描ける |
| 同じ、数直線の上 | $\{\frac pq\mid 0\le p\le q\le8\}$・$\{x+\frac14\mid x\in\mathbb Z\}$ | 点の数が違う（23 のはずが 69、いくつも並ぶはずが 3）→ 文書 26 の SN4・SN9 |
| 同値関係 | $x\sim y\iff x-y\in\mathbb Z$ | 描けて、判定も正しい |

**もうある部品**: 同値関係の判定と類の塗り分け（`core/src/relation/class.rs`）、正方形の辺の文字列から $\chi$・向き・名前を出す分類（`core/src/topology.rs` の `classify`）、
平らな正方形から貼り終わった形までの式（`web/src/lib/samples.ts` の `gluedTorus`・`gluedMoebius`・`glueInterval` ほか）、格子の絵と升（`core/src/views/table.rs`）、▶ のコマと小さなグラフ（`Scene`）。足りないのは、**商という書き方を読んで、これらにつなぐ所**。

## 2. 設計

### 2.1 商の行は、3 つの絵を持つ

$X/{\sim}$ の点は「類」で、1 つの類には元の点がたくさんある。だから 1 行から次の 3 つを出し、⚙「見方」で切り替える。どの見方でも、選んだ点 $a$ の類を同じ色で強調する。

| 見方 | $\mathbb R/\mathbb Z$ | $\mathbb R^2/\mathbb Z^2$ |
|---|---|---|
| 元の点 | 数直線に類の点 $a+n$ | 平面の格子と、類の点の全部 |
| 基本の領域 | 区間 $[0,1)$。両端に「同じ点」の印 | 正方形。貼る辺に同じ色の矢印 |
| 貼った形（はじめの見方） | 円 | トーラス。▶ で正方形から貼る |

### 2.2 同じ類かどうかは、絵からではなく元の値で決める

- 格子 $\Lambda=\langle b_1,\dots,b_k\rangle$ なら、$B$ の列を基底にして $B^{-1}(p-q)\in\mathbb Z^k$。有理数で書いた値は分数のまま計算する（$10^{-20}$ と $0$ は、画面で重なっても別の類）
- 代表は、基底の座標を 1 つずつ $t-\lfloor t\rfloor$ にしたもの。負の数でも $[0,1)$ に入る（$-\frac14\mapsto\frac34$）
- 平らな距離 $d([p],[q])=\min_{\lambda\in\Lambda}\lvert p-q+\lambda\rvert$ は、代表の差の丸めでは求まらない（斜めの格子で外れる）。基底を縮めてから、近くの格子点を全部比べる。最短の道が 2 本以上なら全部描く
- 3D で自分と交わって見える所（クラインの壺・射影平面）は、同じ点と扱わない

### 2.3 図が作れない商

$\mathbb R/\mathbb Q$ や $\mathbb R/(\mathbb Z+\sqrt2\mathbb Z)$ は、割る側が詰まっていて基本の領域が無い。誤りにせず、「元の点」の見方だけを出し（類を 2 つ選んで、どちらも同じ区間に詰まっている様子）、基本の領域と貼った形が無い理由を文で言う。割る側の階数は、係数の間に整数の関係があるかで決める（$\sqrt2$ は有理数でないと、式の形から分かるときだけ断定。分からなければ「判定できません」）。

## 3. 決めてもらうこと

**全部決まった（2026-12-22）**: Q1 は (a) 貼った形、Q2 は (a) 周の長さが $L$、Q3 は (a) 円周の上の $n$ 点、**Q4 は (c) NQ2〜NQ6 を全部 1/3 までに**。間に合わなければ、文書 25・26 の優先の低いステップ（FV13 → FV10 → SN13 → SN11 → SN10）を先に落とす。

| # | 決めること | 選べる形 | おすすめ |
|---|---|---|---|
| Q1 | 商の行のはじめの見方 | (a) **貼った形** (b) 基本の領域 (c) 3 つを並べる | **(a)**。$\mathbb R^2/\mathbb Z^2$ と書いてトーラスが出るのがいちばん分かりやすい。⚙ で切り替え |
| Q2 | $\mathbb R/L\mathbb Z$ の円の大きさ | (a) **周の長さが $L$**（半径 $\frac L{2\pi}$） (b) いつも半径 1 | **(a)**。$L$ を動かすと円の大きさも変わり、長さの意味が残る。トーラスは 3D で長さを保てないので見やすい大きさに決め、「平らな距離とは違う」と書く |
| Q3 | $\mathbb Z/n\mathbb Z$ の絵 | (a) **円周の上の $n$ 点**（時計。⚙ で $+k$ の矢印） (b) 数直線の $0,\dots,n-1$ | **(a)**。輪の線は描かないか、ごく薄く（元は点だけ） |
| Q4 | いつ作るか | (a) **NQ2・NQ3 を 1/3 までに、NQ4〜NQ6 は後** (b) 全部後 (c) 全部 1/3 までに | **(a)**。間に合わなければ文書 25・26 の後の波（FV13・FV10・SN13・SN11・SN10）を先に落とす |

## 4. ステップ

| ステップ | 中身 | 前提 | 大きさ | 担当 |
|---|---|---|---|---|
| **NQ1** | 数の集合の行（文書 26 の SN5a） | — | 中 | A |
| **NQ2** | 群で割った商 $\mathbb R/L\mathbb Z$・$\mathbb R^2/\Lambda$・$\mathbb C/(\mathbb Z+\tau\mathbb Z)$・$\mathbb Z/n\mathbb Z$・$\mathbb Z/m\mathbb Z\times\mathbb Z/n\mathbb Z$・$\mathbb Z^2/\Lambda$・$\mathbb Q/\mathbb Z$ と、類 $[a]_{X/\Lambda}$ | NQ1・Q1〜Q3 | 大 | A |
| **NQ3** | 同一視で割った商（辺の貼り合わせ・$x\sim-x$・縁を 1 点に）。$S^n$・$D^n$ と $S^1\times S^1$ の読みも | NQ2 | 大 | A |
| **NQ4** | 見方の間で点を動かす（代表・類・最短の道・平らな距離・トーラスの上の直線） | NQ2 | 中 | B |
| **NQ5** | 数の集合の計算 $a\mathbb Z+b$・$\mathbb Z+i\mathbb Z$・$t\in\mathbb Q$ の像・詰まった商 | NQ1・SN9 | 中 | B |
| **NQ6** | サンプル・キー・README | 前の全部 | 小 | C |

### NQ2 の芯のテスト（手で計算した答え）

| 入れるもの | 答え |
|---|---|
| $-\frac14,\ \frac34,\ \frac74$ in $\mathbb R/\mathbb Z$ | 3 つとも同じ類、代表 $\frac34$ |
| $0$ と $10^{-20}$ in $\mathbb R/\mathbb Z$ | 別の類 |
| $\mathbb Z/12\mathbb Z$ | 12 点。$-1$ と $11$ は同じ点 |
| $\mathbb Z/4\mathbb Z\times\mathbb Z/5\mathbb Z$ | 20 点。どの点も隣は 4 つ |
| $\mathbb Z^2/\langle(2,1),(0,3)\rangle$ | $\lvert\det\rvert=6$ 個の類。$(2,1)$ と $(0,0)$ は同じ、$(1,0)$ は別 |
| $\mathbb R^2/\mathbb Z^2$ | $(0,0),(1,0),(0,1),(1,1)$ は同じ類。$(\frac14,0)$ と $(0,\frac14)$ は別。$\chi=0$・向き付け可能 |
| $\mathbb R^2/(\mathbb Z\times\{0\})$ | 円柱（高さは表示範囲で切れる。縁の印を付けない） |
| $\mathbb C/(\mathbb Z+\tau\mathbb Z)$, $\tau=\frac12+i$ | 基本の平行四辺形の面積 1。$\operatorname{Im}\tau=0$ は誤りの文 |
| 平らな距離 $[(0.98,0.2)]$ と $[(0.03,0.2)]$ | $0.05$ |
| $\Lambda=\langle1,\ \frac12+\frac i4\rangle$ で $p-q=0.49+0.49\left(\frac12+\frac i4\right)$ | 最短の格子点は $0$ でなく $\frac12+\frac i4$ の側 |

NQ2 は `core/src/views/quotient.rs`（新規。$\Lambda$ の計算の芯は `core/fieldnum/` に置く）と、`latex.ts` の行の全体の $/$ の読み（左が数の集合・その積のときだけ。$f/g$ の割り算は変えない）。

### NQ3 の芯

辺の対応 $(0,t)\sim(1,\pm t)$・$(u,0)\sim(\pm u,1)$ を 4 辺の文字列に直し、`topology::classify` で名前を決め、今のサンプルの貼る式で描く。縁が残る形（円柱・メビウスの帯）は `classify` がまだ受けないので、1 回だけの文字を縁として数えられるようにする。
答えの例: 片方だけ逆向き 1 組 → メビウスの帯（$\chi=0$・縁 1 本・不可）、同じ向きの 2 組 → トーラス、片方だけ逆向きの 2 組 → クラインの壺（$\chi=0$・不可）、$S^2/(p\sim-p)$ → 射影平面（$\chi=1$）、$D^2/\partial D^2$ → 球（$\chi=2$）、$\mathbb R/(x\sim-x)$ → 半直線 $[0,\infty)$（$0$ の類だけ 1 点）。

## 5. ほかの計画との関係

- 文書 1（貼り合わせ・位相）と文書 13（同値関係）: 呼ぶだけ。中を変えない（NQ3 の `classify` の縁だけ足す）
- 文書 25: FV14a（群の作用）の軌道の空間は商なので、NQ2 の格子の計算を使える。FV12（鏡映の生成元）も
- 文書 26: SN5a = NQ1。$\{\frac pq\mid\dots\}$ の点の数は SN9、$\mathbb Z\cap[-3,3]$ は SN5
