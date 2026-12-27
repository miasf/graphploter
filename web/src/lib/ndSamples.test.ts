// 見る向きを探すための点の標本（ndSamples.ts）。実行: npm test -- ndSamples
import { worldPoints } from './ndSamples.ts'
import type { MeshData, PlotRequest } from './types.ts'

let bad = 0
const same = (name: string, got: unknown, want: unknown) => { if (JSON.stringify(got) !== JSON.stringify(want)) { bad++; console.error('不合格:', name, JSON.stringify(got)) } }
const mesh = (positions: number[]): MeshData => ({
  positions: new Float32Array(positions), normals: new Float32Array(0), indices: new Uint32Array(0), lodIndices: new Uint32Array(0), lod: null, gridCoords: new Float32Array(0), complexValues: new Float32Array(0),
  curve: true, solid: false, heat: false, params: [], paramSpan: [1, 1, 1] as never, transform: null, transformOnly: false, valueRange: null,
})
// 6 次元の点 4 つ（計算エンジンの代わりに、頼まれた 3 座標を返す）
const real = [[0, 1, 2, 3, 4, 5], [10, 11, 12, 13, 14, 15], [20, 21, 22, 23, 24, 25], [30, 31, 32, 33, 34, 35]]
const asked: PlotRequest[] = []
const ask = async (req: PlotRequest) => {
  asked.push(req)
  return { ok: true, mesh: mesh(real.flatMap((p) => req.space.axes.map((k) => p[k]))) }
}
const base = { itemId: 3, view: '', space: { dims: 6, axes: [0, 1, 2], slice: Array(6).fill(0), ranges: Array(6).fill(null), rotation: Array(15).fill(0), center: Array(6).fill(0), perspective: 4, samples: 10, nd: { depth: 3 } } } as unknown as PlotRequest
same('5 本を見る', (await worldPoints([{ base }], [0, 1, 2, 3, 4], ask)).rows, [real.map((p) => p.slice(0, 5))])
same('頼むのは、世界の回転・透視・箱なしの図', asked.map((r) => [r.space.axes, r.space.perspective, r.space.nd!.distance, [...r.space.nd!.turn].filter((v) => v === 1).length, r.space.nd!.turn.length, r.space.nd!.hi[3] === Infinity]), [[[0, 1, 2], 0, 0, 6, 36, true], [[3, 4, 0], 0, 0, 6, 36, true]])
same('元の依頼は変えない', [base.space.nd, base.space.perspective], [{ depth: 3 }, 4])
same('画面の軸が w・y・w₃', (await worldPoints([{ base }], [3, 1, 5, 0], ask)).rows, [real.map((p) => [p[3], p[1], p[5], p[0]])])
// 断面の図: 画面の 3 座標と、断面の値
const section = { mesh: mesh([1, 2, 3, 4, 5, 6, 7, 8, 9, 1, 1, 1]), transform: Float64Array.from([1, 0, 0, 10, 0, 1, 0, 0, 0, 0, 1, 0]), slice: [0, 0, 0, 0.5] }
same('断面の図', (await worldPoints([{ section }], [0, 1, 2, 3], ask)).rows, [[[11, 2, 3, 0.5], [14, 5, 6, 0.5], [17, 8, 9, 0.5], [11, 1, 1, 0.5]]])
same('集められない行は数える', await worldPoints([{ base }, {}], [0, 1, 2, 3], async () => ({ ok: false })), { rows: [], missing: 2 })
let turn = 0
same('頂点の数が見せる座標で変わる図は、合わせない', await worldPoints([{ base }], [0, 1, 2, 3], async () => ({ ok: true, mesh: mesh(Array(12 + 3 * turn++).fill(1)) })), { rows: [], missing: 1 })
if (bad) throw new Error(`${bad} 件失敗`)
console.log('ndSamples: すべて成功')
