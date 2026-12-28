// 複素数を媒介変数にした図形のサンプル（宣言 σ∈ℂ と、範囲の行 |σ| ≤ 2。core/src/declare/source.rs）。旧い欄「多変数（媒介変数4つ以上）」に入る
import type { Sample, SampleItem } from '../samples.ts'
import { BLUE, ORANGE, PURPLE } from './live.ts'

/** 回転の組 zw の番号（samples.ts と同じ並び） */
const ZW = 7

const F = String.raw
const slider = (name: string, value: number, min: number, max: number): SampleItem => ({
  latex: `${name}=${value}`,
  param: name,
  options: { slider: { min, max, complex: false, stack: false, step: 0.01, stepExpr: '0.01' } },
})

export const COMPLEX_SOURCES: Sample[] = [
  {
    label: '平方根の 2 枚は、1 枚の面 — 複素数 σ を動かして (σ², b σ) を描く。横と奥が σ²、縦が σ の実部。同じ σ² の上に σ と −σ の 2 枚があり、4 次元の中で回すと、交わって見える線がほどける（b で縦に伸び縮み）',
    openFolder: true,
    items: [
      { latex: F`\sigma\in\mathbb{C}` },
      slider('b', 1, 0.2, 2),
      { latex: F`\left|\sigma\right|\le1.5` },
      { latex: F`Q\left(\sigma\right)=\left(\sigma^2,b\sigma\right)`, options: { color: BLUE, opacity: 0.85 } },
    ],
    view: { dims: 4, rotation: {}, perspective: 0, half: 2.4, play: ZW },
  },
  {
    label: '複素数の曲線の、実部だけを見る — 成分 3 つの複素数の写像 F に e^{ia} を掛けて、実部を取った面。a を動かすと、長さも曲がり具合も変えないまま、エンネパーの曲面が回りながら自分に重なっていく',
    openFolder: true,
    items: [
      { latex: F`\tau\in\mathbb{C}` },
      slider('a', 0, 0, 6.28),
      { latex: F`\frac12\le\left|\tau\right|\le1.7` },
      { latex: F`F\left(\tau\right)=\left(\tau-\frac{\tau^3}{3},i\left(\tau+\frac{\tau^3}{3}\right),\tau^2\right)` },
      { latex: F`G\left(\tau\right)=\operatorname{Re}\left(e^{ia}F\left(\tau\right)\right)`, options: { color: ORANGE } },
    ],
    view: { dims: 3, half: 3.4 },
    play: 'a',
  },
  {
    label: '1/σ のグラフに残る穴 — 4 つの実の座標の中の曲面 (σ, b/σ)。σ = 0 では値がいくらでも大きくなるので、面はそこを避けて外へ伸びる。b を 0 に近づけると、穴の口が細くなる',
    openFolder: true,
    items: [
      { latex: F`\sigma\in\mathbb{C}` },
      slider('b', 1, 0.05, 2),
      { latex: F`\left|\sigma\right|\le2.5` },
      { latex: F`P\left(\sigma\right)=\left(\sigma,\frac{b}{\sigma}\right)`, options: { color: PURPLE, opacity: 0.85 } },
    ],
    // 4 次元の遠近法は切る（極のまわりは Im(b/σ) がいくらでも大きく、遠近で引き伸ばされて無い板に見える）
    view: { dims: 4, rotation: {}, perspective: 0, half: 2.8 },
    play: 'b',
  },
]
