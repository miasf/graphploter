あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の実装の担当です。

# 仕事
**集合の組・集合の集合・n 次元の点の集合を、教科書の書き方のまま読む**（core/src/discrete/・core/src/relation/・core/src/sets まわり・集合の内包の読み）。
同時に動いているほかの担当（触らない）: 添字と範囲つきの族 $T_{ijk}=\cdots$（core/src/expand.rs の sequence_*）、影と断面（core/src/shadow.rs・section_*.rs・sweep.rs、web の Shadow*）、ベクトルを渡す関数と $(1,\ldots,1)$（core/src/ellipsis.rs・expand.rs の関数の適用）、乱数と n 重積分（core/src/expand/many.rs・分布）。

# 始め方
`git fetch origin && git checkout -b claude/sg1 origin/claude/sg1`（この指示のファイルだけを足した枝。最後に docs/fix-sg1.md を消してから終わる）
まず docs/cloud-notes.md を全部読み、「共通の決まり」に従う。

# 直すもの（まず今の答えを自分で確かめてから。1 件ごとにコミット、2 件ごとに push）
| 行（; は別の行） | 今 | 正しくは |
|---|---|---|
| $V=\mathcal P(\{1,2,3\})$ ; $E=\{(A,B)\in V^2\mid A\subsetneq B,\ \#B=\#A+1\}$ | 「集合 A は定義されていません」 | 集合の組の有限集合（12 個）。向きのある辺の図にできる |
| $E=\{(A,B)\mid A\in V,\ B\in V,\ A\subsetneq B\}$ | 同じ | 19 個 |
| $E=\{\{A,B\}\mid A,B\in V,\ A\subsetneq B\}$（E を前に決めていないとき） | 確かめる | 集合の集合。向きの無い辺 |
| $V=S_4$ ; $E=\{\{\sigma,\sigma\circ(i\ i+1)\}\mid\sigma\in S_4,\ 1\le i<4\}$ | 「集合 S_n の定義がありません」 | 置換の対 36 個。$S_n$（n はスライダー）でも |
| $D=\{x\in\mathbb R^3\mid\sum_{i=1}^3\lvert x_i\rvert\le1\}$、$\mathbb R^n$（n はスライダー） | 「余分な文字があります」「ここに値が必要です」 | n = 2 は平面、n = 3 は空間の領域として描く。n ≥ 4 は次元の案内と、点が入るかの判定（$(1/4,\ldots)\in D$） |
| $D=\{x\in\mathbb R^2\mid\forall y\in[-1,1]^2,\ x\cdot y\le1\}$、$x^\top y\le1$ | 同じ | 全称の付いた条件の領域。内側が $y$ の 1 次式なら角だけで決まる（$\lvert x_1\rvert+\lvert x_2\rvert\le1$ と同じ図） |
| $m(b)=\max_{x\in D}\,(2,b)\cdot x$（D は上の多面体） | 「x が 1 つの区間から選んだ元のときだけ」 | 1 次式の最大。D が多面体なら頂点で決まる。どの点で最大になるか（1 点か辺の全部か）も書く |
| $S=\{(x,y)\in\{0,1\}^4\times[0,1]\mid\sum_{i=1}^4x_i+y=2\}$ | 「直積の成分の数が…」 | とびとびと連続の混ざった直積。$y=0$ で 6 個・$y=1$ で 4 個、間は空と言える |
| $E=\{x\in\{0,1\}^n\mid\sum_{i=1}^nx_i\equiv0\pmod2\}$（n = 4） | 「平面の点どうしの関係」 | 個数 8 と一覧。n を大きくしても、全部並べずに数えられるなら数える（$2^{n-1}$）。並べられないときは「調べ終わらない」と言う |

# 守ること
- 1 件ごとにテストを先に。名前・式・向きを変えた例と、当てはまらない例（真と偽、空と空でない）を同じ数だけ入れる。文字列を 1 つずつ見分けて答えを返さない。個数は手計算か、別の数え方と比べる。
- 誤った図・誤った真偽・誤った「空」を出さない。決められなければ、何が足りないかを書いて断る。個数や次元に上限は付けず、時間の守りだけにする。
- 今読めている集合・関係の行の答えは変えない（始めに一覧をテストで固定してから）。
- 始めから落ちているテストは直さず、名前だけ報告に書く。core の組み立ては 1 つずつ（先に `cargo build --profile fasttest --lib`）。
- push してよいのは claude/sg1 だけ。マージしない。
- README を直す。最後のコミットの本文に、できたこと・テストの結果・残りを書く。
