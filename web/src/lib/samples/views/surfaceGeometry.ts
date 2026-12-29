// 曲面の法線・主方向・平行移動のサンプル（文書 30 の DF6）。面の行の ⚙（options.view）だけで重ねる。
// 欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。題は自分たちの言葉で
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step = 0.01) => ({
  slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) },
})
const R = String.raw

const RED = '#c74440'
const BLUE = '#2d70b3'

export const SAMPLES: ViewSamples = {
  '曲面・曲線': [
    {
      label: '楕円体の曲率線と臍点',
      view: { dims: 3, half: 3.3 },
      items: [
        { latex: 'a=1.4', param: 'a', options: slider(0.6, 2) },
        {
          latex: R`\frac{x^2}{9}+\frac{y^2}{4}+\frac{z^2}{a^2}=1`,
          options: { color: BLUE, opacity: 0.55, view: { principal: true, spot0: 1.6, spot1: -1.3, spot2: 0.8 } },
        },
      ],
    },
  ],
  名前のある曲面: [
    {
      label: 'ガウス写像（トーラスの法線と向きの反転）',
      view: { dims: 3, half: 3.2 },
      items: [
        { latex: 'b=2', param: 'b', options: slider(1.2, 2.2) },
        {
          latex: R`\left(\left(b+\cos v\right)\cos u,\left(b+\cos v\right)\sin u,\sin v\right)`,
          options: { color: BLUE, opacity: 0.55, view: { normals: true, spot0: 5.2, spot1: 0.6, patch: 0.1 } },
        },
      ],
    },
  ],
  物理: [
    {
      label: 'フーコーの振り子（緯線に沿う平行移動）',
      view: { dims: 3, half: 1.35 },
      items: [
        { latex: 'p=0.6', param: 'p', options: slider(0, 1.4) },
        {
          latex: R`\left(\cos v\cos u,\cos v\sin u,\sin v\right)`,
          options: {
            color: RED,
            opacity: 0.5,
            ranges: { u: ['0', R`2\pi`], v: [R`-\frac{\pi}{2}`, R`\frac{\pi}{2}`] },
            view: { carry: true, curve: '(t,p)', 'panel.curveLatex': R`\left(t,p\right)`, dir: 90 },
          },
        },
      ],
    },
  ],
}
