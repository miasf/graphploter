// 零点の集合を、零点のまわりで調べる行（core/src/varieties/orders.rs・crossings.rs、core/src/views/complex_zeros/tube.rs）のサンプル。
// 1 題につき 1 個
import type { ViewSamples } from './index.ts'
import { BLACK, BLUE, RED, hidden, knob } from '../live.ts'

const R = String.raw

export const SAMPLES: ViewSamples = {
  '複素曲線の実部への射影': [
    {
      label: '複素曲線のまわりの管（|z² + w² − 1| = q と F の偏角）',
      openFolder: true,
      items: [
        { latex: R`F\left(z,w\right)=z^2+w^2-1`, options: hidden },
        knob('q', 0.6, 0, 1.4, 0.05),
        { latex: R`\left\{\left(z,w\right)\in\mathbb C^2\mid\left|F\left(z,w\right)\right|=q\right\}`, options: { color: BLACK } },
      ],
      view: { dims: 4, half: 2, perspective: 0 },
    },
  ],
  '4次元': [
    {
      label: '曲線 (e^{it}, e^{2it}) の射影と見かけの交差',
      openFolder: true,
      items: [
        { latex: R`c\left(t\right)=\left(e^{it},e^{2it}\right)`, options: hidden },
        knob('m', 2, 0, 12, 1),
        { latex: R`p\left(z,w\right)=\left(\operatorname{Re}\left(e^{\frac{i\pi m}{12}}z\right),\operatorname{Re}w,\operatorname{Im}w\right)`, options: hidden },
        { latex: R`\left\{p\left(c\left(t\right)\right)\mid t\in\left[0,2\pi\right]\right\}`, options: { color: BLUE, lineWidth: 5 } },
        { latex: R`\exists s,t\in\left[0,2\pi\right)\left(s\ne t\land p\left(c\left(s\right)\right)=p\left(c\left(t\right)\right)\right)` },
        { latex: R`\exists s,t\in\left[0,2\pi\right)\left(s\ne t\land c\left(s\right)=c\left(t\right)\right)` },
      ],
      view: { dims: 3, half: 1.6 },
    },
  ],
  '代数曲線と特異点': [
    {
      label: '零点の重複度と直線の向き（y² = x³ の尖点を通る直線）',
      flat: true,
      items: [
        { latex: R`F\left(x,y\right)=y^2-x^3`, options: hidden },
        knob('a', 0.5, -1.5, 1.5, 0.1),
        { latex: 'y^2=x^3', options: { color: BLUE, lineWidth: 4 } },
        { latex: R`\left\{\left(t\cos a,t\sin a\right)\mid t\in\mathbb R\right\}`, options: { color: RED, lineWidth: 3 } },
        { latex: R`\operatorname{ord}_{t=0}F\left(t\cos a,t\sin a\right)=2` },
        { latex: R`\operatorname{ord}_{t=0}F\left(t\cos a,t\sin a\right)=3` },
      ],
      view: { dims: 3, half: 2.5 },
    },
  ],
}
