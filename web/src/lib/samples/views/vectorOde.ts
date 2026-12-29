// ベクトルの微分方程式のサンプル（core/src/vector_ode.rs）。方程式・条件・主張を、教科書と同じように 1 行ずつ書く
import type { ViewSamples } from './index.ts'

const raw = String.raw
const slider = (min: number, max: number, step: number) => ({ slider: { min, max, step, complex: false, stack: false } })

export const SAMPLES: ViewSamples = {
  物理: [
    {
      label: '斜方投射のベクトル方程式（重力と空気抵抗）',
      flat: true,
      view: { dims: 3, half: 6, xy: [-1, 11, -4, 5] },
      items: [
        { latex: 'g=1', param: 'g', options: slider(0.5, 2, 0.1) },
        { latex: 'k=0.2', param: 'k', options: slider(0, 1, 0.05) },
        { latex: raw`\mathbf r''=\left(0,-g\right)-k\mathbf r',\ 0\le t\le6`, options: { color: '#2d70b3' } },
        { latex: raw`\mathbf r(0)=\left(0,0\right)` },
        { latex: raw`\mathbf r'(0)=\left(2,2.5\right)` },
      ],
    },
    {
      label: '逆 2 乗の中心力による運動（角運動量の保存）',
      flat: true,
      view: { dims: 3, half: 3, xy: [-4, 2, -2.5, 2.5] },
      items: [
        { latex: 's=1.2', param: 's', options: slider(0.7, 1.35, 0.05) },
        { latex: raw`\mathbf r''=-\frac{\mathbf r}{\left|\mathbf r\right|^3}`, options: { color: '#c74440' } },
        { latex: raw`\mathbf r(0)=\left(1,0\right)` },
        { latex: raw`\mathbf r'(0)=\left(0,s\right)` },
        { latex: raw`\frac{d}{dt}\left(\mathbf r\times\mathbf r'\right)=0` },
        { latex: raw`\frac{d}{dt}\left(\frac12\left|\mathbf r'\right|^2-\frac1{\left|\mathbf r\right|}\right)=0` },
      ],
    },
    {
      label: '一様な磁場の中の荷電粒子（らせん運動）',
      view: { dims: 3, half: 3 },
      items: [
        { latex: 'b=2', param: 'b', options: slider(0.5, 4, 0.1) },
        { latex: raw`\mathbf B=\left(0,0,b\right)`, options: { visible: false } },
        { latex: raw`\mathbf r''=\mathbf r'\times\mathbf B,\ 0\le t\le12`, options: { color: '#6042a6' } },
        { latex: raw`\mathbf r(0)=\left(0,1,-3\right)` },
        { latex: raw`\mathbf r'(0)=\left(2,0,0.5\right)` },
        { latex: raw`\left|\mathbf r'(t)\right|=\left|\mathbf r'(0)\right|` },
      ],
    },
    {
      label: '減衰振動のベクトル方程式とエネルギーの減少',
      flat: true,
      view: { dims: 3, half: 3 },
      items: [
        { latex: 'k=4', param: 'k', options: slider(1, 9, 0.5) },
        { latex: 'c=0.2', param: 'c', options: slider(0, 1, 0.05) },
        { latex: raw`\mathbf r''=-k\mathbf r-c\mathbf r'`, options: { color: '#388c46' } },
        { latex: raw`\mathbf r(0)=\left(2,0\right)` },
        { latex: raw`\mathbf r'(0)=\left(0,3\right)` },
        { latex: raw`E(t)=\frac12\left|\mathbf r'(t)\right|^2+\frac k2\left|\mathbf r(t)\right|^2`, options: { visible: false } },
        { latex: raw`E'(t)=-c\left|\mathbf r'(t)\right|^2` },
      ],
    },
  ],
}
