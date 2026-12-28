// 遅れの積の行と、座標と同じ字の入力の並び（views/lagRows.ts）。node --experimental-strip-types で流す
import { latexToText } from './latex.ts'
import { isLagInput, lagRows, readsLag } from './views/lagRows.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown = true) {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}

const R = String.raw
const list = latexToText(R`x=\left[1,2,3,4\right]`)
const lagged = latexToText(R`y_t=\sum_{i=1}^{2}h_ix_{t-i}+\sum_{i=1}^{2}\sum_{j=1}^{2}H_{ij}x_{t-i}x_{t-j}`)
const rows = lagRows([list, lagged, null])
check('1', [[...rows.outputs], [...rows.inputs]], [['y'], ['x']])
check('2', isLagInput(list, rows))
check('3', !isLagInput(latexToText(R`u=\left[1,2\right]`), rows))
check('4', !isLagInput(latexToText(R`x=3`), rows))
// 遅れの積の行が無ければ、x=[…] は今までどおり（ほかの行へ渡さない）
check('5', !isLagInput(list, lagRows([list, latexToText(R`y=x^2`)])))
// 名前が座標の字でない並びは、ふつうの定義
check('6', lagRows([latexToText(R`y_t=\sum_{i=1}^{2}U_{t-i}`)]).inputs.size, 0)
check('7', readsLag(lagged, rows) && readsLag(latexToText(R`y_4`), rows) && !readsLag(latexToText(R`y=x^2`), rows))
if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('lagRows: ok')
