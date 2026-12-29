// とびとびの微積分・q 解析・分数階の書き方（文書 41 の CG4）の、計算エンジンの文への変換。実行: npm test
// 値・読みの見分けは core/tests/discrete_calculus.rs。ここは LaTeX の書き方の揺れと、今までの読みが変わらないこと
import { hasIntegral, latexToSetText, latexToText } from './latex.ts'

const raw = String.raw
let failures = 0
function check(latex: string, want: string) {
  for (const [name, convert] of [['保存した行', latexToText], ['新しい行', latexToSetText]] as const) {
    let got: string
    try {
      got = convert(latex).replace(/\s+/g, '')
    } catch (e) {
      got = `誤り: ${(e as Error).message}`
    }
    if (got !== want.replace(/\s+/g, '')) {
      failures++
      console.log(`NG  ${latex}（${name}）\n    ${got}\n  → ${want}`)
    }
  }
}

// 階数を書いた差分。下付きのある差分・階数の無い Δ・∇²u（ラプラシアン）は今までの命令
check(raw`\Delta^{2}a_n`, '@findiff(2)a_(n)')
check(raw`\Delta^kf\left(0\right)`, '@findiff(k)f(0)')
check(raw`\nabla^2a_n`, '@backdiff(2)a_(n)')
check(raw`\nabla^{3}f\left(n\right)`, '@backdiff(3)f(n)')
check(raw`\nabla^2f\left(x,y\right)`, '@lapf(x,y)')
check(raw`\nabla^2u`, '@lapu')
// 作用素だけの等式の ∇² は後退差分の 2 階。E も 1 階の ∇ も無ければ、ラプラシアンのまま
check(raw`\nabla^2=\left(1-E^{-1}\right)^2`, '@backdiff(2)=(1-E^(-1))^(2)')
check(raw`\Delta\nabla=\nabla^2+\nabla`, '@lap@grad=@backdiff(2)+@grad')
check(raw`\nabla^2=\Delta`, '@lap={Delta}')
check(raw`\Delta f\left(n\right)`, '@lapf(n)')
check(raw`\Delta_{x}^{2}f\left(x\right)`, '@fdiff(x,1,2)f(x)')

// 下降階乗・上昇階乗。文字の上線は共役のまま
check(raw`x^{\underline{3}}`, 'x^(@under(3))')
check(raw`n^{\underline k}`, 'n^(@under(k))')
check(raw`n^\underline{k}`, 'n^(@under(k))')
check(raw`x^{\overline{3}}`, 'x^(@over(3))')
check(raw`x^{\overline{z}}`, 'x^(conj(z))')

// 分数階: 前の添字・+ の付いた始まり・カプート・グリュンワルト–レトニコフ
check(raw`{}^{C}D^{1/2}f\left(x\right)`, '@capd(1/2)f(x)')
check(raw`{}^CD^{\frac12}f\left(x\right)`, '@capd(((1)/(2)))f(x)')
check(raw`{}_{a}D_{x}^{\alpha}f\left(x\right)`, '@fracd({alpha},a,x)f(x)')
check(raw`{}_{0}^{C}D_{t}^{\alpha}f\left(t\right)`, '@capd({alpha},0,t)f(t)')
check(raw`{}^{C}_{0}D_{t}^{\alpha}f\left(t\right)`, '@capd({alpha},0,t)f(t)')
check(raw`{}^{\mathrm{GL}}D^{0.3}f\left(x\right)`, '@glfd(0.3)f(x)')
check(raw`{}_{-\infty}D_x^{1/2}e^{2x}`, '@fracd(1/2,-∞,x)e^(2x)')
check(raw`D_{0+}^{1/2}f\left(x\right)`, '@fracd(1/2,0)f(x)')
check(raw`I_{a^+}^{\alpha}f\left(x\right)`, '@fraci({alpha},a)f(x)')
check(raw`\frac{d^{1/2}}{dx^{1/2}}f\left(x\right)`, '@fracd(1/2,0,x)f(x)')
check(raw`\frac{d^{\alpha}f}{dx^{\alpha}}`, '(@fracd({alpha},0,x)f)')
// 同じ字の行列・スライダーがあるかもしれないものは、書いたままの文
check(raw`D^{1/2}f\left(x\right)`, 'D^(1/2)f(x)')
check(raw`D^2f`, 'D^(2)f')
check(raw`D^{-1}`, 'D^(-1)')
check(raw`I^{\alpha}x`, 'I^({alpha})x')
check(raw`\frac{d^{2}}{dx^{2}}x^3`, '@diff(x,2)x^(3)')

// q
check(raw`D_qf\left(x\right)`, 'D_(q)f(x)')
check(raw`\left[n\right]_q`, '@class(n,q)')
check(raw`\left[3\right]_{1/2}`, '@qnum(3,1/2)')
check(raw`\binom{4}{2}_q`, '@qbinom(4,2,q)')
check(raw`\binom{4}{2}`, 'nCr(4,2)')
check(raw`\int_0^1x\,d_qx`, '@qint(x,q,0,1)(x)')
check(raw`\int_{0}^{a}x^2\,\mathrm{d}_{q}x`, '@qint(x,q,0,a)(x^(2))')
check(raw`\int_0^1t\,d_{1/2}t+1`, '@qint(t,1/2,0,1)(t)+1')

// 時間尺度
check(raw`\int_{\mathbb{T}}t\,\Delta t`, '@tsint(t,"{vec_T}")(t)')
check(raw`\int_{\mathbb T\cap\left[1,4\right]}\Delta s`, '@tsint(s,"{vec_T}∩[1,4]")(1)')
check(raw`\int_{\{1,3,7\}}t\,\Delta t`, '@tsint(t,"⟨1,3,7⟩")(t)')
check(raw`\int_1^8f\left(t\right)\Delta t`, '@tsint(t,1,8)(f(t))')
check(raw`f^{\Delta}\left(t\right)`, 'f^({Delta})(t)')
// ふつうの dx で終わる積分の中の Δ は、今までどおり
check(raw`\int_0^1\Delta f\left(x\right)\,dx`, '@int(x,0,1)(@lapf(x))')
check(raw`\int_0^1x\,dx`, '@int(x,0,1)(x)')

// 「積分を描く」のボタンは、ふつうの積分のある行だけ
for (const [latex, want] of [
  [raw`\int_0^1x\,dx`, true], [raw`\int_{0}^{1}x_1\,dx`, true], [raw`\int_0^1\Delta f\,dx`, true], [raw`\int_{\mathbb T}t\,\Delta t`, false],
  [raw`\int_0^1x\,d_qx`, false], [raw`\int_0^1x\,d_qx=\int_0^1x\,dx`, true], [raw`\iint_{D}x\,dA`, true],
] as const) {
  if (hasIntegral(latex) !== want) {
    failures++
    console.log(`NG  hasIntegral ${latex}`)
  }
}

if (failures > 0) throw new Error(`${failures} 件の失敗`)
console.log('discreteText.ts: すべて成功')
