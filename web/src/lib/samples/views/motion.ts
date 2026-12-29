// 複素の時間と経路を動かして見る図のサンプル（ボタンは views/motionRow.ts、図は core/src/views/motion.rs）。
// 欄の題名（samples.ts の OLD_SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。どの欄に出るかは placement.ts
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) } })
const R = String.raw
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const RED = '#c74440'

export const SAMPLES: ViewSamples = {
  '複素数・特殊関数': [
    {
      label: '複素時間の微分方程式（dw/dt = w² と極を避ける経路）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3, xy: [-2.6, 3.6, -2.2, 2.2] },
      items: [
        { latex: 'q=1', param: 'q', options: slider(0.3, 2, 0.05) },
        { latex: R`\frac{dw}{dt}=w^2,\ w\left(0\right)=1`, options: { color: BLUE, view: { motion: true } } },
        { latex: R`C_1\colon t=2s+iq\sin\left(\pi s\right),\ 0\le s\le1`, options: { visible: false } },
        { latex: R`C_2\colon t=2s-iq\sin\left(\pi s\right),\ 0\le s\le1`, options: { visible: false } },
        { latex: R`w\left(C_1\left(1\right)\right)=w\left(C_2\left(1\right)\right)`, options: { color: GREEN } },
      ],
    },
    {
      label: '経路の変形とコーシーの積分定理（∫ dz/z と原点の極）',
      flat: true,
      openFolder: true,
      play: 's',
      view: { dims: 3, half: 1.6, xy: [-1.9, 1.9, -1.35, 1.35] },
      items: [
        { latex: 's=0.3', param: 's', options: slider(0, 1, 0.01) },
        { latex: R`\gamma_0\left(t\right)=e^{it},\ 0\le t\le\pi`, options: { visible: false } },
        { latex: R`\gamma_1\left(t\right)=e^{-it},\ 0\le t\le\pi`, options: { visible: false } },
        { latex: R`\gamma_s\left(t\right)=\left(1-s\right)\gamma_0\left(t\right)+s\gamma_1\left(t\right),\ 0\le t\le\pi`, options: { visible: false } },
        { latex: R`\int_{\gamma_s}\frac{dz}{z}`, options: { color: BLUE, view: { motion: true } } },
      ],
    },
    {
      label: '複素ベクトルの位相回転（Re(e^{iθ}v) と楕円）',
      flat: false,
      openFolder: true,
      play: 'theta',
      view: { dims: 3, half: 2 },
      items: [
        { latex: R`\theta=0.6`, param: 'theta', options: slider(0, 6.28, 0.02) },
        { latex: R`\mathbf{v}=\left(1.5,i,\frac{1+i}{2}\right)`, options: { visible: false } },
        { latex: R`\operatorname{Re}\left(e^{i\theta}\mathbf{v}\right)`, options: { color: RED, view: { motion: true } } },
      ],
    },
  ],
  '極小曲面': [
    {
      label: '懸垂面から螺旋面への等長変形（曲線の長さの比較）',
      flat: false,
      openFolder: true,
      play: 'theta',
      view: { dims: 3, half: 5.5 },
      items: [
        { latex: R`\theta=0.8`, param: 'theta', options: slider(0, 1.57, 0.01) },
        {
          latex: R`S\left(u,v\right)=\operatorname{Re}\left(e^{-i\theta}\left(\cosh\left(u+iv\right),-i\sinh\left(u+iv\right),u+iv\right)\right)`,
          options: { color: BLUE, ranges: { u: ['-1.25', '1.25'], v: [R`-\pi`, R`\pi`] }, view: { motion: true } },
        },
      ],
    },
  ],
}
