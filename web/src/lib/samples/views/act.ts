// 作用で写すのサンプル（文書 25 の FV6）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 例: '対称性と群': [{ label: '…', items: [{ latex: String.raw`…` }] }]。1 つ 3 秒以内・題名は自分たちの言葉で
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step = 0.01) => ({
  slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) },
})

const RED = '#c74440'
const BLUE = '#2d70b3'
const GRAY = '#9a9aa2'

/** 写すもとになる行（絵は act の行が描くので隠しておく） */
const HIDDEN = { visible: false }

export const SAMPLES: ViewSamples = {
  '対称性と群': [
    {
      label: '二面体群の軌道（1 枚の葉から作る花）',
      flat: true,
      view: { dims: 3, half: 2.2, xy: [-2.8, 2.8, -2.2, 2.2] },
      items: [
        { latex: 'n=5', param: 'n', options: slider(2, 12, 1) },
        { latex: String.raw`S=\left\{\left(x,y\right)\mid\left(x-1.2\right)^2+9\left(y-0.35x\right)^2\le0.6\right\}`, options: HIDDEN },
        {
          latex: String.raw`r\left(x,y\right)=\left(x\cos\frac{2\pi}{n}-y\sin\frac{2\pi}{n},x\sin\frac{2\pi}{n}+y\cos\frac{2\pi}{n}\right)`,
          options: HIDDEN,
        },
        { latex: String.raw`s\left(x,y\right)=\left(x,-y\right)`, options: HIDDEN },
        { latex: String.raw`\operatorname{act}\left(S,r,s\right)`, options: { color: RED } },
      ],
    },
    {
      label: '壁紙群 pg（平行移動とすべり鏡映）',
      flat: true,
      view: { dims: 3, half: 3, xy: [-3.8, 3.8, -3, 3] },
      items: [
        { latex: String.raw`S=\left\{\left(x,y\right)\mid\left(x-0.5y^2-0.3\right)^2+\left(0.7y-0.1\right)^2\le0.09\left(1.6-y\right)\right\}`, options: HIDDEN },
        { latex: String.raw`p\left(x,y\right)=\left(x+1.4,y\right)`, options: HIDDEN },
        { latex: String.raw`q\left(x,y\right)=\left(-x,y+1\right)`, options: HIDDEN },
        { latex: String.raw`\operatorname{act}\left(S,p,q\right)`, options: { color: BLUE, view: { color: 'flip' } } },
      ],
    },
    {
      label: '立方体の回転群（24 個の回転）',
      view: { dims: 3, half: 3.4 },
      items: [
        { latex: String.raw`S=\left\{\left(x,y,z\right)\mid\left(x-2.6\right)^2+\left(y-0.8\right)^2+\left(z-1.7\right)^2\le0.25\right\}`, options: HIDDEN },
        { latex: String.raw`a\left(x,y,z\right)=\left(x,-z,y\right)`, options: HIDDEN },
        { latex: String.raw`b\left(x,y,z\right)=\left(-y,x,z\right)`, options: HIDDEN },
        { latex: String.raw`\operatorname{act}\left(S,a,b\right)`, options: { color: BLUE } },
      ],
    },
    {
      label: '面積を保つエノン写像の反復（非線形写像の群）',
      flat: true,
      view: { dims: 3, half: 1.3, xy: [-1.6, 1.6, -1.3, 1.3] },
      items: [
        { latex: 'c=0.4', param: 'c', options: slider(-0.9, 0.9) },
        { latex: String.raw`S=\left\{\left(x,y\right)\mid\left(x-0.5\right)^2+y^2\le0.015\right\}`, options: HIDDEN },
        { latex: String.raw`h\left(x,y\right)=\left(y,-x+2cy+y^2\right)`, options: HIDDEN },
        { latex: String.raw`\operatorname{act}\left(S,h\right)`, options: { color: RED, view: { length: 5 } } },
      ],
    },
  ],
  双曲幾何: [
    {
      label: 'モジュラー群による上半平面の敷き詰め',
      flat: true,
      view: { dims: 3, half: 1.5, xy: [-1.9, 1.9, -0.2, 2.4] },
      items: [
        { latex: String.raw`S=\left\{\left(x,y\right)\mid-\frac12\le x\le\frac12,x^2+y^2\ge1,y>0\right\}`, options: HIDDEN },
        { latex: String.raw`f\left(z\right)=z+1`, options: HIDDEN },
        { latex: String.raw`g\left(z\right)=-\frac1z`, options: HIDDEN },
        { latex: String.raw`\operatorname{act}\left(S,f,g\right)`, options: { color: BLUE } },
        { latex: 'y=0', options: { color: GRAY } },
      ],
    },
    {
      label: '円に関する反転の合成と軌道（互いに接する 3 円）',
      flat: true,
      view: { dims: 3, half: 1.25, xy: [-1.5, 1.5, -1.25, 1.25] },
      items: [
        { latex: String.raw`S=\left\{\left(x,y\right)\mid x^2+y^2\le\left(2-\sqrt3\right)^2\right\}`, options: HIDDEN },
        { latex: String.raw`f\left(z\right)=2i+\frac{3}{\overline{z-2i}}`, options: HIDDEN },
        { latex: String.raw`g\left(z\right)=-\sqrt3-i+\frac{3}{\overline{z+\sqrt3+i}}`, options: HIDDEN },
        { latex: String.raw`h\left(z\right)=\sqrt3-i+\frac{3}{\overline{z-\sqrt3+i}}`, options: HIDDEN },
        { latex: String.raw`\operatorname{act}\left(S,f,g,h\right)`, options: { color: BLUE } },
        { latex: String.raw`x^2+\left(y-2\right)^2=3`, options: { color: GRAY } },
        { latex: String.raw`\left(x+\sqrt3\right)^2+\left(y+1\right)^2=3`, options: { color: GRAY } },
        { latex: String.raw`\left(x-\sqrt3\right)^2+\left(y+1\right)^2=3`, options: { color: GRAY } },
      ],
    },
  ],
}
