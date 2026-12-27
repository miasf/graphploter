// valueColor.ts のテスト（文書 10 の SL3）。GLSL（COLORMAP_GLSL + VALUE_COLOR_GLSL）を glslEval で JS の数のまま計算し、
// JS の valueColor と同じ色かを確かめる。範囲の両端・真ん中・範囲の外で、viridis・turbo・式の色の明暗
import { COLORMAP_GLSL, RAMP_GLSL, COLORMAP_INDEX, VALUE_COLOR_GLSL, levelStep, validRange, valueColor, valueGradient, type ValueColormap } from './valueColor.ts'
import { glslProgram } from './glslEval.ts'

function check(actual: unknown, expected: unknown, msg = '') {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) {
    throw new Error(`${msg} ${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
  }
}
function ok(cond: boolean, msg: string) {
  if (!cond) throw new Error(msg)
}

// 選んだ配色の表はテクスチャなので、ここでは読む所だけ差し替える（表の色は valueRamp.test.ts と画面で確かめる）
if (!COLORMAP_GLSL.includes(RAMP_GLSL)) throw new Error('配色の表の GLSL が見つからない')
const glsl = glslProgram(COLORMAP_GLSL.replace(RAMP_GLSL, 'vec3 cmapRamp(float t) { return vec3(t); }\n') + VALUE_COLOR_GLSL)
check(glsl.call('colormap', 0.25, 7, [0, 0, 0]), [0.25, 0.25, 0.25], '選んだ配色の番号')

// 解釈器そのものの確かめ（成分の取り出し・広げ方・繰り返し・三項演算子）
{
  const p = glslProgram(`
    float f(float x) { float s = 0.0, k = 2.0; for (int i = 0; i < 3; i++) s += x * k; return s > 5.0 ? s : -s; }
    vec3 g(vec3 v) { vec4 w = vec4(v, 1.0); w.x = 9.0; return w.zyx * 2.0 + 1.0; }
  `)
  check(p.call('f', 1), 6)
  check(p.call('f', 0.5), -3)
  check(p.call('g', [1, 2, 3]), [7, 5, 19])
}

const RANGES: [number, number][] = [
  [0, 1],
  [-6.75, 0.97],
  [-5, 5],
  [2, 2], // 幅 0: 真ん中の色
]
const BASES: [number, number, number][] = [
  [0.05, 0.3, 0.9], // 青
  [0.9, 0.2, 0.05], // 赤
  [0.5, 0.5, 0.5], // 灰
]
// facing: ベクトル場の断面の面に垂直な成分（文書 10 の SL8）
const MAPS: ValueColormap[] = ['viridis', 'turbo', 'shade', 'facing']

let n = 0
for (const which of MAPS) {
  for (const range of RANGES) {
    const [lo, hi] = range
    const mid = (lo + hi) / 2
    const w = hi - lo || 1
    // 両端・真ん中・1/4・範囲の外（下・上）
    for (const v of [lo, hi, mid, lo + w / 4, lo - w, hi + 3 * w]) {
      for (const base of BASES) {
        const g = glsl.call('valueColor', v, [...range], COLORMAP_INDEX[which], [...base]) as number[]
        const j = valueColor(v, range, which, base)
        ok(g.length === 3, 'GLSL の色が 3 成分でない')
        for (let k = 0; k < 3; k++) {
          ok(Math.abs(g[k] - j[k]) <= 1e-9, `${which} ${JSON.stringify(range)} v=${v} base=${base}: GLSL ${g} と JS ${j}`)
          ok(j[k] >= 0 && j[k] <= 1, `${which}: 色が 0〜1 の外 ${j}`)
        }
        n++
      }
    }
  }
}
ok(n === MAPS.length * RANGES.length * 6 * BASES.length, '数')

// 範囲の外は端の色（範囲で切る）
for (const which of MAPS) {
  check(valueColor(-100, [0, 1], which, BASES[0]), valueColor(0, [0, 1], which, BASES[0]), `${which} 下`)
  check(valueColor(100, [0, 1], which, BASES[0]), valueColor(1, [0, 1], which, BASES[0]), `${which} 上`)
}
// facing の端と真ん中（SL8）: 奥（−）は青、手前（+）は赤、0 は灰（どの成分も同じ）
{
  const [r0, g0, b0] = valueColor(-1, [-1, 1], 'facing', BASES[0])
  const [r1, g1, b1] = valueColor(1, [-1, 1], 'facing', BASES[0])
  const [rm, gm, bm] = valueColor(0, [-1, 1], 'facing', BASES[0])
  ok(b0 > 3 * r0 && b0 > 3 * g0, `facing の奥（−）は青 ${[r0, g0, b0]}`)
  ok(r1 > 5 * g1 && r1 > 5 * b1, `facing の手前（+）は赤 ${[r1, g1, b1]}`)
  ok(Math.abs(rm - gm) < 1e-9 && Math.abs(gm - bm) < 1e-9 && rm > 0.1 && rm < 0.4, `facing の 0 は中くらいの灰 ${[rm, gm, bm]}`)
}
// viridis の端（多項式の近似の端の色: 紫と黄）
{
  const [r0, g0, b0] = valueColor(0, [0, 1], 'viridis', BASES[0])
  const [r1, g1, b1] = valueColor(1, [0, 1], 'viridis', BASES[0])
  ok(b0 > r0 && b0 > g0, `viridis の下の端は紫 ${[r0, g0, b0]}`)
  ok(r1 > b1 && g1 > b1, `viridis の上の端は黄 ${[r1, g1, b1]}`)
}

// 等値線の既定の間隔（D9）: 色の範囲をおよそ 10 本に、1・2・5 × 10ⁿ
check(levelStep([0, 1]), 0.1)
check(levelStep([-6.75, 0.97]), 1)
check(levelStep([-5, 5]), 1)
check(levelStep([0, 0.003]), 0.0002)
check(levelStep([0, 300]), 20)
check(levelStep([1, 1]), 0)
check(levelStep(null), 0)
for (const r of [[0, 1], [-3, 7], [0, 1e-5], [-1e6, 3e6]] as [number, number][]) {
  const k = (r[1] - r[0]) / levelStep(r)
  ok(k >= 4 && k <= 25, `${r}: ${k} 本`)
}

// 手で書いた色の範囲（保存データ）
check(validRange([0, 1]), [0, 1])
check(validRange([1, 0]), undefined)
check(validRange([0, NaN]), undefined)
check(validRange('0,1'), undefined)
check(validRange(undefined), undefined)

// 色の帯は 16 点の linear-gradient
ok(/^linear-gradient\(to right, (#[0-9a-f]{6} [\d.]+%, ){15}#[0-9a-f]{6} 100\.0%\)$/.test(valueGradient('viridis', '#3366cc')), valueGradient('viridis', '#3366cc'))

console.log('valueColor.test.ts: ok')
