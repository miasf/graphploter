// 値を決めていない文字の元 {a, b, c} と、剰余の集合 G = ℤ/nℤ を台にした文のサンプル（文書 42 の ST1・ST4）
import { BLUE, GRAY, GREEN, RED, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw

export const SAMPLES: ViewSamples = {
  集合の書き方: [
    {
      label: '3 人から 2 人ずつ選ぶと、必ず誰かが重なる — a, b, c は数でなく、名前だけの元。選び方の全部が図に並ぶ。X に d を足すと、{a, b} と {c, d} のように重ならない選び方ができて、下の文が偽に変わる',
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
      label: '掛けて 1 に戻せる余りと、掛けると 0 になる余り — n で割った余りの、0 のほかの全部が、緑（相手を掛けて 1）か赤（0 でない相手を掛けて 0）のどちらか片方に入る。n を動かして素数にすると、赤が消えて、下の文が真になる',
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
      label: '足しても外へ出ない集まりは、等しい間隔で並ぶ — 12 で割った余りのうち、k の倍数だけを集めた H。H の 2 つを足した余りは、また H に入る。同じ 3 個でも {0, 1, 5} だと 1 + 1 = 2 が外へ出る',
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
