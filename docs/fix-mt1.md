あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の実装の担当です。

# 仕事
**行列の値と文で、違う答えと読めない書き方を直す**（`core/src/exact/matrix.rs`・`core/src/exact/convert.rs`・`core/src/claim/`・`core/src/linalg.rs`）。$A=\begin{pmatrix}3&1\\1&3\end{pmatrix}$、$B=\begin{pmatrix}0&2\\1&0\end{pmatrix}$ とする。
| 行 | 正しくは |
|---|---|
| $A\succ0$・$A\succeq4I$・$-A\prec0$ | 真・偽・真（固有値 2, 4）。値の無い比較を偽と言わない |
| $AB=BA$・$A^2-6A+8I=0$・$B^2=2I$ | 偽（反例の成分）・真・真 |
| $\lVert(2,i)\rVert$・$v=(1,2i)$ の $\lVert v\rVert$ | $\sqrt5$・$\sqrt5$（成分の絶対値の 2 乗の和） |
| $e^{A}$・$\exp(tB)$・$e^{tA}\begin{pmatrix}1\\0\end{pmatrix}$ | 行列・$t$ の入った行列・曲線。定義の級数 $\sum_{k=0}^\infty\frac{A^k}{k!}$ でも同じ |
| $\frac d{dt}\begin{pmatrix}x\\y\end{pmatrix}=B\begin{pmatrix}x\\y\end{pmatrix}$・$\vec x'=B\vec x$・$\frac d{dt}(x,y)=(2y,x)$ | どれも $x'=2y,\ y'=x$ と同じ解曲線 |
| $A^{-\top}$・$A^\dagger$・$A\otimes B$・$A\oplus B$・$A\odot B$・$[A,B]$・$\operatorname{diag}(1,2)$・$\operatorname{adj}A$ | 値（4×4 も、行の下に行列を出す） |
| $\lVert A\rVert_F$・$\lVert A\rVert_2$・$\lVert A\rVert_{op}$・$\sigma_1(A)$・$\operatorname{nullity}B$ | $2\sqrt5$・4・4・4・0。定義の式（$\max_{\lVert x\rVert=1}\lVert Ax\rVert$ など）でも同じ |
| $\chi_A(\lambda)$・$m_A(\lambda)$・$E_4=\ker(A-4I)$・$W^\perp$ | 多項式・部分空間 |
| $(A^\top A)^{-1}A^\top b$・$\sqrt{\operatorname{tr}(A^\top A)}$ の右下の厳密値 | 出る |

同じころに動いている担当（ぶつからないように、読みは担当ごとの**新しいファイル**に置き、並びへの追加は 1 行にする）: 微分の読み（da1〜da4）／集合の組と条件（se2）／経路の積分と和（pa1）／大きい入力の速さ（sz1）／複素数の媒介変数（cp1）／複素数の関係式の影と隠れた解（cp2）／行列の値と文（mt1）／確率（pr1）／整数と剰余（nt1）／数え上げと上限（ct1）／接する・細かい・あふれる図形の描画（st1）／複素解析の残りの書き方（cz1）。複素数の等式を動かした跡の面（$\operatorname{Re}F=\operatorname{Im}F=0$ を 4 次元から取り出す計算）は本体で作っているので触らない。

# 始め方
`git fetch origin && git checkout -b claude/mt1 origin/claude/mt1`（この指示のファイルだけを足した枝。最後に docs/fix-mt1.md を消してから終わる）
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
- 1 まとまりごとにコミットし、push する。push してよいのは claude/mt1 だけ。マージ・PR・issue・コメントはしない。
- README の対応する所を直す。最後のコミットの本文に、できたこと（直った行の数と残りの数）・テストの結果・残りと理由・画面で確かめる式を書く。
