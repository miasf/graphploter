import * as THREE from 'three'
import { gridIndices, updateGrid } from './rotationGrid.ts'

const indices = gridIndices(2, 8)
if (indices.join() !== '0,1,3,0,3,2,4,5,7,4,7,6') throw Error('面の向き・つなぎ目')
if (gridIndices(2, 8) !== indices || gridIndices(2, 4) === indices) throw Error('格子の再利用')
const geo = new THREE.BufferGeometry()
const lod = new THREE.BufferGeometry()
geo.userData.lod = lod
for (const key of ['position', 'normal', 'gridCoord']) {
  const attr = new THREE.BufferAttribute(new Float32Array(24), 3)
  geo.setAttribute(key, attr)
  lod.setAttribute(key, attr)
}
geo.setAttribute('complexValue', geo.getAttribute('position'))
geo.setIndex(new THREE.BufferAttribute(indices, 1))
lod.setIndex(new THREE.BufferAttribute(indices.slice(0, 6), 1))
geo.computeBoundingSphere()
lod.computeBoundingBox()
const mesh = {
  indices, lodIndices: indices.slice(0, 6), lod: null,
  positions: new Float32Array(24).fill(1), normals: new Float32Array(24).fill(2),
  gridCoords: new Float32Array(24).fill(3), complexValues: new Float32Array(),
}
if (!updateGrid(geo, mesh)) throw Error('再利用できない')
if (geo.boundingSphere || lod.boundingBox || geo.index?.version !== 0 || lod.index?.version !== 0) throw Error('境界・頂点番号')
for (const [key, arr] of [['position', mesh.positions], ['normal', mesh.normals], ['gridCoord', mesh.gridCoords]] as const) {
  const a = geo.getAttribute(key) as THREE.BufferAttribute
  if (a.array !== arr || a.version !== 1 || lod.getAttribute(key) !== a) throw Error(key)
}
if (updateGrid(geo, { ...mesh, indices: indices.slice() })) throw Error('違う格子を再利用')
if (updateGrid(geo, { ...mesh, complexValues: mesh.normals })) throw Error('色の属性が変わっても再利用')
if (updateGrid(geo, { ...mesh, lodIndices: new Uint32Array() })) throw Error('粗い版がなくても再利用')
console.log('rotationGrid: ok')
