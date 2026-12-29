// 像の 1 点に来る元の上の和 \sum_{x\in X,\,g(x)=y}・\sum_{x\in g^{-1}(\{3\})}・\sum_{x:\,g(x)=y} の、添字の読み（core/src/discrete/real_index.rs）
import { latexToSetText, latexToText } from './latex.ts'

const R = String.raw
const tight = (s: string) => s.replace(/\s+/g, '')
const read = (f: (l: string) => string, latex: string) => {
  try {
    return tight(f(latex))
  } catch (e) {
    return `誤り: ${(e as Error).message}`
  }
}
function check(latex: string, want: string) {
  for (const f of [latexToText, latexToSetText]) {
    const got = read(f, latex)
    if (got !== want) throw new Error(`${latex}: ${got} → expected ${want}`)
  }
}

// g・F は、呼び出した関数の名前（添字ではない）
check(R`\sum_{x\in X,g(x)=3}x`, '@sumset(x;x∈X,g(x)=3)x')
check(R`\sum_{\substack{x\in X\\ g(x)=3}}x`, '@sumset(x;x∈X,g(x)=3)x')
check(R`\sum_{u\in A,\,h(u)=t}w(u)`, '@sumset(u;u∈A,h(u)=t)w(u)')
check(R`\prod_{x\in X,g(x)=3}x`, '@prodset(x;x∈X,g(x)=3)x')
check(R`\sum_{(x,y)\in S,F(x,y)=2}1`, '@sumset((x,y);(x,y)∈S,F(x,y)=2)1')
check(R`\sum_{x\in X,f(g(x))=1}1`, '@sumset(x;x∈X,f(g(x))=1)1')
// 逆像の番号。1 点の逆像 g⁻¹(y) も
for (const l of [R`\sum_{x\in g^{-1}(\{4\})}1`, R`\sum_{x\in g^{-1}(4)}1`]) {
  const got = read(latexToText, l)
  if (got !== '@sumset(x;x∈g^(-1)(⦃4⦄))1') throw new Error(`${l}: ${got}`)
}
check(R`\sum_{(x,y)\in F^{-1}(3,4)}1`, '@sumset((x,y);(x,y)∈F^(-1)(⦃(3,4)⦄))1')
check(R`\sum_{x\in g^{-1}(B)}1`, '@sumset(x;x∈g^(-1)(B))1')
check(R`\sum_{x\in g^{-1}([1,4])}1`, '@sumset(x;x∈g^(-1)([1,4]))1')
// : で書いた添字
check(R`\sum_{x:\,x^2=4}x`, '@sumset(x;x∈ℝ,x^(2)=4)x')
check(R`\sum_{x:g(x)=y}1`, '@sumset(x;x∈ℝ,g(x)=y)1')
check(R`\sum_{(x,y):\,F(x,y)=(3,4)}1`, '@sumset((x,y);(x,y)∈ℝ×ℝ,F(x,y)=(3,4))1')
check(R`\sum_{d:\,d\mid12}d`, '@sumset(d;d∣12)d')
check(R`\sum_{z:\,z^3=8}1`, '@sumset(z;z^(3)=8)1')
check(R`|A/\sim|=|f(A)|`, 'abs(A/∼)=abs(f(A))')
// e^x の e は番号でない
check(R`\sum_{x\in\mathbb{R},e^x=2}x`, '@sumset(x;x∈ℝ,e^(x)=2)x')
check(R`\sum_{x\in\mathbb{R},\sin x=0}1`, '@sumset(x;x∈ℝ,sinx=0)1')
check(R`\sum_{x\in[0,3],\ln x=1}1`, '@sumset(x;x∈[0,3],lnx=1)1')
// 今までの読みのまま
check(R`\sum_{i<j,i,j\in S}1`, '@sumset((i,j);i<j,i∈S,j∈S)1')
check(R`\sum_{a^2+b^2=n}1`, '@sumset((a,b);a^(2)+b^(2)=n)1')
check(R`\sum_{a+b=n,a,b\ge0}ab`, '@sumset((a,b);a+b=n,a>=0,b>=0)ab')
check(R`\sum_{x\in X}x`, '@sumset(x;x∈X)x')
check(R`\sum_{d\mid12}d`, '@sumset(d;d∣12)d')
// 新しい行の、1 要素の集合の像・逆像
const set = (latex: string, want: string) => {
  const got = read(latexToSetText, latex)
  if (got !== want) throw new Error(`${latex}: ${got} → expected ${want}`)
}
set(R`f^{-1}(f(\{1\}))=\{-1,1\}`, 'f^(-1)(f(⦃1⦄))=⦃-1,1⦄')
set(R`f^{-1}(f(\{1\}))=\{1\}`, 'f^(-1)(f(⦃1⦄))=⦃1⦄')
set(R`f(f^{-1}(\{-1,2\}))=\{2\}`, 'f(f^(-1)(⦃-1,2⦄))=⦃2⦄')
set(R`f^{-1}(f(\{1\}))`, 'f^(-1)(f(⦃1⦄))')
set(R`f(\{a\})`, 'f(@fracpart(a))')
console.log('OK 像の 1 点に来る元の上の和の添字')
