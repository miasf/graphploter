// 点線の模様の位置。three の computeLineDistances は、線の端からの長さを単精度のまま足すので、端で 10¹² まで飛ぶ曲線
// （1 − e^{−x} など）では、見えている所の模様の桁が落ちて線が切れ切れになる。倍精度で足し、点線の周期の余りを渡す
import * as THREE from 'three'
import type { LineSegments2 } from 'three/examples/jsm/lines/LineSegments2.js'

/** 線分ごとの (始まり, 終わり) の長さ。`ends` は線分 1 本に 6 つの数（両端の x, y, z） */
export function dashDistances(ends: ArrayLike<number>, period: number): Float32Array {
  const n = Math.floor(ends.length / 6)
  const out = new Float32Array(2 * n)
  let from = 0
  for (let k = 0; k < n; k++) {
    const at = 6 * k
    const length = Math.hypot(ends[at + 3] - ends[at], ends[at + 4] - ends[at + 1], ends[at + 5] - ends[at + 2])
    out[2 * k] = from
    out[2 * k + 1] = from + length
    const next = from + length
    from = Number.isFinite(next) && period > 0 ? next % period : 0
  }
  return out
}

/** 点線の材質を付けた線に、模様の位置を付ける（材質の dashSize・gapSize を決めてから呼ぶ） */
export function placeDashes(line: LineSegments2) {
  const start = line.geometry.getAttribute('instanceStart') as THREE.InterleavedBufferAttribute | undefined
  if (!start) return
  const { dashSize, gapSize, dashScale } = line.material
  const both = new THREE.InstancedInterleavedBuffer(dashDistances(start.data.array, (dashSize + gapSize) / (dashScale || 1)), 2, 1)
  line.geometry.setAttribute('instanceDistanceStart', new THREE.InterleavedBufferAttribute(both, 1, 0))
  line.geometry.setAttribute('instanceDistanceEnd', new THREE.InterleavedBufferAttribute(both, 1, 1))
}
