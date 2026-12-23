// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { existsSync, readFileSync } from 'node:fs'
// 3 つの断面（文書 30 の DF12）: 十字と座標の対応・行の見分け・切り替え・スライダーとの結び・保存・頼み。node --experimental-strip-types で流す
import {
  boxCenter, canSlice, changedCross, crossOf, crossPlanes, crossScene, crossStep, crossText, crossWrites, draggedPlace, flatCross, fromPixel, gridStamp, HEAD_PX, inPlane, keyMove, LINE_PX,
  movedInPlane, numberText, outside, planeScene, readingArgs, readingText, sliceKey, slicedRows, sliceId, sliceRequest, sliceSizes, snapCross, toPixel,
  TRIPLE_AT, TRIPLE_BIG, TRIPLE_LEFT, TRIPLE_ON, TRIPLE_PLANES, TRIPLE_SIZE, TRIPLE_TOP, tripleLayout, type P3, type Reading,
} from './tripleSlices.ts'
import { flatRequestSpace, type FlatPlane } from './flatSlice.ts'
import { patchView, savedViewSettings, viewRequest } from './views/settings.ts'
import { hasFeature } from './views/features.ts'
import { SAMPLES } from './samples/views/tripleSlices.ts'
import { latexToText } from './latex.ts'
import { part } from './views/scene.ts'
import type { Domain, PlotItem, PlotRequest } from './types.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const R = String.raw
const XY: FlatPlane = 2
const YZ: FlatPlane = 0
const ZX: FlatPlane = 1
const box: Domain = { xmin: -2, xmax: 4, ymin: -3, ymax: 3, zmin: 0, zmax: 10 }

// 1. 十字の点 (1, 2, 5) が、それぞれの小窓のどこに出るか（横, 縦, 断面の位置）
const at: P3 = [1, 2, 5]
check('xy の小窓', inPlane(at, XY), { u: 1, v: 2, depth: 5 })
check('yz の小窓', inPlane(at, YZ), { u: 2, v: 5, depth: 1 })
check('zx の小窓', inPlane(at, ZX), { u: 5, v: 1, depth: 2 })

// 2. 1 つの小窓で十字を動かすと、その 2 つの座標だけが変わる（面に垂直な座標はそのまま）
const moves: [string, P3, FlatPlane, number, number, P3][] = [
  ['xy で (3, −1) へ', [1, 2, 5], XY, 3, -1, [3, -1, 5]],
  ['yz で (−2, 8) へ', [1, 2, 5], YZ, -2, 8, [1, -2, 8]],
  ['zx で (9, 0) へ', [1, 2, 5], ZX, 9, 0, [0, 2, 9]],
  ['動かさない', [1, 2, 5], ZX, 5, 1, [1, 2, 5]],
  ['箱の外でも、対応は同じ', [0, 0, 0], YZ, 100, -100, [0, 100, -100]],
]
for (const [name, from, plane, u, v, want] of moves) check(name, movedInPlane(from, plane, u, v), want)
// xy で動かした後、ほかの 2 つの断面の位置（x・y）が動き、xy の位置（z）は動かない
check('ほかの 2 つの位置', TRIPLE_PLANES.map((p) => inPlane(movedInPlane(at, XY, 3, -1), p).depth), [5, 3, -1])
for (const p of TRIPLE_PLANES) {
  const { u, v } = inPlane(at, p)
  check(`往復 ${p}`, movedInPlane(at, p, u, v), at)
}
// 縦線は「横の座標 = 一定」の面: xy の縦線は x 一定の yz 平面、横線は y 一定の zx 平面
check('xy の線', crossPlanes(XY), { vertical: YZ, horizontal: ZX })
check('yz の線', crossPlanes(YZ), { vertical: ZX, horizontal: XY })
check('zx の線', crossPlanes(ZX), { vertical: XY, horizontal: YZ })

// 3. 画素との対応（幅 200・高さ 100 の小窓に、横 −2〜2・縦 0〜4）
const view = { x0: -2, x1: 2, y0: 0, y1: 4 }
const pixels: [number, number, number, number][] = [
  [0, 0, -2, 4],
  [200, 100, 2, 0],
  [100, 50, 0, 2],
  [150, 25, 1, 3],
]
for (const [px, py, u, v] of pixels) {
  check(`画素 (${px}, ${py})`, fromPixel(view, 200, 100, px, py), [u, v])
  check(`座標 (${u}, ${v})`, toPixel(view, 200, 100, u, v), [px, py])
}

// 4. 刻みと箱: 幅 6 → 0.01、幅 10 → 0.01、幅 20 → 0.01、幅 1 → 0.001、幅 5000 → 10
check('刻み', [6, 10, 20, 1, 5000].map(crossStep), [0.01, 0.01, 0.01, 0.001, 10])
check('丸める', snapCross([1.23456, -0.001, 3.14159], box), [1.23, 0, 3.14])
check('箱に収める', snapCross([9, -9, 11], box), [4, -3, 10])

// 5. 点の置き始めと、壊れた値
check('箱の中心', boxCenter(box), [1, 0, 5])
check('無ければ中心', crossOf(undefined, box), [1, 0, 5])
check('書いた座標だけ', crossOf({ [TRIPLE_AT[1]]: 2 }, box), [1, 2, 5])
check('壊れた値', crossOf({ [TRIPLE_AT[0]]: 'a', [TRIPLE_AT[2]]: 7 }, box), [1, 0, 7])
check('箱の外の数もそのまま', crossOf({ [TRIPLE_AT[0]]: 99 }, box), [99, 0, 5])
check('外の面', TRIPLE_PLANES.map((p) => outside([99, 0, 5], box, p)), [false, true, false])

// 6. 矢印キー: 箱の幅の 1/100（Shift で 1/10）。zx の小窓の横は z（幅 10）・縦は x（幅 6）
check('右', keyMove('ArrowRight', false, box, ZX), [0.1, 0])
check('上', keyMove('ArrowUp', false, box, ZX), [0, 0.06])
check('Shift + 左', keyMove('ArrowLeft', true, box, XY), [-0.6000000000000001, 0])
check('ほかのキー', keyMove('a', false, box, XY), null)

// 7. スライダーとの結び: 欄が名前ちょうどならスライダーを動かし、式は残す。2a のような式は数に替える
const slider = (latex: string) => (['a', 'b'].includes(latex.trim()) ? latex.trim() : null)
const bound = { view: { [TRIPLE_AT[0]]: 1, [TRIPLE_AT[1]]: 2, [TRIPLE_AT[2]]: 5 }, fieldExprs: { [`view.${TRIPLE_AT[0]}`]: 'a', [`view.${TRIPLE_AT[1]}`]: '2a' } }
check('結んだスライダー', crossWrites(bound, [3, 2, 5], box, slider), { patch: {}, sliders: { a: 3 } })
check('ほかの式は数に', crossWrites(bound, [1, 0, 5], box, slider), { patch: { [TRIPLE_AT[1]]: 0 }, sliders: {} })
check('結んでいない座標', crossWrites(bound, [1, 2, 6], box, slider), { patch: { [TRIPLE_AT[2]]: 6 }, sliders: {} })
check('両方', crossWrites(bound, [4, 2, 6], box, slider), { patch: { [TRIPLE_AT[2]]: 6 }, sliders: { a: 4 } })
check('動かなければ書かない', crossWrites(bound, [1, 2, 5], box, slider), { patch: {}, sliders: {} })
check('初めは、中心の座標も書いて残す', crossWrites({}, [2, 0, 5], box, slider).patch, { [TRIPLE_AT[0]]: 2, [TRIPLE_AT[1]]: 0, [TRIPLE_AT[2]]: 5 })

// 8. 重ねた行の十字は共通: 前にそろえた点と違う行（動かした行）に合わせる
const rowAt = (p: P3) => ({ view: Object.fromEntries(TRIPLE_AT.map((k, i) => [k, p[i]])) })
check('初めはいちばん上', changedCross([rowAt([0, 0, 1]), rowAt([0, 0, 2])], box, null), [0, 0, 1])
check('2 行目を動かした', changedCross([rowAt([0, 0, 1]), rowAt([3, 0, 1])], box, [0, 0, 1]), [3, 0, 1])
check('そろっている', changedCross([rowAt([0, 0, 1]), rowAt([0, 0, 1])], box, [0, 0, 1]), [0, 0, 1])
check('行が無い', changedCross([], box, null), [1, 0, 5])

// 9. 行の見分け（種類の文は、計算エンジンの文そのまま）
const row = (latex: string, kind: string, more: object = {}) => ({ latex, kind, visible: true, ...more }) as unknown as PlotItem
const kinds: [string, PlotItem, boolean][] = [
  ['3 変数の関数', row('xyz', '3 変数の関数の伝達関数（64³）'), true],
  ['陰関数の曲面', row('x^2+y^2+z^2=4', '陰関数'), true],
  ['立体', row(R`x^2+y^2+z^2\le1`, '不等式の領域'), true],
  ['名前の集合の共通部分', row(R`A\cap B`, '不等式の領域（3 本）'), true],
  ['w = f', row('w=x^2+y^2+z^2', 'w の値の伝達関数（64³）'), true],
  ['陽関数の面', row('z=x^2-y^2', 'z = f(x, y)'), true],
  ['集合の定義', row(R`A=\left\{\left(x,y,z\right)\mid x^2+y^2\le1\right\}`, 'A の定義'), true],
  ['平面の集合の定義', row(R`A=\left\{\left(x,y\right)\mid x^2+y^2\le1\right\}`, 'A の定義'), false],
  ['関数の定義', row('f(x)=x^2', 'f の定義（y = f(x)）'), false],
  ['2D の球の断面', row('x^2+y^2+z^2=4', '陰関数の曲線'), true],
  ['2D の円', row('x^2+y^2=4', '陰関数の曲線'), false],
  ['2D の円板', row(R`x^2+y^2\le4`, '不等式の領域（2D）'), false],
  ['2D の値の塗り', row('F(x,y,z)', '3 変数の関数の断面の値', { valuePaint: [0, 1] }), true],
  ['曲線', row(R`(\cos t,\sin t,t)`, '媒介変数表示の曲線'), false],
  ['スライダー', row('a=1', 'パラメータ', { param: { name: 'a', re: 1, im: 0 } }), false],
  ['積分の図の行', row('f', '陰関数', { integralOf: 3 }), false],
  ['誤り', row('x^2+y^2+z^2=', '陰関数', { error: '式が途中です' }), false],
  ['入れた後の誤り（切れるように）', row('x^2+y^2+z^2=', '陰関数', { error: '式が途中です', view: { [TRIPLE_ON]: true } }), true],
]
for (const [name, item, want] of kinds) {
  check(`⚙: ${name}`, canSlice(item), want)
  check(`部品: ${name}`, hasFeature(item, 'tripleslices'), want)
}
const on = { [TRIPLE_ON]: true }
const list = [row('a', '陰関数', { view: on, id: 1 }), row('b', '陰関数', { id: 2 }), row('c', '陰関数', { view: on, visible: false, id: 3 }), row('d', '陰関数', { view: on, error: 'x', id: 4 }), row('e', '陰関数', { view: on, id: 5 })]
check('描く行', slicedRows(list).map((r) => r.id), [1, 5])
check('入れていなければ何も描かない', slicedRows([row('b', '陰関数')]), [])

// 10. 切り替えと配置
const wide = tripleLayout(1000, 800, false, on, 1)
check('3 つ並ぶ', [wide.planes, wide.side, wide.w], [[XY, YZ, ZX], 168, 3 * 168 + 4 * 4])
check('左下に置く', [wide.left, wide.top + wide.h], [8, 792])
check('高さは値の行の数だけ', tripleLayout(1000, 800, false, on, 3).h - wide.h, 2 * LINE_PX)
check('枠の高さ', wide.h, 168 + HEAD_PX + 2 * LINE_PX + 6)
const big = tripleLayout(1000, 800, false, { ...on, [TRIPLE_BIG]: YZ }, 1)
check('1 つだけ大きく', [big.planes, big.side], [[YZ], 340])
const phone = tripleLayout(390, 420, true, on, 1)
check('狭い画面は 1 枚（初めは xy）', [phone.planes, phone.side], [[XY], 168])
check('切り替え', tripleLayout(390, 420, true, { ...on, [TRIPLE_BIG]: ZX }, 1).planes, [ZX])
for (const size of ['s', 'm', 'l']) {
  for (const lines of [1, 3]) {
    const p = tripleLayout(390, 420, true, { ...on, [TRIPLE_SIZE]: size }, lines)
    check(`390 に収まる（${size}・${lines} 行）`, p.left >= 0 && p.left + p.w <= 390 && p.top >= 0 && p.top + p.h <= 420, true)
    const q = tripleLayout(700, 600, false, { ...on, [TRIPLE_SIZE]: size }, lines)
    check(`700 に収まる（${size}・${lines} 行）`, q.left + q.w <= 700 && q.top + q.h <= 600, true)
  }
}
// 引いて動かす: 右上の角まで引けば (1, 0)、はみ出しても止まる
check('右上へ', draggedPlace(wide, 5000, -5000, wide.free), { [TRIPLE_LEFT]: 1, [TRIPLE_TOP]: 0 })
check('動かさない', draggedPlace(wide, 0, 0, wide.free), { [TRIPLE_LEFT]: 0, [TRIPLE_TOP]: 1 })
const moved = tripleLayout(1000, 800, false, { ...on, [TRIPLE_LEFT]: 0.5, [TRIPLE_TOP]: 0 }, 1)
check('真ん中の上', [moved.left, moved.top], [8 + wide.free[0] / 2, 8])

// 11. 保存して開き直す: 位置・大きさ・切り替え・置き場が戻る。計算エンジンには送らない（本体の図を計算し直さない）
const saved = { ...on, [TRIPLE_AT[0]]: 1.5, [TRIPLE_AT[1]]: -2, [TRIPLE_AT[2]]: 0, [TRIPLE_SIZE]: 'm', [TRIPLE_BIG]: 0, [TRIPLE_LEFT]: 0.25 }
const back = savedViewSettings(JSON.parse(JSON.stringify(saved)))
check('保存した ⚙', back, saved)
check('開き直した点', crossOf(back, box), [1.5, -2, 0])
check('開き直した配置', tripleLayout(1000, 800, false, back, 1), tripleLayout(1000, 800, false, saved, 1))
check('計算エンジンへ送る文', viewRequest(saved, []), '')
check('ほかの ⚙ だけが送られる', viewRequest({ ...saved, seed: 3 }, []), 'seed=3')
check('切ると、位置は残る', patchView(saved, { [TRIPLE_ON]: undefined })?.[TRIPLE_AT[0]], 1.5)

// 12. 頼みは、1 枚の断面（flatSlice.ts の flatRequestSpace）と同じ軸・範囲・位置
const base = {
  requestId: 7, itemId: 4, source: 'x^(2)+y^(2)+z^(2)=a', domain: box, resolution: 100, implicitResolution: 60, ranges: {}, params: { a: { re: 4, im: 0, complex: false } },
  space: { dims: 4, axes: [0, 1, 3], slice: [0, 0, 1.5, 0], ranges: [null, null, null, null], samples: 16, rotation: [0.1], center: [0], perspective: 0 },
  stacks: {}, cut: { axis: 0, offset: 0 }, complexMode: 'off', hidden: null, complexCoords: false, definitions: 'g(x)=x', flat: false, flatSlice: false, flags: 16 | 4 | 256,
  walls: false, layers: 1, coord: null, relation: { judge: 1, witness: -1, view: [] }, view: 'seed=3',
} as unknown as PlotRequest
const rect = { x0: -5, x1: 5, y0: -5, y1: 5 }
const spec = { at, box, rect, sizes: { res: 50, ires: 30 }, moving: false, thorough: true }
for (const plane of TRIPLE_PLANES) {
  const req = sliceRequest(base, { ...spec, plane })
  const flatPos: P3 = [1, 2, 5]
  const one = flatRequestSpace([0, 1, 3], box, { flatPlane: plane, flatPos }, true, true)
  check(`軸 ${plane}`, req.space.axes, one.axes)
  check(`位置 ${plane}`, req.flatPos ?? 0, one.pos)
  check(`箱 ${plane}`, req.home, one.domain)
  check(`範囲 ${plane}`, req.domain, { ...one.domain, xmin: -5, xmax: 5, ymin: -5, ymax: 5 })
  check(`式・スライダー・定義・断面の値・回転 ${plane}`, [req.source, req.params, req.definitions, req.space.slice, req.space.rotation, req.view], [base.source, base.params, base.definitions, base.space.slice, base.space.rotation, 'seed=3'])
  check(`2D の切り口 ${plane}`, [req.flat, req.flatSlice, req.cut, req.relation, req.flags], [true, true, null, undefined, 4 | 2])
}
check('位置 0 は付けない', 'flatPos' in sliceRequest(base, { ...spec, plane: XY, at: [1, 2, 0] }), false)
check('番号は重ならない', new Set([0, 1, 2, 3].flatMap((id) => TRIPLE_PLANES.map((p) => sliceId(id, p)))).size, 12)
// 本体の図に重ねる周波数の図（DF9）は、断面には送らない（xy の小窓で切り口の線が隠れた）。ほかの ⚙ は残す
check('周波数の図の ⚙ は送らない', sliceRequest({ ...base, view: 'pfMode=fourier\nn=5\npfH=4\n@X seed=1' }, { ...spec, plane: XY }).view, 'n=5\n@X seed=1')
// 十字を面に垂直に動かしても・粗くしても鍵は同じ。面の中だけの動きなら位置も同じ（頼まない）
const key = (more: object, b: PlotRequest = base) => sliceKey(sliceRequest(b, { ...spec, plane: XY, ...more }), ['a'])
check('位置では鍵が変わらない', key({ at: [1, 2, 9] }), key({}))
check('粗さでは鍵が変わらない', key({ moving: true, sizes: { res: 20, ires: 16 } }), key({}))
check('面の中の動きは位置を変えない', sliceRequest(base, { ...spec, plane: XY, at: [3, -1, 5] }).flatPos, 5)
check('スライダーで鍵が変わる', key({}, { ...base, params: { a: { re: 5, im: 0, complex: false } } }) === key({}), false)
const wider = { ...base, params: { ...base.params, s: { re: 2, im: 0, complex: false } } }
check('行が使わないスライダー（十字だけに結んだもの）では変わらない', key({}, wider), key({}))
check('格子も、使わないスライダーでは作り直さない', gridStamp(wider, box, ['a']), gridStamp(base, box, ['a']))
check('格子は、使うスライダーで作り直す', gridStamp(wider, box, ['a', 's']) === gridStamp(base, box, ['a', 's']), false)
check('本体の番号・粗さ・視点では変わらない', key({}, { ...base, requestId: 99, resolution: 20, flags: base.flags | 1, domain: { ...box, xmin: -9 } }), key({}))
check('細かさ', [sliceSizes(100, 60, 168), sliceSizes(100, 60, 340), sliceSizes(20, 20, 168)], [{ res: 50, ires: 30 }, { res: 100, ires: 60 }, { res: 20, ires: 16 }])

// 13. 点の値の文
const readings: [Reading, string][] = [
  [{ what: 'value', value: -0.3125, inside: null, edge: false }, '値 −0.3125'],
  [{ what: 'value', value: null, inside: null, edge: false }, '値がありません'],
  [{ what: 'sides', value: 0, inside: null, edge: false }, '左辺 − 右辺 = 0'],
  [{ what: 'height', value: 2, inside: null, edge: false }, '面との差 2'],
  [{ what: 'region', value: null, inside: true, edge: false }, '中'],
  [{ what: 'region', value: null, inside: false, edge: false }, '外'],
  [{ what: 'region', value: null, inside: null, edge: true }, '境目の上'],
]
for (const [r, want] of readings) check(want, readingText(r), want)
check('数', [1 / 3, -2, 1e-7, 123456, 0].map(numberText), ['0.33333', '−2', '1e−7', '1.235e+5', '0'])
check('点の文', crossText([0.5, -1, 0], ['x', 'y', 'z']), '(x, y, z) = (0.5, −1, 0)')
check('頼みの引数', readingArgs([1, 2, 5], { dims: 3, axes: [0, 1, 2], slice: [0, 0, 0], ranges: [], samples: 1, rotation: [0, 0.5], center: [1, 0], perspective: 0 }), '1,2,5;3;0,1,2;0,0,0;0,0.5;1,0')

// 14. 3D の印: 面は位置の所の長方形（4 隅）、十字の線は箱の端から端まで
const corners = (plane: FlatPlane) => {
  const s = planeScene(at, box, plane)!
  return [...part(s, s.lines[0])].slice(0, 12)
}
check('xy の面（z = 5）', corners(XY), [-2, -3, 5, 4, -3, 5, 4, 3, 5, -2, 3, 5])
check('yz の面（x = 1）', corners(YZ), [1, -3, 0, 1, 3, 0, 1, 3, 10, 1, -3, 10])
check('zx の面（y = 2）', corners(ZX), [-2, 2, 0, -2, 2, 10, 4, 2, 10, 4, 2, 0])
check('箱の外の面は出さない', planeScene([99, 0, 0], box, YZ), null)
const cross = crossScene(at, box)
check('十字の線', cross.lines.map((l) => [...part(cross, l)]), [[-2, 2, 5, 4, 2, 5], [1, -3, 5, 1, 3, 5], [1, 2, 0, 1, 2, 10]])
check('十字の点', [...part(cross, cross.points[0])], [1, 2, 5])
const flat = flatCross(at, box, YZ)
check('2D の本体の印', [...part(flat, flat.points[0])], [2, 5, 0])
check('2D の本体の線', flat.lines.map((l) => [...part(flat, l)]), [[2, 0, 0, 2, 10, 0], [-3, 5, 0, 3, 5, 0]])

// 15. サンプル: 3 個とも、断面を入れた行があり、式が読める。スライダーの名前は w・x・y・z・t・r でない
const samples = Object.values(SAMPLES).flat()
check('サンプルの数', samples.length, 3)
for (const s of samples) {
  check(`断面を入れてある: ${s.label}`, s.items.some((i) => (i.options as { view?: Record<string, unknown> } | undefined)?.view?.[TRIPLE_ON] === true), true)
  check(`動かせる: ${s.label}`, s.items.some((i) => i.param !== undefined), true)
  for (const i of s.items) {
    check(`読める: ${i.latex}`, latexToText(i.latex).trim() !== '', true)
    check(`名前: ${i.latex}`, /^[wxyztr]$/.test(i.param ?? ''), false)
  }
}

// 16. 計算エンジンに通す（LaTeX → 頼み → WASM）: 切り口の図の広がりと、十字の点の値。答えは手計算
const wasm = new URL('../wasm-core/graph_core_bg.wasm', import.meta.url)
if (!existsSync(wasm)) console.log('tripleSlices: WASM が無いので、図は飛ばした（npm run wasm -- --fast）')
else {
  const api = await import('../wasm-core/graph_core.js')
  await api.default({ module_or_path: readFileSync(wasm) })
  const none = new Float64Array(0)
  const cube: Domain = { xmin: -3, xmax: 3, ymin: -3, ymax: 3, zmin: -3, zmax: 3 }
  const requestFor = (rows: string[], sliders: Record<string, number>): PlotRequest =>
    ({
      ...base, source: latexToText(rows[0]), definitions: rows.map(latexToText).join('\n'), flags: 0,
      params: Object.fromEntries(Object.entries(sliders).map(([k, v]) => [k, { re: v, im: 0, complex: false }])),
      space: { dims: 3, axes: [0, 1, 2], slice: [0, 0, 0], ranges: [null, null, null], samples: 16, rotation: Array(10).fill(0), center: Array(5).fill(0), perspective: 0 },
    }) as unknown as PlotRequest
  /** 平面 plane の小窓の図の広がり [横の端, 縦の端]（小数第 2 位まで。図が無ければ null） */
  const extent = (rows: string[], sliders: Record<string, number>, point: P3, plane: FlatPlane): number[] | null => {
    const q = sliceRequest(requestFor(rows, sliders), { plane, at: point, box: cube, rect: { x0: -3, x1: 3, y0: -3, y1: 3 }, sizes: { res: 120, ires: 90 }, moving: false, thorough: false })
    const d = q.domain
    api.definitions(q.definitions)
    api.flat_position(q.flatPos ?? 0)
    const r = api.plot(
      q.source, new Float64Array([d.xmin, d.xmax, d.ymin, d.ymax, d.zmin, d.zmax]), q.resolution, q.implicitResolution, '', none, Object.keys(sliders).join(','),
      new Float64Array(Object.values(sliders).flatMap((v) => [v, 0])), '', 3, new Uint32Array(q.space.axes), new Float64Array(3), new Float64Array(6).fill(NaN), '', none, 16,
      new Float64Array(10), new Float64Array(5), 0, 0, false, q.flat, 1, q.flatSlice, 0,
    )
    const p = r.take_positions()
    const ends = [0, 0]
    let n = 0
    for (let i = 0; i + 2 < p.length; i += 3) {
      if (!Number.isFinite(p[i])) continue
      n++
      ends[0] = Math.max(ends[0], Math.abs(p[i]))
      ends[1] = Math.max(ends[1], Math.abs(p[i + 1]))
    }
    return n > 0 ? ends.map((v) => Math.round(v * 100) / 100) : null
  }
  // 2 本の棒 x²+y²≤1, y²+z²≤1 を (0.6, 0.6, 0.6) で: xy（z = 0.6）は横 1・縦 0.8、yz（x = 0.6）は横 0.8・縦 1、zx（y = 0.6）は正方形 0.8・0.8
  const p6: P3 = [0.6, 0.6, 0.6]
  const set = (cond: string) => R`\left\{\left(x,y,z\right)\mid ${cond}\right\}`
  const bars = R`x^2+y^2\le1,\ y^2+z^2\le1`
  const named = [R`A\cap B`, `A=${set(R`x^2+y^2\le1`)}`, `B=${set(R`y^2+z^2\le1`)}`]
  for (const [name, rows] of [['不等式', [bars]], ['集合', [set(bars)]], ['名前の集合', named]] as [string, string[]][]) {
    check(`2 本の棒の切り口（${name}）`, TRIPLE_PLANES.map((p) => extent(rows, {}, p6, p)), [[1, 0.8], [0.8, 1], [0.8, 0.8]])
  }
  // 球 x²+y²+z² = a（a = 4）を (0, 1.2, 1.6) で: 半径 √(4 − 1.6²) = 1.2・2・√(4 − 1.2²) = 1.6。箱の中心を通れば 3 つとも 2
  check('球の切り口', TRIPLE_PLANES.map((p) => extent([R`x^2+y^2+z^2=a`], { a: 4 }, [0, 1.2, 1.6], p)), [[1.2, 1.2], [2, 2], [1.6, 1.6]])
  check('届かない位置は空', extent([R`x^2+y^2+z^2=a`], { a: 4 }, [0, 0, 2.5], XY), null)

  const read = (rows: string[], sliders: Record<string, number>, point: P3): string => {
    const q = requestFor(rows, sliders)
    api.definitions(q.definitions)
    api.view_settings('')
    const a = api.view_ask('slicepoint', readingArgs(point, q.space), q.source, Object.keys(sliders).join(','), new Float64Array(Object.values(sliders).flatMap((v) => [v, 0])))
    return readingText(JSON.parse(a.head()) as Reading)
  }
  check('球の外側の点', read([R`x^2+y^2+z^2=a`], { a: 4 }, [1, 2, 2]), '左辺 − 右辺 = 5')
  check('棒の中', read([set(bars)], {}, [0.5, 0.5, 0.5]), '中')
  check('棒の外', read([set(bars)], {}, [0.5, 0.9, 0.5]), '外')
  // サンプル: 開いた点の値。2 本の棒の中・2e^(−1.44)・3 cos 1
  const at0 = (view: PlotItem['view']) => crossOf(view, cube)
  const shown = samples.map((s) => {
    const sliders = Object.fromEntries(s.items.filter((i) => i.param).map((i) => [i.param!, Number(i.latex.split('=')[1])]))
    const item = s.items.find((i) => !i.param)!
    return read([item.latex], sliders, at0((item.options as { view?: PlotItem['view'] }).view))
  })
  check('サンプルの値', shown, ['中', `値 ${numberText(2 * Math.exp(-1.44))}`, `左辺 − 右辺 = ${numberText(3 * Math.cos(1))}`])
}

if (failures > 0) throw new Error(`tripleSlices: ${failures} 個`)
console.log('tripleSlices: ok')
