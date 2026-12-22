// 測度と、測度の積分のサンプル（文書 28 の RL2・RL5・RL7。まとめて足すのは RL8）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 1 つ 3 秒以内・題名は自分たちの言葉で・スライダーの名前に w・x・y・z・t を使わない
import type { ViewSamples } from './index.ts'

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const ORANGE = '#fa7e19'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})

export const SAMPLES: ViewSamples = {
  '測度とルベーグ積分': [
    {
      label: '広がった重さと、1 点の重さを合わせて量る — 区間 [0, c] の重さは少しずつ増え、c が 1 を越えた所で、点に置いた 1/2 だけ跳び上がる（c を ▶）',
      flat: true,
      openFolder: true,
      play: 'c',
      view: { dims: 3, half: 2, xy: [-0.4, 4.4, -0.25, 1.35] },
      items: [
        { latex: 'c=1.5', param: 'c', options: slider(0, 4) },
        { latex: String.raw`d\mu=e^{-x}\,dx+\frac12\delta_1,x\ge0`, options: { color: BLUE } },
        { latex: String.raw`\mu\left(\left[0,c\right]\right)`, options: { color: RED } },
        { latex: String.raw`\mu\left(\left[0,c\right)\right)`, options: { color: ORANGE } },
      ],
    },
    {
      label: '2 乗で写すと、重さはどこへ集まるか — [0, 1] にむらなく置いた重さを x² で運ぶと 0 の近くが濃くなる。[0, c] の重さは、戻した区間の長さ √c と同じ（c を ▶）',
      flat: true,
      openFolder: true,
      play: 'c',
      view: { dims: 3, half: 1.5, xy: [-0.12, 1.25, -0.25, 3.1] },
      items: [
        { latex: 'c=0.25', param: 'c', options: slider(0, 1) },
        { latex: String.raw`f\left(x\right)=x^2`, options: { color: GREEN } },
        { latex: String.raw`\nu=f_*\left(\lambda|_{\left[0,1\right]}\right)`, options: { color: BLUE } },
        { latex: String.raw`\nu\left(\left[0,c\right]\right)`, options: { color: RED } },
        { latex: String.raw`\lambda\left(f^{-1}\left(\left[0,c\right]\right)\cap\left[0,1\right]\right)`, options: { color: GREEN } },
      ],
    },
    {
      label: '有理数の集まりの大きさは 1 か 0 か — 有限個の区間で覆うと合計はいつも 1。区間を無限個使ってよければ、合計はいくらでも小さくなる（▶ で区間を細かくする）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 0.7, xy: [-0.35, 1.35, -0.35, 0.6] },
      items: [
        { latex: String.raw`\overline{J}\left(\mathbb{Q}\cap\left[0,1\right]\right)`, options: { color: BLUE } },
        { latex: String.raw`\underline{J}\left(\mathbb{Q}\cap\left[0,1\right]\right)`, options: { color: GREEN, visible: false } },
        { latex: String.raw`\lambda^*\left(\mathbb{Q}\cap\left[0,1\right]\right)`, options: { color: RED, visible: false } },
      ],
    },
    {
      label: '波が線より上にある所の長さ — 高さ c を上げると、sin x > c となる x の集まりが縮む。c = 1/2 でちょうど 2π/3（c を ▶）',
      flat: true,
      openFolder: true,
      play: 'c',
      view: { dims: 3, half: 3.4, xy: [-0.4, 6.7, -1.6, 1.9] },
      items: [
        { latex: 'c=0.5', param: 'c', options: slider(-1, 1) },
        { latex: String.raw`y=\sin x,0\le x\le2\pi`, options: { color: BLUE } },
        { latex: String.raw`y=c,0\le x\le2\pi`, options: { color: ORANGE } },
        { latex: String.raw`\lambda\left(\left\{x\in\left[0,2\pi\right]\mid\sin x>c\right\}\right)`, options: { color: RED } },
      ],
    },
  ],
}
