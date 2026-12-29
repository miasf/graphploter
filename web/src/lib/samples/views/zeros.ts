// 複素数の零点の集合を、実部と虚部に分けて見る（core/src/views/complex_zeros.rs）のサンプル。1 題につき 1 個。
// 見せ方は、式のすぐ下の並び（［実の断面］［実部の射影］…［無限遠］）で切り替えられる
import type { ViewSamples } from './index.ts'
import { BLUE, GREEN, ORANGE, PURPLE, RED, knob } from '../live.ts'

const R = String.raw
const PAIR = { latex: R`\left(z,w\right)\in\mathbb C^2` }

export const SAMPLES: ViewSamples = {
  '複素曲線の実部への射影': [
    {
      label: 'z² + w² = c の複素数解の実部（射影した領域）',
      openFolder: true,
      items: [PAIR, knob('c', 1, -2, 4, 0.05), { latex: 'z^2+w^2=c', options: { color: BLUE, view: { cz: 're' } } }],
      view: { dims: 4, half: 3, perspective: 0 },
    },
    {
      label: 'z² + w² = 1 の複素数解の虚部の大きさ',
      openFolder: true,
      items: [PAIR, knob('L', 2, 0.2, 4, 0.05), { latex: 'z^2+w^2=1', options: { color: RED, view: { cz: 'size', czl: 2, czx: 2 }, fieldExprs: { 'view.czl': 'L' } } }],
      view: { dims: 4, half: 3, perspective: 0 },
    },
    {
      label: 'ℂ² の 3 次元球面の接ベクトルと i 倍（複素接空間）',
      openFolder: true,
      items: [PAIR, knob('q', 1, 0, 1.57, 0.01), { latex: R`z\overline{z}+w\overline{w}=4`, options: { color: GREEN, opacity: 0.4, view: { cz: 'way', czx: 0.9, czy: -1.3, czu: 1.2, czv: 0 }, fieldExprs: { 'view.cza': 'q' } } }],
      view: { dims: 4, half: 3, perspective: 0 },
    },
    {
      label: 'w² = z³ − z + c の局所座標（陰関数定理）',
      openFolder: true,
      items: [PAIR, knob('c', 0, -1, 1, 0.05), { latex: 'w^2=z^3-z+c', options: { color: PURPLE, view: { cz: 'solve' } } }],
      view: { dims: 4, half: 2, perspective: 0 },
    },
    {
      label: 'z² − w² = c の無限遠点（漸近線と複素射影平面）',
      openFolder: true,
      items: [PAIR, knob('c', 1, -2, 2, 0.05), { latex: 'z^2-w^2=c', options: { color: ORANGE, view: { cz: 'far' } } }],
      view: { dims: 4, half: 2, perspective: 0 },
    },
  ],
}
