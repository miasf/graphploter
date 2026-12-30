// 定義域に描いた線の像（web/src/lib/lineImage.ts）と、射影の奥行きの向き（web/src/lib/ndMix.ts）の例。
// スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const R = String.raw
const round = (v: number) => Number(v.toFixed(4))
/** 円を 1 周する線 */
const circle = (cx: number, cy: number, r: number) => Array.from({ length: 97 }, (_, k) => [round(cx + r * Math.cos((k * Math.PI) / 48)), round(cy + r * Math.sin((k * Math.PI) / 48))]).flat()

export const SAMPLES: ViewSamples = {
  等角写像: [
    {
      // 赤: 原点を中心とする半径 1 の円。z² の像は単位円を 2 周、c/z の像は逆回りに 1 周。青: 極 0 を通る線分なので、c/z の像は 2 本に分かれる
      label: '定義域の曲線の像（ℂ から ℂ² への写像 f(z) = (z², c/z)）',
      flat: true,
      view: { dims: 3, half: 2 },
      items: [
        { latex: 'c=1', param: 'c', options: { slider: { min: -2, max: 2, complex: false, stack: false, step: 0.05, stepExpr: '0.05' } } },
        {
          latex: R`f\left(z\right)=\left(z^2,\frac{c}{z}\right)`,
          options: { color: '#6042a6', lines: { open: true, strokes: [{ color: '#c74440', p: circle(0, 0, 1) }, { color: '#2d70b3', p: [-1.5, -0.75, 1, 0.5] }] } },
        },
      ],
    },
  ],
  '多変数（媒介変数4つ以上）': [
    {
      // 奥行き d = cos θ w + sin θ w₂。赤は d = b cos θ、青は d = sin θ。b = 1・45° なら倍率が同じで重なる
      label: '射影の奥行きの向きと 2 つの円の像（ℝ⁵ から ℝ³）',
      openFolder: true,
      playFrames: false,
      view: { dims: 5, half: 2 },
      nd: { n: 5, mix: { at: { 4: 20 } } },
      items: [
        { latex: 'b=1', param: 'b', options: { slider: { min: -1, max: 2, complex: false, stack: false, step: 0.05, stepExpr: '0.05' } } },
        { latex: R`\left(\cos t,\sin t,0,b,0\right)`, options: { color: '#c74440', lineWidth: 5 } },
        { latex: R`\left(\cos t,\sin t,0,0,1\right)`, options: { color: '#2d70b3', lineWidth: 5 } },
      ],
    },
  ],
}
