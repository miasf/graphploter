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
      label: '掛け算の余りの表 — p で割った余りを 12 × 12 のマスに（p を ▶。p が素数なら、p の倍数でない行にはどの余りも出る）',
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
      label: '約数の関係の表 — 60 の約数どうしで「割り切る」マスだけが塗られる（集合 A と条件を自分のものに替える）',
      flat: true,
      view: { dims: 3, half: 7, xy: [-1, 14, -13.5, 0.5] },
      items: [
        { latex: String.raw`A=\left\{1,2,3,4,5,6,10,12,15,20,30,60\right\}` },
        { latex: String.raw`R=\left\{\left(x,y\right)\in A\times A\mid\operatorname{mod}\left(y,x\right)=0\right\}`, options: hidden },
        { latex: String.raw`\operatorname{table}\left(R\right)` },
      ],
    },
    {
      label: '二項係数の余り — C(i, j) を m で割ると三角形が入れ子になる（m を ▶。m = 2 は偶奇、素数ごとに大きさの違う入れ子）',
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
      label: '素数を四角のらせんに並べる — 1 から 2000 を真ん中から巻くと、素数が斜めの筋に集まる',
      flat: true,
      view: { dims: 3, half: 23, xy: [-23, 23, -23, 23] },
      items: [{ latex: String.raw`\operatorname{table}\left(\operatorname{isprime},2000\right)`, options: { view: { layout: 'spiral', numbers: false } } }],
    },
    {
      label: '素数を幅 m で折り返す — m が 6 や 30 の倍数のとき、素数が縦の縞にそろう（m を ▶）',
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
      label: '円の上の整数の点 — x² + y² = N を満たす点は、N によって 0 個から 12 個以上まで変わる（N を動かす。25・50・65 が多い）',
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
      label: '原点から見える格子の点 — 最大公約数が 1 の点だけ。割合は 6/π² ≈ 0.61（条件を自分の式に替える）',
      flat: true,
      view: { dims: 3, half: 10, xy: [-15.5, 15.5, -15.5, 15.5] },
      items: [{ latex: String.raw`\left\{\left(x,y\right)\in\mathbb{Z}^2\mid\gcd\left(x,y\right)=1\right\}`, options: { color: BLUE } }],
    },
  ],
  '金融・生物・音・暗号': [
    {
      label: 'ひまわりの種の並び — 黄金角ずつ回して置いた 500 個。番号を m で割った余りで塗ると腕が見える（m = 21 と 34 は続いた腕、20 はばらける）',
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
      label: '真ん中を抜き続ける集合の段 — n 段目は 3 進の小数の n 桁目までに 1 が出ない数。帯は 2ⁿ 本、長さの和は (2/3)ⁿ',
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
      label: '行列の成分の大きさを色で見る — 1/(i + j − 1) の表は左上に大きさが偏る（c を自分の式に替える）',
      flat: true,
      view: { dims: 3, half: 5, xy: [-1, 10, -9, 0.5] },
      items: [
        { latex: String.raw`c\left(i,j\right)=\frac{1}{i+j-1}`, options: hidden },
        { latex: String.raw`\operatorname{table}\left(c,8,8\right)` },
      ],
    },
  ],
}
