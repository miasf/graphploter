// 欄「4 次元の図形を w で切る断面」「射影の点に対応する w の値」「どこまでも動かして残る形」: 見えていない座標 w の値だけで、断面が出たり消えたりする式。
// 前半は w を動かして形の変わり目を見る例、後半は w だけの式（影のどの点の上でも、当てはまる w は同じ）。端を含むか・重なった解・
// 値の無い所・0 が続く所を、式の下の「断面」の札で確かめられる。答えは shadowWalk.test.ts・fiber.test.ts・figures_nd.rs のテストにもある
import type { Sample, SampleGroup, SampleItem } from '../samples.ts'
import { BLUE, GREEN, ORANGE, PURPLE, RED } from './live.ts'

const F = String.raw

/** w を動かして開く、4 次元の図形 1 つ */
const cut = (label: string, latex: string, color: string, half: number, range: [number, number], more: Partial<SampleItem['options']> = {}): Sample => ({
  label,
  items: [{ latex, options: { color, opacity: 0.85, ...more } }],
  view: { dims: 4, half, playSlice: 3, sliceRange: range },
})
/** 影と断面の札を開いて見る式（図は止めておく） */
const card = (label: string, rows: string[], range: [number, number] = [-2, 2], half = 1.5): Sample => ({
  label,
  openFolder: rows.length > 1,
  items: rows.map((latex, k) => ({ latex, options: { color: [BLUE, ORANGE][k], ...(k === 0 ? { shadow: { open: true as const } } : {}) } })),
  view: { dims: 4, half, sliceRange: range },
})

export const FOUR_CUT: SampleGroup = {
  field: '高次元',
  title: '4 次元の図形を w で切る断面',
  samples: [
    cut('2 つの球面の和集合と交わりの円',
      F`((x-w)^2+y^2+z^2-1)((x+w)^2+y^2+z^2-1)=0`, BLUE, 2.6, [0, 1.5], { opacity: 0.55 }),
    cut('トーラスの管の半径とホーントーラス',
      F`(\sqrt{x^2+y^2}-2)^2+z^2=w^2`, ORANGE, 4.2, [0, 2]),
    cut('双曲面と円錐面（x² + y² − z² = w の分類）',
      F`x^2+y^2-z^2=w`, GREEN, 2.5, [-1, 1]),
    {
      label: '4次元球面 S⁴ の断面（2 つの座標を固定）',
      items: [{ latex: 'x^2+y^2+z^2+w^2+w_2^2=1', options: { color: PURPLE, opacity: 0.85 } }],
      view: { dims: 5, half: 1.2, playSlice: 4, sliceRange: [-1, 1], sliceAt: { 3: 0.6 } },
    },
    cut('立方体の平行移動（最大値で表す不等式）',
      F`\max(\lvert x-w\rvert,\lvert y\rvert,\lvert z\rvert)\le1`, GREEN, 2, [0, 4]),
    cut('球と整数の集合の直積（w が整数の断面）',
      F`x^2+y^2+z^2\le1,\quad w\in\mathbb{Z}`, BLUE, 1.5, [-2, 2]),
    cut('球面と平面の交線（x + y + z = w の平行移動）',
      F`x+y+z=w,\quad x^2+y^2+z^2=1`, RED, 1.4, [-2, 2], { lineWidth: 5 }),
    {
      label: '4次元の回転の合成（原点以外の点を中心とする）',
      openFolder: true,
      items: [
        { latex: F`\alpha=0.8`, param: 'alpha', options: { slider: { min: 0, max: 1.5708, complex: false, stack: false, step: 0.01, stepExpr: '0.01' } } },
        { latex: F`\beta=0.5`, param: 'beta', options: { slider: { min: 0, max: 1.5708, complex: false, stack: false, step: 0.01, stepExpr: '0.01' } } },
        { latex: 'c=(1,2,3,4)', options: { color: GREEN } },
        { latex: 'p=(2,2,3,4)', options: { color: BLUE } },
        { latex: F`q=c+R_{yw}(\beta)R_{xw}(\alpha)(p-c)`, options: { color: RED } },
        // 定義の行には点の図が無いので、点を別に描く
        { latex: '[c]', options: { color: GREEN, lineWidth: 6 } },
        { latex: '[p]', options: { color: BLUE, lineWidth: 6 } },
        { latex: '[q]', options: { color: RED, lineWidth: 6 } },
      ],
      // w = 4 の近くの点なので、断面でなく射影で見る
      view: { dims: 4, half: 5 },
      nd: { n: 4, turn: {}, strength: 0 },
    },
  ],
}

/** w を実数全体で動かしたとき通る範囲（薄い層）と、今の w の切り口。境目は w の 2 次式の判別式（tests/nd_view.rs で照らし合わせる） */
const whole = (label: string, latex: string, color: string, half: number, range: [number, number]): Sample => ({
  label,
  items: [{ latex, options: { color, hidden: { mode: 'slice', shell: true, count: 5, colormap: 'viridis', opacity: 'flat', density: 0.5 }, ranges: { w: [F`-\infty`, F`\infty`] } } }],
  view: { dims: 4, half, playSlice: 3, sliceRange: range },
})

export const WHOLE_SWEEPS: SampleGroup = {
  field: '高次元',
  title: 'どこまでも動かして残る形',
  samples: [
    whole('球面の族の包絡面（一葉双曲面）',
      F`(x-w)^2+y^2+z^2=1+\frac{w^2}{4}`, BLUE, 5, [-4, 4]),
    whole('回転放物面の族の包絡面（円錐面）',
      F`w^2-2xw+y^2+z^2=0`, ORANGE, 4, [-3, 3]),
    whole('ジャイロイドの片側の領域（等値面の族）',
      F`\sin x\cos y+\sin y\cos z+\sin z\cos x=w^2`, GREEN, 5, [-1.2, 1.2]),
    whole('2次方程式の判別式（w の実数解がある範囲）',
      F`x^2w^2+yw+z^2=0`, PURPLE, 2.5, [-3, 3]),
    whole('ハート形の曲面と内部（等値面の族）',
      F`x^2z^3+\frac{9}{80}y^2z^3-\left(x^2+\frac94y^2+z^2-1\right)^3=w^2`, RED, 1.5, [-1, 1]),
  ],
}

export const HIDDEN_SOLUTIONS: SampleGroup = {
  field: '高次元',
  title: '射影の点に対応する w の値',
  samples: [
    card('2次不等式 w² < 1 の解（開区間）', ['w^2<1']),
    card('2次不等式 w² ≥ 1 の解（2 つの半直線）', [F`w^2\ge1`]),
    card('4次不等式 (w² − 1)² ≤ 0 の解（2 個の点）', [F`(w^2-1)^2\le0`]),
    card('絶対不等式 w² + 3 ≥ 0（すべての実数が解）', [F`w^2+3\ge0`]),
    card('実数解をもたない2次方程式（最小値がわずかに正）', [F`(w-0.375)^2+10^{-9}=0`]),
    card('2次方程式の近接した 2 つの実数解', [F`(w-0.375)^2-10^{-8}=0`]),
    card('分数不等式 1/(w − 0.375) > 0 の解', [F`\frac1{w-0.375}>0`]),
    card('無理不等式 √(1 − w²) ≥ 0 の解と定義域', [F`\sqrt{1-w^2}\ge0`]),
    card('三角方程式 sin 4πw = 0 の解（等間隔の点）', [F`\sin(4\pi w)=0`]),
    card('4次不等式の解（2 つの開区間）', [F`(w^2-1)(w^2-1/4)<0`]),
    card('絶対値を含む方程式 |w − 0.37| = 0 の解', [F`\lvert w-0.37\rvert=0`]),
    card('最大値を含む方程式の解（閉区間）', [F`\max(0,\lvert w\rvert-0.5)=0`]),
    card('連立不等式 w ≥ 0, w ≤ 1 の解（閉区間）', [F`w\ge0,\quad w\le1`]),
    card('開区間と閉区間の端点（w² < 1 と w² ≤ 1）', ['w^2<1', F`w^2\le1`]),
    card('3次元球面の外側の射影（射影の点に対応する w）', [F`x^2+y^2+z^2+w^2\ge1`]),
    card('球と半直線の直積と、空集合の比較', [F`x^2+y^2+z^2\le1,\quad w\ge0`, 'w^2<0']),
  ],
}
