// クリフォード代数の積のサンプル（文書 40 の EA6。計算エンジンの core/src/exterior/clifford.rs）。スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const R = String.raw
const BLUE = '#2d70b3'
const RED = '#c74440'
const GREEN = '#388c46'
const PURPLE = '#6042a6'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) } })
const hidden = { visible: false }

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: '鏡映の合成と回転（幾何積による表示）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-3.4, 3.4, -3, 3] },
      items: [
        { latex: 'a=1.3', param: 'a', options: slider(-3.1, 3.1, 0.1) },
        { latex: 'b=2.2', param: 'b', options: slider(-3.1, 3.1, 0.1) },
        { latex: R`v^2=g\left(v,v\right)` },
        { latex: R`v=\left(2,1\right)`, options: { color: BLUE } },
        { latex: R`n=\left(\cos a,\sin a\right)`, options: hidden },
        { latex: R`m=\left(\cos b,\sin b\right)`, options: hidden },
        { latex: R`x\cos a+y\sin a=0`, options: { color: GREEN, lineWidth: 1.5 } },
        { latex: R`p=-nvn^{-1}`, options: { color: GREEN } },
        { latex: R`x\cos b+y\sin b=0`, options: { color: RED, lineWidth: 1.5 } },
        { latex: R`q=-mpm^{-1}`, options: { color: RED } },
        { latex: R`R=mn`, options: { color: PURPLE } },
        { latex: R`q=Rv\tilde{R}`, options: { color: PURPLE } },
      ],
    },
    {
      label: 'スピノルによる平面の回転（半角と二重被覆）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-3.2, 3.2, -2.8, 2.8] },
      items: [
        { latex: 's=2', param: 's', options: slider(0, 12.6, 0.1) },
        { latex: R`e_1^2=1,\ e_2^2=1,\ e_1e_2=-e_2e_1` },
        { latex: R`R=\cos\frac{s}{2}-\sin\frac{s}{2}e_1e_2`, options: { color: PURPLE } },
        { latex: R`v=\left(2.4,0\right)`, options: { color: BLUE } },
        { latex: R`p=Rv`, options: { color: GREEN } },
        { latex: R`q=Rv\tilde{R}`, options: { color: RED } },
        { latex: 'x^2+y^2=1', options: { color: PURPLE, lineWidth: 1 } },
        { latex: R`\left(\cos\frac{s}{2},-\sin\frac{s}{2}\right)`, options: { color: PURPLE } },
        { latex: R`R\tilde{R}=1`, options: { color: PURPLE } },
      ],
    },
    {
      label: 'ローレンツ変換（不定内積と双曲線上の移動）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-2, 6, -3.5, 3.5] },
      items: [
        { latex: 's=1', param: 's', options: slider(-1.2, 1.2, 0.1) },
        { latex: R`g\left(u,v\right)=u_1v_1-u_2v_2`, options: hidden },
        { latex: R`v^2=g\left(v,v\right)` },
        { latex: R`\left(e_1e_2\right)^2=1`, options: { color: PURPLE } },
        { latex: R`R=e^{-\frac{s}{2}e_1e_2}`, options: { color: PURPLE } },
        { latex: R`v=\left(2,0\right)`, options: { color: BLUE } },
        { latex: R`q=Rv\tilde{R}`, options: { color: RED } },
        { latex: 'x^2-y^2=4', options: { color: RED, lineWidth: 1 } },
        { latex: 'x^2-y^2=0', options: { color: GREEN, lineWidth: 1.5 } },
        { latex: R`q^2=v^2`, options: { color: RED } },
      ],
    },
    // 四元数（core/src/textbook/hypercomplex.rs）。元は、数 1 つと矢印 1 本の組
    {
      label: '四元数の積と内積・ベクトル積',
      openFolder: true,
      play: 's',
      view: { dims: 3, half: 5 },
      items: [
        { latex: 's=1', param: 's', options: slider(0, 6.2, 0.1) },
        { latex: R`\mathbf u=\left(2,0,0\right)`, options: { color: BLUE } },
        { latex: R`\mathbf v=\left(2\cos s,2\sin s,0\right)`, options: { color: GREEN } },
        { latex: R`\mathbf u\mathbf v\text{ in }\mathbb{H}`, options: { color: RED } },
        { latex: R`\mathbf v\mathbf u\text{ in }\mathbb{H}`, options: { color: RED, visible: false } },
        { latex: R`\left(0,\mathbf u\right)\left(0,\mathbf v\right)=\left(-\mathbf u\cdot\mathbf v,\mathbf u\times\mathbf v\right)\text{ in }\mathbb{H}`, options: { color: RED } },
        { latex: R`\mathbf u\cdot\mathbf v=-\frac{\mathbf u\mathbf v+\mathbf v\mathbf u}{2}\text{ in }\mathbb{H}`, options: { color: PURPLE } },
        { latex: R`\mathbf u\times\mathbf v=\frac{\mathbf u\mathbf v-\mathbf v\mathbf u}{2}\text{ in }\mathbb{H}`, options: { color: PURPLE } },
      ],
    },
    {
      label: '四元数による空間の回転（ロドリゲスの回転公式）',
      openFolder: true,
      play: 's',
      view: { dims: 3, half: 5 },
      items: [
        { latex: 's=1', param: 's', options: slider(0, 12.5, 0.1) },
        { latex: R`\mathbf n=\frac{1}{\sqrt{3}}\left(1,1,1\right)`, options: { color: GREEN } },
        { latex: R`\mathbf v=\left(3,0,0\right)`, options: { color: BLUE } },
        { latex: R`q=e^{\frac{s}{2}\mathbf n}\in\mathbb{H}`, options: { color: PURPLE, visible: false } },
        { latex: R`q\mathbf vq^{-1}\text{ in }\mathbb{H}`, options: { color: RED } },
        { latex: R`q\mathbf vq^{-1}=\left(\cos s\right)\mathbf v+\left(\sin s\right)\left(\mathbf n\times\mathbf v\right)+\left(1-\cos s\right)\left(\mathbf n\cdot\mathbf v\right)\mathbf n\text{ in }\mathbb{H}`, options: { color: RED } },
        { latex: R`\left(-q\right)\mathbf v\left(-q\right)^{-1}=q\mathbf vq^{-1}\text{ in }\mathbb{H}`, options: { color: PURPLE } },
      ],
    },
  ],
}
