/**
 * 画素ごとの値の画像の層（文書 4 `docs/plan-visual-extras.md` の B0・2.4 の 4）。
 *
 * 計算エンジンの数の画像（吸引域・FTLE・LIC）を DataTexture にして、表示範囲の平面（縦 0）のほかの図形より奥に貼る。
 * 色はシェーダーが決める（rasterColor.ts と同じ計算）ので、色の設定を変えても計算し直さない。2D 表示のときだけ使う
 */
import * as THREE from 'three'
import { COLORMAP_GLSL } from './surfaceMaterial'
import {
  CLASS_COLORS,
  COUNT_ALPHA,
  COUNT_NEG,
  COUNT_ZERO,
  ESCAPE_COLOR,
  FIBRE_ALPHA,
  FIBRE_GRAY,
  FIBRE_STRIPE,
  FIBRE_UNSURE,
  GRAY_COLOR,
  OTHER_COLOR,
  RASTER_CLASS,
  RASTER_COUNT,
  RASTER_VALUE,
  RIDGE_BLUE,
  RIDGE_RED,
  type RasterInfo,
  type RasterOptions,
} from './rasterColor'
import { axisOrigin } from './origin.ts'

export { rasterColor, rasterDefaults, type RasterInfo, type RasterOptions, type RasterKind } from './rasterColor'

/** 値が無い所（NaN）の代わりに入れる数。テクスチャを半精度にしても表せ（最大 65504）、本物の値（FTLE・濃さ・‖F‖・番号）には出てこない */
export const RASTER_MISSING = -6e4
const MISSING = RASTER_MISSING

export interface RasterUniforms {
  [k: string]: THREE.IUniform
  uData: { value: THREE.DataTexture }
  uKind: { value: number }
  /** チャンネル 1・2 の範囲 [下 1, 上 1, 下 2, 上 2] */
  uRange: { value: THREE.Vector4 }
  uMono: { value: number }
  /** 値の塗り方（0 なめらかな色、1 分かれ目の線） */
  uStyle: { value: number }
  uChannel: { value: number }
  uShade: { value: number }
  uChannels: { value: number }
  /** 個数（MP0）を向きを付けて塗るか */
  uSigned: { value: number }
  /** 個数を「写像か」の帯（RL8）の色で塗るか */
  uFibre: { value: number }
}

const srgb = (c: [number, number, number]) => `vec3(${c.map((v) => Math.pow(v, 2.2).toFixed(6)).join(', ')})`

/**
 * 色の付け方の GLSL（uniform・定数と rasterColor。画像の層と、断面の積み重ねの層（flowStackMaterial.ts。文書 10 の SL9）が同じものを使う）
 */
export const RASTER_COLOR_GLSL = /* glsl */ `
uniform float uKind;
uniform vec4 uRange;
uniform float uMono;
uniform float uStyle;
uniform float uChannel;
uniform float uShade;
uniform float uChannels;
uniform float uSigned;
uniform float uFibre;
${COLORMAP_GLSL}
const vec3 CLASS_COLORS[8] = vec3[8](${CLASS_COLORS.map(srgb).join(', ')});
const vec3 ESCAPE = ${srgb(ESCAPE_COLOR)};
const vec3 GRAY = ${srgb(GRAY_COLOR)};
const vec3 OTHER = ${srgb(OTHER_COLOR)};
const vec3 RED = ${srgb(RIDGE_RED)};
const vec3 BLUE = ${srgb(RIDGE_BLUE)};
bool missing(float v) { return v < -1e4; }
float unit(float v, vec2 r) { return r.y > r.x ? (v - r.x) / (r.y - r.x) : 0.5; }
// rasterColor.ts の rasterColor と同じ
vec4 rasterColor(float a, float b) {
  bool hasB = uChannels > 1.5 && !missing(b);
  if (uKind < 0.5) {
    if (missing(a)) return vec4(0.0);
    float k = floor(a + 0.5);
    if (k == -1.0) return vec4(ESCAPE, 1.0);
    if (k == -3.0) return vec4(OTHER, 1.0);
    if (k < 0.0) return vec4(GRAY, 1.0);
    vec3 c = CLASS_COLORS[int(mod(k, 8.0))];
    float f = uShade > 0.5 && hasB ? 1.0 - 0.5 * clamp(b, 0.0, 1.0) : 1.0;
    return vec4(c * f, 1.0);
  }
  if (uKind < 1.5) {
    if (uStyle < 0.5) {
      bool second = uChannel > 0.5;
      float v = second ? b : a;
      if (missing(v) || (second && uChannels < 1.5)) return vec4(GRAY, 0.6);
      return vec4(colormap(clamp(unit(v, second ? uRange.zw : uRange.xy), 0.0, 1.0), 0.0, vec3(0.0)), 1.0);
    }
    float fa = missing(a) ? 0.0 : pow(clamp(unit(a, uRange.xy), 0.0, 1.0), 2.0);
    float fb = hasB ? pow(clamp(unit(b, uRange.zw), 0.0, 1.0), 2.0) : 0.0;
    if (missing(a) && (!hasB || uRange.w <= uRange.z)) return vec4(GRAY, 0.6);
    float alpha = 1.0 - (1.0 - fa) * (1.0 - fb);
    if (alpha <= 0.0) return vec4(0.0);
    return vec4((RED * fa * (1.0 - fb) + BLUE * fb) / alpha, alpha);
  }
  if (uKind > 3.5) {
    // 類の値（文書 13 の QT0。rasterColor.ts の quotientColor と同じ）
    if (missing(a)) return vec4(0.0);
    if (missing(b) || uChannels < 1.5) return vec4((colormap(clamp(a, 0.0, 1.0), 0.0, vec3(0.0)) + 1.0) * 0.5, 1.0);
    float t = atan(b, a) / 6.283185307179586;
    vec3 h = 0.5 + 0.5 * (0.5 + 0.5 * cos(6.283185307179586 * (vec3(t) + vec3(0.0, 2.0, 1.0) / 3.0)));
    return vec4(pow(h, vec3(2.2)), 1.0);
  }
  if (uKind > 2.5) {
    // 個数（MP0。rasterColor.ts の countColor と同じ。式の塗りの上に半透明で重ねる）
    if (uFibre > 0.5) {
      // 「写像か」の帯（RL8。rasterColor.ts の fibreColor と同じ。無限は画面の斜線）
      float f = b >= 0.5 ? 1.0 : ${FIBRE_UNSURE.toFixed(4)};
      if (a == 0.0) return vec4(${srgb(FIBRE_GRAY)}, ${FIBRE_ALPHA.zero.toFixed(4)} * f);
      if (a == -1.0) {
        bool line = mod(gl_FragCoord.x + gl_FragCoord.y, ${FIBRE_STRIPE.toFixed(1)}) < ${(FIBRE_STRIPE * 0.4).toFixed(1)};
        return vec4(RED, (line ? ${FIBRE_ALPHA.stripe.toFixed(4)} : ${FIBRE_ALPHA.gap.toFixed(4)}) * f);
      }
      if (a < 1.5) return vec4(0.0);
      float al = a < 2.5 ? ${FIBRE_ALPHA.many[0].toFixed(4)} : a < 3.5 ? ${FIBRE_ALPHA.many[1].toFixed(4)} : ${FIBRE_ALPHA.many[2].toFixed(4)};
      return vec4(RED, al * f);
    }
    if (missing(a) || a <= 0.0) return vec4(0.0);
    float mid = ${COUNT_ALPHA[0].toFixed(4)};
    float dark = ${COUNT_ALPHA[1].toFixed(4)};
    if (uSigned < 0.5) {
      float al = a <= 1.0 ? 0.0 : a <= 2.0 ? mid * (a - 1.0) : a <= 3.0 ? mid + (dark - mid) * (a - 2.0) : dark;
      return vec4(0.0, 0.0, 0.0, al);
    }
    float fade = clamp(a, 0.0, 1.0);
    float k = floor(b + 0.5);
    if (k >= 2.0) return vec4(0.0, 0.0, 0.0, (k == 2.0 ? mid : dark) * fade);
    if (k == 1.0) return vec4(0.0);
    if (k == 0.0) return vec4(vec3(${COUNT_ZERO[0].toFixed(4)}), ${COUNT_ZERO[1].toFixed(4)} * fade);
    if (k == -1.0) return vec4(vec3(${COUNT_NEG[0][0].toFixed(5)}), ${COUNT_NEG[0][1].toFixed(4)} * fade);
    return vec4(vec3(${COUNT_NEG[1][0].toFixed(5)}), ${COUNT_NEG[1][1].toFixed(4)} * fade);
  }
  if (missing(a)) return vec4(0.0);
  float g = clamp(unit(a, uRange.xy), 0.0, 1.0);
  if (uMono > 0.5 || !hasB) return vec4(vec3(pow(g, 2.2)), 1.0);
  vec3 c = (colormap(clamp(unit(b, uRange.zw), 0.0, 1.0), 3.0, vec3(0.0)) + 1.0) * 0.5;
  return vec4(c * (0.15 + 0.85 * g), 1.0);
}
`

const FRAGMENT = /* glsl */ `
uniform sampler2D uData;
varying vec2 vUv;
${RASTER_COLOR_GLSL}
void main() {
  vec4 d = texture2D(uData, vUv);
  vec4 c = rasterColor(d.r, d.g);
  if (c.a <= 0.0) discard;
  gl_FragColor = c;
  #include <colorspace_fragment>
}
`

export const RASTER_VERTEX = /* glsl */ `
varying vec2 vUv;
void main() {
  vUv = uv;
  gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
}
`

/**
 * 画像を DataTexture にする（2 チャンネル。NaN は MISSING）。分類は近いほうの画素（番号を混ぜない）、ほかは双一次の補間。
 * `floatLinear` が無い端末（float のテクスチャを補間できない）では、補間するものは半精度にする
 */
export function rasterTexture(info: RasterInfo, floatLinear: boolean): THREE.DataTexture {
  const n = info.w * info.h
  // 分類と「写像か」の帯（RL8）は近いほうの画素（番号・列ごとの点の数を混ぜない）
  const nearest = info.kind === RASTER_CLASS || !!info.fibres
  const half = !nearest && !floatLinear
  const f32 = new Float32Array(n * 2)
  for (let k = 0; k < n; k++) {
    for (let c = 0; c < 2; c++) {
      const v = c < info.channels ? info.data[k * info.channels + c] : NaN
      f32[2 * k + c] = Number.isFinite(v) ? v : MISSING
    }
  }
  const data = half ? Uint16Array.from(f32, (v) => THREE.DataUtils.toHalfFloat(v)) : f32
  const tex = new THREE.DataTexture(data, info.w, info.h, THREE.RGFormat, half ? THREE.HalfFloatType : THREE.FloatType)
  tex.internalFormat = half ? 'RG16F' : 'RG32F'
  tex.magFilter = tex.minFilter = nearest ? THREE.NearestFilter : THREE.LinearFilter
  tex.wrapS = tex.wrapT = THREE.ClampToEdgeWrapping
  tex.generateMipmaps = false
  tex.flipY = false
  tex.needsUpdate = true
  return tex
}

export function rasterMaterial(info: RasterInfo, tex: THREE.DataTexture): THREE.ShaderMaterial {
  const uniforms: RasterUniforms = {
    uData: { value: tex },
    uKind: { value: info.kind },
    uRange: { value: new THREE.Vector4(0, 1, 0, 1) },
    uMono: { value: 0 },
    uStyle: { value: 0 },
    uChannel: { value: 0 },
    uShade: { value: 1 },
    uChannels: { value: info.channels },
    uSigned: { value: 0 },
    uFibre: { value: 0 },
  }
  return new THREE.ShaderMaterial({
    uniforms,
    vertexShader: RASTER_VERTEX,
    fragmentShader: FRAGMENT,
    // 不透明の扱い（three.js は不透明な物を先に描くので、renderOrder −5 で床の格子の後・式の線の前に描ける）。
    // 半透明にすると、不透明な線を全部描いた後に上から塗ってしまう。半分透ける塗り方（分かれ目の線）だけ setRasterOptions で半透明にする
    transparent: false,
    depthWrite: false,
    depthTest: false,
    side: THREE.DoubleSide,
  })
}

/** 色の設定を uniform にする（計算し直さない） */
export function setRasterOptions(mat: THREE.ShaderMaterial, opt: RasterOptions) {
  const u = mat.uniforms as RasterUniforms
  u.uRange.value.set(opt.range[0], opt.range[1], opt.range2[0], opt.range2[1])
  u.uMono.value = opt.mono ? 1 : 0
  u.uStyle.value = opt.valueStyle === 'ridge' ? 1 : 0
  u.uChannel.value = opt.channel
  u.uShade.value = opt.shade ? 1 : 0
  u.uSigned.value = opt.signed ? 1 : 0
  u.uFibre.value = opt.fibres ? 1 : 0
  // 個数（MP0）は式の塗りの上に半透明で重ねる（rasterMesh の renderOrder も変える）
  const blend = (u.uKind.value === RASTER_VALUE && opt.valueStyle === 'ridge') || u.uKind.value === RASTER_COUNT
  if (mat.transparent !== blend) {
    mat.transparent = blend
    mat.needsUpdate = true
  }
}

/** 画像の範囲 rect に貼る長方形（縦 0 の平面。ほかの図形より先に描くので、奥に見える） */
export function rasterMesh(mat: THREE.ShaderMaterial, rect: [number, number, number, number], shape?: RasterInfo['shape']): THREE.Mesh {
  const [x0, x1, y0, y1] = rect
  // 中心が大きく幅が小さい範囲（文書 3 の K0）は、基準点に置いて形はそこからの差で持つ（32 ビットの頂点で四角形がずれない。ふつうは 0）
  const ax = axisOrigin(x0, x1)
  const ay = axisOrigin(y0, y1)
  let geo: THREE.BufferGeometry = new THREE.PlaneGeometry(x1 - x0, y1 - y0)
  if (shape) {
    geo = new THREE.BufferGeometry()
    geo.setAttribute('position', new THREE.BufferAttribute(Float32Array.from({ length: (shape.uv.length / 2) * 3 }, (_, k) => (k % 3 === 2 ? 0 : (shape.uv[2 * Math.floor(k / 3) + (k % 3)] - 0.5) * (k % 3 === 0 ? x1 - x0 : y1 - y0))), 3))
    geo.setAttribute('uv', new THREE.BufferAttribute(shape.uv, 2))
    geo.setIndex(new THREE.BufferAttribute(shape.indices, 1))
  }
  geo.translate((x0 + x1) / 2 - ax, (y0 + y1) / 2 - ay, 0)
  const m = new THREE.Mesh(geo, mat)
  if (ax !== 0 || ay !== 0) m.position.set(ax, ay, 0)
  m.raycast = () => {} // カーソルの下の点は、式のメッシュで求める
  m.frustumCulled = false
  m.renderOrder = -5 // 床の格子（−10000）の後、ほかの図形の前
  // 個数（文書 13 の MP0）は式の塗りを暗くする層なので、塗りの後（半透明の塗りより後・印や札より前）
  if ((mat.uniforms as RasterUniforms).uKind.value === RASTER_COUNT) m.renderOrder = 1
  return m
}
