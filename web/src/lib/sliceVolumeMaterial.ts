/**
 * ためた格子から今の断面を切り出して塗る材質（文書 10 の SL5。道 3）。
 *
 * 計算エンジンが作った設定の箱の格子（1 辺 n 点。sliceVolume.ts）を 3D テクスチャ（Float32 の R・RG）にため、画素ごとに
 * 画面の座標 q = (横, 奥) と断面の位置 uPos から箱の中の位置 p = uAxes (q, uPos)（テクスチャの軸の順。平面の巡回は uAxes で戻す）を出して、
 * 8 点を texelFetch で読んで 3 重線形補間する（vTri）。Float32 のテクスチャの線形補間（OES_texture_float_linear）は使わない:
 * 無い端末があり、定義されない点（NaN）を除いて補間できないため。
 *
 * 塗り方は、止まったときに出す正確な 1 枚（メッシュの塗り。surfaceMaterial の値の色）と同じにする: 同じ MeshStandardMaterial（光の当たり方・
 * 色の範囲・色の段・等値線・x・y の格子線）に、メッシュの頂点の値の代わりに格子から読んだ値を入れる（FRAGMENT_HEADER・FRAGMENT_APPLY を
 * そのまま使い、varying の vGridPos・vComplex を画素ごとの値にする。格子線の uniform は式のメッシュと同じもの）。
 * 止めて差し替えたとき、違うのは値の補間の差だけ（光の当たり方で色が跳ばない）。
 *
 * - 箱の外は塗らない。定義されない点は除いて重みを正規化し、重みの合計が半分未満なら塗らない
 * - 領域つき（3 重積分の図）: 2 つ目のチャンネルの G = max G_i を同じく補間し、境目までの距離（G / |∇G · 画素|）で塗る割合を決める
 *   （G ≤ 0 の所だけ。格子の階段が出ない）
 * - 画素の座標の出し方（uQ0・uC・uDx・uDy）は gpu2dMaterial.ts の gpu2dMesh と同じ
 */
import * as THREE from 'three'
import { FRAGMENT_APPLY, FRAGMENT_HEADER, type GridUniforms } from './surfaceMaterial.ts'
import { packVolume, volumeAxes, type Plane, type SliceVolumeData } from './sliceVolume.ts'

/**
 * 3 重線形補間（材質と sliceVolume.test.ts が同じものを使う。glslEval で計算できる形）。
 * lo は下の層の 4 点 (x0y0, x1y0, x0y1, x1y1)、hi は上の層、f は格子の中の位置（0〜1）。返すのは (値, f についての勾配)。
 * 定義されない点（|v| ≥ 1e30）は除いて重みを正規化し、重みの合計が 0.5 未満なら値を 3e38（定義されない）にする。
 * 勾配は、除いた点を補間した値に置き換えた 3 重線形の勾配
 */
export const SLICE_VOLUME_TRI_GLSL = /* glsl */ `
vec4 vDef(vec4 v) {
  return vec4(abs(v.x) < 1e30 ? 1.0 : 0.0, abs(v.y) < 1e30 ? 1.0 : 0.0, abs(v.z) < 1e30 ? 1.0 : 0.0, abs(v.w) < 1e30 ? 1.0 : 0.0);
}
vec4 vTri(vec4 lo, vec4 hi, vec3 f) {
  vec4 wxy = vec4((1.0 - f.x) * (1.0 - f.y), f.x * (1.0 - f.y), (1.0 - f.x) * f.y, f.x * f.y);
  vec4 dl = vDef(lo);
  vec4 dh = vDef(hi);
  vec4 wl = wxy * (1.0 - f.z) * dl;
  vec4 wh = wxy * f.z * dh;
  float w = dot(wl, vec4(1.0)) + dot(wh, vec4(1.0));
  if (w < 0.5) return vec4(3.0e38, 0.0, 0.0, 0.0);
  vec4 a = lo * dl;
  vec4 b = hi * dh;
  float m = (dot(wl, a) + dot(wh, b)) / w;
  a = a + m * (1.0 - dl);
  b = b + m * (1.0 - dh);
  float a0 = mix(a.x, a.y, f.x);
  float a1 = mix(a.z, a.w, f.x);
  float b0 = mix(b.x, b.y, f.x);
  float b1 = mix(b.z, b.w, f.x);
  float dx = mix(mix(a.y - a.x, a.w - a.z, f.y), mix(b.y - b.x, b.w - b.z, f.y), f.z);
  float dy = mix(a1 - a0, b1 - b0, f.z);
  float dz = mix(b0, b1, f.y) - mix(a0, a1, f.y);
  return vec4(m, dx, dy, dz);
}
`

/**
 * 画素の値を格子から読む（main の始めに呼ぶ）。メッシュの塗りの varying（vGridPos = (横, 奥, 値)・vComplex = (値, 0, 0)）の代わりに、
 * 同じ名前の変数に入れる。svCover は領域の縁の塗る割合。箱の外・定義されない所・領域の外は描かない
 */
export const SLICE_VOLUME_SAMPLE = /* glsl */ `
uniform highp sampler3D uVol;
uniform int uN;
uniform int uChannels;
uniform vec3 uBoxMin;
uniform vec3 uBoxMax;
uniform mat3 uAxes;
uniform float uPos;
uniform vec2 uQ0;
uniform vec2 uC;
uniform vec2 uDx;
uniform vec2 uDy;
vec3 vGridPos;
vec3 vComplex;
float svCover;

float svLen(vec2 v) {
  float m = max(abs(v.x), abs(v.y));
  return m > 0.0 ? m * length(v / m) : 0.0;
}

void svSample() {
  vec2 o = gl_FragCoord.xy - uC;
  vec2 q = uQ0 + o.x * uDx + o.y * uDy;
  vec2 px = abs(uDx) + abs(uDy);
  // 箱の中の位置（テクスチャの軸の順）。箱の外は塗らない
  vec3 p = uAxes * vec3(q, uPos);
  vec3 span = uBoxMax - uBoxMin;
  vec3 u = (p - uBoxMin) / span;
  if (any(lessThan(u, vec3(0.0))) || any(greaterThan(u, vec3(1.0)))) discard;
  float nm = float(uN - 1);
  vec3 g = u * nm;
  ivec3 i0 = clamp(ivec3(floor(g)), ivec3(0), ivec3(uN - 2));
  vec3 f = g - vec3(i0);
  vec4 c000 = texelFetch(uVol, i0, 0);
  vec4 c100 = texelFetch(uVol, i0 + ivec3(1, 0, 0), 0);
  vec4 c010 = texelFetch(uVol, i0 + ivec3(0, 1, 0), 0);
  vec4 c110 = texelFetch(uVol, i0 + ivec3(1, 1, 0), 0);
  vec4 c001 = texelFetch(uVol, i0 + ivec3(0, 0, 1), 0);
  vec4 c101 = texelFetch(uVol, i0 + ivec3(1, 0, 1), 0);
  vec4 c011 = texelFetch(uVol, i0 + ivec3(0, 1, 1), 0);
  vec4 c111 = texelFetch(uVol, i0 + ivec3(1, 1, 1), 0);
  vec4 d = vTri(vec4(c000.r, c100.r, c010.r, c110.r), vec4(c001.r, c101.r, c011.r, c111.r), f);
  if (!(abs(d.x) < 1e30)) discard;
  vGridPos = vec3(q, d.x);
  vComplex = vec3(d.x, 0.0, 0.0);
  svCover = 1.0;
  if (uChannels > 1) {
    // 領域の縁: 境目 G = 0 までの距離（画素。外が正）で塗る割合。勾配はテクスチャの軸 → 画面の軸（並べ替えの逆 = 転置）
    vec4 e = vTri(vec4(c000.g, c100.g, c010.g, c110.g), vec4(c001.g, c101.g, c011.g, c111.g), f);
    if (!(abs(e.x) < 1e30)) discard;
    vec3 ge = (e.yzw * nm / span) * uAxes;
    float len = svLen(ge.xy * px);
    float s = len > 0.0 && len < 1e30 ? e.x / len : (e.x <= 0.0 ? -1e30 : 1e30);
    svCover = clamp(0.5 - s, 0.0, 1.0);
    if (svCover <= 0.0) discard;
  }
}
`

/** 格子の層の uniform（式の格子線の uniform GridUniforms は、式のメッシュの材質と同じものを使う） */
export interface SliceVolumeUniforms {
  [k: string]: THREE.IUniform
  uVol: { value: THREE.Data3DTexture | null }
  uN: { value: number }
  uChannels: { value: number }
  uBoxMin: { value: THREE.Vector3 }
  uBoxMax: { value: THREE.Vector3 }
  uAxes: { value: THREE.Matrix3 }
  uPos: { value: number }
  uQ0: { value: THREE.Vector2 }
  uC: { value: THREE.Vector2 }
  uDx: { value: THREE.Vector2 }
  uDy: { value: THREE.Vector2 }
}

export function sliceVolumeUniforms(): SliceVolumeUniforms {
  return {
    uVol: { value: null },
    uN: { value: 2 },
    uChannels: { value: 1 },
    uBoxMin: { value: new THREE.Vector3() },
    uBoxMax: { value: new THREE.Vector3(1, 1, 1) },
    uAxes: { value: new THREE.Matrix3() },
    uPos: { value: 0 },
    uQ0: { value: new THREE.Vector2() },
    uC: { value: new THREE.Vector2() },
    uDx: { value: new THREE.Vector2(1, 0) },
    uDy: { value: new THREE.Vector2(0, 1) },
  }
}

/** フラグメントシェーダーへの差し込み（材質と sliceVolume.test.ts が使う）: common の後ろ・main の始め・color_fragment の後ろ */
export function sliceVolumeChunks(): { header: string; begin: string; apply: string } {
  // メッシュの塗りの varying を、画素ごとに計算する変数にする（SLICE_VOLUME_SAMPLE が宣言する）
  const header = FRAGMENT_HEADER.replace('varying vec3 vGridPos;', '').replace('varying vec3 vComplex;', '')
  return {
    header: `${header}\n${SLICE_VOLUME_TRI_GLSL}\n${SLICE_VOLUME_SAMPLE}`,
    begin: 'svSample();',
    apply: `${FRAGMENT_APPLY}\ndiffuseColor.a *= svCover;\nif (diffuseColor.a < 0.01) discard;`,
  }
}

/**
 * 材質を作る: 式のメッシュの材質（createSurfaceMaterial）と同じ光の当たり方・同じ格子線の uniform（grid）。
 * 色・不透明かは Viewer が式のメッシュの材質から写す
 */
export function sliceVolumeMaterial(grid: GridUniforms, u: SliceVolumeUniforms): THREE.MeshStandardMaterial {
  const m = new THREE.MeshStandardMaterial({ side: THREE.DoubleSide, roughness: 0.55, metalness: 0.05 })
  const c = sliceVolumeChunks()
  m.onBeforeCompile = (shader) => {
    Object.assign(shader.uniforms, grid, u)
    shader.fragmentShader = shader.fragmentShader
      .replace('#include <common>', `#include <common>\n${c.header}`)
      .replace('void main() {', `void main() {\n${c.begin}`)
      .replace('#include <color_fragment>', `#include <color_fragment>\n${c.apply}`)
      // 符号付きの値の色（積分の図）は、メッシュの塗りと同じく少し自分で光らせる
      .replace(
        '#include <emissivemap_fragment>',
        '#include <emissivemap_fragment>\nif (uValue > 0.5 && uColormap > 4.5 && uColormap < 5.5) totalEmissiveRadiance += 0.3 * diffuseColor.rgb;',
      )
  }
  m.customProgramCacheKey = () => 'slice-volume'
  return m
}

/** 格子の 3D テクスチャ（Float32 の R・RG。補間はシェーダーで行うので最も近い点。定義されない点は VOLUME_MISSING にしてから入れる） */
export function sliceVolumeTexture(v: SliceVolumeData): THREE.Data3DTexture {
  const tex = new THREE.Data3DTexture(packVolume(v.data), v.n, v.n, v.n)
  tex.format = v.channels > 1 ? THREE.RGFormat : THREE.RedFormat
  tex.type = THREE.FloatType
  tex.minFilter = THREE.NearestFilter
  tex.magFilter = THREE.NearestFilter
  tex.generateMipmaps = false
  tex.unpackAlignment = 1
  tex.needsUpdate = true
  return tex
}

/** 格子と箱を uniform に入れる（テクスチャは呼ぶ側が作って捨てる） */
export function setSliceVolumeUniforms(u: SliceVolumeUniforms, v: SliceVolumeData, tex: THREE.Data3DTexture, plane: Plane) {
  u.uVol.value = tex
  u.uN.value = v.n
  u.uChannels.value = v.channels
  u.uBoxMin.value.set(v.box.xmin, v.box.ymin, v.box.zmin)
  u.uBoxMax.value.set(v.box.xmax, v.box.ymax, v.box.zmax)
  setSliceVolumePlane(u, plane)
}

/** 平面（xy・yz・zx）に合わせて、画面の軸からテクスチャの軸への対応を変える */
export function setSliceVolumePlane(u: SliceVolumeUniforms, plane: Plane) {
  const a = volumeAxes(plane)
  u.uAxes.value.set(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8])
}

/**
 * 長方形 d（箱の横・奥）に材質を貼った 1 枚の四角形（縦の座標 0）。描く前に、画素 → 平面の座標の 1 次式（uQ0・uC・uDx・uDy）を
 * カメラから求める（gpu2dMaterial.ts の gpu2dMesh と同じ。JS の 64 ビットで計算する）
 */
export function sliceVolumeMesh(mat: THREE.Material, u: SliceVolumeUniforms, d: { xmin: number; xmax: number; ymin: number; ymax: number }): THREE.Mesh {
  const m = new THREE.Mesh(sliceVolumeQuad(d), mat)
  m.raycast = () => {} // カーソルの下の点は、隠したメッシュで求める
  m.frustumCulled = false
  m.renderOrder = 2
  const vp = new THREE.Vector4()
  const ray = new THREE.Vector3()
  const onPlane = (cam: THREE.Camera, fx: number, fy: number): [number, number] => {
    ray.set(((fx - vp.x) / vp.z) * 2 - 1, ((fy - vp.y) / vp.w) * 2 - 1, 0.5).unproject(cam)
    const o = cam.position
    const t = -o.z / (ray.z - o.z)
    // 世界の座標 → この四角形の座標（2D の長さで開く倍率で割る。文書 10 の SL13。倍率 1・ずらしなしなら同じ数）
    const e = m.matrixWorld.elements
    return [(o.x + t * (ray.x - o.x) - e[12]) / e[0], (o.y + t * (ray.y - o.y) - e[13]) / e[5]]
  }
  m.onBeforeRender = (renderer, _scene, camera) => {
    renderer.getCurrentViewport(vp)
    const cx = vp.x + vp.z / 2
    const cy = vp.y + vp.w / 2
    const q0 = onPlane(camera, cx, cy)
    const qx = onPlane(camera, cx + 1, cy)
    const qy = onPlane(camera, cx, cy + 1)
    u.uQ0.value.set(q0[0], q0[1])
    u.uC.value.set(cx, cy)
    u.uDx.value.set(qx[0] - q0[0], qx[1] - q0[1])
    u.uDy.value.set(qy[0] - q0[0], qy[1] - q0[1])
  }
  return m
}

/** 長方形 d の 1 枚の四角形（縦の座標 0。法線は +z: メッシュの塗りと同じ光の当たり方） */
export function sliceVolumeQuad(d: { xmin: number; xmax: number; ymin: number; ymax: number }): THREE.PlaneGeometry {
  const geo = new THREE.PlaneGeometry(d.xmax - d.xmin, d.ymax - d.ymin)
  geo.translate((d.xmin + d.xmax) / 2, (d.ymin + d.ymax) / 2, 0)
  return geo
}
