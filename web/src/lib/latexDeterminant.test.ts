// 行列式の定義式の書き方（文書 35 の DT1）: LaTeX → 計算エンジンの文
import { latexToSetText, latexToText } from './latex.ts'
import { viewDefinitionName } from './views/viewNames.ts'
import { hasTerms } from './views/permutationRow.ts'

const R = String.raw
function check(name: string, actual: unknown, expected: unknown) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) throw new Error(`${name}: ${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
}
const plain = (s: string) => s.replace(/\s+/g, '')

for (const [latex, want] of [
  // 成分で決めた行列: 括弧の形・番号の範囲の書き方
  [R`V=\left(x_i^{j-1}\right)_{1\le i,j\le n}`, 'V=@matrixof(i,1,n;j,1,n)(x_(i)^(j-1))'],
  [R`V=(x_i^{j-1})_{1\le i,j\le 4}`, 'V=@matrixof(i,1,4;j,1,4)(x_(i)^(j-1))'],
  [R`\det\left(\frac{1}{i+j-1}\right)_{i,j=1}^{n}`, '@det@matrixof(i,1,n;j,1,n)(((1)/(i+j-1)))'],
  [R`\left[\min\left(i,j\right)\right]_{i,j=1}^{3}`, '@matrixof(i,1,3;j,1,3)(min(i,j))'],
  // 大きさだけを添えた書き方
  [R`A=(a_{ij})_{2\times 3}`, 'A=@matrixof(i,1,2;j,1,3)(a_(ij))'],
  [R`A=\left(a_{kl}\right)_{m\times n}`, 'A=@matrixof(k,1,m;l,1,n)(a_(kl))'],
  [R`[i+j]_{2\times 2}`, '@matrixof(i,1,2;j,1,2)(i+j)'],
  [R`[a_{kl}]_{1\le k\le 2,1\le l\le 3}`, '@matrixof(k,1,2;l,1,3)(a_(kl))'],
  [R`(a_{mn})_{0\le m,n<3}`, '@matrixof(m,0,3-1;n,0,3-1)(a_(mn))'],
  // 範囲の無い Σ・帽子の番号
  [R`\sum_{i,j,k}\varepsilon_{ijk}a_{1i}a_{2j}a_{3k}`, '@sumset((i,j,k);⊤){varepsilon}_(ijk)a_(1i)a_(2j)a_(3k)'],
  [R`A_{\hat{1}\hat{j}}`, 'A_({hat_1}{hat_j})'],
  [R`\det A_{\hat i,\hat 2}`, '@detA_({hat_i},{hat_2})'],
  // もう読めていた形（計算エンジンが読む）
  [R`\sum_{\sigma\in S_n}\operatorname{sgn}\left(\sigma\right)\prod_{i=1}^{n}a_{i\sigma\left(i\right)}`, '@sumset(sigma;sigma∈S_(n))sign(sigma)@prod(i,1,n)a_(isigma(i))'],
  [R`\sigma=\left(1\ 2\ 3\right)`, 'sigma=(123)'],
]) {
  check(latex, plain(latexToText(latex)), want)
  check(`${latex}（新しい行）`, plain(latexToSetText(latex)), want)
}
// 巡回の書き方の空白は残る（(1 2 3) と 123 は別のもの）
check('空白', latexToText(R`\sigma=\left(1\ 2\ 3\right)`).includes('1 2 3'), true)

// 今までの読みは変わらない
for (const [latex, want] of [
  [R`\left[x^2\right]_{0}^{1}`, '@evaldiff(x^(2),0,1)'],
  [R`\left[x^2\right]_{x=0}^{1}`, '@evaldiff(x^(2),0,1,x)'],
  [R`\left(n\right)_{3}`, '@falling(n,3)'],
  [R`\left(a;q\right)_{n}`, '@qpoch(a,q,n)'],
  [R`\left[a\right]_{\sim}`, '@class(a,∼)'],
  [R`\hat{x}`, '{hat_x}'],
  [R`\prod_p\left(1-p^{-2}\right)`, '@prodset(p;⊤)(1-p^(-2))'],
]) check(latex, plain(latexToText(latex)), want)
// 座標の文字は、番号と読まない
for (const latex of [R`\left(xy\right)_{1\le x,y\le 2}`, R`\left(a_{ij}\right)_{1\le i,i\le 2}`, R`(x_{xy})_{2\times2}`, R`(a+b)_{2\times2}`]) {
  let text = ''
  try {
    text = latexToText(latex)
  } catch {
    text = '誤り'
  }
  check(latex, text.includes('@matrixof'), false)
}

// 隠したまま開いた行の名前
for (const [latex, want] of [
  [R`\sigma=\begin{pmatrix}1&2&3\\2&1&3\end{pmatrix}`, 'sigma'],
  [R`\tau=\left(1\ 2\right)\left(3\ 4\right)`, 'tau'],
  [R`\rho=\sigma\circ\tau`, 'rho'],
  [R`\sigma=0.5`, null],
  [R`\sigma=\left(2\right)`, null],
] as const) check(`名前 ${latex}`, viewDefinitionName(latexToText(latex)), want)

// ⚙「サラスの線」は、3 次の和の行だけ
const scene = (n: number, feature = 'permutation') => ({ scene: { feature, frames: { times: Array.from({ length: n }, (_, k) => k + 1) } } }) as unknown as Parameters<typeof hasTerms>[0]
check('3 次', [hasTerms(scene(6), 3), hasTerms(scene(24), 3), hasTerms(scene(6, 'chain'), 3), hasTerms({ scene: null } as unknown as Parameters<typeof hasTerms>[0], 3)], [true, false, false, false])
console.log('行列式の定義式の書き方のテストに合格しました')
