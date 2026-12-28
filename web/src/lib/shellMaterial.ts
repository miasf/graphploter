// 値の格子を、切らずに中まで見せる材質（透かし）。値の色の帯の目盛りごとの面（等値面）を、正面は薄く・輪郭は濃い殻として手前から重ねる。
//   霧と違い、塗るのは目盛りの値の面だけなので、1 枚の色がその値を表す。箱の面で切れた所と、値のある所の縁は線・薄いガラスで示す。
//   殻の値は、見えている箱の中の値の分布から選ぶ（shellLevels。7 枚まで）。帯に印を出す。
//   使う値は霧・切り欠きと同じ（volumeMaterial.ts の VolumeUniforms）
import * as THREE from 'three'
import { COLORMAP_GLSL } from './surfaceMaterial.ts'
import { EYE_GLSL, VOLUME_VERTEX, type VolumeUniforms } from './volumeMaterial.ts'

const FRAGMENT = /* glsl */ `
precision highp float;
precision highp sampler3D;
uniform sampler3D uTex;
uniform float uUnit;
uniform float uEdgeUnit;
uniform float uGradient;
uniform float uEdge;
uniform float uComplex;
uniform vec3 uBoxMin;
uniform vec3 uBoxMax;
uniform vec3 uRayMin;
uniform vec3 uRayMax;
uniform vec2 uRange;
uniform float uColormap;
uniform vec3 uBase;
uniform vec4 uCut;
uniform float uCutOn;
uniform float uOpacity;
uniform float uN;
uniform float uShells[16];
uniform int uShellCount;
uniform vec2 uEmpty;
uniform float uShellPlaces[16];
uniform float uUneven;
varying vec3 vWorld;
${EYE_GLSL}
${COLORMAP_GLSL}

vec3 size;
float cell;

// 点 p の値の組（単位を戻したもの）。繰り返しの中で読むので、textureLod で読む（texture だと、Windows ではシェーダーの組み立てに何秒もかかる）
vec4 readTex(vec3 p) {
  vec4 t = textureLod(uTex, (p - uBoxMin) / size, 0.0);
  t.r *= uUnit;
  if (uGradient > 0.5) t.gba *= uUnit;
  else if (uComplex > 0.5) t.g *= uUnit;
  else if (uEdge > 0.5) { t.b *= uEdgeUnit; t.a *= uUnit; }
  return t;
}
// 値（x）と、縁までの距離（y。負なら値がある側）
vec2 field(vec3 p) {
  vec4 t = readTex(p);
  if (uGradient > 0.5) return vec2(t.r, -cell);
  if (uComplex > 0.5) { float m = length(t.rg); return vec2(m, m < 1e30 ? -cell : cell); }
  if (uEdge > 0.5) return vec2(t.a, t.b);
  return vec2(t.r / max(t.g, 1e-3), (0.5 - t.g) * cell);
}
// 値（k = (1, 0)）か縁までの距離（k = (0, 1)）の勾配の向き
vec3 slope(vec3 p, vec2 k) {
  float h = 0.75 * cell;
  vec3 g = vec3(0.0);
  for (int i = 0; i < 3; i++) {
    vec3 e = vec3(i == 0 ? h : 0.0, i == 1 ? h : 0.0, i == 2 ? h : 0.0);
    g += (e / h) * dot(field(p + e) - field(p - e), k);
  }
  float l = length(g);
  return l > 0.0 ? g / l : vec3(0.0);
}
vec3 argColor(vec2 z) {
  float hue = atan(z.y, z.x) / 6.28318530718;
  vec3 rgb = clamp(abs(mod(hue * 6.0 + vec3(0.0, 4.0, 2.0), 6.0) - 3.0) - 1.0, 0.0, 1.0);
  return mix(vec3(1.0), rgb, 0.85);
}
// 色の割合。殻の値が不等間隔のときは、殻ごとの場所の間を直線で（shellPlaces）
float place(float v) {
  vec2 a = vec2(uRange.x, 0.0);
  for (int i = 0; i < 16; i++) {
    vec2 b = i < uShellCount ? vec2(uShells[i], uShellPlaces[i]) : vec2(uRange.y, 1.0);
    if (i >= uShellCount || v <= b.x) return mix(a.y, b.y, b.x > a.x ? clamp((v - a.x) / (b.x - a.x), 0.0, 1.0) : 1.0);
    a = b;
  }
  return 1.0;
}
vec3 colorOf(float v, vec3 p) {
  if (uComplex > 0.5) return argColor(readTex(p).rg);
  if (uUneven > 0.5) return colormap(place(v), uColormap, uBase);
  float span = uRange.y - uRange.x;
  return colormap(span > 0.0 ? clamp((v - uRange.x) / span, 0.0, 1.0) : 0.5, uColormap, uBase);
}
vec4 acc = vec4(0.0);
void over(vec3 c, float a) {
  acc.rgb += (1.0 - acc.a) * a * c;
  acc.a += (1.0 - acc.a) * a;
}
// 1 枚の殻: 正面は薄く、横を向くほど濃い
void shell(vec3 c, vec3 n, vec3 dir, vec3 L, float face, float rim) {
  float f = n == vec3(0.0) ? 0.0 : 1.0 - abs(dot(n, dir));
  float a = mix(face, rim, smoothstep(0.35, 1.0, f));
  float lit = n == vec3(0.0) ? 1.0 : 0.82 + 0.18 * abs(dot(n, L));
  // 白に近い色（正負の配色の 0）も、縁では背景と見分けられるように少し暗くする
  c *= lit * (1.0 - 0.28 * smoothstep(0.55, 1.0, f));
  float glint = n == vec3(0.0) ? 0.0 : 0.35 * pow(max(abs(dot(n, normalize(L - dir))), 0.0), 60.0);
  over(mix(c, vec3(1.0), glint), min(1.0, a + 0.5 * glint));
}
// 色の範囲の外の所には置かない（端の色で塗ると、範囲の端の値に見える）。
// 殻の間の値を示す小さな粒（値のある所を囲む箱の、一番長い辺に DOTS 個）。視線の t〜u で当たる粒の位置（無ければ −1）と中心
const float DOTS = 11.0;
float gap;
float dotAt(vec3 dir, float t, float u, out vec3 c) {
  vec3 mid = 0.5 * (uRayMin + uRayMax);
  float half_ = 0.5 * (t + u);
  vec3 p = eye + dir * half_;
  c = mid + gap * floor((p - mid) / gap + 0.5);
  vec3 o = p - c;
  float b = dot(o, dir);
  float r = 0.085 * gap;
  float h = r * r - dot(o, o) + b * b;
  float s = h > 0.0 ? half_ - b - sqrt(h) : -1.0;
  return s > t && s <= u ? s : -1.0;
}
// 値 v を挟む殻の番号（v 以下の殻の数）
int under(float v) {
  int k = 0;
  for (int i = 0; i < 16; i++) { if (i >= uShellCount || !(uShells[i] <= v)) break; k++; }
  return k;
}
// 箱の面で切れた殻の切り口の線（いちばん近い殻まで、何画素か）
float line(float v, float fw) {
  float d = 1e30;
  float gap = 1e30;
  for (int i = 0; i < 16; i++) {
    if (i >= uShellCount) break;
    d = min(d, abs(v - uShells[i]));
    if (i > 0 && v >= uShells[i - 1] && v <= uShells[i]) gap = uShells[i] - uShells[i - 1];
  }
  fw = max(fw, 1e-30);
  return (1.0 - smoothstep(0.6, 1.5, d / fw)) * (1.0 - smoothstep(0.2, 0.45, fw / gap));
}

void main() {
  size = uBoxMax - uBoxMin;
  cell = max(max(size.x, size.y), size.z) / (uN - 1.0);
  vec3 dir = lookFrom(vWorld, uRayMin, uRayMax);
  vec3 inv = 1.0 / dir;
  vec3 t0 = (uRayMin - eye) * inv;
  vec3 t1 = (uRayMax - eye) * inv;
  vec3 tlo = min(t0, t1);
  vec3 thi = max(t0, t1);
  float tn = max(max(max(tlo.x, tlo.y), tlo.z), 0.0);
  float tf = min(min(thi.x, thi.y), thi.z);
  if (uCutOn > 0.5) {
    float dn = dot(uCut.xyz, dir);
    float d0 = dot(uCut.xyz, eye) + uCut.w;
    if (abs(dn) < 1e-9) { if (d0 < 0.0) tf = tn - 1.0; }
    else if (dn > 0.0) tn = max(tn, -d0 / dn);
    else tf = min(tf, -d0 / dn);
  }
  // 箱の手前と奥の面での値（隣の画素との差は、分かれる前に取る）
  vec2 f0 = field(eye + dir * tn);
  vec2 f1 = field(eye + dir * tf);
  float w0 = fwidth(f0.x);
  float w1 = fwidth(f1.x);
  if (tf <= tn) discard;
  vec3 L = normalize(-dir + 0.55 * viewUp() + 0.35 * viewRight());

  float ink0 = f0.y < 0.0 ? 0.8 * line(f0.x, w0) : 0.0;
  float ink1 = f1.y < 0.0 ? 0.55 * line(f1.x, w1) : 0.0;
  vec3 span = uRayMax - uRayMin;
  gap = max(max(span.x, span.y), span.z) / DOTS;
  float dt = max((tf - tn) / 420.0, 0.5 * cell);
  vec2 was = f0;
  float t = tn;
  int k0 = -1;
  // 1 回に、次の出来事（手前の面の線・縁・殻・粒・奥の面の線）まで進んで 1 度だけ塗る。
  // 塗る所を 1 か所にまとめる: 何か所にも書くと、Windows（HLSL への書き換え）でシェーダーの組み立てに十何秒もかかる
  for (int i = 0; i < 560; i++) {
    if (acc.a > 0.97) break;
    bool last = i > 0 && t >= tf;
    // 0: 何も無い 1: 縁 2: 殻 3: 粒 4: 線
    int ev = 0;
    float at = t;
    float level = 0.0;
    float ink = 0.0;
    vec3 p = vec3(0.0);
    if (i == 0 || last) {
      ink = last ? ink1 : ink0;
      level = last ? f1.x : f0.x;
      ev = ink > 0.0 ? 4 : 0;
    } else {
      float u = min(t + dt, tf);
      vec2 now = field(eye + dir * u);
      if (k0 < 0 && was.y < 0.0) k0 = under(was.x);
      bool from = was.y < 0.0;
      float up = 1.0;
      if (from != (now.y < 0.0)) ev = 1;
      else if (from && k0 < uShellCount && now.x >= uShells[min(k0, 15)]) { ev = 2; level = uShells[min(k0, 15)]; }
      else if (from && k0 > 0 && now.x < uShells[max(k0 - 1, 0)]) { ev = 2; level = uShells[max(k0 - 1, 0)]; up = -1.0; }
      at = u;
      if (ev > 0) {
        float a = t;
        for (int h = 0; h < 7; h++) {
          float m = 0.5 * (a + at);
          vec2 f = field(eye + dir * m);
          if (ev == 1 ? (f.y < 0.0) == from : (f.x - level) * up < 0.0) a = m; else at = m;
        }
      }
      vec3 c;
      float s = dotAt(dir, t, at, c);
      if (s > 0.0) { ev = 3; at = s; p = c; }
      else if (ev == 1) k0 = -1;
      else if (ev == 2) k0 += up > 0.0 ? 1 : -1;
      was = now;
    }
    if (ev > 0) {
      vec3 q = eye + dir * at;
      if (ev != 3) p = q;
      vec2 f = field(p);
      if (ev == 1 || ev == 3) level = f.x;
      vec3 color = colorOf(level, p);
      if (ev == 4) over(0.72 * color, ink);
      else if (ev == 3) { if (f.y < 0.0 && f.x >= uRange.x && f.x <= uRange.y && !(abs(f.x - uEmpty.x) <= uEmpty.y)) over(color * (0.72 + 0.28 * max(dot(normalize(q - p), L), 0.0)), 0.9); }
      else shell(color, slope(p, ev == 1 ? vec2(0.0, 1.0) : vec2(1.0, 0.0)), dir, L, ev == 1 ? 0.045 : 0.12, ev == 1 ? 0.42 : 0.8);
      if (i > 0) was = field(q);
    }
    if (last) break;
    t = at;
  }
  if (acc.a < 0.004) discard;
  gl_FragColor = vec4(acc.rgb / acc.a, acc.a * uOpacity);
  #include <colorspace_fragment>
}
`

/** 殻の枚数の上限（段の色のときは段の境の数。uShells の長さ） */
export const MAX_SHELLS = 16
const WANT = 6
/** 等間隔のときの上限（−3 〜 3 のような、0 をはさむ範囲で 7 枚になる） */
const EVEN = 7

/** range に EVEN 枚まで入る、level の 1・2・5・10…倍の値 */
function even(range: readonly [number, number], level: number, band: number): number[] {
  const span = range[1] - range[0]
  if (!(span > 0) || !(level > 0 || band > 0)) return []
  const list = (step: number) => {
    const [a, b] = [Math.ceil(range[0] / step - 1e-9), Math.floor(range[1] / step + 1e-9)]
    return b - a > 200 ? null : Array.from({ length: b - a + 1 }, (_, k) => Number(((a + k) * step).toPrecision(12)))
  }
  if (band > 0) return (list(band) ?? []).slice(0, MAX_SHELLS)
  for (let p = 1; p < 1e9; p *= 10) for (const k of [1, 2, 5]) {
    const got = list(level * k * p)
    if (got && got.length <= EVEN) return got
  }
  return []
}
/** 値の組（小さい順）を殻で区切ったときの、殻の枚数（値の幅の中にあるもの）と、いちばん広い区切りの割合 */
function spread(sorted: Float32Array, levels: readonly number[]): { count: number; widest: number } {
  const n = sorted.length
  let [was, at, widest, count] = [0, 0, 0, 0]
  for (const v of levels) {
    while (at < n && sorted[at] < v) at++
    if (at > 0 && at < n) count++
    widest = Math.max(widest, (at - was) / n)
    was = at
  }
  return { count, widest: Math.max(widest, (n - was) / n) }
}
/** 桁数を digits にした、きりの良い値（1 桁なら 1・2・5 × 10ᵏ） */
function nice(v: number, digits: number): number {
  if (v === 0 || digits > 1) return Number(v.toPrecision(Math.max(1, digits)))
  const p = 10 ** Math.floor(Math.log10(Math.abs(v)))
  const m = Math.abs(v) / p
  return Number((Math.sign(v) * p * (m < 1.5 ? 1 : m < 3.5 ? 2 : m < 7.5 ? 5 : 10)).toPrecision(3))
}

/**
 * ほとんどの所で値が同じ（差が range の幅の 1000 分の 1 まで）なら、その値と、同じと見る幅。
 * 狭い所にだけ山がある式（e^{−r²} など）のまわりの空間で、ここには殻も粒も置かない
 */
export function emptyLevel(sorted: Float32Array, range: readonly [number, number]): { base: number; tol: number } | null {
  if (sorted.length === 0) return null
  const base = sorted[sorted.length >> 1]
  const tol = 1e-3 * Math.max(range[1] - range[0], 0)
  let same = 0
  for (const v of sorted) if (Math.abs(v - base) <= tol) same++
  return tol > 0 && same < sorted.length && 2 * same >= sorted.length ? { base, tol } : null
}
/** まわりの値 base からの山・谷を、中心までの距離がほぼ等しい間隔になるように分ける値（遠い順の rank の 3 乗根で割る） */
function around(sorted: Float32Array, base: number, tol: number): number[] {
  const up = Array.from(sorted).filter((v) => v > base + tol).reverse()
  const down = Array.from(sorted).filter((v) => v < base - tol)
  const all = up.length + down.length
  const sides = [up, down].filter((s) => s.length >= 0.1 * all)
  const want = sides.length > 1 ? WANT / 2 : WANT
  return sides.flatMap((s) => Array.from({ length: want }, (_, k) => s[Math.min(s.length - 1, Math.floor(s.length * ((k + 0.5) / want) ** 3))]))
}

/**
 * 殻の値（小さい順）。sorted は、今見えている箱の中の値を小さい順に並べたもの（抜き出し）。
 * 1. 色の範囲を等間隔に区切った、きりの良い値。殻が 3 枚以上出て、どの区切りも空間の 6 割までなら、これ
 * 2. 見えている値の幅を等間隔に区切った値（拡大して、色の範囲の一部しか見えていないとき）
 * 3. 空間をほぼ等分する、きりの良い値（1/r² のように、値がほとんどの所で小さい式）
 * 狭い所にだけ山・谷がある式は、値の変わらない空間を除き、山の中を中心までの距離でほぼ等分する値
 * kept（前の殻）がまだ足りていれば、それを使う（スライダーを動かす間に、殻の値が飛び移らない）
 */
export function shellLevels(sorted: Float32Array, range: readonly [number, number], level: number, band: number, kept?: readonly number[]): number[] {
  if (band > 0) return even(range, level, band)
  // 色の範囲の外の値（両端の 1 % ほど）は数えない。範囲を手で書いて、見えている値がほとんど外なら、全部で
  const inside = sorted.filter((v) => v >= range[0] && v <= range[1])
  const whole = inside.length >= 0.05 * sorted.length ? inside : sorted
  const empty = emptyLevel(whole, range)
  const lump = empty && whole.filter((v) => Math.abs(v - empty.base) > empty.tol)
  const lone = empty && lump && lump.length >= 12
  const seen = lone ? lump : whole
  if (seen.length === 0 || !(seen[seen.length - 1] > seen[0])) return []
  const enough = (l: readonly number[], widest: number) => {
    const s = spread(seen, l)
    return s.count >= 3 && s.widest <= widest
  }
  if (kept && enough(kept, 0.75)) return [...kept]
  // 空間のほとんどを占める値の殻は置かない（まわりの空間・箱の面が、全部その殻になる）
  const off = (v: number) => !empty || Math.abs(v - empty.base) > empty.tol
  const first = even(range, level, 0).filter(off)
  if (enough(first, 0.6)) return first
  const own: [number, number] = [seen[0], seen[seen.length - 1]]
  const second = even(own, 10 ** Math.floor(Math.log10((own[1] - own[0]) / 50)), 0).filter((v) => v > own[0] && v < own[1] && off(v))
  if (enough(second, 0.6)) return second
  const at = lone ? around(seen, empty.base, empty.tol) : Array.from({ length: WANT }, (_, k) => seen[Math.min(seen.length - 1, Math.floor(((k + 0.5) / WANT) * seen.length))])
  // 0 をまたぐ値なら、0 の面をいつも入れる
  if (!lone && own[0] < 0 && own[1] > 0) at[at.reduce((b, v, k) => (Math.abs(v) < Math.abs(at[b]) ? k : b), 0)] = 0
  for (let digits = 1; digits <= 6; digits++) {
    const got = [...new Set(at.map((v) => nice(v, digits)))].filter((v) => v > own[0] && v < own[1] && off(v)).sort((a, b) => a - b)
    if (got.length >= 4 || digits === 6) return got
  }
  return []
}

/**
 * 殻の値が不等間隔のときの、殻ごとの色の場所（0〜1）。等間隔に置くので、値が偏った式でも、どの殻も色で見分けられる。
 * 0 の殻があれば、0 の場所は範囲の中のまま（正負の配色の真ん中がずれない）。等間隔・範囲の外の殻があるときは null（ふつうの直線の目盛り）
 */
export function shellPlaces(levels: readonly number[], range: readonly [number, number]): number[] | null {
  const n = levels.length
  if (n < 2 || !(levels[0] > range[0]) || !(levels[n - 1] < range[1])) return null
  const gaps = levels.slice(1).map((v, k) => v - levels[k])
  if (Math.max(...gaps) < 1.01 * Math.min(...gaps)) return null
  const zero = levels.indexOf(0)
  if (zero < 0) return levels.map((_, k) => (k + 1) / (n + 1))
  const mid = -range[0] / (range[1] - range[0])
  return levels.map((_, k) => (k <= zero ? (mid * (k + 1)) / (zero + 1) : mid + ((1 - mid) * (k - zero)) / (n - zero)))
}

export function createShellMaterial(u: VolumeUniforms): THREE.ShaderMaterial {
  return new THREE.ShaderMaterial({
    uniforms: u as unknown as Record<string, THREE.IUniform>,
    vertexShader: VOLUME_VERTEX,
    fragmentShader: FRAGMENT,
    side: THREE.FrontSide,
    transparent: true,
    depthWrite: false,
  })
}
