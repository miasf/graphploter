// 値の格子を、色の粒で見せる（3D）。箱を同じ大きさの小さな立方体に分け、値のある所に球を 1 つずつ置く。
//   色 = 値、球の体積 ∝ |値|。体積分なら 1 粒が f · ΔV で、足し合わせたものが積分の値に近づく。粒の間から奥が見える
import * as THREE from 'three'
import { COLORMAP_GLSL } from './surfaceMaterial.ts'
import { ARG_COLOR_GLSL, EYE_GLSL, type VolumeUniforms } from './volumeMaterial.ts'

export interface Grains {
  /** 粒の真ん中（x, y, z の順に並べる） */
  at: Float32Array
  value: Float32Array
  /** 値が複素数のとき、粒ごとの (Re, Im)。色は偏角、value は絶対値 */
  z?: Float32Array
  /** 小さな立方体の一辺 */
  cell: number
}

/** 箱の一番長い辺に並べる粒の数 */
export const GRAINS_ACROSS = 14

/** 格子の値（1 辺 n 点。Uint16Array は値と差分の 4 つ組）から粒を選ぶ。複素数の格子（値の 2 倍の長さ）は、実部・虚部を補間してから絶対値にする */
export function pickGrains(values: Float32Array | Uint16Array, n: number, lo: readonly number[], hi: readonly number[], across = GRAINS_ACROSS, unit = 1): Grains | null {
  const complex = values instanceof Float32Array && values.length === 2 * n ** 3
  if (values instanceof Float32Array && !complex && values.length !== n ** 3) return null
  const size = [0, 1, 2].map((a) => hi[a] - lo[a])
  const cell = Math.max(...size) / across
  const count = size.map((s) => Math.max(1, Math.round(s / cell)))
  const read = values instanceof Uint16Array ? (i: number) => THREE.DataUtils.fromHalfFloat(values[4 * i]) * unit : (i: number) => values[i]
  const phase: number[] = []
  const at: number[] = []
  const value: number[] = []
  for (let z = 0; z < count[2]; z++)
    for (let y = 0; y < count[1]; y++)
      for (let x = 0; x < count[0]; x++) {
        const f = [x, y, z].map((k, a) => (k + 0.5) / count[a])
        // 真ん中を囲む 8 点の補間。1 つでも値が無ければ、値のある所の外とみなす
        const g = f.map((t) => Math.min(n - 1 - 1e-9, t * (n - 1)))
        const i = g.map(Math.floor)
        let v = 0
        let im = 0
        for (let c = 0; c < 8; c++) {
          const b = [c & 1, (c >> 1) & 1, c >> 2]
          const w = b.reduce((p, on, a) => p * (on ? g[a] - i[a] : 1 - g[a] + i[a]), 1)
          const at = ((i[2] + b[2]) * n + i[1] + b[1]) * n + i[0] + b[0]
          v += w * read(complex ? 2 * at : at)
          if (complex) im += w * read(2 * at + 1)
        }
        if (!Number.isFinite(v) || !Number.isFinite(im)) continue
        if (complex) {
          phase.push(v, im)
          v = Math.hypot(v, im)
        }
        at.push(...f.map((t, a) => lo[a] + t * size[a]))
        value.push(v)
      }
  return { at: new Float32Array(at), value: new Float32Array(value), ...(complex ? { z: new Float32Array(phase) } : {}), cell }
}

/** 粒の半径（球の体積が |値| に比例する。隣の球に触れない大きさまで）。シェーダーと同じ式 */
export const grainRadius = (v: number, range: readonly [number, number], cell: number) =>
  0.49 * cell * Math.cbrt(Math.min(1, Math.abs(v) / Math.max(Math.abs(range[0]), Math.abs(range[1]), 1e-30)))

/** 視線が初めに当たる粒 */
export function grainHit(ray: THREE.Ray, g: Grains, range: readonly [number, number]): { point: THREE.Vector3; value: number; t: number } | null {
  let best: { point: THREE.Vector3; value: number; t: number } | null = null
  const [c, d] = [new THREE.Vector3(), new THREE.Vector3()]
  for (let i = 0; i < g.value.length; i++) {
    c.fromArray(g.at, 3 * i)
    d.subVectors(c, ray.origin)
    const t = d.dot(ray.direction)
    const r = grainRadius(g.value[i], range, g.cell)
    const near = d.lengthSq() - t * t
    if (t <= 0 || near > r * r) continue
    const hit = t - Math.sqrt(r * r - near)
    if (!best || hit < best.t) best = { point: c.clone(), value: g.value[i], t: hit }
  }
  return best
}

const VERTEX = /* glsl */ `
uniform vec2 uRange;
uniform float uCell;
uniform float uPlaced;
uniform mat4 uPlace;
attribute vec3 center;
attribute float value;
attribute vec2 zValue;
varying float vValue;
varying vec2 vZ;
varying vec3 vN;
varying vec3 vP;
void main() {
  vValue = value;
  vZ = zValue;
  float q = max(max(abs(uRange.x), abs(uRange.y)), 1e-30);
  // 球の体積が |値| に比例する。隣の球に触れない大きさまで
  float r = 0.49 * uCell * pow(clamp(abs(value) / q, 0.0, 1.0), 1.0 / 3.0);
  vec4 w = modelMatrix * vec4(center + position * r, 1.0);
  vN = position;
  vP = w.xyz;
  gl_Position = projectionMatrix * viewMatrix * (uPlaced > 0.5 ? uPlace * w : w);
}
`
const FRAGMENT = /* glsl */ `
precision highp float;
uniform vec2 uRange;
uniform float uColormap;
uniform float uBandStep;
uniform float uOpacity;
uniform vec3 uBase;
uniform vec4 uCut;
uniform float uCutOn;
uniform float uComplex;
varying float vValue;
varying vec2 vZ;
varying vec3 vN;
varying vec3 vP;
${COLORMAP_GLSL}
${ARG_COLOR_GLSL}
${EYE_GLSL}
void main() {
  if (uCutOn > 0.5 && dot(uCut.xyz, vP) + uCut.w < 0.0) discard;
  float span = uRange.y - uRange.x;
  float v = uBandStep > 0.0 ? (floor(vValue / uBandStep) + 0.5) * uBandStep : vValue;
  vec3 c = uComplex > 0.5 ? argColor(vZ) : colormap(span > 0.0 ? clamp((v - uRange.x) / span, 0.0, 1.0) : 0.5, uColormap, uBase);
  vec3 n = normalize(vN);
  vec3 dir = uPlaced > 0.5 ? normalize(vP * uEye.w - uEye.xyz) : normalize(vP - cameraPosition);
  vec3 right = viewRight();
  vec3 up = viewUp();
  vec3 l = normalize(-dir + 0.6 * up + 0.4 * right);
  // 正面の広い所は帯と同じ色のまま、縁だけ暗くして丸く見せる
  c *= 0.55 + 0.45 * smoothstep(0.0, 0.75, dot(n, l));
  c += 0.18 * pow(max(dot(n, normalize(l - dir)), 0.0), 50.0);
  gl_FragColor = vec4(c, uOpacity);
  #include <colorspace_fragment>
}
`

/** 粒の図（色・範囲は、切り欠き・霧と同じ uniform）。前の粒の材質 `had` があれば使う（シェーダーを組み立て直すと、その間画面が固まる） */
export function grainMesh(g: Grains, u: VolumeUniforms, opacity: number, had?: THREE.ShaderMaterial): THREE.Mesh {
  const ball = new THREE.SphereGeometry(1, 20, 12)
  const geo = new THREE.InstancedBufferGeometry()
  geo.index = ball.index
  geo.setAttribute('position', ball.getAttribute('position'))
  geo.setAttribute('center', new THREE.InstancedBufferAttribute(g.at, 3))
  geo.setAttribute('value', new THREE.InstancedBufferAttribute(g.value, 1))
  geo.setAttribute('zValue', new THREE.InstancedBufferAttribute(g.z ?? new Float32Array(2 * g.value.length), 2))
  geo.instanceCount = g.value.length
  if (had) had.uniforms.uCell.value = g.cell
  const mat = had ?? new THREE.ShaderMaterial({
    uniforms: { ...(u as unknown as Record<string, THREE.IUniform>), uCell: { value: g.cell } },
    vertexShader: VERTEX,
    fragmentShader: FRAGMENT,
    transparent: opacity < 1,
  })
  const mesh = new THREE.Mesh(geo, mat)
  mesh.frustumCulled = false
  mesh.raycast = () => {}
  return mesh
}
