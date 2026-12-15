// multiplicityText.ts のテスト（文書 13 の MP0）。実行: npm test
import { fibreText, multiplicityText, savedMultiplicity } from './multiplicityText.ts'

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

// 「写像か」の色分け（文書 13 の RL8）: [向き, 下, 上, 列の数, 帯を出したか, 続きの数, (始め, 終わり, 個数, 確か) × m]
const circle = [0, -2, 2, 400, 1, 3, -2, -0.99997, 0, 1, -0.99997, 0.99998, 2, 1, 0.99998, 2, 0, 1]
check('円の縦線', fibreText(circle)?.text, 'x ∈ [−2, −1) ∪ (1, 2] で y が無い · x ∈ (−1, 1) で y が 2 つ（画面の中で数えた）')
check('円の見本', fibreText(circle)?.kinds, [0, 2])
check('確か', fibreText(circle)?.unsure, false)
const parabola = [1, -2, 2, 200, 1, 2, -2, 0.00001, 0, 1, 0.00001, 2, 2, 1]
check('放物線の横線', fibreText(parabola)?.text, 'y ∈ [−2, 0) で x が無い · y ∈ (0, 2] で x が 2 つ（画面の中で数えた）')
// 1 個・画面の外・台の外は書かない。全部そうなら「どの x にも y が 1 つ」
check('写像', fibreText([0, -5, 5, 100, 1, 3, -5, -2.236, -2, 1, -2.236, 2.236, 1, 1, 2.236, 5, -2, 1])?.text, 'どの x にも y が 1 つ（画面の中で数えた）')
check('台の外', fibreText([0, -5, 5, 100, 1, 3, -5, -2, -3, 1, -2, 2, 1, 1, 2, 5, -3, 1])?.kinds, [])
check('無限と 3 個以上', fibreText([0, -1, 1, 10, 1, 2, -1, 0, -1, 1, 0, 1, 5, 0])?.text, 'x ∈ (0, 1] で y が 5 つ · x ∈ [−1, 0) で y が無数（区間）（画面の中で数えた）')
check('触れる根', fibreText([0, -1, 1, 10, 1, 1, -1, 1, 2, 0])?.unsure, true)
check('π の端', fibreText([0, -4, 4, 100, 1, 3, -4, -Math.PI / 2, 0, 1, -Math.PI / 2, Math.PI / 2, 2, 1, Math.PI / 2, 4, 0, 1])?.text, 'x ∈ [−4, −π/2) ∪ (π/2, 4] で y が無い · x ∈ (−π/2, π/2) で y が 2 つ（画面の中で数えた）')
check('短い並び', fibreText([0, -1, 1]), null)
check('帯を出さなかった（自動で全部 1 個）', fibreText([0, -5, 5, 100, 0, 1, -5, 5, 1, 1]), null)

check('保存: 無い', savedMultiplicity(undefined), undefined)
check('保存: 既定', savedMultiplicity({}), undefined)
check('保存: いつも', savedMultiplicity({ mode: 'on' }), { mode: 'on' })
check('保存: しない・向き', savedMultiplicity({ mode: 'off', signed: true }), { mode: 'off', signed: true })
check('保存: おかしな値', savedMultiplicity({ mode: 'always', signed: 'yes' }), undefined)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('multiplicityText.ts: すべて成功')
