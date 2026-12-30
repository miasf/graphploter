// 定義域に描いた線の像（lineImage.ts）: 手計算の像・切れ目と比べる。式は JS で書いた関数（計算エンジンとのつなぎは lineImageSource.test.ts）
import { clipSegment, imageWindow, LINE_COLORS, nextColor, savedLines, tidy, Tracer, type Image, type Point, type Values } from './lineImage.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}
const near = (name: string, got: number, want: number, tol = 1e-9) => { if (!(Math.abs(got - want) <= tol)) check(name, got, want) }

type F = (x: number, y: number) => number[] | null
let calls = 0
let asked = 0
/** 線 p の像を、1 回 most 点ずつで最後まで */
function run(f: F, p: number[], most = 256): Image {
  const t = new Tracer()
  t.add(p)
  ;[calls, asked] = [0, 0]
  const ask = (q: Point[]): Values => { calls++; asked += q.length; return q.map(([x, y]) => f(x, y)) }
  while (t.step(ask, most)) if (calls > 200000) throw new Error('終わらない')
  return t.image(0)
}
const dist = (p: readonly number[], a: readonly number[], b: readonly number[]) => {
  const d = b.map((v, k) => v - a[k])
  const L = d.reduce((s, v) => s + v * v, 0)
  const u = L > 0 ? Math.min(1, Math.max(0, d.reduce((s, v, k) => s + v * (p[k] - a[k]), 0) / L)) : 0
  return Math.hypot(...p.map((v, k) => v - a[k] - u * d[k]))
}
/** 像の折れ線から点までの距離 */
const off = (im: Image, p: readonly number[]) => Math.min(...im.parts.flatMap((part) => part.map((a, i) => dist(p, a, part[i + 1] ?? a))))

// z² : 線 1 → i の像は、z = 1 − t + it なら (1 − 2t) + 2t(1 − t)i
const square: F = (x, y) => [x * x - y * y, 2 * x * y]
{
  const im = run(square, [1, 0, 0, 1])
  check('z² は 1 本', [im.parts.length, im.broken, im.wild, im.done], [1, false, false, true])
  check('z² の両端', [im.parts[0][0], im.parts[0].at(-1)], [[1, 0], [-1, 0]])
  for (const t of [0.1, 0.3, 0.5, 0.77]) near(`z² の像の上の点 t = ${t}`, off(im, [1 - 2 * t, 2 * t * (1 - t)]), 0, 1e-3)
  // 臨界点 0 を通る線: 像は行って戻る。切らない
  const back = run(square, [-1, 0, 1, 0])
  check('臨界点で切らない', [back.parts.length, back.broken], [1, false])
  near('臨界点の像 0 に届く', off(back, [0, 0]), 0, 1e-9)
}
// 1/z: 極 0 を通る線は 2 つに分かれる（通る点が 0 でなくても、0 を含む区間で分ける）
const inverse: F = (x, y) => { const d = x * x + y * y; return d === 0 ? null : [x / d, -y / d] }
for (const [name, p] of [['真ん中が 0', [-1, 0, 1, 0]], ['0 はずれた所', [-1, 0, 0.7, 0]], ['斜め', [-0.3, -0.6, 0.1, 0.2]]] as [string, number[]][]) {
  const im = run(inverse, p)
  check(`1/z ${name}`, [im.parts.length, im.broken, im.wild], [2, true, false])
  // 1/z の像は、外へ向かう 2 本の半直線。原点のそばを通らない（端の像より内側に来ない）
  const ends = [p.slice(0, 2), p.slice(2)].map((q) => 1 / Math.hypot(...q))
  check(`1/z ${name} 原点をまたいでつながない`, off(im, [0, 0]) > 0.99 * Math.min(...ends), true)
}
check('1/z 極を通らない線', (({ parts, broken }) => [parts.length, broken])(run(inverse, [-1, 0.01, 1, 0.01])), [1, false])
// 1/z²: 極の両側が同じ向きに遠ざかる。それでもつながない
check('1/z² は両側が同じ向き', run((x) => (x === 0 ? null : [1 / (x * x), 0]), [-1, 0, 0.9, 0]).parts.length, 2)
{
  // 極の場所を 200 通りに変えても、いつも 2 つ（中点がたまたま弦の上に来る場所がある）
  let bad = 0
  for (let k = 1; k <= 200; k++) {
    const c = -0.9 + (1.8 * ((k * 0.6180339887498949) % 1))
    for (const f of [(x: number) => 1 / (x - c), (x: number) => 1 / (x - c) ** 2, (x: number) => Math.sign(x - c)]) {
      const im = run((x) => (Number.isFinite(f(x)) ? [f(x), x] : null), [-1, 0, 1, 0])
      // 2 つ目の成分は x: どの線も、c の片側だけにある
      if (im.parts.length !== 2 || im.wild || im.parts.some((p) => p.some((v) => v[1] < c) && p.some((v) => v[1] > c))) bad++
    }
  }
  check('極・跳びの場所によらない', bad, 0)
}
// 主値の log z: 負の実軸をまたぐと、虚部が 2π 跳ぶ
const log: F = (x, y) => (x === 0 && y === 0 ? null : [Math.log(Math.hypot(x, y)), Math.atan2(y, x)])
{
  const im = run(log, [-1, 0.5, -1, -0.4])
  check('log の切れ目', [im.parts.length, im.broken, im.wild], [2, true, false])
  near('上から π', im.parts[0].at(-1)![1], Math.PI, 1e-6)
  near('下から −π', im.parts[1][0][1], -Math.PI, 1e-6)
  check('切れ目をまたがない', run(log, [1, 0.5, 1, -0.4]).parts.length, 1)
}
// 主値の √z: 枝分かれの点 0 を通る線は続く（近づき方が √ でも、跳びではない）。負の実軸をまたぐと切れる
const root: F = (x, y) => { const [r, a] = [Math.sqrt(Math.hypot(x, y)), Math.atan2(y, x) / 2]; return [r * Math.cos(a), r * Math.sin(a)] }
check('√z は 0 で続く', run(root, [-1, 0, 0.6, 0]).parts.length, 1)
check('√z の切れ目', run(root, [-1, 0.3, -1.2, -0.3]).parts.length, 2)
check('Re log z は 0 で切れる', [-1, -0.7, -0.123].map((a) => run((x) => (x === 0 ? null : [Math.log(Math.abs(x)), x]), [a, 0, 0.9, 0]).parts.length), [2, 2, 2])
check('∛|x| も続く', run((x) => [Math.cbrt(x), 0], [-1, 0, 0.6, 0]).parts.length, 1)
// 値の無い所: √(1 − x² − y²) は単位円の中だけ。縁 (±1, 0) まで詰める
{
  const cap: F = (x, y) => (x * x + y * y > 1 ? null : [x, y, Math.sqrt(1 - x * x - y * y)])
  const im = run(cap, [-2, 0, 0, 0, 2, 0])
  check('半球の中だけ', [im.parts.length, im.broken], [1, true])
  near('左の縁', im.parts[0][0][0], -1, 1e-8)
  near('右の縁', im.parts[0].at(-1)![0], 1, 1e-8)
  check('全部が外', run(cap, [2, 0, 3, 0]), { parts: [], broken: true, wild: false, done: true })
}
// 1 つの成分だけの跳びでも、全部の成分の線を分ける（ℂ → ℂ²）
{
  const pair: F = (x, y) => [x, y, ...log(x, y)!]
  check('ℂ² の 2 つ目だけ跳ぶ', run(pair, [-1, 0.5, -1, -0.4]).parts.length, 2)
  // 大きさの違う成分: 1000 倍の成分に隠れない
  check('小さい成分の跳び', run((x) => [1000 * x, 0, x < 0.3 ? 0 : 0.001, 0], [0, 0, 1, 0]).parts.length, 2)
  check('遠い値の上の小さな跳び', run((x) => [1e4 + (x < 0.3 ? 0 : 0.01), x], [0, 0, 1, 0]).parts.length, 2)
}
// ℝ² → ℝ³（成分が奇数）: トーラスの (u, v) = (0, 0) → (π, 0) は、半径 3 の半円
{
  const torus: F = (u, v) => [(2 + Math.cos(v)) * Math.cos(u), (2 + Math.cos(v)) * Math.sin(u), Math.sin(v)]
  const im = run(torus, [0, 0, Math.PI, 0])
  near('トーラス 端', im.parts[0].at(-1)![0], -3)
  near('トーラス 途中', off(im, [0, 3, 0]), 0, 3e-3)
  check('トーラス 1 本', im.parts.length, 1)
}
// 果てしない振動: 止まり、描ききれないと言う。桁落ちの揺れは振動ではない
{
  const im = run((x) => (x === 0 ? null : [x, Math.sin(1 / x)]), [-0.001, 0, 0.9, 0])
  check('sin(1/x)', [im.wild, im.done], [true, true])
  check('桁落ちの揺れ', (({ parts, wild }) => [parts.length, wild])(run((x) => [x + 1e8 - 1e8, Math.cos(x) ** 2 + Math.sin(x) ** 2 - 1], [0, 0, 1, 0])), [1, false])
  check('定数', (({ parts, wild }) => [parts.length, wild])(run(() => [2, 3], [0, 0, 1, 0])), [1, false])
}
// 分け方を変えても同じ答え。描いた点は間引かない
{
  const p = Array.from({ length: 400 }, (_, k) => [Math.cos(k / 40) * (1 + k / 300), Math.sin(k / 40)]).flat()
  const all = run(square, p, 1e9)
  const [n, c] = [asked, calls]
  for (const most of [1, 7, 256]) check(`1 回 ${most} 点ずつ`, run(square, p, most), all)
  check('頼む回数は増え、点の数は同じ', [run(square, p, 64).done, asked === n, calls > c], [true, true, true])
  for (let k = 0; k < p.length; k += 2) if (!all.parts[0].some((v) => v[0] === square(p[k], p[k + 1])![0])) check('描いた点が像に残る', k, '全部')
  // 描きながら足しても、後からまとめても同じ
  const t = new Tracer()
  t.add()
  const ask = (q: Point[]): Values => q.map(([x, y]) => square(x, y))
  for (let k = 0; k < p.length; k += 10) { t.append(0, p.slice(k, k + 10)); t.step(ask, 40) }
  while (t.step(ask, 40));
  check('描きながら', t.image(0), all)
}
{
  // 範囲を決める点は、極のそばで足した点を含まない
  const t = new Tracer()
  t.add([-1, 0, 0.9, 0])
  while (t.step((q) => q.map(([x, y]) => inverse(x, y))));
  check('範囲の点は 5 つ', t.even(0).map((v) => v && +v[0].toFixed(3)), [-1, 1.111, -1.905, -20, 2.353])
}
check('点 1 つ', run(square, [2, 1]).parts, [[[3, 4]]])
check('値の無い点 1 つ', run(inverse, [0, 0]), { parts: [], broken: true, wild: false, done: true })
check('同じ点が続く', run(square, [1, 1, 1, 1, 2, 1]).parts.length, 1)

// 範囲
check('範囲は原点を真ん中に', imageWindow([[3, 1], [-2, 2]], 0), { x: [-5, 5], y: [-5, 5] })
check('描き足しても変わらない', imageWindow([[3, 1], [-2, 2], [4, 4]], 0), imageWindow([[3, 1], [-2, 2]], 0))
check('極のそばの値に引かれない', imageWindow([...Array.from({ length: 40 }, (_, k) => [k / 20, 0]), [1e9, 0]], 0).x[1] < 20, true)
check('3 つ目の成分だけ', imageWindow([[0, 0, 3], [0, 0, -1]], 2, 0.5), { x: [-5, 5], y: [-2.5, 2.5] })
{
  const w = imageWindow([[1000, 1000], [1000.2, 1000.1]], 0)
  check('原点から遠い小さな像', [w.x[0] < 1000 && w.x[1] > 1000.2, w.x[1] - w.x[0] < 2, w.y[0] < 1000 && w.y[1] > 1000.1], [true, true, true])
}
check('値が無い', imageWindow([null], 0), { x: [-1, 1], y: [-1, 1] })
const box = { x: [-1, 1], y: [-1, 1] } as { x: [number, number]; y: [number, number] }
check('線分を切る', [clipSegment([-3, 0], [3, 0], box), clipSegment([0, 0], [0.5, 0.5], box), clipSegment([2, 2], [3, 0], box), clipSegment([0, 0], [0, 5], box)], [[[-1, 0], [1, 0]], [[0, 0], [0.5, 0.5]], null, [[0, 0], [0, 1]]])

// 保存・色
const kept = { open: true as const, strokes: [{ color: '#2d70b3', p: [0, 0, 1, 2] }] }
check('開き直す', savedLines(JSON.parse(JSON.stringify(kept))), kept)
check('壊れた線は落とす', savedLines({ strokes: [{ color: 'red', p: [1, 2] }, { color: '#112233', p: [1] }, { p: [1, null] }, 3] }), { strokes: [{ color: LINE_COLORS[0], p: [1, 2] }] })
check('空なら無し', [savedLines(undefined), savedLines({ strokes: [] })], [undefined, undefined])
check('色は使っていないものから', [nextColor([]), nextColor([{ color: LINE_COLORS[0], p: [] }]), nextColor([{ color: LINE_COLORS[1], p: [] }])], [LINE_COLORS[0], LINE_COLORS[1], LINE_COLORS[0]])
check('丸め', [tidy(0.123456789, 10), tidy(-3.3333333, 10)], [0.123, -3.333])

if (failures) throw new Error(`${failures} 個が落ちた`)
console.log('lineImage: ok')
