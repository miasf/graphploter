// 格子の絵と表のサンプル（文書 25 の FV5）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 例: '離散数学': [{ label: '…', items: [{ latex: String.raw`…` }] }]。1 つ 3 秒以内・題名は自分たちの言葉で
import type { ViewSamples } from './index.ts'

/** 表の中身の関数・関係の行（曲面や点が表に重ならないように隠す） */
const hidden = { visible: false }

const slider = (min: number, max: number, step = 1) => ({
  slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) },
})

const RED = '#c74440'
const BLUE = '#2d70b3'

export const SAMPLES: ViewSamples = {
  '離散数学': [
    {
      label: 'p を法とする乗法の表',
      flat: true,
      openFolder: true,
      play: 'p',
      view: { dims: 3, half: 7, xy: [-1, 14, -13.5, 0.5] },
      items: [
        { latex: 'p=7', param: 'p', options: slider(2, 12) },
        { latex: String.raw`c\left(i,j\right)=\operatorname{mod}\left(ij,p\right)`, options: hidden },
        { latex: String.raw`\operatorname{table}\left(c,12,12\right)` },
      ],
    },
    {
      label: '整除関係の表（60 の約数）',
      flat: true,
      view: { dims: 3, half: 7, xy: [-1, 14, -13.5, 0.5] },
      items: [
        { latex: String.raw`A=\left\{1,2,3,4,5,6,10,12,15,20,30,60\right\}` },
        { latex: String.raw`R=\left\{\left(x,y\right)\in A\times A\mid\operatorname{mod}\left(y,x\right)=0\right\}`, options: hidden },
        { latex: String.raw`\operatorname{table}\left(R\right)` },
      ],
    },
    {
      label: '二項係数の剰余（パスカルの三角形の模様）',
      flat: true,
      openFolder: true,
      play: 'm',
      view: { dims: 3, half: 34, xy: [-3, 67, -66, 2] },
      items: [
        { latex: 'm=2', param: 'm', options: slider(2, 7) },
        { latex: String.raw`c\left(i,j\right)=\operatorname{mod}\left(\binom{i}{j},m\right)`, options: hidden },
        { latex: String.raw`\operatorname{table}\left(c,64,64\right)`, options: { view: { zero: true, numbers: false } } },
      ],
    },
  ],
  '数論と保型形式': [
    {
      label: 'ウラムの螺旋（2000 以下の素数の配置）',
      flat: true,
      view: { dims: 3, half: 23, xy: [-23, 23, -23, 23] },
      items: [{ latex: String.raw`\operatorname{table}\left(\operatorname{isprime},2000\right)`, options: { view: { layout: 'spiral', numbers: false } } }],
    },
    {
      label: '素数の表と剰余類（幅 m で折り返す配置）',
      flat: true,
      openFolder: true,
      play: 'm',
      view: { dims: 3, half: 24, xy: [-2, 42, -42, 1] },
      items: [
        { latex: 'm=30', param: 'm', options: slider(20, 40) },
        { latex: String.raw`\operatorname{table}\left(\operatorname{isprime},1200,m\right)` },
      ],
    },
    {
      label: '円周の上の格子点（x² + y² = N の整数解）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 10, xy: [-10.5, 10.5, -10.5, 10.5] },
      items: [
        { latex: 'N=65', param: 'N', options: slider(1, 100) },
        { latex: 'x^2+y^2=N', options: { color: BLUE } },
        { latex: String.raw`\left\{\left(x,y\right)\in\mathbb{Z}^2\mid x^2+y^2=N\right\}`, options: { color: RED } },
      ],
    },
    {
      label: '原点から見える格子点（互いに素な座標）',
      flat: true,
      view: { dims: 3, half: 10, xy: [-15.5, 15.5, -15.5, 15.5] },
      items: [{ latex: String.raw`\left\{\left(x,y\right)\in\mathbb{Z}^2\mid\gcd\left(x,y\right)=1\right\}`, options: { color: BLUE } }],
    },
  ],
  '金融・生物・音・暗号': [
    {
      label: 'ひまわりの種の配列とフィボナッチ数',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 14, xy: [-14, 14, -14, 14] },
      items: [
        { latex: 'm=21', param: 'm', options: slider(2, 55) },
        { latex: String.raw`\operatorname{table}\left(\operatorname{mod}\left(n,m\right),500\right)`, options: { view: { layout: 'golden', color: 'value' } } },
      ],
    },
  ],
  '点集合位相': [
    {
      label: 'カントール集合と 3 進展開（6 段目までの近似）',
      flat: true,
      view: { dims: 3, half: 4, xy: [-0.08, 1.08, -7, 0] },
      items: [
        {
          latex: String.raw`C_n=\left\{x\mid0\le x\le1,\sum_{k=1}^{n}\mathbf{1}_{\operatorname{mod}\left(\left\lfloor3^kx\right\rfloor,3\right)=1}=0\right\}`,
          options: { color: BLUE },
        },
        { latex: String.raw`\operatorname{table}\left(C,6\right)`, options: { color: BLUE } },
      ],
    },
  ],
  'ベクトル・行列': [
    {
      label: 'ヒルベルト行列 1/(i + j − 1) の成分の大きさ',
      flat: true,
      view: { dims: 3, half: 5, xy: [-1, 10, -9, 0.5] },
      items: [
        { latex: String.raw`c\left(i,j\right)=\frac{1}{i+j-1}`, options: hidden },
        { latex: String.raw`\operatorname{table}\left(c,8,8\right)` },
      ],
    },
  ],
}
