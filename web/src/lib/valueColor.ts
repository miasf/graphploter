// 値の塗りの色（文書 10 の SL3・2.6）。値 → 0〜1（色の範囲で切る）→ 色の対応表、の GLSL と、同じ計算の JS を 1 か所に置く。
// メッシュの塗り（surfaceMaterial の値の色）・画素ごとの塗り（SL4）・ためた格子の塗り（SL5）が同じ GLSL を使い、
// 式の下の色の帯と、テスト（valueColor.test.ts。GLSL をそのまま計算して JS と比べる）が JS を使う。
// 色の対応表（viridis・turbo・式の色の明暗など）もここに置く（surfaceMaterial から移した。虹色は足さない: 文書 4 の D17）

import * as THREE from 'three'

/**
 * 色の対応表（GLSL）。t は 0〜1、base は式の色。返す色は線形の色空間（three.js の diffuseColor と同じ）。
 * viridis・turbo は多項式で近似したもの（matplotlib の viridis の近似と、Google の Turbo の近似）
 */
/** 選んだ配色（valueRamp.ts）の 256 色の表を読む */
export const RAMP_GLSL = /* glsl */ `
uniform highp sampler2D uRampTex;
vec3 cmapRamp(float t) {
  float x = t * 255.0;
  int k = int(min(floor(x), 254.0));
  return mix(texelFetch(uRampTex, ivec2(k, 0), 0).rgb, texelFetch(uRampTex, ivec2(k + 1, 0), 0).rgb, x - float(k));
}
`
export const COLORMAP_GLSL = /* glsl */ `
vec3 cmapViridis(float t) {
  const vec3 c0 = vec3(0.2777273272234177, 0.005407344544966578, 0.3340998053353061);
  const vec3 c1 = vec3(0.1050930431085774, 1.404613529898575, 1.384590162594685);
  const vec3 c2 = vec3(-0.3308618287255563, 0.214847559468213, 0.09509516302823659);
  const vec3 c3 = vec3(-4.634230498983486, -5.799100973351585, -19.33244095627987);
  const vec3 c4 = vec3(6.228269936347081, 14.17993336680509, 56.69055260068105);
  const vec3 c5 = vec3(4.776384997670288, -13.74514537774601, -65.35303263337234);
  const vec3 c6 = vec3(-5.435455855934631, 4.645852612178535, 26.3124352495832);
  return c0 + t * (c1 + t * (c2 + t * (c3 + t * (c4 + t * (c5 + t * c6)))));
}
vec3 cmapTurbo(float t) {
  const vec4 kr = vec4(0.13572138, 4.61539260, -42.66032258, 132.13108234);
  const vec4 kg = vec4(0.09140261, 2.19418839, 4.84296658, -14.18503333);
  const vec4 kb = vec4(0.10667330, 12.64194608, -60.58204836, 110.36276771);
  const vec2 kr2 = vec2(-152.94239396, 59.28637943);
  const vec2 kg2 = vec2(4.27729857, 2.82956604);
  const vec2 kb2 = vec2(-89.90310912, 27.34824973);
  vec4 v4 = vec4(1.0, t, t * t, t * t * t);
  vec2 v2 = v4.zw * v4.z;
  return vec3(dot(v4, kr) + dot(v2, kr2), dot(v4, kg) + dot(v2, kg2), dot(v4, kb) + dot(v2, kb2));
}
// 線形 sRGB ⇔ OKLab（Björn Ottosson）
vec3 linToOklab(vec3 c) {
  vec3 l = vec3(
    0.4122214708 * c.r + 0.5363325363 * c.g + 0.0514459929 * c.b,
    0.2119034982 * c.r + 0.6806995451 * c.g + 0.1073969566 * c.b,
    0.0883024619 * c.r + 0.2817188376 * c.g + 0.6299787005 * c.b);
  l = pow(max(l, 0.0), vec3(1.0 / 3.0));
  return vec3(
    0.2104542553 * l.x + 0.7936177850 * l.y - 0.0040720468 * l.z,
    1.9779984951 * l.x - 2.4285922050 * l.y + 0.4505937099 * l.z,
    0.0259040371 * l.x + 0.7827717662 * l.y - 0.8086757660 * l.z);
}
vec3 oklabToLin(vec3 c) {
  vec3 l = vec3(
    c.x + 0.3963377774 * c.y + 0.2158037573 * c.z,
    c.x - 0.1055613458 * c.y - 0.0638541728 * c.z,
    c.x - 0.0894841775 * c.y - 1.2914855480 * c.z);
  l = l * l * l;
  return vec3(
    4.0767416621 * l.x - 3.3077115913 * l.y + 0.2309699292 * l.z,
    -1.2684380046 * l.x + 2.6097574011 * l.y - 0.3413193965 * l.z,
    -0.0041960863 * l.x - 0.7034186147 * l.y + 1.7076147010 * l.z);
}
// 式の色の明暗: OKLab の明るさを 0.3〜0.94 で動かし、色相は式の色のまま。鮮やかさは式の色の明るさの所で最大（式の色そのもの）にし、
// 暗い側・明るい側へ向かって少し落とす（線形の色を混ぜると途中が灰色に寄ってくすむため）。表せない色は鮮やかさを下げて収める
vec3 cmapShade(float t, vec3 base) {
  vec3 lab = linToOklab(max(base, 0.0));
  float L0 = clamp(lab.x, 0.4, 0.85);
  float L = mix(0.3, 0.94, t);
  float k = L < L0 ? mix(0.7, 1.0, (L - 0.3) / (L0 - 0.3)) : mix(1.0, 0.35, (L - L0) / (0.94 - L0));
  vec3 c = oklabToLin(vec3(L, lab.yz * k));
  if (any(lessThan(c, vec3(-1e-4))) || any(greaterThan(c, vec3(1.0001)))) {
    float lo = 0.0, hi = k;
    for (int i = 0; i < 10; i++) {
      float m = 0.5 * (lo + hi);
      vec3 q = oklabToLin(vec3(L, lab.yz * m));
      if (any(lessThan(q, vec3(-1e-4))) || any(greaterThan(q, vec3(1.0001)))) hi = m; else lo = m;
    }
    c = oklabToLin(vec3(L, lab.yz * lo));
  }
  return clamp(c, 0.0, 1.0);
}
// 鮮やか（ベクトル場の大きさ）: 青 → 水色 → 緑 → 黄緑 → 橙 → 赤紫。どの色も彩度が高く、明るい背景・暗い背景のどちらでも見える
vec3 cmapVivid(float t) {
  const vec3 s0 = vec3(0.16, 0.28, 1.0);
  const vec3 s1 = vec3(0.0, 0.66, 1.0);
  const vec3 s2 = vec3(0.0, 0.84, 0.5);
  const vec3 s3 = vec3(0.62, 0.86, 0.0);
  const vec3 s4 = vec3(1.0, 0.55, 0.0);
  const vec3 s5 = vec3(1.0, 0.08, 0.38);
  float x = t * 5.0;
  if (x < 1.0) return mix(s0, s1, x);
  if (x < 2.0) return mix(s1, s2, x - 1.0);
  if (x < 3.0) return mix(s2, s3, x - 2.0);
  if (x < 4.0) return mix(s3, s4, x - 3.0);
  return mix(s4, s5, x - 4.0);
}
// 発散型（曲率の色分け。0 が真ん中）: 青 → 白に近い灰 → 赤（Moreland の cool-warm を 5 点で近似）
vec3 cmapDiverge(float t) {
  const vec3 s0 = vec3(0.230, 0.299, 0.754);
  const vec3 s1 = vec3(0.552, 0.690, 0.996);
  const vec3 s2 = vec3(0.865, 0.865, 0.865);
  const vec3 s3 = vec3(0.958, 0.604, 0.482);
  const vec3 s4 = vec3(0.706, 0.016, 0.150);
  float x = t * 4.0;
  if (x < 1.0) return mix(s0, s1, x);
  if (x < 2.0) return mix(s1, s2, x - 1.0);
  if (x < 3.0) return mix(s2, s3, x - 2.0);
  return mix(s3, s4, x - 3.0);
}
// 符号付きの値（積分の図: 被積分関数の値）: 深い藍 → 青 → 空色 → 白に近い生成り → 杏 → 朱 → 深い紅。
// 両端を暗く・真ん中を明るくして、正負と大きさが一目で分かるように（ColorBrewer の RdBu に近い色を、OKLab で明るさがなめらかになるよう調整）
vec3 cmapSigned(float t) {
  const vec3 s0 = vec3(0.106, 0.188, 0.420);
  const vec3 s1 = vec3(0.153, 0.416, 0.765);
  const vec3 s2 = vec3(0.502, 0.757, 0.937);
  const vec3 s3 = vec3(0.973, 0.965, 0.941);
  const vec3 s4 = vec3(0.984, 0.706, 0.478);
  const vec3 s5 = vec3(0.882, 0.322, 0.212);
  const vec3 s6 = vec3(0.533, 0.055, 0.149);
  float x = t * 6.0;
  if (x < 1.0) return mix(s0, s1, x);
  if (x < 2.0) return mix(s1, s2, x - 1.0);
  if (x < 3.0) return mix(s2, s3, x - 2.0);
  if (x < 4.0) return mix(s3, s4, x - 3.0);
  if (x < 5.0) return mix(s4, s5, x - 4.0);
  return mix(s5, s6, x - 5.0);
}
// 面に垂直な成分（ベクトル場の断面の矢印。文書 10 の SL8）: 奥（−）の青 → 灰 → 手前（+）の赤。
// 真ん中を中くらいの灰にして、0 に近い矢印も明るい背景・暗い背景のどちらでも見えるように
vec3 cmapFacing(float t) {
  const vec3 s0 = vec3(0.12, 0.30, 0.95);
  const vec3 s1 = vec3(0.38, 0.50, 0.86);
  const vec3 s2 = vec3(0.50, 0.50, 0.50);
  const vec3 s3 = vec3(0.86, 0.44, 0.36);
  const vec3 s4 = vec3(0.92, 0.10, 0.10);
  float x = t * 4.0;
  if (x < 1.0) return mix(s0, s1, x);
  if (x < 2.0) return mix(s1, s2, x - 1.0);
  if (x < 3.0) return mix(s2, s3, x - 2.0);
  return mix(s3, s4, x - 3.0);
}
${RAMP_GLSL}vec3 colormap(float t, float which, vec3 base) {
  t = clamp(t, 0.0, 1.0);
  if (which > 6.5) return cmapRamp(t);
  if (which > 5.5) return pow(cmapFacing(t), vec3(2.2));
  if (which > 4.5) return pow(cmapSigned(t), vec3(2.2));
  if (which > 3.5) return pow(cmapDiverge(t), vec3(2.2));
  if (which > 2.5) return pow(cmapVivid(t), vec3(2.2));
  if (which > 1.5) return cmapShade(t, base);
  vec3 srgb = clamp(which > 0.5 ? cmapTurbo(t) : cmapViridis(t), 0.0, 1.0);
  return pow(srgb, vec3(2.2));
}
`

/** COLORMAP_GLSL の cmapVivid の色の点（sRGB） */
const VIVID_STOPS = [
  [0.16, 0.28, 1.0],
  [0.0, 0.66, 1.0],
  [0.0, 0.84, 0.5],
  [0.62, 0.86, 0.0],
  [1.0, 0.55, 0.0],
  [1.0, 0.08, 0.38],
]

/** COLORMAP_GLSL の cmapDiverge の色の点（sRGB） */
const DIVERGE_STOPS = [
  [0.23, 0.299, 0.754],
  [0.552, 0.69, 0.996],
  [0.865, 0.865, 0.865],
  [0.958, 0.604, 0.482],
  [0.706, 0.016, 0.15],
]

/** COLORMAP_GLSL の cmapSigned の色の点（sRGB。積分の図の値の色。式の下の色の帯にも使う） */
export const SIGNED_STOPS = [
  [0.106, 0.188, 0.42],
  [0.153, 0.416, 0.765],
  [0.502, 0.757, 0.937],
  [0.973, 0.965, 0.941],
  [0.984, 0.706, 0.478],
  [0.882, 0.322, 0.212],
  [0.533, 0.055, 0.149],
]

/** COLORMAP_GLSL の cmapFacing の色の点（sRGB。面に垂直な成分: 奥の青 → 灰 → 手前の赤。SL8） */
export const FACING_STOPS = [
  [0.12, 0.3, 0.95],
  [0.38, 0.5, 0.86],
  [0.5, 0.5, 0.5],
  [0.86, 0.44, 0.36],
  [0.92, 0.1, 0.1],
]

/** 色の対応表の番号（シェーダーの uColormap） */
export const COLORMAP_INDEX = { viridis: 0, turbo: 1, shade: 2, vivid: 3, diverge: 4, signed: 5, facing: 6 } as const

export function colormapColor(t: number, which: keyof typeof COLORMAP_INDEX, base: THREE.Color, out: THREE.Color): THREE.Color {
  t = Math.min(1, Math.max(0, t))
  if (which === 'shade') return shadeColor(t, base, out)
  let r: number, g: number, b: number
  if (which === 'vivid' || which === 'diverge' || which === 'signed' || which === 'facing') {
    const stops = which === 'vivid' ? VIVID_STOPS : which === 'signed' ? SIGNED_STOPS : which === 'facing' ? FACING_STOPS : DIVERGE_STOPS
    const x = t * (stops.length - 1)
    const k = Math.min(stops.length - 2, Math.floor(x))
    const f = x - k
    ;[r, g, b] = [0, 1, 2].map((c) => stops[k][c] + (stops[k + 1][c] - stops[k][c]) * f)
  } else if (which === 'turbo') {
    const v4 = [1, t, t * t, t * t * t]
    const v2 = [v4[2] * v4[2], v4[3] * v4[2]]
    const dot4 = (k: number[]) => k[0] * v4[0] + k[1] * v4[1] + k[2] * v4[2] + k[3] * v4[3]
    r = dot4([0.13572138, 4.6153926, -42.66032258, 132.13108234]) + -152.94239396 * v2[0] + 59.28637943 * v2[1]
    g = dot4([0.09140261, 2.19418839, 4.84296658, -14.18503333]) + 4.27729857 * v2[0] + 2.82956604 * v2[1]
    b = dot4([0.1066733, 12.64194608, -60.58204836, 110.36276771]) + -89.90310912 * v2[0] + 27.34824973 * v2[1]
  } else {
    const c = [
      [0.2777273272234177, 0.005407344544966578, 0.3340998053353061],
      [0.1050930431085774, 1.404613529898575, 1.384590162594685],
      [-0.3308618287255563, 0.214847559468213, 0.09509516302823659],
      [-4.634230498983486, -5.799100973351585, -19.33244095627987],
      [6.228269936347081, 14.17993336680509, 56.69055260068105],
      [4.776384997670288, -13.74514537774601, -65.35303263337234],
      [-5.435455855934631, 4.645852612178535, 26.3124352495832],
    ]
    const ch = (k: number) => c.reduceRight((acc, row) => row[k] + t * acc, 0)
    ;[r, g, b] = [ch(0), ch(1), ch(2)]
  }
  const lin = (v: number) => Math.pow(Math.min(1, Math.max(0, v)), 2.2)
  return out.setRGB(lin(r), lin(g), lin(b))
}

function linToOklab(r: number, g: number, b: number): [number, number, number] {
  const l = Math.cbrt(Math.max(0, 0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b))
  const m = Math.cbrt(Math.max(0, 0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b))
  const s = Math.cbrt(Math.max(0, 0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b))
  return [
    0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
    1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
    0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
  ]
}
function oklabToLin(L: number, a: number, b: number): [number, number, number] {
  const l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3
  const m = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3
  const s = (L - 0.0894841775 * a - 1.291485548 * b) ** 3
  return [
    4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
    -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
    -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s,
  ]
}
const outOfGamut = (c: number[]) => c.some((v) => v < -1e-4 || v > 1.0001)

/** COLORMAP_GLSL の cmapShade と同じ（式の色の明暗。OKLab で明るさだけを動かし、色相と鮮やかさを保つ） */
function shadeColor(t: number, base: THREE.Color, out: THREE.Color): THREE.Color {
  const [L0raw, a, b] = linToOklab(base.r, base.g, base.b)
  const L0 = Math.min(0.85, Math.max(0.4, L0raw))
  const L = 0.3 + (0.94 - 0.3) * t
  const k = L < L0 ? 0.7 + 0.3 * ((L - 0.3) / (L0 - 0.3)) : 1 + (0.35 - 1) * ((L - L0) / (0.94 - L0))
  let c = oklabToLin(L, a * k, b * k)
  if (outOfGamut(c)) {
    let lo = 0
    let hi = k
    for (let i = 0; i < 10; i++) {
      const m = (lo + hi) / 2
      if (outOfGamut(oklabToLin(L, a * m, b * m))) hi = m
      else lo = m
    }
    c = oklabToLin(L, a * lo, b * lo)
  }
  const cl = (v: number) => Math.min(1, Math.max(0, v))
  return out.setRGB(cl(c[0]), cl(c[1]), cl(c[2]))
}

/**
 * 値の塗りの色（GLSL。COLORMAP_GLSL の後ろにつなぐ）: 値 v を色の範囲 range で 0〜1 にして（範囲の外は端の色。範囲が 1 点なら真ん中）、
 * 色の対応表 which（COLORMAP_INDEX）の色にする。base は式の色（式の色の明暗に使う）。返す色は線形の色空間
 */
export const VALUE_COLOR_GLSL = /* glsl */ `
vec3 valueColor(float v, vec2 range, float which, vec3 base) {
  float span = range.y - range.x;
  float t = span > 0.0 ? (v - range.x) / span : 0.5;
  return colormap(t, which, base);
}
`

export type ValueColormap = keyof typeof COLORMAP_INDEX

/** VALUE_COLOR_GLSL の valueColor と同じ色（JS 版）。base・返す色は線形の色空間の [r, g, b] */
export function valueColor(v: number, range: readonly [number, number], which: ValueColormap, base: readonly [number, number, number]): [number, number, number] {
  const span = range[1] - range[0]
  const t = span > 0 ? (v - range[0]) / span : 0.5
  const c = colormapColor(t, which, new THREE.Color(base[0], base[1], base[2]), new THREE.Color())
  return [c.r, c.g, c.b]
}

/**
 * 等値線の既定の間隔（D9）: 色の範囲をおよそ 10 本に分ける、1・2・5 × 10ⁿ の間隔。範囲が無い・幅 0 なら 0（引かない）
 */
export function levelStep(range: readonly [number, number] | null | undefined, lines = 10): number {
  if (!range) return 0
  const w = range[1] - range[0]
  if (!(w > 0) || !Number.isFinite(w)) return 0
  const raw = w / lines
  // 10 の負のべきは割り算で作る（10 ** -4 は V8 の版・OS によって 0.00009999999999999999 になり、
  // 間隔が 0.00019999999999999998 のような半端な数になる。GitHub の Linux・Node 22 で落ちていた）
  const e = Math.floor(Math.log10(raw))
  const k = (m: number) => (m < 1.5 ? 1 : m < 3.5 ? 2 : m < 7.5 ? 5 : 10)
  if (e >= 0) {
    const p = 10 ** e
    return k(raw / p) * p
  }
  const q = 10 ** -e
  return k(raw * q) / q
}

/** 手で書いた色の範囲（⚙ の最小・最大の欄。保存データ）として使えるか: 数 2 つで、最小 < 最大 */
export function validRange(r: unknown): [number, number] | undefined {
  if (!Array.isArray(r) || r.length !== 2) return undefined
  const [a, b] = r
  return typeof a === 'number' && typeof b === 'number' && Number.isFinite(a) && Number.isFinite(b) && a < b ? [a, b] : undefined
}

/** 色の帯（CSS の linear-gradient）: 色の対応表 which を n 点で並べたもの（式の色 base は CSS の色） */
export function valueGradient(which: ValueColormap, base: string, n = 16): string {
  const b = new THREE.Color(base)
  const out = new THREE.Color()
  const stops: string[] = []
  for (let k = 0; k < n; k++) {
    const t = k / (n - 1)
    colormapColor(t, which, b, out)
    stops.push(`#${out.getHexString(THREE.SRGBColorSpace)} ${(t * 100).toFixed(1)}%`)
  }
  return `linear-gradient(to right, ${stops.join(', ')})`
}
