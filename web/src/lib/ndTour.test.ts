// 世界の向きの巡回（ndTour.ts・ndTourSave.ts）。期待値は手計算。実行: npm test -- ndTour
import { determinant } from './ndFrame.ts'
import { between, choose3, matrixOf, randomTurn, searchTurn, sampleRows, seconds, target, turnOf, type Matrix } from './ndTour.ts'
import { savedTour, savedTurns } from './ndTourSave.ts'
import { enter, observedAxes, parseView, worldMatrix } from './ndView.ts'

let bad = 0
const check = (name: string, ok: boolean, got?: unknown) => { if (!ok) { bad++; console.error('不合格:', name, JSON.stringify(got)) } }
const same = (name: string, got: unknown, want: unknown) => check(name, JSON.stringify(got) === JSON.stringify(want), got)
const gap = (a: Matrix, b: Matrix) => Math.max(...a.flatMap((r, i) => r.map((v, j) => Math.abs(v - b[i][j]))))
const unit = (n: number): Matrix => Array.from({ length: n }, (_, i) => Array.from({ length: n }, (_, j) => (i === j ? 1 : 0)))
/** 直交のずれ（M Mᵀ と単位行列） */
const skewed = (m: Matrix) => gap(m.map((r) => m.map((s) => r.reduce((a, v, k) => a + v * s[k], 0))), unit(m.length))
const h = Math.SQRT1_2

// ---- 1 区間: 最短の回転 ----
{
  // xw の 90°: 真ん中は 45°
  const to = [[0, 0, 0, -1], [0, 1, 0, 0], [0, 0, 1, 0], [1, 0, 0, 0]]
  const p = between(unit(4), to)
  same('回る面は 1 つ・90°', p.angles.map((a) => Math.round((a * 180) / Math.PI)), [90])
  check('真ん中は 45°', gap(p.at(0.5), [[h, 0, 0, -h], [0, 1, 0, 0], [0, 0, 1, 0], [h, 0, 0, h]]) < 1e-12, p.at(0.5))
  check('両端はちょうど', gap(p.at(0), unit(4)) === 0 && gap(p.at(1), to) === 0)
}
{
  // xy を 60°、zw を −100° 同時に: 1/4 では 15° と −25°
  const two = (a: number, b: number) => matrixOf({ axes: [0, 1, 2] }, { ...enter(4), turn: { '0.1': a, '2.3': b } })
  const p = between(unit(4), two(60, -100))
  same('2 つの面', p.angles.map((a) => Math.round((a * 180) / Math.PI)).sort((a, b) => a - b), [60, 100])
  check('1/4', gap(p.at(0.25), two(15, -25)) < 1e-12, p.at(0.25))
  // 200° は、逆まわりの 160° が近い: 真ん中は −80°
  check('近い方から回る', gap(between(unit(4), two(200, 0)).at(0.5), two(-80, 0)) < 1e-12)
}
check('同じ向きなら動かない', between(unit(5), unit(5)).angles.length === 0 && gap(between(unit(5), unit(5)).at(0.3), unit(5)) === 0)
{
  // 真逆（全部の軸が反対。面の選び方は 1 通りでない）でも、途中が崩れない
  const p = between(unit(4), unit(4).map((r) => r.map((v) => -v)))
  same('真逆は 180° が 2 つ', p.angles.map((a) => Math.round((a * 180) / Math.PI)), [180, 180])
  check('途中も直交', skewed(p.at(0.37)) < 1e-12 && Math.abs(determinant(p.at(0.37)) - 1) < 1e-12)
}
for (let n = 4; n <= 10; n++) for (let k = 0; k < 12; k++) {
  const p = between(randomTurn(5, k, n), randomTurn(5, k + 1, n))
  const longest = Math.hypot(...p.angles) * Math.SQRT2
  let before = p.at(0)
  for (let s = 1; s <= 40; s++) {
    const m = p.at(s / 40)
    if (skewed(m) > 1e-12 || Math.abs(determinant(m) - 1) > 1e-11) check(`${n} 次元の区間 ${k}: 直交で行列式 1`, false, [skewed(m), determinant(m)])
    // 1 コマの動きは、回る速さ（全部の成分の 2 乗の和の平方根で √2 |θ|）を超えない = 跳ばない
    const step = Math.sqrt(m.flatMap((r, i) => r.map((v, j) => (v - before[i][j]) ** 2)).reduce((x, y) => x + y, 0))
    if (step > longest / 40 + 1e-9) check(`${n} 次元の区間 ${k}: 跳ばない`, false, [step, longest / 40])
    before = m
  }
  check(`${n} 次元の区間 ${k}: 角は 180° まで`, p.angles.every((x) => x > 0 && x <= Math.PI + 1e-12))
}

// ---- 向き ⇔ 保存する角 ----
for (const axes of [[0, 1, 2], [0, 3, 5], [4, 1, 0]] as [number, number, number][]) for (const n of [4, 6]) {
  const m = randomTurn(9, n, n)
  const view = { ...enter(n), turn: turnOf(m, { axes }, n) }
  check(`画面の軸 ${axes}・${n} 次元: 角に直しても同じ向き`, gap(matrixOf({ axes }, view), m) < 1e-12)
  // 並びは「画面の 3 本・奥行き・残り」: 1 行目は、画面の横になる座標
  const o = observedAxes({ axes }, n)
  const W = worldMatrix({ axes }, view, 10)
  check('行と列の並び', Math.abs(W[o[0]][o[3]] - m[0][3]) < 1e-12 && Math.abs(W[o[3]][o[1]] - m[3][1]) < 1e-12)
  check('見ていない座標は動かない', W.every((r, i) => o.includes(i) || r.every((v, j) => v === (i === j ? 1 : 0))))
}
same('回していない向きの角は空', turnOf(unit(5), { axes: [0, 1, 2] }, 5), {})

// ---- (ア) 軸を順に入れ替える ----
same('4 本から 3 本', choose3(4), [[0, 1, 2], [0, 2, 3], [1, 2, 3], [0, 1, 3]])
for (const [n, count] of [[4, 4], [5, 10], [6, 20], [10, 120]]) {
  const all = choose3(n)
  same(`${n} 本から 3 本の組は ${count} 通り、重なりなし`, [all.length, new Set(all.map(String)).size], [count, count])
  check(`${n} 本: 隣は 1 本だけの入れ替え（最後から最初も）`, all.every((c, k) => c.filter((x) => !all[(k + 1) % count].includes(x)).length === 1))
}
for (const n of [4, 5, 7]) {
  check(`${n} 次元: 最初は今の軸のまま`, gap(target('axes', 0, 0, n), unit(n)) === 0)
  const all = choose3(n)
  for (let k = 0; k <= all.length + 3; k++) {
    const m = target('axes', 0, k, n)
    // 画面の 3 行に入っている座標が、k 番目の組
    same(`${n} 次元の ${k} 番目に見えている軸`, unit(n).flatMap((_, j) => ([0, 1, 2].some((r) => Math.abs(m[r][j]) === 1) ? [j] : [])), all[k % all.length])
    check('行列式 1', determinant(m) === 1)
    if (k > 0) same('1 区間は 90° が 1 つ', between(target('axes', 0, k - 1, n), m).angles.map((a) => Math.round((a * 180) / Math.PI)), [90])
  }
}

// ---- (イ) 種 ----
check('同じ種・同じ番号は同じ向き', gap(target('seed', 3, 7, 4), target('seed', 3, 7, 4)) === 0)
check('種か番号が違えば違う', gap(target('seed', 3, 7, 4), target('seed', 4, 7, 4)) > 0.01 && gap(target('seed', 3, 7, 4), target('seed', 3, 8, 4)) > 0.01)
{
  // 偏りの目安: 成分の平均 0、2 乗の平均 1/4（4 次元）
  const all = Array.from({ length: 400 }, (_, k) => randomTurn(1, k, 4))
  const mean = (f: (m: Matrix) => number) => all.reduce((s, m) => s + f(m), 0) / 400
  check('偏りがない', Math.abs(mean((m) => m[0][0])) < 0.08 && Math.abs(mean((m) => m[3][2] ** 2) - 0.25) < 0.05, [mean((m) => m[0][0]), mean((m) => m[3][2] ** 2)])
}
check('時間: 90° は 4.5 秒、動かないなら 0', Math.abs(seconds(between(unit(4), target('axes', 0, 1, 4))) - 4.5) < 1e-9 && seconds(between(unit(4), unit(4))) === 0)

// ---- (ウ) 探す ----
{
  // zw 平面の円 (0, 0, cos t, sin t): w を落とすと線分（広がり 1/2）。一番広がるのは円の全体が見える向き（2 乗の平均 1）
  const ring = Array.from({ length: 48 }, (_, k) => [0, 0, Math.cos((k * Math.PI) / 24), Math.sin((k * Math.PI) / 24)])
  const wide = searchTurn(ring, 'spread', { start: unit(4), distance: 0, seed: 1 })
  check('広がり 1/2 → 1', Math.abs(wide.from.spread - 0.5) < 1e-9 && Math.abs(wide.spread - 1) < 1e-9, wide)
  check('始めは、離れた点が線分の上で重なっている', wide.from.overlap > 0)
  const clear = searchTurn(ring, 'clear', { start: unit(4), distance: 0, seed: 1 })
  same('円が見えれば重なりは 0', [clear.overlap, clear.points], [0, 48])
  check('探した数と、向きの正しさ', clear.tried > 300 && skewed(clear.turn) < 1e-9 && Math.abs(determinant(clear.turn) - 1) < 1e-9, clear.tried)
  const again = () => searchTurn(ring, 'clear', { start: unit(4), distance: 6, seed: 2 })
  same('同じ種なら同じ答え', again(), again())
}
{
  // 5 次元で、広がりが 5・2・4・1・3 の軸に並ぶ点: 透視なしなら、画面の 3 本に大きい方の 3 つ（(25 + 16 + 9) × 2/10 = 10）。今は (25 + 4 + 16) × 2/10 = 9
  const cross = [5, 2, 4, 1, 3].flatMap((r, k) => [r, -r].map((v) => unit(5)[k].map((e) => e * v)))
  const got = searchTurn(cross, 'spread', { start: unit(5), distance: 0, seed: 1 })
  check('5 次元の広がり', Math.abs(got.spread - 10) < 1e-9 && Math.abs(got.from.spread - 9) < 1e-9, [got.spread, got.from.spread])
}
{
  // もう一番広がって見えている線は、動かさない
  const line = Array.from({ length: 30 }, (_, k) => [k, 0, 0, 0])
  check('今が一番なら、今の向きのまま', gap(searchTurn(line, 'spread', { start: unit(4), distance: 0, seed: 1 }).turn, unit(4)) === 0)
  // 1 点だけ
  const one = searchTurn([[1, 2, 3, 4]], 'clear', { start: unit(4), distance: 5, seed: 1 })
  same('1 点だけでも止まらない', [one.points, one.overlap, Number.isFinite(one.spread)], [1, 0, true])
}
// 標本: 行ごとに同じだけ。数でない点・範囲の外の点は入れない
same('標本', sampleRows([[[0, 0], [1, 1], [NaN, 0], [2, 2], [9, 0]], [[5, 5]]], 4, (p) => p[0] < 6), [[0, 0], [1, 1], [5, 5]])
same('図が無い', sampleRows([[], []], 10, () => true), [])

// ---- 保存 ----
const turns = [{ name: 'よい向き', n: 4, turn: { '0.3': 30.25 } }]
same('名前の付いた向き', savedTurns(turns), turns)
same('壊れたものは捨てる', savedTurns([{ name: 3, n: 4, turn: {} }, null, { name: 'a', n: 4, turn: { x: 1, '0.3': 'b', '1.3': 5 } }, { name: 'b', n: 40, turn: {} }]), [{ name: 'a', n: 4, turn: { '1.3': 5 } }])
same('無ければ書かない', [savedTurns(undefined) ?? null, savedTurns([]) ?? null, savedTour(undefined) ?? null, savedTour({ kind: 'x' }) ?? null], [null, null, null, null])
const tour = { kind: 'seed' as const, seed: 7, at: 3, t: 0.25, home: { '0.1': 12.5 } }
same('巡りの続き', savedTour(tour), tour)
same('範囲の外の数', savedTour({ kind: 'axes', seed: -1, at: 2.5, t: 7 }), { kind: 'axes', seed: 1, at: 0, t: 0, home: {} })
{
  const view = { ...enter(4), turn: { '0.3': 30 }, turns, tour }
  same('見方と一緒に読み込む', parseView(JSON.parse(JSON.stringify(view))), view)
  same('次元を替えても、名前と戻り先は残る', [enter(5, view).turns, enter(5, view).tour], [turns, tour])
}
if (bad) throw new Error(`${bad} 件失敗`)
console.log('ndTour: すべて成功')
