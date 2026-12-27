// 新しい行の、点 1 つの波括弧 \{(0,0,0)\} は集合。まとめの括弧・関数の引数・小数部分は今までどおり
import { latexToSetText } from './latex.ts'

const R = String.raw
for (const [latex, want] of [
  [R`\{(0,0,0)\}=A`, '⦃(0,0,0)⦄=A'],
  [R`\left\{\left(0,0\right)\right\}\neq B`, '⦃(0,0)⦄≠B'],
  [R`\{(1,2)\}\subset A`, '⦃(1,2)⦄⊂A'],
  [R`\{(x+1)(x+2)\}^2=4`, '((x+1)(x+2))^(2)=4'],
  [R`f\{(1,2)\}`, 'f((1,2))'],
  [R`\{2.5\}=0.5`, '@fracpart(2.5) =0.5'],
]) {
  const got = latexToSetText(latex)
  if (got !== want) throw new Error(`${latex}: ${got}（${want} のはず）`)
}
console.log('onePointSet: OK')
