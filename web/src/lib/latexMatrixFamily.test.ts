// 大きさが文字 n の行列の書き方（文書 37 の LN2）: LaTeX → 計算エンジンの文。計算エンジンの側は core/tests/matrix_families.rs
import { latexToSetText, latexToText } from './latex.ts'
import { SAMPLES } from './samples/views/matrixFamily.ts'

const R = String.raw
function check(name: string, actual: unknown, expected: unknown) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) throw new Error(`${name}: ${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
}
const plain = (s: string) => s.replace(/\s+/g, '')

for (const [latex, want] of [
  [R`K_n=(\max(i,j))_{i,j=1}^n`, 'K_(n)=@matrixof(i,1,n;j,1,n)(max(i,j))'],
  [R`K_n=[\max(i,j)]_{1\le i,j\le n}`, 'K_(n)=@matrixof(i,1,n;j,1,n)(max(i,j))'],
  [R`Z_m=(p+q)_{p,q=0}^{m-1}`, 'Z_(m)=@matrixof(p,0,m-1;q,0,m-1)(p+q)'],
  [R`B_{m,n}=(i+j)_{1\le i\le m,1\le j\le n}`, 'B_(m,n)=@matrixof(i,1,m;j,1,n)(i+j)'],
  [R`C_n=(c_{(j-i)\bmod n})_{i,j=1}^n`, 'C_(n)=@matrixof(i,1,n;j,1,n)(c_((j-i)%%n))'],
  [R`\det K_n=(-1)^{n-1}n`, '@detK_(n)=(-1)^(n-1)n'],
  [R`\forall n\in\mathbb N,\ \det K_n=(-1)^{n-1}n`, '@forall(n∈ℕ)@detK_(n)=(-1)^(n-1)n'],
  [R`\det K_{200}`, '@detK_200'],
  [R`\operatorname{rank}A_n=2,\ n\ge2`, '@rankA_(n)=2,n>=2'],
  [R`T_nT_n^{-1}=I_n`, 'T_(n)T_(n)^(-1)=I_(n)'],
  [R`\left(K_n^2\right)_{2,3}`, '@submat(K_(n)^(2),2,3)'],
]) {
  check(latex, plain(latexToText(latex)), want)
  check(`${latex}（新しい行）`, plain(latexToSetText(latex)), want)
}


// サンプル: 行の全部が変換でき、座標・媒介変数の文字のスライダーが無い
for (const s of Object.values(SAMPLES).flat()) {
  for (const item of s.items) {
    latexToText(item.latex)
    if ('param' in item && item.param) check(`${s.label} のスライダー`, /^[wxyztruv]$/.test(item.param), false)
  }
}
console.log('大きさが文字の行列の書き方のテストに合格しました')
