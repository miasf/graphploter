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
      label: '1 枚の葉から花を作る — 360°/n 回す r と裏返す s を何回でも使うと、2n 枚で閉じる（n を変える。葉をたたくと、写した道が出る）',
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
      label: '壁紙の模様 — 横へずらす p と、裏返しながら上へずらす q だけで、しずくの形が面を埋めていく（▶ で写す回数が増える）',
      flat: true,
      view: { dims: 3, half: 3, xy: [-3.8, 3.8, -3, 3] },
      items: [
        { latex: String.raw`S=\left\{\left(x,y\right)\mid\left(x-0.5y^2-0.3\right)^2+\left(0.7y-0.1\right)^2\le0.05\left(1.6-y\right)\right\}`, options: HIDDEN },
        { latex: String.raw`p\left(x,y\right)=\left(x+1.4,y\right)`, options: HIDDEN },
        { latex: String.raw`q\left(x,y\right)=\left(-x,y+1\right)`, options: HIDDEN },
        { latex: String.raw`\operatorname{act}\left(S,p,q\right)`, options: { color: BLUE, view: { color: 'flip' } } },
      ],
    },
    {
      label: '立方体を回す 24 通り — 90° の回転 2 つ（a は x 軸、b は z 軸のまわり）だけで全部の向きに届く。角の近くの玉が 24 個になる',
      view: { dims: 3, half: 3.4 },
      items: [
        { latex: String.raw`S=\left\{\left(x,y,z\right)\mid\left(x-2.6\right)^2+\left(y-0.8\right)^2+\left(z-1.7\right)^2\le0.25\right\}`, options: HIDDEN },
        { latex: String.raw`a\left(x,y,z\right)=\left(x,-z,y\right)`, options: HIDDEN },
        { latex: String.raw`b\left(x,y,z\right)=\left(-y,x,z\right)`, options: HIDDEN },
        { latex: String.raw`\operatorname{act}\left(S,a,b\right)`, options: { color: BLUE } },
      ],
    },
    {
      label: '自分の写像で写す — 曲げてから回す h とその逆で、小さな円板が伸びながら輪に並ぶ（c で回る角が変わる。h は 1 次でなくてもよい）',
      flat: true,
      view: { dims: 3, half: 1.3, xy: [-1.6, 1.6, -1.3, 1.3] },
      items: [
        { latex: 'c=0.4', param: 'c', options: slider(-0.9, 0.9) },
        { latex: String.raw`S=\left\{\left(x,y\right)\mid\left(x-0.5\right)^2+y^2\le0.02\right\}`, options: HIDDEN },
        { latex: String.raw`h\left(x,y\right)=\left(y,-x+2cy+y^2\right)`, options: HIDDEN },
        { latex: String.raw`\operatorname{act}\left(S,h\right)`, options: { color: RED, view: { length: 8 } } },
      ],
    },
  ],
  双曲幾何: [
    {
      label: '1 枚のタイルで上半平面を埋める — z + 1 と −1/z で写すと、下へ行くほど小さくなって隙間なく並ぶ（▶ で写す回数が増える）',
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
  ],
  フラクタル: [
    {
      label: '3 枚の丸い鏡に映す — 互いに接する 3 つの円での反転をくり返すと、真ん中の円板の像が隙間を埋めていく（▶）',
      flat: true,
      view: { dims: 3, half: 2.4, xy: [-2.8, 2.8, -1.9, 2.9] },
      items: [
        { latex: String.raw`k=\sqrt3`, options: HIDDEN },
        { latex: String.raw`S=\left\{\left(x,y\right)\mid x^2+y^2\le\left(2-k\right)^2\right\}`, options: HIDDEN },
        { latex: String.raw`f\left(z\right)=2i+\frac{3}{\overline{z-2i}}`, options: HIDDEN },
        { latex: String.raw`g\left(z\right)=-k-i+\frac{3}{\overline{z+k+i}}`, options: HIDDEN },
        { latex: String.raw`h\left(z\right)=k-i+\frac{3}{\overline{z-k+i}}`, options: HIDDEN },
        { latex: String.raw`\operatorname{act}\left(S,f,g,h\right)`, options: { color: BLUE } },
        { latex: String.raw`x^2+\left(y-2\right)^2=3`, options: { color: GRAY } },
        { latex: String.raw`\left(x+k\right)^2+\left(y+1\right)^2=3`, options: { color: GRAY } },
        { latex: String.raw`\left(x-k\right)^2+\left(y+1\right)^2=3`, options: { color: GRAY } },
      ],
    },
  ],
}
