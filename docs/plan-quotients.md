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
| NQ3（同一視で割った商） | まだ | NQ2 の後 |
| NQ4（見方の間で点を動かす） | まだ | NQ2 の後（NQ3 と並べてよい） |
| NQ5（数の集合の計算・詰まった商） | まだ | NQ1・SN9 の後 |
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
- **確かめ**: DIGEST
- **手元で見るべき式**: $\mathbb R^2/\mathbb Z^2$（3D で ▶）・$\mathbb R/L\mathbb Z$ と $[a]_{\mathbb R/L\mathbb Z}$（見方を 3 つとも）・$\mathbb C/(\mathbb Z+\tau\mathbb Z)$（$\tau$ を複素数のスライダーで）・$\mathbb Z/12\mathbb Z$（$+k$）・$\mathbb Q/\mathbb Z$・$\mathbb Z^2/\langle(2,1),(0,3)\rangle$
- **測った時間**（クラウド・WASM・ソフトウェアの描画）: トーラス 140〜220 ms（▶ の 49 コマを全部作る）、円 10〜30 ms、類の行 1〜40 ms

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
