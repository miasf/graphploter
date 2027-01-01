// 1 コマの内訳のまとめ方（benchFrames.ts）: node --experimental-strip-types src/lib/benchFrames.test.ts
import { formatFrames, slideValues, stepOf, stepTotal, summarize } from './benchFrames.ts'

let bad = 0
const check = (name: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    bad++
    console.log(`✗ ${name}: ${JSON.stringify(got)}（正しくは ${JSON.stringify(want)}）`)
  }
}
const b = (total: number, transfer: number, setPlot: number) => ({ total, transfer, setPlot })

// 担当 3 つ: 行 1 と 4 は同じ担当なので足す（5 + 6 = 11）。行 2 は別の担当（8）。計算は 11、転送は最大 3、登録は和 6
check('並ぶ所と並ばない所', stepOf(1, 4, [{ id: 1, b: b(5, 3, 1) }, { id: 4, b: b(6, 1, 2) }, { id: 2, b: b(8, 2, 3) }], 3), { prep: 1, compute: 11, transfer: 3, setPlot: 6, draw: 4 })
check('合計', stepTotal({ prep: 1, compute: 11, transfer: 3, setPlot: 6, draw: 4 }), 25)
check('返事が無い歩（視点だけ）', stepOf(0, 2, [], 4), { prep: 0, compute: 0, transfer: 0, setPlot: 0, draw: 2 })
check('積分の図の行（負の番号）', stepOf(0, 0, [{ id: -1, b: b(5, 0, 0) }], 4).compute, 5)
check('余りの大きい方へ', slideValues(0, 0, 40, 3), [1, 2, 3])
check('端にあれば戻る向き', slideValues(40, 0, 40, 3), [39, 38, 37])
const step = (compute: number) => ({ prep: 0, compute, transfer: 0, setPlot: 0, draw: 0 })
const r = summarize('スライダー a', [step(900), step(10), step(20), step(30)], 4, false, null)
check('はじめの 1 歩は数えない', [r.steps, r.total, r.totalMax, r.over], [3, 20, 30, 2])
check('ちょうど 16 ms は超えていない', summarize('x', [step(0), step(16)], 2, false, null).over, 0)
const fast = summarize('速い', [step(0), step(5)], 2, false, null)
const text = formatFrames([{ group: 'g', label: 'S', flat: false, settled: true, ops: [fast, r] }])
check('遅い操作だけを表に', [text.includes('| S | スライダー a | 20.0 |'), text.includes('速い')], [true, false])

if (bad > 0) throw new Error(`✗ ${bad} 個`)
console.log('✓ benchFrames')
