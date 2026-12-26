あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の実装の担当です。

# 仕事
**媒介変数で書いた複素数の組を、行に分けて書いても曲線・曲面として描く**（core/src/declare.rs・web/src/lib/declarations.ts・spanRows.ts・App.svelte の宣言の行）。
同時に動いているほかの担当（触らない）: 影と断面の札と境の断面（web の Shadow*・fiber.ts・core/src/equation.rs・section_point.rs）、標本からの断定の点検（core/src/solve.rs・core/src/relation/）。

# 始め方
`git fetch origin && git checkout -b claude/cv1 origin/claude/cv1`（この指示のファイルだけを足した枝。最後に docs/fix-cv1.md を消してから終わる）
まず docs/cloud-notes.md を全部読み、「共通の決まり」に従う。宣言の今の作りは docs/plan-complex-nd.md の CN6、別の行の範囲は web/src/lib/spanRows.ts と core/tests/declarations.rs・web/scripts/check-declarations.cjs にある。

# 直すもの（まず今の答えを自分で確かめてから。1 件ごとにコミット、2 件ごとに push）
| 行（; は別の行） | 正しくは |
|---|---|
| $(z,w)\in\mathbb C^2$ ; $z=2e^{it}$ ; $w=z^2$ | 4 つの実の座標 $(\operatorname{Re}z,\operatorname{Im}z,\operatorname{Re}w,\operatorname{Im}w)$ の中の、t を動かした曲線 1 本。1 行の組 $(2\cos t,2\sin t,4\cos2t,4\sin2t)$ と同じ図 |
| $z=t+\frac i3$ ; $w=\frac1z$（宣言の行なし） | 上と同じ考えで曲線。中央 $t=0$ で $w=-3i$。値の跳びと間違えて途中で切らない |
| $-2\le t\le2$ の行を足す | 曲線の範囲になる（今ある範囲の行の決まり） |
| $z=re^{i\theta}$ ; $w=z^3$ ; $0\le r\le1$ ; $0\le\theta\le2\pi$ | 媒介変数 2 つなら曲面 |
| $z=t$ ; $w=\frac1z$ | $t=0$ で途切れる 2 本。つながない |
| 実の座標で $x=\cos t$ ; $y=\sin t$（; $z=\frac t4$） | 同じまとまりの、同じ媒介変数の行なら 1 本の曲線として読む案内かボタン。勝手に今の図を変えない（$y=\sin t$ はスライダー t の行として使われている） |
| t がスライダー | 今までどおり（t の値での点・図） |

- どの行を合わせて 1 つの図にしたかを、行の説明に書く。片方の行を消す・書き換える・非表示にする・開き直すで正しく戻る。
- 合わせられないとき（媒介変数の名前が違う・$w$ が決まらない・$z$ が 2 回決まる）は、足りないものを文で言う。
- $w=z^2$ だけの行・$z$ を複素数の変数とする今の行（色・高さ・写像・断面）の答えは変えない。

# 守ること
- 1 件ごとにテストを先に。名前・式・向きを変えた例と、「合わせない」例を同じ数だけ入れる。文字列を 1 つずつ見分けて答えを返さない。図は、点の座標を手計算の値と比べる。
- 誤った図・誤った真偽を出さない。決められなければ、何が足りないかを書いて断る。
- 普段見えるボタンを増やさない（押す所が要るなら、行の説明の中の案内に）。押す前後で位置が動かないこと。幅 390 でもはみ出さない。
- 画面は scripts/check-declarations.cjs にならって、実際に操作して確かめる。
- 始めから落ちているテストは直さず、名前だけ報告に書く。core の組み立ては 1 つずつ（先に `cargo build --profile fasttest --lib`）。
- push してよいのは claude/cv1 だけ。マージしない。
- README を直す。最後のコミットの本文に、できたこと・テストの結果・残りを書く。
