あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の実装の担当です。

# 仕事
**微分の点での値・連立・ベクトルと行列の書き方で、黙って違う答えの直し**。触るのは `latex.ts`・core/src/expand.rs・core/src/equation.rs・core/src/parser/notation.rs・core/src/quad.rs と、行列の文の所。ほかの担当が文の判定（core/src/judge・core/src/claim）・厳密値の道（core/src/exact・limit.rs）・集合の個数（views/measure.rs・relation/finite.rs・claim/sets.rs）を直しているので、そこは変えない。

# 始め方
`git fetch origin && git checkout -b claude/fn1 origin/claude/fn1`（この指示のファイルだけを足した枝。最後に docs/fix-fn1.md を消してから終わる）
まず docs/cloud-notes.md を全部読み、「共通の決まり」に従ってください。次に README の微分・行列・微分方程式の節、下の一覧に出てくるコードと、その頭の説明を読む。

# 進め方
1. 一覧は、前の調べで出た答えです。「疑わしい所」は当たりを付けただけなので、まず自分で再現し、原因を確かめてから直す。
2. 1 件ごとに、テストを先に書く（正しい答えは手計算）。同じ原因の、名前・数・変数の数を変えた例を 3 つ以上足す。1 つの式だけの分かれ道にしない。画面から届く文（`latex.ts` の `latexToSetText`）と、保存した行の文の両方で見る。
3. 今あるサンプルの図と種類の文が変わらないこと（変わるなら、全部が良くなる向きかを見て、記録に数を書く）。
4. 1 件終わるごとにコミットし、3 件ごとに一度 push する。

# 一覧（上から順に）

**N1. 微分した後の「点での値」が 0** 微分する前に点を代入し、定数を微分している。$\frac{\partial f}{\partial x}(1,2)$・$D_1f(1,2)$ は直してある（`latex.ts` の 1571 行・1596 行あたり）。同じ直しを、次の全部に効く 1 つの作りで。$f(x,y)=x^2y+y^2$, $F(x,y)=(x^2,xy)$, $G(x,y,z)=(yz,xz,x)$ で:
- $\nabla f(1,2)$・$\operatorname{grad}f(1,2)$・$(\nabla f)(1,2)$ → $(4,5)$、$\lvert\nabla f(1,2)\rvert$・$\lVert\nabla f(1,2)\rVert$ → $\sqrt{41}$
- $\nabla\cdot F(1,2)$・$\operatorname{div}F(1,2)$ → 3、$\nabla\times G(1,2,3)$・$\operatorname{rot}G(1,2,3)$ → $(-1,1,0)$
- $\partial_xf(1,2)$・$(\partial_xf)(1,2)$・$\frac{\partial}{\partial x}f(1,2)$ → 4、$\partial_x\partial_yf(1,2)$ → 2、$\Delta f(1,2)$・$\nabla^2f(1,2)$ → 6
- $\frac d{dx}g(2)$（$g=x^3$）は、引数が全部数なら点での値 12 と読み、そう読んだことを注に書く。$\frac d{dx}g(2x)$ は合成の微分のまま
- 方向微分 $D_{(1,1,0)}h$ の値が $\sqrt2$ になる（`expand.rs` 7267 あたり。3 変数の $h$ と方向のベクトルで再現を探す）

**N2. 床・余り・符号の入った連立** `equation.rs` の `reduce_linear` が「微分が定数なら 1 次式」とみなすので、$\lfloor x\rfloor$・$x\bmod m$・$\operatorname{sgn}x$・$\lceil x\rceil$ が通り、「解がありません（連立一次方程式が矛盾）」と誤って言う。こういう式（場合分け・丸めも）を含むなら 1 次式と見ない。
- $x\equiv1\pmod4,\ x\equiv2\pmod5$ → $x\equiv17\pmod{20}$、$\lfloor x\rfloor=1,\ y=2$ → 線分 $1\le x<2$、$\operatorname{sgn}(x)=1,\ y=0$ → 半直線、$\lfloor x\rfloor=0,\lfloor y\rfloor=0$ → $[0,1)^2$、$\lfloor x\rfloor=0,\ x+y=1$ → 線分

**N3. 複素数の成分のベクトルの長さ** $\lVert(1,i)\rVert$・$v=(2,i)$ の $\lVert v\rVert$ が 0 や成分の 2 乗の和になる。絶対値の 2 乗の和に（$\sqrt2$・$\sqrt5$）。`expand.rs` 3800 あたりの `norm`

**N4. 関数の名前が動く文字と重なる** $s(x)=x+3$, $\int_{[0,2]}s\,d\lambda$ が $\int t\,dt$ になる（正 8）。`parser/notation.rs` の `moving_letter` が、定義した関数の名前を選んでいる。t・u・w・v でも

**N5. 大きい余り** $5^{100}\bmod7$ の小数の値が違う（正 2。整数のべきは、余りを取りながら計算する）。$9007199254740993\bmod2$ → 1。$3^{-1}\bmod11$ → 4（法と互いに素なときだけ。そうでなければ「逆元がありません」）

**N6. 行列の書き方**
- $A\succ0$・$A\succeq0$・$A\succeq B$（行列なら正定値の順序。対称でなければそう言う）。今は「左辺に値がありません」で偽
- $AB=BA$・$A^2-3A+2I=O$・$R^4=I$ の真偽。今は「行列どうしの等式は描けません」
- $\frac d{dt}\begin{pmatrix}x\\y\end{pmatrix}=\begin{pmatrix}0&1\\-1&0\end{pmatrix}\begin{pmatrix}x\\y\end{pmatrix}$・$\frac d{dt}(x,y)=(y,-x)$ が「連立方程式の曲線」になる。$x'=y,\ y'=-x$ と同じ解曲線に。$\begin{pmatrix}x'\\y'\end{pmatrix}=A\begin{pmatrix}x\\y\end{pmatrix}$ も
- $\lVert A\rVert$・$\lVert A\rVert_F$・$\lVert A\rVert_2$（値の道が誤りか、厳密値の欄と食い違う）。$\lVert A\rVert$ と $\lVert A\rVert_2$ は作用素ノルム、$F$ はフロベニウス。厳密値の欄の読みもそろえる
- $A+I$・$A^2-4A+4I$・$A^\top$・$A^\top A$ の行列の値が、行に出ない

**N7. 積分の山の見落とし** $\int_{-100000}^{100000}e^{-t^2}dt=0$ が真、$\lim_{x\to\infty}\int_{-\infty}^xe^{-t^2}dt=\sqrt\pi$ が偽（`quad.rs` 590 あたり。端が大きいと、分ける点が山から遠い）。端が遠いときは、0 の近くと、中身の山の近くでも分ける。描く道の $\int_{-\infty}^\infty e^{-(x-200)^2}dx$ が 0 になるのも同じ（指数の肩が 2 次式なら頂点で分ける）。全部の標本が中身の最大より桁違いに小さいときは値を出さない

**N8. 小さいもの**
- $\Delta u=-1$（$u$ が未定義）が「偽」。$u$ が決まっていないと言う
- $f^{\circ3}(1)$（$f=2x+1$）が「ここに値が必要です」（正 15）。README と画面の注がこの書き方をすすめている
- $\prod_{i=1}^2[0,1]$ が数の積になる。集合の直積 $[0,1]\times[0,1]$ に。$\prod_{i=1}^{3}\{0,1\}$ も
- $\lim_{x\to\infty}\frac{x^{50}}{e^x}$ の値が出ない（正 0）※ `limit.rs` はほかの担当なので、`expand.rs` の側だけで直せるときだけ
- $\varphi(x)=\dots$ を関数として定義できない

push するのは claude/fn1 だけ。記録は docs/plan-textbook-input.md（文書 33）の記録の終わりに「**微分の点での値・連立・行列の直し（日付）**」の段を 1 つ足して書く（表の行は足さない）。README も、読み方が変わった所を直す。core の全体のテスト・`npm run check`・`npm test` を最後に流し、結果を見るまで返事を終えず、最後に、直した前と後の表・テストの数・残したものと理由・流していないものを短く報告してください。
