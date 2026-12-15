// branchText.ts のテスト（文書 13 の MP1）。実行: npm test
import { branchNum, branchText } from './branchText.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

const P = Math.PI
check('π/2', branchNum(P / 2), 'π/2')
check('−3π/2', branchNum((-3 * P) / 2), '−3π/2')
check('π', branchNum(P), 'π')
check('2π/3', branchNum((2 * P) / 3), '2π/3')
check('−π', branchNum(-P), '−π')
check('6 桁', branchNum(-1.23456789), '−1.23457')
check('整数', branchNum(5), '5')
check('0 の近く', branchNum(3e-17, 10), '0')
check('∞', branchNum(Infinity), '∞')

// sin x（[−5, 5]）: 5 つの区間。両端は範囲の端（印 4・8）
const sin = [1, -5, 5, 0, 5, -5, (-3 * P) / 2, 1, 4, (-3 * P) / 2, -P / 2, -1, 16, -P / 2, P / 2, 1, 0, P / 2, (3 * P) / 2, -1, 16, (3 * P) / 2, 5, 1, 8]
check('sin', branchText(sin), {
  head: '単調な区間 5 個:',
  items: [
    { text: '[−5, −3π/2] 増える', shade: 0 },
    { text: '[−3π/2, −π/2] 減る', shade: 1 },
    { text: '[−π/2, π/2] 増える', shade: 0 },
    { text: '[π/2, 3π/2] 減る', shade: 1 },
    { text: '[3π/2, 5] 増える', shade: 0 },
  ],
  tail: '（画面の x の範囲 [−5, 5] の中）',
})
// tan x: 極の端は含まない（印 1・2）
check('tan', branchText([1, -1, 1, 0, 2, -1, P / 2, 1, 2 | 4, P / 2, 1, 1, 1 | 8])?.items.map((i) => i.text), ['[−1, π/2) 増える', '(π/2, 1] 増える'])
// y = f⁻¹(x) の行（区間は y）
check('逆関数の行', branchText([1, -5, 5, 1, 2, -5, 0, -1, 4, 0, 5, 1, 8])?.head, '逆関数の枝 2 本（y の区間と f の増減）:')
check('逆関数の行の範囲', branchText([1, -5, 5, 1, 2, -5, 0, -1, 4, 0, 5, 1, 8])?.tail, '（画面の y の範囲 [−5, 5] の中）')
// 明暗は印のビット 4（画面の中の最初の区間が暗い色のこともある）
check('明暗', branchText([1, -1, 1, 0, 2, -1, 0, 1, 4 | 16, 0, 1, -1, 8])?.items.map((i) => i.shade), [1, 0])
check('多すぎる', branchText([2, -30, 30, 0, 13])?.head, '区間が多すぎます（範囲を狭めてください。単調な区間が 12 を超えます）')
check('求められない', branchText([3, -5, 5, 0, 0])?.head, '単調な区間を求められません（値がありません）')
check('無い', branchText(undefined), null)
check('短い', branchText([1, 0]), null)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('branchText.ts: すべて成功')
