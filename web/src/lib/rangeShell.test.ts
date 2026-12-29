// 通過範囲の薄い層に、箱の端のふたを足す（［両方］で実数全体にすると、層が消えていた）
import { closedShell, nowCutRequest, sweptRequest } from './rangeShell.ts'
import type { MeshData, PlotRequest } from './types.ts'

let failures = 0
function check(name: string, ok: boolean, got: unknown = '') {
  if (ok) return
  failures++
  console.error(`✗ ${name}`, got)
}
const tri = (z: number) => ({ positions: new Float32Array([0, 0, z, 1, 0, z, 0, 1, z]), normals: new Float32Array([0, 0, 1, 0, 0, 1, 0, 0, 1]), indices: new Uint32Array([0, 1, 2]) })
const none = { positions: new Float32Array(0), normals: new Float32Array(0), indices: new Uint32Array(0) }
const mesh = (m: ReturnType<typeof tri>) => m as unknown as MeshData

check('どちらも無ければ層も無い', closedShell(mesh(none), null) === null)
const full = closedShell(mesh(none), tri(6))
check('箱いっぱいなら、ふただけの層', full?.indices.length === 3 && full.positions[2] === 6, full)
const both = closedShell(mesh(tri(1)), { ...tri(6), origin: [0, 0, 10] })
check('境目の面とふた', String(both?.indices) === '0,1,2,3,4,5' && both?.positions[2] === 1 && both.positions[11] === 16 && both.normals.length === 18, both)

// 範囲で動かしている図に重ねる、今の値の切り口: 範囲・見方を外し、値だけを入れた断面の依頼（元の依頼は変えない）
{
  const base = { itemId: 7, params: { a: 1 }, ranges: {}, flags: 0, implicitResolution: 80, hidden: { mode: 4, count: 5 }, space: { dims: 4, slice: [0, 0, 0, 0], ranges: [null, null, null, [-5, 5]], rotation: [], nd: {} } } as unknown as PlotRequest
  const r = nowCutRequest(base, [0, 0, 0, 1.5], 48)
  check('切り口の値', String(r.space.slice) === '0,0,0,1.5' && r.space.ranges.every((x) => x === null) && r.space.nd === undefined, r.space)
  check('切り口は断面の見せ方', (r.hidden as unknown as { mode: number }).mode === 0 && r.implicitResolution === 48 && r.itemId !== base.itemId, r)
  check('元の依頼はそのまま', base.space.ranges[3] !== null && base.space.slice[3] === 0 && base.itemId === 7)
  check('通過範囲の依頼と番号が重ならない', nowCutRequest(base, [], 48).itemId !== sweptRequest(base, {}).itemId)
}
if (failures) throw new Error(`rangeShell.test.ts: ${failures} 個失敗`)
console.log('rangeShell.test.ts: 全部通った')
