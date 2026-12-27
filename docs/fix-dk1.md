あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の**点検の担当**です。

# 仕事
いろいろな「微分」が、今の Graphploter で書けて正しく答えるかを**全部試して記録する**。今回は計算エンジン・画面を直さない（直すのは記録を見てから）。
どの種類も、必ず次の 2 つの形で試す。
1. **記号の形**: 教科書で使う短い記号
2. **定義どおりの形**: 極限・成分の式・積分・流れなど、その微分の本来の定義を、特別な命令を使わずに書いた形（自分で演算・関数を定義する行も使ってよい）
さらに、(1) と (2) が等しいという主張の行と、**正しい主張と間違った主張の対**を入れる（間違った式を「真」と言わないかを見る）。

# 始め方
`git fetch origin && git checkout -b claude/dk1 origin/claude/dk1`（この指示のファイルだけを足した枝。最後に docs/fix-dk1.md を消してから終わる）
まず docs/cloud-notes.md を全部読み、「共通の決まり」に従う。今ある微分のテスト core/tests/derivative_kinds.rs と、README・docs/plan-calculus-extensions.md・docs/plan-differential-forms.md・docs/plan-exterior-algebra.md の書き方を先に見る（もう書ける記法があるはず）。

# 試すもの（答えは必ず自分で手計算して確かめる。この表の値も疑ってよい）
**A. 片側微分・偏微分**
- $f(x)=|x|$: $f'_+(0)=1$・$f'_-(0)=-1$・$f'(0)$ は無い。定義 $\lim_{h\to0^+}\frac{f(0+h)-f(0)}h$
- $f(x,y)=x^2y$: $\frac{\partial f}{\partial x}(1,2)=4$・$f_x$・$\partial_xf$・$D_1f$・$\left.\frac{\partial f}{\partial x}\right|_{(1,2)}$。定義の極限でも
- $f(x,y)=\frac{xy(x^2-y^2)}{x^2+y^2}$（$f(0,0)=0$ の場合分け）: $f_{xy}(0,0)=-1$・$f_{yx}(0,0)=1$（順序で違う。$f_{xy}$ は先に $x$）
- 変数を固定した偏微分 $\left(\frac{\partial f}{\partial x}\right)_u$（ほかの変数の選び方で値が変わる例）

**B. 全微分**
- $df=f_x\,dx+f_y\,dy$・$df(a)(h)=J_f(a)h$・合成 $\frac d{dt}f(x(t),y(t))$
- 定義: $\lim_{h\to0}\frac{|f(a+h)-f(a)-Lh|}{|h|}=0$ となる $L$。$L$ を間違えると極限が 0 でない
- $f=\frac{xy}{\sqrt{x^2+y^2}}$（$f(0,0)=0$）: 偏微分は 2 つとも 0 だが、原点で全微分できない

**C. 方向微分**
- $D_{(1,2)}f$・$\nabla f\cdot v$・$\lim_{t\to0}\frac{f(a+tv)-f(a)}t$（向きを正規化する流儀としない流儀の両方を式で書き分ける）
- $f=\frac{x^2y}{x^4+y^2}$（$f(0,0)=0$）: 原点で $D_{(a,b)}f=\frac{a^2}b$（$b\ne0$）、$b=0$ なら 0。全部の向きにあるのに連続でない

**D. 自動微分**
- 二重数 $\varepsilon^2=0$: $f(a+b\varepsilon)=f(a)+b\,f'(a)\varepsilon$。$(2+\varepsilon)^3=8+12\varepsilon$・$\sin(a+\varepsilon)$・$1/(a+\varepsilon)$
- 自分で作る形 1: 組の演算 $(a,b)\otimes(c,d)=(ac,\ ad+bc)$ を定義の行で宣言し、$(x,1)$ を代入して微分を読む
- 自分で作る形 2: $f\begin{pmatrix}a&1\\0&a\end{pmatrix}=\begin{pmatrix}f(a)&f'(a)\\0&f(a)\end{pmatrix}$（多項式と $\exp$）
- 前向き・後ろ向き: 途中の値 $v_1,v_2,\ldots$ の漸化式を行で書いて、$\frac{\partial}{\partial x}(x_1x_2+\sin x_1)$ と一致。2 階（$\varepsilon_1\varepsilon_2$、または 3×3 のジョルダン細胞）

**E. フレシェ微分・ガトー微分**
- 行列: $f(X)=X^2$ で $Df(X)[H]=XH+HX$・$f(X)=X^{-1}$ で $-X^{-1}HX^{-1}$・$f(X)=\det X$ で $\det X\operatorname{tr}(X^{-1}H)$。定義 $\lim_{t\to0}\frac{f(X+tH)-f(X)}t$ と、$\lim_{H\to0}\frac{\|f(X+H)-f(X)-L[H]\|}{\|H\|}=0$
- 汎関数: $F[u]=\int_0^1u(x)^2dx$ で $\delta F[u;v]=2\int_0^1uv\,dx$・$\frac{\delta F}{\delta u}=2u$。$F[u]=\int_0^1u'(x)^2dx$（端の項も）
- ガトーはあるがフレシェは無い例: $f=\frac{x^3y}{x^6+y^2}$（$f(0,0)=0$）。原点で全部の向きの微分が 0 なのに、$y=x^3$ の上では $\frac12$

# 進め方
- 式は、画面と同じ道（web/src/lib/latex.ts の latexToText と latexToSetText の両方）を通した文で、エンジンに渡す。保存した行と打った行で答えが違えば、それも記録する。
- 1 種類につき、上の例のほかに自分の例を 6 つ以上（関数・点・次元・文字の名前を変える。微分できない点・当てはまらない例も入れる）。
- 書き方を 3 通りほど変えても読めないときは「読めない」とし、出た文をそのまま書く。
- 結果を次に分ける: ◎ 記号も定義も正しい／○ 片方だけ正しい／△ 読めるが「決められません」・数値だけ／× 読めない・断る／**‼ 間違った値・間違った真偽**（いちばん大事。先頭にまとめ、いちばん短い再現の行を書く）。
- 記録は docs/record-derivatives-dk1.md（1 行 = 種類・書いた LaTeX・正しい答え・出た答え・分類）。頭に、種類ごとの ◎○△×‼ の個数の表と、直すとしたら何を土台に足すと一番多く直るかを 10 行以内で。
- 正しく答えた行は core/tests/derivative_audit_dk1.rs に回帰テストとして入れる。‼ と × は `#[ignore = "未対応: …"]` のテストにする（正しい答えを期待値に）。
- 時間切れにしない: 1 つの行の計算が 20 秒を超えたら打ち切って、そう書く。

# 守ること
- core/src と web/src は変えない（テストと記録だけ）。core の組み立ては 1 つずつ。
- push してよいのは claude/dk1 だけ。マージ・PR・issue・コメントはしない。種類が 1 つ終わるごとに commit して push。
- 最後のコミットの本文に、種類ごとの個数・‼ の一覧・テストの結果を書く。
