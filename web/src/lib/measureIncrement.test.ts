// 測度で積む書き方の読み（文書 41 の CG1）: 増分 dF・μ(dx)・密度 dν/dμ・ハウスドルフ測度。計算は core/tests/measure_increment.rs。実行: npm test -- measureIncrement
import { latexToText } from './latex.ts'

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
    return latexToText(latex).replace(/\s+/g, ' ').trim()
  } catch (e) {
    return `誤り: ${(e as Error).message}`
  }
}

for (const [latex, want] of [
  // 集合の上の増分
  [raw`\int_{(0,4]}(x+1)\,dF(x)`, '@lebint((0,4]; @increment(x)(F(x)); x)((x+1))'],
  [raw`\int_{\left[0,4\right)}\left(t+1\right)\,dG\left(t\right)`, '@lebint([0,4); @increment(t)(G(t)); t)((t+1))'],
  [raw`\int_{[0,4]}x\,d\lfloor x\rfloor`, '@lebint([0,4]; @increment(x)(floor(x)); x)(x)'],
  [raw`\int_{(0,1]\cup(2,3]}x\,d(x^2)`, '@lebint((0,1]∪(2,3]; @increment(x)(x^(2)); x)(x)'],
  [raw`\int_{(0,4]}x\,dF`, '@lebint((0,4]; {dx}; F)(x)'],
  [raw`\int_{[0,1]}x\,d\mu_F`, '@lebint([0,1]; {mu_F})(x)'],
  // 上下の端は、今までのスティルチェス積分
  [raw`\int_0^4x\,dF(x)`, '@stieltjes(x,0,4)(x,F(x))'],
  [raw`\int_0^4x\,dF`, '@int(F,0,4)(x)'],
  // 積む文字を後ろに
  [raw`\int_{[0,1]}x\,\mu(dx)`, '@lebint([0,1]; mu; x)(x)'],
  [raw`\int_0^1t^2\,\mu\left(\mathrm{d}t\right)`, '@lebint([0,1]; mu; t)(t^(2))'],
  [raw`\int x\,\nu_1(dx)`, '@lebint(ℝ; {nu}_1; x)(x)'],
  [raw`\int_{[0,3]}x\,(\lambda+3\delta_2)(dx)`, '@lebint([0,3]; {lambda} +3 {delta}_2; x)(x)'],
  [raw`\int f(x)\,P(dx)`, '@lebint(ℝ; P; x)(f(x))'],
  [raw`\int_{[0,1]}x\,d\mu(x)`, '@lebint([0,1]; mu; x)(x)'],
  // 密度
  [raw`\frac{d\nu}{d\mu}(x)`, '@rnd(nu,mu,x)'],
  [raw`\frac{\mathrm{d}\nu}{\mathrm{d}\lambda}`, '@rnd(nu,{lambda})'],
  [raw`\nu\ll\mu`, '@ll((nu),(mu))'],
  // ふつうの微分は変えない
  [raw`\frac{dy}{dx}`, '@diff(x) y'],
  [raw`\frac{dP}{dT}`, '@diff(T) P'],
  [raw`\frac{df}{dx}(3)`, '@at(@diff(x) f(x),x,3)'],
  // 測度の値の等式（前は、名前の後ろの集合を定義の引数として読み飛ばしていた）
  [raw`\mu_F([0,3])=4`, '{mu_F} ([0,3])=4'],
  [raw`\nu_1((0,1])=2`, '{nu}_1((0,1])=2'],
  // ハウスドルフ測度
  [raw`\mathcal{H}^1(C)`, '{length}(C)'],
  [raw`\mathcal H^{1}\left(\gamma([0,4\pi])\right)`, '{length}({gamma} ([0,4 pi ]))'],
  [raw`\mathcal{H}^0(A)`, '{count}(A)'],
  [raw`\mathcal{H}`, '{cal_H}'],
] as [string, string][]) {
  check(latex, text(latex), want)
}
// くり返しの積分（文書 41 の CG9）: 内側の d から順に
for (const [latex, want] of [
  [raw`\int_{[0,1]}\int_{[0,2]}f(x,y)\,d\mu(x)\,d\nu(y)`, '@lebint([0,1]; nu; y)(@lebint([0,2]; mu; x)(f(x,y)))'],
  [raw`\int_0^1\int_0^2xy\,\mu(dx)\,\nu(dy)`, '@lebint([0,1]; nu; y)(@lebint([0,2]; mu; x)(xy))'],
  [raw`\int_0^1\int_0^2xy\,\mu\left(\mathrm{d}x\right)\,dy`, '@int(y,0,1)(@lebint([0,2]; mu; x)(xy))'],
  [raw`\int_0^1\int_0^2xy\,dx\,\mu(dy)`, '@lebint([0,1]; mu; y)(@int(x,0,2)(xy))'],
  [raw`\int_{[0,1]}\left(\int_{[0,2]}xy\,d\lambda(x)\right)\,d\lambda(y)`, '@lebint([0,1]; {lambda}; y)(( @lebint([0,2]; {lambda}; x)(xy) ))'],
  // ふつうの 2 重の積分は変えない
  [raw`\int_0^1\int_0^2xy\,dx\,dy`, '@int(y,0,1)(@int(x,0,2)(xy))'],
  [raw`\int_0^1\int_0^2xy\,dx\,dF(y)`, '@stieltjes(y,0,1)(@int(x,0,2)(xy),F(y))'],
  // 関係の否定
  [raw`\nu\not\ll\mu`, '¬(@ll((nu),(mu)))'],
  [raw`\nu\not\perp\mu`, '¬(nu ⟂ mu)'],
  [raw`x\not\in A`, 'x∉A'],
] as [string, string][]) {
  check(latex, text(latex), want)
}
// 小文字との積は、測度と読まない（形式 x dx の積分）
check('x(dx)', text(raw`\int_0^2x(dx)`), '@int({auto},0,2)(x(dx))')
check('中身の中の密度', text(raw`\int_{[0,2]}\frac{d\nu}{d\mu}\,d\mu`), '@lebint([0,2]; mu)(@rnd(nu,mu))')

if (failures > 0) throw new Error(`${failures} 件が合わない`)
console.log('measureIncrement: OK')
