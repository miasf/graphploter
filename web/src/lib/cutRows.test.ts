// 閉路の置換・値の決まった文字の集合の行に渡す行（lib/views/cutRows.ts）。実行: npm test
import { latexToSetText } from './latex.ts'
import { complexRowsFor, isComplexRow, mayReach } from './views/complexRows.ts'

let failed = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failed++
  console.error(`× ${name}\n   結果 ${JSON.stringify(got)}\n   期待 ${JSON.stringify(want)}`)
}
const R = String.raw
const read = (rows: string[]) => rows.map((r) => latexToSetText(r))
const to = (at: number, ...rows: string[]) => complexRowsFor(read(rows), at)

const LOOPS = [R`w^3-3w=z`, R`\gamma_1(t)=2-2e^{it}`, R`\gamma_2(t)=-2+2e^{it}`, R`0\le t\le2\pi`]
check('置換の行', to(4, ...LOOPS, R`\operatorname{Mon}(\gamma_1,\gamma_2)`), [0, 1, 2, 3])
check('σ の等式', to(4, ...LOOPS, R`\sigma_{\gamma_1}\sigma_{\gamma_2}=\sigma_{\gamma_2}\sigma_{\gamma_1}`), [0, 1, 2, 3])
check('置換に付けた名前', to(5, ...LOOPS, R`\sigma_1=\sigma_{\gamma_1}`, R`|\langle\sigma_1,(1\ 2)\rangle|=6`), [0, 1, 2, 3, 4])
check('準同型の宣言', to(5, ...LOOPS, R`\rho:\pi_1(\mathbb C\setminus\{-2,2\},0)\to S_3`, R`\rho(\gamma_1)=(1\ 3)`), [0, 1, 2, 3, 4])
check('置換を使わない行', to(4, ...LOOPS, R`y=x^2`), [])
check('関係の行には渡さない', to(0, ...LOOPS, R`\operatorname{Mon}(\gamma_1)`), [])

check('値の行は上でも', to(1, R`w=1+i`, R`\{z\in\mathbb C\mid z^2=w\}`), [0])
check('値の行は下でも', to(0, R`\{z\in\mathbb C\mid z^2=w\}`, R`w=1+i`), [1])
check('平面の式でもある z=4', to(0, R`\{w\in\mathbb C\mid w^2=z\}`, R`z=4`), [1])
check('自分の文字の値は渡さない', to(0, R`\{z\in\mathbb C\mid z^2=4\}`, R`z=4`), [])
check('座標の組の集合には渡さない', to(0, R`\{(z,w)\in\mathbb C^2\mid z^2=w\}`, R`z=4`), [])
check('実数の集合には渡さない', to(0, R`\{x\in\mathbb R\mid x^2=z\}`, R`z=4`), [])
check('グラフは値でない', to(0, R`\{w\in\mathbb C\mid w^2=z\}`, R`z=x^2+y^2`), [])

check('スライダーで書いた値', to(0, R`\{z\in\mathbb C\mid e^z=w\}`, R`w=a+bi`), [1])

const TURNED = [R`V=\{(z,w)\in\mathbb C^2\mid z^2+w^2=1\}`, R`P=\{(e^{i\theta}s,e^{i\theta}t)\mid s,t\in\mathbb R\}`, R`\theta=\frac\pi2`]
check('θ の値の行', to(3, ...TURNED, R`V\cap P=\emptyset`), [2])
check('θ を使わない一覧', to(2, TURNED[0], TURNED[2], R`V\cap V`), [])

const LIFT = [R`\gamma(t)=e^{it}`, R`W(t)^2=\gamma(t)`, R`W(0)=1`]
check('続けた根の値', to(3, ...LIFT, R`W(2\pi)=-1`), [1, 2])
check('続けた根の方程式', to(1, ...LIFT, R`W(2\pi)=-1`), [0, 2, 3])
check('関数の 2 乗の行ではない', to(2, R`f(x)=x^2`, R`g(x)=f(x)^2`, R`f(3)=9`), [])

// 変わったら、使う行を計算し直す
const rows = read([R`\{w\in\mathbb C\mid w^2=z\}`, R`z=4`])
check('値の行は読み方を決める', [isComplexRow(rows[1]), mayReach(rows, rows[1])], [true, true])
check('関わる行の無い一覧では調べない', mayReach(read([R`y=x^2`, R`z=4`]), 'z=4'), false)

if (failed) throw Error(`${failed} 件落ちました`)
console.log('cutRows: 全部通過')
