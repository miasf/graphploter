// 閉じた形式と完全な形式のサンプル（文書 39 の WF8）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 穴をまたぐと跳ぶ積分・坂に戻せる k・重なる穴の数。どれも、つかむかスライダーで動く
import type { ViewSamples } from './index.ts'

const BLUE = '#2d70b3'
const GREEN = '#388c46'
const PURPLE = '#6042a6'
const ORANGE = '#fa7e19'
const R = String.raw

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, step, complex: false, stack: false } })

export const SAMPLES: ViewSamples = {
  積分定理: [
    {
      label: '完全形式でない閉形式（2 つの穴のある平面）',
      flat: true,
      playFrames: false,
      view: { dims: 3, half: 3, xy: [-3.6, 3.6, -2.4, 2.4] },
      items: [
        { latex: 'a=2', param: 'a', options: slider(-3, 3, 1) },
        { latex: R`\omega=\frac{\left(x+1\right)dy-y\,dx}{\left(x+1\right)^2+y^2}+\frac{a\left(\left(x-1\right)dy-y\,dx\right)}{\left(x-1\right)^2+y^2}`, options: { visible: false } },
        { latex: R`\omega\text{ は完全形式}`, options: { color: GREEN } },
      ],
    },
    {
      label: '完全形式の条件（ω = dη となる η の存在）',
      flat: true,
      playFrames: false,
      view: { dims: 3, half: 3, xy: [-3.6, 3.6, -2.4, 2.4] },
      items: [
        { latex: 'k=0', param: 'k', options: slider(-1, 3, 0.5) },
        { latex: R`\omega=\left(x+ky\right)dx+x\,dy`, options: { color: BLUE, opacity: 0.4 } },
        { latex: R`\exists\eta\ \left(\omega=d\eta\right)`, options: { color: GREEN } },
      ],
    },
    {
      label: 'ド・ラームコホモロジーと穴の数（2 つの円板）',
      flat: true,
      play: 'c',
      view: { dims: 3, half: 3.5, xy: [-4.2, 4.2, -2.8, 2.8] },
      items: [
        { latex: 'c=2', param: 'c', options: slider(0, 3, 0.05) },
        { latex: R`D=\left\{\left(x,y\right)\mid\left(x+c\right)^2+y^2\le1\right\}`, options: { color: PURPLE, opacity: 0.6 } },
        { latex: R`E=\left\{\left(x,y\right)\mid\left(x-c\right)^2+y^2\le1\right\}`, options: { color: ORANGE, opacity: 0.6 } },
        { latex: R`H^1_{\mathrm{dR}}\left(\mathbb{R}^2\setminus\left(D\cup E\right)\right)` },
      ],
    },
  ],
}
