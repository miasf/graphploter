/**
 * 2D 表示の陰関数の曲線・不等式の領域を、メッシュを作らずに画素ごとに描く材質（計画 docs/plan-hard-tasks.md 12 章の G4）。
 *
 * 計算エンジン（core/src/gpu2d.rs）が作った GLSL の gF（値）・gFD（値と勾配）・gFI（矩形の上の飾り付きの区間）を呼ぶ。
 * 表示範囲の平面（縦の座標 0）に貼り、画素ごとに:
 *
 * - 曲線: 画素を線の太さの半分だけ広げた矩形 R で区間を求める。0 を含まなければ描かない。
 *   連続（飾りが Dac 以上）で 4 隅と中心の値の符号が逆なら「必ずある」。分からなければ 2 × 2 → 4 × 4 に分けて調べ、
 *   最後まで分からなければ、連続なら描き、連続でなければ（極・段差）描かない。
 *   ただし、連続でない所のすぐそばを曲線が通ることもある（√(1 − x² − y²) = 1/10 の円は値が決まる所の端の 0.2 画素内側、
 *   縮小した ⌊x⌋ + y = 0 は画素ごとに段がある）。そこで、矩形の中の 9 点で、符号の違う隣どうし・値のある点と無い点の隣どうしを選び、
 *   間を詰めて、本当に 0 になる点が見つかれば描く（極・跳びでは |F| が小さくならない）
 *   「必ずある」ときは、二重数の勾配で F / |∇F| を画素単位の距離に直し、線の太さとの差でなめらかに塗る。
 *   符号の変わらない零点（連続で分からないまま）は、線の太さの内側の矩形で区間が 0 を含むかで塗る
 * - 領域: 画素の矩形で、不等式を全部満たすと区間で言えれば塗り、満たさないと言えれば塗らない。境目は 2 × 2 の点で塗る割合を決める。
 *   境目の線（≤・≥ の分）は曲線と同じ
 *
 * 拡大縮小・移動では作り直さない（画素 → 平面の座標の 1 次式を、描くたびに uniform で渡す）。
 *
 * コンパイルの時間: 区間演算（gFI）と二重数（gFD）を呼ぶ所を 1 か所ずつにし、ループの回数を uniform にしてある（gWork の説明）。
 * Windows の Chrome（Direct3D に変換する）で、呼ぶ所ごとに中身が複製されて、1 式のコンパイルに何秒もかかっていたため
 */
import * as THREE from 'three'

import type { TiltFrame } from './flatTilt'
import { axisOrigin } from './origin.ts'

export interface Gpu2dInfo {
  glsl: string
  /** 等式の数（0 か 1） */
  eq: number
  /** 不等式の数 */
  cuts: number
  /** 境目を実線で引く不等式のビット */
  lines: number
  /**
   * 画素の座標 q = (横, 奥, 0) から式の座標（元の座標 x, y, z, w, …）への 1 次式（座標ごとに [A_k0, A_k1, A_k2, b_k]）と、
   * uniform にしたパラメータの名前・値（計画 G7。回転・断面・スライダーで GLSL を作り直さない）。パラメータを畳み込んだ式なら空
   */
  affine: number[]
  params: string[]
  values: number[]
  /** 'value' なら関数 0 を曲線ではなく値の色で塗る（不等式があれば、その中だけ。value2dMaterial.ts。文書 10 の SL4） */
  fill?: 'value'
  /** 表示していない座標の速い道（文書 10 の SL5 の 5。sliceVolume.ts の hiddenOffsets）。無ければ省略 */
  hidden?: number[]
  /** この 1 次式を作った依頼の、斜めの断面の傾き（文書 10 の SL10。画面が今の傾きに直す。flatTilt.ts）。無ければ傾きなし */
  frame?: TiltFrame
}

export interface Gpu2dUniforms {
  [k: string]: THREE.IUniform
  uColor: { value: THREE.Color }
  /** 線の太さ（画素。CSS の画素で、uRatio を掛けて描画の画素にする） */
  uWidth: { value: number }
  uRatio: { value: number }
  /** 領域の塗りの不透明度 */
  uFill: { value: number }
  /** 領域の格子線（曲面の材質と同じ）: 間隔（横, 奥。0 なら引かない）・色・濃さ・太さ（画素） */
  uGridSpacing: { value: THREE.Vector2 }
  uGridColor: { value: THREE.Color }
  uGridStrength: { value: number }
  uGridWidth: { value: number }
  /** 画素 → 平面の座標の 1 次式: 画素 uC（gl_FragCoord）の座標が uQ0、1 画素右・上に進むと uDx・uDy だけ変わる */
  uQ0: { value: THREE.Vector2 }
  uC: { value: THREE.Vector2 }
  uDx: { value: THREE.Vector2 }
  uDy: { value: THREE.Vector2 }
  /** ループの回数の上限（いつも 700。uniform にして、ループを展開させない） */
  uIters: { value: number }
  /** 画素の座標から式の座標への 1 次式と、スライダーのパラメータ（Gpu2dInfo の affine・values） */
  uPA: { value: THREE.Vector3[] }
  uPb: { value: number[] }
  uParam: { value: number[] }
  /** 2D の切り口の平面の位置 c（縦の座標。計算エンジンの GLSL が宣言する。文書 10 の SL1。呼ばなければ 0） */
  uPos: { value: number }
  /** 領域の外（外部）の塗りの色と濃さ（文書 11 の PT0。w = 0 なら塗らない = 今までと同じ絵） */
  uOutside: { value: THREE.Vector4 }
}

/** 計算エンジンが返した 1 次式・パラメータの値を uniform にする（1 次式が無い、畳み込んだ式なら何もしない）。`values` はパラメータの今の値 */
export function setGpu2dUniforms(u: Gpu2dUniforms, info: Gpu2dInfo, values: readonly number[] = info.values) {
  if (info.affine.length > 0) {
    const n = Math.floor(info.affine.length / 4)
    u.uPA.value = Array.from({ length: n }, (_, k) => new THREE.Vector3(info.affine[4 * k], info.affine[4 * k + 1], info.affine[4 * k + 2]))
    u.uPb.value = Array.from({ length: n }, (_, k) => info.affine[4 * k + 3])
  }
  u.uParam.value = values.slice()
}

export const GPU2D_VERTEX = /* glsl */ `
void main() {
  gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
}
`

/**
 * 計算エンジンの GLSL の前に付ける行: 値が決まる所の端（√・ln・累乗・逆三角関数など）・段（⌊ ⌋・場合分けなど）・極（割り算・tan）のある式なら、
 * 連続でない所のすぐそばの零点を探す（gWork の t ≥ 22）。ほかの式（多項式・sin・数で割るだけの式など）の GLSL は今までと同じ
 */
export function rimDefine(glsl: string): string {
  const calls = /\bgi_(?:sqrt|ln|log\w*|pow|asin|acos|acosh|atanh|floor|ceil|round|mod|sign|nanout|tan|cot|sec|csc)\(\w+[,)]/.test(glsl)
  const divided = [...glsl.matchAll(/gi_div\(\w+, (\w+)\);/g)].some((m) => !new RegExp(`Div ${m[1]} = Div\\(-?\\d`).test(glsl))
  // 端の値まで決まる関数だけなら 2（端でちょうど 0 になる解も探す。x ln x = 0 の x = 0 は、近づくと 0 になるが解ではない）
  const open = divided || /\bgi_(?:ln|log\w*|atanh|tan|cot|sec|csc|nanout)\(\w+[,)]/.test(glsl)
  const closed = !open && /\bgi_(?:sqrt|pow|asin|acos|acosh)\(\w+[,)]/.test(glsl)
  return `#define G_RIM ${closed ? 2 : calls || divided ? 1 : 0}\n`
}

/** 画素ごとの判定と塗り（計算エンジンの GLSL の後ろにつなぐ。tools/gpu-g4 の検査もこれを使う） */
export const GPU2D_FRAGMENT = /* glsl */ `
#ifndef G_RIM
#define G_RIM 0
#endif
uniform vec3 uColor;
uniform float uWidth;
uniform float uRatio;
uniform float uFill;
uniform vec2 uGridSpacing;
uniform vec3 uGridColor;
uniform float uGridStrength;
uniform float uGridWidth;
uniform vec2 uQ0;
uniform vec2 uC;
uniform vec2 uDx;
uniform vec2 uDy;
// 領域の外（外部）の塗り: 色 (x, y, z) と濃さ w（文書 11 の PT0。w = 0 なら塗らない。不等式の領域のときだけ使う）
uniform vec4 uOutside;
// ループの回数の上限。いつも 700（境目の線 8 本で、1 本に 66 回まで）だが、uniform にしておくと、GLSL を Direct3D に変換するときにループを展開しない
uniform int uIters;
// 画素の中心の平面の座標。四角形の上の補間（32 ビットで、表示範囲全体の大きさに比例した誤差が出る）ではなく、
// 画面の中央の画素からの差で求める（深く拡大しても、誤差は座標の値の大きさ × 2⁻²⁴ くらい）
vec2 vQ;

// 座標が spacing の整数倍の近くなら 1（surfaceMaterial.ts の gridLine と同じ）
float gGrid(float coord, float spacing) {
  if (spacing <= 0.0) return 0.0;
  float c = coord / spacing;
  float w = fwidth(c);
  if (w <= 1e-5 * max(abs(c), 1.0)) return 0.0;
  float d = abs(fract(c - 0.5) - 0.5) / w;
  float width = uGridWidth * uRatio;
  float hw = 0.5 * width;
  float line = (1.0 - smoothstep(hw - 0.5, hw + 0.5, d)) * min(width, 1.0);
  return mix(line, min(width * w, 1.0), smoothstep(0.2, 0.5, w));
}

// 点 q で、不等式を全部満たすか（skip と同じ番号の不等式は除く）。
// ループの回数を uniform（uIters）にして、展開させない（展開すると gF の中身が不等式の数だけ複製される）
// ベクトルの長さ。大きさをそろえてから求める（length は 2 乗するので、10⁻²⁰ 倍した式の勾配 × 画素の大きさ ≈ 10⁻²² が
// f32 で下にあふれて 0 になり、距離 |F| / |∇F| が ∞ になって画面全体を塗っていた。#169）
float gLen(vec2 v) {
  float m = max(abs(v.x), abs(v.y));
  return m > 0.0 ? m * length(v / m) : 0.0;
}

// 不等式 k が点 q で成り立つか。厳密な不等式（G < 0）は境目の上を含めない（x > 0, x ≤ 0 の x = 0 を塗らない。#139）。
// tol は境目からの近さの許し（線の上に寄せた点で調べるときの、寄せた誤差の分）
bool gHolds(int k, vec2 q, float tol) {
  float v = gF(G_EQ + k, q);
  return ((G_STRICT >> k) & 1) == 1 ? v < -tol : v <= tol;
}

bool gInside(vec2 q, int skip) {
  for (int k = 0; k < uIters; k++) {
    if (k >= G_CUTS) break;
    if (k == skip) continue;
    if (!gHolds(k, q, 0.0)) return false;
  }
  return true;
}

// 曲線の上の点 q（ニュートン法で 1 回寄せた点）で、ほかの不等式が成り立つか。許しは距離で画素の 10⁻³
bool gInsideOn(vec2 q, int skip, vec2 px) {
  for (int k = 0; k < uIters; k++) {
    if (k >= G_CUTS) break;
    if (k == skip) continue;
    vec4 g = gFD(G_EQ + k, q);
    if (!gHolds(k, q, 1e-3 * gLen(g.yz * px))) return false;
  }
  return true;
}

// 境目の線を引く次の不等式の番号（from 以上。無ければ −1）
int gNextLine(int from) {
  for (int k = 0; k < uIters; k++) {
    if (k >= G_CUTS) break;
    if (k >= from && ((G_LINES >> k) & 1) == 1) return k;
  }
  return -1;
}

// 曲線の判定で調べる矩形の番号 t: 0 は画素を線の太さの半分だけ広げた矩形 R、1〜4 は R を 2 × 2 に分けたもの、
// 5〜20 は 4 × 4 に分けたもの、21 は線の太さの内側の矩形（符号の変わらない零点を塗るか決める）、22〜30 は 3 × 3 に分けた矩形の中心の点
void gRect(int t, vec2 c, vec2 h, vec2 px, float hw, out vec2 lo, out vec2 hi) {
  if (t == 0) {
    lo = c - h;
    hi = c + h;
  } else if (t <= 20) {
    int n = t <= 4 ? 2 : 4;
    int i = t <= 4 ? t - 1 : t - 5;
    vec2 st = 2.0 * h / float(n);
    lo = c - h + st * vec2(float(i % n), float(i / n));
    hi = lo + st;
  } else if (t == 21) {
    vec2 a = px * max(hw - 0.5, 0.25);
    lo = c - a;
    hi = c + a;
  } else {
    int i = t - 22;
    lo = c - h + 2.0 / 3.0 * h * (vec2(float(i % 3), float(i / 3)) + 0.5);
    hi = lo;
  }
}

// 画素の矩形の上の区間 r で、不等式 G ≤ 0 が: 0 全部で成り立つ（上端が 0 以下で、矩形の全部で定義される）、
// 1 分からない（境目）、2 どこでも成り立たない（空・下端が正）。不等式が何本あっても、画素の判定は大きいほう（max）。
// 前は 2 つの bool（regOut・regAll）を「!(r.hi <= 0.0 && r.d >= 1) なら regAll = false」で下ろしていたが、Windows の Chrome
// （ANGLE の Direct3D 11 の HLSL のコンパイラ）がこれを誤って組み立て、regAll がいつも true になっていた（#368。OpenGL・SwiftShader は正しい）。
// 境目の画素が全部塗られ（なめらかにならない）、区間が分からない（全部の実数）画素はどこでも塗られた（「または」の領域が平面全体）
int gCutClass(Div r) {
  if (gi_none(r) || r.lo > 0.0) return 2;
  if (r.hi <= 0.0 && r.d >= 1) return 0;
  return 1;
}

// 区間演算（gFI）・二重数（gFD）を呼ぶ所を 1 か所ずつにした、画素ごとの判定。
// WebGL を Direct3D に変換するとき（Windows の Chrome など）は、関数を呼ぶ所ごとに中身を複製し、決まった回数のループも展開する。
// 区間演算は式の命令ごとに大きな下請けの関数を呼ぶので、呼ぶ所が多いとコンパイルに何秒もかかっていた。
// そこで、調べることを「仕事」の列にして、1 本のループの中で 1 回に 1 つずつ行う:
//   段 0（領域だけ）: 不等式 k ごとに、画素の矩形の上の区間（gCutClass。reg は全部の不等式の大きいほう: 0 全部満たす・1 境目・2 外）
//   段 1: 曲線（等式、または境目の線を引く不等式）ごとに、矩形 t の判定（無い・必ずある・分からない（連続）・分からない（連続でない））。
//         R で分からなければ 2 × 2、それでも分からなければ 4 × 4 に分け、最後まで分からなければ、連続なら描き、連続でなければ描かない。
//         描くと決まったら、二重数の勾配で F / |∇F| を画素単位の距離に直し、線の太さとの差でなめらかに塗る
void gWork(vec2 c, vec2 px, float hw, out float line, out int reg) {
  line = 0.0;
  reg = 0;
  vec2 h = px * (0.5 + hw);
#if G_EQ == 1
  int phase = 1;
  int k = 0;
#else
  int phase = 0;
  int k = 0;
#endif
  int t = 0;
  int sure = 0;
  int cont = 0;
  int broken = 0;
  // 曲線が必ずある矩形の中心（画素の中心で値が無いときに、不等式を調べる点）
  vec2 found = c;
#if G_RIM >= 1
  // 連続でない所のそばの零点を探すとき（t ≥ 22）は、変数を増やさないように、数える 3 つと found を使い回す:
  // sure・cont は 9 点のうち正・負の点のビット（値の無い点と 0 には付けない）、broken は選んだ隣どうしの列
  // （縦・横・値のある点と無い点。1 つ 8 ビット: 16 × 始めの点の番号 + 終わりの点の番号、無ければ 0）、
  // found は値の分かっている側の点、rimOut は反対側の点。rim は始めの値（符号つき）と、今の両側の大きさ（無ければ −1）
  vec2 rimOut = c;
  vec3 rim = vec3(0.0);
#endif
  for (int it = 0; it < uIters; it++) {
    if (phase == 2) break;
    int f;
    vec2 lo;
    vec2 hi;
    if (phase == 0) {
      f = G_EQ + k;
      lo = c - 0.5 * px;
      hi = c + 0.5 * px;
    } else {
      f = G_EQ == 1 ? 0 : k;
      gRect(t, c, h, px, hw, lo, hi);
#if G_RIM >= 1
      if (t == 31) {
        // 隣どうしの 2 点を決めて、片方の値を求める
        int a = broken / 16 % 16;
        int b = broken % 16;
        vec4 q = 2.0 / 3.0 * h.xyxy * (vec4(float(a % 3), float(a / 3), float(b % 3), float(b / 3)) + 0.5);
        found = c - h + q.xy;
        rimOut = c - h + q.zw;
        lo = found;
        hi = lo;
      } else if (t > 31) {
        lo = 0.5 * (found + rimOut);
        hi = lo;
      }
#endif
    }
    Div r = gFI(f, lo, hi);
    if (phase == 0) {
      reg = max(reg, gCutClass(r));
      k++;
      // 領域の外と分かったら、残りの不等式は調べない（境目の線は、線の太さの分だけ外にはみ出すので調べる）
      if (reg == 2 || k >= G_CUTS) {
        phase = 1;
        k = gNextLine(0);
        if (k < 0) phase = 2;
        t = 0;
      }
      continue;
    }
    // この曲線の結果: −1 まだ、0 描かない、1 距離で塗る、2 符号の変わらない零点として塗る、3 端へ詰めて見つけた零点（found）
    int done = -1;
#if G_RIM >= 1
    if (t >= 22) {
      // 点の上の区間。空か無限に広ければ、値が無い（NaN の比べ方は機械で違うので、値の gF では見分けない）
      bool has = !gi_none(r) && r.lo > -1e30 && r.hi < 1e30;
      float sg = !has ? 0.0 : r.lo > 0.0 ? 1.0 : r.hi < 0.0 ? -1.0 : 0.0;
      float size = max(abs(r.lo), abs(r.hi));
      bool last = false;
      if (t < 31) {
        int i = t - 22;
        // 下の点・左の点の符号のビット（左の端の点には、左の点が無い）
        int near = (i >= 3 ? 1 << (i - 3) : 0) | (i % 3 > 0 ? 1 << (i + 15) : 0);
        int pos = sure | (sure << 16);
        int neg = cont | (cont << 16);
        int other = near & (sg > 0.0 ? neg : sg < 0.0 ? pos : 0);
        if ((other & 65535) != 0) broken = (broken & ~255) | (17 * i - 3);
        if ((other >> 16) != 0) broken = (broken & ~65280) | ((17 * i - 1) << 8);
        int some = near & (pos | neg);
        // 値のある点から、値の無い点へ
        int edge = 0;
        if (sg != 0.0 && some != near) edge = (near & ~some) > 65535 ? 17 * i - 1 : 17 * i - 3;
        if (!has && some != 0) edge = some > 65535 ? 17 * i - 16 : 17 * i - 48;
        if (edge != 0) broken = (broken & 65535) | (edge << 16);
        if (sg > 0.0) sure |= 1 << i;
        if (sg < 0.0) cont |= 1 << i;
        last = t == 30;
      } else if (t == 31) {
        rim = vec3(sg * size, size, -1.0);
      } else {
        if (has && sg * rim.x > 0.0) {
          found = lo;
          rim.y = size;
        } else {
          rimOut = lo;
          if (has) rim.z = size;
        }
#if G_RIM == 2
        // 反対側に値が無いまま小さくなる: 端でちょうど 0 になるか（|x| − √y = x + y の y = 0）を、もう 12 回詰めて見る
        last = t == 54 || (t == 42 && !(rim.z < 0.0 && rim.y < 0.1 * abs(rim.x)));
        if (t == 54 && rim.z < 0.0 && rim.y < 2e-3 * abs(rim.x)) done = 3;
#else
        last = t == 42;
#endif
        // 両側の大きさが小さくなれば、本当の零点（極・跳びでは、どちらかが小さくならない。端まで符号が変わらなければ、反対側に値が無い）
        if (last && rim.z >= 0.0 && max(rim.y, rim.z) < 0.1 * abs(rim.x)) done = 3;
      }
      t++;
      if (last && done < 0) {
        // 次の組へ
        if (t > 31) broken = broken >> 8;
        if ((broken & 255) == 0) broken = broken >> 8;
        if ((broken & 255) == 0) broken = broken >> 8;
        t = 31;
        if (broken == 0) done = 0;
      }
      if (done < 0) continue;
    }
#endif
    // 矩形 t の判定: 0 無い、1 必ずある、2 分からない（連続）、3 分からない（連続でない）
    int cls;
    if (done >= 0 || gi_none(r) || !(r.lo <= 0.0 && 0.0 <= r.hi)) {
      cls = 0;
    } else if (r.d < 2) {
      cls = 3;
    } else {
      // 4 隅と中心の 5 点で、符号が逆の 2 点があるか
      bool pos = false;
      bool neg = false;
      for (int m = 0; m < uIters; m++) {
        if (m >= 5) break;
        vec2 p = m == 0 ? lo : m == 1 ? hi : m == 2 ? vec2(lo.x, hi.y) : m == 3 ? vec2(hi.x, lo.y) : 0.5 * (lo + hi);
        float v = gF(f, p);
        pos = pos || v > 0.0;
        neg = neg || v < 0.0;
      }
      cls = (pos && neg) ? 1 : 2;
      if (cls == 1) found = 0.5 * (lo + hi);
    }
    if (done >= 0) {
      // 端へ詰めた結果が出た
    } else if (t == 0) {
      if (cls == 0) done = 0;
      else if (cls == 1) done = 1;
      else { t = 1; sure = 0; cont = 0; broken = 0; }
    } else if (t <= 20) {
      if (cls == 1) sure++;
      else if (cls == 2) cont++;
      else if (cls == 3) broken++;
      if (t == 4 || t == 20) {
        if (sure > 0) done = 1;
        else if (cont + broken == 0) done = 0;
#if G_RIM >= 1
        // 連続でない所ばかりなら、4 × 4 に分ける代わりに零点を探す
        else if (t == 4 && cont == 0) { t = 22; sure = 0; cont = 0; broken = 0; }
#endif
        else if (t == 4) { t = 5; sure = 0; cont = 0; broken = 0; }
        else if (cont == 0) done = 0;
        else t = 21;
      } else {
        t++;
      }
    } else {
      done = cls == 0 ? 0 : 2;
    }
    if (done < 0) continue;
    float a = 0.0;
    if (done > 0) {
      // 1 次の近似の距離 |F| / |∇F|（画素単位）
      vec4 g = gFD(f, c);
      float len = gLen(g.yz * px);
      float dist = g.x == 0.0 ? 0.0 : abs(g.x) / len;
#if G_RIM >= 1
      if (done == 3) {
        // 画素の中心に値が無いこともあるので、見つけた点までの距離も使う
        float straight = length((found - c) / px);
        dist = dist < straight ? dist : straight;
      }
#endif
      if (done == 2) {
        // 符号の変わらない零点（(x² + y² − 4)² = 0 など）。F = u^k では |F| / |∇F| が本当の距離の 1/k になるので、距離では塗らない。
        // 線の太さの内側の矩形に零点がありうるとき（t = 21）に塗る。近似の距離は本当の距離以下なので、遠いと言える所は除く
        // 勾配がちょうど 0 なのに値が 0 でない所（⌊x⌋ + x/x など、区間が広く出すぎただけ）も、零点ではない
        a = (g.x != 0.0 && len == 0.0) || (dist < 1e30 && dist > hw + 0.5) ? 0.0 : 1.0;
      } else {
        a = !(dist < 1e30) ? 1.0 : 1.0 - smoothstep(hw - 0.5, hw + 0.5, dist);
      }
      // ほかの不等式で切る（等式なら全部の不等式、境目の線ならその不等式以外）。画素の中心でなく、線の上に寄せた点
      // q = c − F ∇F / |∇F|² で調べる（x ≤ 0 の線 x = 0 を、x > 0 の側の画素の中心で x > 0 が成り立つからと残さない）。
      // 画素の中心で値が無ければ（y = ln(1 + x) の x = −1 のすぐ左）、曲線のある矩形の中心で調べる。寄せた点が NaN のままだと、
      // Direct3D では不等式が成り立つことになり、0 ≤ x と書いた行にも x = −1 の線が出ていた（NaN かは dist < 1e30 で見る）
      if (a > 0.0 && G_CUTS > 0) {
        vec2 q = c;
        if (done == 3) {
          q = found;
        } else if (done == 1) {
          float n2 = dot(g.yz, g.yz);
          q = found;
          if (dist < 1e30 && n2 > 0.0 && n2 < 1e30) q = c - g.x * g.yz / n2;
        }
        if (!gInsideOn(q, G_EQ == 1 ? -1 : k, px)) a = 0.0;
      }
    }
    line = max(line, a);
#if G_EQ == 1
    phase = 2;
#else
    k = gNextLine(k + 1);
    if (k < 0) phase = 2;
    t = 0;
#endif
  }
}

void main() {
  vec2 o = gl_FragCoord.xy - uC;
  vQ = uQ0 + o.x * uDx + o.y * uDy;
  vec2 px = abs(uDx) + abs(uDy);
  float hw = 0.5 * uWidth * uRatio;
  float line;
  int reg;
  gWork(vQ, px, hw, line, reg);
  float fill = 0.0;
  // 外部の塗り（PT0）: 画素のうち領域の外の割合 × 濃さ。式が定義されない所も外
  float outside = 0.0;
#if G_EQ == 0
  if (reg != 2) {
    if (reg == 0) {
      fill = 1.0;
    } else {
      // 境目の画素: 2 × 2 の点で塗る割合
      for (int i = 0; i < uIters; i++) {
        if (i >= 4) break;
        vec2 d = (vec2(float(i & 1), float(i >> 1)) - 0.5) * 0.5 * px;
        if (gInside(vQ + d, -1)) fill += 0.25;
      }
    }
  }
  outside = (1.0 - fill) * uOutside.w;
  fill *= uFill;
#endif
  vec3 fillRgb = uColor;
  if (fill > 0.0) {
    // 格子線は、塗る割合の分だけ不透明にする（曲面の材質は線の上を不透明にしている）
    float gl = max(gGrid(vQ.x, uGridSpacing.x), gGrid(vQ.y, uGridSpacing.y));
    fillRgb = mix(uColor, uGridColor, gl * uGridStrength);
    fill = max(fill, gl * fill / max(uFill, 1e-3));
  }
  float alpha = line + (1.0 - line) * (fill + outside);
  if (alpha <= 0.0) discard;
  gl_FragColor = vec4((line * uColor + (1.0 - line) * (fill * fillRgb + outside * uOutside.xyz)) / alpha, alpha);
  #include <colorspace_fragment>
}
`

/** 材質を作る（GLSL のコンパイルは、最初に描くとき three.js が行う） */
export function gpu2dMaterial(info: Gpu2dInfo): THREE.ShaderMaterial {
  const uniforms: Gpu2dUniforms = {
    uColor: { value: new THREE.Color(1, 1, 1) },
    uWidth: { value: 3 },
    uRatio: { value: 1 },
    uFill: { value: 0.5 },
    uGridSpacing: { value: new THREE.Vector2() },
    uGridColor: { value: new THREE.Color() },
    uGridStrength: { value: 0.75 },
    uGridWidth: { value: 1 },
    uQ0: { value: new THREE.Vector2() },
    uC: { value: new THREE.Vector2() },
    uDx: { value: new THREE.Vector2(1, 0) },
    uDy: { value: new THREE.Vector2(0, 1) },
    uIters: { value: 700 },
    uPA: { value: [] },
    uPb: { value: [] },
    uParam: { value: [] },
    uPos: { value: 0 },
    uOutside: { value: new THREE.Vector4(0.5, 0.5, 0.5, 0) },
  }
  return new THREE.ShaderMaterial({
    uniforms,
    vertexShader: GPU2D_VERTEX,
    fragmentShader: `precision highp int;\n${rimDefine(info.glsl)}${info.glsl}\n${GPU2D_FRAGMENT}`,
    transparent: true,
    depthWrite: false,
    depthTest: false,
    side: THREE.DoubleSide,
  })
}

type QuadRect = { xmin: number; xmax: number; ymin: number; ymax: number }

/** 平面（縦の座標 0）の上の長方形 d の 1 枚の四角形 */
function gpu2dQuad(d: QuadRect): THREE.PlaneGeometry {
  // 中心が大きく幅が小さい長方形（文書 3 の K0）は、四角形を基準点に置き（placeQuad）、形はそこからの差で持つ。ふつうは基準点 0
  const geo = new THREE.PlaneGeometry(d.xmax - d.xmin, d.ymax - d.ymin)
  geo.translate((d.xmin + d.xmax) / 2 - axisOrigin(d.xmin, d.xmax), (d.ymin + d.ymax) / 2 - axisOrigin(d.ymin, d.ymax), 0)
  return geo
}

/** 四角形を、長方形 d の基準点に置く（文書 3 の K0。ふつうは 0 のまま） */
function placeQuad(mesh: THREE.Mesh, d: QuadRect) {
  const ax = axisOrigin(d.xmin, d.xmax)
  const ay = axisOrigin(d.ymin, d.ymax)
  if (ax !== 0 || ay !== 0 || mesh.position.x !== 0 || mesh.position.y !== 0) mesh.position.set(ax, ay, 0)
}

/**
 * 四角形を長方形 d に置き直す（材質・シェーダーはそのまま。画素から座標を出すので、絵は計算し直さなくても正しい）。
 * 2D で画面を動かして計算する範囲が変わったとき（文書 10 の VW2）
 */
export function setGpu2dRect(mesh: THREE.Mesh, d: QuadRect) {
  mesh.geometry.dispose()
  mesh.geometry = gpu2dQuad(d)
  placeQuad(mesh, d)
}

/** 表示範囲（2D で画面に合わせるときは計算する範囲）の平面（縦の座標 0）に、材質を貼った 1 枚の四角形を置く */
export function gpu2dMesh(mat: THREE.ShaderMaterial, d: QuadRect): THREE.Mesh {
  const m = new THREE.Mesh(gpu2dQuad(d), mat)
  placeQuad(m, d)
  m.raycast = () => {} // カーソルの下の点は、隠したメッシュの線で求める
  m.frustumCulled = false
  m.renderOrder = 2
  const vp = new THREE.Vector4()
  const ray = new THREE.Vector3()
  // カメラ位置を足す前に平面との交点を求める。絶対座標の差では深い拡大で画素幅がつぶれる。
  const onPlane = (cam: THREE.Camera, x: number, y: number): [number, number] => {
    ray.set(x, y, 0.5).applyMatrix4(cam.projectionMatrixInverse).transformDirection(cam.matrixWorld)
    const t = -cam.position.z / ray.z
    return [t * ray.x, t * ray.y]
  }
  m.onBeforeRender = (renderer, _scene, camera) => {
    const u = mat.uniforms as Gpu2dUniforms
    u.uRatio.value = renderer.getPixelRatio()
    renderer.getCurrentViewport(vp)
    const cx = vp.x + vp.z / 2
    const cy = vp.y + vp.w / 2
    const center = onPlane(camera, 0, 0)
    const right = onPlane(camera, 1, 0)
    const top = onPlane(camera, 0, 1)
    const e = m.matrixWorld.elements
    const p = m.position
    const q0 = [
      (camera.position.x - e[12] + center[0]) / e[0] + p.x,
      (camera.position.y - e[13] + center[1]) / e[5] + p.y,
    ]
    const w = Math.max(1, vp.z) / 2
    const h = Math.max(1, vp.w) / 2
    // 画像を塗る材質（脱出時間の予備の画像。fractalMaterial.ts の uQShift）は、画像の左下からの座標を f64 で引いてから渡す（文書 3 の K1。
    // 32 ビットの絶対の座標どうしを GPU で引くと、幅 10⁻¹⁰ の画像の位置がつぶれる）
    const sh = (u as { uQShift?: { value: [number, number] } }).uQShift?.value
    u.uQ0.value.set(q0[0] - (sh?.[0] ?? 0), q0[1] - (sh?.[1] ?? 0))
    u.uC.value.set(cx, cy)
    u.uDx.value.set((right[0] - center[0]) / w / e[0], (right[1] - center[1]) / w / e[5])
    u.uDy.value.set((top[0] - center[0]) / h / e[0], (top[1] - center[1]) / h / e[5])
  }
  return m
}
