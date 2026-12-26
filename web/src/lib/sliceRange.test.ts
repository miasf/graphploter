// 断面の値の範囲（sliceRange.ts）のテスト。実行: npm test -- sliceRange
import { savedSliceRange, SLICE_RANGE, sliceRangeError } from './sliceRange.ts'

let failed = 0
const check = (name: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failed++
    console.error(`NG ${name}: ${JSON.stringify(got)}（答えは ${JSON.stringify(want)}）`)
  }
}
check('範囲にできる', [[-5, 5], [-2, 2.000001], [0, 1e-9], [1e6, 1e6 + 1], [-1e200, 1e200]].map(([a, b]) => sliceRangeError(a, b)), Array(5).fill(''))
check('できない', [[2, 2], [3, -3], [NaN, 1], [0, Infinity], [-1e308, 1e308], [1, 1 + 1e-15]].map(([a, b]) => sliceRangeError(a, b)), ['同じ値です', '左右が逆です', '数ではありません', '数ではありません', '幅が大きすぎます', '幅が狭すぎます'])
check('保存データ', [savedSliceRange(-2, 2), savedSliceRange(2, -2), savedSliceRange('1', 2), savedSliceRange(undefined, undefined)], [[-2, 2], SLICE_RANGE, SLICE_RANGE, SLICE_RANGE])
if (failed > 0) throw new Error(`${failed} 件`)
console.log('ok')
