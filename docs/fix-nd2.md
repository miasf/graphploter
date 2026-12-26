あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の実装の担当です。

# 仕事
**4 次元の不等式・媒介変数 3 つの図形の図と、残っている計算の不具合**を、原因の所で直す（主に core/）。
同時に動いているほかの担当（触らない）: 複素数の行の枝の追跡と逆像（web の complexRow・ComplexCard、core/src/contour/continued.rs）、多変数関数の行の画面（web の multiRow・MultiStrip・ShadowCard）。

# 始め方
`git fetch origin && git checkout -b claude/nd2 origin/claude/nd2`（この指示のファイルだけを足した枝。最後に docs/fix-nd2.md を消してから終わる）
まず docs/cloud-notes.md を全部読み、「共通の決まり」に従う。

# 直すもの（今の答えは前に試した結果。まず自分で再現してから。この順に、1 件ごとにコミット、2 件ごとに push）
| 行 | 今 | 正しくは |
|---|---|---|
| 次元 3 のまま $\max(\lvert x\rvert,\lvert y\rvert,\lvert z\rvert,\lvert w\rvert)=1$・$\lvert x\rvert+\lvert y\rvert+\lvert z\rvert+\lvert w\rvert\le2$ | 複素数の恒等式と読んで「偽」 | $x,y$ と一緒に $w$ のある等式・不等式は 4 次元の図形なので、偽と言わず「次元を 4 にする」の案内（ほかの 4 次元の行と同じもの）。$\lvert zw\rvert=\lvert z\rvert\lvert w\rvert$ のような、文字が $z,w$ だけの恒等式は今のまま |
| 4 次元の不等式 $x^2+y^2+z^2+w^2\le1$・$\lvert x\rvert+\dots\le2$ の「範囲で重ねる」影 | 使えない・中の抜けた図 | 影は $\{p\mid\exists h\ (p,h)\in X\}$ の立体。等式と同じ操作で出る |
| 媒介変数 3 つ以上の図形（$(\cos a\cos b,\cos a\sin b,\sin a\cos c,\sin a\sin c)$ など）の断面 | 枠だけ | 断面は面なので、面で描く |
| $w_2$（番号つきの文字）を関数の仮引数に: $f(w_1,w_2)=w_1w_2$ | 使えない | 使える。座標の名前としての読みは変えない |
| 5 成分の曲線の内積 $p(t)\cdot(1,0,0,0,1)$・$\lVert p(t)\rVert$ | 読めない | 値・グラフ |
| $\sum_{n=2}^\infty\sum_{k=2}^\infty\frac1{n^k}$ | 「実数の値になりません」 | $1$。$\sum_{k\ge2}\sum_{n\ge2}$ も同じ。発散する $\sum_{n\ge1}\sum_{k\ge1}\frac1{n^k}$ は発散 |
| $\sum_{k\in\mathbb Z}\frac1{(z-k)^2}=\frac{\pi^2}{\sin^2\pi z}$ | 60 秒以上 | 1 行 1 秒以内を目安に、真。右を $\frac{\pi}{\sin^2\pi z}$ に変えたら偽。$\sum_{k\in\mathbb Z}\frac1{z-k}$（対称な和）$=\pi\cot\pi z$ も試す |
| $f(x)=\frac d{dx}\sum_{m=1}^\infty\frac{(-1)^m}{(m+x)^2}$ の $f(1)$ | 「変数 '#0' は…」の誤り | 値（$-2\sum\frac{(-1)^m}{(m+1)^3}$） |
| $G=\mathbb Z[i]$ と決めて $\{z\in G\mid\lvert z\rvert\le2\}$ | 読めない | 13 個の点。$\mathbb Z+\omega\mathbb Z$（$\omega=e^{2\pi i/3}$）も |
| $\oint_{\partial C}\bar z\,dz$（$C$ は複素平面の領域の名前） | 読めない | 領域を左に見る向きの縁の積分（$2i\times$ 面積） |
| 図が空のときの「0 個の三角形」 | 数だけ | 図の範囲に無い・集合が空・まだ描けない、のどれかを文で |

# 守ること
- 1 件ごとにテストを先に。式・名前・数・向きを変えた例を入れ、真の例と同じ数だけ偽の例を入れる。発散と収束も対で。文字列を 1 つずつ見分けて答えを返さない。
- 誤った確定値・誤った真偽を出さない。決められなければ、何が足りないかを書いて断る。
- 答えは別の道（手計算・定義どおりの行・数値）で確かめる。教科書の定義のまま書いた行でも同じ答えになる対のテストを置く。
- 前に正しい答え・絵が出ていた行を変えない。画面を足すときは、押す前後で位置が動かないこと。
- 始めから落ちているテストは直さず、名前だけ報告に書く。core の組み立ては 1 つずつ（先に `cargo build --profile fasttest --lib`）。
- push してよいのは claude/nd2 だけ。マージしない。
- README を直す。最後のコミットの本文に、できたこと・テストの結果・残りを書く。
