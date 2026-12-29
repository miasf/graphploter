// 立体を表示範囲の形で切った、切り口のふたのサンプル（計算エンジンの core/src/clip_cap.rs）。
// 範囲は x² + z² ≤ a²（サンプルの region）。a = 2 で 2 本の円柱の太さがそろい、残る体積は 128/3
import type { ViewSamples } from './index.ts'

const R = String.raw

export const SAMPLES: ViewSamples = {
  '曲面・曲線': [
    {
      label: '円柱の共通部分（表示範囲の形で切った断面）',
      openFolder: true,
      view: { dims: 3, half: 4 },
      region: { shape: 'formula', formula: R`x^2+z^2\le a^2` },
      items: [
        { latex: 'a=1.4', param: 'a', options: { slider: { min: 0.4, max: 2, step: 0.05, stepExpr: '0.05', complex: false, stack: false } } },
        { latex: R`x^2+y^2\le4`, options: { color: '#2d70b3', opacity: 1 } },
        { latex: R`8\int_0^a\sqrt{4-s^2}\sqrt{a^2-s^2}\,ds`, options: { color: '#388c46' } },
      ],
    },
  ],
}
