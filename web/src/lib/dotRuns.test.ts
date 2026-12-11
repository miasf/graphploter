// dotRuns.ts のテスト。実行: npm test
import { curveSizeText, dotPositions } from './dotRuns.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

const N = NaN
// 長さの無い部分だけが点（線分は点にしない）
check('点と線', dotPositions(new Float32Array([1, 2, 0, 1, 2, 0, N, N, N, 0, 0, 0, 1, 0, 0])), [1, 2, 0])
check('点 2 つ', dotPositions(new Float32Array([1, 2, 0, 1, 2, 0, N, N, N, -3, -1, 0, -3, -1, 0])), [1, 2, 0, -3, -1, 0])
check('空', dotPositions(new Float32Array([])), [])

// 行の説明の大きさ（2D の孤立した点。組 C で見つけた「0 個の点」）
const one = new Float32Array([0, 0, 0, 0, 0, 0])
check('点だけ', curveSizeText(0, one), '孤立した点 1 個')
check('曲線と点', curveSizeText(1200, one), '1,200 個の点 · 孤立した点 1 個')
check('曲線だけ', curveSizeText(401), '401 個の点')
check('添えの線だけ（点ではない）', curveSizeText(401, new Float32Array([0, 0, 0, 1, 0, 0])), '401 個の点')
check('何も無い', curveSizeText(0), '0 個の点')

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('dotRuns.ts: すべて成功')
