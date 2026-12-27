import { rotationMatrix } from './flatTilt.ts'
import { lensDistance, ndFrame, projectNd, type NdLens } from './ndFrame.ts'
import { bounce, changedEdges, chooseAxes, clusters, EDGES, figure, frameHalf, num, pickAt, planeName, sixLens, sixPlanes, turnOf, vertexPoint, viewFrom, type Figure, type Picked, type Plane } from './ndSix.ts'
import { enter, observedAxes, worldMatrix } from './ndView.ts'
import { coordName, pairs } from './params.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  const near = (a: unknown, b: unknown): boolean => (typeof a === 'number' && typeof b === 'number' ? Math.abs(a - b) <= 1e-10 * (1 + Math.abs(b)) : Array.isArray(a) && Array.isArray(b) ? a.length === b.length && a.every((v, k) => near(v, b[k])) : a === b)
  if (!near(got, want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const deg = Math.PI / 180
const r9 = (v: number) => +v.toFixed(9)
/** 本体の見方（世界の回転なし）。視点までの距離は、基準の半幅 half に対する強さから */
const main = (strength: number, half = 1, axes: [number, number, number] = [0, 1, 2], depth = 3, size = 5): NdLens => ({ world: rotationMatrix([], size), axes, depth, distance: lensDistance(strength, half) })
const xyzw = [0, 1, 2, 3]
const fig = (strength: number, plane: Plane, angle: number, four = xyzw, l = main(strength)) => figure(sixLens(l, 1, plane, angle), four)
/** b 番目の軸の向きの 8 本の辺の、長さの割合（同じものは 1 つにまとめる） */
const ratios = (f: Figure, b: number) => [...new Set(EDGES.flatMap((e, k) => (e.axis === b ? [r9(f.edges[k].ratio ?? NaN)] : [])))].sort((p, q) => p - q)
/** 4 つの符号 → 頂点の番号 */
const at = (...s: number[]) => s.reduce((c, v, b) => c + (v > 0 ? 1 << b : 0), 0)

// 6 組と名前
check('面の並び', sixPlanes(xyzw).map(planeName), ['xy', 'xz', 'yz', 'xw', 'yw', 'zw'])
check('画面が x・w・y なら、後ろの 3 組が z を含む', sixPlanes([0, 3, 1, 2]).map(planeName), ['xw', 'xy', 'yw', 'xz', 'zw', 'yz'])
check('5 次元で x・y・z・w₂', sixPlanes([0, 1, 2, 4]).map(planeName), ['xy', 'xz', 'yz', 'xw₂', 'yw₂', 'zw₂'])
check('頂点 16・辺 32', [fig(0, [0, 1], 0).vertices.length, EDGES.length, new Set(EDGES.map((e) => `${e.a}-${e.b}`)).size], [16, 32, 32])
check('頂点の座標', vertexPoint([0, 1, 2, 4], 5, at(1, -1, 1, -1)), [1, -1, 1, 0, -1])
check('軸の順が x・w・y・z のとき', vertexPoint([0, 3, 1, 2], 5, at(1, -1, 1, 1)), [1, 1, 1, -1, 0])

// θ = 0・透視なし: 8 点に 2 つずつ
for (const p of sixPlanes(xyzw)) {
  const f = fig(0, p, 0)
  const c = clusters(f)
  check(`${planeName(p)} 0° 透視なし: 8 点に 2 つずつ`, [c.length, ...c.map((g) => g.length)], [8, ...Array(8).fill(2)])
  check(`${planeName(p)} 0°: x・y・z の辺は 1、w の辺は 0`, [0, 1, 2, 3].map((b) => ratios(f, b)), [[1], [1], [1], [0]])
}
check('重なるのは w だけが違う 2 つ', clusters(fig(0, [0, 3], 0))[0], [0, 8])
{
  // θ = 0・40%: 大小 2 つの立方体（倍率 25/17 と 25/33）
  const f = fig(40, [0, 3], 0)
  check('透視: 16 点', clusters(f).length, 16)
  check('大小 2 つの立方体', [...new Set(f.vertices.flatMap((v) => v.at!.map((x) => r9(Math.abs(x)))))].sort(), [r9(25 / 33), r9(25 / 17)])
  const [near, far] = [f.vertices[at(1, 1, 1, 1)], f.vertices[at(1, 1, 1, -1)]]
  check('倍率と奥行き', [near.depth, near.factor, far.depth, far.factor], [1, 25 / 17, -1, 25 / 33])
  // w の辺: 25/17 (1,1,1) と 25/33 (1,1,1) の間 = √3 · 400/561、元の 2 に対して √3 · 200/561
  check('辺の割合', [ratios(f, 0), ratios(f, 3)], [[r9(25 / 33), r9(25 / 17)], [r9((Math.sqrt(3) * 200) / 561)]])
}
// 隠れた軸が混ざらない面は、透視があっても、どの角でも長さが変わらない
for (const s of [0, 40]) for (const p of sixPlanes(xyzw).slice(0, 3)) for (const a of [1, 30, 45, 90]) check(`${planeName(p)} ${a}° ${s}%: 変わらない`, Object.values(changedEdges(fig(s, p, a), fig(s, p, 0))), [0, 0])
// xw を θ: x' = x cos θ − w sin θ。透視なしでは x の辺は cos θ、w の辺は sin θ、y・z の辺は 1
check('xw 30°', [0, 1, 2, 3].map((b) => ratios(fig(0, [0, 3], 30), b)), [[r9(Math.sqrt(3) / 2)], [1], [1], [0.5]])
check('yw 30°', [0, 1, 2, 3].map((b) => ratios(fig(0, [1, 3], 30), b)), [[1], [r9(Math.sqrt(3) / 2)], [1], [0.5]])
check('xw 30°: x と w の 16 本が変わる', Object.values(changedEdges(fig(0, [0, 3], 30), fig(0, [0, 3], 0))), [16, 0])
check('xw 45°: x′ は −√2・0・√2 の 3 通りで 12 点', clusters(fig(0, [0, 3], 45)).length, 12)
check('xw 90°: 8 点に戻る。1 点に縮むのは x の辺', [clusters(fig(0, [0, 3], 90)).length, ratios(fig(0, [0, 3], 90), 0), ratios(fig(0, [0, 3], 90), 3)], [8, [0], [1]])
{
  // (1,1,1,−1) を xw で 90°: x′ = −w = 1、奥行き = x = 1
  const v = fig(40, [0, 3], 90).vertices[at(1, 1, 1, -1)]
  check('xw 90° の頂点', [v.at, v.depth, v.factor], [[25 / 17, 25 / 17, 25 / 17], 1, 25 / 17])
}
{
  // 画面の 3 本が x・w・y（奥行き z）
  const four = observedAxes({ axes: [0, 3, 1] }, 4)
  const l = main(0, 1, [0, 3, 1], 2)
  check('4 本の順', four, [0, 3, 1, 2])
  check('xw は回るだけ', changedEdges(fig(0, [0, 3], 30, four, l), fig(0, [0, 3], 0, four, l)).changed, 0)
  check('xz は x の辺が縮み、z の辺が見える', [0, 1, 2, 3].map((b) => ratios(fig(0, [0, 2], 30, four, l), b)), [[r9(Math.sqrt(3) / 2)], [1], [1], [0.5]])
  check('像の並びは画面の x・w・y', fig(0, [0, 3], 0, four, l).vertices[at(1, -1, 1, 1)].at, [1, -1, 1])
}
{
  // 5 次元: 4 本を選ぶ。奥行きは本体と同じ w のまま
  const seen = [0, 1, 2, 3, 4]
  check('選びが無ければ、はじめの 4 本', chooseAxes(seen, []), [0, 1, 2, 3])
  check('見ている順にそろえる', chooseAxes(seen, [4, 2, 0, 1]), [0, 1, 2, 4])
  check('見ていない軸・重なりは補う', [chooseAxes(seen, [0, 1, 2, 7]), chooseAxes(seen, [4, 4, 1, 1])], [[0, 1, 2, 3], [0, 1, 2, 4]])
  const four = [0, 1, 2, 4]
  const f = fig(40, [0, 1], 0, four)
  check('w₂ は奥行きでないので、透視でも 8 点・倍率 1', [clusters(f).length, f.vertices[15].factor, f.vertices[15].depth], [8, 1, 0])
  check('xw₂ 30°', [0, 3].map((b) => ratios(fig(40, [0, 4], 30, four), b)), [[r9(Math.sqrt(3) / 2)], [0.5]])
  // z を外すと、z = 0 の平らな正方形に 4 つずつ重なる
  check('x・y・w・w₂ は 4 点に 4 つずつ', clusters(fig(0, [0, 1], 0, [0, 1, 3, 4])).map((g) => g.length), [4, 4, 4, 4])
}
{
  // 透視 100%（D = 1.25）: xw 45° で x = w = 1 の 4 頂点は奥行き √2 > D で、写せない
  const f = fig(100, [0, 3], 45)
  const v = f.vertices[at(1, 1, 1, 1)]
  check('視点の後ろの頂点', [v.at, v.factor, v.depth], [null, null, Math.SQRT2])
  check('その辺の長さは出さない', f.edges[EDGES.findIndex((e) => e.a === at(-1, 1, 1, 1) && e.axis === 0)].ratio, null)
  check('比べられない辺: 4 頂点 × 4 本 − その間の 4 本 = 12', changedEdges(f, fig(100, [0, 3], 0)).unknown, 12)
}
{
  // 本体に写す: 世界の回転が小図と同じ行列になり、基準の半幅が B の本体の箱は、小図のちょうど B 倍
  const space = { axes: [0, 1, 2] as [number, number, number] }
  for (const p of sixPlanes(xyzw)) check(`${planeName(p)} を写すと同じ世界`, worldMatrix(space, { ...enter(4), turn: turnOf(p, 30) }, 5), sixLens(main(40), 1, p, 30).world)
  check('0° は、回転なし', Object.keys(turnOf([0, 3], 0)).length, 0)
  const l = main(40, 5)
  const small = sixLens(l, 5, [0, 3], 30)
  const big = { ...l, world: small.world }
  check('本体の箱と相似', [0, 5, 9, 15].map((c) => projectNd(big, vertexPoint(xyzw, 5, c).map((v) => 5 * v))!.map((v) => v / 5)), [0, 5, 9, 15].map((c) => projectNd(small, vertexPoint(xyzw, 5, c))))
  const box = ndFrame(big, { observed: xyzw, ranges: Object.fromEntries(xyzw.map((k) => [k, [-5, 5] as const])), names: coordName, grids: [] }).box
  check('外枠の線の数も同じ', box.length / 6, 32)
  // 中心 (1,0,0,0) で xw を 90° 回した行の点 (2,0,0,0) → (1,0,0,1)。その後に世界を xw 90°: x′ = −w = −1、奥行き x = 1
  const own = rotationMatrix(pairs(5).map(([i, j]) => (i === 0 && j === 3 ? 90 * deg : 0)), 5)
  const center = [1, 0, 0, 0, 0]
  const moved = own.map((r, i) => center[i] + r.reduce((s, v, j) => s + v * ([2, 0, 0, 0, 0][j] - center[j]), 0))
  check('行の回転（中心がずれた）の後に世界', [moved, projectNd(sixLens(main(0), 1, [0, 3], 90), moved), projectNd(sixLens(main(40), 1, [0, 3], 90), moved)], [[1, 0, 0, 1, 0], [-1, 0, 0], [-25 / 17, 0, 0]])
}
check('往復', [bounce(80, 1, 5), bounce(80, 1, 20), bounce(10, -1, 30), bounce(0, -1, 10), bounce(90, 1, 0)], [[85, 1], [80, -1], [20, 1], [10, 1], [90, 1]])
check('正面（右 x・上 z）', viewFrom([1, 2, 3], -90, 0), [1, 3])
check('真上（右 x・上 y）', viewFrom([1, 2, 3], -90, 90), [1, 2])
{
  // 正面からは x = z = 1 の 4 頂点が (100, 100) に重なる。押すたびに次へ
  const f = fig(0, [0, 1], 0)
  const flat = (p: readonly number[]) => viewFrom(p, -90, 0).map((v) => 100 * v) as [number, number]
  const hits: string[] = []
  let now: Picked | null = null
  for (let k = 0; k < 5; k++) {
    now = pickAt(f, flat, 100, 98, now)
    hits.push(`${now?.kind}${now?.k}`)
  }
  check('重なった頂点を順に', hits, [5, 7, 13, 15, 5].map((k) => `vertex${k}`))
  const e = pickAt(f, flat, 0, 103, null)
  check('辺の真ん中は x の辺', [e?.kind, e && EDGES[e.k].axis], ['edge', 0])
  check('何も無い所', pickAt(f, flat, 0, 0, null), null)
}
// 枠: 透視なしで一番遠いのは、xw 45° の (√2, 1, 1) で 2。強い透視では上限
check('枠', [frameHalf(main(0), 1, xyzw), frameHalf(main(80), 1, xyzw)], [2, 5])
check('数の書き方', ['−1', '0', '1.414', '0.5'].join(), [num(-1), num(-1e-15), num(Math.SQRT2), num(0.5)].join())

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('ndSix: すべて成功')
