// 影と断面の並べ見（shadowSection.ts）のテスト。実行: npm test -- shadowSection
import { rotationMatrix } from './flatTilt.ts'
import type { MeshData } from './types.ts'
import { blankOf, coordStates, currentNormal, cutShape, distinct, evenCuts, normalText, raysHit, relationOf, turnTo, unturn, valuesOver, shapeOf, type Shape } from './shadowSection.ts'

let failures = 0
const round = (v: unknown): unknown => (typeof v === 'number' ? Math.round(v * 1e6) / 1e6 + 0 : Array.isArray(v) ? v.map(round) : v)
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(round(got)) !== JSON.stringify(round(want))) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(round(got))}\n    期待: ${JSON.stringify(round(want))}`)
  }
}

const base = { dims: 5, axes: [0, 1, 2], slice: [0, 0, 0, 0.6, -1], ranged: [] }
const list = (v: Parameters<typeof coordStates>[0]) => coordStates(v).map((c) => `${c.name} ${c.text}`)
check('断面の一覧', list({ ...base, placed: false }), ['x 横', 'y 奥', 'z 縦', 'w = 0.6', 'w₂ = −1'])
check('影の一覧（1 つ目は色）', list({ ...base, placed: true, color: 'w' }), ['x 横', 'y 奥', 'z 縦', 'w 色', 'w₂ 影'])
check('範囲で重ねた座標は影', list({ ...base, placed: false, ranged: [3], axes: [0, 4, 2] }), ['x 横', 'y = 0', 'z 縦', 'w 影', 'w₂ 奥'])

check('等式', relationOf('x^2+y^2=4'), { left: 'x^2+y^2', right: '4', op: '=' })
check('図の無いわけ', ['不等式の領域（この断面は空です）', '不等式の領域（この断面は、表示範囲の中では空です）', '不等式の領域（この断面は、全部の点が入ります。塗っていません）', '不等式の領域（表示範囲では、調べた点が全部入ります。境の面が見つからないので、塗っていません）', '陰関数（この断面の点は見つかりません。空とは言い切れません）', '陰関数'].map(blankOf), ['empty', 'empty', 'whole', 'likely', null, null])
check('不等式。端を含むかも残す', ['x+w<=1', 'x+w≤1', 'x+w<1', 'max(x,w)≥1', 'max(x,w)>=1', 'max(x,w)>1'].map((s) => relationOf(s)?.op), ['≤', '≤', '<', '≥', '≥', '>'])
check('1 本でないものは読まない', [relationOf('0<x<1'), relationOf('x=1,y=2'), relationOf('(x,y,z,w)')], [null, null, null])

// 回転
const zero = Array(10).fill(0)
check('今の向きなら、そのまま', turnTo(zero, [0, 0, 0, 1], 3).rotation, zero)
for (const n of [[1, 1, 1, 1], [1, 0, 0, 0], [0, 0, 0, -1], [2, -1, 0, 0.5]]) {
  const rot = [0.3, 0, -0.4, 0, 0.2, 0, 0, 0.7, 0, 0]
  const { rotation, matrix } = turnTo(rot, n, 3)
  const size = Math.hypot(...n)
  check(`向き ${n} が h に来る`, matrix.map((r) => r.reduce((s, v, k) => s + v * (n[k] ?? 0), 0) / size), [0, 0, 0, 1, 0])
  check(`角に分けても同じ回転 ${n}`, rotationMatrix(rotation, 5), matrix)
  const p = unturn(matrix, [1, 0, 0, 0, 0], matrix.map((r) => r.reduce((s, v, k) => s + v * ([0.5, 2, -1, 3, 0][k] - (k === 0 ? 1 : 0)), 0)).map((v, k) => v + (k === 0 ? 1 : 0)))
  check(`回して戻す ${n}`, p, [0.5, 2, -1, 3, 0])
}
// 計算エンジンと同じ向き: xw を 30° 回すと、h = x sin 30° + w cos 30°
check('今の向き', currentNormal([0, 0, Math.PI / 6, 0, 0, 0, 0, 0, 0, 0], 3, 4), [0.5, 0, 0, Math.cos(Math.PI / 6)])
check('切る面の文', [normalText([1, 1, 1, 1]), normalText([0, 0, 0, 1]), normalText([-0.5, 0, 2, 0])], ['x + y + z + w', 'w', '−0.5x + 2z'])

// 影から断面: 正方形 [0,1]² の w = x − 0.5
const square: Shape = { points: new Float32Array([0, 0, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0]), triangles: new Uint32Array([0, 1, 2, 0, 2, 3]), curve: false, hidden: new Float32Array([-0.5, 0.5, 0.5, -0.5]), range: [-0.5, 0.5] }
const cut = cutShape(square, 0)
check('面の断面は線', [cut.segments.length, cut.segments.flat().every((p) => p[0] === 0.5), Math.abs(cut.segments.reduce((s, [a, b]) => s + Math.hypot(b[1] - a[1]), 0))], [2, true, 1])
// 値がちょうど c の辺に、片側から触れるだけの面も落とさない
const touch: Shape = { ...square, hidden: new Float32Array([0, -1, -1, 0]), range: [-1, 0] }
check('触れるだけの断面', cutShape(touch, 0).segments.length > 0, true)
check('範囲の外は空', cutShape(square, 2).segments.length, 0)
// 8 の字: 真ん中を 2 回通り、w は 1 と −1
const N = 400
const eight: Shape = {
  points: Float32Array.from({ length: 3 * (N + 1) }, (_, k) => { const t = (2 * Math.PI * (Math.floor(k / 3) + 0.25)) / N; return [Math.sin(t), Math.sin(2 * t), 0][k % 3] }),
  triangles: new Uint32Array(),
  curve: true,
  hidden: Float32Array.from({ length: N + 1 }, (_, k) => Math.cos((2 * Math.PI * (k + 0.25)) / N)),
  range: [-1, 1],
}
check('曲線の断面は点', cutShape(eight, 0).points.map((p) => p.map((v) => Math.round(v * 100) / 100 + 0)), [[1, 0, 0], [-1, 0, 0]])
const top = (p: readonly [number, number, number]) => [p[0], p[1], p[2]] as const
const over = raysHit(eight, top, 0, 0, 0.05)
check('影の 1 点の上に 2 つ', valuesOver(over, over[0].point, 0.05, 0.05).map((v) => Math.round(v * 100) / 100), [-1, 1])
check('ほかの所では 1 つ', raysHit(eight, top, 1, 0, 0.05).length, 1)
check('面を押す', raysHit(square, top, 0.25, 0.5, 0.05).map((h) => [h.point, h.hidden]), [[[0.25, 0.5, 0], -0.25]])
check('外を押す', raysHit(square, top, 2, 0.5, 0.05), [])

// 隠れた座標の候補
check('まとめる', distinct([1, 0, 1.001, 0], 0.01), [0, 1])
check('同じ間隔', evenCuts(-3, 3, 5), [-2, -1, 0, 1, 2])
// 1 点に縮んだ断面（同じ点を 2 度と区切り）は点。線は線のまま
const meshOf = (positions: number[]) => ({ positions: Float32Array.from(positions), indices: new Uint32Array(), curve: true, complexValues: new Float32Array(), valueRange: null }) as unknown as MeshData
check('1 点の断面', [shapeOf(meshOf([1, 2, 3, 1, 2, 3, NaN, NaN, NaN]))].map((m) => [m.dots === true, [...m.points]]), [[true, [1, 2, 3]]])
check('短い線は線のまま', shapeOf(meshOf([1, 2, 3, 1, 2, 4, NaN, NaN, NaN])).dots === undefined, true)
// 縁の少し外を押したら縁の点。離れれば無し
const triangle: Shape = { points: new Float32Array([0, 0, 0, 100, 0, 0, 0, 100, 0]), triangles: new Uint32Array([0, 1, 2]), curve: false, hidden: null, range: null }
check('縁の 3 画素外と 8 画素外', [raysHit(triangle, top, 103, 0, 14).length, raysHit(triangle, top, 108, 0, 14).length], [1, 0])
if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('shadowSection: すべて成功')
