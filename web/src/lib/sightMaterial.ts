// 値の格子の図の、奥行きをまとめる見せ方（⚙「奥行きの読み方」）を描く材質: 視線の上の合計・一番大きい値・一番大きい値のある深さ。
//   1 つの画素が 1 本の視線。色はまとめた数そのもの（濃さは変えない）なので、色の帯でそのまま読める。
//   まとめた数に奥行きは無いので、箱の向こう側の面に写したフィルムとして描く（視線・印・断面・ほかの図形は、その手前に見える）。
//   値のある所の縁（uEdge・不等式の領域・表示範囲の形 uMask）では、1 歩のうち、中にある割合だけを足す。
//   使う値は霧と同じ（volumeMaterial.ts の VolumeUniforms）で、選んだ行だけがこのシェーダーを組み立てる。選ばない行の図と時間は変わらない
import * as THREE from 'three'
import { COLORMAP_GLSL } from './surfaceMaterial.ts'
import { EYE_GLSL, VOLUME_VERTEX, type VolumeUniforms } from './volumeMaterial.ts'
import type { SightMode } from './sight.ts'

const FRAGMENT = /* glsl */ `
precision highp float;
precision highp sampler3D;
uniform mat4 projectionMatrix;
uniform sampler3D uTex;
uniform sampler3D uMask;
uniform float uMasked;
uniform float uUnit;
uniform float uEdgeUnit;
uniform float uGradient;
uniform float uEdge;
uniform float uRegion;
uniform vec3 uBoxMin;
uniform vec3 uBoxMax;
uniform vec3 uRayMin;
uniform vec3 uRayMax;
uniform vec3 uFilmMin;
uniform vec3 uFilmMax;
uniform vec2 uFilm;
uniform float uFilmMap;
uniform float uTop;
uniform float uMode;
uniform vec3 uCenter;
uniform float uReach;
uniform vec3 uBase;
uniform vec4 uCut;
uniform float uCutOn;
uniform float uOpacity;
uniform float uN;
varying vec3 vWorld;
${EYE_GLSL}
${COLORMAP_GLSL}

vec3 size;
float dt;

// 箱の端がちょうど端の格子点になる読み方（テクスチャの座標は、点の真ん中が (i + 0.5) / n）
vec4 readGrid(sampler3D grid, vec3 q) {
  float n = float(textureSize(grid, 0).x);
  return textureLod(grid, (q * (n - 1.0) + 0.5) / n, 0.0);
}
// 点 p の値と、そこを真ん中にした 1 歩のうち、値のある割合
vec2 readAt(vec3 p) {
  vec4 t = readGrid(uTex, (p - uBoxMin) / size);
  float v = t.r * uUnit;
  float share = 1.0;
  if (uRegion > 0.5) {
    share = clamp(0.5 - v / dt, 0.0, 1.0);
    v = 1.0;
  } else if (uGradient < 0.5) {
    if (uEdge > 0.5) {
      share = clamp(0.5 - t.b * uEdgeUnit / dt, 0.0, 1.0);
      v = t.a * uUnit;
    } else {
      share = step(0.5, t.g);
      v /= max(t.g, 1e-3);
    }
  }
  if (uMasked > 0.5) share *= clamp(0.5 - readGrid(uMask, (p - uFilmMin) / (uFilmMax - uFilmMin)).r / dt, 0.0, 1.0);
  return vec2(v, share);
}

void main() {
  size = uBoxMax - uBoxMin;
  vec3 dir = lookFrom(vWorld, uRayMin, uRayMax);
  vec3 inv = 1.0 / dir;
  vec3 t0 = (uRayMin - eye) * inv;
  vec3 t1 = (uRayMax - eye) * inv;
  vec3 tlo = min(t0, t1);
  vec3 thi = max(t0, t1);
  float tn = max(max(max(tlo.x, tlo.y), tlo.z), 0.0);
  float tf = min(min(thi.x, thi.y), thi.z);
  if (uCutOn > 0.5) {
    float dn = dot(uCut.xyz, dir);
    float d0 = dot(uCut.xyz, eye) + uCut.w;
    if (abs(dn) < 1e-9) { if (d0 < 0.0) discard; }
    else if (dn > 0.0) tn = max(tn, -d0 / dn);
    else tf = min(tf, -d0 / dn);
  }
  if (tf <= tn) discard;
  // 1 歩は格子の 1 マスの半分まで
  float cell = max(max(size.x, size.y), size.z) / (uN - 1.0);
  const int MAX_STEPS = 512;
  float steps = clamp(ceil(2.0 * (tf - tn) / cell), 2.0, float(MAX_STEPS));
  dt = (tf - tn) / steps;
  float sum = 0.0;
  float seen = 0.0;
  float best = -1e30;
  float low = 1e30;
  float at = 0.0;
  float share = 1.0;
  float span = max(uFilm.y - uFilm.x, 1e-30);
  // 同じ高さの山が並ぶとき、丸めの差で画素ごとに手前・奥と入れ替わらないように、深さの図では、はっきり大きいときだけ奥へ替える
  float over = uMode > 1.5 ? 2e-3 : 0.0;
  float last = -1e30;
  for (int i = 0; i < MAX_STEPS; i++) {
    if (float(i) >= steps) break;
    float t = tn + (float(i) + 0.5) * dt;
    vec2 r = readAt(eye + dir * t);
    if (!(r.y > 0.0)) { last = -1e30; continue; }
    seen += r.y;
    sum += r.x * r.y * dt;
    low = min(low, r.x);
    // 同じ山を登っている間は、少しでも大きければ替える
    if (best < -1e29 || r.x > best + (at == last ? 0.0 : over * max(abs(best), best - low))) {
      best = r.x;
      at = t;
      share = r.y;
      last = t;
    } else last = -1e30;
  }
  if (!(seen > 0.0)) discard;
  // まとめた数がほぼ 0 の視線（図の一番大きい数の 1 % 以下）は透明にする（何も無い所が端の色で塗りつぶされ、軸や目盛りが読めなくならないように）
  float some = uRegion > 0.5 ? 1.0 : smoothstep(0.003, 0.012, abs(uMode < 0.5 ? sum : best) / uTop);
  if (some <= 0.0) discard;
  vec3 c;
  if (uMode < 1.5) c = colormap(clamp(((uMode < 0.5 ? sum : best) - uFilm.x) / span, 0.0, 1.0), uFilmMap, uBase);
  else if (uRegion < 0.5 && !(best - low > 1e-5 * max(abs(best), abs(low)))) c = vec3(0.38); // どこも同じ値: 深さは 1 つに決まらない
  else {
    if (uRegion > 0.5) at += (0.5 - share) * dt;
    else {
      // 頂上を、両隣の点との放物線で詰める（歩幅の段が見えないように）
      vec2 a = readAt(eye + dir * (at - dt));
      vec2 b = readAt(eye + dir * (at + dt));
      float bend = a.x - 2.0 * best + b.x;
      if (at - dt > tn && at + dt < tf && a.y > 0.99 && b.y > 0.99 && bend < 0.0) at += clamp(0.5 * (a.x - b.x) / bend, -1.0, 1.0) * dt;
    }
    // 視点からの長さから、箱を囲む球の手前の端までの長さを引く（視点がとても遠くても桁落ちしない形）
    vec3 q = eye + dir * at - uCenter;
    vec3 e = uCenter - cameraPosition;
    float depth = dot(q, q + 2.0 * e) / (length(q + e) + length(e)) + uReach;
    c = colormap(clamp((depth - uFilm.x) / span, 0.0, 1.0), uFilmMap, uBase);
  }
  vec4 clip = projectionMatrix * viewMatrix * vec4(eye + dir * tf, 1.0);
  gl_FragDepth = clamp(0.5 * clip.z / clip.w + 0.5, 0.0, 1.0);
  // 縁の画素は、中を通る長さが 1 歩より短い分だけ薄く
  gl_FragColor = vec4(c, uOpacity * min(1.0, seen) * some);
  #include <colorspace_fragment>
}
`

export interface SightUniforms extends VolumeUniforms {
  /** 0: 合計、1: 一番大きい値、2: そのある深さ */
  uMode: { value: number }
  /** まとめた数の色の範囲と、色の対応表 */
  uFilm: { value: THREE.Vector2 }
  uFilmMap: { value: number }
  /** 合計か一番大きい値の、図の中での一番大きい大きさ（ほぼ 0 の所を見分ける） */
  uTop: { value: number }
  /** 表示範囲の箱（uMask の格子の箱）と、それを囲む球 */
  uFilmMin: { value: THREE.Vector3 }
  uFilmMax: { value: THREE.Vector3 }
  uCenter: { value: THREE.Vector3 }
  uReach: { value: number }
  /** 表示範囲の形の縁までの距離（負なら中。uMasked が 1 のとき） */
  uMask: { value: THREE.Data3DTexture | null }
  uMasked: { value: number }
}

/** 霧の uniform を分け合い、まとめる見せ方の分だけを足す（格子の差し替え・切り口・色の変更が、そのまま効く） */
export function sightUniforms(u: VolumeUniforms, lo: THREE.Vector3, hi: THREE.Vector3): SightUniforms {
  return {
    ...u,
    uMode: { value: 0 },
    uFilm: { value: new THREE.Vector2(0, 1) },
    uFilmMap: { value: 0 },
    uTop: { value: 1 },
    uFilmMin: { value: lo },
    uFilmMax: { value: hi },
    uCenter: { value: lo.clone().add(hi).multiplyScalar(0.5) },
    uReach: { value: lo.distanceTo(hi) / 2 },
    uMask: { value: null },
    uMasked: { value: 0 },
  }
}
export const setMode = (u: SightUniforms, mode: SightMode) => void (u.uMode.value = mode === 'sum' ? 0 : mode === 'max' ? 1 : 2)

export function createSightMaterial(u: SightUniforms): THREE.ShaderMaterial {
  return new THREE.ShaderMaterial({
    uniforms: u as unknown as Record<string, THREE.IUniform>,
    vertexShader: VOLUME_VERTEX,
    fragmentShader: FRAGMENT,
    side: THREE.FrontSide,
    transparent: true,
    depthWrite: false,
  })
}

/** 表示範囲の形の縁までの距離の格子（1 辺 n 点）→ テクスチャ */
export function maskTexture(data: Float32Array, n: number): THREE.Data3DTexture {
  const half = Uint16Array.from(data, (v) => THREE.DataUtils.toHalfFloat(v))
  const tex = new THREE.Data3DTexture(half, n, n, n)
  tex.format = THREE.RedFormat
  tex.type = THREE.HalfFloatType
  tex.minFilter = tex.magFilter = THREE.LinearFilter
  tex.wrapS = tex.wrapT = tex.wrapR = THREE.ClampToEdgeWrapping
  tex.unpackAlignment = 1
  tex.needsUpdate = true
  return tex
}
