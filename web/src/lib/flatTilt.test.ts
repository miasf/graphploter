import {
  apply3,
  boxCenter,
  composeTilt,
  givensAngles,
  isTilted,
  NO_TILT,
  planeFromCoefficients,
  planeText,
  planeToSpace,
  retiltAffine,
  rotationMatrix,
  slicePolygon,
  tiltMatrix,
  tiltNormal,
  tiltOf,
  tiltRange,
  transpose,
  wrapDegrees,
  type TiltFrame,
  type V3,
} from './flatTilt.ts'
import { cycle, cycleDomain, planeRange, type FlatPlane } from './flatSlice.ts'
import type { Domain } from './types'

function ok(cond: boolean, msg: string) {
  if (!cond) throw new Error(msg)
}
const near = (a: number, b: number, tol: number, msg: string) => ok(Math.abs(a - b) <= tol, `${msg}: ${a} と ${b} の差 ${Math.abs(a - b)}`)

// 保存データの傾き（古いものは無し = [0, 0]）
ok(JSON.stringify(tiltOf({})) === '[0,0]', '無ければ 0')
ok(JSON.stringify(tiltOf({ flatTilt: [120, 270] })) === '[90,-90]', '範囲に収める')
ok(JSON.stringify(tiltOf({ flatTilt: ['a', NaN] })) === '[0,0]', '壊れた値')
ok(!isTilted([0, 45]) && isTilted([1e-9, 0]), 'θ だけで決まる')
ok(wrapDegrees(180) === 180 && wrapDegrees(-180) === -180 && wrapDegrees(540) === 180 && wrapDegrees(190) === -170, 'φ を −180〜180 に')

// 傾き 0 はちょうど単位行列（今の絵とビットまで同じにするため）
ok(tiltMatrix(0, 37).every((v, k) => v === [1, 0, 0, 0, 1, 0, 0, 0, 1][k]), 'θ = 0 で単位行列')
// Tᵀ e縦 = n、T は直交
for (const [t, p] of [[30, 0], [54.7, 45], [90, -45], [12, 170]]) {
  const T = tiltMatrix(t, p)
  const n = tiltNormal(t, p)
  const tn = apply3(transpose(T), [0, 0, 1])
  for (let k = 0; k < 3; k++) near(tn[k], n[k], 1e-15, `Tᵀe = n (${t}, ${p})`)
  const I = [0, 1, 2].map((i) => [0, 1, 2].map((j) => T[3 * i] * T[3 * j] + T[3 * i + 1] * T[3 * j + 1] + T[3 * i + 2] * T[3 * j + 2]))
  for (let i = 0; i < 3; i++) for (let j = 0; j < 3; j++) near(I[i][j], i === j ? 1 : 0, 1e-15, '直交')
}

// 範囲: 傾き 0 は縦の範囲そのもの、傾けると箱の角まで
const box: Domain = { xmin: -3, xmax: 3, ymin: -3, ymax: 3, zmin: -3, zmax: 3 }
ok(JSON.stringify(tiltRange(box, 0, 20)) === JSON.stringify(planeRange(box, 2)), '傾き 0 の範囲')
const th = (Math.acos(1 / Math.sqrt(3)) * 180) / Math.PI
const r = tiltRange(box, th, 45)
near(r[1], 3 * Math.sqrt(3), 1e-12, '(1,1,1) の向きの範囲')

// 計算エンジンの回転角に分けて、戻すと同じ行列
for (const n of [5, 6]) {
  const angles = Array.from({ length: (n * (n - 1)) / 2 }, (_, k) => Math.sin(k * 1.7 + 0.3) * 2)
  const M = rotationMatrix(angles, n)
  const back = rotationMatrix(givensAngles(M), n)
  for (let i = 0; i < n; i++) for (let j = 0; j < n; j++) near(back[i][j], M[i][j], 1e-13, `分けて戻す (${n})`)
}

// 傾きを掛けた回転: 回転していない式は中心を箱の中心にし、q0 = T (q̂ − B) + B
{
  const T = tiltMatrix(th, 45)
  const B: V3 = [1, -2, 0.5]
  const zero = new Array(10).fill(0)
  const { rotation, center, frame } = composeTilt(zero, [0, 0, 0, 0, 0], [0, 1, 2], T, B)
  ok(frame.delta === 0 && frame.pivot.join() === B.join(), '回転していない式は箱の中心で回す')
  ok(center.slice(0, 3).join() === B.join(), '中心を箱の中心に')
  const M = rotationMatrix(rotation, 5)
  const p: V3 = [0.3, 1.1, -0.7]
  const q = [0, 1, 2].map((a) => center[a] + [0, 1, 2].reduce((s, k) => s + M[a][k] * (p[k] - center[k]), 0))
  const want = apply3(T, [p[0] - B[0], p[1] - B[1], p[2] - B[2]]).map((v, k) => v + B[k])
  for (let k = 0; k < 3; k++) near(q[k], want[k], 1e-13, '傾けた座標')
}
// 巡回させた軸（yz 平面: axes = [1, 2, 0]）でも、表示中の座標の番号の所に入る
{
  const T = tiltMatrix(30, 10)
  const { rotation } = composeTilt(new Array(10).fill(0), new Array(5).fill(0), [1, 2, 0], T, [0, 0, 0])
  const M = rotationMatrix(rotation, 5)
  const axes = [1, 2, 0]
  for (let a = 0; a < 3; a++) for (let b = 0; b < 3; b++) near(M[axes[a]][axes[b]], T[3 * a + b], 1e-14, '巡回した軸の T')
  near(M[3][3], 1, 1e-14, '隠れた座標はそのまま')
}
// 回転している式で、中心が箱の中心でない: 利用者の中心で回し、位置を delta だけずらすと同じ面
{
  const T = tiltMatrix(40, -20)
  const B: V3 = [0, 0, 0]
  const rot = new Array(10).fill(0)
  rot[0] = 0.4
  const ctr = [1, 0.5, -0.3, 0, 0]
  const { rotation, center, frame } = composeTilt(rot, ctr, [0, 1, 2], T, B)
  ok(center.join() === ctr.join() && frame.pivot.join() === '1,0.5,-0.3', '利用者の中心のまま')
  // 面 n·(q̂ − B) = c − B縦 の上の点は、依頼の座標で縦 = c + delta
  const c = 0.8
  const n = tiltNormal(40, -20)
  const qhat: V3 = [0.2, -0.4, 0]
  qhat[2] = (c - B[2] + B[2] - n[0] * (qhat[0] - B[0]) - n[1] * (qhat[1] - B[1])) / n[2] + B[2] - B[2]
  near(n[0] * qhat[0] + n[1] * qhat[1] + n[2] * qhat[2], c, 1e-14, '面の上の点')
  const q0 = apply3(T, qhat.map((v, k) => v - frame.pivot[k])).map((v, k) => v + frame.pivot[k])
  near(q0[2], c + frame.delta, 1e-13, '依頼の位置 = c + delta')
  ok(rotation.length === 10, '角の数')
}

// 1 次式を画面で直す: 枠 A で作った 1 次式を枠 B に直すと、枠 B で作ったものと同じ
{
  const B: V3 = [0.5, -1, 2]
  const frameOf = (t: number, p: number): TiltFrame => ({ T: tiltMatrix(t, p), pivot: B, delta: 0 })
  // 回転なし・3 次元の 1 次式（P = Tᵀ (q − B) + B）
  const affineOf = (f: TiltFrame) => {
    const Tt = transpose(f.T)
    const out: number[] = []
    const b = apply3(Tt, [-f.pivot[0], -f.pivot[1], -f.pivot[2] + f.delta]).map((v, k) => v + f.pivot[k])
    for (let k = 0; k < 3; k++) out.push(Tt[3 * k], Tt[3 * k + 1], Tt[3 * k + 2], b[k])
    return out
  }
  const ident = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0]
  ok(retiltAffine(ident, null, null).join() === ident.join(), '傾きなしはそのまま')
  for (const [from, to] of [
    [null, frameOf(30, 20)],
    [frameOf(30, 20), frameOf(60, -100)],
    [frameOf(60, -100), null],
  ] as [TiltFrame | null, TiltFrame | null][]) {
    const got = retiltAffine(from ? affineOf(from) : ident, from, to)
    const want = to ? affineOf(to) : ident
    for (let k = 0; k < 12; k++) near(got[k], want[k], 1e-13, `直した 1 次式 ${k}`)
  }
  // delta のある枠: 同じ T・中心でも位置をずらす
  const f: TiltFrame = { T: tiltMatrix(30, 20), pivot: [1, 1, 1], delta: 0.25 }
  const got = retiltAffine(affineOf({ ...f, delta: 0 }), { ...f, delta: 0 }, f)
  const want = affineOf(f)
  for (let k = 0; k < 12; k++) near(got[k], want[k], 1e-13, `delta ${k}`)
  ok(NO_TILT.delta === 0, '')
}

// 立方体 [-1, 1]³ を法線 (1, 1, 1)・c = 0 で切ると正六角形（頂点 6、辺 √2）
{
  const cube: Domain = { xmin: -1, xmax: 1, ymin: -1, ymax: 1, zmin: -1, zmax: 1 }
  const { uv, pts } = slicePolygon(cube, th, 45, 0)
  ok(uv.length === 6, `頂点 ${uv.length}`)
  for (let k = 0; k < 6; k++) {
    const [a, b] = [uv[k], uv[(k + 1) % 6]]
    near(Math.hypot(a[0] - b[0], a[1] - b[1]), Math.SQRT2, 1e-12, '辺の長さ')
    near(pts[k][0] + pts[k][1] + pts[k][2], 0, 1e-12, '面の上')
  }
  // 傾き 0 は長方形、面が箱に当たらなければ空
  ok(slicePolygon(cube, 1e-9, 0, 0.5).uv.length === 4, '長方形')
  ok(slicePolygon(cube, th, 45, 2).uv.length === 0, '箱の外')
  // 面の上の点 → 3D の点 → 戻すと同じ
  const T = tiltMatrix(th, 45)
  const p = planeToSpace(T, [0, 0, 0], uv[2][0], uv[2][1], 0)
  for (let k = 0; k < 3; k++) near(p[k], pts[2][k], 1e-12, '面の上の点の 3D')
}

// 面の式の欄（D17。平面 xy・箱 [-3, 3]³）
{
  const B = boxCenter(box)
  const x = planeFromCoefficients([1, 1, 1], 0, 2, 7, B)
  near(x.tilt[0], 54.735610317245346, 1e-12, 'x+y+z=0 の θ')
  near(x.tilt[1], 45, 1e-12, 'x+y+z=0 の φ')
  ok(x.pos === 0, 'x+y+z=0 の c')
  const m = planeFromCoefficients([-1, -1, -1], 0, 2, 7, B)
  ok(m.tilt[0] === x.tilt[0] && m.tilt[1] === x.tilt[1] && m.pos === 0, '-x-y-z=0 も同じ')
  near(planeFromCoefficients([1, 1, 1], Math.sqrt(3), 2, 0, B).pos, 1, 1e-15, 'x+y+z=√3 の c')
  const z = planeFromCoefficients([0, 0, 2], 2, 2, 33, B)
  ok(z.tilt[0] === 0 && z.tilt[1] === 33 && z.pos === 1, '2z=2 は θ = 0・φ はそのまま・c = 1')
  const xy = planeFromCoefficients([1, -1, 0], 0, 2, 0, B)
  ok(xy.tilt[0] === 90 && xy.tilt[1] === -45, 'x=y は θ = 90°・φ = −45°')
  // 平面 yz（縦 = x）では、yz の縦から測る。断面は同じ面（3D の法線が同じ）
  const yz = planeFromCoefficients([1, 1, 1], 0, 0, 0, B)
  near(yz.tilt[0], 54.735610317245346, 1e-12, 'yz の θ')
  const nYz = tiltNormal(yz.tilt[0], yz.tilt[1]) // (y, z, x) の並び
  near(nYz[0], 1 / Math.sqrt(3), 1e-15, 'yz の法線')
  // 箱の中心が原点でないとき: c は縦の座標の値と同じ物差し（傾き 0 で z = c）
  const off: Domain = { xmin: 0, xmax: 4, ymin: 0, ymax: 4, zmin: 0, zmax: 4 }
  const Bo = boxCenter(off)
  const zo = planeFromCoefficients([0, 0, 1], 3, 2, 0, Bo)
  ok(zo.pos === 3, '箱の中心が原点でなくても z = 3 は c = 3')
  const t = planeFromCoefficients([1, 1, 1], 6, 2, 0, Bo)
  // 面 x+y+z=6 は箱の中心 (2,2,2) を通る → 距離 0 → c = B縦 = 2
  near(t.pos, 2, 1e-12, '中心を通る面は c = B縦')
}

// 今の面の式（灰色）
{
  const B = boxCenter(box)
  ok(planeText(th, 45, 0, 2, ['x', 'y', 'z'], B) === '0.577x+0.577y+0.577z=0', planeText(th, 45, 0, 2, ['x', 'y', 'z'], B))
  ok(planeText(0, 0, 1, 2, ['x', 'y', 'z'], B) === 'z=1', planeText(0, 0, 1, 2, ['x', 'y', 'z'], B))
  ok(planeText(90, -45, 0, 2, ['x', 'y', 'z'], B) === '0.707x-0.707y=0', planeText(90, -45, 0, 2, ['x', 'y', 'z'], B))
  // yz 平面の θ = 0 は x = c
  ok(planeText(0, 0, -0.5, 0, ['x', 'y', 'z'], B) === 'x=-0.5', planeText(0, 0, -0.5, 0, ['x', 'y', 'z'], B))
  // 式 → 角度 → 式が同じ面
  for (const plane of [0, 1, 2] as FlatPlane[]) {
    const d = cycleDomain(box, plane)
    const Bp = boxCenter(d)
    const f = planeFromCoefficients([2, -1, 0.5], 1, plane, 0, Bp)
    // zx 平面（縦 = y）では y の係数が負なので、両辺の符号を変えた同じ面になる
    const want = plane === 1 ? '-0.873x+0.436y-0.218z=-0.436' : '0.873x-0.436y+0.218z=0.436'
    ok(planeText(f.tilt[0], f.tilt[1], f.pos, plane, ['x', 'y', 'z'], Bp) === want, `往復 ${plane}: ${planeText(f.tilt[0], f.tilt[1], f.pos, plane, ['x', 'y', 'z'], Bp)}`)
    ok(cycle([1, 2, 3], plane).length === 3, '')
  }
}

console.log('flatTilt.test.ts: ok')
