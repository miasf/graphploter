/**
 * 2D 表示の脱出時間の図を画素ごとに描く材質（文書 3 docs/plan-fractal-hyperbolic.md の F2・2.5）。
 *
 * 計算エンジン（core/src/fractal.rs の escape_gpu）が作った GLSL の決まった名前の関数
 * `vec2 fStart(vec2 q)`（初項 z₀）・`vec2 fStep(vec2 z, vec2 q)`（規則）を呼び、画素の平面の座標 q ごとに
 * z₀, z₁, … を |z_n| > R になるまで（n ≤ N まで。z_N まで調べる。F0 の数え方）くり返す。
 * 脱出した回数 n から、なめらかにした回数 ν = n + 1 − log_d(ln|z_n| / ln R)（2.2。次数 d < 2 なら ν = n）を作り、
 * 色は t = ν / 周期 + ずれ の小数部で色相の環（複素数の色分けと同じ色の作り方）。脱出しない点は内側の色。
 *
 * - 画素 → 平面の座標は gpu2dMaterial.ts と同じ uQ0・uC・uDx・uDy（拡大縮小・移動で作り直さない。gpu2dMesh が描くたびに入れる）
 * - 回数の上限 N・脱出半径 R・次数 d・スライダー（uParam）は uniform。c のスライダー・N・R を変えても GLSL を作り直さない。
 *   色の周期・ずれ・内側の色も uniform（計算し直さない）
 * - 画素の中の点の数 uSamples: 止まっているときは 4（2 × 2 の平均）、動いている間は 1（Viewer の applyQuality）
 * - GLSL に移せない式は、計算エンジンが CPU で作った予備の画像（ν の画像）を同じ色の作り方で塗る（#define F_TEXTURE）
 */
import * as THREE from 'three'

import { FRACTAL_DEFAULTS, fractalLook } from './fractalStyle.ts'
import type { FractalOptions } from './types.ts'

export interface FractalRaster {
  w: number
  h: number
  /** 画像の範囲 [x₀, x₁, y₀, y₁] */
  rect: [number, number, number, number]
  /** 画素 (i, j) の ν は nu[j·w + i]（j = 0 が下端）。脱出しなければ −1 */
  nu: Float32Array
}

/** 計算エンジンが返した脱出時間の図（plot.worker.ts が MeshResult から作る） */
export interface FractalInfo {
  /** fStart・fStep の GLSL。GPU に移せない式では空で、raster を塗る */
  glsl: string
  /** 回数の上限 N・脱出半径 R・次数 d（0 なら整数の回数で塗る） */
  maxIter: number
  radius: number
  degree: number
  /** uniform の uParam の名前（複素数のスライダー c は c・c.im）と今の値 */
  params: string[]
  values: number[]
  raster?: FractalRaster
}

export interface FractalUniforms {
  [k: string]: THREE.IUniform
  uQ0: { value: THREE.Vector2 }
  uC: { value: THREE.Vector2 }
  uDx: { value: THREE.Vector2 }
  uDy: { value: THREE.Vector2 }
  /** gpu2dMesh が入れる（この材質では使わない） */
  uRatio: { value: number }
  uMaxIter: { value: number }
  uR: { value: number }
  uDegree: { value: number }
  uParam: { value: number[] }
  uPeriod: { value: number }
  uShift: { value: number }
  uInside: { value: THREE.Color }
  /** 画素の中の点の数（1 か 4） */
  uSamples: { value: number }
  /** 予備の画像（F_TEXTURE のときだけ）: ν のテクスチャと、その範囲 (x₀, y₀, x₁ − x₀, y₁ − y₀)・画素の数 */
  uNuTex: { value: THREE.Texture | null }
  uTexRect: { value: THREE.Vector4 }
  uTexSize: { value: THREE.Vector2 }
}

/**
 * 脱出時間の芯（計算エンジンの GLSL の後ろにつなぐ。tools/gpu-f2 の検査もこれを使う）。
 * `vec2 fEscape(vec2 q)` は (n, ν)。脱出しなければ (−1, −1)
 */
export const FRACTAL_ESCAPE = /* glsl */ `
uniform int uMaxIter;
uniform float uR;
uniform float uDegree;
#ifdef F_TEXTURE
uniform sampler2D uNuTex;
uniform vec4 uTexRect;
uniform vec2 uTexSize;
// 予備の画像（CPU の基準の実装の ν）の、点 q を含む画素の値。画像の外は −2（塗らない）
vec2 fEscape(vec2 q) {
  vec2 t = (q - uTexRect.xy) / uTexRect.zw;
  if (t.x < 0.0 || t.y < 0.0 || t.x >= 1.0 || t.y >= 1.0) return vec2(-2.0);
  ivec2 p = ivec2(min(t * uTexSize, uTexSize - 1.0));
  float nu = texelFetch(uNuTex, p, 0).r;
  return nu < 0.0 ? vec2(-1.0) : vec2(floor(nu), nu);
}
#else
// z₀ = fStart(q) から z_n を順に調べ、|z_n| > R（NaN・無限大も）になった最初の n（0 ≤ n ≤ N）。回数の上限は uniform（ループを展開させない）
vec2 fEscape(vec2 q) {
  vec2 z = fStart(q);
  float r2max = uR * uR;
  for (int n = 0; n <= 100000; n++) {
    float r2 = dot(z, z);
    if (r2 > r2max || isnan(r2) || isinf(r2)) {
      float fn = float(n);
      float nu = fn;
      // なめらかにした回数（2.2）。値があふれた点（無限大・NaN）は整数の回数
      if (uDegree >= 2.0 && uR > 1.0 && !isinf(r2) && !isnan(r2)) nu = fn + 1.0 - log(0.5 * log(r2) / log(uR)) / log(uDegree);
      return vec2(fn, nu);
    }
    if (n >= uMaxIter) break;
    z = fStep(z, q);
  }
  return vec2(-1.0);
}
#endif
`

/** 塗り（画素の中の点の平均） */
export const FRACTAL_FRAGMENT = /* glsl */ `
uniform vec2 uQ0;
uniform vec2 uC;
uniform vec2 uDx;
uniform vec2 uDy;
uniform float uPeriod;
uniform float uShift;
uniform vec3 uInside;
uniform int uSamples;

// 色相の環（t は 0〜1。複素数の色分けと同じ作り方: 0 で赤、1/3 で緑、2/3 で青）
vec3 fPalette(float t) {
  vec3 rgb = clamp(abs(mod(t * 6.0 + vec3(0.0, 4.0, 2.0), 6.0) - 3.0) - 1.0, 0.0, 1.0);
  return mix(vec3(1.0), rgb, 0.85);
}

void main() {
  vec2 o = gl_FragCoord.xy - uC;
  vec3 col = vec3(0.0);
  float hit = 0.0;
  // 止まっているときは画素の中の 2 × 2 の点の平均（動いている間は中心の 1 点）
  for (int s = 0; s < 4; s++) {
    if (s >= uSamples) break;
    vec2 d = uSamples > 1 ? (vec2(float(s & 1), float(s >> 1)) - 0.5) * 0.5 : vec2(0.0);
    vec2 q = uQ0 + (o.x + d.x) * uDx + (o.y + d.y) * uDy;
    vec2 e = fEscape(q);
    if (e.x < -1.5) continue;
    hit += 1.0;
    col += e.x < 0.0 ? uInside : fPalette(fract(e.y / uPeriod + uShift));
  }
  if (hit == 0.0) discard;
  gl_FragColor = vec4(col / hit, 1.0);
  #include <colorspace_fragment>
}
`

const VERTEX = /* glsl */ `
void main() {
  gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
}
`

/** 予備の画像のテクスチャ（32 ビットの浮動小数点数 1 チャンネル。補間しない） */
export function fractalTexture(r: FractalRaster): THREE.DataTexture {
  const tex = new THREE.DataTexture(r.nu, r.w, r.h, THREE.RedFormat, THREE.FloatType)
  tex.minFilter = THREE.NearestFilter
  tex.magFilter = THREE.NearestFilter
  tex.generateMipmaps = false
  tex.needsUpdate = true
  return tex
}

/** 材質を作る（GLSL のコンパイルは、最初に描くとき three.js が行う）。glsl が空なら予備の画像を塗る材質 */
export function fractalMaterial(info: FractalInfo): THREE.ShaderMaterial {
  const uniforms: FractalUniforms = {
    uQ0: { value: new THREE.Vector2() },
    uC: { value: new THREE.Vector2() },
    uDx: { value: new THREE.Vector2(1, 0) },
    uDy: { value: new THREE.Vector2(0, 1) },
    uRatio: { value: 1 },
    uMaxIter: { value: 100 },
    uR: { value: 256 },
    uDegree: { value: 2 },
    uParam: { value: [] },
    uPeriod: { value: FRACTAL_DEFAULTS.period },
    uShift: { value: FRACTAL_DEFAULTS.shift },
    uInside: { value: new THREE.Color(FRACTAL_DEFAULTS.inside) },
    uSamples: { value: 4 },
    uNuTex: { value: null },
    uTexRect: { value: new THREE.Vector4(0, 0, 1, 1) },
    uTexSize: { value: new THREE.Vector2(1, 1) },
  }
  const head = info.glsl ? info.glsl : '#define F_TEXTURE 1\n'
  const mat = new THREE.ShaderMaterial({
    uniforms,
    vertexShader: VERTEX,
    fragmentShader: `precision highp int;\n${head}\n${FRACTAL_ESCAPE}\n${FRACTAL_FRAGMENT}`,
    transparent: false,
    depthWrite: false,
    depthTest: false,
    side: THREE.DoubleSide,
  })
  setFractalUniforms(uniforms, info)
  return mat
}

/**
 * 届いた結果で材質を作り直すか（Viewer の syncFractal）。GLSL が同じなら uniform だけを変える（c のスライダー・N・R・表示範囲）。
 * 予備の画像どうし（GLSL が空）も、テクスチャを入れ替えるだけで作り直さない
 */
export function needsNewFractalMaterial(old: { glsl: string } | undefined, info: FractalInfo): boolean {
  return !old || old.glsl !== info.glsl
}

/** 計算エンジンが返した回数の上限・脱出半径・次数・スライダーの値（と予備の画像）を uniform にする（GLSL は作り直さない） */
export function setFractalUniforms(u: FractalUniforms, info: FractalInfo) {
  u.uMaxIter.value = info.maxIter
  u.uR.value = info.radius
  u.uDegree.value = info.degree
  u.uParam.value = info.values.slice()
  const r = info.raster
  if (r) {
    const old = u.uNuTex.value
    u.uNuTex.value = fractalTexture(r)
    old?.dispose()
    u.uTexRect.value.set(r.rect[0], r.rect[2], r.rect[1] - r.rect[0], r.rect[3] - r.rect[2])
    u.uTexSize.value.set(r.w, r.h)
  }
}

/** 色の設定（式の ⚙）を uniform にする（計算し直さない）。周期は 0 より大きく、ずれは 0〜1 */
export function setFractalLook(u: FractalUniforms, o: FractalOptions | undefined) {
  const l = fractalLook(o)
  u.uPeriod.value = l.period
  u.uShift.value = l.shift
  u.uInside.value.set(l.inside)
}
