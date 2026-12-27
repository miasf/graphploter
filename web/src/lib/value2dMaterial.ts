/**
 * 2D の値の塗り（3 変数の関数・w = f(x, y, z) の値・陰関数の F の値・3 重積分の図）を、メッシュを作らずに画素ごとに塗る材質
 * （文書 10 の SL4。道 1）。
 *
 * 計算エンジン（core/src/gpu2d.rs の value_scene）が作った GLSL の gFD（値と勾配）・gFI（区間）を呼ぶ。関数 0 が塗る値 v、
 * その後が領域の不等式 G_k ≤ 0（3 重積分の図。その中だけ塗る）。画素の座標の出し方（uQ0・uC・uDx・uDy）と四角形は
 * gpu2dMaterial.ts と同じ（gpu2dMesh をそのまま使う）。断面の位置 c は uniform の uPos（GLSL は c によらない。位置を動かしても作り直さない）。
 *
 * - 色: v を valueColor（valueColor.ts。メッシュの塗り・格子の塗りと同じ GLSL）。v が NaN の画素は塗らない
 * - 画素の中の平均: 画素の矩形の区間（gFI）の幅が、色の違いとして見える大きさ（色の範囲の 1/50）を超えたら 2 × 2 の 4 点の色の平均。
 *   値が画素の中で折り返す所（1 画素の変化 |∇v · 画素| が区間の幅より大きい。段差・剰余・細かい波）と、幅が色の範囲の 1/4 を超える所は、
 *   画素ごとにずらした 32 点の色を、中心に重みのある平均（標準偏差 0.5 画素の正規分布）にする。規則正しい点や、画素の四角い平均だと、
 *   画素と同じくらいの細かさの縞から、本当は無い輪や縞が浮き出て、拡大縮小で点滅する
 * - 等値線: 二重数の勾配で、いちばん近い段までの距離を画素で出し（|v − 段| / |∇v · 画素|）、線の太さとの差でなめらかに塗る。
 *   fwidth より正確で、急な所でも太さがそろう。線どうしが 5.5 画素より近づいたら薄くし、2.8 画素で消す（一様に塗ると値の色が見えなくなり、
 *   残すと拡大縮小で模様が点滅する）
 * - 領域の縁: 不等式ごとに、境目までの距離（G / |∇G · 画素|）で塗る割合を決める（格子の階段が出ない）
 * - 色の段（文書 12 の IV2）・x・y の格子線も、メッシュの塗り（surfaceMaterial）と同じ見た目
 *
 * 区間演算（gFI）と二重数（gFD）を呼ぶ所は 1 か所ずつ（gpu2dMaterial.ts の説明。Windows の Chrome で、呼ぶ所ごとに中身が複製される）
 */
import * as THREE from 'three'
import { GPU2D_VERTEX, type Gpu2dInfo } from './gpu2dMaterial.ts'
import { RAMP, rampTexture, zeroed, type ValueColors } from './valueRamp.ts'
import { COLORMAP_GLSL, COLORMAP_INDEX, VALUE_COLOR_GLSL, levelStep, validRange, type ValueColormap } from './valueColor.ts'
import { bandStep } from './bands.ts'

/** 色の対応表の代わりに、式の色の濃淡で塗る印（uColormap。surfaceMaterial の uHeat の塗り方と同じ） */
export const HEAT_SHADE = -1

export interface Value2dUniforms {
  [k: string]: THREE.IUniform
  /** 色の範囲（設定の箱の全体で決めたもの・⚙ で手で書いたもの） */
  uRange: { value: THREE.Vector2 }
  /** 色の対応表（COLORMAP_INDEX） */
  uColormap: { value: number }
  uRampTex: { value: THREE.Texture | null }
  /** 式の色（線形。式の色の明暗に使う） */
  uBase: { value: THREE.Color }
  /** 等値線の間隔（0 なら引かない） */
  uLevel: { value: number }
  /** 色の段の幅（0 なら段なし） */
  uBandStep: { value: number }
  /** x・y の格子線の間隔（0 なら引かない）・線の色・濃さ・太さ（CSS の画素） */
  uGridSpacing: { value: THREE.Vector2 }
  uGridColor: { value: THREE.Color }
  uGridStrength: { value: number }
  uGridWidth: { value: number }
  uRatio: { value: number }
  /** 塗りの不透明度 */
  uFill: { value: number }
  uQ0: { value: THREE.Vector2 }
  uC: { value: THREE.Vector2 }
  uDx: { value: THREE.Vector2 }
  uDy: { value: THREE.Vector2 }
  uIters: { value: number }
  uPA: { value: THREE.Vector3[] }
  uPb: { value: number[] }
  uParam: { value: number[] }
  /** 断面の位置 c（投影でも値の塗りは断面の値。文書 10 の 2.4） */
  uPos: { value: number }
}

/**
 * 線の濃さを決める GLSL（材質と value2dMaterial.test.ts が同じものを使う）。
 * vLine(v, g, step): 値 v・1 画素あたりの値の変化 g のとき、間隔 step の等値線が画素を覆う濃さ（0〜1）。太さは uGridWidth × uRatio 画素
 * vBand(v, g, step, range): 色の段の境の線の濃さ（surfaceMaterial の gBand と同じ見た目。範囲の外は引かない）
 */
export const VALUE2D_LINES_GLSL = /* glsl */ `
uniform float uGridWidth;
uniform float uRatio;
float vLine(float v, float g, float step) {
  if (!(step > 0.0) || !(g > 0.0) || !(g < 1e30) || !(abs(v) < 1e30)) return 0.0;
  float w = g / step;
  float d = abs(v - step * floor(v / step + 0.5)) / g;
  float width = uGridWidth * uRatio;
  float hw = 0.5 * width;
  float line = (1.0 - smoothstep(hw - 0.5, hw + 0.5, d)) * min(width, 1.0);
  return line * (1.0 - smoothstep(0.18, 0.36, w));
}
float vBand(float v, float g, float step, vec2 range) {
  if (!(step > 0.0) || !(abs(v) < 1e30)) return 0.0;
  float bw = max(g / step, 1e-6);
  float bd = abs(v - step * floor(v / step + 0.5)) / step / bw;
  float line = (1.0 - smoothstep(0.35, 1.25, bd)) * (1.0 - smoothstep(0.15, 0.5, bw));
  float m = 1e-3 * step;
  return v >= min(range.x, range.y) - m && v <= max(range.x, range.y) + m ? line : 0.0;
}
`

/** 画素ごとの判定と塗り（計算エンジンの GLSL・色の対応表・VALUE2D_LINES_GLSL の後ろにつなぐ。tools/gpu-sl4 の検査もこれを使う） */
export const VALUE2D_FRAGMENT = /* glsl */ `
uniform vec2 uRange;
uniform float uColormap;
uniform vec3 uBase;
uniform float uLevel;
uniform float uBandStep;
uniform vec2 uGridSpacing;
uniform vec3 uGridColor;
uniform float uGridStrength;
uniform float uFill;
uniform vec2 uQ0;
uniform vec2 uC;
uniform vec2 uDx;
uniform vec2 uDy;
uniform int uIters;
vec2 vQ;

float gLen(vec2 v) {
  float m = max(abs(v.x), abs(v.y));
  return m > 0.0 ? m * length(v / m) : 0.0;
}

// 画素ごとのずれ（0〜1 の 2 つの数。時間によらない）
vec2 vHash(vec2 p) {
  vec3 q = fract(vec3(p.xyx) * vec3(0.1031, 0.1030, 0.0973));
  q += dot(q, q.yzx + 33.33);
  return fract((q.xx + q.yz) * q.zy);
}

// 値 v の色（色の段があれば、段の真ん中の値の色）
vec3 vColor(float v) {
  if (uBandStep > 0.0) v = (floor(v / uBandStep) + 0.5) * uBandStep;
  if (uColormap < -0.5) {
    float span = uRange.y - uRange.x;
    return mix(uBase * 0.25, mix(uBase, vec3(1.0), 0.75), span > 0.0 ? clamp((v - uRange.x) / span, 0.0, 1.0) : 0.5);
  }
  return valueColor(v, uRange, uColormap, uBase);
}

// x・y の格子線（座標 coord、1 画素で座標が step 変わる）
float vGrid(float coord, float spacing, float step) {
  if (!(spacing > 0.0) || !(step > 0.0)) return 0.0;
  return vLine(coord, step, spacing);
}

void main() {
  vec2 o = gl_FragCoord.xy - uC;
  vQ = uQ0 + o.x * uDx + o.y * uDy;
  vec2 px = abs(uDx) + abs(uDy);
  // 仕事の列（gFD を呼ぶ所を 1 か所にする）: 0〜G_CUTS − 1 は領域の不等式、G_CUTS は画素の中心の値、その後は 2 × 2 の点の値（要るときだけ）
  float cover = 1.0;
  vec4 dv = vec4(0.0);
  vec3 acc = vec3(0.0);
  float n = 0.0;
  // 画素の矩形の上で値の色が変わる所は、何点かの色の平均にする（縮小したときのちらつき。点の数はループの中で決める）。
  // gFI はループの外で呼ぶ（ループの中の分岐で呼ぶと、Windows の Chrome（Direct3D）のコンパイルが何倍も遅くなる:
  // 三角関数の多い式で 14 秒 → 2 秒。座標面の断面（SL12）の写像の区間が加わると 17 秒 → 3 秒）
  float span = abs(uRange.y - uRange.x);
  Div r = gFI(0, vQ - 0.5 * px, vQ + 0.5 * px);
  float wide = r.hi - r.lo;
  int subs = span > 0.0 && !(wide <= 0.02 * span) ? 4 : 0;
  vec2 shift = vHash(gl_FragCoord.xy);
  for (int it = 0; it < uIters; it++) {
    int f = 0;
    vec2 p = vQ;
    if (it < G_CUTS) {
      f = G_EQ + it;
    } else if (it > G_CUTS) {
      int i = it - G_CUTS - 1;
      if (i >= subs) break;
      // 4 点は 2 × 2。16 点は、かたよりの少ない点の列（黄金比の 2 次元版）を画素ごとにずらしたもの
      vec2 at = (vec2(float(i & 1), float(i >> 1)) - 0.5) * 0.5;
      if (subs == 32) {
        vec2 u = fract(shift + float(i) * vec2(0.7548777, 0.5698403));
        at = 0.5 * sqrt(-2.0 * log(1.0 - 0.999 * u.x)) * vec2(cos(6.2831853 * u.y), sin(6.2831853 * u.y));
      }
      p = vQ + at * px;
    }
    vec4 d = gFD(f, p);
    if (it < G_CUTS) {
      // 領域の縁: 境目 G = 0 までの距離（画素。外が正）で塗る割合
      if (!(d.x == d.x)) {
        cover = 0.0;
        break;
      }
      float len = gLen(d.yz * px);
      float s = len > 0.0 && len < 1e30 ? d.x / len : (d.x <= 0.0 ? -1e30 : 1e30);
      cover = min(cover, clamp(0.5 - s, 0.0, 1.0));
      if (cover <= 0.0) break;
    } else if (it == G_CUTS) {
      dv = d;
      if (!(d.x == d.x) || !(abs(d.x) < 3.0e38)) {
        cover = 0.0;
        break;
      }
      if (subs > 0 && (!(wide <= 0.25 * span) || gLen(d.yz * px) > wide)) subs = 32;
    } else if (d.x == d.x && abs(d.x) < 3.0e38) {
      acc += vColor(d.x);
      n += 1.0;
    }
  }
  vec3 col = n > 0.0 ? acc / n : vColor(dv.x);
  // 画素の中で必ず折り返す所に残る粒は、2 × 2 画素の平均でならす（隣の画素も同じときだけ。画面の微分は分岐の外で取る）
  float many = subs == 32 && cover > 0.0 && gLen(dv.yz * px) > 2.0 * wide ? 1.0 : 0.0;
  vec2 odd = mod(floor(gl_FragCoord.xy), 2.0);
  vec2 side = (0.5 - odd) * vec2(sign(dFdx(odd.x)), sign(dFdy(odd.y)));
  vec3 near = side.x * dFdx(col) + side.y * dFdy(col);
  if (many > 0.5 && fwidth(many) == 0.0) col = clamp(col + near, 0.0, 1.0);
  if (cover <= 0.0) discard;
  // 1 画素で値がどれだけ変わるか（勾配の向きに）
  float g = gLen(dv.yz * px);
  // 1 画素の変化 g（二重数）が、画素の矩形の上の区間の幅（打ち消し合う項の変化の和の目安）の 10⁻⁵ 倍より小さい所は、
  // 32 ビットの丸めの雑音とみなして等値線・段の境の線を引かない。座標面がちょうど等値面のとき（球の中の密度を球面 r = c で切ると
  // 値は一定。文書 10 の SL12）、項が打ち消し合った残りの丸めの雑音が線の模様になるため（区間が無限なら今までどおり引く）
  bool level = !(wide < 3.0e38) || g > 1e-5 * wide;
  col *= 1.0 - 0.2 * (level ? vBand(dv.x, g, uBandStep, uRange) : 0.0);
  float line = max(level ? vLine(dv.x, g, uLevel) : 0.0, max(vGrid(vQ.x, uGridSpacing.x, px.x), vGrid(vQ.y, uGridSpacing.y, px.y)));
  col = mix(col, uGridColor, line * uGridStrength);
  float alpha = max(uFill, line) * cover;
  if (alpha <= 0.0) discard;
  gl_FragColor = vec4(col, alpha);
  #include <colorspace_fragment>
}
`

/** 材質のフラグメントシェーダー（計算エンジンの GLSL の後ろに、色の対応表・線・塗りをつなぐ） */
export function value2dFragment(glsl: string): string {
  return `precision highp int;\n${glsl}\n${COLORMAP_GLSL}\n${VALUE_COLOR_GLSL}\n${VALUE2D_LINES_GLSL}\n${VALUE2D_FRAGMENT}`
}

/** 材質を作る（GLSL のコンパイルは、最初に描くとき three.js が行う） */
export function value2dMaterial(info: Gpu2dInfo): THREE.ShaderMaterial {
  const uniforms: Value2dUniforms = {
    uRange: { value: new THREE.Vector2(0, 1) },
    uColormap: { value: 0 },
    uRampTex: { value: null },
    uBase: { value: new THREE.Color(1, 1, 1) },
    uLevel: { value: 0 },
    uBandStep: { value: 0 },
    uGridSpacing: { value: new THREE.Vector2() },
    uGridColor: { value: new THREE.Color() },
    uGridStrength: { value: 0.75 },
    uGridWidth: { value: 1 },
    uRatio: { value: 1 },
    uFill: { value: 1 },
    uQ0: { value: new THREE.Vector2() },
    uC: { value: new THREE.Vector2() },
    uDx: { value: new THREE.Vector2(1, 0) },
    uDy: { value: new THREE.Vector2(0, 1) },
    uIters: { value: 400 },
    uPA: { value: [] },
    uPb: { value: [] },
    uParam: { value: [] },
    uPos: { value: 0 },
  }
  return new THREE.ShaderMaterial({
    uniforms,
    vertexShader: GPU2D_VERTEX,
    fragmentShader: value2dFragment(info.glsl),
    transparent: true,
    depthWrite: false,
    depthTest: false,
    side: THREE.DoubleSide,
  })
}

/** 値の塗りの見た目（式の設定から。メッシュの塗りと同じ決め方） */
export interface Value2dLook {
  range: [number, number]
  colormap: number
  /** 選んだ配色（colormap が RAMP のとき） */
  colors?: ValueColors
  /** 等値線の間隔（0 なら引かない） */
  level: number
  bandStep: number
  grid: [number, number]
  gridWidth: number
  gridStrength: number
  /** 格子線の色に掛ける数（式の色 × これ） */
  gridShade: number
  fill: number
}

/**
 * 式の設定から、値の塗りの見た目を決める（Viewer の styleGpu2d。メッシュの塗りの setStyle と同じ決まり）:
 * 色の範囲は ⚙ で手で書いた範囲か、計算エンジンが設定の箱の全体で決めた範囲 paint。等値線の間隔は、格子線の z の間隔が 0（既定）なら
 * 色の範囲をおよそ 10 本に分ける 1・2・5 × 10ⁿ（D9）。格子線が切ってあれば、等値線も x・y の線も引かない。色の段は色の範囲を bands 段
 */
export function value2dLook(
  paint: readonly [number, number],
  style: {
    opacity: number
    paintRange?: unknown
    bands?: number
    valueColors?: ValueColors
    hidden?: { colormap?: ValueColormap }
    grid: { enabled: boolean; x: number; y: number; z: number; width: number }
  },
): Value2dLook {
  const range = zeroed(validRange(style.paintRange) ?? paint, style.valueColors)
  const g = style.grid
  const sp = (v: number) => (g.enabled && Number.isFinite(v) && v > 0 ? v : 0)
  const opacity = Math.min(1, Math.max(0, style.opacity))
  const n = style.bands ?? 0
  return {
    range: [range[0], range[1]],
    colormap: style.valueColors ? RAMP : COLORMAP_INDEX[style.hidden?.colormap ?? 'viridis'],
    colors: style.valueColors,
    level: sp(g.z > 0 ? g.z : levelStep(range)),
    bandStep: n > 0 ? bandStep(range[0], range[1], n) : 0,
    grid: [sp(g.x), sp(g.y)],
    gridWidth: g.width,
    gridStrength: 0.75 + 0.25 * (1 - opacity),
    gridShade: 0.3 + 0.7 * (1 - opacity),
    fill: opacity,
  }
}

/**
 * z = f(x, y) の 2D の塗り分けの見た目（surfaceMaterial の uHeat と同じ）: 高さの色を選んでいなければ式の色の濃淡（HEAT_SHADE）、
 * 選んでいればその対応表。等値線は、格子線の z の間隔を書いたときだけ
 */
export function heat2dLook(
  range: readonly [number, number],
  style: { valueColors?: ValueColors; heightColor?: ValueColormap | null; bands?: number; grid: { enabled: boolean; z: number } },
): Partial<Value2dLook> {
  const n = style.bands ?? 0
  const z = style.grid.z
  return {
    range: [range[0], range[1]],
    colormap: style.valueColors ? RAMP : style.heightColor ? COLORMAP_INDEX[style.heightColor] : HEAT_SHADE,
    colors: style.valueColors,
    level: style.grid.enabled && Number.isFinite(z) && z > 0 ? z : 0,
    bandStep: n > 0 ? bandStep(range[0], range[1], n) : 0,
  }
}

/** 見た目を uniform に入れる（color は式の色） */
export function setValue2dLook(u: Value2dUniforms, look: Value2dLook, color: THREE.ColorRepresentation) {
  u.uRange.value.set(look.range[0], look.range[1])
  u.uColormap.value = look.colormap
  u.uRampTex.value = look.colors ? rampTexture(look.colors) : null
  u.uBase.value.set(color)
  u.uLevel.value = look.level
  u.uBandStep.value = look.bandStep
  u.uGridSpacing.value.set(look.grid[0], look.grid[1])
  u.uGridColor.value.set(color).multiplyScalar(look.gridShade)
  u.uGridStrength.value = look.gridStrength
  u.uGridWidth.value = look.gridWidth
  u.uFill.value = look.fill
}
