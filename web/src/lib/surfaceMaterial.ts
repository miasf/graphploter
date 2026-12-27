// 曲面用の材質。Three.js の標準の材質に「格子線」を描く処理を足したもの。
//
// 格子線はメッシュの三角形とは関係なく、画素ごとに
// 「格子用の座標 gridCoord の各成分が、間隔のちょうど整数倍に近いか」を調べて線の色を混ぜている。
// そのため、どんな形の曲面にも同じように線が引ける。
// - 陽関数・陰関数: gridCoord = (x, y, z)。z 方向の線は z = f(x, y) では等高線になる
// - 媒介変数表示の曲面: gridCoord = (u − u0, v − v0, z)。曲面に沿った u, v の格子になる
// - 媒介変数表示の立体: gridCoord = (u − u0, v − v0, t − t0)。その面で固定した媒介変数の成分は −1e30（線を引かない）

import * as THREE from 'three'
import { COLORMAP_GLSL, VALUE_COLOR_GLSL } from './valueColor.ts'

/** シェーダーに渡す値。表面用・裏面用の2つの材質で共有する。 */
export interface GridUniforms {
  /** x, y, z 方向の線の間隔（0 なら描かない） */
  uGridSpacing: { value: THREE.Vector3 }
  uGridColor: { value: THREE.Color }
  /** 線の濃さ（0〜1） */
  uGridStrength: { value: number }
  /** 線の太さ（ふつうのときの画素密度での画素） */
  uGridWidth: { value: number }
  /** 今の画素密度 ÷ ふつうのときの画素密度。動かしている間に画素密度を下げても、線の太さが変わって見えないようにする
   *  （全部の曲面で同じものを共有する） */
  uPixelScale: { value: number }
  /** 面の不透明度（0 なら格子線だけが見える） */
  uFillOpacity: { value: number }
  /** 1 なら複素数の偏角で色を付ける（頂点の complexValue を使う） */
  uComplex: { value: number }
  /** 1 なら 2D の塗り分け: 値 vGridPos.z が uHeatRange の範囲のどこにあるかで、色の濃さを変える */
  uHeat: { value: number }
  uHeatRange: { value: THREE.Vector2 }
  /**
   * 高さの色（文書 12 の IV3）: 0 なら uHeat の今の塗り方（式の色の明暗）、1 以上なら色の対応表 uHeightMap − 1（COLORMAP_INDEX）で
   * 値 vGridPos.z を塗る（2D の塗り分けと 3D の z = f(x, y) の曲面）。発散型（signed）は値 0 の所に線を引く
   */
  uHeightMap: { value: number }
  /** 1 なら表示していない座標の値で色を付ける: 値 vComplex.x が uValueRange のどこにあるかを、色の対応表 uColormap で色にする */
  uValue: { value: number }
  uValueRange: { value: THREE.Vector2 }
  /** 1 なら値の色の目盛りを対数にする（[`valueT`] と同じ式）。範囲は uValueLogRange（範囲と実際の値の範囲の重なり） */
  uValueLog: { value: number }
  uValueLogRange: { value: THREE.Vector2 }
  /** 色の対応表（0: viridis, 1: turbo, 2: 式の色の明暗） */
  uColormap: { value: number }
  /** 選んだ配色の表（uColormap が RAMP のとき。valueRamp.ts） */
  uRampTex: { value: THREE.Texture | null }
  /** 1 なら裏面を暗くしない（2D 表示では面の表裏に意味が無い） */
  uNoBackShade: { value: number }
  /** 1 なら、正面は薄く・輪郭は濃い透けた面にする（重ね描き。切らずに奥の層まで見せる） */
  uSheer: { value: number }
  /** 裏面の色（rgb）と、使うか（w = 1）。使うときは、裏面を暗くする代わりにこの色で塗る（向きの見分け。球の裏返しなど） */
  uBackColor: { value: THREE.Vector4 }
  /**
   * 1 なら格子線を、格子用の座標に 3D オブジェクトの行列を掛けた位置（表示中の座標）で引く。
   * 回す前の形で作った陰関数は、オブジェクトを回して描くので、そのままでは格子線も一緒に回ってしまう
   */
  uGridWorld: { value: number }
  /**
   * 表示範囲の箱（全部の曲面で共有する）。箱の面の上にある面（不等式の領域・立体を箱で切った所の壁）の格子線は、
   * 面の濃さと一緒に薄くする（面の濃さ 0 で、箱の壁が格子線だけ残って消えないように見えないように）
   */
  uBoxLo: { value: THREE.Vector3 }
  uBoxHi: { value: THREE.Vector3 }
  /**
   * 色の段（文書 12 の IV2）: 正なら段の幅（値の色・2D の塗り分けの値を、段の真ん中の値にしてから色にする。境に細い線）。
   * 負の −N は、対数の目盛りの 0〜1 の t を N 等分する。0 ならなめらか（今までと同じ色）
   */
  uBandStep: { value: number }
}

export function createGridUniforms(
  pixelScale: { value: number } = { value: 1 },
  box: { lo: { value: THREE.Vector3 }; hi: { value: THREE.Vector3 } } = { lo: { value: new THREE.Vector3(-1e30, -1e30, -1e30) }, hi: { value: new THREE.Vector3(1e30, 1e30, 1e30) } },
): GridUniforms {
  return {
    uBoxLo: box.lo,
    uBoxHi: box.hi,
    uPixelScale: pixelScale,
    uGridSpacing: { value: new THREE.Vector3() },
    uGridColor: { value: new THREE.Color() },
    uGridStrength: { value: 0.75 },
    uGridWidth: { value: 1 },
    uFillOpacity: { value: 1 },
    uComplex: { value: 0 },
    uHeat: { value: 0 },
    uHeatRange: { value: new THREE.Vector2(-1, 1) },
    uHeightMap: { value: 0 },
    uValue: { value: 0 },
    uValueRange: { value: new THREE.Vector2(0, 1) },
    uValueLog: { value: 0 },
    uValueLogRange: { value: new THREE.Vector2(0, 1) },
    uColormap: { value: 0 },
    uRampTex: { value: null },
    uNoBackShade: { value: 0 },
    uSheer: { value: 0 },
    uBackColor: { value: new THREE.Vector4(0, 0, 0, 0) },
    uGridWorld: { value: 0 },
    uBandStep: { value: 0 },
  }
}

// 色の対応表（GLSL と JS）は valueColor.ts に移した（文書 10 の SL3。値の塗りの色を 1 か所にまとめる）。今までの読み込み先のために残す
export { COLORMAP_GLSL, COLORMAP_INDEX, SIGNED_STOPS, colormapColor } from './valueColor.ts'

/**
 * 対数の目盛りの範囲: 範囲 range と、実際の値（stride おきの 1 つ目）の範囲の重なり。
 * 範囲はスライダーの範囲（既定 −5〜5）なので、値が全部正の式（w = 1/(x² + y² + z²)）でも負の側が残り、色の半分が使われない
 */
export function logRange(range: [number, number], values: ArrayLike<number>, stride = 3): [number, number] {
  let lo = Infinity
  let hi = -Infinity
  for (let i = 0; i < values.length; i += stride) {
    const v = values[i]
    if (!Number.isFinite(v)) continue
    if (v < lo) lo = v
    if (v > hi) hi = v
  }
  const a = Math.max(range[0], lo)
  const b = Math.min(range[1], hi)
  return a < b ? [a, b] : range
}

/** 値 v が範囲 range のどこにあるか（0〜1。範囲の外はそのまま外）。log なら対数の目盛り（シェーダーの gLogScale と同じ式。範囲は [`logRange`] で狭めたもの） */
export function valueT(v: number, range: [number, number], log = false): number {
  const span = range[1] - range[0]
  if (!(span > 0)) return 0.5
  if (!log) return (v - range[0]) / span
  const f = (x: number) => {
    if (range[0] > 0) return Math.log(Math.max(x, range[0] * 1e-6))
    const s = Math.max(Math.max(Math.abs(range[0]), Math.abs(range[1])) * 1e-3, 1e-30)
    return Math.sign(x) * Math.log(1 + Math.abs(x) / s)
  }
  const a = f(range[0])
  return (f(v) - a) / (f(range[1]) - a)
}


export const FRAGMENT_HEADER = /* glsl */ `
uniform float uValue;
uniform vec2 uValueRange;
uniform float uValueLog;
uniform vec2 uValueLogRange;
uniform float uColormap;
// 対数の目盛り（valueT と同じ）: 範囲が正なら log v、0 や負を含めば sign(v)·log(1 + |v|/s)（s は範囲の端の大きさの 1/1000）
float gLogScale(float v, vec2 r) {
  if (r.x > 0.0) return log(max(v, r.x * 1e-6));
  float s = max(max(abs(r.x), abs(r.y)) * 1e-3, 1e-30);
  return sign(v) * log(1.0 + abs(v) / s);
}
${COLORMAP_GLSL}
${VALUE_COLOR_GLSL}
varying vec3 vGridPos;
varying vec3 vComplex;
uniform float uComplex;
uniform float uHeat;
uniform vec2 uHeatRange;
uniform float uHeightMap;
uniform float uNoBackShade;
uniform float uSheer;
uniform vec4 uBackColor;
uniform vec3 uGridSpacing;
uniform vec3 uGridColor;
uniform float uGridStrength;
uniform float uGridWidth;
uniform float uPixelScale;
uniform float uFillOpacity;
#ifdef GRID_WALLS
varying vec3 vWallPos;
uniform vec3 uBoxLo;
uniform vec3 uBoxHi;
uniform float uWallAll;
// 箱の壁（表示範囲の箱の面の上にあり、その面に平行な面）・切り口のふたなら 1。その格子線は面の濃さと一緒に薄くする
float gWall() {
  if (uWallAll > 0.5) return 1.0;
  vec3 n = cross(dFdx(vWallPos), dFdy(vWallPos));
  float len = length(n);
  if (!(len > 0.0)) return 0.0;
  n /= len;
  vec3 eps = max((uBoxHi - uBoxLo) * 1e-3, vec3(1e-9));
  vec3 dLo = abs(vWallPos - uBoxLo);
  vec3 dHi = abs(vWallPos - uBoxHi);
  for (int k = 0; k < 3; k++) {
    if (abs(n[k]) > 0.995 && (dLo[k] < eps[k] || dHi[k] < eps[k])) return 1.0;
  }
  return 0.0;
}
#endif

// 座標 coord が spacing の整数倍の近くなら 1、離れていれば 0（太さ uGridWidth 画素）
float gridLine(float coord, float spacing) {
  if (spacing <= 0.0 || coord < -1e29) return 0.0;
  float c = coord / spacing;
  float w = fwidth(c);                      // 1画素で c がどれだけ変わるか
  // 座標が変わらない面（例: 切り口のふた y = 0 の上の y）には線を引かない（0 / 0 で面全体が線になるのを防ぐ）。
  // 頂点の値が全部同じでも、補間の丸め誤差で画素ごとにわずかに揺れる（座標系の球 r = 2 が、r の格子線の上に乗って砂嵐になった）ので、
  // 32 ビットの丸め誤差くらいの変化は「変わらない」とみなす
  if (w <= 1e-5 * max(abs(c), 1.0)) return 0.0;
  float d = abs(fract(c - 0.5) - 0.5) / w;  // 一番近い線までの距離（画素）
  // 今の画素密度での太さ（画素密度を下げている間は細くして、画面の上で同じ太さに見せる。1 画素より細い分は薄くする）
  float width = uGridWidth * uPixelScale;
  float hw = 0.5 * width;                    // 太さの半分
  float line = (1.0 - smoothstep(hw - 0.5, hw + 0.5, d)) * min(width, 1.0);
  // 線が細かすぎて1画素に何本も入るときは、1本ずつ描くとちらつく（モアレ）ので、
  // 「線が画素を覆う割合」（= 太さ × 1画素あたりの本数）の濃さで一様に塗る
  float coverage = min(width * w, 1.0);
  return mix(line, coverage, smoothstep(0.2, 0.5, w));
}

uniform float uBandStep;
// 色の段（文書 12 の IV2。bands.ts の bandValue と同じ）: 値 v を、幅 step の段の真ん中の値にする（step が正でなければ v のまま）。
// line は段の境の線の濃さ（0〜1。太さはおよそ 1 画素で、拡大・縮小しても画面の上で変わらない。段が 1 画素より細かい所では、
// 線で真っ黒にならないよう消す）
float gBand(float v, float step, out float line) {
  line = 0.0;
  if (step <= 0.0) return v;
  float c = v / step;
  float bw = max(fwidth(c), 1e-6);
  float bd = abs(fract(c - 0.5) - 0.5) / bw;  // いちばん近い境までの距離（画素）
  line = (1.0 - smoothstep(0.35, 1.25, bd)) * (1.0 - smoothstep(0.15, 0.5, bw));
  return (floor(c) + 0.5) * step;
}
// 段の境の線を、色の範囲 r の中（端の境の内側の半分を含む）だけにする。範囲の外は端の色 1 色なので、境の線だけが並ぶと読みにくい
float gBandIn(float v, vec2 r, float step) {
  float m = 1e-3 * abs(step);
  return v >= min(r.x, r.y) - m && v <= max(r.x, r.y) + m ? 1.0 : 0.0;
}
`

export const FRAGMENT_APPLY = /* glsl */ `
{
  if (uValue > 0.5) {
    // 表示していない座標の値で色を付ける（範囲が 1 点なら真ん中の色）。色の段があれば、値を段の真ん中の値にしてから
    float bandLine = 0.0;
    float vb = gBand(vComplex.x, uBandStep, bandLine);
    bandLine *= gBandIn(vComplex.x, uValueRange, uBandStep);
    vec2 lr = uValueLogRange;
    if ((uValueLog > 0.5 && lr.y > lr.x) || uBandStep < 0.0) {
      float span = uValueRange.y - uValueRange.x;
      float t = span > 0.0 ? (vb - uValueRange.x) / span : 0.5;
      if (uValueLog > 0.5 && lr.y > lr.x) {
        float a = gLogScale(lr.x, lr), b = gLogScale(lr.y, lr);
        t = (gLogScale(vComplex.x, lr) - a) / (b - a);
      }
      // 対数の目盛りの段: 0〜1 の t を N 等分する（uBandStep = −N）
      if (uBandStep < 0.0) {
        float t0 = t;
        t = gBand(t, -1.0 / uBandStep, bandLine);
        bandLine *= gBandIn(t0, vec2(0.0, 1.0), -1.0 / uBandStep);
      }
      diffuseColor.rgb = colormap(t, uColormap, diffuseColor.rgb);
    } else {
      // 等間隔の目盛り: 値の塗りの色（valueColor.ts。画素ごと・格子の塗りと同じ GLSL）
      diffuseColor.rgb = valueColor(vb, uValueRange, uColormap, diffuseColor.rgb);
    }
    if (uColormap > 4.5 && uColormap < 5.5) {
      // 符号付きの値（積分の図）: 範囲の 1/4 ごとに細い等値線、値 0 の所に少し濃い線（色の帯の目盛りと同じ所）。
      // 色の段があれば、1/4 ごとの等値線は段の境の線と重なるので引かない（0 の線は残す）
      float q = max(abs(uValueRange.x), abs(uValueRange.y));
      if (q > 0.0) {
        float c = vComplex.x / (0.25 * q);
        float w = max(fwidth(c), 1e-6);
        float d = abs(fract(c - 0.5) - 0.5) / w;
        float iso = uBandStep == 0.0 ? (1.0 - smoothstep(0.35, 1.25, d)) * (1.0 - smoothstep(0.15, 0.5, w)) : 0.0;
        float zero = (1.0 - smoothstep(0.5, 1.3, abs(c) / w)) * (1.0 - smoothstep(0.3, 1.0, w));
        diffuseColor.rgb *= 1.0 - 0.2 * max(iso, 0.8 * zero);
      }
    }
    diffuseColor.rgb *= 1.0 - 0.2 * bandLine;
  } else if (uComplex > 0.5) {
    // 複素数の色分け: 色相 = 偏角（0 で赤、π/2 で黄緑、π で水色、−π/2 で紫）、
    // |w| が 2 倍になるごとに明るさが少しずつ変わる縞（大きさの等高線の代わり）
    float hue = atan(vComplex.y, vComplex.x) / 6.28318530718;
    vec3 rgb = clamp(abs(mod(hue * 6.0 + vec3(0.0, 4.0, 2.0), 6.0) - 3.0) - 1.0, 0.0, 1.0);
    rgb = mix(vec3(1.0), rgb, 0.85);
    float band = fract(vComplex.z);
    diffuseColor.rgb = rgb * (0.72 + 0.28 * band);
  } else if (uHeat > 0.5) {
    // 2D の塗り分け・高さの色: 値が小さいほど暗く、大きいほど明るく（範囲の外は端の色）。色の段があれば、値を段の真ん中の値にしてから
    float bandLine = 0.0;
    float h = clamp((gBand(vGridPos.z, uBandStep, bandLine) - uHeatRange.x) / (uHeatRange.y - uHeatRange.x), 0.0, 1.0);
    bandLine *= gBandIn(vGridPos.z, uHeatRange, uBandStep);
    if (uHeightMap > 0.5) {
      // 高さの色（IV3）: 対応表で塗る。発散型は値 0 の所に少し濃い線（積分の図の値の色と同じ）
      diffuseColor.rgb = colormap(h, uHeightMap - 1.0, diffuseColor.rgb);
      if (uHeightMap > 5.5 && uHeightMap < 6.5) {
        float q = max(abs(uHeatRange.x), abs(uHeatRange.y));
        if (q > 0.0) {
          float c = vGridPos.z / (0.25 * q);
          float w = max(fwidth(c), 1e-6);
          float zero = (1.0 - smoothstep(0.5, 1.3, abs(c) / w)) * (1.0 - smoothstep(0.3, 1.0, w));
          diffuseColor.rgb *= 1.0 - 0.16 * zero;
        }
      }
    } else {
      diffuseColor.rgb = mix(diffuseColor.rgb * 0.25, mix(diffuseColor.rgb, vec3(1.0), 0.75), h);
    }
    diffuseColor.rgb *= 1.0 - 0.2 * bandLine;
  }
  vec3 gLayer = diffuseColor.rgb;
  // 裏面は暗くして、どちら側を見ているか分かるようにする（表と裏を1回で描けるので、メッシュが1つで済む）
  // 裏の色を選んでいれば、その色で塗る（格子線もその色を暗くしたもの）
  vec3 gLineColor = uGridColor;
  if (!gl_FrontFacing && uNoBackShade < 0.5) {
    if (uBackColor.w > 0.5) {
      diffuseColor.rgb = uBackColor.rgb;
      gLineColor = uBackColor.rgb * (0.3 + 0.7 * (1.0 - uFillOpacity));
    } else diffuseColor.rgb *= 0.55;
  }
  float g = max(max(gridLine(vGridPos.x, uGridSpacing.x),
                    gridLine(vGridPos.y, uGridSpacing.y)),
                gridLine(vGridPos.z, uGridSpacing.z));
#ifdef GRID_WALLS
  // 箱の壁・切り口のふたは図形そのものではないので、格子線も面の濃さと一緒に薄くする（面の濃さ 0 で消える）
  if (gWall() > 0.5) g *= uFillOpacity;
#endif
  diffuseColor.rgb = mix(diffuseColor.rgb, gLineColor, g * uGridStrength);
  // 面は uFillOpacity の濃さ、線の上は不透明にする。ほぼ透明な所は描かない
  diffuseColor.a = max(uFillOpacity, g);
  if (diffuseColor.a < 0.01) discard;
  if (uSheer > 0.5) {
    // 何枚も重なるので、格子線は引かず、裏も暗くしない（層の色 = 値）
    float turned = 1.0 - abs(dot(normalize(vNormal), normalize(vViewPosition)));
    float rim = smoothstep(0.35, 1.0, turned);
    diffuseColor.rgb = gLayer * (1.0 - 0.25 * rim);
    diffuseColor.a = uFillOpacity * mix(0.16, 0.9, rim);
  }
}
`

/**
 * 曲面の材質（表と裏の両面を描く。裏面はシェーダーで暗くする）。cap なら切り口のふた（面全体を箱の壁と同じに扱い、
 * 格子線を面の濃さと一緒に薄くする）
 */
export function createSurfaceMaterial(grid: GridUniforms, clippingPlanes: THREE.Plane[], cap = false): THREE.MeshStandardMaterial {
  const m = new THREE.MeshStandardMaterial({
    side: THREE.DoubleSide,
    roughness: 0.55,
    metalness: 0.05,
    clippingPlanes,
  })
  m.defines = { GRID_WALLS: '' }
  const wallAll = { value: cap ? 1 : 0 }
  // Three.js が作るシェーダーのコードに、格子線の処理を差し込む
  m.onBeforeCompile = (shader) => {
    Object.assign(shader.uniforms, grid, { uWallAll: wallAll })
    shader.vertexShader = shader.vertexShader
      .replace(
        '#include <common>',
        '#include <common>\nattribute vec3 gridCoord;\nattribute vec3 complexValue;\nvarying vec3 vGridPos;\nvarying vec3 vComplex;\nuniform float uGridWorld;\nvarying vec3 vWallPos;',
      )
      .replace(
        '#include <begin_vertex>',
        '#include <begin_vertex>\nvGridPos = uGridWorld > 0.5 ? (modelMatrix * vec4(gridCoord, 1.0)).xyz : gridCoord;\nvComplex = complexValue;\nvWallPos = (modelMatrix * vec4(transformed, 1.0)).xyz;',
      )
    shader.fragmentShader = shader.fragmentShader
      .replace('#include <common>', '#include <common>\n' + FRAGMENT_HEADER)
      .replace('#include <color_fragment>', '#include <color_fragment>\n' + FRAGMENT_APPLY)
      // 符号付きの値の色（積分の図）は、少し自分で光らせて、陰の側でも色がくすまないようにする
      .replace(
        '#include <emissivemap_fragment>',
        '#include <emissivemap_fragment>\nif (uValue > 0.5 && uColormap > 4.5 && uColormap < 5.5) totalEmissiveRadiance += 0.3 * diffuseColor.rgb;\n// 重ね描き: 光の向きで色が値からずれないよう、半分は自分で光らせる\nif (uSheer > 0.5) { totalEmissiveRadiance += 0.6 * diffuseColor.rgb; diffuseColor.rgb *= 0.4; }',
      )
  }
  m.customProgramCacheKey = () => 'surface-with-grid'
  return m
}
