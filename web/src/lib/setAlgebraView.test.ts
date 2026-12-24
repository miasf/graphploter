// 集合の代数の ⚙ の、行の種類と元の名前（setAlgebraView.ts。文書 32 の BA6）。実行: npm test
import { isQuotient, mapElements, setAlgebraRow } from './setAlgebraView.ts'

let failures = 0
function check(what: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${what}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}
type Item = Parameters<typeof setAlgebraRow>[0]
const item = (kind: string, points: { pick: string; tags: string[] }[] = [], feature = 'set_algebra') => ({ kind, scene: { feature, points } }) as unknown as Item

check('イデアル', setAlgebraRow(item('代数 K のイデアル 8 個: {∅}, …')), 'family')
check('超フィルター', setAlgebraRow(item('代数 K の超フィルター 3 個: …')), 'family')
check('集まりが 0 個', setAlgebraRow(item('代数 K の超フィルター 0 個')), null)
check('商', setAlgebraRow(item('ブール代数 L（元 4 個、指定値 {[{a, c}]}）', [{ pick: 'picked', tags: [] }])), 'algebra')
check('写像', setAlgebraRow(item('準同型 h: K → L', [{ pick: 'a', tags: [] }])), 'map')
check('ほかの機能の行', setAlgebraRow(item('ブール代数 K（元 8 個）', [], 'algebra')), null)
check('絵の無い行', setAlgebraRow({ kind: '代数 K のイデアル 8 個' } as Item), null)

check('商の印', [isQuotient(item('', [{ pick: 'picked', tags: [] }])), isQuotient(item('', [{ pick: '', tags: [] }]))], [true, false])
// 元の名前に矢印が入っていても、最後の矢印の前
check('元の名前', mapElements(item('準同型', [{ pick: 'b', tags: ['{1} → ∅', 'x → y → 1'] }])), ['{1}', 'x → y'])
check('元が無い', mapElements(item('準同型')), [])

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('setAlgebraView.test.ts: ok')
