// 外積代数の行（文書 40）: LaTeX → 計算エンジンの文と、ほかの行から使う行の名前
import { latexToSetText, latexToText } from './latex.ts'
import { exteriorNames } from './exteriorRows.ts'

const R = String.raw
function check(name: string, actual: unknown, expected: unknown) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) throw new Error(`${name}: ${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
}
const plain = (s: string) => s.replace(/\s+/g, '')

for (const [latex, want] of [
  [R`I=\left\langle v\otimes v\mid v\in V\right\rangle`, 'I={ideal}(v⊗v∣v∈V)'],
  [R`I=\langle u\otimes v-v\otimes u\mid u,v\in V\rangle`, 'I={ideal}(u⊗v-v⊗u∣u,v∈V)'],
  [R`\Lambda(V)=T(V)/\langle v\otimes v\mid v\in V\rangle`, '{Lambda}(V)=T(V)/{ideal}(v⊗v∣v∈V)'],
  [R`E=K\langle e_1,e_2\rangle/(e_i^2,\ e_ie_j+e_je_i)`, 'E={freealgebra}(e_1,e_2)/{ideal}(e_(i)^(2),e_(i)e_(j)+e_(j)e_(i))'],
  [R`T(V)=\bigoplus_{r\ge0}V^{\otimes r}`, 'T(V)=@bigoplus(r,0,∞)V^(⊗r)'],
  [R`D=\{a\mid\forall z\in\Lambda^nV,\ (\Lambda^nT)z=az\}`, 'D=⦃a∣@forall(z∈{Lambda}^(n)V)({Lambda}^(n)T)z=az⦄'],
  [R`\Lambda^2T=5\,\mathrm{id}_{\Lambda^2V}`, '{Lambda}^(2)T=5{id}'],
  [R`\bigwedge V^*=\bigoplus_{k=0}^{m}\bigwedge^kV^*`, '{Lambda}V^(∗)=@bigoplus(k,0,m)@wedgepow(k)V^(∗)'],
  // 今までの読みは変わらない
  [R`\left\langle u,v\right\rangle`, '@dot(u,v)'],
  [R`\bigwedge_{i=1}^{3}A_i`, '@bigcap(i;1<=i<=3)A_(i)'],
  [R`\bigoplus_{i=1}^{3}A_i`, '@bigoplus(i,1,3)A_(i)'],
  [R`\forall a\in\left[0,1\right],\ x<a`, '@forall(a,0,1)x<a'],
] as const) {
  check(latex, plain(latexToText(latex)), want)
  check(`${latex}（新しい行）`, plain(latexToSetText(latex)), want)
}

const names = (rows: string[], taken: string[] = []) => exteriorNames(rows.map((r) => latexToText(r)), new Set(taken))
check('倍率の行', names([R`T(x)=Ax`, R`T(e_1)\wedge T(e_2)=D(T)\,e_1\wedge e_2`, R`D(T)=ad-bc`], ['A']), [null, 'D', null])
check('行列の倍率', names([R`Ae_1\wedge Ae_2\wedge Ae_3=V(A)\,e_1\wedge e_2\wedge e_3`], ['A']), ['V'])
check('2 行目からは等式', names([R`Ae_1\wedge Ae_2=D(A)\,e_1\wedge e_2`, R`Ae_2\wedge Ae_1=-D(A)\,e_1\wedge e_2`], ['A']), ['D', null])
check('交代な写像の確かめ', names([R`\overline f(u\wedge v)=f(u,v)`]), [null])
check('ふつうの関数', names([R`D(a)=2a`, R`T(e_1)\wedge T(e_2)=D(T)\,e_1\wedge e_2`]), [null, null])
check('行き先', names([R`T(e_1)=3e_1+e_2`, R`T(e_2)=e_1+2e_2`]), ['T', 'T'])
check('誘導する写像', names([R`g(u\wedge v)=f(u,v)`]), ['g'])
check('積の決まり', names([R`e_i^2=0`, R`e_ie_j=-e_je_i`]), ['e', 'e'])
check('元と空間', names([R`\xi=2e_1\wedge e_3-e_2\wedge e_5`, R`V=\mathbb F_2^3`, R`I=\langle v\otimes v\mid v\in V\rangle`, R`E=T(V)/I`]), ['xi', 'V', 'I', 'E'])
check('ちがう行', names([R`p\wedge q`, R`x>0\wedge y>0`, R`u\wedge v=5`, R`e_1\wedge e_2=-e_2\wedge e_1`, R`y=e^x`, R`\xi\wedge\xi=0`]), [null, null, null, null, null, null])
