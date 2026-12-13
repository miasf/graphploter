/// <reference lib="es2025.float16" />
// 計算 Worker に描画ライブラリ全体を取り込まず、半精度の変換だけを使う。
import { DataUtils } from 'three/src/extras/DataUtils.js'

// 実数の伝達関数では、格子の値と中心差分をまとめて 1 回で読めるようにする。
// 元のテクスチャと同じ半精度にしてから差を取る。正規化は補間の後（ぼやけた面の幅にも勾配の長さが必要）。
// 欠けた格子ではマスクで割った後の差、複素数では絶対値を取った後の差が必要なので従来の読み方に戻す。
export function volumeGradient(values: Float32Array, n: number): Uint16Array | null {
  const plane = n * n
  if (n < 2 || values.length !== plane * n) return null
  for (let i = 0; i < values.length; i++) {
    if (!(Math.abs(values[i]) <= 65504)) return null
  }
  const out = new Uint16Array(4 * values.length)
  const { toHalfFloat, fromHalfFloat } = DataUtils
  for (let i = 0; i < values.length; i++) out[4 * i] = toHalfFloat(values[i])
  const half = typeof Float16Array === 'undefined' ? null : new Float16Array(out.buffer)
  const at = (i: number) => half ? half[4 * i] : fromHalfFloat(out[4 * i])
  let i = 0
  for (let z = 0; z < n; z++) {
    for (let y = 0; y < n; y++) {
      for (let x = 0; x < n; x++, i++) {
        // ClampToEdge の外側は端の値。端の半マス内の補正はシェーダーで行う。
        const dx = at(x === n - 1 ? i : i + 1) - at(x === 0 ? i : i - 1)
        const dy = at(y === n - 1 ? i : i + n) - at(y === 0 ? i : i - n)
        const dz = at(z === n - 1 ? i : i + plane) - at(z === 0 ? i : i - plane)
        if (Math.max(Math.abs(dx), Math.abs(dy), Math.abs(dz)) > 65504) return null
        if (half) {
          half[4 * i + 1] = dx
          half[4 * i + 2] = dy
          half[4 * i + 3] = dz
        } else {
          out[4 * i + 1] = toHalfFloat(dx)
          out[4 * i + 2] = toHalfFloat(dy)
          out[4 * i + 3] = toHalfFloat(dz)
        }
      }
    }
  }
  return out
}
