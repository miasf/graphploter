// 複素数の座標が 2 つ以上ある方程式と写像を、切り方・閉路・計量・変数の役目を変えて調べる行（core/src/views/complex_cuts.rs）のサンプル。1 題につき 1 個。
import type { ViewSamples } from './index.ts'
import { BLUE, GREEN, ORANGE, PURPLE, RED, hidden, knob } from '../live.ts'

const R = String.raw

export const SAMPLES: ViewSamples = {
  '複素曲線の実部への射影': [
    {
      label: '複素曲線と回した実平面の交わり（z² − w² = 1 と e^{iθ} を掛けた平面）',
      openFolder: true,
      items: [
        { latex: R`\theta=0`, param: 'theta', options: { slider: { min: 0, max: 3.141592653589793, step: 0.2617993877991494, stepExpr: R`\frac{\pi}{12}`, complex: false, stack: false } } },
        { latex: R`V=\left\{\left(z,w\right)\in\mathbb C^2\mid z^2-w^2=1\right\}`, options: hidden },
        { latex: R`P=\left\{\left(e^{i\theta}s,e^{i\theta}t\right)\mid s,t\in\mathbb R\right\}`, options: hidden },
        { latex: R`V\cap P`, options: { color: RED, lineWidth: 5 } },
        { latex: R`V\cap P=\emptyset` },
      ],
      view: { dims: 4, half: 3, perspective: 0 },
    },
  ],
  '代数曲線と特異点': [
    {
      label: '複素の直線と複素曲線の交点の媒介変数（z² + w² = 1 と向き (1, qi)）',
      flat: true,
      openFolder: true,
      items: [
        { latex: R`F\left(z,w\right)=z^2+w^2-1`, options: hidden },
        knob('q', 0.5, 0, 2, 0.05),
        { latex: R`p=\left(2,0\right)`, options: hidden },
        { latex: R`v=\left(1,qi\right)`, options: hidden },
        { latex: R`\left\{\lambda\in\mathbb C\mid F\left(p+\lambda v\right)=0\right\}`, options: { color: RED, lineWidth: 6 } },
      ],
      view: { dims: 3, half: 6 },
    },
    {
      label: '2 つの閉路に沿った根の置換の表（w³ − 3w = z）',
      flat: true,
      openFolder: true,
      items: [
        { latex: R`w^3-3w=z`, options: hidden },
        { latex: R`\gamma_1\left(t\right)=2-2e^{it}`, options: hidden },
        { latex: R`\gamma_2\left(t\right)=-2+2e^{it}`, options: hidden },
        { latex: R`0\le t\le2\pi`, options: hidden },
        { latex: R`\operatorname{Mon}\left(\gamma_1,\gamma_2\right)`, options: { color: BLUE } },
        { latex: R`\sigma_{\gamma_1}\sigma_{\gamma_2}=\sigma_{\gamma_2}\sigma_{\gamma_1}` },
        { latex: R`\left|\left\langle\sigma_{\gamma_1},\sigma_{\gamma_2}\right\rangle\right|=6` },
      ],
      view: { dims: 3, half: 5, xy: [-1, 7, -0.5, 8] },
    },
  ],
  '複素数・特殊関数': [
    {
      label: '出力 w を決めたときの入力 z の集合（z² = w と e^z = w）',
      flat: true,
      openFolder: true,
      items: [
        knob('a', 1, -4, 4, 0.1),
        knob('b', 1, -4, 4, 0.1),
        { latex: R`\left\{z\in\mathbb C\mid z^2=a+bi\right\}`, options: { color: BLUE, lineWidth: 6 } },
        { latex: R`\left\{z\in\mathbb C\mid e^z=a+bi\right\}`, options: { color: ORANGE, lineWidth: 6 } },
        { latex: R`\left\{z\in\mathbb C\mid z^2=w\right\}`, options: { color: GREEN } },
        { latex: R`\left\{z\in\mathbb C\mid e^z=w\right\}`, options: { color: PURPLE } },
      ],
      view: { dims: 3, half: 14 },
    },
  ],
  '曲面・曲線': [
    {
      label: '放物面の上の測地線と媒介平面の線分の長さ（z = x² + y²）',
      openFolder: true,
      items: [
        knob('a', 1, 0.2, 1.5, 0.05),
        { latex: R`S\left(u,v\right)=\left(u,v,u^2+v^2\right)`, options: { color: BLUE } },
        { latex: R`\operatorname{geodesic}\left(S,\left(a,0\right),\left(0,1\right)\right)`, options: { color: RED, lineWidth: 6 } },
        { latex: R`c\left(t\right)=\left(a-at,t\right)`, options: hidden },
        { latex: R`\int_0^1\sqrt{\sum_{i,j}g_{ij}\dot c^i\dot c^j}\,dt`, options: hidden },
      ],
      view: { dims: 3, half: 2 },
    },
  ],
}
