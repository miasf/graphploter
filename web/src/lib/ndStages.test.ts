// 段ごとの像と倍率（ndStages.ts）と、2 段の透視の画面側の変換（ndFrame.ts・ndPlace.ts・regionFrame.ts）。期待値は手計算（core/tests/nd_two_stage.rs と同じ値）
import { rotationMatrix } from './flatTilt.ts'
import { axisShare, lensDistance, ndFrame, projectNd, projectSegment, type NdLens } from './ndFrame.ts'
import { along, search, worldOf, type NdOrigins } from './ndFiber.ts'
import { placeInWorld, placement, placePoint } from './ndPlace.ts'
import { secondLens, stageLines, stagesOf } from './ndStages.ts'
import { enter, observedAxes, parseView, secondDepth, worldMatrix, type NdView } from './ndView.ts'
import { coordName, pairs, prettyName } from './params.ts'
import { screenText } from './regionFrame.ts'
import type { MeshData } from './types.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  const near = (a: unknown, b: unknown): boolean => (typeof a === 'number' && typeof b === 'number' ? Math.abs(a - b) <= 1e-6 * (1 + Math.abs(b)) : Array.isArray(a) && Array.isArray(b) ? a.length === b.length && a.every((v, k) => near(v, b[k])) : a === b)
  if (!near(got, want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const turned = (n: number, i: number, j: number, deg: number) => rotationMatrix(pairs(n).map(([a, b]) => (a === i && b === j ? (deg * Math.PI) / 180 : 0)), n)
const lens = (n: number, d1: number, d2: number, world = rotationMatrix([], n)): NdLens => ({ world, axes: [0, 1, 2], depth: 3, distance: d1, ...(d2 > 0 ? { second: { depth: 4, distance: d2 } } : {}) })
const seen = (n: number) => Array.from({ length: n }, (_, k) => k)
const name = (k: number) => prettyName(coordName(k))
const values = (c: readonly { v: number }[] | null | undefined) => c?.map(({ v }) => v) ?? null

// ---- 段ごとの値 ----
{
  const s = stagesOf(lens(5, 3, 4), [2, 0, 0, 1, 1], seen(5))
  check('1 段目の倍率・落とした w', [s.stages[0].factor, values(s.stages[0].dropped)], [1.5, [1]])
  check('途中の像 (3, 0, 0, 1.5)', values(s.stages[0].image), [3, 0, 0, 1.5])
  check('2 段目は、写した後の w₂ = 1.5 で', [s.stages[1].factor, values(s.stages[1].dropped)], [1.6, [1.5]])
  check('画面の 3 座標', values(s.stages[1].image), [4.8, 0, 0])
  check('全体の倍率は 2.4。元の座標での積 2 ではない', [s.total, Math.abs(s.total! - 1.5 * (4 / 3)) > 0.3], [2.4, true])
  check('札の像は、描く像と同じ', values(s.stages[1].image), projectNd(lens(5, 3, 4), [2, 0, 0, 1, 1]))
  const lines = stageLines([2, 0, 0, 1, 1], s, name)
  check('札の文', lines.map((l) => `${l.head} ${l.text}`), ['元の座標 (2, 0, 0, 1, 1)', '世界を回した後 (2, 0, 0, 1, 1)', '1 段目の倍率 1.5', '途中の像 (3, 0, 0, 1.5)', '2 段目の倍率 1.6', '画面の 3 座標 (4.8, 0, 0)', '全体の倍率 2.4'])
  check('落とした座標の文', [lines[3].more.endsWith('落とした座標 w = 1'), lines[5].more], [true, `落とした座標 ${name(4)} = 1.5`])
}
{
  // 1 段だけ: 2 段目は落とすだけ
  const s = stagesOf(lens(5, 3, 0), [2, 0, 0, 1, 1], seen(5))
  check('1 段だけの像', [values(s.stages[0].image), s.stages[1].factor, values(s.stages[1].image), s.total], [[3, 0, 0, 1.5], 1, [3, 0, 0], 1.5])
  check('透視なし', (() => { const t = stagesOf(lens(5, 0, 0), [2, 0, 0, 1, 1], seen(5)); return [t.total, values(t.stages[1].image)] })(), [1, [2, 0, 0]])
  const four = stagesOf(lens(4, 3, 0), [2, 0, 0, 1], seen(4))
  check('4 次元は 1 段', [four.stages.length, values(four.stages[0].image)], [1, [3, 0, 0]])
  check('4 次元の札は 4 行', stageLines([2, 0, 0, 1], four, name).length, 4)
}
{
  // 7 次元: 2 段目の奥行きの w₂ と、残りの 2 本を落とす
  const s = stagesOf(lens(7, 3, 4), [2, 0, 0, 1, 1, 5, -7], seen(7))
  check('残りの座標も 1 段目で一緒に伸びる', values(s.stages[1].dropped), [1.5, 7.5, -10.5])
  check('残りの座標は倍率を変えない', s.total, 2.4)
  // 世界を xw で 90°: x' = −w、w' = x
  const r = stagesOf(lens(5, 3, 4, turned(5, 0, 3, 90)), [1, 2, 0, 0.5, 1], seen(5))
  check('回した後の座標', values(r.turned), [-0.5, 2, 0, 1, 1])
  check('回した後で写す', values(r.stages[1].image), [-1.2, 4.8, 0])
  // 視点の移動は、差を取ってから
  check('視点の移動', values(stagesOf({ ...lens(5, 3, 4), at: [1, 0, 0, -1, 0] }, [3, 0, 0, 0, 1], seen(5)).stages[1].image), [4.8, 0, 0])
}
{
  // 視点の後ろは段ごと。札の行の数は変わらない
  const l = lens(5, 3, 4)
  const back = stagesOf(l, [1, 0, 0, 4, -8], seen(5))
  check('1 段目の後ろ（全体の分母は正）', [back.stages.length, back.stages[0].factor, back.total], [1, null, null])
  const deep = stagesOf(l, [1, 0, 0, 2, 3], seen(5))
  check('2 段目の後ろ', [deep.stages[0].factor, deep.stages[1].factor], [3, null])
  check('行の数', [back, deep, stagesOf(l, [1, 0, 0, 0, 0], seen(5))].map((s) => stageLines([1, 0, 0, 4, -8], s, name).length), [7, 7, 7])
  check('描く側も同じ判定', [[1, 0, 0, 4, -8], [1, 0, 0, 2, 3], [1, 0, 0, 0, 5]].map((p) => projectNd(l, p)), [null, null, null])
}

// ---- 線分・断面・軸 ----
{
  const l = lens(5, 3, 4)
  check('線分は 1 段目の境目（u = 2.85、分母 1.475）で止まる', projectSegment(l, [1, 0, 0, 0, 0], [1, 0, 0, 4, -8]), [1, 0, 0, 1 / 1.475, 0, 0])
  check('2 段目の境目（分母 0.05）', projectSegment(l, [1, 0, 0, 0, 5], [1, 0, 0, 0, 0]), [20, 0, 0, 1, 0, 0])
  check('どちらも後ろ', projectSegment(l, [1, 0, 0, 4, -8], [2, 0, 0, 5, -9]), null)
  check('途中だけ残る線分', (() => { const s = projectSegment(l, [1, 0, 0, 4, -8], [1, 0, 0, 0, 5]); return s !== null && s.every(Number.isFinite) })(), true)
  // 断面 (w, w₂) = (1, 1) の図は、点と同じ所に
  const m = placement(l, [0, 0, 0, 1, 1])
  check('断面の図', placePoint(m, 2, 0, 0), projectNd(l, [2, 0, 0, 1, 1]))
  check('断面が 1 段目の後ろなら描かない', placePoint(placement(l, [0, 0, 0, 4, -8]), 1, 0, 0).every(Number.isNaN), true)
  check('1 段の断面には、段ごとの平面を足さない', placement(lens(5, 3, 0), [0, 0, 0, 1, 1]).stages, undefined)
  // 面も: 世界を回した断面の頂点・外枠・点の並びが、点の変換と同じ
  const r = lens(5, 5, 6, turned(5, 0, 4, 50))
  const mesh = { positions: new Float32Array([0, 0, 0, 1, 0, 0, 0, 1, 1]), normals: new Float32Array([0, 0, 1, 0, 0, 1, 0, 0, 1]), indices: new Uint32Array([0, 1, 2]), gridCoords: new Float32Array(0), complexValues: new Float32Array(0), outline: new Float32Array([0, 0, 0, 1, 1, 1]), curve: false, transform: null } as unknown as MeshData
  const got = placeInWorld(placement(r, [0, 0, 0, 0.5, -1]), null, mesh)
  check('面の頂点', Array.from(got.positions), [[0, 0, 0], [1, 0, 0], [0, 1, 1]].flatMap((p) => projectNd(r, [...p, 0.5, -1])!))
  check('外枠の線', Array.from(got.outline!), [[0, 0, 0], [1, 1, 1]].flatMap((p) => projectNd(r, [...p, 0.5, -1])!))
}
{
  // 軸・目盛り・外枠: どの目盛りも、その座標だけの点の像
  const l = lens(5, 6, 8, turned(5, 0, 3, 40))
  const f = ndFrame(l, { observed: seen(5), ranges: Object.fromEntries(seen(5).map((k) => [k, [-2, 2] as const])), names: name, grids: [[0, 1]] })
  for (const a of f.axes) {
    const e = (v: number) => projectNd(l, seen(5).map((k) => (k === a.k ? v : 0)))!
    if (!a.collapsed) check(`${a.name} 軸の線`, a.line, [...e(-2), ...e(2)])
    check(`${a.name} の目盛り`, a.ticks.map((t) => t.at), a.ticks.map((t) => e(Number(t.text.replace('−', '-')))))
  }
  check('外枠の角', f.box.slice(0, 3), projectNd(l, [-2, -2, -2, -2, -2]))
  // 回していなければ、1 段目・2 段目の軸は点になり、どちらも「奥行き」
  const still = ndFrame(lens(5, 6, 8), { observed: seen(5), ranges: Object.fromEntries(seen(5).map((k) => [k, [-2, 2] as const])), names: name, grids: [] })
  check('縮んだ軸', still.axes.map((a) => a.collapsed && a.depth), [false, false, false, true, true])
  check('1 段なら w₂ は落ちた軸', ndFrame(lens(5, 6, 0), { observed: seen(5), ranges: Object.fromEntries(seen(5).map((k) => [k, [-2, 2] as const])), names: name, grids: [] }).axes[4].depth, false)
  const s = axisShare(lens(5, 6, 8, turned(5, 0, 4, 30)), 0)
  check('見えている割合の和は 1', s.shown + s.depth ** 2 + s.second! ** 2 + s.rest, 1)
  check('2 段目の奥行きの割合', s.second! ** 2, 0.25)
}
{
  // 画面に固定した範囲の条件: 式の値が、写した後の座標と同じ
  const l = lens(5, 6, 8, turned(5, 0, 4, 30))
  const p = [0.7, -0.4, 0.2, 1.1, 0.6]
  const text = screenText('x', l)
  const value = new Function('x', 'y', 'z', 'w', 'w2', `return ${text.replace(/--/g, '+')}`)(...p)
  check('範囲の条件の x', value, projectNd(l, p)![0])
}
{
  // 45° で重なる 2 点（core の two_points_overlap_only_at_45_degrees）
  const r2 = Math.SQRT2
  const [P, Q] = [[1, 1, 0.5, 1, -r2], [-1, 1, 0.5, -1, r2]]
  const at = (deg: number, d2: number) => [P, Q].map((p) => projectNd(lens(5, 6, d2, turned(5, 0, 3, deg)), p)!)
  check('45° の 2 段では重なる', at(45, 6), [[0, 1, 0.5], [0, 1, 0.5]])
  const apart = ([a, b]: number[][]) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2])
  check('30°・1 段では離れる', [apart(at(30, 6)) > 0.5, apart(at(45, 0)) > 0.4], [true, true])
}

// ---- 見方の保存 ----
{
  const space = { axes: [0, 1, 2] as [number, number, number] }
  const v: NdView = { ...enter(5), second: 4, strength2: 50 }
  check('保存して戻す', JSON.stringify(parseView(JSON.parse(JSON.stringify(v)))), JSON.stringify(v))
  check('古い保存データには無い', 'second' in parseView({ v: 1, n: 5, look: 'lens' })!, false)
  check('読めない値は捨てる', [9, -1, 1.5, 'w', null].map((second) => parseView({ v: 1, n: 5, look: 'lens', second })!.second), Array(5).fill(undefined))
  check('4 次元の見方には 2 段目が無い', [parseView({ v: 1, n: 4, look: 'lens', second: 3 })!.second, enter(4, v).second], [undefined, undefined])
  check('6 次元へ引き継ぐ', [enter(6, v).second, enter(6, v).strength2], [4, 50])
  check('画面・1 段目に使っている座標は使わない', [{ ...v, second: 0 }, { ...v, second: 3 }, { ...v, depth: 4 }, v].map((x) => secondDepth(space, x)), [undefined, undefined, undefined, 4])
  check('11 次元以上は 1 段', secondDepth(space, { ...enter(12), second: 4 }), undefined)
  check('距離の値', [secondLens(space, v, 'lens', 2)!.distance, lensDistance(50, 2)], [5, 5])
  check('座標を保つ・強さ 0 では無し', [secondLens(space, v, 'keep', 2), secondLens(space, { ...v, strength2: 0 }, 'lens', 2)], [undefined, undefined])
  check('奥行きの並び', observedAxes(space, 5, 4), [0, 1, 2, 4, 3])
  check('世界の回転は変わらない', worldMatrix(space, v, 5).flat(), rotationMatrix([], 5).flat())
}

// ---- 元の点を探す範囲 ----
{
  const unit = seen(5).map((k) => [0, ...seen(5).map((j) => (j === k ? 1 : 0))])
  // 視点を w₂ に沿って見た直線（u = 4 に止まる）: 1 段目の後ろなので、どこにも無い
  const o: NdOrigins = { id: 1, y: [0, 0, 0], base: [0, 0, 0, 0, 0], dirs: [[0, 0, 0, 0, 1]], free: [4], rows: unit, front: null, near: 0.05, how: 'search', cells: 0, op: '=', names: [], found: [], stages: [[0.95, 0, 0, 0, -1 / 3, 0], [0.95, 0, 0, 0, -0.95 / 3, -1 / 4]] }
  const run = (q: NdOrigins) => {
    const it = search(q, [0, 1, 2], () => [-6, 6], (_, ts) => Float64Array.from(ts, (t) => { const p = along(q, [t]); return (p[4] - 1) * (p[4] - 5) }))
    for (;;) { const r = it.next(); if (r.done) return r.value }
  }
  check('2 段目の視点（4）の後ろの根は数えない', run(o)?.items.map((i) => i.p[4]), [1])
  check('段の条件が無ければ両方', run({ ...o, stages: undefined })?.items.map((i) => i.p[4]), [5, 1])
  check('1 段目の後ろなら何も言わない', run({ ...o, base: [0, 0, 0, 4, 0] }), null)
  check('行の回転の、次元より先の座標', worldOf({ ...o, turned: [...unit, [1, 0, 0, 0, 0, 2]] }, [1, 2, 3, 4, 5]), [1, 2, 3, 4, 5, 11])
}

if (failures > 0) {
  throw new Error(`${failures} 件失敗`)
}
console.log('ndStages: 全部通過')
