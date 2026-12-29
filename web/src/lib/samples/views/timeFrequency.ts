// 時間と周波数の図・尺度の図・自己相関のサンプル（文書 30 の DF8）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、
// その欄の終わりに足される。題は自分たちの言葉で。スライダーは座標・媒介変数の文字（w・x・y・z・t・r）を避ける
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, step, complex: false, stack: false, added: true } })

export const SAMPLES: ViewSamples = {
  フーリエ: [
    {
      label: 'スペクトログラムの窓の幅と時間・周波数分解能',
      flat: true,
      view: { dims: 3, half: 5, xy: [0, 12, -1.5, 8] },
      items: [
        { latex: 'm=7', param: 'm', options: slider(1, 11, 0.1) },
        {
          latex: String.raw`y=\frac{1}{2}\sin\left(2\pi\left(x+\frac{x^2}{8}\right)\right)+e^{-20\left(x-m\right)^2}\sin\left(12\pi x\right)`,
          options: { color: '#c74440', view: { tfMap: 'stft', tfWidth: 1.5, tfT: 7, tfF: 2.8 } },
        },
      ],
    },
  ],
  数値計算と信号: [
    {
      label: 'ウェーブレット変換による 2 つの波の分離',
      flat: true,
      view: { dims: 3, half: 5, xy: [0, 16, -4, 4] },
      items: [
        { latex: 'c=10', param: 'c', options: slider(2, 14, 0.1) },
        {
          latex: String.raw`y=\sin\left(\frac{2\pi x}{6}\right)+\frac{3}{5}e^{-\left(x-c\right)^2}\sin\left(6\pi x\right)`,
          options: { color: '#c74440', view: { tfMap: 'cwt', tfT: 10, tfS: -1.6 } },
        },
      ],
    },
  ],
  '確率・統計・情報': [
    {
      label: 'AR(1) 過程の自己相関関数（係数 b）',
      flat: true,
      view: { dims: 3, half: 5, xy: [-0.5, 10, -3, 3] },
      items: [
        { latex: 'b=0.8', param: 'b', options: slider(0, 0.95, 0.05) },
        { latex: String.raw`X_n\sim N\left(0,\frac{1}{4}\right)`, options: { visible: false } },
        { latex: String.raw`a_0=0`, options: { visible: false } },
        { latex: String.raw`a_{n+1}=ba_n+X_{n+1}`, options: { visible: false } },
        { latex: String.raw`c_n=a_n`, options: { color: '#2d70b3', view: { tfAcf: true, tfDraw: true, tfN: 1000, tfLag: 12 } } },
        { latex: String.raw`y=b^x`, options: { color: '#388c46' } },
      ],
    },
  ],
}
