// 数論の関数と漸近の記法のサンプル 5 個（文書 36 の RG3）。欄「数論と保型形式」（3 個）・「極限」・「フーリエ」（1 個ずつ）の終わりへ差し込む
import type { SampleItem, SampleGroup } from '../samples.ts'
import { knob, RED, BLUE, GREEN, GRAY } from './live.ts'

type Sample = SampleGroup['samples'][number]
const R = String.raw
const hidden = { visible: false }
const row = (latex: string, options: SampleItem['options'] = {}): SampleItem => ({ latex, options })

export const RG3_NUMBER: Sample[] = [
  {
    label: '約数関数 σ(n) と完全数・素数',
    flat: true,
    openFolder: true,
    play: 'N',
    view: { dims: 3, half: 30, xy: [-2, 42, -8, 100] },
    items: [
      knob('N', 28, 1, 40, 1),
      row(R`f(n)=\sum_{d\mid n}d`, { color: BLUE, lineWidth: 4 }),
      row('y=2x', { color: GRAY, lineWidth: 1.5 }),
      row('y=x+1', { color: GREEN, lineWidth: 1.5 }),
      row(R`\left(N,f\left(N\right)\right)`, { color: RED, lineWidth: 7 }),
      row(R`f\left(N\right)`, { color: RED }),
    ],
  },
  {
    label: 'チェビシェフ関数 θ(x)（素数の対数の和）',
    flat: true,
    openFolder: true,
    play: 'X',
    view: { dims: 3, half: 25, xy: [-2, 50, -4, 48] },
    items: [
      knob('X', 23, 1, 48, 1),
      row(R`h(x)=\sum_{p\le x}\ln p`, { color: BLUE, lineWidth: 3 }),
      row('y=x', { color: GRAY, lineWidth: 1.5 }),
      row(R`\left(X,h\left(X\right)\right)`, { color: RED, lineWidth: 7 }),
      row(R`h\left(X\right)`, { color: RED }),
    ],
  },
  {
    label: 'メルテンス関数（メビウス関数の和）',
    flat: true,
    openFolder: true,
    view: { dims: 3, half: 26, xy: [-2, 62, -9, 9] },
    items: [
      knob('c', 1, 0.2, 1.5, 0.05),
      row(R`y=\sum_{n=1}^{\left\lfloor x\right\rfloor}\mu(n)`, { color: BLUE, lineWidth: 2.5 }),
      row(R`y=c\sqrt{x}`, { color: GRAY, lineWidth: 1.5 }),
      row(R`y=-c\sqrt{x}`, { color: GRAY, lineWidth: 1.5 }),
    ],
  },
]

export const RG3_LIMIT: Sample[] = [
  {
    label: 'ランダウの O 記号（x → 0 での sin(ax) = O(x)）',
    flat: true,
    openFolder: true,
    view: { dims: 3, half: 2.5, xy: [-2.6, 2.6, -2.4, 2.4] },
    items: [
      knob('a', 1.5, 0.5, 4, 0.1),
      row(R`\sin\left(ax\right)=O\left(x\right)\quad\left(x\to0\right)`, { color: BLUE, lineWidth: 3.5 }),
    ],
  },
]

export const RG3_FOURIER: Sample[] = [
  {
    label: '三角パルスのフーリエ変換（幅と高さの関係）',
    flat: true,
    openFolder: true,
    view: { dims: 3, half: 3, xy: [-3.2, 3.2, -0.5, 2.2] },
    items: [
      knob('a', 1, 0.5, 2, 0.05),
      row(R`f(x)=\max\left(1-\frac{\left|x\right|}{a},0\right)`, { color: GREEN, lineWidth: 2.5 }),
      row(R`F(k)=\int_{-\infty}^{\infty}f(x)e^{-2\pi ixk}\,dx`, hidden),
      row(R`y=F(x)`, { color: BLUE, lineWidth: 3 }),
      row(R`\left(0,a\right)`, { color: RED, lineWidth: 7 }),
    ],
  },
  {
    label: 'ローレンツ関数のフーリエ変換（πe^(−a|k|)）',
    flat: true,
    openFolder: true,
    play: 'a',
    view: { dims: 3, half: 4, xy: [-4.5, 4.5, -0.5, 3.6] },
    items: [
      knob('a', 1, 0.3, 3, 0.05),
      row(R`f(x)=\frac{a}{a^2+x^2}`, { color: GREEN, lineWidth: 2.5 }),
      row(R`F(k)=\int_{-\infty}^{\infty}f(x)e^{-ikx}\,dx`, hidden),
      row(R`y=F(x)`, { color: BLUE, lineWidth: 3 }),
      row(R`\int_{-\infty}^{\infty}\frac{\cos\left(kx\right)}{x^2+b^2}\,dx=\frac{\pi}{b}e^{-b\left|k\right|}`),
    ],
  },
]
