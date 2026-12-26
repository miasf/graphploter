あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の実装の担当です。

# 仕事
**残っている計算の不具合**を、原因の所で直す。
同時に動いているほかの担当（触らない）: 本体が、等式で書いた曲線の線積分（core/src/implicit.rs・expand/traced.rs）・∞ までの和の打ち切り（expand.rs の truncated_sum・endless_sum_or_prod・finite_sum_or_prod・closed_integral_value・set_sum・extremum と expand/wide_sums.rs の endless_within の辺り）・経路の積分の中の Log の主値・小数の等式の真偽。dc6 が $(z,w)\in\mathbb C^2$ の宣言。別の担当が多変数関数の行の画面。

# 始め方
`git fetch origin && git checkout -b claude/rs6 origin/claude/rs6`（この指示のファイルだけを足した枝。最後に docs/fix-rs6.md を消してから終わる）
まず docs/cloud-notes.md を全部読み、「共通の決まり」に従う。

# 直すもの（今の答えは前に試した結果。まず自分で再現してから。この順に、1 件ごとにコミット、2 件ごとに push）
| 行 | 今 | 正しくは |
|---|---|---|
| $\oint_{\lvert z\rvert=2}\frac{\lvert dz\rvert}{\lvert z-1\rvert^2}$ | 読めない・値が出ない | $\frac{4\pi}3$（$\lvert z\rvert=r$、点 $a$ で $\frac{2\pi r}{\lvert r^2-\lvert a\rvert^2\rvert}$）。点が輪の上なら発散 |
| $\lim_{t\to\infty}(t+i)$ | +∞（実の向きの ∞ と言う） | 複素数の値が限りなく大きくなる（$\infty$）。$\lim(t+i)/t=1$ は今のまま |
| $f(z)=\frac1z$ で $f(0)$、$f(\infty)$ | NaN | 何が起きたか（0 で割る・$\infty$ は数でない・$\widehat{\mathbb C}$ なら $\infty$ と $0$）を文で |
| 縦の直線 $\int_{2-i\infty}^{2+i\infty}$ の説明 | 「区間 [a, b]」 | 縦の直線と言う |
| $\coprod_{i=1}^3A_i$（非交和） | 読めない | $\{(i,a)\mid a\in A_i\}$。元の数・所属・等しいか。2 つの $A\sqcup B$ とのつながりも見る |
| $\sum_{x\in\mathbb F_4}x$・$\prod_{x\in\mathbb F_4^\times}x$ | 読めない | $0$・$1$（標数 2 では $-1=1$）。$\mathbb F_8$・$\mathbb F_9$ でも（$\mathbb F_9^\times$ の積は $-1$） |
| $\frac d{dx}(y^2)$ で $y$ が決まっていない | 0 か誤り | $y$ が $x$ の関数と書いてあれば $2yy'$、偏微分なら 0、書いていなければ何と読んだかを言う |
| $\varepsilon^2=0$ の数 $f(a+b\varepsilon)$、$j^2=1$ の数、四元数 $ij=k$ | 無い | まず $\mathbb R[\varepsilon]/(\varepsilon^2)$・$\mathbb R[j]/(j^2-1)$ と書けば計算でき、$(1+\varepsilon)^3=1+3\varepsilon$ が真、$=1+2\varepsilon$ が偽になること。四元数は $\mathbb H$ の中の積・共役・ノルム・逆元。文字は書いた宣言の中だけで効き、ほかの行の $j$・$k$・$\varepsilon$ を変えない |
| $\iint_{x^2+y^2+z^2=1}\frac1z\,dS$ のような、曲面の上で発散する面積分 | 値が NaN | 発散と言う。$\frac1{\sqrt{\lvert z\rvert}}$ のような収束するものは値（$8\pi$）。等式で書いた曲面の求積は core/src/implicit.rs にあるので、そのファイルは変えずに、新しいファイルで判定を足す |

# 守ること
- 1 件ごとにテストを先に。式・名前・数・向きを変えた例を入れ、真の例と同じ数だけ偽の例を入れる。発散と収束も対で。文字列を 1 つずつ見分けて答えを返さない。
- 誤った確定値・誤った真偽を出さない。決められなければ、何が足りないかを書いて断る。
- 答えは別の道（手計算・定義どおりの行・数値）で確かめる。教科書の定義のまま書いた行でも同じ答えになる対のテストを置く。
- 前に正しい答え・絵が出ていた行を変えない。同じ字を前から使っている読みは、相手の種類・自分で決めた行があるかで見分ける。
- 新しい記号はキーボードにも（長押しの候補は 1 キー 8 個まで）。値は 1 行 1 秒以内を目安に。
- 始めから落ちているテストは直さず、名前だけ報告に書く。core の組み立ては 1 つずつ（先に `cargo build --profile fasttest --lib`）。
- push してよいのは claude/rs6 だけ。マージしない。
- 最後のコミットの本文に、できたこと・テストの結果・残りを書く。
