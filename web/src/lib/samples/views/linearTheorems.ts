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
      label: '正方行列の可逆性と同値な条件',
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
      label: '長方行列の階数・核・全射性（2×3 行列）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: 'a=-2', param: 'a', options: slider(-4, 4, 0.25) },
        { latex: R`W=\begin{pmatrix}1&2&a\\2&4&1\end{pmatrix}`, options: { color: BLUE, view: { linalg: 'equiv' } } },
        { latex: R`\operatorname{rank}W+\dim\ker W=3` },
      ],
    },
    {
      label: 'ユニモジュラー行列と整数格子（|det N| = 1）',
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
      label: '主成分分析と分散共分散行列の固有ベクトル',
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
      label: 'コーシーの交錯定理（対称行列の固有値）',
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
