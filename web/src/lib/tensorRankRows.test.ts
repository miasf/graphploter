// テンソルの階数の行（core の tensors/ranks/）: LaTeX → 計算エンジンの文
import { latexToSetText, latexToText } from './latex.ts'

const R = String.raw
const plain = (s: string) => s.replace(/\s+/g, '')
function check(name: string, actual: unknown, expected: unknown) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) throw new Error(`${name}: ${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
}

for (const [latex, want] of [
  [R`\operatorname{rank}(T)`, '@rank(T)'],
  [R`\operatorname{rank}_{\mathbb R}(T)`, '{rankreal}(T)'],
  [R`\operatorname{rank}_{\mathbb{C}}(T)=2`, '{rankcomplex}(T)=2'],
  [R`\operatorname{rank}_\mathbb{R}\left(S\right)>\operatorname{rank}_\mathbb{C}\left(S\right)`, '{rankreal}(S)>{rankcomplex}(S)'],
  [R`\mathrm{rank}_{\mathbb R}(T)`, '{rankreal}(T)'],
  [R`\underline{\operatorname{rank}}(T)=2`, '{borderrank}(T)=2'],
  [R`\underline{\mathrm{rank}}_{\mathbb C}(T)`, '{borderrankcomplex}(T)'],
  [R`\operatorname{mlrank}(T)=(2,2,2)`, '{mlrank}(T)=(2,2,2)'],
  [R`T_{(1)}`, 'T_((1))'],
  [R`\operatorname{rank}(T_{(2)})`, '@rank(T_((2)))'],
  [R`\operatorname{Det}(T)>0`, '{Det}(T)>0'],
  // 行列の階数・ほかの体の書き方は、今までのまま
  [R`\operatorname{rank}A`, '@rankA'],
  [R`\underline{S}(f,\Delta)`, '{under_S}(f,{Delta})'],
]) {
  check(latex, plain(latexToText(latex)), want)
  check(`${latex}（集合の文）`, plain(latexToSetText(latex)), want)
}

// CP 階数の定義の式 min{ r | T = Σ a_i⊗b_i⊗c_i }
const SUM = R`T=\sum_{i=1}^{r}a_i\otimes b_i\otimes c_i`
for (const [latex, want] of [
  [R`\min\{r\in\mathbb N\mid\exists a_i,b_i,c_i\in\mathbb R^2,\ ${SUM}\}=3`, '{leasttermsreal}(T,(2,2,2),a,b,c)=3'],
  [R`\min\left\{r\in\mathbb{N}\mid\exists a_1,\dots,a_r,b_1,\dots,b_r,c_1,\dots,c_r\in\mathbb{C}^{2},\ ${SUM}\right\}`, '{leasttermscomplex}(T,(2,2,2),a,b,c)'],
  [R`\operatorname{rank}(T)=\min\{r\mid\exists a_i\in\mathbb R^2,\exists b_i\in\mathbb R^3,\exists c_i\in\mathbb R^4,\ ${SUM}\}`, '@rank(T)={leasttermsreal}(T,(2,3,4),a,b,c)'],
  [R`\min\{R:K=\sum_{r=1}^{R}u_r\otimes v_r\otimes w_r\}`, '{leastterms}(K,0,u,v,w)'],
]) {
  check(latex, plain(latexToText(latex)), want)
  check(`${latex}（集合の文）`, plain(latexToSetText(latex)), want)
}
// 同じベクトルを使う和・動く所の足りないもの・上の端が違うものは、階数の定義ではない
for (const latex of [
  R`\min\{r\in\mathbb N\mid\exists a_i\in\mathbb R^2,\ T=\sum_{i=1}^{r}a_i\otimes a_i\otimes a_i\}`,
  R`\min\{r\in\mathbb N\mid\exists a_i,b_i\in\mathbb R^2,\ ${SUM}\}`,
  R`\min\{r\in\mathbb N\mid\exists a_i,b_i,c_i\in\mathbb R^2,\ T=\sum_{i=1}^{n}a_i\otimes b_i\otimes c_i\}`,
]) {
  let text = ''
  try { text = latexToText(latex) } catch { /* 今までどおり読めない */ }
  if (text.includes('leastterms')) throw new Error(`${latex}: 階数の定義と読んだ`)
}
// 集合だけの min は、今までのまま
check('min', plain(latexToText(R`\min\{1,2,3\}`)).includes('leastterms'), false)
