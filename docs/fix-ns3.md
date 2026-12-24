あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の実装の担当です。

# 仕事
文書 34 の **NS3 数の集合の形を計算して、等しさと包含を決める**。$\mathbb Z=\{3k\}\cup\{3k+1\}\cup\{3k+2\}$ のような、書き方の違う同じ集合を「等しい」と言えるようにする。
触るのは core/src/claim/sets.rs（とその下に足す新しいファイル。例 claim/shapes.rs）・core/src/line_set。所属（belongs.rs）と ⋃・⋂ の展開（logic）は NS2 の担当、複素数の集合は NS4 の担当、集合の集まりと列挙の読みは NS6・NS7 の担当が並んで直しているので、そこは変えない。

# 始め方
`git fetch origin && git checkout -b claude/ns3 origin/claude/ns3`（この指示のファイルだけを足した枝。最後に docs/fix-ns3.md を消してから終わる）
まず docs/cloud-notes.md を全部読み、「共通の決まり」に従ってください。次に docs/plan-number-sets.md（文書 34。数の集合の別の書き方）の 0〜1 章、触る所のコードと、その頭の説明を読む。

# 基準の版について
基準は、6 人分の仕事を合わせた直後の版です。`set_indexed` の `loops_are_errors`（自分を使う集合の族で、スタックがあふれる）など、合わせたときの食い違いを手元で直しているところなので、**始めから落ちているテストは直さず**、名前だけ報告に書く。自分の変更で新しく落ちたものだけを直す。

# 進め方
1. 下の例は、今の版で決められない・読めないと分かったものと、同じ形の自分の例です。まず自分で再現し、原因を確かめてから作る。文字列を 1 つずつ見分けて答えを返す直し方はしない。**集合・文の形を一般に計算する**形にする。
2. 1 件ごとに、テストを先に書く（正しい答えは手計算）。名前・数・向き・開閉・空の場合を変えた例を 15 以上足す。真の例と同じ数だけ、少し変えて偽になる例を入れる。
3. 途中までの調べで「真」「偽」と言わない。決められないときは「決められません」と、何が足りないかを利用者に分かる言葉で書く（「Σ・Π の添字 n の範囲を…」のような的外れの文を出さない）。
4. 単独の行・$A=\dots$ と名前を付けてから使う行・画面から届く文（`latex.ts` の `latexToSetText`）・保存した行の文の、どれでも同じ答えになること。
5. 1 件終わるごとにコミットし、3 件ごとに一度 push する。

# 作るもの

数直線の集合を、次の 3 種類の部品の有限個の和で表す正規の形と、その上の ∪・∩・∖・補集合・⊆・= の計算（すべて有理数と代数的数でちょうど）:
1. **区間・点**（端の開閉つき。端は厳密値）
2. **等間隔の点** $\{a+dk\mid k\in\mathbb Z,\ k\ge k_0\ (\text{か}\le k_1\text{、制限なし})\}$。$a,d$ は有理数。2 つの共通部分・和は合同式で（法は最小公倍数）
3. **分数の格子**: 部分群 $\{\frac p{q}\mid p\in\mathbb Z,\ q\in D\}$（$D$ は、全部の正の整数 = $\mathbb Q$、ある素数の集まりだけでできた整数 = $\mathbb Z[\frac1{10}]$ など）と、その区間との共通部分

どれにも直せない集合は、今までの道に任せる（ここで真・偽を言わない）。

# 答えられるようにする文（自分の例。$A=\dots$ と置いた形でも）

- $\{3k\mid k\in\mathbb Z\}\cup\{3k+1\mid k\in\mathbb Z\}\cup\{3k-1\mid k\in\mathbb Z\}=\mathbb Z$ 真。最後の 1 つを除くと偽（反例の数を 1 つ出す）
- $\{2k\mid k\in\mathbb N\}\cup\{2k-1\mid k\in\mathbb N\}=\mathbb N$（$\mathbb N$ が 1 から始まる今の決めごとで）、$\{0\}\cup\mathbb N=\mathbb Z\cap[0,\infty)$ 真、$\mathbb N\cup\{0\}\cup\{-n\mid n\in\mathbb N\}=\mathbb Z$ 真
- $\{a-b\mid a,b\in\mathbb N\}=\mathbb Z$ 真、$\{a+b\mid a,b\in\mathbb N\}=\mathbb N$ 偽（1 が無い）、$\{6m+10n\mid m,n\in\mathbb Z\}=2\mathbb Z$ 真、$\{4m+6n\mid m,n\in\mathbb Z\}=\mathbb Z$ 偽
- $\{x\in\mathbb R\mid\lfloor x\rfloor=x\}=\mathbb Z$・$\{x\in\mathbb R\mid\sin\pi x=0\}=\mathbb Z$・$\{x\in\mathbb R\mid\cos2\pi x=1\}=\mathbb Z$ 真
- $\{\frac ab\mid a\in\mathbb Z,\ b\in\mathbb N\}=\mathbb Q$・$\{\frac ab\mid a,b\in\mathbb Z,\ b\ne0,\ \gcd(a,b)=1\}=\mathbb Q$ 真、$\{\frac a{2^n}\mid a\in\mathbb Z,\ n\in\mathbb N\}=\mathbb Q$ 偽（反例 $\frac13$）、$\{\frac a{2^n}\}\subseteq\{\frac a{10^n}\}$ 真、逆は偽
- $(-\infty,0)\cup\{0\}\cup(0,\infty)=\mathbb R$・$\mathbb Q\cup(\mathbb R\setminus\mathbb Q)=\mathbb R$・$\{x-y\mid x,y\in[0,\infty)\}=\mathbb R$・$\{x^3\mid x\in\mathbb R\}=\mathbb R$ 真、$\{x^2\mid x\in\mathbb R\}=\mathbb R$ 偽、$\{\tan x\mid-\frac\pi2<x<\frac\pi2\}=\mathbb R$ 真、$\{e^x\mid x\in\mathbb R\}=(0,\infty)$ 真
- $\mathbb R\setminus\mathbb Q=\{x\in\mathbb R\mid x\notin\mathbb Q\}$ 真、$\mathbb Q\cap[0,1]=[0,1]$ 偽、$\mathbb N\subsetneq\mathbb Z$・$\mathbb Z\subsetneq\mathbb Q$・$\mathbb Q\subsetneq\mathbb R$ 真
- $\overline{\mathbb Q}=\mathbb R$（閉包。数直線の行で）・$\overline{\mathbb Z}=\mathbb Z$・$\{\frac a{2^n}\mid a\in\mathbb Z,n\in\mathbb N\}$ の閉包 $=\mathbb R$

- 左辺が数の集合の記号の行 $\mathbb C=A$・$\mathbb R=A$・$\mathbb Z=\{\dots\}$ は、今は「ℂ の定義」と読まれる。右辺がほかの行で決めた集合なら、等しいかの文に（$\mathbb N=\{\dots\}$ を定義にする今の決めごとは、右辺が直に書いた集合のときだけ残す）

答えには短い理由を 1 つ（「どちらも等間隔の点（間 1）」「$\frac13$ は左にあって右に無い」）。偽のときの反例は、必ずもとの条件に入れ直して確かめる

push するのは claude/ns3 だけ。記録は docs/plan-number-sets.md（文書 34）の「2. 記録」の終わりに「#### NS3 数の集合の形（日付）」の節を 1 つ足して書き、進み具合の表の自分の行だけを直す。 README の該当する節も、読めるようになった所を直す。core の全体のテスト・`npm run check`・`npm test` を最後に流し、結果を見るまで返事を終えず、最後に、直した前と後の表・テストの数・残したものと理由・流していないものを短く報告してください。
