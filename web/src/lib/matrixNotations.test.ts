// 行列・ベクトルの書き方の受け渡し: 交換子 [A,B]=O・転置の A'・点 A(1,2), B(4,6)・平行の条件の行（views/matrixNotations.ts・pointRows.ts）と、
// 範囲を書かない ∃k \vec b=k\vec a の k（vectorMultiples.ts）
import { latexToText } from './latex.ts'
import { premiseRowsFor } from './views/premiseRows.ts'
import { pointNames } from './views/pointRows.ts'

const R = String.raw
let failed = 0
const same = (got: string, want: string, what: string) => {
  if (got !== want) {
    failed++
    console.error(`${what}\n  期待: ${want}\n  実際: ${got}`)
  }
}

for (const [rows, want] of [
  [[R`[A,B]=O`, R`(A+B)^2=A^2+2AB+B^2`], '0'],
  [[R`[A,B]=AB+BA`, R`[A,B]=[B,A]`], '0'],
  [[R`[A,B]=O`, R`[C,D]=O`], ''],
  [[R`A'=-A`, R`\det A=0`], '0'],
  [[R`A'A=E`, R`(\det A)^2=1`], '0'],
  [[R`P=X(X'X)^{-1}X'`, R`P^2=P`], '0'],
  [[R`A'=-A`, R`x'Ax=0`], '0'],
  [[R`P=AA^+`, R`P^2=P`], '0'],
  // 導関数の A'（微分方程式）は、行列の条件ではない
  [[R`A'=-A`, R`B'=A`], '0'],
  // 点
  [[R`A(1,2),B(4,6)`, R`AB=5`], '0'],
  [[R`A(1,2)`, R`B(4,6)`, R`AB=5`], '0,1'],
  [[R`AB=5`, R`A(1,2),B(4,6)`], '1'],
  [[R`A(1,2),B(4,6)`, R`x^2+y^2=1`], ''],
  [[R`A(x,y)=x+y`, R`A(1,2)`, R`AB=5`], ''],
  [[R`R(x,y):\Leftrightarrow3\mid x-y`, R`R(7,1)`, R`PR=5`], '0'],
  [[R`A(1,2),B(4,6)`, R`\vec a=\overrightarrow{AB}`, R`|\vec a|=5`], '0,1'],
  [[R`A=(1,2),\ B=(4,6)`, R`AB=5`], '0'],
  [[R`A(1,2),B(4,6)`, R`\det(A-B)=\det A`], ''],
  // 平行の条件
  [[R`\vec a\parallel\vec b`, R`\exists k\ \vec b=k\vec a`], '0'],
  [[R`\vec a\parallel\vec b`, R`\exists k\ \vec d=k\vec c`], ''],
] as [string[], string][])
  same(premiseRowsFor(rows.map((r) => latexToText(r)), want === '1' ? 0 : rows.length - 1, new Set()).join(','), want, rows.join(' ; '))

for (const [latex, want] of [
  [R`\exists k\ \vec b=k\vec a`, '@exists(k)'],
  [R`\exists m,n\ \vec c=m\vec a+n\vec b`, '@exists(m)@exists(n)'],
  [R`\exists k\in\mathbb Z\ \vec b=k\vec a`, '@exists(k∈ℤ)'],
  [R`\exists k\ n=2k`, '@exists(k∈ℤ)'],
  [R`\vec a\not\parallel\vec b`, '{vec_a}∦{vec_b}'],
]) {
  const text = latexToText(latex).replace(/\s+/g, '')
  same(text.startsWith(want) ? want : text, want, latex)
}

same(String(pointNames('A(1,2), B(4,6)')), 'A,B', '点の名前')
same(String(pointNames('P((1+2)/2,0,-1)')), 'P', '点の名前')
for (const t of ['A(1)', 'P(A,B)', 'A(1,2)=3', 'A=(1,2)', 'f(1,2)', 'A(1,2),', 'A(1,2)B(3,4)', 'A(1,2),A(3,4)']) same(String(pointNames(t)), 'null', t)

if (failed > 0) throw new Error(`matrixNotations: ${failed} 個失敗`)
console.log('matrixNotations: ok')
