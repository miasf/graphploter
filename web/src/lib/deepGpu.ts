/**
 * 深い拡大を GPU の摂動法で描く（文書 3 docs/plan-fractal-hyperbolic.md の K3）。
 *
 * 計算エンジン（core/src/perturb.rs の deep_gpu）が、画面の中心の基準の軌道 $Z_m$ と、差の式の GLSL（`fDelta`・`xDelta`。K2 の DeltaPoly から）を作る。
 * GPU は画素ごとに、中心の軌道からのずれ $\delta$ だけを 32 ビットで回す（K2 の perturb_pixel と同じ手順）:
 *
 * - 毎回 $z = Z_m + \delta$ で脱出を調べる。リベース（Zhuoran 2021）: $\lvert z - Z_0\rvert < \lvert\delta\rvert$ か、$m$ が軌道の終わりなら $\delta \leftarrow z - Z_0$、$m \leftarrow 0$
 * - $\delta$ と $e$ を「`vec2` の仮数 + 指数」（`vec3` の z に指数。指数を分けた数）で持ち、毎回仮数を $[1, 2)$ にそろえ直す。
 *   $\lvert\delta\rvert \ge 2^{-120/p}$（$p$ は差の式の $\delta$ の最高次。マンデルブロ集合なら $2^{-60}$。計算エンジンの `D_PLAIN_EXP`）の間は、ふつうの `vec2` で回す
 *   （$\delta^p$ が f32 の正規の数に残り、f32 の下に落ちる $e$ の項は $\delta$ の項に比べて 0）。リベースの後や、軌道が 0 に近づいて小さくなったら、
 *   指数を分けた数に戻す（画素ごと・毎回。幅では決めない: ジュリア集合は $\delta_1 = e^2$ なので、幅 $10^{-30}$ でも f32 の下に落ちる）。
 *   指数は 32 ビットの浮動小数点数で持つので、$2^{\pm 2^{24}}$（$10^{\pm 500\text{ 万}}$）まで。$10^{-300}$ の上限（K4）を外しても動く
 * - 少しずつ描く: 画素ごとの状態（$\delta$・道・$\nu$・$n$・$m$・リベースの回数）を 2 枚の浮動小数点のテクスチャ（RGBA32F を 2 つ書く描画先）に書き、
 *   1 コマで `chunk` 回ずつ進める（2 組を交互に読み書き）。`chunk` はコマの間隔から決め（目標 30 ms）、上限は 2,000 回
 * - 描き終わった画素から色を付ける（脱出時間の材質 fractalMaterial.ts の予備の画像の塗り（F_TEXTURE）で、状態のテクスチャの r = $\nu$ を塗る。
 *   まだの画素は r = −2）。前の絵は通常 R32F、最終値で塗る場合は RGBA32F で z_N も保持する
 * - 進み具合（描き終わった画素の割合）は、状態を 32 × 32 の区画で数えたものを非同期で読み戻す
 *
 * ふつうの画面の回数の多い脱出時間の図（文書 8 の区切り。PlainSource）も、同じ形で少しずつ描く: 状態は z そのもの（A）と ν・回数（B）。
 * 1 コマで全部の回数を回すと、N が数百万で 1 コマが GPU の時間切れ（Windows の TDR、約 2 秒）を超えて WebGL の文脈が失われるため
 */
import { interiorEnabled, MANDELBROT_INTERIOR } from './mandelbrot.ts'
import * as THREE from 'three'

import { rebasePoint, type Rebase } from './deepView.ts'

/** 計算エンジンが返した、深い拡大を GPU で描く材料（plot.worker.ts が MeshResult から作る） */
export interface DeepSource {
  /** 差の式の GLSL（fDelta・xDelta・fDelta0・xDelta0 と uniform の uBeta・uSigma） */
  glsl: string
  /** 基準の軌道のテクスチャ（RGBA32F、横 4096。点 m ごとに 3 texel） */
  orbit: Float32Array
  /** 基準軌道の生成時間（ミリ秒） */
  orbitMs?: number
  /** 軌道の点の数 M + 1 */
  len: number
  escaped: boolean
  /** 軌道を打ち切ったか（文書 3 の K4。メモリの守り。perturb.rs の ORBIT_MAX_POINTS）。終わりに来た画素は脱出しない点にする */
  cut?: boolean
  /** 画面の座標の単位 10^k = scale[0] · 2^scale[1] */
  scale: [number, number]
  /** uBeta の Re, Im の並び、続けて uSigma の Re, Im の並び */
  coefs: Float32Array
  nBeta: number
  nSigma: number
}

/**
 * ふつうの画面（摂動法を使わない）の脱出時間の図を少しずつ描く材料（文書 8 の区切り）。glsl は計算エンジンの fStart・fStep
 * （組の状態なら iStart・iStep と #define F_STATE4）と uniform の uParam、values はその値
 */
export interface PlainSource {
  plain: true
  glsl: string
  values: number[]
  /** ジュリア集合の小窓（文書 3 の F4）: 初項を画素の点 z₀ = q、規則の座標を 1 点 c にする（fractalMaterial.ts の F_JULIA と同じ） */
  julia?: [number, number]
}

/**
 * 回数の上限 N がこれ以上なら、ふつうの画面の脱出時間の図も少しずつ描く（1 コマで全部回さない）。K4 の測定（RTX 2060）で
 * N = 200,000 は拡大縮小の間の 1 コマが最大 484 ms。遅い端末でも時間切れ（約 2 秒）に届かないよう、その 1/4 から
 */
export const PLAIN_PROGRESSIVE_ITER = 50_000
/** ふつうの画面の図の 1 コマで進める回数の上限（1 回が軽いので深い拡大より大きく。実際の回数はコマの間隔で決める） */
export const PLAIN_CHUNK_MAX = 1_000_000

/** 基準の軌道の 1 点あたりの texel の数と、テクスチャの横の数（perturb.rs の GPU_TEXELS・GPU_ORBIT_WIDTH） */
export const DEEP_TEXELS = 3
export const DEEP_ORBIT_WIDTH = 4096
/** 1 コマで進める回数の上限（GPU が止まらないように。6 章）と、目標の 1 コマの時間 */
export const DEEP_CHUNK_MAX = 2000
export const DEEP_FRAME_MS = 30
const PREVIEW_INTERVAL_MS = 64
const PREVIEW_CHUNK = 192
/** リベースの回数がこれを超えた画素は、?debug=1 で赤く塗って数える */
export const DEEP_REBASE_RED = 1000
/** 進み具合を数える区画の数（横・縦） */
export const DEEP_COUNT_GRID = 32

/** 指数を分けた数の道具（vec3: xy が仮数（大きいほうの成分の絶対値が [1, 2)）、z が指数。0 は X_ZERO） */
export const DEEP_X = /* glsl */ `
#define X_ZERO vec3(0.0, 0.0, -1e30)
vec2 dMul(vec2 a, vec2 b) { return vec2(a.x * b.x - a.y * b.y, a.x * b.y + a.y * b.x); }
// 2^k（k は整数の値の float）。f32 の正規の数の下は 0、上は無限大
float xPow2(float k) {
  if (k < -126.0) return 0.0;
  if (k > 127.0) return intBitsToFloat(0x7f800000);
  return intBitsToFloat((int(k) + 127) << 23);
}
// m · 2^e をそろえた形に（大きいほうの成分の指数を取り出して仮数を割る。frexp は GLSL ES 3.00 に無いのでビットで）
vec3 xNorm(vec2 m, float e) {
  float a = max(abs(m.x), abs(m.y));
  if (a == 0.0) return X_ZERO;
  int k = ((floatBitsToInt(a) >> 23) & 255) - 127;
  if (k == 128) return vec3(m, e);
  if (k == -127) {
    m *= 16777216.0;
    e -= 24.0;
    k = ((floatBitsToInt(max(abs(m.x), abs(m.y))) >> 23) & 255) - 127;
  }
  return vec3(m * intBitsToFloat((127 - k) << 23), e + float(k));
}
vec3 xOf(vec2 c) { return xNorm(c, 0.0); }
vec3 xMul(vec3 a, vec3 b) { return xNorm(dMul(a.xy, b.xy), a.z + b.z); }
vec3 xScale(vec3 a, vec2 c) { return xNorm(dMul(a.xy, c), a.z); }
vec3 xAdd(vec3 a, vec3 b) {
  if (a.z < b.z) {
    vec3 t = a;
    a = b;
    b = t;
  }
  float d = a.z - b.z;
  if (d > 40.0) return a;
  return xNorm(a.xy + b.xy * intBitsToFloat((127 - int(d)) << 23), a.z);
}
vec2 xPlain(vec3 a) { return a.xy * xPow2(a.z); }
// |a| < |b|
bool xLess(vec3 a, vec3 b) {
  if (b.x == 0.0 && b.y == 0.0) return false;
  if (a.x == 0.0 && a.y == 0.0) return true;
  float d = a.z - b.z;
  if (d > 4.0) return false;
  if (d < -4.0) return true;
  return dot(a.xy, a.xy) * xPow2(2.0 * d) < dot(b.xy, b.xy);
}
// |a| < |b|（ふつうの数。2 乗が f32 の下に落ちないよう、大きいほうで割ってから比べる）
bool dLess(vec2 a, vec2 b) {
  float s = max(max(abs(a.x), abs(a.y)), max(abs(b.x), abs(b.y)));
  if (s == 0.0) return false;
  float t = 1.0 / s;
  a *= t;
  b *= t;
  return dot(a, a) < dot(b, b);
}
`

/** 全画面の三角形（頂点は位置だけ。GLSL ES 3.00） */
export const DEEP_VERTEX = /* glsl */ `
in vec3 position;
void main() {
  gl_Position = vec4(position.xy, 0.0, 1.0);
}
`

const HEAD = `precision highp float;
precision highp int;
precision highp sampler2D;
`

/**
 * 1 コマぶん進める描き方（GLSL ES 3.00。#version の行は付けない）。delta は計算エンジンの差の式（fDelta・xDelta・fDelta0・xDelta0）。
 * 状態 A = (δ の仮数か δ, δ の指数, 道（1 なら指数を分けた数）)、B = (ν（−2: まだ、−1: 脱出しない）, n, m, リベースの回数)
 */
export function deepComputeSource(delta: string): string {
  return `${HEAD}${DEEP_X}
${delta}
uniform sampler2D uOrbit;
uniform sampler2D uStateA;
uniform sampler2D uStateB;
uniform int uFirst;
uniform int uChunk;
uniform int uMaxIter;
uniform int uLast;
// 1 なら軌道を打ち切った（文書 3 の K4）: 軌道の終わりに来た画素はリベースせず、脱出しない点にする（perturb.rs の perturb_pixel と同じ）
uniform int uCut;
// 1 ならいつも指数を分けた数で（確かめる用）
uniform int uExt;
uniform int uRebase;
uniform float uR;
uniform float uDegree;
// 画素 → 基準の軌道の中心からのずれ ÷ 10^k（uC の画素が uQ0）と、10^k = uScale.x · 2^uScale.y
uniform vec2 uQ0;
uniform vec2 uC;
uniform vec2 uDx;
uniform vec2 uDy;
uniform vec2 uScale;
layout(location = 0) out vec4 oA;
layout(location = 1) out vec4 oB;

vec4 orbitAt(int m, int j) {
  int i = m * ${DEEP_TEXELS} + j;
  return texelFetch(uOrbit, ivec2(i & ${DEEP_ORBIT_WIDTH - 1}, i >> ${Math.log2(DEEP_ORBIT_WIDTH)}), 0);
}

// なめらかにした回数（fractalMaterial.ts の fEscape と同じ式。0 より下にしない（−2 は「まだ」の印））
float deepSmooth(int n, float r2) {
  float fn = float(n);
  if (uDegree >= 2.0 && uR > 1.0 && !isinf(r2) && !isnan(r2)) fn = fn + 1.0 - log(0.5 * log(r2) / log(uR)) / log(uDegree);
  return max(fn, 0.0);
}

void main() {
  ivec2 px = ivec2(gl_FragCoord.xy);
  vec2 q = uQ0 + (gl_FragCoord.x - uC.x) * uDx + (gl_FragCoord.y - uC.y) * uDy;
  // 画素と中心の差 e（指数を分けた数と、ふつうの数）
  vec3 ex = xNorm(q * uScale.x, uScale.y);
  vec2 ep = xPlain(ex);
  vec4 A;
  vec4 B;
  if (uFirst == 1) {
    // δ₀（指数を分けた数で始め、大きければ次の回でふつうの数に）
    A = vec4(xDelta0(ex), 1.0);
    B = vec4(-2.0, 0.0, 0.0, 0.0);
  } else {
    A = texelFetch(uStateA, px, 0);
    B = texelFetch(uStateB, px, 0);
    // 描き終わった画素はそのまま
    if (B.x > -1.5) {
      oA = A;
      oB = B;
      return;
    }
  }
  int n = int(B.y);
  int m = int(B.z);
  float reb = B.w;
  bool ext = A.w > 0.5;
  vec2 dp = A.xy;
  vec3 dx = A.xyz;
  float r2max = uR * uR;
  float nu = -2.0;
  for (int it = 0; it < ${DEEP_CHUNK_MAX}; it++) {
    if (it >= uChunk) break;
    vec4 o = orbitAt(m, 0);
    vec2 z = o.xy + (ext ? xPlain(dx) : dp);
    float r2 = dot(z, z);
    if (r2 > r2max || isnan(r2) || isinf(r2)) {
      nu = deepSmooth(n, r2);
      break;
    }
    if (n >= uMaxIter) {
      // 終了した画素は n,m を再開に使わないので、最後の z_N を保存できる。
      oA = A;
      oB = vec4(-1.0, z, reb);
      return;
    }
    if (m == uLast && uCut == 1) {
      nu = -1.25; // 軌道の打ち切り。z_N は不明
      break;
    }
    // リベース: z − Z₀ = (Z_m − Z₀) + δ
    if (m == uLast || uRebase == 1) {
      if (ext) {
        vec4 t1 = orbitAt(m, 1);
        vec4 t2 = orbitAt(m, 2);
        vec3 zd = xAdd(vec3(t1.zw, t2.y), dx);
        if (m == uLast || xLess(zd, dx)) {
          dx = zd;
          m = 0;
          reb += 1.0;
        }
      } else {
        vec2 zd = o.zw + dp;
        if (m == uLast || dLess(zd, dp)) {
          dp = zd;
          m = 0;
          reb += 1.0;
          o = orbitAt(0, 0);
        }
      }
    }
    // 道を選ぶ: ずれが小さくなったら指数を分けた数に（f32 の数のまま写す）
    if (!ext && (uExt == 1 || max(abs(dp.x), abs(dp.y)) < xPow2(D_PLAIN_EXP))) {
      ext = true;
      dx = xOf(dp);
    }
    if (ext) {
      vec4 t1 = orbitAt(m, 1);
      vec4 t2 = orbitAt(m, 2);
      dx = xDelta(vec3(t1.xy, t2.x), dx, ex);
      // 大きくなったら、ふつうの数に（行き来しないよう 4 ビット空ける）
      if (uExt == 0 && dx.z > D_PLAIN_EXP + 4.0) {
        ext = false;
        dp = xPlain(dx);
      }
    } else dp = fDelta(o.xy, dp, ep);
    m++;
    n++;
  }
  oA = ext ? vec4(dx, 1.0) : vec4(dp, 0.0, 0.0);
  oB = vec4(nu, float(n), float(m), reb);
}
`
}

/**
 * ふつうの画面の脱出時間の図を 1 コマぶん進める描き方（GLSL ES 3.00）。glsl は計算エンジンの fStart・fStep（か iStart・iStep）。
 * 状態 A = z（vec2 の状態は xy）、B = (ν（−2: まだ、−1: 脱出しない）, 回数の下の 16 ビット, 上の位, 0)。
 * 脱出の判定・なめらかにした回数は fractalMaterial.ts の fEscape と同じ（ν は 0 より下にしない。−2・−1 は印）
 */
export function plainComputeSource(glsl: string, julia = false): string {
  return `${HEAD}
${julia ? '#define F_JULIA 1\n' : ''}${glsl}
${MANDELBROT_INTERIOR}
uniform bool uSkipInterior;
#ifdef F_STATE4
#define F_STATE vec4
#define F_BEGIN(q) iStart(q)
#define F_NEXT(s, q) iStep(s, q)
#define F_PACK(z) (z)
#define F_UNPACK(a) (a)
#else
#define F_STATE vec2
#define F_BEGIN(q) fStart(q)
#define F_NEXT(s, q) fStep(s, q)
#define F_PACK(z) vec4(z, 0.0, 0.0)
#define F_UNPACK(a) (a).xy
#endif
uniform sampler2D uStateA;
uniform sampler2D uStateB;
uniform int uFirst;
uniform int uChunk;
uniform int uMaxIter;
uniform float uR;
uniform float uDegree;
uniform vec2 uQ0;
uniform vec2 uC;
uniform vec2 uDx;
uniform vec2 uDy;
uniform vec2 uJulia;
layout(location = 0) out vec4 oA;
layout(location = 1) out vec4 oB;

void main() {
  ivec2 px = ivec2(gl_FragCoord.xy);
  vec2 q = uQ0 + (gl_FragCoord.x - uC.x) * uDx + (gl_FragCoord.y - uC.y) * uDy;
  F_STATE z;
  int n = 0;
  if (uFirst == 1) {
#ifdef F_JULIA
    z = q;
#else
    z = F_BEGIN(q);
#ifdef F_TEST_INTERIOR
    if (uSkipInterior && fInterior(q, z, uR)) {
      oA = vec4(0.0);
      oB = vec4(-1.0, 0.0, 0.0, 0.0);
      return;
    }
#endif
#endif
  } else {
    vec4 A = texelFetch(uStateA, px, 0);
    vec4 B = texelFetch(uStateB, px, 0);
    // 描き終わった画素はそのまま
    if (B.x > -1.5) {
      oA = A;
      oB = B;
      return;
    }
    z = F_UNPACK(A);
    n = int(B.y) + int(B.z) * 65536;
  }
  float r2max = uR * uR;
  float nu = -2.0;
  for (int it = 0; it < ${PLAIN_CHUNK_MAX}; it++) {
    if (it >= uChunk) break;
    float r2 = dot(z, z);
    if (r2 > r2max || isnan(r2) || isinf(r2)) {
      float fn = float(n);
      if (uDegree >= 2.0 && uR > 1.0 && !isinf(r2) && !isnan(r2)) fn = fn + 1.0 - log(0.5 * log(r2) / log(uR)) / log(uDegree);
      nu = max(fn, 0.0);
      break;
    }
    if (n >= uMaxIter) {
      nu = -1.0;
      break;
    }
#ifdef F_JULIA
    z = F_NEXT(z, uJulia);
#else
    z = F_NEXT(z, q);
#endif
    n++;
  }
  oA = F_PACK(z);
  oB = nu == -1.0 ? vec4(nu, z.xy, 0.0) : vec4(nu, float(n & 65535), float(n >> 16), 0.0);
}
`
}

/** 進み具合を数える（区画ごとに、描き終わった画素の数・画素の数・リベースが多すぎる画素の数） */
export const DEEP_COUNT_SOURCE = /* glsl */ `${HEAD}
uniform sampler2D uStateB;
uniform ivec2 uSize;
out vec4 oCount;
void main() {
  ivec2 b = ivec2(gl_FragCoord.xy);
  ivec2 bs = (uSize + ${DEEP_COUNT_GRID - 1}) / ${DEEP_COUNT_GRID};
  float done = 0.0;
  float all = 0.0;
  float red = 0.0;
  for (int y = 0; y < 1024; y++) {
    if (y >= bs.y) break;
    int py = b.y * bs.y + y;
    if (py >= uSize.y) break;
    for (int x = 0; x < 1024; x++) {
      if (x >= bs.x) break;
      int pxx = b.x * bs.x + x;
      if (pxx >= uSize.x) break;
      vec4 s = texelFetch(uStateB, ivec2(pxx, py), 0);
      all += 1.0;
      if (s.x > -1.5) done += 1.0;
      if (s.w > ${DEEP_REBASE_RED}.0) red += 1.0;
    }
  }
  oCount = vec4(done, all, red, 0.0);
}
`

/**
 * 前の絵を作る: 描き終わった画素は今の ν、まだの画素は前の絵の ν（範囲の外は −2）。
 * 前の絵の左下からのずれは uOriginDelta + (i + ½, j + ½) · uNewStep。
 * 原点の差は CPU で計算し、GPU 上で小さい画素のずれを保つ。
 */
export const DEEP_MERGE_SOURCE = /* glsl */ `${HEAD}
uniform sampler2D uStateB;
uniform sampler2D uOld;
uniform int uHasOld;
uniform vec2 uOriginDelta;
uniform vec2 uNewStep;
uniform vec2 uStateOrigin;
uniform vec2 uStateScale;
uniform int uPreferOld;
uniform vec2 uOldStep;
uniform ivec2 uOldSize;
out vec4 oNu;
void main() {
  vec2 p = floor(uStateOrigin + gl_FragCoord.xy * uStateScale);
  vec2 size = vec2(textureSize(uStateB, 0));
  vec4 v = vec4(-2.0);
  if (all(greaterThanEqual(p, vec2(0.0))) && all(lessThan(p, size)))
    v = texelFetch(uStateB, ivec2(p), 0);
  if ((v.x < -1.5 || uPreferOld == 1) && uHasOld == 1) {
    vec2 t = floor((uOriginDelta + gl_FragCoord.xy * uNewStep) / uOldStep);
    if (t.x >= 0.0 && t.y >= 0.0 && t.x < float(uOldSize.x) && t.y < float(uOldSize.y)) {
      vec4 saved = texelFetch(uOld, ivec2(t), 0);
      if (saved.x >= -1.5) v = saved;
    }
  }
  oNu = v;
}
`

/** ?debug=1: リベースの回数が多すぎる画素を赤く塗る（状態は画面の画素と同じ並び） */
export const DEEP_RED_SOURCE = /* glsl */ `${HEAD}
uniform sampler2D uStateB;
out vec4 oColor;
void main() {
  if (texelFetch(uStateB, ivec2(gl_FragCoord.xy), 0).w <= ${DEEP_REBASE_RED}.0) discard;
  oColor = vec4(1.0, 0.0, 0.0, 1.0);
}
`

/**
 * 1 コマで進める回数を決める（コマの間隔で増やす・減らす）。描き直しの初め（全部の画素がまだ）に合わせた回数 full を覚え、
 * 次の描き直しはそこから始める（終わりのほうはまだの画素が少なく、回数を増やせるため）
 */
export class DeepChunk {
  chunk = 32
  full = 32
  cap: number
  constructor(cap = DEEP_CHUNK_MAX) {
    this.cap = cap
  }
  private last = 0
  private fresh = 0

  /** 描き直しの初め（動かしている間は毎コマ。コマの間隔は測り続ける） */
  restart() {
    this.chunk = Math.min(this.full, this.cap)
    this.fresh = 4
  }

  /** 進める前に呼ぶ。now はコマの時刻（ms）。前のコマから 0.5 秒より空いた（止まっていた）ときは間隔を数えない */
  next(now: number): number {
    if (this.last > 0 && now - this.last < 500) {
      const dt = now - this.last
      if (dt > DEEP_FRAME_MS * 1.5) this.chunk = Math.max(4, Math.floor(this.chunk * 0.6))
      else if (dt < DEEP_FRAME_MS * 0.8) this.chunk = Math.min(this.cap, Math.ceil(this.chunk * 1.4) + 1)
      if (this.fresh > 0) this.full = this.chunk
    }
    if (this.fresh > 0) this.fresh--
    this.last = now
    return this.chunk
  }

  /** コマが空いた（止まっていた）ときは、間隔を数えない */
  pause() {
    this.last = 0
  }

  /** WebGL の文脈を失った: 上限を半分に */
  halve() {
    this.cap = Math.max(16, Math.floor(this.cap / 2))
    this.full = Math.min(this.full, this.cap)
    this.chunk = Math.min(this.chunk, this.cap)
  }
}

/** 画素 → 今の画面の座標（描画の画素。uC の画素の中心が q0、1 画素で dx・dy） */
export interface PixelMap {
  q0: [number, number]
  c: [number, number]
  dx: [number, number]
  dy: [number, number]
  w: number
  h: number
}

/** 操作中はフラクタルの計算画像だけを小さくし、同じ表示範囲を覆う。 */
export function previewPixelMap(map: PixelMap, margin = 1): PixelMap {
  const scale = Math.min(0.5, 480 / Math.max(map.w, map.h))
  const w = Math.max(1, Math.round(map.w * scale))
  const h = Math.max(1, Math.round(map.h * scale))
  // 縮小中は同じ画素数で画面の外側も先読みする。中心の位置は変えない。
  const sx = map.w * margin / w
  const sy = map.h * margin / h
  const c: [number, number] = [w / 2 + (map.c[0] - map.w / 2) / sx, h / 2 + (map.c[1] - map.h / 2) / sy]
  return { q0: map.q0, c, dx: [map.dx[0] * sx, map.dx[1] * sx], dy: [map.dy[0] * sy, map.dy[1] * sy], w, h }
}

/** 画像の範囲（今の画面の座標）: 画素 (i, j) は [x0 + i·sx, x0 + (i+1)·sx) × [y0 + j·sy, …) */
export interface DeepRect {
  x0: number
  y0: number
  sx: number
  sy: number
  w: number
  h: number
}

export function rectOf(m: PixelMap): DeepRect {
  return { x0: m.q0[0] - m.c[0] * m.dx[0], y0: m.q0[1] - m.c[1] * m.dy[1], sx: m.dx[0], sy: m.dy[1], w: m.w, h: m.h }
}

/** 式パネルで縦だけ狭くなったとき、同じ画素間隔の計算をそのまま続けられるか。 */
export function verticalCrop(old: PixelMap, next: PixelMap): boolean {
  return old.w === next.w && old.h > next.h &&
    // カメラの投影で生じる軸の傾き・画素間隔の丸め誤差は same と同じ精度で許す。
    Math.abs(old.dx[1] / old.dx[0]) < 1e-6 && Math.abs(old.dy[0] / old.dy[1]) < 1e-6 &&
    Math.abs(next.dx[1] / next.dx[0]) < 1e-6 && Math.abs(next.dy[0] / next.dy[1]) < 1e-6 &&
    Math.abs(next.dx[0] / old.dx[0] - 1) < 1e-6 && Math.abs(next.dy[1] / old.dy[1] - 1) < 1e-6 &&
    coversRect(rectOf(old), rectOf(next))
}

/** 画像が、画面の四辺を丸め誤差の範囲で覆っているか。 */
export function coversRect(o: DeepRect, n: DeepRect): boolean {
  const inside = (start: number, end: number, outerStart: number, outerEnd: number) => {
    const tol = 1e-9 * Math.abs(outerEnd - outerStart)
    return Math.min(start, end) >= Math.min(outerStart, outerEnd) - tol && Math.max(start, end) <= Math.max(outerStart, outerEnd) + tol
  }
  return inside(n.x0, n.x0 + n.sx * n.w, o.x0, o.x0 + o.sx * o.w) && inside(n.y0, n.y0 + n.sy * n.h, o.y0, o.y0 + o.sy * o.h)
}

/**
 * 画素の写し方 now が、計算中の写し方 old を 3 倍までの拡大で内側に収めるか（文書 3 の K4。画素の数が同じで、縦横の向きが同じとき）。
 * そうなら計算を続け、計算中の画像を伸ばして見せる
 */
export function zoomingIn(old: PixelMap, now: PixelMap): boolean {
  if (old.w !== now.w || old.h !== now.h || old.dx[1] !== 0 || old.dy[0] !== 0 || now.dx[1] !== 0 || now.dy[0] !== 0) return false
  const o = rectOf(old)
  const n = rectOf(now)
  const r = n.sx / o.sx
  if (!(r >= 1 / 3 && r < 1 - 1e-9) || Math.abs(n.sy / o.sy - r) > 1e-6 * r) return false
  return coversRect(o, n)
}

/** 様子（確かめる用。window.__viewer.deepStats()） */
export interface DeepStats {
  /** 描き終わった画素の割合（0〜1。まだ読めていなければ null） */
  progress: number | null
  done: boolean
  /** 描き直しの初めから描き終わりまで（描いている間は今まで）の ms */
  ms: number
  /** 描いている間のコマの間隔の最大（ms。描き直しの初めの 1 コマは除く） */
  maxFrame: number
  /** コマの数・進めた回数の合計・今の 1 コマの回数 */
  frames: number
  iterations: number
  chunk: number
  /** リベースが多すぎる画素の数（?debug=1 で赤く塗る） */
  red: number
  /** ふつうの画面の回数の多い図（PlainSource）を描いているか（深い拡大ではない） */
  plain: boolean
  w: number
  h: number
  restarts: number
}

type Params = { maxIter: number; radius: number; degree: number }

const FLOAT_TARGET = { type: THREE.FloatType, format: THREE.RGBAFormat, minFilter: THREE.NearestFilter, magFilter: THREE.NearestFilter, depthBuffer: false, generateMipmaps: false } as const

/** 全画面の三角形の場面（描き方を 1 つ持つ） */
class Pass {
  readonly scene = new THREE.Scene()
  readonly mesh: THREE.Mesh
  readonly mat: THREE.RawShaderMaterial
  constructor(mat: THREE.RawShaderMaterial) {
    this.mat = mat
    const g = new THREE.BufferGeometry()
    g.setAttribute('position', new THREE.Float32BufferAttribute([-1, -1, 0, 3, -1, 0, -1, 3, 0], 3))
    this.mesh = new THREE.Mesh(g, mat)
    this.mesh.frustumCulled = false
    this.scene.add(this.mesh)
  }
  dispose() {
    this.mesh.geometry.dispose()
    this.mat.dispose()
  }
}

function raw(fragment: string, uniforms: Record<string, THREE.IUniform>): THREE.RawShaderMaterial {
  return new THREE.RawShaderMaterial({ glslVersion: THREE.GLSL3, vertexShader: DEEP_VERTEX, fragmentShader: fragment, uniforms, depthTest: false, depthWrite: false })
}

/**
 * 1 つの脱出時間の行の深い拡大を GPU で描く（Viewer が、2D の深い拡大の間だけ持つ）。
 * 画面の座標は「中心の文字列からのずれ ÷ 10^k」（文書 3 の K1）。止まるたびに中心が作り直され（rebase）、新しい軌道が届くまでは、
 * 前の軌道の座標に写して描き続ける（toSrc: 今の座標 p → 軌道の座標 a·p + b）
 */
export class DeepGpu {
  private src: DeepSource | PlainSource | null = null
  private params: Params = { maxIter: 100, radius: 256, degree: 2 }
  private orbitTex: THREE.DataTexture | null = null
  private compute: Pass | null = null
  private computeGlsl = ''
  private computeReady = false
  private readonly count: Pass
  private readonly merge: Pass
  private readonly red: Pass
  private readonly camera = new THREE.OrthographicCamera(-1, 1, 1, -1, 0, 1)
  private state: THREE.WebGLRenderTarget[] = []
  private cur = 0
  private started = false
  private old: THREE.WebGLRenderTarget[] = []
  private oldCur = 0
  /** 前の絵の範囲（今の画面の座標）。無ければ null */
  private oldRect: DeepRect | null = null
  /** 今の状態の範囲（今の画面の座標）と、描き直しのきっかけを見る画素の写し方 */
  private map: PixelMap | null = null
  private rect: DeepRect | null = null
  private toSrc = { a: 1, b: [0, 0] as [number, number] }
  private countTarget: THREE.WebGLRenderTarget
  private countBuf = new Float32Array(DEEP_COUNT_GRID * DEEP_COUNT_GRID * 4)
  /** 読み戻しの途中（PBO・同期の印・どの描き直しのものか） */
  private pending: { pbo: WebGLBuffer; sync: WebGLSync; gen: number }[] = []
  private pollTimer: ReturnType<typeof setTimeout> | 0 = 0
  private gen = 0
  private chunker = new DeepChunk()
  /** ふつうの画面の図（PlainSource）を描いているか（1 コマの回数の上限が違う） */
  private plainMode = false
  private t0 = 0
  private stats: DeepStats = { progress: null, done: false, ms: 0, maxFrame: 0, frames: 0, iterations: 0, chunk: 0, red: 0, plain: false, w: 0, h: 0, restarts: 0 }
  /** 進み具合が変わったとき（Viewer → App の表示） */
  onProgress: (() => void) | null = null

  private readonly renderer: THREE.WebGLRenderer
  private readonly compile: (obj: THREE.Object3D, camera: THREE.Camera, scene: THREE.Scene) => Promise<unknown>

  constructor(renderer: THREE.WebGLRenderer, compile: (obj: THREE.Object3D, camera: THREE.Camera, scene: THREE.Scene) => Promise<unknown>) {
    this.renderer = renderer
    this.compile = compile
    this.count = new Pass(raw(DEEP_COUNT_SOURCE, { uStateB: { value: null }, uSize: { value: new THREE.Vector2() } }))
    this.merge = new Pass(
      raw(DEEP_MERGE_SOURCE, {
        uStateB: { value: null },
        uOld: { value: null },
        uHasOld: { value: 0 },
        uOriginDelta: { value: new THREE.Vector2() },
        uNewStep: { value: new THREE.Vector2(1, 1) },
        uStateOrigin: { value: new THREE.Vector2() },
        uStateScale: { value: new THREE.Vector2(1, 1) },
        uPreferOld: { value: 0 },
        uOldStep: { value: new THREE.Vector2(1, 1) },
        uOldSize: { value: new THREE.Vector2(1, 1) },
      }),
    )
    const redMat = raw(DEEP_RED_SOURCE, { uStateB: { value: null } })
    redMat.transparent = true
    this.red = new Pass(redMat)
    this.countTarget = new THREE.WebGLRenderTarget(DEEP_COUNT_GRID, DEEP_COUNT_GRID, FLOAT_TARGET)
    for (const p of [this.count, this.merge, this.red]) void this.compile(p.mesh, this.camera, p.scene)
  }

  /** ふつうの画面の回数の多い図（PlainSource）: 計算エンジンの GLSL で z を回す描き方。GLSL が変わったときだけ組み立て直す */
  private setPlain(src: PlainSource) {
    this.orbitTex?.dispose()
    this.orbitTex = null
    if (!this.plainMode) this.chunker = new DeepChunk(PLAIN_CHUNK_MAX)
    this.plainMode = true
    const key = `plain:${src.julia ? 'julia:' : ''}${src.glsl}`
    if (key !== this.computeGlsl || !this.compute) {
      this.compute?.dispose()
      const pass = new Pass(
        raw(plainComputeSource(src.glsl, !!src.julia), {
          uStateA: { value: null },
          uStateB: { value: null },
          uFirst: { value: 1 },
          uChunk: { value: 1 },
          uSkipInterior: { value: false },
          uMaxIter: { value: 100 },
          uR: { value: 256 },
          uDegree: { value: 2 },
          uQ0: { value: new THREE.Vector2() },
          uC: { value: new THREE.Vector2() },
          uDx: { value: new THREE.Vector2(1, 0) },
          uDy: { value: new THREE.Vector2(0, 1) },
          uParam: { value: [0] },
          uJulia: { value: new THREE.Vector2() },
        }),
      )
      this.compute = pass
      this.computeGlsl = key
      this.computeReady = false
      const ready = () => {
        if (this.compute === pass) this.computeReady = true
        this.onProgress?.()
      }
      this.compile(pass.mesh, this.camera, pass.scene).then(ready, ready)
    }
    this.compute.mat.uniforms.uParam.value = src.values.length > 0 ? src.values.slice() : [0]
    if (src.julia) this.compute.mat.uniforms.uJulia.value.set(src.julia[0], src.julia[1])
    this.map = null
  }

  /** 新しい材料（新しい中心の軌道・回数の上限・脱出半径）。差の式の GLSL が変わったときだけ描き方を組み立て直す */
  setSource(src: DeepSource | PlainSource, params: Params) {
    const old = this.src
    // 表示範囲の更新だけでも同じ軌道が再送される。基準点の置き直し後は再利用しない。
    let resume = false
    if (this.playing && this.map && old && !('plain' in old) && !('plain' in src) && this.toSrc.a === 1 &&
        this.toSrc.b[0] === 0 && this.toSrc.b[1] === 0 &&
        params.maxIter >= this.params.maxIter && params.degree === this.params.degree && params.radius === this.params.radius &&
        old.glsl === src.glsl && old.len <= src.len && old.cut === src.cut &&
        old.scale[0] === src.scale[0] && old.scale[1] === src.scale[1] &&
        old.nBeta === src.nBeta && old.nSigma === src.nSigma && old.coefs.length === src.coefs.length &&
        old.coefs.every((v, i) => v === src.coefs[i])) {
      // 1 点は RGBA × 3。末尾の行合わせの 0 は比較に含めない。
      const sameLimit = params.maxIter === this.params.maxIter && old.len === src.len
      const count = sameLimit ? old.len : Math.min(old.len, this.stats.iterations + 1)
      const prefix = old.orbit.subarray(0, count * 12)
      if (prefix.length === count * 12 && prefix.every((v, i) => v === src.orbit[i])) {
        if (sameLimit) return
        // 旧上限や軌道末端で終了した点がまだなければ、N の増加後も反復を続行できる。
        resume = this.playing && !this.stats.done && this.stats.iterations < Math.min(old.len - 1, this.params.maxIter)
      }
    }
    if ('plain' in src && old && 'plain' in old &&
        (src.glsl !== old.glsl || src.values.length !== old.values.length || src.values.some((v, i) => v !== old.values[i]) ||
         params.radius !== this.params.radius || params.maxIter !== this.params.maxIter)) {
      // 初項・規則・判定条件を変えた後には前の内部判定を下絵にも使わない。
      this.invalidatePlain()
    }
    this.src = src
    this.params = { ...params }
    this.toSrc = { a: 1, b: [0, 0] }
    if ('plain' in src) return this.setPlain(src)
    if (this.plainMode) this.chunker = new DeepChunk()
    this.plainMode = false
    const rows = Math.max(1, Math.ceil((src.orbit.length / 4) / DEEP_ORBIT_WIDTH))
    const data = src.orbit.length === rows * DEEP_ORBIT_WIDTH * 4 ? src.orbit : (() => {
      const d = new Float32Array(rows * DEEP_ORBIT_WIDTH * 4)
      d.set(src.orbit.subarray(0, d.length))
      return d
    })()
    this.orbitTex?.dispose()
    const tex = new THREE.DataTexture(data, DEEP_ORBIT_WIDTH, rows, THREE.RGBAFormat, THREE.FloatType)
    tex.minFilter = THREE.NearestFilter
    tex.magFilter = THREE.NearestFilter
    tex.generateMipmaps = false
    tex.needsUpdate = true
    this.orbitTex = tex
    if (src.glsl !== this.computeGlsl || !this.compute) {
      this.compute?.dispose()
      const pass = new Pass(
        raw(deepComputeSource(src.glsl), {
          uOrbit: { value: null },
          uStateA: { value: null },
          uStateB: { value: null },
          uFirst: { value: 1 },
          uChunk: { value: 1 },
          uMaxIter: { value: 100 },
          uLast: { value: 0 },
          uCut: { value: 0 },
          uExt: { value: 0 },
          uRebase: { value: 1 },
          uR: { value: 256 },
          uDegree: { value: 2 },
          uQ0: { value: new THREE.Vector2() },
          uC: { value: new THREE.Vector2() },
          uDx: { value: new THREE.Vector2(1, 0) },
          uDy: { value: new THREE.Vector2(0, 1) },
          uScale: { value: new THREE.Vector2(1, 0) },
          uBeta: { value: new Float32Array(2) },
          uSigma: { value: new Float32Array(2) },
        }),
      )
      this.compute = pass
      this.computeGlsl = src.glsl
      this.computeReady = false
      const ready = () => {
        if (this.compute === pass) this.computeReady = true
        this.onProgress?.()
      }
      this.compile(pass.mesh, this.camera, pass.scene).then(ready, ready)
    }
    const u = this.compute.mat.uniforms
    u.uBeta.value = src.nBeta > 0 ? src.coefs.slice(0, 2 * src.nBeta) : new Float32Array(2)
    u.uSigma.value = src.nSigma > 0 ? src.coefs.slice(2 * src.nBeta, 2 * (src.nBeta + src.nSigma)) : new Float32Array(2)
    // 新しい軌道で描き直し、未計算の画素には前の絵を使う。
    if (!resume) this.map = null
  }

  /** 画面の座標の置き直し（深い拡大の中心を作り直した。文書 3 の K1 の rebaseFlat）: 点 p ↦ (p − c)·f + t */
  rebase(rb: Rebase) {
    // 今の p から前の p へ: p_old = (p − t)/f + c、軌道の座標 a·p_old + b
    const { a, b } = this.toSrc
    this.toSrc = { a: a / rb.f, b: [a * (rb.c[0] - rb.t[0] / rb.f) + b[0], a * (rb.c[1] - rb.t[1] / rb.f) + b[1]] }
    const mapRect = (r: DeepRect | null): DeepRect | null => {
      if (!r) return null
      const [x0, y0] = rebasePoint([r.x0, r.y0], rb)
      return { ...r, x0, y0, sx: r.sx * rb.f, sy: r.sy * rb.f }
    }
    this.playbackWidth *= rb.f
    this.oldRect = mapRect(this.oldRect)
    this.rect = mapRect(this.rect)
    if (this.map) {
      const m = this.map
      this.map = { ...m, q0: rebasePoint(m.q0, rb), dx: [m.dx[0] * rb.f, m.dx[1] * rb.f], dy: [m.dy[0] * rb.f, m.dy[1] * rb.f] }
    }
  }

  /** まだ描いている（次のコマも進める）か */
  busy(): boolean {
    return !!this.src && (!this.stats.done || this.deferred || !this.map)
  }

  /** そのコマで前の GPU 計算の完了を待って追加計算を保留したか。 */
  waitingForGpu = false

  /** 様子（確かめる用） */
  info(): DeepStats {
    return { ...this.stats }
  }

  // 再生開始時、または最後に完成した画面の幅。軌道の差し替えで進み過ぎないようにする。
  private playbackWidth = 0
  private playbackRate = 1
  private playing = false

  // 再生だけを減速する。計算中の絵を 3 倍まで引き伸ばして破棄する前に、
  // 同じ座標で残りの反復を進める。手動操作と非対応の層は待たせない。
  playbackSpeed(width: number): number {
    if (!this.playing || !this.playbackWidth || !(width > 0)) return 1
    const scale = this.playbackWidth / width
    if (scale >= 2 && !this.stats.done) return 0
    return this.playbackRate * Math.max(0.2, Math.min(1, (2 - scale) * 2))
  }

  private preferSaved() {
    return this.coarse && this.oldRect && this.rect &&
      Math.abs(this.oldRect.sx) <= Math.abs(this.rect.sx) &&
      Math.abs(this.oldRect.sy) <= Math.abs(this.rect.sy)
  }

  /** 操作中は同じ範囲でより細かい方を前面にする。 */
  now(): { tex: THREE.Texture; rect: DeepRect } | null {
    if (this.oldRect && this.preferSaved()) return { tex: this.old[this.oldCur].texture, rect: this.oldRect }
    return this.currentImage()
  }

  private currentImage() {
    return this.started && this.rect ? { tex: this.state[this.cur].textures[1], rect: this.rect } : null
  }

  /** 背面の画像。操作中は仮画像で空白を補う */
  previous(): { tex: THREE.Texture; rect: DeepRect } | null {
    if (this.preferSaved()) return this.currentImage()
    return this.oldRect ? { tex: this.old[this.oldCur].texture, rect: this.oldRect } : null
  }

  /** WebGL の文脈を失った: 1 コマの回数の上限を半分にして、戻ったら描き直す */
  lost() {
    // 文脈を失うと PBO・印も無効（捨てるだけ。読まない）
    this.pending = []
    clearTimeout(this.pollTimer)
    this.pollTimer = 0
    this.chunker.halve()
    this.map = null
    this.started = false
    this.oldRect = null
    this.playing = false
  }

  private same(a: PixelMap, b: PixelMap): boolean {
    const s = Math.hypot(a.dx[0], a.dx[1])
    const near = (x: number, y: number, tol: number) => Math.abs(x - y) <= tol
    return (
      a.w === b.w &&
      a.h === b.h &&
      near(a.c[0], b.c[0], 1e-6) &&
      near(a.c[1], b.c[1], 1e-6) &&
      near(a.q0[0], b.q0[0], s * 1e-3) &&
      near(a.q0[1], b.q0[1], s * 1e-3) &&
      near(a.dx[0], b.dx[0], s * 1e-6) &&
      near(a.dx[1], b.dx[1], s * 1e-6) &&
      near(a.dy[0], b.dy[0], s * 1e-6) &&
      near(a.dy[1], b.dy[1], s * 1e-6)
    )
  }

  private targets(w: number, h: number) {
    if (this.state.length && this.state[0].width === w && this.state[0].height === h) return
    for (const t of this.state) t.dispose()
    this.state = [0, 1].map(() => new THREE.WebGLRenderTarget(w, h, { ...FLOAT_TARGET, count: 2 }))
    this.started = false
  }

  /** 現在の計算対象が仮画像かどうか */
  private coarse = false
  private saveFinal = false
  private allowInterior = true

  private invalidatePlain() {
    this.map = null
    this.rect = null
    this.started = false
    this.oldRect = null
    this.savedComplete = false
    this.gen++
  }

  set useInterior(on: boolean) {
    // 内部判定で完了とした画素には軌道の記録がない。
    if (!on && this.allowInterior && this.src && 'plain' in this.src && !this.src.julia && this.src.glsl.includes('#define F_MANDELBROT')) {
      this.invalidatePlain()
    }
    this.allowInterior = on
  }

  set keepFinal(on: boolean) {
    // ν だけの画像には z_N がない。色の切替時に (0, 0) と誤読しない。
    if (on && !this.saveFinal && this.old[this.oldCur]?.texture.format === THREE.RedFormat) {
      this.oldRect = null
      this.savedComplete = false
    }
    if (on) this.useInterior = false
    this.saveFinal = on
  }

  private savedComplete = false
  private previewMargin = 1

  private snapshot(destination: DeepRect | null, playback: boolean) {
    // 仮画像を繰り返し縮小・再投影すると、移動するたびに細部が失われる。
    if (!this.started || !this.rect) return
    const state = this.rect
    if (this.coarse && this.oldRect) {
      // 再生中も、完成した仮画像が保存画像より細かければ次の描画の下絵にする。
      if (!destination && (!playback || !this.stats.done || this.preferSaved())) return
      if (destination && this.preferSaved() && coversRect(this.oldRect, destination) && this.savedComplete) return
    }
    // 原寸に戻るときだけ仮画像と保存画像を合成し、仮画像で見えていた外周を残す。
    const r = this.coarse && this.oldRect && destination ? destination : state
    // 前の絵の 2 枚（大きさが変わったら新しく作り、書き終えてから古いほうを捨てる）
    const format = this.saveFinal ? THREE.RGBAFormat : THREE.RedFormat
    const sameSize = this.old.length === 2 && this.old[0].width === r.w && this.old[0].height === r.h && this.old[0].texture.format === format
    const pair = sameSize ? this.old : [0, 1].map(() => new THREE.WebGLRenderTarget(r.w, r.h, { ...FLOAT_TARGET, format }))
    const write = sameSize ? pair[1 - this.oldCur] : pair[0]
    const u = this.merge.mat.uniforms
    const o = this.oldRect && this.old.length ? this.oldRect : null
    u.uStateB.value = this.state[this.cur].textures[1]
    u.uHasOld.value = o ? 1 : 0
    u.uOld.value = o ? this.old[this.oldCur].texture : null
    u.uNewStep.value.set(r.sx, r.sy)
    u.uStateOrigin.value.set((r.x0 - state.x0) / state.sx, (r.y0 - state.y0) / state.sy)
    u.uStateScale.value.set(r.sx / state.sx, r.sy / state.sy)
    u.uPreferOld.value = this.preferSaved() ? 1 : 0
    if (o) {
      u.uOriginDelta.value.set(r.x0 - o.x0, r.y0 - o.y0)
      u.uOldStep.value.set(o.sx, o.sy)
      u.uOldSize.value.set(o.w, o.h)
    }
    this.draw(this.merge, write)
    if (sameSize) this.oldCur = 1 - this.oldCur
    else {
      for (const t of this.old) t.dispose()
      this.old = pair
      this.oldCur = 0
    }
    this.savedComplete = !this.coarse && this.stats.done
    this.oldRect = { ...r }
  }

  private draw(p: Pass, target: THREE.WebGLRenderTarget) {
    const r = this.renderer
    const prev = r.getRenderTarget()
    const autoClear = r.autoClear
    r.autoClear = false
    r.setRenderTarget(target)
    r.render(p.scene, this.camera)
    r.setRenderTarget(prev)
    r.autoClear = autoClear
  }

  /**
   * このコマの分を進める（画面に描く直前に呼ぶ）。map は今の画素 → 画面の座標。画素の写し方が変わったら（動かした・大きさが変わった）、
   * 前の絵を作り直してから初めから描き直す
   */
  step(map: PixelMap, now = performance.now(), preview = false, playback = false) {
    this.waitingForGpu = false
    this.poll()
    const src = this.src
    const plain = !!src && 'plain' in src
    if (!src || !this.compute || !this.computeReady || (!plain && !this.orbitTex) || map.w < 1 || map.h < 1) return
    // 前の絵が届かない範囲は、停止直後でも小さい画像を先に 1 回描く。
    const view = rectOf(map)
    if (this.playing !== playback) {
      this.playing = playback
      this.playbackWidth = playback ? Math.abs(view.sx * view.w) : 0
      this.playbackRate = 1
    }
    if (preview && this.map && !this.coarse && this.started && this.stats.done && this.rect && coversRect(this.rect, view) &&
        (this.same(this.map, map) || zoomingIn(this.map, map))) {
      this.deferred = !this.same(this.map, map)
      return
    }
    const draft = !preview && !this.coarse && (!this.map || !this.same(this.map, map)) &&
      !(this.oldRect && coversRect(this.oldRect, view)) && !(this.rect && this.stats.done && coversRect(this.rect, view))
    const uncovered = !this.rect || !coversRect(this.rect, view)
    const expanding = this.rect && Math.abs(view.sx * view.w) > Math.abs(this.rect.sx * this.rect.w) / this.previewMargin * 1.001
    const margin = preview && uncovered ? (expanding ? 1.8 : 1.15) : 1
    if (preview && this.map && this.started && (this.same(this.map, map) || verticalCrop(this.map, map))) map = this.map
    else if (preview || draft) map = previewPixelMap(map, margin)
    // 先読みした範囲の中では位置を固定して計算を続ける。
    if (preview && this.coarse && this.map && this.rect && !uncovered &&
        Math.abs(this.rect.sx) <= 2 * Math.abs(map.dx[0]) && Math.abs(this.rect.sy) <= 2 * Math.abs(map.dy[1])) {
      map = this.map
    }
    this.deferred = false
    if (!draft && this.stats.done && this.map && this.same(this.map, map)) return
    // GPU が前の分を終えるまで、計算と読み戻しを積み増さない。
    if (this.pending.length || (preview && !playback && !(uncovered && expanding) && this.lastStep > 0 && now - this.lastStep < PREVIEW_INTERVAL_MS)) {
      this.waitingForGpu = this.pending.length > 0
      this.deferred = true
      return
    }
    // 拡大の途中（拡大の再生・ホイール。文書 3 の K4）: 新しい画面が計算中の範囲の内側で、拡大が 3 倍以内なら、描き直さずに今の計算を続け、
    // 伸ばして見せる（毎コマ描き直すと、1 コマの数百回で終わらない深い所の画素が、いつまでも描けない）。描き終わったら新しい画面で描き直す
    if (preview && this.map && !this.same(this.map, map) && this.started && !this.stats.done && zoomingIn(this.map, map)) {
      // 続ける
    } else if (!this.map || !this.same(this.map, map)) {
      this.snapshot(preview || draft ? null : view, playback)
      this.previewMargin = margin
      this.coarse = preview || draft
      this.targets(map.w, map.h)
      this.map = { ...map, q0: [...map.q0], c: [...map.c], dx: [...map.dx], dy: [...map.dy] }
      this.rect = rectOf(map)
      this.started = false
      this.gen++
      this.stats = { progress: null, done: false, ms: 0, maxFrame: 0, frames: 0, iterations: 0, chunk: 0, red: 0, plain, w: map.w, h: map.h, restarts: this.stats.restarts + 1 }
      this.chunker.restart()
      this.t0 = now
      // 描き直しを始めた（動かしている間・拡大の再生では毎コマ）: 進み具合の表示を「計算中」に戻す（前の「描き終わり」を残さない。文書 3 の K4）
      this.onProgress?.()
    }
    if (this.stats.done) return
    const lastAt = this.lastStep
    const limited = (preview || draft) && !playback
    if (limited) this.chunker.pause()
    const chunk = limited ? Math.min(PREVIEW_CHUNK, this.chunker.cap)
      : playback ? Math.min(this.chunker.cap, Math.max(PREVIEW_CHUNK, this.chunker.next(now)))
      : this.chunker.next(now)
    if (this.stats.frames > 0 && lastAt > 0 && now - lastAt < 500) this.stats.maxFrame = Math.max(this.stats.maxFrame, now - lastAt)
    this.lastStep = now
    const m = this.map!
    const { a, b } = this.toSrc
    const u = this.compute.mat.uniforms
    u.uStateA.value = this.state[this.cur].textures[0]
    u.uStateB.value = this.state[this.cur].textures[1]
    const first = !this.started
    if (plain) u.uSkipInterior.value = interiorEnabled && this.allowInterior && !this.saveFinal
    u.uFirst.value = first ? 1 : 0
    u.uChunk.value = chunk
    // GLSL の int に入る所まで（回数 N に上限は付けない。文書 3 の K4）
    u.uMaxIter.value = Math.min(this.params.maxIter, 2147483646)
    u.uR.value = this.params.radius
    u.uDegree.value = this.params.degree
    u.uQ0.value.set(a * m.q0[0] + b[0], a * m.q0[1] + b[1])
    u.uC.value.set(m.c[0], m.c[1])
    u.uDx.value.set(a * m.dx[0], a * m.dx[1])
    u.uDy.value.set(a * m.dy[0], a * m.dy[1])
    if (!('plain' in src)) {
      u.uOrbit.value = this.orbitTex
      u.uLast.value = src.len - 1
      u.uCut.value = src.cut ? 1 : 0
      u.uExt.value = 0
      u.uScale.value.set(src.scale[0], src.scale[1])
    }
    const next = 1 - this.cur
    this.draw(this.compute, this.state[next])
    this.cur = next
    this.started = true
    // 未計算の点は透明のままにし、確定した内側と区別する。
    if (draft) this.deferred = true
    this.stats.frames++
    this.stats.iterations += chunk
    this.stats.chunk = chunk
    this.stats.ms = now - this.t0
    // 回数の上限 + 1 回進めたら、全部の画素が描き終わっている
    if (this.stats.iterations >= this.params.maxIter + 1) this.finish(now)
    else this.readProgress()
  }
  private lastStep = 0
  private deferred = false

  /** 描いていないコマがあった（止まっていた）: 次のコマの間隔を数えない */
  idle() {
    this.chunker.pause()
    this.lastStep = 0
  }

  private finish(now: number) {
    if (this.stats.done) return
    this.stats.done = true
    if (this.playing && this.rect) {
      this.playbackWidth = Math.abs(this.rect.w * this.rect.sx)
      // 1 枚の計算中に約 1.5 倍進む速さを目安にする。
      this.playbackRate = Math.min(1, 120 / Math.max(1, now - this.t0))
    }
    this.stats.progress = 1
    this.stats.ms = now - this.t0
    this.readProgress(true)
    this.onProgress?.()
  }

  /**
   * 区画ごとに数えて、非同期で読み戻す（読み終わったら進み具合。全部なら描き終わり）。three.js の readRenderTargetPixelsAsync は、
   * そのコマの重い計算を積んだ後のタイマーで getBufferSubData を呼ぶので、ANGLE（D3D11）では GPU が終わるまで 30〜160 ms 待つ。
   * ここでは PBO と同期の印（fence）を自分で持ち、次のコマの計算を積む前に、印を過ぎたものだけを読む（poll）
   */
  private readProgress(final = false) {
    if (this.pending.length && !final) return
    const u = this.count.mat.uniforms
    u.uStateB.value = this.state[this.cur].textures[1]
    u.uSize.value.set(this.state[this.cur].width, this.state[this.cur].height)
    this.draw(this.count, this.countTarget)
    const r = this.renderer
    const gl = r.getContext() as WebGL2RenderingContext
    const prev = r.getRenderTarget()
    r.setRenderTarget(this.countTarget)
    const pbo = gl.createBuffer()
    gl.bindBuffer(gl.PIXEL_PACK_BUFFER, pbo)
    gl.bufferData(gl.PIXEL_PACK_BUFFER, this.countBuf.byteLength, gl.STREAM_READ)
    gl.readPixels(0, 0, DEEP_COUNT_GRID, DEEP_COUNT_GRID, gl.RGBA, gl.FLOAT, 0)
    gl.bindBuffer(gl.PIXEL_PACK_BUFFER, null)
    r.setRenderTarget(prev)
    const sync = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0)
    gl.flush()
    if (!sync) {
      gl.deleteBuffer(pbo)
      return
    }
    this.pending.push({ pbo, sync, gen: this.gen })
    // 描き終わった後はコマが来ないので、タイマーで読む（もう重い計算は積まれていない）
    if (this.stats.done) this.pollLater()
  }

  /** 印を過ぎた読み戻しを読む（待たない） */
  private poll() {
    if (!this.pending.length) return
    const gl = this.renderer.getContext() as WebGL2RenderingContext
    while (this.pending.length) {
      const p = this.pending[0]
      const st = gl.clientWaitSync(p.sync, 0, 0)
      if (st === gl.TIMEOUT_EXPIRED) break
      this.pending.shift()
      if (st !== gl.WAIT_FAILED && p.gen === this.gen) {
        gl.bindBuffer(gl.PIXEL_PACK_BUFFER, p.pbo)
        gl.getBufferSubData(gl.PIXEL_PACK_BUFFER, 0, this.countBuf)
        gl.bindBuffer(gl.PIXEL_PACK_BUFFER, null)
        this.counted(this.countBuf)
      }
      gl.deleteBuffer(p.pbo)
      gl.deleteSync(p.sync)
    }
    if (this.pending.length && this.stats.done) this.pollLater()
  }

  private pollLater() {
    if (this.pollTimer) return
    this.pollTimer = setTimeout(() => {
      this.pollTimer = 0
      this.poll()
    }, 8)
  }

  private counted(buf: Float32Array) {
    let done = 0
    let all = 0
    let red = 0
    for (let k = 0; k < buf.length; k += 4) {
      done += buf[k]
      all += buf[k + 1]
      red += buf[k + 2]
    }
    this.stats.red = red
    if (!this.stats.done) {
      this.stats.progress = all > 0 ? done / all : 0
      if (all > 0 && done >= all) this.finish(performance.now())
    }
    this.onProgress?.()
  }

  private dropPending() {
    const gl = this.renderer.getContext() as WebGL2RenderingContext
    for (const p of this.pending) {
      gl.deleteBuffer(p.pbo)
      gl.deleteSync(p.sync)
    }
    this.pending = []
    clearTimeout(this.pollTimer)
    this.pollTimer = 0
  }

  /** ?debug=1: リベースが多すぎる画素を赤く重ねる（画面に描いた後で呼ぶ。状態が今の画素と同じ並びのときだけ） */
  drawRed() {
    if (!this.started || !this.rect) return
    const r = this.renderer
    const viewport = r.getCurrentViewport(new THREE.Vector4())
    if (viewport.z !== this.rect.w || viewport.w !== this.rect.h) return
    this.red.mat.uniforms.uStateB.value = this.state[this.cur].textures[1]
    const autoClear = r.autoClear
    r.autoClear = false
    r.render(this.red.scene, this.camera)
    r.autoClear = autoClear
  }

  dispose() {
    this.dropPending()
    this.compute?.dispose()
    this.count.dispose()
    this.merge.dispose()
    this.red.dispose()
    this.orbitTex?.dispose()
    for (const t of [...this.state, ...this.old, this.countTarget]) t.dispose()
    this.state = []
    this.old = []
    this.src = null
  }
}
