/**
 * 敷き詰め {p, q} を画素ごとに描く材質（文書 3 docs/plan-fractal-hyperbolic.md の Y1・2.5「敷き詰め: 材質が持つ」）。
 *
 * 計算エンジン（core/src/hyperbolic.rs の Tiling・TilingScene::info）が求めた基本の三角形と鏡の値を uniform で受け取り、
 * 画素の点を基本の三角形へ折り返す（GLSL の tRecord。手順は計算エンジンの Tiling::fold と同じ）:
 * 1. 原点の 2 枚の鏡（実軸と偏角 π/p の直線）: 偏角を π/p ごとの扇に分け、扇の番号 k で一度に扇 [0, π/p] へ折る（偶奇は k の偶奇）
 * 2. 3 本目の鏡 M（多角形の辺）の内側なら終わり
 * 3. 頂点 v の周りの 2 枚の鏡: T_v で v を原点に移し、π/q ごとの扇で一度に折って戻す（q が大きくても回数が増えない）
 * 平面の敷き詰めは、先に平行移動の格子で原点の近くへ寄せる（表示範囲が広くても回数が増えない）。
 *
 * 3 つの幾何は 1 つの式: 計量 λ(z) = 2/(1 + g|z|²)、等長変換 T_a(z) = (z − a)/(1 + g ā z)（g = −1 双曲・0 平面・1 球）。
 * 辺の線の太さは、折り返した点と M のふつうの距離に λ(z′)/λ(画素の点) を掛けて画素に直す（等長変換なので、写した回数の縮みを掛け合わせるのと同じ値）。
 *
 * - 画素 → 平面の座標は gpu2dMaterial.ts と同じ uQ0・uC・uDx・uDy（拡大縮小・移動で作り直さない）
 * - p・q・動かす点 a（スライダー）は uniform だけで変わり、GLSL を作り直さない（GLSL は 1 種類）
 * - 色: 三角形の偶奇の 2 色（式の色の薄い 2 色）か、多角形の中心と原点の多角形の中心の距離で配色（文書 3 の F8 の配色の表 fractalColor.ts）。
 *   上限の回数で止まった画素は灰色（文書 3 の 6 章）。双曲平面の外（円板の外・上半平面の下）は描かない
 * - Viewer は脱出時間の図の層（fractalMaterial.ts）と同じ所に置く（kind 'tiling'。押した点・表示範囲・画素の中の点の数は同じ）
 */
import * as THREE from 'three'

import { lutData, lutTexture } from './fractalColor.ts'
import type { FractalInfo } from './fractalMaterial.ts'
export { tilingInfo, type TilingInfo } from './tilingInfo.ts'
import { fractalLook } from './fractalStyle.ts'
import type { FractalOptions } from './types.ts'

/** ⚙ の既定: 辺の太さ 1.5 px・配色は多角形 6 層で 1 周 */
export const TILING_DEFAULTS = { edge: 1.5, period: 6 } as const

/** 上限の回数で止まった画素の色 */
export const TILING_GRAY = '#9a9a9a'

/**
 * 折り返しの芯（tools/gpu-y1 の検査もこれを使う）。`vec4 tRecord(vec2 q, float pix)` は画面の点 q（模型の座標）の
 * (状態, 偶奇, 多角形の中心の距離, 辺までの画素の数)。状態は 0 入った・−1 上限で止まった・−2 双曲平面の外。pix は 1 画素の平面の長さ
 */
export const TILING_GLSL = /* glsl */ `
uniform float uG;
uniform float uWp;
uniform float uWq;
uniform float uMc;
uniform float uMr;
uniform vec2 uV;
uniform float uVa;
uniform float uVs;
uniform vec2 uA;
uniform int uModel;
uniform int uMaxFold;
uniform vec2 uL1;
uniform vec2 uL2;

vec2 tMul(vec2 a, vec2 b) {
  return vec2(a.x * b.x - a.y * b.y, a.x * b.y + a.y * b.x);
}
vec2 tDiv(vec2 a, vec2 b) {
  return vec2(a.x * b.x + a.y * b.y, a.y * b.x - a.x * b.y) / dot(b, b);
}
// 点 a を原点へ運ぶ等長変換 T_a(z) = (z − a)/(1 + g ā z) と、その逆 (u + a)/(1 − g ā u)
vec2 tTo(vec2 a, vec2 z) {
  return tDiv(z - a, vec2(1.0, 0.0) + uG * tMul(vec2(a.x, -a.y), z));
}
vec2 tFrom(vec2 a, vec2 u) {
  return tDiv(u + a, vec2(1.0, 0.0) - uG * tMul(vec2(a.x, -a.y), u));
}
// 扇の折り返し: u の偏角を a1 から向き s で測り、幅 wd の扇の番号 k で扇 [0, wd] に折る。同じ等長変換を w にも当てる。鏡映の回数 k を返す
int tWedge(inout vec2 u, inout vec2 w, float a1, float s, float wd) {
  if (dot(u, u) == 0.0) return 0;
  float tau = 6.283185307179586;
  float th = s * (atan(u.y, u.x) - a1);
  th = th - tau * floor(th / tau);
  float k = floor(th / wd);
  bool odd = mod(k, 2.0) >= 1.0;
  float t2 = odd ? (k + 1.0) * wd - th : th - k * wd;
  u = length(u) * vec2(cos(a1 + s * t2), sin(a1 + s * t2));
  if (dot(w, w) > 0.0) {
    float pw = s * (atan(w.y, w.x) - a1);
    float w2 = odd ? (k + 1.0) * wd - pw : pw - k * wd;
    w = length(w) * vec2(cos(a1 + s * w2), sin(a1 + s * w2));
  }
  return int(k);
}
// 3 本目の鏡 M の、基本の三角形の側か
bool tInside(vec2 z) {
  if (uG == 0.0) return z.x <= uMc;
  float d = length(z - vec2(uMc, 0.0));
  return uG < 0.0 ? d >= uMr : d <= uMr;
}
float tLambda(vec2 z) {
  return 2.0 / (1.0 + uG * dot(z, z));
}
// 原点からの距離（双曲 2 artanh|z|・球 2 arctan|z|・平面 2|z|）
float tDist0(vec2 z) {
  float r = length(z);
  if (uG < 0.0) return log((1.0 + r) / max(1.0 - r, 1e-30));
  return uG > 0.0 ? 2.0 * atan(r) : 2.0 * r;
}
vec4 tRecord(vec2 q, float pix) {
  vec2 z = q;
  float lam;
  if (uG < 0.0 && uModel == 1) {
    // 上半平面の点 w → 円板の点 (w − i)/(w + i)。計量は 1/Im w
    if (q.y <= 0.0) return vec4(-2.0);
    z = tDiv(q - vec2(0.0, 1.0), q + vec2(0.0, 1.0));
    lam = 1.0 / q.y;
  } else {
    if (uG < 0.0 && dot(q, q) >= 1.0) return vec4(-2.0);
    lam = tLambda(q);
  }
  // 多角形の中心が a に来るように動かす
  z = tTo(uA, z);
  vec2 w = vec2(0.0);
  if (uG == 0.0) {
    float det = uL1.x * uL2.y - uL1.y * uL2.x;
    float s = floor((z.x * uL2.y - z.y * uL2.x) / det + 0.5);
    float t = floor((uL1.x * z.y - uL1.y * z.x) / det + 0.5);
    vec2 sh = s * uL1 + t * uL2;
    z -= sh;
    w -= sh;
  }
  int par = 0;
  for (int n = 0; n <= 1000000; n++) {
    int k1 = tWedge(z, w, 0.0, 1.0, uWp);
    par += k1;
    bool done = tInside(z);
    if (!done) {
      if (n >= uMaxFold || !(dot(z, z) < 1e30)) return vec4(-1.0, 0.0, 0.0, 1e9);
      vec2 u = tTo(uV, z);
      vec2 uw = tTo(uV, w);
      int k2 = tWedge(u, uw, uVa, uVs, uWq);
      z = tFrom(uV, u);
      w = tFrom(uV, uw);
      par += k2;
      // どちらの扇でも動かなかった: 丸めの分だけ M の外に見えているだけ
      done = k1 == 0 && k2 == 0;
    }
    if (done) {
      float gap = uG == 0.0 ? abs(z.x - uMc) : abs(length(z - vec2(uMc, 0.0)) - uMr);
      return vec4(0.0, float(par % 2), tDist0(w), gap * tLambda(z) / lam / pix);
    }
  }
  return vec4(-1.0, 0.0, 0.0, 1e9);
}
`

/** 塗り（画素の中の点の平均） */
export const TILING_FRAGMENT = /* glsl */ `
uniform vec2 uQ0;
uniform vec2 uC;
uniform vec2 uDx;
uniform vec2 uDy;
uniform float uRatio;
uniform int uSamples;
uniform int uFill;
uniform vec3 uColA;
uniform vec3 uColB;
uniform vec3 uEdgeCol;
uniform vec3 uGray;
uniform float uEdge;
uniform float uInr;
uniform float uTPeriod;
uniform float uShift;
uniform int uReverse;
uniform sampler2D uPalTex;

// 配色の表の行 0（主の配色）の t の色（fractalColor.ts の fLut と同じ読み方）
vec3 tLut(float t) {
  float x = clamp(t, 0.0, 1.0) * 255.0;
  float i = min(floor(x), 254.0);
  vec3 a = texelFetch(uPalTex, ivec2(int(i), 0), 0).rgb;
  vec3 b = texelFetch(uPalTex, ivec2(int(i) + 1, 0), 0).rgb;
  return mix(a, b, x - i);
}

vec3 tShade(vec4 e) {
  if (e.x < -0.5) return uGray;
  vec3 fill;
  if (uFill == 1) {
    // 多角形の中心の距離を内接円の直径で割った値（およそ何枚目か）を周期で配色に。奇の三角形は少し暗く
    float t = e.z >= 0.0 ? e.z / (2.0 * uInr) / uTPeriod + uShift : 0.0;
    t = t - floor(t);
    if (uReverse == 1) t = 1.0 - t;
    fill = tLut(t) * (e.y > 0.5 ? 0.82 : 1.0);
  } else {
    fill = e.y > 0.5 ? uColB : uColA;
  }
  if (uEdge > 0.0) {
    float hw = 0.5 * uEdge * uRatio;
    fill = mix(fill, uEdgeCol, 1.0 - smoothstep(hw - 0.5, hw + 0.5, e.w));
  }
  return fill;
}

void main() {
  vec2 o = gl_FragCoord.xy - uC;
  float pix = length(uDx);
  vec3 col = vec3(0.0);
  float hit = 0.0;
  // 止まっているときは画素の中の 2 × 2 の点の平均（動いている間は中心の 1 点）
  for (int s = 0; s < 4; s++) {
    if (s >= uSamples) break;
    vec2 d = uSamples > 1 ? (vec2(float(s & 1), float(s >> 1)) - 0.5) * 0.5 : vec2(0.0);
    vec4 e = tRecord(uQ0 + (o.x + d.x) * uDx + (o.y + d.y) * uDy, pix);
    if (e.x < -1.5) continue;
    hit += 1.0;
    col += tShade(e);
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

export interface TilingUniforms {
  [k: string]: THREE.IUniform
  uQ0: { value: THREE.Vector2 }
  uC: { value: THREE.Vector2 }
  uDx: { value: THREE.Vector2 }
  uDy: { value: THREE.Vector2 }
  uRatio: { value: number }
  uSamples: { value: number }
  uG: { value: number }
  uWp: { value: number }
  uWq: { value: number }
  uMc: { value: number }
  uMr: { value: number }
  uV: { value: THREE.Vector2 }
  uVa: { value: number }
  uVs: { value: number }
  uA: { value: THREE.Vector2 }
  uModel: { value: number }
  uMaxFold: { value: number }
  uL1: { value: THREE.Vector2 }
  uL2: { value: THREE.Vector2 }
  uInr: { value: number }
  uFill: { value: number }
  uColA: { value: THREE.Color }
  uColB: { value: THREE.Color }
  uEdgeCol: { value: THREE.Color }
  uGray: { value: THREE.Color }
  uEdge: { value: number }
  uTPeriod: { value: number }
  uShift: { value: number }
  uReverse: { value: number }
  /** 配色の表（fractalColor.ts の 256 × 4。行 0 だけ使う） */
  uPalTex: { value: THREE.DataTexture | null }
  /** 脱出時間の層と同じ片付け（Viewer の removeFractal）のための空き（使わない） */
  uNuTex: { value: THREE.Texture | null }
}

/** 材質を作る（GLSL は 1 種類。p・q・a・模型・色は uniform だけで変わる） */
export function tilingMaterial(info: FractalInfo): THREE.ShaderMaterial {
  const uniforms: TilingUniforms = {
    uQ0: { value: new THREE.Vector2() },
    uC: { value: new THREE.Vector2() },
    uDx: { value: new THREE.Vector2(1, 0) },
    uDy: { value: new THREE.Vector2(0, 1) },
    uRatio: { value: 1 },
    uSamples: { value: 4 },
    uG: { value: -1 },
    uWp: { value: Math.PI / 7 },
    uWq: { value: Math.PI / 3 },
    uMc: { value: 0 },
    uMr: { value: 0 },
    uV: { value: new THREE.Vector2() },
    uVa: { value: 0 },
    uVs: { value: 1 },
    uA: { value: new THREE.Vector2() },
    uModel: { value: 0 },
    uMaxFold: { value: 200 },
    uL1: { value: new THREE.Vector2() },
    uL2: { value: new THREE.Vector2() },
    uInr: { value: 1 },
    uFill: { value: 0 },
    uColA: { value: new THREE.Color() },
    uColB: { value: new THREE.Color() },
    uEdgeCol: { value: new THREE.Color() },
    uGray: { value: new THREE.Color(TILING_GRAY) },
    uEdge: { value: TILING_DEFAULTS.edge },
    uTPeriod: { value: TILING_DEFAULTS.period },
    uShift: { value: 0 },
    uReverse: { value: 0 },
    uPalTex: { value: lutTexture(lutData(undefined, 'escape')) },
    uNuTex: { value: null },
  }
  const mat = new THREE.ShaderMaterial({
    uniforms,
    vertexShader: VERTEX,
    fragmentShader: `precision highp int;\n${TILING_GLSL}\n${TILING_FRAGMENT}`,
    transparent: false,
    depthWrite: false,
    depthTest: false,
    side: THREE.DoubleSide,
  })
  setTilingUniforms(uniforms, info)
  return mat
}

/** 計算エンジンの値を uniform にする（GLSL は作り直さない） */
export function setTilingUniforms(u: TilingUniforms, info: FractalInfo) {
  const t = info.tiling
  if (!t) return
  u.uG.value = t.g
  u.uWp.value = t.wp
  u.uWq.value = t.wq
  u.uMc.value = t.c
  u.uMr.value = t.r
  u.uV.value.set(t.v[0], t.v[1])
  u.uVa.value = t.va
  u.uVs.value = t.vs
  u.uA.value.set(t.a[0], t.a[1])
  u.uModel.value = t.model
  u.uMaxFold.value = t.maxFold
  u.uL1.value.set(t.l1[0], t.l1[1])
  u.uL2.value.set(t.l2[0], t.l2[1])
  u.uInr.value = t.inradius > 0 ? t.inradius : 1
}

/** ⚙ の値（と式の色）をそろえたもの */
export interface TilingLook {
  /** 配色で塗るか（無ければ三角形の偶奇の 2 色） */
  palette: boolean
  /** 辺の太さ（画面の px。0 なら描かない。上限なし） */
  edge: number
  /** 配色の周期（多角形の何層で 1 周か） */
  period: number
  shift: number
  reverse: boolean
  /** 2 色・辺の色（#rrggbb） */
  colorA: string
  colorB: string
  edgeColor: string
}

const num = (v: unknown): v is number => typeof v === 'number' && Number.isFinite(v)
const HEX = /^#[0-9a-fA-F]{6}$/

/** #rrggbb の 2 色を、sRGB の数のまま t の割合で混ぜる */
function mixHex(a: string, b: string, t: number): string {
  const ch = (h: string, k: number) => parseInt(h.slice(1 + 2 * k, 3 + 2 * k), 16)
  const out = [0, 1, 2].map((k) => Math.round(ch(a, k) + (ch(b, k) - ch(a, k)) * t))
  return `#${out.map((v) => v.toString(16).padStart(2, '0')).join('')}`
}

/** ⚙ の値と式の色から見た目を決める（使えない値は既定。辺の太さ・周期に上限は置かない） */
export function tilingLook(o: FractalOptions | undefined, color: string): TilingLook {
  const c = HEX.test(color) ? color.toLowerCase() : '#2266cc'
  return {
    palette: o?.tileFill === 'palette',
    edge: num(o?.edge) && o.edge >= 0 ? o.edge : TILING_DEFAULTS.edge,
    period: num(o?.tilePeriod) && o.tilePeriod > 0 ? o.tilePeriod : TILING_DEFAULTS.period,
    shift: fractalLook(o).shift,
    reverse: o?.reverse === true,
    colorA: mixHex('#ffffff', c, 0.42),
    colorB: mixHex('#ffffff', c, 0.14),
    edgeColor: c,
  }
}

/** 見た目を uniform に入れる（計算し直さない。配色の表は中身が変わったときだけ書き換える） */
export function setTilingLook(u: TilingUniforms, o: FractalOptions | undefined, color: string) {
  const l = tilingLook(o, color)
  u.uFill.value = l.palette ? 1 : 0
  u.uEdge.value = l.edge
  u.uTPeriod.value = l.period
  u.uShift.value = l.shift
  u.uReverse.value = l.reverse ? 1 : 0
  u.uColA.value.set(l.colorA)
  u.uColB.value.set(l.colorB)
  u.uEdgeCol.value.set(l.edgeColor)
  const data = lutData(o, 'escape')
  const tex = u.uPalTex.value
  if (!tex) {
    u.uPalTex.value = lutTexture(data)
    return
  }
  const old = tex.image.data as Float32Array
  if (old.length === data.length && old.every((v, k) => v === data[k])) return
  old.set(data)
  tex.needsUpdate = true
}
