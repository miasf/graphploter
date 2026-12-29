// 伝達関数（ボリュームレンダリング）の材質。表示していない座標の値 w = f(x, y, z) を、表示範囲の箱の中の格子の値として 3 次元のテクスチャに入れ、
// 画素ごとに視線を箱の中で少しずつ進めて、値に割り当てた色と不透明度を手前から重ねる。
// 箱の表の面（FrontSide）を描く。視点が箱の中に入ったら、描画側（Viewer.ts）で裏の面に切り替える。光は当てない（自分で光る霧のように見せる）

import * as THREE from 'three'
import { COLORMAP_GLSL } from './surfaceMaterial.ts'
import { RAMP, rampTexture, type ValueColors } from './valueRamp.ts'
import { blendOf, type HiddenStyle } from './types.ts'

/**
 * 不等式の領域の霧の歩幅可変（docs/plan-performance.md の Q7）で、境目からの距離 x（格子の 1.5 マスを 1）がこれより大きい所では跳ぶ。
 * 跳んだ後も、境目まで少なくともこれだけは残す
 */
export const FOG_STEP_MARGIN = 4.5

/** URL の ?fogstep=… の値（0 で今までの決まった歩幅。数でなければ・無ければ FOG_STEP_MARGIN） */
export function fogStepMargin(): number {
  const v = typeof location !== 'undefined' ? new URLSearchParams(location.search).get('fogstep') : null
  const n = v === null || v === '' ? NaN : Number(v)
  return Number.isFinite(n) && n >= 0 ? n : FOG_STEP_MARGIN
}

/**
 * 霧の陰影の法線を、点ごとに求めておいた向きのテクスチャから読むか。URL の ?fognormal=0 で今までの 6 回の読み（歩幅可変だけを比べる用）。
 * ?fogstep=0 は Q7 の前の歩き方そのもの（決まった歩幅・6 回の読み）にするので、これも切る
 */
export function fogNormalsOn(): boolean {
  if (typeof location === 'undefined') return true
  const q = new URLSearchParams(location.search)
  return q.get('fognormal') !== '0' && q.get('fogstep') !== '0'
}

/** 複素数の値の色（霧・透かし・切り欠き・粒で同じ） */
export const ARG_COLOR_GLSL = /* glsl */ `
vec3 argColor(vec2 z) {
  float hue = atan(z.y, z.x) / 6.28318530718;
  vec3 rgb = clamp(abs(mod(hue * 6.0 + vec3(0.0, 4.0, 2.0), 6.0) - 3.0) - 1.0, 0.0, 1.0);
  rgb = mix(vec3(1.0), rgb, 0.85);
  return rgb * (0.72 + 0.28 * fract(log2(max(length(z), 1e-30))));
}
`

export interface VolumeUniforms {
  uTex: { value: THREE.Data3DTexture }
  uGradient: { value: number }
  uBoxMin: { value: THREE.Vector3 }
  uBoxMax: { value: THREE.Vector3 }
  /** 光線を進める箱（格子の箱 uBoxMin〜uBoxMax の中。不等式の領域の霧では、領域を囲む箱に縮めて、何も無い所を歩かない） */
  uRayMin: { value: THREE.Vector3 }
  uRayMax: { value: THREE.Vector3 }
  /** 色を付ける値の範囲（外の値は描かない） */
  uRange: { value: THREE.Vector2 }
  uColormap: { value: number }
  uRampTex: { value: THREE.Texture | null }
  /** 不透明度の形（0: 一様, 1: 値が大きいほど濃い, 2: 小さいほど濃い, 3: 何枚かの値の所だけ濃い, 4: 値 0 の近くだけ濃い, 5: |値| が大きいほど濃い） */
  uShape: { value: number }
  /** 濃さ（0〜1） */
  uDensity: { value: number }
  /** 濃い所の数（形が 3 のとき） */
  uBands: { value: number }
  /** 式の色（線形）。色の対応表が「式の色の明暗」のとき使う */
  uBase: { value: THREE.Color }
  /** 切り口の平面 (n, c)（n · p + c ≥ 0 の側を残す）。uCutOn が 0 なら切らない */
  uCut: { value: THREE.Vector4 }
  uCutOn: { value: number }
  /** 全体の不透明度（式の「面の濃さ」） */
  uOpacity: { value: number }
  /** 視線を進める歩数（格子の 1 辺の点の数の 1.5 倍。64〜192。不等式の領域の霧は 2.5 倍、256 まで） */
  uSteps: { value: number }
  /** 重ね方（0: 手前から重ね塗り, 1: 最大値, 2: 最小値, 3: 平均値, 4: 奥の強い値を隠さない重ね塗り） */
  uBlend: { value: number }
  /**
   * 1 なら範囲の外の値も端の色で描く（陰関数の F の値・3 変数の関数。範囲は分布から決めた目安なので。
   * 3 変数の関数は、範囲が格子の値の 1 %〜99 % で、いちばん大事な塊（原点の極など）が範囲の外になることが多い。文書 22 の RC9）
   */
  uClamp: { value: number }
  /** 格子の 1 辺の点の数（勾配を求める差分の幅に使う） */
  uN: { value: number }
  /** ぼやけた面（形 4）の幅。格子の 1 マスの何倍か */
  uWidth: { value: number }
  /** 1 なら、値の勾配を面の法線とみなして光を当てる（重ね塗りのとき） */
  uLit: { value: number }
  /**
   * 1 なら値が複素数（テクスチャの r, g が実部・虚部）。色は偏角（陽関数の複素数の色分けと同じ色）、不透明度の形は |f| で決める
   * （値の範囲は [0, q]。何枚かの値の所だけ濃い形は、|f| が 2 のべき乗の所）
   */
  uComplex: { value: number }
  /**
   * 1 なら不等式の領域の霧（テクスチャの値は境目までの距離の見積もり G / |∇G|。負なら中身）。中身を式の色で薄く塗り、
   * 境目（格子の 1 マスくらいの幅）を濃くして、勾配で陰影を付ける。重ね方・色の対応表・不透明度の形は使わない
   */
  uRegion: { value: number }
  /**
   * 正なら不等式の領域の霧で歩幅を変える（docs/plan-performance.md の Q7）。境目からの距離 x がこの値より大きい外側・深い中身では、
   * 境目までの距離の見積もりから跳べるだけ（今の歩幅の 8 倍まで）まとめて進む。0 なら今までどおり同じ歩幅（比べる用。?fogstep=0）
   */
  uAdaptive: { value: number }
  /**
   * 1 なら絵の代わりに、画素ごとのテクスチャの読みの回数と歩数を色に書く（tools/fog-check の数え用）。
   * (r + 256 g) = 読みの回数、(b + 256 (255 a − 1)) = 歩数（r, g, b, a は 0〜255 の整数。a ≥ 1 が「光線を進めた」の印）
   */
  uProbe: { value: number }
  /**
   * 不等式の領域の霧の境目の向き（格子の点ごとの、距離の勾配の向き n。RGBA8 で n · 127.5 + 128。regionNormals.ts）。
   * uNormals が 1 なら、陰影の法線をここから 1 回の読みで取る（0 なら今までどおり、値のテクスチャを 6 回読んで勾配を求める）
   */
  uNrm: { value: THREE.Data3DTexture | null }
  uNormals: { value: number }
  /** 1 なら、テクスチャの b が値のある所の縁までの距離（負なら値がある側。切り欠き solidMaterial.ts） */
  uEdge: { value: number }
  /** テクスチャの値・縁までの距離に掛ける数（volumeGradient.ts の valueUnit） */
  uUnit: { value: number }
  uEdgeUnit: { value: number }
  /** 切り欠き: 開く角の位置と向き（0 なら開かない） */
  uOpenAt: { value: THREE.Vector3 }
  uOpenSide: { value: THREE.Vector3 }
  /** 1 なら、切り欠きの代わりに uOpenAt を通る 3 枚の面を塗る（solidMaterial.ts） */
  uPlanes: { value: number }
  /**
   * 4 次元以上の見方（ndPlace.ts）で、格子の座標から画面の座標への射影変換 uPlace（uPlaced が 1 のとき）。
   * 光線は格子の座標のまま進める: uEye は格子の座標での視点（同次座標）、uBack は向きの逆変換
   */
  uPlaced: { value: number }
  uPlace: { value: THREE.Matrix4 }
  uEye: { value: THREE.Vector4 }
  uBack: { value: THREE.Matrix3 }
  /** 切り欠き: 等値線の間隔・色の段の幅（0 なら無し） */
  uLevel: { value: number }
  /** 透かしの殻の値（小さい順）と枚数（shellMaterial.ts） */
  uShells: { value: Float32Array }
  uShellCount: { value: number }
  /** ほとんどの所の値と、同じと見る幅（shellMaterial.ts の emptyLevel。無ければ幅 −1）: 粒を置かない */
  uEmpty: { value: THREE.Vector2 }
  /** 殻の値が不等間隔のとき（uUneven = 1）の、殻ごとの色の場所（0〜1） */
  uShellPlaces: { value: Float32Array }
  uUneven: { value: number }
  uBandStep: { value: number }
}

/**
 * 視線の始点。平行投影（遠近感 0%）ではカメラが箱の千倍も遠くにあり、カメラの位置から測ると 32 ビットの桁が足りない（殻の間の粒が画面いっぱいの点々になった）。
 * 箱の対角線の 2 倍より遠ければ、始点を箱のすぐ手前へ寄せる。pulled は寄せた長さ（1 画素の幅はカメラからの距離で決まるので、足して使う）
 */
export const EYE_GLSL = /* glsl */ `
vec3 eye;
float pulled;
uniform float uPlaced;
uniform mat4 uPlace;
uniform vec4 uEye;
uniform mat3 uBack;
vec3 lookFrom(vec3 at, vec3 lo, vec3 hi) {
  if (uPlaced > 0.5) {
    // 元の座標での視線。視点が写す前の無限遠より向こうに来る（uEye.w ≤ 0）こともあるので、割らずに向きを出す
    vec3 dir = normalize(at * uEye.w - uEye.xyz);
    float diag = distance(lo, hi);
    pulled = uEye.w > 1e-6 ? max(distance(at, uEye.xyz / uEye.w) - 2.0 * diag, 0.0) : 1e4 * diag;
    eye = pulled > 0.0 ? at - 2.0 * diag * dir : uEye.xyz / uEye.w;
    return dir;
  }
  vec3 dir = normalize(at - cameraPosition);
  pulled = max(distance(at, cameraPosition) - 2.0 * distance(lo, hi), 0.0);
  eye = pulled > 0.0 ? at - 2.0 * distance(lo, hi) * dir : cameraPosition;
  return dir;
}
vec3 viewRight() { vec3 r = vec3(viewMatrix[0][0], viewMatrix[1][0], viewMatrix[2][0]); return uPlaced > 0.5 ? normalize(uBack * r) : r; }
vec3 viewUp() { vec3 r = vec3(viewMatrix[0][1], viewMatrix[1][1], viewMatrix[2][1]); return uPlaced > 0.5 ? normalize(uBack * r) : r; }
`

export const VOLUME_VERTEX = /* glsl */ `
uniform float uPlaced;
uniform mat4 uPlace;
varying vec3 vWorld;
void main() {
  vec4 w = modelMatrix * vec4(position, 1.0);
  vWorld = w.xyz;
  gl_Position = projectionMatrix * viewMatrix * (uPlaced > 0.5 ? uPlace * w : w);
}
`

const FRAGMENT = /* glsl */ `
precision highp float;
precision highp sampler3D;
// ふだんの格子の、1 辺のマスの数（ぼやけた面の幅の単位）
#define FOG_CELLS 80.0
uniform sampler3D uTex;
uniform float uUnit;
uniform float uGradient;
uniform sampler3D uNrm;
uniform float uNormals;
uniform vec3 uBoxMin;
uniform vec3 uBoxMax;
uniform vec3 uRayMin;
uniform vec3 uRayMax;
uniform vec2 uRange;
uniform float uColormap;
uniform float uShape;
uniform float uDensity;
uniform float uBands;
uniform vec3 uBase;
uniform vec4 uCut;
uniform float uCutOn;
uniform float uOpacity;
uniform float uSteps;
uniform float uBlend;
uniform float uClamp;
uniform float uN;
uniform float uWidth;
uniform float uLit;
uniform float uComplex;
uniform float uRegion;
uniform float uAdaptive;
uniform float uProbe;
varying vec3 vWorld;
${EYE_GLSL}
${COLORMAP_GLSL}

// 値の位置 t（0〜1）での、単位の長さあたりの濃さの形。値 0 の近く（形 4）は、ここでは値の位置での近さ（重ね方が最大値などのとき）
float shape(float t) {
  if (uShape < 0.5) return 1.0;
  // 2 乗にして、端の値と中くらいの値の差をはっきりさせる（1 乗だと中くらいの値も濃く、霧のようになる）
  if (uShape < 1.5) return 2.0 * t * t;
  if (uShape < 2.5) return 2.0 * (1.0 - t) * (1.0 - t);
  if (uShape < 3.5) {
    float f = fract(t * uBands) - 0.5;
    return 4.0 * exp(-f * f / (2.0 * 0.07 * 0.07));
  }
  if (uShape > 4.5) {
    // |値| が大きいほど濃い（値 0 の位置からの離れ具合の 2 乗。正負どちらも同じように）
    float c = uRange.y > uRange.x ? -uRange.x / (uRange.y - uRange.x) : 0.5;
    float d = (t - c) / max(max(c, 1.0 - c), 1e-6);
    return 2.0 * d * d;
  }
  float t0 = uRange.y > uRange.x ? -uRange.x / (uRange.y - uRange.x) : 0.5;
  float d = (t - t0) / (0.02 * uWidth);
  return 4.0 * exp(-0.5 * d * d);
}

// 濃さの形。値が複素数で「何枚かの値の所だけ濃い」なら、|f| = 2^k の所（色の明るさの縞と同じ所）を濃くする
float shapeAt(float s, float v) {
  if (uComplex > 0.5 && uShape > 2.5 && uShape < 3.5) {
    float f = fract(log2(max(v, 1e-30)) + 0.5) - 0.5;
    return 4.0 * exp(-f * f / (2.0 * 0.07 * 0.07));
  }
  return shape(s);
}

// 複素数の色: 色相 = 偏角（0 で赤、π/2 で黄緑、π で水色、−π/2 で紫）、|z| が 2 倍になるごとに明るさが少しずつ変わる縞
// （surfaceMaterial の陽関数の複素数の色分けと同じ）
${ARG_COLOR_GLSL}
// 点 q での値（複素数なら |f|。実部・虚部を補間してから大きさにする。偏角や |f| を補間すると、偏角が ±π をまたぐ所や 0 の近くで崩れる）
float gReads = 0.0; // テクスチャを読んだ回数（uProbe の数え用）
float valueAt(vec3 q) {
  gReads += 1.0;
  vec4 t = textureLod(uTex, q, 0.0);
  t.r *= uUnit;
  if (uComplex > 0.5) t.g *= uUnit;
  return uComplex > 0.5 ? length(t.rg) : t.r / max(t.g, 1e-3);
}

// 値の勾配（表示範囲の座標あたり）。格子の 1 マスの幅の中心差分
vec3 gDiff;
vec3 gradAt(vec3 q, vec3 size) {
  float h = 1.0 / uN;
  if (uGradient > 0.5) {
    // 線形補間と中心差分は交換できる。端の半マスだけは片側が端の値のままなので、
    // 差分を格子点での 1 倍から箱の端での 0.5 倍まで縮める。
    vec3 weight = min(vec3(1.0), min(q, 1.0 - q) * uN + 0.5);
    return gDiff * weight / (2.0 * h * size);
  }
  return vec3(
    valueAt(q + vec3(h, 0.0, 0.0)) - valueAt(q - vec3(h, 0.0, 0.0)),
    valueAt(q + vec3(0.0, h, 0.0)) - valueAt(q - vec3(0.0, h, 0.0)),
    valueAt(q + vec3(0.0, 0.0, h)) - valueAt(q - vec3(0.0, 0.0, h))) / (2.0 * h * size);
}

// 値 0 の近くだけ濃い形（重ね塗りのとき）: 0 の面からの距離を |v| / |∇v| で見積もり、ふだんの細かさの格子の uWidth マスの幅のぼやけた面にする。
// 今の格子のマスで決めると、動かしている間の粗い格子で幅が 2〜3 倍に太り、離すと細く戻って、ちらついて見える
// （値の大きさで幅を決めると、勾配の大きい所は薄く、小さい所は厚くなる）。g は値の勾配
float shell(float v, vec3 g, vec3 size) {
  float gl = length(g);
  if (!(gl > 0.0)) return 0.0;
  float w = uWidth * max(max(size.x, size.y), size.z) / FOG_CELLS;
  float d = v / gl / w;
  return 4.0 * exp(-0.5 * d * d);
}

// 勾配 g を法線とみなした光の当たり方を、色 c に掛ける。光は視点の少し右上から（真正面からだと、面の傾きの差が出にくい）。
// 裏表は区別しない（法線を視点の側に向ける）。勾配が値の範囲に比べて小さい所（ほぼ平らな所）は法線があてにならないので、
// 光を弱めて元の色に近づける（全部に当てると、なめらかな霧に細かいムラが出る）。always が 1 なら勾配の大きさによらず当てる
vec3 lit(vec3 c, vec3 g, vec3 dir, vec3 size, float span, float always) {
  float gl = length(g);
  if (!(gl > 0.0)) return c;
  vec3 n = g / gl;
  if (dot(n, dir) > 0.0) n = -n;
  vec3 right = viewRight();
  vec3 up = viewUp();
  vec3 L = normalize(-dir + 0.45 * up + 0.3 * right);
  float diff = max(dot(n, L), 0.0);
  float spec = pow(max(dot(n, normalize(L - dir)), 0.0), 60.0);
  // 暗い側の下限を高めにし、光に向いた所は元の色より少し明るくする（下限を低くすると、重なった面の多くが横向きなので全体が暗くくすむ）
  vec3 shaded = min(c * (0.55 + 0.6 * diff), vec3(1.0)) + 0.3 * spec;
  // 格子の 1 マスで値の位置（0〜1）がどれだけ変わるか
  float perCell = gl * max(max(size.x, size.y), size.z) / uN / max(span, 1e-30);
  float m = always > 0.5 ? 1.0 : smoothstep(0.002, 0.02, perCell);
  return mix(c, shaded, m);
}

void main() {
  vec3 dir = lookFrom(vWorld, uRayMin, uRayMax);
  vec3 inv = 1.0 / dir;
  vec3 t0 = (uRayMin - eye) * inv;
  vec3 t1 = (uRayMax - eye) * inv;
  vec3 tlo = min(t0, t1);
  vec3 thi = max(t0, t1);
  float tn = max(max(max(tlo.x, tlo.y), tlo.z), 0.0);
  float tf = min(min(thi.x, thi.y), thi.z);
  // 切り口: 残す側だけを進む
  if (uCutOn > 0.5) {
    float dn = dot(uCut.xyz, dir);
    float d0 = dot(uCut.xyz, eye) + uCut.w;
    if (abs(dn) < 1e-9) {
      if (d0 < 0.0) discard;
    } else {
      float tc = -d0 / dn;
      if (dn > 0.0) tn = max(tn, tc); else tf = min(tf, tc);
    }
  }
  if (tf <= tn) discard;
  vec3 size = uBoxMax - uBoxMin;
  float diag = length(size);
  // 歩数は格子の細かさに合わせる（格子の 1 マスより細かく進んでも、値は補間なので変わらない）
  const int MAX_STEPS = 256;
  // 歩幅は格子の箱のいちばん長い辺 / uSteps でそろえる（箱の真ん中を通る光線は今までどおり uSteps 歩。
  // 光線が短い所・縮めた箱では歩数が減る）
  float steps = clamp(ceil(uSteps * (tf - tn) / max(max(size.x, size.y), size.z)), 1.0, float(MAX_STEPS));
  float dt = (tf - tn) / steps;
  // 縞が出ないよう、画素ごとに出発点を少しずらす。白色の乱数だとザラつきが目立つので、隣の画素どうしで値が散らばる模様
  // （Interleaved Gradient Noise）にする
  float jitter = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715))));
  float k = 24.0 * uDensity * uDensity / diag;
  vec4 acc = vec4(0.0);
  float span = uRange.y - uRange.x;
  // 最大値・最小値・平均値: 視線上の値を 1 つにまとめる
  bool lift = uBlend > 3.5 && uRegion < 0.5;
  float best = lift ? 0.0 : uBlend < 1.5 ? -1e30 : 1e30;
  float sum = 0.0;
  float cnt = 0.0;
  // 複素数: まとめた値をとった点の値（最大値・最小値）と、値の和（平均値）。色はこの偏角
  vec2 bestZ = vec2(0.0);
  vec2 sumZ = vec2(0.0);
  // 不等式の領域の霧: 境目までの距離 x の 1 の長さ（格子の 1.5 マス）
  float unit = 1.5 * max(max(size.x, size.y), size.z) / uN;
  // 今の点の番号（決まった歩幅の点 tn + (j + jitter) dt の j）。歩幅可変の霧は、跳ぶ間の点を飛ばして j を進める
  // （歩幅を dt の整数倍にするので、踏む点は今までの点の一部のまま。絵の違いは飛ばした点の分だけ）
  float j = 0.0;
  float samples = 0.0;
  for (int i = 0; i < MAX_STEPS; i++) {
    if (j >= steps) break;
    float t = tn + (j + jitter) * dt;
    // この点が受け持つ長さ（歩幅の何倍か）。跳ぶときは下で増やす
    float m = 1.0;
    j += 1.0;
    samples += 1.0;
    vec3 p = eye + dir * t;
    vec3 q = (p - uBoxMin) / size;
    gReads += 1.0;
    vec4 texel = textureLod(uTex, q, 0.0);
    texel.r *= uUnit;
    if (uGradient > 0.5) texel.gba *= uUnit;
    else if (uComplex > 0.5) texel.g *= uUnit;
    vec2 z = texel.rg;
    float v;
    if (uGradient > 0.5) {
      v = texel.r;
      gDiff = texel.gba;
    } else if (uComplex > 0.5) {
      v = length(z);
      if (!(v == v)) continue;
    } else {
      // g は定義される所の割合（補間した値）。半分より少なければ、定義されない所とみなす
      if (!(z.y >= 0.5)) continue;
      v = z.x / z.y;
    }
    // この点の濃さ a・色 c と、光の当て方（勾配 g を面の法線とみなす。near: 光を当てる強さ）。勾配と光の計算は 1 か所に置く
    // （同じ計算を分かれ道ごとに書くと、Windows でシェーダーの組み立てが何秒も延びる）
    float a = 0.0;
    float s = 0.0;
    vec3 c = uBase;
    vec3 g = vec3(0.0);
    float near = 1.0;
    bool region = uRegion > 0.5;
    bool sh = !region && uShape > 3.5 && uShape < 4.5;
    if (region) {
      // 境目からの距離（格子の 1.5 マスを 1 とする）。中身は薄く、境目は濃く塗る（中身だけだと形の縁が分からず、ただの色の塊に見える）。
      // 境目の幅が視線の 1 歩より細いと、歩く所によって境目を踏んだり外したりして、点々のムラになる
      float x = v / unit;
      // 歩幅可変（Q7）: 境目から uAdaptive より遠ければ、濃さは外側でほぼ 0・中身でほぼ 0.35 の一定なので、境目まで uAdaptive を残す所まで
      // 跳び、この点の濃さを跳んだ長さの分まとめて足す。距離の見積もり G / |∇G| は下限ではない（G が急に曲がる所で実際より大きい）ので、
      // 余裕 0.8 を掛け、1 歩は今の歩幅の 8 倍まで。光線の終わり tf は越えない（受け持つ長さの合計は今と同じ tf − tn）
      if (uAdaptive > 0.0 && abs(x) > uAdaptive) {
        m = clamp(floor((abs(x) - uAdaptive) * unit * 0.8 / dt), 1.0, 8.0);
        m = min(m, steps - j + 1.0);
        j += m - 1.0;
      }
      float skin = exp(-0.5 * x * x);
      float dens = 0.35 * (1.0 - smoothstep(-1.0, 1.0, x)) + 1.6 * skin;
      if (dens < 1e-4) continue;
      a = 1.0 - exp(-k * dens * m * dt);
      // 陰影は境目の近くだけ（値は距離なので、勾配がそのまま面の法線。中の霧は勾配があてにならず、計算も重い）
      near = abs(x) < 4.0 ? exp(-0.125 * x * x) : 0.0;
    } else {
      s = span > 0.0 ? (v - uRange.x) / span : 0.5;
      // 複素数の |f| は範囲 [0, q] の外（q より大きい値）も端として描く（q は分布から決めた目安なので）
      if (uClamp > 0.5 || uComplex > 0.5) s = clamp(s, 0.0, 1.0);
      if (s < 0.0 || s > 1.0) continue;
      if (uBlend > 0.5 && !lift) {
        if (uBlend < 1.5 ? s > best : uBlend < 2.5 ? s < best : false) {
          best = s;
          bestZ = z;
        }
        // 範囲の端に達した最大値・最小値は以後変わらない。同値なら先に見つけた色を使う。
        if (uBlend < 2.5 && (uBlend < 1.5 ? best == 1.0 : best == 0.0)) {
          cnt = 1.0;
          break;
        }
        sum += s;
        sumZ += z;
        cnt += 1.0;
        continue;
      }
      if (!sh) a = 1.0 - exp(-k * shapeAt(s, v) * dt);
      if (!sh && a == 0.0) continue;
      c = uComplex > 0.5 ? argColor(z) : colormap(s, uColormap, uBase);
    }
    // ほとんど透明な点は光の計算を省く（勾配に 6 回テクスチャを読むので重い）
    bool shine = uLit > 0.5 && near > 0.0 && a > 0.002;
    if (region && shine && uNormals > 0.5) {
      // 法線: 格子の点ごとに求めておいた向き（1 回の読み。Q7）
      gReads += 1.0;
      g = textureLod(uNrm, q, 0.0).xyz * 2.0 - 1.0;
    } else if (sh || shine) {
      g = gradAt(q, size);
    }
    if (sh) {
      a = 1.0 - exp(-k * shell(v, g, size) * dt);
      if (a == 0.0) continue;
      shine = uLit > 0.5 && a > 0.002;
      // 光を当てない設定でも、ぼやけた面には視線の向きからの光で陰を付ける（付けないと、面の向きが分からず円盤のように見える）
      float gl = length(g);
      if (uLit < 0.5 && gl > 0.0) c *= 0.3 + 0.7 * abs(dot(g / gl, dir));
    }
    if (shine) c = mix(c, lit(c, g, dir, size, region ? 1.0 : span, region || sh ? 1.0 : 0.0), near);
    if (lift) {
      // これまでより強い値が出たら、手前にたまった色を、その分だけこの値の色に寄せる（濃さは残す。薄めると、そこだけ白く抜ける。最大値の投影と重ね塗りの間。maximum intensity difference accumulation）。
      // 強さは |値| の大きさの、範囲の中での位置（0 をまたげば 0 から、負だけなら上の端からの離れ具合）。「値が小さいほど濃い」形では小さい値が強い
      float z0 = uRange.x < 0.0 && uRange.y > 0.0 ? -uRange.x / span : uRange.x < 0.0 ? 1.0 : 0.0;
      float power = uShape > 1.5 && uShape < 2.5 ? 1.0 - s : uShape > 0.5 && uShape < 1.5 ? s : abs(s - z0) / max(z0, 1.0 - z0);
      if (power > best) {
        acc.rgb = mix(acc.rgb, acc.a * c, (power - best) / max(1.0 - best, 1e-6));
        best = power;
      }
      acc.rgb += (1.0 - acc.a) * a * c;
      acc.a += (1.0 - acc.a) * a;
      if (acc.a > 0.98 && best > 0.98) break;
      continue;
    }
    acc.rgb += (1.0 - acc.a) * a * c;
    acc.a += (1.0 - acc.a) * a;
    if (acc.a > 0.98) break;
  }
  if (uProbe > 0.5) {
    // 数え用: 読みの回数と歩数を、8 ビットの 4 つの成分に整数で書く（色の空間の変換の前に出る）
    gl_FragColor = vec4(mod(gReads, 256.0), floor(gReads / 256.0), mod(samples, 256.0), floor(samples / 256.0) + 1.0) / 255.0;
    return;
  }
  // 不等式の領域の霧は、重ね方によらず重ね塗り
  if (uBlend > 0.5 && uRegion < 0.5 && !lift) {
    if (cnt < 0.5) discard;
    float s = uBlend > 2.5 ? sum / cnt : best;
    // 不透明度は、まとめた値での濃さの形を最大 1 にそろえて 1.5 乗したもの × 濃さの 2 倍（濃さ 50% で、形の最大の所が不透明）。
    // 最大値は視線ごとに大きめの値になりやすいので、急に上げないと中くらいの値まで濃くなり、箱全体が塗りつぶされる
    float peak = uShape < 0.5 ? 1.0 : uShape < 2.5 || uShape > 4.5 ? 2.0 : 4.0;
    vec2 z = uBlend > 2.5 ? sumZ / cnt : bestZ;
    float a = min(1.0, 2.0 * uDensity * pow(shapeAt(s, length(z)) / peak, 1.5));
    acc = vec4((uComplex > 0.5 ? argColor(z) : colormap(s, uColormap, uBase)) * a, a);
  }
  acc.a *= uOpacity;
  if (acc.a < 0.003) discard;
  gl_FragColor = vec4(acc.rgb / max(acc.a / uOpacity, 1e-6), acc.a);
  #include <colorspace_fragment>
}
`

const filled = new WeakMap<Float32Array, Float32Array>()
/**
 * 値の無い格子点のうち、縁のすぐ外の 2 層に、内側から延ばした値を入れた格子（ほかは NaN のまま）。縁の上の値を、格子の升ごとの段なしに補間するため。
 * 26 の向きのそれぞれで、続けて 3 点に値があれば 2 次式、2 点なら 1 次式で延ばし、平均する
 */
export function fillOutside(values: Float32Array, n: number): Float32Array {
  const had = filled.get(values)
  if (had) return had
  const out = values.slice()
  const steps: [number, number, number, number][] = []
  for (let z = -1; z <= 1; z++) for (let y = -1; y <= 1; y++) for (let x = -1; x <= 1; x++) if (x || y || z) steps.push([x, y, z, (z * n + y) * n + x])
  for (let layer = 0; layer < 2; layer++) {
    const from = out.slice()
    const ok = Uint8Array.from(from, (v) => (Number.isFinite(v) ? 1 : 0))
    let i = 0
    for (let z = 0; z < n; z++) for (let y = 0; y < n; y++) for (let x = 0; x < n; x++, i++) {
      if (ok[i]) continue
      let [sum, count] = [0, 0]
      for (const [dx, dy, dz, d] of steps) {
        const [x2, y2, z2] = [x + 2 * dx, y + 2 * dy, z + 2 * dz]
        if (x2 < 0 || y2 < 0 || z2 < 0 || x2 >= n || y2 >= n || z2 >= n || !ok[i + d] || !ok[i + 2 * d]) continue
        const [x3, y3, z3] = [x2 + dx, y2 + dy, z2 + dz]
        const third = x3 >= 0 && y3 >= 0 && z3 >= 0 && x3 < n && y3 < n && z3 < n && ok[i + 3 * d]
        sum += third ? 3 * from[i + d] - 3 * from[i + 2 * d] + from[i + 3 * d] : 2 * from[i + d] - from[i + 2 * d]
        count++
      }
      if (count) out[i] = sum / count
    }
  }
  filled.set(values, out)
  return out
}

/**
 * 値の格子（1 辺 n 点。x が最も速く変わる）から 3 次元のテクスチャを作る。定義されない所は描かない。
 * 長さが 2n³ なら複素数（実部・虚部の組）として、2 チャンネル（r, g）にする。edge（値のある所の縁までの距離）があれば、b に入れ、a には縁の外へ延ばした値（fillOutside）を入れる
 */
export function volumeTexture(values: Float32Array | Uint16Array, n: number, edge?: Float32Array, unit = 1, edgeUnit = 1, float = false): THREE.Data3DTexture {
  if (float && values instanceof Float32Array && values.length === n * n * n) return floatTexture(values, n, edge)
  const complex = values.length === 2 * n * n * n
  let half: Uint16Array
  if (values instanceof Uint16Array) {
    half = values
  } else if (complex) {
    half = new Uint16Array(values.length)
    for (let i = 0; i < values.length; i++) half[i] = THREE.DataUtils.toHalfFloat(values[i] / unit)
  } else {
    // 実数は (値, 1)、定義されない所は (0, 0) にする。NaN のまま入れると、スマホの GPU の多くは補間や比較で NaN を正しく扱わず
    // （0 や任意の値になる）、描かないはずの所（場合分けで値の無い所）が塗られる。補間した (値 · m, m) を m で割れば、
    // 定義される所と無い所の境目の近くでも、定義される所の値になる
    const w = edge ? 4 : 2
    half = new Uint16Array(w * values.length)
    const one = THREE.DataUtils.toHalfFloat(1)
    const wide = edge && fillOutside(values, n)
    for (let i = 0; i < values.length; i++) {
      const v = values[i]
      if (Number.isFinite(v)) {
        half[w * i] = THREE.DataUtils.toHalfFloat(v / unit)
        half[w * i + 1] = one
      }
      if (edge) half[w * i + 2] = THREE.DataUtils.toHalfFloat(edge[i] / edgeUnit)
      if (wide && Number.isFinite(wide[i])) half[w * i + 3] = THREE.DataUtils.toHalfFloat(wide[i] / unit)
    }
  }
  const tex = new THREE.Data3DTexture(half, n, n, n)
  tex.format = values instanceof Uint16Array || (edge && !complex) ? THREE.RGBAFormat : THREE.RGFormat
  tex.type = THREE.HalfFloatType
  tex.minFilter = THREE.LinearFilter
  tex.magFilter = THREE.LinearFilter
  tex.wrapS = tex.wrapT = tex.wrapR = THREE.ClampToEdgeWrapping
  tex.unpackAlignment = 1
  tex.needsUpdate = true
  return tex
}

/** 32 ビットのままのテクスチャ（値の桁の幅が、半精度の数に収まらない格子。OES_texture_float_linear のある GPU だけ） */
function floatTexture(values: Float32Array, n: number, edge?: Float32Array): THREE.Data3DTexture {
  const w = edge ? 4 : 2
  const data = new Float32Array(w * values.length)
  const wide = edge && fillOutside(values, n)
  for (let i = 0; i < values.length; i++) {
    if (Number.isFinite(values[i])) {
      data[w * i] = values[i]
      data[w * i + 1] = 1
    }
    if (edge) data[w * i + 2] = edge[i]
    if (wide && Number.isFinite(wide[i])) data[w * i + 3] = wide[i]
  }
  const tex = new THREE.Data3DTexture(data, n, n, n)
  tex.format = edge ? THREE.RGBAFormat : THREE.RGFormat
  tex.type = THREE.FloatType
  tex.minFilter = tex.magFilter = THREE.LinearFilter
  tex.wrapS = tex.wrapT = tex.wrapR = THREE.ClampToEdgeWrapping
  tex.unpackAlignment = 1
  tex.needsUpdate = true
  return tex
}

/**
 * 不等式の領域の霧の、点ごとの境目の向き（regionNormals.ts。計算担当の Worker で作る。RGBA8 で 1 辺 n 点）のテクスチャ。
 * 霧の陰影で、勾配を求めるために値のテクスチャを 6 回読む代わりに、これを 1 回読む（docs/plan-performance.md の Q7）
 */
export function regionNormalTexture(normals: Uint8Array, n: number): THREE.Data3DTexture {
  const tex = new THREE.Data3DTexture(normals, n, n, n)
  tex.format = THREE.RGBAFormat
  tex.type = THREE.UnsignedByteType
  tex.minFilter = THREE.LinearFilter
  tex.magFilter = THREE.LinearFilter
  tex.wrapS = tex.wrapT = tex.wrapR = THREE.ClampToEdgeWrapping
  tex.unpackAlignment = 1
  tex.needsUpdate = true
  return tex
}

/**
 * 不等式の領域の霧の格子（値は境目までの距離。負なら中身）で、中身と境目から 3 マスまでの点を囲む箱（表示範囲の座標。
 * 格子の箱 lo〜hi からはみ出さない）。そういう点が無ければ null（何も描かない）
 */
export function regionBounds(values: Float32Array, n: number, lo: number[], hi: number[]): [[number, number, number], [number, number, number]] | null {
  const cell = Math.max(hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]) / (n - 1)
  const limit = 3 * cell
  const mn = [n, n, n]
  const mx = [-1, -1, -1]
  let i = 0
  for (let z = 0; z < n; z++)
    for (let y = 0; y < n; y++)
      for (let x = 0; x < n; x++, i++) {
        if (!(values[i] < limit)) continue
        if (x < mn[0]) mn[0] = x
        if (x > mx[0]) mx[0] = x
        if (y < mn[1]) mn[1] = y
        if (y > mx[1]) mx[1] = y
        if (z < mn[2]) mn[2] = z
        if (z > mx[2]) mx[2] = z
      }
  if (mx[0] < 0) return null
  // 格子点の間も少し含める（1 マス広げる）
  const at = (a: number, k: number) => lo[a] + ((hi[a] - lo[a]) * Math.min(n - 1, Math.max(0, k))) / (n - 1)
  return [
    [at(0, mn[0] - 1), at(1, mn[1] - 1), at(2, mn[2] - 1)],
    [at(0, mx[0] + 1), at(1, mx[1] + 1), at(2, mx[2] + 1)],
  ]
}

export function createVolumeMaterial(u: VolumeUniforms): THREE.ShaderMaterial {
  return new THREE.ShaderMaterial({
    uniforms: u as unknown as Record<string, THREE.IUniform>,
    vertexShader: VOLUME_VERTEX,
    fragmentShader: FRAGMENT,
    side: THREE.FrontSide,
    transparent: true,
    depthWrite: false,
  })
}

export function createVolumeUniforms(tex: THREE.Data3DTexture, edge = false): VolumeUniforms {
  return {
    uTex: { value: tex },
    uGradient: { value: tex.format === THREE.RGBAFormat && !edge ? 1 : 0 },
    uEdge: { value: edge && tex.format === THREE.RGBAFormat ? 1 : 0 },
    uOpenAt: { value: new THREE.Vector3() },
    uOpenSide: { value: new THREE.Vector3() },
    uPlanes: { value: 0 },
    uPlaced: { value: 0 },
    uPlace: { value: new THREE.Matrix4() },
    uEye: { value: new THREE.Vector4(0, 0, 0, 1) },
    uBack: { value: new THREE.Matrix3() },
    uLevel: { value: 0 },
    uShells: { value: new Float32Array(16) },
    uShellCount: { value: 0 },
    uEmpty: { value: new THREE.Vector2(0, -1) },
    uShellPlaces: { value: new Float32Array(16) },
    uUneven: { value: 0 },
    uUnit: { value: 1 },
    uEdgeUnit: { value: 1 },
    uBandStep: { value: 0 },
    uBoxMin: { value: new THREE.Vector3() },
    uBoxMax: { value: new THREE.Vector3(1, 1, 1) },
    uRayMin: { value: new THREE.Vector3() },
    uRayMax: { value: new THREE.Vector3(1, 1, 1) },
    uRange: { value: new THREE.Vector2(0, 1) },
    uColormap: { value: 0 },
    uRampTex: { value: null },
    uShape: { value: 0 },
    uDensity: { value: 0.5 },
    uBands: { value: 5 },
    uBase: { value: new THREE.Color() },
    uCut: { value: new THREE.Vector4() },
    uCutOn: { value: 0 },
    uOpacity: { value: 1 },
    uSteps: { value: 120 },
    uBlend: { value: 0 },
    uClamp: { value: 0 },
    uN: { value: 64 },
    uWidth: { value: 2 },
    uLit: { value: 1 },
    uComplex: { value: 0 },
    uRegion: { value: 0 },
    uAdaptive: { value: FOG_STEP_MARGIN },
    uProbe: { value: 0 },
    uNrm: { value: null },
    uNormals: { value: 0 },
  }
}

/** 見せ方の設定を、材質の値にする。`paint` は 3 変数の関数の伝達関数（値の塗り。範囲の外の値も端の色で描く。文書 22 の RC9・D9） */
export function applyVolumeStyle(u: VolumeUniforms, h: HiddenStyle | undefined, color: THREE.Color, opacity: number, paint = false, colors?: ValueColors) {
  u.uColormap.value = colors ? RAMP : ['viridis', 'turbo', 'shade'].indexOf(h?.colormap ?? 'viridis')
  u.uRampTex.value = colors ? rampTexture(colors) : null
  u.uShape.value = Math.max(0, ['flat', 'high', 'low', 'bands', 'zero', 'abs'].indexOf(h?.opacity ?? 'flat'))
  u.uDensity.value = h?.density ?? 0.5
  u.uBands.value = Math.max(1, h?.count ?? 5)
  u.uBlend.value = Math.max(0, ['over', 'max', 'min', 'mean', 'lift'].indexOf(blendOf(h, u.uComplex.value > 0.5)))
  u.uClamp.value = h?.mode === 'field' || paint ? 1 : 0
  // ぼやけた面の幅: 枚数の欄の 1 目盛りで 0.5 マス
  u.uWidth.value = 0.5 * Math.max(1, h?.count ?? 4)
  u.uLit.value = h?.lit === false ? 0 : 1
  u.uBase.value.copy(color)
  u.uOpacity.value = Math.max(0, Math.min(1, opacity))
}

const sorted = new WeakMap<object, Float32Array>()
/** 格子の値の抜き出し（1 万個ほど）を小さい順に。値の無い点は除く。複素数の格子は絶対値 */
export function sortedValues(mesh: { n: number; values: Float32Array | Uint16Array; unit?: number }): Float32Array {
  const had = sorted.get(mesh.values)
  if (had) return had
  const { n, values } = mesh
  const total = n ** 3
  const complex = values.length === 2 * total
  const half = values instanceof Uint16Array
  // 格子の 1 列と歩幅がそろうと偏るので、格子の数と互いに素に近い歩幅にする
  let step = Math.max(1, Math.floor(total / 10000))
  while (step > 1 && (n % step === 0 || step % n === 0 || step % 2 === 0)) step++
  const out: number[] = []
  for (let i = 0; i < total; i += step) {
    const v = half ? THREE.DataUtils.fromHalfFloat(values[4 * i]) * (mesh.unit ?? 1) : complex ? Math.hypot(values[2 * i], values[2 * i + 1]) : values[i]
    if (Number.isFinite(v)) out.push(v)
  }
  const got = Float32Array.from(out).sort()
  sorted.set(mesh.values, got)
  return got
}

/** 画面の視線を、格子の座標の視線に直す（射影変換は直線を直線に写す）。箱 lo〜hi より遠い始点は、箱の手前に寄せる */
export function gridRay(ray: THREE.Ray, place: THREE.Matrix4, lo: THREE.Vector3, hi: THREE.Vector3): THREE.Ray {
  const back = place.clone().invert()
  const e = new THREE.Vector4(ray.origin.x, ray.origin.y, ray.origin.z, 1).applyMatrix4(back)
  // 視線の先の、いちばん箱に近い点の像を通る
  const mid = lo.clone().add(hi).multiplyScalar(0.5)
  const to = ray.closestPointToPoint(mid.clone().applyMatrix4(place), new THREE.Vector3()).applyMatrix4(back)
  const dir = to.clone().multiplyScalar(e.w).sub(new THREE.Vector3(e.x, e.y, e.z)).normalize()
  const far = 2 * lo.distanceTo(hi) + to.distanceTo(mid)
  const origin = e.w > 1e-6 && to.distanceTo(new THREE.Vector3(e.x, e.y, e.z).divideScalar(e.w)) < far ? new THREE.Vector3(e.x, e.y, e.z).divideScalar(e.w) : to.addScaledVector(dir, -far)
  return new THREE.Ray(origin, dir)
}
