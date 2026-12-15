// complexCoords.ts のテスト（文書 14 の区切りの直し 組 A）。実行: npm test
import { complexCoordsOff, complexCoordsOffered, complexCoordsOn, dimsFor, savedComplexFrom, type ComplexCoordsRow } from './complexCoords.ts'
import { latexToText } from './latex.ts'
import { matrixShape } from './matrixEdit.ts'
import { resizeSpace } from './params.ts'
import type { Space } from './types'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const r = String.raw

// ---- ⚙ の欄の出し分け ----
const row = (latex: string, extra: Partial<ComplexCoordsRow> = {}): ComplexCoordsRow => ({
  params: 0,
  param: false,
  realPoint: false,
  text: latexToText(latex),
  matrix: matrixShape(latex) !== null,
  on: false,
  ...extra,
})
check('陽関数には出す', complexCoordsOffered(row(r`y=x^2`)), true)
check('陰関数には出す', complexCoordsOffered(row(r`x^2+y^2+z^2=1`)), true)
check('線形写像の行（式の欄）には出さない', complexCoordsOffered(row(r`\vec{x}\mapsto A\vec{x}`)), false)
check('線形写像の行（行列を直に）には出さない', complexCoordsOffered(row(r`\vec{x}\mapsto\begin{pmatrix}1&2\\3&4\end{pmatrix}\vec{x}`)), false)
check('線形写像の行（計算前の種類）には出さない', complexCoordsOffered(row(r`@linear(A)`, { text: '@linear(A)' })), false)
check('線形写像の行（行の種類だけ）には出さない', complexCoordsOffered(row('', { text: '', kind: '線形写像 x ↦ A x' })), false)
check('行列の定義の行（2×2）には出さない', complexCoordsOffered(row(r`A=\begin{pmatrix}0&-1\\1&0\end{pmatrix}`)), false)
check('行列の定義の行（3×3）には出さない', complexCoordsOffered(row(r`B=\begin{pmatrix}1&0&0\\0&1&0\\0&0&1\end{pmatrix}`)), false)
check('点の行には出さない', complexCoordsOffered(row(r`\left(1,2\right)`, { realPoint: true })), false)
check('媒介変数の行には出さない', complexCoordsOffered(row(r`\left(\cos t,\sin t\right)`, { params: 1 })), false)
check('パラメータの行には出さない', complexCoordsOffered(row(r`a=1`, { param: true })), false)
check('入れたままの線形写像の行には、外せるように出す', complexCoordsOffered(row('', { text: '@linear(A)', on: true })), true)
check('入れたままの行列の定義の行にも出す', complexCoordsOffered(row(r`A=\begin{pmatrix}1&2\\3&4\end{pmatrix}`, { on: true })), true)

// ---- 次元の出し入れ ----
const space3: Space = {
  dims: 3,
  axes: [0, 1, 2],
  slice: [0, 0, 0],
  sliceMin: -5,
  sliceMax: 5,
  ranges: [null, null, null],
  samples: 24,
  rotation: [10, 20, 30, 0, 0, 0, 0, 0, 0, 0],
  center: [0, 0, 0, 0, 0],
  perspective: 40,
}
const on = complexCoordsOn(space3)!
check('入れると 6 次元', on.dims, 6)
check('入れる前を覚える', on.complexFrom, { dims: 3, axes: [0, 1, 2] })
check('入れても回転角は引き継ぐ', on.rotation.slice(0, 3), [10, 20, 30])
check('6 次元以上なら変えない', complexCoordsOn(resizeSpace(space3, 7)), null)
// 入れた後に軸を w に変え、ほかを動かしても、外せば 3 次元と x, y, z の軸に戻る
const moved: Space = { ...on, axes: [0, 3, 2], slice: [0, 0, 0, 1, 2, 3] }
const off = complexCoordsOff(moved, false, 3)!
check('外すと入れる前の次元', off.dims, 3)
check('外すと入れる前の軸', off.axes, [0, 1, 2])
check('外すと覚えを消す', 'complexFrom' in off, false)
check('外しても残る座標の回転角は引き継ぐ', off.rotation, [10, 20, 30, 0, 0, 0, 0, 0, 0, 0])
check('外すと断面の値の並びも 3 つ', off.slice.length, 3)
// 入れ直しても同じ
check('入れて外して入れて外す', complexCoordsOff(complexCoordsOn(off)!, false, 3)!.dims, 3)
// ほかに入れたままの行があれば、そのまま
check('ほかに入れている行があれば変えない', complexCoordsOff(on, true, 3), null)
// ほかの行が w₂ を使っていれば 5 次元まで
check('ほかの行が w₂ を使う', complexCoordsOff(on, false, 5)!.dims, 5)
const keep6 = complexCoordsOff(on, false, 6)!
check('ほかの行が w₃ を使う（6 次元のまま）', [keep6.dims, keep6.axes], [6, [0, 1, 2]])
check('ほかの行が w₃ を使う（覚えだけ消す）', 'complexFrom' in keep6, false)
// 4 次元（w の軸を表示）から入れたら、4 次元とその軸に戻る
const space4: Space = { ...resizeSpace(space3, 4), axes: [0, 1, 3] }
const off4 = complexCoordsOff(complexCoordsOn(space4)!, false, 3)!
check('4 次元から入れて外す（次元）', off4.dims, 4)
check('4 次元から入れて外す（軸）', off4.axes, [0, 1, 3])
// 入れた後に次元を自分で変えていたら、次元はそのまま（覚えだけ消す）
const by7 = complexCoordsOff({ ...resizeSpace(on, 7), complexFrom: on.complexFrom }, false, 3)!
check('自分で 7 次元にした後に外す（次元）', by7.dims, 7)
check('自分で 7 次元にした後に外す（覚え）', 'complexFrom' in by7, false)
check('覚えが無ければ変えない（前から 6 次元）', complexCoordsOff(resizeSpace(space3, 6), false, 3), null)

// 使う座標から要る次元
check('x, y, z', dimsFor(['x', 'y', 'a']), 3)
check('w', dimsFor(['x', 'w']), 4)
check('w₂', dimsFor(['w2']), 5)
check('w₃', dimsFor(['w', 'w3']), 6)

// 保存データの覚え
check('保存データ（正しい）', savedComplexFrom({ dims: 3, axes: [0, 1, 2] }, 6), { dims: 3, axes: [0, 1, 2] })
check('保存データ（無し）', savedComplexFrom(undefined, 6), undefined)
check('保存データ（今の次元以上）', savedComplexFrom({ dims: 6, axes: [0, 1, 2] }, 6), undefined)
check('保存データ（軸がはみ出す）', savedComplexFrom({ dims: 3, axes: [0, 1, 3] }, 6), undefined)
check('保存データ（軸が重なる）', savedComplexFrom({ dims: 4, axes: [0, 0, 2] }, 6), undefined)
check('保存データ（数でない）', savedComplexFrom({ dims: '3', axes: [0, 1, 2] }, 6), undefined)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('complexCoords: 全部 OK')
