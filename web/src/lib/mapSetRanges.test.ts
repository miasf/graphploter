// 量化の範囲に書いた、写像・行列の核と像 \forall a\in\ker f・\exists y\in\operatorname{im}A（latex.ts の mapSet）
import { latexToSetText } from './latex.ts'

const raw = String.raw
let failures = 0
function check(latex: string, want: string) {
  const got = latexToSetText(latex)
  if (got.replace(/\s+/g, '') === want.replace(/\s+/g, '')) return
  failures++
  console.error(`NG  ${latex}\n    結果: ${got}\n    期待: ${want}`)
}

check(raw`\forall a\in\ker f,\ 2a=0`, '@forall(a∈@ker f)2a=0')
check(raw`\forall v\in\ker\left(A-2I\right)\ Av=2v`, '@forall(v∈@ker (A-2I))Av=2v')
check(raw`\forall u,v\in\ker A\ u+v\in\ker A`, '@forall(u∈@ker A)@forall(v∈@ker A)u+v∈@ker A')
check(raw`\exists y\in\operatorname{im}f\ y\ne0`, '@exists(y∈Im f)y≠0')
check(raw`\forall y\in\mathrm{Im}(f)\ \exists x\in\mathbb Z\ f(x)=y`, '@forall(y∈Im (f))@exists(x∈ℤ)f(x)=y')
check(raw`\forall a\in\ker f\cap\ker g\ a=0`, '@forall(a∈@ker f∩@ker g)a=0')

if (failures > 0) throw new Error(`失敗 ${failures} 件`)
console.log('mapSetRanges: すべて成功')
