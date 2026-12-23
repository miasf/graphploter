// 写した先とゆがみ（小窓）のサンプル（文書 25 の FV14b）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 写像の行の ⚙ は view の panel.image…（imagePane.ts の鍵）、小窓の範囲・大きさは写像の行の pane に書く
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number) => ({ slider: { min, max, complex: false, stack: false } })
const R = String.raw

export const SAMPLES: ViewSamples = {
  等角写像: [
    {
      label: '円をふくらませて、根と極を数える — 円の行き先（小窓）が原点を回った回数は、円の中の「値が 0 になる点（緑）の数 − 値が無限大になる点（橙）の数」。s を ▶ で大きくすると、点を越えるたびに 0 → 1 → 0 → 1 と変わる',
      flat: true,
      view: { dims: 3, half: 3 },
      play: 's',
      items: [
        { latex: 's=1.25', param: 's', options: slider(0.3, 2.8) },
        {
          latex: R`\left(x,y\right)\mapsto h\left(x+iy\right)`,
          options: { color: '#888888', view: { 'panel.image': true }, pane: { range: ['-6', '6', '-4.5', '4.5'], size: 'm' } },
        },
        { latex: R`h(z)=\frac{\left(z-1\right)\left(z+2\right)}{z-1.5i}`, options: { visible: false } },
        { latex: R`\left(s\cos t,s\sin t\right)`, options: { color: '#c74440', lineWidth: 4 } },
        { latex: R`\left(1,0\right)`, options: { color: '#388c46', lineWidth: 4 } },
        { latex: R`\left(-2,0\right)`, options: { color: '#388c46', lineWidth: 4 } },
        { latex: R`\left(0,1.5\right)`, options: { color: '#fa7e19', lineWidth: 4 } },
      ],
    },
  ],
  座標系: [
    {
      label: '長方形を曲げて円板にする — 横が半径・縦が角の長方形（本体）を、極座標で写した先が小窓。同じ大きさのマスが、中心から遠いほど大きなマスになる（色が濃いほど面積の倍率が大きい。倍率は半径と同じ）。a を ▶ で動かすと扇が開いて円になる',
      flat: true,
      view: { dims: 3, half: 3.5, xy: [0, 3, 0, 6.3] },
      play: 'a',
      items: [
        { latex: 'a=2', param: 'a', options: slider(0.1, 6.283) },
        {
          latex: R`\left(p,q\right)\mapsto\left(p\cos q,p\sin q\right)`,
          options: { color: '#888888', view: { 'panel.image': true, 'panel.imageArea': true, 'panel.imageCurve': 'off' }, pane: { range: ['-3.6', '3.6', '-3.2', '3.2'], size: 'm' } },
        },
        { latex: R`1\le x\le2,0\le y\le a`, options: { color: '#c74440' } },
        { latex: R`\left(2,a\right)`, options: { color: '#2d70b3', lineWidth: 5 } },
      ],
    },
  ],
  関係と写像: [
    {
      label: '布を折りたたむ写像 — 平面を布のように折って重ねると、しわの内側（本体の放物線の右）だけが裏返る。小さな円は楕円につぶれ、折り目の上で線になる。c を ▶ で動かすと、円板が折り目を越えて裏返っていく',
      flat: true,
      view: { dims: 3, half: 2.2 },
      play: 'c',
      items: [
        { latex: 'c=-0.3', param: 'c', options: slider(-1.5, 1.5) },
        {
          latex: R`\left(x,y\right)\mapsto\left(x,y^3-xy\right)`,
          options: {
            color: '#888888',
            view: { 'panel.image': true, 'panel.imageArea': true, 'panel.imageCircles': true, 'panel.imageCurve': 'off' },
            pane: { range: ['-2.6', '2.6', '-2', '2'], size: 'm' },
          },
        },
        { latex: 'x=3y^2', options: { color: '#fa7e19', lineWidth: 4 } },
        { latex: R`\left(x-c\right)^2+\left(y-0.2\right)^2\le0.25`, options: { color: '#2d70b3' } },
      ],
    },
  ],
}
