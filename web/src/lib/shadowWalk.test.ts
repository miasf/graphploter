// 射影と断面を行き来する（shadowWalk.ts）のテスト。実行: npm test -- shadowWalk
import { solveFiber, type Op } from './fiber.ts'
import { changeText, cutText, exactName, fiberAt, fiberParts, findChanges, levelSigns, meshSign, onSection, partsText, sameSign, spotAt, stations, valueText, walkOn, WHOLE, within, type Field, type Sign, type Spot } from './shadowWalk.ts'
import type { P3, Shape } from './shadowSection.ts'

let failures = 0
const round = (v: unknown): unknown => (typeof v === 'number' ? Math.round(v * 1e6) / 1e6 + 0 : Array.isArray(v) ? v.map(round) : v)
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(round(got)) !== JSON.stringify(round(want))) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(round(got))}\n    期待: ${JSON.stringify(round(want))}`)
  }
}

type F4 = (x: number, y: number, z: number, w: number) => number
const field = (g: F4): Field => (p, u, v, at) => at.map(([s, t]) => { const [x, y, z, w] = p.map((c, k) => c + s * u[k] + t * v[k]); return g(x, y, z, w) })
const sphere = field((x, y, z, w) => x * x + y * y + z * z + w * w - 1)
const roots = (s: Spot) => s.fiber.points.map((r) => (r.order === 2 ? [r.t, '触れる'] : r.t))
/** 押した所の上の文（1 画素 = 0.015） */
const say = (s: Spot, op: Op, unit = 1) => partsText(fiberParts(s, op, 'w', unit, -5, 5))
const at = (g: Field, p: P3, op: Op = '='): Spot => { const fiber = fiberAt(g, p, op, -5, 5); return { point: p, rim: fiberAt(g, p, '=', -5, 5).points.some((r) => r.order === 2), fiber } }

// 値の書き方。合うときと、少し違うとき
const names: [number, string][] = [[0, '0'], [-1, '−1'], [0.6, '3/5'], [-0.8, '−4/5'], [Math.sqrt(3) / 2, '√3/2'], [-Math.SQRT1_2, '−√2/2'], [Math.sqrt(3) / 3, '√3/3'], [2 * Math.SQRT2, '2√2'], [0.35, '0.35'], [1 / 3, '1/3']]
check('ちょうどの数', names.map(([v]) => valueText(v)), names.map(([, t]) => t))
// 近い 2 点: 同じ字にしない。ちょうどの小数ならその字
{
  const say = (g: (w: number) => number, lo = -2, hi = 2) => partsText(fiberParts({ fiber: solveFiber((ts) => ts.map(g), lo, hi, '='), rim: false } as never, '=', 'w', 1, lo, hi))
  check('0.0002 だけ離れた 2 点', say((w) => (w - 0.375) ** 2 - 1e-8), 'w = 0.3749 0.3751（2 点）')
  check('π の近くの 2 点', say((w) => (w - Math.PI) ** 2 - 1e-10, 2, 4), 'w = 約 3.14158 約 3.1416（2 点）')
  check('離れた 2 点は 3 桁のまま', say((w) => w * w - Math.PI / 2), 'w = 約 −1.25 約 1.25（2 点）')
}
check('ずれていれば約', [1.000001, 1 + 1e-10, 0.6 + 1e-6, 0.8660254, 0.714142842854285, Math.PI].map((v) => valueText(v)), ['約 1', '約 1', '約 0.6', '約 0.866', '約 0.714', '約 3.14'])
check('合わせた値', [exactName(0.6 + 1e-13)?.value === 0.6, exactName(Math.sqrt(3) / 2 - 1e-13)?.value === Math.sqrt(3) / 2], [true, true])
check('切る値', [cutText(0.6), cutText(-1), cutText(Math.sqrt(3) / 2), cutText(0.123456)], ['0.6', '−1', '√3/2', '約 0.123'])

// 1 点の上の値（x² + y² + z² + w² と 1）。関係 3 種 × 中心・縁・外（手計算）
const O: P3 = [0, 0, 0]
const all = (p: P3) => (['=', '≤', '<'] as const).map((op) => say(at(sphere, p, op), op))
check('中心', all(O), ['w = −1 1（2 点）', '−1 ≤ w ≤ 1（区間・端を含む）', '−1 < w < 1（区間・端を含まない）'])
check('縁', all([1, 0, 0]), ['w = 0（1 点・縁で重なる）', 'w = 0（1 点・縁で重なる）', 'ここには重なっていない（空。縁は含まない）'])
check('縁（座標に丸めがある点）', all([0.48, 0.6, 0.64]), all([1, 0, 0]))
check('外', all([1.1, 0, 0]), Array(3).fill('ここには重なっていない（空）'))
check('中心から 3/5・1/2 の点', [say(at(sphere, [0.6, 0, 0]), '='), say(at(sphere, [0.5, 0, 0]), '=')], ['w = −4/5 4/5（2 点）', 'w = −√3/2 √3/2（2 点）'])
check('縁のすぐ内側は、まだ 2 つ', at(sphere, [Math.sqrt(1 - 1e-8), 0, 0]).fiber.points.length, 2)
check('隙間が小さくても、無いものは無い', say(at(field((x, y, z, w) => x * x + y * y + z * z + (w - 0.3) ** 2 + 1e-11), O), '='), 'ここには重なっていない（空）')
check('区間の外側', say(at(field((x, y, z, w) => 1 - w * w - x * x), O, '≤'), '≤'), 'w ≤ −1、1 ≤ w（2 つの区間・端を含む。−5 〜 5 で調べた）')
check('値の無い所', [say(at(field((x, _y, _z, w) => 1 / (w - 0.3) + x), O), '='), say(at(field((x, _y, _z, w) => 1 / (w - 0.3) + x), O, '<'), '<')], ['見つからなかった（無いとは限らない）w = 3/10 では値が無い（無限大）'.replace('）w', '） w'), 'w < 3/10（区間・端を含まない。−5 〜 5 で調べた） w = 3/10 では値が無い（無限大）'])
check('範囲の中に無い・調べた範囲の全部', [say(at(field((x, _y, _z, w) => w - 7 + x), O), '='), say(at(field((x, _y, _z, w) => w - 7 + x), O, '<'), '<')], ['−5 〜 5 の中には無い', 'w は調べた範囲 −5 〜 5 の全体'])
check('斜めの向き（長さ 2）', partsText(fiberParts(at(sphere, O), '=', 'x + y + z + w', 2, -5, 5)), 'x + y + z + w = −2 2（2 点）')
check('今の値が解の中か', [[-1, 0, 1, 1.001].map((t) => within(at(sphere, O, '≤').fiber, t, 10)), [-1, 0, 1].map((t) => within(at(sphere, O, '<').fiber, t, 10)), [0, 1].map((t) => within(at(sphere, O).fiber, t, 10))], [[true, true, true, false], [false, true, false], [false, true]])

// 押した所の粗さ（1 画素 = 0.015）
const press = (g: Field, p: P3, op: Op = '=') => spotAt(g, p, op, -5, 5, 0.015, 0.05)
const spot = (p: P3) => { const s = press(sphere, p); return [s.rim, s.fiber.points.length, Math.abs(Math.hypot(...s.point) - 1) < 1e-9] }
check('中心の近くは中心へ', [press(sphere, [0.006, -0.01, 0.004]).point, roots(press(sphere, [0.006, -0.01, 0.004]))], [[0, 0, 0], [-1, 1]])
check('縁の 1 画素内側・外側は、縁の上の 1 つ', [spot([0.985 * 0.8, 0.985 * 0.36, 0.985 * 0.48]), spot([1.015 * 0.8, 1.015 * 0.36, 1.015 * 0.48])], [[true, 1, true], [true, 1, true]])
check('縁の値は 0。< なら空', (['=', '≤', '<'] as const).map((op) => say(press(sphere, [0.985 * 0.8, 0.985 * 0.36, 0.985 * 0.48], op), op)), all([1, 0, 0]))
check('縁から 7 画素内側は 2 つ、7 画素外は 0 個', [spot([0.895, 0, 0]), spot([1.105, 0, 0])], [[false, 2, false], [false, 0, false]])
const moved = field((x, y, z, w) => x * x + y * y + z * z + (w - 0.3) ** 2 - 1)
check('ずれた球の縁は 3/10', say(press(moved, [0.99 * 0.8, 0.99 * 0.36, 0.99 * 0.48]), '='), 'w = 3/10（1 点・縁で重なる）')
// 縁に近づくと値が無限大になるだけの式: 縁と言わない
check('縁でないもの', press(field((x, _y, _z, w) => w * w + 1 / (x * x + 0.01)), [0.3, 0, 0]).rim, false)
// 断面から影へ
const back = onSection(sphere, [0.795, 0.004, -0.003], 0.6, -5, 5, 0.015, 0.05)
check('断面の点は、断面の上のきりのよい点へ', [back.point, roots(back)], [[0.8, 0, 0], [-0.6, 0.6]])
const rough = onSection(sphere, [0.5, 0.39, 0.48], 0.6, -5, 5, 0.015, 0.05)
check('きりのよい点が無ければ、断面の上へ寄せる', [Math.abs(Math.hypot(...rough.point) - 0.8) < 1e-12, roots(rough)], [true, [-0.6, 0.6]])
check('赤道 w = 0 の点は 1 つ', roots(onSection(sphere, [0.99, 0.1, 0.02], 0, -5, 5, 0.015, 0.05)), [[0, '触れる']])

// 形の変わる値。断面の目印は、式の符号から手で作る
const rest = async () => {}
async function changes(g: F4, sign: (t: number) => Sign, opt: { open?: boolean; lo?: number; hi?: number; dense?: [number, number]; dot?: (t: number) => P3 | undefined; half?: number } = {}) {
  const w = await findChanges({ lo: opt.lo ?? -5, hi: opt.hi ?? 5, dense: opt.dense ?? [opt.lo ?? -5, opt.hi ?? 5], center: [0, 0, 0], half: opt.half ?? 1.2, field: field(g), open: opt.open, rest, sign: async (t) => ({ sign: sign(t), middle: [0.01, 0.02, 0], dot: opt.dot?.(t) }) })
  return w!.changes.map((c) => [c.t, c.kind, c.sharp, c.pieces])
}
const ballSign = (r2: number): Sign => (r2 > 1e-3 ? { pieces: 1, euler: 2 } : r2 === 0 ? { pieces: 1, euler: 1 } : null)
check('球は w = ±1 で 1 点になる', await changes((x, y, z, w) => x * x + y * y + z * z + w * w - 1, (t) => ballSign(1 - t * t), { dense: [-1, 1], dot: (t) => (Math.abs(t) === 1 ? [0, 0, 0] : undefined) }), [[-1, 'point', true, [0, 1]], [1, 'point', true, [1, 0]]])
check('1 点の返事が無くても、傾きの行列で 1 点と分かる。< なら点は無いので言わない', [await changes((x, y, z, w) => x * x + 2 * y * y + z * z + x * y + w * w - 1, (t) => ballSign(1 - t * t), { dense: [-1, 1] }), await changes((x, y, z, w) => x * x + y * y + z * z + w * w - 1, (t) => ballSign(1 - t * t), { dense: [-1, 1], open: true })].map((c) => c.map((v) => v[1])), [['point', 'point'], ['end', 'end']])
const cone = (c: number): Sign => (c > 0 ? { pieces: 1, euler: 0 } : { pieces: 2, euler: 2 })
check('x² + y² − z² − w² = −1 は w = ±1 でつながる', await changes((x, y, z, w) => x * x + y * y - z * z - w * w + 1, (t) => cone(t * t - 1), { half: 5 }), [[-1, 'join', true, [1, 2]], [1, 'join', true, [2, 1]]])
check('形が変わらなければ無し', await changes((x, y, z, w) => x * x + y * y + z * z - w * w - 1, () => ({ pieces: 1, euler: 2 })), [])
check('傾きの確かめで、表示範囲で切れただけの所を除く', await changes((x, y, z, w) => x * x + y * y + z * z - w * w - 1, (t) => ({ pieces: 1, euler: Math.abs(t) < 3 ? 2 : -4 }), { half: 5 }), [])
check('輪につぶれる端（1 点でない）', await changes((x, y, z, w) => (Math.hypot(x, y) - 2) ** 2 + z * z + w * w - 0.25, (t) => (t * t < 0.249 ? { pieces: 1, euler: 0 } : null), { dense: [-0.5, 0.5], half: 2.6 }), [[-0.5, 'end', true, [0, 1]], [0.5, 'end', true, [1, 0]]])
check('全部の点と空の入れ替わり（w² < 1）', await changes((_x, _y, _z, w) => w * w - 1, (t) => (t * t < 1 ? WHOLE : null), { open: true, dense: [-1, 1] }), [[-1, 'end', true, [0, 1]], [1, 'end', true, [1, 0]]])
check('文', [changeText({ t: 1, sharp: true, kind: 'point', pieces: [1, 0] }), changeText({ t: 1, sharp: true, kind: 'join', pieces: [2, 1] }), changeText({ t: 1, sharp: false, kind: 'end', pieces: [1, 0] }), changeText({ t: 1, sharp: true, kind: 'end', pieces: [1, 0], whole: true })], ['ここで 1 点になる', 'つながり方が変わる（2 個 → 1 個）', 'この辺りで消える', 'ここで、全部の点から空に変わる'])

// メッシュの目印: 四面体・2 つの四面体・頂点の重なった四面体
const tetra = (dx: number) => [0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1].map((v, k) => v + (k % 3 === 0 ? dx : 0))
const faces = (b: number) => [0, 1, 2, 0, 1, 3, 0, 2, 3, 1, 2, 3].map((v) => v + b)
const mesh = (points: number[], triangles: number[], hidden: number[] | null = null): Shape => ({ points: Float32Array.from(points), triangles: Uint32Array.from(triangles), curve: false, hidden: hidden && Float32Array.from(hidden), range: null })
check('四面体 1 つ・2 つ', [meshSign(mesh(tetra(0), faces(0)), 1), meshSign(mesh([...tetra(0), ...tetra(3)], [...faces(0), ...faces(4)]), 1)], [{ pieces: 1, euler: 2 }, { pieces: 2, euler: 4 }])
const loose = faces(0).flatMap((v) => tetra(0).slice(3 * v, 3 * v + 3))
check('頂点が三角形ごとに別でも同じ', meshSign(mesh(loose, faces(0).map((_, k) => k)), 1), { pieces: 1, euler: 2 })
check('空', [meshSign(null, 1), sameSign(null, null), sameSign(null, { pieces: 1, euler: 0 })], [null, true, false])
const level = levelSigns(mesh([...tetra(0), ...tetra(3)], [...faces(0), ...faces(4)], [0, 1, 1, 1, 0.5, 2, 2, 2]))
check('影のメッシュの切り口の数', [-0.1, 0.2, 0.7, 1.5, 2.5].map((t) => level(t)?.pieces ?? 0), [0, 1, 2, 1, 0])

// 再生: 空の所も通り、変わり目で止まる
const walk = { lo: -5, hi: 5, extent: [-1, 1] as [number, number], stops: [-1, 1] }
let [t, time, seen, empty] = [-5, 0, [] as number[], 0]
for (let k = 0; k < 2000; k++) {
  const s = walkOn(t, 0.016, walk)
  if (s.t < -1 || s.t > 1) empty++
  t = s.t
  time += 0.016
  if (s.stop >= 0) seen.push(t)
  if (s.end) break
}
check('変わり目で 1 度ずつ止まり、端まで行く', [seen, t, time > 7 && time < 9.5, empty > 100], [[-1, 1], 5, true, true])
check('変わり目が無くても進む', walkOn(0, 1, { lo: -5, hi: 5, extent: null, stops: [] }).t, 10 / 6)
const st = stations(walk)
check('動きを減らす: 順に出す値', [st[0], st.includes(-1), st.includes(1), st[st.length - 1], st.length < 14, st.every((v, k) => k === 0 || v > st[k - 1])], [-5, true, true, 5, true, true])

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('shadowWalk: すべて成功')
