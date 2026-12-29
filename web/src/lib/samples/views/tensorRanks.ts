// テンソルの階数のサンプル（計算エンジンの core/src/tensors/ranks/）。スライダーの名前に w・x・y・z・t・r を使わない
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
      label: '数の種類で、階数が変わる — 2 枚の表 A と B を混ぜた行列がつぶれる向きを、直線で描いた。s が正なら直線が 2 本で、テンソルは 2 項で書ける。0 で 1 本に重なって 3 項。負にすると直線が消え、実数では 3 項、複素数なら 2 項のまま',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-4, 4, -3, 3] },
      items: [
        { latex: 's=1', param: 's', options: slider(-2, 2, 0.1) },
        { latex: R`A=\begin{pmatrix}1 & 0\\ 0 & 1\end{pmatrix}`, options: hidden },
        { latex: R`B=\begin{pmatrix}0 & s\\ 1 & 0\end{pmatrix}`, options: hidden },
        { latex: R`\det\left(xA+yB\right)=0`, options: { color: BLUE, lineWidth: 3 } },
        { latex: R`T=\left(1,0\right)\otimes\left(1,0\right)\otimes\left(1,0\right)+\left(1,0\right)\otimes\left(0,1\right)\otimes\left(0,1\right)+s\left(0,1\right)\otimes\left(1,0\right)\otimes\left(0,1\right)+\left(0,1\right)\otimes\left(0,1\right)\otimes\left(1,0\right)`, options: hidden },
        { latex: R`\operatorname{Det}\left(T\right)`, options: { color: BLUE } },
        { latex: R`\operatorname{rank}_{\mathbb{R}}\left(T\right)`, options: { color: RED } },
        { latex: R`\operatorname{rank}_{\mathbb{C}}\left(T\right)`, options: { color: PURPLE } },
      ],
    },
    {
      label: '3 項のテンソルに、2 項でいくらでも近づける — h を 0 へ動かすと、青い誤差は 0 に向かうのに、赤い係数は限りなく大きくなる。だから 2 項のまま着くことはできず、階数は 3、境界階数は 2',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-0.3, 2.5, -0.6, 6] },
      items: [
        { latex: 'h=1', param: 'h', options: slider(0.1, 2, 0.05) },
        { latex: R`a=\left(1,0\right)`, options: hidden },
        { latex: R`b=\left(0,1\right)`, options: hidden },
        { latex: R`y=\sqrt{3x^2+x^4},\ x>0`, options: { color: BLUE } },
        { latex: R`y=\frac{1}{x},\ x>0`, options: { color: RED } },
        { latex: R`\left(h,\sqrt{3h^2+h^4}\right)`, options: { color: BLUE } },
        { latex: R`\left(h,\frac{1}{h}\right)`, options: { color: RED } },
        { latex: R`\lim_{h\to0}\frac{1}{h}\left(\left(a+hb\right)^{\otimes3}-a^{\otimes3}\right)=a\otimes a\otimes b+a\otimes b\otimes a+b\otimes a\otimes a` },
        { latex: R`T=a\otimes a\otimes b+a\otimes b\otimes a+b\otimes a\otimes a`, options: hidden },
        { latex: R`\underline{\operatorname{rank}}\left(T\right)<\operatorname{rank}\left(T\right)`, options: { color: GREEN } },
      ],
    },
    {
      label: '3 次の式の根が減ると、テンソルの項も減る — 対称なテンソルは、3 次の式 1 つと同じもの。s が正だと式が 0 になる直線は 3 本で、実数の階数は 3。負にすると直線が 1 本になり、階数は 2 に下がる',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-4, 4, -3, 3] },
      items: [
        { latex: 's=1', param: 's', options: slider(-2, 2, 0.1) },
        { latex: R`a=\left(1,0\right)`, options: hidden },
        { latex: R`b=\left(0,1\right)`, options: hidden },
        { latex: R`x^3-3sxy^2=0`, options: { color: BLUE, lineWidth: 3 } },
        { latex: R`T=a\otimes a\otimes a-s\left(a\otimes b\otimes b+b\otimes a\otimes b+b\otimes b\otimes a\right)`, options: hidden },
        { latex: R`\operatorname{symform}\left(T\right)`, options: { color: BLUE } },
        { latex: R`\operatorname{rank}_{\mathbb{R}}\left(T\right)`, options: { color: RED } },
        { latex: R`\operatorname{hosvd}\left(T\right)`, options: { color: GREEN } },
      ],
    },
  ],
}
