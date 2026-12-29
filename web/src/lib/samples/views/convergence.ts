// 誤差の図と傾きのサンプル（文書 30 の DF5）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 1 つ 3 秒以内・題名は自分たちの言葉で・スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const ORANGE = '#fa7e19'

export const SAMPLES: ViewSamples = {
  '数値計算と信号': [
    {
      label: '前進差分と中心差分の誤差',
      flat: true,
      openFolder: true,
      play: 'h',
      view: { dims: 3, half: 3, xy: [-0.6, 3.6, -0.7, 2.1] },
      items: [
        { latex: 'h=1.2', param: 'h', options: { slider: { min: 0.05, max: 1.5, complex: false, stack: false } } },
        { latex: String.raw`f\left(x\right)=\sin\left(x\right)+\frac{x}{3}`, options: { color: BLUE } },
        {
          latex: String.raw`\frac{f\left(1+h\right)-f\left(1\right)}{h}`,
          options: { color: RED, view: { err: true, errWith: 'D', errGuides: '1,2' } },
        },
        { latex: String.raw`D\left(h\right)=\frac{f\left(1+h\right)-f\left(1-h\right)}{2h}`, options: { color: GREEN, visible: false } },
        { latex: String.raw`y=f\left(1\right)+\frac{f\left(1+h\right)-f\left(1\right)}{h}\left(x-1\right)`, options: { color: RED } },
        { latex: String.raw`y=f\left(1-h\right)+\frac{f\left(1+h\right)-f\left(1-h\right)}{2h}\left(x-1+h\right)`, options: { color: GREEN } },
      ],
    },
  ],
  'リーマン和とリーマン積分': [
    {
      label: '数値積分の誤差の次数（台形則・シンプソン則など）',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 2, xy: [-0.35, 2.35, -0.6, 3.4] },
      items: [
        { latex: 'n=4', param: 'n', options: { slider: { min: 1, max: 32, complex: false, stack: false, step: 1, stepExpr: '1' } } },
        { latex: String.raw`f\left(x\right)=1+x\cos\left(x\right)+\frac{x^2}{2}`, options: { color: RED } },
        { latex: String.raw`\Delta=\operatorname{partition}\left(\left[0,2\right],n\right)`, options: { color: BLUE } },
        { latex: String.raw`R\left(f,\Delta\right)`, options: { color: ORANGE, view: { err: true, errRules: 'mid,trap,simpson', errGuides: '1,2,4', graph: false } } },
      ],
    },
  ],
  '極限': [
    {
      label: 'ネイピア数 e への収束の速さ（極限と級数）',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 5, xy: [-0.6, 8.6, -0.5, 4.5] },
      items: [
        { latex: 'n=3', param: 'n', options: { slider: { min: 1, max: 8, complex: false, stack: false, step: 1, stepExpr: '1' } } },
        { latex: String.raw`a_m=\left(1+\frac{1}{m}\right)^m`, options: { color: BLUE, view: { err: true, errWith: 's', errAxes: 'log' } } },
        { latex: String.raw`s_m=\sum_{k=0}^{m}\frac{1}{k!}`, options: { color: RED } },
        { latex: String.raw`y=e`, options: { color: GREEN } },
        { latex: String.raw`\left(n,a_n\right)`, options: { color: BLUE } },
        { latex: String.raw`\left(n,s_n\right)`, options: { color: RED } },
      ],
    },
  ],
}
