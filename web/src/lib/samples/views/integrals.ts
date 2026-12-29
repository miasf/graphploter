// いろいろな積分を、定義の和（小片の大きさ × 値の合計）で計算するサンプル（文書 30 の DF14）。どれも n を ▶ で増やすと、下の「本当の値」の行に近づく。
// 題名の頭の【 】は積分の種類（2026-12-23 に利用者の頼み。欄の全部のサンプルでそろえる）
import type { ViewSamples } from './index.ts'

const RED = '#c74440'
const BLUE = '#2d70b3'
const GREEN = '#388c46'
const PURPLE = '#6042a6'
const ORANGE = '#fa7e19'

const count = (n: number, max: number, min = 1) => ({
  latex: `n=${n}`,
  param: 'n',
  options: { slider: { min, max, complex: false, stack: false, step: 1, stepExpr: '1' } },
})
const hidden = (latex: string, view?: Record<string, string>) => ({ latex, options: { visible: false, ...(view ? { view } : {}) } })
/** 分割 Δ と、真ん中の代表点 */
const cuts = (ends: string, letter = 'x') => [
  hidden(String.raw`\Delta=\operatorname{partition}\left(\left[${ends}\right],n\right)`),
  hidden(String.raw`\zeta_k\in\left[${letter}_{k-1},${letter}_k\right]`, { pick: 'middle' }),
]
const grid = (a: string, b: string, m = 'n') => [
  hidden(String.raw`\Delta_1=\operatorname{partition}\left(\left[${a}\right],n\right)`),
  hidden(String.raw`\Delta_2=\operatorname{partition}\left(\left[${b}\right],${m}\right)`),
]
const middle = (letter = 'u') => hidden(String.raw`\sigma_i\in\left[${letter}_{i-1},${letter}_i\right]`, { pick: 'middle' })

export const SAMPLES: ViewSamples = {
  'リーマン和とリーマン積分': [
    {
      label: '断面積の積分（四角錐の体積）',
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 2 },
      items: [
        count(6, 40),
        hidden(String.raw`A\left(x\right)=\left(2-x\right)^2`),
        ...cuts('0,2'),
        { latex: String.raw`R\left(A,\Delta,\zeta\right)`, options: { color: BLUE, view: { shape: 'square' } } },
        { latex: String.raw`\int_0^2A\left(x\right)dx`, options: { color: RED, visible: false } },
      ],
    },
    {
      label: '回転体の体積（円板法と球）',
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 2.4 },
      items: [
        count(8, 40),
        hidden(String.raw`f\left(x\right)=\sqrt{4-x^2}`),
        ...cuts('-2,2'),
        { latex: String.raw`R\left(\pi f\left(x\right)^2,\Delta,\zeta\right)`, options: { color: BLUE, view: { shape: 'disk' } } },
        { latex: String.raw`\int_{-2}^2\pi\left(4-x^2\right)dx`, options: { color: RED, visible: false } },
      ],
    },
    {
      label: '回転体の体積（ワッシャー法と 2 つの曲線）',
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 1.2 },
      items: [
        count(6, 40),
        hidden(String.raw`f\left(x\right)=\sqrt{x}`),
        hidden(String.raw`g\left(x\right)=x^2`),
        ...cuts('0,1'),
        { latex: String.raw`R\left(\pi\left(f\left(x\right)^2-g\left(x\right)^2\right),\Delta,\zeta\right)`, options: { color: BLUE, view: { shape: 'disk', hole: 'g(x)' } } },
        { latex: String.raw`\int_0^1\pi\left(x-x^4\right)dx`, options: { color: RED, visible: false } },
      ],
    },
    {
      label: '回転体の体積（バームクーヘン積分）',
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 2.2 },
      items: [
        count(5, 30),
        hidden(String.raw`f\left(x\right)=2x^2-x^3`),
        ...cuts('0,2'),
        { latex: String.raw`R\left(2\pi xf\left(x\right),\Delta,\zeta\right)`, options: { color: BLUE, view: { shape: 'shell' } } },
        { latex: String.raw`\int_0^22\pi xf\left(x\right)dx`, options: { color: RED, visible: false } },
      ],
    },
    {
      label: '回転体の体積（円筒の和と円板の和の比較）',
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 1.3 },
      items: [
        count(4, 30),
        ...cuts('0,1'),
        { latex: String.raw`R\left(2\pi x\left(1-x^2\right),\Delta,\zeta\right)`, options: { color: BLUE, view: { shape: 'shell' } } },
        { latex: String.raw`R\left(\pi\left(1-x\right),\Delta\right)`, options: { color: ORANGE, visible: false, view: { shape: 'disk' } } },
        { latex: String.raw`\int_0^12\pi x\left(1-x^2\right)dx`, options: { color: RED, visible: false } },
      ],
    },
    {
      label: 'パップス＝ギュルダンの定理（トーラスの体積）',
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 3.2 },
      items: [
        count(8, 40),
        { latex: 'c=2', param: 'c', options: { slider: { min: 1, max: 2.2, complex: false, stack: false, step: 0.1, stepExpr: '0.1' } } },
        hidden(String.raw`f\left(x\right)=c+\sqrt{1-x^2}`),
        hidden(String.raw`g\left(x\right)=c-\sqrt{1-x^2}`),
        ...cuts('-1,1'),
        { latex: String.raw`R\left(\pi\left(f\left(x\right)^2-g\left(x\right)^2\right),\Delta,\zeta\right)`, options: { color: BLUE, view: { shape: 'disk', hole: 'g(x)' } } },
        { latex: String.raw`2\pi c\cdot\pi`, options: { color: RED, visible: false } },
      ],
    },
    {
      label: '極座標の面積（カージオイドと扇形の和）',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 1.8, xy: [-1.2, 2.6, -1.7, 1.7] },
      items: [
        count(12, 60),
        { latex: String.raw`r=1+\cos\theta`, options: { color: GREEN } },
        ...cuts('0,2\\pi', 't'),
        { latex: String.raw`R\left(\frac{1}{2}\left(1+\cos t\right)^2,\Delta,\zeta\right)`, options: { color: BLUE, view: { shape: 'sector' } } },
        { latex: String.raw`\int_0^{2\pi}\frac{1}{2}\left(1+\cos t\right)^2dt`, options: { color: RED, visible: false } },
      ],
    },
    {
      label: 'サイクロイドの面積（媒介変数表示の積分）',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 3.4, xy: [-0.5, 6.8, -1.5, 3.5] },
      items: [
        count(10, 60),
        { latex: String.raw`\left(t-\sin t,1-\cos t\right)\ \left(0\le t\le2\pi\right)`, options: { color: GREEN } },
        ...cuts('0,2\\pi', 't'),
        { latex: String.raw`R\left(1-\cos t,\Delta,\zeta;t-\sin t\right)`, options: { color: BLUE } },
        { latex: String.raw`\int_0^{2\pi}\left(1-\cos t\right)^2dt`, options: { color: RED, visible: false } },
      ],
    },
    {
      label: 'サイクロイドの長さ（弦の長さの和）',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 3.4, xy: [-0.5, 6.8, -1.5, 3.5] },
      items: [
        count(5, 40),
        { latex: String.raw`c\left(t\right)=\left(t-\sin t,1-\cos t\right)`, options: { color: GREEN } },
        ...cuts('0,2\\pi', 't'),
        { latex: String.raw`R\left(1,\Delta,\zeta;c\right)`, options: { color: BLUE } },
        { latex: String.raw`\int_0^{2\pi}2\sin\frac{t}{2}\,dt`, options: { color: RED, visible: false } },
      ],
    },
    {
      label: '面積分による質量（面密度 z² の球面）',
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 1.4 },
      items: [
        count(6, 20, 2),
        hidden(String.raw`f\left(x,y,z\right)=z^2`),
        hidden(String.raw`S\left(u,v\right)=\left(\sin u\cos v,\sin u\sin v,\cos u\right)`),
        ...grid('0,\\pi', '0,2\\pi', '2n'),
        middle(),
        { latex: String.raw`R\left(f,\Delta_1\times\Delta_2,\sigma;S\right)`, options: { color: BLUE } },
        { latex: String.raw`\int_0^{2\pi}\int_0^{\pi}\cos^2u\sin u\,du\,dv`, options: { color: RED, visible: false } },
      ],
    },
    {
      label: '流束の面積分（回転放物面を通る流れ）',
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 1.6 },
      items: [
        count(4, 16, 2),
        hidden(String.raw`F\left(x,y,z\right)=\left(x,y,z\right)`),
        hidden(String.raw`S\left(u,v\right)=\left(u\cos v,u\sin v,1-u^2\right)`),
        ...grid('0,1', '0,2\\pi', '3n'),
        middle(),
        { latex: String.raw`R\left(F,\Delta_1\times\Delta_2,\sigma;S\right)`, options: { color: BLUE } },
        { latex: String.raw`\int_0^{2\pi}\int_0^1\left(u+u^3\right)du\,dv`, options: { color: RED, visible: false } },
      ],
    },
    {
      label: '三重積分のリーマン和（密度 x² + y² の立方体）',
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 1.1 },
      items: [
        count(4, 9),
        hidden(String.raw`f\left(x,y,z\right)=x^2+y^2`),
        hidden(String.raw`\Delta=\operatorname{partition}\left(\left[0,1\right],n\right)`),
        middle('x'),
        { latex: String.raw`R\left(f,\Delta\times\Delta\times\Delta,\sigma\right)`, options: { color: BLUE } },
        { latex: String.raw`\int_0^1\int_0^1\int_0^1\left(x^2+y^2\right)dx\,dy\,dz`, options: { color: RED, visible: false } },
      ],
    },
    {
      label: '四重積分のリーマン和（4次元の立方体）',
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 1.5 },
      items: [
        count(3, 10),
        hidden(String.raw`f\left(x,y,z,p\right)=x^2+y^2+z^2+p^2`),
        hidden(String.raw`\Delta=\operatorname{partition}\left(\left[0,1\right],n\right)`),
        middle('x'),
        { latex: String.raw`R\left(f,\Delta\times\Delta\times\Delta\times\Delta,\sigma\right)`, options: { color: BLUE } },
        { latex: String.raw`4\int_0^1x^2dx`, options: { color: RED, visible: false } },
      ],
    },
    {
      label: '3次元球面の体積（4次元の媒介変数表示）',
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 1.5 },
      items: [
        count(4, 14, 2),
        hidden(String.raw`S\left(u,v,w\right)=\left(\cos u,\sin u\cos v,\sin u\sin v\cos w,\sin u\sin v\sin w\right)`),
        ...grid('0,\\pi', '0,\\pi'),
        hidden(String.raw`\Delta_3=\operatorname{partition}\left(\left[0,2\pi\right],n\right)`),
        middle(),
        { latex: String.raw`R\left(1,\Delta_1\times\Delta_2\times\Delta_3,\sigma;S\right)`, options: { color: BLUE } },
        { latex: String.raw`2\pi^2`, options: { color: RED, visible: false } },
        { latex: String.raw`R\left(x^2,\Delta_1\times\Delta_2\times\Delta_3,\sigma;S\right)`, options: { color: BLUE } },
        { latex: String.raw`\frac{\pi^2}{2}`, options: { color: RED, visible: false } },
      ],
    },
    {
      label: 'ヤコビアンと像の面積（写像 (u² − v², 2uv)）',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 1.6, xy: [-1.4, 1.6, -0.4, 2.3] },
      items: [
        count(5, 20),
        hidden(String.raw`F\left(u,v\right)=\left(u^2-v^2,2uv\right)`),
        ...grid('0,1', '0,1'),
        middle(),
        { latex: String.raw`R\left(1,\Delta_1\times\Delta_2,\sigma;F\right)`, options: { color: BLUE } },
        { latex: String.raw`\left|\det J_F\left(1,\frac{1}{2}\right)\right|`, options: { color: PURPLE, visible: false } },
        { latex: String.raw`\int_0^1\int_0^1\left|\det J_F\left(u,v\right)\right|du\,dv`, options: { color: RED, visible: false } },
      ],
    },
    {
      label: '極座標による二重積分（ガウス関数と円板）',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 2.3, xy: [-2.6, 2.6, -2.3, 2.3] },
      items: [
        count(4, 16),
        hidden(String.raw`f\left(x,y\right)=e^{-x^2-y^2}`),
        hidden(String.raw`X\left(u,v\right)=u\cos v`),
        hidden(String.raw`Y\left(u,v\right)=u\sin v`),
        ...grid('0,2', '0,2\\pi', '3n'),
        middle(),
        { latex: String.raw`R\left(f,\Delta_1\times\Delta_2,\sigma;\left(X\left(u,v\right),Y\left(u,v\right)\right)\right)`, options: { color: BLUE } },
        { latex: String.raw`\int_0^{2\pi}\int_0^2e^{-u^2}\left|\frac{\partial\left(X,Y\right)}{\partial\left(u,v\right)}\right|du\,dv`, options: { color: RED, visible: false } },
      ],
    },
  ],
}
