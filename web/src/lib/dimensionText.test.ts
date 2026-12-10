// dimensionText.ts のテスト（文書 3 の I4）。実行: npm test
import { dimensionText } from './dimensionText.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

// [D, 段の数, R², 箱の小さい方, 大きい方, 相似次元, 境目の画像の一辺の画素数]
check('測っていない', dimensionText([]), [])
check('無い', dimensionText(undefined), [])
check('コッホ曲線', dimensionText([1.26471, 8, 0.999, 0.004, 0.25, NaN, 0]), ['次元 ≈ 1.265（ボックス計数。8 段で当てはめ）'])
check(
  'シェルピンスキーの三角形（相似次元も）',
  dimensionText([1.5864, 10, 0.999, 0.001, 0.25, Math.log(3) / Math.log(2), 0]),
  ['次元 ≈ 1.586（ボックス計数。10 段で当てはめ）', '相似次元 1.585（重なりが無ければ）'],
)
check('脱出時間の境目', dimensionText([1.165, 4, 0.999, 0.03, 0.6, NaN, 512]), ['次元 ≈ 1.165（境目のボックス計数。512 × 512 画素・4 段で当てはめ）'])
check(
  '測れない（理由と相似次元）',
  dimensionText([NaN, 0, NaN, NaN, NaN, 0.6309297535714574, 0], '細かさが足りません（…）'),
  ['次元: 細かさが足りません（…）', '相似次元 0.631（重なりが無ければ）'],
)
check('理由が空', dimensionText([NaN, 0, NaN, NaN, NaN, NaN, 0]), ['次元: 測れません'])

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('dimensionText.ts: すべて成功')
