// 積分方程式の行の「積分核の図」のボタン（views/kernelRow.ts）。実行: npm test -- kernelRow
import { isEigenRow, isKernelRow, kernelShown, kernelToggle } from './views/kernelRow.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}: ${JSON.stringify(got)}（期待: ${JSON.stringify(want)}）`)
  }
}

const row = (kind: string, view: Record<string, string | number | boolean> = {}, feature = 'kernel') => ({ kind, view, scene: { feature } }) as never
const solved = 'u の定義（y = u(x)）（核は 2 個の a(x)b(y) の和なので…）'
check('解けた行', [isKernelRow(row(solved)), isEigenRow(row(solved)), kernelShown(row(solved))], [true, false, false])
check('ほかの行', isKernelRow(row('y = f(x)', {}, 'lines')), false)
check('固有値の式', [isKernelRow(row('積分核の固有値と固有関数')), isEigenRow(row('u = 0 だけが解（μ = 0.3 は固有値でない）'))], [false, true])
check('初めは 1 行の面積', kernelToggle(row(solved)), { ikShow: 'row' })
check('解の無い行は展開', kernelToggle(row('積分方程式: 解なし')), { ikShow: 'svd' })
// 戻すときに、選んでいた図を覚えておき、次に押すと同じ図
check('戻す', kernelToggle(row(solved, { ikShow: 'steps' })), { ikLast: 'steps' })
check('もう一度', kernelToggle(row(solved, { ikLast: 'steps' })), { ikShow: 'steps' })
check('解が無くなったら、面積は出さない', kernelToggle(row('積分方程式: 解なし', { ikLast: 'row' })), { ikShow: 'svd' })

if (failures) throw new Error(`${failures} 件の失敗`)
console.log('kernelRow: すべて成功')
