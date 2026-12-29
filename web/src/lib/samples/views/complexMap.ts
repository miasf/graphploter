// 複素関数の写し方（core/src/views/complex_map.rs）のサンプル。欄「等角写像」の終わりに足される。⚙ の鍵（cm…）は views/complexMapRow.ts。
// スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const RED = '#c74440'
const BLUE = '#2d70b3'
const GRAY = '#9a9aa2'
const PURPLE = '#6042a6'

const slider = (min: number, max: number) => ({ slider: { min, max, complex: false, stack: false } })
const R = String.raw

export const SAMPLES: ViewSamples = {
  等角写像: [
    {
      label: '小さな円は、円のまま写るか — z に裏返しの z̄ を k 倍で混ぜた写像。点 1 のまわりの円は、k = 0 なら円、大きくすると楕円につぶれ、k = 1 で線分になり、越えると裏返る（色の順が逆に回る。k を ▶）',
      flat: true,
      play: 'k',
      playFrames: false,
      view: { dims: 3, half: 3, xy: [-0.8, 4.6, -1.8, 1.8] },
      items: [
        { latex: 'k=0.5', param: 'k', options: slider(0, 1.8) },
        { latex: R`f\left(z\right)=z+k\bar z`, options: { color: RED, view: { cm: 'bend', 'panel.cm': 'bend', cmx: 1, cmy: 0, cmh: 0.5, cmt: 45 } } },
        { latex: R`\left|\frac{f_{\bar z}\left(1\right)}{f_z\left(1\right)}\right|`, options: { visible: false } },
      ],
    },
    {
      label: '矢印を回すと、行き先の速さは変わるか — 点から出る矢印の向き θ を ▶ で回す。z² の速さはどの向きでも同じで、下のグラフは水平。z̄ を混ぜた分だけ、向きで速さが変わる（b を 0 にすると水平に戻る）',
      flat: true,
      view: { dims: 3, half: 3, xy: [-1.2, 4.2, -1.2, 2.4] },
      items: [
        { latex: 'b=0.6', param: 'b', options: slider(0, 1.5) },
        { latex: R`g\left(z\right)=z^2+b\bar z`, options: { color: BLUE, view: { cm: 'bend', 'panel.cm': 'bend', cmx: 1, cmy: 0.4, cmh: 0.3, cmt: 0 } } },
      ],
    },
    {
      label: '円板の行き先は、何枚重なるか — z³ − 3z で写した円板。色は、その点へ来る元の点の数。半径 a を ▶ で大きくすると、傾きが 0 の点 ±1（灰色）を越えた所から重なり始める。下の文は、違う点の数と、重複こみの数を分けて言う',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 6, xy: [-9, 9, -6, 6] },
      items: [
        { latex: 'a=1.6', param: 'a', options: slider(0.3, 2) },
        { latex: R`f\left(z\right)=z^3-3z`, options: { visible: false } },
        { latex: R`D=\left\{z\in\mathbb{C}\mid\left|z\right|\le a\right\}`, options: { visible: false } },
        { latex: R`f\left(D\right)`, options: { color: BLUE, view: { cm: 'sheets', 'panel.cm': 'sheets', cmu: 2, cmv: 0 } } },
        { latex: R`\left\{z\in\mathbb{C}\mid f'\left(z\right)=0\right\}`, options: { color: GRAY } },
      ],
    },
    {
      label: '市松模様を写すと、角は直角のままか — 右上の正方形の市松を z² + c z̄ で写す。c = 0 なら枡の角はどれも 90°。c を ▶ で大きくすると角が崩れ、原点の近くから裏返った枡（別の色）が広がる',
      flat: true,
      play: 'c',
      view: { dims: 3, half: 3, xy: [-2, 4, -0.8, 3.2] },
      items: [
        { latex: 'c=0.8', param: 'c', options: slider(0, 1.6) },
        { latex: R`f\left(z\right)=z^2+c\bar z`, options: { visible: false } },
        { latex: R`D=\left\{z\in\mathbb{C}\mid0\le\operatorname{Re}z\le1.2,\ 0\le\operatorname{Im}z\le1.2\right\}`, options: { visible: false } },
        { latex: R`f\left(D\right)`, options: { color: PURPLE, view: { cm: 'checker', 'panel.cm': 'checker', cms: 0.2 } } },
      ],
    },
  ],
}
