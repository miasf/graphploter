// 複素数の座標が 2 つ以上ある零点の集合の、代数と幾何（core/src/varieties.rs）のサンプル。1 題につき 1 個。
// 見せ方（［既約な成分］［接錐］）は、式のすぐ下の並びで切り替えられる
import type { ViewSamples } from './index.ts'
import { BLUE, GREEN, ORANGE, PURPLE, RED, knob } from '../live.ts'

const R = String.raw
const PAIR = { latex: R`\left(z,w\right)\in\mathbb C^2` }

export const SAMPLES: ViewSamples = {
  '複素曲線の実部への射影': [
    {
      label: '可約な複素曲線の既約な成分（z²w − w³ = 0 の 3 本の直線）',
      openFolder: true,
      items: [
        { latex: R`\left\{\left(z,w\right)\in\mathbb C^2\mid z^2w-w^3=0\right\}`, options: { color: BLUE, view: { cz: 'parts' } } },
        { latex: R`z^2w-w^3\text{ は }\mathbb C\left[z,w\right]\text{ で可約}` },
        { latex: R`\left\{\left(z,w\right)\in\mathbb C^2\mid z^2w-w^3=0\right\}=\left\{\left(t,0\right)\mid t\in\mathbb C\right\}\cup\left\{\left(t,t\right)\mid t\in\mathbb C\right\}\cup\left\{\left(t,-t\right)\mid t\in\mathbb C\right\}` },
      ],
      view: { dims: 4, half: 2, perspective: 0 },
    },
  ],
  '代数曲線と特異点': [
    {
      label: '複素曲線の接錐（z² − w² + z³ = 0 の原点の近くの拡大）',
      openFolder: true,
      items: [PAIR, knob('q', 0.6, 0, 1, 0.01), { latex: 'z^2-w^2+z^3=0', options: { color: RED, view: { cz: 'cone' }, fieldExprs: { 'view.cze': 'q' } } }],
      view: { dims: 4, half: 2, perspective: 0 },
    },
    {
      label: '複素曲線と球面の交わりの本数（z² + w² = 1 と半径 q の球面）',
      openFolder: true,
      items: [
        knob('q', 1.5, 0.8, 3, 0.05),
        { latex: R`\left\{\left(z,w\right)\in\mathbb C^2\mid z^2+w^2=1,\left|z\right|^2+\left|w\right|^2=q^2\right\}`, options: { color: PURPLE, lineWidth: 4 } },
      ],
      view: { dims: 4, half: 4, perspective: 0 },
    },
  ],
  '複素数・特殊関数': [
    {
      label: '偏角の方程式 1 + p e^{iθ} + p e^{iφ} = 0 の解（2 つの角の組）',
      flat: true,
      items: [
        knob('p', 2, 0.6, 4, 0.1),
        { latex: R`1+pe^{i\theta}+pe^{i\phi}=0,\ 0\le\theta\le2\pi,\ 0\le\phi\le2\pi`, options: { color: RED, lineWidth: 6 } },
        { latex: R`\left\{\left(\theta,\phi\right)\in\left[0,2\pi\right]^2\mid\left|1+e^{i\theta}+e^{i\phi}\right|=1\right\}`, options: { color: BLUE } },
      ],
      view: { dims: 3, half: 7, xy: [-0.8, 7.2, -0.8, 7.2] },
    },
  ],
  関係と写像: [
    {
      label: '折り返す写像 (u, sin v) のヤコビアンの積分と像の面積',
      flat: true,
      openFolder: true,
      items: [
        { latex: R`F\left(u,v\right)=\left(u,\sin v\right)`, options: { visible: false } },
        {
          latex: R`\left(x,y\right)\mapsto\left(x,\sin y\right)`,
          options: {
            color: '#888888',
            view: { 'panel.image': true, 'panel.imageCheck': 'sheets', 'panel.imageCurve': 'off', 'panel.imageAboutX': 0.5, 'panel.imageAboutY': 0.5 },
            pane: { range: ['-0.5', '1.5', '-0.5', '1.5'], size: 'm' },
          },
        },
        { latex: R`0\le x\le1,0\le y\le\pi`, options: { color: GREEN } },
        { latex: R`\iint_{\left[0,1\right]\times\left[0,\pi\right]}\det DF\,du\,dv`, options: { visible: false } },
        { latex: R`\iint_{\left[0,1\right]\times\left[0,\pi\right]}\left|\det DF\right|\,du\,dv`, options: { visible: false } },
        { latex: R`\operatorname{Area}\left(F\left(\left[0,1\right]\times\left[0,\pi\right]\right)\right)` },
      ],
      view: { dims: 3, half: 4, xy: [-1.5, 2.5, -0.5, 3.5] },
    },
  ],
  'ベクトル・行列': [
    {
      label: '文字の入った行列の核（行列式 ab − 1 による場合分け）',
      flat: true,
      items: [
        { latex: R`M=\begin{pmatrix}z&1\\1&w\end{pmatrix}` },
        { latex: R`\ker M` },
        knob('a', 2, -3, 3, 0.1),
        knob('b', 0.5, -3, 3, 0.1),
        { latex: R`A=\begin{pmatrix}a&1\\1&b\end{pmatrix}`, options: { visible: false } },
        { latex: R`\ker A`, options: { color: ORANGE, lineWidth: 5 } },
      ],
      view: { dims: 3, half: 4 },
    },
  ],
}
