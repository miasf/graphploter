// 形式を積分する範囲のサンプル（文書 39 の「残したもの」の続き）: 集合の和の縁・斜めの楕円・複素の形式の縁ごとの値・貼って作った面の向き。
// 欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。どれもスライダーと ▶ で動く
import type { ViewSamples } from './index.ts'

const BLUE = '#2d70b3'
const RED = '#c74440'
const GREEN = '#388c46'
const BLACK = '#222222'
const R = String.raw

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, step, stepExpr: String(step), complex: false, stack: false } })

/** 図を、ほかの行の式で描いてある行（文書 39 の WF5 の図を重ねない） */
const DRAWN = { view: { formpic: 'none' } }

export const SAMPLES: ViewSamples = {
  積分定理: [
    {
      label: '重なった 2 つの円のまわりを、1 筆で回る — c を動かすと縁がくびれ、離すと 2 本に分かれる。どこでも、縁の合計と中の合計は同じ',
      flat: true,
      play: 'c',
      view: { dims: 3, half: 3, xy: [-1.6, 4.6, -2.2, 2.2] },
      items: [
        { latex: 'c=1', param: 'c', options: slider(0, 3, 0.1) },
        { latex: R`\omega=x\,dy`, options: { visible: false } },
        { latex: R`D=\left\{\left(x,y\right)\mid x^2+y^2\le1\right\}`, options: { visible: false } },
        { latex: R`E=\left\{\left(x,y\right)\mid\left(x-c\right)^2+y^2\le1\right\}`, options: { visible: false } },
        { latex: R`M=D\cup E`, options: { color: BLUE, opacity: 0.35 } },
        { latex: R`\oint_{\partial M}\omega=\int_Md\omega`, options: DRAWN },
        { latex: R`\oint_{\partial\left(D\cap E\right)}\omega`, options: DRAWN },
      ],
    },
    {
      label: '輪をななめにつぶしても、囲んだ角度は 2π のまま — a を動かすと青い輪の面積は変わるのに、原点をひと回りした角は変わらない',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 3, xy: [-3.3, 3.3, -2.2, 2.2] },
      items: [
        { latex: 'a=1.2', param: 'a', options: slider(-1.7, 1.7, 0.1) },
        { latex: R`\omega=\frac{x\,dy-y\,dx}{x^2+y^2}`, options: { visible: false } },
        { latex: R`D=\left\{\left(x,y\right)\mid x^2+axy+y^2\le1\right\}`, options: { color: BLUE, opacity: 0.35 } },
        { latex: R`\oint_{\partial D}\omega`, options: DRAWN },
        { latex: R`\oint_{\partial D}x\,dy=\int_Ddx\wedge dy`, options: DRAWN },
        { latex: R`\left(0,0\right)`, options: { color: BLACK } },
      ],
    },
    {
      label: '穴をふさぐと、2πi だけが残る — a を 0 にすると赤い内の縁が消え、つり合っていた外の縁の 2πi が取り残される',
      flat: true,
      play: 'a',
      view: { dims: 3, half: 3, xy: [-3.6, 3.6, -2.4, 2.4] },
      items: [
        { latex: 'a=1', param: 'a', options: slider(0, 1.8, 0.1) },
        { latex: R`f\left(z\right)=\frac{1}{z}`, options: { visible: false } },
        { latex: R`M=\left\{\left(x,y\right)\mid a^2\le x^2+y^2\le4\right\}`, options: { color: BLUE, opacity: 0.35 } },
        { latex: R`\oint_{\partial M}f\left(z\right)\,dz=\int_Md\left(f\left(z\right)\,dz\right)`, options: DRAWN },
        { latex: R`\left(2\cos t,2\sin t\right)`, options: { color: GREEN, lineWidth: 9 } },
        { latex: R`x^2+y^2=a^2`, options: { color: RED, lineWidth: 9 } },
      ],
    },
    {
      label: '何回ひねって貼ると、裏と表がつながる？ — k を動かして帯をひねる。奇数回なら、2 枚の向きをどう選んでも合わない',
      flat: false,
      play: 'k',
      view: { dims: 3, half: 3 },
      items: [
        { latex: 'k=1', param: 'k', options: slider(0, 4, 1) },
        { latex: R`P\left(u,v\right)=\left(\left(2+v\cos\frac{ku}{2}\right)\cos u,\left(2+v\cos\frac{ku}{2}\right)\sin u,v\sin\frac{ku}{2}\right)`, options: { visible: false } },
        { latex: R`K=P\left(\left[0,\pi\right]\times\left[-1,1\right]\right)+P\left(\left[\pi,2\pi\right]\times\left[-1,1\right]\right)`, options: DRAWN },
        { latex: R`\left(\left(2+v\cos\frac{ku}{2}\right)\cos u,\left(2+v\cos\frac{ku}{2}\right)\sin u,v\sin\frac{ku}{2}\right)\left\{0\le u\le\pi,-1\le v\le1\right\}`, options: { color: BLUE, opacity: 0.8 } },
        { latex: R`\left(\left(2+v\cos\frac{ku}{2}\right)\cos u,\left(2+v\cos\frac{ku}{2}\right)\sin u,v\sin\frac{ku}{2}\right)\left\{\pi\le u\le2\pi,-1\le v\le1\right\}`, options: { color: RED, opacity: 0.8 } },
      ],
    },
  ],
}
