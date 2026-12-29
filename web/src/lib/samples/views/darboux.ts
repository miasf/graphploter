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
      label: '【定積分・上積分と下積分】上と下から挟んで、すき間が消える — 段のある曲線でも、区間を細かくすると、上の和と下の和の間の帯がやせていき、2 つの積分が同じ値になる（段の高さ h を動かす）',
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
      label: '【リーマン積分できない】いくら刻んでも閉じないすき間 — 有理数の所だけ x、ほかは 0 の関数。どの細い区間にも両方あるので、上の和は三角形の面積より小さくならず、下の和は 0 のまま（右の端 b を動かす）',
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
      label: '途切れる所だけ振れ幅が残る（振動量） — 点 a のまわりをどれだけ狭めても残る上下の幅。整数の所で段の高さ、なめらかな所では 0（a を動かす）',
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
      label: '上りと下りの合計（全変動） — 0 から b まで歩いたときの、上がった高さと下がった高さを全部足す。x² sin(1/x) は細かく揺れても有限、x sin(1/x) は限りなく増える',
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
      label: '【スティルチェス積分】階段で重みを付けた積分 — 横に g、縦に f を取ると、g が跳ぶ所は幅が跳びの大きさの四角、なめらかな所は曲線の下の面積になる（傾き c を動かす）',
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
