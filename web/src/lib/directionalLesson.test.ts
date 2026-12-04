// directionalLesson.ts のテスト（文書 2 の W2: 方向微分の学習表示）。実行: npm test
// 標本は計算エンジン（core/src/directional.rs の lesson。テストは core/tests/directional.rs）と同じ作り方で、ここで作る
import { atSample, initialTheta, withReport, lessonData, lessonFeatures, rightSlopeAt, sectionCurve, sectionPlane, slopeAt, slopeGraph, tangentSegments, wrapAngle } from './directionalLesson.ts'
import type { DirectionalLessonData } from './types.ts'

let failures = 0
function check(name: string, ok: boolean, detail: unknown = '') {
  if (!ok) {
    failures++
    console.log(`NG  ${name}  ${JSON.stringify(detail)}`)
  }
}
const near = (a: number, b: number, tol: number) => Math.abs(a - b) <= tol

const ANGLES = 72
const STEPS = 65
const angle = (j: number) => ((5 * j) * Math.PI) / 180

/** エンジンと同じ並びの標本を作る（f・点・向き・傾きの決め方を渡す） */
function flat(
  f: (x: number, y: number) => number,
  a: [number, number],
  u: [number, number],
  radius: number,
  gradient: [number, number] | null,
  slope: (t: number) => number,
  right: (t: number) => number = slope,
): number[] {
  const values: number[] = []
  for (let j = 0; j < ANGLES; j++) {
    const c = Math.cos(angle(j))
    const s = Math.sin(angle(j))
    for (let k = 0; k < STEPS; k++) {
      const r = -radius + (2 * radius * k) / (STEPS - 1)
      values.push(f(a[0] + r * c, a[1] + r * s))
    }
  }
  const slopes = Array.from({ length: ANGLES }, (_, j) => slope(angle(j)))
  const rights = Array.from({ length: ANGLES }, (_, j) => right(angle(j)))
  return [radius, a[0], a[1], f(a[0], a[1]), u[0], u[1], gradient ? 1 : 0, gradient?.[0] ?? NaN, gradient?.[1] ?? NaN, ANGLES, STEPS, ...values, ...slopes, ...rights]
}

// ---- x²y、点 (1, 2)、u = (3, 4)/5: ∇f = (4, 1) ----
const x2y = (x: number, y: number) => x * x * y
const smooth = lessonData(flat(x2y, [1, 2], [0.6, 0.8], 1.5, [4, 1], (t) => 4 * Math.cos(t) + Math.sin(t))) as DirectionalLessonData
check('読める', !!smooth && smooth.values.length === ANGLES * STEPS && smooth.slopes.length === ANGLES && smooth.right.length === ANGLES)
check('形の合わない並びは読まない', lessonData([1, 2, 3]) === undefined && lessonData([]) === undefined)
check('最初の θ は式の向き', near(initialTheta(smooth), Math.atan2(0.8, 0.6), 1e-15))

// 完了の条件: 最大 √17 = 4.1231056256（θ = atan2(1, 4) = 0.2449786631）、0 になる所 1.8157749899 と 4.9573676435（10⁻⁶）
const feat = lessonFeatures(smooth)
check('式から正確に', feat.exact && !feat.oneSided)
check('最大の値 √17', near(feat.max?.value ?? NaN, 4.1231056256, 1e-6), feat.max)
check('最大の向き atan2(1, 4)', near(feat.max?.theta ?? NaN, 0.2449786631, 1e-6), feat.max)
check('最小は反対の向きで −√17', near(feat.min?.value ?? NaN, -Math.sqrt(17), 1e-12) && near(feat.min?.theta ?? NaN, 0.2449786631 + Math.PI, 1e-6), feat.min)
check('0 は 2 つ', feat.zeros.length === 2, feat.zeros)
check('0 の向き 1', near(feat.zeros[0], 1.8157749899, 1e-6), feat.zeros)
check('0 の向き 2', near(feat.zeros[1], 4.9573676435, 1e-6), feat.zeros)
check('0 の向きで傾き 0', feat.zeros.every((t) => near(slopeAt(smooth, t), 0, 1e-12)))
check('いちばん急な向きで傾き √17', near(slopeAt(smooth, 0.2449786631), Math.sqrt(17), 1e-9))
// 傾きのグラフは、式の向き (3, 4)/5 で W0・W1 の値 3.2
check('式の向きの値 3.2', near(slopeAt(smooth, initialTheta(smooth)), 3.2, 1e-12))
// 向きを回すと値が変わる
check('向きで値が変わる', !near(slopeAt(smooth, 0), slopeAt(smooth, 1), 1e-3))

// 完了の条件: 切り口の点が曲面の上（標本の θ_j で |z − f| < 10⁻¹²）
let worst = 0
for (let j = 0; j < ANGLES; j++) {
  const pts = sectionCurve(smooth, angle(j))
  check(`点の数 θ_${j}`, pts.length === 3 * STEPS)
  for (let i = 0; i < pts.length; i += 3) worst = Math.max(worst, Math.abs(pts[i + 2] - x2y(pts[i], pts[i + 1])))
}
check('切り口の点が曲面の上', worst < 1e-12, worst)
// 切り口の曲線は点 a を通る（r = 0 は点 32）
const mid = sectionCurve(smooth, 0.7).slice(3 * 32, 3 * 33)
check('真ん中は点 a', near(mid[0], 1, 1e-15) && near(mid[1], 2, 1e-15) && near(mid[2], 2, 1e-12), mid)

// 完了の条件: 接線の傾きがパネルの値と 10⁻⁹ で一致（どの θ でも。標本の間も）
for (const t of [0, 0.1, 0.2449786631, 1, 1.8157749899, 2.5, 3.3, 4.4, 5.9, 6.28]) {
  const seg = tangentSegments(smooth, t)
  check(`接線は 1 本 θ = ${t}`, seg.length === 6)
  const run = Math.hypot(seg[3] - seg[0], seg[4] - seg[1])
  const tangentSlope = (seg[5] - seg[2]) / run
  check(`接線の傾き θ = ${t}`, near(tangentSlope, slopeAt(smooth, t), 1e-9), [tangentSlope, slopeAt(smooth, t)])
  // 接線は点 (a, f(a)) を通る（両端の真ん中）
  check(`接線が点を通る θ = ${t}`, near((seg[2] + seg[5]) / 2, 2, 1e-12) && near((seg[0] + seg[3]) / 2, 1, 1e-12))
  // 接線の向きは û = (cos θ, sin θ)
  check(`接線の向き θ = ${t}`, near((seg[3] - seg[0]) / run, Math.cos(t), 1e-12) && near((seg[4] - seg[1]) / run, Math.sin(t), 1e-12))
}
// 切り口の平面は縦（4 隅の x, y は 2 組）で、a ± R û
const plane = sectionPlane(smooth, 0, -3, 3)
check('切り口の平面', JSON.stringify(plane) === JSON.stringify([-0.5, 2, -3, 2.5, 2, -3, 2.5, 2, 3, -0.5, 2, 3]), plane)
check('グラフは 361 点', slopeGraph(smooth, false).length === 361)

// 勾配 0（x² + y² の原点）: どの向きでも 0。最大・0 の所の印は出さない
const bowl = lessonData(flat((x, y) => x * x + y * y, [0, 0], [1, 0], 1.5, [0, 0], () => 0)) as DirectionalLessonData
const flatFeat = lessonFeatures(bowl)
check('勾配 0', flatFeat.max === null && flatFeat.min === null && flatFeat.zeros.length === 0 && flatFeat.exact, flatFeat)

// ---- 微分可能でない点: x²y/(x²+y²)（原点は 0）。両側の方向微分は cos²θ sin θ（1 次でない）。標本の補間 ----
const cases = (x: number, y: number) => (x === 0 && y === 0 ? 0 : (x * x * y) / (x * x + y * y))
const d3 = (t: number) => Math.cos(t) ** 2 * Math.sin(t)
const bent = lessonData(flat(cases, [0, 0], [Math.cos(1), Math.sin(1)], 1.5, null, d3)) as DirectionalLessonData
check('標本の向きでは標本の値', near(slopeAt(bent, angle(10)), d3(angle(10)), 1e-15))
check('標本の間は補間', near(slopeAt(bent, 1), d3(1), 2e-3), [slopeAt(bent, 1), d3(1)])
const bentFeat = lessonFeatures(bent)
check('標本から（勾配の向きとは言わない）', !bentFeat.exact && !bentFeat.oneSided)
// cos²θ sin θ の最大は sin θ = 1/√3 の所（2/(3√3) ≈ 0.3849）。5° ごとの標本なので 10⁻² で
check('標本の最大', near(bentFeat.max?.value ?? NaN, 2 / (3 * Math.sqrt(3)), 1e-2), bentFeat.max)
// 0 は θ = 0, π/2, π, 3π/2（cos²θ sin θ = 0）
check('標本の 0', bentFeat.zeros.length === 4 && [0, Math.PI / 2, Math.PI, 1.5 * Math.PI].every((t, i) => near(bentFeat.zeros[i], t, 1e-9)), bentFeat.zeros)
check('標本のグラフは 73 点', slopeGraph(bent, false).length === 73)
// 式に書いた向き θ = 1 では、補間でなく W1 の定義の極限の値（値の欄と同じ。cos²1 sin 1 = 0.24564774821694）
const report = { symbolic: 0, twoSided: 'value', limit: d3(1), right: d3(1), linear: false, shown: 'limit', reason: 'gradient', gradient: 0, direction: NaN, dims: 2, name: 'f' } as const
const bentU = withReport(bent, report)
check('式の向きは W1 の値', near(slopeAt(bentU, 1), 0.24564774821694, 1e-12) && near(rightSlopeAt(bentU, 1 + 2 * Math.PI), 0.24564774821694, 1e-12))
check('ほかの向きは補間のまま', slopeAt(bentU, 1.2) === slopeAt(bent, 1.2))
check('標本の向きか', atSample(bent, angle(7)) && !atSample(bent, 1))
// 両側がある向きの接線は 1 本（傾きは補間した値）
const bentTangent = tangentSegments(bent, 1)
check('接線は 1 本', bentTangent.length === 6 && near((bentTangent[5] - bentTangent[2]) / 3, slopeAt(bent, 1), 1e-12))

// ---- 片側だけ: |x| + |y| の原点。両側は無く（NaN）、片側は |cos θ| + |sin θ| ----
const corner = lessonData(flat((x, y) => Math.abs(x) + Math.abs(y), [0, 0], [Math.cos(1), Math.sin(1)], 1.5, null, () => NaN, (t) => Math.abs(Math.cos(t)) + Math.abs(Math.sin(t)))) as DirectionalLessonData
check('両側は無い', Number.isNaN(slopeAt(corner, 1)))
check('片側はある', near(rightSlopeAt(corner, angle(12)), Math.abs(Math.cos(angle(12))) + Math.abs(Math.sin(angle(12))), 1e-15))
const cornerFeat = lessonFeatures(corner)
check('いちばん大きい向きは 4 つ（45°・135°・225°・315°）', cornerFeat.maxTies === 3 && near(cornerFeat.max?.value ?? NaN, Math.SQRT2, 1e-12), cornerFeat)
check('正弦波は最大 1 つ、cos²θ sin θ は 35° と 145° の 2 つ', feat.maxTies === 0 && bentFeat.maxTies === 1, [feat.maxTies, bentFeat.maxTies])
check('片側の列でグラフ', cornerFeat.oneSided && !cornerFeat.exact && cornerFeat.zeros.length === 0, cornerFeat)
// 接線は半分ずつ 2 本（r ≥ 0 は D⁺(θ)、r ≤ 0 は D⁺(θ + π)。どちらも上に折れる）
const halves = tangentSegments(corner, angle(12))
check('半分の接線 2 本', halves.length === 12, halves)
const up = (seg: number[], o: number) => (seg[o + 5] - seg[o + 2]) / Math.hypot(seg[o + 3] - seg[o], seg[o + 4] - seg[o + 1])
check('前の半分の傾き', near(up(halves, 0), rightSlopeAt(corner, angle(12)), 1e-12))
check('後ろの半分の傾き', near(up(halves, 6), rightSlopeAt(corner, angle(12) + Math.PI), 1e-12))
check('wrapAngle', near(wrapAngle(-0.5), 2 * Math.PI - 0.5, 1e-15) && wrapAngle(2 * Math.PI) === 0)

if (failures > 0) throw new Error(`directionalLesson.ts: ${failures} 件失敗`)
console.log('directionalLesson.ts: すべて成功')
