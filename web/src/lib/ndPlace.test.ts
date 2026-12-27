// 断面の図を 4 次元の中に置く（ndPlace.ts）。軸・外枠（ndFrame.ts）と同じ点に写ることを確かめる
import { projectNd, type NdLens } from './ndFrame.ts'
import { placeInWorld, placement, placeLine } from './ndPlace.ts'
import { rotationMatrix } from './flatTilt.ts'
import { pairs } from './params.ts'
import type { MeshData } from './types.ts'

let bad = 0
const check = (name: string, ok: boolean, got?: unknown) => { if (!ok) { bad++; console.error('不合格:', name, got) } }
const near = (a: ArrayLike<number>, b: ArrayLike<number>, e = 1e-5) => a.length === b.length && Array.from(a).every((v, k) => Math.abs(v - b[k]) < e)
const lens = (turn: Record<string, number>, distance: number): NdLens => ({
  world: rotationMatrix(pairs(5).map(([i, j]) => ((turn[`${i}.${j}`] ?? 0) * Math.PI) / 180), 5), axes: [0, 1, 2], depth: 3, distance,
})
const tri = (positions: number[], normals: number[]): MeshData => ({
  positions: new Float32Array(positions), normals: new Float32Array(normals), indices: new Uint32Array([0, 1, 2]), lodIndices: new Uint32Array(0), lod: null,
  gridCoords: new Float32Array(0), complexValues: new Float32Array(0), curve: false, solid: false, heat: false, params: [], paramSpan: [1, 1, 1] as never, transform: null, transformOnly: false, valueRange: null,
})

const l = lens({ '0.3': 35, '1.3': -20, '0.1': 10 }, 12)
const P = [1, 2, 3, -2, 1, 0.5, 0, -1, 2]
const cross = (p: ArrayLike<number>) => {
  const [u, v] = [[3, 4, 5], [6, 7, 8]].map((q) => q.map((k, i) => p[k] - p[i]))
  const c = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]
  return c.map((x) => x / Math.hypot(...c))
}
const N = cross(P)
const m = placement(l, [0, 0, 0, 1.5, 0])
const out = placeInWorld(m, null, tri(P, [...N, ...N, ...N]))
const want = [0, 3, 6].flatMap((k) => projectNd(l, [P[k], P[k + 1], P[k + 2], 1.5, 0])!)
check('断面の点は、w = 1.5 の点として軸と同じ所に写る', near(out.positions, want), out.positions)
check('面の向きは、写した三角形の向き', near(out.normals.slice(3, 6), cross(out.positions), 1e-4), [out.normals.slice(3, 6), cross(out.positions)])
check('格子線は元の座標', near(out.gridCoords, P))

const still = placement(lens({}, 12), [0, 0, 0, 0, 0])
check('世界を回さず w = 0 なら、動かさない', still.same)
check('w = 2 は奥行きが変わるので動く', !placement(lens({}, 12), [0, 0, 0, 2, 0]).same)
check('座標を保つ見方では、w = 2 でも動かない', placement(lens({}, 0), [0, 0, 0, 2, 0]).same)

{
  const moved = { ...l, at: [1, 0, -2, 0.5, 0] }
  const got = placeInWorld(placement(moved, [0, 0, 0, 1.5, 0]), null, tri(P, [...N, ...N, ...N]))
  check('視点を動かしても、軸と同じ所に写る', near(got.positions, [0, 3, 6].flatMap((k) => projectNd(moved, [P[k], P[k + 1], P[k + 2], 1.5, 0])!)), got.positions)
}

const box = [[-1, 1], [-1, 1], [-1, 1]] as const
const cut = placeInWorld(still, box, tri([-3, -3, 0, 3, -3, 0, 0, 6, 0], [0, 0, 1, 0, 0, 1, 0, 0, 1]))
let area = 0
for (let t = 0; t < cut.indices.length; t += 3) {
  const [a, b, c] = [0, 1, 2].map((k) => cut.positions.slice(3 * cut.indices[t + k], 3 * cut.indices[t + k] + 2))
  area += ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])) / 2
}
check('箱を覆う三角形は、箱の切り口の大きさ 2 × 2 になる', Math.abs(area - 4) < 1e-3, area)

const s = placeLine(still, box, new Float32Array([-3, 0, 0, 3, 0, 0, NaN, NaN, NaN, 0, 0, 0]))
check('線は境目で止まり、離れた点は残る', near(Array.from(s.points).filter(Number.isFinite), [-1, 0, 0, 1, 0, 0, 0, 0, 0], 1e-4), s.points)

if (bad > 0) throw new Error(`${bad} 件失敗`)
console.log('ndPlace: 合格')
