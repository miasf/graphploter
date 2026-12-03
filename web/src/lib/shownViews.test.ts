// shownViews.ts のテスト（#180: 直書きの範囲の「範囲を表示」と項の表を保存して開き直す）。実行: npm test
import { inlineKey, restoredInlineIndices, restoredSequenceTable, shownInlineIndices } from './shownViews.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

check('行の名前', inlineKey(12, 1), '#12:1')

// 保存: 式の id ではなく、式の中の番号で残す
const shown = ['D', inlineKey(3, 1), inlineKey(12, 0), inlineKey(3, 0), inlineKey(31, 2)]
check('式 3 の 2 つの範囲（小さい順）', shownInlineIndices(3, shown), [0, 1])
check('式 12', shownInlineIndices(12, shown), [0])
check('id の頭が同じ別の式（#3 と #31）を混ぜない', shownInlineIndices(31, shown), [2])
check('描いていない式は保存しない', shownInlineIndices(5, shown), undefined)
check('名前で書いた範囲は数えない', shownInlineIndices(4, ['D', 'C']), undefined)

// 復元: 開き直して振り直した id で同じ範囲を描く
const reopen = (saved: unknown, count: number, id: number) => restoredInlineIndices(saved, count).map((k) => inlineKey(id, k))
check('同じ式の複数の範囲を戻す', reopen([0, 1], 2, 7), ['#7:0', '#7:1'])
check('古い保存データ（項目が無い）', restoredInlineIndices(undefined, 2), [])
check('式の範囲の数を超える番号は捨てる', restoredInlineIndices([0, 3], 2), [0])
check('変な値は捨てる', restoredInlineIndices([-1, 0.5, '1', null, 1, 1], 2), [1])
check('配列でない', restoredInlineIndices({ 0: 0 }, 2), [])

// 保存して戻すと同じになる
check('往復', reopen(shownInlineIndices(3, shown), 2, 9), ['#9:0', '#9:1'])

// 項の表
check('項の表を開いている', restoredSequenceTable(true), true)
check('古い保存データ', restoredSequenceTable(undefined), undefined)
check('true 以外は閉じる', restoredSequenceTable('true'), undefined)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('shownViews.ts: すべて成功')
