// linearKeys.ts のテスト（文書 14 の LX1）。実行: npm test
import { applyKey, det3, keyAt, parseKeys } from './linearKeys.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const near = (a: ArrayLike<number>, b: ArrayLike<number>, tol = 1e-12) => a.length === b.length && Array.from(a).every((v, i) => Math.abs(v - b[i]) <= tol)

// 計算エンジンの並び [n, k, K_1 …]
const raw = [2, 1, 2, 1, 0, 1, 2, 0, 0, 0, 1]
const keys = parseKeys(raw)!
check('parseKeys', keys && { n: keys.n, k: keys.k, m: Array.from(keys.m) }, { n: 2, k: 1, m: raw.slice(2) })
check('parseKeys 形が合わない', parseKeys([2, 1, 1, 2]), null)
check('parseKeys 空', parseKeys([]), null)

// まっすぐの段: s = 0 で単位行列、s = 1 で鍵、s = 0.5 で平均
check('keyAt s = 0', Array.from(keyAt(keys, 0)), [1, 0, 0, 0, 1, 0, 0, 0, 1])
check('keyAt s = 1', Array.from(keyAt(keys, 1)), raw.slice(2))
check('keyAt s = 0.5', near(keyAt(keys, 0.5), [1.5, 0.5, 0, 0.5, 1.5, 0, 0, 0, 1]), true)
check('keyAt 範囲の外は丸める', [Array.from(keyAt(keys, -1)), Array.from(keyAt(keys, 7))], [[1, 0, 0, 0, 1, 0, 0, 0, 1], raw.slice(2)])
check('keyAt NaN は最後まで', Array.from(keyAt(keys, NaN)), raw.slice(2))
// 行列式は (1 − s)² + s(1 − s) tr A + s² det A（2.2）
for (const s of [0, 0.25, 0.5, 1]) check(`det3 s = ${s}`, Math.abs(det3(keyAt(keys, s)) - ((1 - s) ** 2 + 4 * s * (1 - s) + 3 * s * s)) <= 1e-12, true)

// 段が 2 つ（K_1 = B、K_2 = AB）: s = 1 で K_1 とビットまで同じ、s = 1.5 で K_1 と K_2 の平均
const two = parseKeys([2, 2, 0, -1, 0, 1, 0, 0, 0, 0, 1, 1, -1, 0, 1, 0, 0, 0, 0, 1])!
check('2 段 s = 1', Array.from(keyAt(two, 1)), [0, -1, 0, 1, 0, 0, 0, 0, 1])
check('2 段 s = 1.5', near(keyAt(two, 1.5), [0.5, -1, 0, 1, 0, 0, 0, 0, 1]), true)
check('2 段 s = 2', Array.from(keyAt(two, 2)), [1, -1, 0, 1, 0, 0, 0, 0, 1])

// 点に掛ける。NaN の点（線の切れ目）はそのまま
const q = new Float32Array([1, 0, 0, NaN, NaN, NaN, 1, 1, 0, 0, NaN, 0])
const moved = applyKey(q, raw.slice(2))
check('applyKey', Array.from(moved.slice(0, 3)).concat(Array.from(moved.slice(6, 9))), [2, 1, 0, 3, 3, 0])
check('applyKey NaN', [3, 4, 5, 9, 10, 11].map((k) => Number.isNaN(moved[k])), [true, true, true, true, true, true])
// z はそのまま（2×2 の鍵の右下は 1）
check('applyKey z', Array.from(applyKey(new Float32Array([0, 0, 2]), raw.slice(2))), [0, 0, 2])

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('linearKeys.ts: すべて成功')
