// 端に x・−∞ を書いた Σ のサンプル 2 個（bg1）。欄「離散数学」の終わりへ差し込む（画面では「級数・無限積・連分数」）
import type { SampleItem, SampleGroup } from '../samples.ts'
import { knob, RED, BLUE, GREEN, GRAY } from './live.ts'

const R = String.raw
const row = (latex: string, options: SampleItem['options'] = {}): SampleItem => ({ latex, options })

export const BG1_SUMS: SampleGroup['samples'] = [
  {
    label: '上端が実数 x の和（階段関数と放物線）',
    flat: true,
    openFolder: true,
    play: 'X',
    view: { dims: 3, half: 6, xy: [-2.5, 7.5, -1.2, 11.2] },
    items: [
      knob('X', 3.5, 0, 4.5, 0.05),
      row(R`S(x)=\sum_{k=1}^{x}k`, { color: BLUE, lineWidth: 3.5 }),
      row(R`y=\frac{x\left(x+1\right)}{2}\left\{x\ge0\right\}`, { color: GRAY, lineWidth: 2 }),
      row(R`\left(X,S\left(X\right)\right)`, { color: RED, lineWidth: 7 }),
      row(R`\left(X,\frac{X\left(X+1\right)}{2}\right)`, { color: GRAY, lineWidth: 7 }),
    ],
  },
  {
    label: 'ガウス関数の周期化（両側に無限の和）',
    flat: true,
    openFolder: true,
    play: 'a',
    view: { dims: 3, half: 3, xy: [-3.3, 3.3, -0.7, 1.8] },
    items: [
      knob('a', 2.5, 0.4, 6, 0.05),
      row(R`y=e^{-ax^2}`, { color: GRAY, lineWidth: 6 }),
      row(R`y=\sum_{n=-\infty}^{\infty}e^{-a\left(x-2n\right)^2}`, { color: BLUE, lineWidth: 3.5 }),
      row(R`y=\frac{1}{2}\sqrt{\frac{\pi}{a}}`, { color: GREEN, lineWidth: 1.5 }),
    ],
  },
]
