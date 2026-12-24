// 行列式の項の図（文書 35 の DT1）を持つ行かの見分け。部品（.svelte）を読み込まないので、テストからも使える
import type { PlotItem } from '../types'

/** n 次の行列の、置換ごとの項の図を持つ行か（コマの数は n!） */
export function hasTerms(item: Pick<PlotItem, 'scene'>, n: number): boolean {
  let all = 1
  for (let k = 2; k <= n; k++) all *= k
  return item.scene?.feature === 'permutation' && item.scene.frames?.times.length === all
}
