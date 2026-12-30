// 代数的位相と関数解析の、定義の式のままの行のサンプル（core/src/homotopy.rs）。題と式は自分たちのもの
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})
const R = String.raw

const RED = '#c74440'
const BLUE = '#2d70b3'
const GRAY = '#9a9aa2'

export const SAMPLES: ViewSamples = {
  位相幾何: [
    {
      label: 'クラインの壺の基本群とホモロジー群（オイラー標数との関係）',
      openFolder: true,
      view: { dims: 3, half: 3.4 },
      items: [
        { latex: 'c=0.2', param: 'c', options: slider(0, 1) },
        { latex: R`X=\left[0,1\right]^2/\left(\left(0,v\right)\sim\left(1,1-v\right),\left(u,0\right)\sim\left(u,1\right)\right)`, options: { color: BLUE } },
        { latex: R`\left[\left(0,c\right)\right]_{X}`, options: { color: RED } },
        { latex: R`\pi_1\left(X\right)`, options: { color: GRAY, visible: false } },
        { latex: R`H_1\left(X\right)\cong\mathbb{Z}\oplus\mathbb{Z}/2\mathbb{Z}`, options: { color: GRAY, visible: false } },
        { latex: R`\chi\left(X\right)=\sum_{k=0}^{2}\left(-1\right)^k\operatorname{rank}H_k\left(X\right)`, options: { color: GRAY, visible: false } },
      ],
    },
    {
      label: '境界の行列とホモロジー群（円周に m 回巻いて貼る円板）',
      flat: true,
      openFolder: true,
      play: 'm',
      view: { dims: 3, half: 2.4, xy: [-2.4, 2.4, -2, 2] },
      items: [
        { latex: 'm=3', param: 'm', options: slider(1, 6, 1) },
        { latex: R`\left(\left(1+\frac{t}{12}\right)\cos mt,\left(1+\frac{t}{12}\right)\sin mt\right)`, options: { color: RED, lineWidth: 2, t: { min: '0', max: '2\\pi' } } },
        { latex: 'x^2+y^2=1', options: { color: BLUE } },
        { latex: R`d_1=\begin{pmatrix}0\end{pmatrix}`, options: { visible: false } },
        { latex: R`d_2=\begin{pmatrix}m\end{pmatrix}`, options: { visible: false } },
        { latex: R`d_1d_2=0`, options: { color: GRAY, visible: false } },
        { latex: R`\ker d_1/\operatorname{im}d_2\cong\mathbb{Z}/m\mathbb{Z}`, options: { color: GRAY, visible: false } },
      ],
    },
  ],
  '積分方程式・作用素・不動点反復': [
    {
      label: '正弦関数の列 sin nx の弱収束（強収束との違い）',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 5, xy: [-0.6, 7, -2.6, 2.6] },
      items: [
        { latex: 'n=3', param: 'n', options: slider(1, 20, 1) },
        { latex: R`g\left(x\right)=\frac{x}{3}`, options: { color: BLUE } },
        { latex: R`y=g\left(x\right)\sin nx\quad\left(0\le x\le2\pi\right)`, options: { color: RED } },
        { latex: R`\int_{0}^{2\pi}g\left(x\right)\sin nx\,dx`, options: { color: RED, visible: false } },
        { latex: R`\int_{0}^{2\pi}\sin^2nx\,dx`, options: { color: GRAY, visible: false } },
        { latex: R`f_k\left(x\right)=\sin kx`, options: { visible: false } },
        { latex: R`f_k\rightharpoonup0\text{ in }L^2\left(\left[0,2\pi\right]\right)`, options: { color: GRAY, visible: false } },
        { latex: R`f_k\to0\text{ in }L^2\left(\left[0,2\pi\right]\right)`, options: { color: GRAY, visible: false } },
      ],
    },
  ],
}
