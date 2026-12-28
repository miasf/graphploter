// 構造定数で決めた積の行の名前（productRows.ts）。式は LaTeX で書き、画面と同じ道で計算エンジンの文に直してから見る
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import assert from 'node:assert/strict'
import { latexToText } from './latex.ts'
import { productNames, productRules } from './productRows.ts'

const R = String.raw
const names = (rows: string[], taken: string[] = []) => productNames(rows.map((l) => latexToText(l)), new Set(taken))

// 積の行・係数の行・元の名前
assert.deepEqual(names([R`e_ie_j=\sum_kC^k_{ij}e_k`, R`C^1_{11}=1,\ C^2_{12}=1`, R`u=2e_1+e_2`, R`v=u+e_1`, R`uv`]), ['e', 'C', 'u', 'v', null])
assert.deepEqual(names([R`e_1e_1=e_1,\ e_1e_2=e_2`, R`e_2e_1=e_2`, R`e_2^2=-e_1`]), ['e', 'e', 'e'])
assert.deepEqual(names([R`C^k_{ij}=\delta_{i+j,k},\ 0\le i,j,k\le2`, R`e_ie_j=\sum_{k=0}^2C^k_{ij}e_k`]), ['C', 'e'])
assert.deepEqual(names([R`E_{ij}E_{kl}=\delta_{jk}E_{il},\ 1\le i,j,k,l\le2`]), ['E'])
assert.deepEqual(names([R`e_ie_j=e_{(i+j)\bmod3},\ 0\le i,j\le2`]), ['e'])
assert.deepEqual(names(['s=-1', 'e^2=s', 'u=1+2e', 'uv'], ['s']), [null, 'e', 'u', null])
assert.deepEqual(names(['s=1', 'a=2', 'b=1', 'e^2=s', 'p=a+be', 'q=a-be', 'pq'], ['s', 'a', 'b']), [null, null, null, 'e', 'p', 'q', null])
assert.deepEqual(names(['e^2=1', R`y=\sec x`, R`u=\sec 1`]), [null, null, null])
assert.deepEqual(names(['e^2=-1', 'p=2+3e', R`f_if_j=f_j,\ 1\le i,j\le2`, 'v=f_1+f_2', 'pv']), ['e', 'p', 'f', 'v', null])
assert.deepEqual(names([R`[e_1,e_2]=e_3,\ [e_2,e_3]=e_1`, R`[e_i,e_j]=\sum_kC^k_{ij}e_k`]), ['e', 'e'])
assert.deepEqual(names([R`\mathbf{e}_1\mathbf{e}_2=\mathbf{e}_1`]), ['e'])

// 積どうしの決まり（クリフォード）・積の行が無い一覧・ほかの e は、名前にしない
assert.deepEqual(names([R`e_1^2=1,\ e_2^2=1,\ e_1e_2=-e_2e_1`, R`R=e_1e_2`]), [null, null])
assert.deepEqual(names([R`C^1_{11}=1,\ C^2_{12}=1`, R`u=2e_1+e_2`]), [null, null])
assert.deepEqual(names(['y=e^x', 'a=e^2']), [null, null])
assert.deepEqual(names([R`x_1x_2=x_3`]), [null])
assert.deepEqual(names([R`E_{12}E_{21}=E_{11}`]), [null])
assert.deepEqual(names([R`a_1a_2=a_3`, R`b_ib_j=\sum_kC^k_{ij}b_k`]), [null, 'b'])

// 計算し直す目印は、決まりの行が変わったときだけ変わる
const rules = (rows: string[]) => productRules(rows.map((l) => latexToText(l)))
assert.equal(rules(['y=x^2']), null)
assert.equal(rules(['e^2=s', 'u=1+e', 'y=x^2']), rules(['e^2=s', 'u=1+e', 'y=x^3']))
assert.notEqual(rules(['e^2=s', 'u=1+e']), rules(['e^2=2s', 'u=1+e']))
// e を元として使う行が無ければ、e は数のまま
assert.deepEqual(names(['e^2=1']), [null])
assert.deepEqual(names(['e^2=1', 'y=ex']), [null, null])
assert.deepEqual(names(['e^2=e+1']), ['e'])
assert.deepEqual(names(['e^2=1', '(1+e)(1-e)']), ['e', null])
console.log('productRows: ok')
