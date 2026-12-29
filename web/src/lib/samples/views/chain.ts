// 確率の推移（マルコフ連鎖）のサンプル（文書 30 の DF11）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// ⚙ の鍵は core/src/views/chain.rs の表。mcframe は「中心の x, y, 円の半径, 棒の置き場所」
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number) => ({ slider: { min, max, complex: false, stack: false } })
const R = String.raw

export const SAMPLES: ViewSamples = {
  '確率・統計・情報': [
    {
      label: '吸収マルコフ連鎖（0 と 4 で終わる賭け）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: 'p=0.5', param: 'p', options: slider(0, 1) },
        {
          latex: R`P=\begin{pmatrix}1&0&0&0&0\\1-p&0&p&0&0\\0&1-p&0&p&0\\0&0&1-p&0&p\\0&0&0&0&1\end{pmatrix}`,
          options: { color: '#2d70b3', view: { chain: true, mcnames: '0点, 1点, 2点, 3点, 4点', mcinit: 2, mcn: 24, mclayout: 'line', mcframe: '0,1.6,2.6,below' } },
        },
      ],
    },
    {
      label: 'マルコフ連鎖のエルゴード性（滞在の割合と定常分布）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: 'c=0.6', param: 'c', options: slider(0, 1) },
        {
          latex: R`T=\begin{pmatrix}0.2&0.5&0.3\\0.4&0.4&0.2\\\frac{1-c}{2}&\frac{1-c}{2}&c\end{pmatrix}`,
          options: { color: '#388c46', view: { chain: true, mcnames: '山, 森, 浜', mcplay: 'path', mcwalk: 200, mcframe: '-2.6,0,1.9,right' } },
        },
      ],
    },
  ],
  'ベクトル・行列': [
    {
      label: 'マルコフ連鎖の定常分布と収束の速さ（4 つの状態）',
      flat: true,
      view: { dims: 3, half: 5 },
      items: [
        { latex: 's=0.2', param: 's', options: slider(0, 1) },
        {
          latex: R`A=\begin{pmatrix}s&1-s&0&0\\\frac{1-s}{2}&s&\frac{1-s}{2}&0\\0&\frac{1-s}{2}&s&\frac{1-s}{2}\\0&0&1-s&s\end{pmatrix}`,
          options: { color: '#6042a6', view: { chain: true, mcn: 30, mcframe: '-2.6,0,1.9,right' } },
        },
      ],
    },
  ],
}
