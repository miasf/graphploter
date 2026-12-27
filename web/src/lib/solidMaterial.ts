// 値の格子を、霧でなく不透明な立体として描く材質（切り欠き・3 断面）。値のある所の表面と、手前の角を切り開いた断面を、値の色で塗る。
//   視線がいちばん初めに当たる所だけを塗るので、色がそのまま値になる（霧は奥の値と混ざる）。切り口・箱の面には光を当てない。
//   曲がった縁（積分する領域の境目など）だけ、形が分かるように軽く陰を付け、切り開いて無くなった所の縁は薄いガラスで残す。等値線は値の色の帯の目盛りと同じ値。
//   3 断面（uPlanes）は、uOpenAt を通る 3 枚の面だけを、同じ色・等値線で塗る。
//   使う値は霧と同じ（volumeMaterial.ts の VolumeUniforms）なので、霧との切り替えで計算し直さない
import * as THREE from 'three'
import { COLORMAP_GLSL } from './surfaceMaterial.ts'
import { VOLUME_VERTEX, fillOutside, type VolumeUniforms } from './volumeMaterial.ts'

const FRAGMENT = /* glsl */ `
precision highp float;
precision highp sampler3D;
uniform mat4 projectionMatrix;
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
uniform vec3 uOpenAt;
uniform vec3 uOpenSide;
uniform float uPlanes;
uniform float uLevel;
uniform float uBandStep;
varying vec3 vWorld;
${COLORMAP_GLSL}

vec3 size;
float cell;
// 1 画素の幅（視点からの距離 1 あたり）と、縁のすぐ外を通り過ぎた視線の、いちばん近い所（画素の幅の何倍外か・その位置）
float pixel;
float missBy = 1e9;
float missAt = 0.0;

// 点 p の値の組（単位を戻したもの）。繰り返しの中で読むので、textureLod で読む（texture だと、Windows ではシェーダーの組み立てに何秒もかかる）
vec4 readTex(vec3 p) {
  vec4 t = textureLod(uTex, (p - uBoxMin) / size, 0.0);
  t.r *= uUnit;
  if (uGradient > 0.5) t.gba *= uUnit;
  else if (uComplex > 0.5) t.g *= uUnit;
  else if (uEdge > 0.5) { t.b *= uEdgeUnit; t.a *= uUnit; }
  return t;
}
// 値のある所の縁までの距離（負なら値がある側）
float edgeAt(vec3 p) {
  if (uGradient > 0.5) return -cell;
  vec4 t = readTex(p);
  if (uComplex > 0.5) return length(t.rg) < 1e30 ? -cell : cell;
  return uEdge > 0.5 ? t.b : (0.5 - t.g) * cell;
}

// 視線の a〜b で、初めて値のある所に入る所。無ければ −1。flatFace は、入り口がすでに値のある所（箱の面・切り口）か
float enter(vec3 dir, float a, float b, out bool flatFace) {
  flatFace = false;
  // 切り開いた角から入る視線では a = b。丸めで b がわずかに大きくなっても、外側の面を描かない
  if (b - a < 1e-3 * cell) return -1.0;
  float s = edgeAt(cameraPosition + dir * a);
  if (s < 0.0) { flatFace = true; return a; }
  float t = a;
  for (int i = 0; i < 400; i++) {
    // 距離は格子の 1.5 マスで頭打ちなので、縁を飛び越さない
    float u = min(t + max(0.5 * cell, 0.7 * s), b);
    float su = edgeAt(cameraPosition + dir * u);
    if (su > 0.0 && su / (pixel * u) < missBy) { missBy = su / (pixel * u); missAt = u; }
    if (su < 0.0) {
      for (int k = 0; k < 10; k++) {
        float m = 0.5 * (t + u);
        if (edgeAt(cameraPosition + dir * m) < 0.0) u = m; else t = m;
      }
      return u;
    }
    if (u >= b) return -1.0;
    t = u;
    s = su;
  }
  return -1.0;
}

// 縁の外向きの向き（距離の傾き）
vec3 outward(vec3 p) {
  float h = 0.75 * cell;
  vec3 n = vec3(
    edgeAt(p + vec3(h, 0.0, 0.0)) - edgeAt(p - vec3(h, 0.0, 0.0)),
    edgeAt(p + vec3(0.0, h, 0.0)) - edgeAt(p - vec3(0.0, h, 0.0)),
    edgeAt(p + vec3(0.0, 0.0, h)) - edgeAt(p - vec3(0.0, 0.0, h)));
  float l = length(n);
  return l > 0.0 ? n / l : vec3(0.0);
}

vec3 argColor(vec2 z) {
  float hue = atan(z.y, z.x) / 6.28318530718;
  vec3 rgb = clamp(abs(mod(hue * 6.0 + vec3(0.0, 4.0, 2.0), 6.0) - 3.0) - 1.0, 0.0, 1.0);
  rgb = mix(vec3(1.0), rgb, 0.85);
  return rgb * (0.72 + 0.28 * fract(log2(max(length(z), 1e-30))));
}

void main() {
  size = uBoxMax - uBoxMin;
  cell = max(max(size.x, size.y), size.z) / (uN - 1.0);
  vec3 dir = normalize(vWorld - cameraPosition);
  // 1 画素の幅（視点からの距離 1 あたり）。描かない画素でも微分が決まるように、分かれる前に取る
  pixel = max(length(dFdx(dir)), length(dFdy(dir)));
  vec3 inv = 1.0 / dir;
  vec3 t0 = (uRayMin - cameraPosition) * inv;
  vec3 t1 = (uRayMax - cameraPosition) * inv;
  vec3 tlo = min(t0, t1);
  vec3 thi = max(t0, t1);
  float tn = max(max(max(tlo.x, tlo.y), tlo.z), 0.0);
  float tf = min(min(thi.x, thi.y), thi.z);
  if (uCutOn > 0.5) {
    float dn = dot(uCut.xyz, dir);
    float d0 = dot(uCut.xyz, cameraPosition) + uCut.w;
    if (abs(dn) < 1e-9) { if (d0 < 0.0) tf = tn - 1.0; }
    else if (dn > 0.0) tn = max(tn, -d0 / dn);
    else tf = min(tf, -d0 / dn);
  }
  // 切り開いた角の中にある間（c0〜c1）
  float c0 = tf;
  float c1 = tf;
  if (uOpenSide.x != 0.0) {
    vec3 a = (uOpenAt - cameraPosition) * inv;
    // 軸ごとに、開いた側にいる間（大きな数との mix は、GPU によっては a − 1e30 の桁落ちで 0 になる）
    float o0 = tn;
    float o1 = tf;
    for (int i = 0; i < 3; i++) {
      if (dir[i] * uOpenSide[i] > 0.0) o0 = max(o0, a[i]); else o1 = min(o1, a[i]);
    }
    if (o1 > o0) { c0 = o0; c1 = o1; }
  }
  bool flatFace;
  bool inner = false;
  float t = -1.0;
  // 3 断面: 視線が横切る面のうち、値のある所でいちばん手前
  int sheet = -1;
  if (uPlanes > 0.5) {
    flatFace = true;
    vec3 a = (uOpenAt - cameraPosition) * inv;
    for (int i = 0; i < 3; i++) {
      if (!(a[i] > tn && a[i] < tf) || (t >= 0.0 && a[i] >= t)) continue;
      if (edgeAt(cameraPosition + dir * a[i]) < 0.0) { t = a[i]; sheet = i; }
    }
  } else t = enter(dir, tn, min(tf, c0), flatFace);
  if (uPlanes < 0.5 && t < 0.0 && c1 > c0 && tf > c1) {
    t = enter(dir, c1 + 1e-4 * cell, tf, flatFace);
    inner = flatFace;
  }
  bool hit = t >= 0.0;
  // 縁のすぐ外の視線は、通り過ぎた近さの分だけ薄く塗る（輪郭のギザギザを取る）
  float cover = 1.0;
  if (!hit && uEdge > 0.5 && missBy < 1.0) {
    float s = dot(step(vec3(0.0), (cameraPosition + dir * missAt - uOpenAt) * uOpenSide), abs(uOpenSide));
    if (s < 2.5) { hit = true; flatFace = false; t = missAt; cover = 1.0 - missBy; }
  }
  // 切り開いて無くなった所の縁（ガラス）
  vec3 L = normalize(-dir + 0.55 * vec3(viewMatrix[0][1], viewMatrix[1][1], viewMatrix[2][1]) + 0.35 * vec3(viewMatrix[0][0], viewMatrix[1][0], viewMatrix[2][0]));
  float glass = 0.0;
  float glint = 0.0;
  if (uEdge > 0.5 && c1 > c0) {
    bool cutHere;
    float tg = enter(dir, c0, c1, cutHere);
    if (tg >= 0.0 && !cutHere) {
      vec3 n = outward(cameraPosition + dir * tg);
      float f = 1.0 - abs(dot(n, dir));
      glass = 0.05 + 0.5 * f * f * f;
      glint = 0.55 * pow(max(dot(n, normalize(L - dir)), 0.0), 70.0);
    }
  }
  vec3 p = cameraPosition + dir * max(t, 0.0);
  vec4 texel = readTex(p);
  float v = uGradient > 0.5 ? texel.r : uComplex > 0.5 ? length(texel.rg) : uEdge > 0.5 ? texel.a : texel.r / max(texel.g, 1e-3);
  // 等値線の間隔あたりの、隣の画素との値の差
  float step_ = uBandStep > 0.0 ? uBandStep : uLevel;
  float x = step_ > 0.0 && hit ? v / step_ : 0.0;
  float fw = fwidth(x);
  if (!hit && glass + glint < 0.004) discard;
  vec3 glassColor = mix(vec3(0.30, 0.42, 0.55), vec3(1.0), clamp(glint / max(glass + glint, 1e-6), 0.0, 1.0));
  float glassA = min(glass + glint, 1.0);
  if (!hit) {
    // 奥の軸などを隠さない（ガラスだけの所は、いちばん奥の深さにする）
    gl_FragDepth = 1.0;
    gl_FragColor = vec4(glassColor, glassA * uOpacity);
    #include <colorspace_fragment>
    return;
  }

  float span = uRange.y - uRange.x;
  float shown = uBandStep > 0.0 ? (floor(v / uBandStep) + 0.5) * uBandStep : v;
  float s = span > 0.0 ? clamp((shown - uRange.x) / span, 0.0, 1.0) : 0.5;
  vec3 c = uComplex > 0.5 ? argColor(texel.rg) : colormap(s, uColormap, uBase);
  vec3 ink = dot(c, vec3(0.2126, 0.7152, 0.0722)) > 0.18 ? vec3(0.0) : vec3(1.0);
  if (uComplex < 0.5 && step_ > 0.0) {
    // 線が混みすぎる所（1 本ずつ見えない所）と、値がほとんど変わらない所（丸めの差で線が散る）、面の縁をまたぐ所では引かない
    float d = abs(x - floor(x + 0.5)) / max(fw, 1e-9);
    c = mix(c, ink, (ink.r > 0.5 ? 0.3 : 0.45) * (1.0 - smoothstep(0.4, 1.3, d)) * (1.0 - smoothstep(0.15, 0.35, fw)) * smoothstep(5e-4, 2e-3, fw));
  }
  float px = max(pixel * t, 1e-9);
  if (flatFace) {
    // 平らな面: 向き（どの軸に垂直か）ごとに明るさを少し変える。切り口は、さらに少し暗く（凹んで見える）
    vec3 w = inner ? abs(p - uOpenAt) : min(abs(p - uRayMin), abs(p - uRayMax));
    vec3 face = w.x <= w.y && w.x <= w.z ? vec3(1.0, 0.0, 0.0) : w.y <= w.z ? vec3(0.0, 1.0, 0.0) : vec3(0.0, 0.0, 1.0);
    if (sheet >= 0) face = vec3(sheet == 0, sheet == 1, sheet == 2);
    if (uCutOn < 0.5 || inner || sheet >= 0) c *= dot(face, vec3(0.93, 0.86, 1.0)) * (inner ? 0.93 : 1.0);
    // 斜めに見る面では、画素 1 つが面の上で長くなる（線の太さをそろえる）
    px /= max(abs(dot(face, dir)), 0.2);
  } else {
    // 曲がった縁: 正面の広い所は帯と同じ色のまま、横を向くほど暗くする
    vec3 n = outward(p);
    if (n != vec3(0.0)) {
      c *= 0.6 + 0.4 * smoothstep(0.0, 0.8, dot(n, L));
      c += 0.12 * pow(max(dot(n, normalize(L - dir)), 0.0), 40.0);
    }
  }
  if (sheet >= 0) {
    // 3 枚の面が交わる線
    vec3 w = abs(p - uOpenAt);
    w[sheet] = 1e30;
    c = mix(c, vec3(0.02), 0.75 * (1.0 - smoothstep(1.0, 2.2, min(w.x, min(w.y, w.z)) / px)));
  }
  if (uOpenSide.x != 0.0) {
    // 切り口の折れ目と縁の線
    vec3 q = (p - uOpenAt) * uOpenSide;
    float rim;
    if (inner) {
      vec3 w = abs(q);
      float lo = min(w.x, min(w.y, w.z));
      float hi = max(w.x, max(w.y, w.z));
      rim = w.x + w.y + w.z - lo - hi;
      // 奥まった折れ目の近くほど、少し暗く（切り口が凹んで見える）
      c *= 1.0 - 0.34 * exp(-rim / (0.09 * max(max(uRayMax.x - uRayMin.x, uRayMax.y - uRayMin.y), uRayMax.z - uRayMin.z)));
    } else {
      rim = length(max(-q, vec3(0.0)));
    }
    c = mix(c, vec3(0.02), 0.75 * (1.0 - smoothstep(1.0, 2.2, rim / px)));
  }
  c = mix(c, glassColor, glassA);
  vec4 clip = projectionMatrix * viewMatrix * vec4(p, 1.0);
  // 箱の枠の線・軸を、ちょうど重なる面より手前に
  gl_FragDepth = min(0.5 * clip.z / clip.w + 0.5 + 2e-5, 1.0);
  gl_FragColor = vec4(c, cover * uOpacity);
  #include <colorspace_fragment>
}
`

export function createSolidMaterial(u: VolumeUniforms, opacity = 1): THREE.ShaderMaterial {
  return new THREE.ShaderMaterial({
    uniforms: u as unknown as Record<string, THREE.IUniform>,
    vertexShader: VOLUME_VERTEX,
    fragmentShader: FRAGMENT,
    side: THREE.FrontSide,
    // 縁のある図は、輪郭とガラスが半透明
    transparent: opacity < 1 || u.uEdge.value > 0.5,
  })
}

/**
 * 切り開く角の位置と向き。lo〜hi は描く物を囲む箱、depth は開く深さ（0 で開かない、1 で向こうの端まで）。
 * side は今の向き（視点が反対側へ少し越えてから替える。境目の近くで行ったり来たりしない）。書き換えたら true
 */
export function openCorner(u: VolumeUniforms, lo: THREE.Vector3, hi: THREE.Vector3, eye: THREE.Vector3, depth: number): boolean {
  const [at, side] = [u.uOpenAt.value, u.uOpenSide.value]
  let changed = false
  const reach = eye.distanceTo(lo.clone().add(hi).multiplyScalar(0.5)) || 1
  for (const k of ['x', 'y', 'z'] as const) {
    const to = (eye[k] - (lo[k] + hi[k]) / 2) / reach
    let s = side[k]
    if (s === 0 || s * to < -0.12) s = to < 0 ? -1 : 1
    if (!(depth > 0)) s = 0
    const v = s > 0 ? hi[k] - depth * (hi[k] - lo[k]) : lo[k] + depth * (hi[k] - lo[k])
    if (side[k] !== s || at[k] !== v) changed = true
    side[k] = s
    at[k] = v
  }
  return changed
}

/** 3 断面の面を at に置く（切り欠きは閉じる）。書き換えたら true */
export function placeSheets(u: VolumeUniforms, at: readonly [number, number, number]): boolean {
  const same = u.uPlanes.value === 1 && at.every((v, k) => u.uOpenAt.value.getComponent(k) === v)
  u.uPlanes.value = 1
  u.uOpenAt.value.fromArray(at)
  u.uOpenSide.value.set(0, 0, 0)
  return !same
}

/** 値のある所（edge が負の点）を囲む箱（1 マス広げる。格子の箱 lo〜hi の中）。無ければ null */
export function definedBounds(edge: Float32Array, n: number, lo: readonly number[], hi: readonly number[]): [number[], number[]] | null {
  const mn = [n, n, n]
  const mx = [-1, -1, -1]
  for (let i = 0; i < edge.length; i++) {
    if (!(edge[i] < 0)) continue
    const q = [i % n, Math.floor(i / n) % n, Math.floor(i / n / n)]
    for (let a = 0; a < 3; a++) {
      if (q[a] < mn[a]) mn[a] = q[a]
      if (q[a] > mx[a]) mx[a] = q[a]
    }
  }
  if (mx[0] < 0) return null
  const at = (a: number, k: number) => lo[a] + ((hi[a] - lo[a]) * Math.min(n - 1, Math.max(0, k))) / (n - 1)
  return [[0, 1, 2].map((a) => at(a, mn[a] - 1)), [0, 1, 2].map((a) => at(a, mx[a] + 1))]
}

/** 格子の点の間の補間。w が無い（値の無い）点は除く。値のある点が無ければ NaN */
function sample(read: (i: number) => number, n: number, q: readonly number[]): number {
  const g = q.map((t) => Math.min(n - 1 - 1e-9, Math.max(0, t * (n - 1))))
  const i = g.map(Math.floor)
  let [sum, weight] = [0, 0]
  for (let c = 0; c < 8; c++) {
    const b = [c & 1, (c >> 1) & 1, c >> 2]
    const w = b.reduce((p, on, a) => p * (on ? g[a] - i[a] : 1 - g[a] + i[a]), 1)
    const v = w > 0 ? read(((i[2] + b[2]) * n + i[1] + b[1]) * n + i[0] + b[0]) : NaN
    if (Number.isFinite(v)) {
      sum += w * v
      weight += w
    }
  }
  return weight > 1e-3 ? sum / weight : NaN
}

/** 切り欠き・3 断面の図で、視線が初めに当たる点と、そこの値（シェーダーと同じ進め方）。当たらなければ null */
export function solidHit(
  ray: THREE.Ray,
  u: VolumeUniforms,
  mesh: { n: number; values: Float32Array | Uint16Array; unit?: number; edge?: Float32Array },
): { point: THREE.Vector3; value: number; t: number } | null {
  const [lo, hi, n] = [u.uBoxMin.value, u.uBoxMax.value, mesh.n]
  const values = mesh.edge && mesh.values instanceof Float32Array ? fillOutside(mesh.values, n) : mesh.values
  if (values instanceof Float32Array && values.length !== n ** 3) return null
  const read = values instanceof Uint16Array ? (i: number) => THREE.DataUtils.fromHalfFloat(values[4 * i]) * (mesh.unit ?? 1) : (i: number) => values[i]
  const at = (t: number) => ray.at(t, new THREE.Vector3())
  const frac = (p: THREE.Vector3) => (['x', 'y', 'z'] as const).map((k) => (p[k] - lo[k]) / (hi[k] - lo[k]))
  const cell = Math.max(hi.x - lo.x, hi.y - lo.y, hi.z - lo.z) / (n - 1)
  const { edge } = mesh
  const inside = (t: number) => {
    const p = at(t)
    if (u.uCutOn.value > 0.5 && u.uCut.value.x * p.x + u.uCut.value.y * p.y + u.uCut.value.z * p.z + u.uCut.value.w < 0) return false
    return edge ? sample((i) => edge[i], n, frac(p)) < 0 : Number.isFinite(sample(read, n, frac(p)))
  }
  let [tn, tf] = [0, Infinity]
  for (const k of ['x', 'y', 'z'] as const) {
    const [a, b] = [(u.uRayMin.value[k] - ray.origin[k]) / ray.direction[k], (u.uRayMax.value[k] - ray.origin[k]) / ray.direction[k]]
    tn = Math.max(tn, Math.min(a, b))
    tf = Math.min(tf, Math.max(a, b))
  }
  if (!(tf > tn)) return null
  if (u.uPlanes.value > 0.5) {
    const t = (['x', 'y', 'z'] as const)
      .map((k) => (u.uOpenAt.value[k] - ray.origin[k]) / ray.direction[k])
      .filter((s) => s > tn && s < tf && inside(s))
      .sort((a, b) => a - b)[0]
    if (t === undefined) return null
    const point = at(t)
    const value = sample(read, n, frac(point))
    return Number.isFinite(value) ? { point, value, t } : null
  }
  let [c0, c1] = [tf, tf]
  if (u.uOpenSide.value.x !== 0) {
    let [o0, o1] = [tn, tf]
    for (const k of ['x', 'y', 'z'] as const) {
      const a = (u.uOpenAt.value[k] - ray.origin[k]) / ray.direction[k]
      if (ray.direction[k] * u.uOpenSide.value[k] > 0) o0 = Math.max(o0, a)
      else o1 = Math.min(o1, a)
    }
    if (o1 > o0) [c0, c1] = [o0, o1]
  }
  for (const [a, b] of [[tn, Math.min(tf, c0)], [c1 + 1e-4 * cell, tf]]) {
    if (b - a < 1e-3 * cell) continue
    for (let t = a, was = a; t <= b; was = t, t += 0.5 * cell) {
      if (!inside(t)) continue
      let [out, hit] = [was, t]
      if (t > a) for (let k = 0; k < 12; k++) inside((out + hit) / 2) ? (hit = (out + hit) / 2) : (out = (out + hit) / 2)
      const point = at(hit)
      const value = sample(read, n, frac(point))
      return Number.isFinite(value) ? { point, value, t: hit } : null
    }
  }
  return null
}

/** 透かしの図で、視線が初めに当たる殻（目盛りの値の面）。値は、その目盛り */
export function levelHit(ray: THREE.Ray, u: VolumeUniforms, mesh: { n: number; values: Float32Array | Uint16Array; unit?: number; edge?: Float32Array }): { point: THREE.Vector3; value: number; t: number } | null {
  const n = mesh.n
  const levels = u.uShells.value.subarray(0, u.uShellCount.value)
  if (levels.length === 0 || (mesh.values instanceof Float32Array && mesh.values.length !== n ** 3)) return null
  const values = mesh.edge && mesh.values instanceof Float32Array ? fillOutside(mesh.values, n) : mesh.values
  const read = values instanceof Uint16Array ? (i: number) => THREE.DataUtils.fromHalfFloat(values[4 * i]) * (mesh.unit ?? 1) : (i: number) => values[i]
  const [lo, hi, r0, r1] = [u.uBoxMin.value, u.uBoxMax.value, u.uRayMin.value, u.uRayMax.value]
  const at = (t: number) => ray.at(t, new THREE.Vector3())
  const value = (t: number) => {
    const p = at(t)
    if (u.uCutOn.value > 0.5 && u.uCut.value.x * p.x + u.uCut.value.y * p.y + u.uCut.value.z * p.z + u.uCut.value.w < 0) return NaN
    const q = (['x', 'y', 'z'] as const).map((k) => (p[k] - lo[k]) / (hi[k] - lo[k]))
    return mesh.edge && !(sample((i) => mesh.edge![i], n, q) < 0) ? NaN : sample(read, n, q)
  }
  let [tn, tf] = [0, Infinity]
  for (const k of ['x', 'y', 'z'] as const) {
    const [a, b] = [(r0[k] - ray.origin[k]) / ray.direction[k], (r1[k] - ray.origin[k]) / ray.direction[k]]
    tn = Math.max(tn, Math.min(a, b))
    tf = Math.min(tf, Math.max(a, b))
  }
  const dt = (0.5 * Math.max(hi.x - lo.x, hi.y - lo.y, hi.z - lo.z)) / (n - 1)
  let was = value(tn)
  for (let t = tn; t < tf; t += dt) {
    const now = value(Math.min(t + dt, tf))
    const level = Number.isFinite(was) && Number.isFinite(now) ? (now > was ? levels.find((v) => v > was && v <= now) : levels.findLast((v) => v <= was && v > now)) : undefined
    if (level !== undefined) {
      const s = Math.min(1, Math.max(0, (level - was) / (now - was)))
      return { point: at(t + s * dt), value: Number(level.toPrecision(6)), t: t + s * dt }
    }
    was = now
  }
  return null
}
