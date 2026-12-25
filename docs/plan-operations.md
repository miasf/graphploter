# 計画: 演算を自由に定義する

文書 43（`docs/plan-roadmap.md`）。利用者の要望（2026-12-25）:

> 演算を自由に定義できるようにしたい。何が成り立つか判定して、どんなものか提示する。厳密な形で任意の演算ができるように。
> 全体の式に適応するのではなく、演算がある定義であると厳密な形でも宣言できて、個別で被らずに計算できる。もし被らなければ全体に適応できるように。

文書 32 の代数の行（`core/src/algebra.rs`）と文書 31 の構造（`core/src/structure/`）の上に足す。1 ステップ = 1 PR。名前は **OP1〜OP6**。

## 0. 進み具合

| ステップ | 状態 | 前提 |
|---|---|---|
| OP0 点検 | 済み（2026-12-25。23 件。結果は 1 章） | |
| OP1 厳密な宣言と、黙って掛け算になる誤り | まだ | |
| OP2 台ごとの演算 $\star_G$・$+_K$ と、被ったときの決まり | まだ | OP1 |
| OP3 数でないものの演算（点・集合・関数・文字の元） | まだ | OP1 |
| OP4 どんな演算かの判定（無限の台も） | まだ | OP1 |
| OP5 図と、知っている演算との対応 | まだ | OP4 |
| OP6 公理だけの宣言と、有限の模型 | まだ | OP4・文書 42 の ST1 |

## 1. 今の版で試した結果（OP0）

動く: $x\star y=x+y+xy$ の行と $2\star3=11$、$1\star2\star3$（左から）、結合・交換の $\forall$ の文（反例つき）、$\exists e\,\forall a\ a\star e=a$、
$z=x\star y$ の曲面、有限の台の $M=(G,\star)$（法則と演算表）、$\star\ \otimes$ の記号。

**誤った答え（先に直す）**

| 書き方 | 今 | 正しい |
|---|---|---|
| $\star:\mathbb R\times\mathbb R\to\mathbb R,\ (x,y)\mapsto x+y+xy$ の後の $2\star3$ | 宣言は「まだ使えません」、$2\star3=6$（ただの掛け算） | 11 |
| $\forall x,y\in\mathbb R\ (x\star y=x+y+xy)$ の後の $2\star3$ | 宣言を真偽の文と読んで「偽」、$2\star3=6$ | 11 |
| $a^\ast=1-a$ の後の $3^\ast$ | 宣言は誤り、$3^\ast=3$ | $-2$ |
| $A\star B=AB-BA$ の後の $P\star Q$ | 宣言は「A は使えません」、$P\star Q$ はただの積 $PQ$ | $PQ-QP$ |
| $x\bullet y=x+2y$ の後の $2\bullet3$ | $\bullet$ はいつも積（6） | 8 |
| $x\ominus y=\dots$ | $\ominus$ はいつも対称差 | 決めた式 |
| $V=((-1,1),\star)$ | 台が「元 2 個」（$-1$ と $1$） | 開区間 |

**断る**: 範囲つきの行 $x\star y=\dots\quad(x,y\in\mathbb R)$、集合の名前を添字にした $x\star_Gy=\dots$、$a+_Kb=\dots$、点の演算 $(a,b)\star(c,d)=\dots$ の使う側
（「引数は 4 個です」）、集合の演算 $A\star B=\dots$、関数の演算 $f\star g=\dots$、$a\oplus b=\max(a,b)$（⊕ は排他的論理和のまま）、
名前だけの行でない $(\mathbb R,\star)$（点と読む）、名前の演算 $x\operatorname{op}y$、公理だけの宣言。

## 2. 決めたこと

- **D1 演算の持ち主**: 演算はいつも「台 × 台 → 台 と、式か表」の 1 つのもの。次のどれで書いても同じものになる（結果が 1 文字も違わないことをテストにする）
  - $x\star y=x+y+xy$ ／ $x\star y:=\dots$ ／ $x\star y=\dots\quad(x,y\in A)$
  - $\star:A\times A\to A,\ (x,y)\mapsto\dots$（1 行。$\star(x,y)=\dots$ も） ／ $\star:A\times A\to A$ と $x\star y=\dots$ の 2 行
  - $\forall x,y\in A\ (x\star y=\dots)$（まだ定義が無く、左辺が違う文字 2 つのときだけ。定義があれば今までどおり真偽の文）
  - $M=(A,\ (x,y)\mapsto\dots)$ ／ $M=(A,\star)$
- **D2 使える範囲**: 同じ記号の宣言が **1 つなら、式の一覧の全体**で添字なしで使える。2 つ以上なら添字で書き分ける（$a\star_Gb$・$a\star_Hb$）
- **D3 被ったとき**: 添字なしの $a\star b$ は、$a,b$ の**宣言された台**（$a\in G$ の行・$\forall a\in G$）で 1 つに決まるときだけ読む。
  **数の値からは決めない**（$2$ は $G$ にも $H$ にも入り、台を 1 つ直すと別の行の答えが黙って変わるため）。決まらなければ「$\star$ は $G$ と $H$ にあります。$\star_G$ のように書いてください」と言い、押すと添字が付く
- **D4 もとからある記号**: $+$・$\cdot$・$\cup$ などは、添字なしで上書きしない（$3+4$ はいつも 7）。$+_K$ は自由。$K\models\dots$ の中の $+$ は $K$ の演算（今と同じ）。
  $\oplus$・$\otimes$・$\ominus$・$\odot$ は、宣言があればそれ、無ければ今の意味
- **D5 宣言が読めなかった演算を、ほかの意味で計算しない**: 宣言らしい行が誤りなら、使う行は「$\star$ の宣言に誤りがあります」。宣言が何も無い $x\star y$ が積なのは今のまま
- **D6 強さ**: 演算は左から（$a\star b\star c=(a\star b)\star c$）。結合が確かめられていない演算で括弧を省いた行には、そう読んだことを注記する。
  $\oplus$・$\ominus$・$+_K$・$-_K$ は和の強さ、ほかは積の強さ（$2\odot3\oplus2\odot4=(2\odot3)\oplus(2\odot4)$）
- **D7 台の外**: 値が台に入らない・式に値が無い組があれば「演算になっていません（反例 …）」。計算は続ける
- **D8 判定の言葉**: 「全部の組で確かめた」「式の計算で確かめた」「反例」「決められない」を分ける（文書 31 と同じ）。見つからないだけのものを ○ にしない
- **D9 量**: 閉じている・結合・交換・単位元・逆元・べき等・吸収元・簡約、2 つの演算なら左右の分配と吸収。名前は、**確かめた法則だけから**付ける（半群・モノイド・群・アーベル群・束・環・体）

## 3. ステップ

- **OP1**（B）: D1 の全部の書き方を 1 つの読み手へ。D5。$V=((-1,1),\star)$ の台を開区間に。記号は $\star\ \ast\ \bullet\ \diamond\ \odot\ \ominus\ \boxplus\ \boxtimes\ \triangle\ \oplus\ \otimes$ と、名前の $\operatorname{op}$、単項の $a^\ast$・$\overline a$・$a^{-1_G}$ 風の後ろの印は $a^\ast$ だけ
- **OP2**（A）: $\star_G$・$+_K$・$\cdot_K$（$G$ が集合の行でも、組の行でも）。D2・D3・D4。違う台の演算を 1 つの式の中で混ぜる $(2\star_G3)+(2\star_H3)$。文書 42 の ST4（$\mathbb Z/n\mathbb Z$ を台に）と同じ口を使う
- **OP3**（A）: 引数の種類（文書 29 の点・関数・集合・行列）を演算にも。$(a,b)\star(c,d)=(ac,ad+b)$、$A\star B=(A\cup B)\setminus(A\cap B)$、$f\star g=\int_0^xf(t)g(x-t)\,dt$、
  文字の元の表。条件で書いた演算（場合分け）
- **OP4**（A）: $(\mathbb R,\star)$ の行の答え。閉じている・結合・交換は式の恒等で、単位元は $e\star x=x$ を全部の $x$ で解き、逆元は $a\star b=e$ を解いて**式で出す**（$a^{-1}=-\frac a{1+a}$、$a=-1$ には無い）。
  群にならない理由と、群になる台の案（$\mathbb R\setminus\{-1\}$）を言う
- **OP5**（B）: 図 — $z=x\star y$ の曲面に、対称面（交換）・単位元の線・反例の点。有限なら表と、1 つの元を掛けたときの元の動き。
  **知っている演算との対応**: $\varphi(x\star y)=\varphi(x)+\varphi(y)$ か $\varphi(x)\varphi(y)$ となる $\varphi$ を探す（$x+y+xy$ は $\varphi=1+x$ で掛け算）。見つけた $\varphi$ は式の計算で確かめてから出す。有限の群は同型な名前（$\mathbb Z/4\mathbb Z$ か $\mathbb Z/2\mathbb Z\times\mathbb Z/2\mathbb Z$ か）
- **OP6**（A）: 式を書かずに公理だけ（$(a\star b)\star c=a\star(b\star c)$、$a\star e=a$）。小さい台で模型を並べ、「公理から出るか」は模型の反例で偽を言う。反例が無いだけでは真と言わない

順番: **OP1 → OP2 → OP4 → OP3 → OP5 → OP6**。

## 4. 確かめる例（真と偽を対で）

| 宣言 | 真 | 偽 |
|---|---|---|
| $x\star y=x+y+xy$ | $2\star3=11$、交換、結合 | $2\star3=6$、全部の $a$ に逆元 |
| $x\star y=x-2y$ | $(1\star2)\star3=-9$、$1\star(2\star3)=9$ | 交換、結合 |
| $a\oplus b=\max(a,b)$、$a\otimes b=a+b$ | $2\otimes(3\oplus4)=(2\otimes3)\oplus(2\otimes4)$ | $2\oplus(1\otimes1)=(2\oplus1)\otimes(2\oplus1)$（左 2、右 4） |
| $G=\{0,1,2,3\}$ で 4 の余りの和、$H=\{1,2,3,4\}$ で 5 の余りの積 | $2\star_G3=1$、$2\star_H3=1$、$3\star_G3=2$、$3\star_H3=4$ | $3\star_G3=3\star_H3$ |
| $(a,b)\star(c,d)=(ac,ad+b)$ | $(2,1)\star(3,4)=(6,9)$、結合 | 交換 |
| $A\star B=(A\cup B)\setminus(A\cap B)$ | $\{1,2\}\star\{2,3\}=\{1,3\}$ | $\{1,2\}\star\{2,3\}=\{1,2\}$ |
