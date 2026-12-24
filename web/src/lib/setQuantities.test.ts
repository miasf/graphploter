// 集合と関数の量（文書 36 の RG4）の LaTeX の読みのテスト。実行: npm test -- setQuantities
// 計算エンジンが同じ文を読むことと、答えは core/tests/set_quantities.rs・core/tests/image_equations.rs が見る
import { latexToSetText, latexToText } from './latex.ts'

const R = String.raw
let failures = 0
const squeeze = (s: string) => s.replace(/\s+/g, '')
const read = (f: (l: string) => string, latex: string) => {
  try {
    return squeeze(f(latex))
  } catch (e) {
    return `誤り: ${(e as Error).message}`
  }
}
const check = (latex: string, want: string, f = latexToSetText) => {
  const got = read(f, latex)
  if (got !== squeeze(want)) {
    failures++
    console.log(`NG  ${latex}\n    結果: ${got}\n    期待: ${squeeze(want)}`)
  }
}

// 関数の内積
check(R`\langle x,x^2\rangle_{L^2([0,1])}`, '{inneron}(x,x^(2),[0,1])')
check(R`\left\langle f,g\right\rangle_{L^2\left(\left[0,2\pi\right]\right)}`, '{inneron}(f,g,[0,2 pi ])')
check(R`\langle f,g\rangle_{L^2}`, '{innerin}(f,g)')
check(R`\langle f,g\rangle_{L^2(\mu)}`, '{innerin}(f,g,mu)')
if (!read(latexToSetText, R`\langle f,g\rangle_{L^3([0,1])}`).includes('L^2 だけ')) (failures++, console.log('NG  L^3 の内積は断る'))
// 今までの内積・ノルム
check(R`\langle(1,2),(3,4)\rangle`, '@dot((1,2),(3,4))')
check(R`\lVert x\rVert_{L^2([0,1])}`, '@lpnormon(x,2,[0,1])')
check(R`\lVert x\rVert_{L^2(\mu)}`, '@lpnorm(x,2,mu)')
check(R`\lVert x\rVert_{L^2}`, '@lpnorm(x,2)')
check(R`\lVert x\rVert_\infty`, '@lpnorm(x,∞)')
// 決まりの行: 省いた (x) と dx を足す。書いてあれば、そのまま
const rule = (a: string, b: string) => `@dot(f,g)=@int(x,${a},${b})(f(x)g(x))`
for (const f of [latexToSetText, latexToText]) {
  check(R`\langle f,g\rangle=\int_0^1fg`, rule('0', '1'), f)
  check(R`\langle f,g\rangle=\int_{-1}^{1}f g\,dx`, rule('-1', '1'), f)
  check(R`\left\langle f,g\right\rangle=\int_a^bf\left(x\right)g\left(x\right)\,dx`, rule('a', 'b'), f)
  check(R`\langle f,g\rangle=\int_0^1f(t)g(t)\,dt`, '@dot(f,g)=@int(t,0,1)(f(t)g(t))', f)
  check(R`\langle f,g\rangle=\int_0^1f\overline{g}`, '@dot(f,g)=@int(x,0,1)(f(x)conj(g(x)))', f)
}
// 2 つの文字の上限・下限（直径と、集合どうしの距離の定義）
check(R`\sup_{p,q\in A}\lVert p-q\rVert`, '@supof(⦃@norm(p-q)∣p,q∈A⦄)')
check(R`\sup_{p,q\in A}|p-q|`, '@supof(⦃abs(p-q)∣p,q∈A⦄)')
check(R`\inf_{a\in A,b\in B}\left\lVert a-b\right\rVert`, '@infof(⦃@norm(a-b)∣a∈A,b∈B⦄)')
// 1 つの文字の上限は、今までどおり
check(R`\sup_{x\in[0,1]}x^2`, read(latexToText, R`\sup_{x\in[0,1]}x^2`))
// 像の等式: 1 要素の波括弧も集合
check(R`f(\{-1,1\})=\{1\}`, 'f(⦃-1,1⦄)=⦃1⦄')
check(R`f(\{2\})=\{4\}`, 'f(⦃2⦄)=⦃4⦄')
check(R`f([0,2])=[0,4]`, 'f([0,2])=[0,4]')
// 小数部分の等式は、そのまま
check(R`\{a\}=0.5`, '@fracpart(a)=0.5')

if (failures) throw new Error(`${failures} 個が違う`)
console.log('setQuantities: すべて成功')
