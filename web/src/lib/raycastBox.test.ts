// 光線の箱（raycastMaterial.ts）が、表示範囲のどの端を変えても作り直されるか（GPU を使わない部分）
import { createRaycastUniforms, rayBoxKey, raycastMesh } from './raycastMaterial.ts'
import * as THREE from 'three'

let failures = 0
const check = (name: string, ok: boolean) => {
  if (!ok) {
    failures++
    console.error(`✗ ${name}`)
  }
}
const box = { xmin: -10, xmax: 10, ymin: -10, ymax: 10, zmin: -6, zmax: 6 }
check('同じ範囲なら同じ鍵', rayBoxKey(box) === rayBoxKey({ ...box }))
for (const k of ['xmin', 'xmax', 'ymin', 'ymax', 'zmin', 'zmax'] as const) check(`${k} を変えると鍵が変わる`, rayBoxKey(box) !== rayBoxKey({ ...box, [k]: box[k] / 2 }))
// 桁の区切りを取り違えない（1, 23 と 12, 3）
check('隣の端と混ざらない', rayBoxKey({ ...box, xmin: 1, xmax: 23 }) !== rayBoxKey({ ...box, xmin: 12, xmax: 3 }))

const ray = createRaycastUniforms()
const m = raycastMesh(new THREE.MeshStandardMaterial(), ray, { ...box, xmin: -2, xmax: 3 })
m.geometry.computeBoundingBox()
check('箱の形と uniform が同じ範囲', m.geometry.boundingBox!.min.x === -2 && m.geometry.boundingBox!.max.x === 3 && ray.uBoxLo.value.x === -2 && ray.uBoxHi.value.x === 3)

if (failures > 0) throw new Error(`${failures} 件の失敗`)
console.log('raycastBox: すべて成功')
