// 測度・ノルム・積分の行に渡す前提の行（views/analysisPremises.ts）。実行: node --experimental-strip-types src/lib/analysisPremises.test.ts

import { analysisPremisesFor } from './views/analysisPremises.ts'
import { latexToText } from './latex.ts'

let failures = 0
const check = (rows: string[], want: number[]) => {
  const got = analysisPremisesFor(rows.map((r) => latexToText(r)), rows.length - 1)
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.error(`NG  ${rows.join(' ; ')}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}

const r = String.raw
check([r`\mu(A)=3`, r`\mu(B)=5`, r`A\cap B=\emptyset`, r`\mu(A\cup B)=8`], [0, 1, 2])
check([r`\mu(X)=1`, r`y=x^2`, r`\mu(A^c)=1-\mu(A)`], [0])
check([r`\|u\|=3`, r`\|v\|=4`, r`\langle u,v\rangle=0`, r`\|u+v\|=5`], [0, 1, 2])
check([r`\|\vec a\|=2`, r`\vec a\cdot\vec b=0`, r`\|\vec a+\vec b\|=\sqrt{13}`], [0, 1])
check([r`x=(1,2)`, r`\|x\|=\sqrt5`], [0])
check([r`\|u\|=\|v\|=1`, r`\|u+v\|\le2`], [0])
check([r`\|u\|=\|v\|`, r`\langle u+v,u-v\rangle=0`], [0])
check([r`\|f\|_2=1`, r`\|g\|_2=1`, r`\|fg\|_1\le1`], [0, 1])
check([r`\int_0^1f(x)dx=2`, r`\int_0^13f(x)dx=6`], [0])
// 下の行・関わりの無い行は渡さない
check([r`\mu(A)=3`, r`y=x^2`], [])
check([r`x=(1,2)`, r`\mu(A)=3`], [])

if (failures > 0) throw new Error(`${failures} 個のテストが失敗`)
console.log('ok analysisPremises')
