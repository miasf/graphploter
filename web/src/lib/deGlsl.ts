/**
 * 3D のフラクタル（文書 3 の I3）を、距離の見積もりの光線（球の追跡）で描く GLSL。説明は deMaterial.ts。
 * 計算エンジンの基準の実装（core/src/fractal3d.rs）と同じ式・同じ手順。import の無いファイルにしてあるのは、
 * 検査（tools/gpu-i3/check.mjs）が Node からそのまま読むため。
 *
 * 使う側は先に `#define DE_KIND 0`（メンガーのスポンジ）か `1`（マンデルバルブ）を置く
 */

/** 計算エンジンの fractal3d_info（[種類, n か p, 0 か N, 箱の h]）を読んだもの */
export interface DeInfo {
  /** 0: メンガーのスポンジ, 1: マンデルバルブ */
  kind: 0 | 1
  /** メンガーの深さ n か、マンデルバルブのべき p */
  a: number
  /** マンデルバルブの回数 N（メンガーは 0） */
  b: number
  /** 図形が収まる箱 [-h, h]³ の h */
  half: number
}

export function deInfoOf(v: ArrayLike<number>): DeInfo | undefined {
  if (v.length < 4 || (v[0] !== 0 && v[0] !== 1)) return undefined
  return { kind: v[0] as 0 | 1, a: v[1], b: v[2], half: v[3] }
}

/** 光線の歩数・計算の量の上限（止まっているとき・視点を動かしている間）。計算の量は距離の見積もりの中のくり返しの合計（fractal3d.rs の MAX_WORK と同じ） */
export const DE_STILL = { steps: 256, work: 16384 }
export const DE_MOVING = { steps: 64, work: 4096 }

export const DE_GLSL = /* glsl */ `
// メンガーのスポンジの深さ n・マンデルバルブのべき p と回数 N
uniform int uDepth;
uniform float uPower;
uniform int uBulbIters;
// 距離 1 での 1 画素の大きさ（距離 t では uPixel · t）
uniform float uPixel;
uniform int uMaxSteps;
uniform int uWork;

// 立方体 [-1, 1]³ までの符号つきの距離
float deBox(vec3 p) {
  vec3 d = abs(p) - 1.0;
  return min(max(d.x, max(d.y, d.z)), 0.0) + length(max(d, 0.0));
}

// メンガーのスポンジ: 立方体の距離と、深さごとの「3^m 倍して [-1, 1] に折り返した十字の穴」の距離の最大（Quilez の式）。
// 穴の大きさ 2/3^{m+1} が lim（当たった所の 1 画素の目安）より小さい深さからは見ない（画面に出ない・32 ビットの数で見分けられない）。
// work には実際に回したくり返しの数 + 1 を足す
float deMenger(vec3 p, float lim, inout int work) {
  float d = deBox(p);
  float s = 1.0;
  int used = 0;
  for (int m = 0; m < uDepth; m++) {
    if (2.0 / (3.0 * s) < lim || s > 1e30) break;
    vec3 a = mod(p * s, 2.0) - 1.0;
    s *= 3.0;
    vec3 r = abs(1.0 - 3.0 * abs(a));
    float da = max(r.x, r.y);
    float db = max(r.y, r.z);
    float dc = max(r.z, r.x);
    d = max(d, (min(da, min(db, dc)) - 1.0) / s);
    used++;
  }
  work += used + 1;
  return d;
}

// マンデルバルブ: z ← r^p (sin pθ cos pφ, sin pθ sin pφ, cos pθ) + c、dr ← p r^{p−1} max(1, |sin pθ / sin θ|) dr + 1 を N 回（r > 2 で止める）、
// 距離 ≈ ½ r ln r / dr。max(1, |sin pθ / sin θ|) はヤコビ行列の一番大きい伸び（fractal3d.rs の mandelbulb_distance）
float deBulb(vec3 c, inout int work) {
  vec3 z = c;
  float dr = 1.0;
  float r = 0.0;
  int used = 0;
  for (int i = 0; i < uBulbIters; i++) {
    r = length(z);
    used++;
    if (r > 2.0) break;
    if (r < 1e-30) {
      dr = 1.0;
      z = c;
      continue;
    }
    float th = acos(clamp(z.z / r, -1.0, 1.0)) * uPower;
    float ph = atan(z.y, z.x) * uPower;
    float s0 = length(z.xy) / r;
    float st = sin(th);
    float stretch = s0 < 1e-6 ? uPower : max(abs(st / s0), 1.0);
    dr = uPower * pow(r, uPower - 1.0) * stretch * dr + 1.0;
    z = pow(r, uPower) * vec3(st * cos(ph), st * sin(ph), cos(th)) + c;
  }
  work += used + 1;
  return r < 1e-30 ? 0.0 : 0.5 * log(r) * r / dr;
}

// 軌道の罠（文書 3 の I2。面を配色で塗る値。当たった点で 1 回だけ計算する）:
// メンガーは、深さごとに折り返した点 a = mod(3^m p, 2) − 1（小さな立方体の格子の中の位置）の長さの最小（deMenger と同じ深さまで）。
// マンデルバルブは、軌道 z₁, z₂, … のうち脱出していない点の |z_k| の最小（2D の脱出時間の罠と同じく z₀ は数えない）。
// 数える点が無ければ |p|
float deTrap(vec3 p, float lim) {
  float t = 1e30;
#if DE_KIND == 0
  float s = 1.0;
  for (int m = 0; m < uDepth; m++) {
    if (2.0 / (3.0 * s) < lim || s > 1e30) break;
    t = min(t, length(mod(p * s, 2.0) - 1.0));
    s *= 3.0;
  }
#else
  vec3 z = p;
  for (int i = 0; i < uBulbIters; i++) {
    float r = length(z);
    if (r > 2.0) break;
    if (i > 0) t = min(t, r);
    if (r < 1e-30) {
      z = p;
      continue;
    }
    float th = acos(clamp(z.z / r, -1.0, 1.0)) * uPower;
    float ph = atan(z.y, z.x) * uPower;
    z = pow(r, uPower) * vec3(sin(th) * cos(ph), sin(th) * sin(ph), cos(th)) + p;
  }
#endif
  return t > 1e29 ? length(p) : t;
}

float deMap(vec3 p, float lim, inout int work) {
#if DE_KIND == 0
  return deMenger(p, lim, work);
#else
  return deBulb(p, work);
#endif
}

// 光線 o + t d（d は長さ 1、t ∈ [t0, t1]）を距離の分だけ進める。距離が 1 画素の大きさ × 0.5 より小さくなったら当たり（1）。
// 歩数・計算の量の上限で止まったら、そのときの距離が 4 倍の幅に入っていれば当たり（輪郭をかすめる光線）。外れは 0。
// steps は進んだ歩数（暗くするのに使う）
int deMarch(vec3 o, vec3 d, float t0, float t1, out float tHit, out int steps) {
  float t = t0;
  int work = 0;
  float last = 1e30;
  steps = 0;
  tHit = t0;
  for (int i = 0; i < uMaxSteps; i++) {
    if (work >= uWork) break;
    float eps = 0.5 * uPixel * t;
    float dist = deMap(o + t * d, 0.5 * eps, work);
    last = dist;
    if (dist < eps) {
      tHit = t;
      return 1;
    }
    t += dist;
    steps++;
    if (t > t1) return 0;
  }
  tHit = t;
  return last < 2.0 * uPixel * t ? 1 : 0;
}

// 面の向き（距離の 4 点の差。e は当たった所の 1 画素の半分ほど）
vec3 deNormal(vec3 p, float e) {
  int work = 0;
  float lim = 0.5 * e;
  vec2 k = vec2(1.0, -1.0);
  vec3 n = k.xyy * deMap(p + k.xyy * e, lim, work) + k.yyx * deMap(p + k.yyx * e, lim, work)
    + k.yxy * deMap(p + k.yxy * e, lim, work) + k.xxx * deMap(p + k.xxx * e, lim, work);
  return dot(n, n) > 0.0 ? normalize(n) : vec3(0.0, 0.0, 1.0);
}
`
