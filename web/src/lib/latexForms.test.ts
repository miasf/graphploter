// 微分形式の書き方（文書 39 の WF0〜WF2b・WF4）: LaTeX → 計算エンジンの文。計算は core/tests/differential_forms.rs・metric_forms.rs
import { latexToSetText, latexToText } from './latex.ts'
import { viewDefinitionName } from './views/viewNames.ts'

const R = String.raw
const failures: string[] = []
const plain = (s: string) => s.replace(/\s+/g, '')
const IN = (p: string, s: string, body: string) => `@intset((${p}),(${p})∈${s};{form})(${body})`
const read = (latex: string, f: (s: string) => string) => {
  try {
    return plain(f(latex))
  } catch (e) {
    return `誤り: ${(e as Error).message}`
  }
}

for (const [latex, want] of [
  // 微分の書き方の揺れ
  [R`\mathrm dx\wedge\mathrm{d}y`, 'dx∧dy'],
  [R`d x\wedge d y`, 'dx∧dy'],
  [R`d(x)\wedge d(x^2y)`, 'd(x)∧d(x^(2)y)'],
  [R`dx_1\wedge dx_{12}`, 'dx_1∧dx_12'],
  [R`dq\wedge dp`, 'dq∧dp'],
  // 名前だけの積分
  [R`\oint_CA`, IN('x,y', 'C', 'A')],
  [R`\oint_CA+1`, `${IN('x,y', 'C', 'A')}+1`],
  [R`\oint_{\partial R}A=0`, `${IN('x,y', '∂(R)', 'A')}=0`],
  [R`\oint_{\partial D}A=\iint_DdA`, `${IN('x,y', '∂(D)', 'A')}=@intset((x,y),(x,y)∈D;{d_A})(1)`],
  [R`\oint_CA=\int_Dx\,dx\,dy`, `${IN('x,y', 'C', 'A')}=@intset((x,y),(x,y)∈D;{d_x},{d_y})(x)`],
  [R`\int_C(\omega+2\,df)`, IN('x,y', 'C', '({omega}+2df)')],
  [R`\int_C\left(A-df\right)`, IN('x,y', 'C', '(A-df)')],
  [R`\int_M\alpha\wedge d\beta`, IN('x,y', 'M', '{alpha}∧d{beta}')],
  [R`\int_\gamma F^*\omega`, IN('x,y', '{gamma}', 'F^(∗){omega}')],
  [R`\frac1{2\pi}\oint_C\omega`, `((1)/(2pi))${IN('x,y', 'C', '{omega}')}`],
  [R`I(\omega)=\int_C\omega`, `I({omega})=${IN('x,y', 'C', '{omega}')}`],
  // 区間の直積
  [R`\int_{[0,1]}F^*\omega`, '@intset([0,1];{form})(F^(∗){omega})'],
  [R`\int_{[0,1]\times[0,2]}x\,dx\wedge dy`, '@intset([0,1]×[0,2];{form})(xdx∧dy)'],
  [R`\int_{\left[0,1\right]^4}dx_1\wedge dx_2\wedge dx_3\wedge dx_4`, '@intset([0,1]^(4);{form})(dx_1∧dx_2∧dx_3∧dx_4)'],
  [R`\int_{[0,1]\times[0,2]}\left|dx\wedge dy\right|`, '@intset([0,1]×[0,2];{form})(abs(dx∧dy))'],
  // d の無い積分
  [R`\int x`, '@int({auto})(x)'],
  [R`\int_0^1x`, '@int({auto},0,1)(x)'],
  [R`\int_0^1x+1`, '@int({auto},0,1)(x)+1'],
  [R`\int e^{-x^2}`, '@int({auto})(e^(-x^(2)))'],
  [R`\int_{\mathbb R}x`, '@lebint(ℝ;{dx};{auto})(x)'],
  // 端の無い ∫ f dg（1 次形式 f dg の不定積分）
  [R`\int d(x^2)`, '@int({auto})(d(x^(2)))'],
  [R`\int x\,d(x^2)`, '@int({auto})((x)d(x^(2)))'],
  [R`\int f(x)\,dg(x)`, '@int({auto})((f(x))d(g(x)))'],
  // 主の文字を 3 つ目に書いた終結式
  [R`\operatorname{Res}(x^2-1,x-a,x)`, '@resultant(x^(2)-1;x-a;x)'],
  // 挿入・引き戻し
  [R`\iota_X(dx\wedge dy)=x\,dy-y\,dx`, '{iota}_(X)(dx∧dy)=xdy-ydx'],
  [R`\iota_{X}\left(dx\wedge dy\right)`, '{iota}_(X)(dx∧dy)'],
  [R`\iota_XdA`, '{iota}_(X)dA'],
  [R`\iota_X=2`, '{iota_X}=2'],
  [R`F^{\ast}\left(x\,dy\right)`, 'F^(∗)(xdy)'],
  [R`F^*(x\,dy)`, 'F^(∗)(xdy)'],
  // 点での値
  [R`\omega_{(2,1)}((0,3))`, '{omega}_((2,1))((0,3))'],
  [R`\omega_p(v)`, '{omega}_(p)(v)'],
  [R`(dx\otimes dy)(v,w)`, '(dx⊗dy)(v,w)'],
  [R`\left(F^{\ast}\left(dx\wedge dy\right)\right)_{\left(a,b\right)}\left(\left(h,0\right),\left(0,h\right)\right)`, '(F^(∗)(dx∧dy))_((a,b))((h,0),(0,h))'],
  [R`(dx\wedge dy)_p(v,w)`, '(dx∧dy)_(p)(v,w)'],
  [R`(n)_r`, '@falling(n,r)'],
  [R`dx\begin{pmatrix}5\\-2\end{pmatrix}`, 'dx⟦5;-2⟧'],
  [R`dx^i(e_j)=\delta^i_j`, 'dx^(i)(e_(j))=@cdiff(ij)'],
  [R`dx^1\wedge\cdots\wedge dx^n`, 'dx^(1)∧…∧dx^(n)'],
  // 括弧でくくった式の偏微分
  [R`\frac{\partial(x^2y)}{\partial x}`, '@diff(x)(x^(2)y)'],
  // 挿入の別の書き方・リー微分・交換子（WF4）
  [R`i_X\alpha`, '{i_X}{alpha}'],
  [R`i_X(dx\wedge dy)`, '{i_X}(dx∧dy)'],
  [R`i_{X}\left(dx\wedge dy\right)`, '{i_X}(dx∧dy)'],
  [R`X\lrcorner\alpha`, 'X⌟{alpha}'],
  [R`X\mathbin{\lrcorner}(dx\wedge dy)`, 'X⌟(dx∧dy)'],
  [R`\mathcal L_X\omega=d(\iota_X\omega)+\iota_X(d\omega)`, '{cal_L}_(X){omega}=d({iota}_(X){omega})+{iota}_(X)(d{omega})'],
  [R`\mathcal{L}_{X}Y=[X,Y]`, '{cal_L}_(X)Y=[X,Y]'],
  [R`(\mathcal L_X\omega)_p(v)`, '({cal_L}_(X){omega})_(p)(v)'],
  // 計量・星・♭・♯・余微分
  [R`\alpha\wedge\star\beta=\langle\alpha,\beta\rangle\,\mathrm{vol}_g`, '{alpha}∧⋆{beta}=@dot({alpha},{beta}){vol}_(g)'],
  [R`\star1=\operatorname{vol}`, '⋆1={vol}'],
  [R`\star_g\alpha`, '⋆_(g){alpha}'],
  [R`\alpha\wedge*\beta`, '{alpha}∧*{beta}'],
  [R`X^\flat`, 'X^(♭)'],
  // 計量の名前つき
  [R`X^{\flat_h}`, 'X^(♭_(h))'],
  [R`X^{\flat_{h}}`, 'X^(♭_(h))'],
  [R`\omega^{\sharp_h}`, '{omega}^(♯_(h))'],
  [R`(df)^{\sharp_{\eta}}`, '(df)^(♯_({eta}))'],
  [R`\left\langle\alpha,\beta\right\rangle_h`, '@dot({alpha},{beta})_(h)'],
  [R`\langle dx,dy\rangle_{h}`, '@dot(dx,dy)_(h)'],
  [R`\langle X,Y\rangle_h+1`, '@dot(X,Y)_(h)+1'],
  [R`\lVert\alpha\rVert_h`, '@lpnorm({alpha},h)'],
  [R`\left(df\right)^{\sharp}`, '(df)^(♯)'],
  [R`\operatorname{rot}X=(\star dX^\flat)^\sharp`, '@rotX=(⋆dX^(♭))^(♯)'],
  [R`\nabla\cdot X=\star d\star X^{\flat}`, '@divX=⋆d⋆X^(♭)'],
  [R`\Delta_H\alpha=d\delta\alpha+\delta d\alpha`, '@fdiff(H){alpha}=d{delta}{alpha}+{delta}d{alpha}'],
  [R`\delta(x\,dx)`, 'dirac(xdx)'],
  [R`ds^2=dr^2+r^2d\theta^2`, 'ds^(2)=dr^(2)+r^(2)dtheta^(2)'],
  [R`\int_C\star X^\flat`, IN('x,y', 'C', '⋆X^(♭)')],
  [R`\int_C\star\omega`, IN('x,y', 'C', '⋆{omega}')],
  // 複素の形式（文書 39 の WF6）。z̄ は conj(z)・{bar_z1}、∂̄ は @cl(∂)。計算は core/tests/complex_forms.rs
  [R`dz\wedge d\bar z=-2i\,dx\wedge dy`, 'dz∧dconj(z)=-2idx∧dy'],
  [R`\bar{\partial}f=\frac{\partial f}{\partial\bar{z}}\,d\bar{z}`, '@cl(∂)f=(@diff({bar_z})f)dconj(z)'],
  [R`\overline\partial f=0`, '@cl(∂)f=0'],
  [R`\partial\bar\partial f=-\bar\partial\partial f`, '∂@cl(∂)f=-@cl(∂)∂f'],
  [R`\frac{\partial f}{\partial z}dz`, '@diff(z)fdz'],
  [R`\frac{\partial}{\partial\bar z}(z\bar z)`, '@diff({bar_z})(zconj(z))'],
  [R`\frac{\partial^2f}{\partial z\partial\bar z}`, '(@diff(z)@diff({bar_z})f)'],
  [R`\frac{\partial^2f}{\partial\bar z^2}`, '(@diff({bar_z},2)f)'],
  // 近づき方の条件（core/src/derivatives/along.rs）
  [R`\lim_{h\to0,\,h\in E}\frac{f(h)}{h}`, '@limon(h,0;h∈E)((f(h))/(h))'],
  [R`\lim_{\substack{h\to0\\h\in\mathbb{C}}}\frac{\bar h}{h}`, '@limon(h,0;h∈ℂ)((conj(h))/(h))'],
  [R`\lim_{x\to1,\,x\ne1}x`, '@limon(x,1;x≠1)x'],
  [R`\lim_{\substack{(u,v)\to(1,1)\\u\ne v}}\frac{f(u)-f(v)}{u-v}`, '@mlimon((u,v),(1,1);u≠v)((f(u)-f(v))/(u-v))'],
  [R`\lim_{x\to2,\,x>2}x`, '@lim(x,2,1)x'],
  [R`\frac{\partial f}{\partial\bar z}(1+i)=4`, '@diff({bar_z})f(1+i)=4'],
  [R`\frac{\partial f}{\partial\bar z}\cdot(1+i)`, '(@diff({bar_z})f)*(1+i)'],
  [R`\frac{\partial^2f}{\partial\bar z^2}(2)`, '@diff({bar_z},2)f(2)'],
  [R`\frac{\partial f}{\partial\bar z_1}`, '(@diff({bar_z1})f)'],
  [R`\frac{\partial f}{\partial\overline{z_2}}`, '(@diff({bar_z2})f)'],
  [R`\partial_{\bar z}f`, '@diff({bar_z})f'],
  [R`\partial_xf`, '@diff(x)f'],
  [R`\frac{\partial f}{\partial x}`, '@diff(x)f'],
  [R`\partial D`, '∂D'],
  [R`\oint_{\partial D}\bar z\,dz=\int_Dd\bar z\wedge dz`, '@intset((x,y),(x,y)∈∂(D);{d_z})(conj(z))=@intset((x,y),(x,y)∈D;{form})(dconj(z)∧dz)'],
  [R`\int_D\frac{\bar\partial f\wedge dz}{z-a}`, IN('x,y', 'D', '((1)/(z-a))(@cl(∂)f∧dz)')],
  // 今までの読み
  [R`\mathcal{L}[t]`, '@laplace(t)(t)'],
  [R`\delta_{ij}`, '@cdiff(ij)'],
  [R`a\star b`, 'a⋆b'],
  [R`\mathrm{vol}(V)`, '{vol}(V)'],
  [R`\int_0^1x\,dx+1`, '@int(x,0,1)(x)+1'],
  [R`\int_0^1x+y\,dx`, '@int(x,0,1)(x+y)'],
  [R`\iint_Df\,dA`, '@intset((x,y),(x,y)∈D;{d_A})(f)'],
  [R`\oint_C1\,ds`, '@intset((x,y),(x,y)∈C;{d_s})(1)'],
  [R`\int_{\mathbb R}x\,dx`, '@lebint(ℝ;{dx};x)(x)'],
  [R`\oint_{\left|z\right|=1}\left|dz\right|`, '@intset((z),abs(z)=1;{absd_z})(1)'],
  [R`\frac{\partial(x,y)}{\partial(u,v)}`, '@det(@jacobianof((x,y),u,v))'],
]) {
  for (const f of [latexToText, latexToSetText]) {
    const got = read(latex, f)
    if (got !== want) failures.push(`${latex}\n    結果: ${got}\n    期待: ${want}`)
  }
}
// 隠したまま開いた定義の行の名前（計算の前は、形だけで決める）
for (const [latex, name] of [
  [R`K(P,Q)(x,y)=\frac{\partial Q}{\partial x}-\frac{\partial P}{\partial y}`, 'K'],
  [R`I(\omega)=\int_C\omega`, 'I'],
  [R`\theta=p\,dq`, null],
  [R`A=p\,dq`, 'A'],
  [R`\omega=x_1\,dx_2`, 'omega'],
  [R`d(ax)=a\,dx`, null],
  [R`f(x,y)=0`, null],
  [R`ds^2=dr^2+r^2d\theta^2`, 'ds²'],
  [R`g=dx^2+2dy^2`, 'g'],
  [R`\beta=\star\alpha`, 'beta'],
  [R`V=(df)^\sharp`, 'V'],
  [R`Z=[X,Y]`, 'Z'],
  [R`h=\mathcal L_Xf`, 'h'],
  [R`\star dx=dy`, null],
  [R`\omega=\bar z\,dz`, 'omega'],
  [R`d\bar z=dx-i\,dy`, null],
  [R`\bar\partial f=0`, null],
  // 鎖の行。隠したまま開いたサンプルで、∫_K が「K の範囲を書いてください」になっていた
  [R`K=\gamma_1-2\gamma_2`, 'K'],
  [R`M_1=C_1+C_2`, 'M1'],
  [R`x=u+v`, null],
  [R`C_1+C_2=0`, null],
] as [string, string | null][]) {
  const got = viewDefinitionName(latexToText(latex))
  if (got !== name) failures.push(`${latex} の名前\n    結果: ${got}\n    期待: ${name}`)
}
// ℂ・ℂⁿ の上の積分（文書 39。計算は core/tests/complex_volumes.rs）・円の積の上の周回積分・長さ |dx|
for (const [latex, want] of [
  [R`\int_{\mathbb C}e^{-|z|^2}\,dA`, '@cvol(ℂ;)(e^(-abs(z)^(2)))'],
  [R`\int_{\mathbb C}e^{-|z|^2}\,d^2z`, '@cvol(ℂ;z)(e^(-abs(z)^(2)))'],
  [R`\int_{\mathbb C}e^{-|z|^2}\,dx\,dy`, '@cvol(ℂ;)(e^(-abs(z)^(2)))'],
  [R`\int_{\mathbb C^n}e^{-|z|^2}\,dV`, '@cvol(ℂ^(n);)(e^(-abs(z)^(2)))'],
  [R`\int_{\mathbb C}\int_{\mathbb C}zw\,dA(z)\,dA(w)`, '@cvol(ℂ;w)(@cvol(ℂ;z)(zw))'],
  [R`\int_{|z|<1,|w|<1}zw\,dA(z)dA(w)`, '@cvol(abs(z)<1,abs(w)<1;z,w)(zw)'],
  [R`\int_{\mathbb T^2}\frac{1}{zw}dz\,dw`, '@intset((z),abs(z)=1;{d_z})(@intset((w),abs(w)=1;{d_w})(((1)/(zw))))'],
  [R`\int_0^2|dx|`, '@int(x,0,2)(1)'],
  [R`\int_2^0x|dx|`, '@int(x,0,2)(x)'],
  [R`\oint_{|z|=1}|dz|`, '@intset((z),abs(z)=1;{absd_z})(1)'],
  [R`\int_{|z|<1}dz\wedge d\bar z`, '@cvol(abs(z)<1;z)((1)(-2i))'],
  [R`\int_{|w|\le2}\frac{i}{2}dw\wedge d\overline{w}`, '@cvol(abs(w)<=2;w)((((i)/(2)))(-2i))'],
  // 範囲の文字と違う文字の形式は、今までの読み
  [R`\int_{|z|<1}dw\wedge d\bar w`, '@intset((x,y),abs(z)<1;{form})(dw∧dconj(w))'],
  // 平面の積分は、そのまま
  [R`\int_{\{(x,y)\mid x^2+y^2<1\}}dA`, '@intset((x,y),x^(2)+y^(2)<1;{d_A})(1)'],
]) {
  const got = read(latex, latexToText)
  if (got !== want) failures.push(`${latex}\n    結果: ${got}\n    期待: ${want}`)
}
if (failures.length > 0) throw new Error(`${failures.length} 件失敗\n${failures.join('\n')}`)
console.log('ok latexForms')
