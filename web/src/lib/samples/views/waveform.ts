// 0・1 の波形と決定図のサンプル（文書 32 の BA9）。欄の題名ごとに書くと、その欄の終わりに足される。⚙ の鍵は core/src/views/waveform.rs の頭
import { BLUE, PURPLE, hidden, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw
const TREE: [number, number, number, number] = [-3.4, 3.4, -3.2, 3.2]

export const SAMPLES: ViewSamples = {
  '論理': [
    {
      label: 'ほんの少しの遅れで、値が一瞬だけ落ちる — いちばん下の h は「x が 1 なら 1、x が 0 でも 1」なので、ずっと 1 のはず。ところが ¬x の信号が d だけ遅れると、その間だけ 0 になる（赤い帯）。d を 0 にすると消え、c を 1 にすると（重なりを埋める 1 項を足すと）遅れても落ちない。▶ で時刻を進める',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 4, xy: [-3, 7, -1, 6.4] },
      items: [
        knob('d', 2, 0, 4, 0.1),
        knob('c', 0, 0, 1, 1),
        { latex: R`x\left(t\right)=\begin{cases}1&t<0\\0&t\ge0\end{cases}`, options: hidden },
        { latex: R`h\left(t\right)=x\left(t\right)\lor\lnot x\left(t-d\right)\lor c`, options: { color: BLUE } },
      ],
    },
    {
      label: '同じ質問のしかたでも、聞く順番で手間が変わる — 上から 1 つずつ変数を見て、実線（1）か破線（0）へ進み、下の箱の値に着く図。x と p、y と q、z と r の「両方が 1」のどれかがあれば 1。下のボタンの「いちばん少ない順」を押すと、丸が 14 個から 6 個に減る。▶ で上の段から 1 段ずつ、同じ部分をまとめる',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5.6, xy: [-6.6, 6, -4.6, 4.6] },
      items: [
        { latex: R`f\left(x,p,y,q,z,r\right)=\left(x\land p\right)\lor\left(y\land q\right)\lor\left(z\land r\right)`, options: hidden },
        { latex: R`\operatorname{bdd}\left(f;x,y,z,p,q,r\right)`, options: { color: BLUE, view: { bddat: 48 } } },
      ],
    },
    {
      label: '2 つの式が同じ関数か、図の形で見分ける — 変数の順をそろえると、決定図は 1 通りに決まる。青は 3 人の多数決を「2 人ずつの組」で書いた式、紫は「x が賛成なら残りのどちらか、反対なら残りの両方」と書いた式で、図はぴったり重なる。a を 1 にすると別の関数になり、図がずれる',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 3, xy: TREE },
      items: [
        knob('a', 0, 0, 1, 1),
        { latex: R`f\left(x,y,z\right)=\left(x\land y\right)\lor\left(y\land z\right)\lor\left(z\land x\right)`, options: hidden },
        { latex: R`g\left(x,y,z\right)=\left(x\land\left(y\lor z\right)\right)\lor\left(\lnot x\land\left(\left(y\land z\right)\lor a\right)\right)`, options: hidden },
        { latex: R`\operatorname{bdd}\left(f;x,y,z\right)`, options: { color: BLUE, view: { bddat: 5 } } },
        { latex: R`\operatorname{bdd}\left(g;x,y,z\right)`, options: { color: PURPLE, view: { bddat: 5 } } },
      ],
    },
  ],
}
