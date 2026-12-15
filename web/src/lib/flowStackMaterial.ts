/**
 * 流れの絵の断面の積み重ねの層（文書 10 の SL9）。
 *
 * 断面ごとの数の画像（flowStack.ts）を 1 つの 3D テクスチャ（横 w × 縦 h × 断面 n、RG）にため、画面の範囲 R（積み重ねを作ったとき）に貼った
 * 長方形の画素ごとに、断面の位置 uPos の所を読んで、画像の層（rasterMaterial.ts）と同じ rasterColor で塗る。
 * 値（FTLE・LIC）はテクスチャの線形補間（横・縦は双一次、断面の間は線形。Float32 を補間できない端末は半精度）、
 * 分類（吸引域）は近いほうの画素・近いほうの断面（番号を混ぜない）。位置が範囲の外なら端の断面
 */
import * as THREE from 'three'
import { RASTER_COLOR_GLSL, RASTER_MISSING, RASTER_VERTEX, setRasterOptions } from './rasterMaterial.ts'
import { RASTER_CLASS, type RasterOptions } from './rasterColor.ts'
import type { FlowStackData } from './flowStack.ts'

const FRAGMENT = /* glsl */ `
uniform highp sampler3D uStack;
uniform float uSlices;
uniform vec2 uZ;
uniform float uPos;
varying vec2 vUv;
${RASTER_COLOR_GLSL}
void main() {
  float t = uZ.y > uZ.x ? clamp((uPos - uZ.x) / (uZ.y - uZ.x), 0.0, 1.0) : 0.0;
  // 断面 k の中心は (k + ½)/n（分類は NearestFilter なので、近いほうの断面になる）
  float w = (t * (uSlices - 1.0) + 0.5) / uSlices;
  vec4 d = texture(uStack, vec3(vUv, w));
  vec4 c = rasterColor(d.r, d.g);
  if (c.a <= 0.0) discard;
  gl_FragColor = c;
  #include <colorspace_fragment>
}
`

/** 積み重ねの 3D テクスチャ（RG。値が無い所は RASTER_MISSING。分類は最も近い点、ほかは線形の補間） */
export function flowStackTexture(s: FlowStackData, floatLinear: boolean): THREE.Data3DTexture {
  const nearest = s.kind === RASTER_CLASS
  const half = !nearest && !floatLinear
  const f32 = new Float32Array(s.data.length)
  for (let k = 0; k < s.data.length; k++) {
    const v = s.data[k]
    f32[k] = Number.isFinite(v) ? v : RASTER_MISSING
  }
  const data = half ? Uint16Array.from(f32, (v) => THREE.DataUtils.toHalfFloat(v)) : f32
  const tex = new THREE.Data3DTexture(data, s.w, s.h, s.n)
  tex.format = THREE.RGFormat
  tex.type = half ? THREE.HalfFloatType : THREE.FloatType
  tex.internalFormat = half ? 'RG16F' : 'RG32F'
  tex.magFilter = tex.minFilter = nearest ? THREE.NearestFilter : THREE.LinearFilter
  tex.wrapS = tex.wrapT = tex.wrapR = THREE.ClampToEdgeWrapping
  tex.generateMipmaps = false
  tex.unpackAlignment = 1
  tex.needsUpdate = true
  return tex
}

export function flowStackMaterial(s: FlowStackData, tex: THREE.Data3DTexture, pos: number): THREE.ShaderMaterial {
  return new THREE.ShaderMaterial({
    uniforms: {
      uStack: { value: tex },
      uSlices: { value: s.n },
      uZ: { value: new THREE.Vector2(s.z0, s.z1) },
      uPos: { value: pos },
      uKind: { value: s.kind },
      uRange: { value: new THREE.Vector4(0, 1, 0, 1) },
      uMono: { value: 0 },
      uStyle: { value: 0 },
      uChannel: { value: 0 },
      uShade: { value: 1 },
      uChannels: { value: 2 },
      // 画像の層と同じ uniform（個数は積み重ねにならないが、同じシェーダーの部品を使うので置く）
      uSigned: { value: 0 },
    },
    vertexShader: RASTER_VERTEX,
    fragmentShader: FRAGMENT,
    // 画像の層と同じ描き方（不透明の扱いで、床の格子の後・式の線の前）
    transparent: false,
    depthWrite: false,
    depthTest: false,
    side: THREE.DoubleSide,
  })
}

/** 色の設定（画像の層と同じ uniform） */
export function setFlowStackOptions(mat: THREE.ShaderMaterial, opt: RasterOptions) {
  setRasterOptions(mat, opt)
}

/** 断面の位置を変える（計算し直さない） */
export function setFlowStackPos(mat: THREE.ShaderMaterial, pos: number) {
  mat.uniforms.uPos.value = pos
}
