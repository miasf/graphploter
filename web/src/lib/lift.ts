// 高さの色と持ち上げ（文書 12 の IV3）の、画面にも計算エンジンにも依らない計算。
//
// 持ち上げ λ（0〜1）: 点 (x, y, z) を (x, y, z₀ + λ(z − z₀)) に描く（Viewer.ts の setLift。3D オブジェクトの縦の拡大で、頂点は書き換えない）。
// 高さの色の範囲（D7）: 図形の高さのうち、縦の表示範囲に入るものの最小〜最大（発散型は ±最大）。

/** 持ち上げの基準の高さ z₀（D8）: 縦の表示範囲に 0 が入っていれば 0、入っていなければ近いほうの端 */
export function liftBase(zmin: number, zmax: number): number {
  return Math.min(zmax, Math.max(zmin, 0))
}

/** 持ち上げ λ を、拡大に使える値にする（0 ちょうどでは法線が求まらず面が黒くなるので 10⁻³ で止める。無し・NaN は 1） */
export function liftScale(lambda: number | undefined): number {
  if (lambda === undefined || !Number.isFinite(lambda)) return 1
  return Math.min(1, Math.max(1e-3, lambda))
}

/**
 * 高さの色の範囲（D7）: values の stride おきの offset 番目（高さ）のうち、[lo, hi] に入る有限な値の最小〜最大。
 * signed なら 0 を真ん中にした ±最大。入る値が無い・幅が 0 なら null（呼ぶ側は縦の表示範囲を使う）
 */
export function heightRange(
  values: ArrayLike<number>,
  lo: number,
  hi: number,
  signed = false,
  stride = 3,
  offset = 2,
): [number, number] | null {
  let a = Infinity
  let b = -Infinity
  for (let i = offset; i < values.length; i += stride) {
    const v = values[i]
    if (!(v >= lo && v <= hi)) continue
    if (v < a) a = v
    if (v > b) b = v
  }
  if (!(a <= b)) return null
  if (signed) {
    const m = Math.max(Math.abs(a), Math.abs(b))
    return m > 0 ? [-m, m] : null
  }
  return b > a ? [a, b] : null
}
