// テンソルの階数のサンプル（計算エンジンの core/src/tensors/ranks/）。スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const R = String.raw
const BLUE = '#2d70b3'
const RED = '#c74440'
const GREEN = '#388c46'
const PURPLE = '#6042a6'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) } })
const hidden = { visible: false }

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: 'ケーリーの超行列式とテンソルの階数（実数と複素数）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-4, 4, -3, 3] },
      items: [
        { latex: 's=1', param: 's', options: slider(-2, 2, 0.1) },
        { latex: R`A=\begin{pmatrix}1 & 0\\ 0 & 1\end{pmatrix}`, options: hidden },
        { latex: R`B=\begin{pmatrix}0 & s\\ 1 & 0\end{pmatrix}`, options: hidden },
        { latex: R`\det\left(xA+yB\right)=0`, options: { color: BLUE, lineWidth: 3 } },
        { latex: R`T=\left(1,0\right)\otimes\left(1,0\right)\otimes\left(1,0\right)+\left(1,0\right)\otimes\left(0,1\right)\otimes\left(0,1\right)+s\left(0,1\right)\otimes\left(1,0\right)\otimes\left(0,1\right)+\left(0,1\right)\otimes\left(0,1\right)\otimes\left(1,0\right)`, options: hidden },
        { latex: R`\operatorname{Det}\left(T\right)`, options: { color: BLUE } },
        { latex: R`\operatorname{rank}_{\mathbb{R}}\left(T\right)`, options: { color: RED } },
        { latex: R`\operatorname{rank}_{\mathbb{C}}\left(T\right)`, options: { color: PURPLE } },
      ],
    },
    {
      label: 'テンソルの境界階数（階数 3 と階数 2 の極限）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-0.3, 2.5, -0.6, 6] },
      items: [
        { latex: 'h=1', param: 'h', options: slider(0.1, 2, 0.05) },
        { latex: R`a=\left(1,0\right)`, options: hidden },
        { latex: R`b=\left(0,1\right)`, options: hidden },
        { latex: R`y=\sqrt{3x^2+x^4},\ x>0`, options: { color: BLUE } },
        { latex: R`y=\frac{1}{x},\ x>0`, options: { color: RED } },
        { latex: R`\left(h,\sqrt{3h^2+h^4}\right)`, options: { color: BLUE } },
        { latex: R`\left(h,\frac{1}{h}\right)`, options: { color: RED } },
        { latex: R`\lim_{h\to0}\frac{1}{h}\left(\left(a+hb\right)^{\otimes3}-a^{\otimes3}\right)=a\otimes a\otimes b+a\otimes b\otimes a+b\otimes a\otimes a` },
        { latex: R`T=a\otimes a\otimes b+a\otimes b\otimes a+b\otimes a\otimes a`, options: hidden },
        { latex: R`\underline{\operatorname{rank}}\left(T\right)<\operatorname{rank}\left(T\right)`, options: { color: GREEN } },
      ],
    },
    {
      label: '対称テンソルの階数と 2 変数の 3 次形式',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-4, 4, -3, 3] },
      items: [
        { latex: 's=1', param: 's', options: slider(-2, 2, 0.1) },
        { latex: R`a=\left(1,0\right)`, options: hidden },
        { latex: R`b=\left(0,1\right)`, options: hidden },
        { latex: R`x^3-3sxy^2=0`, options: { color: BLUE, lineWidth: 3 } },
        { latex: R`T=a\otimes a\otimes a-s\left(a\otimes b\otimes b+b\otimes a\otimes b+b\otimes b\otimes a\right)`, options: hidden },
        { latex: R`\operatorname{symform}\left(T\right)`, options: { color: BLUE } },
        { latex: R`\operatorname{rank}_{\mathbb{R}}\left(T\right)`, options: { color: RED } },
        { latex: R`\operatorname{hosvd}\left(T\right)`, options: { color: GREEN } },
      ],
    },
  ],
}
