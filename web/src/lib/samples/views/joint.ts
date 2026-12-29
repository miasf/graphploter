// 2 つの量の点の図の見方と、ばらつく曲線の分位の帯のサンプル（文書 30 の DF2）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 題と式は自分たちのもの。どれもスライダーで動く
import type { SampleItem } from '../../samples.ts'
import type { ViewSamples } from './index.ts'

const hidden = { visible: false }
const R = String.raw
const slider = (name: string, value: number, min: number, max: number, step: number): SampleItem => ({
  latex: `${name}=${value}`,
  param: name,
  options: { slider: { min, max, step, complex: false, stack: false } },
})

export const SAMPLES: ViewSamples = {
  '確率・統計・情報': [
    {
      label: '条件付き分布（相関のある正規分布と X の範囲）',
      flat: true,
      play: 'k',
      view: { dims: 3, half: 4.4, xy: [-4, 6, -4, 5] },
      items: [
        slider('k', 0.8, -0.95, 0.95, 0.05),
        { latex: R`X,W\sim N\left(0,1\right)`, options: hidden },
        { latex: R`Y=kX+\sqrt{1-k^2}W`, options: hidden },
        { latex: R`\left(X,Y\right)`, options: { color: '#2d70b3', view: { n: 4000, jointSides: 'smooth', jointPick: 'x', jointFrom: 1, jointTo: 1.5 } } },
        { latex: 'y=kx', options: { color: '#388c46' } },
      ],
    },
  ],
  '物理': [
    {
      label: '投げ上げ運動の不確かさ（初速度のばらつき）',
      flat: true,
      play: 's',
      view: { dims: 3, half: 4, xy: [-0.4, 3, -3, 8] },
      items: [
        slider('s', 1, 0, 3, 0.1),
        { latex: R`X\sim N\left(0,1\right)`, options: hidden },
        { latex: R`y=\left(10+sX\right)x-\frac{9.8}{2}x^2`, options: { color: '#2d70b3', view: { bands: true, bandsPaths: 8 } } },
        { latex: 'y=0', options: { color: '#888888' } },
      ],
    },
  ],
  '数値計算と信号': [
    {
      label: '円板上の一様分布（半径 U^p の選び方）',
      flat: true,
      play: 'p',
      view: { dims: 3, half: 1.5, xy: [-1.3, 1.7, -1.3, 1.7] },
      items: [
        slider('p', 1, 0.1, 1.5, 0.05),
        { latex: R`U,V\sim U\left(0,1\right)`, options: hidden },
        { latex: R`\left(U^p\cos\left(2\pi V\right),U^p\sin\left(2\pi V\right)\right)`, options: { color: '#2d70b3', view: { n: 12000, jointTiles: 'hex', jointTile: 0.125, jointSides: 'bars', width: 0.1 } } },
        { latex: 'x^2+y^2=1', options: { color: '#c74440' } },
      ],
    },
  ],
}
