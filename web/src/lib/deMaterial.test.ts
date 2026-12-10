// deMaterial.ts（文書 3 の I3: 3D のフラクタルの光線）の、GPU を使わない部分のテスト
import * as THREE from 'three'
import { createDeUniforms, deBox, deInfoOf, deRayRange, setDeInfo } from './deMaterial.ts'

let failures = 0
function check(name: string, ok: boolean, detail = '') {
  if (!ok) {
    failures++
    console.error(`✗ ${name} ${detail}`)
  }
}
const near = (a: number, b: number, eps = 1e-12) => Math.abs(a - b) <= eps

// 計算エンジンの fractal3d_info を読む
const menger = deInfoOf([0, 3, 0, 1.2])!
check('メンガーを読む', menger.kind === 0 && menger.a === 3 && menger.half === 1.2)
const bulb = deInfoOf(new Float64Array([1, 8, 10, 1.2145]))!
check('マンデルバルブを読む', bulb.kind === 1 && bulb.a === 8 && bulb.b === 10)
check('空・知らない種類は読まない', deInfoOf([]) === undefined && deInfoOf([2, 1, 1, 1]) === undefined)

// 箱は [-h, h]³ と表示範囲の重なり
const big = { xmin: -5, xmax: 5, ymin: -5, ymax: 5, zmin: -5, zmax: 5 }
const b1 = deBox(menger, big)!
check('大きな表示範囲では [-h, h]³', b1.lo.every((v) => v === -1.2) && b1.hi.every((v) => v === 1.2))
const b2 = deBox(menger, { xmin: 0, xmax: 5, ymin: -0.5, ymax: 0.5, zmin: -5, zmax: 5 })!
check('表示範囲で切る', b2.lo[0] === 0 && b2.hi[0] === 1.2 && b2.lo[1] === -0.5 && b2.hi[1] === 0.5)
check('重ならなければ null', deBox(menger, { xmin: 2, xmax: 5, ymin: -5, ymax: 5, zmin: -5, zmax: 5 }) === null)

// 深さ・べき・回数の uniform（int に入る大きさにする。上限は付けない）
const u = createDeUniforms()
setDeInfo(u, menger)
check('深さ', u.uDepth.value === 3)
setDeInfo(u, { kind: 0, a: 1e12, b: 0, half: 1.2 })
check('大きな深さは int の大きさまで', u.uDepth.value === 2147483647)
setDeInfo(u, bulb)
check('べき・回数', u.uPower.value === 8 && u.uBulbIters.value === 10)

// 光線の区間（箱・手前の面・切り口。GLSL の deRange と同じ）
u.uBoxLo.value.set(-1, -1, -1)
u.uBoxHi.value.set(1, 1, 1)
u.uNear.value = 0.1
const o = new THREE.Vector3(0, 0, 5)
const d = new THREE.Vector3(0, 0, -1)
const r = deRayRange(o, d, u)!
check('箱の区間', near(r[0], 4) && near(r[1], 6), JSON.stringify(r))
check('箱を外れる光線', deRayRange(new THREE.Vector3(3, 0, 5), d, u) === null)
// 切り口 z ≤ 0 を残す（n = (0, 0, −1), c = 0）: 光線は z = 0 から始まる
u.uCutOn.value = 1
u.uCut.value.set(0, 0, -1, 0)
const rc = deRayRange(o, d, u)!
check('切り口で始まりが遅れる', near(rc[0], 5) && near(rc[1], 6), JSON.stringify(rc))
// 切り口 z ≥ 0 を残す: 光線は z = 0 で終わる
u.uCut.value.set(0, 0, 1, 0)
const rd = deRayRange(o, d, u)!
check('切り口で終わりが早まる', near(rd[0], 4) && near(rd[1], 5), JSON.stringify(rd))

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('deMaterial.ts: すべて成功')
