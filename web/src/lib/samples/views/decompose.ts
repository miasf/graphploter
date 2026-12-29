// 内積・直交化・分解と誤差のサンプル（文書 37 の LN6。計算エンジンは core/src/views/decompose.rs）
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step?: number) => ({ slider: { min, max, complex: false, stack: false, ...(step ? { step } : {}) } })
const R = String.raw

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: '特異値分解 A = UΣVᵀ（単位円の 3 段階の変形）',
      flat: true,
      view: { dims: 3, half: 3.6 },
      items: [
        { latex: 'a=1.5', param: 'a', options: slider(-2, 2) },
        { latex: R`A=\begin{pmatrix}1&a\\0.5&2\end{pmatrix}`, options: { visible: false } },
        { latex: R`\left(U,\Sigma,V\right)=\operatorname{svd}\left(A\right)`, options: { color: '#2d70b3', lineWidth: 4 } },
        { latex: R`U\Sigma V^{\mathsf T}=A` },
      ],
    },
    {
      label: 'グラム–シュミットの直交化（行列 G で定めた内積）',
      flat: true,
      view: { dims: 3, half: 2.2 },
      play: 's',
      items: [
        { latex: 's=0.6', param: 's', options: slider(-0.9, 0.9) },
        { latex: R`G=\begin{pmatrix}1&s\\s&1\end{pmatrix}`, options: { visible: false } },
        { latex: R`\lVert\left(x,y\right)\rVert_G=1`, options: { color: '#999999', lineWidth: 3 } },
        { latex: R`P=\operatorname{gramschmidt}_{G}\left(\left(1,0\right),\left(0,1\right)\right)`, options: { color: '#c74440', lineWidth: 5 } },
        { latex: R`P^{\mathsf T}GP=I` },
        { latex: R`P^{\mathsf T}P=I` },
      ],
    },
  ],
  フーリエ: [
    {
      label: 'グラム–シュミットの直交化（重み (1 − t²)ᵃ）',
      flat: true,
      view: { dims: 3, half: 1.6 },
      items: [
        { latex: 'a=0', param: 'a', options: slider(0, 4, 1) },
        { latex: R`H\left(f,g\right)=\int_{-1}^{1}f\left(t\right)g\left(t\right)\left(1-t^2\right)^{a}dt` },
        { latex: R`y=\operatorname{gramschmidt}_{H}\left(1,x,x^2,x^3\right)`, options: { color: '#2d70b3', lineWidth: 4 } },
      ],
    },
  ],
  '確率・統計・情報': [
    {
      label: '重み付き最小二乗法（1 点の重み m）',
      flat: true,
      view: { dims: 3, half: 4, xy: [-1, 5, -1, 5] },
      play: 'm',
      items: [
        { latex: 'm=1', param: 'm', options: slider(0, 20) },
        { latex: R`A=\begin{pmatrix}1&0\\1&1\\1&2\\1&3\end{pmatrix}`, options: { visible: false } },
        { latex: R`b=\begin{pmatrix}0.5\\1\\4\\2\end{pmatrix}`, options: { visible: false } },
        { latex: R`W=\begin{pmatrix}1&0&0&0\\0&1&0&0\\0&0&m&0\\0&0&0&1\end{pmatrix}`, options: { visible: false } },
        { latex: R`c=\operatorname{lstsq}\left(A,b,W\right)`, options: { visible: false } },
        { latex: R`y=c_1+c_2x`, options: { color: '#2d70b3', lineWidth: 4 } },
        { latex: R`\left[\left(0,0.5\right),\left(1,1\right),\left(2,4\right),\left(3,2\right)\right]`, options: { color: '#c74440', lineWidth: 5 } },
      ],
    },
  ],
  数値計算と信号: [
    {
      label: '特異値分解による低階数近似（24 × 32 の行列）',
      flat: true,
      view: { dims: 3, half: 18, xy: [-2, 35, -26, 2] },
      items: [
        { latex: 'k=2', param: 'k', options: slider(0, 8, 1) },
        { latex: R`c\left(i,j\right)=e^{-\frac{\left(i-9\right)^2+\left(j-12\right)^2}{40}}+e^{-\frac{\left(i-16+0.3j\right)^2}{12}}`, options: { visible: false } },
        { latex: R`\operatorname{lowrank}\left(c,k,24,32\right)` },
      ],
    },
    {
      label: '部分ピボット選択と丸め誤差（2 元連立 1 次方程式）',
      flat: true,
      view: { dims: 3, half: 3, xy: [-3.4, 3, -1.4, 3] },
      items: [
        { latex: 'd=2', param: 'd', options: slider(1, 6, 1) },
        { latex: R`A=\begin{pmatrix}0.007&1.3\\0.9&0.6\end{pmatrix}`, options: { visible: false } },
        { latex: R`0.007x+1.3y=0.9`, options: { color: '#999999', lineWidth: 2 } },
        { latex: R`0.9x+0.6y=1.7`, options: { color: '#999999', lineWidth: 2 } },
        { latex: R`\operatorname{roundsolve}\left(A,\left(0.9,1.7\right),d\right)`, options: { color: '#c74440', lineWidth: 6 } },
        { latex: R`\operatorname{pivotsolve}\left(A,\left(0.9,1.7\right),d\right)`, options: { color: '#388c46', lineWidth: 6 } },
      ],
    },
  ],
}
