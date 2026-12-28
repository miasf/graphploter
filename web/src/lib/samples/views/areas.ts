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
      label: '4 次元の板の面積を、6 枚の影から出す — 矢印 2 本が張る板は、2 つの座標だけを残した影を 6 枚もつ。棒をたたくと、その影が板の下に落ちる。a を動かすと棒が伸び縮みして、2 乗の和の平方根がいつも板の面積になる',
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
      label: '影が 1 枚消えても、2 乗の和は減らない — 4 次元の板を、2 枚の座標面の向きに b だけ回す。b を動かすと 4 本の棒が伸び縮みして、どれにも 0 になる瞬間があるのに、消えた分をほかの影が受け取って、面積は同じまま',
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
      label: '5 次元の箱の体積は、10 個の影で決まる — 矢印 3 本を列に並べた 5 行 3 列の表は、立方体の体積を何倍にするか。行を 3 つずつ選んだ 10 個の行列式を 2 乗して足す。c を 0 にすると 3 本目が前の 2 本の和になり、棒が全部つぶれる',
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
      label: '丸めた正方形の面積を、4 つの向きで山分けする — 2 つの円を掛けた 4 次元の輪は、伸び縮みなしに丸めた正方形。色は、選んだ座標面が面積をどれだけ受け持つか。棒は 4 本が同じ高さで、2 本はいつも 0',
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
