// 値を決めていない文字の元 {a, b, c} と、剰余の集合 G = ℤ/nℤ を台にした文のサンプル（文書 42 の ST1・ST4）
import { BLUE, GRAY, GREEN, RED, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw

export const SAMPLES: ViewSamples = {
  集合の書き方: [
    {
      label: '2 元部分集合の交わり（3 元集合の全称命題）',
      flat: true,
      view: { dims: 3, half: 5, xy: [-7, 7, -4.6, 4.6] },
      items: [
        { latex: R`X=\left\{a,b,c\right\}`, options: { visible: false } },
        { latex: R`\mathcal{P}\left(X\right)`, options: { color: BLUE, lineWidth: 4 } },
        { latex: R`\forall A\in\mathcal{P}\left(X\right)\ \forall B\in\mathcal{P}\left(X\right)\ \left(\left|A\right|=2\land\left|B\right|=2\Rightarrow A\cap B\ne\varnothing\right)`, options: { color: GRAY } },
      ],
    },
  ],
  対称性と群: [
    {
      label: '剰余環の単元と零因子（ℤ/nℤ）',
      flat: true,
      view: { dims: 3, half: 3.4, xy: [-0.8, 12.6, -3.4, 3.4] },
      items: [
        knob('n', 12, 2, 13, 1),
        { latex: R`G=\mathbb{Z}/n\mathbb{Z}`, options: { visible: false } },
        { latex: R`\left\{a\in G\mid\exists b\in G\ ab=1\right\}`, options: { color: GREEN, lineWidth: 5 } },
        { latex: R`\left\{a\in G\mid a\ne0\land\exists b\in G\ \left(b\ne0\land ab=0\right)\right\}`, options: { color: RED, lineWidth: 5 } },
        { latex: R`\forall a\in G\ \left(a\ne0\Rightarrow\exists b\in G\ ab=1\right)`, options: { color: GRAY } },
      ],
    },
    {
      label: '巡回群の部分群（12 を法とする k の倍数）',
      flat: true,
      view: { dims: 3, half: 3.4, xy: [-0.8, 12.6, -3.4, 3.4] },
      items: [
        knob('k', 4, 1, 12, 1),
        { latex: R`G=\mathbb{Z}/12\mathbb{Z}`, options: { visible: false } },
        { latex: R`H=\left\{ka\mid a\in G\right\}`, options: { color: BLUE, lineWidth: 5 } },
        { latex: R`\forall a\in H\ \forall b\in H\ a+b\in H`, options: { color: GRAY } },
        { latex: R`K=\left\{\left[0\right],\left[1\right],\left[5\right]\right\}`, options: { visible: false } },
        { latex: R`\forall a\in K\ \forall b\in K\ a+b\in K`, options: { color: GRAY } },
      ],
    },
  ],
}
