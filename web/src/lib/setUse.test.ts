import { intervalFamilies, pairName, usedAsSet } from './views/setUse.ts'

const raw = String.raw
let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.error(`✗ ${name}\n  ${JSON.stringify(got)}\n  ${JSON.stringify(want)}`)
}

check('名前', [raw`A=(0,1)`, raw`B_{1}=\left(2,3\right)`, raw`\mathrm{K}=(0,1)`, raw`(0,1)`, raw`f(x)=(0,1)`].map(pairName), ['A', 'B_1', 'K', null, null])

// 集合としてしか読めない所
for (const row of [
  raw`\{x\in A\mid x^2<\frac{1}{2}\}`,
  raw`\forall a\in A\left(a<2\right)`,
  raw`\left(r-1,r+1\right)\cap A\ne\emptyset`,
  raw`A\setminus\left\{\frac12\right\}`,
  raw`\mathbb{R}\setminus A`,
  raw`[0,1]\supseteq A`,
  raw`\operatorname{cl}A`,
  raw`\operatorname{cl}\left(A\right)`,
  raw`\operatorname{ub}(A)`,
  raw`\sup A`,
  raw`\partial A`,
  raw`\lambda\left(A\right)`,
  raw`A^{c}`,
  raw`y=\mathbf{1}_{A}(x)`,
  raw`\int_A x^2\,dx`,
  raw`\operatorname{dist}(-2.5,A)`,
  raw`\operatorname{argmin}_{x\in A}f(x)`,
])
  check(row, usedAsSet('A', ['x+1', row]), true)

// 点としての計算・どちらとも言えない所は、点のまま
for (const row of [
  raw`A+B`,
  raw`\left|P-A\right|=1`,
  raw`A\in S`,
  raw`\operatorname{mid}(A,B)`,
  raw`\operatorname{dist}(P,A)`,
  raw`f(A)`,
  raw`\{P\mid P\cdot A=0\}`,
  raw`A_{1}\cup B`,
  raw`\int_0^1 A\,dt`,
])
  check(row, usedAsSet('A', [row]), false)
check('両方に使えば点のまま', usedAsSet('A', [raw`x\in A`, raw`2A+B`]), false)
check('添字つき', usedAsSet('B_1', [raw`x\in B_1`, raw`x\in B`]), true)
check('別の添字', usedAsSet('B_1', [raw`x\in B_{2}`]), false)

// 族 I_n=(n,n^2)・F(t)=(t,t^2): 集合としてだけ使う行があるとき
const I = raw`I_n=\left(n,n^2\right)`
for (const row of [
  raw`x\in I_2`,
  raw`\forall x\in I_{n+1}\left(x>0\right)`,
  raw`I_2\cup I_3`,
  raw`\bigcup_{n=1}^{3}I_n`,
  raw`\bigcap_n I_n`,
  raw`\int_{I_2}x\,dx`,
  raw`\left|I_2\right|=\lambda\left(I_2\right)`,
  raw`\sup I_2`,
  raw`I_2^c`,
])
  check(row, intervalFamilies([I, raw`|I_2|`, row]), ['I_'])
for (const row of [raw`|I_2|+1`, raw`I_2-I_1`, raw`I_2\in S`, raw`f(I_2)`, raw`\sum_{n=1}^{3}I_n`, raw`x\in J_2`]) check(row, intervalFamilies([I, row]), [])
check('点の計算もあれば点', intervalFamilies([I, raw`x\in I_2`, raw`I_1+I_2`]), [])
check('F(t)', intervalFamilies([raw`F(t)=(t,t^2)`, raw`G(t)=(t,t^2)`, raw`3\in F(2)`]), ['F()'])
check('印の要らない行', intervalFamilies([raw`I_n=[n,n^2]`, raw`p_k=(k,k^2,1)`, raw`x\in I_2`, raw`x\in p_2`]), [])
check('族が無い', intervalFamilies([raw`A=(0,1)`, raw`x\in A`]), [])

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('ok')
