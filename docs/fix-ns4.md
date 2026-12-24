あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の実装の担当です。

# 仕事
文書 34 の **NS4 複素数の集合の所属・包含・量化**。$\mathbb C$ の書き方の違うもの（$\{a+bi\}$・極形式の像・円板の和など）を $A$ と置いて、$\in$・$\subseteq$・$=$・$\forall z\in A$・$\exists z\in A$ が使えるようにする。
触るのは core/src/views/complex_sets（とその下の新しいファイル）・core/src/set_image/complex.rs・core/src/claim/sets.rs の ℂ の分かれ道だけ・core/src/judge の ∀z・∃z の入口。数直線の集合の等しさ（claim/sets.rs のほか）は NS3 の担当、belongs.rs と logic は NS2 の担当、列挙と集合の集まりは NS6・NS7 の担当が並んで直しているので、そこは変えない。実数の集合に $i$ が入る誤りと、$A=\mathbb C$ と置いた所属の誤りは、手元で別に直しているので触らない。

# 始め方
`git fetch origin && git checkout -b claude/ns4 origin/claude/ns4`（この指示のファイルだけを足した枝。最後に docs/fix-ns4.md を消してから終わる）
まず docs/cloud-notes.md を全部読み、「共通の決まり」に従ってください。次に docs/plan-number-sets.md（文書 34。数の集合の別の書き方）の 0〜1 章、docs/plan-set-notation.md の SN19（複素数の集合）の記録、触る所のコードと、その頭の説明を読む。

# 基準の版について
基準は、6 人分の仕事を合わせた直後の版です。`set_indexed` の `loops_are_errors`（自分を使う集合の族で、スタックがあふれる）など、合わせたときの食い違いを手元で直しているところなので、**始めから落ちているテストは直さず**、名前だけ報告に書く。自分の変更で新しく落ちたものだけを直す。

# 進め方
1. 下の例は、今の版で決められない・読めないと分かったものと、同じ形の自分の例です。まず自分で再現し、原因を確かめてから作る。文字列を 1 つずつ見分けて答えを返す直し方はしない。**集合・文の形を一般に計算する**形にする。
2. 1 件ごとに、テストを先に書く（正しい答えは手計算）。名前・数・向き・開閉・空の場合を変えた例を 15 以上足す。真の例と同じ数だけ、少し変えて偽になる例を入れる。
3. 途中までの調べで「真」「偽」と言わない。決められないときは「決められません」と、何が足りないかを利用者に分かる言葉で書く（「Σ・Π の添字 n の範囲を…」のような的外れの文を出さない）。
4. 単独の行・$A=\dots$ と名前を付けてから使う行・画面から届く文（`latex.ts` の `latexToSetText`）・保存した行の文の、どれでも同じ答えになること。
5. 1 件終わるごとにコミットし、3 件ごとに一度 push する。

# 一覧（上から順に）

**A. $\mathbb C$ のいろいろな書き方を $A$ と置いて使う**。どの $A$ でも、$2-5i\in A$・$i\in A$・$\pi\in A$・$\mathbb R\subseteq A$・$\mathbb C\subseteq A$・$A\subseteq\mathbb C$・$A=\mathbb C$ が真になる（今は、読めない・決められないが多い）:
- $\{a+bi\mid a,b\in\mathbb R\}$・$\{a-bi\mid a,b\in\mathbb R\}$・$\{x+iy\mid(x,y)\in\mathbb R^2\}$・$\{a+b(1+i)\mid a,b\in\mathbb R\}$
- $\{re^{i\theta}\mid r\ge0,\ 0\le\theta<2\pi\}$・$\{r(\cos\theta+i\sin\theta)\mid r\ge0,\ \theta\in\mathbb R\}$・$\{e^w\mid w\in\mathbb C\}\cup\{0\}$
- $\{z^2\mid z\in\mathbb C\}$・$\{z\in\mathbb C\mid z=\overline{\overline z}\}$・$\bigcup_{n\ge1}\{z\in\mathbb C\mid\lvert z\rvert\le n\}$・$\mathbb R+i\mathbb R$

**B. 少し足りないもの**（$A=\mathbb C$ が偽で、反例を 1 つ出す）
- $\{e^w\mid w\in\mathbb C\}$（0 が無い）・$\{re^{i\theta}\mid r>0,\ \theta\in\mathbb R\}$・$\{re^{i\theta}\mid r\ge0,\ 0\le\theta\le\pi\}$（$-i$ が無い）・$\{a+bi\mid a,b\in\mathbb Q\}$（$\sqrt2$ が無い）・$\{a+bi\mid a\in\mathbb R,\ b>0\}$・$\{z\in\mathbb C\mid\lvert z\rvert\ne1\}$

**C. 集合を動く量化**（今は読めない）
- $\forall z\in\mathbb C,\ \lvert z\rvert\ge0$・$\forall z\in A,\ \overline z\in A$・$\forall z,w\in A,\ zw\in A$・$\exists z\in A,\ z^2=-1$・$\exists z\in A,\ z^2+z+1=0$・$\forall z\in\mathbb C,\ z\overline z=\lvert z\rvert^2$・$\forall z\in\mathbb C\setminus\{0\},\ \frac1z\in\mathbb C$
- $A=\{z\in\mathbb C\mid\lvert z\rvert=1\}$ なら $\forall z,w\in A,\ zw\in A$ 真、$\forall z,w\in A,\ z+w\in A$ 偽（反例を出す）。$A=\{z\in\mathbb C\mid\operatorname{Re}z>0\}$ なら $\forall z,w\in A,\ z+w\in A$ 真、$zw\in A$ 偽
- $\exists x\in\mathbb R,\ x^2=-1$ は偽のまま

考え方のすすめ: $z=a+bi$ と置いて実部と虚部の実数の文に直し、今ある実数の判定に渡す。像の集合は、$f(z)=w$ が解けるか（1 次・$z^n$・$e^z$・極形式）を条件つきで解いて、残った条件を文にする。

**D. 図**: A・B の集合を単独の行に書いたとき、複素平面の図が正しい所に出ること（全平面は淡い塗り、抜けた点・抜けた半直線は ○ や線で分かる）

push するのは claude/ns4 だけ。記録は docs/plan-number-sets.md（文書 34）の「2. 記録」の終わりに「#### NS4 複素数の集合（日付）」の節を 1 つ足して書き、進み具合の表の自分の行だけを直す。 README の該当する節も、読めるようになった所を直す。core の全体のテスト・`npm run check`・`npm test` を最後に流し、結果を見るまで返事を終えず、最後に、直した前と後の表・テストの数・残したものと理由・流していないものを短く報告してください。
