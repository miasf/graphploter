// 教科書の値と文の残り（文書 33）のサンプル。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
import type { ViewSamples } from './index.ts'

const BLUE = '#2d70b3'
const RED = '#c74440'
const GREEN = '#388c46'
const PURPLE = '#6042a6'
const GRAY = '#888888'
const BLACK = '#000000'
const R = String.raw

const slider = (min: number, max: number, step?: number) => ({ slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) } })
const hidden = { visible: false }

export const SAMPLES: ViewSamples = {
  'リーマン和とリーマン積分': [
    {
      label: '和集合と共通部分の面積（2 つの円板）',
      flat: true,
      play: 'd',
      view: { dims: 3, half: 3, xy: [-1.6, 4.4, -2.1, 2.1] },
      items: [
        { latex: 'd=1', param: 'd', options: slider(0, 3, 0.25) },
        { latex: R`A=\left\{\left(x,y\right)\mid x^2+y^2\le1\right\}`, options: { color: BLUE } },
        { latex: R`B=\left\{\left(x,y\right)\mid\left(x-d\right)^2+y^2\le1\right\}`, options: { color: GREEN } },
        { latex: R`\iint_{A\cup B}1\,dA`, options: { color: BLACK } },
        { latex: R`\iint_{A\cap B}1\,dA`, options: { color: RED } },
      ],
    },
  ],
  '極限': [
    {
      label: 'ln(1 + x) のテイラー展開と収束する範囲',
      flat: true,
      play: 'n',
      view: { dims: 3, half: 3, xy: [-1.8, 3.2, -2.6, 2.2] },
      items: [
        { latex: 'n=3', param: 'n', options: slider(1, 12, 1) },
        { latex: R`f\left(x\right)=\ln\left(1+x\right)`, options: { color: GRAY, lineWidth: 2 } },
        { latex: R`y=\sum_{k=0}^{\infty}\frac{f^{(k)}\left(0\right)}{k!}x^k`, options: { color: GREEN, lineWidth: 6 } },
        { latex: R`y=\sum_{k=0}^{n}\frac{f^{(k)}\left(0\right)}{k!}x^k`, options: { color: RED } },
      ],
    },
    {
      label: '2 つの関数の大きい方と微分できない点（max）',
      flat: true,
      play: 'c',
      view: { dims: 3, half: 3, xy: [-2.4, 3.2, -3.4, 4] },
      items: [
        { latex: 'c=0', param: 'c', options: slider(-1, 0.25, 0.05) },
        { latex: R`g\left(x\right)=\max\left(x,x^2+c\right)`, options: hidden },
        { latex: R`y=x^2+c`, options: { color: GRAY, lineWidth: 1 } },
        { latex: R`y=x`, options: { color: GRAY, lineWidth: 1 } },
        { latex: R`y=g\left(x\right)`, options: { color: RED, lineWidth: 4 } },
        { latex: R`y=g'\left(x\right)`, options: { color: PURPLE } },
      ],
    },
  ],
  '数列': [
    {
      label: '級数 Σ1/k² の部分和の上限（π²/6）',
      flat: true,
      play: 'c',
      view: { dims: 3, half: 10, xy: [-0.25, 2.25, 0.85, 2.15] },
      items: [
        { latex: 'c=2', param: 'c', options: slider(1.2, 2, 0.05) },
        { latex: R`\left\{\left(\frac{n}{10},\sum_{k=1}^{n}\frac{1}{k^2}\right)\mid n\in\left\{1,\dots,20\right\}\right\}`, options: { color: BLUE } },
        { latex: R`y=\frac{\pi^2}{6}`, options: { color: PURPLE, lineWidth: 1 } },
        { latex: 'y=c', options: { color: RED, lineWidth: 3 } },
        { latex: R`\forall n\in\mathbb N,\ \sum_{k=1}^{n}\frac{1}{k^2}<c`, options: { color: BLACK } },
      ],
    },
    {
      label: '相乗平均の極限（等分点の積と 4/e）',
      flat: true,
      play: 'c',
      view: { dims: 3, half: 10, xy: [-0.25, 3.3, 0.7, 2.7] },
      items: [
        { latex: 'c=1', param: 'c', options: slider(0.25, 2, 0.25) },
        { latex: R`\left\{\left(\frac{n}{10},\left(\prod_{k=1}^{n}\left(1+\frac{ck}{n}\right)\right)^{\frac{1}{n}}\right)\mid n\in\left\{1,\dots,30\right\}\right\}`, options: { color: BLUE } },
        { latex: R`y=e^{\int_0^1\ln\left(1+cx\right)dx}`, options: { color: RED } },
        { latex: R`\lim_{n\to\infty}\left(\prod_{k=1}^{n}\left(1+\frac{k}{n}\right)\right)^{\frac{1}{n}}`, options: { color: BLACK, visible: false } },
      ],
    },
  ],
  'ベクトル・行列': [
    {
      label: '回転と拡大縮小の反復（点列 Aⁿv のらせん）',
      flat: true,
      play: 's',
      view: { dims: 3, half: 5, xy: [-6, 6, -4.5, 4.5] },
      items: [
        { latex: 's=0.95', param: 's', options: slider(0.8, 1.05, 0.01) },
        { latex: 'q=0.4', param: 'q', options: slider(0.1, 3, 0.1) },
        { latex: R`A=s\begin{pmatrix}\cos q&-\sin q\\\sin q&\cos q\end{pmatrix}`, options: hidden },
        { latex: R`v=\left(4,0\right)`, options: { color: RED } },
        { latex: R`\left\{A^nv\mid n\in\mathbb N\right\}`, options: { color: BLUE } },
      ],
    },
  ],
}
