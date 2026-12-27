あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の実装の担当です。

# 仕事
**数え上げ・上限・集合の族で、黙って違う答えを出す所を直す**（`core/src/bound.rs`・`core/src/views/measure.rs`・`core/src/relation/finite.rs`・`core/src/claim/sets.rs`）。もとの考え: 「有限と言えない」と「大きさ 0」を分け、数えられなければ 0 でなく理由を言う。
| 行（; は別の行） | 正しくは |
|---|---|
| $\lvert\{i\in\{1,\dots,6\}\mid i\ne4\}\rvert$・$\{i\in\mathbb N\mid i\le3\}=\{1,2,3\}$・$\lvert\bigcup_{i=1}^4\{i,i+2\}\rvert$・$\max\{e\in\{2,5\}\mid e\ne5\}$ | 5・真・6・2。**動く文字の名前が i・e でも**、虚数単位・ネイピア数と読まない（全部の束縛: 集合・Σ・∀・max・⋃・写像） |
| $c(n)=\lvert\{k\in\mathbb N\mid1\le k\le n,\ k^2\le n\}\rvert$ ; $c(20)$ | 4。引数の入った個数 |
| $\lvert\{z\in\mathbb C\mid z^5=1\}\rvert$ | 5 |
| $u=(1,2,3,1)$ ; $\lvert\{k\in\{1,2,3,4\}\mid u_k=1\}\rvert$ | 2。並び・ベクトルの成分の入った条件 |
| $G=\{1,-1,i,-i\}$ ; $\forall z,w\in G\ (zw\in G)$ | 真。$\{1,i\}$ なら偽と反例 |
| $K=\{(x,y)\mid\lvert x\rvert+2\lvert y\rvert\le2\}$ ; $h(a,b)=\sup_{(x,y)\in K}(ax+by)$ ; $h(1,3)$ | 3。式は $\max(2\lvert a\rvert,\lvert b\rvert)$ |
| $\bigcap_{n=1}^\infty[0,\frac2n)=\{0\}$・$f(x)=x^2$ ; $f([-1,3])=[0,9]$ ; $f^{-1}([1,4])$ | 真・真・$[-2,-1]\cup[1,2]$ |
| $\lvert A\cup B\rvert=\lvert A\rvert+\lvert B\rvert-\lvert A\cap B\rvert$（有限集合を決めて） | 真 |
| $\mathcal O=\{\varnothing,\{1\},\{1,3\}\}$ ; $\forall U,V\in\mathcal O\ (U\cup V\in\mathcal O)$ | 真。1 つ欠いた族で偽と反例 |
| $\operatorname{diam}(A)$・$\operatorname{osc}_{[0,2]}f$・$\operatorname{supp}f$・$\sqcup$・$\prod_{i=1}^3[0,1]$ | 値・集合。定義の式（$\sup_{p,q\in A}\lVert p-q\rVert$ など）でも同じ |
| $\{x\mid\int_{-2}^2e^{-t^2}\cos(xt)\,dt>1\}$ | 止まらずに区間か、途中までの知らせ |

同じころに動いている担当（ぶつからないように、読みは担当ごとの**新しいファイル**に置き、並びへの追加は 1 行にする）: 微分の読み（da1〜da4）／集合の組と条件（se2）／経路の積分と和（pa1）／大きい入力の速さ（sz1）／複素数の媒介変数（cp1）／複素数の関係式の影と隠れた解（cp2）／行列の値と文（mt1）／確率（pr1）／整数と剰余（nt1）／数え上げと上限（ct1）／接する・細かい・あふれる図形の描画（st1）／複素解析の残りの書き方（cz1）。複素数の等式を動かした跡の面（$\operatorname{Re}F=\operatorname{Im}F=0$ を 4 次元から取り出す計算）は本体で作っているので触らない。

# 始め方
`git fetch origin && git checkout -b claude/ct1 origin/claude/ct1`（この指示のファイルだけを足した枝。最後に docs/fix-ct1.md を消してから終わる）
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
- 1 まとまりごとにコミットし、push する。push してよいのは claude/ct1 だけ。マージ・PR・issue・コメントはしない。
- README の対応する所を直す。最後のコミットの本文に、できたこと（直った行の数と残りの数）・テストの結果・残りと理由・画面で確かめる式を書く。
