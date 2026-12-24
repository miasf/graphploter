// 前からある道で書ける題材のサンプル（文書 32 の BA12）: 結合しない演算・押す間隔と揺れ・となりへの拡散・歩数ごとの到達。欄の題名ごとに書くと、その欄の終わりに足される
import { BLUE, GRAY, ORANGE, RED, hidden, knob } from '../live.ts'
import type { ViewSamples } from './index.ts'

export const SAMPLES: ViewSamples = {
  '論理': [
    {
      label: 'じゃんけんの勝ち抜き戦は、対戦の順番で優勝が変わる — マスは、左の手 x と上の手 y が戦って残る手（あいこは同じ手）。0 がグー、1 がパー、2 がチョキ。n を 5・7 にすると、手の数が増える。戦う 2 人を入れ替えても残る手は同じなのに、「先に x と y、次に z」と「先に y と z」では変わる。下の行に、食い違う 3 人が出る',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 5, xy: [-1.8, 7.4, -7.3, 1.4] },
      items: [
        knob('n', 3, 3, 7, 2),
        { latex: String.raw`v\left(x,y\right)=\begin{cases}x&1\le\operatorname{mod}\left(x-y,n\right)\le\frac{n-1}{2}\\y&\text{otherwise}\end{cases}`, options: hidden },
        { latex: String.raw`J=\left(\mathbb{Z}/n\mathbb{Z},v\right)`, options: { view: { draw: 'table' } } },
        { latex: String.raw`J\models x\star y=y\star x`, options: hidden },
        { latex: String.raw`J\models\left(x\star y\right)\star z=x\star\left(y\star z\right)`, options: hidden },
      ],
    },
    {
      label: 'ぶらんこは、押す間隔を合わせたときだけ、どこまでも大きく揺れる — 青は、自分の揺れる速さ c のぶらんこを、速さ s で押し続けたときの n 回目の位置。s を c に近づけるほど、うなりが長く大きくなり、ぴったり合わせると、橙の 2 本の直線の間をいつまでも広がる',
      flat: true,
      openFolder: true,
      play: 's',
      view: { dims: 3, half: 60, xy: [-4, 124, -64, 64] },
      items: [
        knob('c', 0.5, 0.3, 1.2, 0.05),
        knob('s', 0.4, 0.3, 1.2, 0.05),
        { ...knob('a_0', 0, -5, 5, 1), param: 'a0' },
        { ...knob('a_1', 0, -5, 5, 1), param: 'a1' },
        { latex: String.raw`a_{n+2}=2\cos\left(c\right)a_{n+1}-a_n+\cos\left(sn\right)`, options: { color: BLUE, lineWidth: 4 } },
        { latex: String.raw`y=\frac{x}{2\sin\left(c\right)}\left\{x\ge0\right\}`, options: { color: ORANGE } },
        { latex: String.raw`y=-\frac{x}{2\sin\left(c\right)}\left\{x\ge0\right\}`, options: { color: ORANGE } },
      ],
    },
    {
      label: '1 か所だけ通りにくい道があると、温かさはそこで足踏みする — 横に並んだ部屋が、となりとの差の 1/4 ずつを渡し合う（1 段下が次の時刻）。左の 5 部屋だけが温かい所から始める。部屋 0 と 1 の間だけ、通しやすさが g。g を 0 にすると、いつまでも右へ伝わらない',
      flat: true,
      openFolder: true,
      play: 'g',
      view: { dims: 3, half: 14, xy: [-14, 15, -26, 2.5] },
      items: [
        knob('g', 0.02, 0, 0.25, 0.01),
        { latex: String.raw`k\left(i\right)=\begin{cases}0&i=-5\\g&i=0\\0&i=6\\\frac14&\text{otherwise}\end{cases}`, options: hidden },
        {
          latex: String.raw`u_{n+1}\left(i\right)=u_n\left(i\right)+k\left(i\right)\left(u_n\left(i+1\right)-u_n\left(i\right)\right)-k\left(i-1\right)\left(u_n\left(i\right)-u_n\left(i-1\right)\right)`,
          options: { view: { i0: -4, i1: 6, steps: 24 } },
        },
        { latex: String.raw`u_0\left(i\right)=\begin{cases}1&i\le0\\0&i>0\end{cases}`, options: hidden },
      ],
    },
    {
      label: '「p 歩進む」か「q 歩戻る」だけで、どこへ行けるか — 横が歩いた回数、縦が場所。青は、その回数でちょうど着ける所の全部。橙の線は目標の場所 m で、青が初めて乗る列がいちばん早い着き方。p と q を両方とも偶数にすると、奇数の場所には何回歩いても着かない',
      flat: true,
      openFolder: true,
      view: { dims: 3, half: 14, xy: [-1.5, 13.5, -15, 15] },
      items: [
        knob('p', 3, 1, 6, 1),
        knob('q', 2, 1, 6, 1),
        knob('m', 1, -10, 10, 1),
        { latex: String.raw`\left\{\left(n,pa-q\left(n-a\right)\right)\mid n\in\left\{0,1,\dots,12\right\},a\in\left\{0,1,\dots,12\right\},a\le n\right\}`, options: { color: BLUE } },
        { latex: String.raw`y=m`, options: { color: ORANGE } },
        { latex: String.raw`\left\{\left(n,pa-q\left(n-a\right)\right)\mid n\in\left\{0,1,\dots,12\right\},a\in\left\{0,1,\dots,12\right\},a\le n,pa-q\left(n-a\right)=m\right\}`, options: { color: RED } },
        { latex: String.raw`y=0`, options: { color: GRAY } },
      ],
    },
  ],
}
