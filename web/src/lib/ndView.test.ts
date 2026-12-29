import { rotationMatrix } from './flatTilt.ts'
import { enter, modeOf, observed, observedAxes, parseView, planesOf, setAside, worldMatrix, type NdView } from './ndView.ts'
import { pairs, rotDims } from './params.ts'
import type { Space } from './types.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const make = (dims: number, over: Partial<Space> = {}): Space => ({
  dims, axes: [0, 1, 2], slice: Array(dims).fill(0), sliceMin: -3, sliceMax: 3, ranges: Array(dims).fill(null), samples: 24,
  rotation: Array(pairs(rotDims(dims)).length).fill(0), center: Array(rotDims(dims)).fill(0), perspective: 40, ...over,
})
const at = (dims: number, i: number, j: number) => pairs(rotDims(dims)).findIndex(([a, b]) => a === i && b === j)

check('回せる面の数', [4, 5, 6, 10].map((n) => planesOf(make(3), n).length), [6, 10, 15, 45])
check('4D の 6 組', planesOf(make(3), 4), [[0, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]])
check('画面の軸が x・w・w₃ なら、4 本目は y', [observedAxes({ axes: [0, 3, 5] }, 4), planesOf({ axes: [0, 3, 5] }, 4)], [[0, 3, 5, 1], [[0, 1], [0, 3], [0, 5], [1, 3], [1, 5], [3, 5]]])
check('見方の名前', [modeOf(true, enter(4)), modeOf(false, undefined), modeOf(false, enter(4)), modeOf(false, enter(5)), modeOf(false, enter(7))], ['2d', '3d', '4d', '5d', 'nd'])
check('次元は 4〜100', [enter(3).n, enter(12).n, enter(120).n], [4, 12, 100])
check('選びは引き継ぐ', enter(5, { v: 1, n: 4, look: 'keep' }).look, 'keep')

{
  // 3D → 4D → 5D → 2D → 3D: 式の空間は 1 文字も変わらない
  const rotation = Array(pairs(6).length).fill(0).map((_, k) => k + 1)
  const s = make(6, { axes: [0, 3, 1], slice: [0, 0, 0.3, 0, -0.7, 1.1], ranges: [null, null, null, null, ['-1', 'a'], null], rotation, center: [1, 2, 3, 4, 5, 6] })
  const before = JSON.stringify(s)
  let v: NdView | undefined = undefined
  check('3D は、今までの設定そのもの', observed(s, v) === s, true)
  for (const n of [4, 5, 7]) observed(s, (v = enter(n, v)))
  v = undefined
  check('往復で消えない', JSON.stringify(observed(s, v)), before)
  // 4D で見る間は、x・w・y・z の中の角だけ。外の角は「使っていない」と言える
  const four = observed(s, enter(4))
  check('4D で使う角', pairs(6).filter((_, k) => four.rotation[k] !== 0), planesOf(s, 4))
  check('使わない角', setAside(s, s.rotation, 4).length, 15 - 6)
  check('ほかの設定はそのまま', [four.slice, four.ranges, four.center, four.axes], [s.slice, s.ranges, s.center, s.axes])
}
{
  // 3 次元の式を 4D・5D で見る: 足した座標は 0
  const s = make(3, { slice: [0, 0, 0] })
  const four = observed(s, enter(4))
  check('足した座標は 0', [four.dims, four.slice, four.axes, four.perspective], [4, [0, 0, 0, 0], [0, 1, 2], 40])
  check('座標を保つなら、高い次元の遠近は無し', observed(s, { ...enter(4), look: 'keep' }).perspective, 0)
  check('保存した強さは残る', s.perspective, 40)
  // 3 次元でも持っていた xw の角は 4D で使い、x w₂ の角は 5D からだけ
  const r = make(3)
  r.rotation[at(3, 0, 3)] = 30
  r.rotation[at(3, 0, 4)] = 50
  check('xw の角', [observed(r, enter(4)).rotation[at(4, 0, 3)], observed(r, enter(4)).rotation[at(4, 0, 4)], observed(r, enter(5)).rotation[at(5, 0, 4)]], [30, 0, 50])
}
{
  const W = worldMatrix({ axes: [0, 1, 2] }, { ...enter(4), turn: { '0.3': 40, '1.3': -25, '0.4': 70 } }, 5)
  check('見ていない組の世界の回転は使わない', W[4], [0, 0, 0, 0, 1])
}
check('世界の回転も読み込む', parseView({ v: 1, n: 4, turn: { '0.3': 30, '0.1': 0, x: 5, '1.2': 'a' } }), { v: 1, n: 4, look: 'lens', turn: { '0.3': 30 } })
check('視点の移動も読み込む', parseView({ v: 1, n: 4, eye: { '3': 2, '0': 0, a: 1, '1': 'b' } }), { v: 1, n: 4, look: 'lens', eye: { '3': 2 } })
check('範囲を画面に固定', [parseView({ v: 1, n: 4, range: 'screen' }), parseView({ v: 1, n: 4, range: 'x' }), enter(5, { ...enter(4), range: 'screen' })], [{ v: 1, n: 4, look: 'lens', range: 'screen' }, { v: 1, n: 4, look: 'lens' }, { v: 1, n: 5, look: 'lens', range: 'screen' }])
check('読み込み', [parseView({ v: 1, n: 5, look: 'keep' }), parseView({ v: 1, n: 4 })], [{ v: 1, n: 5, look: 'keep' }, { v: 1, n: 4, look: 'lens' }])
check('読めないものは今までの表示', [undefined, null, 4, {}, { v: 2, n: 4 }, { v: 1, n: 3 }, { v: 1, n: 101 }, { v: 1, n: 4.5 }, { v: 1, n: '4' }].map((r) => parseView(r) ?? null), Array(9).fill(null))
// 奥行きにする座標: 並びの 4 番目に来る。画面の座標・見ていない座標なら、いつもの並び
const s012 = { axes: [0, 1, 2] as [number, number, number] }
check('奥行きを選ぶ', [observedAxes(s012, 6, 5), observedAxes(s012, 6, 3), observedAxes(s012, 6, 1), observedAxes(s012, 5, 7), observedAxes({ axes: [4, 0, 2] }, 5, 3)], [[0, 1, 2, 5, 3, 4], [0, 1, 2, 3, 4, 5], [0, 1, 2, 3, 4, 5], [0, 1, 2, 3, 4], [4, 0, 2, 3, 1]])
check('奥行きの保存', [parseView({ v: 1, n: 6, depth: 5 })?.depth, parseView({ v: 1, n: 6, depth: 6 })?.depth, enter(5, { ...enter(6), depth: 5 }).depth, enter(6, { ...enter(5), depth: 4 }).depth], [5, undefined, undefined, 4])
if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('ndView: すべて成功')
