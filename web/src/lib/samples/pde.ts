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
      label: '熱方程式と波動方程式の解を同じ初めの形 sin x + ½ sin 3x から（t を ▶）— 熱（赤）は細かい山から先に消えて低くなり、波（青）は形を変えながら揺れ続ける',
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
      label: '進む波 sin 2π(x − cy)（y が時間）— 色の縞は特性線 x − cy = 0（黒）と平行で、c を変えると縞の傾き（波の速さ）が変わる',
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
      label: '調和関数 x³ − 3xy²（単位円板の上。サルの鞍）— 中に山も谷も無く、いちばん高い所と低い所は円の縁にある（最大値の原理）',
      view: { dims: 3, half: 1.2 },
      items: [{ latex: String.raw`z=\left(x^3-3xy^2\right)\left\{x^2+y^2\le1\right\}`, options: { color: '#388c46', heightColor: 'viridis' } }],
    },
    {
      label: '−u″ = cos 2πx の解を確かめる — u = cos(2πx)/(4π²) + C（緑。小さな波）を 2 回微分して符号を変えると、C によらず高さ 1・周期 1 の cos 2πx になる（赤）',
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
      label: '弦の定常波 u = sin x cos y（y が時間）のエネルギー ½∫₀^π (u_t² + u_x²) dx — y = 1 の時刻で π/4（緑の枠の高さ）。どの時刻で測っても同じ値（エネルギーの保存）',
      view: { dims: 3, half: 3.2 },
      items: [
        { latex: String.raw`z=\sin x\cos y\left\{0\le x\le\pi\right\}`, options: { color: '#2d70b3', heightColor: 'viridis' } },
        { latex: String.raw`\frac12\int_0^{\pi}\left(\sin^2x\sin^2\left(1\right)+\cos^2x\cos^2\left(1\right)\right)dx`, options: { opacity: 0 } },
      ],
    },
    ...FV17A_PDE,
  ],
}
