import type * as THREE from 'three'
import type { MeshData } from './types.ts'

// 同じ一辺・頂点数の格子は回転しても頂点番号が同じ。参照を持つのは表示中の図形だけにする。
const grids = new Map<string, WeakRef<Uint32Array>>()

/** core/src/mesh.rs の grid_tris と同じ並び。各面の境目をまたいでつながない。 */
export function gridIndices(side: number, vertices: number): Uint32Array {
  const key = side + '/' + vertices
  const found = grids.get(key)?.deref()
  if (found) return found
  const sheet = side * side
  const cells = side - 1
  const out = new Uint32Array(vertices / sheet * cells * cells * 6)
  let k = 0
  for (let base = 0; base < vertices; base += sheet) {
    for (let j = 0; j < cells; j++) {
      for (let i = 0; i < cells; i++) {
        const a = base + j * side + i
        const c = a + side
        out[k++] = a
        out[k++] = a + 1
        out[k++] = c + 1
        out[k++] = a
        out[k++] = c + 1
        out[k++] = c
      }
    }
  }
  for (const [key, ref] of grids) if (!ref.deref()) grids.delete(key)
  grids.set(key, new WeakRef(out))
  return out
}

type Grid = Pick<MeshData, 'positions' | 'normals' | 'gridCoords' | 'complexValues' | 'indices' | 'lodIndices' | 'lod'>

/** 位置などの配列だけを入れ替える。頂点番号を共有する通常版と粗い版の GPU バッファを保つ。 */
export function updateGrid(geo: THREE.BufferGeometry, mesh: Grid): boolean {
  if (geo.index?.array !== mesh.indices || mesh.lod) return false
  const lod = geo.userData.lod as THREE.BufferGeometry | undefined
  if ((lod?.index?.count ?? 0) !== mesh.lodIndices.length) return false
  const pos = geo.getAttribute('position') as THREE.BufferAttribute
  const normal = geo.getAttribute('normal') as THREE.BufferAttribute
  const grid = geo.getAttribute('gridCoord') as THREE.BufferAttribute
  const color = geo.getAttribute('complexValue') as THREE.BufferAttribute
  if (grid === pos || color !== pos || mesh.complexValues.length ||
      pos.array.length !== mesh.positions.length || normal.array.length !== mesh.normals.length ||
      grid.array.length !== mesh.gridCoords.length || (lod && lod.getAttribute('position') !== pos)) return false
  pos.array = mesh.positions
  normal.array = mesh.normals
  grid.array = mesh.gridCoords
  pos.needsUpdate = normal.needsUpdate = grid.needsUpdate = true
  geo.boundingSphere = geo.boundingBox = null
  if (lod) lod.boundingSphere = lod.boundingBox = null
  return true
}
