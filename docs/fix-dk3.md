あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の**点検の担当**です。

# 仕事
いろいろな「微分」が、今の Graphploter で書けて正しく答えるかを**全部試して記録する**。今回は計算エンジン・画面を直さない（直すのは記録を見てから）。
どの種類も、必ず次の 2 つの形で試す。
1. **記号の形**: 教科書で使う短い記号
2. **定義どおりの形**: 極限・成分の式・積分・流れなど、その微分の本来の定義を、特別な命令を使わずに書いた形（自分で演算・関数を定義する行も使ってよい）
さらに、(1) と (2) が等しいという主張の行と、**正しい主張と間違った主張の対**を入れる（間違った式を「真」と言わないかを見る）。

# 始め方
`git fetch origin && git checkout -b claude/dk3 origin/claude/dk3`（この指示のファイルだけを足した枝。最後に docs/fix-dk3.md を消してから終わる）
まず docs/cloud-notes.md を全部読み、「共通の決まり」に従う。今ある微分のテスト core/tests/derivative_kinds.rs と、README・docs/plan-calculus-extensions.md・docs/plan-differential-forms.md・docs/plan-exterior-algebra.md の書き方を先に見る（もう書ける記法があるはず）。

# 試すもの（答えは必ず自分で手計算して確かめる。この表の値も疑ってよい）
**A. 物質微分**
- $\frac{Df}{Dt}=\frac{\partial f}{\partial t}+u\cdot\nabla f$: $u=(x,-y)$・$f=xe^{-t}$ で 0。加速度 $\frac{Du}{Dt}$ は $u=(x,-y)$ で $(x,y)$、$u=(-y,x)$ で $(-x,-y)$
- 定義: 流れ $X(t)$（$\dot X=u(X,t)$）を式で書いて $\frac d{dt}f(X(t),t)$。体積の輸送の式 $\frac d{dt}\int_{\Omega(t)}f=\int_{\Omega(t)}\left(\frac{Df}{Dt}+f\operatorname{div}u\right)$

**B. 劣微分**（と、同じ「余微分」の名前で呼ばれる変分解析の $D^*F$）
- $\partial|\cdot|(0)=[-1,1]$・$\partial\max(0,1-x)$ の $x=1$ で $[-1,0]$・$\partial\|x\|_1$・$\partial\|x\|_2$ の原点は単位円板・凸でない関数（空のこともある）
- 定義 $\{g\mid\forall y,\ f(y)\ge f(x)+g\cdot(y-x)\}$ を集合の行で。和の規則・$0\in\partial f(x)$ と最小の同値・区間の指示関数の劣微分（法錐）
- 余微分 $D^*f(x)(y^*)=\{f'(x)^\top y^*\}$（滑らかなとき）。微分形式の余微分 $\delta$ は別の担当が試す

**C. 分数階微分**
- リーマン–リウヴィル: $D^\alpha f=\frac1{\Gamma(1-\alpha)}\frac d{dx}\int_0^x\frac{f(t)}{(x-t)^\alpha}dt$。$D^{1/2}x=2\sqrt{\frac x\pi}$・$D^{1/2}1=\frac1{\sqrt{\pi x}}$・$D^\alpha x^k=\frac{\Gamma(k+1)}{\Gamma(k-\alpha+1)}x^{k-\alpha}$
- カプート（微分が積分の中）: 定数は 0。2 つが違うことの対。$D^{1/2}(D^{1/2}x)=1$。グリュンワルト–レトニコフ $\lim_{h\to0}h^{-\alpha}\sum_k(-1)^k\binom\alpha kf(x-kh)$。$\alpha$ をスライダーに

**D. 超関数微分**
- $H'=\delta$・$|x|''=2\delta$・$(\ln|x|)'=\mathrm{p.v.}\frac1x$・$x\delta'=-\delta$・$\delta'$ と試験関数。定義 $\langle T',\varphi\rangle=-\langle T,\varphi\rangle$ を積分で（$\varphi=e^{-x^2}$ など）。跳びのある場合分けの関数の微分。ふつうの微分（跳びを見ない）との違い

**E. 距離微分**
- $|\dot\gamma|(t)=\lim_{s\to t}\frac{d(\gamma(s),\gamma(t))}{|s-t|}$: ユークリッドの距離なら $|\gamma'(t)|$・$\ell^1$ の距離なら $|x'|+|y'|$・上半平面の双曲の距離で $\gamma(t)=(0,e^t)$ は 1・$d(x,y)=\sqrt{|x-y|}$ で $\gamma(t)=t$ は $\infty$・とびとびの距離
- $d$ は自分で定義した関数で渡す。長さ $\int|\dot\gamma|\,dt$ との一致。折れ点では極限が無い（左右で違う）

**F. 形状微分**
- $J(\Omega)=\int_\Omega f$: $dJ(\Omega)[V]=\int_{\partial\Omega}f\,V\cdot n\,ds=\int_\Omega\operatorname{div}(fV)$。半径 $a$ の円板・$V(x)=x$ で、面積は $2\pi a^2$、周の長さは $2\pi a$（$\int\kappa\,V\cdot n\,ds$）
- 定義 $\lim_{t\to0}\frac{J((I+tV)(\Omega))-J(\Omega)}t$ を、像集合・範囲がスライダーの積分・グリーンの定理で。接線向きの $V$ では 0。長方形・楕円・3 次元の球でも

**G. シュワルツ微分**
- $S(f)=\frac{f'''}{f'}-\frac32\left(\frac{f''}{f'}\right)^2$・$\{f,x\}$ の書き方: 1 次分数変換で 0・$S(e^x)=-\frac12$・$S(\tan x)=2$・$S(x^a)=\frac{1-a^2}{2x^2}$
- $S(f)=\left(\frac{f''}{f'}\right)'-\frac12\left(\frac{f''}{f'}\right)^2$ との一致・合成 $S(f\circ g)=(S(f)\circ g)\,g'^2+S(g)$・定義に近い形 $6\lim_{y\to x}\left(\frac{f'(x)f'(y)}{(f(x)-f(y))^2}-\frac1{(x-y)^2}\right)$・複素の変数でも

# 進め方
- 式は、画面と同じ道（web/src/lib/latex.ts の latexToText と latexToSetText の両方）を通した文で、エンジンに渡す。保存した行と打った行で答えが違えば、それも記録する。
- 1 種類につき、上の例のほかに自分の例を 6 つ以上（関数・点・次元・文字の名前を変える。微分できない点・当てはまらない例も入れる）。
- 書き方を 3 通りほど変えても読めないときは「読めない」とし、出た文をそのまま書く。
- 結果を次に分ける: ◎ 記号も定義も正しい／○ 片方だけ正しい／△ 読めるが「決められません」・数値だけ／× 読めない・断る／**‼ 間違った値・間違った真偽**（いちばん大事。先頭にまとめ、いちばん短い再現の行を書く）。
- 記録は docs/record-derivatives-dk3.md（1 行 = 種類・書いた LaTeX・正しい答え・出た答え・分類）。頭に、種類ごとの ◎○△×‼ の個数の表と、直すとしたら何を土台に足すと一番多く直るかを 10 行以内で。
- 正しく答えた行は core/tests/derivative_audit_dk3.rs に回帰テストとして入れる。‼ と × は `#[ignore = "未対応: …"]` のテストにする（正しい答えを期待値に）。
- 時間切れにしない: 1 つの行の計算が 20 秒を超えたら打ち切って、そう書く。

# 守ること
- core/src と web/src は変えない（テストと記録だけ）。core の組み立ては 1 つずつ。
- push してよいのは claude/dk3 だけ。マージ・PR・issue・コメントはしない。種類が 1 つ終わるごとに commit して push。
- 最後のコミットの本文に、種類ごとの個数・‼ の一覧・テストの結果を書く。
