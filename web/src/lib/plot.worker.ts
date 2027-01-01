// 計算担当の Web Worker。
// 重い計算を画面の処理とは別のスレッドで行うので、計算中も画面が固まらない。

import init, {
  eval_range,
  field_chunks,
  field_mode_chunks,
  field_mode_given,
  field_mode_plan,
  field_mode_reset,
  raster_mode_given,
  raster_mode_plan,
  raster_mode_reset,
  raster_mode_rows,
  raster_mode_slice,
  take_raster_out,
  hidden_style,
  field_style,
  flat_aspect,
  flat_log,
  home_box,
  ode_init,
  geodesic_spec,
  view_settings,
  nd_second,
  nd_world,
  nd_placed,
  clip_region_coords,
  clip_region_cut,
  clip_region_marks,
  clip_region_set,
  take_region_solids,
  nd_world_rows,
  view_ask,
  fractal_style,
  deep_view,
  deep_gpu,
  deep_auto_iter,
  iterate_style,
  newton_style,
  fractal_defs,
  weierstrass_style,
  conformal_style,
  ellipsis_style,
  ellipsis_rewritten,
  ellipsis_candidates,
  linear_style,
  epicycles_style,
  ifs_style,
  ifs_shades,
  hyperbolic_style,
  boundary_style,
  multiplicity_style,
  branch_style,
  convex_style,
  relation_style,
  diagram_style,
  class_style,
  relation_counts,
  integral_view_style,
  section_style,
  flow_style,
  ftle_style,
  ode_start,
  ode_exact,
  complex_coords,
  coord_system,
  coord_grid,
  definitions,
  flat_position,
  knot_diagram,
  riemann_sheets,
  apparent_view,
  flat_surface,
  last_poi,
  last_poi_info,
  slice_area_spec,
  surface_info_at,
  surface_layers_of,
  slice_volume,
  last_uses_vertical,
  poi_spec,
  take_sequence_table,
  last_used_defs,
  last_used_params,
  missing_names,
  written_sliders,
  perf_options,
  debug_force_origin,
  plot,
  stack_mark,
  take_field_values,
  type CapSource,
  type MeshResult,
  type Shape,
} from '../wasm-core/graph_core.js'
import { coordName, isReserved, prettyName } from './params'
import { EngineAlive, STOPPED, type EngineStopped } from './engineAlive'
import type { Cost } from './budget'
import { clipMesh, clipPoi, reach, regionNote, type Cutter } from './regionClip'
import { regionCap, type RegionPlace } from './regionCap'
import type { CapData, CapRequest, CriticalHint, CapResponse, CoordGridRequest, CoordGridResponse, CutRequest, FieldStageResponse, LimitBehavior, LimitResult, MeshData, PlotRequest, PlotResponse, PlotTiming, PoiPartner, PoiResponse, SliceAreaResponse, StripStageResponse, SliceVolumeResponse, SurfaceShapeRequest, SurfaceShapeResponse, ViewAskRequest, ViewAskResponse } from './types'
import { readScene } from './views/scene'
import { COMPLEX_MODE_ORDER, PLOT_CURVATURE_GAUSS, PLOT_CURVATURE_MEAN, PLOT_EDGES, PLOT_OUTLINE, PLOT_SECTION, PLOT_LOCAL, PLOT_NO_REFINE, PLOT_POI, PLOT_PREVIEW, PLOT_SEQUENCE_TABLE, PLOT_THOROUGH, PLOT_TOPOLOGY, PLOT_VALUE_COLOR, PLOT_DIRECTIONAL, PLOT_LOCUS_EQUATION, PLOT_RIEMANN, PLOT_DIMENSION, type LocusEquation } from './types'
import { topologyComponents } from './topologyText'
import { tilingInfo } from './tilingInfo'
import { directionalReport, shownValue } from './valueText'
import { lessonData, withReport } from './directionalLesson'
import { contourData } from './contourView'
import { engineFromPage } from './engineInWorker'
import { forcedOrigin, proxyOff } from './wasmLoad'
import { tooWide, valueUnit, volumeGradient } from './volumeGradient'
import { regionNormals } from './regionNormals'
import { convergenceInfo } from './convergenceText'
import { multiLimitInfo, multiRadialInfo } from './multiLimitText'
import { vectorLimitInfo } from './vectorLimitText'
import { preimageLimitInfo } from './preimageLimitText'
import { RELATION_REUSED } from './relationText'
import { deInfoOf } from './deGlsl'
import { parseKeys } from './linearKeys'
import { realView } from './logAxes'
import { columnLetter } from './staleReply'

/** 特殊関数の代理（docs/plan-performance.md の Q1）を使うか。画面の ?proxy=0 で切る（Worker の名前で渡る） */
const PROXY = !proxyOff()

// WASM の読み込み（最初の1回だけ。SIMD 版か SIMD 無し版かは wasmLoad.ts が選ぶ）。読み込んだら性能の設定を渡す（この Worker の間ずっと効く）
const alive = new EngineAlive(stack_mark)
const ready = init({ module_or_path: engineFromPage() }).then(() => {
  alive.started()
  perf_options(PROXY, false)
  // 確かめる用（文書 3 の K0。?k0origin=x,y,z）: 頂点を送る基準点をずらす
  const o = forcedOrigin()
  if (o) debug_force_origin(new Float64Array(o))
})

function limitResult(result: MeshResult): LimitResult | undefined {
  const variable = result.limit_variable()
  if (!variable) return undefined
  const [target, side, ls, lv, rs, rv, defined, value] = result.limit_values()
  const behavior = (status: number, value: number): LimitBehavior => {
    switch (status) {
      case 1: return { kind: 'finite', value }
      case 2: return { kind: 'infinite', value }
      case 3: return { kind: 'oscillating' }
      default: return { kind: 'unknown' }
    }
  }
  return {
    variable, target, side, left: behavior(ls, lv), right: behavior(rs, rv),
    defined: Number.isNaN(defined) ? undefined : defined,
    value: Number.isNaN(value) ? undefined : value,
    sequence: result.limit_sequence(),
    samples: result.take_limit_samples(),
    ...(() => {
      const convergence = convergenceInfo(result.convergence(), result.convergence_index())
      return convergence ? { convergence } : {}
    })(),
    ...(() => {
      // 周期 p の振動の値（文書 19 の EL3）
      const cycle = Array.from(result.limit_cycle())
      return cycle.length > 0 ? { cycle } : {}
    })(),
  }
}

/** 式ごとの、最後に計算し直した 2D の行が縦の座標を使ったか（射影し直すだけの返事にも付ける。文書 15 の D5） */
const verticalOf = new Map<number, boolean>()

/** 今の依頼の、ほかの行の定義（範囲の式 [0, f(2)] で使う。#208） */
let rangeDefinitions = ''
/** 今の依頼の範囲の式で使った定義の名前（定義が変わったら描き直すため、描画で使った定義に合わせて返す） */
const rangeDefsUsed = new Set<string>()

/**
 * 範囲の文字列（"2pi" や、パラメータを使った "b" など）を数値にする。誤りがあれば説明付きで投げる。
 * 使ったパラメータの名前は `used` に足す（パラメータが変わったら計算し直すため）
 */
function range(
  name: string,
  [lo, hi]: [string, string],
  params: PlotRequest['params'],
  used: Set<string>,
  /** 最小 > 最大でもよい（呼び出し側で入れ替える） */
  anyOrder = false,
): [number, number] {
  const names = Object.keys(params).join(',')
  const values = new Float64Array(Object.values(params).flatMap((p) => [p.re, p.im]))
  // 隠れた座標は、実数全体・片側だけの範囲でもよい（rangeShell.ts。計算エンジンが端の無いまま消去する）
  const open = /^w\d*$/.test(name)
  const value = (src: string) => {
    if (open && src === '∞') return Infinity
    if (open && src === '-∞') return -Infinity
    // 定義は計算 1 回で消費されるので、範囲の式ごとに入れ直す（t の範囲 [0, f(2)] の f。#208）
    if (rangeDefinitions !== '') definitions(rangeDefinitions)
    const v = eval_range(src, names, values)
    for (const n of last_used_params().split(',')) if (n) used.add(n)
    for (const n of last_used_defs().split(',')) if (n) rangeDefsUsed.add(n)
    return v
  }
  try {
    const a = value(lo)
    const b = value(hi)
    if (Number.isNaN(a) || Number.isNaN(b) || (!open && !(Number.isFinite(a) && Number.isFinite(b)))) throw new Error('値が有限ではありません')
    // 両端が同じ値はよい（長さ 0: 何も描かない）。0 ≤ u ≤ c の c を再生すると、最小値の 0 に戻るたびにこうなる
    if (!anyOrder && !(a <= b)) throw new Error('左の値を右の値以下にしてください')
    return [a, b]
  } catch (e) {
    throw new Error(`${name} の範囲: ${e instanceof Error ? e.message : e}`)
  }
}

/**
 * 交点の相手の行 1 つを、計算エンジンの poi_spec の partners の 1 行にする（文書 15 の PI4）:
 * id・座標系の式・座標の名前・式・作る範囲（6 つの数。座標系の行は座標の値の範囲、ほかは選んだ行の計算する範囲 R）・
 * 媒介変数の名前・その範囲を、欄の区切り（U+001F）でつなぐ。範囲の式は選んだ行と同じパラメータ・定義で数にする
 */
function partnerLine(p: PoiPartner, domain: Float64Array, params: PlotRequest['params']): string {
  const used = new Set<string>()
  let dom = Array.from(domain)
  if (p.coord) {
    dom = p.coord.ranges.flatMap((r, k) => {
      const [a, b] = range(`座標系の ${'xyz'[k]}`, r, params, used)
      return [a, a < b ? b : a + 1]
    })
  }
  const names = Object.keys(p.ranges)
  const values = names.flatMap((n) => range(n, p.ranges[n], params, used))
  return [String(p.id), p.coord?.map ?? '', p.coord?.names ?? '', p.source, dom.join(','), names.join(','), values.join(',')].join('\u001f')
}

/**
 * 恒等の座標系 (x, y, z) で作った式の行き先（target）を捨てる（文書 14 の LX5。線形写像の行を選んだ式）。
 * 行き先は位置と同じ配列なので、送ると転送が倍になるだけ。画面は位置に鍵の行列 K(s) を掛けて動かす
 */
function dropTargets(mesh: MeshData) {
  for (const k of ['target', 'outlineTarget', 'outlineDashedTarget', 'extraTarget', 'holesTarget', 'marksTarget', 'limitPointTarget', 'limitSourceTarget'] as const) delete mesh[k]
  if (mesh.lod) delete mesh.lod.target
}

/**
 * 媒介変数表示の、回転・射影する前の形（n 次元の点）を式ごとに覚えておく。
 * 式・範囲・パラメータなど「点の計算に関わる入力」が同じなら、回転・表示する軸が変わっても
 * 式を計算し直さず、射影し直すだけで済む（回転のスライダーが軽く動く）。
 */
const shapes = new Map<
  number,
  {
    key: string
    shape: Shape
    refined: boolean
    ires: number
    thorough: boolean
    /** 回す前の形で作った陰関数（rigid）で、そのメッシュを画面側に送ってあるか（送ってあれば、回転が変わっても 1 次式だけ送る） */
    localShown: boolean
  }
>()

/**
 * 表示する面を返した後に作る、回す前の形（陰関数）の予約。式ごとに、覚える形の鍵と、作る関数。
 * 止まったとき（細かく作る依頼）は、表示する面を先に返して、回す前の形はその後で作る
 * （回す前の形は表示範囲より広く作るので、表示する面の 0.5〜2 倍かかる。止まってから面が出るまでを今までどおりにする）。
 * 回転だけが変わった依頼ならすぐに、式・スライダーが変わった依頼なら少し待ってから作る（打っている途中・動かしている途中に作らない）。
 * 作る前に同じ式の新しい依頼が来たら、作らない（その依頼が今の形を決める）。ただし、その依頼が同じ形を回し始める依頼（再生・ドラッグ中）なら、
 * 先に作る（回し始めから、回す前の形を回すだけで描く。粗く作り直すと細い所が欠ける）
 */
const localJobs = new Map<number, { key: string; run: () => void }>()

/** 回転以外が変わった依頼のあと、回す前の形を作り始めるまでの待ち（ms）。この間に次の依頼が来たら作らない */
const LOCAL_IDLE_MS = 400

/**
 * 点の計算に関わる入力（回転は含めない）。
 * 回転した陽関数から作った点（view が true）は、表示する軸・断面の値・回転の中心にもよる
 */
function shapeKey(req: PlotRequest, view: boolean, slice: number[], coordRanges: number[], rigid = false): string {
  const { source, domain, ranges, params, stacks, space } = req
  // 回す前の形で作った陰関数（rigid）は、陽関数・媒介変数表示の細かさによらない（再生中は細かさが下がるので、入れると使い回せない）
  const resolution = rigid ? 0 : req.resolution
  // 流れの絵（吸引域・FTLE）の 3 次元の断面（文書 10 の SL9）は、切り口の位置で画像が変わる。覚えた解曲線を新しい位置で切り直すだけ
  // （下の project）では画像が付かないので、切り口のときは位置も入れる（2 つの状態の式は位置で頼み直されないので、今と同じ）
  const flowPos = req.flow && req.flat && req.flatSlice ? (req.flatPos ?? 0) : null
  const base = [source, domain, resolution, ranges, params, stacks, space.dims, req.complexMode, req.flat, req.flatSlice, req.walls, req.layers, req.flags & (PLOT_EDGES | PLOT_OUTLINE | PLOT_SECTION | PLOT_CURVATURE_GAUSS | PLOT_CURVATURE_MEAN | PLOT_VALUE_COLOR | PLOT_TOPOLOGY | PLOT_DIRECTIONAL | PLOT_LOCUS_EQUATION | PLOT_RIEMANN | PLOT_DIMENSION), req.hidden, req.complexCoords, req.coord, req.definitions, req.arrows, req.odeInit, req.odeStart, req.odeExact ?? '', req.geodesic ?? '', req.weierstrassPolar ?? false, req.conformal ?? null, req.nestStage ?? null, req.linear ?? null, req.epicyclesByK ?? false, req.boundary?.paint ?? false, req.boundary?.probe ?? '', req.boundary?.components ?? false, req.boundary?.terms ?? 0, req.multiplicity ?? null, req.branches ?? null, req.relation ?? null, req.classes ?? null, req.relationCounts ?? null, req.section ?? null, req.flow ?? null, flowPos, req.home ?? null, req.integralView?.tall ?? 0, req.integralView?.keepSource ?? false, PROXY, req.surface ?? null, req.knotGap ?? 0, req.flags & PLOT_RIEMANN ? (req.riemannSheets ?? 0) : 0, req.fractal?.radius ?? 0, req.deep ?? null, req.deep ? (req.deepGpu ?? false) : false, req.deep ? (req.deepIter ?? true) : true, req.ifsPoints ?? 0, req.hyperbolicModel ?? 0, req.iterate ?? null, req.newtonCurves ?? true, req.fractalDefs ?? '']
  // 凸性（文書 13 の PO1）。付けない式は今までと同じ鍵
  if (req.convex) (base as unknown[]).push(req.convex)
  // 分野ごとの見方の ⚙ の値（文書 25）。無い式は今までと同じ鍵
  if (req.view) (base as unknown[]).push(req.view)
  // 軸が多いとき: 隠れた座標の色は、行の回転で変わる。2 次式の図形の射影は、世界の見方を入れて作った図（写し直しでは作れない）
  if (req.view?.includes('hiddenColorHalf=')) (base as unknown[]).push(space.rotation, space.center)
  if (req.view?.includes('quadricShadow=true')) (base as unknown[]).push(Object.values(space.nd ?? {}).map((v) => (ArrayBuffer.isView(v) || Array.isArray(v) ? Array.from(v as ArrayLike<number>) : v)), space.rotation)
  // 2D の縦の倍率（文書 25 の FV23a。矢印の間隔・形、画像の画素の形が変わる）。1 なら今までと同じ鍵
  if (req.aspect) (base as unknown[]).push({ aspect: req.aspect })
  // 2D の対数の軸（FV23b）。回転は計算エンジンが断るので、回転だけ変わっても使い回さない
  if (req.log) (base as unknown[]).push({ log: req.log, rotation: space.rotation })
  // 2D の切り口の位置（SL2）は射影し直す側: 覚えた媒介変数表示の形は、式を計算し直さずに新しい位置で切り直す（Shape::project）
  return JSON.stringify(view ? [...base, space.axes, slice, coordRanges, space.center, req.flatPos ?? 0] : base)
}

/**
 * 座標の「範囲で重ねる」範囲の式（0 〜 a など）を数値にする。
 * 返すのは計算エンジンに渡す [x の最小, x の最大, y の最小, …]（重ねない座標は NaN）と、断面の値。
 * 最小と最大が逆なら入れ替え、同じ値なら、その値での断面（固定）にする
 */
function coordRanges(
  space: PlotRequest['space'],
  params: PlotRequest['params'],
  used: Set<string>,
): { ranges: number[]; slice: number[] } {
  const slice = [...space.slice]
  const ranges: number[] = []
  space.ranges.forEach((r, k) => {
    if (!r || space.axes.includes(k)) {
      ranges.push(NaN, NaN)
      return
    }
    const [a, b] = range(prettyName(coordName(k)), r, params, used, true)
    if (a === b) {
      slice[k] = a
      ranges.push(NaN, NaN)
    } else ranges.push(Math.min(a, b), Math.max(a, b))
  })
  return { ranges, slice }
}

/** パラメータの定義（a = 1 など）かもしれない式か。左辺が座標でない名前1つ */
function looksLikeDefinition(source: string): boolean {
  const m = source.match(/^\s*([A-Za-z]\w*)\s*=/)
  return !!m && !isReserved(m[1])
}

/**
 * 計算時間が細かさの何乗に比例するか: 陰関数・範囲で重ねた立体は3乗、曲線（細かさによらず曲がり方で点を足す）はほぼ無関係、
 * ほか（陽関数・媒介変数表示の曲面、2D 表示の陰関数の曲線・切り口の線）は2乗。
 * w などが絡む回転をした陽関数は、傾いた座標系の陽関数（説明が「z = f(x, y)（回したもの）」）なら曲面なので2乗、
 * 陰関数として計算し直したもの（「陰関数（… を回したもの）」）なら3乗
 */
function costOf(kind: string, curve: boolean, flat: boolean): Cost {
  // 吸引域（文書 4 の B5）: 画素の数（画面の大きさ × 倍率の 2 乗）に比例する。曲線とみなすと、操作中も粗くならず、2 段階の表示もしない
  if (/^(吸引域|LIC|FTLE)/.test(kind)) return 'surface'
  // 陰関数の線・点だけの解（`陰関数（線だけの解）`）は曲線だが、陰関数の面を作ってから線を取り出すので、時間は細かさの 3 乗
  // 連立方程式・不等式も、陰関数の面を作ってから線を取り出す・切り取るので 3 乗
  if (!flat && /^(連立方程式|不等式の領域|複素数の陰関数)/.test(kind)) return 'volume'
  // 伝達関数は格子の点の数（細かさの 3 乗）
  if (!flat && /の伝達関数/.test(kind)) return 'volume'
  if (!flat && (/^陰関数/.test(kind) || (!curve && /^範囲で重ねた立体/.test(kind)))) return 'volume'
  if (curve && !/陰関数|切り口/.test(kind)) return 'curve'
  return 'surface'
}

/** 式ごとの、最後に計算し直したときの「使った定義」と「定義の行の名前」（使い回して射影し直した結果には入っていないので、これを返す） */
const lastDefs = new Map<number, { used: string[]; name: string | null; ode?: string[]; odeVar?: string; odeT0?: number }>()

function forget(itemId: number) {
  shapes.get(itemId)?.shape.free()
  shapes.delete(itemId)
  fields.get(itemId)?.source.free()
  fields.delete(itemId)
}

/** 陰関数・範囲で重ねた立体の中身（切り口の位置だけが変わったとき、ふただけを作り直す）と、ふたの細かさ */
const fields = new Map<number, { source: CapSource; resolution: number }>()
/** IFS の行の点ごとの色の位置（文書 3 の F8。式の番号 → ifs_shades） */
const ifsShadeOf = new Map<number, Float32Array>()

/** 時間の内訳を数える入れ物（`PlotTiming` の eval, mesh, lod, copy） */
type Tally = { eval: number; mesh: number; lod: number; copy: number }

/**
 * 計算エンジンの内訳 [式の計算, メッシュ, 粗い版, 点の数] を足す。`wall` は計算エンジンを呼んだ時間全体で、
 * 計算エンジンの中で測れない分（引数・戻り値の受け渡し）はメッシュの時間に入れる
 */
function addStats(t: Tally, r: MeshResult, wall: number) {
  const [e, , l] = r.stats
  t.eval += e
  t.mesh += Math.max(0, wall - e - l)
  t.lod += l
}

/**
 * 切り口のふたと、範囲で重ねた立体の表示範囲の端のふた（切り口が無くても作る。細かさは切り口のふたの半分）。
 * どちらも無ければ null
 */
/** 頂点を送る基準点（文書 3 の K0）。座標の配列は全部この点からの差。ふつうの表示範囲では 0 で、そのときは省略する */
function originOf(m: { origin(): Float64Array }): { origin?: [number, number, number] } {
  const o = m.origin()
  return o[0] !== 0 || o[1] !== 0 || o[2] !== 0 ? { origin: [o[0], o[1], o[2]] } : {}
}

function makeCap(source: CapSource, cut: CutRequest, resolution: number, t?: Tally, region?: RegionPlace, fine = true): CapData | null {
  const w0 = performance.now()
  // 式で決めた表示範囲があれば、範囲の形・箱・切り口のふたをまとめて作る（regionCap.ts）
  if (region) {
    const cap = regionCap(source, cut, region, fine)
    if (t) t.mesh += performance.now() - w0
    return cap
  }
  const boxN = Math.max(8, Math.round(resolution / 2))
  const m = cut
    ? source.caps(cut.axis, cut.pos, cut.keepBelow, resolution, boxN)
    : source.caps(-1, 0, false, resolution, boxN)
  const c0 = performance.now()
  // 配列は取り出して渡す（コピーは1回）
  const cap = { positions: m.take_positions(), normals: m.take_normals(), indices: m.take_indices(), ...originOf(m) }
  if (!cut && cap.indices.length === 0) {
    m.free()
    return null
  }
  if (t) {
    t.copy += performance.now() - c0
    addStats(t, m, c0 - w0)
  }
  m.free()
  return cap
}

function capTransfer(cap: CapData | null): ArrayBuffer[] {
  if (!cap) return []
  return [
    cap.positions.buffer,
    cap.normals.buffer,
    cap.indices.buffer,
    ...(cap.complexValues ? [cap.complexValues.buffer] : []),
    ...(cap.target ? [cap.target.buffer] : []),
    ...(cap.edges ? [cap.edges.buffer] : []),
  ] as ArrayBuffer[]
}

/** 行ごとの、式で決めた表示範囲の決め直し（切り口のふただけの頼みで使う） */
const regionOf = new Map<number, () => RegionPlace>()

/** 依頼の表示範囲を計算エンジンに決める（無ければ消す）。範囲があれば、画面の 3 座標のまま届く図を切る口と、範囲が使ったパラメータ */
function useRegion(req: PlotRequest, slice: number[]): { cutter: Cutter; used: string[]; place: RegionPlace; again: () => void } | { error: string } | null {
  regionOf.delete(req.itemId)
  const text = req.log ? '' : (req.region ?? '')
  const { params, space, domain: d } = req
  // 2D は、画面に無い 3 つ目の座標を切り口の位置（投影では 0）に決めた断面
  const place: RegionPlace = req.flat
    ? { axes: [space.axes[0], space.axes[1], NOWHERE], slice: Array.from({ length: Math.max(slice.length, 3) }, (_, k) => (k === space.axes[2] ? (req.flatPos ?? 0) : (slice[k] ?? 0))) }
    : { axes: space.axes, slice }
  const set = () => clip_region_set(text, req.definitions ? `${req.definitions}\n${req.source}` : req.source, Object.keys(params).join(','), new Float64Array(Object.values(params).flatMap((p) => [p.re, p.im])))
  try {
    const used = set().split(',').filter((s) => s !== '')
    if (text === '') return null
    const extent = Math.max(d.xmax - d.xmin, d.ymax - d.ymin, d.zmax - d.zmin)
    const cutter = (transform: Float64Array | null): Cutter => (positions, indices, dots, offset, local) => {
      const c = clip_region_cut(positions, indices, dots, new Float64Array(offset), (local && transform) || new Float64Array(0), new Uint32Array(place.axes), new Float64Array(place.slice), extent)
      if (!c) return undefined
      const out = { a: c.a(), b: c.b(), t: c.t(), tris: c.tris() }
      c.free()
      return out
    }
    regionOf.set(req.itemId, () => {
      set()
      return place
    })
    return { place, again: () => void set(), cutter: (positions, indices, dots, offset, local) => cutter(regionTransform)(positions, indices, dots, offset, local), used }
  } catch (e) {
    // 読めない範囲の式: 範囲なしで描き、理由を返す
    clearRegion()
    return { error: e instanceof Error ? e.message : String(e) }
  }
}
/** 2D の画面に無い座標の印（範囲の式のどの座標とも合わない番号） */
const NOWHERE = 999
/** 今切っている図の、画面側で掛ける行の回転 */
let regionTransform: Float64Array | null = null
const clearRegion = () => void clip_region_set('', '', '', new Float64Array(0))

/**
 * 覚えている形を、この依頼に使えるか。回す前の形で作った陰関数（implicit）は、陰関数の細かさ・念入りに探すかでも形が変わる。
 * ただし再生・ドラッグ中（細かくしない依頼）なら、細かさが違っても使う（回転のたびに F を計算し直さない。止まったら細かく作り直す）
 */
function reusable(cached: NonNullable<ReturnType<typeof shapes.get>>, key: string, req: PlotRequest): boolean {
  const refine = (req.flags & PLOT_NO_REFINE) === 0
  if (cached.key !== key || !(cached.refined || !refine)) return false
  // 回す前の形で作った陰関数は、動いている間だけ使う（止まったときは、表示範囲だけを細かく作った面を表示する）
  if (cached.shape.rigid) return !refine
  if (!cached.shape.implicit || !refine) return true
  return cached.ires === req.implicitResolution && cached.thorough === ((req.flags & PLOT_THOROUGH) !== 0)
}

/**
 * 返事を送る。送れなかったら（同じ配列を 2 回「移動」しようとした・すでに移動済み など）、コピーで送り直し、
 * それも駄目なら誤りとして返す。返事が届かないと、画面側はその式をいつまでも「計算中」とみなし、二度と描かない
 */
function reply(res: { requestId: number }, transfer: Transferable[] = []) {
  if ('ok' in res && res.ok === false && alive.stopped()) res = failure(res.requestId, STOPPED)
  try {
    self.postMessage(res, { transfer: [...new Set(transfer)] })
    return
  } catch (e) {
    console.error('計算結果を移動で渡せませんでした。コピーで渡します', e)
  }
  try {
    self.postMessage(res)
  } catch (e) {
    self.postMessage(failure(res.requestId, `計算結果を受け渡せませんでした: ${e instanceof Error ? e.message : String(e)}`))
  }
}

/** どの種類の依頼にも使える、失敗の返事（ふたの依頼は cap: null として読む） */
function failure(requestId: number, error: string) {
  return { requestId, ok: false as const, error, cap: null }
}

/** 計算エンジンが途中で止まったので、この担当の作り直しを頼んだか。その後に届く頼みには答えない（窓口が新しい担当に頼み直す） */
let retired = false

self.onmessage = async (ev: MessageEvent<PlotRequest | CapRequest | CoordGridRequest | SurfaceShapeRequest | ViewAskRequest | { releaseItem: number }>) => {
  if (retired) return
  if ('releaseItem' in ev.data) {
    // 起動中に来た描画依頼よりも先に解放しない。
    await ready
    const id = ev.data.releaseItem
    localJobs.delete(id)
    forget(id)
    verticalOf.delete(id)
    lastDefs.delete(id)
    ifsShadeOf.delete(id)
    regionOf.delete(id)
    return
  }
  try {
    await handle(ev.data)
  } catch (e) {
    // 思わぬ所で失敗しても、必ず返事をする（返事が無いと、その式はもう計算されない）
    console.error(e)
    self.postMessage(failure(ev.data.requestId, alive.stopped() ? STOPPED : e instanceof Error ? e.message : String(e)))
  }
  if (!retired && alive.stopped()) {
    retired = true
    self.postMessage({ engineStopped: true } satisfies EngineStopped)
  }
}

async function handle(data: PlotRequest | CapRequest | CoordGridRequest | SurfaceShapeRequest | ViewAskRequest) {
  if ('type' in data && data.type === 'view') {
    // 絵でなく数だけの頼み（文書 25。音の標本など）
    const a = data
    await ready
    let res: ViewAskResponse
    try {
      definitions(a.definitions ? `${a.definitions}\n${a.source}` : a.source)
      view_settings(a.view)
      const values = new Float64Array(Object.values(a.params).flatMap((p) => [p.re, p.im]))
      const r = view_ask(a.what, a.args, a.source, Object.keys(a.params).join(','), values)
      res = { requestId: a.requestId, ok: true, head: r.head(), data: r.take_data() }
      r.free()
    } catch (e) {
      res = { requestId: a.requestId, ok: false, error: e instanceof Error ? e.message : String(e) }
    }
    reply(res, res.ok ? [res.data.buffer as ArrayBuffer] : [])
    return
  }
  if ('type' in data && data.type === 'surface') {
    // 座標面のゆがみの種類と、隅の図の面（文書 10 の SL13）
    const g = data
    await ready
    let res: SurfaceShapeResponse
    try {
      definitions(g.definitions ?? '')
      const names = Object.keys(g.params).join(',')
      const values = new Float64Array(Object.values(g.params).flatMap((p) => [p.re, p.im]))
      const order = new Uint32Array(g.order)
      const ranges = new Float64Array(g.ranges)
      const info = surface_info_at(g.map, g.names, order, ranges, names, values, new Float64Array(g.cs))
      const layers = surface_layers_of(g.map, g.names, order, ranges, names, values)
      res = { requestId: g.requestId, ok: true, info, layers }
    } catch (e) {
      res = { requestId: g.requestId, ok: false, error: e instanceof Error ? e.message : String(e) }
    }
    reply(res, res.ok ? [res.info.buffer as ArrayBuffer, res.layers.buffer as ArrayBuffer] : [])
    return
  }
  if ('type' in data && data.type === 'grid') {
    // 座標系の格子（計画 S39）
    const g = data
    await ready
    let res: CoordGridResponse
    try {
      const used = new Set<string>()
      const names = ['x', 'y', 'z']
      rangeDefinitions = g.definitions ?? ''
      const ranges = g.ranges.flatMap((r, k) => {
        const [a, b] = range(`座標系の ${names[k]}`, r, g.params, used)
        return [a, a < b ? b : a + 1]
      })
      definitions(g.definitions ?? '')
      const m = coord_grid(
        g.map,
        g.names,
        new Float64Array(ranges),
        Object.keys(g.params).join(','),
        new Float64Array(Object.values(g.params).flatMap((p) => [p.re, p.im])),
        g.lines,
        g.faces,
        g.flat,
      )
      res = { requestId: g.requestId, ok: true, positions: m.take_positions(), target: m.take_target() }
      m.free()
    } catch (e) {
      res = { requestId: g.requestId, ok: false, error: e instanceof Error ? e.message : String(e) }
    }
    reply(res, res.ok ? [res.positions.buffer as ArrayBuffer, res.target.buffer as ArrayBuffer] : [])
    return
  }
  if ('type' in data) {
    const { requestId, itemId, cut, resolution } = data
    await ready
    const f = fields.get(itemId)
    const region = regionOf.get(itemId)?.()
    const cap = f ? makeCap(f.source, cut, resolution, undefined, region, resolution >= f.resolution) : null
    if (region) clearRegion()
    const res: CapResponse = { requestId, cap }
    reply(res, capTransfer(cap))
    return
  }
  const req = data
  // 2 段階の表示の粗い版の印は、ここで読んで外す（計算エンジンには渡さない）
  const preview = (req.flags & PLOT_PREVIEW) !== 0
  req.flags &= ~PLOT_PREVIEW
  // 注目する点だけの頼み（文書 15 の PI2）は、覚えている形・回す前の形の予約に触らない
  const pendingLocal = req.poiOnly ? undefined : localJobs.get(req.itemId)
  if (!req.poiOnly) localJobs.delete(req.itemId)
  const { requestId, itemId, source, domain: d, resolution, implicitResolution, ranges, params, space, stacks } = req
  await ready

  let res: PlotResponse
  const t0 = performance.now()
  const tally: Tally = { eval: 0, mesh: 0, lod: 0, copy: 0 }
  let localDelay = 0 // 回す前の形を作り始めるまでの待ち（ms）
  let domainArr = new Float64Array([d.xmin, d.xmax, d.ymin, d.ymax, d.zmin, d.zmax])
  try {
    const rangeNames = Object.keys(ranges)
    const rangeUsed = new Set<string>()
    // 描画と同じく、この行そのものも（定義の行なら、自分の定義が要る）
    rangeDefinitions = req.definitions ? `${req.definitions}\n${source}` : source
    rangeDefsUsed.clear()
    // 座標系: 図形は作る範囲（座標の値の範囲）で作る（画面の箱は表示範囲のまま）
    if (req.coord) {
      const names = ['x', 'y', 'z']
      domainArr = new Float64Array(
        req.coord.ranges.flatMap((r, k) => {
          const [a, b] = range(`座標系の ${names[k]}`, r, params, rangeUsed)
          // 2D 表示では縦の座標の範囲を使わない（長さ 0 でもよい）。ほかの座標は長さが要る
          if (!(a < b) && !(req.flat && k === 2)) throw new Error(`座標系の ${names[k]} の範囲: 左の値を右の値より小さくしてください`)
          return [a, a < b ? b : a + 1]
        }),
      )
    }
    const rangeValues = rangeNames.map((n) => range(n, ranges[n], params, rangeUsed))
    // 座標の範囲（0 〜 a など）が計算できなくても、パラメータの定義（a = 1）は計算する
    // （そうしないと、範囲で使う a を定義する行まで同じエラーになり、a がいつまでも定義されない）
    let coord: { ranges: number[]; slice: number[] }
    let coordError: unknown = null
    try {
      coord = coordRanges(space, params, rangeUsed)
    } catch (e) {
      if (!looksLikeDefinition(source)) throw e
      coordError = e
      coord = { ranges: space.ranges.flatMap(() => [NaN, NaN]), slice: [...space.slice] }
    }
    // 回す前の形だけを作る印（PLOT_LOCAL）は、ふつうの呼び出しでは外す（回す前の形は、面を返した後に別に作る）
    // 表示していない座標の見せ方: [見せ方, 枚数, 座標ごとの範囲の最小, 最大, …]（範囲は式ごとの ranges に座標の名前で入っている）
    const hiddenStyle =
      req.hidden && req.hidden.mode > 0
        ? new Float64Array([
            req.hidden.mode,
            req.hidden.count,
            ...Array.from({ length: space.dims }, (_, k) => {
              const i = rangeNames.indexOf(coordName(k))
              return space.axes.includes(k) || i < 0 ? [NaN, NaN] : rangeValues[i]
            }).flat(),
          ])
        : new Float64Array(0)
    /** `only` を渡すと、注目する点だけを求める（その画面 V。図形は作らない。PI2）。`partners` は交点の相手の行（PI4。poi_spec の形） */
    const callPlot = (flags = req.flags & ~PLOT_LOCAL, only?: [number, number, number, number], partners = '', area?: { lo: number; hi: number; n: number }, volume?: { n: number; z0: number; z1: number }) => {
      hidden_style(hiddenStyle)
      flat_aspect(req.aspect ?? 1)
      flat_log(req.log?.[0] ?? false, req.log?.[1] ?? false)
      // 画面 V を本当の値で見る調べもの（関係・凸性・枝）へ渡す範囲（対数の軸の依頼では log₁₀ の値で来る。FV23b）
      const real = (v: number[]) => (req.log ? realView(v, req.log) : v)
      field_style(req.arrows?.count ?? 0, req.arrows?.unit ?? false, req.arrows?.stream ?? 0, req.arrows?.view ?? 0, req.arrows?.normal ?? true)
      // 設定の箱（文書 10 の VW3。止める箱に使う）。座標系の式は domain の代わりに座標の値の範囲で作るので渡さない
      const h = req.home
      if (h && !req.coord) home_box(new Float64Array([h.xmin, h.xmax, h.ymin, h.ymax, h.zmin, h.zmax]))
      ode_init((req.odeInit ?? []).join('\n'))
      ode_start(req.odeStart?.src ?? '', req.odeStart?.legacy ?? false)
      ode_exact(req.odeExact ?? '')
      geodesic_spec(req.geodesic ?? '')
      // 分野ごとの見方の ⚙ の値（文書 25。この plot の 1 回だけ効く）
      view_settings(req.view ?? '')
      // 脱出時間の図の脱出半径（文書 3 の F2。この plot の 1 回だけ効く。0 なら既定の 256）
      fractal_style(req.fractal?.radius ?? 0)
      // 深い拡大の表示（文書 3 の K1。この plot の 1 回だけ効く。空なら深い拡大でない）
      deep_view(req.deep?.re ?? '', req.deep?.im ?? '', req.deep?.k ?? 0)
      // 深い拡大を GPU の摂動法で描く（文書 3 の K3。この plot の 1 回だけ効く。予備の画像の代わりに基準の軌道と差の式を返す）
      deep_gpu(!!req.deep && !!req.deepGpu)
      // 深い拡大で回数を深さに合わせて増やすか（文書 3 の K4・D9。この plot の 1 回だけ効く。既定オン）
      deep_auto_iter(req.deepIter ?? true)
      // 点の群を動かす見せ方（文書 3 の F5。この plot の 1 回だけ効く。GLSL に移せない式だけ、軌道を前もって計算する）
      iterate_style(!!req.iterate, new Float64Array(req.iterate?.rect ?? []), req.iterate?.nx ?? 0, req.iterate?.ny ?? 0)
      // 2 変数のニュートン法の X = 0・Y = 0 の曲線と根を重ねるか（文書 3 の F6 の 2。この plot の 1 回だけ効く。既定は重ねる）
      newton_style(req.newtonCurves ?? true)
      // フラクタルの行だけが使う定義は図を描かない（文書 3 の F7 の 2。この plot の 1 回だけ効く）
      fractal_defs(req.fractalDefs ?? '')
      weierstrass_style(req.weierstrassPolar ?? false)
      conformal_style(req.conformal?.polar ?? false, req.conformal?.lines ?? 16)
      // 座標を使う入れ子の … を描く段 m（文書 19 の D13。この plot の 1 回だけ効く。NaN なら極限）
      ellipsis_style(req.nestStage ?? NaN)
      ellipsis_candidates() // 前の行の候補を捨てる（失敗したときだけ、この行の候補を読む）
      // 線形写像の行の格子の間隔と「順に写す」（文書 14 の LX1。この plot の 1 回だけ効く。0 なら間隔 1）
      linear_style(req.linear?.step ?? 0, req.linear?.staged ?? false)
      epicycles_style(req.epicyclesByK ?? false)
      boundary_style(req.boundary?.paint ?? false, req.boundary?.components ?? false, req.boundary?.probe ?? '', req.boundary?.terms ?? 0)
      // 像集合の重なりの回数（文書 13 の MP0。この plot の 1 回だけ効く。付けなければ数えない）
      if (req.multiplicity) multiplicity_style(req.multiplicity.mode, req.multiplicity.px[0], req.multiplicity.px[1])
      // 逆関数の枝（文書 13 の MP1。この plot の 1 回だけ効く）
      if (req.branches) branch_style(true, new Float64Array(real(req.branches.view)))
      // 凸性（文書 13 の PO1。この plot の 1 回だけ効く。⚙ を入れた行だけ）
      if (req.convex) convex_style(req.convex.on, req.convex.witness, new Float64Array(real(req.convex.view)))
      // 関係の判定（文書 13 の RL7。この plot の 1 回だけ効く。集合・⇔ の行だけ）
      if (req.relation) relation_style(req.relation.judge, req.relation.witness, new Float64Array(real(req.relation.view)))
      // 有限集合の関係の見せ方（文書 13 の FN1〜FN3。この plot の 1 回だけ効く）: 0 格子の点・1 有向グラフ・2 ハッセ図・3 推移閉包・4 矢印図。
      // 並べる枠は ⚙ で選んだときの範囲（後ろに、そのときの画面の画素の大きさ）
      if (req.relation) diagram_style(req.relation.shape ?? 0, new Float64Array(real(req.relation.frame ?? req.relation.view)))
      // 「写像か」の色分け（文書 13 の RL8。この plot の 1 回だけ効く。relation と一緒に）
      if (req.relation && req.relationCounts) relation_counts(req.relationCounts.mode, req.relationCounts.px[0], req.relationCounts.px[1])
      integral_view_style(req.integralView?.tall ?? 0, req.integralView?.keepSource ?? false)
      // 同値類の行（文書 13 の QT0。この plot の 1 回だけ効く）: 類ごとに塗るか・画面 V・画面の大きさ
      if (req.classes) class_style(req.classes.paint, new Float64Array(real(req.classes.view)), req.classes.px[0], req.classes.px[1])
      const sec = req.section
      section_style(sec?.kind ?? 0, sec?.coord ?? '', sec?.value ?? '', sec?.both ?? false, sec?.period ?? '', sec?.skip ?? '', sec?.curves ?? false)
      flow_style(req.flow?.kind ?? 0, req.flow?.time ?? 0, req.flow?.length ?? 0, req.flow?.targets ?? '', req.flow?.px[0] ?? 0, req.flow?.px[1] ?? 0)
    if (req.flow?.ftle) ftle_style(req.flow.ftle.dir, req.flow.ftle.blobs, req.flow.ftle.centers, req.flow.ftle.sheet ?? 0)
      complex_coords(req.complexCoords)
      coord_system(req.coord?.map ?? '', req.coord?.names ?? '')
      // 座標系の座標面で切る（文書 10 の SL12。この plot の 1 回だけ効く）。同じ座標系を選んだ式は、座標系の式を送らずに名前だけ
      const sf = req.surface
      flat_surface(sf?.map ?? '', sf?.names ?? '', new Uint32Array(sf?.order ?? []))
      if (sf?.same) coord_system('', sf.names || 'x,y,z')
      // ほかの行の定義と、この式そのもの（定義の行なら、自分の定義が要る）
      definitions(req.definitions ? `${req.definitions}\n${source}` : source)
      // 式で書いたままのスライダーの行
      written_sliders(req.written ?? '')
      if (only) poi_spec(partners, new Float64Array(only), true)
      // 2D の切り口の平面の位置（文書 10 の SL2。この plot の 1 回だけ効く。切り口でなければ計算エンジンが読まない）
      flat_position(req.flatPos ?? 0)
      // 結び目の図の切れ目の長さ（文書 1 の U4。この plot の 1 回だけ効く。射影し直すときは覚えた形が持っている）
      knot_diagram(req.knotGap ?? 0)
      // リーマン面の打ち切りの枚数（文書 1 の R2・D2。この plot の 1 回だけ効く。0 なら既定の 3 枚）
      riemann_sheets(req.riemannSheets ?? 0)
      // IFS のカオス・ゲームの点の数（文書 3 の I1。この plot の 1 回だけ効く。0 なら既定の 10 万）
      ifs_style(req.ifsPoints ?? 0)
      // 双曲平面の模型（文書 3 の Y0。この plot の 1 回だけ効く。0 なら円板）
      hyperbolic_style(req.hyperbolicModel ?? 0)
      // 断面の積分だけ（SL6。この plot の 1 回だけ効く）
      if (area) slice_area_spec(area.lo, area.hi, area.n)
      // ためた格子だけ（SL5。この plot の 1 回だけ効く）
      if (volume) slice_volume(volume.n, volume.z0, volume.z1)
      return plot(
        source,
        domainArr,
        resolution,
        implicitResolution,
        rangeNames.join(','),
        new Float64Array(rangeValues.flat()),
        Object.keys(params).join(','),
        new Float64Array(Object.values(params).flatMap((p) => [p.re, p.im])),
        Object.entries(params)
          .filter(([, p]) => p.complex)
          .map(([k]) => k)
          .join(','),
        space.dims,
        new Uint32Array(space.axes),
        new Float64Array(coord.slice),
        new Float64Array(coord.ranges),
        Object.keys(stacks).join(','),
        new Float64Array(Object.values(stacks).flat()),
        space.samples,
        new Float64Array(space.rotation),
        new Float64Array(space.center),
        space.perspective,
        Math.max(0, COMPLEX_MODE_ORDER.indexOf(req.complexMode)),
        req.walls,
        req.flat,
        req.layers,
        req.flatSlice,
        flags,
      )
    }
    const key = (view: boolean, rigid = false) => shapeKey(req, view, coord.slice, coord.ranges, rigid)
    // 注目する点だけの頼み（2D で選んだ行だけ。D11）: 図形は作らず、注目する点だけを返す
    if (req.poiOnly) {
      const w0 = performance.now()
      // 交点の相手の行（PI4）: 範囲を数にして 1 行 1 つの文字列に（範囲が計算できない行は相手にしない）
      const partners = (req.poiOnly.partners ?? [])
        .map((p) => {
          try {
            return partnerLine(p, domainArr, params)
          } catch {
            return null
          }
        })
        .filter((s): s is string => s !== null)
        .join('\u001e')
      callPlot((req.flags & ~(PLOT_LOCAL | PLOT_NO_REFINE)) | PLOT_POI, req.poiOnly.view, partners).free()
      let poi = new Float64Array(last_poi())
      const info = new Float64Array(last_poi_info())
      // 式で決めた表示範囲の外の点は出さない
      const cutter = req.region && !req.log ? useRegion(req, coord.slice) : null
      if (cutter && 'cutter' in cutter) poi = clipPoi(cutter.cutter, poi)
      clearRegion()
      const out: PoiResponse = { requestId, ok: true, poi, info, ms: performance.now() - w0 }
      reply(out, [poi.buffer as ArrayBuffer, info.buffer as ArrayBuffer])
      return
    }
    // 断面の積分 A(c) だけの頼み（文書 10 の SL6）: 図形は作らず、点ごとの値だけを返す。覚えている形・回す前の形の予約には触らない
    if (req.sliceArea) {
      const w0 = performance.now()
      let out: SliceAreaResponse
      try {
        const r = callPlot(0, undefined, '', req.sliceArea)
        const data = new Float64Array(r.take_slice_area())
        r.free()
        out = { requestId, ok: true, data, ms: performance.now() - w0 }
      } catch (e) {
        out = { requestId, ok: false, error: e instanceof Error ? e.message : String(e) }
      }
      reply(out, out.ok ? [out.data.buffer as ArrayBuffer] : [])
      return
    }
    // ためた格子だけの頼み（文書 10 の SL5。道 3）: 図形は作らず、設定の箱の格子の z0〜z1 の層の値だけを返す。覚えている形には触らない
    if (req.volume) {
      const w0 = performance.now()
      let out: SliceVolumeResponse
      try {
        const r = callPlot(0, undefined, '', undefined, req.volume)
        const info = r.slice_volume_info()
        const data = r.take_slice_volume()
        r.free()
        out =
          info.length === 4
            ? { requestId, ok: true, n: info[0], channels: info[1], z0: info[2], z1: info[3], data, ms: performance.now() - w0 }
            : { requestId, ok: false, error: '値の塗りの式ではない' }
      } catch (e) {
        out = { requestId, ok: false, error: e instanceof Error ? e.message : String(e) }
      }
      reply(out, out.ok ? [out.data.buffer as ArrayBuffer] : [])
      return
    }
    // 流れの絵を帯に分ける途中の段階（計画・帯の行。文書 4 の B8）: 計算エンジンは図形を作らず、数の配列だけを返す
    if (req.strip && req.strip.mode !== 'given') {
      const w0 = performance.now()
      let stage: StripStageResponse
      try {
        if (req.strip.mode === 'plan') raster_mode_plan(req.strip.prev ?? new Float64Array(0))
        else if (req.strip.mode === 'slice') raster_mode_slice(req.strip.plan)
        else raster_mode_rows(req.strip.from, req.strip.to, req.strip.plan)
        callPlot().free()
        stage = { requestId, ok: true, out: take_raster_out(), ms: performance.now() - w0 }
      } catch (e) {
        raster_mode_reset()
        stage = { requestId, ok: false, error: e instanceof Error ? e.message : String(e) }
      }
      reply(stage, stage.ok ? [stage.out.buffer as ArrayBuffer] : [])
      return
    }
    // 回し始め（再生・ドラッグ中の依頼）で、同じ形の回す前の形を作る予約があれば、先に作る（この 1 コマは待つが、粗く作り直さない）
    if (pendingLocal && (req.flags & PLOT_NO_REFINE) !== 0 && pendingLocal.key === key(true, true)) pendingLocal.run()
    const cached = shapes.get(itemId)
    // 覚えている形を回すだけで描けるなら、F の計算を分けない（計画の段階で「分けられない」と返す）
    if (req.field?.mode === 'plan' && cached && reusable(cached, key(cached.shape.view_dependent, cached.shape.rigid), req)) {
      const stage: FieldStageResponse = { requestId, ok: true, chunks: 0, values: null, ms: 0 }
      reply(stage)
      return
    }
    // 重い陰関数の F の計算を分ける途中の段階（計画・一部の計算）: メッシュは作らず、結果だけ返す
    if (req.field && req.field.mode !== 'given') {
      const w0 = performance.now()
      let stage: FieldStageResponse
      try {
        if (req.field.mode === 'plan') field_mode_plan()
        else field_mode_chunks(req.field.from, req.field.to)
        callPlot().free()
        stage =
          req.field.mode === 'plan'
            ? { requestId, ok: true, chunks: field_chunks(), values: null, ms: performance.now() - w0 }
            : { requestId, ok: true, chunks: 0, values: take_field_values(), ms: performance.now() - w0 }
      } catch (e) {
        field_mode_reset()
        stage = { requestId, ok: false, error: e instanceof Error ? e.message : String(e) }
      }
      reply(stage, stage.ok && stage.values ? [stage.values.buffer as ArrayBuffer] : [])
      return
    }
    // 世界の見方（どの依頼でも決め直す。前の依頼の値を残さない）
    const nd = req.space.nd
    if (nd?.rows) nd_world_rows(nd.turn.length / nd.rows.length, new Uint32Array(nd.rows), nd.turn, nd.depth, nd.distance, nd.lo, nd.hi)
    else if (nd) {
      nd_world(nd.turn, nd.depth, nd.distance, nd.lo, nd.hi, nd.at)
      if (nd.second) nd_second(nd.second.depth, nd.second.distance)
    }
    else nd_world(new Float64Array(0), 0, 0, new Float64Array(0), new Float64Array(0), new Float64Array(0))
    const regionUse = useRegion(req, coord.slice)
    const region = regionUse && 'cutter' in regionUse ? regionUse : null
    let r: MeshResult | null = null
    // 座標系の行・注目する点は、図を作った後で、移した先の位置で切る（作る間は、範囲の座標が座標系の値と合わない）
    if (region && req.coord) clearRegion()
    let poi: Float64Array | undefined
    let sequenceTable: Float64Array | undefined
    /** メッシュの配列を取り出す結果（回す前の形のメッシュを返すときは、r とは別） */
    let geom: MeshResult | null = null
    let localTransform: Float64Array | null = null
    let wall = 0 // 計算エンジンを呼んだ時間
    let reprojected = false // n 次元の点を使い回して、射影だけし直したか
    // 細かくしない依頼（再生・ドラッグ中）なら、細かくした点もそのまま使う（回転の再生で計算し直さない）。
    // 細かくする依頼なら、細かくしないで計算した点は使わない（止まったときに細かく計算し直す）
    const refine = (req.flags & PLOT_NO_REFINE) === 0
    // 回す前の形で作った陰関数は、メッシュを射影し直さず、描画側で 3D オブジェクトに掛ける 1 次式だけを返す
    let transformOnly = false
    const transformOf = (shape: Shape) =>
      shape.transform(domainArr, space.dims, new Uint32Array(space.axes), new Float64Array(space.rotation), new Float64Array(space.center))
    if (cached && reusable(cached, key(cached.shape.view_dependent, cached.shape.rigid), req)) {
      // 点は計算済み: 回転・射影だけし直す
      const w0 = performance.now()
      try {
        if (cached.shape.rigid) {
          r = transformOf(cached.shape)
          if (cached.localShown && !region) transformOnly = true
          else {
            // 画面側には、止まったときの面（表示範囲だけを細かく作ったもの）がある。回す前の形のメッシュを 1 回だけ送る
            geom = cached.shape.local_mesh() ?? null
            localTransform = new Float64Array(r.transform)
            cached.localShown = !region // 範囲で切った形は、角度ごとに切り直して送る
          }
        } else {
          // 切り口の位置（SL2）: 覚えた形を新しい位置で切り直す（project の前に呼ぶ。その 1 回だけ効く）
          flat_position(req.flatPos ?? 0)
          // 外側の境界（文書 16 の AC3）: 動かしている間は粗い版、止まったら縁を式の上へ寄せる（その 1 回だけ効く。ほかの形には効かない）
          apparent_view(new Float64Array(coord.slice), refine)
          r = cached.shape.project(
            domainArr,
            space.dims,
            new Uint32Array(space.axes),
            new Float64Array(space.rotation),
            new Float64Array(space.center),
            space.perspective,
          )
        }
      } catch {
        r = null // 回転した陽関数で、回転が条件を外れた（傾いた座標系の陽関数・陰関数として計算し直す）
      }
      if (r) {
        wall = performance.now() - w0
        reprojected = true
        // 回した陰関数は、切り口のふたの元もその回転のものに替える
        const capSource = r.take_field()
        if (capSource) {
          fields.get(itemId)?.source.free()
          fields.set(itemId, { source: capSource, resolution: implicitResolution * 2 })
        }
      }
    }
    if (!r) {
      const w0 = performance.now()
      // ほかの Worker が計算した F の値を使ってメッシュを作る（計算し直すときだけ。使い回すときに入れると、次の計算に残る）
      if (req.field?.mode === 'given') field_mode_given(req.field.values)
      // 帯に分けて計算した流れの絵の答えで、画像を仕上げる（文書 4 の B8）
      if (req.strip?.mode === 'given') raster_mode_given(req.strip.plan, req.strip.parts)
      // 止まったとき: 覚えている回す前の形（回転の再生用）がそのまま使えるなら、作り直さない（表示範囲の面だけ作る）。
      // 2 段階の表示の粗い版なら、覚えている形のほうが細かくても使い続ける（すぐ後に元の細かさの依頼が来る）。
      // 前は細かさが同じときだけ使い、2 回目に止めたとき（1 回目の計算時間から、粗い版を先に出すようになる）に
      // 回す前の形を捨てて、粗い版・元の細かさで 2 回作り直していた。作り直しが終わる前に回し始めると、
      // 1 コマ固まって途中の角度に飛び、粗い版の細かさの形で回っていた
      const thorough = (req.flags & PLOT_THOROUGH) !== 0
      const keepLocal =
        cached !== undefined &&
        cached.shape.rigid &&
        (req.flags & PLOT_LOCAL) !== 0 &&
        cached.key === key(true, true) &&
        (cached.ires === implicitResolution || (preview && cached.ires > implicitResolution)) &&
        cached.thorough === thorough
      r = callPlot()
      // 注目する点（陽関数の極値・零点。頼んだときだけ。plot のすぐ後に読む）
      poi = last_poi()
      verticalOf.set(itemId, req.flat && last_uses_vertical())
      // IFS の点ごとの色の位置（文書 3 の F8。plot のすぐ後に読む。回して射影し直すときも同じ点の並びなので覚えておく）
      const shade = ifs_shades()
      if (shade.length > 0) ifsShadeOf.set(itemId, shade)
      else ifsShadeOf.delete(itemId)
      if (req.flags & PLOT_SEQUENCE_TABLE) sequenceTable = take_sequence_table()
      lastDefs.set(itemId, { used: r.used_defs.split(',').filter((s) => s !== ''), name: r.def_name || null, ode: r.ode_states.split(',').filter((s) => s !== ''), odeVar: r.ode_var || undefined, odeT0: r.ode_t0 })
      wall = performance.now() - w0
      if (coordError && !r.param_name) {
        r.free()
        throw coordError // パラメータの定義ではなかった
      }
      if (keepLocal && cached) {
        // 画面側は表示範囲の面に戻るので、次に動かすときは回す前の形のメッシュを送り直す
        cached.localShown = false
        fields.get(itemId)?.source.free()
        fields.delete(itemId)
      } else forget(itemId)
      const shape = r.take_shape()
      if (shape && !keepLocal) {
        shapes.set(itemId, { key: key(shape.view_dependent, shape.rigid), shape, refined: refine, ires: implicitResolution, thorough, localShown: false })
      } else shape?.free() // 回す前の形を使い続けるときは、作った形は要らない（前は解放せず、止めるたびに WASM のメモリが増えていた）
      // 細かく作る依頼: 面を返した後で、回す前の形を作っておく（次に回すときは、回すだけで描く。回転が 0 のときも作る）
      if (!keepLocal && refine && r.local_available) {
        localJobs.set(itemId, {
          key: key(true, true),
          run: () => {
            let lr: MeshResult | null = null
            try {
              field_mode_reset()
              lr = callPlot(req.flags | PLOT_LOCAL)
              const local = lr.take_shape()
              if (local?.rigid) {
                shapes.get(itemId)?.shape.free()
                shapes.set(itemId, { key: key(true, true), shape: local, refined: true, ires: implicitResolution, thorough, localShown: false })
              } else local?.free()
            } catch {
              // 作れなくても、次に回すときに今までどおり作り直すだけ
            } finally {
              lr?.free()
            }
          },
        })
        // 2 段階の表示の粗い版なら、すぐ後に来る元の細かさの依頼を待たせない（粗い版の回す前の形は、その依頼で捨てる）
        localDelay = !preview && (req.flags & PLOT_LOCAL) !== 0 ? 0 : LOCAL_IDLE_MS
      }
      const capSource = r.take_field()
      if (capSource) fields.set(itemId, { source: capSource, resolution: implicitResolution * 2 })
    }
    addStats(tally, r, wall)
    if (region && req.coord) region.again()
    if (poi && region) poi = clipPoi(region.cutter, new Float64Array(poi))
    // 媒介変数の立体を範囲で切ったなら、切る前の閉じた面をふたの元にする（範囲が無くなれば捨てる）
    const solids = region ? take_region_solids(domainArr, r.origin()) : undefined
    if (solids || (!region && fields.get(itemId)?.source.of_region)) {
      fields.get(itemId)?.source.free()
      fields.delete(itemId)
      if (solids) fields.set(itemId, { source: solids, resolution: implicitResolution * 2 })
    }
    const placed = !!nd && nd_placed()
    const reached = region
      ? reach({ coords: Array.from(clip_region_coords()), marks: clip_region_marks(), placed, axes: region.place.axes, stacked: coord.ranges.flatMap((v, k) => (k % 2 === 0 && !Number.isNaN(v) ? [k >> 1] : [])), perspective: !nd && space.perspective > 0 })
      : null
    const f = fields.get(itemId)
    const cap = f ? makeCap(f.source, req.cut, f.resolution, tally, region && (reached?.again || f.source.of_region) ? region.place : undefined, refine) : null
    const vars = r.params.split(',').filter((s) => s !== '')
    // 曲面の格子線を引くための、媒介変数の範囲の長さ
    const span = (k: number) => {
      const v = vars[k]
      if (v === undefined) return 2 * Math.PI
      const rg = stacks[v] ?? (v in ranges ? rangeValues[rangeNames.indexOf(v)] : [0, 2 * Math.PI])
      return rg[1] - rg[0]
    }
    const c0 = performance.now()
    // 配列は取り出して渡す（getter だと Rust 側の clone と JavaScript への写しで2回コピーになる）
    const g = geom ?? r
    const gridSide = !region && reprojected && cached && !cached.shape.rigid && typeof WeakRef !== 'undefined' ? cached.shape.regular_grid_side(g) : 0
    const transform = transformOnly ? new Float64Array(r.transform) : localTransform
    const vr = r.value_range()
    const volumeN = r.volume_n()
    const volumeValues = volumeN > 0 ? r.take_volume() : null
    const volumeEdge = volumeN > 0 ? (r as { take_volume_edge?: () => Float32Array }).take_volume_edge?.() : undefined
    const volumeBox = volumeN > 0 ? (r as { volume_box?: () => Float64Array }).volume_box?.() : undefined
    // 不等式の領域の霧（値の範囲が無い格子）は、点ごとの境目の向きも作る（霧の陰影の法線。画面のスレッドで作ると n = 128 で数十 ms 止まる。Q7）
    const unit = volumeValues ? valueUnit(volumeValues) : 1
    const volume = volumeValues
      ? {
          n: volumeN,
          ...(unit !== 1 ? { unit } : {}),
          ...(volumeBox?.length === 6 ? { box: Array.from(volumeBox) } : {}),
          ...(volumeEdge?.length ? { edge: volumeEdge } : {}),
          values: vr.length === 2 && !req.skipVolumeGradient && !tooWide(volumeValues, unit) ? (volumeGradient(volumeValues, volumeN, unit) ?? volumeValues) : volumeValues,
          ...(vr.length !== 2
            ? { normals: regionNormals(volumeValues, volumeN, [0, 1, 2].map((a) => (domainArr[2 * a + 1] - domainArr[2 * a]) / (volumeN - 1)) as [number, number, number]) }
            : {}),
        }
      : undefined
    const outline = r.take_outline()
    const outlineDashed = r.take_outline_dashed()
    const outlineValues = r.take_outline_values()
    const holes = r.take_holes()
    const limit = limitResult(r)
    // 多変数の極限だけの行（文書 2 の X0）: 結果と、経路の線（値で色を付ける）
    const multiLimit = multiLimitInfo(r.multi_limit(), r.multi_limit_vars(), r.multi_limit_paths())
    // 2 変数の極限の、極座標の円の上の差の最大と極座標の図の格子（文書 2 の X1）
    const radial = multiLimit ? multiRadialInfo(r.multi_limit_radial(), r.take_multi_radial_grid()) : undefined
    if (multiLimit && radial) multiLimit.radial = radial
    const multiPaths = multiLimit ? r.take_multi_paths() : undefined
    const multiPathValues = multiLimit ? r.take_multi_path_values() : undefined
    // 中身がベクトルの極限だけの行（文書 2 の X6）: 成分ごとの結果。1 変数なら曲線 t ↦ F(t) を元の関数の点線の所に
    const vectorLimit = vectorLimitInfo(r.vector_limit(), r.vector_limit_vars(), r.vector_limit_texts())
    // → の左が式の極限だけの行（文書 2 の X5）: 行き先ごとの結果。1 変数なら元の関数を点線の所に
    const preimageLimit = preimageLimitInfo(r.preimage_limit(), r.preimage_limit_vars(), r.preimage_limit_texts())
    // 時間で区切って途中で返した仕事（docs/plan-bugfix.md の 2.3）。値は途中のもの
    const unfinished = r.unfinished
    // 値の決まらないまま止めた頼み（core/src/timing.rs の pause）: 図も値も無い。画面は前の図を残して、同じ頼みを続ける
    const paused = !!unfinished && r.kind.startsWith('計算中（')
    const shown = shownValue(r.values())
    const value = shown && unfinished ? { ...shown, partial: true } : shown
    // 点での方向微分の確かめ（文書 2 の W1）
    const directional = directionalReport(r.ddir_report(), r.ddir_name())
    // 複素積分の図と留数定理の表（文書 6 の Z4）
    const contour = contourData(r.contour(), r.residues(), r.residue_theorem())
    // 方向微分の学習表示の標本（文書 2 の W2。PLOT_DIRECTIONAL を立てたときだけ）
    const lesson = (req.flags & PLOT_DIRECTIONAL) !== 0 ? lessonData(r.ddir_lesson()) : undefined
    const directionalLesson = lesson && withReport(lesson, directional)
    const limitPoint = limit ? r.take_limit_point() : undefined
    const limitSource = limit || vectorLimit || preimageLimit ? r.take_limit_source() : undefined
    const limitSourceTarget = limit ? r.take_limit_source_target() : undefined
    const holesTarget = r.take_holes_target()
    const marks = r.take_marks()
    const marksTarget = r.take_marks_target()
    const setInfo = Array.from(r.set_info())
    const setOutside = r.take_set_outside()
    const setProbe = Array.from(r.set_probe())
    const setProbeFill = r.take_set_probe_fill()
    const setProbeAvailable = r.probe_available
    const setComponents = Array.from(r.set_components())
    const setComponentsAvailable = r.components_available
    const multiplicity = Array.from(r.multiplicity())
    const multiplicityAvailable = r.multiplicity_available
    const inverseBranches = Array.from(r.inverse_branches())
    const branchLines = r.take_branch_lines()
    const branchParts = Array.from(r.branch_parts())
    const branchesAvailable = r.branches_available
    const relation = Array.from(r.relation())
    const relationAvailable = r.relation_available
    // 照らし合わせ（文書 13 の 2.3）で取り消した ✓ は、開発者向けに console へ（前の判定を使った返事では出し直さない）
    const rejected = r.relation_rejected()
    if (rejected && relation[RELATION_REUSED] === 0) console.warn(`関係の判定: 照らし合わせで取り消した ✓\n${rejected}`)
    // 有向グラフ（文書 13 の FN1）: ⚙「見せ方」を出すか、図の中の札（[横, 縦, 外向きの横, 外向きの縦] × 札の数と文字）
    const diagramAvailable = r.diagram_available
    // 矢印図（文書 13 の FN3）: ⚙「見せ方」に矢印図を出すか（0 できない・1 関係・2 合成・3 像・逆像）、点の色分け [横, 縦, 色分け] × 点の数
    const diagramArrows = r.diagram_arrows
    const diagramNodes = Array.from(r.diagram_nodes())
    const labels = Array.from(r.labels())
    const labelTexts = labels.length > 0 ? r.label_texts().split('\n') : []
    const relationCounts = Array.from(r.relation_counts())
    const relationCountsAvailable = r.relation_counts_available
    const convex = Array.from(r.convex())
    const convexAvailable = r.convex_available
    const setAccumulation = Array.from(r.set_accumulation())
    const classInfo = Array.from(r.class_info())
    const limitPointTarget = limit ? r.take_limit_point_target() : undefined
    const vivid = r.vivid
    const diverging = r.diverging
    const curvatureAvailable = r.curvature_available
    const topologyAvailable = r.topology_available
    const knotAvailable = r.knot_available
    // 結び目の図で切る前の線（#369。画面が ⚙「結び目の図」の行をまとめて、行をまたぐ交わりも切り直す）
    const knotLines = r.take_knot_lines()
    // リーマン面にできる行か（0: できない、1: できる、2: できて枚数を打ち切る関数、3: 方程式 {(z, w) | P(z, w) = 0} の行。R4）
    const riemannCode = r.riemann_available
    const riemannSurface = Array.from(r.riemann_info)
    const topology = topologyComponents(r.topology())
    // 次元（文書 3 の I4）
    const dimensionAvailable = r.dimension_available
    const dimension = Array.from(r.dimension())
    const dimensionNote = r.dimension_note
    const reading = r.ellipsis_reading
    const rewritten = reading ? ellipsis_rewritten() : ''
    const nestStageAvailable = r.nest_stage_available
    const stageSeries = r.stage_series
    const geodesic = r.take_geodesic()
    const geodesicVars = r.geodesic_vars
    // 分野ごとの見方の絵（文書 25）
    const scene = readScene(r.scene_head(), () => r.take_scene_data())
    const target = g.take_target()
    const outlineTarget = r.take_outline_target()
    const extra = r.take_extra()
    const extraTarget = r.take_extra_target()
    // 軌跡の行（文書 6 の L2）
    const locusNow = Array.from(r.locus_now())
    const locusNamed = r.locus_named()
    const locusTs = r.locus_ts()
    // 除く所の点線（文書 6 の L5）
    const locusExcluded = r.locus_excluded_lines()
    // 軌跡の方程式（文書 6 の L4。PLOT_LOCUS_EQUATION を付けたときだけ）: 状態 1 求めた・2 求められない・3 まだ
    const eqState = r.locus_equation_state()
    const locusEquation: LocusEquation | undefined =
      eqState === 0
        ? undefined
        : {
            state: eqState === 1 ? 'found' : eqState === 2 ? 'failed' : 'pending',
            latex: r.locus_equation().split('\n').filter((s) => s !== ''),
            note: r.locus_equation_note(),
            excluded: r.locus_excluded_text(),
            excludedNote: r.locus_excluded_note(),
            ...(r.locus_excluded_pending() ? { excludedPending: true } : {}),
          }
    const locus =
      locusNow.length > 0 || locusNamed.length > 0 || locusTs.length > 0 || locusEquation
        ? {
            ...(locusNow.length === 4 ? { now: locusNow } : {}),
            named: locusNamed,
            names: r.locus_names().split(',').filter((s) => s !== ''),
            construction: r.construction(),
            ts: locusTs,
            ...(locusEquation ? { equation: locusEquation } : {}),
            ...(locusExcluded.length > 0 ? { excluded: locusExcluded } : {}),
          }
        : undefined
    const outlineDashedTarget = r.take_outline_dashed_target()
    // 線形写像の行（文書 14 の LX1）: 鍵・部品（動かす前の位置）・止まった文
    const linearKeys = parseKeys(r.linear_keys())
    // 回転として動かす道（LX9）: 段ごとの極分解の数。⚙「動かし方」を切り替えても計算し直さない
    if (linearKeys) linearKeys.turns = Float64Array.from(r.linear_turns())
    // 元の行列の大きさ（LX6。正方でない行列は回転として動かせない理由を出す）
    const linearSize = r.linear_size()
    if (linearKeys && linearSize.length === 2) linearKeys.size = [linearSize[0], linearSize[1]]
    const linear = linearKeys
      ? (() => {
          const index = r.linear_part_index()
          const parts: { role: number; shape: number; fixed: boolean; start: number; count: number }[] = []
          for (let i = 0; i + 4 < index.length; i += 5) parts.push({ role: index[i], shape: index[i + 1], fixed: index[i + 2] === 1, start: index[i + 3], count: index[i + 4] })
          return { keys: linearKeys, collapse: Array.from(r.linear_collapse()), parts, points: r.take_linear_points(), texts: r.linear_texts().split('\n'), stages: r.linear_stages().split('\n').filter((v) => v !== '') }
        })()
      : undefined
    // 2 次形式の行（文書 14 の LX10）の主軸: 部品の形は線形写像の行と同じ（役は ROLE.axis）。無ければ空
    const axesIndex = r.quadratic_axes_index()
    const quadraticAxes =
      axesIndex.length > 0
        ? (() => {
            const parts: { role: number; shape: number; fixed: boolean; start: number; count: number }[] = []
            for (let i = 0; i + 4 < axesIndex.length; i += 5) parts.push({ role: axesIndex[i], shape: axesIndex[i + 1], fixed: axesIndex[i + 2] === 1, start: axesIndex[i + 3], count: axesIndex[i + 4] })
            return { parts, points: r.take_quadratic_axes_points() }
          })()
        : undefined
    const g3 = r.gpu3d_glsl()
    const gpu3d = g3
      ? {
          glsl: g3,
          params: r.gpu3d_params().split(',').filter((s) => s !== ''),
          values: Array.from(r.gpu3d_values()),
          affine: Array.from(r.gpu3d_affine()),
          axes: Array.from(r.gpu3d_axes()),
          // 表示していない座標の速い道（文書 10 の SL5 の 5）
          hidden: Array.from(r.gpu3d_hidden()),
        }
      : undefined
    const gpuReason = r.gpu_reason
    // 画素ごとの値の画像（文書 4 の B0）: [種類, w, h, x0, x1, y0, y1, channels]（3 次元の断面なら、後ろに断面の縦の座標。SL9）
    const ri = r.raster_info()
    const raster =
      ri.length === 8 || ri.length === 9
        ? {
            kind: ri[0] as 0 | 1 | 2,
            w: ri[1],
            h: ri[2],
            rect: [ri[3], ri[4], ri[5], ri[6]] as [number, number, number, number],
            channels: ri[7],
            data: r.take_raster(),
            labels: r.raster_labels().split('\n').filter((s) => s !== ''),
            blobs: r.take_raster_blobs(),
            blobClass: r.take_raster_blob_class(),
            ...(ri.length === 9 ? { slice: ri[8] } : {}),
            // 「写像か」の帯（文書 13 の RL8）: 個数の画像（種類 3）を、重なりの回数（MP0）と違う色で塗る
            ...(relationCounts.length > 0 ? { fibres: true } : {}),
          }
        : undefined
    const gi = r.gpu2d_info()
    const gpu2d =
      gi.length >= 3
        ? {
            glsl: r.gpu2d_glsl(),
            eq: gi[0],
            cuts: gi[1],
            lines: gi[2],
            affine: Array.from(r.gpu2d_affine()),
            params: r.gpu2d_params().split(',').filter((s) => s !== ''),
            values: Array.from(r.gpu2d_values()),
            // 表示していない座標の速い道（文書 10 の SL5 の 5）
            hidden: Array.from(r.gpu2d_hidden()),
            // 値の塗り（文書 10 の SL4）
            ...(gi[3] === 1 ? { fill: 'value' as const } : {}),
          }
        : undefined
    // 2D の脱出時間の図（文書 3 の F2）: [種類, N, R, d]。GPU に移せない式は GLSL が空で、予備の画像 [w, h, x₀, x₁, y₀, y₁]。
    // ニュートン法の図（F3）は [1, N, ε, 0, 根の数, 根の Re, Im, …]
    const fi = r.fractal_info()
    const fri = fi.length >= 4 ? r.fractal_raster_info() : new Float64Array(0)
    const newton = fi.length >= 5 && fi[0] === 1
    // 収束の図（F6 の 3）は [3, N, ε, 点ごとの収束か, 点の数 m, 点の Re, Im, …, 点ごとの軌道の番号 …]。材質はニュートン法と同じ（色相は軌道ごと）
    const converge = fi.length >= 5 && fi[0] === 3
    // 反復の写像の行（F5）は [2, N, 0, 0]。動きの見せ方で GLSL に移せない式は、前もって計算した軌道 [nx, ny, N, x₀, x₁, y₀, y₁, 根の番号つき]
    const iterate = fi.length >= 4 && fi[0] === 2
    const fmi = fi.length >= 4 ? r.fractal_motion_info() : new Float64Array(0)
    // 深い拡大を GPU で描く材料（文書 3 の K3）: [軌道の点の数, 脱出したか, 10^k の仮数, 指数, uBeta の数, uSigma の数, 軌道を打ち切ったか（K4）]
    const fdi = fi.length >= 4 ? r.fractal_deep_info() : new Float64Array(0)
    const fractal =
      fi.length >= 4
        ? {
            glsl: r.fractal_glsl(),
            maxIter: fi[1],
            radius: newton || converge ? 0 : fi[2],
            degree: newton || converge ? 0 : fi[3],
            ...(newton ? { kind: 'newton' as const, eps: fi[2], roots: Array.from(fi.subarray(5, 5 + 2 * fi[4])) } : {}),
            ...(converge ? convergeInfo(fi) : {}),
            ...(iterate ? { kind: 'iterate' as const } : {}),
            ...(fmi.length === 8
              ? {
                  motion: {
                    nx: fmi[0],
                    ny: fmi[1],
                    steps: fmi[2],
                    rect: [fmi[3], fmi[4], fmi[5], fmi[6]] as [number, number, number, number],
                    roots: fmi[7] === 1,
                    data: r.take_fractal_motion(),
                  },
                }
              : {}),
            params: r.fractal_params().split(',').filter((s) => s !== ''),
            values: Array.from(r.fractal_values()),
            // ジュリア集合の小窓に使える行か（文書 3 の F4）
            ...(r.fractal_julia() ? { julia: true } : {}),
            // 臨界点の案内（文書 3 の F7 の 3）
            ...criticalOf(r.fractal_critical()),
            // 軌道の罠の点の既定（文書 3 の F8 の 3）
            ...trapOf(r.fractal_trap()),
            ...(fri.length === 6
              ? { raster: { w: fri[0], h: fri[1], rect: [fri[2], fri[3], fri[4], fri[5]] as [number, number, number, number], nu: r.take_fractal_raster() } }
              : {}),
            ...(fdi.length === 7
              ? {
                  deep: {
                    glsl: r.fractal_deep_glsl(),
                    len: fdi[0],
                    escaped: fdi[1] === 1,
                    cut: fdi[6] === 1,
                    scale: [fdi[2], fdi[3]] as [number, number],
                    nBeta: fdi[4],
                    nSigma: fdi[5],
                    coefs: r.fractal_deep_coefs(),
                    orbitMs: r.fractal_orbit_ms(),
                    orbit: r.take_fractal_orbit(),
                  },
                }
              : {}),
          }
        : undefined
    // 3D のフラクタル（文書 3 の I3）: [種類, n か p, 0 か N, 箱の h]
    const de = deInfoOf(r.fractal3d_info())
    // 敷き詰め {p, q}（文書 3 の Y1）: 脱出時間の図と同じ層（kind 'tiling'。材質は tilingMaterial.ts で GLSL は空）
    const tilingNow = fractal ? undefined : tilingInfo(r.tiling_info())
    const tiling = tilingNow
      ? { glsl: '', maxIter: tilingNow.maxFold, radius: 0, degree: 0, params: [] as string[], values: [] as number[], kind: 'tiling' as const, tiling: tilingNow }
      : undefined
    const wholeMesh: MeshData = {
      ...(poi && poi.length > 0 ? { poi } : {}),
      ...(fractal ? { fractal } : tiling ? { fractal: tiling } : {}),
      ...(de ? { de } : {}),
      // 脱出時間の行で、規則が多項式でない（深い拡大の摂動法が使えない。文書 3 の K2）
      ...(fractal && !fractal.kind && !r.fractal_deep() ? { noDeep: true } : {}),
      ...(verticalOf.get(itemId) ? { usesVertical: true } : {}),
      ...(gpu2d ? { gpu2d } : {}),
      ...(gpu3d ? { gpu3d } : {}),
      ...(raster ? { raster } : {}),
      ...(gpuReason ? { gpuReason } : {}),
      valueRange: vr.length === 2 ? ([vr[0], vr[1]] as [number, number]) : null,
      // 値の塗り（3 変数の関数・2D の断面の値の塗り。文書 10 の SL3）: valueRange は設定の箱の全体で決めた色の範囲
      ...(r.value_paint ? { valuePaint: true } : {}),
      ...(r.value_sign ? { valueSign: r.value_sign } : {}),
      ...(volume ? { volume } : {}),
      ...(outline.length > 0 ? { outline } : {}),
      ...(outlineDashed.length > 0 ? { outlineDashed } : {}),
      ...(outlineValues.length > 0 ? { outlineValues } : {}),
      ...(r.vector_arrows ? { vectorArrows: true } : {}),
      ...(holes.length > 0 ? { holes } : {}),
      ...(limit ? { isLimit: true } : {}),
      ...(multiPaths?.length ? { multiPaths, multiPathValues } : {}),
      ...(multiLimit ? { faint: true } : {}),
      // → の左が式の 2 変数の極限（文書 2 の X5）: 中身の曲面を薄くして、行き先の白丸を見やすく
      ...(preimageLimit && preimageLimit.vars.length === 2 ? { faint: true } : {}),
      ...(limitPoint?.length ? { limitPoint } : {}),
      ...(limitSource?.length ? { limitSource } : {}),
      ...(limitSourceTarget?.length ? { limitSourceTarget } : {}),
      ...(holesTarget?.length ? { holesTarget } : {}),
      ...(marks.length > 0 ? { marks, marksTarget } : {}),
      ...(r.jump_marks > 0 ? { jumpMarks: r.jump_marks } : {}),
      ...(setInfo.length > 0 ? { setInfo } : {}),
      ...(setInfo.length > 0 && req.boundary?.paint ? { setPaint: true, setOutside } : {}),
      ...(setProbe.length > 0 ? { setProbe } : {}),
      ...(setProbeFill.length > 0 ? { setProbeFill } : {}),
      ...(setProbeAvailable ? { setProbeAvailable } : {}),
      ...(setComponents.length > 0 ? { setComponents } : {}),
      ...(setComponentsAvailable ? { setComponentsAvailable } : {}),
      ...(multiplicity.length > 0 ? { multiplicity } : {}),
      ...(multiplicityAvailable ? { multiplicityAvailable } : {}),
      ...(inverseBranches.length > 0 ? { inverseBranches } : {}),
      ...(branchLines.length > 0 ? { branchLines, branchParts } : {}),
      ...(branchesAvailable ? { branchesAvailable } : {}),
      ...(relation.length > 0 ? { relation } : {}),
      ...(relationAvailable ? { relationAvailable } : {}),
      ...(diagramAvailable ? { diagramAvailable } : {}),
      ...(diagramArrows > 0 ? { diagramArrows } : {}),
      ...(diagramNodes.length > 0 ? { diagramNodes } : {}),
      ...(labels.length > 0 ? { labels, labelTexts } : {}),
      ...(relationCounts.length > 0 ? { relationCounts } : {}),
      ...(relationCountsAvailable ? { relationCountsAvailable } : {}),
      ...(convex.length > 0 ? { convex } : {}),
      ...(convexAvailable ? { convexAvailable } : {}),
      ...(setAccumulation.length > 0 ? { setAccumulation } : {}),
      ...(classInfo.length > 0 ? { classInfo } : {}),
      ...(limitPointTarget?.length ? { limitPointTarget } : {}),
      ...(vivid ? { vivid } : {}),
      ...(diverging ? { diverging } : {}),
      ...(curvatureAvailable ? { curvatureAvailable } : {}),
      ...(topologyAvailable ? { topologyAvailable } : {}),
      ...(knotAvailable ? { knotAvailable } : {}),
      ...(knotLines.length > 0 ? { knotLines } : {}),
      ...(riemannCode > 0 ? { riemannSurfaceAvailable: true } : {}),
      ...(riemannCode === 2 ? { riemannSurfaceTruncated: true } : {}),
      ...(riemannCode === 3 ? { riemannSurfaceEquation: true } : {}),
      ...(riemannSurface.length > 0 ? { riemannSurface } : {}),
      ...(topology.length > 0 ? { topology } : {}),
      ...(dimensionAvailable ? { dimensionAvailable } : {}),
      ...(dimension.length > 0 ? { dimension } : {}),
      ...(dimensionNote ? { dimensionNote } : {}),
      // 「…」の略記の読み方の文（文書 19 の D7）
      ...(reading ? { reading } : {}),
      ...(rewritten ? { rewritten } : {}),
      ...(nestStageAvailable ? { nestStageAvailable } : {}),
      ...(stageSeries ? { stageSeries } : {}),
      ...(ifsShadeOf.has(itemId) ? { ifsShade: ifsShadeOf.get(itemId)!.slice() } : {}),
      ...originOf(g),
      ...(geodesic.length > 0 ? { geodesic } : {}),
      ...(scene ? { scene } : {}),
      ...(geodesicVars ? { geodesicVars: geodesicVars.split(',') } : {}),
      ...(target.length > 0 ? { target } : {}),
      ...(outlineTarget.length > 0 ? { outlineTarget } : {}),
      ...(outlineDashedTarget.length > 0 ? { outlineDashedTarget } : {}),
      ...(extra.length > 0 ? { extra } : {}),
      ...(extraTarget.length > 0 ? { extraTarget } : {}),
      ...(locus ? { locus } : {}),
      ...(linear ? { linear } : {}),
      ...(quadraticAxes ? { quadraticAxes } : {}),
      positions: g.take_positions(),
      normals: g.take_normals(),
      gridSide,
      indices: gridSide ? new Uint32Array(0) : g.take_indices(),
      lodIndices: g.take_lod_indices(),
      lod: g.has_lod_mesh
        ? (() => {
            const cv = g.take_lod_complex_values()
            const lt = g.take_lod_target()
            return {
              ...(lt.length > 0 ? { target: lt } : {}),
              positions: g.take_lod_positions(),
              normals: g.take_lod_normals(),
              indices: g.take_lod_mesh_indices(),
              ...(cv.length > 0 ? { complexValues: cv } : {}),
            }
          })()
        : null,
      gridCoords: g.take_grid_coords(),
      complexValues: g.take_complex_values(),
      transform,
      transformOnly,
      curve: r.curve,
      solid: r.solid,
      heat: r.kind.includes('の値で塗り分け'),
      ...(r.kind.startsWith('等角写像') || r.kind.startsWith('周転円') ? { extraLight: true } : {}),
      // 関係の反例の印（文書 13 の D6）を出した行の添えの線は、文字の色で描く
      ...(relation.length > 0 && (req.relation?.witness ?? -1) >= 0 ? { extraInk: true } : {}),
      // 凸性の弦の印（文書 13 の PO1）も、集合の領域の上で見えるように文字の色で
      ...(convex.length > 0 && req.convex?.witness ? { extraInk: true } : {}),
      params: vars,
      // 媒介変数が4つ以上の図形は、格子線用の値を面ごとに 0〜1 にそろえてある
      paramSpan:
        vars.length >= 4
          ? { u: 1, v: 1, w: 0 }
          : vars.length === 3
            ? { u: span(0), v: span(1), w: span(2) }
            : { u: span(0), v: span(1) },
    }
    // 式で決めた表示範囲: 計算エンジンが点の座標で切れなかった図は、画面の 3 座標で切る（regionClip.ts）
    regionTransform = transform
    const mesh = region && reached?.again ? clipMesh(region.cutter, wholeMesh) : region ? { ...wholeMesh, gpu3d: undefined } : wholeMesh
    // 範囲が効いていない所がある・範囲の式が読めない
    const missedNote = region ? regionNote(mesh, { missed: !!reached?.missed, coord: !!req.coord, log: false }) : req.region && req.log ? regionNote(mesh, { missed: false, coord: false, log: true }) : ''
    const regionNotes = regionUse && 'error' in regionUse ? { regionError: regionUse.error } : missedNote ? { regionMissed: missedNote } : {}
    if (region) clearRegion()
    tally.copy += performance.now() - c0
    const kind = r.kind
    // 陽関数の値がどこでも定義されない理由（a = 0 の y = 1/a。#263）
    const undefinedNote = r.undefined_note
    const nearText = r.near_text
    const near = nearText ? { text: nearText, at: Array.from(r.near()) as [number, number, number, number] } : undefined
    const usedParams = [...new Set([...r.used_params.split(',').filter((s) => s !== ''), ...rangeUsed, ...(region?.used ?? [])])]
    const pv = r.param_value
    const param = r.param_name ? { name: r.param_name, re: pv[0], im: pv[1] } : null
    const defs = lastDefs.get(itemId) ?? { used: [], name: null }
    r.free() // Rust 側のメモリを解放
    geom?.free()
    const total = performance.now() - t0
    const timing: PlotTiming = { ...tally, total, sentAt: performance.timeOrigin + performance.now() }
    const usedDefs = [...new Set([...defs.used, ...rangeDefsUsed].map(columnLetter))]
    res = { requestId, ok: true, mesh, kind, limit, ...(multiLimit ? { multiLimit } : {}), ...(vectorLimit ? { vectorLimit } : {}), ...(preimageLimit ? { preimageLimit } : {}), value, ...(unfinished ? { unfinished } : {}), ...(paused ? { paused: true as const } : {}), ...(undefinedNote ? { undefinedNote } : {}), ...(near ? { near } : {}), directional, ...(directionalLesson ? { directionalLesson } : {}), ...(contour ? { contour } : {}), ms: total, usedParams, usedDefs, defName: defs.name === null ? null : columnLetter(defs.name), odeStates: defs.ode, odeVar: defs.odeVar, odeT0: defs.odeT0, sequenceTable, param, cap, timing, reprojected, ...(placed ? { ndPlaced: true } : {}), ...regionNotes, cost: costOf(kind, mesh.curve, req.flat) }
  } catch (e) {
    field_mode_reset()
    raster_mode_reset()
    clearRegion()
    if (!req.poiOnly) forget(itemId)
    const candidates = ellipsis_candidates()
    const error = e instanceof Error ? e.message : String(e)
    // 決めていない名前の全部（「a, b のスライダーを追加」。BF23）。計算エンジンが、止まった式の名前を覚えている。
    // 最初は誤りの文の名前（画面は、文の名前と合うときだけ使い、スライダーにできる名前を選ぶ）
    const first = /変数 '([^']+)' はここでは使えません/.exec(error)?.[1]
    const missing = first ? missing_names(first).split(',') : []
    res = { requestId, ok: false, error, ...(candidates.length ? { candidates } : {}), ...(missing.length > 1 ? { missing } : {}) }
  }

  // 線形写像の行を座標系に選んだ式（文書 14 の LX5）: 恒等の座標系の行き先は位置と同じなので送らない（画面が鍵の行列を掛ける）
  if (res.ok && req.coord?.linear) dropTargets(res.mesh)
  // 配列はコピーせずに「移動」して渡す（速い）
  const transfer = res.ok
    ? [
        res.mesh.positions.buffer,
        res.mesh.normals.buffer,
        res.mesh.indices.buffer,
        res.mesh.lodIndices.buffer,
        res.mesh.gridCoords.buffer,
        res.mesh.complexValues.buffer,
        ...(res.sequenceTable ? [res.sequenceTable.buffer as ArrayBuffer] : []),
        ...(res.limit?.samples.length ? [res.limit.samples.buffer as ArrayBuffer] : []),
        ...(res.multiLimit?.radial?.grid ? [res.multiLimit.radial.grid.buffer as ArrayBuffer] : []),
        ...(res.mesh.volume ? [res.mesh.volume.values.buffer] : []),
        ...(res.mesh.volume?.edge ? [res.mesh.volume.edge.buffer as ArrayBuffer] : []),
        ...(res.mesh.volume?.normals ? [res.mesh.volume.normals.buffer as ArrayBuffer] : []),
        ...(res.mesh.outline ? [res.mesh.outline.buffer] : []),
        ...(res.mesh.outlineDashed ? [res.mesh.outlineDashed.buffer] : []),
        ...(res.mesh.outlineValues ? [res.mesh.outlineValues.buffer] : []),
        ...(res.mesh.holes ? [res.mesh.holes.buffer] : []),
        ...(res.mesh.setOutside ? [res.mesh.setOutside.buffer as ArrayBuffer] : []),
        ...(res.mesh.setProbeFill ? [res.mesh.setProbeFill.buffer as ArrayBuffer] : []),
        ...(res.mesh.limitPoint ? [res.mesh.limitPoint.buffer] : []),
        ...(res.mesh.limitSource ? [res.mesh.limitSource.buffer] : []),
        ...(res.mesh.limitSourceTarget ? [res.mesh.limitSourceTarget.buffer] : []),
        ...(res.mesh.holesTarget ? [res.mesh.holesTarget.buffer] : []),
        ...(res.mesh.limitPointTarget ? [res.mesh.limitPointTarget.buffer] : []),
        ...(res.mesh.multiPaths ? [res.mesh.multiPaths.buffer] : []),
        ...(res.mesh.multiPathValues ? [res.mesh.multiPathValues.buffer] : []),
        ...(res.mesh.target ? [res.mesh.target.buffer] : []),
        ...(res.mesh.outlineTarget ? [res.mesh.outlineTarget.buffer] : []),
        ...(res.mesh.outlineDashedTarget ? [res.mesh.outlineDashedTarget.buffer] : []),
        ...(res.mesh.extra ? [res.mesh.extra.buffer] : []),
        ...(res.mesh.branchLines ? [res.mesh.branchLines.buffer] : []),
        ...(res.mesh.extraTarget ? [res.mesh.extraTarget.buffer] : []),
        ...(res.mesh.locus ? [res.mesh.locus.named.buffer, res.mesh.locus.construction.buffer, res.mesh.locus.ts.buffer, ...(res.mesh.locus.excluded ? [res.mesh.locus.excluded.buffer] : [])] : []),
        ...(res.mesh.geodesic ? [res.mesh.geodesic.buffer] : []),
        ...(res.mesh.scene ? [res.mesh.scene.data.buffer as ArrayBuffer] : []),
        ...(res.mesh.knotLines ? [res.mesh.knotLines.buffer as ArrayBuffer] : []),
        ...(res.mesh.linear ? [res.mesh.linear.points.buffer as ArrayBuffer] : []),
        ...(res.mesh.quadraticAxes ? [res.mesh.quadraticAxes.points.buffer as ArrayBuffer] : []),
        // 動きの見せ方の前もって計算した軌道（文書 3 の F5。100 万点を超えると数百 MB になるのでコピーしない）
        ...(res.mesh.fractal?.motion ? [res.mesh.fractal.motion.data.buffer as ArrayBuffer] : []),
        // 深い拡大の基準の軌道（文書 3 の K3。N = 20,000 で 1 MB ほど）
        ...(res.mesh.fractal?.deep ? [res.mesh.fractal.deep.orbit.buffer as ArrayBuffer] : []),
        ...(res.mesh.raster ? [res.mesh.raster.data.buffer as ArrayBuffer, ...(res.mesh.raster.blobs ? [res.mesh.raster.blobs.buffer as ArrayBuffer] : []), ...(res.mesh.raster.blobClass ? [res.mesh.raster.blobClass.buffer as ArrayBuffer] : [])] : []),
        ...capTransfer(res.mesh.lod),
        ...capTransfer(res.cap),
      ]
    : []
  // どこの断面かの小さな図の粗い形（文書 10 の SL7）: 1 回きりの頼みなので、作った形・回す前の形の予約・式の覚えを持ち続けない
  if (req.inset) {
    forget(itemId)
    localJobs.delete(itemId)
    verticalOf.delete(itemId)
    lastDefs.delete(itemId)
  }
  reply(res, transfer)
  // 返した後で、回す前の形を作る（届いている次の依頼を先に処理する。その依頼が同じ式なら、予約は消える）
  const job = localJobs.get(req.itemId)
  if (job) {
    setTimeout(() => {
      // 待っている間に次の依頼が来ていれば、予約は消えているか、別の予約に替わっている
      if (localJobs.get(req.itemId) !== job) return
      localJobs.delete(req.itemId)
      job.run()
    }, localDelay)
  }
}

/** 軌道の罠の点の既定（文書 3 の F8 の 3。[Re, Im]。無ければ何も足さない） */
function trapOf(v: Float64Array): { trap0?: [number, number] } {
  return v.length === 2 ? { trap0: [v[0], v[1]] } : {}
}

/**
 * 収束の図（文書 3 の F6 の 3）の fractal_info [3, N, ε, 点ごとの収束か, 点の数 m, 点の Re, Im, …, 点ごとの軌道の番号 …] を読む。
 * 色相は軌道ごとに等分（同じ軌道の点は同じ色）。材質はニュートン法の図と同じ（kind 'newton'）
 */
/** 臨界点の案内（文書 3 の F7 の 3）。計算エンジンの文（1 行目は初項の名前と添字、2 行目から候補。タブ区切り）から */
function criticalOf(s: string): { critical?: CriticalHint } {
  const [head, ...rows] = s.split('\n').filter((l) => l !== '')
  if (!head || rows.length === 0) return {}
  const [name, first] = head.split('\t')
  const points = rows.map((l) => {
    const [latex, text, mult, center] = l.split('\t')
    return { latex, text, mult: Number(mult), center: center === '1' }
  })
  return { critical: { name, first: Number(first), points } }
}

function convergeInfo(fi: Float64Array) {
  const m = fi[4]
  const groups = Array.from(fi.subarray(5 + 2 * m, 5 + 3 * m))
  const count = groups.length > 0 ? Math.max(...groups) + 1 : 0
  return {
    kind: 'newton' as const,
    converge: true,
    own: fi[3] === 1,
    eps: fi[2],
    roots: Array.from(fi.subarray(5, 5 + 2 * m)),
    hues: groups.map((g) => g / Math.max(count, 1)),
  }
}
