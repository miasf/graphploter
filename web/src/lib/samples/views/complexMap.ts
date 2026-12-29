// 複素関数の写し方（core/src/views/complex_map.rs）のサンプル。欄「等角写像」の終わりに足される。⚙ の鍵（cm…）は views/complexMapRow.ts。
// スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const RED = '#c74440'
const BLUE = '#2d70b3'
const GRAY = '#9a9aa2'
const PURPLE = '#6042a6'

const slider = (min: number, max: number) => ({ slider: { min, max, complex: false, stack: false } })
const R = String.raw

export const SAMPLES: ViewSamples = {
  等角写像: [
    {
      label: '複素微分と z̄ 微分（f(z) = z + k z̄ による小円の像）',
      flat: true,
      play: 'k',
      playFrames: false,
      view: { dims: 3, half: 3, xy: [-0.8, 4.6, -1.8, 1.8] },
      items: [
        { latex: 'k=0.5', param: 'k', options: slider(0, 1.8) },
        { latex: R`f\left(z\right)=z+k\bar z`, options: { color: RED, view: { cm: 'bend', 'panel.cm': 'bend', cmx: 1, cmy: 0, cmh: 0.5, cmt: 45 } } },
        { latex: R`\left|\frac{f_{\bar z}\left(1\right)}{f_z\left(1\right)}\right|`, options: { visible: false } },
      ],
    },
    {
      label: '複素微分できない点の方向微分（g(z) = z² + b z̄）',
      flat: true,
      view: { dims: 3, half: 3, xy: [-1.2, 4.2, -1.2, 2.4] },
      items: [
        { latex: 'b=0.6', param: 'b', options: slider(0, 1.5) },
        { latex: R`g\left(z\right)=z^2+b\bar z`, options: { color: BLUE, view: { cm: 'bend', 'panel.cm': 'bend', cmx: 1, cmy: 0.4, cmh: 0.3, cmt: 0 } } },
      ],
    },
    {
      label: '円板の像の重なりの枚数（f(z) = z³ − 3z）',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 6, xy: [-9, 9, -6, 6] },
      items: [
        { latex: 'a=1.6', param: 'a', options: slider(0.3, 2) },
        { latex: R`f\left(z\right)=z^3-3z`, options: { visible: false } },
        { latex: R`D=\left\{z\in\mathbb{C}\mid\left|z\right|\le a\right\}`, options: { visible: false } },
        { latex: R`f\left(D\right)`, options: { color: BLUE, view: { cm: 'sheets', 'panel.cm': 'sheets', cmu: 2, cmv: 0 } } },
        { latex: R`\left\{z\in\mathbb{C}\mid f'\left(z\right)=0\right\}`, options: { color: GRAY } },
      ],
    },
    {
      label: '市松模様の像と等角性（f(z) = z² + c z̄）',
      flat: true,
      play: 'c',
      view: { dims: 3, half: 3, xy: [-2, 4, -0.8, 3.2] },
      items: [
        { latex: 'c=0.8', param: 'c', options: slider(0, 1.6) },
        { latex: R`f\left(z\right)=z^2+c\bar z`, options: { visible: false } },
        { latex: R`D=\left\{z\in\mathbb{C}\mid0\le\operatorname{Re}z\le1.2,\ 0\le\operatorname{Im}z\le1.2\right\}`, options: { visible: false } },
        { latex: R`f\left(D\right)`, options: { color: PURPLE, view: { cm: 'checker', 'panel.cm': 'checker', cms: 0.2 } } },
      ],
    },
  ],
}
