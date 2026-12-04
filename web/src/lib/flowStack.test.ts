// flowStack.ts のテスト（文書 10 の SL9。流れの絵の断面の積み重ね）。
// - 鍵（flowStackKey）: 位置・細かさ・操作中の印・画面の大きさ・計算する範囲・依頼の番号・矢印の格子では同じ鍵（頼み直さない）、
//   式・パラメータ・定義・設定の箱・平面・流れの絵の設定・切り口で違う鍵
// - 段: 17 → 33 → 65。前の段の断面は使い回し、間の断面だけを頼む。次の段の見積もりが 3 秒を超えたら止める
// - 断面の画像の大きさ: 正確な 1 枚の 1/4 の画素（長いほう 256 まで、FTLE は 128 まで）
// - 読み方（sampleStack。シェーダーと同じ）: 値は双一次と断面の間の線形、分類は近いほう。位置が範囲の外なら端の断面
import {
  flowStackKey,
  flowStackRequest,
  FLOW_STACK_MAX_MS,
  mergeStack,
  newSlices,
  nextFlowStage,
  sampleStack,
  stackDefaults,
  stackPositions,
  stackPx,
  stackSample,
  type FlowStackData,
} from './flowStack.ts'
import { RASTER_CLASS, RASTER_STREAK, RASTER_VALUE } from './rasterColor.ts'
import type { PlotRequest } from './types'

function ok(cond: boolean, msg: string) {
  if (!cond) throw new Error(msg)
}
const near = (a: number, b: number, tol = 1e-12) => Math.abs(a - b) <= tol * Math.max(1, Math.abs(a), Math.abs(b))

// ---- 鍵 ----
const base: PlotRequest = {
  requestId: 3,
  itemId: 7,
  source: "x' = y, y' = x - x^3 - 0.25y, z' = -z",
  domain: { xmin: -3, xmax: 3, ymin: -2, ymax: 2, zmin: -1, zmax: 1 },
  resolution: 150,
  implicitResolution: 120,
  ranges: {},
  params: { a: { re: 1, im: 0, complex: false } },
  space: { dims: 3, axes: [0, 1, 2], slice: [0, 0, 0], ranges: [null, null, null], samples: 24, rotation: [0, 0, 0], center: [0, 0, 0], perspective: 0 },
  stacks: {},
  cut: null,
  complexMode: 'off',
  hidden: null,
  complexCoords: false,
  coord: null,
  definitions: '',
  flat: true,
  flatSlice: true,
  flatPos: 0.25,
  walls: false,
  layers: 1,
  flags: 0,
  arrows: { count: 0, unit: false, stream: 0, view: 3.2 },
  home: { xmin: -3, xmax: 3, ymin: -3, ymax: 3, zmin: -1, zmax: 1 },
  flow: { kind: 3, time: 30, length: 0, targets: '', px: [1000, 700] },
}
const k0 = flowStackKey(base)
const same: [string, PlotRequest][] = [
  ['位置', { ...base, flatPos: -0.8 }],
  ['細かさ', { ...base, resolution: 40, implicitResolution: 20 }],
  ['操作中の印', { ...base, flags: 1 | 2 | 8 }],
  ['依頼の番号', { ...base, requestId: 99 }],
  ['画面の大きさ', { ...base, flow: { ...base.flow!, px: [400, 300] } }],
  ['計算する範囲（動かしている間の粗い依頼は R、止まっていれば画面）', { ...base, domain: { ...base.domain, xmin: -4.5, xmax: 4.5 } }],
  ['矢印の格子', { ...base, arrows: { count: 0, unit: false, stream: 0, view: 9 } }],
  ['4 次元の遠近感の距離（計算する範囲で変わる。3 次元では使わない）', { ...base, space: { ...base.space, perspective: 8.25 } }],
  ['帯の段階', { ...base, strip: { mode: 'plan', prev: null } }],
]
for (const [what, b] of same) ok(flowStackKey(b) === k0, `${what}では鍵が変わらない`)
const other: [string, PlotRequest][] = [
  ['式', { ...base, source: "x' = y, y' = x - x^3 - 0.3y, z' = -z" }],
  ['パラメータ', { ...base, params: { a: { re: 2, im: 0, complex: false } } }],
  ['定義', { ...base, definitions: 'f(x)=x' }],
  ['設定の箱', { ...base, home: { ...base.home!, zmax: 2 } }],
  ['平面（軸の巡回）', { ...base, space: { ...base.space, axes: [1, 2, 0] } }],
  ['T', { ...base, flow: { ...base.flow!, time: 50 } }],
  ['行き先', { ...base, flow: { ...base.flow!, targets: '(1,0,0)' } }],
  ['種類', { ...base, flow: { ...base.flow!, kind: 2 } }],
  ['切り口', { ...base, flatSlice: false }],
  ['表示していない座標の値', { ...base, space: { ...base.space, slice: [0, 0, 0.5] } }],
]
// 4 次元の空間では遠近感が絵に入るので鍵に入れる
const four: PlotRequest = { ...base, space: { ...base.space, dims: 4, axes: [0, 1, 2], slice: [0, 0, 0, 0], perspective: 5 } }
ok(flowStackKey(four) !== flowStackKey({ ...four, space: { ...four.space, perspective: 8 } }), '4 次元の空間では遠近感で鍵が変わる')
for (const [what, b] of other) ok(flowStackKey(b) !== k0, `${what}を変えたら鍵が変わる`)
// FTLE の点のかたまりの有無は、断面の絵に入らない
const ftle: PlotRequest = { ...base, flow: { kind: 2, time: 2, length: 0, targets: '', px: [800, 600], ftle: { dir: 1, blobs: true, centers: '', sheet: 0 } } }
ok(flowStackKey(ftle) === flowStackKey({ ...ftle, flow: { ...ftle.flow!, ftle: { ...ftle.flow!.ftle!, blobs: false } } }), 'かたまりは鍵に入らない')

// ---- 積み重ねの依頼 ----
const sreq = flowStackRequest({ ...ftle, flags: 1 }, [1000, 700])
ok(sreq.flags === 0, '細かく作る')
ok(sreq.flow?.ftle?.blobs === false && ftle.flow?.ftle?.blobs === true, 'かたまりは流さない（元の依頼は変えない）')
ok(flowStackKey(sreq) === flowStackKey(ftle), '積み重ねの依頼も同じ鍵')

// ---- 断面の画像の大きさ ----
// 計算エンジンの画像は px の 1/2（長いほう 512 まで）。積み重ねは正確な 1 枚（画面の 1/2）の縦横 1/2
const img = (px: [number, number]) => [px[0] / 2, px[1] / 2]
let [w, h] = img(stackPx([1000, 700], 3))
ok(w === 250 && h === 175, `1000 × 700 の画面: 250 × 175（${w} × ${h}）`)
;[w, h] = img(stackPx([2400, 1200], 3))
ok(w === 256 && h === 128, `大きい画面は長いほう 256（${w} × ${h}）`)
;[w, h] = img(stackPx([1000, 700], 2))
ok(w === 128 && Math.abs(h - 89.6) < 0.6, `FTLE は長いほう 128（${w} × ${h}）`)
;[w, h] = img(stackPx([1000, 700], 1))
ok(w === 250, 'LIC は 256 まで')

// ---- 段 ----
ok(nextFlowStage(0) === 17, '最初は 17 枚')
ok(nextFlowStage(17, 20) === 33 && nextFlowStage(33, 20) === 65 && nextFlowStage(65, 1) === null, '17 → 33 → 65 で終わり')
ok(nextFlowStage(17, FLOW_STACK_MAX_MS / 16 + 1) === null, '次の段（16 枚）の見積もりが 3 秒を超えたら止める')
ok(nextFlowStage(33, FLOW_STACK_MAX_MS / 32 - 1) === 65, '3 秒以内なら 65 枚まで')
const p17 = stackPositions(17, -1, 1)
ok(p17.length === 17 && p17[0] === -1 && p17[16] === 1 && near(p17[8], 0) && near(p17[1] - p17[0], 0.125), '17 枚は両端を含めて等分')
ok(newSlices(0, 17).length === 17, '最初の段は全部')
const n33 = newSlices(17, 33)
ok(n33.length === 16 && n33.every((k) => k % 2 === 1), '33 枚の段で頼むのは間の 16 枚（奇数番）')
const p33 = stackPositions(33, -1, 1)
ok(p17.every((z, k) => near(z, p33[2 * k])), '前の段の断面は次の段の偶数番と同じ位置')
ok(newSlices(33, 65).length === 32, '65 枚の段で頼むのは 32 枚')

// mergeStack: 前の段の断面と新しい断面を、位置の順に並べる
const size = 2
const prev = new Float32Array(3 * size).map((_, i) => Math.floor(i / size) * 10)
const fresh = [new Float32Array([5, 5]), new Float32Array([15, 15])]
const merged = mergeStack(prev, 3, 5, fresh, size)
ok([...merged].join() === '0,0,5,5,10,10,15,15,20,20', `つなぎ方（${[...merged].join()}）`)
ok([...mergeStack(null, 0, 2, [new Float32Array([1, 2]), new Float32Array([3, 4])], 2)].join() === '1,2,3,4', '最初の段')

// ---- 読み方 ----
// 値: v = x + 2y + 3c（画素の中心の値）。中の点は 1 次式どおり（双一次・線形の補間は 1 次式を正確に読む）
const stackOf = (kind: FlowStackData['kind'], f: (x: number, y: number, c: number) => number): FlowStackData => {
  const s: FlowStackData = { kind, w: 8, h: 6, rect: [-2, 2, -1.5, 1.5], n: 5, z0: -1, z1: 1, data: new Float32Array(8 * 6 * 5 * 2) }
  const zs = stackPositions(s.n, s.z0, s.z1)
  for (let k = 0; k < s.n; k++)
    for (let j = 0; j < s.h; j++)
      for (let i = 0; i < s.w; i++) {
        const x = -2 + ((i + 0.5) * 4) / s.w
        const y = -1.5 + ((j + 0.5) * 3) / s.h
        s.data[((k * s.h + j) * s.w + i) * 2] = f(x, y, zs[k])
        s.data[((k * s.h + j) * s.w + i) * 2 + 1] = 7
      }
  return s
}
const lin = stackOf(RASTER_VALUE, (x, y, c) => x + 2 * y + 3 * c)
for (const [x, y, c] of [
  [0.1, 0.2, 0.3],
  [-1.6, 1.1, -0.77],
  [1.0, -0.9, 0.999],
]) {
  const v = sampleStack(lin, x, y, c)!
  ok(Math.abs(v - (x + 2 * y + 3 * c)) < 1e-5, `1 次式を読む (${x}, ${y}, ${c}): ${v}`)
}
ok(sampleStack(lin, 0, 0, 0, 1) === 7, '2 つ目のチャンネル')
ok(sampleStack(lin, 2.1, 0, 0) === null, '範囲の外は無し')
ok(Math.abs(sampleStack(lin, 0.25, 0.25, 5)! - sampleStack(lin, 0.25, 0.25, 1)!) < 1e-9, '位置が範囲の外なら端の断面')
// 分類: 近いほうの断面（番号を混ぜない）
const cls = stackOf(RASTER_CLASS, (x, _y, c) => (c < 0 ? 0 : x < 0 ? 1 : 2))
ok(sampleStack(cls, -1, 0, -0.26) === 0 && sampleStack(cls, -1, 0, -0.24) === 1 && sampleStack(cls, 1, 0, 0.1) === 2, '分類は近いほうの断面・画素')
ok([0, 1, 2].includes(sampleStack(cls, -0.01, 0, 0.3)!), '分類は番号のどれか（混ぜない）')

// ---- 色の範囲 ----
// 値の画像と同じ決め方（1 %〜99 %）を、断面の全部の画素で
const d = stackDefaults(lin)
ok(d.range[0] < -5 && d.range[1] > 5, `範囲は断面の全部から（${d.range}）`)
const big: FlowStackData = { kind: RASTER_STREAK, w: 300, h: 200, rect: [0, 1, 0, 1], n: 9, z0: 0, z1: 1, data: new Float32Array(300 * 200 * 9 * 2).fill(0.5) }
const sample = stackSample(big)
ok(sample.w <= 200_000 && sample.channels === 2 && sample.kind === RASTER_STREAK, `間引いた画素（${sample.w}）`)

console.log('flowStack.test.ts: ok')
