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
  // 太字の量を決める行だけの一覧
  [[R`\mathbf F=\nabla f`, R`\nabla\times\mathbf F=0`], '0'],
  [[R`\mathbf F=q\mathbf v\times\mathbf B`, R`\mathbf F\cdot\mathbf v=0`], '0'],
  [[R`r=\sqrt{x^2+y^2}`, R`\Delta r=0`], '0'],
  [[R`\Delta u=0`, R`\iint_{\partial V}\frac{\partial u}{\partial n}dS=0`], '0'],
  // 微分の無い関係と、2 つ目の E=… の行
  [[R`v=v_0+at`, R`x=v_0t+\frac12at^2`, R`v^2-v_0^2=2ax`], '0,1'],
  [[R`E=\hbar\omega`, R`p=\hbar k`, R`\omega=\frac{\hbar k^2}{2m}`, R`E=\frac{p^2}{2m}`], '0,1,2'],
  [[R`V=-\frac{GMm}{r}`, R`F=-\frac{dV}{dr}`, R`F=-\frac{GMm}{r^2}`], '0,1'],
  // 定数・長さの関係
  [[R`y=e^{\lambda x}`, R`\lambda^2+a\lambda+b=0`, R`y''+ay'+by=0`], '0,1'],
  [[R`|\mathbf{u}|=1`, R`\mathbf{u}\cdot\dot{\mathbf{u}}=0`], '0'],
  // 系から出る、もっと高い階の式
  [[R`x'=y`, R`y'=-x`, R`x''=-x`], '0,1'],
  [[R`u_t+cu_x=0`, R`u_{tt}=c^2u_{xx}`], '0'],
  [[R`y(x)=\int_0^x\sin(x-s)f(s)ds`, R`y(0)=0`], '0'],
  // 系と初めの条件を並べた図の行には、グラフの行を渡さない
  [[R`y=2x`, R`x'=-x+y,y'=-y`], ''],
  [[R`y=x`, R`y=x^2`], ''],
  // グラフの行 y=x^2 の y は、場の式の y ではない
  [[R`y=x^2`, R`\nabla\cdot(xy,y)=y+1`], ''],
  [[R`y=x^2`, R`x^2+y^2=1`], ''],
  [[R`x=\cos t`, R`y=\sin t`, R`x^2+y^2=1`], ''],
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
