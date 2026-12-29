/**
 * 反復の写像で点の群を動かす材質（文書 3 docs/plan-fractal-hyperbolic.md の F5。動きの見せ方）。
 *
 * 点 1 つ = 頂点 1 つ。頂点のバッファは持たず、頂点の番号 i（gl_VertexID）から始めの点 q を作る
 * （点 i = j·nx + c は q = (x₀ + (c + 0.5)/nx·(x₁ − x₀), y₀ + (j + 0.5)/ny·(y₁ − y₀))。j = 0 が下端の行。計算エンジンの iterate_grid と同じ並び）。
 * 頂点シェーダーで、初項 s₀ = iStart(q) から ⌊t⌋ 回 iStep を回し、もう 1 回で次の点を出して t の小数部で直線につなぐ（決めたこと 1）。
 * 回数 t・範囲・数・色はどれも uniform なので、t を動かしても範囲・数を変えても材質は作り直さない。
 *
 * - 1 回の反復は、計算エンジンが作った F2 の `fStart`・`fStep`（脱出時間・ニュートン法・iterate の行で同じ組み立て）を使う。
 *   状態は vec4 で持ち（今は初めの 2 成分 = 複素数 z か平面の点 (x, y)）、描く位置は初めの 2 成分。
 *   F7 の組の状態（u_n, v_n）は、計算エンジンが `vec4 iStart(vec2 q)`・`vec4 iStep(vec4 s, vec2 q)` を直接作り、`#define I_STATE4` で下の包みを外す
 * - GLSL に移せない式は、計算エンジンが CPU で前もって計算した軌道（点 × 回数の位置）を RG のテクスチャで読む（`#define I_TEXTURE`）
 * - 描かない点（決めたこと 4）: 値が NaN・無限大になった点は以後描かない。表示範囲の 4 倍（中心から縦横に幅の 2 倍）の外にある間は描かない
 * - 色: 始めの位置の偏角（始めの点の範囲の中心から見た向き）で色相の環（既定）。ニュートン法の行は、行き着く根の色（固定の見せ方と同じ
 *   fNewton。GLSL に移せない式は計算エンジンが前もって求めた根の番号）にも切り替えられる。色のずれで色相を回す。
 *   色は固定の見せ方と同じ配色の表（文書 3 の F8。fractalColor.ts の uPalTex。主の配色の行 uPalRow。向きを逆にも効く）
 * - 位置は、頂点の座標から K0 の基準点 uOrigin（表示範囲の中心。今は 0）を引いてから行列を掛ける（K0 が入っても同じ形で使える）
 */
import * as THREE from 'three'

import { lutData, lutTexture } from './fractalColor.ts'
import { FRACTAL_ESCAPE, FRACTAL_MAX_ROOTS, rootHues, type FractalInfo } from './fractalMaterial.ts'
import { fractalLook } from './fractalStyle.ts'
import type { FractalOptions } from './types.ts'

/** 前もって計算した軌道（CPU の道。plot.worker.ts が MeshResult から作る） */
export interface IterateMotion {
  /** 始めの点の範囲 [x₀, x₁, y₀, y₁] と横・縦の数 */
  rect: [number, number, number, number]
  nx: number
  ny: number
  /** 回数 N（軌道は s₀ … s_N） */
  steps: number
  /** 回 k の点 i の位置が [2 (k n + i)]・[2 (k n + i) + 1]（n = nx·ny）。roots なら、その後ろに点ごとの行き着く根の番号（着かなければ −1） */
  data: Float32Array
  roots: boolean
}

/**
 * 点の位置の芯（頂点シェーダー。計算エンジンの GLSL（fStart・fStep）の後ろにつなぐ。tools/gpu-f5 の検査もこれを使う）。
 * `vec2 iPosition(int i, float t, out bool ok)` は点 i の回数 t の位置。描かない点は ok = false
 */
export const ITERATE_CORE = /* glsl */ `
uniform float uT;
uniform int uSteps;
uniform vec4 uBox;
uniform int uNx;
uniform int uNy;
bool iFinite(vec2 p) {
  return !(isnan(p.x) || isnan(p.y) || isinf(p.x) || isinf(p.y));
}
// 点 i の始めの点 q（計算エンジンの iterate_grid と同じ並び）
vec2 iSeed(int i) {
  int c = i - (i / uNx) * uNx;
  int j = i / uNx;
  return uBox.xy + (vec2(float(c), float(j)) + 0.5) / vec2(float(uNx), float(uNy)) * uBox.zw;
}
#ifdef I_TEXTURE
uniform highp sampler2D uPath;
uniform int uPathW;
// 前もって計算した軌道の、回 k の点 i の位置
vec2 iPathAt(int i, int k) {
  int idx = k * uNx * uNy + i;
  return texelFetch(uPath, ivec2(idx - (idx / uPathW) * uPathW, idx / uPathW), 0).rg;
}
vec2 iPosition(int i, float t, out bool ok) {
  float tc = clamp(t, 0.0, float(uSteps));
  int k = int(floor(tc));
  float f = tc - float(k);
  vec2 a = iPathAt(i, k);
  ok = iFinite(a);
  if (!ok || f <= 0.0) return a;
  vec2 b = iPathAt(i, k + 1);
  ok = iFinite(b);
  return mix(a, b, f);
}
#else
#ifndef I_STATE4
// 状態は vec4（今は初めの 2 成分だけ使う。F7 の組の状態は計算エンジンが iStart・iStep を直接作る）
vec4 iStart(vec2 q) {
  return vec4(fStart(q), 0.0, 0.0);
}
vec4 iStep(vec4 s, vec2 q) {
  return vec4(fStep(s.xy, q), 0.0, 0.0);
}
#endif
// s₀ = iStart(q) から ⌊t⌋ 回進め、t の小数部で次の点との間を直線でつなぐ。途中で有限でなくなったら ok = false（以後描かない）。
// 回数の上限は uniform（ループを展開させない）
vec2 iPosition(int i, float t, out bool ok) {
  float tc = clamp(t, 0.0, float(uSteps));
  int k = int(floor(tc));
  float f = tc - float(k);
  vec2 q = iSeed(i);
  vec4 s = iStart(q);
  ok = iFinite(s.xy);
  for (int n = 0; n < 2147483646; n++) {
    if (n >= k || !ok) break;
    s = iStep(s, q);
    ok = iFinite(s.xy);
  }
  if (!ok || f <= 0.0) return s.xy;
  vec4 s2 = iStep(s, q);
  ok = iFinite(s2.xy);
  return mix(s.xy, s2.xy, f);
}
#endif
`

/** 頂点シェーダー（位置・はみ出す点・色） */
export const ITERATE_VERTEX = /* glsl */ `
uniform vec4 uView;
uniform vec2 uOrigin;
uniform float uSize;
uniform int uColor;
uniform float uShift;
uniform vec3 uInside;
uniform sampler2D uPalTex;
uniform int uPalRow;
uniform int uReverse;
#ifndef F_NEWTON
uniform int uRootCount;
uniform float uRootHue[16];
#endif
varying vec3 vColor;

// 主の配色（文書 3 の F8。fractalColor.ts の配色の表の行 uPalRow。t は 0〜1。既定は色相の環で、fractalMaterial.ts の固定の見せ方と同じ色）
vec3 iPalette(float t) {
  if (uReverse == 1) t = 1.0 - t;
  float x = clamp(t, 0.0, 1.0) * 255.0;
  float i = min(floor(x), 254.0);
  vec3 a = texelFetch(uPalTex, ivec2(int(i), uPalRow), 0).rgb;
  vec3 b = texelFetch(uPalTex, ivec2(int(i) + 1, uPalRow), 0).rgb;
  return mix(a, b, x - i);
}

#ifdef I_TEXTURE
// 前もって求めた行き着く根の番号（軌道の後ろ。着かなければ −1）
float iRoot(int i) {
  return iPathAt(i, uSteps + 1).r;
}
#elif defined(F_NEWTON)
float iRoot(int i) {
  return fNewton(iSeed(i)).x;
}
#else
float iRoot(int i) {
  return -1.0;
}
#endif

void main() {
  int i = gl_VertexID;
  bool ok;
  vec2 p = iPosition(i, uT, ok);
  // 表示範囲の 4 倍（中心から縦横に幅の 2 倍）の外・有限でない点は描かない
  vec2 c = 0.5 * (uView.xy + uView.zw);
  vec2 h = 2.0 * (uView.zw - uView.xy);
  if (!ok || abs(p.x - c.x) > h.x || abs(p.y - c.y) > h.y) {
    gl_Position = vec4(2.0, 2.0, 2.0, 1.0);
    gl_PointSize = 0.0;
    vColor = vec3(0.0);
    return;
  }
  if (uColor == 1) {
    float r = iRoot(i);
    vColor = r < 0.0 ? uInside : iPalette(fract(uRootHue[int(r + 0.5)] + uShift));
  } else {
    vec2 d = iSeed(i) - (uBox.xy + 0.5 * uBox.zw);
    vColor = iPalette(fract(atan(d.y, d.x) / 6.28318530718 + uShift));
  }
  gl_Position = projectionMatrix * modelViewMatrix * vec4(p - uOrigin, 0.0, 1.0);
  gl_PointSize = uSize;
}
`

const FRAGMENT = /* glsl */ `
varying vec3 vColor;
void main() {
  gl_FragColor = vec4(vColor, 1.0);
  #include <colorspace_fragment>
}
`

export interface IterateUniforms {
  [k: string]: THREE.IUniform
  uT: { value: number }
  uSteps: { value: number }
  /** 始めの点の範囲 (x₀, y₀, x₁ − x₀, y₁ − y₀) と横・縦の数 */
  uBox: { value: THREE.Vector4 }
  uNx: { value: number }
  uNy: { value: number }
  /** 描く範囲 (x₀, y₀, x₁, y₁)（画面に見えている範囲。Viewer が描くたびに入れる） */
  uView: { value: THREE.Vector4 }
  /** K0 の基準点 o（頂点の座標から引く。今は 0） */
  uOrigin: { value: THREE.Vector2 }
  /** 点の大きさ（画素） */
  uSize: { value: number }
  /** 0: 始めの位置の偏角、1: 行き着く根 */
  uColor: { value: number }
  uShift: { value: number }
  uInside: { value: THREE.Color }
  /** 配色の表（文書 3 の F8。fractalColor.ts）と主の配色の行（ニュートン法・収束は 2、ほかは 0）・向きを逆に */
  uPalTex: { value: THREE.DataTexture | null }
  uPalRow: { value: number }
  uReverse: { value: number }
  uParam: { value: number[] }
  /** 前もって計算した軌道（I_TEXTURE のときだけ）と、そのテクスチャの横の画素の数 */
  uPath: { value: THREE.Texture | null }
  uPathW: { value: number }
  /** 行き着く根の色（ニュートン法の行。fNewton が使う。fractalMaterial.ts と同じ名前） */
  uMaxIter: { value: number }
  uR: { value: number }
  uDegree: { value: number }
  uRoots: { value: THREE.Vector2[] }
  uRootCount: { value: number }
  uEps: { value: number }
  /** 根（収束先の点）ごとの色相と、点ごとの収束か（fractalMaterial.ts と同じ。F6 の 3） */
  uRootHue: { value: number[] }
  uSelf: { value: number }
}

/** 前もって計算した軌道のテクスチャの横の画素の数 */
const PATH_WIDTH = 4096

/**
 * 前もって計算した軌道を RG のテクスチャにする（横 4096 画素。根の番号は軌道の後ろの n 画素の R）。
 * テクスチャが大きすぎる（縦が GPU の上限を超える）・場所が取れないときは、理由の文を投げる（画面は前の数に戻す）
 */
export function iterateTexture(m: IterateMotion, maxSize: number): THREE.DataTexture {
  const n = m.nx * m.ny
  const texels = (m.steps + 1) * n + (m.roots ? n : 0)
  const w = Math.min(PATH_WIDTH, Math.max(1, texels))
  const h = Math.ceil(texels / w)
  if (h > maxSize || w > maxSize) throw new Error(`点の軌道が GPU のテクスチャの大きさの上限（${maxSize} × ${maxSize}）を超えます`)
  let data: Float32Array
  try {
    data = new Float32Array(w * h * 2)
  } catch {
    throw new Error(`点の軌道を入れる場所が取れません（${Math.round((w * h * 8) / 1e6)} MB）`)
  }
  const path = (m.steps + 1) * n * 2
  data.set(m.data.subarray(0, path))
  if (m.roots) for (let i = 0; i < n; i++) data[path + 2 * i] = m.data[path + i]
  const tex = new THREE.DataTexture(data, w, h, THREE.RGFormat, THREE.FloatType)
  tex.minFilter = THREE.NearestFilter
  tex.magFilter = THREE.NearestFilter
  tex.generateMipmaps = false
  tex.needsUpdate = true
  return tex
}

/**
 * 材質を作る（GLSL のコンパイルは、最初に描くとき three.js が行う）。info.glsl が空なら、前もって計算した軌道（motion）を読む材質。
 * ニュートン法の行で GLSL があれば、行き着く根の色のために fNewton（fractalMaterial.ts の FRACTAL_ESCAPE）も入れる
 */
export function iterateMaterial(info: FractalInfo): THREE.ShaderMaterial {
  const uniforms: IterateUniforms = {
    uT: { value: 0 },
    uSteps: { value: info.maxIter },
    uBox: { value: new THREE.Vector4(-1, -1, 2, 2) },
    uNx: { value: 256 },
    uNy: { value: 256 },
    uView: { value: new THREE.Vector4(-2, -2, 2, 2) },
    uOrigin: { value: new THREE.Vector2() },
    uSize: { value: 2 },
    uColor: { value: 0 },
    uShift: { value: 0 },
    uInside: { value: new THREE.Color('#000000') },
    uPalTex: { value: lutTexture(lutData(undefined, info.kind === 'newton' ? 'newton' : 'escape')) },
    uPalRow: { value: info.kind === 'newton' ? 2 : 0 },
    uReverse: { value: 0 },
    uParam: { value: [] },
    uPath: { value: null },
    uPathW: { value: PATH_WIDTH },
    uMaxIter: { value: info.maxIter },
    uR: { value: 256 },
    uDegree: { value: 0 },
    uRoots: { value: Array.from({ length: FRACTAL_MAX_ROOTS }, () => new THREE.Vector2()) },
    uRootCount: { value: 0 },
    uEps: { value: 1e-4 },
    uRootHue: { value: new Array(FRACTAL_MAX_ROOTS).fill(0) },
    uSelf: { value: 0 },
  }
  const newton = info.kind === 'newton'
  const head = info.glsl
    ? `${newton ? '#define F_NEWTON 1\n' : ''}${info.glsl}\n${newton ? FRACTAL_ESCAPE : ''}`
    : '#define I_TEXTURE 1\n'
  const mat = new THREE.ShaderMaterial({
    uniforms,
    vertexShader: `precision highp float;\nprecision highp int;\n${head}\n${ITERATE_CORE}\n${ITERATE_VERTEX}`,
    fragmentShader: FRAGMENT,
    transparent: false,
    depthWrite: false,
    depthTest: false,
  })
  setIterateInfo(uniforms, info)
  return mat
}

/** 届いた結果を作り直すか（GLSL・種類（ニュートン法かどうか）が変われば作り直す。軌道のテクスチャどうしは入れ替えるだけ） */
export function needsNewIterateMaterial(old: { glsl: string; kind?: FractalInfo['kind'] } | undefined, info: FractalInfo): boolean {
  return !old || old.glsl !== info.glsl || (old.kind === 'newton') !== (info.kind === 'newton')
}

/** 計算エンジンが返した回数の上限・スライダーの値・根を uniform にする（GLSL は作り直さない） */
export function setIterateInfo(u: IterateUniforms, info: FractalInfo) {
  u.uSteps.value = info.motion ? info.motion.steps : info.maxIter
  u.uMaxIter.value = info.maxIter
  u.uParam.value = info.values.slice()
  const roots = info.roots ?? []
  const count = Math.min(FRACTAL_MAX_ROOTS, Math.floor(roots.length / 2))
  for (let k = 0; k < FRACTAL_MAX_ROOTS; k++) u.uRoots.value[k].set(k < count ? roots[2 * k] : 0, k < count ? roots[2 * k + 1] : 0)
  u.uRootCount.value = count
  u.uRootHue.value = rootHues(info, count)
  u.uSelf.value = info.own ? 1 : 0
  if (info.eps !== undefined) u.uEps.value = info.eps
}

/** 見た目（回数 t・色・色のずれ・収束しない点の色）を uniform にする（計算し直さない） */
export function setIterateLook(u: IterateUniforms, o: FractalOptions | undefined, newton: boolean) {
  const l = fractalLook(o)
  u.uT.value = Math.min(Math.max(0, typeof o?.t === 'number' && Number.isFinite(o.t) ? o.t : 0), u.uSteps.value)
  u.uShift.value = l.shift
  u.uInside.value.set(l.inside)
  u.uColor.value = newton && o?.color === 'root' ? 1 : 0
  // 配色（文書 3 の F8。固定の見せ方と同じ表。中身が変わったときだけ書き換える）
  const data = lutData(o, newton ? 'newton' : 'escape')
  const tex = u.uPalTex.value
  if (tex && !(tex.image.data as Float32Array).every((v, k) => v === data[k])) {
    ;(tex.image.data as Float32Array).set(data)
    tex.needsUpdate = true
  }
  u.uPalRow.value = newton ? 2 : 0
  u.uReverse.value = o?.reverse ? 1 : 0
}

/** 始めの点の範囲と横・縦の数を uniform にする */
export function setIterateGrid(u: IterateUniforms, box: [number, number, number, number], nx: number, ny: number) {
  u.uBox.value.set(box[0], box[2], box[1] - box[0], box[3] - box[2])
  u.uNx.value = nx
  u.uNy.value = ny
}
