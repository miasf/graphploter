あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の**点検の担当**です。

# 仕事
いろいろな「微分」が、今の Graphploter で書けて正しく答えるかを**全部試して記録する**。今回は計算エンジン・画面を直さない（直すのは記録を見てから）。
どの種類も、必ず次の 2 つの形で試す。
1. **記号の形**: 教科書で使う短い記号
2. **定義どおりの形**: 極限・成分の式・積分・流れなど、その微分の本来の定義を、特別な命令を使わずに書いた形（自分で演算・関数を定義する行も使ってよい）
さらに、(1) と (2) が等しいという主張の行と、**正しい主張と間違った主張の対**を入れる（間違った式を「真」と言わないかを見る）。

# 始め方
`git fetch origin && git checkout -b claude/dk2 origin/claude/dk2`（この指示のファイルだけを足した枝。最後に docs/fix-dk2.md を消してから終わる）
まず docs/cloud-notes.md を全部読み、「共通の決まり」に従う。今ある微分のテスト core/tests/derivative_kinds.rs と、README・docs/plan-calculus-extensions.md・docs/plan-differential-forms.md・docs/plan-exterior-algebra.md の書き方を先に見る（もう書ける記法があるはず）。

# 試すもの（答えは必ず自分で手計算して確かめる。この表の値も疑ってよい）
**A. 共変微分**
- 平面の極座標 $g=\operatorname{diag}(1,r^2)$: $\Gamma^r_{\theta\theta}=-r$・$\Gamma^\theta_{r\theta}=\frac1r$。定義 $\Gamma^k_{ij}=\frac12g^{kl}(\partial_ig_{jl}+\partial_jg_{il}-\partial_lg_{ij})$ を成分の和で書く
- $\nabla_iV^j=\partial_iV^j+\Gamma^j_{ik}V^k$: 一定のベクトル場 $\partial_x$ は極座標で $(\cos\theta,-\frac{\sin\theta}r)$、共変微分は全部 0（ただの偏微分は 0 でない）
- $\nabla_kg_{ij}=0$・$\nabla_XY-\nabla_YX=[X,Y]$・球面 $g=\operatorname{diag}(1,\sin^2\theta)$ の測地線 $\nabla_{\dot\gamma}\dot\gamma=0$（赤道と経線は測地線、ほかの緯線は違う）・平行移動の方程式と、緯線 1 周のずれの角 $2\pi(1-\cos\theta_0)$（$2\pi$ を法として）
- はめ込んだ曲面で、ふつうの微分の接平面への正射影として書いた形も

**B. 外微分・余微分**
- $\omega=x\,dy$ で $d\omega=dx\wedge dy$・$d(d\omega)=0$・$d(f\omega)=df\wedge\omega+f\,d\omega$・$\mathbb R^3$ の grad/rot/div
- 定義: $d\omega(X,Y)=X(\omega(Y))-Y(\omega(X))-\omega([X,Y])$、小さな平行四辺形のまわりの積分の極限
- 余微分 $\delta=(-1)^{n(k+1)+1}\star d\star$（符号の流儀を記録に書く）: $\mathbb R^3$ の 1 形式で $\delta\omega=-\operatorname{div}$・$\delta\delta=0$・$(d\delta+\delta d)f=-\Delta f$。$\star$ を成分で書いた形。計量の入った場合（極座標の $\star$）。内積での定義 $\int\langle d\alpha,\beta\rangle=\int\langle\alpha,\delta\beta\rangle$（端で 0 になる形式）

**C. ラドン–ニコディム微分**
- $\mu=\lambda$（$[0,1]$ の長さ）・$\nu(A)=\int_A2x\,dx$ で $\frac{d\nu}{d\mu}=2x$。定義 $\nu(A)=\int_A\frac{d\nu}{d\mu}\,d\mu$ を区間・区間の和・スライダーつきの $A$ で
- 局所の比 $\lim_{r\to0}\frac{\nu((x-r,x+r))}{\mu((x-r,x+r))}$・連鎖 $\frac{d\nu}{d\lambda}=\frac{d\nu}{d\mu}\frac{d\mu}{d\lambda}$・逆数・有限集合の上の重み（$\frac{q_i}{p_i}$）・確率の尤度比（正規分布どうし）
- 無い例: $\delta_0$ は $\lambda$ に絶対連続でない（$\lambda(\{0\})=0$・$\delta_0(\{0\})=1$）。$\frac12\lambda+\frac12\delta_0$ の分解

**D. リー微分**
- $X=-y\partial_x+x\partial_y$: $L_Xf=Xf$（$f=x^2+y^2$ で 0、$f=x$ で $-y$）・$L_XY=[X,Y]$・$L_X\omega=d(i_X\omega)+i_Xd\omega$・$L_X(dx\wedge dy)=0$・$L_Xg=0$（$g=dx^2+dy^2$）。$X=x\partial_x+y\partial_y$ では $L_Xg=2g$・$L_X(dx\wedge dy)=2\,dx\wedge dy$
- 定義: 流れ $\varphi_t$（回転・$e^t$ 倍）を式で書き、$\lim_{t\to0}\frac{\varphi_t^*\omega-\omega}t$、ベクトル場は $\lim_{t\to0}\frac{(d\varphi_{-t})Y(\varphi_t(p))-Y(p)}t$。ヤコビの恒等式

**E. 擬微分（擬微分作用素）**
- $p(x,D)u(x)=\frac1{2\pi}\int_{-\infty}^\infty e^{ix\xi}p(x,\xi)\hat u(\xi)\,d\xi$、$\hat u(\xi)=\int e^{-ix\xi}u(x)\,dx$。$p=i\xi$ で $u'$・$p=-\xi^2$ で $u''$（ふつうの微分に戻る）
- $|D|=(-\Delta)^{1/2}$（$p=|\xi|$）: $|D|\cos kx=|k|\cos kx$・$|D|e^{-x^2}$ の $x=0$ の値 $\frac2{\sqrt\pi}$・$|D|(|D|u)=-u''$。積分の形 $\frac1\pi\,\mathrm{p.v.}\!\int\frac{u(x)-u(y)}{(x-y)^2}dy$ とも一致
- $(1-\Delta)^{-1}$（$p=\frac1{1+\xi^2}$）は $\frac12e^{-|x|}$ との畳み込み・$(i\xi)^{1/2}$ の半分の微分（$\sin x\mapsto\sin(x+\frac\pi4)$）・$x$ による係数 $p=x\xi$ と $D$ の順序（$xD\ne Dx$）
- 「擬微分」が別の意味（弱微分・ペティスの擬微分 $\varphi(f(t))'=\varphi(g(t))$ がほとんどすべての $t$ で成り立つ）でも使われるので、弱微分 $\int u\varphi'=-\int g\varphi$（$|x|$ と符号関数）も試す

# 進め方
- 式は、画面と同じ道（web/src/lib/latex.ts の latexToText と latexToSetText の両方）を通した文で、エンジンに渡す。保存した行と打った行で答えが違えば、それも記録する。
- 1 種類につき、上の例のほかに自分の例を 6 つ以上（関数・点・次元・文字の名前を変える。微分できない点・当てはまらない例も入れる）。
- 書き方を 3 通りほど変えても読めないときは「読めない」とし、出た文をそのまま書く。
- 結果を次に分ける: ◎ 記号も定義も正しい／○ 片方だけ正しい／△ 読めるが「決められません」・数値だけ／× 読めない・断る／**‼ 間違った値・間違った真偽**（いちばん大事。先頭にまとめ、いちばん短い再現の行を書く）。
- 記録は docs/record-derivatives-dk2.md（1 行 = 種類・書いた LaTeX・正しい答え・出た答え・分類）。頭に、種類ごとの ◎○△×‼ の個数の表と、直すとしたら何を土台に足すと一番多く直るかを 10 行以内で。
- 正しく答えた行は core/tests/derivative_audit_dk2.rs に回帰テストとして入れる。‼ と × は `#[ignore = "未対応: …"]` のテストにする（正しい答えを期待値に）。
- 時間切れにしない: 1 つの行の計算が 20 秒を超えたら打ち切って、そう書く。

# 守ること
- core/src と web/src は変えない（テストと記録だけ）。core の組み立ては 1 つずつ。
- push してよいのは claude/dk2 だけ。マージ・PR・issue・コメントはしない。種類が 1 つ終わるごとに commit して push。
- 最後のコミットの本文に、種類ごとの個数・‼ の一覧・テストの結果を書く。
