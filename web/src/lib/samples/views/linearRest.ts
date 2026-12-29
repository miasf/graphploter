// ブロック行列・もう決めた行列の等式・複素の空間・部分空間や商からの写像・行列族の続きのサンプル（文書 37 の LN9）。欄の題名
// （samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。画面の欄は placement.ts。スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const R = String.raw
const GRAY = '#888888'
const BLUE = '#2d70b3'
const RED = '#c74440'
const GREEN = '#388c46'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) } })
const hidden = { visible: false }

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: 'シューア補行列とブロック行列の行列式',
      flat: true,
      play: 'k',
      view: { dims: 3, half: 6, xy: [-4, 8, -6, 6] },
      items: [
        { latex: 'k=1', param: 'k', options: slider(-2, 2, 0.05) },
        { latex: R`A=\begin{pmatrix}2&1\\1&1\end{pmatrix}`, options: hidden },
        { latex: R`b=\begin{pmatrix}1\\k\end{pmatrix}`, options: hidden },
        { latex: R`y=\det\begin{pmatrix}A&b\\b^{\mathsf T}&x\end{pmatrix}`, options: { color: GRAY, lineWidth: 3 } },
        { latex: R`\left[\left(-1,\det A\left(-1-b^{\mathsf T}A^{-1}b\right)\right),\left(1,\det A\left(1-b^{\mathsf T}A^{-1}b\right)\right),\left(3,\det A\left(3-b^{\mathsf T}A^{-1}b\right)\right),\left(5,\det A\left(5-b^{\mathsf T}A^{-1}b\right)\right),\left(7,\det A\left(7-b^{\mathsf T}A^{-1}b\right)\right)\right]`, options: { color: RED } },
        { latex: R`\left(b^{\mathsf T}A^{-1}b,0\right)`, options: { color: BLUE } },
        { latex: R`\det\begin{pmatrix}A&b\\b^{\mathsf T}&3\end{pmatrix}=\det A\left(3-b^{\mathsf T}A^{-1}b\right)` },
      ],
    },
    {
      label: '行列の対角化 A = PDP⁻¹（固有ベクトルの行列 P）',
      flat: true,
      view: { dims: 3, half: 4, xy: [-5, 5, -4, 4] },
      items: [
        { latex: 'k=-2', param: 'k', options: slider(-3, 0, 0.25) },
        { latex: R`A=\begin{pmatrix}2&1\\1&2\end{pmatrix}`, options: hidden },
        { latex: R`P=\begin{pmatrix}1&1\\1&k\end{pmatrix}`, options: hidden },
        { latex: R`D=\begin{pmatrix}3&0\\0&1\end{pmatrix}`, options: hidden },
        { latex: R`PDP^{-1}\left(\cos t,\sin t\right)`, options: { color: RED } },
        { latex: R`A\left(\cos t,\sin t\right)`, options: { color: BLUE, lineWidth: 5 } },
        { latex: R`A=PDP^{-1}`, options: { view: { line: true } } },
      ],
    },
    {
      label: '実ベクトル空間と複素ベクトル空間の次元',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 3, xy: [-3.5, 3.5, -3, 3] },
      items: [
        { latex: 'a=0.5', param: 'a', options: slider(0, 6.25, 0.05) },
        { latex: R`p=\begin{pmatrix}2\cos a\\2\sin a\end{pmatrix}`, options: { color: BLUE } },
        { latex: R`q=\begin{pmatrix}-2\sin a\\2\cos a\end{pmatrix}`, options: { color: RED } },
        { latex: R`U=\operatorname{span}_{\mathbb{C}}\left\{\left(1,i\right),\left(i,-1\right)\right\}`, options: hidden },
        { latex: R`W=\operatorname{span}_{\mathbb{R}}\left\{\left(1,i\right),\left(i,-1\right)\right\}`, options: hidden },
        { latex: R`\dim_{\mathbb{C}}U=1` },
        { latex: R`\dim_{\mathbb{R}}W=2` },
        { latex: R`\dim_{\mathbb{R}}U=2` },
      ],
    },
    {
      label: '商空間 ℝ²/W 上の線形写像',
      flat: true,
      view: { dims: 3, half: 5, xy: [-8, 8, -5, 5] },
      items: [
        { latex: R`W=\operatorname{span}\left\{\left(1,1\right)\right\}`, options: hidden },
        { latex: R`f:\mathbb{R}^{2}/W\to\mathbb{R},\ \left[\left(x,y\right)\right]\mapsto x-y`, options: { color: BLUE } },
        { latex: R`\dim\ker f=0` },
        { latex: R`\dim\ker f=1` },
      ],
    },
    {
      label: '三重対角行列の行列式と左上の成分（1 次式の増加）',
      flat: true,
      view: { dims: 3, half: 6, xy: [-1, 9, -3, 7] },
      items: [
        { latex: 'a=1.5', param: 'a', options: slider(0.5, 1.5, 0.05) },
        { latex: R`T_n=\left(\begin{cases}a&i=j=1\\2&i=j\\-1&\left|i-j\right|=1\\0\end{cases}\right)_{i,j=1}^{n}`, options: hidden },
        { latex: R`y=1+\left(a-1\right)x`, options: { color: GRAY } },
        { latex: R`\left[\left(1,\det T_1\right),\left(2,\det T_2\right),\left(3,\det T_3\right),\left(4,\det T_4\right),\left(5,\det T_5\right),\left(6,\det T_6\right)\right]`, options: { color: RED } },
        { latex: R`\det T_n=1+n\left(a-1\right)` },
        { latex: R`\det T_n=1` },
      ],
    },
    {
      label: '成分が積 ij と和 i + j の行列の階数',
      flat: true,
      view: { dims: 3, half: 6, xy: [-1.5, 12, -1, 11] },
      items: [
        { latex: 'm=5', param: 'm', options: slider(1, 9, 1) },
        { latex: 'n=9', param: 'n', options: slider(1, 9, 1) },
        { latex: R`B_{m,n}=\left(ij\right)_{1\le i\le m,1\le j\le n}`, options: { color: GREEN } },
        { latex: R`\operatorname{rank}B_{p,q}=1` },
        { latex: R`A_{m,n}=\left(i+j\right)_{1\le i\le m,1\le j\le n}`, options: hidden },
        { latex: R`\operatorname{rank}A_{p,q}\le2` },
        { latex: R`\operatorname{rank}A_{p,q}\le1` },
      ],
    },
  ],
}
