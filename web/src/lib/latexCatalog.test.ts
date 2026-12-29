// 式・概念集の読み取り（文書 21。docs/plan-catalog-reading.md）: LaTeX → 計算エンジンの文。意味は core/tests/catalog_reading.rs。実行: npm test
import { isBooleanNotation, latexToText, looksLikeLogic } from './latex.ts'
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

// ---- 添字の付いた経路の名前（複素積分） ----
check('経路 C_R: |z| = R', text(raw`C_R:|z|=R`), '{C_R}=⦃(x,y,z)∣abs(z)=R⦄')
check('経路 γ_1: |z| = 1', text(raw`\gamma_1:|z|=1`), '{gamma}_1=⦃(x,y,z)∣abs(z)=1⦄')
check('経路の宣言 γ_1: [0,1] → ℂ', text(raw`\gamma_1\colon[0,1]\to\mathbb C,\ \gamma_{1}(t)=(1+i)t`), '{gamma}_1(t)=@cases((1+i)t,0<=t<=1)')
check('経路の宣言の名前が違えば、経路の宣言でない', /@cases/.test((() => { try { return text(raw`\gamma_1\colon[0,1]\to\mathbb C,\ \gamma_2(t)=(1+i)t`) } catch { return '' } })()), false)
check('経路 C_ε の積分', text(raw`\oint_{C_\varepsilon}\frac{dz}{z}`), '@intset({C_varepsilon};{d_z})(((1)/(z)))')

// ---- RD1: \operatorname・\mathrm の中だけの短い別名（D4） ----
// 大文字の主値は、名前 {Arg}・{Log} のまま。利用者が決めていなければ、計算エンジンが arg・主値の対数に読む（core/src/textbook/principal.rs）
check('RD1 Arg（#130）', text(raw`z = \operatorname{Arg}\left(\frac{(x+iy) - i}{(x+iy) + i}\right)`), 'z={Arg}((((x+iy)-i)/((x+iy)+i)))')
check('RD1 Arg（#120）', text(raw`z = \operatorname{Re}\left(\sin(x + iy)\right) + \operatorname{Arg}\left(\overline{x + iy} + 1\right)`), 'z=Re(sin(x+iy))+{Arg}(conj(x+iy)+1)')
check('Log（主値）', text(raw`\operatorname{Log}(z^2)=2\operatorname{Log}z`), '{Log}(z^(2))=2{Log}z')
same('Log の立体の字', raw`\mathrm{Log}(-1)`, raw`\operatorname{Log}(-1)`)
check('半径 R の円 Re^{it} は、実部 Re でなく R と e', text(raw`\Gamma_R(t)=Re^{it}`), '{Gamma_R}(t)=Re^(it)')
check('半径 R の円: 計算エンジンの字句が R と e に分かれる', /R e\s*\^/.test(latexToText(raw`z=Re^{i\theta}`)), true)
check('\\operatorname{Re} の累乗は実部', /Re\s*\^/.test(latexToText(raw`\operatorname{Re}^2 z`)), true)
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

// ---- RD6: 漸化式と常微分方程式の形（計算エンジンが = 0 の形・同じ行の初項・最高階で解いていない形を読む。文は今のまま） ----
check('RD6 = 0 の漸化式', text(raw`a_{n+2} - 5 a_{n+1} + 6 a_n = 0`), 'a_(n+2)-5a_(n+1)+6a_(n)=0')
check('RD6 同じ行の初項', text(raw`z_{n+1} = z_n^2 + (x + iy), \quad z_0 = 0`), 'z_(n+1)=z_(n)^(2)+(x+iy),z_0=0')
check('RD6 同じ行の座標の初項', text(raw`z_{n+1} = z_n^2 + (-0.7 + 0.27015i), \quad z_0 = x + iy`), 'z_(n+1)=z_(n)^(2)+(-0.7+0.27015i),z_0=x+iy')
check('RD6 \\ddot と \\dot', text(raw`\ddot{x} - \mu(1 - x^2)\dot{x} + x = 0`), "x''-mu(1-x^(2))x'+x=0")
check('RD6 右辺に t', text(raw`\ddot{x} + \delta\dot{x} - x + x^3 = \gamma \cos(\omega t)`), "x''+{delta}x'-x+x^(3)={gamma}cos({omega}t)")

// ---- RD7: 極限・評価・定義の記法 ----
// ↘・↗ は ↓・↑ と同じ（#901）
same('RD7 ↘ と → +0', raw`\lim_{x\searrow0}\frac{\sin x}{x}`, raw`\lim_{x\to+0}\frac{\sin x}{x}`)
same('RD7 ↘ と ↓', raw`\lim_{x\searrow0}\frac{\sin x}{x}`, raw`\lim_{x\downarrow0}\frac{\sin x}{x}`)
same('RD7 ↗ と ↑', raw`\lim_{x\nearrow0}e^{1/x}`, raw`\lim_{x\uparrow0}e^{1/x}`)
check('RD7 ↗ は左から', text(raw`\lim_{x\nearrow1}\frac{1}{1-x}`), '@lim(x,1,-1)((1)/(1-x))')
check('RD7 ↘ の文字', text('\\lim_{x↘0}x'), '@lim(x,0,1)x')
check('RD7 ↘ の主張（#901）', text(raw`\lim_{x \searrow 0} \frac{\sin x}{x} = 1, \quad \lim_{x \nearrow 0} e^{1/x} = 0`), '@lim(x,0,1)((sinx)/(x))=1,@lim(x,0,-1)e^(1/x)=0')
// 矢印を略した \lim_n は n → ∞（#905）
same('RD7 \\lim_n', raw`\lim_n a_n`, raw`\lim_{n\to\infty} a_n`)
same('RD7 \\lim_{n}', raw`\lim_{n}\frac{1}{n}`, raw`\lim_{n\to\infty}\frac{1}{n}`)
check('RD7 \\lim_{n} の文', text(raw`\lim_{n}\frac{1}{n}`), '@lim(n,∞)((1)/(n))')
check('RD7 \\lim_{2n} は今どおり誤り', text(raw`\lim_{2n}\frac1n`).startsWith('誤り'), true)
check('RD7 \\lim だけは今どおり誤り', text(raw`\lim\frac1n`).startsWith('誤り'), true)
// 片側の値 f(a+0)（#904）
check('RD7 f(a+0)', text(raw`f(a+0)`), '(@lim(t,a,1)f(t))')
check('RD7 f(a-0)', text(raw`f(a-0)`), '(@lim(t,a,-1)f(t))')
same('RD7 f(a+) と f(a+0)', raw`f(a+)`, raw`f(a+0)`)
same('RD7 f(a-) と f(a-0)', raw`f(a-)`, raw`f(a-0)`)
same('RD7 f(a^+) と f(a+0)', raw`f(a^+)`, raw`f(a+0)`)
same('RD7 f(a^{-}) と f(a-0)', raw`f(a^{-})`, raw`f(a-0)`)
same('RD7 f\\left(a+0\\right)', raw`f\left(a+0\right)`, raw`f(a+0)`)
check('RD7 f(+0)', text(raw`f(+0)`), '(@lim(t,0,1)f(t))')
// 束縛の変数は、中身と名前に無い文字（t を使っていれば s）
check('RD7 g(t+0)', text(raw`g(t+0)`), '(@lim(s,t,1)g(s))')
check('RD7 片側の値の和（#904）', text(raw`f(a+0) - f(a-0)`), '(@lim(t,a,1)f(t))-(@lim(t,a,-1)f(t))')
// 片側の値にしないもの: ふつうの引数・2 つの引数・添字の後
check('RD7 f(a+1) は今どおり', text(raw`f(a+1)`), 'f(a+1)')
check('RD7 f(x) は今どおり', text(raw`f(x)`), 'f(x)')
check('RD7 f(a+0,b) は今どおり', text(raw`f(a+0,b)`), 'f(a+0,b)')
check('RD7 e^{x}(1+0) は今どおり', text(raw`e(1+0)`), 'e(1+0)')
check('RD7 2(a+0) は今どおり', text(raw`2(a+0)`), '2(a+0)')
// 縦棒の評価 \left.F\right|_a^b は [F]_a^b と同じ（#918）
same('RD7 縦棒の評価', raw`\left.x^2\right|_0^1`, raw`\Bigl[x^2\Bigr]_0^1`)
same('RD7 縦棒の評価（\\vert）', raw`\left.F(x)\right\vert_a^b`, raw`\Bigl[F(x)\Bigr]_a^b`)
same('RD7 縦棒の評価（x=a）', raw`\left.x^2\right|_{x=0}^{x=1}`, raw`\left[x^2\right]_{x=0}^{x=1}`)
same('RD7 縦棒の評価（上が先）', raw`\left.x^2\right|^1_0`, raw`\Bigl[x^2\Bigr]_0^1`)
check('RD7 縦棒の評価の文', text(raw`\left.x^2\right|_0^1`), '@evaldiff(x^(2),0,1)')
check('RD7 #918', text(raw`\Bigl[ F(x) \Bigr]_{a}^{b} = \left. F(x) \right|_{a}^{b} = \left[ F(x) \right]_{x=a}^{x=b}`), '@evaldiff(F(x),a,b)=@evaldiff(F(x),a,b)=@evaldiff(F(x),a,b,x)')
// 点での値は今どおり（下だけ）
check('RD7 点での値は今どおり', text(raw`\left.f\right|_{x=1,y=2}`), '@at(f,x,1,y,2)')
// 下だけの角括弧 [F]_{x=a} は点での値（#920）
same('RD7 角括弧の点での値', raw`\left[\frac{dy}{dx}\right]_{x=a}`, raw`\left.\frac{dy}{dx}\right|_{x=a}`)
same('RD7 角括弧の点での値（大きさなし）', raw`[x^2]_{x=3}`, raw`\left.x^2\right|_{x=3}`)
check('RD7 角括弧の下だけ（= 無し）は今どおり誤り', text(raw`[x^2]_{3}`).startsWith('誤り'), true)
check('RD7 評価の角括弧は今どおり', text(raw`[x^2]_0^1`), '@evaldiff(x^(2),0,1)')
check('RD7 同値類は今どおり', text(raw`[a]_{\sim}`), '@class(a,∼)')
// 重積分の d(x,y)・d\mu は dx\,dy・dA（#915）
same('RD7 d(x,y)', raw`\iint_{[0,1]\times[0,1]} xy\,d(x,y)`, raw`\iint_{[0,1]\times[0,1]} xy\,dx\,dy`)
same('RD7 d(x,y,z)', raw`\iiint_{[0,1]\times[0,1]\times[0,1]} xyz\,d(x,y,z)`, raw`\iiint_{[0,1]\times[0,1]\times[0,1]} xyz\,dx\,dy\,dz`)
same('RD7 \\mathrm{d}(x,y)', raw`\iint_{D} f(x,y)\,\mathrm{d}(x,y)`, raw`\iint_{D} f(x,y)\,\mathrm{d}x\,\mathrm{d}y`)
// 印 {by_mu} は、測度 μ を決めた行がある図だけで効く（ほかでは計算エンジンが読み飛ばす。文書 28 の RL0）
check('RD7 dμ', text(raw`\int_{D} f\,d\mu`), text(raw`\int_{D} f\,dA`).replace('{d_A}', '{d_A},{by_mu}'))
check('RD7 #915', text(raw`\iint_{D} f(x,y)\,dx\,dy = \iint_{D} f(x,y)\,d(x,y) = \iint_{D} f\,dA = \int_{D} f\,d\mu`),
  '@intset((x,y),(x,y)∈D;{d_x},{d_y})(f(x,y))=@intset((x,y),(x,y)∈D;{d_x},{d_y})(f(x,y))=@intset((x,y),(x,y)∈D;{d_A},{by_mu})(f)=@intset((x,y),(x,y)∈D;{d_A},{by_mu})(f)')
// 積分の外・分母の d(…)・d\mu は今どおり
check('RD7 積分の無い d(x,y)', text(raw`d(x,y)`), 'd(x,y)')
// 分母の dμ は、積分の終わりの印と取り違えない（測度の密度 @rnd。測度でなければ計算エンジンが微分に戻す。文書 41 の CG1）
check('RD7 分母の dμ', text(raw`\int_{A}\frac{d\nu}{d\mu}\,d\mu`).includes('@rnd(nu,mu)'), true)
// 定義の記号は =、≒ は ≈（#935）
same('RD7 \\coloneqq', raw`f(x)\coloneqq x^2`, raw`f(x)=x^2`)
same('RD7 :=', raw`f(x):=x^2`, raw`f(x)=x^2`)
same('RD7 \\triangleq', raw`f(x)\triangleq x^2`, raw`f(x)=x^2`)
same('RD7 \\stackrel{\\mathrm{def}}{=}', raw`f(x)\stackrel{\mathrm{def}}{=}x^2`, raw`f(x)=x^2`)
same('RD7 \\overset{def}{=}', raw`f(x)\overset{def}{=}x^2`, raw`f(x)=x^2`)
check('RD7 ほかの \\stackrel は今どおり誤り', text(raw`a\stackrel{?}{=}b`).startsWith('誤り'), true)
same('RD7 \\fallingdotseq', raw`\pi\fallingdotseq3.14`, raw`\pi\approx3.14`)
check('RD7 \\leqq・\\geqq', text(raw`x\leqq1, y\geqq0`), 'x<=1,y>=0')
check('RD7 #935', text(raw`x \leqq 1 \iff x \le 1, \quad \pi \fallingdotseq 3.14 \approx 3.14159, \quad f(x) \coloneqq x^2 \triangleq x^2`), 'x<=1⇔x<=1,pi≈3.14≈3.14159,f(x)=x^(2)=x^(2)')
// 絶対値は今どおり
check('RD7 絶対値は今どおり', text(raw`\left|x\right|+|y|`), 'abs(x)+abs(y)')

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
check('ベクトルの宣言だけの行は、名前のまま', text(raw`\vec{u}, \vec{v} \in \mathbb{R}^2`), '{vec_u},{vec_v}∈[-∞,∞]×[-∞,∞]')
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
// 引数のある指示関数は値（文書 23 の ST1。latex.test.ts）。引数の無い \bm{1}_A は今のまま名前
check('RD3 \\bm{1}_A(x)（ST1 で値）', text(raw`\bm{1}_A(x)`), '@indicator(@cases(1,x∈A;0))')
check('RD3 \\bm{1}_A', text(raw`\bm{1}_A`), '{one_A}')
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

// ---- RD4: 偏微分の添字・D_k f・下降階乗 (n)_r・未定義の f' の案内（文書 21 の RD4） ----
// 偏微分の添字 f_x・f_{yx} は文のまま（計算エンジンが、添字が座標の名前だけのとき偏微分と読む）
check('RD4 f_x', text(raw`z=f_x`), 'z=f_(x)')
check('RD4 f_{yx}', text(raw`z=f_{yx}`), 'z=f_(yx)')
// D_k f は k 番目の引数の偏微分。引数を書けば、その点での値（方向微分 D_u f と同じ形）
check('RD4 D_1 f', text(raw`z=D_1 f`), 'z=@pdiff(1)f')
check('RD4 D_{2} f(x,y)', text(raw`z=D_{2} f(x,y)`), 'z=@at(@pdiff(2)f,x,x,y,y)')
check('RD4 D_1 f(1,2)', text(raw`D_1 f(1,2)`), '@at(@pdiff(1)f,x,1,y,2)')
check('RD4 #922', text(raw`\frac{\partial f}{\partial x} = \partial_x f = f_x = D_1 f, \quad \frac{\partial^2 f}{\partial x \partial y} = f_{yx} = \partial_x \partial_y f`), '@diff(x)f=@diff(x)f=f_(x)=@pdiff(1)f,@diff(x)@diff(y)f=f_(yx)=@diff(x)@diff(y)f')
// D_k にしないもの: 数列の項 D_n・4 以上・名前が続かない・e・i・d・前に文字
check('RD4 D_n f のまま', text(raw`D_n f`), 'D_(n)f')
check('RD4 D_4 f のまま', text(raw`D_4 f`), 'D_4f')
check('RD4 D_1=2 のまま', text(raw`D_1=2`), 'D_1=2')
check('RD4 D_1 e のまま', text(raw`D_1 e`), 'D_1e')
check('RD4 AD_1 x のまま', text(raw`AD_1 x`), 'AD_1x')
// 下降階乗 (n)_r（D15）
check('RD4 (n)_r', text(raw`(n)_r`), '@falling(n,r)')
check('RD4 \\left(x\\right)_{3}', text(raw`y=\left(x\right)_{3}`), 'y=@falling(x,3)')
check('RD4 (x+1)_{n+1}', text(raw`(x+1)_{n+1}`), '@falling(x+1,n+1)')
check('RD4 #934', text(raw`{}_n\mathrm{P}_r = A_n^r = (n)_r`), 'nPr(n,r)=A_(n)^(r)=@falling(n,r)')
// q-ポッホハマー (a;q)_n は今のまま
check('RD4 (a;q)_n のまま', text(raw`(a;q)_n`), '@qpoch(a,q,n)')
// 下降階乗にしないもの（今の誤りのまま）: 正の部分 (x)_+・数列の (a_n)_{n=1}・組 (a,b)_n・上付きもある
const kept = (latex: string) => text(latex).startsWith('誤り') || !text(latex).includes('@falling')
check('RD4 (x)_+ のまま', kept(raw`(x)_+`), true)
check('RD4 (a_n)_{n=1} のまま', kept(raw`(a_n)_{n=1}^{\infty}`), true)
check('RD4 (a,b)_n のまま', kept(raw`(a,b)_n`), true)
check('RD4 (n)_r^2 のまま', kept(raw`(n)_r^2`), true)
check('RD4 (q)_\\infty のまま', kept(raw`(q)_\infty`), true)
// 未定義の f の f'(x)・f^{(3)}(x) は「f(x) の定義を追加」（#954・#927）
check('RD4 f\'(x) は呼び出し', calledAsFunction(raw`f'(x)+f''(x)+f^{(3)}(x)`, 'f'), true)
check('RD4 f^{\\prime}(x) は呼び出し', calledAsFunction(raw`f^{\prime}\left(x\right)`, 'f'), true)
check('RD4 f^{(2)}(x) は呼び出し', calledAsFunction(raw`f^{(2)}(x)`, 'f'), true)
check('RD4 f\' だけは呼び出しでない', calledAsFunction(raw`f'+1`, 'f'), false)
check('RD4 f^{2} x は呼び出しでない', calledAsFunction(raw`f^{2}x`, 'f'), false)
check('RD4 ボタンの文', addButtons(['f'], raw`f'(x)+f''(x)`).map((b) => b.label), ['f(x) の定義を追加'])

// ---- RD11: 先置きの積分（D10）・ラプラス変換の (s)・newton(式, z)・∇× の行（文書 21 の RD11。意味は catalog_reading.rs の rd11_*） ----
// 先に dφ を書いた積分の中身は右の全部（行の終わり・関係の記号・カンマ・括弧の外の + − まで。#914）
check('RD11 先置きの積分 3 重（#914 の左辺）', text(raw`\int_0^{2\pi}d\phi\int_0^\pi\sin\theta\,d\theta\int_0^R r^2\phi\,dr`), '@int(phi,0,2pi)(@int(theta,0,pi)(sintheta)@int(r,0,R)(r^(2)phi))')
check('RD11 #914 の行', text(raw`\int_{0}^{2\pi} d\phi \int_{0}^{\pi} \sin\theta\,d\theta \int_{0}^{R} r^2 f\,dr = \int_{0}^{2\pi} \int_{0}^{\pi} \int_{0}^{R} f\,r^2\sin\theta\,dr\,d\theta\,d\phi`), '@int(phi,0,2pi)(@int(theta,0,pi)(sintheta)@int(r,0,R)(r^(2)f))=@int(phi,0,2pi)(@int(theta,0,pi)(@int(r,0,R)(fr^(2)sintheta)))')
same('RD11 先置きの積分は後ろに d を並べた形と同じ', raw`\int_0^{2\pi}d\phi\int_0^\pi\sin\theta\,d\theta\int_0^R r^2\phi\,dr`, raw`\int_0^{2\pi}\int_0^\pi\sin\theta\,d\theta\int_0^R r^2\phi\,dr\,d\phi`)
check('RD11 右の積分の後ろの式も中身', text(raw`\int_0^1 dx\int_0^1 y\,dy\; x^2`), '@int(x,0,1)(@int(y,0,1)(y)x^(2))')
check('RD11 括弧の外の + で終わる', text(raw`\int_0^1 dx\int_0^1 xy\,dy + 1`), '@int(x,0,1)(@int(y,0,1)(xy))+1')
check('RD11 = で終わる', text(raw`\int_0^1 dx\int_0^2 dy\,xy = 1`), '@int(x,0,1)(@int(y,0,2)(xy))=1')
// 今までどおり: 右の積分 1 つ・d の後ろの式・+ の後ろ
check('RD11 右の積分 1 つは今どおり', text(raw`\int_0^1 dx \int_0^1 x y\, dy`), '@int(x,0,1)(@int(y,0,1)(xy))')
check('RD11 d の後ろの式は今どおり', text(raw`\int_0^1 dx\, x^2 + 1`), '@int(x,0,1)(x^(2))+1')
check('RD11 後ろに d を書いた積分は今どおり', text(raw`\int_0^1\int_0^1 xy\,dy\,dx`), '@int(x,0,1)(@int(y,0,1)(xy))')
// \mathcal{L}\{f\}(s): 後ろの丸括弧は「s での値」（#399）
check('RD11 ラプラス変換の (s)（#399）', text(raw`\mathcal{L}\{f\}(s) = \int_{0}^{\infty} f(t) e^{-s t}\,dt`), '@at(@laplace(t)(f),x,s)=@int(t,0,∞)(f(t)e^(-st))')
check('RD11 ラプラス変換の (2)', text(raw`\mathcal{L}\left[t^2\right](2)`), '@at(@laplace(t)(t^(2)),x,2)')
check('RD11 ラプラス変換の \\left(s\\right)', text(raw`\mathcal{L}\{\sin t\}\left(s+1\right)`), '@at(@laplace(t)(sint),x,s+1)')
check('RD11 逆ラプラス変換の (t)', text(raw`\mathcal{L}^{-1}\left[\frac{1}{s^2}\right](t)`), '@at(@ilaplace(s)(((1)/(s^(2)))),x,t)')
check('RD11 括弧が続かなければ今どおり', text(raw`y=\mathcal{L}\{t^2\}`), 'y=@laplace(t)(t^(2))')
// newton(式, z) と ∇ × (−y, x, 0) は、読み方は今どおり（計算エンジンが式の形・定数のベクトル場と読む）
check('RD11 newton(式, z)（#131）', text(raw`\operatorname{newton}(z^3 - 1, z)`), '@newton(z^(3)-1,z)')
check('RD11 ∇ × (−y, x, 0)（#197）', text(raw`\nabla \times (-y, x, 0)`), '@rot(-y,x,0)')

// ---- RD12: 論理の行（D12）----
check('RD12 Σm は自動', isBooleanNotation(raw`\sum m(0,1,2,5,8,9,10)`), true)
check('RD12 Σm left', isBooleanNotation(raw`\sum m\left(1,3\right)`), true)
check('RD12 ΠM は自動', isBooleanNotation(raw`\prod M(0,2)`), true)
check('RD12 minterms は自動', isBooleanNotation(raw`\operatorname{minterms}(x_1 \land \neg x_2 \lor x_3)`), true)
check('RD12 添字のある Σ は読まない', isBooleanNotation(raw`\sum_{k=1}^{n} m(k)`), false)
check('RD12 ふつうの式は読まない', isBooleanNotation(raw`m(x)+1`), false)
check('RD12 案内 AB+Ā C', looksLikeLogic(raw`AB+\overline A C`), true)
check('RD12 案内 AB+Ā C+BC', looksLikeLogic(raw`AB+\overline A C+BC`), true)
check('RD12 案内 (A+B)\\overline{C}', looksLikeLogic(raw`\left(A+B\right)\overline{C}`), true)
check('RD12 共役は案内しない', looksLikeLogic(raw`\overline{z}`), false)
check('RD12 閉包 Ā は案内しない', looksLikeLogic(raw`\overline A`), false)
check('RD12 小文字・数・関数は案内しない', [raw`xy+1`, raw`A+2B`, raw`\sin A+B`, raw`A=B`, raw`AB^2`, raw`A`].map((s) => looksLikeLogic(s)), [false, false, false, false, false, false])
check('RD12 minterms の文', text(raw`\operatorname{minterms}(x_1 \land \neg x_2 \lor x_3)`).startsWith('@minterms('), true)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('latexCatalog.test.ts: すべて成功')
