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
      label: '大きさを決めないまま、行列式を求める — (i, j) のマスに、i と j の大きいほうを書いた表。▶ で 1 次、2 次、3 次、… と広げると、行列式は 1, −2, 3, −4, … と符号を替えながら進む。何次でも成り立つ式が 1 つある',
      flat: true,
      view: BOARD,
      items: [
        { latex: R`K_n=\left(\max\left(i,j\right)\right)_{i,j=1}^{n}` },
        { latex: R`\det K_n`, options: { visible: false } },
        { latex: R`\det K_n=\left(-1\right)^{n-1}n` },
        { latex: R`\det K_n=n` },
        { latex: R`\det K_{200}` },
      ],
    },
    {
      label: '足し算の表は、3 次からいつも平ら — マスに i + j を書いた表。n を 3 以上にすると、1 行目 − 2 × 2 行目 + 3 行目がどの列でも 0。行の向きが足りないので、行列式は大きさによらず 0 で、独立な行は 2 本だけ',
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
      label: '離れるほど似なくなる表 — となりのマスへ 1 つ動くたびに a 倍になる表。a を 1 に近づけると全部の行が同じになり、行列式は 0 へ。▶ で a を動かすと、答えの (1 − a²) が何回も掛かっているのが、消えていく速さで分かる',
      flat: true,
      play: 'a',
      view: BOARD,
      items: [
        { latex: 'a=0.6', param: 'a', options: slider(0.05, 1) },
        { latex: 'n=6', param: 'n', options: slider(1, 10, 1) },
        { latex: R`S_n=\left(a^{\left|i-j\right|}\right)_{i,j=1}^{n}` },
        { latex: R`\det S_n` },
        { latex: R`\det S_m=\left(1-a^2\right)^{m-1}` },
      ],
    },
    {
      label: '対角とそのとなりだけの表が、ばねの列を表す — 2 と −1 が並ぶ表 T は、一直線につないだばねの式。どの大きさでも行列式は n + 1 で、逆行列には「小さい番号 × 反対の端からの番号」がきれいに並ぶ',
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
      label: '約数の集まりが、行列式にひそむ — マスに i と j の最大公約数を書くと、斜めの筋が見える表になる。その行列式は、1 から n までの φ（自分と互いに素な数の個数）を全部掛けたもの。▶ で広げて、増え方を見る',
      flat: true,
      view: BOARD,
      items: [
        { latex: R`G_n=\left(\gcd\left(i,j\right)\right)_{i,j=1}^{n}` },
        { latex: R`\det G_n`, options: { visible: false } },
        { latex: R`\det G_{6}=16` },
      ],
    },
    {
      label: '全部 1 の表に、対角だけ足す — 灰色の線は、全部 b の表の対角を a に替えた行列の行列式（大きさ n）を a の関数で見たもの。a = b の所で線が横軸にぴったり寄りそう（行が全部同じ）。もう 1 か所の 0 は a = −(n − 1)b で、行を全部足すと 0 になる所',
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
