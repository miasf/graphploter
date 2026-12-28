// 2 枚の行列を混ぜる図・スライダー 2 つの平面・成分の格子のサンプル（core/src/views/tensor_picture.rs）。
// 見せ方は view の linalg（mix・cells）と plane。小窓に出す行は place: 'pane'
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number) => ({ slider: { min, max, complex: false, stack: false } })
const R = String.raw

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: '2 枚の行列を混ぜると、ときどきぺしゃんこになる — 本体は、混ぜた行列 M = uA + vB で円を写した形。小窓の点 (u, v) をつかんで線の上に乗せると、形が線分につぶれる。線をまたぐと、表と裏が入れ替わる',
      flat: true,
      view: { dims: 3, half: 4 },
      items: [
        { latex: 'u=1', param: 'u', options: slider(-2, 2) },
        { latex: 'v=0.5', param: 'v', options: slider(-2, 2) },
        { latex: R`A=\begin{pmatrix}2&1\\0&1\end{pmatrix}`, options: { visible: false } },
        { latex: R`B=\begin{pmatrix}0&1\\1&0\end{pmatrix}`, options: { visible: false } },
        { latex: 'M=uA+vB', options: { color: '#2d70b3', lineWidth: 4, view: { linalg: 'mix' } } },
        { latex: R`\det\left(uA+vB\right)=0`, options: { color: '#c74440', lineWidth: 3, view: { plane: true }, place: 'pane', pane: { range: ['-2', '2', '-1.5', '1.5'], size: 'm' } } },
      ],
    },
    {
      label: '横 1 行に値段を掛けて足す — 3 つの店（縦）が 3 つの品（横）を何個売ったかの表。品ごとの値段を掛けて足すと、右の「和」の売り上げになる。和のマスを押すと、足している 3 つのマスが囲まれ、下の棒がその 3 つの項。p は 1 つ目の品の値段で、3 つ目は返品なので値段がマイナス',
      flat: true,
      view: { dims: 3, half: 7, xy: [-1, 13, -7, 2] },
      play: 'p',
      items: [
        { latex: 'p=3', param: 'p', options: slider(0, 5) },
        { latex: R`S=\begin{pmatrix}2&1&3\\0&4&1\\5&2&2\end{pmatrix}`, options: { color: '#388c46', view: { linalg: 'cells', tax1: 'down', tax2: 'sum', tw2: 'p,2,-1' } } },
      ],
    },
    {
      label: '放物線が横の線にちょうど触れる (b, c) を全部並べる — 本体は y = x² + bx + c。小窓の曲線は、触れるときの条件 b² = 4c が成り立つ点 (b, c) の全部。点を曲線の上に乗せると放物線が横の線に触れ、上に外すと離れ、下に外すと 2 か所で交わる',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: 'b=2', param: 'b', options: slider(-4, 4) },
        { latex: 'c=2', param: 'c', options: slider(-3, 4) },
        { latex: 'y=x^2+bx+c', options: { color: '#2d70b3', lineWidth: 4 } },
        { latex: 'b^2=4c', options: { color: '#fa7e19', lineWidth: 3, view: { plane: true }, place: 'pane', pane: { range: ['-4', '4', '-3', '4'], size: 'm' } } },
      ],
    },
  ],
}
