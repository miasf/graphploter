// dotRuns.ts のテスト。実行: npm test
import { countedKind, curveSizeText, dotPositions, pointKind } from './dotRuns.ts'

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

// 点の行の種類の文（文書 18 の区切りの決めごと 10）
for (const k of ['点', '点 × 2', '点（不等式で切り取り）']) check(`点の行: ${k}`, pointKind(k), true)
for (const k of ['点の列の閉包', '点ごとの極限', '媒介変数表示の曲線', '複素平面の点（横 Re f, 奥 Im f）', '数列の点', '連立方程式の点', '', undefined])
  check(`点の行ではない: ${k}`, pointKind(k), false)

// 数え上げた像集合（文書 26 の SN9）は、文に点の数がある
for (const k of ['像集合（入力 7 組 → 点 7 個）（2D）', '像集合（数直線・入力 44 組 → 点 23 個）（2D）']) check(`数え上げた像: ${k}`, countedKind(k), true)
for (const k of ['像集合（近似）', '像集合（数直線・近似） × 2', '点の族（121 個）', undefined]) check(`数え上げた像ではない: ${k}`, countedKind(k), false)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('dotRuns.ts: すべて成功')
