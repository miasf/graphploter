// 教材の図のサンプル: 上端を動かす積分・縁と中の積分を並べる図・級数の収束する範囲（ボタンは views/lessonRow.ts）。
// 欄の題名（samples.ts の OLD_SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。どの欄に出るかは placement.ts
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) } })
const R = String.raw
const BLUE = '#2d70b3'
const GREEN = '#388c46'

export const SAMPLES: ViewSamples = {
  'リーマン和とリーマン積分': [
    {
      label: '微分積分学の基本定理（面積の変化率と接線）',
      flat: true,
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 7, xy: [-6.5, 7.5, -2, 3] },
      items: [
        { latex: 'a=2', param: 'a', options: slider(-6, 7, 0.1) },
        { latex: R`F\left(x\right)=\int_0^x\sin t\,dt`, options: { color: BLUE, view: { upto: true, upx: 2 }, fieldExprs: { 'view.upx': 'a' } } },
      ],
    },
  ],
  '積分定理': [
    {
      label: 'グリーンの定理（穴のある円板と縁の向き）',
      flat: true,
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 3, xy: [-3.6, 3.6, -2.5, 2.5] },
      items: [
        { latex: 'a=1', param: 'a', options: slider(0.25, 1.75, 0.25) },
        { latex: R`F\left(x,y\right)=\left(-y,x\right)`, options: { visible: false } },
        { latex: R`D=\left\{\left(x,y\right)\mid a^2\le x^2+y^2\le4\right\}`, options: { visible: false } },
        { latex: R`\oint_{\partial D}F\cdot d\mathbf{r}=\iint_D\nabla\times F\,dA`, options: { color: GREEN, view: { sides: true } } },
      ],
    },
    {
      label: 'ストークスの定理（半球の縁での循環）',
      flat: false,
      openFolder: true,
      view: { dims: 3, half: 1.8 },
      items: [
        { latex: R`F\left(x,y,z\right)=\left(-y,x,0\right)`, options: { visible: false } },
        { latex: R`S=\left\{\left(x,y,z\right)\mid x^2+y^2+z^2=1,z\ge0\right\}`, options: { visible: false } },
        { latex: R`\oint_{\partial S}F\cdot d\mathbf{r}`, options: { color: GREEN, view: { sides: true } } },
      ],
    },
  ],
  '極限': [
    {
      label: 'べき級数の収束域と端点（Σxⁿ/n）',
      flat: true,
      openFolder: true,
      play: 'N',
      view: { dims: 3, half: 2.5, xy: [-2.2, 2.2, -2, 4] },
      items: [
        { latex: 'N=4', param: 'N', options: slider(1, 24, 1) },
        { latex: R`\sum_{n=1}^{\infty}\frac{x^n}{n}`, options: { color: BLUE, view: { pscircle: true, psband: true, psdraw: 'both', psn: 4 }, fieldExprs: { 'view.psn': 'N' } } },
      ],
    },
  ],
}
