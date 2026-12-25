// 同値関係と商の残り（文書 42 の ST7）のサンプル: 分割から決まる関係の類・別の行で決めたはり合わせ・代表元の選び方によらない写像
import { BLUE, GRAY, GREEN, RED, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

const R = String.raw

export const SAMPLES: ViewSamples = {
  集合の書き方: [
    {
      label: '組分けを決めると関係が決まり、関係から組分けに戻る — 同じ組に入ることを x ∼ y と決めると、X/∼ はもとの P と同じ。点を押すと、関係のある相手だけに線が出る。P の組を { a, b }, { b, c } のように重ねると、∼ が同値関係でなくなり、どこが壊れたかを言って断る',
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
      label: 'はり合わせの決まりを 1 行ずつ書く — 左の辺の点 (0, t) と右の辺の点 (1, 1 − t) を同じ点にすると、メビウスの帯。下の 2 行は、高さ a の左の点が、高さ 1 − a と高さ a の右の点と同じ点かの問い。a を動かすと、a = 1/2 のときだけ両方とも真（▶ で貼る）',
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
      label: '仲間の代表を取り替えても、値は同じか — n で割った余りが同じ数を 1 つの類にまとめ、類 [x] に「x² を 4 で割った余り」を割り当てる。n が偶数なら、どの類からも線は 1 本だけ。n が奇数だと、1 つの類から破線が 2 本に分かれ、値の違う 2 つの代表が見つかる（n を動かす）',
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
