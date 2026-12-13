/**
 * 2D 表示の脱出時間の図を画素ごとに描く材質（文書 3 docs/plan-fractal-hyperbolic.md の F2・2.5）。
 *
 * 計算エンジン（core/src/fractal.rs の escape_gpu）が作った GLSL の決まった名前の関数
 * `vec2 fStart(vec2 q)`（初項 z₀）・`vec2 fStep(vec2 z, vec2 q)`（規則）を呼び、画素の平面の座標 q ごとに
 * z₀, z₁, … を |z_n| > R になるまで（n ≤ N まで。z_N まで調べる。F0 の数え方）くり返す。
 * 脱出した回数 n から、なめらかにした回数 ν = n + 1 − log_d(ln|z_n| / ln R)（2.2。次数 d < 2 なら ν = n）を作り、
 * 色は t = ν / 周期 + ずれ の小数部で配色の表（既定は紺と橙の環。ESCAPE_PALETTE）。脱出しない点は内側の色。
 *
 * - 画素 → 平面の座標は gpu2dMaterial.ts と同じ uQ0・uC・uDx・uDy（拡大縮小・移動で作り直さない。gpu2dMesh が描くたびに入れる）
 * - 回数の上限 N・脱出半径 R・次数 d・スライダー（uParam）は uniform。c のスライダー・N・R を変えても GLSL を作り直さない。
 *   色の周期・ずれ・内側の色も uniform（計算し直さない）
 * - 画素の中の点の数 uSamples: 止まっているときは 4（2 × 2 の平均）、動いている間も既定（keep）では 4 で、測ったコマが遅いときだけ 1
 *   （motionQuality.ts の fractalSampleCount。Viewer の applyQuality）
 * - GLSL に移せない式は、計算エンジンが CPU で作った予備の画像（ν の画像）を同じ色の作り方で塗る（#define F_TEXTURE）
 *
 * ニュートン法の図（文書 3 の F3。#define F_NEWTON）: 同じ fStart（z₀ = q）・fStep（z − f/f′）で z₀, z₁, … を調べ、
 * 計算エンジンが先に求めた根（uniform の uRoots。偏角の順）のどれかとの距離が ε 未満になった最初の k（0 ≤ k ≤ N）で止める。
 * 色相は根の番号で等分（ずれで回す）、明るさは k をなめらかにした ν で 0.25 + 0.75 · 2^(−ν / fade)（fade 回で半分ほど）。N 回で着かなければ内側の色
 *
 * 色相は根ごとの表 uRootHue（ニュートン法は 番号 / 根の数）。収束の図（文書 3 の F6 の 3。`@converge`）も同じ fNewton で、根の代わりに収束先の点
 * （周期軌道の点も）を uRoots に入れ、同じ軌道の点に同じ色相を入れる。規則が座標を使う形（点ごとの収束。uSelf = 1）は、
 * |z_{k+1} − z_k| < ε になった最初の k（0 ≤ k < N）で止め、番号は 0
 *
 * 組の状態・2 項の漸化式（文書 3 の F7。計算エンジンが #define F_STATE4 を付ける）: 状態は vec4 で、fStart・fStep の代わりに
 * 計算エンジンの `vec4 iStart(vec2 q)`・`vec4 iStep(vec4 s, vec2 q)` で回す。脱出の判定は状態のユークリッドの長さ（dot(s, s)）、
 * 根・収束先と比べるのはレーン 0（s.xy。2 項の漸化式では z_n）
 *
 * ジュリア集合の小窓（文書 3 の F4。#define F_JULIA。juliaWindow.ts）: マンデルブロ集合の形の行の同じ GLSL を使い、初項を画素の点 z₀ = q、
 * 規則の座標を 1 点 c（uniform の uJulia）にする（fStep(z, c)。fStart は呼ばない）。c は uniform だけで変わり、GLSL を作り直さない
 *
 * 色（文書 3 の F8。fractalColor.ts）: 画素の記録 fRecord(q) を配色の表と写し方で塗る fShade。罠・縞・内側・周期・領域・収束の回数の塗り方は
 * #define F_PAINT の別のループ（fEscapeP・fNewtonP）で数える（fEscape・fNewton は変えない）
 */
import { interiorEnabled, MANDELBROT_INTERIOR } from './mandelbrot.ts'
import * as THREE from 'three'

import { ESCAPE_PALETTE, FRACTAL_PAINT, paintUniforms, setPaintUniforms, type PaintUniforms } from './fractalColor.ts'
import { FRACTAL_DEFAULTS, fractalLook } from './fractalStyle.ts'
import type { CriticalHint, FractalOptions } from './types.ts'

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
  /** 予備の画像。ニュートン法の図では画素ごとに [根の番号, ν] の 2 つ（nu の長さが 2wh） */
  raster?: FractalRaster
  /**
   * ニュートン法の図（文書 3 の F3）なら 'newton'。根（Re, Im の並び）と、根に着いたとみなす距離 ε。
   * 反復の写像の行 iterate（F5）なら 'iterate'（固定の見せ方は無く、いつも点の群を動かす。iterateMaterial.ts）。
   * 敷き詰め（文書 3 の Y1）なら 'tiling'（材質は tilingMaterial.ts。GLSL は空で、値は tiling）
   */
  kind?: 'newton' | 'iterate' | 'tiling'
  roots?: number[]
  eps?: number
  /** 根（収束先の点）ごとの色相（0〜1）。無ければ 番号 / 根の数（ニュートン法） */
  hues?: number[]
  /** 収束の図（文書 3 の F6 の 3）か。own なら規則が座標を使う形（点ごとの収束: |z_{k+1} − z_k| < ε で着いたとみなす） */
  converge?: boolean
  own?: boolean
  /** ジュリア集合の小窓（文書 3 の F4）に使える行か（初項が座標を使わず規則が座標を使う・GPU で描ける） */
  julia?: boolean
  /** 動きの見せ方（文書 3 の F5）で GLSL に移せない式の、計算エンジンが前もって計算した点の群の軌道 */
  motion?: import('./iterateMaterial').IterateMotion
  /** 臨界点の案内（文書 3 の F7 の 3。初項の式の候補。材質は使わない） */
  critical?: CriticalHint
  /** 軌道の罠の点の既定（文書 3 の F8 の 3。ジュリア集合の形で z = 0 から十分回した点。無ければ 0） */
  trap0?: [number, number]
  /** 深い拡大を GPU の摂動法で描く材料（文書 3 の K3。deepGpu.ts が計算し、この材質は計算した ν の画像を予備の画像と同じく塗る） */
  deep?: import('./deepGpu.ts').DeepSource
  /**
   * 回数 N が多いので、ふつうの画面でも少しずつ描く（文書 8 の区切り。Viewer が付ける。deepGpu.ts の PlainSource）。
   * 材質は深い拡大と同じく、計算した ν の画像を塗る（1 コマで全部の回数を回すと GPU の時間切れで WebGL の文脈が失われるため）
   */
  progressive?: boolean
  /** 敷き詰め {p, q} の基本の三角形と鏡（文書 3 の Y1。kind 'tiling'。tilingMaterial.ts） */
  tiling?: import('./tilingInfo.ts').TilingInfo
}

/** ニュートン法の図で色を分ける根の数の上限（計算エンジンの MAX_ROOTS と同じ） */
export const FRACTAL_MAX_ROOTS = 16

/** GLSL の回数の上限（int の範囲。回数 N に上限は付けないが、uniform の int に入る所まで。文書 3 の K4） */
export const GLSL_INT_MAX = 2147483646

export interface FractalUniforms extends PaintUniforms {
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
  /**
   * 予備の画像（F_TEXTURE のときだけ）: ν のテクスチャと、その範囲 (0, 0, x₁ − x₀, y₁ − y₀)・画素の数。
   * 画像の左下 (x₀, y₀) は uQShift（GPU には送らない。gpu2dMesh が画素の座標から f64 で引いてから uQ0 に入れる。文書 3 の K1）
   */
  uNuTex: { value: THREE.Texture | null }
  uFallback: { value: THREE.Texture | null }
  uFallbackRect: { value: THREE.Vector4 }
  uProgressive: { value: boolean }
  uHasFinal: { value: boolean }
  uTexRect: { value: THREE.Vector4 }
  uTexSize: { value: THREE.Vector2 }
  uQShift: { value: [number, number] }
  /** ニュートン法の図（F_NEWTON のときだけ）: 根（16 個分の配列の前から uRootCount 個）・ε・明るさが半分になる回数 */
  uRoots: { value: THREE.Vector2[] }
  uRootCount: { value: number }
  uEps: { value: number }
  uFade: { value: number }
  /** 根ごとの色相（0〜1。16 個分）と、点ごとの収束か（1 なら |z_{k+1} − z_k| < ε。F6 の 3） */
  uRootHue: { value: number[] }
  uSelf: { value: number }
  /** ジュリア集合の小窓（F_JULIA のときだけ）: 規則の座標に入れる点 c（Re, Im） */
  uJulia: { value: THREE.Vector2 }
  /** 色（F8）の下請け（GLSL は使わない）: ニュートン法・収束の図か・計算エンジンの罠の点の既定・最後に入れた ⚙ の値 */
  uKindNewton: { value: boolean }
  uTrap0: { value: [number, number] | undefined }
  uLook: { value: FractalOptions | undefined }
}

/**
 * 脱出時間の芯（計算エンジンの GLSL の後ろにつなぐ。tools/gpu-f2 の検査もこれを使う）。
 * `vec2 fEscape(vec2 q)` は (n, ν)。脱出しなければ (−1, −1)
 */
export const FRACTAL_ESCAPE = /* glsl */ `
${MANDELBROT_INTERIOR}
uniform int uMaxIter;
uniform float uR;
uniform float uDegree;
#ifdef F_STATE4
// 状態は vec4（文書 3 の F7。計算エンジンが iStart・iStep を作る）
#define F_STATE vec4
#define F_BEGIN(q) iStart(q)
#define F_NEXT(s, q) iStep(s, q)
#else
#define F_STATE vec2
#define F_BEGIN(q) fStart(q)
#define F_NEXT(s, q) fStep(s, q)
#endif
#ifdef F_TEXTURE
uniform sampler2D uNuTex;
uniform vec4 uTexRect;
uniform vec2 uTexSize;
uniform sampler2D uFallback;
uniform vec4 uFallbackRect;
uniform bool uProgressive;
uniform bool uHasFinal;

// 前の絵も同じ画素位置から引く。範囲外・未計算は −2。
vec3 readEscape(sampler2D img, vec4 bounds, vec2 q) {
  vec2 t = (q - bounds.xy) / bounds.zw;
  if (t.x < 0.0 || t.y < 0.0 || t.x >= 1.0 || t.y >= 1.0) return vec3(-2.0);
  ivec2 size = textureSize(img, 0);
  return texelFetch(img, min(ivec2(t * vec2(size)), size - 1), 0).xyz;
}
vec3 fSampleEscape(vec2 q) {
  vec3 s = readEscape(uNuTex, uTexRect, q);
  if (s.x < -1.5 && uProgressive) {
    if (uFallbackRect.z != 0.0 && uFallbackRect.w != 0.0)
      s = readEscape(uFallback, uFallbackRect, q);
    // 未計算の画素には仮色を使う。反復途中の n,m を z_N として読まない。
    if (s.x < -1.5) s = vec3(-1.25, 0.0, 0.0);
  }
  return s;
}
#else
#ifdef F_JULIA
uniform vec2 uJulia;
#endif
// z₀ = fStart(q) から z_n を順に調べ、|z_n| > R（NaN・無限大も）になった最初の n（0 ≤ n ≤ N）。回数の上限は uniform（ループを展開させない）。
// ジュリア集合の小窓（F4）は z₀ = q・規則の座標 c = uJulia
vec2 fEscape(vec2 q) {
#ifdef F_JULIA
  vec2 z = q;
  vec2 qs = uJulia;
#else
  F_STATE z = F_BEGIN(q);
  vec2 qs = q;
#ifdef F_TEST_INTERIOR
  if (fInterior(q, z, uR)) return vec2(-1.0);
#endif
#endif
  float r2max = uR * uR;
  for (int n = 0; n <= 2147483646; n++) {
    float r2 = dot(z, z);
    if (r2 > r2max || isnan(r2) || isinf(r2)) {
      float fn = float(n);
      float nu = fn;
      // なめらかにした回数（2.2）。値があふれた点（無限大・NaN）は整数の回数
      if (uDegree >= 2.0 && uR > 1.0 && !isinf(r2) && !isnan(r2)) nu = fn + 1.0 - log(0.5 * log(r2) / log(uR)) / log(uDegree);
      return vec2(fn, nu);
    }
    if (n >= uMaxIter) break;
    z = F_NEXT(z, qs);
  }
  return vec2(-1.0);
}
#endif
#ifdef F_NEWTON
uniform vec2 uRoots[16];
uniform int uRootCount;
uniform float uEps;
uniform float uRootHue[16];
uniform int uSelf;
#ifdef F_TEXTURE
// 予備の画像（CPU の基準の実装の [根の番号, ν]）の、点 q を含む画素の値 (番号, k の見当, ν)。画像の外は −2（塗らない）
vec3 fNewton(vec2 q) {
  vec2 t = (q - uTexRect.xy) / uTexRect.zw;
  if (t.x < 0.0 || t.y < 0.0 || t.x >= 1.0 || t.y >= 1.0) return vec3(-2.0);
  ivec2 p = ivec2(min(t * uTexSize, uTexSize - 1.0));
  vec2 v = texelFetch(uNuTex, p, 0).rg;
  return v.x < 0.0 ? vec3(-1.0) : vec3(v.x, ceil(v.y), v.y);
}
#else
// z₀ = fStart(q) から z_k を順に調べ、最も近い根との距離が ε 未満になった最初の k（0 ≤ k ≤ N）で (根の番号, k, ν)。
// ν = k − log₂(ln|z_k − r| / ln ε) を [max(k − 1, 0), k] に収める（2 次の収束で続く）。着かない・値があふれたら (−1, −1, −1)。
// 点ごとの収束（uSelf = 1。F6 の 3）は、|z_{k+1} − z_k| < ε になった最初の k（0 ≤ k < N）で (0, k, ν)（ν は |z_{k+1} − z_k| で同じ式）
vec3 fNewton(vec2 q) {
  F_STATE z = F_BEGIN(q);
  float eps2 = uEps * uEps;
  for (int k = 0; k <= 2147483646; k++) {
    if (isnan(z.x) || isnan(z.y) || isinf(z.x) || isinf(z.y)) break;
    if (uSelf == 1) {
      if (k >= uMaxIter) break;
      F_STATE zn = F_NEXT(z, q);
      vec2 dz = zn.xy - z.xy;
      float s2 = dot(dz, dz);
      if (s2 < eps2) {
        float fk = float(k);
        float nu = fk - log2(0.5 * log(max(s2, 1e-30)) / log(uEps));
        return vec3(0.0, fk, clamp(nu, max(fk - 1.0, 0.0), fk));
      }
      z = zn;
      continue;
    }
    float best = 1e38;
    int bi = -1;
    for (int r = 0; r < 16; r++) {
      if (r >= uRootCount) break;
      vec2 d = z.xy - uRoots[r];
      float d2 = dot(d, d);
      if (d2 < best) {
        best = d2;
        bi = r;
      }
    }
    if (best < eps2) {
      float fk = float(k);
      float nu = fk - log2(0.5 * log(max(best, 1e-30)) / log(uEps));
      return vec3(float(bi), fk, clamp(nu, max(fk - 1.0, 0.0), fk));
    }
    if (k >= uMaxIter) break;
    z = F_NEXT(z, q);
  }
  return vec3(-1.0);
}
#endif
#endif
`

/** 塗り（画素の中の点の平均） */
export const FRACTAL_FRAGMENT = /* glsl */ `
${FRACTAL_PAINT}
uniform vec2 uQ0;
uniform vec2 uC;
uniform vec2 uDx;
uniform vec2 uDy;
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
    // 画素の記録（領域, 値…）を配色の表で塗る（文書 3 の F8。fractalColor.ts。ニュートン法（F3）は根の色相 × なめらかにした回数の明るさ）
    vec4 e = fRecord(q);
    if (e.x < -1.5) continue;
    hit += 1.0;
    col += fShade(e);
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

/** 配色を指定していないときの主の配色: 脱出時間の図は紺と橙（ESCAPE_PALETTE）、ニュートン法・収束の図は色相の環 */
export function paletteDefault(newton: boolean) {
  return newton ? 'hue' : ESCAPE_PALETTE
}

/** 予備の画像のテクスチャ（32 ビットの浮動小数点数 1 チャンネル。ニュートン法の図は 2 チャンネル。補間しない） */
export function fractalTexture(r: FractalRaster): THREE.DataTexture {
  const two = r.nu.length === 2 * r.w * r.h
  const tex = new THREE.DataTexture(r.nu, r.w, r.h, two ? THREE.RGFormat : THREE.RedFormat, THREE.FloatType)
  tex.minFilter = THREE.NearestFilter
  tex.magFilter = THREE.NearestFilter
  tex.generateMipmaps = false
  tex.needsUpdate = true
  return tex
}

/**
 * 材質を作る（GLSL のコンパイルは、最初に描くとき three.js が行う）。glsl が空なら予備の画像を塗る材質。
 * julia なら、ジュリア集合の小窓の材質（F4。#define F_JULIA。脱出時間の GLSL があるときだけ）
 */
export function fractalMaterial(info: FractalInfo, julia = false, paint = false): THREE.ShaderMaterial {
  const newton = info.kind === 'newton'
  const uniforms: FractalUniforms = {
    // 色（F8）。小窓は元の行の配色の表を写すので、自分の表を作らない
    ...paintUniforms(newton ? 'newton' : 'escape', !julia, paletteDefault(newton)),
    uKindNewton: { value: newton },
    uTrap0: { value: info.trap0 },
    uLook: { value: undefined },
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
    uFallback: { value: null },
    uFallbackRect: { value: new THREE.Vector4() },
    uProgressive: { value: false },
    uHasFinal: { value: false },
    uTexRect: { value: new THREE.Vector4(0, 0, 1, 1) },
    uTexSize: { value: new THREE.Vector2(1, 1) },
    uQShift: { value: [0, 0] },
    uRoots: { value: Array.from({ length: FRACTAL_MAX_ROOTS }, () => new THREE.Vector2()) },
    uRootCount: { value: 0 },
    uEps: { value: 1e-4 },
    uFade: { value: FRACTAL_DEFAULTS.fade },
    uRootHue: { value: new Array(FRACTAL_MAX_ROOTS).fill(0) },
    uSelf: { value: 0 },
    uJulia: { value: new THREE.Vector2() },
  }
  const head =
    (interiorEnabled ? '' : '#define F_NO_INTERIOR 1\n') +
    (julia && info.glsl && info.kind !== 'newton' ? '#define F_JULIA 1\n' : '') +
    (info.kind === 'newton' ? '#define F_NEWTON 1\n' : '') +
    // 広げた塗り方（F8。罠・縞・内側・周期・領域・収束の回数）。予備の画像を塗る材質では使わない
    (paint && !fractalTex(info) ? '#define F_PAINT 1\n' : '') +
    // 予備の画像があれば塗る（GLSL があっても、GPU の 32 ビットでは画素が見分けられない表示範囲。文書 3 の K1）
    (fractalTex(info) ? '#define F_TEXTURE 1\n' : info.glsl)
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
 * 届いた結果で材質を作り直すか（Viewer の syncFractal）。GLSL が同じなら uniform だけを変える（c のスライダー・N・R・表示範囲・ニュートン法の根）。
 * 予備の画像どうし（GLSL が空）も、テクスチャを入れ替えるだけで作り直さない。脱出時間とニュートン法（F3）の間では作り直す
 */
export function needsNewFractalMaterial(old: { glsl: string; kind?: FractalInfo['kind']; tex?: boolean } | undefined, info: FractalInfo): boolean {
  // 画像を塗る材質か（GLSL が空・GLSL があっても予備の画像がある。文書 3 の K1）。GLSL が同じでも、GPU と画像の間では作り直す
  return !old || old.glsl !== info.glsl || old.kind !== info.kind || (old.tex ?? !old.glsl) !== fractalTex(info)
}

/** 予備の画像を塗る材質になるか（GLSL が空か、予備の画像がある。深い拡大を GPU で描くとき（K3）・少しずつ描くときも、計算した ν の画像を塗る） */
export function fractalTex(info: FractalInfo): boolean {
  return !info.glsl || !!info.raster || !!info.deep || !!info.progressive
}

/**
 * ふつうの画面の脱出時間の図を少しずつ描くか（回数 N が PLAIN_PROGRESSIVE_ITER 以上の、GPU で描ける脱出時間の図。浮動小数点のテクスチャに描けるときだけ）。
 * ニュートン法・収束の図（N が小さい）と、予備の画像・深い拡大の図は今までどおり
 */
export function wantsProgressive(info: FractalInfo, floatTargets: boolean, threshold: number): boolean {
  return floatTargets && !info.kind && !!info.glsl && !info.raster && !info.deep && info.maxIter >= threshold
}

/** 計算エンジンが返した回数の上限・脱出半径・次数・スライダーの値（と予備の画像）を uniform にする（GLSL は作り直さない） */
export function setFractalUniforms(u: FractalUniforms, info: FractalInfo) {
  // 回数に上限は付けない（文書 3 の K4）。GLSL の int に入る所まで（ループの上限 2147483646 も同じ。中で uMaxIter で止まる）
  u.uMaxIter.value = Math.min(info.maxIter, GLSL_INT_MAX)
  u.uR.value = info.radius
  u.uDegree.value = info.degree
  u.uParam.value = info.values.slice()
  // ニュートン法の根（16 個まで）と ε
  const roots = info.roots ?? []
  const count = Math.min(FRACTAL_MAX_ROOTS, Math.floor(roots.length / 2))
  for (let k = 0; k < FRACTAL_MAX_ROOTS; k++) u.uRoots.value[k].set(k < count ? roots[2 * k] : 0, k < count ? roots[2 * k + 1] : 0)
  u.uRootCount.value = count
  u.uRootHue.value = rootHues(info, count)
  u.uSelf.value = info.own ? 1 : 0
  if (info.eps !== undefined) u.uEps.value = info.eps
  // 罠の点の既定（F8）が変わったら、色の uniform を入れ直す
  if (String(u.uTrap0.value) !== String(info.trap0)) {
    u.uTrap0.value = info.trap0
    setPaintUniforms(u, u.uLook.value, u.uKindNewton.value ? 'newton' : 'escape', info.trap0, paletteDefault(u.uKindNewton.value))
  }
  u.uHasFinal.value = !!(info.deep || info.progressive)
  const r = info.raster
  if (r) {
    const old = u.uNuTex.value
    u.uNuTex.value = fractalTexture(r)
    old?.dispose()
    u.uTexRect.value.set(0, 0, r.rect[1] - r.rect[0], r.rect[3] - r.rect[2])
    u.uQShift.value = [r.rect[0], r.rect[2]]
    u.uTexSize.value.set(r.w, r.h)
  } else u.uQShift.value = [0, 0]
}

/**
 * 根（収束先の点）ごとの色相（16 個分。0〜1）。計算エンジンが表を返していればそれ、無ければ 番号 / 根の数（ニュートン法の図。F3 と同じ）。
 * 点ごとの収束（own）は 1 色（0）
 */
export function rootHues(info: Pick<FractalInfo, 'hues' | 'own'>, count: number): number[] {
  const out = new Array(FRACTAL_MAX_ROOTS).fill(0)
  if (info.own) return out
  for (let k = 0; k < count; k++) out[k] = info.hues?.[k] ?? k / Math.max(count, 1)
  return out
}

/** 色の設定（式の ⚙）を uniform にする（計算し直さない）。周期は 0 より大きく、ずれは 0〜1 */
export function setFractalLook(u: FractalUniforms, o: FractalOptions | undefined) {
  const l = fractalLook(o)
  u.uPeriod.value = l.period
  u.uShift.value = l.shift
  u.uInside.value.set(l.inside)
  u.uFade.value = l.fade
  // 塗り方・配色・写し方（F8。配色の表は中身が変わったときだけ書き換える）
  u.uLook.value = o
  setPaintUniforms(u, o, u.uKindNewton.value ? 'newton' : 'escape', u.uTrap0.value, paletteDefault(u.uKindNewton.value))
}
