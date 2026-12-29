// 複素数の曲線の、特異点のまわり（core/src/views/singular/around.rs）のサンプル。題と式は自分たちのもの。
// スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const PURPLE = '#6042a6'
const R = String.raw

const slider = (min: number, max: number, step = 0.05) => ({ slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) } })

export const SAMPLES: ViewSamples = {
  '代数曲線と特異点': [
    {
      label: '特異点の絡み目（z² = w⁴ の 2 本の枝）',
      openFolder: true,
      play: 'a',
      view: { dims: 4, half: 4.5, perspective: 0 },
      items: [
        { latex: 'a=1', param: 'a', options: slider(0.4, 1.2) },
        { latex: R`(z,w)\in\mathbb{C}^2` },
        { latex: 'z^2=w^4', options: { color: RED, view: { germ: true, germv: 'link', germr: 1 }, fieldExprs: { 'view.germr': 'a' } } },
      ],
    },
    {
      label: '消滅サイクルとミルナー数（w² − z³ = c）',
      openFolder: true,
      play: 'c',
      view: { dims: 4, half: 2, perspective: 0 },
      items: [
        { latex: 'c=0.5', param: 'c', options: slider(0, 1) },
        { latex: R`(z,w)\in\mathbb{C}^2` },
        { latex: 'w^2-z^3=c', options: { color: BLUE, opacity: 0.35, view: { germ: true, germv: 'loops' } } },
      ],
    },
    {
      label: '結節三次曲線のブローアップ（y² = x² + x³）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 2.5, xy: [-2.5, 2.5, -2.2, 2.2] },
      items: [
        { latex: 'y^2=x^2+x^3', options: { color: '#9a9aa2' } },
        { latex: 'y^2-x^2-x^3=0', options: { color: GREEN, view: { germ: true } } },
      ],
    },
    {
      label: 'ミルナーファイバーと三葉結び目（arg(z² + w³) = θ）',
      openFolder: true,
      play: 'q',
      view: { dims: 4, half: 3.2, perspective: 0 },
      items: [
        { latex: 'q=0.8', param: 'q', options: slider(0, 6.25) },
        { latex: R`(z,w)\in\mathbb{C}^2` },
        { latex: 'z^2+w^3=0', options: { color: PURPLE, opacity: 0.75, view: { germ: true, germv: 'page', germt: 0.8 }, fieldExprs: { 'view.germt': 'q' } } },
      ],
    },
  ],
}
