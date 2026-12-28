// complexCoords.ts のテスト（文書 14 の区切りの直し 組 A）。実行: npm test
import { complexButtonOffered, complexCoordsOff, complexCoordsOffered, complexCoordsOn, declaredNames, dimsFor, mentionsZ, partName, placedNames, savedComplexFrom, sharedNames, sweptName, type ComplexCoordsRow } from './complexCoords.ts'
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
// x, y だけの式は、z の代わりに x の虚部 w を出す（残る w₂ を動かすと解の面の全体）。外せば元の軸と 2D
const plane = complexCoordsOn(space3, true, true)!
check('x, y だけの式の軸', plane.axes, [0, 1, 3])
check('2D だったことを覚える', plane.complexFrom, { dims: 3, axes: [0, 1, 2], flat: true })
check('x, y だけの式を外す', [complexCoordsOff(plane, false, 3)!.axes, complexCoordsOff(plane, false, 3)!.dims], [[0, 1, 2], 3])
check('自分で選んだ軸は変えない', complexCoordsOn({ ...space3, axes: [1, 0, 2] }, true)!.axes, [1, 0, 2])
check('2D の覚えを保存から読む', savedComplexFrom({ dims: 3, axes: [0, 1, 2], flat: true }, 6), { dims: 3, axes: [0, 1, 2], flat: true })
check('z を使わない式', [r`x^2+y^2=1`, r`\frac{x}{y}=\zeta`, r`\operatorname{haz}\left(x\right)=y`].map(mentionsZ), [false, false, false])
check('z を使う式', [r`x^2+z^2=1`, r`xz=1`, r`\sin z=x`].map(mentionsZ), [true, true, true])
// 式のすぐ下の ℂ
check('等式の行に ℂ', complexButtonOffered(true, false, '陰関数', []), true)
check('2D の等式の行にも ℂ', complexButtonOffered(true, false, '陰関数の曲線', []), true)
check('関数の行には出さない（⚙ から）', complexButtonOffered(true, false, 'z = f(x, y)', []), false)
check('w を使う等式には出さない', complexButtonOffered(true, false, '陰関数', ['w']), false)
check('もう複素数の等式には出さない', complexButtonOffered(true, false, '複素数の陰関数（Re F = Im F = 0 の曲線）', []), false)
check('入れた行には、外せるようにいつも出す', complexButtonOffered(true, true, undefined, ['w']), true)
const c3 = declaredNames('連立方程式の曲線（宣言 (x, y, z) ∈ ℂ³: x = Re x, y = Im x, z = Re y, w = Im y, w₂ = Re z, w₃ = Im z。実の等式 2 つなので、ふつう 4 次元の図形）')
check('宣言の呼び名', c3, { x: 'Re x', y: 'Im x', z: 'Re y', w: 'Im y', w2: 'Re z', w3: 'Im z' })
check('実の宣言の呼び名', declaredNames('y = f(x, z)（宣言 (x, y, a) ∈ ℝ³: x = x, y = y, z = a。実の等式 1 つなので、ふつう 2 次元の図形）'), { x: 'x', y: 'y', z: 'a' })
check('括弧の入った名前', declaredNames('曲線（宣言 t ∈ ℂ: x = Re(t²), y = Im(t²), z = Re(t−t³/3)。実 2 つの媒介変数）'), { x: 'Re(t²)', y: 'Im(t²)', z: 'Re(t−t³/3)' })
check('宣言の無い行', [declaredNames('陰関数'), declaredNames(undefined)], [null, null])
const long = '曲面（宣言 t ∈ ℂ: x = Re(t−t³/3 + t⁵/5), y = Im t。実 2 つの媒介変数）'
check('長い名前は出さないが、食い違いには数える', [declaredNames(long), sharedNames([placedNames(long), { x: 'Re t' }]), sharedNames([placedNames(long)])], [{ y: 'Im t' }, null, { y: 'Im t' }])
check('成分 1 は名前でない・10 字の名前は出す', [declaredNames('（宣言 t ∈ ℂ: x = 成分 1, y = Re(cosh t)。実）')], [{ y: 'Re(cosh t)' }])
check('軸の共通の呼び名', [sharedNames([c3, { x: 'Re x' }])?.w, sharedNames([c3, { x: 'Re t' }]), sharedNames([c3, null]), sharedNames([])], ['Im y', null, null, null])
const swept = '連立方程式（w を動かした跡の面。色は w）'
check('動かした座標の名前', [sweptName(swept, false), sweptName(swept.replaceAll('w', 'w₂'), true), sweptName(`${swept}（宣言 (x, y) ∈ ℂ²: x = Re x, y = Im x, z = Re y, w = Im y。）`, false).split('（宣言')[0]], [swept, '連立方程式（Im y を動かした跡の面）', '連立方程式（Im y を動かした跡の面）'])
check('虚部の呼び名', ['x', 'w', 'w2', 'w3', 'w4'].map(partName), ['x', 'Im x', 'Im y', 'Im z', 'w₄'])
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
