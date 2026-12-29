// 様相 ◇P・□P・開集合の代数・平面の部分空間のサンプル（文書 32 の BA10）。欄の題名ごとに書くと、その欄の終わりに足される。
// ⚙ の鍵は core/src/views/modal.rs の頭
import { BLUE, GREEN, ORANGE, PURPLE, RED, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw

export const SAMPLES: ViewSamples = {
  '論理': [
    {
      label: '様相論理の □ と ◇（矢印の行き先の条件）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 2, xy: [-2, 2, -1.8, 1.8] },
      items: [
        knob('m', 2, 0, 5, 1),
        knob('n', 3, 0, 5, 1),
        { latex: R`W=\left\{0,1,2,3,4,5\right\}`, options: { visible: false } },
        { latex: R`R=\left\{\left(0,1\right),\left(1,2\right),\left(1,3\right),\left(2,3\right),\left(3,0\right),\left(4,2\right),\left(4,5\right)\right\}`, options: { visible: false } },
        { latex: R`P=\left\{m,n\right\}`, options: { visible: false } },
        { latex: R`\Box_{R}P`, options: { color: BLUE, view: { modal: 'arrows', modalat: 1 } } },
        { latex: R`\Diamond_{R}P`, options: { color: RED, visible: false, view: { modal: 'arrows' } } },
      ],
    },
    {
      label: '様相論理の公理 4 と推移的な関係',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 2, xy: [-2, 2, -1.8, 1.8] },
      items: [
        knob('k', 1, 0, 4, 1),
        { latex: R`W=\left\{0,1,2,3,4\right\}`, options: { visible: false } },
        { latex: R`R=\left\{\left(x,y\right)\in W\times W\mid\left|x-y\right|\le k\right\}`, options: { visible: false } },
        { latex: R`P=\left\{0,1\right\}`, options: { visible: false, view: { line: true } } },
        { latex: R`\Box_{R}P`, options: { color: PURPLE, view: { modal: 'arrows', modalshow: 'trans' } } },
        { latex: R`\forall P\subseteq W\left(\Box_{R}P\subseteq\Box_{R}\Box_{R}P\right)` },
      ],
    },
    {
      label: '弱い排中律 ¬p ∨ ¬¬p（クリプキモデル）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 2, xy: [-2.4, 2.4, -1.4, 1.6] },
      items: [
        knob('m', 2, 1, 4, 1),
        { latex: R`W=\left\{w\in\mathbb{Z}\mid0\le w\le m\right\}`, options: { visible: false } },
        { latex: R`R=\left\{\left(x,y\right)\in W\times W\mid x=y\lor x=0\right\}`, options: { visible: false } },
        { latex: R`K=\left(\operatorname{Up}\left(W,R\right),\subseteq\right)`, options: { visible: false } },
        { latex: R`K\models\lnot p\lor\lnot\lnot p`, options: { color: BLUE } },
      ],
    },
    {
      label: '開集合の二重否定（閉包の内部）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3, xy: [-3, 3, -1, 3] },
      items: [
        knob('a', 1, 0.25, 2.5, 0.25),
        { latex: R`K=\left(\mathcal{O}\left(\mathbb{R}\right),\cap,\cup,U\mapsto\operatorname{int}\left(\mathbb{R}\setminus U\right),\varnothing,\mathbb{R}\right)`, options: { visible: false } },
        { latex: R`U=\left(-1,0\right)\cup\left(0,a\right)`, options: { visible: false } },
        { latex: R`V=\lnot_{K}U`, options: { visible: false } },
        { latex: R`D=\lnot_{K}\lnot_{K}U`, options: { visible: false } },
        { latex: R`\left\{\left(x,2\right)\mid x\in U\right\}`, options: { color: BLUE } },
        { latex: R`\left\{\left(x,1\right)\mid x\in V\right\}`, options: { color: RED } },
        { latex: R`\left\{\left(x,0\right)\mid x\in D\right\}`, options: { color: GREEN } },
        { latex: R`\lnot_{K}\lnot_{K}U=U` },
      ],
    },
    {
      label: '部分空間の束と分配法則（平面の 3 直線）',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5.4, xy: [-5.4, 5.4, -3, 2.8] },
      items: [
        knob('p', 0.5, 0, 1, 0.05),
        { latex: R`a=\operatorname{span}\left\{\left(1,0\right)\right\}`, options: { visible: false } },
        { latex: R`b=\operatorname{span}\left\{\left(1,1\right)\right\}`, options: { visible: false } },
        { latex: R`c=\operatorname{span}\left\{\left(\cos\left(\pi p\right),\sin\left(\pi p\right)\right)\right\}`, options: { visible: false } },
        { latex: R`L=\left(\left\{\left\{0\right\},a,b,c,\mathbb{R}^2\right\},\cap,+,{}^\perp,\left\{0\right\},\mathbb{R}^2\right)`, options: { visible: false } },
        { latex: R`a\land_{L}\left(b\lor_{L}c\right)=\left(a\land_{L}b\right)\lor_{L}\left(a\land_{L}c\right)`, options: { color: ORANGE } },
      ],
    },
  ],
}
