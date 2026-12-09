// 座標面の断面（文書 10 の SL12）の、画面側の決まり（並び・箱・保存データ・計算する範囲の切り詰め）
import { clipToDomain, coordPlaneName, coordStateOf, coordStatesOf, startPosition, surfaceDomain, surfaceFlip, surfaceOrder, withCoordState, withoutCoordState } from './flatCoord.ts'
import { COORD_PRESETS } from './coords.ts'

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

// 上下の反転（2026-12-09 の決定 (11)。球の上の地図の北極 θ = 0 を上に）: 球座標の θ を奥に置いたときだけ
{
  const sphere = { map: [...COORD_PRESETS.sphere.map] as [string, string, string] }
  check(surfaceFlip(sphere, surfaceOrder(0, true)), true) // r 一定・⇄（横 φ・奥 θ）: サンプル「球の上の地図」
  check(surfaceFlip(sphere, surfaceOrder(0, false)), false) // r 一定（横 θ・奥 φ）: θ は横
  check(surfaceFlip(sphere, surfaceOrder(2, false)), true) // φ 一定（横 r・奥 θ）
  check(surfaceFlip(sphere, surfaceOrder(2, true)), false) // φ 一定・⇄（横 θ・奥 r）
  check(surfaceFlip(sphere, surfaceOrder(1, false)), false) // θ 一定（横 φ・奥 r）
  check(surfaceFlip(sphere, surfaceOrder(1, true)), false)
  // 空白の違いは同じ式
  check(surfaceFlip({ map: ['r \\sin\\theta \\cos\\varphi', 'r\\sin\\theta\\sin\\varphi', ' r\\cos\\theta'] }, [2, 1, 0]), true)
  // 式を書き換えた球座標（緯度の θ: z = r sin θ）・ほかの座標系は反転しない
  check(surfaceFlip({ map: [sphere.map[0], sphere.map[1], 'r\\sin\\theta'] }, [2, 1, 0]), false)
  for (const preset of ['cylinder', 'prolate', 'oblate', 'parabolic', 'toroidal', 'custom'] as const) {
    const map = [...COORD_PRESETS[preset].map] as [string, string, string]
    for (const k of [0, 1, 2] as const) for (const sw of [false, true]) check(surfaceFlip({ map }, surfaceOrder(k, sw)), false)
  }
}

console.log('flatCoord.test.ts: ok')
