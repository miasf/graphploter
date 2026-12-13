// node tools/motion-check/rotate.mjs [wasm-core directory] [frames]
// 描画と通信を含めず、回転の射影と Worker が取り出す主な配列のコピーを測る。
import { gridIndices } from '../../web/src/lib/rotationGrid.ts'
import { readFileSync } from 'node:fs'
import { createHash } from 'node:crypto'
import { pathToFileURL } from 'node:url'

const dir = process.argv[2] ? pathToFileURL(process.argv[2] + '/') : new URL('../../web/src/wasm-core/', import.meta.url)
const core = await import(new URL('graph_core.js', dir))
await core.default({ module_or_path: readFileSync(new URL('graph_core_bg.wasm', dir)) })
const frames = Number(process.argv[3] ?? 40)
const median = a => a.sort((a, b) => a - b)[Math.floor(a.length / 2)].toFixed(2)
const rad = Math.PI / 180
// Exercise the remapping path when only some vertices survive projection.
const clipped = process.env.ROTATE_CLIPPED === '1'

for (const [dims, layers] of [[5, 1], [5, 3], [5, 5], [4, 2], [3, 1]]) {
  const domain = [-3.5, 3.5, -3.5, 3.5, -3.5, 3.5]
  const axes = [0, 1, 2], zero = Array(dims).fill(0)
  const center = Array(5).fill(0)
  if (clipped) {
    center[0] = 0.27
    center[2] = -0.13
  }
  const angles = Array(10).fill(0)
  angles[4] = 20 * rad
  angles[6] = 35 * rad
  const dist = dims === 3 ? 0 : 3.5 * 0.6 / 0.4
  const vars = Array.from({ length: dims === 3 ? 2 : dims }, (_, i) => 't' + (i + 1))
  const source = dims === 3 ? '(t_1,t_2,t_1^2+t_2^2)' : '(' + vars.map(v => 't_' + v[1]).join(',') + ')'
  const initial = core.plot(source, domain, 150, 64, vars.join(','), vars.flatMap(() => [-1, 1]),
    '', [], '', dims, axes, zero, Array(2 * dims).fill(NaN), '', [], 16, angles, center, dist, 0, false, false, layers, false, 1)
  const shape = initial.take_shape()
  initial.free()
  if (clipped) domain.splice(0, 2, -0.25, 0.25)
  const times = [], copies = [], hash = createHash('sha256')
  let triangles, savedBytes = 0, previous
  for (let i = -6; i < frames; i++) {
    angles[dims === 3 ? 0 : 2] = (20 + i * 1.5) * rad
    const start = performance.now()
    const mesh = shape.project(domain, dims, axes, angles, center, dist)
    const projected = performance.now()
    const side = shape.regular_grid_side?.(mesh) ?? 0
    const positions = mesh.take_positions()
    const indices = side ? gridIndices(side, positions.length / 3) : mesh.take_indices()
    if (clipped && i === -6 && (side || indices.some(k => 3 * k >= positions.length))) throw Error('invalid clipped grid')
    if (side && i === -6) {
      const expected = mesh.take_indices()
      if (indices.length !== expected.length || indices.some((k, j) => k !== expected[j])) throw Error('格子の三角形に差')
    }
    savedBytes = previous === indices ? indices.byteLength : 0
    previous = indices
    const data = [positions, mesh.take_normals(), indices, mesh.take_lod_indices(), mesh.take_grid_coords(), mesh.take_outline()]
    mesh.free()
    const end = performance.now()
    if (i < 0) continue
    triangles = data[2].length / 3
    if (!triangles) throw Error(source)
    for (const a of data) hash.update(a)
    times.push(projected - start)
    copies.push(end - projected)
  }
  shape.free()
  console.log({ dims, layers, triangles, savedBytes, projectMs: median(times), copyMs: median(copies), hash: hash.digest('hex').slice(0, 16) })
}
