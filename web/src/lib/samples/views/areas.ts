// 高い次元の平行四辺形・平行体の大きさと、座標面への影のサンプル（計算エンジンの core/src/areas.rs・core/src/views/exterior/world.rs）。
// 図は外積の行の ⚙「空間の中の形と、成分の棒」と、曲面の行の ⚙「面積を座標面ごとの寄与に分けて塗る」。スライダーの名前に w・x・y・z・t・r を使わない
import type { ViewSamples } from './index.ts'

const R = String.raw
const BLUE = '#2d70b3'
const RED = '#c74440'
const GREEN = '#388c46'
const PURPLE = '#6042a6'

const slider = (min: number, max: number, step: number) => ({ slider: { min, max, complex: false, stack: false, step, stepExpr: String(step) } })
const hidden = { visible: false }
/** 空間の中の形と棒。pick は、開いたときに落としておく影の番号 */
const world = (pick: number) => ({ view: { extpic: 'world', extpick: pick } })

export const SAMPLES: ViewSamples = {
  'ベクトル・行列': [
    {
      label: 'グラムの行列式と平行四辺形の面積（4次元）',
      openFolder: true,
      view: { dims: 4, half: 3.5, perspective: 0 },
      items: [
        { latex: 'a=1', param: 'a', options: slider(-2, 2, 0.5) },
        { latex: R`u=\left(1,2,0,a\right)`, options: hidden },
        { latex: R`v=\left(0,1,1,-1\right)`, options: hidden },
        { latex: R`u\wedge v`, options: { color: BLUE, ...world(3) } },
        { latex: R`\left|u\wedge v\right|`, options: { color: GREEN, visible: false } },
        { latex: R`\left|u\wedge v\right|=\sqrt{\det\begin{pmatrix}u\cdot u&u\cdot v\\u\cdot v&v\cdot v\end{pmatrix}}`, options: { color: PURPLE } },
        { latex: R`\left|u\wedge v\right|=\left|u\right|\left|v\right|`, options: { color: RED } },
      ],
    },
    {
      label: '直交変換と外積の大きさの保存（4次元の回転）',
      openFolder: true,
      view: { dims: 4, half: 3.5, perspective: 0 },
      items: [
        { latex: 'b=0', param: 'b', options: slider(-3, 3, 0.05) },
        { latex: R`u=\left(1,2,0,1\right)`, options: hidden },
        { latex: R`v=\left(0,1,1,-1\right)`, options: hidden },
        { latex: R`M=\begin{pmatrix}\cos b&-\sin b&0&0\\\sin b&\cos b&0&0\\0&0&\cos b&-\sin b\\0&0&\sin b&\cos b\end{pmatrix}`, options: hidden },
        { latex: R`Mu\wedge Mv`, options: { color: BLUE, ...world(1) } },
        { latex: R`Mu\wedge Mv=\left(\Lambda^2M\right)\left(u\wedge v\right)`, options: { color: GREEN, view: { extpic: 'none' } } },
        { latex: R`\left|\left(Mu\right)\wedge\left(Mv\right)\right|=\left|u\wedge v\right|`, options: { color: PURPLE } },
      ],
    },
    {
      label: '5次元の平行六面体の体積（10 個の小行列式）',
      openFolder: true,
      view: { dims: 5, half: 5.5, perspective: 0 },
      items: [
        { latex: 'c=1', param: 'c', options: slider(-2, 2, 0.5) },
        { latex: R`p=\left(1,0,2,0,1\right)`, options: hidden },
        { latex: R`q=\left(0,1,1,1,0\right)`, options: hidden },
        { latex: R`s=\left(1+c,1,3-c,1,1\right)`, options: hidden },
        { latex: R`p\wedge q\wedge s`, options: { color: BLUE, ...world(3) } },
        { latex: R`A=\begin{pmatrix}1&0&1+c\\0&1&1\\2&1&3-c\\0&1&1\\1&0&1\end{pmatrix}`, options: hidden },
        { latex: R`\left|p\wedge q\wedge s\right|=\sqrt{\det\left(A^{\mathsf T}A\right)}`, options: { color: GREEN } },
        { latex: R`\sqrt{\det\left(A^{\mathsf T}A\right)}=\sqrt{\sum_S\left(\det A_S\right)^2}`, options: { color: PURPLE } },
      ],
    },
    {
      label: 'クリフォードトーラスの面積と接平面の外積',
      openFolder: true,
      view: { dims: 4, half: 2.2, perspective: 40 },
      items: [
        { latex: R`\sigma\left(u,v\right)=\left(\cos u,\sin u,\cos v,\sin v\right)`, options: { color: BLUE, view: { areapaint: true, areapick: 1 } } },
        { latex: R`\int_0^{2\pi}\int_0^{2\pi}\left|\sigma_u\wedge\sigma_v\right|\,du\,dv=4\pi^2`, options: { color: GREEN } },
        { latex: R`\int_0^{2\pi}\int_0^{2\pi}\sqrt{\left|\sigma_u\right|^2\left|\sigma_v\right|^2-\left(\sigma_u\cdot\sigma_v\right)^2}\,du\,dv`, options: { color: PURPLE, visible: false } },
      ],
    },
  ],
}
