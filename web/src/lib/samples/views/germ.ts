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
      label: '2 本の枝が、2 回からむ — 複素数の曲線 z² = w⁴ は、原点で接する 2 本の枝。原点を囲む球面で切ると輪が 2 本になり、まつわり数は枝の接し方と同じ 2。球面の半径 ε を縮めても、結ばれ方は変わらない（ε = a を ▶。4 を 2 にすると 1 回、3 にすると 1 本の三つ葉）',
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
      label: '値をずらすと、特異点が輪にほどける — w² − z³ = c の面の上には、c を 0 に近づけると 1 点に縮む輪が 2 本ある。とがった点がどれだけ特別かを数えたミルナー数 μ = 2 が、この輪の数（c を ▶。z² + w² = c なら実の円 1 本）',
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
      label: '交わる点を、向きごとに開く — 輪のある曲線 y² = x² + x³ は、原点で自分と交わる。y = ux と置いて、原点を「通る向き u」の直線（オレンジ）に広げると、2 本の枝は u = 1 と u = −1 に離れて、なめらかな曲線になる（y² = x⁴ に替えると、離れるまでに 2 回かかる）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 2.5, xy: [-2.5, 2.5, -2.2, 2.2] },
      items: [
        { latex: 'y^2=x^2+x^3', options: { color: '#9a9aa2' } },
        { latex: 'y^2-x^2-x^3=0', options: { color: GREEN, view: { germ: true } } },
      ],
    },
    {
      label: '同じ縁を持つ面が、ぐるりと 1 周する — 球面の上で z² + w³ の偏角が θ の点を集めると、三つ葉の輪を縁にした面になる。θ を 0 から 2π まで回すと、面は空間全体を掃いて元に戻るのに、縁は動かない（θ を ▶）',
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
