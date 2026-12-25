// 数論の関数と漸近の記法のサンプル 5 個（文書 36 の RG3）。欄「数論と保型形式」（3 個）・「極限」・「フーリエ」（1 個ずつ）の終わりへ差し込む
import type { SampleItem, SampleGroup } from '../samples.ts'
import { knob, RED, BLUE, GREEN, GRAY } from './live.ts'

type Sample = SampleGroup['samples'][number]
const R = String.raw
const hidden = { visible: false }
const row = (latex: string, options: SampleItem['options'] = {}): SampleItem => ({ latex, options })

export const RG3_NUMBER: Sample[] = [
  {
    label: '約数の和 f(n) = Σ_{d|n} d — 点は n が整数の所だけ（−n の約数は n と同じなので、左右対称）。直線 y = 2x（灰色）にちょうど乗る 6 と 28 が完全数、上に出る 12・18・20 は約数の多い数、y = x + 1（緑）に乗るのは素数。N のスライダーで赤い点を動かす',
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
    label: '素数の対数を足していく階段 Σ_{p≤x} ln p — 素数に来るたびに 1 段上がり、合計は直線 y = x（灰色）のそばを離れない。X のスライダーで段の値を読む（1 段の高さは ln p なので、大きい素数ほど高い）',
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
    label: 'メビウスの関数を足した階段 Σ_{n≤x} μ(n) — +1 と −1 がほとんど打ち消し合い、この範囲では c√x の帯（c = 1。灰色）からはみ出さない。c を小さくすると、どこで帯の外に出るかが見える',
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
    label: 'sin(ax) = O(x)（x → 0）— 帯 |y| ≤ C|x| の縁の点をつかんで C を変える。C が a より大きければ、原点のそばの曲線は帯の中に収まる。C を a より小さくすると、どんなに原点へ寄っても帯の外（赤）が残る',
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
    label: '定義の積分のまま描くフーリエ変換 — 幅 a の三角（緑）の変換 F（青）は 0 より下へ行かない。a を広げると、F は細く高くなる（てっぺんの赤い点 F(0) = a は、三角の面積）',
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
    label: '釣鐘の形 a/(a² + x²)（緑）のフーリエ変換は、とがった山 πe^{−a|k|}（青）— a を広げると、緑は低く広く、青は細くなる。いちばん下の行は、文字のまま確かめた等式',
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
