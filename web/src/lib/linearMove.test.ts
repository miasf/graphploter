// ほかの式を写す（文書 14 の LX5）: linearKeys.ts の applyKey・applyKeyFrom・cofactor・moveNormals のテスト。実行: npm test
// （linearKeys.test.ts とは別のファイルにした: LX3・LX9 と並べて作業するとき、同じファイルの末尾がぶつからないように）
import { applyKey, applyKeyFrom, cofactor, det3, isIdentityKey, keyAt, moveNormals, parseKeys } from './linearKeys.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const near = (a: ArrayLike<number>, b: ArrayLike<number>, tol = 1e-6) => a.length === b.length && Array.from(a).every((v, i) => Math.abs(v - b[i]) <= tol)

/** 2×2 の行列 [a, b; c, d] の鍵 */
const key2 = (a: number, b: number, c: number, d: number) => [a, b, 0, c, d, 0, 0, 0, 1]

// 半径 1 の円板の三角形（中心と円周 64 点）
const N = 64
const disk = new Float32Array(3 * (N + 1))
for (let k = 0; k < N; k++) {
  disk[3 * (k + 1)] = Math.cos((2 * Math.PI * k) / N)
  disk[3 * (k + 1) + 1] = Math.sin((2 * Math.PI * k) / N)
}
const tris: number[] = []
for (let k = 0; k < N; k++) tris.push(0, 1 + k, 1 + ((k + 1) % N))

/** 三角形の符号つきの面積の和（xy 平面） */
function signedArea(p: Float32Array): number {
  let s = 0
  for (let t = 0; t < tris.length; t += 3) {
    const [a, b, c] = [3 * tris[t], 3 * tris[t + 1], 3 * tris[t + 2]]
    s += 0.5 * ((p[b] - p[a]) * (p[c + 1] - p[a + 1]) - (p[c] - p[a]) * (p[b + 1] - p[a + 1]))
  }
  return s
}

const area0 = signedArea(disk)
check('円板の面積 > 0', area0 > 3, true)
// 符号つきの面積は det 倍: (2 1; 1 2) で 3 倍、(0 1; 1 0) で −1 倍、(1 2; 2 4) で 0
check('面積 3 倍', Math.abs(signedArea(applyKey(disk, key2(2, 1, 1, 2))) / area0 - 3) <= 1e-6, true)
check('面積 −1 倍（裏返る）', Math.abs(signedArea(applyKey(disk, key2(0, 1, 1, 0))) / area0 + 1) <= 1e-6, true)
check('面積 0（潰れる）', Math.abs(signedArea(applyKey(disk, key2(1, 2, 2, 4)))) <= 1e-6, true)

// 余因子行列は (det K) K^{−T}: K cofᵀ = (det K) I
{
  const K = [2, 1, 0.5, -1, 3, 0, 0.25, 0, 1]
  const C = cofactor(K)
  const d = det3(K)
  const prod = Array.from({ length: 9 }, (_, n) => {
    const [i, j] = [Math.floor(n / 3), n % 3]
    return K[3 * i] * C[3 * j] + K[3 * i + 1] * C[3 * j + 1] + K[3 * i + 2] * C[3 * j + 2]
  })
  check('K cofᵀ = det K · I', near(prod, [d, 0, 0, 0, d, 0, 0, 0, d], 1e-12), true)
}

// moveNormals: diag(2, 1, 1) で (1, 1, 0)/√2 → (1, 2, 0)/√5。diag(1, 1, 0) で (1, 0, 0) は null（作り直しへ）
const r2 = Math.SQRT1_2
check('法線 diag(2,1,1)', near(moveNormals(new Float32Array([r2, r2, 0]), [2, 0, 0, 0, 1, 0, 0, 0, 1])!, [1 / Math.sqrt(5), 2 / Math.sqrt(5), 0]), true)
check('法線 潰れた', moveNormals(new Float32Array([1, 0, 0]), [1, 0, 0, 0, 1, 0, 0, 0, 0]), null)
check('法線 零行列', moveNormals(new Float32Array([0, 0, 1]), [0, 0, 0, 0, 0, 0, 0, 0, 0]), null)
// 潰れていても、残る向きの法線（z）は移せる
check('法線 diag(1,1,0) の z', Array.from(moveNormals(new Float32Array([0, 0, 1]), [1, 0, 0, 0, 1, 0, 0, 0, 0])!), [0, 0, 1])
// 裏返る行列では法線も反転する（三角形の回る向きと一緒。表裏の関係は保たれる）
check('法線 鏡映 (0 1; 1 0)', Array.from(moveNormals(new Float32Array([0, 0, 1]), key2(0, 1, 1, 0))!), [0, 0, -1])
// 三角形から作った法線と同じ向き: 傾いた三角形 (0,0,0), (1,0,1), (0,1,0) を K で移した外積と、元の外積を moveNormals したもの
{
  const K = [2, 1, 0, 1, 2, 0, 0, 0, 1]
  const tri = new Float32Array([0, 0, 0, 1, 0, 1, 0, 1, 0])
  const cross = (p: ArrayLike<number>) => {
    const u = [p[3] - p[0], p[4] - p[1], p[5] - p[2]]
    const v = [p[6] - p[0], p[7] - p[1], p[8] - p[2]]
    const n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]
    const l = Math.hypot(n[0], n[1], n[2])
    return n.map((x) => x / l)
  }
  check('三角形の法線と同じ', near(moveNormals(Float32Array.from(cross(tri)), K)!, cross(applyKey(tri, K))), true)
}
// NaN の法線と 0 の法線はそのまま
check('法線 NaN と 0', Array.from(moveNormals(new Float32Array([NaN, NaN, NaN, 0, 0, 0]), [2, 0, 0, 0, 1, 0, 0, 0, 1])!).map((v) => (Number.isNaN(v) ? 'NaN' : v)), ['NaN', 'NaN', 'NaN', 0, 0, 0])

// 基準点（文書 3 の K0）のある頂点: K (q + o) − o
{
  const K = key2(2, 1, 1, 2)
  const o = [100, -50, 3]
  const q = new Float32Array([1, 2, 0.5, NaN, NaN, NaN])
  const got = applyKeyFrom(q, K, o)
  const abs = [101, -48, 3.5]
  const want = [2 * abs[0] + abs[1] - o[0], abs[0] + 2 * abs[1] - o[1], abs[2] - o[2]]
  check('基準点から', near(got.slice(0, 3), want, 1e-3), true)
  check('基準点から NaN', Number.isNaN(got[3]), true)
  check('基準点 0 は applyKey と同じ', Array.from(applyKeyFrom(q, K, [0, 0, 0]).slice(0, 3)), Array.from(applyKey(q, K).slice(0, 3)))
}

// s = 0 の鍵は単位行列（写される式は計算エンジンの頂点のまま）
const keys = parseKeys([2, 1, 2, 1, 0, 1, 2, 0, 0, 0, 1])!
check('s = 0 は単位行列', isIdentityKey(keyAt(keys, 0)), true)
check('s = 0.5 は単位行列でない', isIdentityKey(keyAt(keys, 0.5)), false)

// 時間: 頂点 10⁵ 個の applyKey が 2 ms 以内（node。3 回の中央値の小さいほう）
{
  const q = new Float32Array(3e5)
  for (let i = 0; i < q.length; i++) q[i] = Math.sin(i)
  const out = new Float32Array(q.length)
  const K = keyAt(keys, 0.3)
  const medians: number[] = []
  for (let round = 0; round < 3; round++) {
    const times: number[] = []
    for (let i = 0; i < 30; i++) {
      const t0 = performance.now()
      applyKey(q, K, out)
      times.push(performance.now() - t0)
    }
    times.sort((a, b) => a - b)
    medians.push(times[times.length >> 1])
  }
  const med = Math.min(...medians)
  console.log(`applyKey（頂点 10⁵ 個）: 真ん中 ${med.toFixed(3)} ms`)
  check('頂点 10⁵ 個の applyKey が 2 ms 以内', med <= 2, true)
}

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('linearMove.test.ts: すべて成功')
