import { complexLetters, cutPair, fullPoints, pairsOf, planesOf, roundCuts, sampling, setText, solveSet, type Batch } from './hiddenSets.ts'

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
check('段の数', [1, 2, 3, 4, 5].map((k) => sampling(k).per), [24, 25, 15, 7, 5])
check('組の数は 4096 まで', [1, 2, 3, 4, 5].every((k) => sampling(k).per ** k <= 4096), true)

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
check('準備待ち', solveSet(() => null, R(2), '='), null)
check('文: 面', setText({ kind: 'surface', box: [[-2, 2], [-1, 1.5]], example: [0, 1] }, ['w', 'w₂']), { head: '(w, w₂) は曲面。例', example: '(0, 1)', tail: 'およそ w: −2 〜 2、w₂: −1 〜 1.5' })
check('文: 点', setText({ kind: 'point', box: [[1, 1], [2, 2]], example: [1, 2] }, ['w', 'w₂']), { head: '(w, w₂) は 1 点', example: '(1, 2)', tail: '' })
check('文: 空', setText({ kind: 'none', box: [], example: null }, ['w', 'w₂']), { head: '見つからない', example: '', tail: '' })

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
