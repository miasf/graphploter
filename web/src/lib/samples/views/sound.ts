// 音で聞くのサンプル（文書 25 の FV9）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 例: '金融・生物・音・暗号': [{ label: '…', items: [{ latex: String.raw`…` }] }]。1 つ 3 秒以内・題名は自分たちの言葉で
//
// 2D の画面は縦横が同じ縮尺なので、振幅 1 のままだと、横に数秒ぶん（波が数千個）を描いて重く、形も見えない。
// 音の大きさは自動でそろうので、図の振幅を小さくして、横の範囲を狭くする
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, step, complex: false, stack: false, added: true } })

export const SAMPLES: ViewSamples = {
  '金融・生物・音・暗号': [
    {
      label: 'うなり（441 Hz と 444 Hz の波の和）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 0.4, xy: [0, 0.4, -0.15, 0.15] },
      items: [
        { latex: 'b=444', param: 'b', options: slider(430, 452, 1) },
        { latex: String.raw`y=\frac{\sin\left(2\pi\cdot441x\right)+\sin\left(2\pi bx\right)}{20}`, options: { color: '#2d70b3', view: { 'panel.sound': true, soundSeconds: 3 } } },
        { latex: String.raw`y=\frac{\cos\left(\pi\left(b-441\right)x\right)}{10}`, options: { color: '#888888' } },
        { latex: String.raw`y=-\frac{\cos\left(\pi\left(b-441\right)x\right)}{10}`, options: { color: '#888888' } },
      ],
    },
    {
      label: '関数の音による再生（倍音と減衰）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 0.04, xy: [0, 0.04, -0.02, 0.02] },
      items: [
        { latex: 'k=220', param: 'k', options: slider(110, 880, 1) },
        { latex: String.raw`f(x)=\frac{e^{-3x}}{100}\left(\sin\left(2\pi kx\right)+\frac{\sin\left(4\pi kx\right)}{2}+\frac{\sin\left(6\pi kx\right)}{3}\right)`, options: { color: '#c74440', view: { 'panel.sound': true } } },
      ],
    },
  ],
  数列: [
    {
      label: 'ロジスティック写像の可聴化（周期とカオス）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 1, xy: [-0.5, 33, -0.1, 1.1] },
      items: [
        { latex: String.raw`x_1=0.2`, param: 'x1' },
        { latex: 'r=3.5', param: 'r', options: slider(2.5, 4, 0.01) },
        { latex: String.raw`x_{n+1}=rx_n\left(1-x_n\right)`, options: { color: '#c74440', view: { 'panel.sound': true, soundSeconds: 4 } } },
      ],
    },
  ],
  フーリエ: [
    {
      label: '倍音の合成（220 Hz ののこぎり波）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 0.015, xy: [0, 0.015, -0.006, 0.006] },
      items: [
        { latex: 'N=5', param: 'N', options: slider(1, 30, 1) },
        { latex: String.raw`y=\frac{1}{400}\sum_{k=1}^{N}\frac{\sin\left(2\pi\cdot220kx\right)}{k}`, options: { color: '#2d70b3', view: { 'panel.sound': true } } },
        { latex: String.raw`y=\frac{\pi}{400}\left(\frac{1}{2}-220x+\left\lfloor220x\right\rfloor\right)`, options: { color: '#888888' } },
      ],
    },
  ],
  数論と保型形式: [
    {
      label: '3 の累乗の余りの可聴化（17 の原始根）',
      flat: true,
      view: { dims: 3, half: 1, xy: [-0.5, 33, -1, 18] },
      items: [{ latex: String.raw`p_n=\operatorname{mod}\left(3^n,17\right)`, options: { color: '#6042a6', view: { 'panel.sound': true, soundSeconds: 5 } } }],
    },
  ],
}
