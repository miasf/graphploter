// 集合の代数・ブール環・イデアル・商・準同型・表現のサンプル（文書 32 の BA6）。欄の題名ごとに書くと、その欄の終わりに足される
import { BLUE, GREEN, ORANGE, PURPLE, hidden, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw

export const SAMPLES: ViewSamples = {
  '論理': [
    {
      label: '「小さい」とみなす集まりを、全部見つける — a, b, c の部分集合 8 個の図の上に、合わせても小さく、減らしても小さい集まり（イデアル）を ● で 1 つずつ塗る。▶ で 8 通りを順に。元をたたくと、その下の全部が 1 つの集まりになる',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-5, 5, -5, 5] },
      items: [
        { latex: R`K=\left(\mathcal{P}\left(\left\{a,b,c\right\}\right),\cap,\cup,{}^c,\varnothing,\left\{a,b,c\right\}\right)`, options: hidden },
        { latex: R`\operatorname{ideals}\left(K\right)`, options: { color: BLUE, view: { show: 'paint' } } },
        { latex: R`\#\operatorname{ideals}\left(K\right)`, options: hidden },
        { latex: R`\left\{I\subseteq K\mid0_K\in I\land\forall x\in I\,\forall y\in I\left(x\lor_Ky\in I\right)\land\forall x\in I\,\forall y\in K\left(x\land_Ky\in I\right)\right\}`, options: hidden },
      ],
    },
    {
      label: '違いを b だけなら見逃すと、8 個が 4 個にまとまる — b が入るかどうかだけ違う部分集合を、同じものとみなす（商）。左の元から右の点への線が、まとまる相手。▶ で 1 点に集まる。元をたたくと、その仲間が ● になる',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-6.5, 6.5, -5, 5] },
      items: [
        { latex: R`K=\left(\mathcal{P}\left(\left\{a,b,c\right\}\right),\cap,\cup,{}^c,\varnothing,\left\{a,b,c\right\}\right)`, options: hidden },
        { latex: R`I=\left\{\varnothing,\left\{b\right\}\right\}`, options: hidden },
        { latex: R`L=K/I`, options: { color: GREEN } },
        { latex: R`L\models x\lor\lnot x=1`, options: hidden },
      ],
    },
    {
      label: '約数の代数は、素数の集まりの代数と同じ形か — 左が n の約数、右がその素因数の部分集合で、x を「x を割る素数の集まり」に写す。30 や 42 は 1 対 1 でぴったり重なる。12 のように同じ素数で 2 回割れると、違う約数が同じ集まりに落ちる。n を動かす',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-6.5, 6.5, -5, 5] },
      items: [
        knob('n', 30, 2, 60, 1),
        { latex: R`D=\left\{d\in\mathbb{N}\mid d\mid n\right\}`, options: hidden },
        { latex: R`K=\left(D,\gcd,\operatorname{lcm},x\mapsto\frac{n}{x},1,n\right)`, options: hidden },
        { latex: R`K\cong\mathcal{P}\left(\operatorname{atoms}\left(K\right)\right)`, options: { color: PURPLE } },
      ],
    },
    {
      label: '最大公約数をとる写し方は、いつ計算の順番を気にしなくてよいか — 30 の約数 x を gcd(x, m) に写す。「演算してから写す」と「写してから演算する」が同じになるのは、m が 30 の約数のときだけ。m = 4 では、いちばん上の 30 がいちばん上の 4 に行かず、食い違う元を図が見せる',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-6.5, 6.5, -5, 5] },
      items: [
        knob('m', 6, 1, 30, 1),
        { latex: R`K=\left(\left\{1,2,3,5,6,10,15,30\right\},\gcd,\operatorname{lcm},x\mapsto\frac{30}{x},1,30\right)`, options: hidden },
        { latex: R`E=\left\{d\in\mathbb{N}\mid d\mid m\right\}`, options: hidden },
        { latex: R`L=\left(E,\gcd,\operatorname{lcm},x\mapsto\frac{m}{x},1,m\right)`, options: hidden },
        { latex: R`h\left(x\right)=\gcd\left(x,m\right)`, options: hidden },
        { latex: R`h\colon K\to L`, options: { color: ORANGE } },
      ],
    },
  ],
}
