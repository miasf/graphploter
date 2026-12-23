// 2 変数のフーリエ変換・ラドン変換のサンプル（文書 30 の DF9）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、
// その欄の終わりに足される。題は自分たちの言葉で。スライダーは座標・媒介変数の文字（w・x・y・z・t・r）を避ける
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, step, complex: false, stack: false, added: true } })

export const SAMPLES: ViewSamples = {
  フーリエ: [
    {
      label: 'しま模様の汚れだけを消す — 2 つの山に、細かい斜めのしまが重なった図。小窓では、しまは真ん中を挟む明るい 2 点になる。円の中の低い周波数だけを通すので、2 点が円の外にある間は、しまが消えて山だけが残る。小窓の円の縁をつまんで広げるか、しまを粗く（k を小さく）して 2 点が円に入ると、しまが戻る',
      flat: true,
      view: { dims: 3, half: 5, xy: [-5, 5, -5, 5] },
      items: [
        // 範囲の幅 8 に、しまの波がちょうど収まる刻み（端で切れた跡が出ないように。▶ は刻みの間も通るので、開いたときには動かさない）
        { latex: 'k=1', param: 'k', options: slider(0.25, 1.25, 0.125) },
        {
          latex: String.raw`f\left(x,y\right)=2e^{-\left(x+1\right)^2-\left(y+1\right)^2}+e^{-2\left(x-2\right)^2-2\left(y-1\right)^2}+\frac{1}{2}\cos\left(2\pi k\left(2x+y\right)\right)`,
          options: { view: { pfMode: 'fourier', pfX: 0, pfY: 0, pfH: 4, pfPass: 'low', pfR: 1, pfF: 3 } },
        },
      ],
    },
  ],
  物理: [
    {
      label: '2 つの丸い穴を通った光が、遠くに作る模様 — 穴の形（1 と 0 の関数）を 2 変数でフーリエ変換した大きさが、遠くのついたての模様になる。小窓の丸い輪は穴 1 つの形、縦の細いしまは穴 2 つの間隔 d から。d を広げると、しまが細かくなる（間隔は 1/d）',
      flat: true,
      play: 'd',
      view: { dims: 3, half: 5, xy: [-5, 5, -5, 5] },
      items: [
        { latex: 'd=3', param: 'd', options: slider(1, 6, 0.1) },
        {
          latex: String.raw`A=\left\{\left(x,y\right)\mid\left(\left|x\right|-\frac{d}{2}\right)^2+y^2\le\frac{1}{4}\right\}`,
          options: { color: '#e8590c', view: { pfMode: 'fourier', pfX: 0, pfY: 0, pfH: 4, pfF: 3 } },
        },
      ],
    },
  ],
  数値計算と信号: [
    {
      label: '影だけから、中の形を取り戻す — 穴の開いた板に、いろいろな角度から直線を当てて、板を通った長さだけを測る（小窓は角度と距離の図）。測った値を来た向きへ足し戻すと、角度の数を増やす ▶ で、すじだらけの図から元の形が現れる。⚙ で「フィルターなし」にすると、いくら増やしてもぼけたまま',
      flat: true,
      view: { dims: 3, half: 5, xy: [-5, 5, -5, 5] },
      items: [
        {
          latex: String.raw`\frac{x^2}{9}+\frac{y^2}{4}\le1,\left(x-1\right)^2+y^2\ge\frac{1}{2},\left(x+1\right)^2+4\left(y-\frac{1}{2}\right)^2\ge\frac{1}{2}`,
          options: { color: '#2d70b3', view: { pfMode: 'radon', pfX: 0, pfY: 0, pfH: 4, pfT: 20, pfS: 1, pfBack: 'ramp' } },
        },
      ],
    },
  ],
}
