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
