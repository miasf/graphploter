// 重積分の次元・一部の変数だけの積分・アイバーソンの括弧（mi1）の「LaTeX → 計算エンジンの文」と、積分の種類の文。
// 値は core/tests/many_integrals.rs が、ここの文字列で確かめる。
// 実行: node --experimental-strip-types --no-warnings web/src/lib/latexMultiple.test.ts
import { integralKinds, latexToSetText, latexToText } from './latex.ts'

let failures = 0
const raw = String.raw
function same(name: string, got: string, want: string) {
  if (got === want) return
  failures++
  console.log(`NG  ${name}\n    結果: ${got}\n    期待: ${want}`)
}
function check(latex: string, want: string) {
  for (const f of [latexToText, latexToSetText]) {
    let got: string
    try {
      got = f(latex)
    } catch (e) {
      got = `誤り: ${(e as Error).message}`
    }
    same(`${f.name} ${latex}`, got, want)
  }
}

// ---- d の文字がいくつあっても、全部を積分の変数に ----
const ball = '@intset((x,y,z,w),x^(2)+y^(2)+z^(2)+w^(2)<=4; {d_x},{d_y},{d_z},{d_w})(1)'
check(raw`\int_{x^2+y^2+z^2+w^2\le4}1\,dxdydzdw`, ball)
check(raw`\int_{x^2+y^2+z^2+w^2\le4}1\,dx\,dy\,dz\,dw`, ball)
check(raw`\iiiint_{x^2+y^2+z^2+w^2\le4}1\,dxdydzdw`, ball)
check(raw`\int_{x^2+y^2+z^2+w^2\le4}dxdydzdw`, ball)
check(raw`\int_{\left\{\left(x,y,z,w\right)\mid x^2+y^2+z^2+w^2\le4\right\}}1\,dxdydzdw`, ball)
check(raw`\int_{a^2+b^2+c^2+p^2\le r}a\,da\,db\,dc\,dp`, '@intset((a,b,c,p),a^(2)+b^(2)+c^(2)+p^(2)<=r; {d_a},{d_b},{d_c},{d_p})(a)')
check(raw`\int_{[0,1]\times[0,2]\times[0,3]\times[0,1]}1\,dxdydzdw`, '@intset((x,y,z,w),0<=x<=1,0<=y<=2,0<=z<=3,0<=w<=1; {d_x},{d_y},{d_z},{d_w})(1)')
check(raw`\int_{[0,1]^4}x\,dxdydzdw`, '@intset((x,y,z,w),0<=x<=1,0<=y<=1,0<=z<=1,0<=w<=1; {d_x},{d_y},{d_z},{d_w})(x)')
check(raw`\int_{\mathbb R^4}e^{-x^2-y^2-z^2-w^2}\,dxdydzdw`, '@intset((x,y,z,w),-∞<=x<=∞,-∞<=y<=∞,-∞<=z<=∞,-∞<=w<=∞; {d_x},{d_y},{d_z},{d_w})(e^(-x^(2)-y^(2)-z^(2)-w^(2)))')
// 番号の付いた変数
check(raw`\int_{x_1^2+x_2^2\le1}x_1^2\,dx_1dx_2`, '@intset((x_1,x_2),x_1^(2)+x_2^(2)<=1; {d_x_1},{d_x_2})(x_1^(2))')
check(raw`\int_{x_1^2+x_2^2\le1}x_1^2\,\mathrm{d}x_1\,\mathrm{d}x_{2}`, '@intset((x_1,x_2),x_1^(2)+x_2^(2)<=1; {d_x_1},{d_x_2})(x_1^(2))')
const five = '{d_x_1},{d_x_2},{d_x_3},{d_x_4},{d_x_5}'
check(raw`\int_{x_1^2+\dots+x_5^2\le1}1\,dx_1\cdots dx_5`, `@intset((x_1,x_2,x_3,x_4,x_5),x_1^(2)+…+x_5^(2)<=1; ${five})(1)`)
check(raw`\int_{x_1^2+\dots+x_5^2\le1}1\,dx_1dx_2\cdots dx_5`, `@intset((x_1,x_2,x_3,x_4,x_5),x_1^(2)+…+x_5^(2)<=1; ${five})(1)`)
check(raw`\int_0^1\int_0^2x_1x_2\,dx_2dx_1`, '@int(x_1,0,1)(@int(x_2,0,2)(x_1x_2))')
// 3 つまでは今までどおり
check(raw`\iiint_{x^2+y^2+z^2\le1}1\,dxdydz`, '@intset((x,y,z),x^(2)+y^(2)+z^(2)<=1; {d_x},{d_y},{d_z})(1)')
check(raw`\int_0^2\int_0^2\int_0^2\int_0^2xyzw\,dxdydzdw`, '@int(w,0,2)(@int(z,0,2)(@int(y,0,2)(@int(x,0,2)(xyzw))))')

// ---- アイバーソンの括弧 ----
const when = (c: string) => `@iverson( @cases(1, ${c}; 0) )`
check(raw`\int_{-3}^3[x^2+y^2+w^2\le4]\,dw`, `@int(w,-3,3)(${when('x^(2)+y^(2)+w^(2)<=4')})`)
check(raw`\int_{-1}^1\left[w^2\le a\right]w^2\,dw`, `@int(w,-1,1)(${when('w^(2)<=a')}w^(2))`)
check(raw`\sum_{k=1}^{10}[3\mid k]`, `@sum(k,1,10) ${when('3∣k')}`)
check(raw`\sum_{k=1}^{10}[k\text{ は }3\text{ の倍数}]`, `@sum(k,1,10) ${when('3∣k')}`)
check(raw`\sum_{k=1}^{10}k[k\text{ は偶数}]`, `@sum(k,1,10) k${when('mod(k,2)=0')}`)
check(raw`\sum_{k=1}^{9}[k\ne3]k`, `@sum(k,1,9) ${when('k≠3')}k`)
check(raw`3[(x>0)\land(y>0)]`, `3${when('(x>0)∧(y>0)')}`)
check(raw`y=[0<x<1]`, `y=${when('0<x<1')}`)
// 条件の添字と、その文字の引数
check(raw`\int_{\mathbb R}\mathbf 1_{x^2+w^2\le1}(x,w)\,dw`, '@int(w,-∞,∞)(@indicator( @cases(1, x^(2)+w^(2)<=1; 0) ))')
check(raw`\int_{\mathbb R}[w^2\le1]\,dw`, `@int(w,-∞,∞)(${when('w^(2)<=1')})`)
// 今までの読みのまま: リスト・ガウス記号・拡大係数行列・行列の成分
check(raw`[1,2]`, '[1,2]')
check(raw`[x]`, '[x]')
check(raw`y=[x]+1`, 'y= @gauss(x) +1')
check(raw`[A\mid b]`, '[A∣b]')
check(raw`x=[1,2,3]`, 'x=[1,2,3]')
check(raw`N_n=\left([j=i+1]\right)_{1\le i,j\le n}`, 'N_(n)= @matrixof(i,1,n;j,1,n)([j=i+1])')

// ---- 種類の文 ----
const kind = (latex: string) => integralKinds(latex, {}).map((k) => `${k.kind}${k.undrawn ? ` / ${k.undrawn}` : ''}`).join('; ')
const no = (k: number) => `図はありません（${k} 次元の範囲は、画面の 3 次元に描けません）`
same('4 重', kind(raw`\int_{x^2+y^2+z^2+w^2\le4}1\,dxdydzdw`), `4 重積分（4 次元の体積） / ${no(4)}`)
same('5 重', kind(raw`\int_{x_1^2+\dots+x_5^2\le1}1\,dx_1\cdots dx_5`), `5 重積分（5 次元の体積） / ${no(5)}`)
same('累次 4 重', kind(raw`\int_0^1\int_0^1\int_0^1\int_0^1x\,dxdydzdw`), `累次積分（4 重） / ${no(4)}`)
same('3 重', kind(raw`\iiint_{x^2+y^2+z^2\le1}1\,dxdydz`), '3 重積分（体積分）')
same('1 つだけ', kind(raw`\int_{x^2+y^2+w^2\le4}1\,dw`), '定積分')

if (failures) {
  console.log(`latexMultiple.test: ${failures} 件失敗`)
  process.exit(1)
}
console.log('latexMultiple.test: OK')
