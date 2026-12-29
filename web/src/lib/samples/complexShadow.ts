// 欄「複素曲線の実部への射影」: 実数の図には出ない解を、［射影］で見る例。解 Z = p + iq の実部 p の全体を薄く重ね、選んだ p の上の虚部 q を全部出す。
// 答えは手で確かめられる形だけ（core/tests/view_complex_shadow.rs と同じ形）。点は、解の値が読みやすい所から始める
import type { Sample, SampleGroup } from '../samples.ts'
import { BLUE, GREEN, ORANGE, PURPLE, RED } from './live.ts'

const F = String.raw

const shade = (label: string, latex: string, color: string, at: number[], half = 4, side: 're' | 'im' = 're'): Sample => ({
  label,
  flat: at.length < 3,
  items: [{ latex, options: { color, complexShadow: { side, at } } }],
  view: { dims: 3, half },
})

export const COMPLEX_SHADOWS: SampleGroup = {
  field: '複素解析とフラクタル',
  title: '複素曲線の実部への射影',
  samples: [
    shade('円の複素数解の実部（x² + y² = 4）',
      'x^2+y^2=4', BLUE, [3, 0]),
    shade('円の複素数解の虚部（x² + y² = 4）',
      'x^2+y^2=4', ORANGE, [0, 0], 4, 'im'),
    shade('実数解のない方程式の複素数解（x² + y² = −1）',
      'x^2+y^2=-1', RED, [0, 0], 3),
    shade('複素数の範囲で分解する方程式（2 本の直線）',
      '(x-1)^2+y^2=0', GREEN, [3, 0]),
    shade('双曲線 xy = 1 の複素数解の実部',
      'xy=1', PURPLE, [1, 0.5], 3),
    shade('双曲線 x² − y² = 1 の複素数解の実部',
      'x^2-y^2=1', BLUE, [0, 0], 3),
    shade('放物線 y = x² の複素数解の実部',
      'y=x^2', ORANGE, [1, 0], 3),
    shade('複素数の絶対値の方程式（|x|² + |y|² = 4）',
      F`\lvert x\rvert^2+\lvert y\rvert^2=4`, GREEN, [1, 0], 3),
    shade('球面の複素数解の実部（x² + y² + z² = 4）',
      'x^2+y^2+z^2=4', RED, [3, 0, 0]),
    shade('円錐面の複素数解の実部（x² + y² = z²）',
      'x^2+y^2=z^2', PURPLE, [2, 0, 0]),
  ],
}
