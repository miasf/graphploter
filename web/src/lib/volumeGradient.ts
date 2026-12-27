/// <reference lib="es2025.float16" />
// 計算 Worker に描画ライブラリ全体を取り込まず、半精度の変換だけを使う。
import { DataUtils } from 'three/src/extras/DataUtils.js'

/**
 * GPU に渡す半精度の数（6e−8 〜 65504）に収めるための単位（2 のべき。値をこれで割って渡し、シェーダーで掛けて戻す）。ふつうの大きさなら 1。
 * 値の 9 割の大きさで決める（1/r² の極のような、わずかな所の大きな値には合わせない。はみ出した値は端の値になる）
 */
export function valueUnit(values: ArrayLike<number>): number {
  const step = Math.max(1, Math.floor(values.length / 8000)) | 1
  const seen: number[] = []
  let max = 0
  for (let i = 0; i < values.length; i++) {
    const v = Math.abs(values[i])
    if (!(v < Infinity)) continue
    if (v > max) max = v
    if (i % step === 0) seen.push(v)
  }
  if (max === 0 || (max >= 0.06 && max <= 65504)) return 1
  seen.sort((a, b) => a - b)
  const most = max > 65504 ? (seen[Math.floor(0.9 * seen.length)] ?? max) : max
  // 32 ビットの数で逆数も表せる範囲に
  return most > 0 ? 2 ** Math.min(100, Math.max(-100, Math.ceil(Math.log2(most / 1024)))) : 1
}

/** 半精度の数では、大きい値と小さい値を一緒に表せないか（e^(x+y+z) など）。32 ビットのテクスチャを使える GPU では、そのまま渡す */
export function tooWide(values: ArrayLike<number>, unit: number): boolean {
  if (unit <= 1) return false
  const step = Math.max(1, Math.floor(values.length / 8000)) | 1
  let [low, all] = [0, 0]
  for (let i = 0; i < values.length; i += step) {
    const v = Math.abs(values[i])
    if (!(v < Infinity) || v === 0) continue
    all++
    if (v < 1e-4 * unit) low++
  }
  return low > 0.05 * all
}

// 実数の伝達関数では、格子の値と中心差分をまとめて 1 回で読めるようにする。
// 元のテクスチャと同じ半精度にしてから差を取る。正規化は補間の後（ぼやけた面の幅にも勾配の長さが必要）。
// 欠けた格子ではマスクで割った後の差、複素数では絶対値を取った後の差が必要なので従来の読み方に戻す。
export function volumeGradient(values: Float32Array, n: number, unit = 1): Uint16Array | null {
  if (unit !== 1) values = values.map((v) => v / unit)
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
