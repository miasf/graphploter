// 時間で変わる流れと、運ばれる領域のサンプル（文書 30 の DF7）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、
// その欄の終わりに足される。題は自分たちの言葉で。スライダーは座標・媒介変数の文字（w・x・y・z・t・r）を避ける
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, step, complex: false, stack: false, added: true } })

export const SAMPLES: ViewSamples = {
  常微分方程式: [
    {
      label: '流線・流跡線・流脈線（周期外力のある振り子）',
      flat: true,
      view: { dims: 3, half: 4, xy: [-4, 4, -3, 3] },
      items: [
        { latex: 'a=0.6', param: 'a', options: slider(0, 1.5, 0.05) },
        {
          latex: String.raw`\left(y,-\sin x+a\cos\left(2t\right)\right)`,
          options: { color: '#6b7280', view: { flow: true, flowx: 1.2, flowy: 0, flowto: 8 } },
        },
      ],
    },
  ],
  物理: [
    {
      label: '流線・流跡線・流脈線（向きが振動する一様流）',
      flat: true,
      view: { dims: 3, half: 6, xy: [-1, 11, -4, 4] },
      items: [
        { latex: 'b=0.9', param: 'b', options: slider(0, 2, 0.05) },
        { latex: 'k=1.5', param: 'k', options: slider(0.2, 3, 0.1) },
        {
          latex: String.raw`V\left(x,y,t\right)=\left(1,b\cos\left(kt\right)\right)`,
          options: { color: '#6b7280', view: { flow: true, flowx: 0, flowy: 0, flowto: 10 } },
        },
      ],
    },
    {
      label: 'リウヴィルの定理（位相平面の面積の保存）',
      flat: true,
      view: { dims: 3, half: 4, xy: [-4, 4, -3, 3] },
      items: [
        { latex: 'c=0', param: 'c', options: slider(0, 0.6, 0.02) },
        { latex: String.raw`A=\left[0.4,1.6\right]\times\left[-0.6,0.6\right]`, options: { color: '#c7c7c7', visible: false } },
        {
          latex: String.raw`\left(y,-\sin x-cy\right)`,
          options: { color: '#2d70b3', view: { flowset: 'A', flowto: 12 } },
        },
      ],
    },
  ],
}
