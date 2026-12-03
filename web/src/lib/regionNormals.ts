// 不等式の領域の霧の、格子の点ごとの境目の向き（docs/plan-performance.md の Q7）。three.js に依存しない（計算担当の Worker で作る）。
//
// 霧の格子の値は境目までの距離の見積もり v = G / |∇G|（計算エンジンの region_distance）。霧の陰影は v の勾配を面の法線にするが、
// 描画側で勾配を求めると、歩くたびに値のテクスチャを 6 回多く読む（霧の読みのほとんど）。そこで点ごとの勾配の向きを先に求めて
// RGBA8 のテクスチャ（向き n を n · 127.5 + 128 で 0〜255）にし、描画側は 1 回読むだけにする。

/**
 * 値の格子（1 辺 n 点。x が最も速く変わる）の点ごとの勾配の向き（長さ 4n³。r, g, b が向き、a は 0）。h は各座標の 1 マスの長さ。
 * 勾配は中心差分（端は片側。隣が定義されない所は自分の値で代える。region_distance と同じ）。
 * 定義されない点は (0, 0, 0)、勾配が 0 の点は (128, 128, 128)（向きなし）
 */
export function regionNormals(values: Float32Array, n: number, h: [number, number, number]): Uint8Array {
  const out = new Uint8Array(4 * n * n * n)
  const nn = n * n
  // 隣の値（定義されない所は自分の値 v）。w − w === 0 は「有限」を速く調べる形
  const at = (k: number, v: number) => {
    const w = values[k]
    return w - w === 0 ? w : v
  }
  let i = 0
  for (let z = 0; z < n; z++) {
    const zl = z > 0 ? nn : 0
    const zh = z < n - 1 ? nn : 0
    const zd = h[2] * (zl && zh ? 2 : 1)
    for (let y = 0; y < n; y++) {
      const yl = y > 0 ? n : 0
      const yh = y < n - 1 ? n : 0
      const yd = h[1] * (yl && yh ? 2 : 1)
      for (let x = 0; x < n; x++, i++) {
        const v = values[i]
        if (!(v - v === 0)) continue
        const xl = x > 0 ? 1 : 0
        const xh = x < n - 1 ? 1 : 0
        const gx = (at(i + xh, v) - at(i - xl, v)) / (h[0] * (xl && xh ? 2 : 1))
        const gy = (at(i + yh, v) - at(i - yl, v)) / yd
        const gz = (at(i + zh, v) - at(i - zl, v)) / zd
        const l2 = gx * gx + gy * gy + gz * gz
        const o = 4 * i
        if (!(l2 > 0) || l2 === Infinity) {
          out[o] = out[o + 1] = out[o + 2] = 128
          continue
        }
        // 0.5〜255.5 を切り捨てて 0〜255（Uint8Array への代入は小数を切り捨てる）。四捨五入と同じ
        const s = 127.5 / Math.sqrt(l2)
        out[o] = gx * s + 128
        out[o + 1] = gy * s + 128
        out[o + 2] = gz * s + 128
      }
    }
  }
  return out
}
