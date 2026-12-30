// 射影の奥行きの向き（ndMix.ts）: 手計算の像と比べる
import { depthText, isMixed, mixRow, mixWorld, savedMix } from './ndMix.ts'
import { projectNd, type NdLens } from './ndFrame.ts'
import { placement, placePoint } from './ndPlace.ts'
import { stagesOf } from './ndStages.ts'
import { wideLens } from './manyAxes.ts'
import { enter, lensMatrix, observedAxes, parseView, worldMatrix, type NdView } from './ndView.ts'

let failures = 0
const same = (a: unknown, b: unknown): boolean =>
  typeof a === 'number' && typeof b === 'number' ? Math.abs(a - b) < 1e-9 : Array.isArray(a) && Array.isArray(b) ? a.length === b.length && a.every((v, k) => same(v, b[k])) : JSON.stringify(a) === JSON.stringify(b)
function check(name: string, got: unknown, want: unknown) {
  if (same(got, want)) return
  failures++
  console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}
const space = { axes: [0, 1, 2] as [number, number, number] }
const names = (k: number) => ['x', 'y', 'z', 'w', 'w₂', 'w₃'][k]
const lens = (view: NdView, distance: number, size = view.n): NdLens => ({ world: lensMatrix(space, view, size), axes: space.axes, depth: observedAxes(space, view.n, view.depth)[3], distance })
const mixed = (n: number, at: Record<string, number>, more: Partial<NdView> = {}): NdView => ({ ...enter(n), ...more, mix: { at } })

// 5 次元、D = 4、点 (1, 2, 3, 1, 2)。奥行き w なら倍率 1/(1 − 1/4) = 4/3
const p = [1, 2, 3, 1, 2]
check('混ぜない', projectNd(lens(enter(5), 4), p), [4 / 3, 8 / 3, 4])
// 90° なら奥行きは w₂ = 2: 倍率 1/(1 − 2/4) = 2
check('90° は w₂ だけ', projectNd(lens(mixed(5, { 4: 90 }), 4), p), [2, 4, 6])
// 30°: d = (√3/2)·1 + (1/2)·2 = 1.8660…
check('30°', projectNd(lens(mixed(5, { 4: 30 }), 4), p), [1, 2, 3].map((v) => v / (1 - (Math.sqrt(3) / 2 + 1) / 4)))
// −90°: d = −2: 倍率 1/(1 + 1/2) = 2/3
check('−90°', projectNd(lens(mixed(5, { 4: -90 }), 4), p), [2 / 3, 4 / 3, 2])
// 180°: d = −1: 倍率 4/5
check('180°', projectNd(lens(mixed(5, { 4: 180 }), 4), p), [0.8, 1.6, 2.4])
// 透視なしなら、向きを変えても像は変わらない
check('遠近感なしでは動かない', projectNd(lens(mixed(5, { 4: 37 }), 0), p), [1, 2, 3])
// 見えない座標が全部 0 の点は、どの向きでも動かない
check('見えない座標が 0 の点', projectNd(lens(mixed(5, { 4: 37 }), 4), [1, 2, 3, 0, 0]), [1, 2, 3])
// d = 0 になる点（w = −1, w₂ = 1 で 45°）も動かない
check('奥行きが 0 の点', projectNd(lens(mixed(5, { 4: 45 }), 4), [1, 2, 3, -1, 1]), [1, 2, 3])
// 4 次元: 見えない座標は w だけ。逆向きなら倍率 1/(1 + 1/4)
check('4 次元の逆向き', projectNd(lens(mixed(4, { 3: 180 }), 4), [1, 2, 3, 1]), [0.8, 1.6, 2.4])
// 6 次元: 3 つの見えない座標。60° と 90° で d = w₃
check('6 次元は最後の 90° が w₃', projectNd(lens(mixed(6, { 4: 60, 5: 90 }), 4), [1, 2, 3, 9, 9, 2]), [2, 4, 6])
{
  // d = cos 30°·(cos 60° w + sin 60° w₂) + sin 30° w₃
  const row = lens(mixed(6, { 4: 60, 5: 30 }), 4).world[3]
  const r3 = Math.sqrt(3) / 2
  check('6 次元の係数', row, [0, 0, 0, r3 / 2, r3 * r3, 0.5])
  check('長さは 1', Math.hypot(...row), 1)
  check('式', depthText(row, names), 'd ≈ 0.433w + 0.75w₂ + 0.5w₃')
}
// 奥行きを w₂ に選んでから w を混ぜる: 90° で d = w = 1
check('選んだ奥行きから混ぜる', projectNd(lens(mixed(5, { 3: 90 }, { depth: 4 }), 4), p), [4 / 3, 8 / 3, 4])

// 行列は直交のまま・画面の行は変わらない・世界の回転そのものは変わらない
for (const [n, at, turn] of [[5, { 4: 33 }, { '0.3': 40, '1.4': -25 }], [7, { 4: 10, 5: -70, 6: 200 }, { '0.6': 15 }], [4, { 3: 180 }, { '1.3': 50 }]] as [number, Record<string, number>, Record<string, number>][]) {
  const v = mixed(n, at, { turn })
  const [W, M] = [worldMatrix(space, v, n), lensMatrix(space, v, n)]
  check(`${n} 次元 直交`, M.map((r) => M.map((q) => r.reduce((s, a, k) => s + a * q[k], 0))), M.map((_, i) => M.map((_, j) => (i === j ? 1 : 0))))
  check(`${n} 次元 画面の 3 行`, M.slice(0, 3), W.slice(0, 3))
  check(`${n} 次元 世界の回転`, worldMatrix(space, { ...v, mix: undefined }, n), W)
}
// 断面の図の置き方・段ごとの像も同じ向き
{
  const l = lens(mixed(5, { 4: 30 }), 4)
  check('断面の図', placePoint(placement(l, [0, 0, 0, 1, 2]), 1, 2, 3), projectNd(l, p))
  const s = stagesOf(l, p, [0, 1, 2, 3, 4])
  check('段ごとの奥行き d', s.stages[0].dropped.map((c) => [c.k, c.v]), [[3, Math.sqrt(3) / 2 + 1]])
  check('全体の倍率', s.total, 1 / (1 - (Math.sqrt(3) / 2 + 1) / 4))
  // 元の座標の長さは変わらない
  check('長さ', Math.hypot(...s.turned.map((c) => c.v)), Math.hypot(...p))
}
// 軸が多いとき: 100 次元で x₄ と x₁₀₀
{
  const v: NdView = { ...enter(100), mix: { at: { 99: 90 } } }
  const q = Array(100).fill(0)
  ;[q[0], q[1], q[2], q[3], q[99]] = [1, 2, 3, 1, 2]
  check('100 次元', projectNd(wideLens(space, v, 4), q), [2, 4, 6])
  check('100 次元 混ぜない', projectNd(wideLens(space, enter(100), 4), q), [4 / 3, 8 / 3, 4])
  check('行だけの式と同じ', mixRow(6, 3, [0, 1, 2], { at: { 4: 60, 5: 30 } }), lens(mixed(6, { 4: 60, 5: 30 }), 4).world[3])
  check('画面の座標は混ぜない', mixRow(5, 3, [0, 1, 2], { at: { 1: 90 } }), [0, 0, 0, 1, 0])
}

check('式 1 つだけ', depthText([0, 0, 0, 1, 0], names), 'd = w')
check('式 逆', depthText([0, 0, 0, -1, 0], names), 'd = −w')
check('式 60°', depthText([0, 0, 0, 0.6, -0.8], names), 'd = 0.6w − 0.8w₂')
check('式 視点', depthText([0, 0, 0, 0.6, 0.8], names, [9, 9, 9, 1, 2]), 'd = 0.6w + 0.8w₂ − 2.2')

// 保存
const v = mixed(5, { 4: 30 })
check('開き直す', parseView(JSON.parse(JSON.stringify({ ...v, mix: { at: { 4: 30 }, from: 'keep' } })))?.mix, { at: { 4: 30 }, from: 'keep' })
check('壊れた保存', [savedMix(null), savedMix({ at: { a: 3, 4: 'x' } }), savedMix({ at: { 4: 0 } }), parseView({ v: 1, n: 5, look: 'lens', mix: 3 })?.mix], [undefined, undefined, undefined, undefined])
check('次元を替えても残る', enter(6, v).mix, { at: { 4: 30 } })
check('変えているか', [isMixed(v, [3, 4]), isMixed(enter(5), [3, 4]), isMixed(mixed(4, { 3: 180 }), [3]), isMixed(mixed(5, { 3: 30 }), [3, 4])], [true, false, true, false])
check('混ぜなければ元の行列', mixWorld([[1, 0], [0, 1]], [1], undefined), [[1, 0], [0, 1]])

if (failures) throw new Error(`${failures} 個が落ちた`)
console.log('ndMix: ok')
