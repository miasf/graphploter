// Web Worker に計算を頼むための窓口。

import { rotationRadians } from './manyAxes'
import type {
  FieldStageResponse,
  CapRequest,
  CapResponse,
  CoordGridRequest,
  CoordGridResponse,
  ComplexMode,
  CutRequest,
  Domain,
  OdeSectionRequest,
  ParamRanges,
  ParamValue,
  PlotRequest,
  PlotResponse,
  PoiPartner,
  PoiResponse,
  SliceAreaResponse,
  SliceVolumeResponse,
  Space,
  StripStageResponse,
  SurfaceShapeRequest,
  SurfaceShapeResponse,
  ViewAskRequest,
  ViewAskResponse,
} from './types'
import { gridIndices } from './rotationGrid'
import { isEngineStopped, toAskAgain, type EngineStopped } from './engineAlive.ts'
import PlotWorker from './plot.worker.ts?worker'
import { PLOT_LOCAL, PLOT_NO_REFINE, PLOT_PREVIEW } from './types'
import { DROP_AFTER_MS, heads } from './staleWork.ts'
import { workerName } from './wasmLoad'
import { volumeSlabs } from './sliceVolume.ts'

/**
 * 計算担当の Worker を CPU のコア数に合わせて最大4つ用意し、式ごとに担当を決めて並列に計算する。
 * 同じ式はいつも同じ Worker が担当する（媒介変数表示の点を Worker の中で覚えて使い回すため）
 */
const WORKERS = Math.max(1, Math.min(4, (navigator.hardwareConcurrency || 2) - 1))
const workers: Worker[] = []
let nextId = 1
/** 返事を待っている依頼（番号 → 受け取る関数と、頼んだ Worker の番号と、頼み直すための依頼。中身を移動で渡した依頼は頼み直せないので無し） */
const pending = new Map<number, { resolve: (r: any) => void; worker: number; request?: unknown }>()
/** 担当ごとの、今の計算（待っている依頼の先頭）を始めた時刻 */
const headSince = new Array<number>(4).fill(0)
/** 返事が届くたびに呼ぶ関数（流れの絵の帯を、空いた Worker に配るため） */
const freed = new Set<() => void>()

/** その Worker に頼んだ、返事を待っている依頼を、すべて失敗として終わらせる（返事が来ないまま、式が「計算中」で止まらないように） */
function failPending(worker: number | null, error: string) {
  for (const [id, p] of pending) {
    if (worker !== null && p.worker !== worker) continue
    pending.delete(id)
    p.resolve({ requestId: id, ok: false, error, cap: null })
  }
}

/**
 * 計算担当が起動できない（一度も返事をしないうちに誤り）と分かったときの文。いったん立ったら、作り直しの輪を止めて、
 * それ以降の依頼もすぐこの文で終わらせる。いちばんありそうなのは、公開ページが新しい版に入れ替わった後の古いタブで、
 * 計算担当のファイル（古い版の名前）がもう無いこと（2026-12-09、公開ページで「どの式でも計算の途中で誤り」）
 */
let startFailure: string | null = null
/** 起動できないと判断するまでに、続けて作り直す回数 */
const START_RETRIES = 2
const startFails = new Array<number>(4).fill(0)

/** Worker の誤りの中身（ファイル・行があれば付ける。読み込めないときは中身が空） */
function errorDetail(e: Event): string {
  if (e instanceof ErrorEvent && e.message) return `${e.message}${e.filename ? `（${e.filename.split('/').pop()}:${e.lineno}）` : ''}`
  return ''
}

/** 起動できないと分かった後の代わり: 頼まれた依頼を、すぐ startFailure の文で失敗にする（「計算中」のまま止めない） */
function deadWorker(): Worker {
  return {
    postMessage(req: { requestId?: number }) {
      const id = req?.requestId
      if (id === undefined) return
      queueMicrotask(() => {
        const p = pending.get(id)
        pending.delete(id)
        p?.resolve({ requestId: id, ok: false, error: startFailure, cap: null })
      })
    },
    terminate() {},
  } as unknown as Worker
}

/**
 * 計算エンジンが途中で止まった担当を作り直す（止まった行の返事は、もう届いている）。
 * 後ろに並んでいたほかの行の頼みは、新しい担当に同じ順で頼み直す
 */
function revive(k: number) {
  console.warn(`計算担当（${k + 1} 番）の計算エンジンが途中で止まったので、作り直します`)
  restartWith(k)
}

/** 担当 k を作り直し、待っている頼みを同じ順で頼み直す */
function restartWith(k: number) {
  workers[k].terminate()
  startWorker(k)
  const { again, lost } = toAskAgain(pending, k)
  for (const [, p] of again) workers[k].postMessage(p.request)
  for (const [id, p] of lost) {
    pending.delete(id)
    p.resolve({ requestId: id, ok: false, error: '計算担当を作り直したので中止しました', cap: null })
  }
}

/** 行ごとの、古くなった計算を捨てる予定 */
const dropTimers = new Map<number, ReturnType<typeof setTimeout>>()

/** 依頼の行の番号 */
const ownerOf = (request: unknown): number | undefined => (request as { itemId?: number } | undefined)?.itemId

/** 捨てる予定をやめる（行が消えた・書き換えて元の文に戻した） */
export function keepWork(itemId: number) {
  clearTimeout(dropTimers.get(itemId))
  dropTimers.delete(itemId)
}

/**
 * 行 itemId の文（か、渡したほかの行の文）が書き換わった: 今している計算の答えは、もう使わない。計算エンジンは途中で止められないので、
 * 始めてから DROP_AFTER_MS 経っても終わらなければ、担当ごと作り直して、新しい式をすぐ始められるようにする。
 * 同じ担当のほかの行の頼みは、同じ順で頼み直す。捨てる直前に dropped を呼ぶ（行の側が、中止の返事を誤りとして出さないように）
 */
export function dropStale(itemId: number, dropped: () => void) {
  keepWork(itemId)
  const old = new Set([...pending].filter(([, p]) => ownerOf(p.request) === itemId).map(([id]) => id))
  const check = () => {
    dropTimers.delete(itemId)
    if (![...old].some((id) => pending.has(id))) return
    const now = performance.now()
    const busy = heads(pending).filter(([id]) => old.has(id))
    // ほかの行の後ろに並んでいる間は、順番が来るまで待つ
    const wait = busy.length === 0 ? DROP_AFTER_MS : Math.max(0, ...busy.map(([, p]) => headSince[p.worker] + DROP_AFTER_MS - now))
    if (wait > 0) {
      dropTimers.set(itemId, setTimeout(check, wait))
      return
    }
    dropped()
    latestOf.delete(itemId)
    const gone = [...old].flatMap((id) => (pending.has(id) ? [[id, pending.get(id)!] as const] : []))
    for (const [id] of gone) pending.delete(id)
    for (const [, p] of busy) restartWith(p.worker)
    for (const [id, p] of gone) p.resolve({ requestId: id, ok: false, error: '新しい依頼があるので中止しました', cap: null })
  }
  check()
}

function startWorker(k: number) {
  headSince[k] = performance.now()
  if (startFailure) {
    workers[k] = deadWorker()
    return
  }
  // 名前は、画面の ?simd=0 を Worker の中の WASM の読み込み（wasmLoad.ts）に渡すため
  const w = new PlotWorker({ name: workerName(`plot ${k}`) })
  let answered = false
  w.onmessage = (ev: MessageEvent<PlotResponse | CapResponse | EngineStopped>) => {
    if (isEngineStopped(ev.data)) {
      if (workers[k] === w) revive(k)
      return
    }
    answered = true
    startFails[k] = 0
    const p = pending.get(ev.data.requestId)
    pending.delete(ev.data.requestId)
    headSince[k] = performance.now()
    if (p && 'mesh' in ev.data && ev.data.mesh.gridSide) {
      const { mesh } = ev.data
      mesh.indices = gridIndices(ev.data.mesh.gridSide, mesh.positions.length / 3)
    }
    p?.resolve(ev.data)
    for (const f of [...freed]) f()
  }
  // Worker の中で捕まえられなかった誤り・受け取れない返事: 待っている依頼を失敗にして、Worker を作り直す
  // （計算エンジンが壊れた状態のまま、次の依頼を頼まないように）
  const broken = (what: string) => (e: Event) => {
    const detail = errorDetail(e)
    console.error(`計算担当（${k + 1} 番）で誤りが起きました。作り直します`, detail || e)
    if (workers[k] !== w) return
    w.terminate()
    // 一度も返事をしないうちの誤りが続く = 起動できない。作り直しを止めて、読み込み直しを頼む
    // 中身の無い誤り（ErrorEvent でない・文が空）は、計算担当のファイルを読み込めなかったとき。作り直しても同じなので、すぐ止める
    if (!answered && (!detail || ++startFails[k] > START_RETRIES)) {
      startFailure =
        '計算担当を起動できませんでした（' +
        (detail || '計算担当のファイルを読み込めません') +
        '）。新しい版が公開された後の古いページの可能性があります。「再描画」を押すとページを読み込み直します'
      failPending(null, startFailure)
      for (let j = 0; j < workers.length; j++) {
        if (j !== k) workers[j].terminate()
        workers[j] = deadWorker()
      }
      return
    }
    startWorker(k)
    failPending(k, `${what}${detail ? `（${detail}）` : ''}。もう一度計算してください（続くときはアプリの不具合です）`)
  }
  w.onerror = broken('計算の途中で誤りが起きました')
  w.onmessageerror = broken('計算結果を受け取れませんでした')
  workers[k] = w
}
for (let k = 0; k < WORKERS; k++) startWorker(k)

/**
 * 計算担当が起動できない状態か（新しい版が公開された後の古いページなど）。このときの「再描画」は、計算担当を作り直しても
 * 同じ古いファイルを読みに行って直らないので、ページを読み込み直す（App.svelte の redrawAll。2026-12-09 に利用者が決定）
 */
export function workersBroken(): boolean {
  return startFailure !== null
}

/**
 * 計算担当をすべて作り直す（「再描画」ボタン）。返事を待っている依頼は失敗として終わり、
 * 計算担当が覚えている形・計算時間の記録も捨てる
 */
export function restartWorkers() {
  // 「再描画」は起動をもう一度試す（ページを読み込み直さずに直ることもあるので）
  startFailure = null
  startFails.fill(0)
  for (const w of workers) w.terminate()
  for (let k = 0; k < WORKERS; k++) startWorker(k)
  failPending(null, '計算担当を作り直したので中止しました')
  for (const f of [...freed]) f()
  fieldCost.clear()
  lastPlan.clear()
  latestOf.clear()
  lastInputs.clear()
}

/**
 * 4次元の遠近法の強さ（0〜100）→ 視点までの距離。強さ 100% で、表示範囲の半分の 0.6 倍の距離
 * （表示範囲 −5〜5 なら 3）。距離が近いほど、奥（w の小さい側）の部分が小さく描かれる
 */
export function perspectiveDistance(strength: number, d: Domain): number {
  if (strength <= 0) return 0
  const half = Math.max(d.xmax - d.xmin, d.ymax - d.ymin, d.zmax - d.zmin) / 2
  return (half * 0.6) / (strength / 100)
}

/** 曲面の計算を頼む。結果は Promise で返る。 */
export function requestPlot(...args: Parameters<typeof buildPlotRequest>): Promise<PlotResponse> {
  return planned(buildPlotRequest(...args))
}

/** 作った依頼（buildPlotRequest）を頼む */
export function sendPlotRequest(req: PlotRequest): Promise<PlotResponse> {
  return planned(req)
}

/**
 * 注目する点だけを頼む（文書 15 の PI2・D11。2D で選んだ行だけ）。`base` はその行の最後の描く依頼（式・パラメータ・定義などをそのまま使う）、
 * `domain` は計算する範囲 R、`view` は画面 V。その行の担当の Worker に頼む（描く依頼の後ろに並ぶ）。図形は作らない
 */
export function requestPoiOnly(base: PlotRequest, domain: Domain, view: [number, number, number, number], partners: PoiPartner[] = []): Promise<PoiResponse> {
  const { field: _f, strip: _s, ...rest } = base
  const req: PlotRequest = {
    ...rest,
    requestId: nextId++,
    domain: { ...domain },
    flags: base.flags & ~(PLOT_NO_REFINE | PLOT_PREVIEW | PLOT_LOCAL),
    poiOnly: partners.length > 0 ? { view, partners } : { view },
  }
  return send<PoiResponse>(base.itemId % WORKERS, req)
}

/** 数だけの頼みの答え（文書 25）: head は見出し、data は数の列 */
export interface ViewAnswer {
  head: Record<string, unknown>
  data: Float32Array
}

/**
 * 絵でなく数だけを頼む（文書 25。音の標本など）。`base` はその行の最後の描く依頼（式・スライダー・定義・⚙ の値をそのまま使う）、`what` は頼みの名前
 * （core/src/views/mod.rs の ASKS）、`args` は引数の文（'samples' は「始まり,終わり,個数」）。その行の担当の Worker に頼む。失敗したら、理由の文の誤り
 */
export async function askView(base: PlotRequest, what: string, args: string): Promise<ViewAnswer> {
  const { source, params, definitions } = base
  const req: ViewAskRequest = { type: 'view', requestId: nextId++, what, args, source, params, definitions: definitions ?? '', view: base.view ?? '' }
  const worker = base.itemId % WORKERS
  const res = await new Promise<ViewAskResponse>((resolve) => {
    pending.set(req.requestId, { resolve, worker, request: req })
    workers[worker].postMessage(req)
  })
  if (!res.ok) throw new Error(res.error)
  return { head: JSON.parse(res.head) as Record<string, unknown>, data: res.data }
}

/**
 * 断面の積分 A(c) だけを頼む（文書 10 の SL6）。`base` はその行の最後の描く依頼（式・パラメータ・定義・軸・設定の箱をそのまま使う）。
 * `source` を渡せば式だけ置き換える（3 重積分の行は、図の式 cases(f, 領域) = 0）。その行の担当の Worker に頼む（点を増やして頼み直すと、
 * 計算担当が覚えた値を使う）。図形は作らない
 */
export function requestSliceArea(base: PlotRequest, area: { lo: number; hi: number; n: number }, source?: string): Promise<SliceAreaResponse> {
  const { field: _f, strip: _s, poiOnly: _p, ...rest } = base
  const req: PlotRequest = {
    ...rest,
    ...(source !== undefined ? { source } : {}),
    requestId: nextId++,
    flags: 0,
    sliceArea: { ...area },
  }
  return send<SliceAreaResponse>(base.itemId % WORKERS, req)
}

/**
 * どこの断面かの小さな図の粗い形を頼む（文書 10 の SL7。依頼は sliceInset.ts の insetRequest で作る）。元の式の担当の Worker に頼む
 * （本体の依頼の後ろに並ぶ）。式ごとの最新の番号（latestOf）・回転だけの印・F の計算を分ける仕組みには乗せない
 */
export function requestInsetShape(req: PlotRequest, baseItemId: number): Promise<PlotResponse> {
  return send<PlotResponse>(baseItemId % WORKERS, { ...req, requestId: nextId++ })
}

/**
 * 3 つの断面の小窓 1 枚を頼む（文書 30 の DF12。依頼は tripleSlices.ts の sliceRequest で作り、番号は小窓ごとに別）。平面ごとに違う Worker に
 * 分かれる。式ごとの最新の番号・F の計算を分ける仕組みには乗せない
 */
export function requestSlicePane(req: PlotRequest): Promise<PlotResponse> {
  return send<PlotResponse>(req.itemId % WORKERS, { ...req, requestId: nextId++ })
}

/**
 * ためた格子を頼む（文書 10 の SL5。依頼は sliceVolume.ts の volumeRequest で作る）。z の層を区切って、空いている Worker に配り（dispatch）、
 * 届いた層をつないで返す。stale() が真になったら残りは配らずに失敗にする（鍵が変わった・式が消えた）。式ごとの最新の番号・覚えた形には触らない。
 * ms は頼んでから全部の層が届くまでの時間
 */
export async function requestSliceVolume(req: PlotRequest, n: number, stale: () => boolean): Promise<SliceVolumeResponse> {
  const t0 = performance.now()
  const requestId = nextId++
  // 32³ は Worker の数に、細かい段は 3 倍に分ける（ほかの依頼が来たとき、その Worker の待ちが短いように）
  const slabs = volumeSlabs(n, n <= 32 ? WORKERS : 3 * WORKERS)
  const out: { data: Float32Array | null; channels: number; error: string } = { data: null, channels: 0, error: '' }
  const ok = await dispatch(slabs.length, stale, async (k, worker) => {
    const [z0, z1] = slabs[k]
    const res = await send<SliceVolumeResponse>(worker, { ...req, requestId: nextId++, volume: { n, z0, z1 } })
    if (!res.ok) {
      out.error = res.error
      return false
    }
    if (!out.data) {
      out.channels = res.channels
      out.data = new Float32Array(n * n * n * res.channels)
    }
    if (res.channels !== out.channels || res.n !== n) {
      out.error = '格子の大きさが合わない'
      return false
    }
    out.data.set(res.data, res.z0 * n * n * out.channels)
    return true
  })
  if (!ok || !out.data) return { requestId, ok: false, error: out.error || '新しい依頼があるので中止しました' }
  return { requestId, ok: true, n, channels: out.channels, z0: 0, z1: n, data: out.data, ms: performance.now() - t0 }
}

/** 返事を待っている依頼の数（画面の台本用） */
export const plotsWaiting = () => pending.size

/** 計算担当が全部空く（返事を待っている依頼が無くなる）まで待つ（ためた格子の次の段は、空いているときだけ頼む。SL5 の 1） */
export function whenIdle(): Promise<void> {
  return new Promise((resolve) => {
    const check = () => {
      if (pending.size > 0) return
      freed.delete(check)
      resolve()
    }
    freed.add(check)
    check()
  })
}

/** 曲面の計算の依頼を作る（requestPlot と同じ引数。頼むのは sendPlotRequest） */
export function buildPlotRequest(
  itemId: number,
  source: string,
  domain: Domain,
  resolution: number,
  implicitResolution: number,
  ranges: ParamRanges,
  params: Record<string, ParamValue>,
  space: Space,
  stacks: Record<string, [number, number]>,
  cut: CutRequest,
  complexMode: ComplexMode = 'off',
  flat = false,
  walls = false,
  layers = 1,
  flatSlice = false,
  flags = 0,
  hidden: { mode: number; count: number } | null = null,
  complexCoords = false,
  coord: PlotRequest['coord'] = null,
  definitions = '',
  field: { count: number; unit: boolean; stream: number; view?: number; normal?: boolean } | null = null,
  odeInit: string[] = [],
  odeStart: { src: string; legacy: boolean } = { src: '', legacy: false },
  geodesic = '',
  weierstrassPolar = false,
  conformal: { polar: boolean; lines: number } | null = null,
  epicyclesByK = false,
  section: OdeSectionRequest | null = null,
  flow: PlotRequest['flow'] | null = null,
  home: Domain | null = null,
  integralView: PlotRequest['integralView'] | null = null,
): PlotRequest {
  const requestId = nextId++
  const req: PlotRequest = {
    requestId,
    itemId,
    source,
    domain: { ...domain },
    resolution,
    implicitResolution,
    // Svelte の $state（Proxy）は Worker に送れないので、ふつうの配列にコピーする
    ranges: Object.fromEntries(Object.entries(ranges).map(([k, [a, b]]) => [k, [a, b]])),
    params: Object.fromEntries(Object.entries(params).map(([k, p]) => [k, { re: p.re, im: p.im, complex: p.complex }])),
    space: {
      dims: space.dims,
      axes: [...space.axes],
      slice: [...space.slice],
      ranges: space.ranges.map((r) => (r ? [r[0], r[1]] : null)),
      samples: space.samples,
      rotation: rotationRadians(space.dims, space.rotation),
      center: [...space.center],
      perspective: perspectiveDistance(space.perspective, domain),
    },
    stacks: Object.fromEntries(Object.entries(stacks).map(([k, [a, b]]) => [k, [a, b]])),
    cut: cut && { ...cut },
    complexMode,
    flat,
    walls,
    layers,
    flatSlice,
    flags,
    hidden: hidden && { ...hidden },
    complexCoords,
    // linear: 線形写像の行を選んだ式（文書 14 の LX5。恒等の座標系で、行き先を送らない）
    coord: coord && { map: coord.map, ranges: coord.ranges.map(([a, b]) => [a, b] as [string, string]), names: coord.names, ...(coord.linear ? { linear: true as const } : {}) },
    definitions,
    arrows: field ? { ...field } : undefined,
    odeInit: [...odeInit],
    odeStart: { ...odeStart },
    ...(weierstrassPolar ? { weierstrassPolar } : {}),
    ...(conformal ? { conformal: { ...conformal } } : {}),
    ...(epicyclesByK ? { epicyclesByK } : {}),
    ...(integralView?.tall || integralView?.keepSource ? { integralView: { ...integralView } } : {}),
    ...(section ? { section: { ...section } } : {}),
    ...(flow ? { flow: { ...flow, px: [flow.px[0], flow.px[1]] as [number, number], ...(flow.ftle ? { ftle: { ...flow.ftle } } : {}) } } : {}),
    geodesic,
    ...(home ? { home: { ...home } } : {}),
  }
  return req
}

// ---- 重い陰関数の F の計算を、全部の Worker に分ける ----
// 前回の計算で、式の計算（F）に 30 ms 以上かかった陰関数・範囲で重ねた立体は、
// 担当の Worker に計画（F を計算する点の「かたまり」の数）を頼み、かたまりを Worker の数で等分して全部の Worker に計算を頼む。
// 返ってきた値をつなげて担当の Worker に渡し、メッシュを作ってもらう（メッシュを作るのは担当だけ。点・ふたの使い回しも担当だけ）。
// かたまりの切れ目はいつも同じなので、分けても 1 回で計算したときと同じ形になる。
// 手伝いの依頼は、各 Worker の自分の依頼の後ろに並ぶ（Worker は届いた順に 1 つずつ処理する）

/** 式ごとの、前回の F の計算の時間（分けたときは、各 Worker の時間の合計）。30 ms 以上なら分ける */
const fieldCost = new Map<number, { source: string; ms: number }>()
/** 式ごとの、いちばん新しい依頼の番号（古い依頼の途中の段階は、続けずにやめる） */
const latestOf = new Map<number, number>()
const SPLIT_EVAL_MS = 30

function send<T>(worker: number, req: PlotRequest): Promise<T> {
  return new Promise((resolve) => {
    const transfer = req.field?.mode === 'given' ? [req.field.values.buffer as ArrayBuffer] : req.strip?.mode === 'given' ? [req.strip.parts.buffer as ArrayBuffer] : []
    pending.set(req.requestId, { resolve, worker, ...(transfer.length ? {} : { request: req }) })
    workers[worker].postMessage(req, transfer)
  })
}

/** 式ごとの、前の依頼の「回転と切り口以外」の入力（回転だけが変わったかを見る） */
const lastInputs = new Map<number, string>()

/** 式を消したとき、回転用の形・切断用の格子と、遅延処理も担当側で解放する。 */
export function releasePlot(itemId: number) {
  latestOf.delete(itemId)
  lastInputs.delete(itemId)
  fieldCost.delete(itemId)
  lastPlan.delete(itemId)
  keepWork(itemId)
  workers[itemId % WORKERS]?.postMessage({ releaseItem: itemId })
}

/**
 * 回転だけが変わった、細かく作る依頼（前の依頼と、回転・切り口以外が同じ）なら、印（PLOT_LOCAL）を付ける。
 * 計算担当は、覚えている回す前の形（陰関数）があれば作り直さず、無ければ面を返した後すぐに作る。
 * 印の無い細かく作る依頼（式・スライダーが変わった）でも、計算担当は少し待ってから回す前の形を作る（初めて回すときから、回すだけで描く）。
 * F の計算を分けるときは、全部の Worker が同じ印で計算する必要があるので、ここで決める
 */
function markRotationOnly(req: PlotRequest) {
  const { requestId: _r, cut: _c, field: _f, space, ...rest } = req
  const { rotation: _rot, ...spaceRest } = space
  // 細かさ（陽関数・陰関数とも）・細かくしない印・2 段階の表示の粗い版の印は、使い回す側（Worker）が見るので比べない（再生中・2 段階の表示で細かさが変わっても、
  // 回転だけが変わったとみなす）
  const inputs = JSON.stringify({ ...rest, resolution: 0, implicitResolution: 0, flags: rest.flags & ~(PLOT_NO_REFINE | PLOT_PREVIEW), space: spaceRest })
  // 再生・ドラッグ中（PLOT_NO_REFINE）は作らない。回す前の形は表示範囲より広く細かく作るので、再生中の軽い計算の 8 倍ほどかかり、
  // 回し始めの 1 コマがカクッと止まる。回し始めは今までどおり軽く作り直し、止まったとき（細かく作る依頼）に作っておけば、
  // 次に回すときは Worker が覚えた形を回すだけで描ける（細かさが違っても、再生中なら使い回す）
  const moving = (req.flags & PLOT_NO_REFINE) !== 0
  // 回転が 0 に戻ったときも同じ（回す前の形は回転によらないので、覚えている形を使い続ける）
  if (lastInputs.get(req.itemId) === inputs && !moving) req.flags |= PLOT_LOCAL
  lastInputs.set(req.itemId, inputs)
}

async function planned(req: PlotRequest): Promise<PlotResponse> {
  markRotationOnly(req)
  const { itemId } = req
  const owner = itemId % WORKERS
  latestOf.set(itemId, req.requestId)
  if (WORKERS >= 2 && req.flat && req.flow) {
    const res = await stripPlot(req, owner)
    if (res) return res
    // 流れの絵を作らない式だった・途中で失敗した: ふつうに計算する
  }
  const cost = fieldCost.get(itemId)
  const split = WORKERS >= 2 && !req.flat && cost?.source === req.source && cost.ms >= SPLIT_EVAL_MS
  if (split) {
    const t0 = performance.now()
    const res = await splitPlot(req, owner)
    if (res) {
      if (res.ok) res.ms = performance.now() - t0 // 待った時間（細かさの見積もりに使う）
      return res
    }
    // 分けられない式だった・途中で失敗した: ふつうに計算する
    fieldCost.delete(itemId)
  }
  const res = await send<PlotResponse>(owner, req)
  // 2D の断面や再射影の時間は 3D の格子計算の見積もりを上書きしない。
  if (res.ok && latestOf.get(itemId) === req.requestId && !req.flat && !res.reprojected) {
    if (res.cost === 'volume') fieldCost.set(itemId, { source: req.source, ms: res.timing.eval })
    else fieldCost.delete(itemId)
  }
  return res
}

/** F の計算を分けて計算する。分けられなければ null */
async function splitPlot(req: PlotRequest, owner: number): Promise<PlotResponse | null> {
  const stage = (field: NonNullable<PlotRequest['field']>, w: number) =>
    send<FieldStageResponse>(w, { ...req, requestId: nextId++, field })
  const superseded = (): PlotResponse => ({ requestId: req.requestId, ok: false, error: '新しい依頼があるので中止しました' })
  const plan = await stage({ mode: 'plan' }, owner)
  if (latestOf.get(req.itemId) !== req.requestId) return superseded()
  if (!plan.ok || plan.chunks < 2) return null
  // かたまりを Worker の数で等分する（担当の Worker も手伝う）
  const c = plan.chunks
  const parts = Array.from({ length: Math.min(WORKERS, c) }, (_, k) => {
    const from = Math.floor((c * k) / Math.min(WORKERS, c))
    const to = Math.floor((c * (k + 1)) / Math.min(WORKERS, c))
    return stage({ mode: 'chunks', from, to }, (owner + k) % WORKERS)
  })
  const got = await Promise.all(parts)
  if (latestOf.get(req.itemId) !== req.requestId) return superseded()
  if (got.some((g) => !g.ok || !g.values)) return null
  const vals = got.map((g) => (g.ok && g.values) || new Float32Array())
  const values = new Float32Array(vals.reduce((n, v) => n + v.length, 0))
  let at = 0
  for (const v of vals) {
    values.set(v, at)
    at += v.length
  }
  const evalMs = got.reduce((t, g) => t + (g.ok ? g.ms : 0), 0)
  const res = await send<PlotResponse>(owner, { ...req, field: { mode: 'given', values } })
  if (res.ok) {
    if (latestOf.get(req.itemId) === req.requestId) fieldCost.set(req.itemId, { source: req.source, ms: evalMs })
    res.timing = { ...res.timing, eval: res.timing.eval + evalMs }
  }
  return res
}

// ---- 流れの絵（吸引域・FTLE・LIC）の画像を、横の帯に分けて空いている Worker で計算する（文書 4 の B8） ----
// 担当の Worker に計画を頼み（吸引域なら行き先を探す 1 段目）、画像を横の帯に切って、空いている Worker に 1 帯ずつ配る
// （終わった Worker が次の帯を取る。ほかの式の依頼を抱えている Worker には配らないので、ほかの式は長く待たされない。帯は小さく切る）。
// 全部の帯がそろったら、行の順につないで、担当の Worker に画像の仕上げを頼む。
// 新しい依頼が来たら、残りの帯は配らず、届いた帯も使わない（依頼の番号で見分ける）。
// 帯の答えは画素の位置と計画だけで決まる（計算エンジンが帯の上下を重ねて求め、重ねた行は捨てる）ので、分けない答えと全部の画素で同じ。
// 動かしている間（PLOT_NO_REFINE）は、同じ式の前の計画を渡す（吸引域の収束先を今の式の平衡点へ直して使い回し、1 段目を飛ばす）

/** 式ごとの、流れの絵の前の計画と、それを作った依頼の入力（スライダーの値を除く） */
const lastPlan = new Map<number, { key: string; plan: Float64Array }>()

/** 前の計画を使い回してよい依頼か（スライダーの値と、画面の大きさ・細かさ以外が同じ）を見る鍵 */
function stripKey(req: PlotRequest): string {
  const { source, domain, ranges, stacks, space, coord, definitions, odeInit, odeStart, flow, flat } = req
  return JSON.stringify({ source, domain, ranges, stacks, space, coord, definitions, odeInit, odeStart, flat, flow: flow && { ...flow, px: null } })
}

/**
 * 帯の行の数: 1 つの Worker に 3 帯ほど（画素が 6 万より少ない画像は 1 帯）になるように。8〜64 行で、4 の倍数（吸引域は 4 → 2 → 1 の間隔で
 * 画素を求めるので、帯の境を 4 の倍数の行にすると、上下に重ねて求める画素が少ない）。
 * 帯ごとに 3〜4 ms の手間（式の読み直し・受け渡し）があるので、動かしている間の小さい画像（56 × 50 画素など）は、配る回数を 1 回にする
 */
function stripRows(w: number, h: number): number {
  const perWorker = w * h >= 60_000 ? 3 : 1
  const target = Math.ceil(h / (perWorker * WORKERS))
  return Math.min(64, Math.max(8, Math.ceil(target / 4) * 4))
}

/** Worker ごとの、返事を待っている依頼の数 */
function pendingCounts(): number[] {
  const load = new Array(WORKERS).fill(0)
  for (const p of pending.values()) load[p.worker]++
  return load
}

/**
 * n 個の仕事を、空いている（返事を待っている依頼の無い）Worker に 1 つずつ配る（終わった Worker が次を取る）。
 * 全部の Worker がほかの依頼で忙しく、配った仕事も無ければ、待っている依頼のいちばん少ない Worker に 1 つ積む（止まらないように）。
 * 全部が成功したら true。どれかが失敗した・古い依頼になったら、残りは配らずに false
 */
function dispatch(n: number, stale: () => boolean, run: (k: number, worker: number) => Promise<boolean>): Promise<boolean> {
  return new Promise((resolve) => {
    let next = 0
    let running = 0
    let done = false
    const finish = (ok: boolean) => {
      if (done) return
      done = true
      freed.delete(pump)
      resolve(ok)
    }
    const start = (k: number, worker: number) => {
      running++
      void run(k, worker).then((ok) => {
        running--
        if (ok) pump()
        else finish(false)
      })
    }
    function pump() {
      if (done) return
      if (stale()) return finish(false)
      if (next >= n) {
        if (running === 0) finish(true)
        return
      }
      const load = pendingCounts()
      for (let w = 0; w < WORKERS && next < n; w++) {
        if (load[w] > 0) continue
        start(next++, w)
        load[w]++
      }
      if (running === 0 && next < n) start(next++, load.indexOf(Math.min(...load)))
    }
    freed.add(pump)
    pump()
  })
}

/**
 * 計画を作るときに渡す前の計画: 動かしている間は同じ鍵の前の計画（吸引域の収束先を直して使い回す。B8 の 3）。
 * 3 つの状態の断面の吸引域（計画の 6 つ目が 3。SL9）は止まっているときも渡す（計算エンジンが右辺の指紋を比べ、式・パラメータ・設定の箱が
 * 同じなら行き先をそのまま使う。断面の位置・画面の範囲によらない）
 */
function planToReuse(req: PlotRequest, key: string, last: { key: string; plan: Float64Array } | undefined): Float64Array | null {
  if (!last) return null
  if ((req.flags & PLOT_NO_REFINE) !== 0 && last.key === key) return last.plan
  return last.plan[0] === 3 && last.plan[5] === 3 ? last.plan : null
}

/**
 * 断面の積み重ね（文書 10 の SL9）の断面を頼む。依頼 req（flowStackRequest で作ったもの）の計画を担当の Worker に 1 回だけ頼み、
 * 計画の 5 つ目（断面の縦の座標）を positions の値に書き換えた断面を、空いている Worker に配る（dispatch）。
 * stale() が真になったら残りは配らずに失敗にする。3 次元の断面でない（計画の画像に断面の位置が無い）なら失敗。
 * 返すのは断面ごとの画素の値（1 画素 2 つ。positions の順）と画像の大きさ。式ごとの最新の番号・前の計画の記録には触らない
 */
export async function requestFlowStack(
  req: PlotRequest,
  positions: number[],
  stale: () => boolean,
): Promise<{ ok: true; w: number; h: number; slices: Float32Array[]; ms: number } | { ok: false; error: string }> {
  const t0 = performance.now()
  const owner = req.itemId % WORKERS
  const last = lastPlan.get(req.itemId)
  const prev = last && last.plan[0] === 3 && last.plan[5] === 3 ? last.plan : null
  const planned = await send<StripStageResponse>(owner, { ...req, requestId: nextId++, strip: { mode: 'plan', prev } })
  if (stale()) return { ok: false, error: '新しい依頼があるので中止しました' }
  if (!planned.ok) return { ok: false, error: planned.error }
  const plan = planned.out
  if (plan.length < 6) return { ok: false, error: '流れの絵の計画が無い' }
  const [, w, h] = plan
  const slices: Float32Array[] = new Array(positions.length)
  let error = ''
  const ok = await dispatch(positions.length, stale, async (k, worker) => {
    const one = plan.slice()
    one[4] = positions[k]
    const r = await send<StripStageResponse>(worker, { ...req, requestId: nextId++, strip: { mode: 'slice', plan: one } })
    if (!r.ok || r.out.length !== w * h * 2) {
      error = r.ok ? '断面の画像の大きさが合わない' : r.error
      return false
    }
    slices[k] = Float32Array.from(r.out)
    return true
  })
  if (!ok) return { ok: false, error: error || '新しい依頼があるので中止しました' }
  return { ok: true, w, h, slices, ms: performance.now() - t0 }
}

/** 流れの絵を帯に分けて計算する。流れの絵を作らない式・途中で失敗したら null（ふつうに計算する） */
async function stripPlot(req: PlotRequest, owner: number): Promise<PlotResponse | null> {
  const t0 = performance.now()
  const key = stripKey(req)
  const last = lastPlan.get(req.itemId)
  const prev = planToReuse(req, key, last)
  const stale = () => latestOf.get(req.itemId) !== req.requestId
  const superseded = (): PlotResponse => ({ requestId: req.requestId, ok: false, error: '新しい依頼があるので中止しました' })
  const planned = await send<StripStageResponse>(owner, { ...req, requestId: nextId++, strip: { mode: 'plan', prev } })
  if (stale()) return superseded()
  if (!planned.ok || planned.out.length < 4) return null
  const plan = planned.out
  const [, w, h, width] = plan
  const rows = stripRows(w, h)
  const n = Math.ceil(h / rows)
  const parts: Float64Array[] = new Array(n)
  const ok = await dispatch(n, stale, async (k, worker) => {
    const from = k * rows
    const to = Math.min(h, from + rows)
    const r = await send<StripStageResponse>(worker, { ...req, requestId: nextId++, strip: { mode: 'rows', from, to, plan } })
    if (!r.ok || r.out.length !== w * (to - from) * width) return false
    parts[k] = r.out
    return true
  })
  if (stale()) return superseded()
  if (!ok) return null
  const all = new Float64Array(parts.reduce((m, p) => m + p.length, 0))
  let at = 0
  for (const p of parts) {
    all.set(p, at)
    at += p.length
  }
  const before = performance.now() - t0
  const res = await send<PlotResponse>(owner, { ...req, strip: { mode: 'given', plan, parts: all } })
  if (res.ok) {
    if (!stale()) lastPlan.set(req.itemId, { key, plan })
    res.ms = performance.now() - t0 // 待った時間（細かさの見積もりに使う）
    // 計算の内訳には、計画と帯を待った時間も入れる（⚙ の内訳・?bench=1&set=flow の往復が、分けない計算と比べられるように）
    res.timing = { ...res.timing, eval: res.timing.eval + before, total: res.timing.total + before }
  }
  return res
}

/**
 * 切り口の位置だけが変わったときに、陰関数・範囲で重ねた立体の切り口のふただけを作り直す。
 * その式をまだ計算していなければ null が返る
 */
/** 座標系の格子（計画 S39）を頼む。どの式の担当でもないので、1 つ目の Worker に頼む */
/** 座標面のゆがみの種類と隅の図の面を頼む（文書 10 の SL13）。いつも最初の Worker に頼む（座標系の格子と同じ） */
export function requestSurfaceShape(req: Omit<SurfaceShapeRequest, 'type' | 'requestId'>): Promise<SurfaceShapeResponse> {
  const requestId = nextId++
  const full: SurfaceShapeRequest = { ...req, type: 'surface', requestId }
  return new Promise((resolve) => {
    pending.set(requestId, { resolve, worker: 0, request: full })
    workers[0].postMessage(full)
  })
}

export function requestCoordGrid(req: Omit<CoordGridRequest, 'type' | 'requestId'>): Promise<CoordGridResponse> {
  const requestId = nextId++
  const full: CoordGridRequest = { ...req, type: 'grid', requestId }
  return new Promise((resolve) => {
    pending.set(requestId, { resolve, worker: 0, request: full })
    workers[0].postMessage(full)
  })
}

export function requestCap(itemId: number, cut: CutRequest, resolution: number): Promise<CapResponse> {
  const requestId = nextId++
  const req: CapRequest = { type: 'cap', requestId, itemId, cut: cut && { ...cut }, resolution }
  return new Promise((resolve) => {
    pending.set(requestId, { resolve, worker: itemId % WORKERS, request: req })
    workers[itemId % WORKERS].postMessage(req)
  })
}
