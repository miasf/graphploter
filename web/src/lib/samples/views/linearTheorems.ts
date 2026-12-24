// 線型代数の定理のつながりのサンプル（文書 37 の LN8）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 同値な条件の表・大きい順の固有値 λ₁(H)・成分が整数の行列は core/src/views/conditions.rs。
// 階数が落ちる図（subspaces.ts）・固有の向きが重なる流れ（fv16c.ts）・特異値分解の 3 段（decompose.ts）・マルコフ連鎖（chain.ts）はもうあるので、ここには作らない
import type { ViewSamples } from './index.ts'

const BLUE = '#2d70b3'
const RED = '#c74440'
const GREEN = '#388c46'
const GRAY = '#999999'
const R = String.raw

const slider = (min: number, max: number, step?: number) => ({ slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) } })

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: '8 つの条件が、いっせいに倒れる — 行列の 2 本の矢印が作る平行四辺形。a がちょうど 4 になると 2 本が重なり、「逆行列がある」「行列式が 0 でない」「答えがいつもある」など、別々に計算した 8 つが同時に ✗ になる。矢印の先はつかめる',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: 'a=1', param: 'a', options: slider(-2, 6, 0.25) },
        { latex: R`A=\begin{pmatrix}2&a\\1&2\end{pmatrix}`, options: { visible: false } },
        { latex: R`A\text{ は可逆}`, options: { color: BLUE } },
        { latex: R`\det A\ne0\iff\ker A=\left\{0\right\}` },
      ],
    },
    {
      label: '長方形になると、仲間割れする — 矢印が 3 本で、行き先は平面。必ず 1 本は余るので「核が 0 だけ」はいつも ✗。それでも「どの b にも答えがある」は ✓。a を 0.5 にすると 3 本が一直線に並び、そちらも倒れる',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: 'a=-2', param: 'a', options: slider(-4, 4, 0.25) },
        { latex: R`W=\begin{pmatrix}1&2&a\\2&4&1\end{pmatrix}`, options: { color: BLUE, view: { linalg: 'equiv' } } },
        { latex: R`\operatorname{rank}W+\dim\ker W=3` },
      ],
    },
    {
      label: '逆行列まで整数になるのは、点が余らないときだけ — 灰色は整数の点の全部、赤は行列 N で行ける点。k が 3 か 5 のとき（行列式が 1 か −1）だけ、赤が灰色を全部おおい、逆行列の成分も整数になる',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: 'k=1', param: 'k', options: slider(0, 6, 1) },
        { latex: R`N=\begin{pmatrix}2&k\\1&2\end{pmatrix}`, options: { color: BLUE } },
        { latex: R`\left\{\left(m,n\right)\mid m\in\mathbb{Z},n\in\mathbb{Z},\left|m\right|\le6,\left|n\right|\le6\right\}`, options: { color: GRAY } },
        { latex: R`\left\{\left(2m+kn,m+2n\right)\mid m\in\mathbb{Z},n\in\mathbb{Z},\left|m\right|\le42,\left|n\right|\le18\right\}`, options: { color: RED } },
        { latex: R`N^{-1}\in\mathbb{Z}^{2\times2}` },
        { latex: R`\left|\det N\right|=1` },
      ],
    },
    {
      label: '点の雲が、いちばん伸びている向きを当てる — 赤い矢印の向きに点を投げた影の、散らばりの大きさが q。b を回して q をいちばん大きくすると、緑の直線に重なる。この直線が、表 S のいちばん大きい固有値の向き',
      flat: true,
      play: 'b',
      view: { dims: 3, half: 4.5 },
      items: [
        { latex: 'b=1.6', param: 'b', options: slider(0, 3.14) },
        { latex: R`M=\begin{pmatrix}-3&-2&-2&-1&0&0&1&2&2&3\\-1.2&-1.8&-0.4&-0.9&0.7&-0.7&1&0.4&1.8&1.1\end{pmatrix}`, options: { visible: false } },
        { latex: R`\left[\left(-3,-1.2\right),\left(-2,-1.8\right),\left(-2,-0.4\right),\left(-1,-0.9\right),\left(0,0.7\right),\left(0,-0.7\right),\left(1,1\right),\left(2,0.4\right),\left(2,1.8\right),\left(3,1.1\right)\right]`, options: { color: BLUE } },
        { latex: R`S=\frac{1}{10}MM^{\mathsf T}`, options: { visible: false } },
        { latex: R`p=\begin{pmatrix}\cos b\\\sin b\end{pmatrix}`, options: { color: RED, lineWidth: 5 } },
        { latex: R`q=p^{\mathsf T}Sp` },
        { latex: R`\left(S\right)_{1,2}x+\left(\left(S\right)_{2,2}-\lambda_{1}\left(S\right)\right)y=0`, options: { color: GREEN, lineWidth: 2.5 } },
        { latex: R`\lambda_{1}\left(S\right)\ge q` },
      ],
    },
    {
      label: '行と列を 1 つ消すと、固有値は間にはさまる — 青は 3 次の表 H の固有値、赤は H の最後の行と列を消した J の固有値。a を動かすと青は逃げ回るのに、赤い線をまたいで追い越すことは 1 度も無い',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 5, xy: [-2.5, 7.5, -3, 3] },
      items: [
        { latex: 'a=1', param: 'a', options: slider(-3, 3) },
        { latex: R`H=\begin{pmatrix}2&1&a\\1&3&1\\a&1&2\end{pmatrix}`, options: { visible: false } },
        { latex: R`J=\begin{pmatrix}2&1\\1&3\end{pmatrix}`, options: { visible: false } },
        { latex: R`\left[\left(\lambda_{1}\left(H\right),0\right),\left(\lambda_{2}\left(H\right),0\right),\left(\lambda_{3}\left(H\right),0\right)\right]`, options: { color: BLUE } },
        { latex: R`x=\lambda_{1}\left(J\right)`, options: { color: RED } },
        { latex: R`x=\lambda_{2}\left(J\right)`, options: { color: RED } },
        { latex: R`\lambda_{3}\left(H\right)\le\lambda_{2}\left(J\right)\le\lambda_{2}\left(H\right)\le\lambda_{1}\left(J\right)\le\lambda_{1}\left(H\right)` },
      ],
    },
  ],
}
