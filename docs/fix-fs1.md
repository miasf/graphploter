あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の実装の担当です。

# 仕事
**集合の個数・等しさ・所属の、黙って違う答えの直し**。触るのは core/src/views/measure.rs・core/src/relation/finite.rs・core/src/views/set_of_sets.rs・core/src/bound.rs・core/src/belongs.rs・core/src/claim/sets.rs・core/src/generic/kinds.rs と、`latex.ts` の集合の読み。ほかの担当が文の判定（core/src/judge・claim/limits.rs・claim/points.rs・claim.rs）と厳密値の道（core/src/exact・limit.rs）を直しているので、そこは変えない。

# 始め方
`git fetch origin && git checkout -b claude/fs1 origin/claude/fs1`（この指示のファイルだけを足した枝。最後に docs/fix-fs1.md を消してから終わる）
まず docs/cloud-notes.md を全部読み、「共通の決まり」に従ってください。次に README の集合の節、docs/plan-set-notation.md の決めごと（D の表）、下の一覧に出てくるコードと、その頭の説明を読む。

# 進め方
1. 一覧は、前の調べで出た答えです。「疑わしい所」は当たりを付けただけなので、まず自分で再現し、原因を確かめてから直す。
2. 1 件ごとに、テストを先に書く（正しい答えは手計算）。同じ原因の、名前・数・向きを変えた例を 3 つ以上足す。1 つの式だけの分かれ道にしない。画面から届く文（`latex.ts` の `latexToSetText`）と、保存した行の文の両方で見る。
3. 正しく決められるなら正しい答えに。決められないなら「決められません」。誤った「真」「偽」・誤った個数だけは残さない。
4. 1 件終わるごとにコミットし、3 件ごとに一度 push する。

# 一覧（上から順に）

**S1. 個数が数えられないとき「長さ 0」に落ちる（共通の守り。最初に）** $\lvert S\rvert$ は、有限なら個数、そうでなければ長さ・面積。可算と分かっているのに並べられない集合が、黙って 0 になる。`views/measure.rs` の `size` の終わりの `measured(…)` の前で、並べられなければ「個数を決められません」にする。そのうえで、下の形を並べられるようにする:
- $D=\{1,\dots,6\}$, $E=\{3,6\}$, $\lvert D\setminus E\rvert$ → 4、$\lvert D\triangle E\rvert$ → 4（差が先に数直線の形へ直され、並べられない）
- $\{(a,b)\in D^2\mid a+b=5\}$ の個数 → 4（$D\times D$ と書けば正しい）
- $\{a+b\mid a\in\{1,2,3\},\ b\in\{5,6\}\}$ の個数 → 4（$\{6,7,8,9\}$）
- $X(w)=w^2$, $\{w\in D\mid X(w)>20\}$ の個数 → 2（$w^2>20$ と直に書けば正しい）
- $u=(1,0,1,1)$, $v=(1,1,0,1)$, $\{k\in\{1,2,3,4\}\mid u_k\ne v_k\}$ の個数 → 2
- $\{z\in\mathbb C\mid z^5=1\}$ の個数 → 5
- $\lvert\mathbb Z\cap[2,9]\rvert$ → 8（$\#(\mathbb Z\cap[2,9])$ は正しい）
- 引数の入った個数の定義: $a(n)=\lvert\{k\in\mathbb N\mid1\le k\le n,\ \gcd(k,n)=1\}\rvert$ の $a(10)$ → 4、$r(n)=\lvert\{(a,b)\in\mathbb Z^2\mid a^2+b^2=n\}\rvert$ の $r(5)$ → 8（$n$ がスライダーなら正しい。$n$ が決まらない段階で長さに落ちる）

**S2. 要素の名前が i・e だと、虚数単位・ネイピア数のまま** $\{i\in\{1,2,3,4\}\mid i\ne3\}$ の個数が 0（正 3）、$\{(i,j)\in\{1,2,3\}^2\mid i<j\}$・$\{i^2\mid i\in\{1,2\}\}$・$\{i\in\mathbb N\mid i\le3\}=\{1,2,3\}$・$\lambda(\{e\in[0,5]\mid e\ge2\})$ → 3・$\max\{i\in\{1,2,3\}\mid i\ne3\}$ → 2・$A_i=\{i,i+2\}$ の $\bigcup_{i=1}^{3}A_i$ の個数 → 5。`bound.rs` の `imaginary_element` は i だけで、使うのは 3 か所。束縛された名前は、どの道でも、字によらず要素になるように 1 か所で直す。$\{z\in\mathbb C\mid z=2i\}$ の i・$e^x$ の e は変えない

**S3. 集合の ≠** $\{1\}\ne\{2\}$ が偽（小数部分と読む。`latex.ts` の `SET_CLAIM` に `=`・`\ne`・`\neq` が無い）。$A\times B\ne B\times A$・$A\cup B\ne C$ が「不等式の領域」になる。集合どうしの ≠ は、= の主張の反対（決められないときは決められない）に。$S\ne\emptyset$ は今のまま

**S4. 数え上げが違う読みになる**
- $M(E)=\frac{\lvert E\rvert}4$, $M(\{2,3,4\})$ → 0.75（今は $\frac{\sqrt{29}}4$。`generic/kinds.rs` の `set_text` が括弧なしの定義を作り、ベクトルと読まれる。名前で渡せば正しい）
- $I(E,F)\iff M(E\cap F)=M(E)M(F)$, $I(\{1,2\},\{2,3\})$: カンマの後の `\{2,3\}` が点 $(2,3)$ になる（`latex.ts` の `BRACE_ARGUMENT`）

**S5. 複素数の有限集合** $G=\{1,-1,i,-i\}$, $\forall z,w\in G\,(zw\in G)$ が偽（正 真。元が平面の点になり、積が複素数の積でない）。$\{1,i\}$ なら偽

**S6. 大きい番号の丸めで「真」**（決められなければ「決められません」に）
- $S=\bigcup_{n\ge1}\{\frac k{2^n}\mid k\in\mathbb Z\}$, $\frac15\in S$ → 偽
- $\sqrt3\in\{\frac{\lfloor10^n\sqrt3\rfloor}{10^n}\mid n\in\mathbb N\}$ → 偽、$1\in\{\tanh n\mid n\in\mathbb N\}$ → 偽、$\tanh50=1$ → 偽
- $[0,1]=[0,1+10^{-20}]$ → 偽、$[0,1+10^{-20}]\subseteq[0,1]$ → 偽（`claim/sets.rs` が端を倍精度で比べる）
- $\{x\mid x^2\le3\}=[-1.7320508075688,\,1.7320508075688]$ → 偽

**S7. 開いた区間の書き方** $[a,b[$・$]a,b]$・$]a,b[$（`\left`・`\right` つきも）。今は $1\in[0,1[$ が真。字句の段で $(a,b]$ などに直す

**S8. 割り切る** 決めごとを変える: 整数の割り切る $d\mid n$ は「$d\ne0$ なら $n\bmod\lvert d\rvert=0$、$d=0$ なら $n=0$」。$-3\mid9$・$0\mid0$ は真、$0\mid5$ は偽、$\#\{x\in\mathbb Z\mid x\mid10\}$ → 8、$\{x\in\mathbb N\mid x\mid10\}$ は 4 個のまま、$\sum_{d\mid n}$・$\prod_{d\mid n}$ は正の約数のまま。`parser.rs` の「$d\ge1$ かつ」の所と、docs/plan-set-notation.md の D8 の記録も直す。行の全体が $3\mid12$ だけのとき（今は誤り）も真偽の文に

**S9. 関係の $R^*$** $R=\{(1,2),(2,3)\}$ の $R^*$（反射推移閉包）が $R$ のまま。台が決まる（関係に出てくる元）なら閉包にし、$R^+$ は推移閉包。

push するのは claude/fs1 だけ。記録は docs/plan-textbook-input.md（文書 33）の記録の終わりに「**集合の個数と等しさの直し（日付）**」の段を 1 つ足して書く（表の行は足さない）。README の集合の節も、読み方が変わった所を直す。core の全体のテスト・`npm run check`・`npm test` を最後に流し、結果を見るまで返事を終えず、最後に、直した前と後の表・テストの数・残したものと理由・流していないものを短く報告してください。
