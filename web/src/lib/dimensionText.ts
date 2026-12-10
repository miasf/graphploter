/**
 * 次元の数を文にする（文書 3 docs/plan-fractal-hyperbolic.md の I4。D12）。
 * 計算エンジンは数だけ返す（MeshResult.dimension の 7 個と、測れなかった理由 dimension_note）。文は画面側で組み立てる（topologyText.ts と同じ形）。
 *
 * ボックス計数の次元は、当てはめる箱の大きさの範囲で数が変わる目安なので、必ず「≈」と段の数を添える（6 章）。
 * 相似次元は、写像が全部相似変換の IFS で、重なりを確かめていないので「重なりが無ければ」を添える。
 */

/** 小数 3 桁（負の数は − にする） */
function fmt(v: number): string {
  return v.toFixed(3).replace('-', '−')
}

/**
 * エンジンの並び `[D, 段の数, R², 箱の小さい方, 大きい方, 相似次元, 境目の画像の一辺の画素数]` と理由から、式の下に出す行。
 * 並びが空（測っていない）なら空
 */
export function dimensionText(v: ArrayLike<number> | undefined, note = ''): string[] {
  if (!v || v.length < 7) return []
  const [d, levels, , , , similarity, pixels] = Array.from(v)
  const lines: string[] = []
  if (Number.isFinite(d)) {
    const how = pixels > 0 ? `境目のボックス計数。${pixels} × ${pixels} 画素・${levels} 段で当てはめ` : `ボックス計数。${levels} 段で当てはめ`
    lines.push(`次元 ≈ ${fmt(d)}（${how}）`)
  } else {
    lines.push(`次元: ${note || '測れません'}`)
  }
  if (Number.isFinite(similarity)) lines.push(`相似次元 ${fmt(similarity)}（重なりが無ければ）`)
  return lines
}
