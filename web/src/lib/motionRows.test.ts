// 微分の入った等式の、条件の行の受け渡し（views/motionRows.ts）
import { rowText, withLineMark } from './views/lineMark.ts'
import { motionRowsFor } from './views/motionRows.ts'
import { premiseRowsFor } from './views/premiseRows.ts'

const R = String.raw
/** 新しく打った行の文 */
const text = (r: string) => rowText(r, withLineMark(undefined, '', r))
for (const [rows, want] of [
  [[R`E=\frac12m\dot x^2+\frac12kx^2`, R`m\ddot x=-kx`, R`\frac{dE}{dt}=0`], '0,1'],
  [[R`E=\frac12mv^2+mgh`, R`v=h'`, R`h''=-g`, R`\frac{dE}{dt}=0`], '0,1,2'],
  [[R`y'=ky`, R`(ye^{-kx})'=0`], '0'],
  [[R`x=r\cos\theta`, R`y=r\sin\theta`, R`u_r=u_x\cos\theta+u_y\sin\theta`], '0,1'],
  [[R`H=\frac{p^2}{2m}+V(q)`, R`\dot q=\frac{\partial H}{\partial p}`, R`\dot p=-\frac{\partial H}{\partial q}`, R`\frac{dH}{dt}=0`], '0,1,2'],
  [[R`\{f,g\}=\frac{\partial f}{\partial q}\frac{\partial g}{\partial p}-\frac{\partial f}{\partial p}\frac{\partial g}{\partial q}`, R`\{q,p\}=1`], '0'],
  [[R`\nabla\cdot\mathbf E=0`, R`\nabla\times\mathbf E=-\frac{\partial\mathbf B}{\partial t}`, R`\nabla\times(\nabla\times\mathbf E)=-\Delta\mathbf E`], '0,1'],
  [[R`C=\partial D`, R`\oint_CP\,dx+Q\,dy=\iint_D(Q_x-P_y)\,dxdy`], '0'],
  [[R`\nabla\cdot\mathbf B=0`, R`\iint_{\partial V}\mathbf B\cdot d\mathbf S=0`], '0'],
  // 微分方程式を並べた系は、どちらも図の行
  [[R`x'=y`, R`y'=-x`], ''],
  [[R`y'=ky`, R`y'=-2y`], ''],
  // 関係の無い行
  [[R`h''=-g`, R`\frac{dE}{dt}=0`], ''],
  [[R`y'=ky`, R`x^2+y^2=1`], ''],
  [[R`x=r\cos\theta`, R`r=2`], ''],
] as [string[], string][]) {
  const texts = rows.map(text)
  const got = motionRowsFor(texts, rows.length - 1).join(',')
  if (got !== want) throw new Error(`${rows.join(' ; ')}: ${got} → ${want}\n${texts.join('\n')}`)
}
// 前提の行の口から渡る
const through = premiseRowsFor([R`y'=ky`, R`(ye^{-kx})'=0`].map(text), 1, new Set()).join(',')
if (through !== '0') throw new Error(`口: ${through}`)
console.log('motionRows: ok')
