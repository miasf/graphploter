// 線形性の半分だけが成り立つ写像と、線形性の 2 次・3 次の形（足し算からのずれを取ると、文字ごとに線形になる）
import { BLUE, GRAY, GREEN, ORANGE, RED, hidden, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: '何倍かは保つのに、足し算は保たない — 原点を通る直線の上では、どの向きでもまっすぐ（q を動かすと、赤い直線が面に乗ったまま回る）。それでも面は平らでなく、2 つの矢印 (1, 0) と (0, −1) を、足してから写した高さ 1/2（緑）と、写してから足した高さ 1（橙）がちがう',
      openFolder: true,
      play: 'q',
      view: { dims: 3, half: 2.2 },
      items: [
        knob('q', 0.5, 0, 6.28, 0.02),
        { latex: R`f\left(x,y\right)=\frac{x^3}{x^2+y^2}`, options: { color: BLUE, opacity: 0.45 } },
        { latex: R`\left(t\cos q,t\sin q,t\left(\cos q\right)^3\right)`, options: { color: RED, lineWidth: 4, ranges: { t: ['-2.2', '2.2'] } } },
        { latex: R`\forall c\in\mathbb{R}\ \left(c\ne0\Rightarrow\forall x\in\mathbb{R}\ \forall y\in\mathbb{R}\ \left(x^2+y^2>0\Rightarrow f\left(cx,cy\right)=cf\left(x,y\right)\right)\right)`, options: { color: GRAY } },
        { latex: R`f\left(1,-1\right)=f\left(1,0\right)+f\left(0,-1\right)`, options: { color: GRAY } },
        { latex: R`\left(1,-1,f\left(1,-1\right)\right)`, options: { color: GREEN, lineWidth: 7 } },
        { latex: R`\left(1,-1,f\left(1,0\right)+f\left(0,-1\right)\right)`, options: { color: ORANGE, lineWidth: 7 } },
      ],
    },
    {
      label: '足し算は保つのに、何倍かは保たない — 青い点は、a + b√2 を a − b√2 に写す写像のグラフ（a, b は分母 n の分数。横が元の数、縦が行き先）。足し算を保つのに、線形なら乗るはずの 1 本の直線（灰色）に乗らない。分母 n を大きくすると、点が平面をどこまでも細かく埋めていく。√2 倍してから写すと、符号が逆になる',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 5, xy: [-7, 7, -4.6, 4.6] },
      items: [
        knob('n', 1, 1, 5, 1),
        { latex: R`\left\{\left(\frac{a+b\sqrt2}{n},\frac{a-b\sqrt2}{n}\right)\mid a\in\left\{-6n,\dots,6n\right\},b\in\left\{-5n,\dots,5n\right\}\right\}`, options: { color: BLUE, lineWidth: 4 } },
        { latex: 'y=x', options: { color: GRAY, opacity: 0.5 } },
        { latex: R`f\left(a,b\right)=a-b\sqrt2`, options: hidden },
        { latex: R`\forall a\in\mathbb{Q}\ \forall b\in\mathbb{Q}\ \forall c\in\mathbb{Q}\ \forall d\in\mathbb{Q}\ f\left(a+c,b+d\right)=f\left(a,b\right)+f\left(c,d\right)`, options: { color: GRAY } },
        { latex: R`f\left(0,1\right)=\sqrt2f\left(1,0\right)`, options: { color: GRAY } },
      ],
    },
    {
      label: '線形の、2 次・3 次の仲間 — 面は、xⁿ が足し算からどれだけずれるか D = f(x + y) − f(x) − f(y)。n = 1 ではずれが 0、n = 2 では面の切り口（赤）がいつも直線で、x だけ見れば線形。n = 3 では切り口が曲がるが、もう一度ずれ T を取ると線形になる',
      openFolder: true,
      play: 'k',
      view: { dims: 3, half: 3 },
      items: [
        knob('n', 2, 1, 4, 1),
        knob('k', 1, -1.5, 1.5, 0.1),
        { latex: R`f\left(x\right)=x^n`, options: hidden },
        { latex: R`D\left(x,y\right)=f\left(x+y\right)-f\left(x\right)-f\left(y\right)`, options: { color: BLUE, opacity: 0.45 } },
        { latex: R`\left(t,k,D\left(t,k\right)\right)`, options: { color: RED, lineWidth: 4, ranges: { t: ['-3', '3'] } } },
        { latex: R`\forall x\in\mathbb{R}\ \forall y\in\mathbb{R}\ \forall u\in\mathbb{R}\ D\left(x+u,y\right)=D\left(x,y\right)+D\left(u,y\right)`, options: { color: GRAY } },
        { latex: R`T\left(x,y,u\right)=D\left(x+u,y\right)-D\left(x,y\right)-D\left(u,y\right)`, options: hidden },
        { latex: R`\forall x\in\mathbb{R}\ \forall y\in\mathbb{R}\ \forall u\in\mathbb{R}\ \forall v\in\mathbb{R}\ T\left(x+v,y,u\right)=T\left(x,y,u\right)+T\left(v,y,u\right)`, options: { color: GRAY } },
      ],
    },
  ],
}
