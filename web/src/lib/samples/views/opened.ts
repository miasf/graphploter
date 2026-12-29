// 足した番号を開いて見るサンプル（core/src/views/opened.rs）。欄の題名（samples.ts の OLD_SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// ⚙ の鍵はそのファイルの頭の表。opframe は「図の真ん中の x, y, 升 1 つの大きさ」
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step?: number) => ({ slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) } })
const R = String.raw

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: '行列の積（列ベクトルと行ベクトルの積の和）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: 'a=2', param: 'a', options: slider(-3, 3) },
        { latex: R`A=\begin{pmatrix}a&1&0\\1&2&1\end{pmatrix}`, options: { visible: false } },
        { latex: R`B=\begin{pmatrix}1&3\\2&-1\\0&4\end{pmatrix}`, options: { visible: false } },
        { latex: R`C_{ij}=\sum_kA_{ik}B_{kj}`, options: { color: '#2d70b3', view: { opensum: true, opcell: 1, opframe: '0,0,0.62' } } },
      ],
    },
    {
      label: '最大値と総和の交換（行の和の最大と列の最大の和）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: 'a=0', param: 'a', options: slider(0, 1) },
        { latex: R`M=\begin{pmatrix}1&a\\a&1\end{pmatrix}`, options: { visible: false } },
        { latex: R`\max_i\sum_jM_{ij}`, options: { color: '#2d70b3', view: { opensum: true, opscale: 2, opframe: '0,2.2,0.8' } } },
        { latex: R`\sum_j\max_iM_{ij}`, options: { color: '#388c46', view: { opensum: true, opscale: 2, opframe: '0,-2.2,0.8' } } },
      ],
    },
  ],
  '確率・統計・情報': [
    {
      label: '経路の確率と行列の積（和・最大・最小への置き換え）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: 'n=3', param: 'n', options: slider(1, 8, 1) },
        { latex: R`P=\left(\frac1n,1-\frac1n\right)`, options: { visible: false } },
        { latex: R`Q=\begin{pmatrix}\frac12&\frac12\\\frac14&\frac34\end{pmatrix}`, options: { visible: false } },
        { latex: R`M_j=\max_kP_kQ_{kj}`, options: { color: '#6042a6', view: { opensum: true, opview: 'paths', opframe: '0,0,0.5' } } },
      ],
    },
  ],
  '離散数学': [
    {
      label: '行列の積の成分（512 項の和と相殺）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: R`A_{ij}=\frac{1}{i+j},\quad 1\le i,j\le512`, options: { visible: false } },
        { latex: R`B_{ij}=\cos(ij),\quad 1\le i,j\le512`, options: { visible: false } },
        { latex: R`C_{ij}=\sum_kA_{ik}B_{kj},\quad 1\le i,j\le512`, options: { color: '#c74440', view: { opensum: true, opcell: 1030, opframe: '0,0,0.4' } } },
      ],
    },
  ],
}
