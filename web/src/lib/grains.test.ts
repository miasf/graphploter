// 色の粒: 置く所・値・足し合わせが積分に近いこと、値のある所の縁の箱
import * as THREE from 'three'
import { emptyLevel, shellLevels, shellPlaces } from './shellMaterial.ts'
import { grainHit, pickGrains } from './grains.ts'
import { definedBounds, levelHit, openCorner, placeSheets, solidHit } from './solidMaterial.ts'
import { createVolumeUniforms, volumeTexture } from './volumeMaterial.ts'

let failures = 0
function check(name: string, ok: boolean, detail: unknown = '') {
  if (!ok) {
    failures++
    console.error(`✗ ${name} ${JSON.stringify(detail)}`)
  }
}
const n = 41
const [lo, hi] = [[-2, -1, 0], [2, 1, 2]]
const at = (i: number) => [i % n, Math.floor(i / n) % n, Math.floor(i / n / n)].map((k, a) => lo[a] + ((hi[a] - lo[a]) * k) / (n - 1))
const make = (f: (p: number[]) => number) => Float32Array.from({ length: n ** 3 }, (_, i) => f(at(i)))

// 1 次式は補間がちょうど。立方体は 1 辺 4/14
const g = pickGrains(make(([x, y, z]) => 1 + 2 * x - y + 3 * z), n, lo, hi)!
check('粒の数', g.value.length === 14 * 7 * 7, g.value.length)
check('値', [...g.value].every((v, i) => Math.abs(v - (1 + 2 * g.at[3 * i] - g.at[3 * i + 1] + 3 * g.at[3 * i + 2])) < 1e-5))
const sum = [...g.value].reduce((s, v) => s + v, 0) * g.cell ** 3
check('足し合わせ = 積分 ∭(1 + 2x − y + 3z) dV = 64', Math.abs(sum - 64) < 1e-3, sum)
// 領域の外には置かない
const ball = pickGrains(make(([x, y, z]) => (x * x + y * y + (z - 1) ** 2 < 0.8 ? 1 : NaN)), n, lo, hi)!
check('領域の中だけ', ball.value.length > 50 && [...ball.value].every((_, i) => ball.at[3 * i] ** 2 + ball.at[3 * i + 1] ** 2 + (ball.at[3 * i + 2] - 1) ** 2 < 0.8), ball.value.length)
// 複素数の格子: 実部・虚部を補間してから絶対値にする（|f| を補間しない）
const w = (p: number[]) => [1 + p[0], p[1] - p[2]]
const c = pickGrains(Float32Array.from({ length: 2 * n ** 3 }, (_, i) => w(at(i >> 1))[i & 1]), n, lo, hi)!
check('複素数の粒', c.value.length === g.value.length && c.z!.length === 2 * c.value.length && [...c.value].every((v, i) => { const [x, y] = w([c.at[3 * i], c.at[3 * i + 1], c.at[3 * i + 2]]); return Math.abs(c.z![2 * i] - x) < 1e-5 && Math.abs(c.z![2 * i + 1] - y) < 1e-5 && Math.abs(v - Math.hypot(x, y)) < 1e-5 }))
check('実数の粒に偏角は無い', g.z === undefined)

const b = definedBounds(make(([x, y, z]) => Math.hypot(x, y, z - 1) - 0.5), n, lo, hi)!
check('値のある所を囲む箱', b[0].every((v, a) => v <= [-0.5, -0.5, 0.5][a] && v > [-0.8, -0.7, 0.3][a]) && b[1].every((v, a) => v >= [0.5, 0.5, 1.5][a] && v < [0.8, 0.7, 1.7][a]), b)
check('どこにも無い', definedBounds(make(() => 1), n, lo, hi) === null)

// 切り開く角: 視点の側。少し越えただけでは替えない
const u = createVolumeUniforms(volumeTexture(new Float32Array(8), 2))
const [L, H] = [new THREE.Vector3(-1, -1, -1), new THREE.Vector3(1, 1, 1)]
check('初めて', openCorner(u, L, H, new THREE.Vector3(5, -5, 3), 0.25) && u.uOpenSide.value.equals(new THREE.Vector3(1, -1, 1)) && u.uOpenAt.value.equals(new THREE.Vector3(0.5, -0.5, 0.5)))
check('同じ所なら書き換えない', !openCorner(u, L, H, new THREE.Vector3(5, -5, 3), 0.25))
check('少し越えても、そのまま', !openCorner(u, L, H, new THREE.Vector3(-0.3, -5, 3), 0.25))
check('大きく越えたら替える', openCorner(u, L, H, new THREE.Vector3(-3, -5, 3), 0.25) && u.uOpenSide.value.x === -1 && u.uOpenAt.value.x === -0.5)
check('深さ 0 は開かない', openCorner(u, L, H, new THREE.Vector3(-3, -5, 3), 0) && u.uOpenSide.value.x === 0)
// 押した点の値: 箱の外側の面・切り口の面・曲がった縁
{
  const values = make(([x, y, z]) => 1 + 2 * x - y + 3 * z)
  const w = createVolumeUniforms(volumeTexture(values, n))
  for (const b of [w.uBoxMin, w.uRayMin]) b.value.fromArray(lo)
  for (const b of [w.uBoxMax, w.uRayMax]) b.value.fromArray(hi)
  const down = (x: number, y: number) => new THREE.Ray(new THREE.Vector3(x, y, 9), new THREE.Vector3(1e-9, 1e-9, -1).normalize())
  const [L2, H2] = [new THREE.Vector3().fromArray(lo), new THREE.Vector3().fromArray(hi)]
  openCorner(w, L2, H2, new THREE.Vector3(9, 9, 9), 0.5)
  const f = (p: THREE.Vector3) => 1 + 2 * p.x - p.y + 3 * p.z
  const top = solidHit(down(-1, 0.5), w, { n, values })!
  check('外側の面', Math.abs(top.point.z - 2) < 1e-6 && Math.abs(top.value - f(top.point)) < 1e-4, top)
  const floor = solidHit(down(1, 0.5), w, { n, values })!
  check('切り口の底', Math.abs(floor.point.z - 1) < 1e-3 && Math.abs(floor.value - f(floor.point)) < 1e-4, floor)
  check('外れ', solidHit(down(5, 0), w, { n, values }) === null)
  const edge = make(([x, y, z]) => Math.hypot(x, y, z - 1) - 0.8)
  const part = values.map((v, i) => (edge[i] < 0 ? v : NaN))
  openCorner(w, L2, H2, new THREE.Vector3(9, 9, 9), 0)
  const round = solidHit(down(0.3, 0.1), w, { n, values: part, edge })!
  check('球の縁', Math.abs(Math.hypot(round.point.x, round.point.y, round.point.z - 1) - 0.8) < 0.01 && Math.abs(round.value - f(round.point)) < 1e-3, round)
  // 3 断面: 上から見て、横の面（z = 0.5）に当たる。値の無い所は通り抜ける
  check('3 断面を置く', placeSheets(w, [0.2, 0.3, 0.5]) && !placeSheets(w, [0.2, 0.3, 0.5]) && w.uOpenSide.value.x === 0)
  const sheet = solidHit(down(-0.4, 0.1), w, { n, values })!
  check('3 断面の横の面', Math.abs(sheet.point.z - 0.5) < 1e-6 && Math.abs(sheet.value - f(sheet.point)) < 1e-4, sheet)
  check('値の無い所の面は無い', solidHit(down(-1.5, 0.1), w, { n, values: part, edge }) === null)
  w.uPlanes.value = 0
  // 透かし: 上から見て初めの目盛りの面（1 + 2x − y + 3z は上ほど大きいので、箱の上の面での値のすぐ下の目盛り）
  w.uShells.value.set([-2, 0, 2, 4, 6])
  w.uShellCount.value = 5
  w.uRange.value.set(-20, 20)
  const shell = levelHit(down(0.5, 0.5), w, { n, values })!
  check('透かし', shell.value === 6 && Math.abs(f(shell.point) - 6) < 1e-3, shell)
  const ball1 = grainHit(down(g.at[0], g.at[1]), g, [-12, 12])!
  check('粒', Math.abs(ball1.point.x - g.at[0]) < 1e-6 && g.value.includes(ball1.value), ball1)
}
// 殻の値: 等間隔で足りればそのまま、値が偏る・一部しか見えないときも 3 枚以上
{
  const grid = (f: (r: number) => number) => Float32Array.from({ length: 4000 }, (_, k) => f(10 * Math.cbrt((k + 0.5) / 4000))).sort()
  const line2 = Float32Array.from({ length: 4000 }, (_, k) => -3 + (6 * k) / 3999)
  check('等間隔', String(shellLevels(line2, [-3, 3], 0.5, 0)) === '-3,-2,-1,0,1,2,3', shellLevels(line2, [-3, 3], 0.5, 0))
  const steep = shellLevels(grid((r) => 1 / r ** 2), [0.01, 1.4], 0.1, 0)
  check('1/r² でも足りる', steep.length >= 3 && steep[0] < 0.03, steep)
  const zoom = shellLevels(Float32Array.from({ length: 4000 }, (_, k) => 0.51 + (0.03 * k) / 3999), [-3, 3], 0.5, 0)
  check('一部しか見えないとき', zoom.length >= 3 && zoom.every((v) => v > 0.5099 && v < 0.5401), zoom)
  // 狭い所にだけ山のある式: 値の変わらない空間は除き、山の中を外から頂上の近くまで分ける
  const lump = shellLevels(grid((r) => Math.exp(-(r ** 2))), [0, 1], 0.1, 0)
  check('狭い山', lump.length >= 4 && lump[0] < 0.05 && lump.at(-1)! >= 0.5 && lump[0] > 0.001, lump)
  const both = shellLevels(Float32Array.from({ length: 8000 }, (_, k) => { const r = 6 * Math.cbrt((k + 0.5) / 8000), u = 2 * ((k * 0.618034) % 1) - 1; return r * u * Math.exp(-(r ** 2)) }).sort(), [-0.43, 0.43], 0.1, 0)
  check('山と谷', both.filter((v) => v > 0.001).length >= 2 && both.filter((v) => v < -0.001).length >= 2, both)
  const calm = emptyLevel(grid((r) => 3 + Math.exp(-(r ** 2))), [3, 4])
  check('まわりの値', !!calm && Math.abs(calm.base - 3) < 1e-3 && emptyLevel(line2, [-3, 3]) === null && emptyLevel(grid((r) => 1 / r ** 2), [0.01, 1.4]) === null, calm)
  check('前の殻を保つ', String(shellLevels(line2, [-3, 3], 0.5, 0, [-1.5, 0, 1.5])) === '-1.5,0,1.5')
  check('一定の値には無い', shellLevels(new Float32Array(50).fill(2), [2, 2], 0, 0).length === 0)
  check('等間隔の殻は直線の目盛り', shellPlaces([-2, 0, 2], [-3, 3]) === null)
  check('不等間隔の殻は等しく並べる', String(shellPlaces([1, 2, 10], [0, 40])) === '0.25,0.5,0.75')
  check('0 の場所は変えない', String(shellPlaces([-1, 0, 5], [-10, 10])) === '0.25,0.5,0.75')
  check('段の境', String(shellLevels(line2, [-3, 3], 0.5, 2)) === '-2,0,2')
}
if (failures) throw new Error(`${failures} 件`)
console.log('grains.test.ts: 全部通った')
