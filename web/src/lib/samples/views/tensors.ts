// 添字つきのテンソルのサンプル（計算エンジンの core/src/tensors.rs）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、
// その欄の終わりに足される。スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const R = String.raw
const BLUE = '#2d70b3'
const RED = '#c74440'
const GREEN = '#388c46'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) } })
const hidden = { visible: false }

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: '3 階テンソルのスライス（3 方向の行列）',
      openFolder: true,
      view: { dims: 3, half: 4, xy: [0, 4, 0, 4] },
      items: [
        { latex: 's=1', param: 's', options: slider(1, 3, 1) },
        { latex: R`T_{ijk}=i-2j+3k,\ 1\le i\le3,\ 1\le j\le3,\ 1\le k\le3`, options: hidden },
        { latex: 'T', options: { color: BLUE } },
        { latex: R`T_{ijs}`, options: hidden },
        { latex: R`T_{isk}`, options: hidden },
        { latex: R`T_{sjk}`, options: hidden },
      ],
    },
    {
      label: '3 本のベクトルのテンソル積（階数 1 のテンソル）',
      openFolder: true,
      view: { dims: 3, half: 3, xy: [0, 3, 0, 3] },
      items: [
        { latex: 'a=2', param: 'a', options: slider(-3, 3, 0.5) },
        { latex: R`u=\left(1,a\right)`, options: hidden },
        { latex: R`v=\left(1,-1\right)`, options: hidden },
        { latex: R`w=\left(2,1\right)`, options: hidden },
        { latex: R`T=u\otimes v\otimes w`, options: { color: BLUE } },
        { latex: R`T_{ijk}=u_iv_jw_k`, options: { color: GREEN } },
        { latex: R`T\left(u,v,w\right)=\lVert u\rVert^2\lVert v\rVert^2\lVert w\rVert^2`, options: { color: GREEN } },
        { latex: R`T_{ijk}=T_{jik}`, options: { color: RED } },
      ],
    },
    {
      label: 'アインシュタインの縮約（行列の積とベクトル積）',
      openFolder: true,
      flat: true,
      view: { dims: 3, half: 6 },
      items: [
        { latex: 'c=1', param: 'c', options: slider(-3, 3, 0.5) },
        { latex: R`A=\begin{pmatrix}1 & c\\ 0 & 2\end{pmatrix}`, options: hidden },
        { latex: R`B=\begin{pmatrix}2 & 1\\ 1 & 1\end{pmatrix}`, options: hidden },
        { latex: R`\sum_{j}A_{ij}B_{jk}`, options: { color: BLUE } },
        { latex: R`\operatorname{einsum}\left("ij,jk->ik",A,B\right)=AB`, options: { color: GREEN } },
        { latex: R`p=\left(1,2,c\right)`, options: hidden },
        { latex: R`q=\left(3,0,1\right)`, options: hidden },
        { latex: R`E_{ijk}=\varepsilon_{ijk},\ 1\le i,j,k\le3`, options: hidden },
        { latex: R`\sum_{j,k}E_{ijk}p_jq_k=\left(p\times q\right)_i`, options: { color: GREEN } },
      ],
    },
    {
      label: 'テンソルの対称化と未定義のスライス',
      openFolder: true,
      view: { dims: 3, half: 4, xy: [0, 3, 0, 3] },
      items: [
        { latex: 'd=3', param: 'd', options: slider(-4, 4, 0.5) },
        { latex: R`A=\begin{pmatrix}1 & 2\\ d & 4\end{pmatrix}`, options: hidden },
        { latex: R`B=\begin{pmatrix}0 & 1\\ 1 & 0\end{pmatrix}`, options: hidden },
        { latex: R`T_{ij1}=A_{ij}`, options: { color: BLUE } },
        { latex: R`T_{ij3}=B_{ij}`, options: hidden },
        { latex: R`T_{(ij)1}`, options: hidden },
        { latex: R`T_{ij1}=T_{(ij)1}`, options: { color: RED } },
      ],
    },
  ],
}
