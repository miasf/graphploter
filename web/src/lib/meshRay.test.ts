// meshRay.ts: three.js の raycast と同じ交点になること・速いこと。実行: npm test -- meshRay
import * as THREE from 'three'
import { fastRaycast, rayTriangles } from './meshRay.ts'

let failures = 0
const check = (name: string, ok: boolean, more = '') => {
  if (!ok) {
    failures++
    console.log(`NG  ${name} ${more}`)
  }
}

const mat = new THREE.MeshBasicMaterial({ side: THREE.DoubleSide })
const wavy = (g: THREE.BufferGeometry) => {
  const p = g.getAttribute('position')
  for (let k = 0; k < p.count; k++) p.setZ(k, p.getZ(k) + 0.3 * Math.sin(5 * p.getX(k)) * Math.cos(4 * p.getY(k)))
  return g
}
const shapes: [string, THREE.BufferGeometry][] = [
  ['結び目', new THREE.TorusKnotGeometry(1, 0.35, 200, 32)],
  ['波', wavy(new THREE.PlaneGeometry(4, 4, 90, 90))],
  ['番号の無い面', new THREE.TorusKnotGeometry(1, 0.35, 80, 12).toNonIndexed()],
]
// 決まった種の乱数（毎回同じ光線）
let seed = 12345
const rnd = () => (seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648
for (const [name, geo] of shapes) {
  const slow = new THREE.Mesh(geo, mat)
  slow.position.set(0.3, -0.2, 0.1)
  slow.rotation.set(0.4, 0.7, -0.2)
  slow.scale.set(1.2, 0.8, 1.5)
  slow.updateMatrixWorld()
  const fast = slow.clone()
  fast.raycast = fastRaycast
  fast.updateMatrixWorld()
  let met = 0
  for (let k = 0; k < 300; k++) {
    const from = new THREE.Vector3(rnd() - 0.5, rnd() - 0.5, rnd() - 0.5).normalize().multiplyScalar(6)
    const to = new THREE.Vector3(rnd() - 0.5, rnd() - 0.5, rnd() - 0.5).multiplyScalar(2)
    const ray = new THREE.Raycaster(from, to.sub(from).normalize())
    const a = ray.intersectObject(slow)
    const b = ray.intersectObject(fast)
    met += a.length
    check(`${name} の交点の数`, a.length === b.length, `${a.length} と ${b.length}`)
    a.forEach((h, i) => check(`${name} の交点`, !!b[i] && h.point.distanceTo(b[i].point) < 1e-5 && Math.abs(h.distance - b[i].distance) < 1e-5))
  }
  check(`${name} に当たる光線がある`, met > 100, String(met))
}
// 軸に平行な光線（向きの成分が 0）と、描く範囲（drawRange）
const flat = new THREE.PlaneGeometry(2, 2, 40, 40)
check('軸に平行', rayTriangles(flat, [0.01, 0.02, 5], [0, 0, -1])!.length === 1)
check('箱の外', rayTriangles(flat, [3, 0, 5], [0, 0, -1])!.length === 0)
check('後ろ', rayTriangles(flat, [0.01, 0.02, -5], [0, 0, -1])!.length === 0)
flat.setDrawRange(0, 3)
check('描いていない三角形には当たらない', rayTriangles(flat, [0.01, 0.02, 5], [0, 0, -1])!.length === 0)
// 頂点を書き換えたら、箱を作り直す
flat.setDrawRange(0, Infinity)
flat.translate(10, 0, 0)
flat.getAttribute('position').needsUpdate = true
check('動かした後', rayTriangles(flat, [10.01, 0.02, 5], [0, 0, -1])!.length === 1 && rayTriangles(flat, [0.01, 0.02, 5], [0, 0, -1])!.length === 0)
// 値の無い頂点
const hole = new THREE.PlaneGeometry(2, 2, 4, 4)
hole.getAttribute('position').setX(0, NaN)
check('NaN の頂点があっても、ほかの三角形に当たる', rayTriangles(hole, [0.6, -0.55, 5], [0, 0, -1])!.length === 1)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('meshRay.ts: すべて成功')
