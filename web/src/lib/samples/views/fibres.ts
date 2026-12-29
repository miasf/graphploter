// 像の 1 点に、元の点がいくつ来ているか（core/src/views/fibres.rs。⚙「元の点を見る」）のサンプル。題と式は自分たちのもの
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step?: number) => ({
  slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) },
})
const R = String.raw

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const PURPLE = '#6042a6'

export const SAMPLES: ViewSamples = {
  関係と写像: [
    {
      label: '写像のファイバー（同じ値に写る元の集合）',
      flat: true,
      openFolder: true,
      play: 'c',
      view: { dims: 3, half: 6, xy: [-5, 12, -4.5, 4.5] },
      items: [
        { latex: 'c=0', param: 'c', options: slider(-1, 1, 0.5) },
        { latex: R`X=\left\{-3,-2,-1,0,1,2,3\right\}`, options: { visible: false } },
        { latex: R`g\left(x\right)=\left(x-c\right)^2-1`, options: { visible: false } },
        { latex: R`\left\{g\left(x\right)\mid x\in X\right\}`, options: { color: BLUE, view: { fibre: true, fibat: 2, fibw: 'x', 'panel.fibw': 'x' } } },
      ],
    },
    {
      label: '関係の合成と中間の元（x < y < z）',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 6, xy: [-3, 10, -5, 7] },
      items: [
        { latex: 'n=5', param: 'n', options: slider(3, 6, 1) },
        { latex: R`A=\left\{k\in\mathbb Z\mid 1\le k\le n\right\}`, options: { visible: false } },
        { latex: R`R=\left\{\left(x,y\right)\in A\times A\mid x<y\right\}`, options: { visible: false } },
        { latex: R`R\circ R`, options: { color: PURPLE, view: { fibre: true } } },
      ],
    },
    {
      label: '経路の数と二項係数（1 を足すか引くか）',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 6, xy: [-6, 8, -7, 3.5] },
      items: [
        { latex: 'n=4', param: 'n', options: slider(1, 6, 1) },
        { latex: R`X_0=\left\{1\right\}`, options: { visible: false, view: { line: true } } },
        { latex: R`X_{k+1}=\left\{x+1\mid x\in X_k\right\}\cup\left\{x-1\mid x\in X_k\right\}`, options: { visible: false } },
        { latex: R`X_n`, options: { color: GREEN, view: { fibre: true, line: true } } },
      ],
    },
  ],
  '確率・統計・情報': [
    {
      label: '確率変数の変換（一様分布に従う X の 2 乗）',
      flat: true,
      openFolder: true,
      play: 'a',
      view: { dims: 3, half: 6, xy: [-3, 10, -3, 3.5] },
      items: [
        { latex: 'a=1', param: 'a', options: slider(0.5, 3, 0.5) },
        { latex: R`X\sim U\left(-a,3\right)`, options: { visible: false } },
        { latex: R`Y=X^2`, options: { visible: false } },
        { latex: R`\left\{x^2\mid x\in\left[-a,3\right]\right\}`, options: { color: RED, view: { fibre: true, fiby: 0.5 } } },
        { latex: R`P\left(Y\le 0.5\right)`, options: { color: BLUE } },
      ],
    },
  ],
}
