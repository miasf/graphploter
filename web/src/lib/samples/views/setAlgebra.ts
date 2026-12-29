// 集合の代数・ブール環・イデアル・商・準同型・表現のサンプル（文書 32 の BA6）。欄の題名ごとに書くと、その欄の終わりに足される
import { BLUE, GREEN, ORANGE, PURPLE, hidden, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw

export const SAMPLES: ViewSamples = {
  '論理': [
    {
      label: 'ブール代数のイデアル（べき集合の 8 個）',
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
      label: 'ブール代数の商（イデアルによる同一視）',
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
      label: '有限ブール代数の表現（素因数の集合との同型）',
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
      label: 'ブール代数の準同型（gcd(x, m) による写像）',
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
