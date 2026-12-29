// 確率の推移（マルコフ連鎖）のサンプル（文書 30 の DF11）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// ⚙ の鍵は core/src/views/chain.rs の表。mcframe は「中心の x, y, 円の半径, 棒の置き場所」
import type { ViewSamples } from './index.ts'

const slider = (min: number, max: number) => ({ slider: { min, max, complex: false, stack: false } })
const R = String.raw

export const SAMPLES: ViewSamples = {
  '確率・統計・情報': [
    {
      label: '勝ち逃げか、すっからかんか — 持ち点 2 から始めて、確率 p で 1 点もらい、負けると 1 点払う。0 点か 4 点になったら終わり。▶ で、真ん中の割合が両端へ吸い込まれていく。p を少し変えるだけで、どちらで終わるかが大きく傾く（式の下に、終わり方の確率と平均の回数）',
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
      label: '一人の旅人が、全体の割合を教えてくれる — 3 つの町を、矢印の確率で渡り歩く 1 人の道すじ。▶ で歩かせると、いた回数の割合（棒）が、だんだん決まった高さの線に近づく。c は「浜」にとどまりやすさ。「引き直す」で別の旅になっても、近づく先は同じ',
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
      label: '何度も掛けると、行列は何を忘れるか — 矢印の太さは行列の成分。▶ で掛けた回数を進めると、初めにどこにいたかを忘れて、棒は π（固有値 1 の横の固有ベクトル）で止まる。s が 0 なら左右に行き来するだけで止まらない（周期 2）。いちばん早く忘れるのは s = 0.2 で、それより大きくすると、その場にとどまる分だけ遅くなる',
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
