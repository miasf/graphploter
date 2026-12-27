// 分割の行の点を足す・消す（文書 28 の RL0。views/partitionText.ts）と、分割・測度の読み（latex.ts）のテスト。実行: npm test -- partitionText
import { latexToSetText, latexToText } from './latex.ts'
import { canPutItem, dropItem, cutIndex, putItem } from './views/partitionText.ts'
import { viewDefinitionName } from './views/viewNames.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const raw = String.raw

// 1. 点を足す・消す（ほかの点の書き方は残る）
const row = raw`\Delta=\left[0,\frac{1}{3},a,1\right]`
check('間に足す', putItem(row, 2, '0.4'), raw`\Delta=\left[0,\frac{1}{3},0.4,a,1\right]`)
check('初めに足す', putItem(row, 0, '-1'), raw`\Delta=\left[-1,0,\frac{1}{3},a,1\right]`)
check('終わりに足す', putItem(row, 4, '2'), raw`\Delta=\left[0,\frac{1}{3},a,1,2\right]`)
check('消す', dropItem(row, 1), raw`\Delta=\left[0,a,1\right]`)
check('終わりを消す', dropItem(row, 3), raw`\Delta=\left[0,\frac{1}{3},a\right]`)
check('2 つなら消さない', dropItem(raw`\Delta=[0,1]`, 0), null)
check('\\left の無い括弧・関数の引数', putItem(raw`\Delta_{1}=[0,\max(a,b),1]`, 2, '0.9'), raw`\Delta_{1}=[0,\max(a,b),0.9,1]`)
check('partition(…)', putItem(raw`P=\operatorname{partition}\left(0,0.3,1\right)`, 2, '0.5'), raw`P=\operatorname{partition}\left(0,0.3,0.5,1\right)`)
check('partition([…])', dropItem(raw`P=\operatorname{partition}([0,0.3,1])`, 1), raw`P=\operatorname{partition}([0,1])`)
check('番号から作る行には足さない', [raw`P=\operatorname{partition}\left(\left[0,1\right],n\right)`, raw`0=x_0<x_1<1`, raw`\Delta=\left\{x_k\right\}_{k=0}^{n}`, 'y=x'].map(canPutItem), [false, false, false, false])
check('番号', [cutIndex([0, 0.3, 1], 0.5), cutIndex([0, 0.3, 1], 2), cutIndex([0, 0.3, 1], -1), cutIndex([0, 0.3, 1], 0.3)], [2, 3, 0, null])

// 2. 計算エンジンに届く文（表は docs/plan-integration-theory.md の記録「RL0」）
const plain = (latex: string) => latexToText(latex).replace(/\s+/g, '')
const texts: [string, string][] = [
  // 分割
  [raw`\Delta=[0,0.3,0.5,1]`, '{Delta}=[0,0.3,0.5,1]'],
  [raw`\Delta_1=\left[0,1\right]`, '{Delta}_1=[0,1]'],
  [raw`\Delta_{n}=\operatorname{partition}([0,1],n)`, '{Delta}_(n)={partition}([0,1],n)'],
  [raw`\Delta:0=x_0<x_1<\cdots<x_n=1`, '{Delta}:0=x_0<x_1<…<x_(n)=1'],
  [raw`\Delta=\{x_k\}_{k=0}^{n}`, '{Delta}=@nodes(x_(k),k,0,n)'],
  [raw`\Delta=\left\{\frac{k}{n}\right\}_{k=0}^{n}`, '{Delta}=@nodes(((k)/(n)),k,0,n)'],
  [raw`|\Delta|`, 'abs({Delta})'],
  [raw`\left|\Delta\right|`, 'abs({Delta})'],
  [raw`\lvert\Delta\rvert`, 'abs({Delta})'],
  [raw`\|\Delta\|`, '@norm({Delta})'],
  [raw`\left\|\Delta_n\right\|`, '@norm({Delta}_(n))'],
  [raw`d(\Delta)`, 'd({Delta})'],
  [raw`\operatorname{mesh}(\Delta)`, '{mesh}({Delta})'],
  [raw`\max_k\Delta x_k`, '@mesh(x)'],
  [raw`\max_{1\le k\le n}\Delta x_k`, '@mesh(x)'],
  // リーマン和
  [raw`R(f,\Delta,\zeta)`, 'R(f,{Delta},{zeta})'],
  [raw`R\left(f,\Delta,\zeta;g\right)`, 'R(f,{Delta},{zeta};g)'],
  [raw`\overline{S}(f,\Delta)`, 'conj(S)(f,{Delta})'],
  [raw`\underline{S}(f,\Delta)`, '{under_S}(f,{Delta})'],
  [raw`\inf_{\Delta}U(f,\Delta)`, '@infpartU(f,{Delta})'],
  [raw`\overline{\int_a^b}f\,dx`, '@upint(x,a,b)(f)'],
  [raw`\underline{\int}_0^1x^2dx`, '@lowint(x,0,1)(x^(2))'],
  [raw`\int_0^1x\,d(x^2)`, '@stieltjes(x,0,1)(x,x^(2))'],
  [raw`\int_0^2x\,d\lfloor x\rfloor`, '@stieltjes(x,0,2)(x,floor(x))'],
  [raw`\int_a^bf(x)\,dg(x)`, '@stieltjes(x,a,b)(f(x),g(x))'],
  [raw`\int_a^b\left|df\right|`, '@variation(f,a,b)'],
  // 測度
  [raw`\mu(\{0\})`, 'mu(⦃0⦄)'],
  [raw`\mu\left(\left[0,2\right]\cup\left[3,4\right]\right)`, 'mu([0,2]∪[3,4])'],
  [raw`\#(\{1,2,5\})`, '{count}(⦃1,2,5⦄)'],
  [raw`\#\{1,2,5\}`, '{count}(⦃1,2,5⦄)'],
  [raw`\#A`, '{count}(A)'],
  [raw`\mu^*(A)`, 'mu^(∗)(A)'],
  [raw`\mu_*(A)`, '{mu}_(*)(A)'],
  [raw`\mu=2\lambda+3\delta_1`, 'mu=2{lambda}+3{delta}_1'],
  [raw`\mu=\delta_a+\delta_b`, 'mu=@pointmass(a)+@pointmass(b)'],
  [raw`\delta_{1/n}`, '@pointmass(1/n)'],
  // 番号 2 つはクロネッカー（式の番号・割った余りの番号も）。点の重みはかっこ付きの点
  [raw`\delta_{i+j,n+1}`, '@cdiff(i+j,n+1)'],
  [raw`\delta_{i+1,j}`, '@cdiff(i+1,j)'],
  [raw`\delta_{j,1+(i\bmod n)}`, '@cdiff(j,1+(i%%n))'],
  [raw`\delta_{(0,1)}`, '@pointmass((0,1))'],
  // 引数を略した指示関数は x での値（集合の名前は、計算エンジンが読む）
  [raw`\int_{[0,1]}\mathbf 1_{\mathbb Q}\,d\mu`, '@lebint([0,1];mu;x)(@indicator(@cases(1,x∈ℚ;0)))'],
  [raw`\int_{[0,1]}\mathbf 1_A\,d\mu`, '@lebint([0,1];mu)({one_A})'],
  [raw`\delta_a([0,1])`, '@pointmass(a)([0,1])'],
  [raw`\mu=f_*\lambda`, 'mu=f_(*){lambda}'],
  [raw`\mu|_A`, '@restrict(mu,A)'],
  [raw`\nu=f_*\left(\left.\lambda\right|_{[0,1]}\right)`, 'nu=f_(*)(@restrict({lambda},[0,1]))'],
  [raw`\int_{[0,1]}x^2\,d\mu`, '@lebint([0,1];mu)(x^(2))'],
  [raw`\int_{(0,1]}x^2\,d\mu(x)`, '@lebint((0,1];mu;x)(x^(2))'],
  [raw`\int_0^1x\,d\mu`, '@lebint([0,1];mu)(x)'],
  [raw`\int f\,d\mu`, '@lebint(ℝ;mu)(f)'],
  [raw`\int_{\mathbb N}\frac1{n^2}\,d\#`, '@lebint(ℕ;{count})(((1)/(n^(2))))'],
  [raw`\int g\,d(f_*\mu)`, '@lebint(ℝ;f_(*)mu)(g)'],
  [raw`\int_{[0,1]\cup[2,3]}x^2dx`, '@lebint([0,1]∪[2,3];{dx};x)(x^(2))'],
  [raw`\int_Ef\,d\mu`, '@intset((x,y),(x,y)∈E;{d_A},{by_mu})(f)'],
  [raw`\|f\|_{L^p(\mu)}`, '@lpnorm(f,p,mu)'],
  [raw`\left\|f\right\|_{L^2([0,1])}`, '@lpnormon(f,2,[0,1])'],
  [raw`\|f\|_\infty`, '@lpnorm(f,∞)'],
  [raw`\operatorname*{ess\,sup}_{[0,1]}f`, '@esssup(f,[0,1])'],
  [raw`\operatorname{ess\,sup}f(x)`, '@esssup(f(x))'],
  // 後ろの 1 つの項の全部（+ と関係の手前まで）
  [raw`\operatorname{ess\,sup}_{[0,1]}x^2`, '@esssup(x^(2),[0,1])'],
  [raw`\operatorname{ess\,sup}\sin x+1`, '@esssup(sinx)+1'],
  [raw`\int_{\mathbb{R}}x^2\,dP_X`, '@lebint(ℝ;{P_X})(x^(2))'],
  [raw`\left\|f\right\|_{L^2\left(\left[0,1\right]\times\left[0,1\right]\right)}`, '@lpnormon(f,2,[0,1]×[0,1])'],
  [raw`\operatorname{ess\,inf}_{[0,3]}\left\lfloor x\right\rfloor`, '@essinf(floor(x),[0,3])'],
  // 量が近づく極限
  [raw`\lim_{|\Delta|\to0}R(f,\Delta,\zeta)`, '@mlim((abs({Delta})),(0))R(f,{Delta},{zeta})'],
  [raw`\lim_{d(\Delta)\to0}R(f,\Delta,\zeta)`, '@mlim((d({Delta})),(0))R(f,{Delta},{zeta})'],
  [raw`\lim_{\|x\|\to\infty}e^{-\|x\|}`, '@mlim((@norm(x)),(∞))e^(-@norm(x))'],
]
for (const [latex, want] of texts) {
  let got: string
  try {
    got = plain(latex)
  } catch (e) {
    got = `誤り: ${(e as Error).message}`
  }
  check(latex, got, want)
}

// 3. 今までの読みは変わらない
const kept: [string, string][] = [
  [raw`\Delta_xf`, '@fdiff(x)f'],
  [raw`\Delta_{x,h}f(x)`, '@fdiff(x,h)f(x)'],
  [raw`\Delta u`, '@lapu'],
  [raw`\Delta\left(x^2+y^2\right)`, '@lap(x^(2)+y^(2))'],
  [raw`u_t=\Delta u`, 'u_(t)=@lapu'],
  [raw`\Delta x_k`, '@lapx_(k)'],
  [raw`\nabla f`, '@gradf'],
  [raw`\nabla\cdot F`, '@divF'],
  [raw`\delta_xf`, '@cdiff(x)f'],
  [raw`\delta_{ij}`, '@cdiff(ij)'],
  [raw`\delta_1`, '{delta}_1'],
  [raw`\delta(t)`, 'dirac(t)'],
  [raw`y=f^{-1}(x)`, 'y=f^(-1)(x)'],
  [raw`x\in A`, 'x∈A'],
  [raw`\int_0^1x^2dx`, '@int(x,0,1)(x^(2))'],
  [raw`\int_a^bf\,dg`, '@int(g,a,b)(f)'],
  [raw`\overline{\int_0^1zdz}`, 'conj(@int(z,0,1)(z))'],
  [raw`\iint_{\{(x,y)\mid x^2+y^2\le1\}}x\,dA`, '@intset((x,y),x^(2)+y^(2)<=1;{d_A})(x)'],
  [raw`\int_{\{(x,y)\mid x^2+y^2\le1\}}x^2\,d\mu`, '@intset((x,y),x^(2)+y^(2)<=1;{d_A},{by_mu})(x^(2))'],
  [raw`\left\|v\right\|`, '@norm(v)'],
  [raw`|x|`, 'abs(x)'],
  [raw`\inf_{x\in[0,1]}f(x)`, '@min(x,0,1)f(x)'],
]
for (const [latex, want] of kept) check(latex, plain(latex), want)

// 4. 新しく打った行の区間 Δ=[0,1] は、集合でなく点 2 つの分割
check('新しい行', latexToSetText(raw`\Delta=\left[0,1\right]`).replace(/\s+/g, ''), '{Delta}=[0,1]')

// 5. 行の左辺の名前（計算エンジンの Claim の代表と同じ）
const names: [string, string | null][] = [
  [raw`\Delta=[0,0.3,1]`, 'Delta'],
  [raw`\Delta=[0,1]`, 'Delta'],
  [raw`\Delta_1=[0,0.3,1]`, 'Delta1'],
  [raw`\Delta_n=\operatorname{partition}([0,1],n)`, 'Delta'],
  [raw`P=\operatorname{partition}(0,0.3,1)`, 'P'],
  [raw`\Delta=\{x_k\}_{k=0}^{n}`, 'Delta'],
  [raw`0=x_0<x_1<x_2<1`, 'Delta'],
  [raw`\Delta:a=x_0<\cdots<x_n=b`, 'Delta'],
  [raw`0<x<1`, null],
]
const measures: [string, string | null][] = [
  [raw`d\mu=e^{-x}\,dx+\frac12\delta_1,x\ge0`, 'mu'],
  [raw`d\nu=e^{-x}\,dx`, 'nu'],
  [raw`\mu=2\lambda+3\delta_1`, 'mu'],
  [raw`\nu=f_*\left(\lambda|_{\left[0,1\right]}\right)`, 'nu'],
  [raw`\mu\left((a,b]\right)=F(b)-F(a)`, 'mu'],
  [raw`A=\left[0,1\right]\cup\left[2,3\right]`, 'A'],
  [raw`A_1=(0,1]`, 'A1'],
  [raw`B=\left[0,1\right]\setminus\mathbb{Q}`, 'B'],
  [raw`c=\lambda\left(\left[0,1\right]\right)`, null],
  [raw`A=(1,2)`, null],
  [raw`f=g\ \text{a.e.}`, null],
  [raw`y=2x+1`, null],
]
for (const [latex, want] of measures) check(`名前 ${latex}`, viewDefinitionName(latexToText(latex)), want)
for (const [latex, want] of names) check(`名前 ${latex}`, viewDefinitionName(latexToText(latex)), want)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('partitionText.test.ts: ok')
