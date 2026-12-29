// 確率で決めた分布の行の見分け
import { latexToText } from './latex.ts'
import { lawNames } from './lawRows.ts'

const R = String.raw
const names = (rows: string[]) => lawNames(rows.map((r) => latexToText(r)))
function check(name: string, actual: unknown, expected: unknown) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) throw new Error(`${name}: ${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
}
check('並べた確率', names([R`\Pr(X=0)=\Pr(X=2)=\frac13`, R`\Pr(X=1)=\frac13`, R`E[X]=1`]), ['X', 'X', null])
check('宣言のある乱数', names([R`X\sim U\{1,2\}`, R`\Pr(X=1)=\frac12`]), [null, null])
check('範囲の確率', names([R`\Pr(X\le1)=\frac12`, R`\Pr(X=1)`]), [null, null])
check('2 つの乱数の表', names([R`P(X=0,Y=0)=\frac14`, R`P(X=0,Y=1)=\frac34`, R`E[XY]`]), ['X', 'X', null])
check('事象の確率', names([R`P(D)=0.02`, R`P(T\mid D)=0.9`, R`P(T\mid D^c)=0.05`, R`P(D\mid T)`]), ['P', 'P', 'P', null])
check('事象の書き方', names([R`P(A)=P(B)=\frac12`, R`P(A\cup B)=0.7`, R`P(\overline{A}\mid B)=0.4`, R`A\perp B`]), ['P', 'P', 'P', 'P'])
check('1 行だけの P(A) は関数', names([R`P(A)=0.02`, R`P(3)`]), [null, null])
check('集合の事象', names([R`A=\{1,2\}`, R`B=\{2,3\}`, R`P(A)=\frac13`, R`P(A\cap B)=\frac16`]), [null, null, null, null])
check('P を決めた行', names([R`P(E)=\frac{|E|}{6}`, R`P(A)=\frac13`, R`P(B)=\frac16`]), [null, null, null])
check('文字の入った値', names([R`P(A)=p`, R`P(B\mid A)=\frac12`]), ['P', 'P'])
check('1 行に並べた表', names([R`P(X=1)=\frac15,\ P(X=2)=\frac45`, R`E[X]`]), ['X', null])
check('平均・分散だけの乱数', names([R`E[X]=3`, R`V[X]=4`, R`\operatorname{Cov}(X,Y)=1`, R`V[2X+1]`]), ['X', 'X', 'X', null])
check('分布の行があれば確かめる等式', names([R`X\sim N(3,4)`, R`E[X]=3`]), [null, null])
check('標本平均の定義', names([R`X_k\sim N(0,1)`, R`\bar{X}=\frac19\sum_{k=1}^{9}X_k`, R`V[\bar{X}]=\frac19`]), [null, 'X', null])
check('定常分布の π', names([R`\pi=\begin{pmatrix}\frac25&\frac35\end{pmatrix}`, R`\pi=(\frac25,\frac35)`, R`\pi P=\pi`, R`\pi=3`]), ['pi', 'pi', null, null])
