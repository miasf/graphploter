// 流れの絵の断面の積み重ね（文書 10 の SL9）の、three.js を使わない部分。
//
// 3 成分の場の LIC・FTLE、3 つの状態の常微分方程式の吸引域・FTLE は、2D の切り口では断面の位置 c ごとに絵が違う（計算エンジンの
// 3 次元の断面。画像の情報の 9 つ目が断面の位置）。正確な 1 枚が届いた後、位置の範囲（設定の箱の縦）を等分した断面を、画面の範囲 R の
// 1/4 の画素（長いほう 256 まで。FTLE は 128 まで）で 17 → 33 → 65 枚頼んで積み重ね、位置を動かしている間はそこから切って塗る
// （flowStackMaterial.ts。値は断面の間を線形に補間、分類は近いほうの断面）。止まったら正確な 1 枚に戻す。
//
// - 鍵（flowStackKey）: 依頼から位置・細かさ・操作中の印・画面の大きさ・計算する範囲を抜いたもの（式・定義・パラメータ・設定の箱・平面・
//   流れの絵の設定が入る）。鍵が変わったら（式やパラメータを変えた）積み重ねはすぐ捨てる。画面を動かしたら、止まって正確な 1 枚が届いたとき
//   （画像の範囲が積み重ねの範囲と違う）に捨てて作り直す（App.svelte。動かしている間の粗い依頼は範囲 R が違うので、範囲は鍵に入れない）
// - 段（nextFlowStage）: 17 → 33 → 65 枚。前の段の断面は使い回し、間の断面だけを頼む。次の段の見積もりが 3 秒を超えたら止める
// - 計画は 1 回だけ（担当の Worker）。断面は計画の 5 つ目（断面の縦の座標）だけを書き換えて、空いている Worker に配る（plotClient.ts）

import type { PlotRequest } from './types'
import { rasterDefaults, RASTER_CLASS, type RasterInfo, type RasterKind, type RasterOptions } from './rasterColor.ts'

/** 積み重ねの段（断面の数） */
export const FLOW_STACK_STAGES = [17, 33, 65] as const
/** 次の段の見積もりがこれ（ms）を超えたら止める */
export const FLOW_STACK_MAX_MS = 3000
/** 断面の画像の長いほうの画素の数の上限（FTLE は画素ごとに 3 次元で流すので半分） */
export const FLOW_STACK_SIDE = 256
export const FLOW_STACK_SIDE_FTLE = 128

/** 積み重ね（届いた全部の断面） */
export interface FlowStackData {
  kind: RasterKind
  /** 断面の画像の画素の数 */
  w: number
  h: number
  /** 画像の範囲 [x0, x1, y0, y1]（積み重ねを作ったときの画面の範囲 R） */
  rect: [number, number, number, number]
  /** 断面の数と、最初・最後の断面の縦の座標（その間を等分） */
  n: number
  z0: number
  z1: number
  /** 断面ごとに w·h·2 個（断面の順。断面の中は行ごと、下の行から。画像と同じ並び）。値が無い所は NaN */
  data: Float32Array
}

/**
 * 積み重ねの鍵（依頼の番号・位置・細かさ・操作中の印・画面の大きさ・計算する範囲・帯の段階は入れない）。
 * 4 次元の遠近感の距離（space.perspective）は計算する範囲から決まる（動かしている間の粗い依頼は R が広いので違う）ので、3 次元までの空間では入れない
 */
export function flowStackKey(req: PlotRequest): string {
  const { requestId: _r, flatPos: _c, flags: _f, resolution: _res, implicitResolution: _ires, strip: _s, field: _d, poiOnly: _p, sliceArea: _a, volume: _v, inset: _i, domain: _dom, arrows: _ar, ...rest } = req
  const flow = rest.flow && { ...rest.flow, px: null, ftle: rest.flow.ftle && { ...rest.flow.ftle, blobs: false } }
  const space = rest.space.dims <= 3 ? { ...rest.space, perspective: 0 } : rest.space
  return JSON.stringify({ ...rest, space, flow })
}

/** n 枚の断面の縦の座標（z0〜z1 を等分。両端を含む） */
export function stackPositions(n: number, z0: number, z1: number): number[] {
  return Array.from({ length: n }, (_, k) => (n === 1 ? z0 : z0 + ((z1 - z0) * k) / (n - 1)))
}

/**
 * 次の段（断面の数）。無ければ null。have は届いている断面の数（0 なら最初の段）、perSlice は今までの断面 1 枚あたりの時間（ms。
 * 次の段は、新しく頼む断面の数に比例すると見積もる）
 */
export function nextFlowStage(have: number, perSlice?: number): number | null {
  const k = FLOW_STACK_STAGES.findIndex((s) => s > have)
  if (k < 0) return null
  const next = FLOW_STACK_STAGES[k]
  if (have > 0 && perSlice !== undefined && perSlice * (next - have) > FLOW_STACK_MAX_MS) return null
  return next
}

/** 段 next で新しく頼む断面の、段 next の中の番号（前の段 have の断面は 2 つおきに入っている。have = 0 なら全部） */
export function newSlices(have: number, next: number): number[] {
  if (have === 0) return Array.from({ length: next }, (_, k) => k)
  const step = (next - 1) / (have - 1)
  return Array.from({ length: next }, (_, k) => k).filter((k) => k % step !== 0)
}

/**
 * 段 have の積み重ねの断面と、新しく届いた断面（番号 fresh の順）から、段 next の積み重ねを作る。
 * 断面 1 枚は w·h·2 個
 */
export function mergeStack(prev: Float32Array | null, have: number, next: number, fresh: Float32Array[], size: number): Float32Array {
  const out = new Float32Array(next * size)
  const step = have > 1 ? (next - 1) / (have - 1) : 1
  let f = 0
  for (let k = 0; k < next; k++) {
    const src = prev && have > 0 && k % step === 0 ? prev.subarray((k / step) * size, (k / step + 1) * size) : fresh[f++]
    out.set(src, k * size)
  }
  return out
}

/**
 * 断面の画像の画面の大きさ（計算エンジンの flow_style の px）: 正確な 1 枚は画面の画素の 1/2 なので、その 1/4 の画素（縦横 1/2）になるように
 * 画面の大きさの 1/2 を渡す。長いほうが FLOW_STACK_SIDE（FTLE は FLOW_STACK_SIDE_FTLE）を超えないように縮める
 */
export function stackPx(view: [number, number], kind: number): [number, number] {
  const side = kind === 2 ? FLOW_STACK_SIDE_FTLE : FLOW_STACK_SIDE
  const [w, h] = [Math.max(1, view[0] / 2), Math.max(1, view[1] / 2)]
  // 計算エンジンの画像は px の 1/2
  const s = Math.min(1, (2 * side) / Math.max(w, h))
  return [Math.max(16, Math.round(w * s)), Math.max(16, Math.round(h * s))]
}

/**
 * 積み重ねの依頼: 本体の依頼から、画面の大きさを断面の大きさにし、細かく作る（操作中の印・2 段階の表示の印を外す）。
 * FTLE の点のかたまりは流さない
 */
export function flowStackRequest(base: PlotRequest, view: [number, number]): PlotRequest {
  const flow = base.flow && { ...base.flow, px: stackPx(view, base.flow.kind), ...(base.flow.ftle ? { ftle: { ...base.flow.ftle, blobs: false } } : {}) }
  return { ...base, flow: flow ?? undefined, flags: 0 }
}

/**
 * 積み重ねの色の範囲を決める画素: 断面の全部から間引いた画素（最大 20 万画素）を、画像（RasterInfo）の形にしたもの。
 * 正確な 1 枚と同じ rasterDefaults に渡す（分類は範囲を使わない）
 */
export function stackSample(s: FlowStackData): RasterInfo {
  const pixels = s.data.length / 2
  const stride = Math.max(1, Math.ceil(pixels / 200_000))
  const sub = new Float32Array(Math.ceil(pixels / stride) * 2)
  for (let k = 0, o = 0; k < pixels; k += stride, o += 2) {
    sub[o] = s.data[2 * k]
    sub[o + 1] = s.data[2 * k + 1]
  }
  return { kind: s.kind, w: sub.length / 2, h: 1, rect: s.rect, channels: 2, data: sub, labels: [] }
}

/** 積み重ねの既定の色の設定（stackSample の画素で rasterDefaults） */
export function stackDefaults(s: FlowStackData, valueStyle: 'smooth' | 'ridge' = 'smooth'): RasterOptions {
  return rasterDefaults(stackSample(s), valueStyle)
}

/**
 * 積み重ねを、画面の点 (x, y) と断面の位置 pos で読む（flowStackMaterial.ts のシェーダーと同じ: 値は双一次と断面の間の線形の補間、
 * 分類は近いほうの画素と断面）。範囲の外は null。値が無い所（NaN）を含む補間は NaN
 */
export function sampleStack(s: FlowStackData, x: number, y: number, pos: number, channel = 0): number | null {
  const [x0, x1, y0, y1] = s.rect
  const u = (x - x0) / (x1 - x0)
  const v = (y - y0) / (y1 - y0)
  if (!(u >= 0 && u <= 1 && v >= 0 && v <= 1)) return null
  const t = s.z1 > s.z0 ? Math.min(1, Math.max(0, (pos - s.z0) / (s.z1 - s.z0))) : 0
  const f = t * (s.n - 1)
  const at = (i: number, j: number, k: number) => s.data[((k * s.h + j) * s.w + i) * 2 + channel]
  const clampI = (i: number, n: number) => Math.min(n - 1, Math.max(0, i))
  if (s.kind === RASTER_CLASS) {
    // 近いほう（テクスチャの NearestFilter と同じ: 画素の中心は (i + ½)/w）
    return at(clampI(Math.floor(u * s.w), s.w), clampI(Math.floor(v * s.h), s.h), Math.round(f))
  }
  // 双一次（画素の中心で値。端は端の画素の値: ClampToEdge と同じ）と、断面の間の線形
  const gx = u * s.w - 0.5
  const gy = v * s.h - 0.5
  const i0 = Math.floor(gx)
  const j0 = Math.floor(gy)
  const fx = gx - i0
  const fy = gy - j0
  const k0 = Math.min(s.n - 2, Math.max(0, Math.floor(f)))
  const fz = s.n > 1 ? f - k0 : 0
  const plane = (k: number) => {
    const a = at(clampI(i0, s.w), clampI(j0, s.h), k)
    const b = at(clampI(i0 + 1, s.w), clampI(j0, s.h), k)
    const c = at(clampI(i0, s.w), clampI(j0 + 1, s.h), k)
    const d = at(clampI(i0 + 1, s.w), clampI(j0 + 1, s.h), k)
    return (a * (1 - fx) + b * fx) * (1 - fy) + (c * (1 - fx) + d * fx) * fy
  }
  if (s.n === 1) return plane(0)
  return plane(k0) * (1 - fz) + plane(k0 + 1) * fz
}
