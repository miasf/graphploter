// 座標面の断面（文書 10 の SL12）の、画面側の決まり（並び・箱・保存データ・計算する範囲の切り詰め）
import { clipToDomain, coordPlaneName, coordStateOf, coordStatesOf, startPosition, surfaceDomain, surfaceOrder, withCoordState, withoutCoordState } from './flatCoord.ts'

function check(actual: unknown, expected: unknown) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) {
    throw new Error(`${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
  }
}

// 並び: 縦が固定する座標、横・奥は残りの巡回の順。⇄ で入れ替える
check(surfaceOrder(0, false), [1, 2, 0])
check(surfaceOrder(0, true), [2, 1, 0])
check(surfaceOrder(1, false), [2, 0, 1])
check(surfaceOrder(2, false), [0, 1, 2])
check(surfaceOrder(2, true), [1, 0, 2])

// 箱は座標の範囲を並びの順に（球座標の r 一定・⇄: 横 φ・奥 θ・位置 r）
const r: [number, number][] = [[0, 5], [0, Math.PI], [0, 2 * Math.PI]]
check(surfaceDomain(r, [2, 1, 0]), { xmin: 0, xmax: 2 * Math.PI, ymin: 0, ymax: Math.PI, zmin: 0, zmax: 5 })

// 壊れた・無い保存データは既定に（古い保存データには flatCoordState が無い）
const def = { plane: 0, pos: [0, 0, 0], swap: [false, false, false] }
check(coordStateOf({}), def)
check(coordStateOf({ flatCoord: 3 }), def)
check(coordStateOf({ flatCoord: 3, flatCoordState: { 3: { plane: 7, pos: [1, 'a', NaN], swap: [true, 1] } } }), { plane: 0, pos: [1, 0, 0], swap: [true, false, false] })
check(coordStateOf({ flatCoord: 3, flatCoordState: { 3: { plane: 2, pos: [1, 2, 3], swap: [false, false, true] } } }), { plane: 2, pos: [1, 2, 3], swap: [false, false, true] })
check(coordStateOf({ flatCoord: 3, flatCoordState: 'x' }), def)
check(coordStatesOf(undefined), undefined)
check(coordStatesOf([1]), undefined)
check(coordStatesOf({ a: {}, 2: null }), { 2: def })

// 座標系ごとに覚える: 球（1）で入れ替えても、円柱（2）は入れ替えないまま。消した座標系の状態は除く
const s1 = { flatCoord: 1, flatCoordState: withCoordState({}, 1, { plane: 0, pos: [2, 0, 0], swap: [true, false, false] }) }
check(coordStateOf(s1, 2), def)
check(coordStateOf(s1).swap, [true, false, false])
const s2 = { flatCoord: 2, flatCoordState: withCoordState(s1, 2, { plane: 1, pos: [0, 1, 0], swap: [false, false, false] }) }
check(coordStateOf(s2, 1).pos, [2, 0, 0])
check(Object.keys(withoutCoordState(s2, 1) ?? {}), ['2'])
check(withoutCoordState(s1, 1), undefined)

// 計算する範囲を座標の範囲に収める（重ならなければ null）
const d = { xmin: 0, xmax: 6, ymin: 0, ymax: 3, zmin: 0, zmax: 5 }
check(clipToDomain({ x0: -1, x1: 2, y0: 1, y1: 9 }, d), { x0: 0, x1: 2, y0: 1, y1: 3 })
check(clipToDomain({ x0: 7, x1: 9, y0: 1, y1: 2 }, d), null)

// 位置の初めの値（範囲の中ほど）と、ボタンの名前
check(startPosition([0, 5]), 2.5)
check(coordPlaneName(['r', 'θ', 'φ'], 0), 'r 一定')

// 長さで開く（SL13）: 既定は入（持たない）。切ったときだけ unroll: false を読む・残す
check(coordStateOf({ flatCoord: 3, flatCoordState: { 3: { plane: 0, pos: [1, 2, 3], swap: [false, false, false], unroll: false } } }).unroll, false)
check('unroll' in coordStateOf({ flatCoord: 3, flatCoordState: { 3: { plane: 0, unroll: true } } }), false)
check('unroll' in coordStateOf({ flatCoord: 3, flatCoordState: { 3: { plane: 0, unroll: 'x' } } }), false)

console.log('flatCoord.test.ts: ok')
