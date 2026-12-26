import { argLines, atInfinity, blendAt, contour, fromSphere, gridPoint, newMore, refine, savedMore, singularPoints, sphereDirections, SPHERE_ROWS, toSphere, type Values } from './complexMore.ts'
import type { Point } from './complexRow.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const mul = (a: Point, b: Point): Point => [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
const div = (a: Point, b: Point): Point | null => {
  const d = b[0] ** 2 + b[1] ** 2
  return d === 0 ? null : [(a[0] * b[0] + a[1] * b[1]) / d, (a[1] * b[0] - a[0] * b[1]) / d]
}
const add = (a: Point, t: number): Point => [a[0] + t, a[1]]
const N = 60
const win = { center: [0.03, -0.02] as Point, half: 3 }
const grid = (f: (z: Point) => Point | null) => Array.from({ length: (N + 1) ** 2 }, (_, k) => f(gridPoint(win, N, k)))
const ask = (f: (z: Point) => Point | null): Values => (ps) => ps.map(f)
const round = (v: number, d = 3) => +v.toFixed(d) || 0

// ---- 線 ----
{
  const id = grid((z) => z)
  const lines = contour(N, (k) => Math.log2(Math.hypot(...id[k]!)), 1)
  const r = lines.flatMap((s) => [s.slice(0, 2), s.slice(2)]).map(([i, j]) => Math.hypot(win.center[0] + win.half * ((2 * i) / N - 1), win.center[1] + win.half * ((2 * j) / N - 1)))
  check('|z| = 2 の線は円', [lines.length > 60, r.every((t) => Math.abs(t - 2) < 0.003)], [true, true])
  const at = argLines(id, N, Math.PI / 6)
  const a = at.flatMap((s) => [s.slice(0, 2), s.slice(2)]).map(([i, j]) => Math.atan2(win.center[1] + win.half * ((2 * j) / N - 1), win.center[0] + win.half * ((2 * i) / N - 1)))
  check('arg z = π/6 の線は半直線（反対側は出ない）', [at.length > 20, a.every((t) => Math.abs(t - Math.PI / 6) < 0.01)], [true, true])
}
{
  // 1/z: 極のまわりでも、まっすぐな半直線
  const at = argLines(grid((z) => div([1, 0], z)), N, Math.PI / 4)
  const a = at.flatMap((s) => [s.slice(0, 2), s.slice(2)]).map(([i, j]) => Math.atan2(win.center[1] + win.half * ((2 * j) / N - 1), win.center[0] + win.half * ((2 * i) / N - 1)))
  check('arg 1/z = π/4 は arg z = −π/4', [at.length > 20, a.every((t) => Math.abs(t + Math.PI / 4) < 0.01)], [true, true])
}
{
  const ln = (z: Point): Point => [Math.log(Math.hypot(...z)), Math.atan2(z[1], z[0])]
  const at = argLines(grid(ln), N, 0)
  const wrong = at.filter((s) => win.center[0] + win.half * ((2 * s[0]) / N - 1) < -0.3)
  check('主値の切れ目を、線にしない', wrong, [])
}

// ---- 零点と極 ----
const found = (f: (z: Point) => Point | null) =>
  singularPoints(grid(f), N).map((s) => ({ ...s, at: refine(ask(f), gridPoint(win, N, s.k), s, (2 * win.half) / N) })).map((s) => [s.zero ? '零' : '極', s.order, ...s.at.map((v) => round(v))]).sort()
check('(z−1)²(z+2)/z', found((z) => div(mul(mul(add(z, -1), add(z, -1)), add(z, 2)), z)), [['極', 1, 0, 0], ['零', 1, -2, 0], ['零', 2, 1, 0]])
check('z³', found((z) => mul(z, mul(z, z))), [['零', 3, 0, 0]])
check('1/z²（格子の点の上の極）', singularPoints(Array.from({ length: (N + 1) ** 2 }, (_, k) => { const z = gridPoint({ center: [0, 0], half: 3 }, N, k); return div([1, 0], mul(z, z)) }), N).map((s) => [s.zero, s.order]), [[false, 2]])
check('零点の無い関数（e^z）', found((z) => [Math.exp(z[0]) * Math.cos(z[1]), Math.exp(z[0]) * Math.sin(z[1])]), [])
check('√z の 0 は、零点の数に入れない', found((z) => { const r = Math.sqrt(Math.hypot(...z)), a = Math.atan2(z[1], z[0]) / 2; return [r * Math.cos(a), r * Math.sin(a)] }), [])
check('共役（向きが逆の零点）', found((z) => [z[0], -z[1]]), [['零', 1, 0, 0]])

// ---- 球 ----
check('球: 0・∞・1・i', [toSphere([0, 0]), toSphere(null), toSphere([1, 0]), toSphere([0, 1])], [[0, 0, -1], [0, 0, 1], [1, 0, 0], [0, 1, 0]])
check('球: 往復', fromSphere(toSphere([0.3, -2])).map((v) => round(v, 9)), [0.3, -2])
check('球: 大きな値', toSphere([1e200, 1e200]).map((v) => round(v)), [0, 0, 1])
{
  const dirs = sphereDirections()
  const values = dirs.map((z): Point | null => div([1, 0], z))
  check('球の値の格子の数', dirs.length, SPHERE_ROWS * 2 * SPHERE_ROWS)
  const p = toSphere([0.7, 0.4])
  const w = blendAt(values.map(toSphere), p)!
  const want = toSphere(div([1, 0], [0.7, 0.4]))
  check('球: 格子の間の値', Math.hypot(...w.map((v, d) => v - want[d])) < 0.003, true)
  const top = blendAt(values.map(toSphere), [0, 0, 1])!
  check('球: ∞ での 1/z は 0', Math.hypot(top[0], top[1], top[2] + 1) < 0.01, true)
}

// ---- ∞ での値 ----
check('∞: (2z+1)/(z−1) → 2', (() => { const g = atInfinity(ask((z) => div(add(mul([2, 0], z), 1), add(z, -1)))); return g && g !== 'infinity' ? g.map((v) => round(v)) : g })(), [2, 0])
check('∞: z²', atInfinity(ask((z) => mul(z, z))), 'infinity')
check('∞: log z', atInfinity(ask((z) => [Math.log(Math.hypot(...z)), Math.atan2(z[1], z[0])])), 'infinity')
check('∞: e^z は決まらない', atInfinity(ask((z) => { const w: Point = [Math.exp(z[0]) * Math.cos(z[1]), Math.exp(z[0]) * Math.sin(z[1])]; return w.every(Number.isFinite) ? w : null })), null)
check('∞: z^200（桁があふれる）', atInfinity(ask((z) => { const r = Math.hypot(...z) ** 60; return Number.isFinite(r) ? [r, 0] : null })), 'infinity')

// ---- 保存 ----
check('保存', [savedMore({ kind: 'sphere' }), savedMore({ kind: 'lines', arg: 8, abs: 10 }), savedMore({ kind: 'pair', flat: true })], [{ ...newMore(), kind: 'sphere' }, { kind: 'lines', arg: 8, abs: 10 }, { ...newMore(), kind: 'pair', flat: true }])
check('壊れた保存', [savedMore(undefined), savedMore({ kind: 'x' }), savedMore({ kind: 'lines', arg: 7, abs: 'a' })], [undefined, undefined, newMore()])
if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('complexMore: すべて成功')
