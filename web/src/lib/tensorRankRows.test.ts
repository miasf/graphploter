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
