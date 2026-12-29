import { cAtX, nextStage, readSliceArea, SLICE_STAGES, sliceAreaAt, sliceAreaKey, sliceCurve, slicePath, yOf, type SliceAreaData } from './sliceArea.ts'

function ok(cond: boolean, msg: string) {
  if (!cond) throw new Error(msg)
}
const near = (a: number, b: number, tol: number) => Math.abs(a - b) <= tol

/** チェビシェフ・ロバットの点 n 個（[a, b]。計算エンジンと同じ並び） */
function lobatto(a: number, b: number, n: number): number[] {
  const m = n - 1
  return Array.from({ length: n }, (_, k) => (k === 0 ? a : k === m ? b : (a + b) / 2 - ((b - a) / 2) * Math.cos((Math.PI * k) / m)))
}
/** 計算エンジンの返す形の列 */
function packed(support: [number, number] | null, total: number, c: number[], a: number[], approx = false): number[] {
  return [support?.[0] ?? NaN, support?.[1] ?? NaN, total, approx ? 1 : 0, c.length, ...c, ...a]
}

// 読む: 形が合わなければ null
ok(readSliceArea([1, 2]) === null, '短すぎる列')
ok(readSliceArea([0, 1, 0, 0, 2, 0, 1, 5]) === null, '点の数と長さが合わない')
const empty = readSliceArea(packed(null, 0, [], []))!
ok(empty.support === null && empty.c.length === 0 && empty.total === 0, '空の領域')
ok(sliceAreaAt(empty, 0.3) === 0, '空なら 0')

// 球体 x² + y² + z² ≤ 4 の断面積 π(4 − c²): 9 点の補間多項式が、どの c でも真の値（2 次式なので正確）。範囲の外は 0
const A = (c: number) => Math.PI * (4 - c * c)
for (const n of SLICE_STAGES) {
  const cs = lobatto(-2, 2, n)
  const d = readSliceArea(packed([-2, 2], (32 * Math.PI) / 3, cs, cs.map(A)))!
  ok(d.c.length === n && d.support![0] === -2, `${n} 点を読む`)
  for (const c of [-1.999, -1.3, 0, 0.37, 1.5, 2]) ok(near(sliceAreaAt(d, c), A(c), 1e-9 * A(0)), `${n} 点: c = ${c} で ${sliceAreaAt(d, c)}`)
  ok(sliceAreaAt(d, -2.5) === 0 && sliceAreaAt(d, 3) === 0, '範囲の外は 0')
  // 点の上はその値そのもの
  ok(d.c.every((c, k) => sliceAreaAt(d, c) === d.a[k]), '点の上')
}

// 4 次式 π(4 − c²)²/8 も 9 点で正確（SL6 の 2 つ目の例）
{
  const B = (c: number) => (Math.PI * (4 - c * c) ** 2) / 8
  const cs = lobatto(-2, 2, 9)
  const d = readSliceArea(packed([-2, 2], (64 * Math.PI) / 15, cs, cs.map(B)))!
  ok(near(sliceAreaAt(d, 0), 2 * Math.PI, 1e-12), 'A(0) = 2π')
  ok(near(sliceAreaAt(d, 1.1), B(1.1), 1e-12), 'A(1.1)')
}

// 計算できない点があれば、その隣の間は NaN、ほかは直線
{
  const d: SliceAreaData = { support: [0, 3], total: NaN, approximate: true, c: [0, 1, 2, 3], a: [1, 2, NaN, 4] }
  ok(near(sliceAreaAt(d, 0.5), 1.5, 1e-12), '直線でつなぐ')
  ok(Number.isNaN(sliceAreaAt(d, 1.5)), '計算できない点の隣は NaN')
  // 線は NaN の所で切れる
  const { points, yRange } = sliceCurve(d, [-1, 4], 30)
  const path = slicePath(points, [-1, 4], yRange, 300, 72)
  ok((path.match(/M/g) ?? []).length >= 2, `線が切れる: ${path.slice(0, 60)}`)
}

// グラフ: 縦の範囲は 0 を含み、範囲の外は 0 の線。立方体（A = 4 が [-1, 1]）は端で 0 から 4 へ縦に上がる
{
  const cs = lobatto(-1, 1, 9)
  const d = readSliceArea(packed([-1, 1], 8, cs, cs.map(() => 4)))!
  const { points, yRange } = sliceCurve(d, [-5, 5])
  ok(yRange[0] === 0 && yRange[1] === 4, `縦の範囲 ${yRange}`)
  ok(points[0][0] === -5 && points[0][1] === 0 && points[points.length - 1][0] === 5 && points[points.length - 1][1] === 0, '両端は 0')
  const at = points.findIndex((p) => p[0] === -1)
  ok(points[at][1] === 0 && points[at + 1][0] === -1 && points[at + 1][1] === 4, '端で縦に上がる')
  // 並びは c の小さい順
  ok(points.every((p, k) => k === 0 || points[k - 1][0] <= p[0]), '小さい順')
  // 縦の位置: 0 は下の端の余白の所、4 は上の端の余白の所
  ok(yOf(0, yRange, 72) === 66 && yOf(4, yRange, 72) === 6, '縦の位置')
}
// 負の値も含める（f = z の立方体）
{
  const cs = lobatto(-1, 1, 9)
  const { yRange } = sliceCurve(readSliceArea(packed([-1, 1], 0, cs, cs.map((c) => 4 * c)))!, [-5, 5])
  ok(near(yRange[0], -4, 1e-12) && near(yRange[1], 4, 1e-12), `負の値 ${yRange}`)
}
// すべて 0 なら [0, 1]
ok(JSON.stringify(sliceCurve(empty, [-1, 1]).yRange) === '[0,1]', 'すべて 0')

// グラフを押した位置 → c（範囲の中に収める）
ok(cAtX(0, [-5, 5], 200) === -5 && cAtX(200, [-5, 5], 200) === 5 && cAtX(50, [-5, 5], 200) === -2.5, '押した位置')
ok(cAtX(-30, [-5, 5], 200) === -5 && cAtX(999, [-5, 5], 200) === 5, '範囲の外は端')

// 段: 9 → 17 → 33 → 65 → 終わり。前の段の点は次の段の点に全部含まれる（計算エンジンが覚えた値を使う）
ok(nextStage(0) === 9 && nextStage(9) === 17 && nextStage(33) === 65 && nextStage(65) === undefined, '段')
for (let k = 0; k + 1 < SLICE_STAGES.length; k++) {
  const fine = lobatto(-2, 3, SLICE_STAGES[k + 1])
  ok(lobatto(-2, 3, SLICE_STAGES[k]).every((c) => fine.some((x) => Math.abs(x - c) < 1e-12)), `段 ${SLICE_STAGES[k]} の点が次に含まれる`)
}

// 鍵: 断面の位置・計算する範囲・細かさ・印では変わらず、式・パラメータ・設定の箱・縦の範囲で変わる
{
  const base = { source: 'x^2+y^2+z^2<=4', params: { a: { re: 1, im: 0 } }, definitions: '', space: { axes: [0, 1, 2] }, home: { zmin: -5, zmax: 5 }, flatPos: 0.3, domain: { xmin: -1 }, resolution: 150, flags: 4, requestId: 7 }
  const k0 = sliceAreaKey(base, [-5, 5])
  ok(sliceAreaKey({ ...base, flatPos: 1.7, domain: { xmin: -3 }, resolution: 40, flags: 0, requestId: 9 } as typeof base, [-5, 5]) === k0, '位置・範囲では変わらない')
  ok(sliceAreaKey({ ...base, source: 'x^2+y^2+z^2<=3' }, [-5, 5]) !== k0, '式')
  ok(sliceAreaKey({ ...base, params: { a: { re: 2, im: 0 } } }, [-5, 5]) !== k0, 'パラメータ')
  ok(sliceAreaKey({ ...base, home: { zmin: -4, zmax: 5 } }, [-5, 5]) !== k0, '設定の箱')
  ok(sliceAreaKey({ ...base, space: { axes: [1, 2, 0] } }, [-5, 5]) !== k0, '平面（軸）')
  ok(sliceAreaKey(base, [-4, 5]) !== k0, '縦の範囲')
}


// 座標面の上の積分（SL13）: 最後に合計の種類（0: ∫A dc、1: ∭ f dV）。平面の断面の列には無い
{
  const area = readSliceArea([0, 2, 33.5, 0, 2, 0, 2, 0, 50.2, 0])!
  ok(area.totalKind === 'area' && area.c.length === 2 && area.a[1] === 50.2, '座標面の ∫A dc')
  const vol = readSliceArea([0, 3, 33.5, 0, 2, 0, 3, 0, 0, 1])!
  ok(vol.totalKind === 'volume', '座標面の ∭ f dV')
  ok(readSliceArea([0, 2, 1, 0, 2, 0, 2, 0, 1])!.totalKind === undefined, '平面の断面は種類なし')
  const base = { source: 's', params: {}, space: {} }
  ok(sliceAreaKey(base, [0, 1]) === sliceAreaKey({ ...base, domain: { xmin: 9 } }, [0, 1]), '平面の鍵は範囲を入れない')
  ok(sliceAreaKey({ ...base, surface: { map: 'a' } }, [0, 1]) !== sliceAreaKey({ ...base, surface: { map: 'b' } }, [0, 1]), '座標面の鍵は写像を入れる')
}
console.log('sliceArea.test.ts: ok')
