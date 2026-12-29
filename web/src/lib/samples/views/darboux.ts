// 上積分・下積分・振れ幅・全変動・スティルチェス積分のサンプル（文書 28 の RL4b）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 1 つ 3 秒以内・題名は自分たちの言葉で・スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const PURPLE = '#6042a6'
const ORANGE = '#fa7e19'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) } })

export const SAMPLES: ViewSamples = {
  'リーマン和とリーマン積分': [
    {
      label: '上積分と下積分（不連続点をもつ可積分関数）',
      flat: true,
      openFolder: true,
      playFrames: true,
      view: { dims: 3, half: 2, xy: [-0.25, 3.35, -0.4, 3.1] },
      items: [
        { latex: 'h=1', param: 'h', options: slider(0, 1.5, 0.1) },
        { latex: String.raw`f\left(x\right)=\frac{x^2}{6}+h\left\lfloor\frac{x}{1.6}\right\rfloor`, options: { color: RED } },
        { latex: String.raw`\overline{\int_{0}^{3}}f\left(x\right)\,dx`, options: { color: BLUE } },
        { latex: String.raw`\underline{\int_{0}^{3}}f\left(x\right)\,dx`, options: { color: GREEN, visible: false } },
      ],
    },
    {
      label: 'リーマン積分できない関数（上積分と下積分の差）',
      flat: true,
      openFolder: true,
      playFrames: true,
      view: { dims: 3, half: 2, xy: [-0.2, 2.3, -0.3, 2.2] },
      items: [
        { latex: 'b=1.6', param: 'b', options: slider(0.2, 2, 0.1) },
        { latex: String.raw`f\left(x\right)=x\mathbf{1}_{\mathbb{Q}}\left(x\right)`, options: { color: RED, visible: false } },
        { latex: String.raw`\overline{\int_{0}^{b}}f\left(x\right)\,dx`, options: { color: BLUE } },
        { latex: String.raw`\underline{\int_{0}^{b}}f\left(x\right)\,dx`, options: { color: GREEN, visible: false } },
      ],
    },
    {
      label: '関数の振動量と不連続点',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 3, xy: [-2.6, 3.6, -1.6, 3] },
      items: [
        { latex: 'a=1', param: 'a', options: slider(-2, 3, 0.25) },
        { latex: String.raw`f\left(x\right)=\frac{\left\lfloor x\right\rfloor}{2}+\sin x`, options: { color: BLUE } },
        { latex: String.raw`\omega_{f}\left(a\right)`, options: { color: RED } },
        { latex: String.raw`y=\omega_{f}\left(x\right)`, options: { color: ORANGE } },
      ],
    },
    {
      label: '全変動と有界変動関数（sin x と x² sin(1/x) など）',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 3, xy: [-0.4, 6.6, -1.5, 4.6] },
      items: [
        { latex: 'b=6', param: 'b', options: slider(0.5, 6.2, 0.1) },
        { latex: String.raw`f\left(x\right)=\sin x`, options: { color: BLUE, visible: false } },
        { latex: String.raw`V_{0}^{b}\left(f\right)`, options: { color: PURPLE, view: { path: 'both' } } },
        { latex: String.raw`g\left(x\right)=x^2\sin\frac{1}{x}`, options: { color: GREEN, visible: false } },
        { latex: String.raw`V_{0}^{1}\left(g\right)`, options: { color: GREEN } },
        { latex: String.raw`h\left(x\right)=x\sin\frac{1}{x}`, options: { color: ORANGE, visible: false } },
        { latex: String.raw`V_{0}^{1}\left(h\right)`, options: { color: ORANGE } },
      ],
    },
    {
      label: 'スティルチェス積分（床関数を含む重み）',
      flat: true,
      openFolder: true,
      playFrames: false,
      view: { dims: 3, half: 3, xy: [-0.4, 5.4, -0.5, 4.2] },
      items: [
        { latex: 'c=0.5', param: 'c', options: slider(0, 1, 0.1) },
        { latex: String.raw`f\left(x\right)=1+\frac{x^2}{4}`, options: { color: BLUE, visible: false } },
        { latex: String.raw`g\left(x\right)=\left\lfloor x\right\rfloor+cx`, options: { color: GREEN, visible: false } },
        { latex: String.raw`\int_{0}^{3}f\left(x\right)\,dg\left(x\right)`, options: { color: RED } },
      ],
    },
  ],
}
