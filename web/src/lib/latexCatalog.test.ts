// 式・概念集の読み取り（文書 21。docs/plan-catalog-reading.md）: LaTeX → 計算エンジンの文。意味は core/tests/catalog_reading.rs。実行: npm test
import { latexToText } from './latex.ts'
import { addButtons, calledAsFunction, latexName, missingParams, nearName } from './params.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const raw = String.raw
const text = (latex: string) => {
  try {
    return latexToText(latex).replace(/\s+/g, '')
  } catch (e) {
    return `誤り: ${e instanceof Error ? e.message : String(e)}`
  }
}
/** a と b が同じ文になる */
const same = (name: string, a: string, b: string) => check(name, text(a), text(b))

// ---- RD1: 表に足した名前（文字で打っても読む長い名前。D4）はそのまま計算エンジンへ ----
check('RD1 sech', text(raw`y=\operatorname{sech}(x)`), 'y=sech(x)')
check('RD1 csch', text(raw`y=\operatorname{csch}(x)`), 'y=csch(x)')
check('RD1 coth（命令）', text(raw`y=\coth x`), 'y=cothx')
check('RD1 coth^{-1} は arcoth', text(raw`y=\coth^{-1}x`), 'y=arcothx')
check('RD1 artanh（#252）', text(raw`z = 2\operatorname{artanh}\left(\sqrt{x^2 + y^2}\right)`), 'z=2artanh(sqrt(x^(2)+y^(2)))')
check('RD1 arsinh', text(raw`\operatorname{arsinh} x`), 'arsinhx')
check('RD1 argsh', text(raw`\operatorname{argsh} x`), 'argshx')
check('RD1 cosec', text(raw`y=\operatorname{cosec} x`), 'y=cosecx')
check('RD1 擬球（#360）', text(raw`\left( \operatorname{sech}(u)\cos(v), \operatorname{sech}(u)\sin(v), u - \tanh(u) \right)`), '(sech(u)cos(v),sech(u)sin(v),u-tanh(u))')

// ---- RD1: \operatorname・\mathrm の中だけの短い別名（D4） ----
same('RD1 Arg（#130）', raw`z = \operatorname{Arg}\left(\frac{(x+iy) - i}{(x+iy) + i}\right)`, raw`z = \arg\left(\frac{(x+iy) - i}{(x+iy) + i}\right)`)
same('RD1 Arg（#120）', raw`z = \operatorname{Re}\left(\sin(x + iy)\right) + \operatorname{Arg}\left(\overline{x + iy} + 1\right)`, raw`z = \operatorname{Re}\left(\sin(x + iy)\right) + \arg\left(\overline{x + iy} + 1\right)`)
check('RD1 Ai（#145）', text(raw`y = \operatorname{Ai}(x)`), 'y=airyAi(x)')
check('RD1 Bi', text(raw`y = \operatorname{Bi}(x)`), 'y=airyBi(x)')
check('RD1 FresnelC・FresnelS（#143）', text(raw`(\operatorname{FresnelC}(t), \operatorname{FresnelS}(t), 0.1 t)`), '(fresnelC(t),fresnelS(t),0.1t)')
check('RD1 sn・cn（#152）', text(raw`z = \operatorname{sn}(x, 0.7) \operatorname{cn}(y, 0.7)`), 'z=jacobiSN(x,0.7)jacobiCN(y,0.7)')
check('RD1 dn', text(raw`y=\operatorname{dn}(x,0.5)`), 'y=jacobiDN(x,0.5)')
same('RD1 sh', raw`\operatorname{sh} x`, raw`\sinh x`)
same('RD1 ch', raw`\operatorname{ch} x`, raw`\cosh x`)
same('RD1 th（\\mathrm）', raw`\mathrm{th}\, x`, raw`\tanh\, x`)
same('RD1 tg（#933）', raw`\tan x = \operatorname{tg} x`, raw`\tan x = \tan x`)
same('RD1 ctg（#933）', raw`\operatorname{ctg} x`, raw`\cot x`)
same('RD1 cotg', raw`\operatorname{cotg} x`, raw`\cot x`)
same('RD1 Arcsin', raw`\operatorname{Arcsin}(x)`, raw`\operatorname{asin}(x)`)
same('RD1 Arccos', raw`\operatorname{Arccos}(x)`, raw`\operatorname{acos}(x)`)
same('RD1 Arctan', raw`\operatorname{Arctan}(x)`, raw`\operatorname{atan}(x)`)
same('RD1 sgn', raw`\operatorname{sgn}(x)`, raw`\operatorname{sign}(x)`)
same('RD1 累乗の付いた sh', raw`\operatorname{sh}^2 x`, raw`\sinh^2 x`)
same('RD1 \\lg（#930）', raw`\log_{10}(x) = \lg(x)`, raw`\log_{10}(x) = \log(x)`)
same('RD1 \\operatorname{lg}', raw`\operatorname{lg} x`, raw`\log x`)
// 文字で打った短い名前は文字の積のまま（D4）
check('RD1 文字の sh は s·h', text(raw`y=sh`), 'y=sh')

// ---- RD1: lb（D5）。括弧・名前の引数は計算エンジンが分ける（集合なら下界、数の式なら log₂）。数だけなら log₂ ----
check('RD1 lb(x)（#930）', text(raw`\log_2(x) = \operatorname{lb}(x)`), '@logbase(2)(x)=@lb(x)')
check('RD1 lb 8', text(raw`\operatorname{lb}8`), '@logbase(2)8')
check('RD1 lb(S) の集合は今まで', text(raw`\operatorname{lb}\left(S\right)`), '@lb(S)')
check('RD1 順序の付いた lb', text(raw`\operatorname{lb}_{\preceq}(S)`), '@lb(S,≼)')
check('RD1 ub は今まで', text(raw`\operatorname{ub}(S)`), '@ub(S)')

// ---- RD1: 知らない \operatorname{名前}（D3）は 1 つの名前 ----
check('RD1 知らない名前', text(raw`y=\operatorname{area}(x)`), 'y={area}(x)')
check('RD1 自分の関数の定義', text(raw`\operatorname{area}(r)=\pi r^2`), '{area}(r)=pir^(2)')
check('RD1 大文字の知らない名前', text(raw`\operatorname{Sin}(x)`), '{Sin}(x)')
// 今ある名前は今まで（関数の表・@ の演算・1 文字）
check('RD1 今の名前 rank', text(raw`\operatorname{rank}(A)`), '@rank(A)')
check('RD1 今の名前 iterate', text(raw`\operatorname{iterate}`), '@iterate')
check('RD1 今の名前 d', text(raw`\operatorname{d}`), 'd')
check('RD1 今の名前 besselJ', text(raw`\operatorname{besselJ}(0,x)`), 'besselJ(0,x)')
check('RD1 今の名前 Li', text(raw`\operatorname{Li}(2,x)`), 'Li(2,x)')
check('RD1 \\mathrm の知らない名前は今まで（rad は RD5 で角の単位 1）', text(raw`\mathrm{deg}`), 'deg')

// ---- RD1: 知らない名前の追加のボタン・近い名前（params.ts） ----
check('RD1 定義を追加のボタン', addButtons(missingParams("変数 'area' はここでは使えません"), raw`y=\operatorname{area}\left(x\right)`), [{ label: 'area(x) の定義を追加', names: ['area'] }])
check('RD1 足す行の名前', latexName('area'), raw`\operatorname{area}`)
check('RD1 足した行は {area}(x)=x', text(`${latexName('area')}\\left(x\\right)=x`), '{area}(x)=x')
check('RD1 \\cdot の後の呼び出し', calledAsFunction(raw`y=2\cdot\operatorname{area}(x)`, 'area'), true)
check('RD1 呼び出しでない', calledAsFunction(raw`y=2\operatorname{area}`, 'area'), false)
check('RD1 今の 1 文字の名前', latexName('a1'), 'a_{1}')
check('RD1 近い名前（大文字小文字）', nearName("変数 'Sin' はここでは使えません"), 'sin')
check('RD1 近い名前（1 文字違い）', nearName("変数 'besselj' はここでは使えません"), 'besselJ')
check('RD1 近い名前（1 文字足りない）', nearName("変数 'erfx' はここでは使えません"), 'erf')
check('RD1 近い名前が無い', nearName("変数 'area' はここでは使えません"), null)
check('RD1 2 文字は大文字小文字だけ', nearName("変数 'SE' はここでは使えません"), null)
check('RD1 1 文字の名前には出さない', nearName("変数 'a' はここでは使えません"), null)

// ---- RD8: 主張の行（≈ は計算エンジンの主張の行が許す差で比べる。D9） ----
check('\\approx', text(raw`\pi\approx3.14`), 'pi≈3.14')
check('≈ の鎖', text(raw`\sqrt{2}\approx1.414\approx1.41`), 'sqrt(2)≈1.414≈1.41')
check('≈ とカンマ', text(raw`e\approx2.718,\quad\pi\approx3.14`), 'e≈2.718,pi≈3.14')
// 898: 極限の主張は = のまま（±∞ も）
check('極限の主張', text(raw`\lim_{x\to+0}x\ln x=0,\quad\lim_{x\to-0}\frac{1}{x}=-\infty`), '@lim(x,0,1)xlnx=0,@lim(x,0,-1)((1)/(x))=-∞')
// 923: ÷ は計算エンジンの /
check('割り算の書き方の並び', text(raw`\frac{a}{b}=a/b=a\div b=ab^{-1}`), '((a)/(b))=a/b=a/b=ab^(-1)')
// ≠ の主張
check('\\ne', text(raw`1\ne2`), '1≠2')

// ---- RD2: 添字の付いた特殊関数（D1）・1 文字の名前（D2）。T_7(x) などは文のまま計算エンジンが読み分ける（定義が勝つ。2.2） ----
check('RD2 T_7(x)（#149）', text(raw`y = T_7(x)`), 'y=T_7(x)')
check('RD2 J_\\nu(x)', text(raw`y = J_\nu(x)`), 'y=J_(nu)(x)')
check('RD2 Y_3^2（#146）', text(raw`r = \left| Y_3^2(\phi, \theta) \right|`), 'r=abs(Y_3^(2)(phi,theta))')
check('RD2 C_n^r', text(raw`C_n^r`), 'C_(n)^(r)')
check('RD2 {}_2F_1（#151）', text(raw`y = {}_2F_1\left(\frac{1}{2}, \frac{1}{2}; 1; x\right)`), 'y=hyp2F1(((1)/(2)),((1)/(2)),1,x)')
check('RD2 {}_1F_1', text(raw`{}_1F_1(a; b; x)`), 'hyp1F1(a,b,x)')
check('RD2 {}_0F_1', text(raw`{}_0F_1(; b; x)`), 'hyp0F1(b,x)')
check('RD2 {}_3F_2 は表に無い', text(raw`{}_3F_2(a,b,c;d,e;x)`).startsWith('誤り'), true)
check('RD2 {}_2F_1 の引数の数', text(raw`{}_2F_1(a; b; x)`).startsWith('誤り'), true)
check('RD2 Li_2（#153）', text(raw`z = \operatorname{Im}\left(\operatorname{Li}_2(x + iy)\right)`), 'z=Im(polylog(2,x+iy))')
check('RD2 \\mathrm{Li}_{s}', text(raw`\mathrm{Li}_{s}\left(x\right)`), 'polylog(s,x)')
check('RD2 W(x)（#150）', text(raw`z = \operatorname{Re}\left(W(x + iy)\right)`), 'z=Re(W(x+iy))')
check('RD2 η(x)（#258）', text(raw`z = |\eta(x + iy)|`), 'z=abs({eta}(x+iy))')
// Γ: 括弧・累乗・' が続けばガンマ関数、続かなければ変数 Γ（#190）
check('RD2 Γ(x)', text(raw`y=\Gamma(x)`), 'y=gamma(x)')
check('RD2 Γ\\left(', text(raw`\Gamma\left(\frac{\nu}{2}\right)`), 'gamma(((nu)/(2)))')
check('RD2 Γ^2(x)', text(raw`\Gamma^2(x)`), 'gamma^(2)(x)')
check("RD2 Γ'(x)（#160）", text(raw`y = \frac{\Gamma'(x)}{\Gamma(x)}`), "y=((gamma'(x))/(gamma(x)))")
check('RD2 単独の Γ（#190）', text(raw`\frac{\Gamma}{2\pi}\ln r = C`), '(({Gamma})/(2pi))lnr=C')
check('RD2 Γ = 1 のスライダーの行', text(`${latexName('Gamma')}=1`), '{Gamma}=1')

// ---- RD3: 添字・飾りの付いた名前と \bm（文書 21 の RD3） ----
// \bm は \boldsymbol と同じ（ベクトルの名前。#189・#280）
same('RD3 \\bm{F} は \\boldsymbol{F}', raw`\bm{F}(x, y, z) = (-y, x, 0.2 z)`, raw`\boldsymbol{F}(x, y, z) = (-y, x, 0.2 z)`)
check('RD3 \\bm{F}（#189）', text(raw`\bm{F}(x, y, z) = (-y, x, 0.2 z)`), '{vec_F}(x,y,z)=(-y,x,0.2z)')
check('RD3 \\bm x（括弧なし）', text(raw`\bm x`), '{vec_x}')
check('RD3 \\bm{x}^*（#472）', text(raw`\bm{x}^* = (A^\top A)^{-1} A^\top \bm{b}`), '{vec_x}^(∗)=(A^(T)A)^(-1)A^(T){vec_b}')
// \bm{x} \in \mathbb{R}^3 は座標の組、\bm{0} は 0 の組、\|\bm{x}\| はそのノルム（#69）
check('RD3 閉球（#69）', text(raw`\overline{B}_2(\bm{0}) = \left\{ \bm{x} \in \mathbb{R}^3 \;\middle|\; \|\bm{x}\| \le 2 \right\}`), '{bar_B2}=⦃(x,y,z)∣((x,y,z)∈[-∞,∞]×[-∞,∞]×[-∞,∞])∧(@norm((x,y,z))<=2)⦄')
check('RD3 \\mathbb{R}^2 の座標の組', text(raw`\{ \bm{x} \in \mathbb{R}^2 \mid \|\bm{x}\| \le 2 \}`), '⦃(x,y)∣((x,y)∈[-∞,∞]×[-∞,∞])∧(@norm((x,y))<=2)⦄')
check('RD3 \\mathbf{x} \\in \\mathbb R^{3}', text(raw`\{\mathbf{x} \in \mathbb R^{3} \mid \|\mathbf{x}-\mathbf{0}\| < 1\}`), '⦃(x,y,z)∣((x,y,z)∈[-∞,∞]×[-∞,∞]×[-∞,∞])∧(@norm((x,y,z)-(0,0,0))<1)⦄')
check('RD3 \\in \\mathbb{R}^n が無ければベクトルの名前', text(raw`\|\bm{x}\| = 1`), '@norm({vec_x})=1')
// ギリシャ文字 + 数字は {omega}_0（計算エンジンの字句が名前 omega0 にする。#474）。\zeta は括弧が続かなければ変数
check('RD3 \\omega_0（#474）', text(raw`y'' + 2\zeta \omega_0 y' + \omega_0^2 y = 0`), "y''+2{zeta}{omega}_0y'+{omega}_0^(2)y=0")
check('RD3 \\zeta(s) は関数のまま', text(raw`\zeta(s)`), 'zeta(s)')
check('RD3 \\zeta^2(s) も', text(raw`\zeta^2(s)`), 'zeta^(2)(s)')
check('RD3 \\zeta_1', text(raw`\zeta_1`), '{zeta}_1')
check('RD3 \\theta_0（座標の名前の文字）', text(raw`\theta_0 = 1`), '{theta}_0=1')
check('RD3 \\varphi_1(x)（#909）', text(raw`\int_{a}^{b} dx \int_{\varphi_1(x)}^{\varphi_2(x)} f(x, y)\,dy`), '@int(x,a,b)(@int(y,{phi}_1(x),{phi}_2(x))(f(x,y)))')
check('RD3 \\psi_{12}', text(raw`\psi_{12}`), '{psi}_12')
// 名前 + 大文字・ギリシャ文字の添字は 1 つの名前
check('RD3 k_B', text(raw`k_B T`), '{k_B}T')
check('RD3 \\omega_\\varepsilon', text(raw`\omega_{\varepsilon}`), '{omega_varepsilon}')
check('RD3 \\delta_\\varepsilon(x)（#401）', text(raw`\delta_\varepsilon(x) = \frac{1}{\varepsilon\sqrt{\pi}}e^{-(x/\varepsilon)^2}`), '{delta_varepsilon}(x)=((1)/({varepsilon}sqrt(pi)))e^(-(x/{varepsilon})^(2))')
check('RD3 \\delta_1', text(raw`\delta_1`), '{delta}_1')
// 今までどおり: 差分 \delta_x・数列の項 a_n・特殊関数 J_\nu(x)・ベクトルの成分 \vec{v}_2・共役と閉包
check('RD3 差分 \\delta_x のまま', text(raw`\delta_x(x^2)`), '@cdiff(x)(x^(2))')
check('RD3 差分 \\delta_{x,h} のまま', text(raw`\delta_{x,h}(x^2)`), '@cdiff(x,h)(x^(2))')
check('RD3 数列の項 a_n のまま', text(raw`a_{n+1}=a_n/2`), 'a_(n+1)=a_(n)/2')
check('RD3 J_\\nu(x) のまま', text(raw`J_\nu(x)`), 'J_(nu)(x)')
check('RD3 \\vec{v}_2 のまま', text(raw`\vec{v}_{2}`), '{vec_v}_2')
check('RD3 \\alpha_{n} のまま', text(raw`\alpha_{n}`), '{alpha}_(n)')
check('RD3 \\overline{A} のまま', text(raw`\overline{A}`), 'conj(A)')
// 飾りの付いた名前と、定義の左辺の名前でない引数（中心・半径）は読み飛ばす
check('RD3 \\overline{B}_\\infty', text(raw`\overline{B}_\infty(\bm{0}, 1)`), '{bar_B_infty}(0,1)')
check('RD3 \\bar{B}_r', text(raw`\bar{B}_r`), '{bar_B_r}')
check('RD3 指示関数（#308）', text(raw`\mathbf{1}_{[a, b]}(x) = \begin{cases} 1 & (a \le x \le b) \\ 0 & (\text{otherwise}) \end{cases}`), '{one_ab}(x)=@cases(1,(a<=x<=b);0)')
check('RD3 \\bm{1}_A(x)', text(raw`\bm{1}_A(x)`), '{one_A}(x)')
check('RD3 関数の定義の引数は残す', text(raw`\varphi_1(x)=x^2`), '{phi}_1(x)=x^(2)')
check('RD3 (otherwise) の括弧', text(raw`\begin{cases} x & (x>0) \\ 0 & (\text{otherwise}) \end{cases}`), '@cases(x,(x>0);0)')
// 名前の LaTeX（スライダーの行・定義を追加の行）は、読むと同じ名前に戻る
check('RD3 omega0 の LaTeX', latexName('omega0'), '\\omega_{0}')
check('RD3 phi1 の LaTeX', latexName('phi1'), '\\phi_{1}')
check('RD3 k_B の LaTeX', latexName('k_B'), 'k_{B}')
check('RD3 delta_varepsilon の LaTeX', latexName('delta_varepsilon'), '\\delta_{\\varepsilon}')
check('RD3 bar_B2 の LaTeX', latexName('bar_B2'), '\\overline{B}_{2}')
check('RD3 zeta の LaTeX', latexName('zeta'), '\\zeta')
check('RD3 t1 は今のまま', latexName('t1'), 't_{1}')
check('RD3 名前の LaTeX を読み直す', ['omega0', 'phi1', 'k_B', 'delta_varepsilon', 'bar_B2', 'bar_B_infty', 'one_A', 'zeta'].map((n) => text(`${latexName(n)}=1`)), ['{omega}_0=1', '{phi}_1=1', '{k_B}=1', '{delta_varepsilon}=1', '{bar_B2}=1', '{bar_B_infty}=1', '{one_A}=1', '{zeta}=1'])
// 足すボタン: 添字の付いた名前はスライダーにでき、括弧が続けば定義（\varphi_1(x) と書いても \phi_{1} の名前）
check('RD3 スライダーにできる名前', missingParams("変数 'omega0' はここでは使えません", () => ['omega0', 'zeta', 'k_B', 'one_ab']), ['omega0', 'zeta', 'k_B'])
check('RD3 \\varphi_1(x) は呼び出し', calledAsFunction(raw`\int_{\varphi_1(x)}^{1}f\,dy`, 'phi1'), true)
check('RD3 \\delta_\\varepsilon(x) は呼び出し', calledAsFunction(raw`\delta_\varepsilon(x)`, 'delta_varepsilon'), true)
check('RD3 \\omega_0 y は呼び出しでない', calledAsFunction(raw`\omega_0 y`, 'omega0'), false)
check('RD3 ボタンの文', addButtons(['omega0', 'phi1'], raw`\omega_0\varphi_1(x)`).map((b) => b.label), ['ω₀ のスライダーを追加', 'φ₁(x) の定義を追加'])

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('latexCatalog.test.ts: すべて成功')
