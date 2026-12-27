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
      label: '鏡を 2 枚続けると、回転になる — 青い矢印を 1 枚目の鏡（緑の線）で写し、それを 2 枚目（赤の線）で写す。赤い矢印は、青を「鏡どうしの角度の 2 倍」だけ回したもの。a と b を一緒に同じだけ回しても、着く先は変わらない',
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
      label: '1 周しても、まだ半分しか戻っていない — 矢印を角度 s だけ回す R には、半分の角度が入っている。左から掛けると半分だけ回り（緑）、右からも掛けて、やっと s 回る（赤）。s を 2π にすると、矢印は戻るのに、円の上の点 R は反対側の −1',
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
      label: '長さの測り方を変えると、回転が「すべり」になる — 横の 2 乗から縦の 2 乗を引いて長さを測ると、同じ R の式で矢印を動かしても円を回らない。先は赤い双曲線の上をすべり、斜めの線には決して届かない（s を ▶）',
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
      label: '内積と外積は、もともと 1 つの掛け算だった — 数 1 つと矢印 1 本を組にしたものが四元数。青と緑の矢印を四元数として掛けると、数の部分に内積（の符号を変えたもの）、矢印の部分に外積（赤）が、いっぺんに出てくる。順番を入れ替えると、赤だけが逆を向く（s を ▶）',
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
      label: '半分の角度を 2 回掛けると、矢印が回る — 青い矢印を、緑の軸のまわりに回す。左から q を掛けただけでは、数の部分が混ざって矢印だけでは済まない。右から逆数も掛けると、角 s だけ回った赤い矢印になる。q を −q に替えても、同じ回転（s を ▶）',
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
