// 体積の図の奥行きの読み方のサンプル（lib/sight.ts）。押した視線（panel.ray…）と、合計の見せ方を入れて開く
import type { ViewSamples } from './index.ts'

const R = String.raw

export const SAMPLES: ViewSamples = {
  '多次元の図形・関数': [
    {
      label:
        '重なった 2 つの玉を、視線の上の合計で見分ける — p は 2 つを結ぶ線の向き。p を 1.57 に近づけると押した視線の上に山が 2 つ並び、合計は √π/2 ≈ 0.886 からその 2 倍へ増える。⚙ の「奥行きの読み方」を「一番大きい値」にすると、重なっていても 1 つのときと同じ色',
      view: { dims: 3, half: 2.5 },
      items: [
        { latex: 'p=1.57', param: 'p', options: { slider: { min: 0, max: 3.14, complex: false, stack: false, step: 0.01, stepExpr: '0.01' } } },
        {
          latex: R`e^{-4\left(\left(x-1.3\cos p\right)^2+\left(y-1.3\sin p\right)^2+z^2\right)}+e^{-4\left(\left(x+1.3\cos p\right)^2+\left(y+1.3\sin p\right)^2+z^2\right)}`,
          options: {
            color: '#c74440',
            // 視線は y 軸の上を手前から奥へ。深さ 0 は、1 辺 5 の箱を囲む球の端 y = −2.5√3
            view: { 'panel.sight': 'sum', 'panel.rayX': 0, 'panel.rayY': -4.330127019, 'panel.rayZ': 0, 'panel.rayU': 0, 'panel.rayV': 1, 'panel.rayW': 0 },
          },
        },
      ],
    },
  ],
}
