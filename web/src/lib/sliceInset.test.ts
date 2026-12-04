// sliceInset.ts（文書 10 の SL7。どこの断面かの小さな 3D の図）のテスト。実行: npm test
import { HOME_VIEW_DIRECTION, INSET_ID_BASE, INSET_IMPLICIT_RESOLUTION, INSET_MIN_RATIO, INSET_RESOLUTION, INSET_SIZE, INSET_SIZE_NARROW, insetHalf, insetKey, insetRequest, insetScale, insetSize, planeCorners, SliceInset, toInset } from './sliceInset.ts'
import { PLOT_NO_REFINE, type Domain, type PlotRequest } from './types.ts'

function ok(cond: boolean, msg: string) {
  if (!cond) throw new Error(msg)
}
const near = (a: number, b: number, tol = 1e-9) => Math.abs(a - b) <= tol
const nearV = (a: readonly number[], b: readonly number[], tol = 1e-6) => a.length === b.length && a.every((x, k) => near(x, b[k], tol))

const cube: Domain = { xmin: -5, xmax: 5, ymin: -5, ymax: 5, zmin: -5, zmax: 5 }
const flat: Domain = { xmin: -10, xmax: 10, ymin: 0, ymax: 6, zmin: -0.1, zmax: 0.1 }

// 大きさ
ok(insetSize(false) === INSET_SIZE && insetSize(true) === INSET_SIZE_NARROW, '大きさ 160・狭い画面 110')
ok(INSET_SIZE === 160 && INSET_SIZE_NARROW === 110, '計画の数')
ok(nearV(HOME_VIEW_DIRECTION, [1.1, -1.5, 0.9]), '3D の最初の視点と同じ向き')

// 倍率: 立方体は 1 辺 2（中心が原点）
ok(nearV(insetScale(cube), [0.2, 0.2, 0.2]), '立方体の倍率')
ok(nearV(insetHalf(cube), [1, 1, 1]), '立方体の半分の大きさ')
ok(nearV(toInset(cube, [5, -5, 0]), [1, -1, 0]), '角の位置')
// 平たい箱: 長い辺が 2、短い辺は長い辺の 1/4 より短くしない
const h = insetHalf(flat)
ok(near(h[0], 1) && near(h[1], 0.3) && near(h[2], INSET_MIN_RATIO), `平たい箱の半分の大きさ ${h}`)
ok(nearV(toInset(flat, [10, 6, 0.1]), [1, 0.3, 0.25]), '平たい箱の角')
ok(nearV(toInset(flat, [0, 3, 0]), [0, 0, 0]), '平たい箱の中心')
// 壊れた箱でも数が出る
ok(insetScale({ ...cube, zmin: 1, zmax: 1 }).every(Number.isFinite), '長さ 0 の辺')

// 平面の角: 設定の座標 plane = pos の面を、箱で切った長方形
const xy = planeCorners(cube, 2, 1.5)
ok(xy.every((p) => p[2] === 1.5), 'xy 平面は z = c')
ok(nearV(xy.flat(), [-5, -5, 1.5, 5, -5, 1.5, 5, 5, 1.5, -5, 5, 1.5]), 'xy 平面の角')
const yz = planeCorners(flat, 0, -3)
ok(yz.every((p) => p[0] === -3), 'yz 平面は x = c')
ok(nearV(yz.flat(), [-3, 0, -0.1, -3, 6, -0.1, -3, 6, 0.1, -3, 0, 0.1]), 'yz 平面の角（y, z の順）')
const zx = planeCorners(flat, 1, 2.5)
ok(zx.every((p) => p[1] === 2.5), 'zx 平面は y = c')
ok(nearV(zx.flat(), [-10, 2.5, -0.1, -10, 2.5, 0.1, 10, 2.5, 0.1, 10, 2.5, -0.1]), 'zx 平面の角（z, x の順）')

// 図の面: 位置を動かすと、面の 4 隅が c と箱の範囲から決まる位置に動く（完了の条件 1）。行列だけで、形は作り直さない
const inset = new SliceInset()
inset.setBox(flat, ['x', 'y', 'z'])
const geo = inset.plane.geometry
for (const [plane, c] of [[2, 0.01], [2, 0.07], [2, -0.1], [0, -3], [0, 9.5], [1, 0], [1, 5.9]] as const) {
  ok(inset.setPlane(plane, c), '変わったら true')
  const got = inset.planeWorldCorners()
  const want = planeCorners(flat, plane, c).map((p) => toInset(flat, p))
  ok(got.length === 4 && got.every((p, k) => nearV(p, want[k], 1e-6)), `面 ${plane} の位置 ${c}: ${JSON.stringify(got)} ≠ ${JSON.stringify(want)}`)
  // 面の座標 plane の値は c の図の座標
  const t = toInset(flat, [plane === 0 ? c : 0, plane === 1 ? c : 0, plane === 2 ? c : 0])[plane]
  ok(got.every((p) => near(p[plane], t, 1e-6)), `面 ${plane} は図の座標 ${t}`)
  ok(inset.edge.matrix.equals(inset.plane.matrix), '縁の線も同じ位置')
}
ok(inset.plane.geometry === geo, '面の形は作り直さない')
ok(!inset.setPlane(1, 5.9), '同じなら false（描き直さない）')
// 平面を切り替えると、面の向き（法線）が変わる
inset.setPlane(2, 0)
const n2 = inset.planeWorldCorners()
ok(n2.every((p) => near(p[2], 0)), 'xy 平面は図の z が一定')
inset.setPlane(0, 0)
ok(inset.planeWorldCorners().every((p) => near(p[0], 0)) && !inset.planeWorldCorners().every((p) => near(p[2], 0)), 'yz 平面は図の x が一定')
// 箱を変えても、今の平面・位置のまま置き直す
inset.setPlane(2, 2)
inset.setBox(cube, ['x', 'y', 'z'])
ok(inset.planeWorldCorners().every((p) => near(p[2], 0.4, 1e-6)), '箱を変えたら置き直す（z = 2 → 0.4）')
// 範囲の外の位置でも、その位置に置く（書き込んだ値）
inset.setPlane(2, 7)
ok(inset.planeWorldCorners().every((p) => near(p[2], 1.4, 1e-6)), '範囲の外の位置')
inset.setPlane(2, NaN)
ok(!inset.plane.visible, '数でない位置では面を隠す')

// 粗い形の依頼: 3D・設定の箱・巡回させない軸・粗い細かさ。位置・画面の範囲・止める箱・2D の矢印の格子は入れない
const base: PlotRequest = {
  requestId: 12,
  itemId: 5,
  source: 'x^2+y^2+z^2=4',
  domain: { xmin: -1.25, xmax: 0.75, ymin: -5, ymax: 5, zmin: -5, zmax: 5 },
  resolution: 150,
  implicitResolution: 200,
  ranges: {},
  params: { a: { re: 1, im: 0, complex: false } },
  space: { dims: 3, axes: [1, 2, 0], slice: [0, 0, 0], ranges: [null, null, null], samples: 24, rotation: [0, 0, 0], center: [0, 0, 0], perspective: 0 },
  stacks: {},
  cut: null,
  complexMode: 'off',
  hidden: null,
  complexCoords: false,
  coord: null,
  definitions: '',
  flat: true,
  flatSlice: true,
  flatPos: 1.5,
  walls: false,
  layers: 1,
  flags: 4,
  arrows: { count: 0, unit: false, stream: 0, view: 3.2 },
  home: { ...cube },
}
const req = insetRequest(base, cube, [0, 1, 2], 0)
ok(!req.flat && !req.flatSlice && req.flatPos === undefined && req.home === undefined, '3D・位置なし・止める箱なし')
ok(req.domain.xmin === -5 && req.domain.xmax === 5, '設定の箱')
ok(req.space.axes.join() === '0,1,2', '巡回させない軸')
ok(req.resolution === INSET_RESOLUTION && req.implicitResolution === INSET_IMPLICIT_RESOLUTION && req.resolution === 40 && req.implicitResolution === 24, '粗い細かさ（陽関数 40・陰関数 24）')
ok(req.flags === PLOT_NO_REFINE && req.inset === true, '細かくしない・覚えない印')
ok(req.itemId === INSET_ID_BASE + 5, '本体と別の番号')
ok(req.arrows?.view === undefined, '2D の矢印の格子は入れない')
ok(base.flatPos === 1.5 && base.space.axes.join() === '1,2,0', '元の依頼は変えない')
// 鍵: 位置・画面の範囲・細かさ・依頼の番号が違っても同じ。式・パラメータ・設定の箱・軸・隠れた座標・回転が違えば違う
const k0 = insetKey(req)
const moved = insetRequest({ ...base, requestId: 99, flatPos: -2, domain: { ...base.domain, xmin: -3 }, resolution: 60, implicitResolution: 50, flags: 1, arrows: { count: 0, unit: false, stream: 0, view: 9 } }, cube, [0, 1, 2], 0)
ok(insetKey(moved) === k0, '位置・画面の範囲では鍵が変わらない')
ok(insetKey(insetRequest({ ...base, source: 'x^2+y^2+z^2=3' }, cube, [0, 1, 2], 0)) !== k0, '式')
ok(insetKey(insetRequest({ ...base, params: { a: { re: 2, im: 0, complex: false } } }, cube, [0, 1, 2], 0)) !== k0, 'パラメータ')
ok(insetKey(insetRequest(base, { ...cube, zmax: 6 }, [0, 1, 2], 0)) !== k0, '設定の箱')
ok(insetKey(insetRequest(base, cube, [0, 2, 1], 0)) !== k0, '軸')
ok(insetKey(insetRequest({ ...base, space: { ...base.space, slice: [0, 0, 1] } }, cube, [0, 1, 2], 0)) !== k0, '隠れた座標')
ok(insetKey(insetRequest({ ...base, space: { ...base.space, rotation: [0.1, 0, 0] } }, cube, [0, 1, 2], 0)) !== k0, '回転')
ok(insetKey(insetRequest({ ...base, definitions: 'f(x)=x' }, cube, [0, 1, 2], 0)) !== k0, '定義')

console.log('sliceInset.test.ts: ok')
