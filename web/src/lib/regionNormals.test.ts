// regionNormals.ts のテスト（docs/plan-performance.md の Q7）。実行: npm test
import { regionNormals } from './regionNormals.ts'

let failures = 0
function check(name: string, ok: boolean, detail = '') {
  if (!ok) {
    failures++
    console.log(`NG  ${name} ${detail}`)
  }
}

// 球の距離 v = (r² − 4) / (2r)（表示範囲 [−5, 5]³、1 辺 33 点）: 向きは中心から外向き（点の位置の向き）
const n = 33
const lo = -5
const cell = 10 / (n - 1)
const v = new Float32Array(n * n * n)
let i = 0
for (let z = 0; z < n; z++)
  for (let y = 0; y < n; y++)
    for (let x = 0; x < n; x++) {
      const p = [lo + x * cell, lo + y * cell, lo + z * cell]
      const r = Math.hypot(p[0], p[1], p[2])
      v[i++] = r > 0 ? (r * r - 4) / (2 * r) : NaN
    }
const out = regionNormals(v, n, [cell, cell, cell])
check('長さ 4n³', out.length === 4 * n * n * n)
const dec = (k: number) => [0, 1, 2].map((c) => (out[4 * k + c] - 127.5) / 127.5)
let worst = 0
i = 0
for (let z = 1; z < n - 1; z++)
  for (let y = 1; y < n - 1; y++)
    for (let x = 1; x < n - 1; x++) {
      const k = (z * n + y) * n + x
      const p = [lo + x * cell, lo + y * cell, lo + z * cell]
      const r = Math.hypot(p[0], p[1], p[2])
      if (r < 1) continue // 中心の近くは差分が粗い
      const g = dec(k)
      const cos = (g[0] * p[0] + g[1] * p[1] + g[2] * p[2]) / (Math.hypot(g[0], g[1], g[2]) * r)
      worst = Math.max(worst, 1 - cos)
    }
check('内側の点の向きは中心から外向き（ずれ 3° 未満。粗い格子の差分と 8 ビットの丸め）', worst < 1 - Math.cos((3 * Math.PI) / 180), `1 − cos = ${worst}`)
// 中心（定義されない点）は (0, 0, 0)
const c = ((n >> 1) * n + (n >> 1)) * n + (n >> 1)
check('定義されない点は 0', out[4 * c] === 0 && out[4 * c + 1] === 0 && out[4 * c + 2] === 0)
// 中心の隣は、定義されない隣を自分の値で代えた片側の差分になる（外向きのまま）
const g = dec(c + 1)
check('定義されない隣は自分の値で代える', g[0] > 0.9, JSON.stringify(g))
// 端の点は片側の差分（角 (0, 0, 0) の向きは (−1, −1, −1) / √3）
const e = dec(0)
check('端は片側の差分', e.every((t) => Math.abs(t + 1 / Math.sqrt(3)) < 0.01), JSON.stringify(e))
// 一定の値（勾配 0）は向きなし
const flat = regionNormals(new Float32Array(27).fill(1), 3, [1, 1, 1])
check('勾配 0 は (128, 128, 128)', flat[0] === 128 && flat[1] === 128 && flat[2] === 128)
// 1 マスの長さが座標で違えば、それで割る（x だけ 2 倍の長さ → 同じ値の差でも x の勾配は半分）
const lin = new Float32Array(27)
for (let k = 0; k < 27; k++) lin[k] = (k % 3) + Math.floor(k / 3) % 3 // v = x + y（格子の番号で）
const ln = regionNormals(lin, 3, [2, 1, 1])
const gx = (ln[4 * 13] - 127.5) / 127.5
const gy = (ln[4 * 13 + 1] - 127.5) / 127.5
check('1 マスの長さで割る', Math.abs(gx / gy - 0.5) < 0.02, `${gx} / ${gy}`)

if (failures > 0) throw new Error(`regionNormals.ts: ${failures} 件の失敗`)
console.log('regionNormals.ts: すべて成功')
