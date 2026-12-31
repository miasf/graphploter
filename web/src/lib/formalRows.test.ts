// 決めていない関数の条件の行を渡す相手（views/formalRows.ts）
import { formalRowsFor } from './views/formalRows.ts'
import { latexToText } from './latex.ts'

const R = String.raw
let failures = 0
const pick = (rows: string[], at: number) => formalRowsFor(rows.map((l) => latexToText(l)), at)
for (const [rows, at, want] of [
  [[R`f''(x)=-f(x)`, R`\frac d{dx}(f(x)^2+f'(x)^2)=0`], 1, [0]],
  [[R`\frac{d^2}{dx^2}f(x)=-f(x)`, R`\frac d{dx}(f(x)^2+f'(x)^2)=0`], 1, [0]],
  [[R`f''(x)=-f(x)`, R`\frac d{dx}(f(x)^2+f'(x)^2)=0`], 0, []],
  [[R`f''(x)=-f(x)`, R`f(x)=\sin x`, R`\frac d{dx}(f(x)^2+f'(x)^2)=0`], 2, []],
  [[R`f''(x)=-f(x)`, R`(g(x)h(x))'=g'(x)h(x)+g(x)h'(x)`], 1, []],
  [[R`f''(x)=-f(x)`, R`y=x^2`], 1, []],
  [[R`\Delta f=0`, R`\nabla\cdot(f\nabla f)=\nabla f\cdot\nabla f`], 1, [0]],
  [[R`\nabla\cdot\mathbf F=0`, R`\nabla\cdot(f\mathbf F)=\nabla f\cdot\mathbf F`], 1, [0]],
  [[R`f_t=f_{xx}`, R`\frac{\partial}{\partial t}f(x,t)^2=2f(x,t)f_{xx}(x,t)`], 1, [0]],
  [[R`\Delta f=0`, R`\Delta f=0`], 1, []],
] as [string[], number, number[]][]) {
  const got = JSON.stringify(pick(rows, at))
  if (got !== JSON.stringify(want)) {
    failures++
    console.error(`NG  ${rows.join(' ; ')}: ${got} ≠ ${JSON.stringify(want)}`)
  }
}

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('formalRows: すべて成功')
