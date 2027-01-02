// 注目する点の札の文と、「グラフを押したら値を出す」の設定の読み替え（文書 15 の PI2）のテスト
import { PICK_KEY_2D, PICK_KEY_3D, PICK_KEY_OLD, POI_CUT_NOTE, POI_KIND_NAMES, loadPickSetting, orderKinds, overlapNote, partnerKind, pickNum, poiKindName, poiLabel, readPickSetting, readPoiInfo, samePlane, flatCoords, nearestSameKinds } from './poiText.ts'

function check(actual: unknown, expected: unknown) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) {
    throw new Error(`${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
  }
}

const xy = { h: 'x', v: 'y' }

// 種類の名前（2.6 の表。0〜17 の全部）
check(POI_KIND_NAMES.length, 18)
check(
  POI_KIND_NAMES.map((_, k) => poiKindName(k, { h: 'x', v: 'y', r: 'r' })),
  ['極大', '極小', '鞍点', '零点', 'y 切片', '停留点', 'x 切片', 'x の極大', 'x の極小', 'y の極大', 'y の極小', 'r の極大', 'r の極小', '交点', '端点', '角', '自分と交わる点', '孤立した点'],
)
// 3D・ほかの座標の名前（表示中の名前に置き換える）
check(poiKindName(4, { h: 'x', v: 'z' }), 'z 切片')
check(poiKindName(11, { h: 'x', v: 'y' }), 'r の極大')
check(poiKindName(99, xy), '')

// 並び: 場所の種類（角・端点・交点・自分と交わる点・孤立した点）が先、残りは番号の順
check(orderKinds([4, 3, 1]), [1, 3, 4])
check(orderKinds([6, 13, 14, 15, 1, 13]), [15, 14, 13, 1, 6])

// 完了の条件: y=x^2 の原点、○ の端点
check(poiLabel([1, 3, 4], true, '(0, 0)', [], xy), '極小・零点・y 切片\n(0, 0)')
check(poiLabel([14], false, '(0, 0)', [], xy), '端点（含まない）\n(0, 0)')
// 種類が無い（曲線の上の点）・注意の行（z = f(x, y) の 2D は z の値。D23）
check(poiLabel([], true, '(1, 1, 0)', [], xy), '(1, 1, 0)')
check(poiLabel([1], true, '(0, 0)', ['z = −1'], xy), '極小\n(0, 0)\nz = −1')

// PI3: 陰関数・媒介変数・極座標の種類（円の (2, 0)・リサジューの原点・極座標の一番遠い点）と、上限で切った注意（D13）
check(poiLabel([6, 7], true, '(2, 0)', [], xy), 'x 切片・x の極大\n(2, 0)')
check(poiLabel([4, 6, 16], true, '(0, 0)', [], xy), '自分と交わる点・y 切片・x 切片\n(0, 0)')
check(poiLabel([11, 6, 7], true, '(1.5, 0)', [], { h: 'x', v: 'y', r: 'r' }), 'x 切片・x の極大・r の極大\n(1.5, 0)')
check(poiLabel([3], true, '(0.314159, 0)', [POI_CUT_NOTE], xy), '零点\n(0.314159, 0)\n多すぎるので途中まで（画面の中心に近い 100 個）')

// 数の桁
check(pickNum(0, 20), '0')
check(pickNum(1e-12, 20), '0')
check(pickNum(-1, 20), '−1')
check(pickNum(Math.sqrt(3), 20), '1.73205')
// 0 にする幅は表示の幅に比例（幅 1e4 なら 1e-6 は 0）
check(pickNum(1e-6, 1e4), '0')
check(pickNum(1e-6, 10), '0.000001')
// 拡大した画面では、画面の中の場所が見分けられる桁まで
check(pickNum(1000.0005, 0.001), '1000.0005')
check(pickNum(2.00005, 0.0001), '2.00005')
check(pickNum(-1.23456789, 1e-5), '−1.23456789')
check(pickNum(3e-11, 1e-10), '3e−11')
check(pickNum(1e-20, 1e-10), '0')
// 広い画面では、今までどおり 6 桁
check(pickNum(31.41592653, 10), '31.4159')
check(pickNum(1000.0005, 2000), '1000')

// 古い設定の読み替え（D19）
const table: [Record<string, string>, { pick2d: boolean; pick3d: boolean }, Record<string, string>][] = [
  // 何も無い（初めて開いたブラウザ）→ 2D 入・3D 切。何も書かない
  [{}, { pick2d: true, pick3d: false }, {}],
  // 古いキー '1' → 入・入
  [{ [PICK_KEY_OLD]: '1' }, { pick2d: true, pick3d: true }, { [PICK_KEY_2D]: '1', [PICK_KEY_3D]: '1' }],
  // 古いキー '0' → 2D は入・3D は切
  [{ [PICK_KEY_OLD]: '0' }, { pick2d: true, pick3d: false }, { [PICK_KEY_2D]: '1', [PICK_KEY_3D]: '0' }],
  // 新しいキーがあればそれ（2D を切った人は切のまま）
  [{ [PICK_KEY_2D]: '0', [PICK_KEY_3D]: '1' }, { pick2d: false, pick3d: true }, { [PICK_KEY_2D]: '0', [PICK_KEY_3D]: '1' }],
  // 新しいキーと古いキーの両方（古いキーは消す）
  [{ [PICK_KEY_2D]: '1', [PICK_KEY_OLD]: '0' }, { pick2d: true, pick3d: false }, { [PICK_KEY_2D]: '1', [PICK_KEY_3D]: '0' }],
]
for (const [before, want, after] of table) {
  const m = new Map(Object.entries(before))
  const store = {
    getItem: (k: string) => m.get(k) ?? null,
    setItem: (k: string, v: string) => void m.set(k, v),
    removeItem: (k: string) => void m.delete(k),
  }
  check(loadPickSetting(store), want)
  // 読んだ後は古いキーが消え、新しい 2 つのキーだけ
  check(Object.fromEntries([...m].sort()), Object.fromEntries(Object.entries(after).sort()))
  // 2 回目に読んでも同じ
  check(loadPickSetting(store), want)
}
// 読むだけ（書けない環境）でも、値は同じ
check(readPickSetting(() => null), { pick2d: true, pick3d: false, migrate: false })
check(readPickSetting((k) => (k === PICK_KEY_OLD ? '0' : null)), { pick2d: true, pick3d: false, migrate: true })

console.log('poiText.test.ts: ok')

// ---- PI4: 交点の相手・付けたし ----

// 交点の札: 「交点（式 3）」、同じ点で相手が 2 つなら「交点（式 2・式 3）」。ほかの種類と並ぶ（円と y = 0 の (2, 0)）
check(poiLabel([13], true, '(1, 1)', [], xy, [3]), '交点（式 3）\n(1, 1)')
check(poiLabel([13], true, '(1, 1)', [], xy, [2, 3]), '交点（式 2・式 3）\n(1, 1)')
check(poiLabel([6, 7, 13], true, '(2, 0)', [], xy, [2]), '交点（式 2）・x 切片・x の極大\n(2, 0)')
// 相手が分からない（番号が無い）ときは名前だけ
check(poiLabel([13], true, '(1, 1)', [], xy), '交点\n(1, 1)')
// 重なりの上を押した札
check(poiLabel([], true, '(1, 1)', [overlapNote(2)], xy), '(1, 1)\n式 2 と重なっている')

// last_poi_info の読み方: 自分の点を切った印・相手ごとの (id, 切った, 重なり)。相手の交点を切っても「切った」
check(readPoiInfo([0, 0]), { cut: false, partners: [] })
check(readPoiInfo(new Float64Array([1, 0])), { cut: true, partners: [] })
check(readPoiInfo([0, 2, 7, 0, 1, 9, 1, 2]), { cut: true, partners: [{ id: 7, cut: false, overlap: 1 }, { id: 9, cut: true, overlap: 2 }] })
check(readPoiInfo([]), { cut: false, partners: [] })

// 相手にする行の種類（D12。説明の先頭の種類）
for (const info of [
  'y = f(x) · 401 点 · 2 ms', 'y = f(x, z)', 'r = f(θ) · 3 ms', '陰関数の曲線 · 1,200 点', '陰関数', '媒介変数表示の曲線 · 401 点',
  // 範囲つきの行・2D の不等式の領域（PI5）
  '不等式の領域（2D） · 3 ms', '陰関数の曲線（不等式で切り取り）', 'y = f(x)（不等式で切り取り） · 401 点', '媒介変数表示の曲線（不等式で切り取り）',
]) {
  check([info, partnerKind(info)], [info, true])
}
for (const info of [
  '数列の点 · 10 点',
  // 媒介変数を使わない組 (p, q)（文書 18 の区切りで種類の文を「点」にした。前は「媒介変数表示の曲線」で相手になっていた）
  '点 · 2 ms',
  '点（不等式で切り取り）',
  'ベクトル場',
  'パラメータ',
  '連立方程式の点（2 個）',
  'z の値で塗り分け',
  '不等式の領域（2D）の投影',
  '不等式の領域',
  '常微分方程式の解曲線',
  '等角写像 w = z^2（格子 17 + 17 本）',
  '',
  undefined,
]) {
  check([info, partnerKind(info)], [info, false])
}

// 同じ平面か（D12。回転・表示中の軸・断面・切り口の位置）
const plane = { space: { dims: 3, axes: [0, 1, 2], rotation: [0, 0, 0], center: [0, 0, 0], slice: [0, 0, 0] }, flatSlice: false }
check(samePlane(plane, { ...plane }), true)
check(samePlane(plane, { ...plane, flatPos: 0 }), true)
check(samePlane(plane, { ...plane, space: { ...plane.space, rotation: [0.5, 0, 0] } }), false)
check(samePlane(plane, { ...plane, space: { ...plane.space, axes: [0, 2, 1] } }), false)
check(samePlane(plane, { ...plane, flatSlice: true, flatPos: 1 }), false)
// 切り口の位置だけ違う依頼は同じ平面（相手の行も選んだ行の頼みの c で読む。PI6）
check(samePlane({ ...plane, flatSlice: true, flatPos: 1 }, { ...plane, flatSlice: true, flatPos: 0 }), true)
check(samePlane({ ...plane, flatSlice: true }, { ...plane, flatSlice: false }), false)

// ---- 断面の札（PI6・D24）----
const sp: [number, number, number] = [6, 6, 6]
// x^2+y^2+z^2=4 の xy 平面 c = 1 の x 切片: 「x 切片・x の極大\n(1.73205, 0, 1)」
check(poiLabel([6, 7], true, flatCoords(1.7320508075688772, 0, 1, 2, sp), [], xy), 'x 切片・x の極大\n(1.73205, 0, 1)')
// yz 平面 c = 0.5（画面の横 = y・縦 = z）: 1 つ目の座標が c。種類の名前は画面の座標の名前
check(poiLabel([6, 7], true, flatCoords(1.9364916731037085, 0, 0.5, 0, sp), [], { h: 'y', v: 'z' }), 'y 切片・y の極大\n(0.5, 1.93649, 0)')
check(flatCoords(0, 1.9364916731037085, 0.5, 0, sp), '(0.5, 0, 1.93649)')
// zx 平面 c = −1（画面の横 = z・縦 = x）: 2 つ目が c
check(flatCoords(1.7320508075688772, 0, -1, 1, sp), '(0, −1, 1.73205)')
check(flatCoords(0, 1.7320508075688772, -1, 1, sp), '(1.73205, −1, 0)')
// 位置が無ければ（投影・縦の座標を使わない行）画面の（横, 縦）
check(flatCoords(1, -2, null, 0, sp), '(1, −2)')
// 小さな数は幅で 0 に（縦の幅で c を丸める）
check(flatCoords(1e-12, 2, 1e-12, 2, sp), '(0, 2, 0)')

// 位置を動かした後に札を出し直す点: 場所ごとの種類の集まりが同じで、一番近い点
{
  const S3 = Math.sqrt(3)
  // 円の 4 点（x 切片・x の極大 / x 切片・x の極小 / y 切片・y の極大 / y 切片・y の極小）。同じ場所の種類は別々に並ぶ
  const pts = [
    [S3, 0, 0, 6, 1, -1], [S3, 0, 0, 7, 1, -1],
    [-S3, 0, 0, 6, 1, -1], [-S3, 0, 0, 8, 1, -1],
    [0, S3, 0, 4, 1, -1], [0, S3, 0, 9, 1, -1],
    [0, -S3, 0, 4, 1, -1], [0, -S3, 0, 10, 1, -1],
  ].flat()
  // c = 0 の (2, 0)（x 切片・x の極大）を押していた → c = 1 の (√3, 0)（並びの 0 点目か 1 点目）
  const i = nearestSameKinds(pts, [7, 6], 2, 0)
  check(i === 0 || i === 1, true)
  check(nearestSameKinds(pts, [8, 6], -2, 0), 2)
  // 種類の集まりが違えば（x 切片だけ）出し直さない
  check(nearestSameKinds(pts, [6], 2, 0), null)
  check(nearestSameKinds([], [6], 0, 0), null)
}
