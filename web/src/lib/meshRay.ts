/**
 * 三角形の多い面と光線 1 本の交点（カーソルの下の図形を探す）。three.js の Mesh.raycast は三角形を 1 枚ずつ、属性の読み出しの関数を
 * 通して全部調べるので、150 万枚で 100 ms かかり、拡大の始めのコマが止まっていた。
 * ここでは続いた三角形 CHUNK 枚ごとに囲む箱を 1 回だけ作り、光線が通る箱の三角形だけを、配列を直に読んで調べる。答えは同じ
 */
import * as THREE from 'three'

const CHUNK = 256
type Chunks = { pos: THREE.BufferAttribute; posVersion: number; index: THREE.BufferAttribute | null; indexVersion: number; boxes: Float32Array }
const cache = new WeakMap<THREE.BufferGeometry, Chunks>()

/** 三角形 CHUNK 枚ごとの箱（x・y・z の最小、最大）。面が変わるまで使い回す */
function chunksOf(geo: THREE.BufferGeometry): Chunks | null {
  const pos = geo.getAttribute('position') as THREE.BufferAttribute | undefined
  if (!pos || !(pos.array instanceof Float32Array) || pos.itemSize !== 3 || (pos as unknown as { isInterleavedBufferAttribute?: boolean }).isInterleavedBufferAttribute) return null
  const index = geo.index
  const old = cache.get(geo)
  if (old && old.pos === pos && old.posVersion === pos.version && old.index === index && old.indexVersion === (index?.version ?? 0)) return old
  const p = pos.array
  const ix = index?.array
  const n = Math.floor((ix ? ix.length : pos.count) / 3)
  const count = Math.ceil(n / CHUNK)
  const boxes = new Float32Array(6 * count)
  for (let c = 0; c < count; c++) {
    let x0 = Infinity, y0 = Infinity, z0 = Infinity, x1 = -Infinity, y1 = -Infinity, z1 = -Infinity
    for (let k = 3 * c * CHUNK, end = Math.min(3 * n, k + 3 * CHUNK); k < end; k++) {
      const v = 3 * (ix ? ix[k] : k)
      const x = p[v], y = p[v + 1], z = p[v + 2]
      // 値の無い頂点（NaN）は、どの比べも偽になって箱に入らない
      if (x < x0) x0 = x
      if (x > x1) x1 = x
      if (y < y0) y0 = y
      if (y > y1) y1 = y
      if (z < z0) z0 = z
      if (z > z1) z1 = z
    }
    boxes.set([x0, y0, z0, x1, y1, z1], 6 * c)
  }
  const made = { pos, posVersion: pos.version, index, indexVersion: index?.version ?? 0, boxes }
  cache.set(geo, made)
  return made
}

/** 光線を通す前に、箱だけ作っておく（150 万枚で 30 ms。手が空いたときに呼ぶ） */
export function prepareRaycast(geo: THREE.BufferGeometry) {
  chunksOf(geo)
}

/** 光線 o + t d が当たる三角形の、番号と t（裏表とも。並びは三角形の番号の順） */
export function rayTriangles(geo: THREE.BufferGeometry, o: ArrayLike<number>, d: ArrayLike<number>): { tri: number; t: number }[] | null {
  const made = chunksOf(geo)
  if (!made) return null
  const { boxes } = made
  const p = made.pos.array as Float32Array
  const ix = made.index?.array
  const total = ix ? ix.length : made.pos.count
  const first = Math.ceil(geo.drawRange.start / 3)
  const last = Math.min(Math.floor(total / 3), Math.floor((geo.drawRange.start + geo.drawRange.count) / 3))
  const [ox, oy, oz] = [o[0], o[1], o[2]]
  const [dx, dy, dz] = [d[0], d[1], d[2]]
  const [ux, uy, uz] = [1 / dx, 1 / dy, 1 / dz]
  const out: { tri: number; t: number }[] = []
  for (let c = Math.floor(first / CHUNK); c * CHUNK < last; c++) {
    const b = 6 * c
    if (!(boxes[b] <= boxes[b + 3])) continue
    // 箱と光線（向きの成分が 0 で端の上にいるときの NaN は、Math.min・max に入れずに「通る」とみなす）
    let near = 0
    let far = Infinity
    for (let a = 0; a < 3; a++) {
      const u = a === 0 ? ux : a === 1 ? uy : uz
      const e = a === 0 ? ox : a === 1 ? oy : oz
      const s = (boxes[b + a] - e) * u
      const t = (boxes[b + a + 3] - e) * u
      const lo = s < t ? s : t
      const hi = s < t ? t : s
      if (lo > near) near = lo
      if (hi < far) far = hi
    }
    // 丸めで端の三角形を落とさないように、少し広げて比べる
    if (near > far * (1 + 1e-6) + 1e-12) continue
    for (let k = Math.max(first, c * CHUNK), end = Math.min(last, (c + 1) * CHUNK); k < end; k++) {
      const i = 3 * (ix ? ix[3 * k] : 3 * k)
      const j = 3 * (ix ? ix[3 * k + 1] : 3 * k + 1)
      const l = 3 * (ix ? ix[3 * k + 2] : 3 * k + 2)
      const ax = p[i], ay = p[i + 1], az = p[i + 2]
      const e1x = p[j] - ax, e1y = p[j + 1] - ay, e1z = p[j + 2] - az
      const e2x = p[l] - ax, e2y = p[l + 1] - ay, e2z = p[l + 2] - az
      const qx = dy * e2z - dz * e2y, qy = dz * e2x - dx * e2z, qz = dx * e2y - dy * e2x
      const det = e1x * qx + e1y * qy + e1z * qz
      if (det === 0) continue
      const inv = 1 / det
      const sx = ox - ax, sy = oy - ay, sz = oz - az
      const u = (sx * qx + sy * qy + sz * qz) * inv
      if (!(u >= 0 && u <= 1)) continue
      const rx = sy * e1z - sz * e1y, ry = sz * e1x - sx * e1z, rz = sx * e1y - sy * e1x
      const v = (dx * rx + dy * ry + dz * rz) * inv
      if (!(v >= 0 && u + v <= 1)) continue
      const t = (e2x * rx + e2y * ry + e2z * rz) * inv
      if (t >= 0) out.push({ tri: k, t })
    }
  }
  return out
}

const inverse = new THREE.Matrix4()
const local = new THREE.Ray()

/** 面の Mesh の raycast の置き換え（mesh.raycast = fastRaycast）。配列の形が違う面では three.js のものに任せる */
export function fastRaycast(this: THREE.Mesh, raycaster: THREE.Raycaster, hits: THREE.Intersection[]) {
  inverse.copy(this.matrixWorld).invert()
  local.copy(raycaster.ray).applyMatrix4(inverse)
  const found = rayTriangles(this.geometry, local.origin.toArray(), local.direction.toArray())
  if (!found) return THREE.Mesh.prototype.raycast.call(this, raycaster, hits)
  for (const { tri, t } of found) {
    const point = local.at(t, new THREE.Vector3()).applyMatrix4(this.matrixWorld)
    const distance = raycaster.ray.origin.distanceTo(point)
    if (distance < raycaster.near || distance > raycaster.far) continue
    hits.push({ distance, point, object: this, faceIndex: tri })
  }
}
