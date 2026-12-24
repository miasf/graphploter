あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の実装の担当です。

# 仕事
**集合の極限を、記号でも、和集合・共通部分の定義どおりでも書けるようにする**。番号 $n\to\infty$ の上極限・下極限・極限に加え、実数の文字 $t\to a$・右極限 $t\to a+$（$t\downarrow a$）・左極限 $t\to a-$（$t\uparrow a$）の集合の極限も。どの書き方でも同じ集合・同じ答えになり、等しいかの文の左右どちらに書いても読めること。
触るのは集合の極限の読み（web/src/lib/latex.ts の lim・⋃・⋂ の腕、core の集合の族と極限の所）・core/src/claim/sets.rs の両辺の読み・core/src/logic/endless.rs（番号つきの ⋃・⋂ を ∃・∀ にして消す所）。judge.rs の証拠と views/evidence・views/neighborhood は ε–δ の担当、漸化式の `term_by_term` は別の担当、views/algebra.rs は BA2 の担当が直しているので変えない。

# 始め方
`git fetch origin && git checkout -b claude/sl2 origin/claude/sl2`（この指示のファイルだけを足した枝。最後に docs/fix-sl2.md を消してから終わる）
まず docs/cloud-notes.md を全部読み、「共通の決まり」に従ってください。次に docs/plan-number-sets.md（文書 34）の NS1〜NS3 の記録、docs/plan-textbook-input.md（文書 33）の集合の極限の記録（「lim A_n」「A_∞」で探す）、docs/ui-layout.md、触る所のコードと、その頭の説明を読む。

# 進め方
1. 下の「下調べ」は、少し前の版で試した結果。行の番号はずれているので、名前で探す。答えの値は手計算で確かめ直してから使う。
2. 1 件ごとに、テストを先に書く。名前・数・向き・開閉を変えた例を入れ、真の例と同じ数だけ偽の例を入れる。文字列を 1 つずつ見分けて答えを返す直し方はしない。
3. 途中までの調べで「真」「偽」と言わない。
4. **スイッチを押した前後・スライダーを動かしている間に、ほかの物の位置が変わらない**こと（docs/ui-layout.md）。Chrome で前後の位置を測って比べる。
5. 図は、開いてすぐ何の図か分かり、つかんで・スライダーで・▶ で動かせるものに。文字や線の重なりが無いか、絵を撮って自分で見る。幅 390 の画面でも見る。
6. 1 件終わるごとにコミットし、3 件ごとに一度 push する。始めから落ちているテストは直さず、名前だけ報告に書く。

# 定義（これが正しい答えの元）
- 番号: $\limsup_{n\to\infty}A_n=\bigcap_{n\ge1}\bigcup_{k\ge n}A_k$（限り無く多くの番号で入る点）、$\liminf_{n\to\infty}A_n=\bigcup_{n\ge1}\bigcap_{k\ge n}A_k$（ある番号から先ずっと入る点）。2 つが等しいときだけ $\lim A_n$
- 実数の文字: $\limsup_{t\to a}A_t=\bigcap_{r>0}\ \bigcup_{0<|t-a|<r}A_t$、$\liminf_{t\to a}A_t=\bigcup_{r>0}\ \bigcap_{0<|t-a|<r}A_t$。右は $a<t<a+r$、左は $a-r<t<a$。上下が等しいときだけ $\lim_{t\to a}A_t$。右と左が等しくても上下が違えば極限は無い
- 閉包を取る別の定義（クラトフスキーの極限）もあるが、ここでは上の定義。注に 1 行、どちらの定義かを書く

# 今の動き（画面で打って確かめた）

| 行 | 今 | 正しい答え |
|---|---|---|
| $A_n=[0,1+\frac{(-1)^n}2]$ の $\limsup A_n=[0,\frac32]$・$\liminf A_n=[0,\frac12]$・$\lim A_n$ | 真・真・極限なし | 合っている |
| $\bigcap_{n=1}^\infty\bigcup_{k=n}^\infty A_k$ だけの行 | 描ける（ただし「近似」と付く） | $[0,\frac32]$、近似でない |
| $\limsup_{n\to\infty}A_n=\bigcap_{n=1}^{\infty}\bigcup_{k=n}^{\infty}A_k$ | 「@bigcap は条件・集合の中で使ってください」 | 真 |
| $\liminf_{n\to\infty}A_n=\bigcup_{n=1}^{\infty}\bigcap_{k=n}^{\infty}A_k$、$\bigcap_{n\ge1}\bigcup_{k\ge n}A_k=\bigcup_{n\ge1}\bigcap_{k\ge n}A_k$ | 同じ誤り | 真、（極限のある列だけ）真 |
| $A_n=(0,1+\frac1n)$ の後の $\lim_{n\to\infty}A_n$ | 点の列と読んで「行列・ベクトルの極限が見つかりません」 | $(0,1]$ |
| 同じ後の $\lim_{n\to\infty}A_n=(0,1]$ | 「閉じ括弧 ')' が必要です」 | 真 |
| $\varlimsup_{n\to\infty}A_n=(0,1]$ | 真 | 合っている |
| $\overline{\lim_{n\to\infty}}A_n$・$\overline{\lim}_{n\to\infty}A_n$・$\underline{\lim}_{n\to\infty}A_n$ | 読めない | 上極限・下極限の別の書き方 |
| $A_t=[0,1+t)$（$A(t)=[0,1+t)$ も）の $\lim_{t\to0+}A_t=[0,1]$ | 「この式の中ではまだ使えません」 | 真 |
| 同じ集合の $\lim_{t\to0-}A_t=[0,1)$・$\limsup_{t\to0}A_t=[0,1]$・$\liminf_{t\to0}A_t=[0,1)$・$\lim_{t\to0}A_t$ | 読めない（`[0,1)` の括弧の誤りも） | 真・真・真・極限なし（右 $[0,1]$、左 $[0,1)$） |
| $\bigcap_{r>0}\bigcup_{0<t<r}A_t=[0,1]$、$\bigcup_{r>0}\bigcap_{0<t<r}A_t=[0,1]$、$\bigcap_{r>0}\bigcup_{-r<t<0}A_t=[0,1)$ | 読めない。その上「極座標で描いています」と出る（$r$ は束縛した文字） | どれも真 |
| $\{x\mid\forall n\in\mathbb N,\exists k\ge n,\ x\in A_k\}=(0,1]$（量化で書いた上極限）と、下極限 | 真（ただし 1 秒近くかかる） | 合っている。速く |
| 数の列 $\inf_{n\ge1}\sup_{k\ge n}(-1)^k(1+\frac1k)$・$\sup_{n\ge1}\inf_{k\ge n}\dots$ | 「式を作れませんでした」 | $1$・$-1$（$\limsup$・$\liminf$ と同じ） |

# 大事なこと
- $A_n=(0,1+\frac1n)$ のように、点とも開区間とも読める行は、**使う側**で決まることが多い（$\lim A_n=(0,1]$・$x\in A_n$・$\bigcup A_n$ があれば区間）。使う側から決まらない行は、今までどおり点と読み、「区間として使う」ことを 1 行で案内する。点の列としての極限 $\lim(\frac1n,1+\frac1n)=(0,1)$ を壊さない
- 添字の文字を消すとき、数学で言えるときだけ消す（単調・端が文字の 1 次や単調な式）。言えないときは「決められません」と、上極限・下極限のどちらまで分かったかを書く。有限の番号まで調べて「真」と言わない
- 例は、端の開閉（$[0,1+\frac1n)$・$[0,1-\frac1n]$・$(-\frac1n,\frac1n)$ → $\{0\}$・$(0,\frac1n)$ → $\emptyset$）、増える列・減る列・入れ替わる列、平面の集合（半径 $1+\frac1n$ の円板・$1-\frac1n$ の円板）、点の集合（$\{\frac kn\mid0\le k\le n\}$ は上極限と下極限が違う: 有理数は $n$ がその分母の倍数のとき入る。上極限 $\mathbb Q\cap[0,1]$、下極限 $\{0,1\}$）で
- キー: 上極限・下極限・右極限・左極限の集合のキーに、長押しで ⋃・⋂ の定義の形。サンプル 2 個（$n$ を ▶ で進めて、上極限・下極限が残る様子。右と左で端の開閉が変わる例）

push するのは claude/sl2 だけ。記録は 文書 34 の「2. 記録」の終わりに「#### 集合の極限の書き方」の節を足して書く。README の該当する節・サンプル・キーボードの入れ口も足す。core の全体のテスト・`npm run check`・`npm test` を最後に流し、結果を見るまで返事を終えず、最後に、作ったもの・テストの数・残したものと理由・流していないものを短く報告してください。
