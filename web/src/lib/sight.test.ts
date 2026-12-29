// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { existsSync, readFileSync } from 'node:fs'
// 体積の図の奥行きの読み方: 視線と箱・色の範囲・札の文・グラフ・保存・頼み。答えは手計算。node --experimental-strip-types で流す
import {
  ballOf, chartOf, filmRanges, hasSight, isFog, maskArgs, pointAt, RAY_AT, rayArgs, rayFrom, rayNote, rayOf, rayPatch, rayScene, readings, short, SIGHT, sightName, sightOf, snapDepth, spanIn, ticks, withError,
  type Profile, type Ray,
} from './sight.ts'
import { patchView, savedViewSettings, viewRequest } from './views/settings.ts'
import { hasFeature } from './views/features.ts'
import { part } from './views/scene.ts'
import { SAMPLES } from './samples/views/sight.ts'
import { latexToText } from './latex.ts'
import type { Domain, PlotItem, PlotRequest } from './types.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const near = (name: string, got: readonly number[] | null, want: readonly number[], tol = 1e-9) =>
  check(name, got !== null && got.length === want.length && got.every((v, k) => Math.abs(v - want[k]) <= tol) ? 'ok' : got, 'ok')

const cube: Domain = { xmin: -3, xmax: 3, ymin: -3, ymax: 3, zmin: -3, zmax: 3 }
const R = 3 * Math.sqrt(3)

// 1. 視線: 深さ 0 は箱を囲む球の手前の端。中心を通る視線では、中心の深さが半径
near('球', [...ballOf(cube).center, ballOf(cube).radius], [0, 0, 0, R])
const ray = rayFrom([0, 0, -20], [0, 0, 2], cube)
near('深さ 0 の点', ray.from, [0, 0, -R])
near('向きは長さ 1', ray.to, [0, 0, 1])
near('中心の深さ', pointAt(ray, R), [0, 0, 0])
near('箱の中にある間', spanIn(ray, cube), [R - 3, R + 3])
// 視点がとても遠くても（平行投影）同じ
near('遠い視点', rayFrom([0, 0, -2e4], [0, 0, 1], cube).from, [0, 0, -R], 1e-8)
// 斜め: (1, 0) だけずれた視線も、視点からの長さで測る
const side = rayFrom([1, 0, -20], [0, 0, 1], cube)
near('ずれた視線', side.from, [1, 0, -20 + Math.hypot(1, 20) - R])
check('箱を通らない', spanIn(rayFrom([9, 0, -20], [0, 0, 1], cube), cube), null)
// 切り口: z ≥ 1 の側だけを残すと、1〜3
near('切り口', spanIn(ray, cube, [0, 0, 1, -1]), [R + 1, R + 3])
near('切り口の反対の側', spanIn(ray, cube, [0, 0, -1, 1]), [R - 3, R + 1])
check('切り口で無くなる', spanIn(ray, cube, [0, 0, 1, -9]), null)
check('面に沿った視線（切り口の外）', spanIn(ray, cube, [1, 0, 0, -1]), null)

// 2. 覚える・忘れる・壊れた保存。画面だけの鍵なので、計算エンジンには送らない
const saved = patchView({ n: 3 }, { ...rayPatch(ray), [SIGHT]: 'sum' })
near('覚えた視線', rayOf(savedViewSettings(JSON.parse(JSON.stringify(saved))))!.from, ray.from, 1e-8)
check('計算エンジンには送らない', viewRequest(saved, []), 'n=3')
check('忘れる', rayOf(patchView(saved, rayPatch(null))), null)
check('押し直すと、つまんだ深さは消える', patchView({ [RAY_AT]: 4 }, rayPatch(ray))![RAY_AT], undefined)
check('向きが 0', rayOf({ ...saved, 'panel.rayU': 0, 'panel.rayV': 0, 'panel.rayW': 0 }), null)
check('知らない見せ方', sightOf({ [SIGHT]: 'median' }), null)

// 3. 行の見分けと、帯の題
const row = (kind: string, view?: PlotItem['view']) => ({ latex: 'f', kind, error: undefined, param: undefined, view }) as unknown as PlotItem
const kinds: [string, boolean][] = [
  ['3 変数の関数の伝達関数（64³）', true], ['w の値の伝達関数（48³）', true], ['陰関数の F の値の伝達関数（64³）', true], ['不等式の領域（霧、64³）', true],
  ['3 変数の関数の伝達関数（複素数。色は偏角、64³）', false], ['不等式の領域', false], ['陰関数', false], ['z = f(x, y)', false],
]
for (const [kind, want] of kinds) check(kind, [hasSight(row(kind)), hasFeature(row(kind), 'sight')], [want, want])
check('霧', [isFog('不等式の領域（霧、64³）'), isFog(kinds[0][0])], [true, false])
check('帯の題', ['sum', 'max', 'depth', undefined].map((m) => sightName(row(kinds[0][0], m ? { [SIGHT]: m } : undefined))), ['合計（値×長さ）', '最大の値', '深さ（長さ）', undefined])
check('領域の帯の題', sightName(row(kinds[3][0], { [SIGHT]: 'sum' })), '通る長さ')

// 4. 数の文
check('数', [1 / 3, -2, 0, 1e-7, 1234567].map((v) => short(v)), ['0.33333', '−2', '0', '1e−7', '1.2346e6'])
check('誤差つき', [withError(1.772453850905516, 2e-12), withError(3.25, 0.004), withError(0, 1e-13), withError(1e-14, 1e-13), withError(2, 0)], ['1.7724539 ± 2e−12', '3.25 ± 4e−3', '0 ± 1e−13', '0 ± 1e−13', '2 ± 8e−16'])
const base: Profile = { what: 'value', total: 3, error: 1e-12, trouble: '', max: { value: 1, at: [[2, 2]] }, unbounded: false, plus: { mass: 3, center: 2 }, minus: null, pieces: [[0, 5]], sure: true, unit: 1 }
const texts = (p: Partial<Profile>) => readings({ ...base, ...p }).map((r) => r.text)
check('ふつう', texts({}), ['3 ± 1e−12', '1（深さ 2）', '2'])
check('同点は全部', texts({ max: { value: 1, at: [[2, 2], [4, 4]] } })[1], '1（深さ 2・4。同点）')
check('平らな頂上', texts({ max: { value: 1, at: [[2, 4]] } })[1], '1（深さ 2〜4）')
check('正と負', texts({ minus: { mass: 1, center: 4 } })[2], '正 2・負 4')
check('負だけ', texts({ plus: null, minus: { mass: 1, center: 4 } })[2], '負 4')
check('すべて 0', texts({ total: 0, plus: null })[2], '値がありません（どこも 0）')
check('発散', texts({ total: null, trouble: 'diverges', max: null, unbounded: true, plus: null }), ['発散します（限りなく大きくなる点を通る）', '限りなく大きくなる（最大の値は無い）', '合計が決まらないので、ありません'])
check('値の無い視線は 0 と言わない', texts({ pieces: [], total: 0, max: null, plus: null }), ['この視線の上に、値がありません', '—', '—'])
check('いつも 3 行', [texts({}), texts({ pieces: [] }), texts({ what: 'region' })].map((t) => t.length), [3, 3, 3])
check('注', [rayNote(base), rayNote({ ...base, sure: false }), rayNote({ ...base, pieces: [[0, 1], [2, 3]] })], ['', '細い山が無いことは、式から確かめられていません', '値のある所は 2 つに分かれています'])

// 5. グラフ: 切れ目で線が途切れ、値の無い所を 0 でつながない
const chart = chartOf([0, 1, 1, 1, NaN, NaN, 2, 1, 3, 1, NaN, NaN], 1, 10, 100, 50)
check('線は 2 本', [chart.line.split('M').length - 1, chart.line.startsWith('M10.00'), chart.line.includes('M30.00')], [2, true, true])
check('0 が入る', [chart.lo, chart.hi > 1], [0, true])
check('空', chartOf([], 0, 10, 100, 50).line, '')
const pole = chartOf(Array.from({ length: 200 }, (_, k) => [k, k === 100 ? 1e12 : 1]).flat(), 0, 200, 100, 50)
check('極の値で、ほかがつぶれない', pole.hi < 10, true)
check('目盛り', [ticks(10), ticks(2 * R).length], [[0, 2, 4, 6, 8, 10], 6])
check('つまむ深さ', [snapDepth(3.14159, [0, 6]), snapDepth(-1, [0.5, 6]), snapDepth(99, [0, 6])], [3.14, 0.5, 6])

// 6. 図の色の範囲: 1 が詰まった 1 辺 2 の立方体なら、合計は 0〜対角線 2√3、最大は 0〜1。どの向きから見ても同じ
const n = 33
const at = (f: (x: number, y: number, z: number) => number) => (i: number) => f(...([i % n, Math.floor(i / n) % n, Math.floor(i / n / n)].map((k) => -1 + (2 * k) / (n - 1)) as [number, number, number]))
const box = (f: (x: number, y: number, z: number) => number) => filmRanges(at(f), n, [-1, -1, -1], [1, 1, 1])
const full = box(() => 1)
check('詰まった立方体', [full.sum[0], Math.abs(full.sum[1] - 2 * Math.sqrt(3)) < 0.15, full.max], [0, true, [0, 1]])
const sign = box((x) => x)
check('正負は 0 が真ん中', [sign.sum[0] === -sign.sum[1], sign.max[0] === -sign.max[1], sign.sum[1] > 1.8], [true, true, true])
check('負だけ', [box(() => -1).sum[1], box(() => -2).max], [0, [-2, 0]])
check('値が無い・すべて 0', [box(() => NaN), box(() => 0)], [{ sum: [0, 1], max: [0, 1] }, { sum: [0, 1], max: [0, 1] }])
check('極だけに引っぱられない', box((x, y, z) => 1 / (x * x + y * y + z * z + 1e-9)).max[1] < 1e4, true)
// 狭い山（極でないと分かっているとき）は、頂上まで
const lump = (x: number, y: number, z: number) => Math.exp(-100 * (x * x + y * y + z * z))
check('狭い山の頂上', [filmRanges(at(lump), n, [-1, -1, -1], [1, 1, 1], true).max[1] > 0.99, box(lump).max[1] < 0.5], [true, true])

// 7. 図の印
const mark = rayScene(ray, [R - 3, R + 3], R)
near('視線の線', [...part(mark, mark.lines[0])], [0, 0, -3, 0, 0, 3], 1e-6)
near('つまんだ点', [...part(mark, mark.points[0])], [0, 0, 0], 1e-6)
check('点が無ければ線だけ', rayScene(ray, [0, 1], null).points.length, 0)

// 8. サンプル
const samples = Object.values(SAMPLES).flat()
check('サンプルの数', samples.length, 1)
for (const i of samples[0].items) check(`名前: ${i.latex}`, /^[wxyztr]$/.test(i.param ?? ''), false)

// 9. 計算エンジンに通す（LaTeX → 頼み → WASM）。正しい主張と間違った主張の対で
const wasm = new URL('../wasm-core/graph_core_bg.wasm', import.meta.url)
if (!existsSync(wasm)) console.log('sight: WASM が無いので、計算は飛ばした（npm run wasm -- --fast）')
else {
  const api = await import('../wasm-core/graph_core.js')
  await api.default({ module_or_path: readFileSync(wasm) })
  const space = (dims = 3, slice = [0, 0, 0]) => ({ dims, axes: [0, 1, 2], slice, ranges: [], samples: 16, rotation: Array(10).fill(0), center: Array(5).fill(0), perspective: 0 }) as unknown as PlotRequest['space']
  const ask = (rows: string[], sliders: Record<string, number>, r: Ray, span: number[], more: { hidden?: boolean; region?: string; space?: PlotRequest['space'] } = {}): Profile & { here: number | null } => {
    const texts = rows.map(latexToText)
    api.definitions(texts.join('\n'))
    api.view_settings('')
    const args = rayArgs(r, span, { space: more.space ?? space(), ...(more.region ? { region: more.region } : {}) }, !!more.hidden)
    const a = api.view_ask('raydepth', args, texts[0], Object.keys(sliders).join(','), new Float64Array(Object.values(sliders).flatMap((v) => [v, 0])))
    return JSON.parse(a.head())
  }
  const total = (p: Profile) => p.total ?? NaN
  const is = (name: string, right: number, wrong: number, p: Profile) => {
    check(name, Math.abs(total(p) - right) <= p.error + 1e-12, true)
    check(`${name}（間違い）`, Math.abs(total(p) - wrong) <= p.error + 1e-12, false)
  }
  const s = String.raw
  const z: Ray = { from: [0, 0, 0], to: [0, 0, 1] }
  const y: Ray = { from: [0, 0, 0], to: [0, 1, 0] }
  const root = Math.sqrt(Math.PI)
  is('丸い山', root, 2, ask([s`e^{-\left(x^2+y^2+z^2\right)}`], {}, z, [-6.5, 6.5]))
  is('名前とスライダー', (3 * root) / 2, 3 * root, ask([s`h\left(x,y,z\right)`, s`h\left(u,v,q\right)=a e^{-4\left(u^2+v^2+q^2\right)}`], { a: 3 }, y, [-6, 6]))
  is('球の中を通る長さ', 2 * Math.sqrt(3), 4, ask([s`x^2+y^2+z^2\le4`], {}, { from: [1, 0, 0], to: [0, 0, 1] }, [-5, 5]))
  is('薄い殻', 0.002, 0.001, ask([s`1.999^2\le x^2+y^2+z^2\le4`], {}, z, [-5, 5]))
  is('w = f', 3, 9, ask([s`w=x^2+y^2+z^2`], {}, z, [-1, 2], { hidden: true, space: space(4, [0, 0, 0, 0]) }))
  is('等式の左 − 右', -6, 6, ask([s`x^2+y^2+z^2=4`], {}, z, [-3, 3]))
  is('根号', Math.PI / 2, Math.PI, ask([s`\sqrt{1-x^2-y^2-z^2}`], {}, y, [-3, 3]))
  is('符号', 8, 17, ask([s`0x+0y+z`], {}, z, [-3, 5]))
  is('表示範囲の形', 2, 10, ask([s`x+y+z+1`], {}, z, [-5, 5], { region: 'x^(2)+y^(2)+z^(2)<=1' }))
  // 2 つの玉: 並ぶ向きと並ばない向きで、一番大きい値は同じ、合計は 2 倍
  const ball = samples[0].items[1]
  const [lined, crossed] = [1.5707963267948966, 0].map((p) => ask([ball.latex], { p }, y, [-2.5, 2.5]))
  check('最大では見分けられない', [lined, crossed].map((p) => p.max!.value > 0.99), [true, false])
  const beside = ask([ball.latex], { p: 0 }, { from: [1.3, 0, 0], to: [0, 1, 0] }, [-2.5, 2.5])
  check('1 つだけを通る視線と、最大は同じ', Math.abs(beside.max!.value - lined.max!.value) < 1e-11, true)
  check('合計は 2 倍', Math.abs(total(lined) / total(beside) - 2) < 1e-3, true)
  check('同点は 2 つ', lined.max!.at.map(([a]) => Math.round(a * 100) / 100), [-1.3, 1.3])
  check('すべて 0', [ask([s`0xyz`], {}, z, [-1, 1])].map((p) => [p.total, p.plus, p.minus]), [[0, null, null]])
  check('極', [ask([s`\frac1{x^2+y^2+z^2}`], {}, z, [-5, 5])].map((p) => [p.total, p.trouble, p.unbounded]), [[null, 'diverges', true]])
  // 単精度に入らない大きさ: e^{100 + z²}・e^{−100 − z²}
  for (const sign of ['', '-']) {
    const p = ask([s`e^{${sign}\left(100+0x+0y+z^2\right)}`], {}, z, [-1, 1])
    check(`大きすぎる・小さすぎる値 ${sign}`, [p.unit !== 1, Math.abs(Math.log(p.max!.value) - (sign ? -100 : 101)) < 1e-9], [true, true])
  }
  check('途中の値', ask([s`0x+0y+z^2`], {}, z, [-3, 3, 1.5]).here, 2.25)
  const mask = maskArgs(9, cube, { space: space(), region: 'x^(2)+y^(2)+z^(2)<=4' })
  check('範囲の形の格子', api.view_ask('sightmask', mask, '1', '', new Float64Array(0)).take_data().length, 729)
}

if (failures > 0) throw new Error(`sight: ${failures} 個`)
console.log('sight: ok')
