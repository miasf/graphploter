// 曲面の面積を座標面ごとの寄与に分けた図の、座標面の名前。計算エンジン（core/src/areas/surface.rs）が、絵の見出しの knobs に入れて知らせる
import type { PlotItem } from '../types'

/** 座標面の名前（「xy」「xz」…）。塗っていなければ空 */
export function areaKeys(item: Pick<PlotItem, 'scene'>): string[] {
  const names = item.scene?.feature === 'surface_area' ? item.scene.knobs?.find((k) => k.key === 'areakeys')?.name : undefined
  return names ? names.split(',') : []
}
