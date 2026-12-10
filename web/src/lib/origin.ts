// 頂点を送る基準点（文書 3 の K0。`plan-math-notation.md` の N9）。core/src/origin.rs と同じ決まり。
//
// 頂点は 32 ビット（Float32Array）で GPU へ送るので、中心が大きく幅が小さい表示範囲（中心 10⁶・幅 10⁻³）では隣の頂点が同じ数になる。
// 計算エンジンは基準点 o を引いた座標を送り（MeshData.origin）、画面は図形の position を o にする。three.js は位置と行列を
// JS の数（f64）で合成し、カメラからの差だけを GPU に渡すので、大きな数は f64 の側に残る。
// 画面の側で作る線（3D の床の方眼・軸）や点の印（注目する点など）も、同じ決まりの基準点からの差で持つ。
// ふつうの表示範囲では o = 0 で、今と 1 ビットも変わらない（引き算をしない・position を変えない）

/** 中心が幅の何倍より遠いと、基準点を中心にするか */
export const FAR = 1e3

/** 範囲 [lo, hi] を持つもの（表示範囲・計算する範囲） */
export type OriginRange = { xmin: number; xmax: number; ymin: number; ymax: number; zmin?: number; zmax?: number }

export type Origin = [number, number, number]

/** 0 から遠い方へ丸める（Rust の f64::round と同じ。Math.round は ½ を +∞ の側へ丸める） */
function roundAway(v: number): number {
  return Math.sign(v) * Math.round(Math.abs(v))
}

/**
 * 1 つの座標の基準点（範囲 lo〜hi）。中心 c が幅 w の 10³ 倍より遠ければ、c を q = 10^(⌈log₁₀ w⌉ + 1) の倍数に丸めた値、
 * それ以外は 0（格子線・色の段の間隔の倍数なので、相対座標の上で引いても線の位置がずれない）
 */
export function axisOrigin(lo: number, hi: number): number {
  const c = (lo + hi) / 2
  const w = hi - lo
  if (!(Number.isFinite(c) && Number.isFinite(w) && w > 0 && Math.abs(c) > FAR * w)) return 0
  const e = Math.min(300, Math.max(-300, Math.ceil(Math.log10(w)) + 1))
  // 10 の累乗は、整数の指数ならちょうどの数（10⁻ⁿ は割り算で使う）
  return e >= 0 ? roundAway(c / 10 ** e) * 10 ** e : roundAway(c * 10 ** -e) / 10 ** -e
}

/** 範囲 d の基準点。2D 表示（flat）では縦は 0 */
export function chooseOrigin(d: OriginRange, flat: boolean): Origin {
  return [axisOrigin(d.xmin, d.xmax), axisOrigin(d.ymin, d.ymax), flat ? 0 : axisOrigin(d.zmin ?? 0, d.zmax ?? 0)]
}

/** 基準点が 0 か */
export function isZeroOrigin(o: ArrayLike<number> | null | undefined): boolean {
  return !o || (o[0] === 0 && o[1] === 0 && o[2] === 0)
}
