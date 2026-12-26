あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の実装の担当です。

# 仕事
**別の行に書いた範囲と、変数の属する所の宣言の残り**、値の無い偏角を直す（web/src/lib/declarations.ts・web/src/App.svelte の範囲の行・core/src/declare.rs）。
同時に動いているほかの担当（触らない）: 重積分（core の領域の積分・latex.ts の積分の読み）、影と断面の札（web の Shadow*・fiber.ts）、多面体（core/src/polytope.rs・near.rs）。

# 始め方
`git fetch origin && git checkout -b claude/dc7 origin/claude/dc7`（この指示のファイルだけを足した枝。最後に docs/fix-dc7.md を消してから終わる）
まず docs/cloud-notes.md を全部読み、「共通の決まり」に従う。宣言の今の作りは docs/plan-complex-nd.md の CN6 と core/tests/declarations.rs・web/scripts/check-declarations.cjs にある。

# 直すもの（今の答えは前に試した結果。まず自分で再現してから。この順に、1 件ごとにコミット、2 件ごとに push）
| 行（; は別の行） | 今 | 正しくは |
|---|---|---|
| $P(u,v)=(u,v,uv)$ ; $0\le u\le2$ ; $-1\le v\le1$ | 範囲の行が効かず「u のスライダーがまだありません」 | P の u・v の範囲になる（$C(t)$ の経路の範囲の行と同じ考え）。媒介変数 3 つ・4 成分（$(u,v,t,u-v+t)$）も。スライダーの u があれば今までどおり条件の行。P を消す・範囲を書き換える・開き直すで正しく戻る |
| $(s,\theta)\in[0,2]\times[0,\pi]$ ; $Q(s,\theta)=(s\cos\theta,s\sin\theta)$ | 「変数 's' は使えません」と全部の範囲の面 | 区間の直積で書いた範囲。半円板。$u\in[0,1]$・$(u,v)\in[0,1]^2$ の書き方も |
| 範囲の端が別の変数 $0\le v\le u$ | 効かない | 三角形の範囲。できなければ理由を文で |
| 同じ名前を使う定義が 2 つ（P(u,v) と R(u,v)） | — | 近い方・両方のどちらに掛けたかを説明に書く。メモの行で分けたまとまりの決まりは宣言と同じ |
| $(n,x)\in\mathbb Z\times\mathbb R$ ; $x^2+n^2\le5$ | 宣言の行が誤り、下は n を実数として描く | n は整数だけ（線分 5 本 = $\{(x,n)\in\mathbb R\times\mathbb Z\mid\dots\}$ と同じ図）。少なくとも、宣言に反する図を黙って描かない。$\mathbb N$・$\mathbb Z^2$・$\mathbb Q$（描けないなら理由）も |
| $\arg0$・$\operatorname{Arg}0$ | $0$ | 「0 の偏角は決まりません」。$\arg z$ の図は原点だけ値なし（面に穴の輪を作らない）。$\arg(-1)=\pi$・$\arg(1+i)=\frac\pi4$ は今のまま |
| $\operatorname{atan2}(y,x)$・$\operatorname{arctan2}$ | 使えない | $(x,y)$ の偏角（値域 $(-\pi,\pi]$）。$\operatorname{atan2}(0,-1)=\pi$、$\operatorname{atan2}(0,0)$ は値なし。引数の順は $(y,x)$ と説明に書く |

# 守ること
- 1 件ごとにテストを先に。式・名前・数・向きを変えた例を入れ、「範囲の行でない」例（$x$ の範囲 $0\le x\le1$ は領域、スライダーの条件、$\mathbb N$ の条件）も同じ数だけ入れる。文字列を 1 つずつ見分けて答えを返さない。
- 誤った確定値・誤った真偽を出さない。決められなければ、何が足りないかを書いて断る。
- 前に正しい答え・絵が出ていた行を変えない（範囲の行の無い $P(u,v)$ の既定の範囲も）。画面を足すときは、押す前後で位置が動かないこと。幅 390 でもはみ出さない。
- 画面は scripts/check-declarations.cjs にならって、実際に操作して確かめる。
- 始めから落ちているテストは直さず、名前だけ報告に書く。core の組み立ては 1 つずつ（先に `cargo build --profile fasttest --lib`）。
- push してよいのは claude/dc7 だけ。マージしない。
- README を直す。最後のコミットの本文に、できたこと・テストの結果・残りを書く。
