// テンソル場のサンプル（計算エンジンの core/src/derivatives/covariant.rs・induced.rs・core/src/views/matrix_field.rs）。欄の題名ごとに書くと、
// その欄の終わりに足される。基底を変えたときの長さ・対称行列の主軸・符号の不定な計量の光円錐・曲面から決まる計量と曲率を、1 つずつ
import type { ViewSamples } from './index.ts'

const R = String.raw
const BLUE = '#2d70b3'
const RED = '#c74440'
const GREEN = '#388c46'
const PURPLE = '#6042a6'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, step, complex: false, stack: false } })
const hidden = { visible: false }

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: 'ものさしを替えたのに、目盛りを直し忘れると — 青い矢印は動かないのに、基底を a・b で変えると成分（赤）は変わる。長さは、目盛りの表 G も一緒に変えたときだけ元のまま',
      openFolder: true,
      flat: true,
      view: { dims: 3, half: 4 },
      items: [
        { latex: 'a=2', param: 'a', options: slider(0.5, 3, 0.25) },
        { latex: 'b=0.5', param: 'b', options: slider(-1, 1, 0.25) },
        { latex: R`P=\begin{pmatrix}a & b\\ 0 & 1\end{pmatrix}`, options: { color: GREEN } },
        { latex: R`p=\left(3,1\right)`, options: { color: BLUE } },
        { latex: R`q=P^{-1}p`, options: { color: RED } },
        { latex: R`G=P^{\top}P`, options: hidden },
        { latex: R`q\cdot\left(Gq\right)=p\cdot p`, options: { color: GREEN } },
        { latex: R`q\cdot q=p\cdot p`, options: { color: RED } },
      ],
    },
    {
      label: '1 周しても、向きは半分しか回らない — 点ごとに、いちばん伸びる向きに棒を引いた。真ん中の ○ のまわりを 1 周すると、棒は半回転だけ。c を大きくすると、破線（縮んで裏返る向き）が消えて楕円になる',
      openFolder: true,
      flat: true,
      view: { dims: 3, half: 4 },
      items: [
        { latex: 'c=0', param: 'c', options: slider(-4, 4, 0.5) },
        { latex: 'a=1', param: 'a', options: slider(-2, 2, 0.5) },
        { latex: R`S\left(x,y\right)=\begin{pmatrix}c+x-a & y\\ y & c-x+a\end{pmatrix}`, options: { color: BLUE } },
      ],
    },
    {
      label: '輪が閉じないものさし — 長さの 2 乗が負にもなる計量では、「長さ 1 の輪」は双曲線になる。うすい線は長さが 0 の向き。k を動かすと、右と左で円錐が逆に傾く',
      openFolder: true,
      flat: true,
      view: { dims: 3, half: 4 },
      items: [
        { latex: 'k=0.5', param: 'k', options: slider(-1, 1, 0.1) },
        { latex: R`g=dx^2+2kx\,dx\,dy-dy^2`, options: { color: PURPLE } },
      ],
    },
    {
      label: '曲がり具合は、面の中だけで測れる — ドーナツの面の上の長さの表 g だけから、曲率 K が出る。外側は丸く（正）、内側はくらの形（負）。b で太さの比を変えても、緑の式はいつも正しい',
      openFolder: true,
      view: { dims: 3, half: 4 },
      items: [
        { latex: 'b=2', param: 'b', options: slider(1.5, 3, 0.25) },
        { latex: R`S\left(u,v\right)=\left(\left(b+\cos v\right)\cos u,\left(b+\cos v\right)\sin u,\sin v\right)`, options: { color: BLUE, opacity: 0.7 } },
        { latex: R`g_{ij}=\partial_iS\cdot\partial_jS`, options: hidden },
        { latex: R`K=\frac{\cos v}{b+\cos v}`, options: { color: GREEN } },
        { latex: R`g^{ij}R_{ij}=2K`, options: { color: GREEN } },
        { latex: R`\Gamma^k_{ij}=\frac12g^{kl}\left(\partial_ig_{jl}+\partial_jg_{il}-\partial_lg_{ij}\right)`, options: { color: GREEN } },
      ],
    },
  ],
}
