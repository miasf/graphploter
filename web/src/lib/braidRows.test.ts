// 根を追う行に渡す行（lib/views/braidRows.ts）。実行: npm test
import { latexToText } from './latex.ts'
import { braidRowsFor } from './views/braidRows.ts'
import { complexRowsFor } from './views/complexRows.ts'

let failed = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failed++
  console.error(`× ${name}\n   結果 ${JSON.stringify(got)}\n   期待 ${JSON.stringify(want)}`)
}
const R = String.raw
const all = (...rows: string[]) => rows.map((_, k) => braidRowsFor(rows.map((r) => latexToText(r)), k))

check('係数の行と範囲の行', all(R`z^4+cz+1=0`, R`c=3e^{it}`, R`0\le t\le2\pi`), [[1, 2], [0, 2], [0, 1]])
check('間の文字をたどる', all(R`z^4+bz+1=0`, R`b=3c`, R`c=e^{it}`, R`t\in[0,2\pi]`)[0], [1, 2, 3])
check('範囲の行が無い', all(R`z^4+cz+1=0`, R`c=3e^{it}`), [[1], [0]])
check('自分の行だけで動く', all(R`z^3-3z+2e^{2\pi it}=0`, R`0\le t\le1`), [[1], [0]])
check('θ', all(R`w^3=e^{i\theta}`, R`0\le\theta\le2\pi`)[0], [1])
const G = [R`z^3-3z+c=0`, R`c=\gamma_1*\gamma_2`, R`\gamma_1(t)=2-2e^{it}`, R`\gamma_2(t)=-2+2e^{it}`, R`0\le t\le2\pi`]
check('2 つの道', all(...G)[0], [1, 2, 3, 4])
check('道の並びの行', all(...G)[1], [0, 2, 3, 4])
check('写像の値', all(R`P(z,t)=0`, R`P(z,t)=z^2-e^{it}`, R`0\le t\le1`)[0], [2])
// 関わらない行
check('円', all(R`x^2+y^2=1`, R`0\le t\le1`), [[], []])
check('円と、使わない範囲', all(R`x^2+y^2=t`, R`0\le t\le1`), [[], []])
check('曲線', all(R`y=x^2`, R`c=3`, R`0\le c\le1`), [[], [], []])
check('実の係数で動かない式', all(R`z^2+c=0`, R`c=3`), [[], []])
check('複素解析の口から渡る', complexRowsFor([R`z^4+cz+1=0`, R`c=3e^{it}`, R`0\le t\le2\pi`].map(latexToText), 0), [1, 2])

if (failed > 0) {
  console.error(`${failed} 件失敗`)
  process.exit(1)
}
console.log('braidRows: 全部通過')
