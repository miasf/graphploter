// multiplicityText.ts のテスト（文書 13 の MP0）。実行: npm test
import { multiplicityText, savedMultiplicity } from './multiplicityText.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

// [最大, 像の面積, 重なりを数えた面積, 向きを付けた面積, 1 重, 2 重, 3 重, 4 重以上, 重なりか]
const polar = [2, 3.14159, 6.28, 6.28, 0.002, 3.139, 0, 0, 1]
check('無い', multiplicityText(undefined), null)
check('短い', multiplicityText([2, 3.14]), null)
check('極座標を 2 周', multiplicityText(polar), 'パラメータが像を最大 2 重に覆う · 像の面積 ≈ 3.14 · 重なりを数えた面積 ≈ 6.28（計算する範囲の中）')
check('重なりが無い（つなぎ目だけ）', multiplicityText([2, 3.1416, 3.1428, 3.1428, 3.1404, 0.0012, 0, 0, 0]), null)
check('桁数', multiplicityText(polar, 2), 'パラメータが像を最大 2 重に覆う · 像の面積 ≈ 3.1 · 重なりを数えた面積 ≈ 6.3（計算する範囲の中）')
check(
  '(u², v) の向き（打ち消して 0）',
  multiplicityText([2, 1.0, 2.0, 0.0004, 0, 1, 0, 0, 1], 3, true),
  'パラメータが像を最大 2 重に覆う · 像の面積 ≈ 1 · 重なりを数えた面積 ≈ 2 · 向きを付けた面積 ≈ 0（計算する範囲の中）',
)
check('負の向き', multiplicityText([3, 1, 3, -1, 0, 0, 1, 0, 1], 3, true), 'パラメータが像を最大 3 重に覆う · 像の面積 ≈ 1 · 重なりを数えた面積 ≈ 3 · 向きを付けた面積 ≈ −1（計算する範囲の中）')
// 「成り立つ」のような言い切りは使わない（近似は ≈）
check('≈ で出す', /≈/.test(multiplicityText(polar) ?? ''), true)

check('保存: 無い', savedMultiplicity(undefined), undefined)
check('保存: 既定', savedMultiplicity({}), undefined)
check('保存: いつも', savedMultiplicity({ mode: 'on' }), { mode: 'on' })
check('保存: しない・向き', savedMultiplicity({ mode: 'off', signed: true }), { mode: 'off', signed: true })
check('保存: おかしな値', savedMultiplicity({ mode: 'always', signed: 'yes' }), undefined)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('multiplicityText.ts: すべて成功')
