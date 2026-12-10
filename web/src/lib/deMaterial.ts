/**
 * 3D のフラクタル（文書 3 の I3。メンガーのスポンジ `menger(n)`・マンデルバルブ `mandelbulb(p, N)`）を、
 * メッシュを作らずに「距離の見積もりの光線」（球の追跡）で描く材質。
 *
 * 作りは陰関数の光線（raycastMaterial.ts。12 章の G5）と同じ: 図形が収まる箱（[-h, h]³ と表示範囲の重なり）の裏の面を描き、
 * 画素ごとにカメラから光線を飛ばす。光の当て方は three.js の MeshStandardMaterial のまま（光の計算が使う点の位置と法線を、
 * 当たった点のものに差し替える）、当たった点の深さを gl_FragDepth に書いてメッシュの図形と正しく前後させる。
 * 区間演算の代わりに、距離の見積もり（deGlsl.ts。計算エンジンの core/src/fractal3d.rs と同じ式）の分だけ進む。
 *
 * - 当たり: 距離が「1 画素の大きさ × 0.5」より小さくなったら。歩数の上限は止まっているとき 256 歩、視点を動かしている間は 64 歩
 * - 影の代わりに、進んだ歩数で暗くする（凹み・穴の奥は光線が何度も縁をかすめるので歩数が多い）
 * - 式からは作らないので、GLSL は 2 種類（メンガー・マンデルバルブ）だけ。深さ・べき・回数は uniform（スライダーで作り直さない）
 * - 深さ n・回数 N に上限は付けない。1 画素の計算の量（uWork）に上限を付けて、画面（GPU）が固まらないようにする
 */
import * as THREE from 'three'
import { DE_GLSL, DE_MOVING, DE_STILL, type DeInfo } from './deGlsl.ts'

export { DE_MOVING, DE_STILL, deInfoOf, type DeInfo } from './deGlsl.ts'

export interface DeUniforms {
  [k: string]: THREE.IUniform
  uBoxLo: { value: THREE.Vector3 }
  uBoxHi: { value: THREE.Vector3 }
  uPixel: { value: number }
  uNear: { value: number }
  uMaxSteps: { value: number }
  uWork: { value: number }
  uDepth: { value: number }
  uPower: { value: number }
  uBulbIters: { value: number }
  /** 切り口の平面（n · p + c ≥ 0 の側を残す）。uCutOn が 0 なら切らない */
  uCut: { value: THREE.Vector4 }
  uCutOn: { value: number }
  /** 歩数で暗くする強さ（0 なら暗くしない） */
  uShade: { value: number }
}

/** GLSL の int に入る大きさにする（上限ではなく、型の大きさ。深さはどのみち 1 画素より細かい所で止まる） */
const INT_MAX = 2147483647

export function createDeUniforms(): DeUniforms {
  return {
    uBoxLo: { value: new THREE.Vector3(-1, -1, -1) },
    uBoxHi: { value: new THREE.Vector3(1, 1, 1) },
    uPixel: { value: 1e-3 },
    uNear: { value: 0 },
    uMaxSteps: { value: DE_STILL.steps },
    uWork: { value: DE_STILL.work },
    uDepth: { value: 3 },
    uPower: { value: 8 },
    uBulbIters: { value: 10 },
    uCut: { value: new THREE.Vector4() },
    uCutOn: { value: 0 },
    uShade: { value: 1 },
  }
}

/** 深さ・べき・回数を uniform に入れる（GLSL は作り直さない） */
export function setDeInfo(u: DeUniforms, info: DeInfo) {
  if (info.kind === 0) u.uDepth.value = Math.min(INT_MAX, Math.max(0, Math.round(info.a)))
  else {
    u.uPower.value = info.a
    u.uBulbIters.value = Math.min(INT_MAX, Math.max(1, Math.round(info.b)))
  }
}

/**
 * 光線の区間: 箱・カメラの手前の面・切り口の平面で切る。2 つ目の戻り値（start）は、始まりが切り口の平面か（1）・それ以外（0）。
 * 切り口の平面から始まってすぐ当たったら、そこは切り口の面（向きは平面の法線）
 */
const DE_RANGE = /* glsl */ `
uniform vec3 uBoxLo;
uniform vec3 uBoxHi;
uniform vec4 uCut;
uniform float uCutOn;
uniform float uNear;
uniform float uShade;
vec3 deRange(vec3 ro, vec3 rd) {
  vec3 inv = 1.0 / rd;
  vec3 a = (uBoxLo - ro) * inv;
  vec3 b = (uBoxHi - ro) * inv;
  vec3 lo = min(a, b);
  vec3 hi = max(a, b);
  float t0 = max(max(lo.x, lo.y), max(lo.z, uNear));
  float t1 = min(hi.x, min(hi.y, hi.z));
  float start = 0.0;
  if (uCutOn > 0.5) {
    float s0 = dot(uCut.xyz, ro) + uCut.w;
    float sd = dot(uCut.xyz, rd);
    if (sd == 0.0) {
      if (s0 < 0.0) return vec3(1.0, 0.0, 0.0);
    } else {
      float tc = -s0 / sd;
      if (sd > 0.0) {
        if (tc > t0) { t0 = tc; start = 1.0; }
      } else t1 = min(t1, tc);
    }
  }
  return vec3(t0, t1, start);
}
`

/** main の最初に差し込む: 光線を飛ばし、当たらなければ捨てる。当たれば、光の計算が使う点と法線を差し替え、深さを書く */
const DE_MAIN = /* glsl */ `
{
  vec3 ro = cameraPosition;
  vec3 rd = normalize(vRayWorld - cameraPosition);
  vec3 tr = deRange(ro, rd);
  if (tr.x >= tr.y) discard;
  float tHit;
  int steps;
  if (deMarch(ro, rd, tr.x, tr.y, tHit, steps) == 0) discard;
  vec3 hit = ro + tHit * rd;
  vec3 nw = steps == 0 && tr.z > 0.5 ? -uCut.xyz : deNormal(hit, max(0.5 * uPixel * tHit, 1e-6));
  // 面の向きはカメラの側へ（距離の差が乱れる角・縁で裏を向いたら、カメラへ向ける）
  if (dot(nw, rd) > 0.0) nw = normalize(nw - 2.0 * dot(nw, rd) * rd);
  deN = normalize((viewMatrix * vec4(nw, 0.0)).xyz);
  // 歩数で暗くする（凹み・穴の奥）。動かしている間（歩数の上限が少ない）も同じ明るさになるように、歩数そのもので決める
  deShade = mix(1.0, clamp(1.0 - float(steps) / 120.0, 0.25, 1.0), uShade);
  vec4 hv = viewMatrix * vec4(hit, 1.0);
  vViewPosition = -hv.xyz;
  vec4 clip = projectionMatrix * hv;
  gl_FragDepth = clamp(0.5 * (clip.z / clip.w) + 0.5, 0.0, 1.0);
}
`

/** 材質を作る（種類ごとに GLSL が違う。深さ・べき・回数・箱は uniform） */
export function deMaterial(kind: 0 | 1, u: DeUniforms): THREE.MeshStandardMaterial {
  const m = new THREE.MeshStandardMaterial({ side: THREE.BackSide, roughness: 0.55, metalness: 0.05 })
  m.onBeforeCompile = (shader) => {
    Object.assign(shader.uniforms, u)
    shader.vertexShader = shader.vertexShader
      .replace('#include <common>', '#include <common>\nvarying vec3 vRayWorld;')
      .replace('#include <begin_vertex>', '#include <begin_vertex>\nvRayWorld = (modelMatrix * vec4(transformed, 1.0)).xyz;')
    shader.fragmentShader = shader.fragmentShader
      .replace('varying vec3 vViewPosition;', 'vec3 vViewPosition;')
      .replace(
        '#include <common>',
        `#include <common>\nuniform mat4 projectionMatrix;\nvarying vec3 vRayWorld;\n#define DE_KIND ${kind}\nvec3 deN = vec3(0.0, 0.0, 1.0);\nfloat deShade = 1.0;\n${DE_GLSL}\n${DE_RANGE}`,
      )
      .replace('#include <clipping_planes_fragment>', DE_MAIN)
      .replace('#include <color_fragment>', '#include <color_fragment>\ndiffuseColor.rgb *= deShade;')
      .replace('#include <normal_fragment_begin>', '#include <normal_fragment_begin>\nnormal = deN;\nnonPerturbedNormal = deN;')
  }
  m.customProgramCacheKey = () => `de:${kind}`
  return m
}

/** 図形が収まる箱 [-h, h]³ と表示範囲の重なり（空なら null） */
export function deBox(info: DeInfo, d: { xmin: number; xmax: number; ymin: number; ymax: number; zmin: number; zmax: number }): { lo: [number, number, number]; hi: [number, number, number] } | null {
  const h = info.half
  const lo: [number, number, number] = [Math.max(-h, d.xmin), Math.max(-h, d.ymin), Math.max(-h, d.zmin)]
  const hi: [number, number, number] = [Math.min(h, d.xmax), Math.min(h, d.ymax), Math.min(h, d.zmax)]
  return lo.every((v, k) => v < hi[k]) ? { lo, hi } : null
}

/** 箱の裏の面に材質を貼る。描くたびに、1 画素の大きさを今のカメラと描画の大きさから決める（raycastMesh と同じ） */
export function deMesh(mat: THREE.MeshStandardMaterial, u: DeUniforms, box: { lo: [number, number, number]; hi: [number, number, number] }): THREE.Mesh {
  const { lo, hi } = box
  const geo = new THREE.BoxGeometry(hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2])
  geo.translate((lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2, (lo[2] + hi[2]) / 2)
  u.uBoxLo.value.set(...lo)
  u.uBoxHi.value.set(...hi)
  const mesh = new THREE.Mesh(geo, mat)
  mesh.raycast = () => {} // 押した点は CPU の光線 1 本で求める（Viewer の pickAtScreen）
  mesh.frustumCulled = false
  const vp = new THREE.Vector4()
  mesh.onBeforeRender = (renderer, _scene, camera) => {
    renderer.getCurrentViewport(vp)
    u.uPixel.value = dePixel(camera, vp.w)
    u.uNear.value = (camera as THREE.PerspectiveCamera).near ?? 0
  }
  return mesh
}

/** 距離 1 での 1 画素の大きさ（縦の画角 ÷ 描画の高さ。押した点の CPU の光線も同じ値を使う） */
export function dePixel(camera: THREE.Camera, heightPx: number): number {
  const fov = (camera as THREE.PerspectiveCamera).fov ?? 45
  return (2 * Math.tan(THREE.MathUtils.degToRad(fov) / 2)) / Math.max(1, heightPx)
}

/**
 * 光線 o + t d（d は長さ 1）の、箱・手前の面・切り口で切った区間（押した点の CPU の光線に渡す。DE_RANGE と同じ）。空なら null
 */
export function deRayRange(o: THREE.Vector3, d: THREE.Vector3, u: DeUniforms): [number, number] | null {
  let t0 = u.uNear.value
  let t1 = Infinity
  const lo = u.uBoxLo.value
  const hi = u.uBoxHi.value
  for (const k of ['x', 'y', 'z'] as const) {
    if (d[k] === 0) {
      if (o[k] < lo[k] || o[k] > hi[k]) return null
      continue
    }
    const a = (lo[k] - o[k]) / d[k]
    const b = (hi[k] - o[k]) / d[k]
    t0 = Math.max(t0, Math.min(a, b))
    t1 = Math.min(t1, Math.max(a, b))
  }
  if (u.uCutOn.value > 0.5) {
    const c = u.uCut.value
    const s0 = c.x * o.x + c.y * o.y + c.z * o.z + c.w
    const sd = c.x * d.x + c.y * d.y + c.z * d.z
    if (sd === 0) {
      if (s0 < 0) return null
    } else if (sd > 0) t0 = Math.max(t0, -s0 / sd)
    else t1 = Math.min(t1, -s0 / sd)
  }
  return t0 < t1 ? [t0, t1] : null
}
