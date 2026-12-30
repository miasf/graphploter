// 性質を言葉で書いた行（core/src/property_words.rs）のサンプル。スライダーを動かすと、言葉の行と定義の式の行の真偽が一緒に変わる。
// スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const RED = '#c74440'
const BLUE = '#2d70b3'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) } })

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: '部分空間の判定（傾き 2 の直線と切片 b）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4, xy: [-4, 4, -4, 4] },
      items: [
        { latex: 'b=0', param: 'b', options: slider(-3, 3, 0.5) },
        { latex: String.raw`W=\left\{\left(x,y\right)\in\mathbb R^2\mid y=2x+b\right\}`, options: { color: BLUE } },
        { latex: String.raw`W\text{ は }\mathbb R^2\text{ の部分空間}` },
        { latex: String.raw`\left(0,0\right)\in W` },
        { latex: String.raw`\forall u,v\in W\ u+v\in W` },
      ],
    },
    {
      label: '対角化可能性と固有値の重複（上三角行列）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4, xy: [-4, 4, -3, 3] },
      items: [
        { latex: 'a=2', param: 'a', options: slider(-1, 3, 0.5) },
        { latex: String.raw`A=\begin{pmatrix}1&1\\0&a\end{pmatrix}`, options: { color: BLUE } },
        { latex: String.raw`A\text{ は対角化可能}` },
        { latex: String.raw`a\text{ は }A\text{ の固有値}` },
        { latex: String.raw`\left(1,a-1\right)\text{ は }A\text{ の固有ベクトル}` },
      ],
    },
  ],
  '常微分方程式': [
    {
      label: '微分方程式の解の検証（sin ax と y″ = −4y）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4, xy: [-6.5, 6.5, -2, 2] },
      items: [
        { latex: 'a=2', param: 'a', options: slider(0.5, 3, 0.5) },
        { latex: String.raw`f\left(x\right)=\sin\left(ax\right)`, options: { color: BLUE } },
        { latex: String.raw`f\text{ は }y''=-4y\text{ の解}` },
        { latex: String.raw`\forall x\in\mathbb R\ f''\left(x\right)=-4f\left(x\right)` },
      ],
    },
  ],
  '曲面・曲線': [
    {
      label: '2 直線の平行と垂直（傾き a の直線）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4, xy: [-5, 5, -4, 4] },
      items: [
        { latex: 'a=2', param: 'a', options: slider(-3, 3, 0.5) },
        { latex: String.raw`\ell:y=2x+1`, options: { color: BLUE } },
        { latex: 'm:y=ax-1', options: { color: RED } },
        { latex: String.raw`\text{直線 }\ell\text{ と }m\text{ は平行}` },
        { latex: String.raw`\text{直線 }\ell\text{ と }m\text{ は垂直}` },
      ],
    },
  ],
}
