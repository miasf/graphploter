// 足した番号を開いて見るサンプル（core/src/views/opened.rs）。欄の題名（samples.ts の OLD_SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// ⚙ の鍵はそのファイルの頭の表。opframe は「図の真ん中の x, y, 升 1 つの大きさ」
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step?: number) => ({ slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) } })
const R = String.raw

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: '行列のかけ算は、何枚の表の重ね合わせか — 左の表の列 k と、右の表の行 k だけで 1 枚の表ができ、全部重ねると答え C。答えの升をたたくと、その数になる足し算が右の棒に開く。棒をたたくと、その 1 枚だけになる（a を動かすと、1 枚目だけが変わる）',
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
      label: '「いちばん大きい」と「足す」は、順番を替えると答えが変わる — 上は行ごとに足してからいちばん大きい行、下は列ごとのいちばん大きい数を足したもの。a が 0 だと 1 と 2。a を 1 にすると、どちらも 2 でそろう',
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
      label: '同じ道の図で、5 つの問いに答える — 始点から中間の 2 点のどちらかを通って、終点へ。辺の数は確率。⚙「足し方と掛け方」を替えるだけで、届くか・何通りか・確率・一番起きやすい 1 本・一番安い道になる。初めの辺の確率は 1/n と残り。n = 3 なら終点 1 への 2 本の道は同点で、n を動かすと片方が勝つ',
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
      label: '大きなかけ算の、ひとマスだけをのぞく — 512 × 512 の表どうしの積の、升 (i, j) を作る 512 個の項。全部の升を計算せずに、見ている升の項だけを出す（⚙ の「見る成分」を替える）。正の項と負の項が打ち消し合い、上から順に足していった値の線が、答えに落ち着いていく',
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
