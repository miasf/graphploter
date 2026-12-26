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
