import { complexLetters, cutPair, fullPoints, pairsOf, planesOf, roundCuts, sampling, samplingText, setText, solveSet, solveSetSteps, type Batch, type HiddenSet } from './hiddenSets.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const r2 = (v: number) => +v.toFixed(2) || 0
const batch = (f: (p: number[]) => number): Batch => (ps) => ps.map(f)
const R = (k: number): [number, number][] => Array.from({ length: k }, () => [-3, 3])
const brief = (s: ReturnType<typeof solveSet>, f: (p: number[]) => number) => s && [s.kind, s.box.map((b) => b.map(r2)), s.example ? Math.abs(f(s.example)) < 1e-6 : null]

// 標本の段の数（計算エンジンの sample_combos と同じ上限 4096 組）
check('段の数（core/src/mesh.rs のテスト combos と同じ表）', [1, 2, 3, 4, 5, 6, 7, 8, 12].map((k) => sampling(k).per), [24, 25, 15, 7, 5, 4, 3, 2, 2])
check('段の数の文', [samplingText(2), samplingText(7)], ['標本 1 座標 25 段', '標本 1 座標 3 段（5 段から減らした。組は 4096 まで）'])
check('組の数は 4096 まで', [1, 2, 3, 4, 5, 6, 7, 8, 12].every((k) => sampling(k).per ** k <= 4096), true)

{
  const f = (p: number[]) => p[0] ** 2 + p[1] ** 2 - 1
  check('円', brief(solveSet(batch(f), R(2), '='), f), ['curve', [[-1, 1], [-1, 1]], true])
}
{
  const f = (p: number[]) => (p[0] - 0.4) ** 2 + p[1] ** 2 + p[2] ** 2 - 4
  check('球面', brief(solveSet(batch(f), R(3), '='), f), ['surface', [[-1.6, 2.4], [-2, 2], [-2, 2]], true])
}
{
  const f = (p: number[]) => (p[0] - 0.37) ** 2 + (p[1] + 1.21) ** 2
  const s = solveSet(batch(f), R(2), '=')!
  check('触れるだけの 1 点', [s.kind, s.example!.map(r2)], ['point', [0.37, -1.21]])
}
{
  // 格子の間に隠れる小さな輪
  const f = (p: number[]) => (p[0] - 0.37) ** 2 + (p[1] + 1.21) ** 2 - 1e-4
  check('小さな輪', solveSet(batch(f), R(2), '=')!.kind, 'curve')
}
check('空', solveSet(batch((p) => p[0] ** 2 + p[1] ** 2 + 1), R(2), '=')!.kind, 'none')
check('極は解でない', solveSet(batch((p) => 1 / (p[0] - 0.123)), R(2), '=')!.kind, 'none')
{
  const s = solveSet(batch((p) => p[0] ** 2 + p[1] ** 2 + p[2] ** 2 - 4), R(3), '≤')!
  check('不等式の中身', [s.kind, s.box.map((b) => b.map(r2)), s.example!.map(r2)], ['region', [[-2, 2], [-2, 2], [-2, 2]], [0, 0, 0]])
}
// 触れるだけの点と、小さい正の最小値。式を何倍しても同じ
for (const k of [1, 1e6, 1e-6]) {
  const g = (e: number) => batch((p) => k * ((p[0] - 0.37) ** 2 + (p[1] + 1.21) ** 2 + e))
  check(`触れる・届かない（× ${k}）`, [0, 1e-9, 1e-12].flatMap((e) => (['=', '≤', '<'] as const).map((op) => solveSet(g(e), R(2), op)!.kind)), ['point', 'point', 'none', 'none', 'none', 'none', 'none', 'none', 'none'])
}
check('< と ≤ の中身', (['≤', '<'] as const).map((op) => solveSet(batch((p) => p[0] ** 2 + p[1] ** 2 - 1), R(2), op)!.kind), ['region', 'region'])
check('負の側から触れるだけ: < はほとんど全部、= は 1 点', (['<', '='] as const).map((op) => solveSet(batch((p) => -((p[0] - 0.37) ** 2) - (p[1] + 1.21) ** 2), R(2), op)!.kind), ['region', 'point'])
check('格子の点で触れるだけ', (['=', '≤', '<'] as const).map((op) => solveSet(batch((p) => p[0] ** 2 + p[1] ** 2), R(2), op)!.kind), ['point', 'point', 'none'])
check('飛びは解でない', solveSet(batch((p) => Math.floor(p[0]) + 0.5), R(2), '=')!.kind, 'none')
const set = (kind: HiddenSet['kind'], box: [number, number][], found: number[][]): HiddenSet => ({ kind, box, example: found[0] ?? null, found, more: false, basis: 'none', window: [], step: [] })
check('準備待ち', solveSet(() => null, R(2), '='), null)
check('文: 面', setText(set('surface', [[-2, 2], [-1, 1.5]], [[0, 1]]), ['w', 'w₂']), { head: '(w, w₂) は曲面。例', example: '(0, 1)', tail: 'およそ w: −2 〜 2、w₂: −1 〜 1.5' })
check('文: 点', setText(set('point', [[1, 1], [2, 2]], [[1, 2]]), ['w', 'w₂']), { head: '見つかった (w, w₂) は 1 点', example: '(1, 2)', tail: '' })
check('文: 空', setText(set('none', [], []), ['w', 'w₂']), { head: '標本では見つからない', example: '', tail: '' })

check('文: 空のときは、標本の間隔も', setText(solveSet(batch(() => 1), R(2), '=')!, ['w', 'w₂']).tail, '間隔 0.15 より小さい部分は、見落とすことがある')
// ---- 計画 NV0・NV1: 隠れた 2 軸の、形と範囲の取り違え ----
const R1: [number, number][] = [[-1, 1], [-1, 1]]
{
  // H1: 格子の隙間（幅 0.05）に丸ごと入る円。例は円の上、範囲は円の幅
  const f = (p: number[]) => (p[0] - 0.025) ** 2 + (p[1] - 0.025) ** 2 - 0.01 ** 2
  const s = solveSet(batch(f), R1, '=')!
  check('H1 隙間の円', [s.kind, s.box.map((b) => b.map((v) => +v.toFixed(3))), Math.abs(f(s.example!)) < 1e-12, s.basis], ['curve', [[0.015, 0.035], [0.015, 0.035]], true, 'sign'])
  const inside = (['<', '≤'] as const).map((op) => solveSet(batch(f), R1, op)!)
  check('H1 の中身', inside.map((s) => [s.kind, s.box.map((b) => b.map((v) => +v.toFixed(3))), f(s.example!) < 0]), Array(2).fill(['region', [[0.015, 0.035], [0.015, 0.035]], true]))
  check('H1 の外側（穴のほかは全部）', solveSet(batch((p) => -f(p)), R1, '<')!.kind, 'region')
  const two = (p: number[]) => Math.min(f(p), (p[0] + 0.526) ** 2 + (p[1] - 0.474) ** 2 - 1e-4)
  check('離れた小さな輪 2 つ', solveSet(batch(two), R1, '=')!.box.map((b) => b.map(r2)), [[-0.54, 0.04], [0.01, 0.48]])
  // 細長い輪・範囲の端にかかる輪・もっと小さい輪
  for (const [cx, cy, a, b] of [[0.026, 0.024, 0.02, 0.001], [0.993, 0.024, 0.012, 0.012], [0.0251, 0.0249, 1e-5, 1e-5], [-0.624, 0.3749, 0.003, 0.02]]) {
    const g = (p: number[]) => ((p[0] - cx) / a) ** 2 + ((p[1] - cy) / b) ** 2 - 1
    const s = solveSet(batch(g), R1, '=')!
    const want = [[cx - a, Math.min(1, cx + a)], [cy - b, cy + b]]
    check(`小さい輪 ${[cx, cy, a, b]}`, [s.kind, Math.abs(g(s.example!)) < 1e-6, s.box.every((r, d) => r.every((v, e) => Math.abs(v - want[d][e]) < 0.15 * [a, b][d]))], ['curve', true, true])
  }
}
{
  // H2: 離れた 2 点。「曲線」と言わない
  const f = (p: number[]) => (p[0] ** 2 - 0.25) ** 2 + p[1] ** 2
  const s = solveSet(batch(f), R1, '=')!
  check('H2 離れた 2 点', [s.kind, s.found.map((p) => p.map(r2)), s.basis], ['points', [[-0.5, 0], [0.5, 0]], 'touch'])
  check('H2 の文', setText(s, ['w', 'w₂']), { head: '見つかった (w, w₂) は 2 点', example: '(−0.5, 0)、(0.5, 0)', tail: '全体の形は未確定' })
  check('H2 ≤ と <', (['≤', '<'] as const).map((op) => solveSet(batch(f), R1, op)!.kind), ['points', 'none'])
  // 格子に乗らない 2 点・3 点
  const g = (p: number[]) => ((p[0] - 0.013) ** 2 - 0.3) ** 2 + (p[1] - 0.217) ** 2
  check('格子に乗らない 2 点', solveSet(batch(g), R1, '=')!.found.map((p) => p.map(r2)), [[-0.53, 0.22], [0.56, 0.22]])
  // 触れるだけの直線は、点の数を言い切らない
  const t = solveSet(batch((p) => (p[1] - 0.217) ** 2), R1, '=')!
  check('触れるだけの直線', [t.kind, t.more, setText(t, ['w', 'w₂']).tail], ['points', true, '全体の形は未確定'])
}
{
  // H3: 正常対照。範囲の正方形と、解の円を取り違えない
  const f = (p: number[]) => p[0] ** 2 + p[1] ** 2 - 1
  const s = solveSet(batch(f), R1, '=')!
  check('H3 円', [s.kind, s.box, Math.abs(f(s.example!)) < 1e-12], ['curve', [[-1, 1], [-1, 1]], true])
  // 格子の点がちょうど零の直線
  check('格子の線の上の直線', solveSet(batch((p) => p[0]), R1, '=')!.kind, 'curve')
}
{
  // 7 つの座標でも、1 度に聞く点は少なく、途中でやめられる
  let [most, sum] = [0, 0]
  const f: Batch = (ps) => { most = Math.max(most, ps.length); sum += ps.length; return ps.map((p) => p.reduce((a, c) => a + c * c, -1)) }
  const run = solveSetSteps(f, Array.from({ length: 7 }, () => [-1, 1] as [number, number]), '=')
  run.next()
  check('最初の区切りまで', [most, sum], [4096, 4096])
  while (!run.next().done);
  check('全部でも 10 万点まで', most === 4096 && sum < 110_000, true)
}

// 点の並びを、2 つの座標だけが変わる組に分ける（計算エンジンには平面ごとに聞く）
check('平面に分ける', planesOf([[0, 0, 5], [1, 0, 5], [1, 2, 5], [0, 0, 6]]), [{ a: 0, b: 1, base: [0, 0, 5], members: [0, 1, 2] }, { a: 0, b: 1, base: [0, 0, 6], members: [3] }].map((p) => p))
check('動く座標が後ろでも 1 枚', planesOf([[1, 2, 0], [1, 2, 1], [1, 2, 2]]).length, 1)
{
  let calls = 0
  const f: Batch = (ps) => { calls += planesOf(ps).length; return ps.map((p) => (p[0] - 0.37) ** 2 + (p[1] + 1.21) ** 2 + (p[2] - 0.9) ** 2) }
  const s = solveSet(f, R(3), '=')!
  check('3 つの座標でも、触れるだけの 1 点', [s.kind, s.example!.map(r2), calls < 150], ['point', [0.37, -1.21, 0.9], true])
}

check('表の値: 真ん中と間隔をきりのよい数に', [roundCuts(0.032, 1.956, 5), roundCuts(-2, 2, 5)], [[0.4, 0.7, 1, 1.3, 1.6], [-1.4, -0.7, 0, 0.7, 1.4]])
check('表の値は範囲の中', roundCuts(3.01, 3.04, 5).every((v) => v > 3.01 && v < 3.04), true)
check('ℂ³ の宣言の文字', [complexLetters('f(x)=x\n(z,w,v)∈ℂ^3', 6), complexLetters('(z,w)∈ℂ^(2)', 4), complexLetters('(z,w)∈ℂ^2', 6), complexLetters('(z,t)∈ℂ×ℝ', 6)], [['z', 'w', 'v'], ['z', 'w'], null, null])

// 2 座標ずつ
check('組: 6・5・7 次元', [pairsOf(6), pairsOf(5), pairsOf(7).length], [[[0, 1], [2, 3], [4, 5]], [[0, 1], [2, 3], [3, 4]], 4])
{
  // 1 点の 5 つの座標を、3 つずつの図 2 枚から
  const full = fullPoints([{ axes: [0, 1, 2], points: Float32Array.of(1, 2, 3, 4, 5, 6) }, { axes: [3, 4, 0], points: Float32Array.of(7, 8, 1, 9, 10, 4) }], 5)
  check('全部の座標', full && [...full], [1, 2, 3, 7, 8, 4, 5, 6, 9, 10])
  check('点の数が合わなければ無し', fullPoints([{ axes: [0, 1, 2], points: Float32Array.of(1, 2, 3) }, { axes: [3, 4, 0], points: Float32Array.of(7, 8, 1, 9, 10, 4) }], 5), null)
}
{
  // 三角形 (w, w₂) = (0,0), (1,0), (0,1) の中の点 (0.25, 0.5)
  const full = Float32Array.of(0, 0, 0, 0, 0, 4, 0, 0, 1, 0, 0, 8, 0, 0, 1)
  check('面を 2 つの座標で切ると点', [cutPair(full, 5, Uint32Array.of(0, 1, 2), 3, 4, 0.25, 0.5, [0, 1, 2]), cutPair(full, 5, Uint32Array.of(0, 1, 2), 3, 4, 0.6, 0.6, [0, 1, 2])], [[[1, 4, 0]], []])
}
if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('hiddenSets: すべて成功')
