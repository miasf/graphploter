あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の実装の担当です。

# 仕事
文書 34 の **NS2 終わりの無い ⋃・⋂ で作った数の集合を、名前にして使う**。$N=\bigcup_{m\ge1}(\mathbb Z\cap[1,m])$ のような集合が、∈・⊆・=・∀・∃ の中で使えるようにする。
触るのは core/src/belongs.rs・core/src/logic.rs と logic/（量化と ⋃ の展開）・core/src/judge の ∃ の扱い。数の集合の形を比べる所（claim/sets.rs・claim/ の等しさ）は NS3 の担当、複素数の集合（views/complex_sets・set_image/complex.rs）は NS4 の担当、`latex.ts` の列挙 `\{1,2,3,\dots\}` と集合の集まり（views/set_of_sets）は NS6・NS7 の担当が並んで直しているので、そこは変えない。

# 始め方
`git fetch origin && git checkout -b claude/ns2 origin/claude/ns2`（この指示のファイルだけを足した枝。最後に docs/fix-ns2.md を消してから終わる）
まず docs/cloud-notes.md を全部読み、「共通の決まり」に従ってください。次に docs/plan-number-sets.md（文書 34。数の集合の別の書き方）の 0〜1 章、触る所のコードと、その頭の説明を読む。

# 基準の版について
基準は、6 人分の仕事を合わせた直後の版です。`set_indexed` の `loops_are_errors`（自分を使う集合の族で、スタックがあふれる）など、合わせたときの食い違いを手元で直しているところなので、**始めから落ちているテストは直さず**、名前だけ報告に書く。自分の変更で新しく落ちたものだけを直す。

# 進め方
1. 下の例は、今の版で決められない・読めないと分かったものと、同じ形の自分の例です。まず自分で再現し、原因を確かめてから作る。文字列を 1 つずつ見分けて答えを返す直し方はしない。**集合・文の形を一般に計算する**形にする。
2. 1 件ごとに、テストを先に書く（正しい答えは手計算）。名前・数・向き・開閉・空の場合を変えた例を 15 以上足す。真の例と同じ数だけ、少し変えて偽になる例を入れる。
3. 途中までの調べで「真」「偽」と言わない。決められないときは「決められません」と、何が足りないかを利用者に分かる言葉で書く（「Σ・Π の添字 n の範囲を…」のような的外れの文を出さない）。
4. 単独の行・$A=\dots$ と名前を付けてから使う行・画面から届く文（`latex.ts` の `latexToSetText`）・保存した行の文の、どれでも同じ答えになること。
5. 1 件終わるごとにコミットし、3 件ごとに一度 push する。

# 一覧（上から順に）

**A. ⋃・⋂ の中に、数の集合との共通部分・内包・和を書く**（今は読めない）
- $\bigcup_{m=1}^{\infty}(\mathbb Z\cap[1,m])$・$\bigcup_{m\ge1}(\mathbb N\cap[0,m])$・$\bigcup_{m\in\mathbb N}\{k\in\mathbb Z\mid\lvert k\rvert\le m\}$・$\bigcap_{m\ge1}(\mathbb Z\cap[-\frac1m,3+\frac1m])$（$=\{0,1,2,3\}$）
- $\bigcup_{q\ge1}\{\frac pq\mid p\in\mathbb Z\}$・$\bigcup_{q=1}^{\infty}\frac1q\mathbb Z$・$\bigcup_{n\ge0}\{\frac k{2^n}\mid k\in\mathbb Z\}$・2 重の $\bigcup_{q\ge1}\bigcup_{p\in\mathbb Z}\{\frac pq\}$

**B. それを $A$ と置いて使う行**（今は「Σ・Π の添字 n の範囲を…」という的外れの誤り）。$A=\bigcup_{m\ge1}(\mathbb Z\cap[1,m])$ なら
- $5\in A$ 真、$0\in A$ 偽、$\frac52\in A$ 偽
- $\forall x\in A,\ x+1\in A$ 真、$\forall x\in A,\ x-1\in A$ 偽（反例 $x=1$）、$\forall x\in A,\ 2x\in A$ 真
- $\exists x\in A,\ x^2=9$ 真（例 3）、$\exists x\in A,\ x^2=7$ 偽
- $A\subseteq\mathbb N$・$\mathbb N\subseteq A$ は真、$A\subseteq[0,100]$ は偽
- $B=\bigcup_{q\ge1}\{\frac pq\mid p\in\mathbb Z\}$ なら $\frac37\in B$ 真、$\sqrt5\in B$ 偽、$\forall x,y\in B,\ x+y\in B$ 真、$\exists x\in B,\ x^2=5$ 偽、$\forall x\in B,\ x\ne0\Rightarrow\frac1x\in B$ 真

考え方のすすめ: 終わりの無い ⋃ を、添字についての ∃（⋂ は ∀）として扱い、$x\in\bigcup_{m\ge1}(\mathbb Z\cap[1,m])\iff x\in\mathbb Z\land\exists m\ge1\,(1\le x\le m)$ のように、増えていく端の添字を消す（$x\ge1$ が残る）。添字が消えれば、後は今ある道が答える。添字が消えるのは、条件が $m$ について単調（増えても成り立ったまま）なとき・$m$ が整数の倍数や分母に 1 次で入るとき、など数学で言えるときだけ。

**C. 要素が限りなく出てくる分母の格子**: $A=\{\frac p{10^n}\mid p\in\mathbb Z,\ n\in\mathbb N\}$ なら $\frac18\in A$ 真、$\frac13\in A$ 偽、$\sqrt2\in A$ 偽（倍精度の丸めで真にしない）、$A\subseteq\mathbb Q$ 真、$\mathbb Q\subseteq A$ 偽（例 $\frac13$）

**D. $\mathbb Q$ を条件に使う集合の包含**: $A=\{x\in\mathbb Q\mid x^2<2\}$ と置いて $A\subseteq\mathbb Q$ 真・$A\subseteq[-2,2]$ 真・$[-1,1]\subseteq A$ 偽。今は「ℚ は描けません」で止まる。包含・等しさの答えは図が描けなくても出す

push するのは claude/ns2 だけ。記録は docs/plan-number-sets.md（文書 34）の「2. 記録」の終わりに「#### NS2 終わりの無い ⋃・⋂（日付）」の節を 1 つ足して書き、進み具合の表の自分の行だけを直す。 README の該当する節も、読めるようになった所を直す。core の全体のテスト・`npm run check`・`npm test` を最後に流し、結果を見るまで返事を終えず、最後に、直した前と後の表・テストの数・残したものと理由・流していないものを短く報告してください。
