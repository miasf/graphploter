import { rotationMatrix } from './flatTilt.ts'
import { enter, modeOf, observed, observedAxes, parseView, planesOf, setAside, withWorld, worldMatrix, type NdView } from './ndView.ts'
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
check('次元は 4〜10', [enter(3).n, enter(12).n], [4, 10])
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
  // 行の回転（中心つき）の後に世界を回す = 1 つの回転と中心
  const W = worldMatrix({ axes: [0, 1, 2] }, { ...enter(4), turn: { '0.3': 40, '1.3': -25, '0.4': 70 } }, 5)
  check('見ていない組の世界の回転は使わない', W[4], [0, 0, 0, 0, 1])
  const own = pairs(5).map(([i, j]) => (i === 0 && j === 1 ? 30 : i === 2 && j === 3 ? 15 : 0))
  const at = (rotation: readonly number[], c: readonly number[], p: number[]) => rotationMatrix(rotation.map((d) => (d * Math.PI) / 180), 5).map((r, k) => c[k] + r.reduce((s, v, j) => s + v * (p[j] - c[j]), 0))
  const p = [1, 2, 3, -1, 0]
  for (const c of [[0, 0, 0, 0, 0], [1, -2, 0.5, 2, 0]]) {
    const m = withWorld(own, c, W)!
    const want = W.map((r) => r.reduce((s, v, j) => s + v * at(own, c, p)[j], 0))
    check(`行の回転と世界の回転（中心 ${c}）`, at(m.rotation, m.center, p).every((v, k) => Math.abs(v - want[k]) < 1e-9), true)
  }
  // 逆向きで打ち消し合い、ずれだけが残る: 1 つの回転では書けない
  const back = pairs(5).map(([i, j]) => (i === 0 && j === 3 ? -40 : 0))
  check('ずれだけが残るとき', withWorld(back, [1, 0, 0, 0, 0], worldMatrix({ axes: [0, 1, 2] }, { ...enter(4), turn: { '0.3': 40 } }, 5)), null)
}
check('世界の回転も読み込む', parseView({ v: 1, n: 4, turn: { '0.3': 30, '0.1': 0, x: 5, '1.2': 'a' } }), { v: 1, n: 4, look: 'lens', turn: { '0.3': 30 } })
check('読み込み', [parseView({ v: 1, n: 5, look: 'keep' }), parseView({ v: 1, n: 4 })], [{ v: 1, n: 5, look: 'keep' }, { v: 1, n: 4, look: 'lens' }])
check('読めないものは今までの表示', [undefined, null, 4, {}, { v: 2, n: 4 }, { v: 1, n: 3 }, { v: 1, n: 11 }, { v: 1, n: 4.5 }, { v: 1, n: '4' }].map((r) => parseView(r) ?? null), Array(9).fill(null))
if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('ndView: すべて成功')
