// 4 次元以上の見方での値の格子: 格子の座標 → 画面の射影変換（ndPlace.ts の place）と、画面の視線を格子の座標に直す gridRay（volumeMaterial.ts）
import * as THREE from 'three'
import { placeInWorld, placePoint, type Placement } from './ndPlace.ts'
import type { MeshData } from './types.ts'
import { gridRay } from './volumeMaterial.ts'

let failures = 0
function check(name: string, ok: boolean, got: unknown = '') {
  if (ok) return
  failures++
  console.error(`✗ ${name}`, got)
}
const none = new Float32Array(0)
const volume = { n: 2, values: new Float32Array(8) }
const mesh = { positions: none, normals: none, gridCoords: none, complexValues: none, indices: new Uint32Array(0), volume } as unknown as MeshData
// xw 平面で 40° 回し、w = 1.5 の断面を視点 D = 9 から見る
const [c, s, D, w] = [Math.cos(0.7), Math.sin(0.7), 9, 1.5]
const m: Placement = { rows: [[c, 0, 0, -s * w], [0, 1, 0, 0], [0, 0, 1, 0]], depth: [s / D, 0, 0, (c * w) / D], same: false }
const out = placeInWorld(m, null, mesh).volume!
check('格子はそのまま使う', out.values === volume.values && out.place?.length === 16)
const place = new THREE.Matrix4().fromArray(out.place!).transpose()
for (const p of [[1, 2, 3], [-4, 0.5, 2], [5, -5, -1]] as const) {
  const q = new THREE.Vector3(...p).applyMatrix4(place)
  check('面の頂点と同じ所へ写る', placePoint(m, p[0], p[1], p[2]).every((v, k) => Math.abs(v - q.getComponent(k)) < 1e-9), [p, q])
}
// 画面の視線を格子の座標に直すと、同じ点を通る
const [lo, hi] = [new THREE.Vector3(-5, -5, -5), new THREE.Vector3(5, 5, 5)]
for (const eye of [new THREE.Vector3(12, -20, 9), new THREE.Vector3(4000, -9000, 3000)]) for (const p of [[1, 2, 3], [-4, 0.5, 2]] as const) {
  const at = new THREE.Vector3(...p)
  const seen = at.clone().applyMatrix4(place)
  const ray = gridRay(new THREE.Ray(eye, seen.clone().sub(eye).normalize()), place, lo, hi)
  check('視線が同じ点を通る', ray.distanceToPoint(at) < 1e-6, [eye, p, ray.distanceToPoint(at)])
  check('点は視線の前にある', at.clone().sub(ray.origin).dot(ray.direction) > 0)
}
// 回していない・断面の奥行きが 0 なら、置き直さない
const still: Placement = { rows: [[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 1, 0]], depth: [0, 0, 0, 0], same: true }
check('動かさないとき', placeInWorld(still, null, mesh).volume?.place === undefined)
if (failures) throw new Error(`volumePlace.test.ts: ${failures} 個失敗`)
console.log('volumePlace.test.ts: 全部通った')
