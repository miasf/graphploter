あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の実装の担当です。

# 仕事
**複素解析の、まだ読めない書き方と決められない文を直す**（`core/src/exact/`・`core/src/claim/principal.rs`・`core/src/branch/`・`core/src/textbook/`）。
| 行（; は別の行） | 正しくは |
|---|---|
| $f(z)=\frac{e^z}{z^3}$ ; $c_{-1}$ ; $c_{-1}=\frac1{2\pi i}\oint_{\lvert z\rvert=1}f(z)\,dz$ | $\frac12$。係数の記号は、$f(z)=\sum_nc_n(z-a)^n$ の行で決まる。決めていなければ、決め方を案内する |
| $\sum_{n=0}^\infty\frac{(z-1)^n}{3^n}$ の収束半径・収束する円板の図 | 3。定義 $1/\limsup\lvert a_n\rvert^{1/n}$ でも同じ |
| $\frac1{2\pi i}\oint_{\lvert z\rvert=2}\frac{f'(z)}{f(z)}dz$（$f=z^3-1$） | 3（零点の数 − 極の数） |
| $u=x^2-y^2+x$ ; $u+iv$ が正則 ; $v$ | $2xy+y+C$。調和でない $u$ では「無い」 |
| $A=\{z\in\widehat{\mathbb C}\mid\lvert z\rvert>1\}\cup\{\infty\}$ ; $\infty\in A$ | 真。リーマン球面の上の集合（球の図にも） |
| $\Lambda=\mathbb Z+i\mathbb Z$ ; $\wp_\Lambda(z)$ ; $\wp(z)=\frac1{z^2}+\sum_{\omega\in\Lambda\setminus\{0\}}(\dots)$ | 図と値。周期 $\wp(z+1)=\wp(z)$ |
| $\frac{\partial^2}{\partial z_1\partial\bar z_2}(z_1\bar z_2)$・$\partial_{\bar z}\lvert z\rvert^2$ | 1・$z$（番号の付いた座標） |
| $y'=iy$ ; $y(0)=1$ ; $y(\pi)$ | $-1$。複素数の係数の微分方程式の解を次の行で使う |
| $\gamma(t)=e^{it},\ 0\le t\le2\pi$ に沿った $\sqrt z$・$\log z$ の続き | 終わりの値 $-1$・$2\pi i$。主値と分ける |
| $0<\varepsilon<1$ ; $\oint_{\lvert z\rvert=\varepsilon}\frac{dz}{z(z-1)}$ | $-2\pi i$。条件の行を使う |
| $\lim_{z\to0}\frac{az}{z}=1$（$a$ は決めていない） | 図でなく「$a=1$ のときだけ真」 |
| $\det_{\mathbb R}Df$（$f$ は正則） | $\lvert f'(z)\rvert^2$ |

同じころに動いている担当（ぶつからないように、読みは担当ごとの**新しいファイル**に置き、並びへの追加は 1 行にする）: 微分の読み（da1〜da4）／集合の組と条件（se2）／経路の積分と和（pa1）／大きい入力の速さ（sz1）／複素数の媒介変数（cp1）／複素数の関係式の影と隠れた解（cp2）／行列の値と文（mt1）／確率（pr1）／整数と剰余（nt1）／数え上げと上限（ct1）／接する・細かい・あふれる図形の描画（st1）／複素解析の残りの書き方（cz1）。複素数の等式を動かした跡の面（$\operatorname{Re}F=\operatorname{Im}F=0$ を 4 次元から取り出す計算）は本体で作っているので触らない。

# 始め方
`git fetch origin && git checkout -b claude/cz1 origin/claude/cz1`（この指示のファイルだけを足した枝。最後に docs/fix-cz1.md を消してから終わる）
まず docs/cloud-notes.md を全部読み、「共通の決まり」に従う。直す前に、どの行が今どう答えるかを自分で流して確かめる（もう直っている行もあるはず）。


# 守ること
- 行を 1 つずつ見分けて答えを返さない。**読み方の土台を足して、同じ形の行がまとめて通る**ようにする。1 つの直しで多く通るものから。名前・式・変数・次元を変えた自分の例を、正しい主張と間違った主張の対で 15 以上足す。
- 優先の順: 間違った値・真偽 → 読めない行 → 見せ方。答えは手計算で確かめる。記録の期待値が間違っていたら、期待値のほうを直して理由を書く。
- 決められないものを「真」「偽」「0」「空」と言わない。何が足りないかを書いて断る。近似は近似と書く。
- 記号の形だけでなく、本来の定義の式（極限・積分・成分の式）をそのまま書いた行も同じ答えになること。
- 今正しく答えている行の答えを変えない（`…_right` のテストと、`core/examples/row_digest.rs` で前後を比べる）。
- 直った行は `#[ignore]` のテストから、ふだん流れるテストへ移す。直せなかった行は、理由を 1 行ずつ残す。
- 数に上限を付けない（時間の守りだけ）。時計に頼るテストを書かない。
- core の組み立ては 1 つずつ（先に `cargo build --profile fasttest --lib`）。始めから落ちているテストは直さず、名前だけ報告に書く。最後に core の全体のテストを 1 回流す。
- 1 まとまりごとにコミットし、push する。push してよいのは claude/cz1 だけ。マージ・PR・issue・コメントはしない。
- README の対応する所を直す。最後のコミットの本文に、できたこと（直った行の数と残りの数）・テストの結果・残りと理由・画面で確かめる式を書く。
