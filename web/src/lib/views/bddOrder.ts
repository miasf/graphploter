// 決定図の変数の順（⚙ の bddorder。文書 32 の BA9）: 変数の番号の並び

/** i 番目を、隣（by = −1 なら上、1 なら下）と入れ替えた並び。端なら、そのまま */
export function moved(order: readonly number[], i: number, by: -1 | 1): number[] {
  const out = [...order]
  const j = i + by
  if (i < 0 || j < 0 || i >= out.length || j >= out.length) return out
  ;[out[i], out[j]] = [out[j], out[i]]
  return out
}

export const sameOrder = (a: readonly number[], b: readonly number[]): boolean => a.length === b.length && a.every((v, k) => v === b[k])
