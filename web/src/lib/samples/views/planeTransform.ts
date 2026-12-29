// 2 変数のフーリエ変換・ラドン変換のサンプル（文書 30 の DF9）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、
// その欄の終わりに足される。題は自分たちの言葉で。スライダーは座標・媒介変数の文字（w・x・y・z・t・r）を避ける
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, step, complex: false, stack: false, added: true } })

export const SAMPLES: ViewSamples = {
  フーリエ: [
    {
      label: '低域通過フィルタによる縞の除去（2 次元フーリエ変換）',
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
      label: '2 つの円形開口の回折像（2 次元フーリエ変換）',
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
      label: 'フィルタ補正逆投影（CT 画像の再構成）',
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
