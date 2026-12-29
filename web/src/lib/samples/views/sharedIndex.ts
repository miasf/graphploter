// 添字を共有する点の「線の長さ」と、素数ごとの大きさ・体の埋め込みのサンプル（core/src/views/shared_index.rs）。
// 言葉と定義は、公開のプレプリント「Arithmetic tensor geometry」（OpenAI、2026-12-11）の 1.1〜1.3 節。題と例は自分たちのもの
import type { ViewSamples } from './index.ts'
import { BLUE, GRAY, GREEN, knob } from '../live.ts'

const R = String.raw

export const SAMPLES: ViewSamples = {
  数論と保型形式: [
    {
      label: '3 点が共有する添字の長さ（三角形の周の半分）',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 1.3, xy: [-0.9, 1.9, -0.5, 1.3] },
      items: [
        knob('a', 0.866, 0, 1, 0.01),
        { latex: R`P=\left(0,0\right)`, options: { visible: false } },
        { latex: R`Q=\left(1,0\right)`, options: { visible: false } },
        { latex: R`R=\left(\frac{1}{2},a\right)`, options: { visible: false } },
        { latex: R`Y=D_{\left\{P,Q,R\right\}}\left(2\right)`, options: { color: BLUE } },
        { latex: R`w\left(Y\right)`, options: { visible: false } },
        { latex: R`w\left(D_{\left\{P,Q\right\}}\left(2\right)\otimes D_{\left\{Q,R\right\}}\left(2\right)\otimes D_{\left\{R,P\right\}}\left(2\right)\right)`, options: { visible: false } },
      ],
    },
    {
      label: '点を加えたときの長さの増加と楕円',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 3, xy: [-3.2, 3.2, -2.2, 2.2] },
      items: [
        knob('a', 0.5, -2.5, 2.5, 0.05),
        knob('b', 1, -2, 2, 0.05),
        { latex: R`P=\left(-1,0\right)`, options: { visible: false } },
        { latex: R`Q=\left(1,0\right)`, options: { visible: false } },
        { latex: R`R=\left(a,b\right)`, options: { visible: false } },
        { latex: R`\operatorname{detour}\left(P,Q,R\right)`, options: { color: BLUE } },
        { latex: R`\Delta\left(\left\{P,Q,R\right\}\right)-\Delta\left(\left\{P,Q\right\}\right)`, options: { visible: false } },
      ],
    },
    {
      label: '3 階テンソルの行列化と階数（2 つの例の比較）',
      flat: true,
      view: { dims: 3, half: 1.3, xy: [-0.9, 1.9, -0.5, 1.3] },
      items: [
        knob('d', 3, 2, 8, 1),
        { latex: R`P=\left(0,0\right)`, options: { visible: false } },
        { latex: R`Q=\left(1,0\right)`, options: { visible: false } },
        { latex: R`R=\left(\frac{1}{2},\frac{\sqrt{3}}{2}\right)`, options: { visible: false } },
        { latex: R`Y=D_{\left\{P,Q,R\right\}}\left(d\right)`, options: { visible: false } },
        { latex: R`U=\sum_{j=2}^{d}\left(e_1\otimes e_j\otimes e_j+e_j\otimes e_1\otimes e_j+e_j\otimes e_j\otimes e_1\right)`, options: { visible: false } },
        { latex: R`\operatorname{cuts}\left(Y,U\right)`, options: { color: BLUE } },
      ],
    },
    {
      label: 'p 進絶対値と積公式（45/28）',
      flat: true,
      view: { dims: 3, half: 4, xy: [-0.6, 5.6, -4.2, 4] },
      items: [
        { latex: R`\operatorname{places}\left(\frac{45}{28}\right)`, options: { color: BLUE } },
        { latex: R`\left|\frac{45}{28}\right|_{\infty}\prod_{p}\left|\frac{45}{28}\right|_{p}=1`, options: { color: GRAY } },
        { latex: R`\left|\frac{45}{28}\right|_{2}=4`, options: { visible: false } },
      ],
    },
    {
      label: '共役な 2 数の累乗の和（1 ± √2 の n 乗）',
      flat: true,
      play: 'n',
      view: { dims: 3, half: 18, xy: [-3, 17, -18, 18] },
      items: [
        knob('n', 2, 1, 12, 1),
        { latex: R`\operatorname{embeddings}\left(\left(1+\sqrt{2}\right)^{n}\right)`, options: { color: BLUE } },
        { latex: R`\operatorname{Tr}_{\mathbb{Q}\left(\sqrt{2}\right)/\mathbb{Q}}\left(\left(1+\sqrt{2}\right)^{n}\right)`, options: { visible: false } },
        { latex: R`\forall n\in\mathbb{N}\ \left(1+\sqrt{2}\right)^{n}+\left(1-\sqrt{2}\right)^{n}\in\mathbb{Z}`, options: { color: GREEN } },
      ],
    },
  ],
}
