// 量が近づく極限のサンプル（文書 28 の RL3・RL6。まとめて足すのは RL8）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 1 つ 3 秒以内・題名は自分たちの言葉で・スライダーの名前に w・x・y・z・t を使わない
import type { ViewSamples } from './index.ts'

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const ORANGE = '#fa7e19'
const PURPLE = '#6042a6'

export const SAMPLES: ViewSamples = {
  '極限': [
    {
      label: '2変数関数の極限と方向（円周上の値の範囲）',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 1 },
      items: [
        { latex: 'm=0.5', param: 'm', options: { slider: { min: -4, max: 4, complex: false, stack: false } } },
        { latex: String.raw`\lim_{x^2+y^2\to0}\frac{x^2-y^2}{x^2+2y^2}`, options: { color: RED } },
        { latex: String.raw`y=mx`, options: { color: BLUE } },
        { latex: String.raw`\frac{1-m^2}{1+2m^2}`, options: { color: BLUE } },
      ],
    },
    {
      label: 'eᶜ の極限表示（正負を交互にとる数列）',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 2, xy: [-0.6, 0.6, -0.4, 5] },
      items: [
        { latex: 'c=1', param: 'c', options: { slider: { min: 0.2, max: 1.5, complex: false, stack: false } } },
        { latex: String.raw`a_n=\frac{\left(-1\right)^n}{n}`, options: { visible: false } },
        { latex: String.raw`\lim_{a_n\to0}\left(1+ca_n\right)^{\frac{1}{a_n}}`, options: { color: RED } },
        { latex: String.raw`y=e^c`, options: { color: GREEN } },
      ],
    },
    {
      label: '2変数関数の極限の有無（分母の y⁴ と y⁶）',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 1 },
      items: [
        { latex: String.raw`\lim_{x^2+y^2\to0}\frac{xy^3}{x^2+y^4}`, options: { color: BLUE } },
        { latex: String.raw`\lim_{x^2+y^2\to0}\frac{xy^3}{x^2+y^6}`, options: { color: RED } },
        { latex: String.raw`x=y^3`, options: { color: GREEN } },
      ],
    },
    {
      label: '2変数関数の無限遠での極限（方向による違い）',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 5 },
      items: [
        { latex: 'c=0.5', param: 'c', options: { slider: { min: 0, max: 2, complex: false, stack: false, step: 0.1, stepExpr: '0.1' } } },
        { latex: String.raw`\lim_{\left\|\left(x,y\right)\right\|\to\infty}\frac{cx^2+y^2+5}{x^2+y^2}`, options: { color: RED } },
      ],
    },
  ],
  // 分割の幅を 0 に近づける極限（RL6）
  'リーマン和とリーマン積分': [
    {
      label: 'リーマン和の極限（不等分割と任意の代表点）',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 2.4, xy: [-0.4, 4.4, -0.4, 2.8] },
      items: [
        { latex: 'c=1.2', param: 'c', options: { slider: { min: 0.2, max: 2, complex: false, stack: false } } },
        { latex: String.raw`f\left(x\right)=\frac{x}{4}+c\sin^2\left(x\right)`, options: { color: RED } },
        { latex: String.raw`\Delta=\left[0,1.1,1.6,3,4\right]`, options: { color: BLUE } },
        { latex: String.raw`\zeta_k\in\left[x_{k-1},x_k\right]`, options: { visible: false, view: { pick: 'random' } } },
        { latex: String.raw`\lim_{\left|\Delta\right|\to0}R\left(f,\Delta,\zeta\right)`, options: { color: ORANGE } },
      ],
    },
    {
      label: '代表点によって極限が決まらないリーマン和',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 1, xy: [-0.15, 1.15, -0.2, 1.7] },
      items: [
        { latex: 'h=1', param: 'h', options: { slider: { min: 0, max: 1, complex: false, stack: false, step: 0.1, stepExpr: '0.1' } } },
        { latex: String.raw`\Delta=\left[0,0.3,0.6,1\right]`, options: { color: BLUE } },
        { latex: String.raw`\zeta_k\in\left[x_{k-1},x_k\right]`, options: { visible: false, view: { pick: 'any' } } },
        { latex: String.raw`\lim_{\left|\Delta\right|\to0}R\left(\frac{x}{2}+h\mathbf{1}_{\mathbb{Q}}\left(x\right),\Delta,\zeta\right)`, options: { color: ORANGE } },
        { latex: String.raw`y=\frac{x}{2}`, options: { color: GREEN } },
        { latex: String.raw`y=\frac{x}{2}+h`, options: { color: RED } },
      ],
    },
    {
      label: '最大の幅が 0 に近づかない分割のリーマン和',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 1, xy: [-0.15, 1.15, -0.2, 1.2] },
      items: [
        { latex: 'n=4', param: 'n', options: { slider: { min: 1, max: 40, complex: false, stack: false, step: 1, stepExpr: '1' } } },
        { latex: String.raw`f\left(x\right)=x^2`, options: { color: RED } },
        { latex: String.raw`x_k=\begin{cases}0&k=0\\\frac{1}{2}+\frac{k-1}{2n}&k>0\end{cases}`, options: { visible: false } },
        { latex: String.raw`\Delta=\left\{x_k\right\}_{k=0}^{n+1}`, options: { color: BLUE } },
        { latex: String.raw`R\left(f,\Delta\right)`, options: { color: ORANGE } },
        { latex: String.raw`\lim_{n\to\infty}R\left(f,\Delta\right)`, options: { color: PURPLE, view: { show: 'none' } } },
        { latex: String.raw`\lim_{\left|\Delta\right|\to0}R\left(f,\Delta\right)`, options: { color: GREEN, view: { show: 'none' } } },
      ],
    },
  ],
}
