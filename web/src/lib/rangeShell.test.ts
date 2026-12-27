// 通過範囲の薄い層に、箱の端のふたを足す（［両方］で実数全体にすると、層が消えていた）
import { closedShell } from './rangeShell.ts'
import type { MeshData } from './types.ts'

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
if (failures) throw new Error(`rangeShell.test.ts: ${failures} 個失敗`)
console.log('rangeShell.test.ts: 全部通った')
