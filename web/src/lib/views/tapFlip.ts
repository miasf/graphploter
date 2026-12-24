// 図のかたまりをたたいたときに ⚙ へ書き込む値。ふつうは「鍵 = 番号」。鍵の終わりが ~ なら、番号を並びに出し入れする
// （格子の頂点・辺の反転 `ebflipv~`。文書 32 の BA11。core/src/views/edge_bits/grid.rs）
import type { ViewSettings } from './settings.ts'

/** 空白区切りの番号の並びに、番号 k があれば外し、無ければ足す。空になれば undefined（既定に戻す） */
export function toggled(list: unknown, k: number): string | undefined {
  const now = String(list ?? '').split(/\s+/).filter(Boolean)
  const next = now.includes(String(k)) ? now.filter((v) => v !== String(k)) : [...now, String(k)]
  // 1 つだけの並びも文のまま持つ（数にすると、並びの途中と形が変わるので）
  return next.length > 0 ? next.join(' ') : undefined
}

export function tapPatch(set: readonly (readonly [string, number])[], view: ViewSettings | undefined): Record<string, number | string | undefined> {
  return Object.fromEntries(set.map(([key, k]) => (key.endsWith('~') ? [key.slice(0, -1), toggled(view?.[key.slice(0, -1)], k)] : [key, k])))
}
