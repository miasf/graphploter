// 複素数の零点の集合を、実部と虚部に分けて見る（core/src/views/complex_zeros.rs）のサンプル。1 題につき 1 個。
// 見せ方は、式のすぐ下の並び（［実の断面］［実部の影］…［無限遠］）で切り替えられる
import type { ViewSamples } from './index.ts'
import { BLUE, GREEN, ORANGE, PURPLE, RED, knob } from '../live.ts'

const R = String.raw
const PAIR = { latex: R`\left(z,w\right)\in\mathbb C^2` }

export const SAMPLES: ViewSamples = {
  '変数を宣言して描く': [
    {
      label: '複素数の円を実部だけで見る — z² + w² = c の影は、円の内側でなく外側の全部。c を負にすると、実の円は消えるのに影は平面いっぱいに広がる',
      openFolder: true,
      items: [PAIR, knob('c', 1, -2, 4, 0.05), { latex: 'z^2+w^2=c', options: { color: BLUE, view: { cz: 're' } } }],
      view: { dims: 4, half: 3, perspective: 0 },
    },
    {
      label: '実数の点から解までの、虚部の遠さ — z² + w² = 1 の円から離れるほど、解の虚部は大きくなる。上限 L で、塗る所が広がる',
      openFolder: true,
      items: [PAIR, knob('L', 2, 0.2, 4, 0.05), { latex: 'z^2+w^2=1', options: { color: RED, view: { cz: 'size', czl: 2, czx: 2 }, fieldExprs: { 'view.czl': 'L' } } }],
      view: { dims: 4, half: 3, perspective: 0 },
    },
    {
      label: 'i を掛けると接しなくなる向き — 3 次元の球面 zz̄ + ww̄ = 4 では、t を角 q だけ回すと、it が球面から離れていく',
      openFolder: true,
      items: [PAIR, knob('q', 1, 0, 1.57, 0.01), { latex: R`z\overline{z}+w\overline{w}=4`, options: { color: GREEN, opacity: 0.4, view: { cz: 'way', czx: 0.9, czy: -1.3, czu: 1.2, czv: 0 }, fieldExprs: { 'view.cza': 'q' } } }],
      view: { dims: 4, half: 3, perspective: 0 },
    },
    {
      label: '1 枚の曲面に 2 種類の網 — w² = z³ − z + c を、w を z で書ける所と z を w で書ける所に塗り分ける',
      openFolder: true,
      items: [PAIR, knob('c', 0, -1, 1, 0.05), { latex: 'w^2=z^3-z+c', options: { color: PURPLE, view: { cz: 'solve' } } }],
      view: { dims: 4, half: 2, perspective: 0 },
    },
    {
      label: '無限遠をのぞく窓 — z² − w² = c の漸近線は、[1 : 1 : 0] と [1 : −1 : 0] の 2 点で曲線とつながる',
      openFolder: true,
      items: [PAIR, knob('c', 1, -2, 2, 0.05), { latex: 'z^2-w^2=c', options: { color: ORANGE, view: { cz: 'far' } } }],
      view: { dims: 4, half: 2, perspective: 0 },
    },
  ],
}
