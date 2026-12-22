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
      label: 'うなりを聞く — 441 Hz と 444 Hz を重ねると、式の下の「聞く」で 1 秒に 3 回、音が大きくなったり消えたりする（x = 1/6 で消える）。灰色は大きさの変わり方（b を 441 に近づけると、うなりが遅くなる）',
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
      label: '自分の式を聞く — f(x) を好きな式に書き換えて「聞く」を押す（x が時刻。1 秒に 20 回から 20,000 回揺れる式が聞こえる）。初めは、はじいた弦のように減っていく音。大きさは自動でそろうので、1/100 倍でも同じに聞こえる',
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
      label: '周期から乱れへ、を聞く — ロジスティック写像の値を音の高さにする。r = 3.2 では 2 つの高さをくり返し、3.5 で 4 つ、3.9 ではくり返しの無い旋律になる（r を変えて「聞く」）',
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
      label: '倍音を足して、のこぎり波の音にする — N = 1 は笛のような音、N を増やすと弦や管のような明るい音に近づく（灰色が、限りなく足した形）',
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
      label: '3 のべき乗を 17 で割った余りの旋律 — 16 個の音がすべて違い、17 個目から同じ旋律をくり返す（3 は 17 の原始根）。3 を 2 に変えると、8 個でくり返す',
      flat: true,
      view: { dims: 3, half: 1, xy: [-0.5, 33, -1, 18] },
      items: [{ latex: String.raw`p_n=\operatorname{mod}\left(3^n,17\right)`, options: { color: '#6042a6', view: { 'panel.sound': true, soundSeconds: 5 } } }],
    },
  ],
}
