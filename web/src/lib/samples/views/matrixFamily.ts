// 大きさが文字 n の行列（行列族）のサンプル（文書 37 の LN2）。欄の題名（samples.ts の SAMPLE_GROUPS の title）ごとに書くと、その欄の終わりに足される。
// 図は成分の値を色で塗ったマス目。n のスライダーが無い例は、絵の ▶ で 1 次から大きくなる。答えは core/src/family.rs と core/fieldnum/src/matrix_family.rs
import type { ViewSamples } from './index.ts'

const GRAY = '#888888'
const RED = '#c74440'
const R = String.raw

const slider = (min: number, max: number, step?: number) => ({ slider: { min, max, complex: false, stack: false, ...(step ? { step, stepExpr: String(step) } : {}) } })
const BOARD = { dims: 3 as const, half: 6, xy: [-1.5, 12, -1, 11] as [number, number, number, number] }

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: '成分が max(i, j) の行列の行列式',
      flat: true,
      view: BOARD,
      items: [
        { latex: R`K_n=\left(\max\left(i,j\right)\right)_{i,j=1}^{n}` },
        { latex: R`\det K_n` },
        { latex: R`\det K_n=\left(-1\right)^{n-1}n` },
        { latex: R`\det K_n=n` },
        { latex: R`\det K_{200}` },
      ],
    },
    {
      label: '成分が i + j の行列の階数と行列式',
      flat: true,
      view: BOARD,
      items: [
        { latex: 'n=5', param: 'n', options: slider(1, 10, 1) },
        { latex: R`A_n=\left(i+j\right)_{i,j=1}^{n}` },
        { latex: R`\det A_n` },
        { latex: R`\operatorname{rank}A_n` },
        { latex: R`\det A_m=0,\ m\ge3` },
        { latex: R`\operatorname{rank}A_m=2,\ m\ge2` },
      ],
    },
    {
      label: '成分が a^|i − j| のテプリッツ行列の行列式',
      flat: true,
      play: 'a',
      view: BOARD,
      items: [
        { latex: 'a=0.6', param: 'a', options: slider(0.05, 1) },
        { latex: 'n=6', param: 'n', options: slider(2, 10, 1) },
        { latex: R`S_n=\left(a^{\left|i-j\right|}\right)_{i,j=1}^{n}` },
        { latex: R`\det S_m=\left(1-a^2\right)^{m-1}` },
        { latex: R`\det S_n` },
      ],
    },
    {
      label: '三重対角行列の行列式と逆行列（対角 2・隣 −1）',
      flat: true,
      view: BOARD,
      items: [
        { latex: R`T_n=\left(\begin{cases}2&i=j\\-1&\left|i-j\right|=1\\0\end{cases}\right)_{i,j=1}^{n}`, options: { visible: false } },
        { latex: R`\det T_n=n+1` },
        { latex: R`T_n^{-1}` },
        { latex: R`T_nT_n^{-1}=I_n` },
        { latex: R`T_n^2=T_n` },
      ],
    },
    {
      label: '最大公約数行列とスミスの行列式（オイラー関数の積）',
      flat: true,
      view: BOARD,
      items: [
        { latex: R`G_n=\left(\gcd\left(i,j\right)\right)_{i,j=1}^{n}` },
        { latex: R`\det G_n` },
        { latex: R`\det G_{6}=32` },
      ],
    },
    {
      label: '対角成分だけが異なる行列の行列式と零点',
      flat: true,
      view: { dims: 3, half: 6, xy: [-9, 7, -8, 8] },
      play: 'b',
      items: [
        { latex: 'b=1', param: 'b', options: slider(0.2, 2) },
        { latex: 'n=3', param: 'n', options: slider(2, 5, 1) },
        { latex: R`y=\left(x-b\right)^{n-1}\left(x+\left(n-1\right)b\right)`, options: { color: GRAY, lineWidth: 3 } },
        { latex: R`\left[\left(b,0\right),\left(-\left(n-1\right)b,0\right)\right]`, options: { color: RED } },
        { latex: R`C_m=\left(\begin{cases}a&i=j\\c&i\ne j\end{cases}\right)_{i,j=1}^{m}`, options: { visible: false } },
        { latex: R`\det C_m=\left(a-c\right)^{m-1}\left(a+\left(m-1\right)c\right)` },
        { latex: R`\det C_m=\left(a-c\right)^{m}` },
      ],
    },
  ],
}
