// 軸が 11 本から 100 本の空間（manyAxes.ts）。期待値は手計算
import { activeAxes, axisName, bigText, cubeCount, cubeLines, cubeText, depthAxis, equalTurn, findAxis, findPlane, manySettings, parseMany, planeKey, rotationRadians, shownAxes, turnsOf, wideLens, wideSpace, wideWorld } from './manyAxes.ts'
import { axisShare, lensDistance, ndFrame, projectNd } from './ndFrame.ts'
import { enter, observed, parseView, worldMatrix, type NdView } from './ndView.ts'
import { pairs, rotDims } from './params.ts'
import type { Space } from './types.ts'

let failures = 0
const near = (a: unknown, b: unknown): boolean => (typeof a === 'number' && typeof b === 'number' ? Math.abs(a - b) <= 1e-10 * (1 + Math.abs(b)) : Array.isArray(a) && Array.isArray(b) ? a.length === b.length && a.every((v, k) => near(v, b[k])) : a === b)
function check(name: string, got: unknown, want: unknown) {
  if (near(got, want) || JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}
const make = (dims: number, over: Partial<Space> = {}): Space => ({
  dims, axes: [0, 1, 2], slice: Array(dims).fill(0), sliceMin: -3, sliceMax: 3, ranges: Array(dims).fill(null), samples: 24,
  rotation: Array(pairs(rotDims(dims)).length).fill(0), center: Array(rotDims(dims)).fill(0), perspective: 40, ...over,
})
const see = (n: number, over: Partial<NdView> = {}): NdView => ({ v: 1, n, look: 'lens', ...over })
const point = (n: number, at: Record<number, number>) => Array.from({ length: n }, (_, k) => at[k] ?? 0)

// 名前
check('名前', [axisName(0), axisName(9), axisName(99)], ['x₁', 'x₁₀', 'x₁₀₀'])
check('軸を探す', ['x100', 'x_{100}', 'x₁₀₀', '100', 'w97', 'w₉₇', 'x', 'z', 'w', 'w1', 'w2', ' X_12 '].map((t) => findAxis(t, 100)), [99, 99, 99, 99, 99, 99, 0, 2, 3, 3, 4, 11])
check('無い軸', ['', 'x0', 'x101', 'w98', 'w0', 'q3', 'x1.5', '-1'].map((t) => findAxis(t, 100)), Array(8).fill(null))
check('12 次元には 13 本目が無い', [findAxis('x12', 12), findAxis('x13', 12)], [11, null])
check('平面を探す', ['x1 x100', '100, 1', 'xw97', 'x₁x₁₀₀', 'yz', 'x_{3} x_{7}'].map((t) => findPlane(t, 100)), ['0.99', '0.99', '0.99', '0.99', '1.2', '2.6'])
check('平面でない', ['x1', 'x1 x1', 'x1 x2 x3', 'x1 x101', ''].map((t) => findPlane(t, 100)), Array(5).fill(null))

// 100 番目の座標だけを奥行きにした倍率: 強さ 40%・半幅 3 → 距離 9.375。x₁₀₀ = 3 で 25/17 倍、−3 で 25/33 倍
{
  const s = make(3)
  const v = see(100, { many: { depth: 99 } })
  const l = wideLens(s, v, lensDistance(40, 3))
  check('奥行きは x₁₀₀', [l.depth, l.axes, l.world.length], [99, [0, 1, 2], 100])
  check('倍率', [3, -3, 0].map((h) => projectNd(l, point(100, { 0: 1, 1: 2, 2: -1, 99: h }))), [[25 / 17, 50 / 17, -25 / 17], [25 / 33, 50 / 33, -25 / 33], [1, 2, -1]])
  check('ほかの隠れた座標は倍率を変えない', projectNd(l, point(100, { 0: 1, 3: 100, 57: -40, 99: 3 })), [25 / 17, 0, 0])
  check('作る行は 4 つだけ', l.world.filter((r) => r.length > 0).length, 4)
}
// 世界の回転: x₁x₁₀₀ を θ 回すと、x₁₀₀ の軸は画面の横に −sin θ・奥行きに cos θ
{
  const s = make(3)
  const v = see(100, { turn: { '0.99': 30 }, many: { depth: 99 } })
  const l = wideLens(s, v, 0)
  check('x₁₀₀ の軸の向き', projectNd(l, point(100, { 99: 2 })), [-1, 0, 0])
  check('軸の内訳', Object.values(axisShare(l, 99)), [1 / 4, Math.sqrt(3) / 2, 0])
  check('描く軸', activeAxes(s, v), [0, 1, 2, 99])
  check('回した平面の軸も描く', activeAxes(s, see(100, { turn: { '5.40': 10, '0.99': 30, '1.2': 0 } })), [0, 1, 2, 3, 99, 5, 40])
}
// 必要な行だけの掛け算は、全部の行列（10 次元までの道）と同じ
{
  const turn = { '0.3': 40, '1.7': -25, '3.7': 70, '2.9': 15, '0.1': 5 }
  for (const axes of [[0, 1, 2], [4, 0, 7]] as [number, number, number][]) {
    const full = worldMatrix({ axes }, see(10, { turn }), 10)
    const l = wideLens({ axes }, see(12, { turn, many: { depth: 3 } }), 0)
    for (const k of [...axes, 3]) check(`行 ${k}`, l.world[k].slice(0, 10), full[k])
  }
}
// 画面の 3 本が x, y, z でない
{
  const s = make(6, { axes: [0, 3, 1], slice: [0, 0, 0.5, 0, 0, -1] })
  const v = see(100, { many: { axes: [99, 4, 11], at: { 50: 0.25, 2: 9 } } })
  check('画面の軸', [shownAxes(s, v), depthAxis(s, v), shownAxes(s, see(100)), depthAxis(s, see(100))], [[99, 4, 11], 0, [0, 3, 1], 2])
  check('画面に出した軸は奥行きにしない', depthAxis(s, see(100, { many: { axes: [99, 4, 11], depth: 99 } })), 0)
  const w = wideSpace(s, v)
  check('断面の値は、6 次元までは式の空間のもの', [w.slice[2], w.slice[5], w.slice[50], w.slice.length], [0.5, -1, 0.25, 100])
  check('像', projectNd(wideLens(s, v, 0), point(100, { 99: 1, 4: 2, 11: 3, 0: 7 })), [1, 2, 3])
}
// 計算に渡す空間: 回転は 0 でない組だけ。式の空間は書き換えない
{
  const rotation = Array(15).fill(0)
  rotation[2] = 30 // (0, 3)
  rotation[14] = -10 // (4, 5)
  const s = make(6, { rotation, center: [1, 0, 0, 0, 0, 2] })
  const before = JSON.stringify(s)
  const w = observed(s, see(100))
  check('使う組だけ', w.rotation, [0, 3, 30, 4, 5, -10])
  check('長さ', [w.dims, w.slice.length, w.ranges.length, w.center.length, w.center[5]], [100, 100, 100, 100, 2])
  check('ラジアンに直すのは角だけ', rotationRadians(100, w.rotation), [0, 3, Math.PI / 6, 4, 5, -Math.PI / 18])
  check('10 次元までは今まで通り', rotationRadians(3, [180, 90]), [Math.PI, Math.PI / 2])
  check('式の空間はそのまま', JSON.stringify(s), before)
  check('3 次元の空間の xw の回転も使う', wideSpace(make(3, { rotation: [0, 0, 20, 0, 0, 0, 0, 0, 0, 0] }), see(12)).rotation, [0, 3, 20])
}
{
  const l = wideLens(make(3), see(100, { many: { depth: 99 } }), 5)
  const w = wideWorld(l, { 0: [-1, 1], 99: [-2, 2] })
  check('エンジンに渡す行', [w.rows, w.turn.length, w.turn[0], w.turn[399], w.lo[99], w.hi[0], w.hi[50]], [[0, 1, 2, 99], 400, 1, 1, -2, 1, Infinity])
  check('画面に固定なら箱なし', wideWorld(l, null).lo.length, 0)
}
// 色・影の指定
check('指定なし', [manySettings(undefined, 3), manySettings(see(5, { many: { color: 1 } }), 3), manySettings(see(12), 3)], [[], [], []])
check('色と影', manySettings(see(100, { many: { color: 99, quadric: 'shadow' } }), 2.5), ['hiddenColor=true', 'hiddenColorAxis=99', 'hiddenColorHalf=2.5', 'quadricShadow=true'])

// 等長: 描いている軸の、画面での長さが同じ
{
  const s = make(3)
  for (const many of [{ depth: 99 }, { axes: [20, 0, 99] as [number, number, number], depth: 7 }]) {
    const v = see(100, { many })
    const seen = activeAxes(s, v)
    const l = wideLens(s, { ...v, turn: equalTurn(s, v) }, 0)
    check('等長', seen.map((k) => axisShare(l, k).shown), seen.map(() => 3 / 4))
  }
}
// 超立方体: 頂点 2ⁿ・辺 n 2ⁿ⁻¹
check('個数', [3, 4, 12].map((n) => [Number(cubeCount(n).vertices), Number(cubeCount(n).edges)]), [[8, 12], [16, 32], [4096, 24576]])
check('100 次元の頂点', String(cubeCount(100).vertices), '1267650600228229401496703205376')
check('大きい数', [bigText(24576n), bigText(2n ** 100n), bigText(99999999999n)], ['24,576', '約 1.27×10³⁰', '約 1.00×10¹¹'])
{
  const s = make(3)
  const ranges = Object.fromEntries(Array.from({ length: 100 }, (_, k) => [k, [-1, 1] as const]))
  const v = see(100, { many: { depth: 99 } })
  const flat = wideLens(s, v, 0)
  // 回していなければ、画面に見える辺は 3 本だけ
  check('1 頂点の辺', cubeLines(flat, s, v, ranges), [-1, -1, -1, 1, -1, -1, -1, -1, -1, -1, 1, -1, -1, -1, -1, -1, -1, 1])
  const part = { ...v, many: { ...v.many, cube: 'part' as const } }
  check('4 本の軸の部分: 奥行きの 8 辺は、透視なしでは点', [cubeLines(flat, s, part, ranges).length / 6, cubeLines(wideLens(s, part, 3), s, part, ranges).length / 6], [24, 32])
  check('文', /2¹⁰⁰ = 約 1\.27×10³⁰ 個・辺 100·2⁹⁹ = 約 6\.34×10³¹ 本.*頂点 101 個・辺 100 本（辺の 約 1\.6×10⁻³⁰）/.test(cubeText(s, v)), true)
  check('12 次元の割合', /辺 32 本（辺の 0\.13%）/.test(cubeText(s, see(12, { many: { cube: 'part' } }))), true)
}
// 100 本の軸でも、枠を作る時間は短い（指数個の配列を作っていれば終わらない）
{
  const s = make(3)
  const v = see(100, { turn: { '0.99': 20, '1.50': 10 }, many: { depth: 99 } })
  const ranges = Object.fromEntries(Array.from({ length: 100 }, (_, k) => [k, [-3, 3] as const]))
  const l = wideLens(s, v, 9)
  const f = ndFrame(l, { observed: activeAxes(s, v), ranges, names: axisName, grids: [[0, 1]] })
  check('描く軸は 5 本', f.axes.map((a) => a.k), [0, 1, 2, 99, 50])
}
// 保存データ
check('10 次元までは同じ', [parseView({ v: 1, n: 10, turn: { '0.9': 5, '0.10': 7 }, many: { depth: 5 } }), JSON.stringify(enter(5, see(4, { turn: { '0.3': 1 } })))], [{ v: 1, n: 10, look: 'lens', turn: { '0.9': 5 } }, '{"v":1,"n":5,"look":"lens","turn":{"0.3":1}}'])
check('100 次元の往復', (() => { const v = see(100, { turn: { '0.99': 12, '4.57': -3 }, many: { axes: [1, 99, 3], depth: 7, color: 98, at: { 50: 0.5 }, cube: 'part', part: [0, 1, 2, 60], quadric: 'shadow' } }); return JSON.stringify(parseView(JSON.parse(JSON.stringify(v)))) === JSON.stringify(v) })(), true)
check('壊れた項目だけ外す', parseMany({ axes: [0, 0, 1], depth: 100, color: 1.5, at: { 3: 'a', 120: 1, 7: 0 }, cube: 'x', part: [1, 2, 3], quadric: 1 }, 100), undefined)
check('平面の鍵', [planeKey('0.99', 100), planeKey('99.0', 100), planeKey('0.100', 100), planeKey('0.99', 10), planeKey('3.0', 5)], [true, false, false, false, true])
check('次元を下げたら、外の軸の指定は外す', enter(12, see(100, { many: { depth: 99, color: 5 } })).many, { color: 5 })
check('回した角は組の順', turnsOf(see(100, { turn: { '10.11': 1, '2.30': 2, '2.4': 3 } })).map((t) => t[2]), [3, 2, 1])
if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('manyAxes: すべて成功')
