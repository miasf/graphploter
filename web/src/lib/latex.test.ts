// latex.ts のテスト。実行: npm test
import { latexToSetText, namedFigureLatex, type NumberEval, conditionHolds, limitBody, paramConditions, riemannDisplay, fenceBareDelimiters, inlineRegions, integralKinds, joinTuple, latexToText, pointComponents, booleanLatex, regionDisplayLatex, regionLabel, regionsUsed, setRegions, setReversedRegions, splitTuple, integralDisplay, integralTargets, theoremPartner, partialLatex } from './latex.ts'
import { clipboardLatex, formatBracedArraySystem, isMathPasteTooLarge, MAX_MATH_PASTE_LENGTH } from './latexPaste.ts'
import { OLD_SAMPLE_GROUPS } from './samples.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

// LaTeX → 計算エンジン用の式
const cases: [string, string][] = [
  [String.raw`[x^3]_0^2`, '@evaldiff(x^(3),0,2)'],
  [String.raw`\left[\sin\theta\right]^{\pi/2}_0`, '@evaldiff(sin theta,0,pi /2)'],
  [String.raw`\Bigl[t^2+x\Bigr]_{t=1}^{t=x}`, '@evaldiff(t^(2)+x,1,x,t)'],
  [String.raw`\lbrack [x^2]_0^t \rbrack_1^3`, '@evaldiff(@evaldiff(x^(2),0,t),1,3)'],
  [String.raw`\left[x+1\right]^2`, '(x+1)^(2)'],
  [String.raw`\int_0^2 x^2\,dx=\left[\frac{x^3}{3}\right]_0^2`, '@int(x,0,2)(x^(2)) = @evaldiff(((x^(3))/(3)),0,2)'],
  ['\\lim_{x\\to0}\\frac{\\sin x}{x}', '@lim(x,0) ((sin x)/(x))'],
  ['\\lim\\limits_{x\\rightarrow(-1)^{+}}x', '@lim(x,(-1),1) x'],
  ['\\lim_{\\alpha\\to a^{-}}f(\\alpha)', '@lim({alpha},a,-1) f( {alpha} )'],
  ['\\lim_{t\\longrightarrow-\\infty}e^{t}', '@lim(t,-∞) e^(t)'],
  ['\\lim_{k\\to\\infty,\\,k\\in\\mathbb{N}}a_k', '@seqlim(k,∞) a_(k)'],
  ['\\lim_{x\\to0}f\\prime(x+a)', "@lim(x,0) f'(x+a)"],
  // 数学の記法（計画 docs/plan-math-notation.md の M1・M4）
  ['\\sum_{n=1}^{10}n^2', '@sum(n,1,10) n^(2)'],
  // 添字を並べた多重の和: \sum_{x,y,z=0}^{n} は x・y・z それぞれ 0〜n
  ['\\sum_{x,y,z=0}^{2}xyz', '@sum(x,0,2) @sum(y,0,2) @sum(z,0,2) xyz'],
  ['\\prod_{m,n=1}^{3}\\left(m+n\\right)', '@prod(m,1,3) @prod(n,1,3) (m+n)'],
  // 下だけに書いた添字: 2 つの添字の範囲・絶対値・奇数・並び
  [String.raw`\sum_{\substack{1\le i,j\le3\\i\ne j}}ij`, '@sumset((i,j); 1<=i<=3,1<=j<=3,i≠j) ij'],
  [String.raw`\sum_{\substack{1\le i\le3\\1\le j\le i}}ij`, '@sumset((i,j); 1<=i<=3,1<=j<=i) ij'],
  [String.raw`\sum_{\substack{i,j=1\\i\ne j}}^{3}ij`, '@sumset((i,j); 1<=i<=3,1<=j<=3,i≠j) ij'],
  [String.raw`\sum_{d|12}d`, '@sumset(d; d∣12) d'],
  // 0 を除く整数・整数の組、名前を並べた下の端、1 の n 乗根（n は外の文字）
  [String.raw`\sum_{n\ne0}n`, '@sumset(n; n∈ℤ,n≠0) n'],
  [String.raw`\sum_{(m,n)\ne(0,0)}m`, '@sumset((m,n); m∈ℤ,n∈ℤ,(m,n)≠(0,0)) m'],
  [String.raw`\sum_{m,n\ge1}mn`, '@sumset((m,n); m∈ℤ,m>=1,n∈ℤ,n>=1) mn'],
  [String.raw`\sum_{z^n=1}z`, '@sumset(z; z^(n)=1) z'],
  [String.raw`\sum_{\substack{d|12\\d>1}}d`, '@sumset(d; d∣12,d>1) d'],
  [String.raw`\sum_{k\text{ even},\,k\ge0}\frac1{2^k}`, '@sumset(k; mod (k,2)=0, k>=0) ((1)/(2^(k)))'],
  [String.raw`\sum_{|k|\le2}k^2`, '@sumset(k; -(2)<=k<=2) k^(2)'],
  [String.raw`\sum_{1\le i<j\le4}ij`, '@sumset(i; 1<=i<j<=4) ij'],
  [String.raw`\sum_{\left|k\right|\le2}k^2`, '@sumset(k; -(2)<=k<=2) k^(2)'],
  [String.raw`\sum_{0<\left|k\right|\le n}k`, '@sumset(k; -(n)<=k<=n,k≠0) k'],
  [String.raw`\sum_{n\text{ odd}}\frac{1}{n^2}`, '@sumset(n; n>=1,mod (n,2)=1) ((1)/(n^(2)))'],
  [String.raw`\sum_{k=1,\,k\text{ 奇数}}^{9}k`, '@sumset(k; 1<=k<=9,mod (k,2)=1) k'],
  [String.raw`\sum_{n=1,3,5,\dots}\frac{1}{n^2}`, '@sumset(n; n>=1,mod(n,2)=1) ((1)/(n^(2)))'],
  [String.raw`\prod_{k=1,2,\dots,n}k`, '@prodset(k; 1<=k<=n) k'],
  [String.raw`\sum_{k=1,4,9}k`, '@sumset(k; k∈⦃1,4,9⦄) k'],
  ['\\sum_{k=1}^{N}\\frac{\\sin\\left(kx\\right)}{k}+1', '@sum(k,1,N) ((sin (kx))/(k))+1'],
  ['\\prod\\limits_{k=1}^{5}\\left(x-k\\right)', '@prod(k,1,5) (x-k)'],
  ['y=\\pm\\sqrt{x}', 'y=± sqrt(x)'],
  ['x\\mp y', 'x∓y'],
  ['\\left[1,3,\\ldots,9\\right]', '[1,3,…,9]'],
  ['\\left(f\\circ g\\right)\\left(x\\right)', '(f∘g)(x)'],
  ['f\\colon x\\mapsto x^2', 'f(x)=x^(2)'],
  ['z\\mapsto z^2', '@conformal(z^(2))'],
  ['z\\mapsto\\frac{1}{z}', '@conformal(((1)/(z)))'],
  ['30^{\\circ}', '30^(°)'],
  // 集合の境界・閉包・内部（文書 11 の BD3）。名前だけの \overline{A}・A^{\circ} は、計算エンジンが「底が集合か」で共役・度と読み分ける
  [String.raw`\partial V`, '∂V'],
  [String.raw`\overline{V}`, 'conj(V)'],
  [String.raw`V^{\circ}`, 'V^(°)'],
  [String.raw`\overline{z}`, 'conj(z)'],
  [String.raw`\frac{\partial f}{\partial x}`, '@diff(x) f'],
  [String.raw`\partial_x f`, '@diff(x) f'],
  [String.raw`\partial_x^2u(x,t)`, '@diff(x,2) u(x,t)'],
  [String.raw`\partial_{x}^{2}f`, '@diff(x,2) f'],
  // 点での極限の主張 f(x) → L (x → a)
  [String.raw`f(x)\to1\ (x\to0)`, '@lim(x,0) (f(x))=1'],
  [String.raw`f(x)\to\infty\text{ as }x\to0^+`, '@lim(x,0,1) (f(x))=∞'],
  [String.raw`\frac{xy}{x^2+y^2}\to0\ ((x,y)\to(0,0))`, '@mlim((x,y),(0,0)) (((xy)/(x^(2)+y^(2))))=0'],
  [String.raw`a_n\to0\ (n\to\infty)`, '@tends((a_(n)),(0))'],
  [String.raw`\overline{A\cup B}`, '@cl(A∪B)'],
  [String.raw`\overline{\partial A}`, '@cl(∂A)'],
  [String.raw`\overline{A^{\circ}}`, 'conj(A^(°))'],
  [String.raw`\partial\left\{\left(x,y\right)\mid x^2+y^2<1\right\}`, '∂ ⦃(x,y)∣x^(2)+y^(2)<1⦄'],
  [String.raw`\left(x,y\right)\in\partial A`, '(x,y)∈∂A'],
  [String.raw`\operatorname{cl}\left(A\right)\setminus\operatorname{int}\left(A\right)`, '@cl (A)∖ @interior (A)'],
  [String.raw`\operatorname{bd}A\cup\operatorname{ext}A`, '∂ A∪ @ext A'],
  // ベクトルと行列（M6）
  ['A=\\begin{pmatrix}1 & 2\\\\ 3 & 4\\end{pmatrix}', 'A= ⟦1,2;3,4⟧'],
  ['\\begin{bmatrix}\\cos a & -\\sin a\\\\ \\sin a & \\cos a\\end{bmatrix}\\left(\\cos t,2\\sin t\\right)', '⟦cos a,- sin a;sin a,cos a⟧ ( cos t,2 sin t)'],
  ['z=\\begin{vmatrix}x & y\\\\ y & x\\end{vmatrix}', 'z= @det(⟦x,y;y,x⟧)'],
  // 空欄は 0 として読む（大きさを変えている途中）
  ['\\begin{pmatrix}1 & \\placeholder{}\\\\ \\placeholder{} & 1\\end{pmatrix}', '⟦1,0;0,1⟧'],
  ['\\begin{pmatrix}1 & 2\\\\ \\placeholder{} & \\placeholder{}\\end{pmatrix}', '⟦1,2;0,0⟧'],
  ['\\det A+\\operatorname{tr}\\left(A\\right)', '@det A+ @tr (A)'],
  ['A^{T}B^{\\top}C^{\\dagger}', 'A^(T)B^(T)C^(†)'],
  ['\\left\\langle a,b\\right\\rangle+\\left\\Vert a\\right\\Vert+\\lVert b\\rVert', '@dot(a,b) + @norm(a) + @norm(b)'],
  ['\\vec{b}+t\\vec{v}', '{vec_b} +t {vec_v}'],
  ['\\vec{a}\\times\\vec{b}', '{vec_a} × {vec_b}'],
  ['A_{1,2}+\\vec{v}_{2}+w_{2}', 'A_(1,2)+ {vec_v}_2+w_2'],
  ['x_{a}', 'x_(a)'],
  ['\\dim\\ker A', '@dim @ker A'],
  ['\\operatorname{Taylor}\\left(\\sin x,x,0,5\\right)', '@taylor ( sin x,x,0,5)'],
  ['\\operatorname{factor}\\left(x^4-1\\right)', '@factor (x^(4)-1)'],
  ['\\operatorname{jordan}\\left(A\\right)', '@jordan (A)'],
  ['\\operatorname{diagonalize}A', '@diagonalize A'],
  ['\\operatorname{gramschmidt}\\left(\\left(1,1,0\\right),\\left(1,0,1\\right)\\right)', '@gramschmidt ((1,1,0),(1,0,1))'],
  ['\\operatorname{crit}\\left(x^3-3x+y^2\\right)', '@crit (x^(3)-3x+y^(2))'],
  ['\\operatorname{cobweb}\\left(a_1,12\\right)', '@cobweb (a_1,12)'],
  ['\\operatorname{orbit}\\left(a_0,b_0,N\\right)', '@orbit (a_0,b_0,N)'],
  // 脱出時間（文書 3 の F0）
  ['\\operatorname{escape}\\left(z_0,100\\right)', '@escape (z_0,100)'],
  // ニュートン法の図（文書 3 の F3）
  ['\\operatorname{newton}\\left(f,50\\right)', '@newton (f,50)'],
  // 反復の写像で点の群を動かす（文書 3 の F5）
  ['\\operatorname{iterate}\\left(g,40\\right)', '@iterate (g,40)'],
  // 一般化ニュートン法と収束の図（文書 3 の F6）: 緩和係数 a・2 変数の組・converge
  ['\\operatorname{newton}\\left(f,50,0.5\\right)', '@newton (f,50,0.5)'],
  ['\\operatorname{newton}\\left(\\left(X,Y\\right),40\\right)', '@newton ((X,Y),40)'],
  ['\\operatorname{converge}\\left(z_0,100\\right)', '@converge (z_0,100)'],
  // L システム（文書 3 の I0）: lsystem の引数の \text{…} は文字列 "…"（空白は読み飛ばす）。角度の度は ^{\circ}
  [String.raw`\operatorname{lsystem}\left(\text{F},\ \text{F=F+F--F+F},\ 60^{\circ},\ 4\right)`, '@lsystem ("F", "F=F+F--F+F", 60^(°), 4)'],
  [String.raw`\operatorname{lsystem}\left(\text{FX},\text{X = X+YF+, Y=-FX-Y},90^\circ,n\right)`, '@lsystem ("FX","X=X+YF+,Y=-FX-Y",90^(°),n)'],
  [String.raw`\operatorname{lsystem}\left(\text{X},\text{X=F[+X][-X]FX,F=FF},25.7^{\circ},5\right)`, '@lsystem ("X","X=F[+X][-X]FX,F=FF",25.7^(°),5)'],
  // MathLive が文字の代わりに書き出す命令（\textendash・\textbar・\lbrack）
  [String.raw`\operatorname{lsystem}\left(\text{F},\text{F=F\textendash F\textbar\lbrack F\rbrack},60^{\circ},2\right)`, '@lsystem ("F","F=F--F|[F]",60^(°),2)'],
  // IFS（文書 3 の I1）: 写像の関数の名前の並びと、深さ n
  ['\\operatorname{ifs}\\left(f,g,h\\right)', '@ifs (f,g,h)'],
  ['\\operatorname{ifs}\\left(f_1,f_2,f_3,f_4\\right)', '@ifs (f_1,f_2,f_3,f_4)'],
  ['\\operatorname{ifs}\\left(f,g,h,n\\right)', '@ifs (f,g,h,n)'],
  // lsystem の無い行の \text{…} は、今までどおり名前・言葉
  [String.raw`\text{F}+1`, 'F +1'],
  [String.raw`\sin30^{\circ}`, 'sin 30^(°)'],
  // 常微分方程式（M9）
  ["x'=-y,\\ y'=x", "x'=-y, y'=x"],
  ['\\dot{x}=10\\left(y-x\\right)', "x'=10(y-x)"],
  ['\\ddot{x}+x=0', "x''+x=0"],
  ['\\frac{dx}{dt}=-y', '@diff(t) x =-y'],
  ['\\frac{d^{2}y}{dx^{2}}+y=0', '@diff(x,2) y +y=0'],
  ['y^{\\prime}=x-y', "y'=x-y"],
  // 名前に使える文字と、小さな記号（M13）
  ['z=\\alpha x', 'z= {alpha} x'],
  ['\\alpha=1', '{alpha} =1'],
  ['z=\\hat{x}+\\tilde{\\alpha}+\\mathcal{A}+\\mathbb{K}+\\ell', 'z= {hat_x} + {tilde_alpha} + {cal_A} + {vec_K} + {ell}'],
  // ラプラス変換・逆変換（文書 8 の OD1）。括弧が続かない \mathcal{L} は名前のまま
  ['\\mathcal{L}\\left[t^2e^{-3t}\\right]', '@laplace(t)(t^(2)e^(-3t))'],
  ['\\mathcal{L}[\\sin(2t)]', '@laplace(t)(sin (2t))'],
  ['\\mathcal{L}\\left\\{\\cos t\\right\\}', '@laplace(t)(cos t)'],
  ['\\mathcal{L}^{-1}\\left[\\frac{s+1}{s^2+4s+13}\\right]', '@ilaplace(s)(((s+1)/(s^(2)+4s+13)))'],
  ['\\mathcal{L}^{-1}\\left[\\frac{1}{\\left(s+1\\right)^2}\\right]', '@ilaplace(s)(((1)/((s+1)^(2))))'],
  ['z=\\mathcal{L}', 'z= {cal_L}'],
  ['z=\\theta+\\beta+\\delta', 'z= theta + {beta} + {delta}'],
  // ヘヴィサイド関数・デルタ関数（文書 8 の OD1 の続き）。括弧の続かない \delta・斜体の H は文字のまま
  ['y=\\operatorname{H}\\left(x-2\\right)', 'y= heaviside (x-2)'],
  ['y=\\delta\\left(x-2\\right)+\\delta(x)', 'y= dirac (x-2)+ dirac (x)'],
  ['y=\\delta\\cdot\\left(x+1\\right)', 'y= {delta} *(x+1)'],
  ['\\mathcal{L}\\left[\\operatorname{H}\\left(t-2\\right)\\sin\\left(t-2\\right)\\right]', '@laplace(t)(heaviside (t-2) sin (t-2))'],
  ['x\\equiv1\\pmod{3}', 'mod((x)-(1),3)=0'],
  ['x\\equiv y', 'x=y'],
  ['z=x\\bmod 3', 'z=x%%3'],
  ['3\\divides x', '3∣x'],
  ['\\left(x,y,z\\right)\\perp\\left(1,1,1\\right)', '(x,y,z)⟂(1,1,1)'],
  ['\\left(x,y,z\\right)\\parallel\\left(1,1,1\\right)', '(x,y,z)∥(1,1,1)'],
  ['y\\nless x', 'y>=x'],
  ['y\\ngeq x', 'y<x'],
  ['y\\lneq x', 'y<x'],
  ['y=x\\degree', 'y=x*(pi/180)'],
  ['y=50\\%', 'y=50/100'],
  ['z=w^{\\ast}', 'z=w^(∗)'],
  ['z=\\overline{x+iy}+\\bar{y}', 'z= conj(x+iy) + conj(y)'],
  ['z=\\binom{5}{2}', 'z= nCr(5,2)'],
  ['z=\\cfrac{1}{x}', 'z=((1)/(x))'],
  ['z=\\gcd\\left(x,y\\right)+\\operatorname{lcm}\\left(x,y\\right)', 'z= gcd (x,y)+ lcm (x,y)'],
  ['z=\\angle\\left(u,v\\right)', 'z= @angle (u,v)'],
  // 図形の関数と、3 つの点の角（軌跡の L1・L3）
  ['M=\\operatorname{mid}\\left(A,P\\right)', 'M= @mid (A,P)'],
  // 円・2 次曲線との交点（文書 6 の L7）: 曲線は等式で
  [String.raw`Q=\operatorname{meet}\left(x^2+y^2=1,y=t\right)`, 'Q= @meet (x^(2)+y^(2)=1,y=t)'],
  // 軌跡（文書 6 の L2）
  ['\\operatorname{locus}\\left(M,t\\right)', '@locus (M,t)'],
  ['\\operatorname{locus}\\left(M,t,0,\\pi\\right)', '@locus (M,t,0, pi )'],
  // 軌跡の範囲の開区間・実数全体（文書 6 の L5）
  [String.raw`\operatorname{locus}\left(M,t,0<t<\pi\right)`, '@locus (M,t,0<t< pi )'],
  [String.raw`\operatorname{locus}\left(M,t,0\le t<\pi\right)`, '@locus (M,t,0<=t< pi )'],
  [String.raw`\operatorname{locus}\left(M,t,-\infty<t<\infty\right)`, '@locus (M,t,-∞<t<∞)'],
  [String.raw`\operatorname{locus}\left(M,t,t\in\mathbb{R}\right)`, '@locus (M,t,t∈ℝ)'],
  // 包絡線（文書 6 の L6）
  [String.raw`\operatorname{envelope}\left(y=2ax-a^2,a\right)`, '@envelope (y=2ax-a^(2),a)'],
  [String.raw`\operatorname{envelope}\left(x\cos a+y\sin a=1,a,0\le a\le\pi\right)`, '@envelope (x cos a+y sin a=1,a,0<=a<= pi )'],
  ['\\operatorname{apollonius}\\left(5\\right)', '@apollonius (5)'],
  // 3D のフラクタル（文書 3 の I3）
  [String.raw`\operatorname{menger}\left(3\right)`, '@menger (3)'],
  [String.raw`\operatorname{mandelbulb}\left(8,10\right)`, '@mandelbulb (8,10)'],
  // 用意したフラクタル（文書 3 の I2。samples.ts の群「フラクタル」の行を 1 件ずつ）。L システムの 5 つ目の引数は 1 歩の長さ
  [String.raw`\operatorname{lsystem}\left(\text{F--F--F},\ \text{F=F+F--F+F},\ 60^{\circ},\ n,\ 3^{-n}\right)`, '@lsystem ("F--F--F", "F=F+F--F+F", 60^(°), n, 3^(-n))'],
  [String.raw`S_3\left(x,y\right)=\left(\frac{x+\frac{1}{2}}{2},\frac{y+\frac{\sqrt{3}}{2}}{2}\right)`, 'S_3(x,y)=(((x+((1)/(2)))/(2)),((y+((sqrt(3))/(2)))/(2)))'],
  [String.raw`\operatorname{ifs}\left(S_1,S_2,S_3,n\right)`, '@ifs (S_1,S_2,S_3,n)'],
  [String.raw`\operatorname{lsystem}\left(\text{F},\ \text{F=G-F-G,G=F+G+F},\ 60^{\circ}\cdot\left(-1\right)^n,\ n,\ 2^{-n}\right)`, '@lsystem ("F", "F=G-F-G,G=F+G+F", 60^(°)*(-1)^(n), n, 2^(-n))'],
  [String.raw`\operatorname{ifs}\left(a_1,a_2,a_3,a_4,a_5,a_6,a_7,a_8,n\right)`, '@ifs (a_1,a_2,a_3,a_4,a_5,a_6,a_7,a_8,n)'],
  [String.raw`k_2\left(x\right)=\frac{x}{3}+\frac{2}{3}`, 'k_2(x)=((x)/(3))+((2)/(3))'],
  [String.raw`\operatorname{lsystem}\left(\text{FX},\ \text{X=X+YF+,Y=-FX-Y},\ 90^{\circ},\ n,\ 2^{-\frac{n}{2}}\right)`, '@lsystem ("FX", "X=X+YF+,Y=-FX-Y", 90^(°), n, 2^(-((n)/(2))))'],
  [String.raw`\operatorname{lsystem}\left(\text{A},\ \text{A=+BF-AFA-FB+,B=-AF+BFB+FA-},\ 90^{\circ},\ n,\ 2^{-n}\right)`, '@lsystem ("A", "A=+BF-AFA-FB+,B=-AF+BFB+FA-", 90^(°), n, 2^(-n))'],
  [String.raw`f_4\left(x,y\right)=\left(-0.15x+0.28y,0.26x+0.24y+0.44\right)`, 'f_4(x,y)=(-0.15x+0.28y,0.26x+0.24y+0.44)'],
  [String.raw`\operatorname{escape}\left(z_0,N\right)`, '@escape (z_0,N)'],
  ['c=-0.8+0.156i', 'c=-0.8+0.156i'],
  ['z_{n+1}=z_n^2+c', 'z_(n+1)=z_(n)^(2)+c'],
  [String.raw`\operatorname{escape}\left(z_0,300\right)`, '@escape (z_0,300)'],
  [String.raw`\operatorname{newton}\left(f,N\right)`, '@newton (f,N)'],
  [String.raw`\operatorname{newton}\left(f,20\right)`, '@newton (f,20)'],
  [String.raw`\operatorname{newton}\left(f,100,a\right)`, '@newton (f,100,a)'],
  [String.raw`\operatorname{newton}\left(\left(X,Y\right),40\right)`, '@newton ((X,Y),40)'],
  [String.raw`q_{n+1}=q_n-\frac{q_n^3-1}{3q_n^2}-0.4`, 'q_(n+1)=q_(n)-((q_(n)^(3)-1)/(3q_(n)^(2)))-0.4'],
  [String.raw`s_{n+1}=s_n-\frac{f\left(s_n\right)\left(s_n-s_{n-1}\right)}{f\left(s_n\right)-f\left(s_{n-1}\right)}`, 's_(n+1)=s_(n)-((f(s_(n))(s_(n)-s_(n-1)))/(f(s_(n))-f(s_(n-1))))'],
  [String.raw`v_{n+1}=-2\left|u_nv_n\right|+y`, 'v_(n+1)=-2 abs(u_(n)v_(n))+y'],
  [String.raw`\operatorname{escape}\left(u_0,v_0,200\right)`, '@escape (u_0,v_0,200)'],
  [String.raw`\operatorname{escape}\left(z_0,500\right)`, '@escape (z_0,500)'],
  [String.raw`\operatorname{ifs}\left(S_1,S_2,S_3\right)`, '@ifs (S_1,S_2,S_3)'],
  [String.raw`\operatorname{menger}\left(n\right)`, '@menger (n)'],
  [String.raw`\operatorname{mandelbulb}\left(p,10\right)`, '@mandelbulb (p,10)'],
  // 双曲幾何（文書 3 の Y0）
  [String.raw`\operatorname{hline}\left(p,q\right)`, '@hline (p,q)'],
  [String.raw`\operatorname{hseg}\left(0,0.5i\right)`, '@hseg (0,0.5i)'],
  [String.raw`\operatorname{hpolygon}\left(p_1,p_2,p_3\right)`, '@hpolygon (p_1,p_2,p_3)'],
  [String.raw`\operatorname{hcircle}\left(c,r\right)`, '@hcircle (c,r)'],
  [String.raw`\operatorname{hdist}\left(0,0.5\right)`, '@hdist (0,0.5)'],
  [String.raw`\operatorname{hangle}\left(a,b,c\right)+\operatorname{hangle}\left(b,c,a\right)`, '@hangle (a,b,c)+ @hangle (b,c,a)'],
  // 敷き詰め（文書 3 の Y1）
  [String.raw`\operatorname{tiling}\left(7,3\right)`, '@tiling (7,3)'],
  [String.raw`\operatorname{tiling}\left(p,q,a\right)`, '@tiling (p,q,a)'],
  ['\\operatorname{weierstrass}\\left(1,z\\right)', '@weierstrass (1,z)'],
  ['\\operatorname{fourier}\\left(f,10\\right)', '@fourier (f,10)'],
  ['\\operatorname{epicycles}\\left(P_1,N,\\tau\\right)', '@epicycles (P_1,N, tau )'],
  ['y=\\operatorname{fourier}\\left(x^2,N,2\\pi\\right)', 'y= @fourier (x^(2),N,2 pi )'],
  // 辺の貼り合わせ（文書 1 の U1）: 文字コード、逆向き（^{-1}・'）は負
  ['\\operatorname{surface}\\left(aba^{-1}b^{-1}\\right)', '@surface(97,98,-97,-98)'],
  ["\\operatorname{surface}\\left(a\\,b\\,a'\\,b^{-1}\\right)", '@surface(97,98,-97,-98)'],
  ['\\operatorname{surface}(abab)', '@surface(97,98,97,98)'],
  // 管・絡み数（文書 1 の U3）
  ['\\operatorname{tube}\\left(\\left(\\cos t,\\sin t,0\\right),0.3\\right)', '@tube (( cos t, sin t,0),0.3)'],
  ['\\operatorname{lk}\\left(\\left(\\cos t,\\sin t,0\\right),\\left(1+\\cos t,0,\\sin t\\right)\\right)', '@lk (( cos t, sin t,0),(1+ cos t,0, sin t))'],
  ['H=\\operatorname{foot}\\left(P,A,B\\right)+\\operatorname{rotate}\\left(P,A,\\theta\\right)', 'H= @foot (P,A,B)+ @rotate (P,A, theta )'],
  ['\\left\\{P\\mid\\left|P-A\\right|=2\\left|P-B\\right|\\right\\}', '⦃P∣abs(P-A)=2 abs(P-B)⦄'],
  ['\\left\\{P\\mid\\angle APB=\\frac{\\pi}{2}\\right\\}', '⦃P∣@angle(A,P,B) =((pi)/(2))⦄'],
  ['z=\\boxed{x}+\\underbrace{y}_{a}+\\overbrace{x}^{b}', 'z=(x)+(y)+(x)'],
  ['z=x\\star y\\bullet x\\centerdot y', 'z=x⋆y•x*y'],
  ['z=\\Re x+\\Im y', 'z= Re x+ Im y'],
  // ∃・∀・添字つきの max（M12）
  ['\\exists a\\in\\left[0,1\\right],x^2+y^2+\\left(z-a\\right)^2=1', '@exists(a,0,1) x^(2)+y^(2)+(z-a)^(2)=1'],
  ['\\forall a\\in\\left[-1,1\\right],z\\ge ax', '@forall(a,-1,1) z>=ax'],
  ['z=\\max_{t\\in\\left[0,1\\right]}\\sin\\left(xt\\right)y', 'z= @max(t,0,1) sin (xt)y'],
  ['z=\\inf_{t\\in\\left[0,1\\right]}tx', 'z= @min(t,0,1) tx'],
  // 場合分け（M2）
  ['f\\left(x\\right)=\\begin{cases}x^2 & x<0\\\\ x & \\text{otherwise}\\end{cases}', 'f(x)= @cases(x^(2), x<0; x)'],
  ['\\begin{cases}1 & \\text{if } 0\\le x<1\\\\ 0 & x\\ge1\\\\ -1\\end{cases}', '@cases(1, 0<=x<1; 0, x>=1; -1)'],
  // 差分（前進 Δ・後退 ∇・中心 δ）
  ['y=\\Delta_{x}x^2', 'y= @fdiff(x) x^(2)'],
  ['y=\\nabla_{x,0.5}x^2', 'y= @bdiff(x,0.5) x^(2)'],
  ['y=\\delta_{x}^{2}x^3', 'y= @cdiff(x,1,2) x^(3)'],
  ['y=\\Delta_{x,\\frac{x}{10}}x^2', 'y= @fdiff(x,((x)/(10))) x^(2)'],
  ['y=\\Delta^{2}_{x,h}f\\left(x\\right)', 'y= @fdiff(x,h,2) f(x)'],
  // 定積分（M5）
  ['y=\\int_{0}^{x}e^{-t^{2}}\\,dt', 'y= @int(t,0,x)(e^(-t^(2)))'],
  ['\\int_0^1t\\,dt+1', '@int(t,0,1)(t) +1'],
  ['\\int_{0}^{\\infty}e^{-t}\\mathrm{d}t', '@int(t,0,∞)(e^(-t))'],
  ['\\int_{-\\infty}^{\\infty}\\frac{1}{1+u^2}du', '@int(u,-∞,∞)(((1)/(1+u^(2))))'],
  // 不定積分・重積分
  ['y=\\int x^2\\,dx', 'y= @int(x)(x^(2))'],
  ['\\int_0^1\\int_0^x xy\\,dy\\,dx', '@int(x,0,1)(@int(y,0,x)(xy))'],
  ['\\iint_{\\left\\{\\left(x,y\\right)\\mid0\\le x\\le1,0\\le y\\le x\\right\\}}xy\\,dA', '@intset((x,y),0<=x<=1,0<=y<=x; {d_A})(xy)'],
  ['\\iint_{\\left[0,1\\right]\\times\\left[0,2\\right]}xy\\,dx\\,dy', '@intset((x,y),0<=x<=1,0<=y<=2; {d_x},{d_y})(xy)'],
  // 積む順を替えても、範囲の座標は入れ替わらない（前は dy dx で (y,x) になり、値が違った）
  ['\\iint_{\\left[0,1\\right]\\times\\left[0,2\\right]}xy\\,dy\\,dx', '@intset((x,y),0<=x<=1,0<=y<=2; {d_y},{d_x})(xy)'],
  ['\\iint_{\\left[0,1\\right]\\times\\left[0,2\\right]}u\\,dv\\,du', '@intset((u,v),0<=u<=1,0<=v<=2; {d_v},{d_u})(u)'],
  ['\\iiint_{\\left\\{\\left(x,y,z\\right)\\mid0\\le x\\le1,0\\le y\\le1,0\\le z\\le1\\right\\}}1\\,dV', '@intset((x,y,z),0<=x<=1,0<=y<=1,0<=z<=1; {d_V})(1)'],
  // ベクトル場の演算子・外積・線積分・面積分
  ['z=\\nabla\\cdot\\left(x^2,y^2,0\\right)', 'z= @div (x^(2),y^(2),0)'],
  ['z=\\nabla\\times\\left(-y,x\\right)', 'z= @rot (-y,x)'],
  ['z=\\nabla^{2}x^2y', 'z= @lap x^(2)y'],
  ['\\nabla f', '@grad f'],
  ['z=\\Delta\\left(x^2y\\right)', 'z= @lap (x^(2)y)'],
  ['\\operatorname{div}F', '@div F'],
  ['\\left(1,2,3\\right)\\times\\left(4,5,6\\right)', '(1,2,3)×(4,5,6)'],
  ['\\oint_{\\left\\{\\left(\\cos t,\\sin t\\right)\\mid0\\le t\\le2\\pi\\right\\}}\\left(-y,x\\right)\\cdot d\\mathbf{r}', '@intset(( cos t, sin t),0<=t<=2 pi; {vec},{d_r})((-y,x))'],
  ['\\int_{\\left\\{\\left(\\cos t,\\sin t\\right)\\mid0\\le t\\le2\\pi\\right\\}}x^2\\,ds', '@intset(( cos t, sin t),0<=t<=2 pi; {d_s})(x^(2))'],
  // 集合と論理（M11）
  ['\\left\\{\\left(x,y,z\\right)\\mid x^2+y^2<1,0\\le z\\le2\\right\\}', '⦃(x,y,z)∣x^(2)+y^(2)<1,0<=z<=2⦄'],
  ['x^2+y^2+z^2\\le4\\land\\neg\\left(z>1\\right)', 'x^(2)+y^(2)+z^(2)<=4∧¬(z>1)'],
  ['A\\cup B\\setminus C', 'A∪B∖C'],
  ['A\\triangle B', 'A△B'],
  ['A^{c}\\cap B^{\\complement}', 'A^(c)∩Bᶜ'],
  // 括弧の中に集合の演算があれば、肩の c は補集合。数の c 乗は、そのまま
  ['\\left(A\\cup B\\right)^{c}', '(A∪B)ᶜ'],
  ['x\\in(A\\setminus B)^c\\cap C', 'x∈(A∖B)ᶜ∩C'],
  ['(a+b)^c', '(a+b)^(c)'],
  // 1 要素の集合が先に来ても（∪ の右と同じ）。+ の隣は小数部分のまま
  ['\\{1\\}\\cup A', '⦃1⦄∪A'],
  ['(\\left\\{x\\right\\}\\setminus A)', '(⦃x⦄∖A)'],
  ['\\{x\\}+1', '@fracpart(x) +1'],
  // 範囲の波括弧の付いた関数の定義は、場合分けの定義
  ['f(x)=x^2\\{x>0\\}', 'f(x)= @cases(x^(2),x>0)'],
  ['g(x,y)=x+y\\left\\{x>0\\right\\}\\left\\{y<2\\right\\}', 'g(x,y)= @cases(x+y,(x>0)∧(y<2))'],
  ['p(s)=(s,s^2)\\{0<s<2\\}', 'p(s)= (@cases(s,0<s<2),@cases(s^(2),0<s<2))'],
  ['y=x^2\\{x>0\\}', 'y=x^(2), x>0'],
  ['x<0\\oplus y<0', 'x<0⊕y<0'],
  ['x<0\\veebar y<0', 'x<0⊕y<0'],
  ['x<0\\barwedge y<0', 'x<0⊼y<0'],
  ['x<0\\downarrow y<0', 'x<0⊽y<0'],
  ['x\\in\\left[0,1\\right)', 'x∈[0,1)'],
  ['x\\in\\left(0,1\\right]', 'x∈(0,1]'],
  ['\\left(x,y,z\\right)\\in\\left[0,1\\right]\\times\\left[0,2\\right]\\times\\left[0,1\\right]', '(x,y,z)∈[0,1]×[0,2]×[0,1]'],
  ['x\\in\\mathbb{Z}', 'x∈ℤ'],
  ['x\\notin\\mathbb{N}', 'x∉ℕ'],
  ['x\\ne0', 'x≠0'],
  ['\\emptyset\\lor\\top', '∅∨⊤'],
  ['S=\\left\\{\\left(x,y\\right)\\mid x^2+y^2<1\\right\\}', 'S= ⦃(x,y)∣x^(2)+y^(2)<1⦄'],
  // 縦線を消して | で打ち直したもの（\mid ではなく裸の |）も、区切りとして読む。絶対値の組はそのまま
  ['\\left\\{\\left(x,y\\right)|x<1\\right\\}', '⦃(x,y)∣x<1⦄'],
  ['\\left\\{\\left(x,y\\right)|\\left|x\\right|<1\\right\\}', '⦃(x,y)∣abs(x)<1⦄'],
  ['\\left\\{\\left(x,y\\right)\\mid\\left|x\\right|+\\left|y\\right|<1\\right\\}', '⦃(x,y)∣abs(x)+ abs(y)<1⦄'],
  ['\\left\\{x+1\\right\\}', '(x+1)'],
  // 集合の上の総和・総積、有限集合、⋃・⋂
  ['\\sum_{n\\in\\left\\{1,4,9\\right\\}}n', '@sumset(n; n∈⦃1,4,9⦄) n'],
  ['\\sum_{1\\le n\\le10,\\ \\operatorname{mod}\\left(n,2\\right)=1}n', '@sumset(n; 1<=n<=10, mod (n,2)=1) n'],
  ['\\sum_{d\\mid12}d', '@sumset(d; d∣12) d'],
  ['\\prod_{\\left(m,n\\right)\\in\\left[1,3\\right]\\times\\left[1,3\\right]}mn', '@prodset((m,n); (m,n)∈[1,3]×[1,3]) mn'],
  ['\\bigcup_{k=1}^{3}\\left\\{\\left(x,y\\right)\\mid x<k\\right\\}', '@bigcup(k; 1<=k<=3) ⦃(x,y)∣x<k⦄'],
  ['\\bigcap_{k\\in\\left\\{0,1\\right\\}}A', '@bigcap(k; k∈⦃0,1⦄) A'],
  // 素数と \substack（文書 19 の EL14・D22）: 素数の言葉と \mathbb{P} は isprime(p)=1、添字の文字だけは ⊤（p の慣習は計算エンジン）
  [String.raw`\prod_{p\ \text{素数}}\frac{1}{1-p^{-s}}`, '@prodset(p; isprime (p)=1) ((1)/(1-p^(-s)))'],
  [String.raw`\sum_{p\le100,\ p\text{ prime}}p`, '@sumset(p; p<=100, isprime (p)=1) p'],
  [String.raw`\prod_{p\in\mathbb P}p`, '@prodset(p; isprime (p)=1) p'],
  [String.raw`\prod_{p\le x}p`, '@prodset(p; p<=x) p'],
  [String.raw`\prod_{p\mid n}\left(1-\frac{1}{p}\right)`, '@prodset(p; p∣n) (1-((1)/(p)))'],
  [String.raw`\sum_p\frac{1}{p}`, '@sumset(p; ⊤) ((1)/(p))'],
  [String.raw`\bigcup_{p}A`, '@bigcup(p; ⊤) A'],
  [String.raw`\sum_{\substack{1\le n\le10\\ \operatorname{mod}(n,2)=1}}n`, '@sumset(n; 1<=n<=10, mod (n,2)=1) n'],
  // \substack の無い改行・上下に端を書いた max と、−∞ からの ⋃（bg1）
  [String.raw`\sum_{k=1\\k\ne2}^{4}k`, '@sumset(k; 1<=k<=4,k≠2) k'],
  [String.raw`\prod_{1\le j\le5\\j\ne3}j`, '@prodset(j; 1<=j<=5,j≠3) j'],
  [String.raw`\max_{k=1}^{x}k`, '@max(k∈ℤ∩[1,x]) k'],
  [String.raw`\max^{x}_{k=1}k`, '@max(k∈ℤ∩[1,x]) k'],
  [String.raw`\min_{j=0}^{\infty}j^2`, '@min(j∈ℤ∩[0,∞)) j^(2)'],
  [String.raw`\max_{0\le t\le2}t`, '@max(t,0,2) t'],
  [String.raw`\bigcup_{k=-\infty}^{\infty}\left[2k,2k+1\right]`, '⦃x∣@bigcup(k; k∈ℤ) (2k<=x<=2k+1)⦄'],
  [String.raw`\bigcup_{k=-\infty}^{3}\left[2k,2k+1\right]`, '⦃x∣@bigcup(k; k∈ℤ,k<=3) (2k<=x<=2k+1)⦄'],
  [String.raw`\bigcup_{k=1\\k\ne2}^{4}\left[2k,2k+1\right]`, '⦃x∣@bigcup(k; 1<=k<=4,k≠2) (2k<=x<=2k+1)⦄'],
  // \mathbb{P} が素数の集合なのは Σ・Π・⋃・⋂ の下だけ（ほかは今のまま太字の P）
  [String.raw`p\in\mathbb{P}`, 'p∈ {vec_P}'],
  ['x\\in\\left\\{1,2,3\\right\\}', 'x∈⦃1,2,3⦄'],
  // 集合の演算の後の波括弧も有限集合（点を除く・足す。文書 11 の PT5。前は ∖((1,1)) で誤りになった）
  [String.raw`\left\{\left(x,y\right)\mid\left|x\right|\le1,\left|y\right|\le1\right\}\setminus\left\{\left(1,1\right)\right\}`, '⦃(x,y)∣abs(x)<=1, abs(y)<=1⦄ ∖⦃(1,1)⦄'],
  [String.raw`A\setminus\{(0,0)\}`, 'A∖⦃(0,0)⦄'],
  [String.raw`A\cup\left\{\left(1,1\right),\left(2,2\right)\right\}`, 'A∪⦃(1,1),(2,2)⦄'],
  [String.raw`\left[0,1\right]\cap\left\{0.5\right\}`, '[0,1]∩⦃0.5⦄'],
  [String.raw`\left\{\left(x,y\right)\mid\left|x\right|\le1,\ \left|y\right|\le1,\ \left(x,y\right)\ne\left(1,1\right)\right\}`, '⦃(x,y)∣abs(x)<=1, abs(y)<=1, (x,y)≠(1,1)⦄'],
  // 微分（M3）
  ['\\frac{d}{dx}\\sin\\left(x\\right)', '@diff(x) sin (x)'],
  ['z=\\frac{\\partial}{\\partial x}\\sin\\left(xy\\right)', 'z= @diff(x) sin (xy)'],
  ['\\frac{d^{2}}{dx^{2}}e^{-x^2}', '@diff(x,2) e^(-x^(2))'],
  ['\\frac{\\partial^{2}}{\\partial x\\partial y}xy', '@diff(x) @diff(y) xy'],
  ['\\frac{\\mathrm{d}f}{\\mathrm{d}x}', '@diff(x) f'],
  ["y=f^{\\prime}\\left(x\\right)", "y=f'(x)"],
  ["y=f''\\left(x\\right)", "y=f''(x)"],
  ['\\frac{d}{2}', '((d)/(2))'],
  // 方向微分（文書 2 の W0・D5）: 下付きが太字・矢印・組のときだけ。関数 + 括弧の引数は点での値（@at）
  [String.raw`D_{\left(1,1\right)}\left(x^2y\right)`, '@ddir((1,1)) (x^(2)y)'],
  [String.raw`D_{\mathbf{u}}f\left(1,2\right)`, '@at(@ddir({vec_u}) f,x,1,y,2)'],
  [String.raw`D_{\left(1,1,1\right)}f\left(1,2,3\right)`, '@at(@ddir((1,1,1)) f,x,1,y,2,z,3)'],
  [String.raw`D_{\vec{u}}f`, '@ddir({vec_u}) f'],
  [String.raw`D_{\vec u}\,f\left(a,b\right)`, '@at(@ddir({vec_u}) f,x,a,y,b)'],
  [String.raw`D_{\boldsymbol{v}}\sin\left(xy\right)`, '@ddir({vec_v}) sin (xy)'],
  [String.raw`z=D_{\left(0,0\right)}f`, 'z= @ddir((0,0)) f'],
  [String.raw`2D_{(1,2)}g(x,y)+1`, '2 @at(@ddir((1,2)) g,x,x,y,y) +1'],
  // 数列の項 D_n・D_{u}・D_{n+1}・行列の成分 D_{1,2} は今のまま
  [String.raw`D_{n}=\frac{1}{n}`, 'D_(n)=((1)/(n))'],
  [String.raw`D_n+D_{u}`, 'D_(n)+D_(u)'],
  [String.raw`D_{n+1}=D_n+1`, 'D_(n+1)=D_(n)+1'],
  [String.raw`D_{1,2}`, 'D_(1,2)'],
  [String.raw`D_{\left(n\right)}`, 'D_((n))'],
  // 座標の名前（座標系。計画 S38）
  ['r=\\cos\\left(2\\theta\\right)', 'r= cos (2 theta )'],
  ['\\rho\\sin\\varphi+\\vartheta', 'rho sin phi + theta'],
  ['\\frac{x^{2}+1}{y}', '((x^(2)+1)/(y))'],
  ['\\sin\\left(x\\right)\\cdot y', 'sin (x)*y'],
  ['\\operatorname{nCr}\\left(5,2\\right)', 'nCr (5,2)'],
  ['\\operatorname{totient}\\left(36\\right)+\\operatorname{modinv}\\left(3,7\\right)', 'totient (36)+ modinv (3,7)'],
  ['\\left|x\\right|', 'abs(x)'],
  ['|x|+|y|', 'abs(x)+ abs(y)'],
  ['\\sqrt{x+1}', 'sqrt(x+1)'],
  // n 乗根は実数の根 surd(x, n)（#165）。x^{1/3} は主値の累乗のまま
  ['\\sqrt[3]{x}', 'surd(x,3)'],
  ['\\sqrt[3]{-8}', 'surd(-8,3)'],
  ['\\sqrt[n]{x+1}', 'surd(x+1,n)'],
  ['x^{1/3}', 'x^(1/3)'],
  ['\\operatorname{cbrt}\\left(x\\right)', 'cbrt (x)'],
  ['2\\pi', '2 pi'],
  ['e^{-x^2}', 'e^(-x^(2))'],
  ['\\sin^{2}x', 'sin ^(2)x'],
  ['x!', 'x!'],
  ['\\Gamma\\left(x+\\imaginaryI y\\right)', 'gamma (x+iy)'],
  ['floor\\left(x\\right)', 'floor(x)'],
  ['\\lfloor x\\rfloor', 'floor(x)'],
  // 最も近い整数（前は床と読んでいた）
  ['\\lfloor x\\rceil', 'floor(x+((1)/(2)))'],
  ['\\left\\lfloor \\lfloor x\\rfloor+\\frac{y}{3}\\right\\rceil', 'floor( floor(x)+((y)/(3))+((1)/(2)))'],
  ['z=\\exponentialE^{x}', 'z=e^(x)'],
  ['x^2+y^2+z^2=4', 'x^(2)+y^(2)+z^(2)=4'],
  // 添字（文字の後ろの数字。入力欄では w2 と打つと w_2 になる）: 多変数の媒介変数表示
  ['\\left(t_1,t_2,t_3,t_{10}\\right)', '(t_1,t_2,t_3,t_10)'],
  // 文書 16 の AC0: 外側の境界のテスト（core/tests/apparent_contour.rs）が使う文字列と同じ
  ['\\left(t_1,t_2,t_3,t_4\\right)', '(t_1,t_2,t_3,t_4)'],
  ['\\left(t_3\\cos t_1,t_3\\sin t_1,t_4\\cos t_2,t_4\\sin t_2\\right)', '(t_3 cos t_1,t_3 sin t_1,t_4 cos t_2,t_4 sin t_2)'],
  ['\\left(t_1,t_2,t_3^2\\right)', '(t_1,t_2,t_3^(2))'],
  ['w_2^2+a_1', 'w_2^(2)+a_1'],
  // 名前に数字を含む関数・長い関数名
  ['\\operatorname{hyp2F1}\\left(1,1,2,x\\right)', 'hyp2F1 (1,1,2,x)'],
  ['x\\operatorname{\\mathrm{sinc}}\\left(x\\right)', 'x sinc (x)'],
  // 数式キーボードの関数キーで入れると、名前の中に \mathrm が入れ子になる
  ['z=\\operatorname{\\mathrm{Im}}\\left(xyi\\right)', 'z= Im (xyi)'],
  ['\\operatorname{\\mathrm{nCr}}\\left(5,2\\right)', 'nCr (5,2)'],
  ['\\operatorname{\\mathrm{floor}}\\left(x\\right)', 'floor (x)'],
  ['\\operatorname{\\mathrm I m}\\left(x\\right)', 'Im (x)'],
  // 特殊関数
  ['\\zeta\\left(s\\right)', 'zeta (s)'],
  ['\\psi\\left(x\\right)+\\cot x', 'psi (x)+ cot x'],
  // リスト
  ['\\left(t,\\left[-1,1\\right],0\\right)', '(t,[-1,1],0)'],
  ['2[1,3]', '2[1,3]'],
  // キーボードで [ を打ったときの書き方
  ['z=\\left\\lbrack1,2\\right\\rbrack x', 'z=[1,2]x'],
  ['\\left(t,\\left\\lbrack-1,1\\right\\rbrack,0\\right)', '(t,[-1,1],0)'],
  // ふつうの LaTeX の関数命令
  ['\\max\\left(\\left|x\\right|,\\left|w\\right|\\right)=1', 'max ( abs(x), abs(w))=1'],
  ['\\min\\left(x,y\\right)+\\Re\\left(z\\right)', 'min (x,y)+ Re (z)'],
  // 添字（4次元目以降の座標 w₂ や、媒介変数 t₁）
  ['w_{2}+w_3', 'w_2+w_3'],
  ['\\left(t_1,t_{2}\\right)', '(t_1,t_2)'],
]
for (const [input, want] of cases) check(input, latexToText(input), want)

// 点の書き方の揺れ（文書 19 の EL1・D1）: 14 通りがどれも同じ …。\cdot\cdots は \cdot の無い形と同じ（細かい所は latexEllipsis.test.ts）
for (const dots of [
  String.raw`\cdots`, String.raw`\ldots`, String.raw`\dots`, String.raw`\dotsc`, String.raw`\dotsb`, String.raw`\dotsm`, String.raw`\dotso`,
  String.raw`\dotsi`, String.raw`\ddots`, String.raw`\mathellipsis`, '...', '…', '⋯', '⋱',
]) {
  let got: string
  try {
    got = latexToText(String.raw`1+2+${dots}+n`)
  } catch (e) {
    got = (e as Error).message
  }
  check(`D1 ${dots}`, got, '1+2+…+n')
}
check('D1 \\cdot\\cdots', latexToText(String.raw`1\cdot2\cdot\cdots\cdot n`), latexToText(String.raw`1\cdot2\cdots\cdot n`))

// 変換できないものはエラーになる
// 数字でない添字 x_{a} は、計算エンジンへ x_(a) の形で渡す（行列の成分・数列の項。M6・M10）
for (const input of ['2_{1}', '\\frac{1}']) {
  let threw = false
  try {
    latexToText(input)
  } catch {
    threw = true
  }
  check(`${input} はエラー`, threw, true)
}

// 連立方程式・不等式（実際の出力の空白は、計算エンジンの読み方に影響しない）
const squash = (t: string) => t.replace(/\s+/g, '')
for (const [input, want] of [
  ['x\\le y\\le z', 'x<=y<=z'],
  ['x^2+y^2+z^2<4', 'x^(2)+y^(2)+z^(2)<4'],
  ['y=x,z=0', 'y=x,z=0'],
  ['\\left(\\cos t,\\sin t,t\\right),z\\ge0', '(cost,sint,t),z>=0'],
  ['0\\leq z\\lt\\sin x', '0<=z<sinx'],
  ['x\\gt y\\geqslant 1', 'x>y>=1'],
  ['x\\leqq y\\geqq z', 'x<=y>=z'],
]) {
  check(input, squash(latexToText(input)), want)
}

// 組の分割・結合
check('split', splitTuple('\\left(\\cos t,\\sin t,\\frac{t}{4}\\right)'), ['\\cos t', '\\sin t', '\\frac{t}{4}'])
// 集合と演算の組（代数）は、座標の欄に分けない。点は、大文字の名前・打っている途中の符号でも分ける
for (const l of ['\\left(\\mathbb{R},\\star\\right)', '\\left(\\mathbb{R}\\setminus\\left\\{-1\\right\\},\\star\\right)', '(\\mathbb Z,+)', '\\left(\\mathbb{Z},+,\\cdot\\right)', '\\left(\\left\\{0,1\\right\\},\\oplus\\right)', '\\left(G,\\star\\right)', '\\left(X,\\le\\right)', '\\left(G,\\star_G\\right)'])
  check(`代数の組 ${l}`, pointComponents(l), null)
check('位相の空間', pointComponents('\\left(X,T\\right)', (n) => n === 'T'), null)
for (const l of ['\\left(X,Y\\right)', '\\left(1,-\\right)', '\\left(x,+\\right)', '\\left(X_t,Y_t\\right)', '\\left(N,f\\left(N\\right)\\right)', '\\left(2\\times3,4\\right)', '\\left(\\cos t,\\sin t\\right)', '\\left(\\left|x\\right|,1\\right)'])
  check(`点の組 ${l}`, pointComponents(l)?.length, 2)
check('split 括弧の掛け算は組ではない', splitTuple('\\left(x+1\\right)\\left(y+1\\right)'), null)
check('split 入れ子のカンマ', splitTuple('\\left(\\operatorname{max}\\left(t,1\\right),2\\right)'), [
  '\\operatorname{max}\\left(t,1\\right)',
  '2',
])
// 裸の床・天井の括弧を \left … \right の形に直す
check('fence floor', fenceBareDelimiters('z=\\lfloor x\\rfloor'), 'z=\\left\\lfloor x\\right\\rfloor')
check('fence 入れ子', fenceBareDelimiters('\\lceil \\lfloor x\\rfloor /2\\rceil'), '\\left\\lceil \\left\\lfloor x\\right\\rfloor /2\\right\\rceil')
for (const [from, to] of [
  // MathLive が内側の括弧を捨てる、関数の後ろの入れ子の丸括弧
  ['y=\\tanh(2(x-s))', 'y=\\tanh\\left(2(x-s)\\right)'],
  ['\\sin(x(x+1)+2)', '\\sin\\left(x(x+1)+2\\right)'],
  ['\\sin(2\\left(x-s\\right))', '\\sin\\left(2\\left(x-s\\right)\\right)'],
  ['\\sin(\\cos(\\sin(x)))', '\\sin\\left(\\cos\\left(\\sin(x)\\right)\\right)'],
  ['\\sin(\\frac{(x+1)}{2})', '\\sin\\left(\\frac{(x+1)}{2}\\right)'],
  ['\\left(2(x(y+1))\\right)', '\\left(2\\left(x(y+1)\\right)\\right)'],
  // そのまま
  ['\\sin(x)+\\cos(x)', '\\sin(x)+\\cos(x)'],
  ['\\left(\\cos t,\\sin t\\right)', '\\left(\\cos t,\\sin t\\right)'],
  ['f((0,1])', 'f((0,1])'],
  ['\\sin(2(x', '\\sin(2(x'],
  ['\\sqrt[3]{(x+1)}(2)', '\\sqrt[3]{(x+1)}(2)'],
]) {
  check(`fence 入れ子の丸括弧 ${from}`, fenceBareDelimiters(from), to)
  if (from.split('(').length === from.split(')').length) check(`fence 計算の文は同じ ${from}`, latexToText(fenceBareDelimiters(from)), latexToText(from))
}
check('fence 分数の中', fenceBareDelimiters('z=\\frac{\\lfloor x\\rfloor}{2}'), 'z=\\frac{\\left\\lfloor x\\right\\rfloor}{2}')
check('fence 済みはそのまま', fenceBareDelimiters('\\left\\lfloor x\\right\\rfloor'), '\\left\\lfloor x\\right\\rfloor')
check('fence 対にならない', fenceBareDelimiters('\\lfloor x\\rceil'), '\\lfloor x\\rceil')
check('fence { } をまたがない', fenceBareDelimiters('\\frac{\\lfloor x}{y\\rfloor}'), '\\frac{\\lfloor x}{y\\rfloor}')
check('fence 変換結果は同じ', latexToText(fenceBareDelimiters('z=\\lfloor x\\rfloor+1')), latexToText('z=\\lfloor x\\rfloor+1'))
check('join', joinTuple(['a', 'b']), '\\left(a,b\\right)')

// 名前で書いた積分の範囲（∬_D の D。範囲は別の欄に書く）
setRegions({
  D: '\\left\\{\\left(x,y\\right)\\mid0\\le x\\le1,0\\le y\\le x\\right\\}',
  C: '\\left\\{\\left(\\cos t,\\sin t\\right)|0\\le t\\le2\\pi\\right\\}',
  '\\Omega': '\\left[0,1\\right]\\times\\left[0,2\\right]',
  E: '',
})
check('∬_D', latexToText('\\iint_{D}xy\\,dA'), '@intset((x,y),0<=x<=1,0<=y<=x; {d_A})(xy)')
check('∬_D（括弧なし）', latexToText('\\iint_Dxy\\,dA'), '@intset((x,y),0<=x<=1,0<=y<=x; {d_A})(xy)')
check('∮_C F·dr', latexToText('\\oint_{C}\\left(-y,x\\right)\\cdot d\\mathbf{r}'), '@intset(( cos t, sin t),0<=t<=2 pi; {vec},{d_r})((-y,x))')
check('∫_Ω dx dy', latexToText('\\int_{\\Omega}xy\\,dx\\,dy'), '@intset((x,y),0<=x<=1,0<=y<=2; {d_x},{d_y})(xy)')
check('定積分はそのまま', latexToText('\\int_{a}^{b}t\\,dt'), '@int(t,a,b)(t)')
// 欄が空の名前は、シートの行で定義した集合として計算エンジンに渡す（AB2c。定義も無ければ計算エンジンが「欄に書くか、行で定義して」と言う）
for (const name of ['E', 'G']) check(`範囲 ${name} が空`, latexToText(`\\iint_{${name}}xy\\,dA`), `@intset((x,y),(x,y)∈${name}; {d_A})(xy)`)
check(
  '使っている範囲',
  regionsUsed('\\iint_{D}x\\,dA+\\int_{C}x\\,ds+\\iiint_{V}1\\,dV+\\iint_{S}F\\cdot d\\mathbf{S}+\\int_{a}^{b}t\\,dt+\\iint_{D}y\\,dA').map((r) => `${r.name}=${r.template}`),
  [
    'D=\\left\\{\\left(x,y\\right)\\mid\\placeholder{}\\right\\}',
    'C=\\left\\{\\left(\\placeholder{}\\right)\\mid\\placeholder{}\\right\\}',
    'V=\\left\\{\\left(x,y,z\\right)\\mid\\placeholder{}\\right\\}',
    'S=\\left\\{\\left(\\placeholder{}\\right)\\mid\\placeholder{}\\right\\}',
  ],
)
setRegions({})

// 積分の範囲を描くための式
const shown: [string, string | null][] = [
  ['\\left\\{\\left(x,y\\right)\\mid-1\\le x+y\\le1,0\\le x-y\\le1\\right\\}', '⦃(x,y,z)∣-1<=x+y<=1,0<=x-y<=1,z=0⦄'],
  ['\\left\\{\\left(x,y,z\\right)\\mid x^2+y^2+z^2<1\\right\\}', '⦃(x,y,z)∣x^(2)+y^(2)+z^(2)<1⦄'],
  ['\\left[0,1\\right]\\times\\left[0,2\\pi\\right]', '⦃(x,y,z)∣0<=x<=1,0<=y<=2 pi ,z=0⦄'],
  ['\\left\\{\\left(r\\cos\\theta,r\\sin\\theta\\right)\\mid0\\le r\\le1,0\\le\\theta\\le2\\pi\\right\\}', '⦃(u cos v,u sin v)∣0<=u<=1,0<=v<=2 pi⦄'],
  ['\\left\\{\\left(\\cos t,\\sin t\\right)\\mid0\\le t\\le2\\pi\\right\\}', '⦃( cos t, sin t)∣0<=t<=2 pi⦄'],
  ['\\left\\{\\left(x,y\\right)\\mid\\placeholder{}\\right\\}', null],
  ['', null],
]
for (const [def, want] of shown) {
  const latex = regionDisplayLatex(def)
  check(`範囲を描く式 ${def}`, latex === null ? null : latexToText(latex), want)
}

// 条件の並びの省略形 a ≤ x, y, z ≤ b
check('省略形（集合）', latexToText('\\left\\{\\left(x,y,z\\right)\\mid-1\\le x,y,z\\le1\\right\\}'), '⦃(x,y,z)∣-1<=x<=1,-1<=y<=1,-1<=z<=1⦄')
check('省略形（積分）', latexToText('\\iiint_{\\left\\{\\left(x,y,z\\right)\\mid0\\le x,y,z\\le1,x+y\\le z\\right\\}}1\\,dV'), '@intset((x,y,z),0<=x<=1,0<=y<=1,0<=z<=1,x+y<=z; {d_V})(1)')
check('省略形（2 つ）', latexToText('\\left\\{\\left(x,y\\right)\\mid0\\le x,y\\le1\\right\\}'), '⦃(x,y)∣0<=x<=1,0<=y<=1⦄')
check('省略形（集合でない連立）', latexToText('-1\\le x,y\\le1'), latexToText('-1\\le x\\le1,-1\\le y\\le1'))
check('省略形（≦・パラメータの端）', latexToText('\\left\\{\\left(x,y\\right)\\mid-a\\leqq x,y\\leqq a\\right\\}'), '⦃(x,y)∣-a<=x<=a,-a<=y<=a⦄')
check('省略形（範囲を描く式）', regionDisplayLatex('\\left\\{\\left(x,y\\right)\\mid-1\\le x,y\\le1\\right\\}'), regionDisplayLatex('\\left\\{\\left(x,y\\right)\\mid-1\\le x\\le1,-1\\le y\\le1\\right\\}'))
// 省略形にしない: 端に座標がある・向きが違う・同じ文字
check('省略形でない（端に座標）', latexToText('\\left\\{\\left(x,y,z\\right)\\mid x\\le y,z\\le1\\right\\}'), '⦃(x,y,z)∣x<=y,z<=1⦄')
check('省略形でない（向きが違う）', latexToText('0\\le x,y\\ge1'), '0<=x,y>=1')
check('省略形でない（同じ文字）', latexToText('0\\le x,x\\le1'), '0<=x,x<=1')

// 積分を描くための式（被積分関数を、積分する範囲の上に描く）
setRegions({
  D: '\\left\\{\\left(x,y\\right)\\mid1\\le x\\le y,y\\le3\\right\\}',
  C: '\\left\\{\\left(\\cos t,\\sin t\\right)\\mid0\\le t\\le2\\pi\\right\\}',
  P: '\\left\\{\\left(r\\cos\\theta,r\\sin\\theta\\right)\\mid0\\le r\\le1,0\\le\\theta\\le2\\pi\\right\\}',
  S: '\\left\\{\\left(\\sin u\\cos v,\\sin u\\sin v,\\cos u\\right)\\mid0\\le u\\le\\pi,0\\le v\\le2\\pi\\right\\}',
  V: '\\left\\{\\left(a,b,c\\right)\\mid0\\le a\\le1,0\\le b\\le a,0\\le c\\le2\\right\\}',
  H: '\\left\\{\\left(\\cos t,\\sin t,t\\right)\\mid0\\le t\\le2\\pi\\right\\}',
  E: '',
})
/** 描くための式（計算エンジン用の文字列）。描けなければ「error: 理由の先頭」、積分が無ければ null */
const drawn = (latex: string) => {
  const v = integralDisplay(latex)
  return v === null ? null : 'error' in v ? `error: ${v.error.slice(0, 12)}` : `${v.field ? '[色] ' : ''}${latexToText(v.latex)}`
}
const integrals: [string, string | null][] = [
  // 範囲が変数の式（1 ≤ x ≤ y）でも、条件をそのまま不等式として描く
  ['\\iint_{D}xy\\,dA', '⦃(x,y,z)∣1<=x<=y,y<=3, min (0,xy)<=z<= max (0,xy)⦄'],
  ['z=\\iint_{D}x-y\\,dA', '⦃(x,y,z)∣1<=x<=y,y<=3, min (0,x-y)<=z<= max (0,x-y)⦄'],
  ['\\iint_{\\left[0,1\\right]\\times\\left[0,2\\right]}xy\\,dx\\,dy', '⦃(x,y,z)∣0<=x<=1,0<=y<=2, min (0,xy)<=z<= max (0,xy)⦄'],
  // 累次積分は、外側の変数から順に範囲を条件にする
  ['\\int_0^1\\int_0^xxy\\,dy\\,dx', '⦃(x,y,z)∣0<=x<=1,0<=y<=x, min (0,xy)<=z<= max (0,xy)⦄'],
  ['\\int_{0}^{1}\\int_{0}^{x}\\int_{0}^{y}xyz\\,dz\\,dy\\,dx', '[色] @cases(xyz, 0<=x<=1,0<=y<=x,0<=z<=y) =0'],
  // 1 変数: 曲線と軸の間（高さ 0 の面）。図そのものは正の寄与（負の寄与は添えの行。D4）
  ['\\int_{0}^{\\pi}\\sin x\\,dx', '⦃(x,y,z)∣0<=x<= pi ,0<=y<= sin x,z=0⦄'],
  ['\\int_{0}^{2}t^2\\,dt', '⦃(t,y,z)∣0<=t<=2,0<=y<=t^(2),z=0⦄'],
  ['\\int_{0}^{x}e^{-t^2}\\,dt', 'error: 範囲か中身に、積分の変数'],
  // 3 重積分: 変数を x, y, z に直して、値を色で塗る
  ['\\iiint_{V}abc\\,dV', '[色] @cases(xyz, 0<=x<=1,0<=y<=x,0<=z<=2) =0'],
  // 被積分関数が定数なら、領域そのもの
  ['\\iiint_{V}2\\,dV', '⦃(a,b,c)∣0<=a<=1,0<=b<=a,0<=c<=2⦄'],
  // 線積分: 曲線の上の幕は、値の色の曲線（媒介変数は u。最後の成分が高さ）として頼み、画面が節の列から幕を組み立てる（IV4）
  ['\\int_{C}x^2\\,ds', '⦃( cos u, sin u,(( cos u)^(2)))∣0<=u<=2 pi⦄'],
  ['\\oint_{C}\\left(-y,x\\right)\\cdot d\\mathbf{r}', '⦃( cos u, sin u,((((-( sin u),( cos u)))*( @diff(u) ( cos u, sin u)))/(abs(( @diff(u) ( cos u, sin u))))))∣0<=u<=2 pi⦄'],
  // 座標の平面の上に無い空間の曲線: 曲線を値の色で塗る（最後の成分が色の値）
  ['\\int_{H}1\\,ds', '⦃( cos u, sin u,u,(1))∣0<=u<=2 pi⦄'],
  // 点を式で書いた平面の領域（極座標）: 高さが被積分関数の立体
  ['\\iint_{P}x^2+y^2\\,dA', '⦃(u cos v,u sin v,t((u cos v)^(2)+(u sin v)^(2)))∣0<=u<=1,0<=v<=2 pi ,0<=t<=1⦄'],
  // 欄が空の名前（シートの行の集合。AB2c）
  ['\\iint_{E}xy\\,dA', '⦃(x,y,z)∣(x,y)∈E, min (0,xy)<=z<= max (0,xy)⦄'],
  ['\\int x^2\\,dx', 'error: 不定積分は描けません（範'],
  ['z=x^2', null],
]
for (const [latex, want] of integrals) check(`積分を描く式 ${latex}`, drawn(latex), want)
// 断面の積分 A(c)（文書 10 の SL6）を頼む式: 3 重積分なら、被積分関数が定数でも cases(f, 領域) = 0（変数は x, y, z）。2 重積分には無い
{
  const cases = (latex: string) => {
    const v = integralDisplay(latex)
    return v && !('error' in v) && v.cases ? latexToText(v.cases) : undefined
  }
  check('断面の積分の式（3 重積分）', cases('\\iiint_{V}abc\\,dV'), drawn('\\iiint_{V}abc\\,dV')?.replace('[色] ', ''))
  check('断面の積分の式（定数）', cases('\\iiint_{V}2\\,dV'), '@cases(2, 0<=x<=1,0<=y<=x,0<=z<=2) =0')
  check('断面の積分の式（2 重積分）', cases('\\iint_{D}xy\\,dA'), undefined)
}
// 面積分: 曲面を、被積分関数の値（F · dS は法線の成分 F · n）の色で塗る
check('積分を描く式（面積分）', drawn('\\iint_{S}z^2\\,dS'), '⦃( sin u cos v, sin u sin v, cos u,(( cos u)^(2)))∣0<=u<= pi ,0<=v<=2 pi⦄')
check('積分を描く式（ベクトル場の面積分）', drawn('\\iint_{S}\\left(x,y,z\\right)\\cdot d\\mathbf{S}')?.startsWith('⦃( sin u cos v, sin u sin v, cos u,((( sin u cos v),( sin u sin v),( cos u)))*(((( @diff(u)'), true)
{
  const v = integralDisplay('\\iint_{S}z^2\\,dS')
  const ok = v !== null && !('error' in v) ? v : null
  check('面積分は値の色', [ok?.valueColor, ok?.colorChoice], [true, undefined])
  // 色で塗る曲面そのものが積分する曲面なので、経路の図は添えない
  check('面積分の添えるもの', ok?.extras?.map((e) => e.role), ['point', 'normal'])
}
// 線積分: 既定は図形（幕）。選べば曲線を値の色で塗る
{
  const shape = integralDisplay('\\int_{C}x^2\\,ds')
  const color = integralDisplay('\\int_{C}x^2\\,ds', 1, 1, true, true)
  const a = shape !== null && !('error' in shape) ? shape : null
  const b = color !== null && !('error' in color) ? color : null
  // 既定は図形（幕）: 式は値の色の曲線と同じで、幕を立てる向き e・曲線の長さの式・横の軸の上に広げられるかを付ける（IV4）
  check('線積分の既定は図形', [a?.valueColor, a?.colorChoice, a?.curtain?.e, a?.curtain?.inPlane, a?.lift], [true, true, [0, 0, 1], true, true])
  check('幕の式は値の色の曲線と同じ', a && b && a.latex === b.latex, true)
  check('幕の曲線の長さの式', a?.curtain?.length && latexToText(a.curtain.length), '@int(t,0,2 pi)(abs( @diff(t) ( cos t, sin t)))')
  check('幕には経路を添える', a?.extras?.[0]?.role, 'path')
  check('線積分を色で', b && [latexToText(b.latex), b.valueColor, b.colorChoice, b.curtain], ['⦃( cos u, sin u,(( cos u)^(2)))∣0<=u<=2 pi⦄', true, true, undefined])
  // 座標の平面（z = 1・y = 2）の上の空間の曲線は、その平面に垂直な座標軸の向きの幕
  const flatZ = integralDisplay('\\int_{\\{(\\cos t,\\sin t,1)\\mid 0\\le t\\le 2\\pi\\}}x\\,ds')
  check('z = 1 の上の曲線の幕', flatZ && !('error' in flatZ) && [latexToText(flatZ.latex), flatZ.colorChoice, flatZ.curtain?.e, flatZ.curtain?.inPlane], ['⦃( cos u, sin u,1, @at(x,x,cos u,y,sin u,z,1) )∣0<=u<=2 pi⦄', true, [0, 0, 1], true])
  const flatY = integralDisplay('\\int_{\\{(t,2,t^2)\\mid 0\\le t\\le 1\\}}x\\,ds')
  check('y = 2 の上の曲線の幕', flatY && !('error' in flatY) && [flatY.curtain?.e, flatY.curtain?.inPlane], [[0, 1, 0], true])
  // 座標の平面でない平面（y = x・x + y + z = 1）の上の曲線: 数値で平面を見つけ、その法線の向きに幕を立てる（既定は図形）
  // 数値は画面側が計算エンジンで求める。ここでは簡単な式だけを JS で計算する
  const num = (l: string) => {
    const js = latexToText(l).replace(/\^/g, '**').replace(/\bpi\b/g, 'Math.PI').replace(/\b(cos|sin)\b/g, 'Math.$1').replace(/(\d|\))\s*(?=Math|\()/g, '$1*')
    return Function(`return (${js})`)() as number
  }
  const diag = integralDisplay('\\int_{\\{(t,t,t^2)\\mid 0\\le t\\le 1\\}}x\\,ds', 1, 1, true, false, num)
  check('y = x の上の曲線は幕', diag && !('error' in diag) && [diag.colorChoice, diag.valueColor, diag.curtain?.e, diag.curtain?.inPlane], [true, true, [0.707106781187, -0.707106781187, 0], false])
  const slant = integralDisplay('\\int_{\\{(\\cos t,\\sin t,1-\\cos t-\\sin t)\\mid 0\\le t\\le 2\\pi\\}}1\\,ds', 1, 1, true, false, num)
  check('x + y + z = 1 の上の曲線は幕', slant && !('error' in slant) && [slant.colorChoice, slant.curtain?.e, slant.curtain?.inPlane], [true, [0.57735026919, 0.57735026919, 0.57735026919], false])
  const slantColor = integralDisplay('\\int_{\\{(\\cos t,\\sin t,1-\\cos t-\\sin t)\\mid 0\\le t\\le 2\\pi\\}}1\\,ds', 1, 1, true, true, num)
  check('斜めの平面の曲線も値の色を選べる', slantColor && !('error' in slantColor) && [slantColor.colorChoice, slantColor.valueColor], [true, true])
  // 数値が求められない（計算エンジンの準備中）なら、値の色のまま
  check('数値が無ければ値の色', (() => { const v = integralDisplay('\\int_{\\{(t,t,t^2)\\mid 0\\le t\\le 1\\}}x\\,ds'); return v && !('error' in v) && [v.valueColor, v.curtain] })(), [true, undefined])
  const helixNum = integralDisplay('\\int_{H}z\\,ds', 1, 1, true, false, num)
  check('らせんは数値で調べても値の色', helixNum && !('error' in helixNum) && helixNum.valueColor, true)
  // 平面の上に無い空間の曲線は、選べずに値の色
  const helix = integralDisplay('\\int_{H}z\\,ds')
  check('らせんは値の色', helix && !('error' in helix) && [helix.valueColor, helix.colorChoice, helix.curtain], [true, undefined, undefined])
}
// 完了の条件（文書 12 の IV4）: 半円の線積分の図は値の色の曲線の式で、幕を立てる向きは (0, 0, 1)、曲線の長さの式の値は π
// （値は core/tests/integral_views.rs の curtain_nodes_of_value_curve で、この式を計算エンジンで求めて確かめる）
{
  const semi = '\\int_{\\{(\\cos t,\\sin t)\\mid 0\\le t\\le\\pi\\}}x^2+y\\,ds'
  const v = integralDisplay(semi)
  const ok = v !== null && !('error' in v) ? v : null
  check('半円の幕の式', ok && latexToText(ok.latex), '⦃( cos u, sin u,(( cos u)^(2)+( sin u)))∣0<=u<= pi⦄')
  check('半円の幕', [ok?.valueColor, ok?.curtain?.e, ok?.curtain?.inPlane], [true, [0, 0, 1], true])
  check('半円の長さの式', ok?.curtain?.length && latexToText(ok.curtain.length), '@int(t,0,pi)(abs( @diff(t) ( cos t, sin t)))')
  // 2D 表示でも同じ式（幕は画面が組み立てる）
  const flat = integralDisplay(semi, 1, 1, true)
  check('2D 表示の半円の幕', flat && !('error' in flat) && [flat.latex === ok?.latex, flat.curtain?.e], [true, [0, 0, 1]])
  // 進み具合の途中: 図も長さの式も、途中までの曲線
  const half = integralDisplay(semi, 0.5)
  const okh = half !== null && !('error' in half) ? half : null
  const end = okh?.latex.match(/\\le u\\le (.*)\\right \\}$/)?.[1]
  check('途中までの幕の式', okh && latexToText(okh.latex).startsWith('⦃( cos u, sin u,(( cos u)^(2)+( sin u)))∣0<=u<='), true)
  check('途中までの長さの式', okh?.curtain?.length && end !== undefined && latexToText(okh.curtain.length) === `@int(t,0,${latexToText(end!)})(abs( @diff(t) ( cos t, sin t)))`, true)
  // x = 0 の平面の上の曲線（幕は x の向き）も座標の平面の上（IV5: y 軸の上に広げる）
  const vert = integralDisplay('\\int_{\\{(0,\\cos t,\\sin t)\\mid 0\\le t\\le\\pi\\}}1\\,ds')
  check('x = 0 の上の曲線の幕', vert && !('error' in vert) && [vert.curtain?.e, vert.curtain?.inPlane], [[1, 0, 0], true])
}
// 完了の条件（文書 12 の IV5）: 楕円 (2cos t, sin t) の曲線の長さ L の式（値 9.688448 は core/tests/integral_views.rs の
// curtain_nodes_of_value_curve で、この式を計算エンジンで求めて確かめる）
{
  const v = integralDisplay('\\int_{\\{(2\\cos t,\\sin t)\\mid 0\\le t\\le 2\\pi\\}}x\\,ds')
  const ok = v !== null && !('error' in v) ? v : null
  check('楕円の幕', [ok?.curtain?.e, ok?.curtain?.inPlane], [[0, 0, 1], true])
  check('楕円の長さの式', ok?.curtain?.length && latexToText(ok.curtain.length), '@int(t,0,2 pi)(abs( @diff(t) (2 cos t, sin t)))')
}
// 完了の条件（文書 12 の IV6）: 被積分関数の曲面 z = f(x, y) と、通して再生の段の組
{
  const ok = (l: string) => {
    const v = integralDisplay(l)
    return v !== null && !('error' in v) ? v : null
  }
  const semi = ok(String.raw`\int_{\{(\cos t,\sin t)\mid 0\le t\le\pi\}}x^2+y\,ds`)
  check('半円の線積分の曲面', [semi?.surface, semi?.story], ['z=x^2+y', 'scalarLine'])
  check('3D 表示でも同じ曲面', (() => { const v = integralDisplay(String.raw`\int_{\{(\cos t,\sin t)\mid 0\le t\le\pi\}}x^2+y\,ds`, 1, 1, false); return v && !('error' in v) && v.surface })(), 'z=x^2+y')
  const work = ok(String.raw`\oint_{\{(\cos t,\sin t)\mid 0\le t\le 2\pi\}}\left(-y,x\right)\cdot d\mathbf{r}`)
  check('F · dr には曲面が無い', [work?.surface, work?.story, !!work?.curtain], [undefined, 'vectorLine', true])
  const dbl = ok(String.raw`\int_0^1\int_0^x xy\,dy\,dx`)
  check('2 重積分の曲面', [dbl?.surface, dbl?.story], ['z=xy', 'double'])
  // 外側の変数が横の軸（x）: ∫∫ … dx dy は y が横なので、曲面も読み替える（立体と同じ座標）
  check('外側が y の 2 重積分', ok(String.raw`\int_0^1\int_0^{2}y^2x\,dx\,dy`)?.surface, 'z=x^2y')
  check('媒介変数で書いた領域の 2 重積分', ok(String.raw`\iint_{\{(r\cos t,r\sin t)\mid 0\le r\le1,0\le t\le 2\pi\}}x^2\,dA`)?.surface, 'z=x^2')
  // 被積分関数が媒介変数そのもの・P dx の形（高さが中身そのものでない）・空間の曲線は、曲面を出さない（幕の再生は ②⑤⑥）
  const param = ok(String.raw`\int_{\{(t,t+1)\mid 0\le t\le 1\}}t\,ds`)
  check('媒介変数の中身は曲面なし', [param?.surface, param?.story], [undefined, 'vectorLine'])
  check('P dx は曲面なし', ok(String.raw`\int_{\{(\cos t,\sin t)\mid 0\le t\le\pi\}}y\,dx`)?.surface, undefined)
  const space = ok(String.raw`\int_{\{(\cos t,\sin t,1)\mid 0\le t\le 2\pi\}}x\,ds`)
  check('空間の曲線は曲面なし', [space?.surface, space?.story], [undefined, 'vectorLine'])
  check('x だけの中身は曲面 z = x', ok(String.raw`\int_{\{(\cos t,\sin t)\mid 0\le t\le\pi\}}x\,ds`)?.surface, 'z=x')
  // 1 変数の定積分・値の色の曲線には付けない
  const single = ok(String.raw`\int_0^1x^2\,dx`)
  check('1 変数の定積分は曲面なし', [single?.surface, single?.story], [undefined, undefined])
  const colored = integralDisplay(String.raw`\int_{\{(\cos t,\sin t)\mid 0\le t\le\pi\}}x^2+y\,ds`, 1, 1, true, true)
  check('値の色の曲線は曲面なし', colored && !('error' in colored) && [colored.surface, colored.story], [undefined, undefined])
}
// 完了の条件（文書 12 の IV7）: 2 重積分の薄切り。断面の条件に x = x₀、断面積 A(x) は内側の積分
// （値 0.0625 = 0.5³/2 と、65 点の x³/2 は core/tests/integral_views.rs の section_areas で、ここで作る式を計算エンジンに入れて確かめる）
{
  const view = (l: string, p = 0.5, flat = false) => {
    const v = integralDisplay(l, p, 1, flat)
    return v !== null && !('error' in v) ? v : null
  }
  const sec = (v: ReturnType<typeof view>) => (v?.section && 'area' in v.section ? v.section : null)
  const tri = view(String.raw`\int_0^1\int_0^x xy\,dy\,dx`)
  const s = sec(tri)
  check('IV7 進み具合 0.5 の断面の位置', [s?.variable, s?.at, s?.range], ['x', 0.5, [0, 1]])
  const cut = tri?.extras?.find((e) => e.role === 'section')
  check('IV7 断面の条件に x=0.5', cut && latexToText(cut.latex), '⦃(x,y,z)∣0<=x<=1,0<=y<=x,x=0.5, min (0,xy)<=z<= max (0,xy)⦄')
  check('IV7 断面積 A(0.5) は内側の積分', s && latexToText(s.area(0.5)), '@int(y,0,0.5)((0.5)y)')
  check('IV7 負の x は括弧', s && latexToText(s.area(-0.25)), '@int(y,0,(-0.25))((-0.25)y)')
  check('IV7 値の行の式', s?.formula, String.raw`A\left(x_0\right)=\int_{0}^{x_0}x_0y\,dy`)
  // 進み具合が 0・1 のときは断面を出さない（断面積の式・グラフは出す）
  for (const p of [0, 1]) {
    const v = view(String.raw`\int_0^1\int_0^x xy\,dy\,dx`, p)
    check(`IV7 進み具合 ${p} は断面なし`, [v?.extras?.some((e) => e.role === 'section'), sec(v)?.at], [false, p])
  }
  check('IV7 2D 表示でも断面', view(String.raw`\int_0^1\int_0^x xy\,dy\,dx`, 0.25, true)?.extras?.find((e) => e.role === 'section')?.label, '断面（x = 0.25）')
  // 長方形の上の x + y: 集合のまま A(x) = ∫_{\{y | 0 ≤ y ≤ 2\}} (x + y) dy = 2x + 2
  const rect = sec(view(String.raw`\iint_{[0,1]\times[0,2]}x+y\,dA`, 0.3))
  check('IV7 長方形の断面積', rect && [rect.at, latexToText(rect.area(0.3))], [0.3, '@intset(y,0<=y<=2; {d_y})((0.3)+y)'])
  // 集合で書いた領域: x の範囲の条件だけを外し、残りの条件に x₀ を入れる（端の形でも集合のまま。c > d の所は空）
  const lens = sec(view(String.raw`\iint_{\{(x,y)\mid 0\le x\le 1,\ x^2\le y\le x\}}xy\,dA`))
  check('IV7 集合の領域の断面積', lens && latexToText(lens.area(0.5)), '@intset(y,(0.5)^(2)<=y<=(0.5); {d_y})((0.5)y)')
  check('IV7 集合の領域の式に余計な空白なし', lens?.formula, String.raw`A\left(x_0\right)=\int_{\left\{y\mid x_0^2\le y\le x_0\right\}}x_0y\,dy`)
  // 外側が y（dx dy）: 断面は y = y₀、内側は x の積分
  const yx = sec(view(String.raw`\int_0^1\int_0^{2}y^2x\,dx\,dy`))
  check('IV7 外側が y', yx && [yx.variable, latexToText(yx.area(0.5))], ['y', '@int(x,0,2)((0.5)^(2)x)'])
  // 片側ずつの条件（0 ≤ x・x ≤ 2）も x の範囲として外す
  const sides = sec(view(String.raw`\iint_{\{(x,y)\mid 0\le x,x\le 2,0\le y\le x\}}1\,dA`))
  check('IV7 片側ずつの条件', sides && [sides.range, latexToText(sides.area(1))], [[0, 2], '@intset(y,0<=y<=(1); {d_y})(1)'])
  // x の範囲の端に y がある（1 ≤ x ≤ y, y ≤ 3）: 進み具合の位置が断面にならないので、断面積を出せない
  const odd = view(String.raw`\iint_{\{(x,y)\mid 1\le x\le y,\ y\le 3\}}xy\,dA`)
  check('IV7 端の形でない範囲', odd?.section && 'error' in odd.section ? odd.section.error : null, 'この範囲は断面積を出せません（内側の範囲を c ≤ y ≤ d の形で書くと出せます）')
  check('IV7 端の形でない範囲は断面なし', odd?.extras?.some((e) => e.role === 'section'), false)
  // 端が数の式（π）・パラメータ（evaluate で数にする）
  const pi = sec(view(String.raw`\int_0^{\pi}\int_0^{1}\sin x\,dy\,dx`))
  check('IV7 端が π', pi && Math.abs(pi.at - Math.PI / 2) < 1e-12, true)
  const ev: NumberEval = (l) => (l === 'a' ? 2 : null)
  const par = integralDisplay(String.raw`\int_0^{a}\int_0^{1}x\,dy\,dx`, 0.5, 1, false, false, ev)
  check('IV7 端がパラメータ', par && !('error' in par) && par.section && 'area' in par.section ? par.section.range : null, [0, 2])
  // 2 重積分でない図・媒介変数で書いた領域・3 重積分には付けない
  check('IV7 1 変数の定積分は無し', view(String.raw`\int_0^1x^2\,dx`)?.section, undefined)
  check('IV7 媒介変数の領域は無し', view(String.raw`\iint_{\{(r\cos t,r\sin t)\mid 0\le r\le1,0\le t\le 2\pi\}}x^2\,dA`)?.section, undefined)
  check('IV7 3 重積分は無し', view(String.raw`\int_0^1\int_0^1\int_0^1 xyz\,dz\,dy\,dx`)?.section, undefined)
  check('IV7 進み具合の無い円板は無し', view(String.raw`\iint_{\{(x,y)\mid x^2+y^2\le 1\}}1\,dA`)?.section, undefined)
}
// 進み具合: 最初の媒介変数の範囲を途中までにし、途中までの積分の式と、今の点・矢印を添える
{
  const v = integralDisplay('\\oint_{H}\\vec{F}\\cdot d\\mathbf{r}', 0.5, 2)
  const ok = v !== null && !('error' in v) ? v : null
  check('進み具合の変数', ok?.sweep, 't')
  check('途中までの積分', ok && latexToText(ok.partial!), '@intset(( cos t, sin t,t),0<=t<=3.14159265359; {vec},{d_r})({vec_F})')
  // らせんは値の色で塗った曲線そのものが経路なので、経路の図は添えない
  check('添えるもの', ok?.extras?.map((e) => e.role), ['point', 'tangent', 'vector', 'component'])
  check('今の点', ok && latexToText(ok.extras![0].latex), '( cos (3.14159265359), sin (3.14159265359),(3.14159265359))')
  // 被積分関数が媒介変数そのもの（(t + 1, t²)）: 場の矢印は添えず、F の矢印には今の t を入れる
  setRegions({ C: '\\left\\{\\left(\\cos t,\\sin t\\right)\\mid0\\le t\\le2\\pi\\right\\}' })
  const q = integralDisplay('\\oint_{C}\\left(t+1,t^2\\right)\\cdot d\\mathbf{r}', 0.25, 2)
  const okq = q !== null && !('error' in q) ? q : null
  check('媒介変数の被積分関数: 添えるもの', okq?.extras?.map((e) => e.role), ['path', 'point', 'tangent', 'vector', 'component'])
  check('媒介変数の被積分関数: F の矢印', okq && /\bt\+1/.test(latexToText(okq.extras![3].latex)), false)
  // 経路は、積分記号の下に直接書いた範囲でも、範囲全体を描く（進み具合に関係なく）
  const inl = integralDisplay('\\oint_{\\left\\{\\left(2\\cos t,\\sin t\\right)\\mid0\\le t\\le2\\pi\\right\\}}\\left(-y,x\\right)\\cdot d\\mathbf{r}', 0.3)
  const oki = inl !== null && !('error' in inl) ? inl : null
  check('直書きの経路', oki && latexToText(oki.extras!.find((e) => e.role === 'path')!.latex), '⦃(2 cos t, sin t)∣0<=t<=2 pi⦄')
  // 3D 表示の 1 変数の定積分: 軸の上に立てた高さ f（z）の幕（線積分と同じ向き）
  check('1 変数の 3D', (() => { const v = integralDisplay('\\int_{0}^{2}t^2\\,dt', 1, 1, false); return v && !('error' in v) ? latexToText(v.latex) : null })(), '⦃(t,y,z)∣0<=t<=2,y=0,0<=z<=t^(2)⦄')
  check('1 変数の区間', (() => { const v = integralDisplay('\\int_{0}^{2}t^2\\,dt'); return v && !('error' in v) ? latexToText(v.extras![0].latex) : null })(), '⦃(x,y,z)∣0<=x<=2,y=0,z=0⦄')
  // ∇ · 𝐅 の体積分（媒介変数 3 つ）: 立体を描く
  setRegions({ W: '\\left\\{\\left(r\\cos v,r\\sin v,h\\right)\\mid0\\le r\\le2,0\\le v\\le2\\pi,0\\le h\\le1\\right\\}' })
  const w = integralDisplay('\\iiint_{W}\\nabla\\cdot\\left(x,y,z\\right)\\,dV', 0.5)
  const okw = w !== null && !('error' in w) ? w : null
  check('体積分の立体', okw && latexToText(okw.latex), '⦃(u cos v,u sin v,t)∣0<=u<=1,0<=v<=2 pi ,0<=t<=1⦄')
  check('体積分の場の矢印（立体は重ねない）', okw?.extras?.map((e) => e.role), ['field'])
}
// 太字の 1 文字は、ベクトルの名前（\vec と同じ名前）
check('太字 \\mathbf{F}', latexToText('\\mathbf{F}\\left(x,y,z\\right)=\\left(-y,x,0\\right)'), latexToText('\\vec{F}\\left(x,y,z\\right)=\\left(-y,x,0\\right)'))
check('太字 \\boldsymbol{F}', latexToText('\\boldsymbol{F}'), '{vec_F}')
check('黒板太字 \\mathbb{F}', latexToText('\\oint_{\\left\\{\\left(\\cos t,\\sin t\\right)\\mid0\\le t\\le\\pi\\right\\}}\\mathbb{F}\\cdot d\\mathbb{r}'), '@intset(( cos t, sin t),0<=t<= pi; {vec},{d_r})({vec_F})')
check('黒板太字の集合はそのまま', latexToText('x\\in\\mathbb{Z}'), 'x∈ℤ')
check('太字の名前（2 文字以上）はそのまま', latexToText('\\mathbf{Im}'), 'Im')
setRegions({})

// MathLive のキーボードで打った集合: { は \left\lbrace … \right\rbrace、集合の中の | は \,\middle\vert\,（\middle{\vert}・\middle|）
const typed: [string, string][] = [
  ['\\left\\lbrace\\left(x,x^2\\right)\\,\\middle{\\vert}\\,0\\le x\\le1\\right\\rbrace', '⦃(x,x^(2))∣0<=x<=1⦄'],
  ['\\left\\lbrace\\left(t,\\sin t\\right)\\middle\\vert0\\le t\\le2\\pi\\right\\rbrace', '⦃(t, sin t)∣0<=t<=2 pi⦄'],
  ['\\left\\lbrace\\left(x,y\\right)\\middle|x^2+y^2<1\\right\\rbrace', '⦃(x,y)∣x^(2)+y^(2)<1⦄'],
  // 区切りの後に打った | は絶対値の縦線（MathLive は集合の中の | を全部 \middle\vert に、続けた || を \Vert にする）
  ['\\left\\lbrace\\left(x,y\\right)\\Vert x\\,\\middle{\\vert}\\,<1\\right\\rbrace', '⦃(x,y)∣abs(x)<1⦄'],
  ['\\left\\lbrace\\left(x,y\\right)\\,\\middle{\\vert}\\,x+\\,\\middle{\\vert}\\,y\\,\\middle{\\vert}\\,<1\\right\\rbrace', '⦃(x,y)∣x+ abs(y)<1⦄'],
  ['\\left\\lbrace\\left(x,y\\right)\\Vert x\\,\\middle{\\vert}\\,+\\,\\middle{\\vert}\\,y\\,\\middle{\\vert}\\,<1\\right\\rbrace', '⦃(x,y)∣abs(x)+ abs(y)<1⦄'],
  ['\\left\\lbrace\\left(x,y\\right)\\Vert x\\,\\middle{\\vert}\\,<1,\\,\\middle{\\vert}\\,y\\,\\middle{\\vert}\\,<1\\right\\rbrace', '⦃(x,y)∣abs(x)<1, abs(y)<1⦄'],
  ['\\left\\lbrace x\\Vert x\\,\\middle{\\vert}\\,<1\\right\\rbrace', '⦃x∣abs(x)<1⦄'],
  // 条件の中のノルム ‖v‖ は、区切りの後なので変えない
  ['\\left\\{\\left(x,y\\right)\\mid\\left\\Vert(x,y)\\right\\Vert<1\\right\\}', '⦃(x,y)∣@norm((x,y)) <1⦄'],
  ['\\iint_{\\left\\lbrace\\left(x,y\\right)\\Vert x\\,\\middle{\\vert}\\,+\\,\\middle{\\vert}\\,y\\,\\middle{\\vert}\\,<1\\right\\rbrace}1\\,dA', '@intset((x,y),abs(x)+ abs(y)<1; {d_A})(1)'],
  ['\\lbrace\\left(x,y,z\\right)\\mid x=y=z,0\\le x\\le1\\rbrace', '⦃(x,y,z)∣x=y=z,0<=x<=1⦄'],
  ['x\\in\\left\\lbrace1,2,3\\right\\rbrace', 'x∈⦃1,2,3⦄'],
  ['\\int_{\\left\\lbrace\\left(\\cos t,\\sin t\\right)\\,\\middle\\vert\\,0\\le t\\le2\\pi\\right\\rbrace}x^2\\,ds', '@intset(( cos t, sin t),0<=t<=2 pi; {d_s})(x^(2))'],
]
for (const [latex, want] of typed) check(latex, latexToText(latex), want)
check('像集合（教科書の LaTeX）', squash(latexToText('$$ D = \\left\\{(2x,y) \\;\\middle\\vert{}\\; x^2+y^2\\leq\\dfrac{\\sqrt{3}}{2}\\right\\} $$')),
  'D=⦃(2x,y)∣x^(2)+y^(2)<=((sqrt(3))/(2))⦄')
check('平方根を z 座標にした像集合', squash(latexToText('D=\\left\\{\\left(x,y,\\sqrt{1-x^2-y^2}\\right)\\middle|x^2+y^2\\le\\frac{\\sqrt{3}}{2}\\right\\}')),
  'D=⦃(x,y,sqrt(1-x^(2)-y^(2)))∣x^(2)+y^(2)<=((sqrt(3))/(2))⦄')
check('値域とサイズ付き区切り', squash(latexToText('\\bigl\\{\\sqrt{1-x^2-y^2}\\bigm|x^2+y^2\\leq1\\bigr\\}')),
  '⦃sqrt(1-x^(2)-y^(2))∣x^(2)+y^(2)<=1⦄')
check('プレーンテキストの集合と絶対値', squash(latexToText('{|x| | |x|<2}')), '⦃abs(x)∣abs(x)<2⦄')
check('文章の区切り', squash(latexToText('\\{(x^2,y)\\text{ such that }x>0\\text{ and }y<1\\}')),
  '⦃(x^(2),y)∣x>0∧y<1⦄')
check('所属付きの集合', squash(latexToText('\\{(x,y)\\in[0,1]^2:x<y\\}')),
  '⦃(x,y)∣((x,y)∈[0,1]×[0,1])∧(x<y)⦄')
check('添字と上付きの入力順', latexToText('a^{2}_{n+1}=a_n+1'), latexToText('a_{n+1}^{2}=a_n+1'))
check('数列の項のべき乗', latexToText('a_{n+1}^{2}=a_n+1'), 'a_(n+1)^(2)=a_(n)+1')
check('括弧を並べた数列の積', latexToText('\\left(a_{n+1}\\right)\\left(a_n\\right)=6'), '(a_(n+1))(a_(n))=6')
check('分数の左辺と括弧のない正弦', latexToText('\\frac{a_{n+1}}{2}=\\sin a_n+1'), '((a_(n+1))/(2))= sin a_(n)+1')
for (const [latex, want] of [
  ['sin^2{x}', 'sin^(2)(x)'],
  ['\\sin^{2}\\left\\lbrace x\\right\\rbrace', 'sin^(2)(x)'],
  ['\\operatorname{erf}^{-3}\\lbrace x+1\\rbrace', 'erf^(-3)(x+1)'],
  ['f^{p+1}{x,y}', 'f^(p+1)(x,y)'],
  ['f^{p+1}\\{x,g^2\\{y,z\\}\\}', 'f^(p+1)(x,g^(2)(y,z))'],
]) check(latex, squash(latexToText(latex)), want)
// 範囲の欄に打った集合も同じ
setRegions({ C: '\\left\\lbrace\\left(x,y,z\\right)\\,\\middle\\vert\\,x=y=z,0\\le x\\le1\\right\\rbrace' })
check('範囲の欄の \\lbrace・\\middle\\vert', latexToText('\\int_C x\\,ds'), '@intset((x,y,z),x=y=z,0<=x<=1; {d_s})(x)')
check('範囲の欄の \\lbrace を描く式', latexToText(regionDisplayLatex('\\left\\lbrace\\left(t,t^2\\right)\\middle\\vert0\\le t\\le1\\right\\rbrace') ?? ''), '⦃(t,t^(2))∣0<=t<=1⦄')

// 積分の d の後の文字（計算エンジンが範囲の次元と合うかを確かめる）と、曲線の上の P dx + Q dy
setRegions({ C: '\\left\\{\\left(\\cos t,\\sin t\\right)\\mid0\\le t\\le2\\pi\\right\\}' })
const marks: [string, string][] = [
  ['\\oint_C-y\\,dx+x\\,dy', '( @intset(( cos t, sin t),0<=t<=2 pi; {d_x})(-y) + @intset(( cos t, sin t),0<=t<=2 pi; {d_y})(x) )'],
  ['\\oint_C y^2\\,dx-x\\,dy+1', '( @intset(( cos t, sin t),0<=t<=2 pi; {d_x})(y^(2)) - @intset(( cos t, sin t),0<=t<=2 pi; {d_y})(x) ) +1'],
  // 区間の直積の上の dx（続く + … dy は足さない）
  ['\\int_{\\left[0,1\\right]}x\\,dx+1', '@intset(x,0<=x<=1; {d_x})(x) +1'],
  ['\\iint_{\\left[0,1\\right]\\times\\left[0,2\\right]}xy\\,dA', '@intset((x,y),0<=x<=1,0<=y<=2; {d_A})(xy)'],
  ['\\iint_{\\left\\{\\left(r\\cos\\theta,r\\sin\\theta\\right)\\mid0\\le r\\le1,0\\le\\theta\\le2\\pi\\right\\}}r\\,dr\\,d\\theta', '@intset((r cos theta ,r sin theta ),0<=r<=1,0<= theta <=2 pi; {d_r},{d_theta})(r)'],
  ['\\int_{0}^{\\pi}\\sin\\theta\\,d\\theta', '@int(theta,0,pi)(sin theta)'],
  ['\\iint_{\\left\\{\\left(u,v,uv\\right)\\mid0\\le u\\le1,0\\le v\\le1\\right\\}}1\\,d\\sigma', '@intset((u,v,uv),0<=u<=1,0<=v<=1; {d_sigma})(1)'],
]
for (const [latex, want] of marks) check(latex, latexToText(latex), want)
// 途中までの積分（と 100% の値）は、P dx + Q dy の続く項も含める
{
  const v = integralDisplay('\\oint_C-y\\,dx+x\\,dy', 1)
  const ok = v !== null && !('error' in v) ? v : null
  check('P dx + Q dy の値の式', ok?.partial && latexToText(ok.partial), latexToText('\\oint_C-y\\,dx+x\\,dy').replace(/^\s*\(\s*|\s*\)\s*$/g, ''))
}
setRegions({})
// 積分記号の下に直接書いた範囲（範囲を描くボタン）。名前で書いた範囲・上下の端のある積分は入れない
check(
  '直書きの範囲',
  inlineRegions('\\int_C x\\,ds+\\iint_{\\left[0,1\\right]\\times\\left[0,2\\right]}1\\,dA+\\int_0^1x\\,dx+\\int_{\\left\\lbrace\\left(t,t^2\\right)\\middle\\vert0\\le t\\le1\\right\\rbrace}1\\,ds').map((r) => latexToText(regionDisplayLatex(r) ?? '')),
  ['⦃(x,y,z)∣0<=x<=1,0<=y<=2,z=0⦄', '⦃(t,t^(2))∣0<=t<=1⦄'],
)


// ---- 精査で足した書き方 ----
{
  const S = (p: string, c: string) => `\\left\\{\\left(${p}\\right)\\mid ${c}\\right\\}`
  const circ = S('\\cos t,\\sin t', '0\\le t\\le2\\pi')
  const tri = `${S('t,0', '0\\le t\\le1')}\\cup${S('1-t,t', '0\\le t\\le1')}\\cup${S('0,1-t', '0\\le t\\le1')}`
  const more: [string, string][] = [
    // 片側の省略形 x, y, z ≥ 0・0 ≤ x, y
    [S('x,y,z', 'x+y+z=1,x,y,z\\ge0'), '⦃(x,y,z)∣x+y+z=1,x>=0,y>=0,z>=0⦄'],
    [S('x,y', '0\\le x,y,x+y\\le1'), '⦃(x,y)∣0<=x,0<=y,x+y<=1⦄'],
    // 区間・実数全体の累乗は直積（リストの累乗はそのまま）
    ['\\left(x,y\\right)\\in\\left[0,1\\right]^{2}', '(x,y)∈[0,1]×[0,1]'],
    ['\\iiint_{\\left[0,1\\right]^3}1\\,dV', '@intset((x,y,z),0<=x<=1,0<=y<=1,0<=z<=1; {d_V})(1)'],
    ['\\iint_{\\mathbb{R}^2}e^{-x^2-y^2}\\,dA', '@intset((x,y),-∞<=x<=∞,-∞<=y<=∞; {d_A})(e^(-x^(2)-y^(2)))'],
    ['\\left[1,2\\right]^2', '[1,2]^(2)'],
    // 集合の補集合
    [`${S('x,y', 'x^2+y^2<1')}^{c}`, '⦃(x,y)∣x^(2)+y^(2)<1⦄ᶜ'],
    // \mathrm{d}\mathbf{r}・単位接線 T ds・単位法線 n dS
    [`\\oint_{${circ}}\\left(-y,x\\right)\\cdot\\mathrm{d}\\mathbf{r}`, '@intset(( cos t, sin t),0<=t<=2 pi; {vec},{d_r})((-y,x))'],
    [`\\int_{${circ}}\\left(-y,x\\right)\\cdot\\mathbf{T}\\,ds`, '@intset(( cos t, sin t),0<=t<=2 pi; {vec},{d_r})((-y,x))'],
    [`\\iint_{${S('u,v,0', '0\\le u,v\\le1')}}\\left(0,0,1\\right)\\cdot\\hat{\\mathbf{n}}\\,dS`, '@intset((u,v,0),0<=u<=1,0<=v<=1; {vec},{d_S})((0,0,1))'],
    // 括弧で囲んだ微分形式（括弧の外に d があれば、今までどおり）
    [`\\oint_{${circ}}\\left(-y\\,dx+x\\,dy\\right)`, '( @intset(( cos t, sin t),0<=t<=2 pi; {d_x})(-y) + @intset(( cos t, sin t),0<=t<=2 pi; {d_y})(x) )'],
    ['\\int_0^1\\left(x+1\\right)\\,dx', '@int(x,0,1)((x+1))'],
    // 積分記号の下に条件だけ（点は d の文字か、積分記号の数）
    ['\\iint_{x^2+y^2\\le1}1\\,dx\\,dy', '@intset((x,y),x^(2)+y^(2)<=1; {d_x},{d_y})(1)'],
    ['\\iint_{x^2+y^2\\le1}1\\,dA', '@intset((x,y),x^(2)+y^(2)<=1; {d_A})(1)'],
    ['\\iiint_{x^2+y^2+z^2\\le1}1\\,dV', '@intset((x,y,z),x^(2)+y^(2)+z^(2)<=1; {d_V})(1)'],
    // 集合どうしの ∩（点が同じ変数の組）と、曲線どうしの ∪（範囲ごとの積分の和）
    [`\\iint_{${S('x,y', 'x^2+y^2\\le1')}\\cap${S('x,y', 'y\\ge0')}}1\\,dA`, '@intset((x,y),(x,y)∈⦃(x,y)∣x^(2)+y^(2)<=1⦄ ∩ ⦃(x,y)∣y>=0⦄; {d_A})(1)'],
    [`\\oint_{${tri}}1\\,ds`, '( @intset((t,0),0<=t<=1; {d_s})(1) + @intset((1-t,t),0<=t<=1; {d_s})(1) + @intset((0,1-t),0<=t<=1; {d_s})(1) )'],
  ]
  for (const [latex, want] of more) check(latex, latexToText(latex), want)
  // 添字の付いた範囲の名前 C_1・D_{12}
  check('添字の名前', regionsUsed('\\int_{C_1}x\\,ds+\\iint_{D_{12}}1\\,dA').map((r) => r.name), ['C_1', 'D_12'])
  check('添字の名前の表示', [regionLabel('C_1'), regionLabel('\\Omega_2')], ['C₁', 'Ω₂'])
  setRegions({ C_1: circ })
  check('添字の名前の範囲', latexToText('\\int_{C_1}x^2\\,ds'), '@intset(( cos t, sin t),0<=t<=2 pi; {d_s})(x^(2))')
  setRegions({})
  // 範囲を表示: 条件だけの範囲・集合の演算
  check('条件だけの範囲を表示', inlineRegions('\\iint_{x^2+y^2\\le1}x\\,dA').map((r) => latexToText(regionDisplayLatex(r) ?? '')), ['⦃(x,y,z)∣x^(2)+y^(2)<=1,z=0⦄'])
  check('∩ の範囲を表示', latexToText(regionDisplayLatex(`${S('x,y', 'x^2+y^2\\le1')}\\cap${S('x,y', 'y\\ge0')}`) ?? ''), '⦃(x,y,z)∣x^(2)+y^(2)<=1,z=0⦄ ∩ ⦃(x,y,z)∣y>=0,z=0⦄')
  check('∪ の経路を表示', latexToText(regionDisplayLatex(tri) ?? ''), '⦃(t,0)∣0<=t<=1⦄ ∪ ⦃(1-t,t)∣0<=t<=1⦄ ∪ ⦃(0,1-t)∣0<=t<=1⦄')
  // 積分の図: x + y + z = 1 は z について解いて曲面にする
  const plane = integralDisplay(`\\iint_{${S('x,y,z', 'x+y+z=1,x\\ge0,y\\ge0,z\\ge0')}}1\\,dS`, 1)
  check('x + y + z = 1 の図', plane !== null && !('error' in plane), true)
}

// 入力の途中で崩れた集合の括弧（} を消して打ち直す・積分記号の下で { が添字の括弧になる）は、そろえた形と同じに読む
{
  const fixed: [string, string][] = [
    ['\\left\\lbrace\\left(x,y\\right)\\,\\middle{\\vert}\\,x^2<1\\right.\\rbrace', '\\left\\lbrace\\left(x,y\\right)\\,\\middle{\\vert}\\,x^2<1\\right\\rbrace'],
    ['\\left\\lbrace\\left(x,y\\right)\\,\\middle{\\vert}\\,x^2<1\\right.,y>0\\rbrace', '\\left\\lbrace\\left(x,y\\right)\\,\\middle{\\vert}\\,x^2<1,y>0\\right\\rbrace'],
    ['\\iint_{(x,y)|x^2+y^2<1\\rbrace}1\\,dA', '\\iint_{\\left\\{(x,y)\\mid x^2+y^2<1\\right\\}}1\\,dA'],
    ['\\left(x,y\\right)\\mid x^2<1\\rbrace', '\\left\\{\\left(x,y\\right)\\mid x^2<1\\right\\}'],
    ['A=\\left(x,y\\right)\\mid x^2<1\\rbrace', 'A=\\left\\{\\left(x,y\\right)\\mid x^2<1\\right\\}'],
    ['\\left\\lbrace\\left(x,y\\right)\\,\\middle{\\vert}\\,x^2<1\\right.', '\\left\\lbrace\\left(x,y\\right)\\,\\middle{\\vert}\\,x^2<1\\right\\rbrace'],
  ]
  for (const [broken, good] of fixed) check(`崩れた括弧 ${broken}`, latexToText(broken), latexToText(good))
}

// 定積分の近似（リーマン和・台形則・シンプソン則）
{
  const ok = (m: 'left' | 'right' | 'mid' | 'trap' | 'simpson', n: number) => {
    const r = riemannDisplay('\\int_0^2x^2\\,dx', m, n)
    if (!r || 'error' in r) throw new Error(`近似が作れない: ${m}`)
    return r
  }
  check('左端の和', latexToText(ok('left', 4).sum), '(((2)-(0))/(4)) @sum(k,0,3) @at((x^(2)),x,(0)+(k+0)(((2)-(0))/(4)))')
  check('左端の説明', ok('left', 4).label, '左端のリーマン和（n = 4）')
  check('シンプソンは偶数', ok('simpson', 5).n, 6)
  check('近似の図は集合', latexToText(ok('mid', 3).latex).startsWith('⦃(x,y,z)∣(0)<=x<=(2),'), true)
  check('正確な積分', latexToText(ok('trap', 3).exact), '@int(x,0,2)(x^(2))')
  // 中身に k がある式では、和の添字を別の文字にする
  const rk = riemannDisplay('\\int_0^1kx\\,dx', 'left', 2)
  check('添字の文字', rk !== null && !('error' in rk) && latexToText(rk.sum).includes('@sum(j,'), true)
  // 描けない形
  const err = (l: string) => {
    const r = riemannDisplay(l, 'left', 4)
    return r !== null && 'error' in r
  }
  check('2 重積分は近似しない', err('\\iint_{x^2+y^2\\le1}1\\,dA'), true)
  check('端に座標がある', err('\\int_0^xt\\,dt'), true)
  check('不定積分', err('\\int x\\,dx'), true)
}

// 積分の分類（何の積分か）: 積分記号は自由に書き、範囲の次元と被積分関数の形から決める
{
  const regions = {
    C: '\\left\\{\\left(x,y\\right)\\mid x^2+y^2=1\\right\\}',
    P: '\\left\\{\\left(\\cos t,\\sin t,t\\right)\\mid 0\\le t\\le 2\\pi\\right\\}',
    S: '\\left\\{\\left(x,y,z\\right)\\mid x^2+y^2+z^2=1\\right\\}',
    T: '\\left\\{\\left(\\sin u\\cos v,\\sin u\\sin v,\\cos u\\right)\\mid 0\\le u\\le\\pi,0\\le v\\le 2\\pi\\right\\}',
    D: '\\left\\{\\left(r\\cos\\theta,r\\sin\\theta\\right)\\mid 0\\le r\\le1,0\\le\\theta\\le2\\pi\\right\\}',
    V: '\\left\\{\\left(x,y,z\\right)\\mid x^2+y^2+z^2\\le1\\right\\}',
  }
  const kind = (l: string) => integralKinds(l, regions).map((k) => k.kind)
  check('定積分', kind('\\int_{0}^{1}x\\,dx'), ['定積分'])
  check('累次積分', kind('\\int_{0}^{1}\\int_{0}^{x}xy\\,dy\\,dx'), ['累次積分（2 重）'])
  check('スカラー場の線積分（等式の曲線）', kind('\\int_{C}x^2\\,ds'), ['スカラー場の線積分（弧長についての線積分）'])
  check('ベクトル場の線積分（∮）', kind('\\oint_{C}\\left(-y,x\\right)\\cdot d\\mathbf{r}'), ['ベクトル場の線積分'])
  check('座標についての線積分', kind('\\int_{C}-y\\,dx+x\\,dy'), ['座標についての線積分（P dx + Q dy の形）'])
  check('空間の曲線', integralKinds('\\int_{P}z\\,ds', regions)[0]?.region, '媒介変数表示の空間の曲線（媒介変数 t）')
  // 同じ区間のくり返しも、区間の数だけの次元
  check('[0,1]^4 の次元', integralKinds('\\iiiint_{[0,1]^4}xyzw\\,dx\\,dy\\,dz\\,dw').map((k) => [k.kind, k.region])[0], ['4 重積分（4 次元の体積）', '区間の直積（4 次元の範囲）'])
  check('[0,1]^2×[0,2] の次元', integralKinds('\\iiint_{\\left[0,1\\right]^{2}\\times[0,2]}1\\,dx\\,dy\\,dz')[0]?.region, '区間の直積（空間の領域）')
  check('[0,1]^2 の次元', integralKinds('\\iint_{[0,1]^2}xy\\,dx\\,dy')[0]?.region, '区間の直積（平面の領域）')
  check('[0,1] の次元', integralKinds('\\int_{[0,1]}x\\,dx')[0]?.region, '区間')
  check('スカラー場の面積分（等式の曲面）', integralKinds('\\iint_{S}1\\,dS', regions)[0]?.region, '等式で書いた曲面（集合の書き方。媒介変数を使わない）')
  check('ベクトル場の面積分', kind('\\oiint_{T}\\left(x,y,z\\right)\\cdot d\\mathbf{S}'), ['ベクトル場の面積分'])
  check('極座標の 2 重積分', kind('\\iint_{D}1\\,dA'), ['2 重積分（平面の領域の上の積分）'])
  check('媒介変数についての積分', kind('\\iint_{D}r\\,dr\\,d\\theta'), ['媒介変数についての積分'])
  check('発散の体積分', kind('\\iiint_{V}\\nabla\\cdot\\left(x,y,z\\right)\\,dV'), ['3 重積分（体積分）: 発散 ∇ · F の体積分'])
  // ∬ で書いても、範囲が曲線なら線積分（記号ではなく範囲で決める）
  check('記号に依らない', kind('\\iint_{C}1\\,ds'), ['スカラー場の線積分（弧長についての線積分）'])
  check('2 つの積分', kind('\\int_{C}1\\,ds+\\iiint_{V}1\\,dV').length, 2)
  check('範囲が空', kind('\\iint_{Q}1\\,dA'), ['範囲を書くと決まります'])
  // 集合の関数の定義 μ(A) = ∫_A … の A は、空の欄でなく、渡す集合（文書 41 の CG9）。値の行・違う名前の範囲は今までどおり
  check('渡した集合の上', kind('\\mu\\left(A\\right)=\\int_A\\left(x+y\\right)\\,dA'), ['渡した集合の上の積分'])
  check('渡していない範囲', kind('\\mu\\left(A\\right)=\\int_Q\\left(x+y\\right)\\,dA'), ['範囲を書くと決まります'])
  check('渡していない範囲（値の行）', kind('\\int_A\\left(x+y\\right)\\,dA'), ['範囲を書くと決まります'])
}

// 等式で書いた曲線・曲面（媒介変数なし）の上の積分の図: 幕・殻を、集合の条件のまま描く
{
  setRegions({ C: '\\left\\{\\left(x,y\\right)\\mid x^2+y^2=1\\right\\}', S: '\\left\\{\\left(x,y,z\\right)\\mid x^2+y^2+z^2=1\\right\\}' })
  const drawn = (l: string) => {
    const d = integralDisplay(l)
    return d === null || 'error' in d ? d : latexToText(d.latex)
  }
  check('等式の曲線の上の幕', drawn('\\int_{C}x^2\\,ds'), '⦃(x,y,z)∣x^(2)+y^(2)=1, min (0,x^(2))<=z<= max (0,x^(2))⦄')
  check('等式の曲面を値の色で', drawn('\\iint_{S}z\\,dS'), '⦃(x,y,z,z)∣x^(2)+y^(2)+z^(2)=1⦄')
  check('等式の曲線を値の色で', (() => {
    const d = integralDisplay('\\int_{C}x\\,ds', 1, 1, true, true)
    return d && !('error' in d) ? latexToText(d.latex) : d
  })(), '⦃(x,y,x)∣x^(2)+y^(2)=1⦄')
  check('P dx + Q dy の幕', String(drawn('\\int_{C}-y\\,dx+x\\,dy')).includes('(-y)(- @diff(y)'), true)
  setRegions({})
}

// 外部 LaTeX の貼り付けと計算エンジン用の変換を確認する。
{
  const raw = String.raw
  const compact = (s: string) => latexToText(s).replace(/\s+/g, '')
  const pasted: [string, string, string][] = [
    ['方程式', raw`$$y=\displaystyle\frac{x^2-1}{x+1}$$`, raw`y=\frac{x^2-1}{x+1}`],
    ['連立方程式', raw`\begin{align*}x+y&=3\tag{1}\\[.5em] x-y&=1\nonumber\end{align*}`, 'x+y=3,x-y=1'],
    ['連立不等式', raw`\[\begin{gathered}x^2+y^2\leq1\\*[-2pt]y\geq0\end{gathered}\]`, raw`x^2+y^2\le1,y\ge0`],
    ['波括弧の連立', raw`\begin{cases}x+y=3\\x-y=1\end{cases}`, 'x+y=3,x-y=1'],
    ['配列で整列した連立', raw`\left\{\begin{array}{rcl} x+y&=&3\\x-y&=&1\end{array}\right.`, 'x+y=3,x-y=1'],
    ['alignat で整列した連立', raw`\begin{alignat*}{1}x+y&=3\\x-y&=1\end{alignat*}`, 'x+y=3,x-y=1'],
    ['横に整列した連立', raw`\begin{aligned}x&=2 & y&=1\end{aligned}`, 'x=2,y=1'],
    ['行末にカンマのある連立', raw`\begin{aligned}x&=2,\\ y&=1,\end{aligned}`, 'x=2,y=1'],
    ['横の整列組にカンマがある連立', raw`\begin{aligned}x&=2, & y&=1 &,\quad z&=0\end{aligned}`, 'x=2,y=1,z=0'],
    ['場合分け', raw`\[f(x)=\begin{cases}x^2&\text{for }x<0\\x&\text{Otherwise.}\end{cases}\]`, raw`f(x)=\begin{cases}x^2&x<0\\x&\text{otherwise}\end{cases}`],
    ['場合分けの文字の積', raw`\begin{cases}1&for<0\\2&\text{otherwise}\end{cases}`, '@cases(1,for<0;2)'],
    ['定積分とコメント', raw`\begin{equation}\int_0^x t^2\,% differential follows
      \mathrm{d}t\label{eq:integral}\end{equation}`, raw`\int_0^x t^2\,dt`],
    ['広義積分', raw`\[\int_0^\infty e^{-t}\,\mathrm{d}t\]`, raw`\int_0^\infty e^{-t}\,dt`],
    ['立体の微分要素', raw`\[\int_0^1 x^2\thinspace\mathrm{dx}\]`, raw`\int_0^1x^2\,dx`],
    ['ギリシャ文字の微分要素', raw`\[\int_0^\pi\sin\theta\,\mathrm{d\theta}\]`, raw`\int_0^\pi\sin\theta\,\mathrm{d}\theta`],
    ['二重積分', raw`$$\int_0^1\int_0^x xy\,\mathrm{d}y\,\mathrm{d}x$$`, raw`\int_0^1\int_0^x xy\,dy\,dx`],
    ['三重積分', raw`\[\iiint_{[0,1]^3}xyz\,\mathrm{d}V\]`, raw`\iiint_{[0,1]\times[0,1]\times[0,1]}xyz\,dV`],
    ['線積分', raw`\(\oint_{\{(\cos t,\sin t)\mid 0\le t\le2\pi\}}(-y,x)\cdot\mathrm{d}\mathbf{r}\)`, raw`\oint_{\{(\cos t,\sin t)\mid0\le t\le2\pi\}}(-y,x)\cdot d\vec{r}`],
    ['流束積分', raw`\[\oiint_{\{(x,y,z)\mid x^2+y^2+z^2=1\}}(x,y,z)\cdot\mathrm{d}\mathbf{S}\]`, raw`\oiint_{\{(x,y,z)\mid x^2+y^2+z^2=1\}}(x,y,z)\cdot d\vec{S}`],
    ['微分', raw`$\frac{\mathrm{d}}{\mathrm{d}x}(x^3)$`, raw`\frac{d}{dx}(x^3)`],
    ['混合偏微分', raw`$$\frac{\partial^2}{\partial x\,\partial y}(x^2y^2)$$`, raw`\frac{\partial^2}{\partial x\partial y}(x^2y^2)`],
    ['片側極限', raw`\(\lim_{x\to0^+}\frac{\sin x}{x}\)`, raw`\lim_{x\to0^+}\frac{\sin x}{x}`],
    ['連立微分方程式', raw`\begin{align}\frac{dx}{dt}&=-y\\\frac{dy}{dt}&=x\end{align}`, raw`\frac{dx}{dt}=-y,\frac{dy}{dt}=x`],
    ['2 階常微分方程式', raw`\begin{equation*}\dfrac{\mathrm d^{2}y}{\mathrm dx^{2}}+y=0\end{equation*}`, raw`\frac{d^2y}{dx^2}+y=0`],
    ['3D の立体集合', raw`\[\left\{(x,y,z)\in\mathbb R^3\,\middle|\,x^2+y^2+z^2\le1\right\}\]`, raw`\{(x,y,z)\in\mathbb{R}^3\mid x^2+y^2+z^2\le1\}`],
    ['3D の曲面集合', raw`\[\left\{(x,y,z)\,\middle|\,x^2+y^2+z^2=1\right\}\]`, raw`\{(x,y,z)\mid x^2+y^2+z^2=1\}`],
    ['3D の平面集合', raw`\[\left\{(x,y,0)\ \middle\vert\ x^2+y^2\leq1\right\}\]`, raw`\{(x,y,0)\mid x^2+y^2\le1\}`],
    ['3D の曲線集合', raw`\[\left\{(\cos t,\sin t,t):0\le t\le2\pi\right\}\]`, raw`\{(\cos t,\sin t,t)\mid0\le t\le2\pi\}`],
    ['3D の点集合', raw`\[\{(x,y,z)\mid x^2=1,\ y=0,\ z=0\}\]`, raw`\{(x,y,z)\mid x^2=1,y=0,z=0\}`],
    ['ベクトル解析の回転', raw`\begin{displaymath}\nabla\times\left(-y,x,0\right)\end{displaymath}`, raw`\nabla\times(-y,x,0)`],
    ['ベクトル解析の発散', raw`\[\nabla\cdot\left(x^2,y^2,0\right)\]`, raw`\nabla\cdot(x^2,y^2,0)`],
    ['3D の発散の等値面', raw`\[\nabla\cdot\left(x^2,y^2,z^2\right)=0\]`, raw`\nabla\cdot(x^2,y^2,z^2)=0`],
    ['行列と行列式', raw`\begin{equation*}\det\begin{bmatrix}x&1\\[4pt]1&x\end{bmatrix}\end{equation*}`, raw`\det\begin{bmatrix}x&1\\1&x\end{bmatrix}`],
    ['配列で書いた行列', raw`\[\det\left[\begin{array}{cc}x&1\\1&x\end{array}\right]\]`, raw`\det\begin{bmatrix}x&1\\1&x\end{bmatrix}`],
    ['縦線で囲んだ配列の行列式', raw`y=\left\lvert\begin{array}{rr}x&1\\1&x\end{array}\right\rvert`, raw`y=\begin{vmatrix}x&1\\1&x\end{vmatrix}`],
    ['分数の内側の行列', raw`\begin{aligned}y&=\frac{\det\begin{pmatrix}x&1\\1&x\end{pmatrix}}{2}\end{aligned}`, raw`y=\frac{\det\begin{pmatrix}x&1\\1&x\end{pmatrix}}{2}`],
    ['折り返し', raw`\begin{equation}\begin{split}y&=x^2\\&\quad+2x+1\end{split}\end{equation}`, 'y=x^2+2x+1'],
    ['multline での折り返し', raw`\begin{multline}y=x^2\\+2x+1\end{multline}`, 'y=x^2+2x+1'],
    ['aligned での折り返し', raw`\begin{aligned}y&=x^2\\&\quad-2x+1\end{aligned}`, 'y=x^2-2x+1'],
    ['エスケープされたパーセント', raw`$y=50\%x$`, raw`y=50\%x`],
    ['既存の剰余記法', raw`y=\sin x%%3`, raw`y=\sin x\bmod3`],
  ]
  for (const [label, source, expected] of pasted) {
    const latex = clipboardLatex(null, source)
    check(label, latex === null ? null : compact(latex), compact(expected))
    check(label + '（変換器に直接渡す）', compact(source), compact(expected))
  }
  check('通常のテキストは MathLive に任せる', clipboardLatex(null, 'y = sin(x) + 1/2'), null)
  const bracedSystem = raw`\left\{\begin{array}{rcl}x+y&=&3\\x-y&=&1\end{array}\right.`
  const alignedSystem = raw`\left\{\begin{aligned}x+y&= 3\\x-y&= 1\end{aligned}\right.`
  check('貼り付けた連立の波括弧と等号の揃えを保つ', clipboardLatex(null, bracedSystem), alignedSystem)
  check('保存済みの連立でも表示をそろえる', formatBracedArraySystem(bracedSystem.replace('\\{', '\\lbrace')), alignedSystem)
  const nestedSystem = raw`\left\{\begin{array}{r c l}x&\leq&y\\z&=&\det\begin{pmatrix}x&1\\1&y\end{pmatrix}\end{array}\right.`
  const nestedAligned = raw`\left\{\begin{aligned}x&\leq y\\z&= \det\begin{pmatrix}x&1\\1&y\end{pmatrix}\end{aligned}\right.`
  check('連立の中にある行列の & と改行を保つ', formatBracedArraySystem(nestedSystem), nestedAligned)
  check('連立の中の不等号と行列は同じ式になる', compact(nestedAligned), compact(nestedSystem))
  const otherArray = raw`\left\{\begin{array}{rcl}x&y&z\\1&2&3\end{array}\right.`
  check('関係記号のない配列はそのまま表示する', formatBracedArraySystem(otherArray), otherArray)
  check('保存済みの剰余', latexToText('y=x%%3'), 'y=x%%3')
  check('旧形式の式の % を勝手に消さない', latexToText('y=x%3'), 'y=x%3')
  const clipboard = (entries: Record<string, string>) => ({ getData: (type: string) => entries[type] ?? '' }) as DataTransfer
  check('LaTeX 形式を優先', clipboardLatex(clipboard({ 'text/x-latex': raw`\frac12`, 'text/plain': '1/2' }), null), raw`\frac12`)
  check('明示的な LaTeX の %% もコメント', clipboardLatex(clipboard({ 'text/x-latex': 'y=x%% note\n+1' }), null), 'y=x\n+1')
  check('MathLive 形式は維持', clipboardLatex(clipboard({ 'application/json+mathlive': '[]', 'application/x-latex': 'x^2' }), null), null)
  const atLimit = 'x'.repeat(MAX_MATH_PASTE_LENGTH)
  const overLimit = atLimit + 'x'
  check('上限ちょうどの貼り付けは許可', isMathPasteTooLarge(null, atLimit), false)
  check('メニューからの長文は拒否', isMathPasteTooLarge(null, overLimit), true)
  for (const type of ['text/plain', 'application/x-latex', 'text/x-latex', 'text/latex']) {
    check(`${type} の長文は拒否`, isMathPasteTooLarge(clipboard({ [type]: overLimit }), null), true)
  }
  for (const type of ['application/json+mathlive', 'application/json']) {
    check(`${type} の通常サイズは許可`, isMathPasteTooLarge(clipboard({ [type]: overLimit, 'text/plain': 'x' }), null), false)
    check(`${type} の巨大なデータは拒否`, isMathPasteTooLarge(clipboard({ [type]: 'x'.repeat(256 * 1024 + 1), 'text/plain': 'x' }), null), true)
  }
}

// 片側の指定と累次積分の別表記。計算・分類・積分の図で同じ意味になる。
{
  const raw = String.raw
  const compact = (latex: string) => latexToText(latex).replace(/\s/g, '')
  const limits: [string, string][] = [
    [raw`\lim_{x\downarrow0}\frac{1}{x}`, '@lim(x,0,1)((1)/(x))'],
    [raw`\lim_{x\uparrow0}\frac{1}{x}`, '@lim(x,0,-1)((1)/(x))'],
    [raw`\lim_{x→-1-0}\frac{1}{x+1}`, '@lim(x,-1,-1)((1)/(x+1))'],
    [raw`\lim_{x\to2+}x`, '@lim(x,2,1)x'],
    [raw`\lim^+_{x\to0}\frac{|x|}{x}`, '@lim(x,0,1)((abs(x))/(x))'],
    [raw`\lim_{x\to2,\,2<x}x^2`, '@lim(x,2,1)x^(2)'],
    [raw`\lim_{x\to(2),\, x<2}x^2`, '@lim(x,(2),-1)x^(2)'],
    [raw`\lim_{\substack{x\to0\\x<0}}\frac{|x|}{x}`, '@lim(x,0,-1)((abs(x))/(x))'],
    [raw`\lim_{n\to\infty,n\in\mathbb N}\frac{1}{n}`, '@seqlim(n,∞)((1)/(n))'],
    // 日本式の片側極限 x → −0 は左から（2026-12-08 の Q9。前は 0 への両側の極限）
    [raw`\lim_{x\to-0}x`, '@lim(x,0,-1)x'],
  ]
  for (const [latex, expected] of limits) check(latex, compact(latex), expected)
  for (const latex of [raw`\lim_{x\downarrow0^-}x`, raw`\lim_{x\to0,\,x<1}x`, raw`\lim^2_{x\to0}x`]) {
    try {
      latexToText(latex)
      check('矛盾・誤記 ' + latex, '受理', 'エラー')
    } catch {
      check('矛盾・誤記 ' + latex, 'エラー', 'エラー')
    }
  }

  const double = raw`\int_0^1\int_0^x xy\,dy\,dx`
  const triple = raw`\int_0^1\int_0^x\int_0^y xyz\,dz\,dy\,dx`
  const integrals: [string, string, number][] = [
    [raw`\int_0^1 \left[\int_0^x xy\,dy\right]dx`, double, 2],
    [raw`\int_0^1 [\int_0^x xy\,dy]dx`, double, 2],
    [raw`\int_0^1 dx\,\int_0^x dy\,xy`, double, 2],
    [raw`\int_0^1 \mathrm{dx}\,\int_0^x xy\,\mathrm{dy}`, double, 2],
    [raw`\int_0^1 dx\,\left[\int_0^x dy\,xy\right]`, double, 2],
    [raw`\int_0^1\!dx\,\int_0^x\!dy\,\int_0^y\!dz\,xyz`, triple, 3],
    [raw`\int_0^1\displaylimits\!\int_0^x xy\,dy\,dx`, double, 2],
  ]
  for (const [latex, expected, depth] of integrals) {
    check(latex, compact(latex), compact(expected))
    check(latex + ' の分類', integralKinds(latex).map((v) => v.kind), [`累次積分（${depth} 重）`])
    const view = integralDisplay(latex)
    const reference = integralDisplay(expected)
    check(latex + ' の図', view && ('latex' in view ? view.latex : view.error), reference && 'latex' in reference ? reference.latex : null)
  }
  const spaced = raw`\int_0^1\!(\int_0^x xy\,dy)\,dx`
  check('前に空白がある括弧付き定積分の分類', integralKinds(spaced).map((v) => v.kind), ['累次積分（2 重）'])
  check('微分要素を前に置いたときの加算の範囲', compact(raw`\int_0^1 dx\,\int_0^x dy\,(x+y)+1`), compact(raw`\int_0^1\int_0^x(x+y)\,dy\,dx+1`))
}

// スライダーの値の条件（不等式だけの行）
{
  check('ab > 1', JSON.stringify(paramConditions('ab>1')), JSON.stringify([{ parts: ['ab', '1'], rels: ['>'] }]))
  check('連鎖とカンマ', JSON.stringify(paramConditions('0<a<1,\\ b\\ge1')), JSON.stringify([{ parts: ['0', 'a', '1'], rels: ['<', '<'] }, { parts: ['b', '1'], rels: ['>='] }]))
  check('かつ', paramConditions('a<b\\land b<2')?.length, 2)
  check('等式は条件でない', paramConditions('a=1'), null)
  check('集合は条件でない', paramConditions('\\left\\{(x,y)\\mid x<a\\right\\}'), null)
  check('成り立つ', conditionHolds(['<', '<'], [0, 0.5, 1]), true)
  check('境目（<）', conditionHolds(['<'], [1, 1]), false)
  check('境目（≤）', conditionHolds(['<='], [1, 1]), true)
  check('値が無い', conditionHolds(['>'], [NaN, 1]), false)
}

// 略した書き方の条件の行（2026-12-08 の AB2b。調べた表の A7・A8・A10・H3・Q2）
{
  const pc = (s: string) => JSON.stringify(paramConditions(s))
  const want = (...cs: object[]) => JSON.stringify(cs)
  // A8: 0 < a, b < 1 は「0 < a < 1 かつ 0 < b < 1」（前は 0 < a と b < 1 に分けていた）
  check('A8 0 < a, b < 1', pc('0<a,b<1'), want({ parts: ['0', 'a', '1'], rels: ['<', '<'] }, { parts: ['0', 'b', '1'], rels: ['<', '<'] }))
  check('A8 空白', pc('0<a,\\ b<1'), pc('0<a,b<1'))
  // A7: a, b > 0
  check('A7 a, b > 0', pc('a,b>0'), want({ parts: ['a', '0'], rels: ['>'] }, { parts: ['b', '0'], rels: ['>'] }))
  check('A7 0 ≤ a, b', pc('0\\le a,b'), want({ parts: ['0', 'a'], rels: ['<='] }, { parts: ['0', 'b'], rels: ['<='] }))
  // A10・H3: 添字・ギリシャ文字の名前
  check('A10 0 ≤ c₁, c₂ ≤ 1', pc('0\\le c_1,c_2\\le1'), want({ parts: ['0', 'c_1', '1'], rels: ['<=', '<='] }, { parts: ['0', 'c_2', '1'], rels: ['<=', '<='] }))
  check('A10 c_{12}', paramConditions('0\\le c_{12},c_{13}\\le1')?.map((c) => c.parts[1]), ['c_{12}', 'c_{13}'])
  check('H3 θ, φ', paramConditions('0\\le\\theta,\\varphi\\le1')?.map((c) => c.parts), [['0', '\\theta ', '1'], ['0', '\\varphi ', '1']])
  check('A10 \\hat{a}', paramConditions('0<\\hat{a},\\alpha<1')?.map((c) => c.parts[1]), ['\\hat {a}', '\\alpha '])
  // Q2: ∈ の範囲も条件の行（0 ≤ a ≤ 2 と同じ）
  check('Q2 a ∈ [0, 2]', pc('a\\in\\left[0,2\\right]'), pc('0\\le a\\le2'))
  check('Q2 裸の括弧', pc('a\\in[0,2]'), pc('0\\le a\\le2'))
  check('Q2 半開区間', pc('a\\in\\left(0,1\\right]'), want({ parts: ['0', 'a', '1'], rels: ['<', '<='] }))
  check('Q2 a, b ∈ [0, 2]', pc('a,b\\in\\left[0,2\\right]'), want({ parts: ['0', 'a', '2'], rels: ['<=', '<='] }, { parts: ['0', 'b', '2'], rels: ['<=', '<='] }))
  check('Q2 片側の無限', pc('a\\in\\left(0,\\infty\\right)'), want({ parts: ['0', 'a'], rels: ['<'] }))
  check('Q2 両側の無限', pc('a\\in\\left(-\\infty,1\\right)'), want({ parts: ['a', '1'], rels: ['<'] }))
  check('Q2 n ∈ ℕ（1 から）', pc('n\\in\\mathbb{N}'), want({ parts: ['1', 'n'], rels: ['<='], integer: 1 }))
  check('Q2 n ∈ ℤ', pc('n\\in\\mathbb{Z}'), want({ parts: ['n'], rels: [], integer: 0 }))
  check('Q2 a ∈ ℝ', pc('a\\in\\mathbb{R}'), want({ parts: ['a'], rels: [] }))
  check('Q2 範囲と不等式', pc('a\\in\\left[0,2\\right],\\ b>a'), want({ parts: ['0', 'a', '2'], rels: ['<=', '<='] }, { parts: ['b', 'a'], rels: ['>'] }))
  check('Q2 c₁, c₂ ∈ [0, 1]', paramConditions('c_1,c_2\\in\\left[0,1\\right]')?.map((c) => c.parts[1]), ['c_1', 'c_2'])
  // 条件でないもの
  check('Q2 集合の名前は条件でない', paramConditions('a\\in S'), null)
  check('Q2 ℚ は条件でない', paramConditions('a\\in\\mathbb{Q}'), null)
  check('Q2 式の ∈ は条件でない', paramConditions('2a\\in\\left[0,1\\right]'), null)
  check('Q2 並べた名前の後ろが不等式でない', paramConditions('a,b'), null)
  check('Q2 ∈ の後ろの名前の並び', paramConditions('a\\in\\left[0,1\\right],b'), null)
  // 今まで動いていた条件の行は変わらない
  check('連鎖はそのまま', pc('0\\le a\\le2'), want({ parts: ['0', 'a', '2'], rels: ['<=', '<='] }))
  check('連鎖と 2 つ目の条件（省略形でない）', pc('0<a<1,\\ b\\ge1'), want({ parts: ['0', 'a', '1'], rels: ['<', '<'] }, { parts: ['b', '1'], rels: ['>='] }))
  check('a < b, c < 1 も並べた名前の略（README の決まり。A8 と同じ形）', pc('a<b,c<1'), want({ parts: ['a', 'b', '1'], rels: ['<', '<'] }, { parts: ['a', 'c', '1'], rels: ['<', '<'] }))
  check('端に並べた名前があれば略さない', pc('0<a,b<a+1'), want({ parts: ['0', 'a'], rels: ['<'] }, { parts: ['b', 'a+1'], rels: ['<'] }))
  check('同じ名前は略さない', pc('0<a,a<1'), want({ parts: ['0', 'a'], rels: ['<'] }, { parts: ['a', '1'], rels: ['<'] }))
  // 式の中の略（集合の条件・連立）も、添字・ギリシャ文字の名前を読む（A10・H3）
  check('A10 集合', latexToText('\\left\\{c_1\\mathbf{u}+c_2\\mathbf{v}\\mid0\\le c_1,c_2\\le1\\right\\}'), latexToText('\\left\\{c_1\\mathbf{u}+c_2\\mathbf{v}\\mid0\\le c_1\\le1,0\\le c_2\\le1\\right\\}'))
  check('H3 集合', latexToText('\\left\\{\\left(\\cos\\theta,\\sin\\theta,\\varphi\\right)\\mid0\\le\\theta,\\varphi\\le1\\right\\}'), latexToText('\\left\\{\\left(\\cos\\theta,\\sin\\theta,\\varphi\\right)\\mid0\\le\\theta\\le1,0\\le\\varphi\\le1\\right\\}'))
  check('A10 端の名前が並べた名前（略さない）', latexToText('\\left\\{\\left(x,y\\right)\\mid0\\le c_1,c_2\\le c_1\\right\\}'), '⦃(x,y)∣0<=c_1,c_2<=c_1⦄')
  check('A10 添字の式は名前でない', latexToText('0<a_{n+1},a_n<1'), '0<a_(n+1),a_(n)<1')
}

// 第2段階: 積分の図と近似（#193 #195 #197 #179 #196 #199 #130 #178 #194 #207）
{
  const view = (latex: string, progress = 1, flat = true) => integralDisplay(latex, progress, 1, flat)
  const err = (v: ReturnType<typeof integralDisplay> | ReturnType<typeof riemannDisplay>) => (v && 'error' in v ? v.error : null)
  // #193: 微小区間の途中を 0 に丸めない
  const tiny = view('\\int_0^{0.0000004}1\\,dt', 0.5)
  check('#193 微小区間の途中', tiny && !('error' in tiny) && latexToText(tiny.partial!), latexToText('\\int_{\\left\\{\\left(t\\right)\\mid 0\\le t\\le 0.0000002\\right\\}}1\\,dt'))
  const far = view('\\int_{1000}^{1000.000004}1\\,dt', 0.5)
  check('#193 大きい基準値の近く', far && !('error' in far) && far.partial!.includes('1000.000002'), true)
  // #195: \intop・\smallint でも近似を作れる
  for (const sym of ['\\intop', '\\smallint']) {
    const r = riemannDisplay(`${sym}_0^1 t^2\\,dt`, 'simpson', 8)
    check(`#195 ${sym} の近似`, r && !('error' in r) && latexToText(r.sum), latexToText((riemannDisplay('\\int_0^1 t^2\\,dt', 'simpson', 8) as { sum: string }).sum))
  }
  // #197: 括弧で囲んだ内側の積分も、同じ領域
  const plain = view('\\int_0^1\\int_0^x y\\,dy\\,dx')
  for (const wrapped of ['\\int_0^1\\left(\\int_0^x y\\,dy\\right)dx', '\\int_0^1(\\int_0^x y\\,dy)dx']) {
    const w = view(wrapped)
    check(`#197 ${wrapped}`, w && !('error' in w) && w.latex, plain && !('error' in plain) && plain.latex)
  }
  // #196: 逆向きの不等号・片側ずつの条件でも、進み具合を動かせる
  const sq = (c: string) => view(`\\iint_{\\left\\{\\left(x,y\\right)\\mid ${c}\\right\\}}1\\,dA`, 0.5)
  const base = sq('0\\le x\\le1,0\\le y\\le1')
  for (const c of ['1\\ge x\\ge0,1\\ge y\\ge0', '0\\le x,x\\le1,0\\le y,y\\le1', 'x\\ge0,1\\ge x,y\\ge0,y\\le1']) {
    const v = sq(c)
    check(`#196 ${c}: 掃く変数`, v && !('error' in v) && v.sweep, 'x')
    check(`#196 ${c}: 途中の図`, v && !('error' in v) && latexToText(v.latex).includes('x<=0.5'), true)
  }
  check('#196 ふつうの書き方は今までどおり', base && !('error' in base) && base.sweep, 'x')
  // #199: 添字の付いた x_1 は座標の x ではない
  check('#199 積分の図', err(view('\\int_0^{x_1}t^2\\,dt')), null)
  check('#199 近似', err(riemannDisplay('\\int_0^{x_1}t^2\\,dt', 'simpson', 8)), null)
  check('#199 本当の座標 x は今までどおり描けない', err(view('\\int_0^{x}t^2\\,dt'))?.includes('積分の変数でない x'), true)
  // #194: 上の端と中身が同じ名前でも、上の端の x は座標（どちらの書き方も同じ扱い）
  check('#194 ∫_0^x x² dx', err(view('\\int_0^x x^2\\,dx')), err(view('\\int_0^x t^2\\,dt')))
  check('#194 近似も同じ', err(riemannDisplay('\\int_0^x x^2\\,dx', 'left', 4)), err(riemannDisplay('\\int_0^x t^2\\,dt', 'left', 4)))
  // #207: 内側と外側が同じ名前の累次積分は、内側を付け替えて三角形の領域
  const same = view('\\int_0^1\\int_0^x x\\,dx\\,dx')
  check('#207 同じ名前の累次積分', err(same), null)
  check('#207 同じ名前の累次積分: 2 重', same && !('error' in same) && /<=x<=1/.test(latexToText(same.latex)), true)
  // #207・#130: 括弧で囲んだ P dx + Q dy は、括弧なしと同じ
  const circle = '\\{(\\cos t,\\sin t)\\mid 0\\le t\\le2\\pi\\}'
  const bare = latexToText(`\\oint_{${circle}}-y\\,dx+x\\,dy`)
  for (const form of [`(-y\\,dx+x\\,dy)`, `\\left(-y\\,dx+x\\,dy\\right)`]) {
    check(`#130 ${form} の計算`, latexToText(`\\oint_{${circle}}${form}`), bare)
    const v = view(`\\oint_{${circle}}${form}`)
    check(`#207 ${form} の図`, err(v), null)
  }
  check('#130 ふつうの括弧の被積分関数は外さない', latexToText('\\int_0^1(x+1)\\,dx'), '@int(x,0,1)((x+1))')
  // #207: z 軸に平行な線でも幕を作る（x = 0 の平面の上なので、x 軸の向き）
  check('#207 縦の線の帯', (view('\\int_{\\{(0,0,t)\\mid 0\\le t\\le1\\}}1\\,ds', 1, false) as { curtain?: { e: number[] } }).curtain?.e, [1, 0, 0])
  check('座標の平面の上に無い曲線は値の色', (view('\\int_{\\{(\\cos t,\\sin t,t)\\mid 0\\le t\\le1\\}}1\\,ds', 1, false) as { valueColor?: boolean }).valueColor, true)
  // (x, x) のように同じ名前が 2 回ある組は、その名前を媒介変数にした曲線（対角線）
  check('(x, x) の線積分の図', err(view('\\int_{\\left\\{(x,x)\\mid 0\\le x\\le 1\\right\\}}x\\,ds')), null)
  check('(y, y, y) の線積分の図', err(view('\\int_{\\left\\{(y,y,y)\\mid 0\\le y\\le 1\\right\\}}y\\,ds')), null)
  check('(x, x, y) の面積分の図', err(view('\\iint_{\\left\\{(x,x,y)\\mid 0\\le x\\le 1,0\\le y\\le 1\\right\\}}1\\,dS')), null)
  // #178: 近似の Σ の添字は、利用者の k, j, m, p, q と重ねない。中身の Σ_{t=1}^3 の t は置き換えない
  const used = riemannDisplay('\\int_0^1(k+j+m+p+q+t)\\,dt', 'simpson', 8)
  const idx = used && !('error' in used) ? /\\sum_\{(\w)=/.exec(used.sum)?.[1] : null
  check('#178 添字は使っていない名前', idx !== null && !'kjmpqt'.includes(idx!), true)
  const inner = riemannDisplay('\\int_0^1\\sum_{t=1}^3 t\\,dt', 'simpson', 8)
  check('#178 中の Σ をこわさない', inner && !('error' in inner) && latexToText(inner.sum).includes('@at('), true)
  // #207: 添字の付いた t_1 は、積分の変数 t として置き換えない
  const sub = riemannDisplay('\\int_0^1 t_1 t\\,dt', 'simpson', 8)
  check('#207 t_1 を残す', sub && !('error' in sub) && latexToText(sub.sum).includes('t_1'), true)
  // #179: 上下の端が逆でも、図は小さいほうから大きいほう。等しければ図なし
  const rev = riemannDisplay('\\int_1^0 t^2\\,dt', 'simpson', 8)
  check('#179 逆向きの図の区間', rev && !('error' in rev) && latexToText(rev.latex).includes('(0)<=t<=(1)'), true)
  check('#179 逆向きの説明', rev && !('error' in rev) && rev.label.includes('符号を逆'), true)
  const eq = riemannDisplay('\\int_1^1 t^2\\,dt', 'left', 4)
  check('#179 等しい端', eq && !('error' in eq) && [eq.latex, eq.sum, eq.exact], ['', '0', '0'])
  const sym = riemannDisplay('\\int_a^b t^2\\,dt', 'left', 4)
  check('#179 文字の端は min・max', sym && !('error' in sym) && latexToText(sym.latex).includes('min'), true)
}

// 第2段階 2b: コーシーの主値 PV（ふつうの積分では主値を出さず、PV と書いたときだけ）
{
  for (const [input, want] of [
    ['\\operatorname{PV}\\int_{-1}^{1}\\frac{1}{t}\\,dt', '@pvint(t,-1,1)(((1)/(t)))'],
    ['\\mathrm{PV}\\int_{-1}^{1}\\frac{1}{t}\\,dt', '@pvint(t,-1,1)(((1)/(t)))'],
    ['\\mathrm{p.v.}\\int_{-1}^{2}\\frac{1}{t}\\,dt', '@pvint(t,-1,2)(((1)/(t)))'],
    ['PV\\int_{-1}^{1}\\frac{1}{t}\\,dt', '@pvint(t,-1,1)(((1)/(t)))'],
    ['\\operatorname{PV}\\left(\\int_{-1}^{1}\\frac{1}{t}\\,dt\\right)', '( @pvint(t,-1,1)(((1)/(t))) )'],
    ['\\int_{-1}^{1}\\frac{1}{t}\\,dt', '@int(t,-1,1)(((1)/(t)))'],
  ] as const) check(`PV ${input}`, latexToText(input), want)
  // 積分の前でなければ、P と V のまま
  check('PV の名前', latexToText('P V x'), 'PVx')
  for (const bad of ['\\operatorname{PV}\\int\\frac1t\\,dt', '\\operatorname{PV}\\iint_{[0,1]\\times[0,1]}x\\,dA']) {
    let msg = ''
    try {
      latexToText(bad)
    } catch (e) {
      msg = (e as Error).message
    }
    check(`PV は 1 重の定積分だけ ${bad}`, msg.includes('1 重の定積分'), true)
  }
  // 有限部分 f.p.（文書 41 の CG3）と、主値の書き方の揺れ
  for (const [input, want] of [
    ['\\mathrm{f.p.}\\int_0^2x^{-3/2}\\,dx', '@fpint(x,0,2)(x^(-3/2))'],
    ['\\operatorname{f.p.}\\int_0^2x^{-3/2}\\,dx', '@fpint(x,0,2)(x^(-3/2))'],
    ['\\operatorname{FP}\\int_1^{\\infty}s\\,ds', '@fpint(s,1,∞)(s)'],
    ['\\mathrm{Pf.}\\int_{-1}^{1}\\frac{1}{u^2}\\,du', '@fpint(u,-1,1)(((1)/(u^(2))))'],
    ['f.p.\\int_0^1\\frac1x\\,dx', '@fpint(x,0,1)(((1)/(x)))'],
    ['p.v.\\int_{-1}^1\\frac1x\\,dx', '@pvint(x,-1,1)(((1)/(x)))'],
    ['\\mathrm{v.p.}\\int_{-1}^1\\frac1x\\,dx', '@pvint(x,-1,1)(((1)/(x)))'],
  ] as const) check(`約束の印 ${input}`, latexToText(input), want)
  // 積分の前でなければ、f と p のまま
  check('f p の積', latexToText('f p x'), 'fpx')
  const part = integralDisplay('\\mathrm{f.p.}\\int_{0}^{2}x^{-2}\\,dx', 0.5, 1, true)
  check('f.p. の途中の積分は f.p. のまま', part && !('error' in part) && latexToText(part.partial!), '@fpint(x,0,1)(x^(-2))')
  const v = integralDisplay('\\operatorname{PV}\\int_{-1}^{2}\\frac{1}{t}\\,dt', 0.5, 1, true)
  check('PV の途中の積分', v && !('error' in v) && latexToText(v.partial!), '@pvint(t,-1,0.5)(((1)/(t)))')
  const r = riemannDisplay('\\operatorname{PV}\\int_{-1}^{2}\\frac{1}{t}\\,dt', 'left', 4)
  check('PV の近似は描かない', r !== null && 'error' in r, true)
}

// 第3段階: 場合分けの中の不等号で、スライダーの条件を区切らない（#200）
check('#200 場合分けの条件', paramConditions('\\begin{cases}1&a<0\\\\2&a\\ge0\\end{cases}<3')?.map((c) => [c.parts.length, c.rels]), [[2, ['<']]])
check('#200 連鎖はそのまま', paramConditions('0<a<3')?.map((c) => c.rels), [['<', '<']])
check('#200 場合分けと連鎖', paramConditions('\\begin{cases}1&a<0\\\\2&a\\ge0\\end{cases}<b<3')?.map((c) => c.rels), [['<', '<']])
check('#200 括弧の中の不等号も数えない', paramConditions('\\left(a+1\\right)<2')?.map((c) => c.rels), [['<']])

// 第4段階 4a: 教科書・貼り付けた LaTeX の書き方
// #187 数式スタイルの指定は読み飛ばす
for (const style of ['\\displaystyle', '\\textstyle', '\\scriptstyle', '\\scriptscriptstyle']) {
  check(`#187 ${style}`, latexToText(`y=${style} \\frac{1}{2}x`), latexToText('y=\\frac{1}{2}x'))
}
// #181 直立体の微分記号
for (const d of ['\\mathrm{d}t', '\\operatorname{d}t', '\\mathrm{dt}', '\\text{d}t', '\\operatorname{dt}', '\\mathit{d}t']) {
  check(`#181 ${d}`, latexToText(`\\int_0^1 t^2\\,${d}`), '@int(t,0,1)(t^(2))')
}
check('#181 重積分', latexToText('\\int_0^1\\int_0^1 xy\\,\\mathrm{dx}\\,\\mathrm{dy}'), latexToText('\\int_0^1\\int_0^1 xy\\,dx\\,dy'))
check('#181 名前の中の d', latexToText('\\int_0^1 d^2\\,\\mathrm{dd}'), '@int(d,0,1)(d^(2))')
check('#181 d で始まる名前は変えない', latexToText('\\mathrm{dim}'), '@dim')
// #163 添字・積分の変数の i（計算エンジンが中身の i を変数にする）
check('#163 Σ の i', latexToText('a=\\sum_{i=1}^5 i'), 'a= @sum(i,1,5) i')
check('#163 ∫ di', latexToText('a=\\int_0^1 i\\,di'), 'a= @int(i,0,1)(i)')
// #164 逆三角関数・底のある対数
check('#164 sin⁻¹', latexToText('a=\\sin^{-1}\\left(\\frac{1}{2}\\right)'), 'a= arcsin (((1)/(2)))')
check('#164 cos⁻¹', latexToText('a=\\cos^{-1}(1/2)'), 'a= arccos (1/2)')
check('#164 tan^-1', latexToText('y=\\tan^-1x'), 'y= arctan x')
check('#164 tanh⁻¹', latexToText('y=\\tanh^{-1}x'), 'y= arctanh x')
check('#164 sin² は 2 乗のまま', latexToText('y=\\sin^2 x'), 'y= sin ^(2)x')
check('#164 逆数は括弧で', latexToText('a=\\left(\\sin x\\right)^{-1}'), 'a=( sin x)^(-1)')
check('#164 log₂', latexToText('a=\\log_{2}8'), 'a= @logbase(2) 8')
check('#164 log₂(1/8)', latexToText('a=\\log_2\\left(\\frac{1}{8}\\right)'), 'a= @logbase(2) (((1)/(8)))')
check('#164 底のない log は常用対数のまま', latexToText('y=\\log x'), 'y= log x')
// #330・#337 括弧つきの指数は、括弧 2 重の ^((…)) で計算エンジンに届ける（エンジンが n 階導関数 f^{(2)}・逆関数 \sin^{(-1)} と読む）
check('#330 f^{(2)}(x)', latexToText('y=f^{(2)}(x)'), 'y=f^((2))(x)')
check('#330 y^{(4)} = y', latexToText('y^{\\left(4\\right)}=y'), 'y^((4))=y')
check('#337 \\sin^{(-1)}', latexToText('y=\\sin^{\\left(-1\\right)}\\left(x\\right)'), 'y= sin ^((-1))(x)')
check('#337 sin^(2) は 2 乗のまま（括弧 1 重）', latexToText('y=\\sin^2\\left(x\\right)'), 'y= sin ^(2)(x)')
let secError = ''
try {
  latexToText('a=\\sec^{-1}2')
} catch (e) {
  secError = (e as Error).message
}
check('#164 sec⁻¹ は書き方を案内', secError.includes('\\arccos\\left(\\frac{1}{x}\\right)'), true)
// L システムの文字列に使えない命令は、どの命令かを出す（文書 3 の I0）
let lsystemError = ''
try {
  latexToText(String.raw`\operatorname{lsystem}\left(\text{F},\text{F=F\alpha},60^{\circ},2\right)`)
} catch (e) {
  lsystemError = (e as Error).message
}
check('L システムの使えない文字', lsystemError, 'L システムの文字列に使えない文字があります（\\alpha）')

// 対象の積分を選ぶ（文書 12 の IV0。#198）: 図・途中の値・近似を、which 番目の積分に当てる
{
  setRegions({ C: '\\left\\{\\left(\\cos t,\\sin t\\right)\\mid 0\\le t\\le 2\\pi\\right\\}' })
  const ok = <T,>(v: T | { error: string } | null): T | null => (v && !('error' in (v as object)) ? (v as T) : null)
  const two = '\\int_0^1t\\,dt+\\int_0^2t\\,dt'
  const ts = integralTargets(two)
  check('IV0 2 つの積分', ts.map((t) => [t.index, t.label, t.kind]), [[0, '\\int _0^1t\\,dt', '定積分'], [1, '\\int _0^2t\\,dt', '定積分']])
  const second = ok(integralDisplay(two, 1, 1, true, false, undefined, 1))
  check('IV0 2 つ目の図の条件', second && latexToText(second.latex).includes('0<=t<=2'), true)
  check('IV0 2 つ目の途中の値の式', second && latexToText(second.partial!), latexToText('\\int_{\\left\\{\\left(t\\right)\\mid 0\\le t\\le 2\\right\\}}t\\,dt'))
  check('IV0 2 つ目の target', second?.target, { index: 1, count: 2, label: '\\int _0^2t\\,dt' })
  const first = ok(integralDisplay(two))
  check('IV0 省けば 1 つ目', first && latexToText(first.partial!), latexToText('\\int_{\\left\\{\\left(t\\right)\\mid 0\\le t\\le 1\\right\\}}t\\,dt'))
  check('IV0 範囲の外は 1 つ目', ok(integralDisplay(two, 1, 1, true, false, undefined, 5))?.target?.index, 0)
  const r = ok(riemannDisplay(two, 'left', 4, 1))
  check('IV0 2 つ目の近似の exact', r?.exact, '\\int_{0}^{2}t\\,dt')
  check('IV0 2 つ目の近似の幅', r?.sum.includes('\\frac{\\left(2\\right)-\\left(0\\right)}{4}'), true)
  check('IV0 近似を省けば 1 つ目', ok(riemannDisplay(two, 'left', 4))?.exact, '\\int_{0}^{1}t\\,dt')
  // 積の中の 2 つ目
  const prod = '2\\int_0^1t\\,dt\\cdot\\int_0^2t^2\\,dt'
  check('IV0 積の中の 2 つ', integralTargets(prod).length, 2)
  const p2 = ok(integralDisplay(prod, 1, 1, true, false, undefined, 1))
  check('IV0 積の 2 つ目の途中の値の式', p2 && latexToText(p2.partial!), latexToText('\\int_{\\left\\{\\left(t\\right)\\mid 0\\le t\\le 2\\right\\}}t^2\\,dt'))
  // 丸ごと内側の累次積分は外側に含める（3 つではなく 2 つ）
  const mixed = '\\int_0^1\\int_0^x xy\\,dy\\,dx+\\int_0^1x\\,dx'
  check('IV0 累次積分と定積分', integralTargets(mixed).map((t) => t.kind), ['累次積分（2 重）', '定積分'])
  check('IV0 累次積分の label', integralTargets(mixed)[0].label, '\\int _0^1\\int _0^xxy\\,dy\\,dx')
  check('IV0 1 つ目は立体', ok(integralDisplay(mixed))?.note.startsWith('領域の上の、高さが被積分関数の立体'), true)
  check('IV0 2 つ目は 1 変数の図', ok(integralDisplay(mixed, 1, 1, true, false, undefined, 1))?.note, '曲線と軸の間（面積が積分の値。橙は正の寄与、青は負の寄与）')
  // 端が c ± i∞ の積分は、区間でなく縦の直線
  const vertical = (l: string) => integralKinds(l)[0]
  for (const l of [String.raw`\int_{2-i\infty}^{2+i\infty}\frac{e^s}{s^2}ds`, String.raw`\frac1{2\pi i}\int_{2-i\,\infty}^{2+i\,\infty}F(s)e^{st}\,ds`]) {
    check(`縦の直線 ${l}`, [vertical(l).kind, vertical(l).region], ['複素積分（縦の直線）', '複素平面の縦の直線 Re s = 2（下から上へ、2 − i∞ から 2 + i∞ まで）'])
  }
  check('縦の直線: 文字の実部', vertical(String.raw`\int_{\sigma-i\infty}^{\sigma+i\infty}x^s\,ds`).region, '複素平面の縦の直線 Re s = σ（下から上へ、σ − i∞ から σ + i∞ まで）')
  check('縦の直線: 虚軸', vertical(String.raw`\int_{-i\infty}^{i\infty}\frac{dw}{w^2-1}`).region, '複素平面の縦の直線 Re w = 0（下から上へ、0 − i∞ から 0 + i∞ まで）')
  check('縦の直線: 下向き', vertical(String.raw`\int_{c+i\infty}^{c-i\infty}f(z)\,dz`).region, '複素平面の縦の直線 Re z = c（上から下へ、c + i∞ から c − i∞ まで）')
  for (const l of [String.raw`\int_{-\infty}^{\infty}e^{-x^2}dx`, String.raw`\int_{a}^{b}x\,dx`, String.raw`\int_{0}^{i}x\,dx`, String.raw`\int_{1-i\infty}^{2+i\infty}e^s\,ds`]) {
    check(`縦の直線でない ${l}`, vertical(l).kind, '定積分')
  }
  // 拡張した複素平面の間の写像の宣言
  for (const l of [String.raw`f:\widehat{\mathbb C}\to\widehat{\mathbb C},\ f(z)=\frac1z`, String.raw`f\colon\hat{\mathbb{C}}\to\hat{\mathbb{C}},\ z\mapsto\frac1z`]) check(l, latexToText(l), `${latexToText(String.raw`f(z)=\frac1z`)} @sphere`)
  // 非交和
  check('∐ 番号の範囲', latexToText(String.raw`\coprod_{i=1}^3A_i`).replace(/\s+/g, ''), '@coprod(i;1<=i<=3)A_(i)')
  check('∐ 番号の集合', latexToSetText(String.raw`\bigsqcup_{i\in\{1,2\}}\{i,2i\}`).replace(/\s+/g, ''), '@coprod(i;i∈⦃1,2⦄)⦃i,2i⦄')
  check('A⨿B', latexToText(String.raw`A\amalg B`).replace(/\s+/g, ''), 'A⨿B')
  // d/dx と ∂/∂x: 掛かる式に y があるときだけ、d に空白の印
  check('d/dx (y²)', latexToText(String.raw`\frac{d}{dx}(y^2)`), '@diff( x) (y^(2))')
  check('∂/∂x (y²)', latexToText(String.raw`\frac{\partial}{\partial x}(y^2)`), '@diff(x) (y^(2))')
  for (const l of [String.raw`\frac{d}{dx}(x^2)`, String.raw`\frac{d}{dx}(a^2)`, String.raw`\frac{d}{dx}y`, String.raw`\frac{dy}{dx}`, String.raw`\frac{d}{dx}\operatorname{sys}(x)`]) check(`印なし ${l}`, latexToText(l).includes('@diff(x)'), true)
  // 弧長 |dw|
  check('|dw|', latexToText(String.raw`\oint_{|w|=2}\frac{|dw|}{|w-1|^2}`).includes('{absd_w}'), true)
  // 数え方は integralKinds と同じ
  for (const l of [two, prod, mixed, '\\int_0^1 x\\left(\\int_0^x y\\,dy\\right)dx', '\\int_{C}1\\,ds+\\int_0^1x\\,dx']) {
    check(`IV0 数え方 ${l}`, integralTargets(l).length, integralKinds(l).length)
  }
  // 内側が中身の一部の積分は選べるが、描けない理由を出す
  const inner = integralDisplay('\\int_0^1 x\\left(\\int_0^x y\\,dy\\right)dx', 1, 1, true, false, undefined, 1)
  check('IV0 中身の一部の積分', inner !== null && 'error' in inner, true)
  // 曲線の上の P dx + Q dy は、続く項も 1 つの積分
  const form = integralTargets('\\oint_C-y\\,dx+x\\,dy+\\int_0^1x\\,dx')
  check('IV0 P dx + Q dy の label', form.map((t) => t.label), ['\\oint _C-y\\,dx+x\\,dy', '\\int _0^1x\\,dx'])
  const formParen = integralTargets('\\oint_C\\left(-y\\,dx+x\\,dy\\right)+\\int_0^1x\\,dx')
  check('IV0 括弧の P dx + Q dy の label', formParen.map((t) => t.label), ['\\oint _C\\left (-y\\,dx+x\\,dy\\right )', '\\int _0^1x\\,dx'])
  // 書いている途中の積分も 1 つと数える（1 つ目が読めなくても、2 つ目にずれない）
  check('IV0 書いている途中', integralTargets('\\int_0^1t+\\int_0^2t\\,dt').length, 2)
  check('IV0 書いている途中の 1 つ目は誤り', (() => { const v = integralDisplay('\\int_0^1t+\\int_0^2t\\,dt'); return v !== null && 'error' in v })(), true)
  check('IV0 積分が 1 つ', integralTargets('\\int_0^1t\\,dt').length, 1)
  check('IV0 積分なし', integralTargets('x^2'), [])
  setRegions({})
}

// 文書 12 の IV1: 累積関数の図（#167）・上端 < 下端・符号の色分け（D4）
{
  type View = Exclude<ReturnType<typeof integralDisplay>, null | { error: string }>
  const ok = (v: ReturnType<typeof integralDisplay>): View | null => (v && !('error' in v) ? v : null)
  const txt = (s: string | undefined) => (s === undefined ? undefined : latexToText(s).replace(/\s+/g, ''))
  const role = (v: View | null, r: string) => v?.extras?.find((e) => e.role === r)
  const F = String.raw`y=\int_0^x\sin t\,dt`
  // x₀ を入れた図（2D）: 条件は 0 ≤ t ≤ x₀。進み具合のスライダーは出さず、x₀ のスライダー
  const pi = ok(integralDisplay(F, 1, 1, true, false, undefined, 0, 3.14159265359))
  check('IV1 x₀ = π の条件', pi?.latex.includes(String.raw`0\le t\le 3.14159265359`), true)
  check('IV1 x₀ = π は向きのまま', pi?.accum?.reversed, false)
  check('IV1 進み具合は無い', pi?.sweep, undefined)
  check('IV1 F(x₀) の式', txt(pi?.accum?.value), '@int(t,0,3.14159265359)(sint)')
  check('IV1 値の行の式', pi?.accum?.formula, String.raw`F\left(x_0\right)=\int_{0}^{x_0}\sin t\,dt`)
  check('IV1 F′(x₀) の式', txt(pi?.accum?.slope), txt(String.raw`\left.\frac{d}{dx}\left(\int_{0}^{x}\sin t\,dt\right)\right|_{x=3.14159265359}`))
  check('IV1 行が y = F(x) を描いているので累積関数の曲線は足さない（2D）', role(pi, 'accum'), undefined)
  check('IV1 被積分関数の曲線', txt(role(pi, 'integrand')?.latex), '(((-5)+10t),sin((-5)+10t))')
  // x₀ < 下の端: 範囲は −2 ≤ t ≤ 0、向きが逆。図そのもの（正の寄与）は sin t ≤ y ≤ 0（sin は負で、向きも逆なので寄与は正）
  const neg = ok(integralDisplay(F, 1, 1, true, false, undefined, 0, -2))
  check('IV1 x₀ = −2 の条件', txt(neg?.latex), '⦃(t,y,z)∣(-2)<=t<=0,sint<=y<=0,z=0⦄')
  check('IV1 x₀ = −2 は reversed', neg?.accum?.reversed, true)
  check('IV1 x₀ = −2 の負の寄与', txt(role(neg, 'negative')?.latex), '⦃(t,y,z)∣(-2)<=t<=0,0<=y<=sint,z=0⦄')
  check('IV1 x₀ = −2 の値の式は向きのまま', txt(neg?.partial), '@int(t,0,(-2))(sint)')
  check('IV1 x₀ = −2 の正の部分は min(0, f)', txt(neg?.parts?.positive), '@int(t,0,(-2))(min(0,sint))')
  // 数を返す計算（画面では計算エンジン）: 点・接線・縦の線を、数で入れる
  const num: NumberEval = (l) => (l.includes('\\frac{d}{dx}') ? 0.5 : l.startsWith('\\left.') ? 0.25 : 2)
  const nums = ok(integralDisplay(F, 1, 2, true, false, num, 0, 1))
  check('IV1 点', txt(role(nums, 'point')?.latex), '(1,2)')
  check('IV1 縦の線', txt(role(nums, 'guide')?.latex), '(1,0.25t)')
  check('IV1 接線は点を通る傾き F′', txt(role(nums, 'tangent')?.latex), `(1+${Number((2 / Math.sqrt(1.25)).toPrecision(12))}(2t-1),2+${Number((1 / Math.sqrt(1.25)).toPrecision(12))}(2t-1))`)
  check('IV1 F′ = f と言える', nums?.accum?.integrandAt, 0.25)
  check('IV1 F′ の値', nums?.accum?.slopeValue, 0.5)
  // 定義されない x₀（計算エンジンが NaN を返す）: 面積・点・接線を出さない
  const hole = ok(integralDisplay(String.raw`y=\int_1^x\frac{1}{t}\,dt`, 1, 1, true, false, () => NaN, 0, -1))
  check('IV1 定義されない x₀ は図を出さない', [hole?.latex, hole?.extras?.length, hole?.accum?.defined], ['', 0, false])
  // y = の無い形・F(x) = の定義の行・3D 表示: 累積関数の曲線を足す（y = の無い形は行が z = f(x, y)。3D 表示は幕と同じ xz 平面）
  const bare = ok(integralDisplay(String.raw`\int_0^x\sin t\,dt`, 1, 1, true, false, undefined, 0, 1))
  check('IV1 y = の無い形は累積関数の曲線を足す', txt(role(bare, 'accum')?.latex), '(((-5)+10t),@int(s,0,((-5)+10t))(sins))')
  const def = ok(integralDisplay(String.raw`F\left(x\right)=\int_0^x\sin t\,dt`, 1, 1, true, false, undefined, 0, 1))
  check('IV1 F(x) = の行は曲線を描いている', [def?.accum !== undefined, role(def, 'accum')], [true, undefined])
  const def3 = ok(integralDisplay(String.raw`F\left(x\right)=\int_0^x\sin t\,dt`, 1, 1, false, false, undefined, 0, 1))
  check('IV1 3D は xz 平面の上', [txt(def3?.latex), txt(role(def3, 'integrand')?.latex)], ['⦃(t,y,z)∣0<=t<=1,y=0,0<=z<=sint⦄', '(((-5)+10t),0,sin((-5)+10t))'])
  check('IV1 3D は累積関数の曲線を足す', role(def3, 'accum') !== undefined, true)
  // ほかの項がある行は、行のグラフが F でないので曲線を足す
  const more = ok(integralDisplay(String.raw`y=\int_0^x\sin t\,dt+x`, 1, 1, true, false, undefined, 0, 1))
  check('IV1 ほかの項がある行', role(more, 'accum') !== undefined, true)
  // 中身にも x がある形・上端が式の形（文は F′ だけ）
  const mixedX = ok(integralDisplay(String.raw`y=\int_0^x\left(x-t\right)\,dt`, 1, 1, true, false, num, 0, 2))
  check('IV1 中身の x にも x₀', [txt(mixedX?.accum?.value), mixedX?.accum?.integrandAt], ['@int(t,0,2)(((2)-t))', undefined])
  const sq = ok(integralDisplay(String.raw`y=\int_0^{x^2}\sin t\,dt`, 1, 1, true, false, num, 0, 1.5))
  check('IV1 上端 x²', [txt(sq?.accum?.value), sq?.accum?.integrandAt], ['@int(t,0,(1.5)^(2))(sint)', undefined])
  // x₀ を渡さない古い呼び出し・y や z も残る形は、今までの誤り
  check('IV1 x₀ が無ければ誤り', (integralDisplay(F) as { error: string }).error.startsWith('範囲か中身に、積分の変数でない x'), true)
  const xy = integralDisplay(String.raw`\int_0^x ty\,dt`, 1, 1, true, false, undefined, 0, 1)
  check('IV1 y も残る形は誤り', xy !== null && 'error' in xy, true)
  const dbl = integralDisplay(String.raw`\int_0^1\int_0^x y\,dy\,dx`, 1, 1, true, false, undefined, 0, 1)
  check('IV1 累次積分は今のまま', dbl !== null && !('error' in dbl) && dbl.accum, undefined)
  // 端がパラメータの積分は今のまま（進み具合あり）
  const par = ok(integralDisplay(String.raw`\int_0^a\sin t\,dt`, 0.5))
  check('IV1 端がパラメータ', [par?.sweep, par?.accum, txt(par?.latex)], ['t', undefined, '⦃(t,y,z)∣0<=t<=(0)+0.5((a)-(0)),0<=y<=sint,z=0⦄'])
  // 近似も同じ x₀
  const rv = riemannDisplay(F, 'left', 4, 0, -2)
  check('IV1 近似の x₀', rv && !('error' in rv) && [txt(rv.exact), rv.label.includes('上の端が下の端より小さい')], ['@int(t,0,(-2))(sint)', true])
  // 上端 < 下端の定数の端（1.2 の誤り）: 図は 0 ≤ x ≤ 1、値の式は向きのまま
  const back = ok(integralDisplay(String.raw`\int_1^0x\,dx`))
  check('IV1 ∫_1^0 の条件', txt(back?.latex), '⦃(x,y,z)∣0<=x<=1,x<=y<=0,z=0⦄')
  check('IV1 ∫_1^0 の値の式', txt(back?.partial), '@int(x,1,0)(x)')
  const backHalf = ok(integralDisplay(String.raw`\int_1^0x\,dx`, 0.5))
  check('IV1 ∫_1^0 の途中は 1 から下へ', [txt(backHalf?.latex), txt(backHalf?.partial)], ['⦃(x,y,z)∣0.5<=x<=1,x<=y<=0,z=0⦄', '@int(x,1,0.5)(x)'])
  // 符号の色分け: 正の部分・負の部分の集合が別々（値は画面で 2 と −2）
  const sin2 = ok(integralDisplay(String.raw`\int_0^{2\pi}\sin x\,dx`))
  check('IV1 正の寄与の集合', txt(sin2?.latex), '⦃(x,y,z)∣0<=x<=2pi,0<=y<=sinx,z=0⦄')
  check('IV1 負の寄与の集合', txt(role(sin2, 'negative')?.latex), '⦃(x,y,z)∣0<=x<=2pi,sinx<=y<=0,z=0⦄')
  check('IV1 正の部分・負の部分の式', [txt(sin2?.parts?.positive), txt(sin2?.parts?.negative)], ['@int(x,0,2pi)(max(0,sinx))', '@int(x,0,2pi)(min(0,sinx))'])
  // 主値は正の部分・負の部分を出さない
  const pvv = ok(integralDisplay(String.raw`\operatorname{PV}\int_{-1}^{2}\frac{1}{t}\,dt`))
  check('IV1 主値は部分なし', pvv?.parts, undefined)
}

// 論理回路の記法（文書 9 の BL1）
const bool = (l: string) => latexToText(booleanLatex(l)).replace(/\s+/g, '')
check('Σm と d', bool('F(A,B,C)=\\sum m\\left(1,3,5\\right)+\\sum d\\left(2,7\\right)'), 'F(A,B,C)=@minterms(1,3,5)+@dontcare(2,7)')
check('ΠM', bool('F(A,B)=\\prod M(0,2)'), 'F(A,B)=@maxterms(0,2)')
check('d だけ', bool('F(A,B)=\\sum m(1)+d(2)'), 'F(A,B)=@minterms(1)+@dontcare(2)')
check('上線・積・⊙', bool('A\\overline{B}+\\overline{A}B\\cdot C+A\\odot B'), 'Aconj(B)+conj(A)B*C+A⊙B')
check('\\mid の d は変えない', booleanLatex('\\{x\\mid(x)\\}'), '\\{x\\mid(x)\\}')
check('⊙ は論理式でも読める', latexToText('A\\odot B').replace(/\s+/g, ''), 'A⊙B')

// 極限の行の lim の後の式（#125: 見出しに書いた式を出す。aₙ・f(x) と決め打ちにしない）
check('#125 添字の数列', limitBody(String.raw`\lim_{n\to\infty}b_n`), 'b_n')
check('#125 c_n', limitBody(String.raw`\lim_{n\to\infty}c_n`), 'c_n')
check('#125 数列名のない式', limitBody(String.raw`\lim_{n\to\infty}\cos\left(2\pi n\right)`), String.raw`\cos \left (2\pi n\right )`)
check('#125 関数の極限', limitBody(String.raw`\lim_{x\to0^+}\frac{\sin x}{x}`), String.raw`\frac {\sin x}{x}`)
check('#125 \\limits・n∈ℕ', limitBody(String.raw`\lim\limits_{n\to\infty,\ n\in\mathbb{N}}a_{n+1}`), 'a_{n+1}')
check('#125 外の括弧', limitBody(String.raw`\left(\lim_{n\to\infty}\frac{1}{n}\right)`), String.raw`\frac {1}{n}`)
check('#125 極限の行でない', limitBody(String.raw`b_n=\left(-1\right)^n`), null)
check('#125 lim だけ（書いている途中）', limitBody(String.raw`\lim_{n\to\infty}`), null)

// 級数・広義積分の行の部分和 S_n・F(R)（文書 2 の X3）
check('X3 部分和', partialLatex(String.raw`\sum_{k=1}^{\infty}\frac{1}{k}`, true, 1, undefined, 'n'), String.raw`\sum_{k=1}^{n}\frac {1}{k}`)
check('X3 部分和（\\limits・外の括弧）', partialLatex(String.raw`\left(\sum\limits_{k=2}^\infty\frac{1}{k\ln k}\right)`, true, 1, undefined, 'n'), String.raw`\sum_{k=2}^{n}\frac {1}{k\ln k}`)
check('X3 上の端を R', partialLatex(String.raw`\int_1^{\infty}\frac{dx}{x}`, false, 1, undefined, 'R'), String.raw`\int_{1}^{R}\frac {dx}{x}`)
check('X3 下の端を R', partialLatex(String.raw`\int_0^1\frac{1}{x}\,dx`, false, -1, undefined, 'R'), String.raw`\int_{R}^{1}\frac {1}{x}\,dx`)
check('X3 分けた積分', partialLatex(String.raw`\int_0^\infty\frac{dx}{x}`, false, -1, '1', 'R'), String.raw`\int_{R}^{1}\frac {dx}{x}`)
check('EL15 部分積', partialLatex(String.raw`\prod_{k=1}^{\infty}\left(1+\frac{1}{k}\right)`, true, 1, undefined, 'n'), String.raw`\prod_{k=1}^{n}\left (1+\frac {1}{k}\right )`)
check('X3 Σ の行でない', partialLatex(String.raw`\int_0^1 x\,dx`, true, 1, undefined, 'N'), null)
check('X3 端の無い Σ', partialLatex(String.raw`\sum a_k`, true, 1, undefined, 'N'), null)

// ∃・∀ の頭: 普通の括弧・半開区間・\lbrack・区切りの無い形も、自動拡大括弧と同じに読む（文書 13 の RL0。#145）
const quant = (s: string) => latexToText(s).replace(/\s+/g, '')
for (const src of [
  '\\exists a\\in[0,1],x=a',
  '\\exists a\\in\\left[0,1\\right],x=a',
  '\\exists a\\in\\lbrack0,1\\rbrack,x=a',
  '\\exists a\\in\\left[0,1\\right]\\left(x=a\\right)',
  '\\exists a\\in[0,1]:x=a',
  '\\exists a\\in[0,1]\\colon x=a',
  '\\exists a\\in[0,1]\\,x=a',
]) {
  check(`#145 ${src}`, quant(src), '@exists(a,0,1)x=a')
}
// 開いた端は、範囲を集合で書いた頭に（文書 26 の SN2）。無限の端は、括弧がどれでも開いた端とみなさない
for (const [src, want] of [
  ['\\exists a\\in(0,1],x=a', '@exists(a∈(0,1])x=a'],
  ['\\exists a\\in\\left(0,1\\right],x=a', '@exists(a∈(0,1])x=a'],
  ['\\exists a\\in\\left[0,1\\right),x=a', '@exists(a∈[0,1))x=a'],
  ['\\forall a\\in\\left(0,\\frac{1}{2}\\right),x>a', '@forall(a∈(0,((1)/(2))))x>a'],
  ['\\nexists a\\in(0,1),x=a', '¬@exists(a∈(0,1))x=a'],
  ['\\exists a,b\\in(0,1),x=a+b', '@exists(a∈(0,1))@exists(b∈(0,1))x=a+b'],
  ['\\exists a\\in(f(0),1)\\left(x=a\\right)', '@exists(a∈(f(0),1))x=a'],
  ['\\exists a\\in(0,\\infty),x=a', '@exists(a∈(0,∞))x=a'],
  ['\\exists a\\in(-\\infty,0),x=a', '@exists(a∈(-∞,0))x=a'],
  ['\\exists a\\in(-\\infty,0],x=a', '@exists(a,-∞,0)x=a'],
  ['\\exists a\\in(-\\infty,\\infty),x=a', '@exists(a)x=a'],
  ['\\{x\\mid\\exists t\\in(0,1),x=t^2\\}', '⦃x∣@exists(t∈(0,1))x=t^(2)⦄'],
  // 区間・ℝ のほかの範囲（文書 26 の SN7）
  ['\\exists k\\in\\{0,1,2\\},x=k', '@exists(k∈⦃0,1,2⦄)x=k'],
  ['\\exists k\\in\\left\\{0,1\\right\\}\\left(x=k\\right)', '@exists(k∈⦃0,1⦄)x=k'],
  ['\\exists k\\in\\{1,\\dots,4\\}:x=k', '@exists(k∈⦃1,2,3,4⦄)x=k'],
  ['\\exists t\\in[0,1]\\cup(2,3],x=2t', '@exists(t∈[0,1]∪(2,3])x=2t'],
  ['\\exists n\\in\\mathbb Z,x=2n+1', '@exists(n∈ℤ)x=2n+1'],
  ['\\forall n\\in\\mathbb{N}:x<n', '@forall(n∈ℕ)x<n'],
  ['\\exists a\\in A,x^2=a', '@exists(a∈A)x^(2)=a'],
  ['\\exists a\\in A\\cap B,x=a', '@exists(a∈A∩B)x=a'],
  ['\\exists t\\in\\mathbb R\\setminus\\{0\\},xt=1', '@exists(t∈ℝ∖⦃0⦄)xt=1'],
  ['\\exists t\\in[0,2x],y=t', '@exists(t,0,2x)y=t'],
  ['\\exists(a,b)\\in[0,1]\\times\\{0,1\\},x=a+b', '@exists((a,b)∈[0,1]×⦃0,1⦄)x=a+b'],
  ['\\nexists\\left(a,b\\right)\\in R,x=a+b', '¬@exists((a,b)∈R)x=a+b'],
  ['\\exists a,b\\in\\{0,1\\},(x,y)=(a,b)', '@exists(a∈⦃0,1⦄)@exists(b∈⦃0,1⦄)(x,y)=(a,b)'],
  ['\\exists k\\in\\emptyset,x=k', '@exists(k∈∅)x=k'],
  ['\\{x\\mid\\exists t\\in\\{u\\mid u^2<2\\},x=t\\}', '⦃x∣@exists(t∈⦃u∣u^(2)<2⦄)x=t⦄'],
] as const) {
  check(`SN2 ${src}`, quant(src), want)
}
check('#145 範囲に分数', quant('\\exists a\\in[-1,\\frac{1}{2}],x=a'), '@exists(a,-1,((1)/(2)))x=a')
check('#145 中身に ∧', quant('\\exists a\\in[0,1],x=a\\land y=a\\land z=0'), '@exists(a,0,1)x=a∧y=a∧z=0')
check('#145 ∀ と ∨', quant('\\forall a\\in\\left[0,1\\right],x\\le a\\lor x>a'), '@forall(a,0,1)x<=a∨x>a')
check('#145 ギリシャ文字の変数', quant('\\exists\\theta\\in[0,\\pi],x=\\cos\\theta'), '@exists(theta,0,pi)x=costheta')
check('#145 括弧が行の途中で閉じれば外さない', quant('\\exists a\\in[0,1]\\left(x=a\\right)\\land y=0'), '@exists(a,0,1)(x=a)∧y=0')
check('範囲の無い ∃ は実数の全体（文書 33 の TI14）', quant('\\exists a,x=a'), '@exists(a)x=a')
for (const bad of ['\\exists a\\in[0,1]x=a', '\\exists a\\in[0],x=a', '\\exists a\\in[0,1,x=a']) {
  let message = ''
  try {
    latexToText(bad)
  } catch (e) {
    message = (e as Error).message
  }
  check(`#145 誤り ${bad}`, message.startsWith('∃ の'), true)
}

// ∃・∀ を条件の中で（文書 13 の RL3）: 集合の中・条件の途中・入れ子・否定の下・範囲の無い ∃a∈ℝ
check('RL3 集合の中', quant('\\{(x,y)\\mid\\exists t\\in[0,1],x=t\\land y=t^2\\}'), '⦃(x,y)∣@exists(t,0,1)x=t∧y=t^(2)⦄')
check('RL3 条件の途中', quant('x>0\\land(\\exists a\\in[0,1],y<ax)'), 'x>0∧(@exists(a,0,1)y<ax)')
check('RL3 入れ子', quant('\\exists a\\in[0,1],\\exists b\\in[0,1],x=a\\land y=b'), '@exists(a,0,1)@exists(b,0,1)x=a∧y=b')
check('RL3 否定の下', quant('\\neg\\exists a\\in[0,1],x=a'), '¬@exists(a,0,1)x=a')
check('RL3 範囲の無い ∃', quant('\\exists a\\in\\mathbb R,y=a^2+x'), '@exists(a)y=a^(2)+x')
check('RL3 範囲の無い ∃（波括弧）', quant('\\exists q\\in\\mathbb{R},(x,q)\\in F\\land(q,y)\\in G'), '@exists(q)(x,q)∈F∧(q,y)∈G')
check('不等式の範囲の後の空白（等式）', quant('\\forall x>0\\ \\sqrt{x}\\sqrt{x}=x'), '@forall(x∈(0,∞))sqrt(x)sqrt(x)=x')
check('不等式の範囲の後の空白（名前の並び）', quant('\\forall a,b>0\\ ab=ba'), '@forall(a∈(0,∞))@forall(b∈(0,∞))ab=ba')
check('不等式の範囲の後の空白（割り切れる）', quant('\\forall n\\ge2\\ 3\\mid n^3-n'), '@forall(n∈ℤ∩[2,∞))3∣n^(3)-n')
check('倍数の集合を動く', quant('\\forall x\\in6\\mathbb Z\\ x\\in3\\mathbb Z'), '@forall(x∈6ℤ)x∈3ℤ')
check('倍数の集合を動く（ずらした形）', quant('\\forall x\\in2\\mathbb{Z}+1,\\ x^2\\in1+8\\mathbb{Z}'), '@forall(x∈2ℤ+1)x^(2)∈1+8ℤ')
check('倍数の集合を動く（前にずらした形）', quant('\\exists x\\in1+2\\mathbb Z\\ (x>3)'), '@exists(x∈1+2ℤ)x>3')
check('RL3 範囲の無い名前の並び', quant('\\forall a,b\\in\\mathbb R,x\\ge a'), '@forall(a)@forall(b)x>=a')
check('RL3 半分の無限', quant('\\exists a\\in[0,\\infty),y=a'), '@exists(a,0,∞)y=a')
// \nexists は ¬∃（決めたこと 7。作用域は ∃ と同じ）
check('BF15 \\nexists 範囲あり', quant('\\nexists a\\in[0,1],y=ax^2'), '¬@exists(a,0,1)y=ax^(2)')
check('BF15 \\nexists 範囲なし', quant('\\nexists a\\in\\mathbb R,y=a^2+x'), '¬@exists(a)y=a^(2)+x')
check('BF15 \\nexists 条件の途中', quant('x>0\\land(\\nexists a\\in[0,1],y<ax)'), 'x>0∧(¬@exists(a,0,1)y<ax)')

// 文書 15 の PI5（D26）: Desmos の波括弧 `\{条件\}` を `, 条件` に読み替える
check('D26 範囲の波括弧', latexToText(String.raw`y=x^2\{0<x\le1\}`), 'y=x^(2), 0<x<=1')
check('D26 left-right つきの波括弧', latexToText(String.raw`y=x^2\left\{0<x\le1\right\}`), 'y=x^(2), 0<x<=1')
check('D26 続けた波括弧', latexToText(String.raw`y=x\{x>0\}\{y<2\}`), 'y=x, x>0, y<2')
check('D26 lbrace の波括弧', latexToText(String.raw`y=x\left\lbrace x\ge0\right\rbrace`), 'y=x, x>=0')
// #383: 左辺の無い f(x, y)\{条件\} は、条件の無い f(x, y) と同じく z = f(x, y)（`式, 条件` のままだと、|x|, |y| ≤ 1 の略記の読みで「式 ≤ 1」になる）
for (const [latex, want] of [
  [String.raw`\left\lfloor m\left(1-x^2-y^2\right)\right\rfloor\left\{x^2+y^2\le1\right\}`, 'z=floor(m(1-x^(2)-y^(2))), x^(2)+y^(2)<=1'],
  [String.raw`\sin(3x)y\{x^2+y^2\le1\}`, 'z=sin (3x)y, x^(2)+y^(2)<=1'],
  [String.raw`xy\{x>0\}\{y<2\}`, 'z=xy, x>0, y<2'],
  [String.raw`f(x,y)\{x>0\}`, 'z=f(x,y), x>0'],
  [String.raw`x^2\{0\le x\le1\}`, 'z=x^(2), 0<=x<=1'],
  // 変えないもの: 関係のある式・組（媒介変数・ベクトル場）・z や媒介変数を使う式・座標を使わない式・波括弧でない略記
  [String.raw`x^2+y^2=1\{x>0\}`, 'x^(2)+y^(2)=1, x>0'],
  [String.raw`xy<1\{x>0\}`, 'xy<1, x>0'],
  [String.raw`(\cos t,\sin t)\{x>0\}`, '( cos t, sin t), x>0'],
  [String.raw`(-y,x)\{x>0\}`, '(-y,x), x>0'],
  [String.raw`2(-y,x)\{x>0\}`, '2(-y,x), x>0'],
  [String.raw`xyz\{x>0\}`, 'xyz, x>0'],
  [String.raw`tx\{x>0\}`, 'tx, x>0'],
  [String.raw`a\exp(2)\{x>0\}`, 'a exp (2), x>0'],
  [String.raw`\left|x\right|,\left|y\right|\le1`, 'abs(x), abs(y)<=1'],
] as const) check(`#383 ${latex}`, latexToText(latex), want)
check('D26 陰関数の範囲', latexToText(String.raw`x^2+y^2=4\{y\ge0\}`), 'x^(2)+y^(2)=4, y>=0')
// 読み替えない物（中身が条件でない・前が関係の記号）
// 波括弧の並びの定義の行は、有限集合の印 ⦃…⦄（文書 13 の FN0。計算エンジンは式の位置では v=(1,2,3) と同じベクトルに読む）
check('D26 ベクトルの波括弧は変えない', latexToText(String.raw`v=\{1,2,3\}`), 'v=⦃1,2,3⦄')
check('D26 集合の書き方は変えない', latexToText(String.raw`\{(x,y)\mid x<1\}`), '⦃(x,y)∣x<1⦄')
check('D26 名前の後の集合は変えない', latexToText(String.raw`S=\{x>0\}`), latexToText(String.raw`S=\left(x>0\right)`))

// 集合の境界の上の積分 ∮_{∂D}・∯_{∂V}（文書 11 の BD5）。計算エンジンの @intset(点, 点∈∂(集合); 印)(中身) にする
setRegions({
  D: String.raw`\left\{\left(x,y\right)\mid x^2+y^2\le1\right\}`,
  V: String.raw`\left\{\left(x,y,z\right)\mid x^2+y^2+z^2\le1\right\}`,
  A: String.raw`\left\{\left(x,y\right)\mid x^2+y^2\le4\right\}`,
  B: String.raw`\left\{\left(x,y\right)\mid x^2+y^2\le1\right\}`,
  E: '',
})
{
  const disk = '(x,y),(x,y)∈∂(⦃(x,y)∣x^(2)+y^(2)<=1⦄)'
  check('BD5 ∮_{∂D} F·dr', latexToText(String.raw`\oint_{\partial D}\left(-y,x\right)\cdot d\mathbf{r}`), `@intset(${disk}; {vec},{d_r})((-y,x))`)
  check('BD5 ∮_{∂{D}}', latexToText(String.raw`\oint_{\partial{D}}\left(-y,x\right)\cdot d\mathbf{r}`), `@intset(${disk}; {vec},{d_r})((-y,x))`)
  check('BD5 ∮ P dx + Q dy', latexToText(String.raw`\oint_{\partial D}-y\,dx+x\,dy`), `( @intset(${disk}; {d_x})(-y) + @intset(${disk}; {d_y})(x) )`)
  check('BD5 ∮ ds', latexToText(String.raw`\oint_{\partial D}1\,ds`), `@intset(${disk}; {d_s})(1)`)
  check(
    'BD5 ∯_{∂V} F·dS',
    latexToText(String.raw`\oiint_{\partial V}\left(x,y,z\right)\cdot d\mathbf{S}`),
    '@intset((x,y,z),(x,y,z)∈∂(⦃(x,y,z)∣x^(2)+y^(2)+z^(2)<=1⦄); {vec},{d_S})((x,y,z))',
  )
  check(
    'BD5 ∂ の後に集合',
    latexToText(String.raw`\oint_{\partial\left\{\left(x,y\right)\mid1\le x^2+y^2\le4\right\}}\left(-y,x\right)\cdot d\mathbf{r}`),
    '@intset((x,y),(x,y)∈∂(⦃(x,y)∣1<=x^(2)+y^(2)<=4⦄); {vec},{d_r})((-y,x))',
  )
  check(
    'BD5 ∂(A∖B)（範囲の名前）',
    latexToText(String.raw`\oint_{\partial\left(A\setminus B\right)}\left(-y,x\right)\cdot d\mathbf{r}`),
    '@intset((x,y),(x,y)∈∂(( ⦃(x,y)∣x^(2)+y^(2)<=4⦄ )∖( ⦃(x,y)∣x^(2)+y^(2)<=1⦄ )); {vec},{d_r})((-y,x))',
  )
  // 欄の無い名前はシートの行の集合として渡す（点は ∯・場の成分の数から）
  check('BD5 ∂(P∖Q)（シートの集合）', latexToText(String.raw`\oint_{\partial\left(P\setminus Q\right)}\left(-y,x,0\right)\cdot d\mathbf{r}`), '@intset((x,y,z),(x,y,z)∈∂(P∖Q); {vec},{d_r})((-y,x,0))')
  // 欄が空の名前 1 つも、シートの行の集合として渡す（AB2c）
  check('BD5 欄が空', latexToText(String.raw`\oint_{\partial E}\left(-y,x\right)\cdot d\mathbf{r}`), '@intset((x,y),(x,y)∈∂(E); {vec},{d_r})((-y,x))')
  // 偏微分の書き方は今までどおり
  check('BD5 偏微分はそのまま', [latexToText(String.raw`\partial_x f`), latexToText(String.raw`\frac{\partial f}{\partial x}`)], ['@diff(x) f', '@diff(x) f'])
  check(
    'BD5 範囲の名前',
    regionsUsed(String.raw`\oint_{\partial D}\left(-y,x\right)\cdot d\mathbf{r}+\oiint_{\partial W}\left(x,y,z\right)\cdot d\mathbf{S}+\iint_{D}1\,dA`).map((r) => `${r.name}=${r.template}`),
    ['D=\\left\\{\\left(x,y\\right)\\mid\\placeholder{}\\right\\}', 'W=\\left\\{\\left(x,y,z\\right)\\mid\\placeholder{}\\right\\}'],
  )
  const kinds = integralKinds(String.raw`\oint_{\partial D}\left(-y,x\right)\cdot d\mathbf{r}+\oiint_{\partial V}\left(x,y,z\right)\cdot d\mathbf{S}+\oint_{\partial D}1\,ds+\oint_{\partial D}-y\,dx+x\,dy`)
  check(
    'BD5 分類',
    kinds.map((k) => k.kind),
    ['ベクトル場の線積分（領域の境界の上）', 'ベクトル場の面積分（立体の境界の上）', 'スカラー場の線積分（弧長についての線積分）', '座標についての線積分（P dx + Q dy の形）'],
  )
  check('BD5 向きの説明', kinds[0]?.region, '平面の領域の境界 ∂D（領域を左に見る向き: 外側の曲線は反時計回り、穴の曲線は時計回り）')
  check('BD5 向きの説明（立体）', kinds[1]?.region, '空間の領域の境界 ∂V（外向きの法線）')
  check('BD5 直書きの範囲は ∂ の中の集合', inlineRegions(String.raw`\oint_{\partial\left\{\left(x,y\right)\mid x^2+y^2\le1\right\}}1\,ds+\oint_{\partial D}1\,ds`).length, 1)
  const view = integralDisplay(String.raw`\oint_{\partial D}\left(-y,x\right)\cdot d\mathbf{r}`)
  // BD7: 図は境界の幕（単位円板は部分 1 つ）と、向きの矢印の行（同じ範囲・0 のベクトル場）
  check('BD7 境界の図', view !== null && !('error' in view) && view.extras?.map((e) => e.role), ['path', 'field', 'orientation'])
  check(
    'BD7 向きの矢印の行',
    view !== null && !('error' in view) ? view.extras?.find((e) => e.role === 'orientation')?.latex : null,
    String.raw`\oint_{\partial D}\left(0,0\right)\cdot d\mathbf{r}`,
  )
}
// 曲面の縁の上の積分 ∮_{∂S} と、向きの反転 −S・「向きを逆にする」（文書 11 の BD6）。計算エンジンの印は {rev}
setRegions({
  S: String.raw`\left\{\left(x,y,z\right)\mid z=0,x^2+y^2\le1\right\}`,
  H: String.raw`\left\{\left(\sin u\cos v,\sin u\sin v,\cos u\right)\mid0\le u\le\frac{\pi}{2},0\le v\le2\pi\right\}`,
  P: String.raw`\left\{\left(r\cos\theta,r\sin\theta\right)\mid0\le r\le1,0\le\theta\le2\pi\right\}`,
  C: String.raw`\left\{\left(\cos t,\sin t\right)\mid0\le t\le\pi\right\}`,
})
{
  const edge = '(x,y,z),(x,y,z)∈∂(⦃(x,y,z)∣z=0,x^(2)+y^(2)<=1⦄)'
  const flux = '@intset((x,y,z),z=0,x^(2)+y^(2)<=1; {vec},{d_S}'
  const F = String.raw`\left(-y,x,0\right)\cdot d\mathbf{r}`
  const curl = String.raw`\left(0,0,2\right)\cdot d\mathbf{S}`
  check('BD6 ∮_{∂S}（曲面の縁。点は (x, y, z)）', latexToText(String.raw`\oint_{\partial S}${F}`), `@intset(${edge}; {vec},{d_r})((-y,x,0))`)
  check('BD6 ∬_S（面積分は今と同じ）', latexToText(String.raw`\iint_{S}${curl}`), `${flux})((0,0,2))`)
  check('BD6 ∬_{−S}', latexToText(String.raw`\iint_{-S}${curl}`), `${flux},{rev})((0,0,2))`)
  for (const sub of [String.raw`\partial(-S)`, String.raw`\partial\left(-S\right)`, String.raw`-\partial S`]) {
    check(`BD6 ∮_{${sub}}`, latexToText(String.raw`\oint_{${sub}}${F}`), `@intset(${edge}; {vec},{d_r},{rev})((-y,x,0))`)
  }
  check('BD6 2 回逆にすると元の向き', latexToText(String.raw`\oint_{-\partial(-S)}${F}`), `@intset(${edge}; {vec},{d_r})((-y,x,0))`)
  check('BD6 ∫_{−C}', latexToText(String.raw`\int_{-C}\left(-y,x\right)\cdot d\mathbf{r}`), '@intset(( cos t, sin t),0<=t<= pi; {vec},{d_r},{rev})((-y,x))')
  check('BD6 向きに依らない積分にも印（値は計算エンジンが変えない）', latexToText(String.raw`\int_{-C}1\,ds`), '@intset(( cos t, sin t),0<=t<= pi; {d_s},{rev})(1)')
  check('BD6 条件の先頭の − は向きでない', latexToText(String.raw`\iint_{-x+y\le1}1\,dA`), '@intset((x,y),-x+y<=1; {d_A})(1)')
  check(
    'BD6 媒介変数の曲面の縁',
    latexToText(String.raw`\oint_{\partial H}${F}`),
    '@intset((x,y,z),(x,y,z)∈∂(⦃( sin u cos v, sin u sin v, cos u)∣0<=u<=((pi)/(2)),0<=v<=2 pi⦄); {vec},{d_r})((-y,x,0))',
  )
  check(
    'BD6 極座標で書いた円板の境界（点は (x, y)）',
    latexToText(String.raw`\oint_{\partial P}\left(-y,x\right)\cdot d\mathbf{r}`),
    '@intset((x,y),(x,y)∈∂(⦃(r cos theta ,r sin theta )∣0<=r<=1,0<= theta <=2 pi⦄); {vec},{d_r})((-y,x))',
  )
  // 範囲の欄の「向きを逆にする」: その名前を使う全部の積分に印。−S と両方なら元の向き
  setReversedRegions(['S'])
  check('BD6 欄で逆に: ∬_S', latexToText(String.raw`\iint_{S}${curl}`), `${flux},{rev})((0,0,2))`)
  check('BD6 欄で逆に: ∮_{∂S}', latexToText(String.raw`\oint_{\partial S}${F}`), `@intset(${edge}; {vec},{d_r},{rev})((-y,x,0))`)
  check('BD6 欄で逆に: ∬_{−S} は元の向き', latexToText(String.raw`\iint_{-S}${curl}`), `${flux})((0,0,2))`)
  check('BD6 欄で逆に: 分類の説明', integralKinds(String.raw`\iint_{S}${curl}`)[0]?.region.endsWith('（向きを逆にした範囲: 向きのある積分は −1 倍、向きに依らない積分は同じ値）'), true)
  setReversedRegions([])
  check('BD6 欄を戻す', latexToText(String.raw`\iint_{S}${curl}`), `${flux})((0,0,2))`)
  check('BD6 範囲の名前（− を外す）', regionsUsed(String.raw`\iint_{-S}1\,dS+\oint_{\partial(-T)}1\,ds+\oint_{-\partial W}1\,ds`).map((r) => r.name), ['S', 'T', 'W'])
  const kinds = integralKinds(String.raw`\oint_{\partial S}${F}+\oint_{\partial H}1\,ds+\oint_{\partial S}-y\,dx+x\,dy+\iint_{-S}${curl}+\oint_{\partial P}\left(-y,x\right)\cdot d\mathbf{r}`)
  check(
    'BD6 分類',
    kinds.map((k) => k.kind),
    [
      'ベクトル場の線積分（曲面の縁の上）',
      'スカラー場の線積分（弧長についての線積分）',
      '座標についての線積分（P dx + Q dy + R dz の形）',
      'ベクトル場の面積分',
      'ベクトル場の線積分（領域の境界の上）',
    ],
  )
  check('BD6 縁の向きの説明', kinds[0]?.region, '曲面の縁 ∂S（向きは面の法線から右ねじ: 法線の先から見て反時計回り。法線は面積分 ∬_S F · dS と同じ）')
  check('BD6 ストークスの定理', kinds[0]?.formula.startsWith('∮_{∂S} F · dr。ストークスの定理で ∬_S (∇ × F) · dS と等しい。'), true)
  check('BD6 −S の説明', kinds[3]?.region.endsWith('（向きを逆にした範囲: 向きのある積分は −1 倍、向きに依らない積分は同じ値）'), true)
  const view = integralDisplay(String.raw`\iint_{-S}${curl}`)
  check('BD6 向きを逆にした積分の図はまだ', view !== null && 'error' in view && view.error.startsWith('向きを逆にした範囲の積分は、まだ図にできません'), true)
}

// 定理の相手側と、境界の上の積分の図（文書 11 の BD7）
setRegions({
  D: String.raw`\left\{\left(x,y\right)\mid x^2+y^2\le1\right\}`,
  R: String.raw`\left\{\left(x,y\right)\mid1\le x^2+y^2\le4\right\}`,
  V: String.raw`\left\{\left(x,y,z\right)\mid x^2+y^2+z^2\le1\right\}`,
  S: String.raw`\left\{\left(x,y,z\right)\mid z=0,x^2+y^2\le1\right\}`,
  U: String.raw`\left\{\left(x,y\right)\mid x^2+y^2\le4\right\}\setminus\left\{\left(x,y\right)\mid x^2+y^2\le1\right\}`,
})
{
  const disk = '(x,y),(x,y)∈∂(⦃(x,y)∣x^(2)+y^(2)<=1⦄)'
  const edge = '(x,y,z),(x,y,z)∈∂(⦃(x,y,z)∣z=0,x^(2)+y^(2)<=1⦄)'
  const green = '@intset((x,y),x^(2)+y^(2)<=1; {d_A})(( @diff(x) (x)- @diff(y) (-y)))'
  // (書いた式, 定理, 相手側の LaTeX, 相手側を latexToText に通した文字列)。文字列は core/tests/set_boundary.rs の theorem_partners_agree と同じ
  const rows: [string, string, string, string][] = [
    [
      String.raw`\oint_{\partial D}\left(-y,x\right)\cdot d\mathbf{r}`,
      'グリーンの定理',
      String.raw`\iint_{D}\left(\frac{\partial}{\partial x}\left(x\right)-\frac{\partial}{\partial y}\left(-y\right)\right)dA`,
      green,
    ],
    [String.raw`\oint_{\partial D}-y\,dx+x\,dy`, 'グリーンの定理', String.raw`\iint_{D}\left(\frac{\partial}{\partial x}\left(x\right)-\frac{\partial}{\partial y}\left(-y\right)\right)dA`, green],
    [String.raw`\oint_{\partial D}\vec{F}\cdot d\mathbf{r}`, 'グリーンの定理', String.raw`\iint_{D}\nabla\times \vec {F}\,dA`, '@intset((x,y),x^(2)+y^(2)<=1; {d_A})(@rot {vec_F})'],
    [
      String.raw`\oiint_{\partial V}\left(x,y,z\right)\cdot d\mathbf{S}`,
      'ガウスの発散定理',
      String.raw`\iiint_{V}\left(\frac{\partial}{\partial x}\left(x\right)+\frac{\partial}{\partial y}\left(y\right)+\frac{\partial}{\partial z}\left(z\right)\right)dV`,
      '@intset((x,y,z),x^(2)+y^(2)+z^(2)<=1; {d_V})(( @diff(x) (x)+ @diff(y) (y)+ @diff(z) (z)))',
    ],
    [String.raw`\oiint_{\partial V}\vec{G}\cdot d\mathbf{S}`, 'ガウスの発散定理', String.raw`\iiint_{V}\nabla\cdot \vec {G}\,dV`, '@intset((x,y,z),x^(2)+y^(2)+z^(2)<=1; {d_V})(@div {vec_G})'],
    [
      String.raw`\oint_{\partial S}\left(-y,x,0\right)\cdot d\mathbf{r}`,
      'ストークスの定理',
      String.raw`\iint_{S}\left(\frac{\partial}{\partial y}\left(0\right)-\frac{\partial}{\partial z}\left(x\right),\frac{\partial}{\partial z}\left(-y\right)-\frac{\partial}{\partial x}\left(0\right),\frac{\partial}{\partial x}\left(x\right)-\frac{\partial}{\partial y}\left(-y\right)\right)\cdot d\mathbf{S}`,
      '@intset((x,y,z),z=0,x^(2)+y^(2)<=1; {vec},{d_S})(( @diff(y) (0)- @diff(z) (x), @diff(z) (-y)- @diff(x) (0), @diff(x) (x)- @diff(y) (-y)))',
    ],
    [String.raw`\oint_{\partial S}\vec{H}\cdot d\mathbf{r}`, 'ストークスの定理', String.raw`\iint_{S}\left(\nabla\times \vec {H}\right)\cdot d\mathbf{S}`, '@intset((x,y,z),z=0,x^(2)+y^(2)<=1; {vec},{d_S})(( @rot {vec_H} ))'],
    [String.raw`\oint_{\partial(-S)}\vec{H}\cdot d\mathbf{r}`, 'ストークスの定理', String.raw`\iint_{-S}\left(\nabla\times \vec {H}\right)\cdot d\mathbf{S}`, '@intset((x,y,z),z=0,x^(2)+y^(2)<=1; {vec},{d_S},{rev})(( @rot {vec_H} ))'],
    // 右側から左側へ
    [String.raw`\iint_{D}\nabla\times\vec{F}\,dA`, 'グリーンの定理', String.raw`\oint_{\partial D}\vec {F}\cdot d\mathbf{r}`, `@intset(${disk}; {vec},{d_r})({vec_F})`],
    [
      String.raw`\iiint_{V}\nabla\cdot\vec{G}\,dV`,
      'ガウスの発散定理',
      String.raw`\oiint_{\partial V}\vec {G}\cdot d\mathbf{S}`,
      '@intset((x,y,z),(x,y,z)∈∂(⦃(x,y,z)∣x^(2)+y^(2)+z^(2)<=1⦄); {vec},{d_S})({vec_G})',
    ],
    [String.raw`\iint_{S}\left(\nabla\times\vec{H}\right)\cdot d\mathbf{S}`, 'ストークスの定理', String.raw`\oint_{\partial S}\vec {H}\cdot d\mathbf{r}`, `@intset(${edge}; {vec},{d_r})({vec_H})`],
    [String.raw`\iint_{-S}\left(\nabla\times\vec{H}\right)\cdot d\mathbf{S}`, 'ストークスの定理', String.raw`\oint_{\partial\left(-S\right)}\vec {H}\cdot d\mathbf{r}`, `@intset(${edge}; {vec},{d_r},{rev})({vec_H})`],
  ]
  for (const [latex, name, partner, text] of rows) {
    const p = theoremPartner(latex)
    check(`BD7 相手側 ${latex}`, [p?.name, p?.latex], [name, partner])
    check(`BD7 相手側の変換 ${latex}`, p ? latexToText(p.latex) : null, text)
  }
  // 表に無い形は null（向きの無い積分・境界でない線積分・区間の直積の ∇×・中身が ∇ で始まらない）
  for (const latex of [
    String.raw`\oint_{\partial D}1\,ds`,
    String.raw`\int_{\left\{\left(\cos t,\sin t\right)\mid0\le t\le\pi\right\}}\left(-y,x\right)\cdot d\mathbf{r}`,
    String.raw`\iint_{[0,1]\times[0,1]}\nabla\times\vec{F}\,dA`,
    String.raw`\iint_{D}x\,dA`,
    String.raw`\iint_{S}\left(0,0,1\right)\cdot d\mathbf{S}`,
  ]) {
    check(`BD7 相手側なし ${latex}`, theoremPartner(latex), null)
  }
  // 「逆向き」の欄は名前に付くので、相手側の LaTeX は同じ（変換で両方に {rev} が付く）
  setReversedRegions(['S'])
  check('BD7 欄で逆に: 相手側', theoremPartner(String.raw`\oint_{\partial S}\vec{H}\cdot d\mathbf{r}`)?.latex, String.raw`\iint_{S}\left(\nabla\times \vec {H}\right)\cdot d\mathbf{S}`)
  check('BD7 欄で逆に: 相手側の変換', latexToText(String.raw`\iint_{S}\left(\nabla\times \vec {H}\right)\cdot d\mathbf{S}`), '@intset((x,y,z),z=0,x^(2)+y^(2)<=1; {vec},{d_S},{rev})(( @rot {vec_H} ))')
  setReversedRegions([])
  // 向きに依らない側（∬ dA・∭ dV）は向きを逆にしても値が変わらないので、境界の向きが逆なら相手側に − を付ける（書いた −・欄の「逆向き」のどちらでも。両方なら元の向き）。
  // 逆の向き（∬ dA → ∮）は、いつも領域を左に見る向き（欄で逆にした名前は ∂(−D) で打ち消す）
  const gDA = String.raw`\iint_{D}\nabla\times \vec {F}\,dA`
  check('BD7 書いた − のグリーン', theoremPartner(String.raw`\oint_{\partial(-D)}\vec{F}\cdot d\mathbf{r}`)?.latex, `-${gDA}`)
  check('BD7 書いた − のガウス', theoremPartner(String.raw`\oiint_{-\partial V}\vec{G}\cdot d\mathbf{S}`)?.latex, String.raw`-\iiint_{V}\nabla\cdot \vec {G}\,dV`)
  check('BD7 dA の側の − は向きに効かない', theoremPartner(String.raw`\iint_{-D}\nabla\times\vec{F}\,dA`)?.latex, String.raw`\oint_{\partial D}\vec {F}\cdot d\mathbf{r}`)
  setReversedRegions(['D', 'V'])
  check('BD7 欄で逆にしたグリーン', theoremPartner(String.raw`\oint_{\partial D}\left(-y,x\right)\cdot d\mathbf{r}`)?.latex.startsWith(String.raw`-\iint_{D}\left(`), true)
  check('BD7 欄で逆にしたガウス', theoremPartner(String.raw`\oiint_{\partial V}\vec{G}\cdot d\mathbf{S}`)?.latex, String.raw`-\iiint_{V}\nabla\cdot \vec {G}\,dV`)
  check('BD7 欄と書いた − で元の向き', theoremPartner(String.raw`\oint_{\partial(-D)}\vec{F}\cdot d\mathbf{r}`)?.latex, gDA)
  const back = theoremPartner(String.raw`\iint_{D}\nabla\times\vec{F}\,dA`)?.latex ?? ''
  check('BD7 欄で逆にした名前の ∬ dA の相手側', back, String.raw`\oint_{\partial\left(-D\right)}\vec {F}\cdot d\mathbf{r}`)
  check('BD7 欄で逆にした名前の ∬ dA の相手側の変換（{rev} が付かない）', latexToText(back), `@intset(${disk}; {vec},{d_r})({vec_F})`)
  setReversedRegions([])
  // 分類の文は変わらない（定理の名前は相手側の表と同じ）
  check('BD7 分類の文（グリーン）', integralKinds(String.raw`\oint_{\partial D}\vec{F}\cdot d\mathbf{r}`)[0]?.formula.startsWith('∮_{∂D} F · dr。グリーンの定理で ∬_D (∂Q/∂x − ∂P/∂y) dA と等しい。'), true)
  check('BD7 分類の文（発散）', integralKinds(String.raw`\iiint_{V}\nabla\cdot\vec{G}\,dV`)[0]?.formula.endsWith('。ガウスの発散定理で、V の境界の面の外向きの面積分 ∯_{∂V} F · dS と等しい'), true)

  // 図: 円環は境界の部分 2 つ（外の円が図、内の円が添えの行 piece:1）。向きは領域を左に見る向き（−R なら右）
  const ring = integralDisplay(String.raw`\oint_{\partial R}\left(-y,x\right)\cdot d\mathbf{r}`)
  const ok = ring !== null && !('error' in ring) ? ring : null
  check('BD7 円環の図の行', ok?.extras?.map((e) => e.key ?? e.role), ['path', 'field', 'piece:1', 'orientation'])
  check('BD7 円環の図の説明', ok?.note, '曲線の上の幕（高さは接線の向きの成分。向きは領域を左に見る向き（外側は反時計回り、穴は時計回り）。面積が積分の値）。境界は 2 つの部分')
  check('BD7 円環の部分は図と同じ見た目', ok?.extras?.find((e) => e.role === 'piece')?.look, 'view')
  // 部分の式: 外の円は x² + y² − 4（領域が {g ≤ 0} の側）。内の円は 1 − (x² + y²)
  check('BD7 部分の等式', [ok?.latex.includes(String.raw`\left (1\right )-\left (x^2+y^2\right )`), ok?.extras?.find((e) => e.role === 'piece')?.latex.includes(String.raw`\left (x^2+y^2\right )-\left (4\right )`)], [true, true])
  const rev = integralDisplay(String.raw`\oint_{\partial(-R)}\left(-y,x\right)\cdot d\mathbf{r}`)
  check('BD7 逆向きの図の説明', rev !== null && !('error' in rev) && rev.note.includes('領域を右に見る向き（向きを逆にした範囲）'), true)
  check(
    'BD7 逆向きの矢印の行',
    rev !== null && !('error' in rev) ? rev.extras?.find((e) => e.role === 'orientation')?.latex : null,
    String.raw`\oint_{\partial (-R)}\left(0,0\right)\cdot d\mathbf{r}`,
  )
  // 立体の境界: 球面を外向きの法線の成分の値の色で
  const ball = integralDisplay(String.raw`\oiint_{\partial V}\left(x,y,z\right)\cdot d\mathbf{S}`)
  check('BD7 立体の境界の図', ball !== null && !('error' in ball) && ball.valueColor === true && ball.note.startsWith('曲面を、F の外向きの法線の向きの成分の値の色で塗る'), true)
  check('BD7 立体の矢印の行', ball !== null && !('error' in ball) ? ball.extras?.find((e) => e.role === 'orientation')?.latex : null, String.raw`\oiint_{\partial V}\left(0,0,0\right)\cdot d\mathbf{S}`)
  // 曲面の縁: 曲面そのもの（半透明）と、縁と法線の矢印
  const stokes = integralDisplay(String.raw`\oint_{\partial S}\left(-y,x,0\right)\cdot d\mathbf{r}`)
  check('BD7 曲面の縁の図', stokes !== null && !('error' in stokes) ? [stokes.latex, stokes.extras?.map((e) => e.role)] : null, [String.raw`\left\{\left(x,y,z\right)\mid z=0,x^2+y^2\le 1\right\}`, ['field', 'orientation']])
  // ∖ でつないだ範囲: 幕は描かず、範囲と矢印だけ
  const diff = integralDisplay(String.raw`\oint_{\partial U}\left(-y,x\right)\cdot d\mathbf{r}`)
  check('BD7 ∖ の範囲は矢印だけ', diff !== null && !('error' in diff) ? [diff.extras?.map((e) => e.role), diff.note.startsWith('積分する範囲と、境界の向きの矢印')] : diff, [['field', 'orientation'], true])
  // 境界でない積分の図は今までどおり（矢印の行は無い）
  const plain = integralDisplay(String.raw`\iint_{D}x\,dA`)
  check('BD7 境界でない積分の図', plain !== null && !('error' in plain) && !plain.extras?.some((e) => e.role === 'orientation' || e.role === 'piece'), true)
}
setRegions({})

// 複素積分の書き方（文書 6 の Z1）。上の 8 行の文字列は core/tests/complex_integral.rs の表の engine と同じ
{
  const complexForms: [string, string][] = [
    [String.raw`\oint_{|z|=1}\frac{1}{z}\,dz`, '@intset((z),abs(z)=1; {d_z})(((1)/(z)))'],
    [String.raw`\oint_{|z|=2}\frac{e^z}{z-1}\,dz`, '@intset((z),abs(z)=2; {d_z})(((e^(z))/(z-1)))'],
    [String.raw`\oint_{|z|=1}\bar{z}\,dz`, '@intset((z),abs(z)=1; {d_z})(conj(z))'],
    [String.raw`\int_{[0,1+i]}z^2\,dz`, '@intset(z,0<=z<=1+i; {d_z})(z^(2))'],
    [String.raw`\int_{0\to1\to1+i}z^2\,dz`, '@intset([0,1,1+i]; {d_z})(z^(2))'],
    [String.raw`\oint_{|z|=1}\frac{1}{z-0.999}\,dz`, '@intset((z),abs(z)=1; {d_z})(((1)/(z-0.999)))'],
    [String.raw`\oint_{|z|=1}\frac{1}{z-1}\,dz`, '@intset((z),abs(z)=1; {d_z})(((1)/(z-1)))'],
    [String.raw`\oint_{|z|=4}\frac{1}{\sin z}\,dz`, '@intset((z),abs(z)=4; {d_z})(((1)/(sin z)))'],
    // 分子に dz を書いた分数・点の並び・端が複素数・媒介変数・名前・弧長
    [String.raw`\oint_{|z|=1}\frac{dz}{z}`, '@intset((z),abs(z)=1; {d_z})(((1)/(z)))'],
    [String.raw`\oint_{|z|=2}\frac{e^z\,dz}{z-1}`, '@intset((z),abs(z)=2; {d_z})(((e^(z))/(z-1)))'],
    [String.raw`\int_1^2\frac{dx}{x}`, '@int(x,1,2)(((1)/(x)))'],
    [String.raw`\int_{[0,1,1+i]}z^2\,dz`, '@intset([0,1,1+i]; {d_z})(z^(2))'],
    [String.raw`\int_{0\rightarrow i}z\,dz`, '@intset([0,i]; {d_z})(z)'],
    [String.raw`\int_0^{1+i}z^2\,dz`, '@int(z,0,1+i)(z^(2))'],
    [String.raw`\oint_{\{e^{it}\mid 0\le t\le 2\pi\}}\frac{1}{z}\,dz`, '@intset(e^(it),0<=t<=2 pi; {d_z})(((1)/(z)))'],
    [String.raw`\oint_{\gamma}\frac{1}{z}\,dz`, '@intset({gamma}; {d_z})(((1)/(z)))'],
    [String.raw`\oint_{|z|=1}\frac{1}{z}\,|dz|`, '@intset((z),abs(z)=1; {absd_z})(((1)/(z)))'],
    [String.raw`\oint_{|z|=1}\left|dz\right|`, '@intset((z),abs(z)=1; {absd_z})(1)'],
    [String.raw`\int_0^{1+i}\left|dz\right|`, '@intset([0,1+i]; {absd_z})(1)'],
    // 座標の z の積分は今のまま（微分 dy/dx の分数も変えない）
    [String.raw`\iiint_{[0,1]^3} z\,dx\,dy\,dz`, '@intset((x,y,z),0<=x<=1,0<=y<=1,0<=z<=1; {d_x},{d_y},{d_z})(z)'],
    [String.raw`\int\frac{dy}{dx}dx`, '@int(x)(@diff(x) y)'],
    // 長さ |dx| の積分は、端の向きによらない
    [String.raw`\int_0^1 x\,|dx|`, '@int(x,0,1)(x)'],
    [String.raw`\int_1^0 x\,|dx|`, '@int(x,0,1)(x)'],
  ]
  for (const [latex, want] of complexForms) check(latex, latexToText(latex), want)
  for (const bad of [String.raw`\int_{0\to1}x\,dx`]) {
    let threw = false
    try {
      latexToText(bad)
    } catch {
      threw = true
    }
    check(`Z1 誤り ${bad}`, threw, true)
  }
  const kindOf = (l: string) => integralKinds(l)[0]
  check('Z1 円の分類', kindOf(String.raw`\oint_{|z|=1}\frac{dz}{z}`)?.kind, '複素積分')
  check('Z1 円の経路', kindOf(String.raw`\oint_{\left|z-1\right|=\frac{1}{2}}\frac{dz}{z-1}`)?.region, '円 |z − 1| = 1/2（反時計回り）')
  check('Z1 線分', kindOf(String.raw`\int_0^{1+i}z^2\,dz`)?.region, '線分 0 → 1 + i')
  check('Z1 実数の端は定積分のまま', kindOf(String.raw`\int_0^2 z^2\,dz`)?.kind, '定積分')
  // 円でない等式の経路は、円と書かない
  check('Z1 等式の経路', kindOf(String.raw`\oint_{|\sin z|=1}\frac{1}{z-a}dz`)?.region, '曲線 |sin z| = 1（囲む側を左に見る向き。輪が 1 つなら反時計回り）')
  check('Z1 等式の経路 2', kindOf(String.raw`\oint_{|z^2-1|=2}\frac{1}{z}dz`)?.region.startsWith('曲線 '), true)
  check('Z1 等式の経路 3', kindOf(String.raw`\oint_{|z-1|=2|z+1|}\frac{1}{z}dz`)?.region.startsWith('曲線 '), true)
  check('Z1 円 2', kindOf(String.raw`\oint_{2=|2z+1-i|}\frac{1}{z}dz`)?.region.startsWith('円 '), true)
  const plain = (l: string) => latexToText(l).replace(/\s+/g, '')
  check('Z1 z ∈ ℂ', plain(String.raw`\oint_{\left\{z\in\mathbb{C}\mid |z|=1\right\}}\frac{1}{z}dz`), plain(String.raw`\oint_{\left\{z\mid |z|=1\right\}}\frac{1}{z}dz`))
  check('Z1 dz̄', plain(String.raw`\oint_{|z|=1}z\,d\overline{z}`), 'conj(@intset((z),abs(z)=1;{d_z})(conj(z)))')
  check('Z1 dz̄ の後の項', plain(String.raw`\oint_{|z|=1}\,d\bar z+1`), 'conj(@intset((z),abs(z)=1;{d_z})(1))+1')
  check('折れ線の線積分', plain(String.raw`\int_{(0,0)\to(1,2)}x\,dy`), '(@intset(((0)+t*((1)-(0)),(0)+t*((2)-(0))),0<=t<=1;{d_y})(x))')
  check('Z1 折れ線', kindOf(String.raw`\int_{0\to1\to1+i}z^2\,dz`)?.region, '折れ線 0 → 1 → 1 + i')
  check('Z1 媒介変数', kindOf(String.raw`\oint_{\{e^{it}\mid 0\le t\le 2\pi\}}\frac{1}{z}\,dz`)?.region, '媒介変数表示 e^(it)（0 ≤ t ≤ 2π）')
  check('Z1 名前', kindOf(String.raw`\oint_{\gamma}\frac{1}{z}\,dz`)?.region.startsWith('定義した経路 γ'), true)
  check('Z1 弧長', kindOf(String.raw`\oint_{|z|=1}\left|dz\right|`)?.kind, '複素数の経路の上の、弧長についての積分')
  check('Z1 空間の曲線の dz は座標の線積分のまま', kindOf(String.raw`\int_{\{(\cos t,\sin t,t)\mid 0\le t\le 2\pi\}} z\,dz`)?.kind, '座標についての線積分（P dx + Q dy の形）')
  check('Z1 名前の欄の雛形', regionsUsed(String.raw`\oint_{\gamma}\frac{1}{z}\,dz`)[0]?.template, '\\left\\{\\placeholder{}\\mid 0\\le t\\le 2\\pi\\right\\}')
  check('Z1 経路は「範囲を表示」に出さない', inlineRegions(String.raw`\oint_{|z|=1}\frac{dz}{z}+\int_{0\to i}z\,dz`).length, 0)
  check('Z1 空間の曲線の範囲は今までどおり', inlineRegions(String.raw`\int_{\{(\cos t,\sin t,t)\mid 0\le t\le 2\pi\}} z\,dz`).length, 1)
  // 複素積分の図（文書 6 の Z4）: 図の行は被積分関数の下敷き z = f(x + iy)。進み具合の変数は経路の t。3D 表示では描かない
  const view = integralDisplay(String.raw`\oint_{|z|=1}\frac{dz}{z}`)
  check('Z4 図の行', view !== null && !('error' in view) && view.complex === true && view.sweep === 't' && view.partial === undefined, true)
  const bg = view !== null && !('error' in view) ? latexToText(view.latex).replace(/\s+/g, '') : ''
  check('Z4 下敷きは z = f(x + iy)', bg, 'z=(((1)/(((x+iy)))))')
  const named = integralDisplay(String.raw`\oint_{\gamma}\frac{e^z}{z\left(z-2\right)}\,dz`)
  check('Z4 名前の経路も', named !== null && !('error' in named) && named.complex === true && latexToText(named.latex).replace(/\s+/g, '').includes('e^((x+iy))'), true)
  const flat3 = integralDisplay(String.raw`\oint_{|z|=1}\frac{dz}{z}`, 1, 1, false)
  check('Z4 3D 表示では描かない', flat3 !== null && 'error' in flat3 && flat3.error.includes('2D 表示'), true)
}

// 留数・回転数（文書 6 の Z3）。留数の 2 行は core/tests/complex_integral.rs の表の engine と同じ
{
  const raw = String.raw
  const forms: [string, string][] = [
    [raw`\operatorname{Res}_{z=i}\frac{1}{1+z^2}`, '@res(z,i) ((1)/(1+z^(2)))'],
    // 終結式（nt1）: 右も多項式なら @resultant。点なら、留数のまま
    [raw`\operatorname{Res}(x^2-2,x-a)`, '@resultant(x^(2)-2;x-a)'],
    [raw`\operatorname{Res}\left(z^2+1,z^2-1\right)=4`, '@resultant(z^(2)+1;z^(2)-1) =4'],
    [raw`\operatorname{Res}_x(x^2-2,x-a)`, '@resultant(x^(2)-2;x-a;x)'],
    [raw`\operatorname{Res}(f,g)`, '@resultant(f;g)'],
    [raw`\operatorname{Res}(f,a)`, '(@res(z,a) (f))'],
    [raw`\operatorname{Res}(z^2,1)`, '(@res(z,1) (z^(2)))'],
    [raw`\operatorname{Res}(\frac{1}{z-w},w)`, '(@res(z,w) (((1)/(z-w))))'],
    [raw`\operatorname{Res}_{z=0}e^{1/z}`, '@res(z,0) e^(1/z)'],
    [raw`\mathrm{Res}_{z=\pi}\frac{1}{\sin z}+1`, '@res(z,pi) ((1)/(sin z))+1'],
    [raw`\operatorname{Res}_{w=a}f`, '@res(w,a) f'],
    [raw`\operatorname{ind}_{|z|=1}\left(\frac{1}{2}\right)`, '@ind((z),abs(z)=1; ((1)/(2)))'],
    [raw`\operatorname{ind}_{0\to1\to1+i\to i\to0}(0.5+0.5i)`, '@ind([0,1,1+i,i,0]; 0.5+0.5i)'],
    [raw`\operatorname{ind}_{\gamma}(0)`, '@ind({gamma}; 0)'],
    [raw`\operatorname{Ind}_{\{e^{2it}\mid 0\le t\le 2\pi\}}(0)`, '@ind(e^(2it),0<=t<=2 pi; 0)'],
  ]
  for (const [latex, want] of forms) check(`Z3 ${latex}`, latexToText(latex), want)
  for (const bad of [raw`\operatorname{Res}_{2=z}\frac{1}{z}`, raw`\operatorname{ind}_{|z|=1}0`]) {
    let threw = false
    try {
      latexToText(bad)
    } catch {
      threw = true
    }
    check(`Z3 誤り ${bad}`, threw, true)
  }
}

// 多変数の極限（文書 2 の X0）: \lim_{(x,y)\to(a,b)} → @mlim((x,y),(a,b))
{
  const raw = String.raw
  check('X0 2 変数', latexToText(raw`\lim_{\left(x,y\right)\to\left(0,0\right)}\frac{xy}{x^2+y^2}`), '@mlim((x,y),(0,0)) ((xy)/(x^(2)+y^(2)))')
  check('X0 括弧だけ', latexToText(raw`\lim_{(x,y)\to(1,2)}x^2+y^2`), '@mlim((x,y),(1,2)) x^(2)+y^(2)')
  check('X0 3 変数', latexToText(raw`\lim_{\left(x,y,z\right)\rightarrow\left(0,0,0\right)}\frac{xy+yz+zx}{x^2+y^2+z^2}`), '@mlim((x,y,z),(0,0,0)) ((xy+yz+zx)/(x^(2)+y^(2)+z^(2)))')
  check('X0 近づく先に式', latexToText(raw`\lim_{\left(x,y\right)\to\left(a,-\frac{1}{2}\right)}xy`), '@mlim((x,y),(a,-((1)/(2)))) xy')
  check('X0 1 変数はそのまま', latexToText(raw`\lim_{x\to0}\frac{\sin x}{x}`), '@lim(x,0) ((sin x)/(x))')
  check('X0 1 変数の括弧付きの先', latexToText(raw`\lim_{x\to\left(1\right)}x`), '@lim(x,(1)) x')
  check('X0 数列の条件の , はそのまま', latexToText(raw`\lim_{k\to\infty,\,k\in\mathbb{N}}a_k`), '@seqlim(k,∞) a_(k)')
  const message = (src: string) => {
    try {
      latexToText(src)
      return ''
    } catch (e) {
      return e instanceof Error ? e.message : String(e)
    }
  }
  check('X0 x→0, y→0 の形', message(raw`\lim_{x\to0,y\to0}\frac{xy}{x^2+y^2}`), '多変数の極限は (x, y) → (a, b) の形で書いてください')
  check('X0 数の違い', message(raw`\lim_{(x,y)\to(0,0,0)}xy`) !== '', true)
  check('X0 同じ変数', message(raw`\lim_{(x,x)\to(0,0)}x`) !== '', true)
  check('X0 片側', message(raw`\lim_{(x,y)\to(0,0)^{+}}xy`) !== '', true)
  check('X0 4 変数', message(raw`\lim_{(x,y,z,w)\to(0,0,0,0)}xyzw`) !== '', true)
  check('X0 縦に並べた形', message(raw`\lim_{\substack{x\to0\\y\to0}}xy`), '多変数の極限は (x, y) → (a, b) の形で書いてください')
  check('X0 lim の後の式', limitBody(raw`\lim_{\left(x,y\right)\to\left(0,0\right)}\frac{xy}{x^2+y^2}`), raw`\frac {xy}{x^2+y^2}`)
}

// ベクトルの極限（文書 2 の X6。D13）: 変数がベクトルの名前 \lim_{\mathbf x\to\mathbf a} → @mlim({vec_x}, 近づく先)。中身が組の 1 変数の極限は今の形
{
  const raw = String.raw
  check('X6 太字の変数', latexToText(raw`\lim_{\mathbf{x}\to\left(0,0\right)}f\left(\mathbf{x}\right)`), '@mlim({vec_x},(0,0)) f( {vec_x} )')
  check('X6 括弧なしの太字と大きさ', latexToText(raw`\lim_{\mathbf x\to(0,0,0)}\frac{\sin\lVert\mathbf x\rVert}{\lVert\mathbf x\rVert}`), '@mlim({vec_x},(0,0,0)) ((sin @norm({vec_x}))/(@norm({vec_x})))')
  check('X6 零ベクトル', latexToText(raw`\lim_{\mathbf{x}\to\mathbf{0}}f\left(\mathbf{x}\right)`), '@mlim({vec_x},0) f( {vec_x} )')
  check('X6 近づく先もベクトルの名前', latexToText(raw`\lim_{\vec{x}\to\vec{a}}f\left(\vec{x}\right)`), '@mlim({vec_x},{vec_a}) f( {vec_x} )')
  check('X6 中身が組', latexToText(raw`\lim_{t\to0}\left(\frac{\sin t}{t},\frac{1-\cos t}{t}\right)`), '@lim(t,0) (((sin t)/(t)),((1- cos t)/(t)))')
  let message = ''
  try {
    latexToText(raw`\lim_{\mathbf{x}\to\mathbf{0}^{+}}f\left(\mathbf{x}\right)`)
  } catch (e) {
    message = e instanceof Error ? e.message : String(e)
  }
  check('X6 片側は誤り', message, '多変数の極限には、片側の向き（⁺・⁻）は付けられません')
}

// → の左が式の極限（文書 2 の X5。D12）: \lim_{2x\to1} → @mlim((2x),(1))。片側は 3 つ目、組の左に式があれば組のまま
{
  const raw = String.raw
  check('X5 1 次式', latexToText(raw`\lim_{2x\to1}x^2`), '@mlim((2x),(1)) x^(2)')
  check('X5 2 乗と片側', latexToText(raw`\lim_{x^2\to0^+}\frac{\sin x}{x}`), '@mlim((x^(2)),(0),1) ((sin x)/(x))')
  check('X5 矢印で片側', latexToText(raw`\lim_{x^2\uparrow1}x`), '@mlim((x^(2)),(1),-1) x')
  check('X5 関数の左', latexToText(raw`\lim_{\sin x\to0}\cos x`), '@mlim((sin x),(0)) cos x')
  check('X5 組の左に式', latexToText(raw`\lim_{\left(x+y,\,x-y\right)\to\left(2,0\right)}xy`), '@mlim((x+y,x-y),(2,0)) xy')
  check('X5 3 成分', latexToText(raw`\lim_{(x+y,y+z,z+x)\to(2,2,2)}xyz`), '@mlim((x+y,y+z,z+x),(2,2,2)) xyz')
  check('X5 lim の後の式', limitBody(raw`\lim_{2x\to1}x^2`), 'x^2')
  const message = (src: string) => {
    try {
      latexToText(src)
      return ''
    } catch (e) {
      return e instanceof Error ? e.message : String(e)
    }
  }
  check('X5 数列の条件は誤り', message(raw`\lim_{2n\to\infty,\,n\in\mathbb{N}}a_n`) !== '', true)
  check('X5 組の左の片側は誤り', message(raw`\lim_{(x+y,x-y)\downarrow(2,0)}xy`), '多変数の極限には、片側の向き（⁺・⁻）は付けられません')
  check('X5 左が空', message(raw`\lim_{\to1}x`), 'lim の下に x → a の形で変数と近づく先を書いてください')
}

// サンプルの群「双曲幾何」（文書 3 の Y3）: 12 個、どれも 2D で表示範囲つき。全部の行が計算エンジンの文になり、描く行・値の行は
// core/tests/hyperbolic.rs の y3_samples_draw_at_slider_ends（スライダーの端・点の 4 隅で誤りにならない）が描く文と同じ。
// 点を円板の外へ出さない条件の行は条件として読め、スライダーの範囲の 4 隅（±0.69）では成り立つ
{
  const group = OLD_SAMPLE_GROUPS.find((g) => g.title === '双曲幾何')
  check('Y3 群がある', !!group, true)
  // 初めの 12 個が Y3 の例。文書 23 の ST13 が後ろに足した例（式で書いた測地線・3D の回転面など）は sampleTopics.test.ts で数える
  const samples = (group?.samples ?? []).slice(0, 12)
  check('Y3 数', samples.length, 12)
  check('Y3 2D・表示範囲', samples.every((s) => s.flat === true && s.view !== undefined), true)
  const texts = samples.map((s) => s.items.map((it) => latexToText(it.latex)))
  const rows = texts.flat()
  for (const want of [
    '@hpolygon ((a_1,a_2),(b_1,b_2),(c_1,c_2))',
    '(a_1,a_2)',
    '@hangle ((b_1,b_2),(a_1,a_2),(c_1,c_2))+ @hangle ((a_1,a_2),(b_1,b_2),(c_1,c_2))+ @hangle ((a_1,a_2),(c_1,c_2),(b_1,b_2))',
    'pi -( @hangle ((b_1,b_2),(a_1,a_2),(c_1,c_2))+ @hangle ((a_1,a_2),(b_1,b_2),(c_1,c_2))+ @hangle ((a_1,a_2),(c_1,c_2),(b_1,b_2)))',
    'T(z)=((z+s_1+s_2i)/(1+(s_1-s_2i)z))',
    'S(t)=((t+0.5i)/(1+0.5ti))',
    '@hline (T(0.4),T(S(0.4)))',
    '@hline (T(-0.4i),T(iS(-0.4)))',
    '@tiling (7,3,s_1+s_2i)',
    '@tiling (4,5,s_1+s_2i)',
    '@tiling (6,4,s_1+s_2i)',
    '@tiling (4,4,s_1+s_2i)',
    '@tiling (3,5,s_1+s_2i)',
    '@tiling (8,8)',
    '{omega} (k)=2^(-((1)/(4)))e^((((2k+1) pi i)/(8)))',
    '@hpolygon ( {omega} (0), {omega} (1), {omega} (2), {omega} (3), {omega} (4), {omega} (5), {omega} (6), {omega} (7))',
    '@surface(97,98,-97,-98,99,100,-99,-100)',
    '@hline ((k_1,k_2),(l_1,l_2))',
    '@hpolygon ((k_1,k_2),(l_1,l_2),(m_1,m_2))',
    'pi -( @hangle ((l_1,l_2),(k_1,k_2),(m_1,m_2))+ @hangle ((k_1,k_2),(l_1,l_2),(m_1,m_2))+ @hangle ((k_1,k_2),(m_1,m_2),(l_1,l_2)))',
    '@tiling (7,3)',
    '@tiling (p,q)',
    '@apollonius (n)',
  ])
    check(`Y3 ${want}`, rows.includes(want), true)
  // 境の円（円板。o）・実軸（上半平面。_）の行（2026-12-11 に利用者が決めた）。平面・球の敷き詰めには境が無く、ガスケットは外の円が単位円（-）
  check('Y3 境の円', texts.map((t) => (t.includes('x^(2)+y^(2)=1') ? 'o' : t.includes('y=0') ? '_' : '-')).join(''), 'ooooo--o__o-')
  // 上半平面の行（描く行・値の行）は模型が上半平面
  const upper = samples.flatMap((s) => s.items).filter((it) => it.options?.hyperbolicModel === 'upper').map((it) => latexToText(it.latex))
  check('Y3 上半平面の行', upper.length, 5)
  // 条件の行: 円板の三角形は 3 つ、敷き詰めは 1 つ。点 (±0.69, ±0.69) は |z|² = 0.9522 < 0.98
  check('Y3 条件の数', paramConditions(samples[0].items[6].latex)?.length, 3)
  check('Y3 敷き詰めの条件', paramConditions(samples[2].items[2].latex)?.length, 1)
  check('Y3 4 隅は円板の中', 2 * 0.69 ** 2 < 0.98, true)
  check('Y3 上半平面の条件', paramConditions(samples[8].items[6].latex)?.length, 3)
  // スライダーの範囲（目安）: 円板の点は ±0.69、上半平面の点の虚部は 0.1 から
  check('Y3 円板の点の範囲', samples[0].items.slice(0, 6).map((it) => [it.options?.slider?.min, it.options?.slider?.max]), Array(6).fill([-0.69, 0.69]))
  check('Y3 上半平面の点の虚部', samples[8].items[1].options?.slider?.min, 0.1)
}

// 線形写像の行 \vec{x}\mapsto A\vec{x}（文書 14 の LX1・D1）。今の 2 つの \mapsto（関数の定義・等角写像）は変わらない
{
  const linearCases: [string, string][] = [
    [String.raw`\vec{x}\mapsto A\vec{x}`, '@linear(A)'],
    [String.raw`\mathbf{x}\mapsto A\mathbf{x}`, '@linear(A)'],
    [String.raw`\boldsymbol{x}\mapsto A\boldsymbol{x}`, '@linear(A)'],
    [String.raw`\left(x,y\right)\mapsto A\left(x,y\right)`, '@linear(A)'],
    [String.raw`\left(x,y,z\right)\mapsto A\left(x,y,z\right)`, '@linear(A)'],
    [String.raw`\vec{x}\mapsto\begin{pmatrix}2&1\\1&2\end{pmatrix}\vec{x}`, '@linear(⟦2,1;1,2⟧)'],
    [String.raw`\vec{x}\mapsto AB\vec{x}`, '@linear(AB)'],
    [String.raw`\vec{x}\mapsto A^{-1}A\vec{x}`, '@linear(A^(-1)A)'],
    [String.raw`\vec{x}\mapsto 2A\cdot\vec{x}`, '@linear(2A)'],
    [String.raw`\vec{v} \mapsto A \vec{v}`, '@linear(A)'],
    ['z\\mapsto z^2', '@conformal(z^(2))'],
    ['f\\colon x\\mapsto x^2', 'f(x)=x^(2)'],
  ]
  for (const [src, want] of linearCases) check(`LX1 ${src}`, latexToText(src), want)
  const errorOf = (src: string) => {
    try {
      latexToText(src)
      return ''
    } catch (e) {
      return (e as Error).message
    }
  }
  check('LX1 右辺のベクトルが違う', errorOf(String.raw`\vec{x}\mapsto A\vec{y}`), '線形写像の行は x ↦ A x の形（右辺は 行列 × 同じベクトル）で書いてください')
  check('LX1 組の大きさが違う', errorOf(String.raw`\left(x,y\right)\mapsto A\left(x,y,z\right)`), '線形写像の行は x ↦ A x の形（右辺は 行列 × 同じベクトル）で書いてください')
  check('LX1 行列が無い', errorOf(String.raw`\vec{x}\mapsto\vec{x}`), '線形写像の行には行列を書いてください（x ↦ A x の A）')
  check('LX1 1 文字の左辺は今のまま', errorOf('x\\mapsto Ax'), '名前の無い関数 x ↦ … は、ほかの定義の引数に書いてください（例: T(x ↦ x², 3)）。行にするなら z ↦ f(z) の形です')
}

// 2 次形式 \vec{x}^{T}A\vec{x}（文書 14 の LX10）: 転置の \top・\intercal・T と太字の \mathbf・\boldsymbol は同じ字になる。
// 左右の \vec{x} を成分のベクトルに置き換えるのは計算エンジン（core/tests/quadratic_form.rs が同じ字で確かめる）
{
  const formCases: [string, string][] = [
    [String.raw`\vec{x}^{T}A\vec{x}=1`, '{vec_x} ^(T)A {vec_x} =1'],
    [String.raw`\vec{x}^{\top}A\vec{x}=1`, '{vec_x} ^(T)A {vec_x} =1'],
    [String.raw`\vec{x}^{\intercal}A\vec{x}=1`, '{vec_x} ^(T)A {vec_x} =1'],
    [String.raw`\mathbf{x}^\top A\mathbf{x}=1`, '{vec_x} ^(T)A {vec_x} =1'],
    [String.raw`\boldsymbol{x}^TA\boldsymbol{x}=1`, '{vec_x} ^(T)A {vec_x} =1'],
    [String.raw`\vec{x}\cdot A\vec{x}=1`, '{vec_x} *A {vec_x} =1'],
    [String.raw`\vec{x}^{T}A\vec{x}\le c`, '{vec_x} ^(T)A {vec_x} <=c'],
    [String.raw`\vec{x}^T\begin{pmatrix}2&1\\1&2\end{pmatrix}\vec{x}=1`, '{vec_x} ^(T) ⟦2,1;1,2⟧ {vec_x} =1'],
    // 成分で書いた形は今のまま
    [String.raw`\begin{pmatrix}x&y\end{pmatrix}A\begin{pmatrix}x\\y\end{pmatrix}=1`, '⟦x,y⟧ A ⟦x;y⟧ =1'],
  ]
  for (const [src, want] of formCases) check(`LX10 ${src}`, latexToText(src), want)
}

// 二項関係（文書 13 の RL1）: \sim・\preceq・\prec・\succeq・\succ は記号の関係。\, は字句の区切り（x R y の R を関係と読むかは計算エンジンが決める）。
// ⇔ の定義・平面の点どうしの関係もそのまま渡す（core/tests/relations.rs が同じ字で確かめる）
{
  const relationCases: [string, string][] = [
    [String.raw`R=\{(x,y)\in\mathbb R^2\mid x^2+y^2\le1\}`, 'R= ⦃(x,y)∣((x,y)∈[-∞,∞]×[-∞,∞])∧(x^(2)+y^(2)<=1)⦄'],
    [String.raw`x\,R\,y`, 'x R y'],
    [String.raw`x\,R\,\left(y+1\right)`, 'x R (y+1)'],
    [String.raw`x\sim y\iff x-y\in\mathbb Z`, 'x∼y⇔x-y∈ℤ'],
    [String.raw`x\sim 0.5`, 'x∼0.5'],
    [String.raw`1\sim 3`, '1∼3'],
    [String.raw`\left(x,y\right)\preceq\left(u,v\right)\iff x\le u\land y\le v`, '(x,y)≼(u,v)⇔x<=u∧y<=v'],
    [String.raw`(x,y)\preceq(1,2)`, '(x,y)≼(1,2)'],
    [String.raw`(1,2)\succeq(x,y)`, '(1,2)≽(x,y)'],
    [String.raw`x\prec y`, 'x≺y'],
    [String.raw`x\succ y`, 'x≻y'],
    [String.raw`x\,R\,y\iff x\le y`, 'x R y⇔x<=y'],
    [String.raw`\left\{\left(x,y\right)\mid x\sim y\right\}`, '⦃(x,y)∣x∼y⦄'],
    // 今のまま: 内包表記のコロン・写像の書き方
    [String.raw`\{x : x>0\}`, '⦃x∣x>0⦄'],
    [String.raw`f\colon x\mapsto x^2`, 'f(x)=x^(2)'],
  ]
  for (const [src, want] of relationCases) check(`RL1 ${src}`, latexToText(src), want)
}

// 写像の矢印の書き方（文書 13 の RL2）: f: A → B, x ↦ 式 は、順序対の集合の定義（頭に @arrow）。値の変数は式と変数に無い最初の文字（y・w・v・u…）。
// \mapsto の読み分けは 名前つき（\to があれば矢印の書き方、無ければ関数の定義）→ 左がベクトル → 1 文字（文書 14 の 6 章）。core/tests/relations.rs が同じ字で確かめる
{
  const arrowCases: [string, string][] = [
    [String.raw`f:\mathbb R\to[0,\infty),\ x\mapsto x^2`, '@arrow f= ⦃(x,y)∣((x,y)∈ℝ×[0,∞))∧(y=x^(2))⦄'],
    [String.raw`f\colon\mathbb R\to\left[0,\infty\right),x\mapsto x^2`, '@arrow f= ⦃(x,y)∣((x,y)∈ℝ×[0,∞))∧(y=x^(2))⦄'],
    [String.raw`f:\mathbb{R}\rightarrow\mathbb{R},\ t\mapsto\sin t`, '@arrow f= ⦃(t,y)∣((t,y)∈ℝ×ℝ)∧(y= sin t)⦄'],
    [String.raw`F:\mathbb R^2\to\mathbb R^2,\ (x,y)\mapsto(x^2-y^2,2xy)`, '@arrow F= ⦃(x,y,w,v)∣((x,y,w,v)∈[-∞,∞]×[-∞,∞]×[-∞,∞]×[-∞,∞])∧(w=x^(2)-y^(2)∧v=2xy)⦄'],
    [String.raw`F\colon\mathbb{R}^2\to\mathbb{R}^2,\ \left(x,y\right)\mapsto\left(x+y,x-y\right)`, '@arrow F= ⦃(x,y,w,v)∣((x,y,w,v)∈[-∞,∞]×[-∞,∞]×[-∞,∞]×[-∞,∞])∧(w=x+y∧v=x-y)⦄'],
    [String.raw`k:\mathbb R\to[0,1],\ x\mapsto x^2`, '@arrow k= ⦃(x,y)∣((x,y)∈ℝ×[0,1])∧(y=x^(2))⦄'],
    // 式が y を使えば、値の変数は w
    [String.raw`g:\mathbb R\to\mathbb R,\quad y\mapsto 2y`, '@arrow g= ⦃(y,w)∣((y,w)∈ℝ×ℝ)∧(w=2y)⦄'],
    // 直積より弱い集合の演算は括弧でくくる
    [String.raw`g:A\cup B\to\mathbb R,\ x\mapsto x`, '@arrow g= ⦃(x,y)∣((x,y)∈(A∪B)×ℝ)∧(y=x)⦄'],
    // 今のまま: 関数の定義・等角写像・線形写像・図形の名前の行・内包表記のコロン
    [String.raw`f\colon x\mapsto x^2`, 'f(x)=x^(2)'],
    [String.raw`z\mapsto z^2`, '@conformal(z^(2))'],
    [String.raw`\vec{x}\mapsto A\vec{x}`, '@linear(A)'],
    [String.raw`C: x^2+y^2=1`, 'C= ⦃(x,y)∣x^(2)+y^(2)=1⦄'],
    [String.raw`\{x : x>0\}`, '⦃x∣x>0⦄'],
  ]
  for (const [src, want] of arrowCases) check(`RL2 ${src}`, latexToText(src), want)
  const message = (src: string) => {
    try {
      latexToText(src)
      return ''
    } catch (e) {
      return (e as Error).message
    }
  }
  // 宣言だけの行・変数の書き方の誤り
  check('RL2 宣言だけ（決まりは別の行。文書 42 の ST3）', latexToText(String.raw`f\colon\mathbb Z\to\mathbb Z`), 'f:ℤ→ℤ')
  // 大文字の名前どうしは、代数の写像かもしれないので計算エンジンへ渡す（文書 32 の BA6）。代数でなければ、計算エンジンが同じ誤りを言う（core/tests/bool_set_algebra.rs の homomorphisms）
  check('RL2 名前どうしの宣言', latexToText(String.raw`f\colon A\to B`), 'f:A→B')
  check('RL2 変数が式', message(String.raw`f:\mathbb R\to\mathbb R,\ 2x\mapsto x`).includes('f: A → B, x ↦ 式 の形'), true)
  check('RL2 カンマなし', message(String.raw`f:\mathbb R\to\mathbb R\ x\mapsto x`).includes('f: A → B, x ↦ 式 の形'), true)
}

// 逆関係・合成・像・逆像（文書 13 の RL4）: R^{-1}・S\circ R・f[A]・f(A)・f^{-1}[B] は字のまま計算エンジンへ（集合か関数かは計算エンジンが決める）。
// 像・逆像の角括弧の中の \{…\} は、要素が 1 つでも有限集合
{
  const derivedCases: [string, string][] = [
    [String.raw`(x,y)\in R^{-1}`, '(x,y)∈R^(-1)'],
    [String.raw`Q=R^{-1}`, 'Q=R^(-1)'],
    [String.raw`(x,y)\in S\circ R`, '(x,y)∈S∘R'],
    [String.raw`T=S\circ R`, 'T=S∘R'],
    [String.raw`(S\circ R)^{-1}`, '(S∘R)^(-1)'],
    [String.raw`f[A]`, 'f[A]'],
    [String.raw`f\left[A\right]`, 'f[A]'],
    [String.raw`f(A)`, 'f(A)'],
    [String.raw`y\in f[A]`, 'y∈f[A]'],
    [String.raw`f^{-1}[B]`, 'f^(-1)[B]'],
    [String.raw`f^{-1}\left(B\right)`, 'f^(-1)(B)'],
    [String.raw`x\in f^{-1}[B]`, 'x∈f^(-1)[B]'],
    [String.raw`f^{-1}[\{1\}]`, 'f^(-1)[⦃1⦄]'],
    [String.raw`f^{-1}\left[\left\{1\right\}\right]`, 'f^(-1)[⦃1⦄]'],
    [String.raw`f[\{1,2\}]`, 'f[⦃1,2⦄]'],
    [String.raw`F(x,y)\in B`, 'F(x,y)∈B'],
    // 値が 1 つの平面の写像（3 つ組の集合。f(x, y) として使える）
    [String.raw`f\colon\mathbb R^2\to\mathbb R,\ (x,y)\mapsto x+y`, '@arrow f= ⦃(x,y,w)∣((x,y,w)∈[-∞,∞]×[-∞,∞]×ℝ)∧(w=x+y)⦄'],
    // 今のまま: 関数の合成・逆関数・累乗・添字の角括弧・引数の波括弧
    [String.raw`y=(f\circ g)(x)`, 'y=(f∘g)(x)'],
    [String.raw`h=f\circ g`, 'h=f∘g'],
    [String.raw`y=f^{-1}(x)`, 'y=f^(-1)(x)'],
    [String.raw`y=x^{-1}`, 'y=x^(-1)'],
    [String.raw`a[2]`, 'a[2]'],
    [String.raw`x\in\{1\}`, 'x∈⦃1⦄'],
  ]
  for (const [src, want] of derivedCases) check(`RL4 ${src}`, latexToText(src), want)
}

// 有限集合（文書 13 の FN0・D2）: 波括弧の並びは、定義の行の右辺全体と ∪・∩・∖ の左で印 ⦃…⦄ を付ける（計算エンジンが、式の位置では
// ベクトル、集合の位置では有限集合と読み分ける）。… は等差に広げる。ほかの位置は今までどおり丸括弧
{
  const finiteCases: [string, string][] = [
    [String.raw`A=\{1,2,3\}`, 'A=⦃1,2,3⦄'],
    [String.raw`A=\left\{1,2,3\right\}`, 'A=⦃1,2,3⦄'],
    [String.raw`v=\left\lbrace1,2,3\right\rbrace`, 'v=⦃1,2,3⦄'],
    [String.raw`\vec{v}=\{1,2,3\}`, '{vec_v} =⦃1,2,3⦄'],
    [String.raw`A_1=\{1,2\}`, 'A_1=⦃1,2⦄'],
    [String.raw`A=\{1,\dots,12\}`, 'A=⦃1,2,3,4,5,6,7,8,9,10,11,12⦄'],
    [String.raw`\{1,3,\dots,11\}`, '(1,3,5,7,9,11)'],
    [String.raw`A=\left\{1,3,\ldots,11\right\}`, 'A=⦃1,3,5,7,9,11⦄'],
    [String.raw`A=\{-3,-1,\cdots,5\}`, 'A=⦃-3,-1,1,3,5⦄'],
    [String.raw`A=\{0.1,0.2,\dots,0.5\}`, 'A=⦃0.1,0.2,0.3,0.4,0.5⦄'],
    [String.raw`A=\{5,\dots,1\}`, 'A=⦃5,4,3,2,1⦄'],
    [String.raw`x\in\{1,\ldots,5\}`, 'x∈⦃1,2,3,4,5⦄'],
    [String.raw`\{1,2\}\cup\{3\}`, '⦃1,2⦄∪⦃3⦄'],
    [String.raw`\left\{1,2\right\}\setminus A`, '⦃1,2⦄∖A'],
    [String.raw`R=\{(a,b)\in A\times A\mid a\mid b\}`, 'R= ⦃(a,b)∣((a,b)∈A×A)∧(a∣b)⦄'],
    // 今のまま: カンマの無い波括弧・式の中の並び・外積・ODE の初期値の並び・引数の括弧
    [String.raw`\left\{x+1\right\}`, '(x+1)'],
    [String.raw`2\{1,2\}`, '2(1,2)'],
    [String.raw`\{1,2,3\}\times\{4,5,6\}`, '(1,2,3)×(4,5,6)'],
    [String.raw`y'=y,\ y\left(0\right)=\left\{0.2,0.5\right\}`, "y'=y, y(0)=(0.2,0.5)"],
    [String.raw`A=\{1,2,3\}+B`, 'A=(1,2,3)+B'],
    [String.raw`x\in\left\{1,2,3\right\}`, 'x∈⦃1,2,3⦄'],
    [String.raw`x\in(1,2)`, 'x∈(1,2)'],
  ]
  for (const [src, want] of finiteCases) check(`FN0 ${src}`, latexToText(src), want)
  const message = (src: string) => {
    try {
      latexToText(src)
      return ''
    } catch (e) {
      return (e as Error).message
    }
  }
  check('FN0 終わりに届かない', message(String.raw`A=\{1,\dots,3.5\}`).includes('終わりの 3.5 に届きません'), true)
  check('FN0 … が 2 つ', message(String.raw`A=\{1,\dots,5,\dots,9\}`).includes('1 つだけ'), true)
  check('FN0 数でない', message(String.raw`A=\{a,\dots,9\}`).includes('数で書いて'), true)
  check('FN0 4096 個より多い並びは … のまま渡す', latexToText(String.raw`A=\{1,\dots,5000\}`), 'A=⦃1,…,5000⦄')
  check('FN0 4096 個はよい', latexToText(String.raw`A=\{1,\dots,4096\}`).split(',').length, 4096)
}

// 指示関数の値（文書 23 の ST1・D8）: 引数のある \mathbf{1}_S(x) は「S に入れば 1、それ以外 0」の場合分け（計算エンジンの @indicator が読み方の行を出す）。
// 値は core/tests/sample_topics.rs（x = 1 で 1/3・∫ = 2・L^p ノルム = 場合分けの形と同じ）
{
  const indicatorCases: [string, string][] = [
    // 区間の直書き（3002・3102）・端の開閉・±∞ の端は無し
    [String.raw`y=\mathbf{1}_{[0,1)}(x)`, 'y= @indicator( @cases(1, 0<=x<1; 0) )'],
    [String.raw`y=\mathbf{1}_{\left[0,1\right)}\left(x\right)`, 'y= @indicator( @cases(1, 0<=x<1; 0) )'],
    [String.raw`y=\mathbb{1}_{[0,\infty)}(x)`, 'y= @indicator( @cases(1, 0<=x; 0) )'],
    // 集合の名前（3101）・引数 2 つは点の所属・集合の式
    [String.raw`y=\mathbf{1}_A\left(x\right)`, 'y= @indicator( @cases(1, x∈A; 0) )'],
    [String.raw`z=\mathbb 1_{A}(x,y)`, 'z= @indicator( @cases(1, (x,y)∈A; 0) )'],
    [String.raw`y=\mathbf{1}_{\left\{x\mid x>0\right\}}(x)`, 'y= @indicator( @cases(1, x∈ ⦃x∣x>0⦄; 0) )'],
    // 引数の式は中身ごと（3003 の 3 行目）・積分の中（3010）・係数（3013）
    [String.raw`\int_{-3}^{3}\mathbf{1}_{[1,4)}\left(x^2\right)\,dx`, '@int(x,-3,3)(@indicator( @cases(1, 1<=x^(2)<4; 0) ))'],
    [String.raw`y=\int_0^x\mathbf{1}_{\left[\frac13,\frac23\right]}\left(s\right)ds`, 'y= @int(s,0,x)(@indicator( @cases(1, ((1)/(3))<=s<=((2)/(3)); 0) ))'],
    [String.raw`y=n^{\alpha}\mathbf{1}_{\left(0,\frac1n\right)}\left(x\right)`, 'y=n^({alpha}) @indicator( @cases(1, 0<x<((1)/(n)); 0) )'],
    // 直積の区間は引数ごと（215 の形）
    [String.raw`z=h\mathbf{1}_{[0, 1) \times [0, 2)}(x, y)`, 'z=h @indicator( @cases(1, 0<=x<1∧0<=y<2; 0) )'],
    // 条件の添字（引数なし）・外側の波括弧（448 の形）
    [String.raw`y=\mathbf 1_{x>0}`, 'y= @indicator( @cases(1, x>0; 0) )'],
    [String.raw`y=\mathbf 1_{\{x\ge 0\}}`, 'y= @indicator( @cases(1, x>=0; 0) )'],
    [String.raw`\sum_{i=1}^{n} \mathbf{1}_{u_i \neq v_i}`, '@sum(i,1,n) @indicator( @cases(1, u_(i)≠v_(i); 0) )'],
    // \bm{1} も同じ。行の頭でも = が続かなければ値
    [String.raw`\bm{1}_A(x)`, '@indicator( @cases(1, x∈A; 0) )'],
    [String.raw`f(x)=\mathbf{1}_{A}(x)`, 'f(x)= @indicator( @cases(1, x∈A; 0) )'],
    // 条件の添字に、条件の文字そのものの引数（mi1。前は決まっていない名前 {one_x0} で、行が誤りになった）
    [String.raw`y=\mathbf 1_{x>0}(x)`, 'y= @indicator( @cases(1, x>0; 0) )'],
    // 今のまま名前: 行の頭の定義の左辺（308）・引数の無い集合の添字・条件の文字でない引数
    [String.raw`\mathbf{1}_{[a, b]}(x) = \begin{cases} 1 & (a \le x \le b) \\ 0 & (\text{otherwise}) \end{cases}`, '{one_ab} (x)= @cases(1, (a<=x<=b); 0)'],
    [String.raw`y=\mathbf{1}_A`, 'y= {one_A}'],
    [String.raw`y=\mathbf 1_{x>0}(2)`, 'y= {one_x0} (2)'],
    // RD3 の飾りの付いた名前は今のまま
    [String.raw`\overline{B}_2(\bm 0)=\{1,2,3\}`, '{bar_B2} =⦃1,2,3⦄'],
  ]
  for (const [src, want] of indicatorCases) check(`ST1 ${src}`, latexToText(src), want)
}

// 張る空間（文書 23 の ST4・D11）: span{v₁, …, v_k} は @span(v₁, …, v_k)（列が v_i の行列の像と同じ図。1 本でも直線）。
// 図・説明・dim は core/tests/sample_topics.rs の st4_
{
  const spanCases: [string, string][] = [
    [String.raw`\operatorname{span}\left\{\left(1,0,1\right),\left(0,1,1\right)\right\}`, '@span((1,0,1),(0,1,1))'],
    [String.raw`\operatorname{span}\left\{\left(1,2\right)\right\}`, '@span((1,2))'],
    [String.raw`\dim\operatorname{span}\left\{\left(1,2\right),\left(2,4\right)\right\}`, '@dim @span((1,2),(2,4))'],
    // MathLive の波括弧（\lbrace）・ベクトルの名前・スライダーの文字・\mathrm・大文字の Span・縦のベクトル
    [String.raw`\operatorname{span}\left\lbrace\vec{v_1},\vec{v_2}\right\rbrace`, '@span({vec_v_1},{vec_v_2})'],
    [String.raw`\mathrm{span}\{(1,a,0),(0,1,b)\}`, '@span((1,a,0),(0,1,b))'],
    [String.raw`\operatorname{Span}\{\mathbf{u}\}`, '@span({vec_u})'],
    [String.raw`\operatorname{span}\left\{\begin{pmatrix}1\\2\end{pmatrix}\right\}`, '@span(⟦1;2⟧)'],
    // Im は今のまま（行列の像・虚部は計算エンジンが分ける）
    [String.raw`\operatorname{Im}\begin{pmatrix}1&0\\0&1\\1&1\end{pmatrix}`, 'Im ⟦1,0;0,1;1,1⟧'],
  ]
  for (const [src, want] of spanCases) check(`ST4 ${src}`, latexToText(src).trim(), want)
  const message = (src: string) => {
    try {
      latexToText(src)
      return ''
    } catch (e) {
      return (e as Error).message
    }
  }
  check('ST4 波括弧が無い', message(String.raw`\operatorname{span}(1,2)`).includes('波括弧'), true)
}

// 分野ごとの見方の書き方（文書 25 の FV0a）: 確率・平均・∗・ギリシャ文字の添字・終わりが文字の番号の並び
{
  const viewCases: [string, string][] = [
    // 確率: 条件は指示関数の平均の形で渡す（関係は引数にできないため）。カンマは「かつ」、∣ は条件つき（引数 2 つ）
    [String.raw`P\left(X\le1\right)`, '@prob(@cases(1,X<=1;0))'],
    [String.raw`\Pr(X\le1)`, '@prob(@cases(1,X<=1;0))'],
    [String.raw`\mathbb{P}(X\le1)`, '@prob(@cases(1,X<=1;0))'],
    [String.raw`P(X\le1,Y\le1)`, '@prob(@cases(1,(X<=1)∧(Y<=1);0))'],
    [String.raw`P(X\le1\mid Y>0)`, '@prob(@cases(1,X<=1;0),@cases(1,Y>0;0))'],
    [String.raw`4P(U^2+V^2\le1)`, '4 @prob(@cases(1,U^(2)+V^(2)<=1;0))'],
    [String.raw`y=P(Y>x)`, 'y= @prob(@cases(1,Y>x;0))'],
    [String.raw`P(\varepsilon_1>0)`, '@prob(@cases(1,{varepsilon}_1>0;0))'],
    [String.raw`\mathbb{E}\left[X^2\right]`, '@mean(X^(2))'],
    [String.raw`\mathbb{V}[X]`, '@var(X)'],
    // 自分の関数・点・範囲の条件は、今までどおり
    [String.raw`P(x)=x^2`, 'P(x)=x^(2)'],
    [String.raw`P(x)\le 3`, 'P(x)<=3'],
    [String.raw`P(1,2)`, 'P(1,2)'],
    [String.raw`X\le1,Y\le1`, 'X<=1,Y<=1'],
    [String.raw`y=x^2 (0\le x\le2)`, 'y=x^(2),0<=x<=2'],
    // 後ろの括弧は確率でなく範囲（文書 33 の TI12。前は括弧のまま残って誤りだった。範囲は paramRangeRow が欄に入れる）
    [String.raw`(1-t)A+tP (0\le t\le1)`, '(1-t)A+tP,0<=t<=1'],
    [String.raw`E[X]`, 'E[X]'],
    // ∗ は ⊛（関数どうしなら畳み込み、ほかは積。計算エンジンが分ける）。上付きは共役のまま
    [String.raw`y=(f\ast g)(x)`, 'y=(f ⊛ g)(x)'],
    // 貼り付けた (f*g)(x) も畳み込み。打った * は \cdot（積）
    [String.raw`y=(f*g)(x)`, 'y=(f ⊛ g)(x)'],
    [String.raw`y=(f\cdot g)(x)`, 'y=(f*g)(x)'],
    [String.raw`y=(a*b)x`, 'y=(a*b)x'],
    [String.raw`\partial_{\mathrm{conv}}f(0)`, '∂f(0)'],
    [String.raw`2\ast3`, '2 ⊛ 3'],
    [String.raw`z^{\ast}`, 'z^(∗)'],
    [String.raw`z^\ast`, 'z^(∗)'],
    ['x*y', 'x*y'],
    // ギリシャ文字の添字
    [String.raw`\psi_t`, '{psi}_(t)'],
    [String.raw`\rho_{xx}`, '{rho}_(xx)'],
    [String.raw`\varepsilon_n`, '{varepsilon}_(n)'],
    [String.raw`\mu_{n+1}`, '{mu}_(n+1)'],
    [String.raw`\omega_0`, '{omega}_0'],
    [String.raw`X_k\sim U(0,1)`, 'X_(k)∼U(0,1)'],
    // 終わりが文字の番号の並び
    [String.raw`\{(k,k^2)\mid k\in\{0,\dots,n-1\}\}`, '⦃(k,k^(2))∣(k∈ℤ)∧(0<=k<=n-1)⦄'],
    [String.raw`\{(k,k^2)\mid k\in\{m,\dots,n\}\}`, '⦃(k,k^(2))∣(k∈ℤ)∧(m<=k<=n)⦄'],
    // 並べた文字の全部に同じ範囲
    [String.raw`\{(i,j,ij)\mid i,j\in\{1,\dots,n\}\}`, '⦃(i,j,ij)∣(i∈ℤ)∧(1<=i<=n)∧(j∈ℤ)∧(1<=j<=n)⦄'],
    [String.raw`\{(a,b,c)\mid a,b,c\in\{0,\ldots,m\},\ a<b\}`, '⦃(a,b,c)∣(a∈ℤ)∧(0<=a<=m)∧(b∈ℤ)∧(0<=b<=m)∧(c∈ℤ)∧(0<=c<=m), a<b⦄'],
    [String.raw`\{(i,k)\mid i<4,k\in\{1,\dots,n\}\}`, '⦃(i,k)∣i<4,(k∈ℤ)∧(1<=k<=n)⦄'],
    // 命令は 1 つの名前のまま届く（計算エンジンの core/src/views/mod.rs が読む）
    [String.raw`\operatorname{act}(S,r,s)`, '{act} (S,r,s)'],
    [String.raw`X\sim\operatorname{viewprobe}(2)`, 'X∼ {viewprobe} (2)'],
  ]
  for (const [src, want] of viewCases) check(`FV0 ${src}`, latexToText(src).trim(), want)
}

// 経路の宣言は、範囲つきの関数の定義に（core/src/textbook/paths.rs）
for (const [src, want] of [
  [String.raw`\gamma\colon[0,1]\to\mathbb{C},\ \gamma(t)=(1+i)t`, '{gamma} (t)= @cases((1+i)t,0<=t<=1)'],
  [String.raw`\gamma:\left[0,\pi\right]\to\mathbb{C},\ t\mapsto e^{it}`, '{gamma} (t)= @cases(e^(it),0<=t<= pi)'],
  [String.raw`\oint_{|z|=1}\frac{d\bar{z}}{z}`, 'conj(@intset((z),abs(z)=1; {d_z})(conj(((1)/(z)))))'],
  [String.raw`\oint_{|\zeta|=1}\frac{d\zeta}{\zeta}`, '@intset((w),abs(w)=1; {d_w})(((1)/(w)))'],
]) check(`経路 ${src}`, latexToSetText(src).trim(), want)

// 区間を打っている途中の [0]・[a] は、断るだけ（前は同じ字のまま自分を呼び続けて、変換が落ちた）
for (const src of [String.raw`\int_{[0]}dx`, String.raw`\int_{[a]}z\,dz`, String.raw`\oint_{[it]}dz`]) {
  let message = ''
  try {
    latexToSetText(src)
  } catch (e) {
    message = String(e)
  }
  check(`途中の区間 ${src}`, message.includes('積分する領域は'), true)
}

// 番号の付いた名前の、値の等式の引数を落とさない（前は f_3(2)=8 が黙って f_3=8 になった）。右辺が集合の定義 B_1(0)=\{…\} は、今までどおり名前だけ
for (const [src, want] of [
  ['f_3(2)=8', 'f_3(2)=8'],
  ['P_2(-1)=1', 'P_2(-1)=1'],
  [String.raw`\varphi_1(0)=1`, '{phi}_1(0)=1'],
  ['f_1(2)=(1,2)', 'f_1(2)=(1,2)'],
  [String.raw`B_1(0)=\{1,2,3\}`, 'B_1=(⦃1,2,3⦄)'],
  ['U_1(0)=(-1,1)', 'U_1=(-1,1)'],
]) check(`番号の付いた名前 ${src}`, latexToSetText(src).replace(/ /g, ''), want)

// z でない文字の複素平面の曲線の名前と、その上の dw（前は C: |w|=1 が読めず、dw は平面の点の集合の積分に、|\zeta| は閉じない縦棒になった）
for (const [src, want] of [
  ['C:|w|=1', 'C=⦃w∣(w∈ℂ)∧(abs(w)=1)⦄'],
  [String.raw`C:|\zeta-1|=2`, 'C=⦃{zeta}∣({zeta}∈ℂ)∧(abs({zeta}-1)=2)⦄'],
  [String.raw`C:|\zeta|=1`, 'C=⦃{zeta}∣({zeta}∈ℂ)∧(abs({zeta})=1)⦄'],
  ['C:|z|=1', 'C=⦃(x,y,z)∣abs(z)=1⦄'],
]) check(`複素平面の曲線の名前 ${src}`, latexToSetText(namedFigureLatex(src) ?? src).replace(/ /g, ''), want)
check('名前の曲線の dw', latexToText(String.raw`\oint_{C}\frac{dw}{w}`).replace(/ /g, ''), '@intset(C;{d_w})(((1)/(w)))')

// 積分の文字が w・ζ の経路の説明（前は「範囲が点・大きさ 0 の範囲の上の積分は 0」と誤った説明だった）
for (const [src, kind, region] of [
  [String.raw`\oint_{|w|=1}\frac{dw}{w}`, '複素積分', '円 |w| = 1（反時計回り）'],
  [String.raw`\oint_{|w-z|=1}\frac{e^w}{w-z}dw`, '複素積分', '円 |w − z| = 1（反時計回り）'],
  [String.raw`\oint_{|\zeta|=2}\frac{d\zeta}{\zeta}`, '複素積分', '円 |ζ| = 2（反時計回り）'],
  [String.raw`\oint_{|z|=1}\frac{dz}{z}`, '複素積分', '円 |z| = 1（反時計回り）'],
]) {
  const got = integralKinds(src)[0]
  check(`経路の説明 ${src}`, [got?.kind, got?.region], [kind, region])
}

// 2 つの複素数の経路の上の積分の説明（前は「範囲が点・大きさ 0 の範囲の上の積分は 0」と誤った説明だった）
for (const [src, kind] of [
  [String.raw`\iint_{|z|=1,|w|=2}|dz||dw|`, '2 つの経路の弧長についての積分'],
  [String.raw`\iint_{\{(z,w)\mid|z|=1,|w|=2\}}|dz||dw|`, '2 つの経路の弧長についての積分'],
  [String.raw`\iint_D|dz||dw|`, '2 つの経路の弧長についての積分'],
  [String.raw`\iint_{|z|=1,|w|=2}\frac{dz\,dw}{zw}`, '2 つの経路の上の複素積分'],
  [String.raw`\iint_{x^2+y^2=1,x=0}f\,dx\,dy`, '範囲が点'],
]) check(`2 つの経路の説明 ${src}`, integralKinds(src, { D: String.raw`\{(z,w)\mid|z|=1,|w|=2\}` })[0]?.kind, kind)

// 等式で書いた曲面・曲線の上の F · dS・F · dr の図では、名前だけの場 F を点での値の形にする（F · (∇G) は F(∇G) と読まれる）
for (const [src, want] of [
  [String.raw`\iint_{\{(x,y,z)\mid x^2+y^2+z^2=1\}}F\cdot dS`, '(@at(F,x,x,y,y,z,z))*('],
  [String.raw`\iint_{\{(x,y,z)\mid x^2+y^2+z^2=1\}}\mathbf F\cdot d\mathbf S`, '(@at({vec_F},x,x,y,y,z,z))*('],
  [String.raw`\iint_{\{(x,y,z)\mid x^2+y^2+z^2=1\}}(x,y,z)\cdot dS`, '((x,y,z))*('],
  [String.raw`\oint_{\{(x,y)\mid x^2+y^2=1\}}F\cdot dr`, '(@at(F,x,x,y,y))*('],
]) {
  const v = integralDisplay(src, 1, 1, false)
  check(`名前の場の図 ${src}`, v !== null && 'latex' in v && latexToSetText(v.latex).replace(/ /g, '').includes(want), true)
}

// 曲線を横切る F · n ds の説明（前は「範囲が点・積分は 0」か、接線の F · dr の説明だった）
for (const curve of [String.raw`x^2+y^2=4`, String.raw`\{(x,y)\mid x^2+y^2=4\}`]) {
  check(`流束の説明 ${curve}`, integralKinds(String.raw`\oint_{${curve}}(x,y)\cdot\vec n\,ds`)[0]?.kind, 'ベクトル場の流束（曲線を横切る量）')
  check(`線積分の説明 ${curve}`, integralKinds(String.raw`\oint_{${curve}}(x,y)\cdot d\vec r`)[0]?.kind, 'ベクトル場の線積分')
}

// 弧長の分子 |dz|（前は微分形式と読んで誤り）
check('弧長の分数', latexToText(String.raw`\oint_{|z|=2}\frac{|dz|}{|z-1|^2}`).replace(/ /g, ''), '@intset((z),abs(z)=2;{absd_z})(((1)/(abs(z-1)^(2))))')

// 余りの環の上の和・積（residueRange.ts。前は「条件には…」の誤り）
for (const [src, want] of [
  [String.raw`\sum_{x\in\mathbb F_5}x^2`, '@residue((@sumset(x;0<=x<=4)x^(2));5)'],
  [String.raw`\sum_{x\in\mathbb{F}_{7}^{\times}}\frac1x=0`, '@residue((@sumset(x;1<=x<=6)((1)/(x)));(0);7)'],
  [String.raw`\prod_{a\in\mathbb F_7\setminus\{0\}}a=-1`, '@residue((@prodset(a;1<=a<=6)a);(-1);7)'],
  [String.raw`\sum_{a\in\mathbb Z/6\mathbb Z\setminus\{0\}}a=3`, '@residue((@sumset(a;1<=a<=5)a);(3);6)'],
  [String.raw`\sum_{x\in\mathbb Z/6\mathbb Z}x`, '@residue((@sumset(x;0<=x<=5)x);6)'],
  [String.raw`\sum_{x\in\left(\mathbb Z/8\mathbb Z\right)^\times}x`, '@residue((@sumset(x;1<=x<=8,gcd(x,8)=1)x);8)'],
  [String.raw`\sum_{k\in\mathbb Z}\frac1{1+k^2}`, '@sumset(k;k∈ℤ)((1)/(1+k^(2)))'],
]) {
  check(`余りの環 ${src}`, latexToText(src).replace(/ /g, ''), want)
  check(`余りの環（集合の行）${src}`, latexToSetText(src).replace(/ /g, ''), want)
}

// 留数の別の書き方
for (const [src, want] of [
  [String.raw`\operatorname{Res}_{z=i}\frac1z`, '@res(z,i)((1)/(z))'],
  [String.raw`\operatorname{Res}_{i}\frac1z`, '@res(z,i)((1)/(z))'],
  [String.raw`\operatorname{Res}\left(\frac1z,i\right)`, '(@res(z,i)(((1)/(z))))'],
  [String.raw`\operatorname{Res}(\frac1w;w=i)`, '(@res(w,i)(((1)/(w))))'],
  [String.raw`\operatorname{Res}_{z=\infty}\frac1z`, '@res(z,∞)((1)/(z))'],
]) check(`留数 ${src}`, latexToText(src).replace(/ /g, ''), want)

// 母関数の係数 [x^n]f(x)（前はガウス記号と読み、[x^3](1+x)^5=10 が陰関数、[q^4](…)^2=4 が「偽」になった）
for (const [src, want] of [
  ['[x^3](1+x)^5=10', '@coef(x,3)(1+x)^(5)=10'],
  [String.raw`[q^{10}]\prod_{k=1}^{\infty}\frac{1}{1-q^k}`, '@coef(q,10)@prod(k,1,∞)((1)/(1-q^(k)))'],
  ['[x^2y^3](1+x+y)^5', '@coef(x,2)@coef(y,3)(1+x+y)^(5)'],
  ['[x^n]f(x)', '@coef(x,n)f(x)'],
  ['y=[x^2]', 'y=@gauss(x^(2))'],
  ['[x^2]+1', '@gauss(x^(2))+1'],
  [String.raw`[x^2]\cdot(1+x)`, '@gauss(x^(2))*(1+x)'],
  ['[x](1+x)', '@gauss(x)(1+x)'],
  ['[x^2](1+y)', '@gauss(x^(2))(1+y)'],
]) check(`係数 ${src}`, latexToText(src).replace(/ /g, ''), want)

// 複素平面の格子の点の集合（√−2 は √2 i に。前は条件がいつも偽になり「0 個」と誤った）
for (const [src, want] of [
  [String.raw`\{z\in\mathbb{Z}[i]\mid|z|\le2\}`, '⦃a+bi∣a,b∈ℤ,abs((a+bi))<=2⦄'],
  [String.raw`\{z\in\mathbb{Z}[i]\mid z\bar z=5\}`, '⦃a+bi∣a,b∈ℤ,(a^(2)+b^(2))=5⦄'],
  [String.raw`\{z\in\mathbb{Z}[\sqrt{-2}]\mid|z|^2=3\}`, '⦃a+bsqrt(2)i∣a,b∈ℤ,(a^(2)+2b^(2))=3⦄'],
  [String.raw`\{a+b\sqrt{-2}\mid a,b\in\mathbb{Z},|a+b\sqrt{-2}|\le2\}`, '⦃a+bsqrt(2)i∣a,b∈ℤ,abs(a+bsqrt(2)i)<=2⦄'],
]) check(`格子の点の集合 ${src}`, latexToSetText(src).replace(/ /g, ''), want)

check("導関数の絶対値", latexToText("|z'|=1").replace(/ /g, ''), "abs(z')=1")
check("導関数の絶対値の積", latexToText("|f'(x)||g'|").replace(/ /g, ''), "abs(f'(x))abs(g')")
// Σ・Π の下の、式の値の条件（前は「添字を書いてください」の誤り）。反対の辺の n は外の文字
for (const [src, want] of [
  [String.raw`\sum_{a^2+b^2=n}1`, '@sumset((a,b);a^(2)+b^(2)=n)1'],
  [String.raw`\sum_{a^2+b^2\le r^2}1`, '@sumset((a,b);a^(2)+b^(2)<=r^(2))1'],
  [String.raw`\sum_{7=a^2+ab+b^2}1`, '@sumset((a,b);7=a^(2)+ab+b^(2))1'],
  [String.raw`\sum_{a+b=n,\,a,b\ge0}ab`, '@sumset((a,b);a+b=n,a>=0,b>=0)ab'],
  [String.raw`\sum_{\substack{ab\le6\\a,b\ge1}}1`, '@sumset((a,b);ab<=6,a>=1,b>=1)1'],
  [String.raw`\sum_{\gcd(a,b)=1,\,1\le a,b\le4}1`, '@sumset((a,b);gcd(a,b)=1,1<=a<=4,1<=b<=4)1'],
  [String.raw`\sum_{k^2\le n}k`, '@sumset(k;k^(2)<=n)k'],
  [String.raw`\sum_{k\ge1,\,k^2\le n}k`, '@sumset(k;k>=1,k^(2)<=n)k'],
  [String.raw`\sum_{1\le a\le n}\sum_{b\ge1,\,a^2+b^2=n}1`, '@sumset(a;1<=a<=n)@sumset(b;b>=1,a^(2)+b^(2)=n)1'],
  [String.raw`\sum_{z^4=1}z`, '@sumset(z;z^(4)=1)z'],
  [String.raw`\sum_{\gcd(m,n)=1,\,1\le m\le n}m`, '@sumset(m;gcd(m,n)=1,1<=m<=n)m'],
  [String.raw`\sum_{a+b=5,\,1\le a<b}ab`, '@sumset((a,b);a+b=5,1<=a<b)ab'],
  [String.raw`\sum_{d^2\mid n}\mu(d)`, '@sumset(d;d^(2)∣n)mu(d)'],
  [String.raw`\sum_{|a|+|b|\le2}1`, '@sumset((a,b);abs(a)+abs(b)<=2)1'],
  [String.raw`\sum_{k\equiv1\pmod4,\,1\le k\le20}k`, '@sumset(k;mod((k)-(1),4)=0,1<=k<=20)k'],
  // 今までの読み
  [String.raw`\sum_{1\le m\le n,\gcd(m,n)=1}m`, '@sumset(m;1<=m<=n,gcd(m,n)=1)m'],
  [String.raw`\sum_{1\le i<j\le4}ij`, '@sumset(i;1<=i<j<=4)ij'],
  [String.raw`\sum_{d\mid12}d`, '@sumset(d;d∣12)d'],
  [String.raw`\sum_{1\le i,j\le3}ij`, '@sumset((i,j);1<=i<=3,1<=j<=3)ij'],
]) check(`式の値の条件 ${src}`, latexToText(src).replace(/ /g, ''), want)
// 多項式の根の全部を動く和・積（右辺が 0 なら、x・α でも）と、定義の中の \substack・多項式を動く ∃
for (const [src, want] of [
  [String.raw`\sum_{x^3-x=0}x^2`, '@sumset(x;x^(3)-x=0)x^(2)'],
  [String.raw`\prod_{\alpha^2-3\alpha+1=0}(2-\alpha)`, '@prodset({alpha};{alpha}^(2)-3{alpha}+1=0)(2-{alpha})'],
  [String.raw`\prod_{f(\alpha)=0}(2-\alpha)`, '@prodset({alpha};f({alpha})=0)(2-{alpha})'],
  [String.raw`f(n)=\begin{cases}1&n=1\\-\sum_{\substack{d\mid n\\d<n}}f(d)&n>1\end{cases}`, 'f(n)=@cases(1,n=1;-@sumset(d;d∣n,d<n)f(d),n>1)'],
  [String.raw`\exists q(x)\in\mathbb Q[x],\ x^3-1=(x-1)q(x)`, '@exists(q∈ℚ@gauss(x))x^(3)-1=(x-1)q'],
  [String.raw`\exists q\in\mathbb F_3[x],\ x^3+1=(x+1)q`, '@exists(q∈{vec_F}_3@gauss(x))x^(3)+1=(x+1)q'],
  [String.raw`\operatorname{Res}(x^2-6x+8,x)`, '@resultant(x^(2)-6x+8;x)'],
  [String.raw`\operatorname{Res}(z^2+1,a)`, '(@res(z,a)(z^(2)+1))'],
  [String.raw`\exists h\left(t\right)\in\mathbb{Z}\left[t\right],\ t^2=th(t)`, '@exists(h∈ℤ@gauss(t))t^(2)=th'],
]) check(`根と多項式 ${src}`, latexToSetText(src).replace(/ /g, ''), want)
for (const src of [String.raw`\sum_{x^2=4}x`, String.raw`\sum_{a_1+a_2=3}1`]) check(`決めつけない ${src}`, (() => { try { latexToText(src); return '読めた' } catch { return '誤り' } })(), '誤り')

// ほかの行で決めた経路の名前は、「範囲がまだ空」と言わない
check('経路の名前 z', integralKinds('\\int_{K}z^2dz', { K: '' }, new Set(['K']))[0]?.region.includes('まだ空'), false)
check('経路の名前 w', integralKinds('\\int_{K}w^2dw', { K: '' }, new Set(['K']))[0]?.region.includes('まだ空'), false)

// 経路の、教科書の書き方（pathRegions.ts）
for (const [src, want] of [
  [String.raw`\oint_{x^2+y^2=4}(-y,x)\cdot d\mathbf r`, '@intset((x,y),x^(2)+y^(2)=4;{vec},{d_r})((-y,x))'],
  [String.raw`\oint_{x^2+y^2=4}(-y,x)\cdot(dx,dy)`, '@intset((x,y),x^(2)+y^(2)=4;{vec},{d_r})((-y,x))'],
  [String.raw`\oint_{x^2+y^2=4}(-y,x)\cdot d\vec{\ell}`, '@intset((x,y),x^(2)+y^(2)=4;{vec},{d_r})((-y,x))'],
  [String.raw`\iint_{x^2+y^2+z^2=1}(x,y,z)\cdot d\vec S`, '@intset((x,y,z),x^(2)+y^(2)+z^(2)=1;{vec},{d_S})((x,y,z))'],
  [String.raw`\oint_{\partial D(0,2)}z\,dz`, '@intset((z),abs(z)=2;{d_z})(z)'],
  [String.raw`\oint_{\partial D_2(1)}z\,dz`, '@intset((z),abs(z-(1))=2;{d_z})(z)'],
  [String.raw`\oint_{C(i;1)}w\,dw`, '@intset((w),abs(w-(i))=1;{d_w})(w)'],
  [String.raw`\oint_{\partial\mathbb{D}}z\,dz`, '@intset((z),abs(z)=1;{d_z})(z)'],
  [String.raw`\oint_{\partial D(0,2)}x\,dy`, '@intset((x,y),x^(2)+y^(2)=(2)^(2);{d_y})(x)'],
  [String.raw`\int_{\gamma,\,0\le t\le1}z\,dz`, '@intset({gamma}(t),0<=t<=1;{d_z})(z)'],
  [String.raw`\int_{\gamma_1-\gamma_2}z\,dz+1`, '(@intset({gamma}_1;{d_z})(z)-@intset({gamma}_2;{d_z})(z))+1'],
  [String.raw`\int_{(0,0)}^{(1,2)}2xy\,dx+x^2\,dy`, '@intset(((0)+t*((1)-(0)),(0)+t*((2)-(0))),0<=t<=1;{vec},{d_r},{free})((2xy,x^(2)))'],
  [String.raw`\int_{(0,0)}^{(1,2)}F\cdot d\vec r`, '@intset(((0)+t*((1)-(0)),(0)+t*((2)-(0))),0<=t<=1;{vec},{d_r},{free})(F)'],
  [String.raw`\oint_{x^2+y^2=4}(x,y)\cdot\vec n\,ds`, '@intset((x,y),x^(2)+y^(2)=4;{vec},{d_n})((x,y))'],
  [String.raw`\delta_{k0}`, '@cdiff(k*0)'],
  // 今までの読み（実の線積分の鎖・集合の境界）
  [String.raw`\int_{C_1+C_2}x\,dy`, '@intset((x,y),(x,y)∈C_1+C_2;{d_y})(x)'],
  [String.raw`\oint_{\partial D}x\,dy`, '@intset((x,y),(x,y)∈∂(D);{d_y})(x)'],
  [String.raw`\sum_{\max(|a|,|b|)\le2}1`, '@sumset((a,b);-(2)<=a<=2,-(2)<=b<=2)1'],
  [String.raw`\sum_{\max(a,b)\le3,\,a,b\ge1}ab`, '@sumset((a,b);a<=3,b<=3,a>=1,b>=1)ab'],
]) check(`経路 ${src}`, latexToText(src).replace(/ /g, ''), want)

// 微分を分子に書いて割る積分は、分数で書いたものと同じ。分母がどこまでか決まらないものは書き替えない
for (const [src, same] of [
  [String.raw`\int_1^2dx/x`, String.raw`\int_1^2\frac{1}{x}dx`],
  [String.raw`\oint_{|z|=1}dz/z^2=0`, String.raw`\oint_{|z|=1}\frac{1}{z^2}dz=0`],
  [String.raw`\int_0^1(x+1)dx/(1+x^2)+1`, String.raw`\int_0^1\frac{(x+1)}{(1+x^2)}dx+1`],
  [String.raw`\int_1^2\int_1^2dx\,dy/y`, String.raw`\int_1^2\int_1^2\frac{1}{y}dx\,dy`],
  [String.raw`\int_0^\pi dx/\left(2+\cos x\right)`, String.raw`\int_0^\pi\frac{1}{\left(2+\cos x\right)}dx`],
]) check(`割る微分 ${src}`, latexToText(src).replace(/ /g, ''), latexToText(same).replace(/ /g, ''))
check('割る微分 dx/x ln x', latexToText(String.raw`\int_1^2dx/x\ln x`).includes('/x ln x'), true)

// 直積の片側の {0} は集合。小数部分との積は今までどおり
for (const [src, want] of [
  [String.raw`A\cup(\{0\}\times[-1,1])`, 'A∪(⦃0⦄×[-1,1])'],
  [String.raw`A\cup\left(\left\lbrace0\right\rbrace\times\left[-1,1\right]\right)`, 'A∪(⦃0⦄×[-1,1])'],
  [String.raw`\mathbb R\times\{0\}`, 'ℝ×⦃0⦄'],
  [String.raw`\{x\}\times2`, '@fracpart(x)×2'],
  [String.raw`\partial_{\mathrm{conv}}f(0)=\{0\}`, '∂f(0)=⦃0⦄'],
  [String.raw`\iota:\partial M\hookrightarrow M`, '@inclusion({iota};∂M;M)'],
]) check(`集合 ${src}`, latexToText(src).replace(/ /g, ''), want)
// 指示関数の畳み込みは、定義の積分と同じ
check('指示関数の畳み込み', latexToText(String.raw`(\mathbf1_{[0,1]}*f)(x)`).replace(/ /g, ''), latexToText(String.raw`\int_{-\infty}^{\infty}\mathbf1_{[0,1]}(\tau)f(x-\tau)d\tau`).replace(/ /g, ''))
check('名前の関数の畳み込み', latexToText(String.raw`(f*g)(x)`).replace(/ /g, ''), '(f⊛g)(x)')

// 太字のベクトルを並べた量化は、名前のまま（最後の 1 つだけを座標の組にしない）。1 つだけなら今までどおり座標の組
for (const bold of ['\\mathbf', '\\vec', '\\boldsymbol'])
  check(`並べた太字の ∀ ${bold}`, latexToText(`\\forall${bold} u,${bold} v\\in\\mathbb R^2\\ ${bold} u\\cdot${bold} v=${bold} v\\cdot${bold} u`).replace(/ /g, ''), '@forall({vec_u}∈[-∞,∞]×[-∞,∞])@forall({vec_v}∈[-∞,∞]×[-∞,∞]){vec_u}*{vec_v}={vec_v}*{vec_u}')
check('1 つだけの太字の ∀', latexToText(String.raw`\forall\mathbf u\in\mathbb R^2\ \left|\mathbf u\right|\ge0`).replace(/ /g, ''), '@forall((x,y)∈[-∞,∞]×[-∞,∞])abs((x,y))>=0')

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('latex.ts: すべて成功')
