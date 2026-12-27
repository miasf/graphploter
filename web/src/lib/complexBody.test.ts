// 複素のグラフの札を、本体と同じ向きで描く（complexBody.ts）。期待値は手計算。実行: npm test -- complexBody
import { bodyPoint, bodyScale, bodyView, onScreen, seenRect, turnedNorm, type BodyPose } from './complexBody.ts'
import { turn4, type Vec4 } from './complexSurface.ts'
import { rotationMatrix } from './flatTilt.ts'
import { projectNd } from './ndFrame.ts'
import { enter } from './ndView.ts'
import { pairs } from './params.ts'
import type { Turn4 } from './complexRow.ts'

let bad = 0
const check = (name: string, ok: boolean, got?: unknown) => { if (!ok) { bad++; console.error('不合格:', name, JSON.stringify(got)) } }
const near = (a: ArrayLike<number> | null, b: ArrayLike<number> | null, e = 1e-12) => (!a || !b ? a === b : a.length === b.length && Array.from(a).every((v, k) => Math.abs(v - b[k]) < e))

const wide = Object.fromEntries([0, 1, 2, 3, 4].map((k) => [k, [-50, 50] as const]))
const none = { rotation: Array(10).fill(0), center: Array(5).fill(0) }
const pose = (turn: Record<string, number>, distance = 0, axes: [number, number, number] = [0, 1, 2], row = none): BodyPose =>
  bodyView({ axes }, { ...enter(4), turn }, { size: 5, distance, ranges: wide, row })

type C = [number, number]
/** グラフの点 (z, f(z)) */
const graph = {
  'z²': ([x, y]: C): Vec4 => [x, y, x * x - y * y, 2 * x * y],
  'e^z': ([x, y]: C): Vec4 => [x, y, Math.exp(x) * Math.cos(y), Math.exp(x) * Math.sin(y)],
  '√z': ([x, y]: C): Vec4 => {
    const [r, a] = [Math.sqrt(Math.hypot(x, y)), Math.atan2(y, x) / 2]
    return [x, y, r * Math.cos(a), r * Math.sin(a)]
  },
}
// ---- 頂点の像（手計算） ----
// z = 1 + i → z² = 2i: (1, 1, 0, 2)
const sq = graph['z²']([1, 1])
check('z² の頂点', near(sq, [1, 1, 0, 2]))
check('回さなければ、虚部を落とした (1, 1, 0)', near(bodyPoint(pose({}), sq), [1, 1, 0]))
check('xw 90°: 横は −Im f = −2・奥行きは Re z = 1', near(bodyPoint(pose({ '0.3': 90 }), sq), [-2, 1, 0]))
check('距離 4 の透視: 4/3 倍', near(bodyPoint(pose({ '0.3': 90 }, 4), sq), [-8 / 3, 4 / 3, 0]))
check('zw 90°: 縦は −Im f', near(bodyPoint(pose({ '2.3': 90 }), sq), [1, 1, -2]))
// z = iπ/2 → e^z = i
const ex = graph['e^z']([0, Math.PI / 2])
check('e^z の頂点', near(ex, [0, Math.PI / 2, 0, 1]) && near(bodyPoint(pose({ '1.3': 90 }), ex), [0, -1, 0]))
// z = −1 → √z = i。z = 2i → 1 + i
check('√z の頂点', near(bodyPoint(pose({ '0.3': -90 }), graph['√z']([-1, 0])), [1, 0, 0]) && near(bodyPoint(pose({}), graph['√z']([0, 2])), [0, 2, 1]))
check('画面の軸が w・y・x（Im f を横に）', near(bodyPoint(pose({}, 0, [3, 1, 0]), sq), [2, 1, 1]))
// 行の回転 xy 90° を x = 1 のまわりに → (2, 0, 0, 0) は (1, 1, 0, 0)。その後の世界の xw 90° で (0, 1, 0)（core/tests/nd_view.rs と同じ点）
check('行の回転の中心がずれていても、世界の回転はその後', near(bodyPoint(pose({ '0.3': 90 }, 0, [0, 1, 2], { rotation: [90, ...Array(9).fill(0)], center: [1, 0, 0, 0, 0] }), [2, 0, 0, 0]), [0, 1, 0]))

// ---- 本体と同じ変換・同じ形 ----
const world = { '0.1': 25, '0.3': 35, '1.2': -40, '1.3': 70, '2.3': -110 }
const W = rotationMatrix(pairs(5).map(([i, j]) => (((world as Record<string, number>)[`${i}.${j}`] ?? 0) * Math.PI) / 180), 5)
const b = pose(world, 9)
const spots: C[] = [[1, 1], [-1, 0.5], [0.25, -2], [-2, -1], [0, 1.5], [1.5, 0]]
for (const [name, f] of Object.entries(graph)) {
  for (const z of spots) {
    const p = f(z)
    check(`${name}: 本体の点と同じ`, near(bodyPoint(b, p), projectNd({ world: W, axes: [0, 1, 2], depth: 3, distance: 9 }, [...p, 0])))
    // 回しても、原点からの距離 √(|z|² + |f(z)|²) は同じ
    check(`${name}: ノルム`, Math.abs(turnedNorm(b, p) - Math.sqrt(z[0] ** 2 + z[1] ** 2 + p[2] ** 2 + p[3] ** 2)) < 1e-12)
  }
  // 札の画面では、どの向きにも同じ倍率: 2 点の間の長さの比が本体と同じ
  const look = { right: [0.6, 0.8, 0], up: [-0.48, 0.36, 0.8], back: [0.64, -0.48, 0.6] }
  const [p, q, r] = spots.map((z) => bodyPoint(b, f(z))!)
  const [P, Q, R] = [p, q, r].map((y) => onScreen(y, look, 30))
  const long = (u: readonly number[], v: readonly number[]) => Math.hypot(u[0] - v[0], u[1] - v[1], u[2] - v[2])
  check(`${name}: どの向きも同じ縮尺`, Math.abs(long(P, Q) - 30 * long(p, q)) < 1e-9 && Math.abs(long(Q, R) - 30 * long(q, r)) < 1e-9)
}
// ---- 札の回す面と、本体の世界の回転の対応（README の表）: 札の α° = 世界の −α° ----
const SAME: Record<Turn4['plane'], string[]> = { uv: ['2.3'], xu: ['0.2'], yv: ['1.3'], xv: ['0.3'], yu: ['1.2'], both: ['0.2', '1.3'] }
for (const plane of Object.keys(SAME) as Turn4['plane'][]) for (const a of [30, 90, 217]) for (const f of Object.values(graph)) {
  const p = f([0.7, -1.2])
  check(`札の ${plane} ${a}°`, near(turn4(p, plane, a).slice(0, 3), bodyPoint(pose(Object.fromEntries(SAME[plane].map((k) => [k, -a]))), p)))
}
check('札の uv 90° と、本体の zw 90° は、縦が反対', near(turn4(sq, 'uv', 90).slice(0, 3), [1, 1, 2]) && near(bodyPoint(pose({ '2.3': 90 }), sq), [1, 1, -2]))

// ---- 範囲と縮尺 ----
const tight: BodyPose = { ...pose({ '0.3': 90 }), ranges: { 0: [-3, 3], 1: [-3, 3], 2: [-3, 3], 3: [-1.5, 1.5] } }
check('世界と一緒に回る箱: Im f = 2 は範囲の外', bodyPoint(tight, sq) === null)
check('画面に固定の箱: 像 (−2, 1, 0) が横の範囲 ±3 の中', near(bodyPoint({ ...tight, fixed: true }, sq), [-2, 1, 0]) && bodyPoint({ ...tight, ranges: { ...tight.ranges, 0: [-1, 1] }, fixed: true }, sq) === null)
check('視点の後ろは描かない', bodyPoint(pose({}, 1.5), sq) === null)
// 範囲 ±3・±3・±3・±1.5 の箱の角までの長さは √29.25。箱を回しても、札の縮尺は変わらない
check('縮尺は向きで変わらない', Math.abs(bodyScale(tight, 200, 100) - bodyScale({ ...tight, lens: b.lens }, 200, 100)) < 1e-12 && bodyScale(tight, 200, 100) > 0)
{
  // z² を |z² の成分| ≤ 4・|x|, |y| ≤ 10 の範囲で: 1 刻みの標本で入るのは |x| ≤ 2（z = ±2）・|y| ≤ 2 まで。1 マスの余りで ±3
  const n = 20
  const grid = Array.from({ length: (n + 1) ** 2 }, (_, k) => graph['z²']([(k % (n + 1)) - 10, Math.floor(k / (n + 1)) - 10]))
  const box: BodyPose = { ...pose({ '0.3': 20 }), ranges: { 0: [-10, 10], 1: [-10, 10], 2: [-4, 4], 3: [-4, 4] } }
  check('見える所だけ', near(seenRect(box, [-10, 10, -10, 10], n, grid), [-3, 3, -3, 3]), seenRect(box, [-10, 10, -10, 10], n, grid))
  check('どこも入らなければ、そのまま', near(seenRect(box, [5, 6, 5, 6], 1, [graph['z²']([5, 5]), null]), [5, 6, 5, 6]))
}
if (bad) throw new Error(`${bad} 件失敗`)
console.log('complexBody: すべて成功')
