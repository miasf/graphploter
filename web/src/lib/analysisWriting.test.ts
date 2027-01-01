// 解析の書き方（analysisWriting.ts）と、測度・ノルム・変換の公式の前提の行（views/analysisPremises.ts）
import { analysisWriting } from './analysisWriting.ts'
import { latexToText } from './latex.ts'
import { premiseRowsFor } from './views/premiseRows.ts'

const equal = (got: string, want: string, what = want) => {
  if (got !== want) throw new Error(`${what}\n  結果: ${got}\n  期待: ${want}`)
}
const text = (s: string) => latexToText(s).replace(/\s+/g, '')
const same = (a: string, b: string) => equal(text(a), text(b), a)
const kept = (s: string) => equal(analysisWriting(s), s)

// 2 文字以上の式に付けた \widehat
same(String.raw`\widehat{f*g}(\xi)=\hat f(\xi)\hat g(\xi)`, String.raw`\mathcal{F}[f\ast g](\xi)=\hat f(\xi)\hat g(\xi)`)
same(String.raw`\widehat{f'}(\omega)=i\omega\hat f(\omega)`, String.raw`\mathcal{F}[f'](\omega)=i\omega\hat f(\omega)`)
same(String.raw`\widehat{fg}=\hat f\ast\hat g`, String.raw`\mathcal{F}[fg]=\hat f\ast\hat g`)
kept(String.raw`\widehat{f}(\xi)`)
kept(String.raw`\widehat{AB}=\theta`)
kept(String.raw`\widehat{\mathbb C}`)

// 貼り付けた * は、関数の文字の間だけ畳み込み
same(String.raw`(f*g)*h=f*(g*h)`, String.raw`(f\ast g)\ast h=f\ast(g\ast h)`)
same(String.raw`f*\delta=f`, String.raw`f\ast\delta=f`)
same(String.raw`\hat f*\hat g`, String.raw`\hat f\ast\hat g`)
kept(String.raw`a*b=b*a`)
kept(String.raw`2*(x+1)`)
kept(String.raw`\langle Tx,y\rangle=\langle x,T^*y\rangle`)
kept(String.raw`f^*g`)

// 太字にしない指示関数
same(String.raw`\int_0^{2}1_{[0,1]}(x)\,dx`, String.raw`\int_0^{2}\mathbf{1}_{[0,1]}(x)\,dx`)
same(String.raw`f(x)=1_{[-1,1]}(x)`, String.raw`f(x)=\mathbf{1}_{[-1,1]}(x)`)
kept(String.raw`x_{1}`)

// 省いた (x) と dx
same(String.raw`\left(\int_0^1fg\right)^2\le\int_0^1f^2\int_0^1g^2`, String.raw`\left(\int_0^1f(x)g(x)\,dx\right)^2\le\int_0^1f(x)^2\,dx\int_0^1g(x)^2\,dx`)
same(String.raw`\int_0^1\int_0^1|x-y|=\frac13`, String.raw`\int_0^1\int_0^1|x-y|\,dx\,dy=\frac13`)
kept(String.raw`\int_0^2\left(4-t^2\right)\Delta t`)
kept(String.raw`\int_0^1f(x)dx`)
kept(String.raw`\int_0^1\int_0^2|x-y|=1`)
kept(String.raw`\left(\int_0^1|f(x)|^pdx\right)^{1/p}`)

// 前提の行
const given = (rows: string[]) => premiseRowsFor(rows.map((r) => latexToText(r)), rows.length - 1, new Set()).join(',')
equal(given([String.raw`A\cap B=\emptyset`, String.raw`\mu(A\cup B)=\mu(A)+\mu(B)`]), '0')
equal(given([String.raw`A_n\subset A_{n+1}`, 'y=x', String.raw`\mu\left(\bigcup_{n=1}^\infty A_n\right)=\lim_{n\to\infty}\mu(A_n)`]), '0')
equal(given([String.raw`\langle x,y\rangle=0`, String.raw`\|x+y\|^2=\|x\|^2+\|y\|^2`]), '0')
equal(given([String.raw`\frac1p+\frac1q=1`, String.raw`\|fg\|_1\le\|f\|_p\|g\|_q`]), '0')
equal(given([String.raw`m\ne n`, String.raw`\int_{-\pi}^\pi\cos mx\cos nx\,dx=0`]), '0')
equal(given([String.raw`\hat f(\xi)=\int_{-\infty}^\infty f(x)e^{-2\pi ix\xi}dx`, String.raw`\widehat{f'}(\xi)=2\pi i\xi\hat f(\xi)`]), '0')
equal(given([String.raw`-\pi<x<\pi`, String.raw`x=2\sum_{n=1}^\infty\frac{(-1)^{n+1}}n\sin nx`]), '0')
equal(given([String.raw`A\cap B=\emptyset`, 'y=x^2']), '')
// 図の行の * は積のまま
kept(String.raw`y=\left(f*g\right)\left(x\right)`)
console.log('analysisWriting: ok')
