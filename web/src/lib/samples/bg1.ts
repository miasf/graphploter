// 端に x・−∞ を書いた Σ のサンプル 2 個（bg1）。欄「離散数学」の終わりへ差し込む（画面では「無限に続く和・積・分数」）
import type { SampleItem, SampleGroup } from '../samples.ts'
import { knob, RED, BLUE, GREEN, GRAY } from './live.ts'

const R = String.raw
const row = (latex: string, options: SampleItem['options'] = {}): SampleItem => ({ latex, options })

export const BG1_SUMS: SampleGroup['samples'] = [
  {
    label: '上の端に x を書いた和 Σ_{k=1}^{x} k は階段 — 足すのは 1 以上 x 以下の整数だけなので、次の整数に着くまで高さが変わらない（青）。なめらかな x(x+1)/2（灰色）とは、整数の所でだけ出会う。赤い点の横の位置 X を ▶ で動かして、2 本の高さの差を見る',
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
      row(R`S\left(X\right)`, { color: RED }),
    ],
  },
  {
    label: '左右どちらへも終わらない和 Σ_{n=−∞}^{∞} — 山 e^{−ax²}（灰色）を 2 ずつずらして全部足すと、くり返す波（青）になる。a を小さくして山を広げると、谷が埋まって波はほとんど平らになり、高さは緑の線 ½√(π/a) に重なる',
    flat: true,
    openFolder: true,
    play: 'a',
    view: { dims: 3, half: 4, xy: [-5, 5, -0.6, 2.4] },
    items: [
      knob('a', 2.5, 0.4, 6, 0.05),
      row(R`y=e^{-ax^2}`, { color: GRAY, lineWidth: 9 }),
      row(R`y=\sum_{n=-\infty}^{\infty}e^{-a\left(x-2n\right)^2}`, { color: BLUE, lineWidth: 3.5 }),
      row(R`y=\frac{1}{2}\sqrt{\frac{\pi}{a}}`, { color: GREEN, lineWidth: 1.5 }),
    ],
  },
]
