// ほかの行の y の導関数に、どの行を渡すか（views/curveRows.ts）
import { latexToSetText, latexToText } from './latex.ts'
import { curveRowsFor, graphsOfDefinitions, isCurveRow, readsCurve, writtenAsFunction } from './views/curveRows.ts'

const R = String.raw
let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${name}: ${JSON.stringify(got)} ≠ ${JSON.stringify(want)}`)
}

for (const latex of [R`y=x^3`, R`y=xe^x`, R`y=\tan x`, R`x=y^2`, R`z=x^2y`, R`x^2+y^2=25`, R`y=\sin t`, R`xy=1`]) check(latex, isCurveRow(latexToText(latex)), true)
for (const latex of [R`f\left(x\right)=x^3`, R`f\left(x,y\right)=xy`, R`y'=3x^2`, R`y<x`, R`a=2`, R`x^2+y^2+z^2=1`, R`\frac{dy}{dx}=y`, R`x^2+y^2`, R`P=(1,2)`]) check(latex, isCurveRow(latexToText(latex)), false)
for (const latex of [
  R`\frac{dy}{dx}`,
  R`\left.\frac{dy}{dx}\right|_{x=2}`,
  R`\left.\frac{dy}{dx}\right|_{x=2}=12`,
  R`\left.\frac{dy}{dx}\right|_{(x,y)=(3,4)}=-\frac34`,
  R`\left.\frac{dy}{dx}\right|_{(3,4)}`,
  R`y'`,
  R`y''`,
  R`y'\left(2\right)`,
  R`y'(2)=12`,
  R`\frac{d^2y}{dx^2}`,
  R`\frac{\partial z}{\partial x}`,
  R`\frac{\partial^2z}{\partial x\partial y}`,
])
  check(latex, readsCurve(latexToText(latex)), true)
for (const latex of [R`y'=3x^2`, R`\frac{dy}{dx}=3x^2`, R`y'+y=0`, R`y''\left(x\right)=-y`, R`f'\left(2\right)`, R`\frac{df}{dx}`, R`y=f'\left(x\right)`, R`y=x^3`, R`\frac{d}{dx}\left(x^2y\right)`])
  check(latex, readsCurve(latexToText(latex)), false)

const pick = (rows: string[], at: number) => curveRowsFor(rows.map((l) => latexToText(l)), at)
const D = R`\frac{dy}{dx}`
check('最も近い上', pick([R`y=x^2`, R`y=x^3`, D, R`y=x^4`], 2), [1])
check('上に無ければ下', pick([D, R`y=x^4`, R`y=x`], 0), [1])
check('動く点', pick([R`x=\cos t`, R`y=\sin t`, D], 2), [1, 0])
check('曲面', pick([R`z=x^2y`, R`y=x^3`, R`\frac{\partial z}{\partial x}`, D], 2), [0])
check('曲線', pick([R`z=x^2y`, R`y=x^3`, R`\frac{\partial z}{\partial x}`, D], 3), [1])
check('微分方程式の条件', pick([R`y'=y`, R`y=x^3`, R`y'(0)=1`], 2), [])
check('微分方程式には y=g(x) だけ', pick([R`y=e^{2x}`, R`x^2+y^2=1`, R`y'=2y`], 2), [0])
const written = (l: string) => writtenAsFunction(l, latexToSetText(l)!)
check('関数の形で書いた行', [written(R`y(x)=e^{2x}`) !== null, written(R`y\left(x\right)=x^2`), written(R`y=x^2`), written(R`y(t)=t^2`)], [true, 'y(x)=x^(2)', null, null])
check('曲線が無い', pick([R`f(x)=x^2`, D], 1), [])

// グラフの行の関数の値
for (const [rows, at, want] of [
  [[R`y=x^2`, R`y(3)=9`], 1, [0]],
  [[R`y=x^2`, R`\int_0^1y(x)\,dx=\frac13`], 1, [0]],
  [[R`y=x^2`, R`\forall x\in\mathbb R\ y(-x)=y(x)`], 1, [0]],
  [[R`z=x^2+y^2`, R`z(1,2)=5`], 1, [0]],
  [[R`y(x)=x^2`, R`y(3)=9`], 1, [0]],
  [[R`y(x)=x^2`, R`y'(1)=2`], 1, [0]],
  [[R`z(x,y)=x^2+y^2`, R`z(1,2)=5`], 1, [0]],
  [[R`y=x^2`, R`y=x^3`, R`y(3)=9`], 2, []],
  [[R`y'=y`, R`y=e^x`, R`y(0)=1`], 2, []],
  [[R`y=x^2`, R`y(x+1)=3`], 1, []],
  [[R`y=x^2`, R`y(1-y)=0`], 1, []],
  // 引数を略した y
  [[R`y=x^2`, R`\int_0^1y\,dx=\frac13`], 1, [0]],
  [[R`y=x^2`, R`V=\pi\int_0^1y^2\,dx`], 1, [0]],
  [[R`y=x^2`, R`\frac{\int_0^1xy\,dx}{\int_0^1y\,dx}`], 1, [0]],
  // 積分の外の y・y での積分は座標
  [[R`y=x^2`, R`y=\int_0^1xy\,dx`], 1, []],
  [[R`y=x^2`, R`\int_0^1\int_0^xy\,dy\,dx`], 1, []],
  [[R`y=x^2`, R`x=\int_0^1y\,dx`], 1, []],
  [[R`y=x^2`, R`y=x^3`, R`\int_0^1y\,dx`], 2, []],
  // 座標を式で決めた行の下の関数行列式
  [[R`x=r\cos\theta`, R`y=r\sin\theta`, R`\forall r,\theta\ \frac{\partial(x,y)}{\partial(r,\theta)}=r`], 2, [0, 1]],
  [[R`x=r\cos\theta`, R`y=r\sin\theta`, R`\frac{\partial x}{\partial r}=\cos\theta`], 2, [0]],
  [[R`x=r\cos\theta`, R`x=r\sin\theta`, R`\frac{\partial x}{\partial r}=\cos\theta`], 2, []],
  [[R`x=1`, R`y=x^2`, R`\frac{\partial(x,y)}{\partial(r,\theta)}=r`], 2, []],
] as [string[], number, number[]][])
  check(rows.join(' ; '), pick(rows, at), want)

// 使う定義の中の y
const texts = (rows: string[]) => rows.map((l) => latexToText(l))
for (const [rows, defs, want] of [
  [[R`y=x^2`, R`V=\pi\int_0^1y^2\,dx`, R`V-1=0`], [R`V=\pi\int_0^1y^2\,dx`], [0]],
  [[R`y=x^2`, R`a=y(3)`, R`a+1`], [R`a=y(3)`], [0]],
  [[R`y=x^2`, R`a=3`, R`a+1`], [R`a=3`], []],
  [[R`y=x^2`, R`y=x^3`, R`a=y(3)`], [R`a=y(3)`], []],
  [[R`y'=y`, R`y=e^x`, R`a=y(3)`], [R`a=y(3)`], []],
] as [string[], string[], number[]][])
  check(`定義 ${defs.join(' ; ')}`, graphsOfDefinitions(texts(rows), texts(defs)), want)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('curveRows: すべて成功')
