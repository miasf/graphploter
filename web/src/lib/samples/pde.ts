// 欄「偏微分方程式の解」（文書 23 の ST14。大分類「微分方程式と力学系」）: 熱と波の解を同じ時刻で比べる、
// 進む波と特性線、調和関数、−u″ = f の解の確かめ、波のエネルギーの積分。題名は自分たちの言葉で（文書 23 の 2.5）
import type { SampleGroup } from '../samples'
import { FV17A_PDE } from './fv17a.ts'

const slider = (min: number, max: number, step?: number) => ({ slider: { min, max, ...(step ? { step } : {}), complex: false, stack: false } })

export const GROUP: SampleGroup = {
  field: '微分方程式と力学系',
  title: '偏微分方程式の解',
  samples: [
    {
      label: '熱方程式と波動方程式の解の比較',
      openFolder: true,
      view: { dims: 3, half: 1.6, xy: [0, 3.2, -0.5, 0.5] },
      play: 't',
      items: [
        { latex: String.raw`t=0`, param: 't', options: slider(0, 6.28, 0.01) },
        { latex: String.raw`z=e^{-t}\sin x+\frac12e^{-9t}\sin(3x)`, options: { color: '#c74440', opacity: 0.75 } },
        { latex: String.raw`z=\sin x\cos t+\frac12\sin(3x)\cos(3t)`, options: { color: '#2d70b3' } },
      ],
    },
    {
      label: '進行波と特性線（sin 2π(x − cy)）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 2 },
      items: [
        { latex: String.raw`c=1`, param: 'c', options: slider(-2, 2, 0.05) },
        { latex: String.raw`z=\sin\left(2\pi\left(x-cy\right)\right)`, options: { color: '#2d70b3', heightColor: 'viridis' } },
        { latex: String.raw`x-cy=0`, options: { color: '#000000', lineWidth: 3 } },
      ],
    },
    {
      label: '調和関数の最大値の原理（x³ − 3xy²）',
      view: { dims: 3, half: 1.2 },
      items: [{ latex: String.raw`z=\left(x^3-3xy^2\right)\left\{x^2+y^2\le1\right\}`, options: { color: '#388c46', heightColor: 'viridis' } }],
    },
    {
      label: '1 次元ポアソン方程式（−u″ = cos 2πx の検算）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 1, xy: [-1, 1, -1.3, 1.3] },
      items: [
        { latex: String.raw`C=0`, param: 'C', options: slider(-0.5, 0.5, 0.01) },
        { latex: String.raw`y=\frac{\cos\left(2\pi x\right)}{4\pi^2}+C`, options: { color: '#388c46' } },
        { latex: String.raw`y=-\frac{d^2}{dx^2}\left(\frac{\cos\left(2\pi x\right)}{4\pi^2}+C\right)`, options: { color: '#c74440' } },
      ],
    },
    {
      label: '弦の定常波とエネルギー保存',
      view: { dims: 3, half: 3.2 },
      items: [
        { latex: String.raw`z=\sin x\cos y\left\{0\le x\le\pi\right\}`, options: { color: '#2d70b3', heightColor: 'viridis' } },
        { latex: String.raw`\frac12\int_0^{\pi}\left(\sin^2x\sin^2\left(1\right)+\cos^2x\cos^2\left(1\right)\right)dx`, options: { opacity: 0 } },
      ],
    },
    ...FV17A_PDE,
  ],
}
