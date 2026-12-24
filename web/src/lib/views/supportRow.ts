// 劣微分 ∂f(a) の図（文書 41 の CG7。core/src/views/support.rs）の、今の傾き: ⚙ の値、無ければ計算エンジンが選んだ値（つかめる点に付いてくる）
import type { ViewSettings } from './settings.ts'
import type { SceneData } from './scene.ts'

export function supportSlope(view: ViewSettings | undefined, scene: Pick<SceneData, 'handles'> | null | undefined): { slope: [number, number]; plane: boolean } {
  const handles = scene?.handles ?? []
  const slope: [number, number] = [0, 0]
  let plane = false
  for (const h of handles) {
    h.write.forEach((w, k) => {
      if (!w) return
      if ('slide' in w) slope[w.slide === 'slope2' ? 1 : 0] = w.value
      // 2D の、2 変数の傾きの点
      else if ('setting' in w) slope[w.setting === 'slope2' ? 1 : 0] = h.at[k]
      plane ||= ('slide' in w && w.slide === 'slope2') || ('setting' in w && w.setting === 'slope2')
    })
  }
  const own = (key: string, fallback: number) => {
    const v = Number(view?.[key] ?? NaN)
    return Number.isFinite(v) ? v : fallback
  }
  return { slope: [own('slope', slope[0]), own('slope2', slope[1])], plane }
}
