// 色の段（帯。文書 12 の IV2）: 色の対応表に入れる前の値を、段の真ん中の値に置き換える。
//
// 段の境はきりの良い値（1, 2, 2.5, 5 × 10^k の倍数。D5）で、0 は必ず境になる。曲面はシェーダー（surfaceMaterial.ts の gBand）が
// 同じ置き換えをし、曲線の頂点の色（Viewer.ts の colorCurve）と式の下の色の帯は、ここの関数を使う。

/** きりの良い段の幅の候補（10^k 倍して使う） */
const NICE = [1, 2, 2.5, 5]

/**
 * きりの良い段の幅: 範囲 [lo, hi] をおよそ n 段に分ける幅 (hi − lo) / n に、比の対数で最も近い 1, 2, 2.5, 5 × 10^k。
 * 範囲が空・n が正でなければ 0（なめらか）
 */
export function bandStep(lo: number, hi: number, n: number): number {
  const raw = (hi - lo) / n
  if (!(raw > 0) || !Number.isFinite(raw)) return 0
  const e = Math.floor(Math.log10(raw))
  let best = 0
  let bestDist = Infinity
  for (const k of [e - 1, e, e + 1]) {
    for (const m of NICE) {
      const s = m * 10 ** k
      const d = Math.abs(Math.log(s / raw))
      // 同じ近さなら小さいほう（細かい段）を選ぶ。浮動小数点の丸めで選ぶものが揺れないよう、わずかな差は同じとみなす
      if (d < bestDist - 1e-9) {
        best = s
        bestDist = d
      }
    }
  }
  return roundStep(best)
}

/** 10^k を掛けた丸め誤差（0.1 × 2.5 = 0.25000000000000006 など）を取る */
function roundStep(s: number): number {
  return Number(s.toPrecision(12))
}

/** 段の真ん中の値 (floor(v / step) + ½) · step。step が正でなければ v のまま（シェーダーの gBand と同じ） */
export function bandValue(v: number, step: number): number {
  if (!(step > 0)) return v
  return (Math.floor(v / step) + 0.5) * step
}

/** 範囲 [lo, hi] に入る段の境（step の倍数。両端を含む）。小さい順 */
export function bandEdges(lo: number, hi: number, step: number): number[] {
  if (!(step > 0) || !(hi >= lo)) return []
  const eps = 1e-9
  const a = Math.ceil(lo / step - eps)
  const b = Math.floor(hi / step + eps)
  if (b - a > 10000) return []
  // ほぼ一定の値（速さ 1 の一様な流れなど）: 幅が丸め誤差ほどで、番号が 2⁵³ を超えると k + 1 が k のまま終わらない
  if (!(Math.max(Math.abs(a), Math.abs(b)) < Number.MAX_SAFE_INTEGER)) return []
  const out: number[] = []
  // 倍数を掛けて作り、丸め誤差と −0 を取る
  for (let k = a; k <= b; k++) out.push(k === 0 ? 0 : Number((k * step).toPrecision(12)))
  return out
}

/**
 * 0〜1 に直した値 t を n 等分した段の真ん中（対数の目盛りのとき。D5 の「対数の目盛りのときだけ N 等分」）。
 * シェーダーでは uBandStep に −n を入れて区別する
 */
export function bandT(t: number, n: number): number {
  if (!(n > 0)) return t
  return (Math.floor(t * n) + 0.5) / n
}

/** およその段の数の既定（D5）と、選べる範囲 */
export const BANDS_DEFAULT = 8
export const BANDS_MIN = 4
export const BANDS_MAX = 16
