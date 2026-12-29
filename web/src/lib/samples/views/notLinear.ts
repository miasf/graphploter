// 線形性の半分だけが成り立つ写像と、線形性の 2 次・3 次の形（足し算からのずれを取ると、文字ごとに線形になる）
import { BLUE, GRAY, GREEN, ORANGE, RED, hidden, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: '斉次だが加法的でない関数（x³/(x² + y²)）',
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
      label: 'ℚ 線形だが ℝ 線形に拡張できない写像（ℚ(√2) の共役）',
      flat: true,
      openFolder: true,
      play: 'n',
      view: { dims: 3, half: 5, xy: [-7, 7, -4.6, 4.6] },
      items: [
        knob('n', 1, 1, 5, 1),
        { latex: R`\left\{\left(\frac{a+b\sqrt2}{n},\frac{a-b\sqrt2}{n}\right)\mid a\in\left\{-6n,\dots,6n\right\},b\in\left\{-5n,\dots,5n\right\}\right\}`, options: { color: BLUE, lineWidth: 4 } },
        { latex: 'y=x', options: { color: GRAY, opacity: 0.5 } },
        { latex: R`\sigma\left(a+b\sqrt2\right)=a-b\sqrt2`, options: hidden },
        { latex: R`\forall u,v\in\mathbb Q\left(\sqrt2\right),\ \sigma\left(u+v\right)=\sigma\left(u\right)+\sigma\left(v\right)`, options: { color: GRAY } },
        { latex: R`\sigma\left(\sqrt2\right)=\sqrt2\,\sigma\left(1\right)`, options: { color: GRAY } },
      ],
    },
    {
      label: 'べき関数の差分と多重線形性（xⁿ の偏極）',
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
