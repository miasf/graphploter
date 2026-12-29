// 同値関係と商の残り（文書 42 の ST7）のサンプル: 分割から決まる関係の類・別の行で決めたはり合わせ・代表元の選び方によらない写像
import { BLUE, GRAY, GREEN, RED, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw

export const SAMPLES: ViewSamples = {
  集合の書き方: [
    {
      label: '集合の分割と同値関係の対応',
      flat: true,
      view: { dims: 3, half: 3, xy: [-5, 5, -2.6, 2.6] },
      items: [
        { latex: R`X=\left\{a,b,c,d,h,k\right\}`, options: { visible: false } },
        { latex: R`P=\left\{\left\{a,b,c\right\},\left\{d,h\right\},\left\{k\right\}\right\}`, options: { visible: false, view: { line: true } } },
        { latex: R`x\sim y\iff\exists A\in P\ \left(x\in A\land y\in A\right)`, options: { visible: false } },
        { latex: R`X/{\sim}`, options: { color: BLUE, lineWidth: 4 } },
        { latex: R`X/{\sim}=P`, options: { color: GRAY } },
        { latex: R`\left[a\right]=\left[c\right]`, options: { color: GRAY } },
        { latex: R`\left[a\right]=\left[d\right]`, options: { color: GRAY } },
      ],
    },
  ],
  位相幾何: [
    {
      label: 'メビウスの帯の同値関係（辺の 2 点の判定）',
      view: { dims: 3, half: 3 },
      items: [
        { latex: R`X=\left[0,1\right]\times\left[0,1\right]`, options: { visible: false, relation: { judge: 'off' } } },
        { latex: R`\left(0,t\right)\sim\left(1,1-t\right)`, options: { visible: false } },
        { latex: R`M=X/{\sim}`, options: { color: BLUE, opacity: 80 } },
        knob('a', 0.25, 0, 1, 0.05),
        { latex: R`\left(0,a\right)\sim\left(1,1-a\right)`, options: { color: GREEN, lineWidth: 6 } },
        { latex: R`\left(0,a\right)\sim\left(1,a\right)`, options: { color: RED, lineWidth: 6 } },
      ],
    },
  ],
  対称性と群: [
    {
      label: '商集合の上の写像が定まる条件（代表によらない値）',
      flat: true,
      view: { dims: 3, half: 4.4, xy: [-1.5, 8.5, -4.4, 1.6] },
      items: [
        knob('n', 2, 1, 6, 1),
        { latex: R`X=\left\{0,1,2,3,4,5,6,7\right\}`, options: { visible: false } },
        { latex: R`x\sim y\iff x\equiv y\pmod{n}`, options: { visible: false } },
        { latex: R`q\left(x\right)=\left[x\right]_{\sim}`, options: { visible: false } },
        { latex: R`f\left(x\right)=x^2\bmod4`, options: { visible: false } },
        { latex: R`\left|X/{\sim}\right|`, options: { color: GRAY, visible: false } },
        { latex: R`\bar{f}\left(\left[x\right]\right)=f\left(x\right)`, options: { color: BLUE, lineWidth: 4 } },
      ],
    },
  ],
}
