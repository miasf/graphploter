import { givensAngles, rotationMatrix } from './flatTilt.ts'
import { axisShare, determinant, equalAxes, lensDistance, ndFrame, projectNd, projectSegment, type NdLens } from './ndFrame.ts'
import { coordName, pairs } from './params.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  const near = (a: unknown, b: unknown): boolean => (typeof a === 'number' && typeof b === 'number' ? Math.abs(a - b) <= 1e-10 * (1 + Math.abs(b)) : Array.isArray(a) && Array.isArray(b) ? a.length === b.length && a.every((v, k) => near(v, b[k])) : a === b)
  if (!near(got, want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const eye = (n: number) => rotationMatrix([], n)
const lens = (n: number, distance: number, world = eye(n)): NdLens => ({ world, axes: [0, 1, 2], depth: 3, distance })
const turn = (n: number, i: number, j: number, deg: number) => rotationMatrix(pairs(n).map(([a, b]) => (a === i && b === j ? (deg * Math.PI) / 180 : 0)), n)
const view = (n: number, half: number) => ({ observed: Array.from({ length: n }, (_, k) => k), ranges: Object.fromEntries(Array.from({ length: n }, (_, k) => [k, [-half, half] as const])), names: coordName, grids: [[0, 1]] as const })

// 点（core/tests/nd_view.rs と同じ値）
check('座標を保つ', projectNd(lens(4, 0), [1, 2, 3, 2]), [1, 2, 3])
check('透視: 距離 4・奥行き 2 は 2 倍', projectNd(lens(4, 4), [1, 2, 3, 2]), [2, 4, 6])
check('3 次元の点は動かない', [0.5, 3, 1e6].map((d) => projectNd(lens(4, d), [1, 2, 3, 0])), Array(3).fill([1, 2, 3]))
check('視点の所・後ろは描かない', [projectNd(lens(4, 3), [1, 0, 0, 3]), projectNd(lens(4, 3), [1, 0, 0, 5])], [null, null])
check('40% で深さ ±B の倍率', [2, -2].map((w) => projectNd(lens(4, lensDistance(40, 2)), [1, 0, 0, w])![0]), [25 / 17, 25 / 33])
check('0% は透視なし', lensDistance(0, 2), 0)
check('5 次元: 奥行き 1 つだけが倍率を決める', projectNd(lens(5, 4), [1, 0, 0, 1, 1])![0], 4 / 3)
// 線分を視点の手前で切る: w = 2.85（D = 3）
check('手前で切る', projectSegment(lens(4, 3), [1, 0, 0, 0], [1, 0, 0, 4]), [1, 0, 0, 20, 0, 0])
check('全部が手前なら無し', projectSegment(lens(4, 3), [1, 0, 0, 3], [1, 0, 0, 4]), null)

{
  // w 軸: 初めの向きでは 1 点。傾けると線。(1, 0, 0, t) の目盛りは透視で開く
  const f = ndFrame(lens(4, 3), view(4, 1))
  check('w 軸だけが 1 点', f.axes.map((a) => a.collapsed), [false, false, false, true])
  check('1 点の軸の名前は原点に', f.axes[3].end, [0, 0, 0])
  check('w の平行線の目盛り', [-1, 0, 1].map((t) => projectNd(lens(4, 3), [1, 0, 0, t])![0]), [3 / 4, 1, 3 / 2])
  const g = ndFrame(lens(4, 0, turn(4, 0, 3, 30)), view(4, 1))
  check('xw を 30° 回すと w 軸が見える', g.axes[3].collapsed, false)
  check('回した w 軸の端', g.axes[3].line, [0.5, 0, 0, -0.5, 0, 0])
  check('回した x 軸の端', g.axes[0].line, [-Math.sqrt(3) / 2, 0, 0, Math.sqrt(3) / 2, 0, 0])
}
// 外枠は n 次元の箱: 辺は n 2^(n−1) 本
check('外枠の辺の数', [4, 5, 6].map((n) => ndFrame(lens(n, 0), view(n, 1)).box.length / 6), [32, 80, 192])
check('7 次元からは、はじめの 6 本の箱', [ndFrame(lens(7, 0), view(7, 1)).box.length / 6, ndFrame(lens(7, 0), view(7, 1)).axes.length], [192, 7])
{
  // 4 次元の箱の透視: 手前（w = 1）と奥（w = −1）の 2 つの立方体
  const box = ndFrame(lens(4, 3), view(4, 1)).box
  const xs = [...new Set(box.filter((_, k) => k % 3 === 0).map((v) => +Math.abs(v).toFixed(9)))].sort()
  check('箱は大小 2 つの立方体', xs, [0.75, 1.5])
}
{
  // 格子も同じ変換: 床の格子は、透視でも w = 0 なら 3 次元と同じ。xw の格子は回すまで線に見えない
  const v = { ...view(4, 1), grids: [[0, 1], [0, 3]] as const }
  const f = ndFrame(lens(4, 3), v)
  const xs = f.grids[0].lines.filter((_, k) => k % 3 === 0)
  check('床の格子は動かない', [Math.min(...xs), Math.max(...xs)], [-1, 1])
  const tilted = ndFrame(lens(4, 3, turn(4, 0, 3, 45)), v)
  check('回すと格子も動く', Math.max(...tilted.grids[0].lines.filter((_, k) => k % 3 === 0)) < 1.1 && JSON.stringify(tilted.grids[0]) !== JSON.stringify(f.grids[0]), true)
}
// 全部の軸を同じ長さで
for (const n of [4, 5, 6, 10]) {
  const order = Array.from({ length: n }, (_, k) => k)
  const W = equalAxes(order, n)
  const l = lens(n, 0, W)
  check(`${n} 本の軸の長さ`, order.map((k) => Math.hypot(...projectNd(l, order.map((j) => (j === k ? 1 : 0)))!)), Array(n).fill(Math.sqrt(3 / n)))
  check(`${n} 次元の回転（行列式 1・直交）`, [determinant(W), ...W.map((r) => Math.hypot(...r))], Array(n + 1).fill(1))
  check(`${n} 次元の回転を、計算エンジンの角に直しても同じ`, rotationMatrix(givensAngles(W), n), W)
  check('見えている割合の和は 3', order.reduce((s, k) => s + axisShare(l, k).shown, 0), 3)
}
{
  const s = axisShare(lens(5, 0), 3)
  check('w はちょうど奥行き', [s.shown, s.depth, s.rest], [0, 1, 0])
  check('w₂ は残り', Object.values(axisShare(lens(5, 0), 4)), [0, 0, 1])
}
if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('ndFrame: すべて成功')
