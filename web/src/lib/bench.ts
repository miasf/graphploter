// ベンチマーク（?bench=1 で開いたときだけ動く。計画 S0 の 5・6）。
//
// 式の一覧（core/tests/bench.rs と同じ式）を順に描き、式ごとに次を測る:
// - 計算の内訳（計算担当の中の eval / mesh / lod / copy / total と、受け渡し・描画側への登録）
// - カメラを 1 周 frames コマで回したときのコマの時間。描き方は (そのままの版 / 粗い版) × (画素密度: 基準 / 1 / 0.5) の 6 通り
// - 同じ視点で「止まった状態の絵」と比べた D（色の差が 24/255 を超える画素の割合）
// - 回転の再生のある式（4 次元）は、再生中の「射影し直しの往復」（計算担当 → 画面 → 登録）の時間（S14 をやるかの判断用）
//
// 結果は画面の <pre> と console.log(JSON) に出す。
// URL の引数: frames（1 周のコマ数。既定 240）、only（式の名前にこの文字を含むものだけ。霧のサンプルは only=霧、
// 同じ不等式の境目の面は only=境目の面 で選んだときだけ）、
// play（再生を測る秒数。既定 4）、fogstep=0（霧を今までの決まった歩幅で。Q7 の前後を比べる用）

import type { Viewer } from './Viewer'
import type { Sample, SampleItem } from './samples'
import type { Stage } from './motionQuality'
import { breakdownListeners, lastBreakdown, type PlotBreakdown } from './timings'
import { DEFAULT_HIDDEN } from './types'
import { FOG_STEP_MARGIN, fogNormalsOn, fogStepMargin } from './volumeMaterial'
import { view2dRecompute } from './flatView'

/** 測る式 1 つ分 */
export type BenchCase = {
  label: string
  items: SampleItem[]
  /** 次元 */
  dims: number
  /** 表示範囲（−half 〜 half） */
  half: number
  /** 陽関数・媒介変数の細かさ */
  res?: number
  /** 陰関数の細かさ */
  ires?: number
  /** 回転角（度）。座標の組の番号 → 角度 */
  rotation?: Record<number, number>
  /** 4 次元の遠近感（0〜100） */
  perspective?: number
  /** 再生中の往復を測る回転（座標の組の番号） */
  play?: number
}

/** 画面側（App.svelte）が用意する操作 */
export type BenchHost = {
  viewer: Viewer
  /** 今の式を全部消して、この式を描き、計算が全部終わるまで待つ */
  load(c: BenchCase): Promise<void>
  /** 回転 k を再生する（null で止める） */
  play(k: number | null): void
  /** 計算が全部終わるまで待つ */
  idle(): Promise<void>
}

// 4 次元の回転の組の番号（params.ts の pairs と同じ並び: (0,1), (0,2), (0,3), (1,2), …）
const XW = 2
const YZ = 3

const TWO_PI: [string, string] = ['0', '2\\pi']
const cube4: SampleItem = {
  latex: '\\left(t_1,t_2,t_3,t_4\\right)',
  options: {
    opacity: 0.3,
    solidSeen: true,
    grid: { enabled: true, x: 1, y: 1, z: 0, u: 1, v: 1, w: 1, width: 1.5 },
    ranges: Object.fromEntries([1, 2, 3, 4].map((k) => [`t${k}`, ['-1', '1'] as [string, string]])),
  },
}

const explicit = (label: string, latex: string): BenchCase => ({ label, items: [{ latex }], dims: 3, half: 5, res: 150 })
const implicit = (label: string, latex: string, ires = 80, half = 5): BenchCase => ({
  label: `${label}（${ires}）`,
  items: [{ latex }],
  dims: 3,
  half,
  ires,
})
const GYROID = '\\sin x\\cos y+\\sin y\\cos z+\\sin z\\cos x=0'
/** 不等式の領域の霧（⚙ の描き方「霧」。docs/plan-performance.md の Q7）。名前は「霧 」で始める（?bench=1&only=霧） */
const fog = (label: string, latex: string, ires = 80): BenchCase => ({
  label: `霧 ${label}（${ires}）`,
  items: [{ latex, options: { hidden: { ...DEFAULT_HIDDEN, mode: 'fog' }, opacity: 1 } }],
  dims: 3,
  half: 5,
  ires,
})
/** 霧の 4 つのサンプル（Q7 の比べ。?bench=1&set=fog と、コマの時間の ?bench=1&only=霧） */
export const FOG_CASES: BenchCase[] = [
  fog('球 x^2+y^2+z^2<4', 'x^2+y^2+z^2<4'),
  fog('トーラスの内側', '\\left(\\sqrt{x^2+y^2}-3\\right)^2+z^2<1'),
  fog('円柱 3 本の共通部分', 'x^2+y^2<9,y^2+z^2<9,z^2+x^2<9'),
  fog('薄い殻 3.9<x^2+y^2+z^2<4', '3.9<x^2+y^2+z^2<4'),
]
/** 同じ 4 つの不等式を標準の描き方（境目の面とふた）で。霧と比べる用（?bench=1&only=境目の面） */
export const REGION_CASES: BenchCase[] = FOG_CASES.map((c) => ({
  ...c,
  label: c.label.replace(/^霧 /, '境目の面 '),
  items: c.items.map((it) => ({ latex: it.latex })),
}))
const torus4 = (res: number): BenchCase => ({
  label: `4 次元のトーラス（${res}）`,
  items: [{ latex: '\\left(\\cos u,\\sin u,\\cos v,\\sin v\\right)', options: { opacity: 0.6, ranges: { u: TWO_PI, v: TWO_PI } } }],
  dims: 4,
  half: 1.5,
  res,
  rotation: { [YZ]: 20 },
  perspective: 40,
  play: XW,
})

/** 測る式の一覧（core/tests/bench.rs の bench_report と同じ式） */
export const BENCH_CASES: BenchCase[] = [
  explicit('z = sin(x) cos(y)', 'z=\\sin x\\cos y'),
  explicit('z = x^2 - y^2', 'z=x^2-y^2'),
  explicit('z = 1/(x^2+y^2)', 'z=\\frac{1}{x^2+y^2}'),
  explicit('z = tan(x) y', 'z=\\tan\\left(x\\right)y'),
  explicit('z = floor(x) + floor(y)', 'z=\\lfloor x\\rfloor+\\lfloor y\\rfloor'),
  explicit('z = abs(gamma(x + i y))', 'z=\\left|\\Gamma\\left(x+iy\\right)\\right|'),
  explicit('z = abs(zeta(x + i y))', 'z=\\left|\\zeta\\left(x+iy\\right)\\right|'),
  explicit('z = sqrt(4 - x^2 - y^2)', 'z=\\sqrt{4-x^2-y^2}'),
  implicit('球 4', 'x^2+y^2+z^2=4'),
  implicit('球 4.01', 'x^2+y^2+z^2=4.01'),
  implicit('球 4.01', 'x^2+y^2+z^2=4.01', 200),
  implicit('ジャイロイド', GYROID),
  implicit('ジャイロイド', GYROID, 200),
  implicit('z (x^2+y^2) = 1', 'z\\left(x^2+y^2\\right)=1'),
  implicit('abs(gamma(x + i y)) = z', '\\left|\\Gamma\\left(x+iy\\right)\\right|=z'),
  implicit('tan(x) = z', '\\tan x=z'),
  implicit('細いトーラス 0.04', '\\left(\\sqrt{x^2+y^2}-3\\right)^2+z^2=0.04', 200),
  implicit('細いトーラス 0.0025', '\\left(\\sqrt{x^2+y^2}-3\\right)^2+z^2=0.0025'),
  ...[0.1, 0.2, 0.3].map((r) =>
    implicit(`小さい球 ${r}`, `\\left(x-0.12\\right)^2+\\left(y-0.12\\right)^2+\\left(z-0.12\\right)^2=${(r * r).toFixed(2)}`, 80, 10),
  ),
  torus4(150),
  torus4(300),
  {
    label: '媒介変数の立体 (u cos v, u sin v, t)（150）',
    items: [{ latex: '\\left(u\\cos v,u\\sin v,t\\right)', options: { opacity: 0.6, ranges: { u: ['0', '2'], v: TWO_PI, t: ['0', '2'] } } }],
    dims: 3,
    half: 3,
    res: 150,
  },
  {
    label: '多変数 4 次元の立方体の面 k=4（150）',
    items: [cube4],
    dims: 4,
    half: 2.5,
    res: 150,
    rotation: { [XW]: 20, [YZ]: 20 },
    perspective: 40,
    play: XW,
  },
]

type FrameStats = ReturnType<Viewer['frameStats']>

/** 1 つの描き方で回したときの結果 */
type StageResult = { name: string } & FrameStats & { D: number | null; Dmax: number | null }

/** 回転の再生中の、射影し直しの往復の時間（ms） */
type PlayResult = {
  /** 届いた返事の数 */
  replies: number
  /** そのうち、点を使い回して射影だけし直したもの / 回転だけで形はそのまま（陰関数）のもの */
  reprojected: number
  transformOnly: number
  /** 往復（計算担当の total + 受け渡し + 登録）の中央値・95% 点 */
  roundMedian: number | null
  roundP95: number | null
  /** 計算担当の中（total）・受け渡し・登録それぞれの中央値 */
  totalMedian: number | null
  transferMedian: number | null
  setPlotMedian: number | null
  /** 1 秒あたりの返事の数 */
  perSecond: number
  /** 再生中のコマの時間 */
  frames: FrameStats
  triangles: number
}

type CaseResult = {
  label: string
  /** 止まった状態で最後に描いた計算の内訳（式ごと） */
  breakdown: (PlotBreakdown & { sumRatio: number })[]
  stages: StageResult[]
  play: PlayResult | null
}

const frame = () => new Promise<number>((r) => requestAnimationFrame(r))
const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms))
const quantile = (xs: number[], p: number) => {
  if (xs.length === 0) return null
  const s = [...xs].sort((a, b) => a - b)
  return s[Math.min(s.length - 1, Math.floor(p * s.length))]
}

/** 2 枚の絵で、色の差（RGB のどれか）が 24/255 を超える画素の割合 */
function pictureDiff(a: Uint8ClampedArray, b: Uint8ClampedArray): number {
  let n = 0
  const total = a.length / 4
  for (let k = 0; k < a.length; k += 4) {
    if (Math.abs(a[k] - b[k]) > 24 || Math.abs(a[k + 1] - b[k + 1]) > 24 || Math.abs(a[k + 2] - b[k + 2]) > 24) n++
  }
  return n / total
}

/** 6 通りの描き方。null は「そのままの版・基準の画素密度」 */
function stages(base: number): { name: string; stage: Stage }[] {
  const list: { name: string; stage: Stage }[] = []
  for (const lod of [false, true]) {
    for (const [rname, ratio] of [
      [`基準 ${base}`, base],
      ['1', 1],
      ['0.5', 0.5],
    ] as const) {
      list.push({ name: `${lod ? '粗い版' : 'そのまま'}・${rname}`, stage: { lod, ratio, ray: true } })
    }
  }
  return list
}

async function measureStage(viewer: Viewer, stage: Stage | null, frames: number): Promise<FrameStats> {
  // 描き方を変えた直後の数コマ（画素密度を変えたときの作り直し）は数えない
  viewer.benchMeasure(stage)
  for (let k = 0; k < 6; k++) {
    viewer.benchOrbitTo((2 * Math.PI * k) / frames)
    await frame()
  }
  viewer.benchMeasure(stage)
  for (let k = 0; k <= frames; k++) {
    viewer.benchOrbitTo((2 * Math.PI * k) / frames)
    await frame()
  }
  return viewer.frameStats()
}

/** 4 つの向きで、止まった状態の絵と、動かしている間の絵の差を測る */
function measureDiff(viewer: Viewer, stage: Stage, w: number, h: number): { D: number; Dmax: number } {
  const ds: number[] = []
  for (const a of [0.3, 1.9, 3.4, 5.0]) {
    viewer.benchOrbitTo(a)
    const still = viewer.benchCapture(null, w, h)
    const moving = viewer.benchCapture(stage, w, h)
    ds.push(pictureDiff(still, moving))
  }
  return { D: ds.reduce((x, y) => x + y, 0) / ds.length, Dmax: Math.max(...ds) }
}

async function measurePlay(host: BenchHost, k: number, seconds: number): Promise<PlayResult> {
  const got: PlotBreakdown[] = []
  const listen = (_: number, b: PlotBreakdown) => got.push(b)
  host.play(k)
  // 再生を始めた直後（細かさの見積もり・作り直し）は数えない
  await sleep(800)
  breakdownListeners.add(listen)
  host.viewer.benchMeasure(null)
  const t0 = performance.now()
  await sleep(seconds * 1000)
  const elapsed = (performance.now() - t0) / 1000
  breakdownListeners.delete(listen)
  const frames = host.viewer.frameStats()
  host.play(null)
  host.viewer.benchEnd()
  await host.idle()
  const med = (f: (b: PlotBreakdown) => number) => quantile(got.map(f), 0.5)
  const round = got.map((b) => b.total + b.transfer + b.setPlot)
  return {
    replies: got.length,
    reprojected: got.filter((b) => b.reprojected).length,
    transformOnly: got.filter((b) => b.transformOnly).length,
    roundMedian: quantile(round, 0.5),
    roundP95: quantile(round, 0.95),
    totalMedian: med((b) => b.total),
    transferMedian: med((b) => b.transfer),
    setPlotMedian: med((b) => b.setPlot),
    perSecond: got.length / elapsed,
    frames,
    triangles: got.length ? Math.max(...got.map((b) => b.triangles)) : 0,
  }
}

const f1 = (v: number | null) => (v === null ? '—' : v.toFixed(1))
const f2 = (v: number | null) => (v === null ? '—' : v.toFixed(2))
const pct = (v: number | null) => (v === null ? '—' : `${(v * 100).toFixed(2)}%`)

/** 結果を表（Markdown）にする */
export function formatResults(results: CaseResult[], env: Record<string, unknown>): string {
  const out: string[] = []
  out.push(`# ベンチマーク（?bench=1）`, '', '```', JSON.stringify(env), '```', '')
  out.push('## 計算の内訳（止まった状態の最後の計算。ms）', '')
  out.push('| 式 | 種類 | eval | mesh | lod | copy | total | (合計)/total | 受け渡し | 登録 | 三角形 |')
  out.push('|---|---|---|---|---|---|---|---|---|---|---|')
  for (const r of results) {
    for (const b of r.breakdown) {
      out.push(
        `| ${r.label} | ${b.kind} | ${f2(b.eval)} | ${f2(b.mesh)} | ${f2(b.lod)} | ${f2(b.copy)} | ${f2(b.total)} | ${b.sumRatio.toFixed(3)} | ${f2(b.transfer)} | ${f2(b.setPlot)} | ${b.triangles.toLocaleString()} |`,
      )
    }
  }
  out.push('', '## 視点を回している間のコマの時間（ms）と、止まった状態の絵との差 D', '')
  out.push('間隔は requestAnimationFrame の間隔（画面の更新間隔で刻まれる）、render は render の呼び出し、GPU は GPU の時間（測れなければ —）', '')
  out.push('| 式 | 描き方 | 間隔 中央値 | 間隔 95% | render 中央値 | render 95% | GPU 中央値 | GPU 95% | 三角形 | D 平均 | D 最大 |')
  out.push('|---|---|---|---|---|---|---|---|---|---|---|')
  for (const r of results) {
    for (const s of r.stages) {
      out.push(
        `| ${r.label} | ${s.name}${s.lod ? '' : s.name.startsWith('粗い版') ? '（粗い版なし）' : ''} | ${f1(s.median)} | ${f1(s.p95)} | ${f2(s.cpuMedian)} | ${f2(s.cpuP95)} | ${f2(s.gpuMedian)} | ${f2(s.gpuP95)} | ${s.triangles.toLocaleString()} | ${pct(s.D)} | ${pct(s.Dmax)} |`,
      )
    }
  }
  const plays = results.filter((r) => r.play)
  if (plays.length) {
    out.push('', '## 回転の再生中の、射影し直しの往復（ms。S14 をやるかの判断用）', '')
    out.push('往復 = 計算担当の total + 受け渡し + 登録（viewer.setPlot）', '')
    out.push('| 式 | 返事 | 使い回し / 向きだけ | 返事/秒 | 往復 中央値 | 往復 95% | total | 受け渡し | 登録 | コマ間隔 中央値 | コマ間隔 95% | 三角形 |')
    out.push('|---|---|---|---|---|---|---|---|---|---|---|---|')
    for (const r of plays) {
      const p = r.play!
      out.push(
        `| ${r.label} | ${p.replies} | ${p.reprojected} / ${p.transformOnly} | ${p.perSecond.toFixed(1)} | ${f1(p.roundMedian)} | ${f1(p.roundP95)} | ${f1(p.totalMedian)} | ${f1(p.transferMedian)} | ${f1(p.setPlotMedian)} | ${f1(p.frames.median)} | ${f1(p.frames.p95)} | ${p.triangles.toLocaleString()} |`,
      )
    }
  }
  return out.join('\n')
}

/** ベンチマークを回す。進み具合と結果は show に渡す */
export async function runBench(host: BenchHost, show: (text: string) => void): Promise<CaseResult[]> {
  const q = new URLSearchParams(location.search)
  const frames = Math.max(30, Number(q.get('frames')) || 240)
  const only = q.get('only')
  const playSeconds = Math.max(1, Number(q.get('play')) || 4)
  // 霧のサンプル（FOG_CASES・REGION_CASES）は、only で選んだときだけ測る（全部を回すときの一覧は core/tests/bench.rs と同じまま）
  const cases = only ? [...BENCH_CASES, ...FOG_CASES, ...REGION_CASES].filter((c) => c.label.includes(only)) : BENCH_CASES
  const viewer = host.viewer
  const env = {
    userAgent: navigator.userAgent,
    devicePixelRatio: window.devicePixelRatio,
    baseRatio: viewer.baseRatio,
    width: window.innerWidth,
    height: window.innerHeight,
    frames,
    playSeconds,
  }
  const results: CaseResult[] = []
  const w = Math.max(1, Math.floor(window.innerWidth / 2))
  const h = Math.max(1, Math.floor(window.innerHeight / 2))
  for (const [n, c] of cases.entries()) {
    show(`${n + 1} / ${cases.length}: ${c.label} を計算中…\n\n${formatResults(results, env)}`)
    await host.load(c)
    const breakdown = [...lastBreakdown.values()].map((b) => ({ ...b, sumRatio: (b.eval + b.mesh + b.lod + b.copy) / b.total }))
    const res: CaseResult = { label: c.label, breakdown, stages: [], play: null }
    for (const { name, stage } of stages(viewer.baseRatio)) {
      show(`${n + 1} / ${cases.length}: ${c.label}・${name} を測定中…\n\n${formatResults(results, env)}`)
      const stats = await measureStage(viewer, stage, frames)
      const d = measureDiff(viewer, stage, w, h)
      res.stages.push({ name, ...stats, ...d })
      viewer.benchEnd()
      await frame()
    }
    if (c.play !== undefined) {
      show(`${n + 1} / ${cases.length}: ${c.label}・回転の再生を測定中…\n\n${formatResults(results, env)}`)
      res.play = await measurePlay(host, c.play, playSeconds)
    }
    results.push(res)
  }
  const text = formatResults(results, env)
  show(`終わりました（${cases.length} 個の式）\n\n${text}`)
  console.log(JSON.stringify({ env, results }))
  ;(globalThis as { __benchResults?: unknown }).__benchResults = { env, results, text }
  return results
}

// ---- サンプルを全部、実際の画面で順に描いて測る（?bench=1&set=samples） ----
//
// 機能ごとのサンプル（lib/samples.ts。表示の仕方・再生・座標系・積分の図などの設定を含む）を 1 つずつ、
// ふつうに「サンプルを追加」したときと同じ道で描き、次を測る:
// - 追加してから、計算の返事が全部届くまでの時間と、計算担当の total の合計・最大、画面側の登録（setPlot）の最大
// - その間の、画面のスレッドの長いタスク（50 ms を超える処理。画面が固まる時間）の合計・最大
// - 視点を 1 周回したときのコマの時間（render の呼び出し・GPU）
// - 再生する例（パラメータ・回転・座標系の移行）は、再生中の返事の数・往復・コマの間隔と長いタスク
// - 式の誤り（行ごとの error）
//
// &motion=0（速い型。区切りの一巡で、誤り・console・落ち着くまでの時間だけを見るとき）: 視点を 1 周回す測り・動いている間の質（Q10）の絵の比べ・
// カーソルの応答（Q4）を飛ばす。落ち着くまで・再生・GPU の層の組み立てを待つのは同じ（誤りと console はそこで出る）。
// 表の「回す」の列と Q10・Q4 の表は空（—）になる。既定（motion を付けない）は今までと同じ。
// サンプルごとの時間の内訳（phases）は、どちらの型でも結果の JSON と表の下の 1 行に出す


/** サンプルを測るために画面側が用意する操作 */
export type SweepHost = {
  viewer: Viewer
  /** 今の式を全部消して、このサンプルを追加する（再生する例は再生も始まる） */
  load(s: Sample): Promise<void>
  /** 計算が全部終わるまで待つ */
  idle(): Promise<void>
  /** 再生を全部止める */
  stopAll(): void
  /** 再生中か（パラメータ・回転・断面・座標系の移行のどれか） */
  animating(): boolean
  /** 今の行の誤り（行の式 → 説明） */
  errors(): { latex: string; error: string }[]
}

type SweepResult = {
  group: string
  label: string
  /** 追加してから最後の返事が届くまで（ms） */
  settle: number
  replies: number
  totalSum: number
  totalMax: number
  setPlotMax: number
  triangles: number
  longSum: number
  longMax: number
  orbit: FrameStats | null
  play: { replies: number; perSecond: number; roundMedian: number | null; roundP95: number | null; frames: FrameStats; longSum: number; longMax: number } | null
  errors: { latex: string; error: string }[]
  /** サンプルの式（LaTeX。O4・Q3 の見分け用） */
  latex: string[]
  /** 2D 表示か */
  flat: boolean
  /** 動いている間の質（Q10）。scene は回す前の場面（設定・段階の数・光線の層・脱出時間の図の数） */
  motion: { mode: string; stages: number; rays: number; fractals: number; pic: MotionPicture | null }
  /** カーソルの応答（Q4。描く所の真ん中で押した所の点を探す時間の中央値 ms・当たったか） */
  pick: { ms: number; hit: boolean } | null
  /** 自動の判定で測った記録（Q3。O2 の probeLog のうち、このサンプルの分。frameMs が見積もり T） */
  probes: { kind: '2d' | '3d'; frameMs: number | null; gpu: boolean; reason: string }[]
  /** 見えている点の印の画面の上の直径の最大（CSS の画素。Viewer.benchDotPx） */
  dotPx?: { flat: number; points: number; sphere: number }
  /** 1 個あたりの時間の内訳（ms）。前の片付け・追加して落ち着くまで（再生する例は 1.5 秒）・再生・GPU の層を待つ・回す・Q10 の絵の比べ・カーソル */
  phases: SweepPhases
}

type SweepPhases = { clear: number; settle: number; play: number; gpu: number; orbit: number; motion: number; pick: number }
const PHASE_NAMES: [keyof SweepPhases, string][] = [
  ['clear', '片付け'],
  ['settle', '追加して落ち着くまで'],
  ['play', '再生'],
  ['gpu', 'GPU の層を待つ'],
  ['orbit', '回す'],
  ['motion', 'Q10 の絵'],
  ['pick', 'カーソル'],
]

/** 時間の内訳の合計（秒）と 1 個あたりの平均（秒）の 1 行 */
function formatPhases(results: SweepResult[]): string {
  if (results.length === 0) return ''
  const all = results.reduce((a, r) => a + Object.values(r.phases).reduce((x, y) => x + y, 0), 0)
  const parts = PHASE_NAMES.map(([k, name]) => {
    const sum = results.reduce((a, r) => a + r.phases[k], 0)
    return `${name} ${(sum / 1000).toFixed(0)} 秒（${(sum / results.length / 1000).toFixed(2)}）`
  })
  return `時間の内訳（合計・括弧は 1 個あたりの秒）: 全部 ${(all / 1000).toFixed(0)} 秒（${(all / results.length / 1000).toFixed(2)}）・${parts.join('・')}`
}

/**
 * 止まったときと、動いている間の最も低い質の絵の差（Q10）。observed は回している間に実際になった最も低い段階、
 * lowest は今の設定で最も低い段階（回している間にそこまで下がらなかったサンプルでも、下がったらどうなるか）。
 * 4 つの向きのうち差が最も大きい向き（angle）の、RGB のどれかの差が 24/255・8/255 を超える画素の割合と、差の平均（0〜255）
 */
type MotionPicture = {
  observed: { level: number; over24: number; over8: number; mean: number; angle: number } | null
  lowest: { level: number; over24: number; over8: number; mean: number; angle: number }
}

/** 2 枚の絵の差: RGB のどれかの差が 24/255・8/255 を超える画素の割合と、差（RGB の最大）の平均 */
function pictureStats(a: Uint8ClampedArray, b: Uint8ClampedArray): { over24: number; over8: number; mean: number } {
  let n24 = 0
  let n8 = 0
  let sum = 0
  const total = a.length / 4
  for (let k = 0; k < a.length; k += 4) {
    const d = Math.max(Math.abs(a[k] - b[k]), Math.abs(a[k + 1] - b[k + 1]), Math.abs(a[k + 2] - b[k + 2]))
    if (d > 24) n24++
    if (d > 8) n8++
    sum += d
  }
  return { over24: n24 / total, over8: n8 / total, mean: sum / total }
}

const MOTION_ANGLES = [0.3, 1.9, 3.4, 5.0]

/**
 * 止まったときの絵と、段階 level（動いている間の描き方）の絵を 4 つの向きで比べ、差の最も大きい向きを返す（Q10）。
 * 2D（flat）は回さずに最初の視点だけ（2D の動きは平行移動・拡大で、縦の軸の周りに回すと裏から見た絵になる）。
 * shot なら、その向きの 2 枚と差を並べた絵（PNG の data URL）も返す
 */
function motionCompare(viewer: Viewer, stage: Stage, level: number, w: number, h: number, shot: string | null, flat: boolean) {
  let best: { level: number; over24: number; over8: number; mean: number; angle: number } | null = null
  let pics: [Uint8ClampedArray, Uint8ClampedArray] | null = null
  for (const a of flat ? [0] : MOTION_ANGLES) {
    viewer.benchOrbitTo(a)
    const still = viewer.benchCapture(null, w, h)
    const moving = viewer.benchCapture(stage, w, h)
    const st = pictureStats(still, moving)
    if (!best || st.over8 > best.over8 || (st.over8 === best.over8 && st.mean > best.mean)) {
      best = { level, ...st, angle: a }
      pics = [still, moving]
    }
  }
  return { stats: best!, image: shot && pics ? sideBySide(pics[0], pics[1], w, h, shot) : null }
}

/**
 * 止まったとき・動いている間・差を並べた PNG（Q10 の docs/visual/motion/）。上の帯に見出し（サンプルの名前と、3 つの絵の名前）、
 * 上の段は全体を半分の大きさで、下の段は差の最も多い所（全体の 1/4 × 1/4）を 2 倍に拡大して（画素をそのまま）並べる。
 * 差の絵は、差（RGB の差の最大）を 4 倍にして赤で、差の無い所は止まったときの絵を薄く
 */
function sideBySide(still: Uint8ClampedArray, moving: Uint8ClampedArray, w: number, h: number, title: string): string {
  const diff = new Uint8ClampedArray(still.length)
  const dv = new Float32Array(w * h)
  for (let k = 0, i = 0; k < still.length; k += 4, i++) {
    const d = Math.max(Math.abs(still[k] - moving[k]), Math.abs(still[k + 1] - moving[k + 1]), Math.abs(still[k + 2] - moving[k + 2]))
    dv[i] = d
    const g = 255 - (255 - (still[k] + still[k + 1] + still[k + 2]) / 3) * 0.25
    const r = Math.min(255, d * 4)
    diff[k] = d > 0 ? 255 : g
    diff[k + 1] = d > 0 ? 255 - r : g
    diff[k + 2] = d > 0 ? 255 - r : g
    diff[k + 3] = 255
  }
  // 差の最も多い窓（w/4 × h/4。8 画素ごとにずらして探す）
  const cw = Math.floor(w / 4)
  const ch = Math.floor(h / 4)
  let crop = { x: Math.floor((w - cw) / 2), y: Math.floor((h - ch) / 2), sum: -1 }
  for (let y = 0; y + ch <= h; y += 8) {
    for (let x = 0; x + cw <= w; x += 8) {
      let sum = 0
      for (let yy = y; yy < y + ch; yy += 2) for (let xx = x; xx < x + cw; xx += 2) sum += dv[yy * w + xx]
      if (sum > crop.sum) crop = { x, y, sum }
    }
  }
  const pics = [still, moving, diff].map((px) => {
    const c = document.createElement('canvas')
    c.width = w
    c.height = h
    c.getContext('2d')!.putImageData(new ImageData(new Uint8ClampedArray(px), w, h), 0, 0)
    return c
  })
  const band = 48
  const [pw, ph] = [Math.round(w / 2), Math.round(h / 2)]
  const c = document.createElement('canvas')
  c.width = 3 * pw
  c.height = band + ph + 2 * ch + 6
  const ctx = c.getContext('2d')!
  ctx.fillStyle = '#ffffff'
  ctx.fillRect(0, 0, c.width, c.height)
  ctx.imageSmoothingEnabled = true
  for (let k = 0; k < 3; k++) ctx.drawImage(pics[k], 0, 0, w, h, k * pw, band, pw, ph)
  ctx.imageSmoothingEnabled = false
  const cx = (pw - 2 * cw) / 2
  for (let k = 0; k < 3; k++) ctx.drawImage(pics[k], crop.x, crop.y, cw, ch, k * pw + cx, band + ph + 6, 2 * cw, 2 * ch)
  // 拡大した所の枠（上の段）
  ctx.strokeStyle = '#ff9900'
  ctx.lineWidth = 2
  for (let k = 0; k < 3; k++) ctx.strokeRect(k * pw + crop.x / 2, band + crop.y / 2, cw / 2, ch / 2)
  ctx.fillStyle = '#222222'
  ctx.textBaseline = 'middle'
  ctx.font = '14px sans-serif'
  ctx.fillText(title.length > 110 ? title.slice(0, 110) + '…' : title, 8, 13)
  const names = ['止まったとき', '動いている間（最も低い質）', '差（RGB の差の最大 × 4 を赤で）']
  for (let k = 0; k < 3; k++) ctx.fillText(names[k], k * pw + 8, 36)
  return c.toDataURL('image/png')
}

/** 画面のスレッドの長いタスク（50 ms を超える処理）を集める */
function longTasks() {
  const list: number[] = []
  let obs: PerformanceObserver | null = null
  try {
    obs = new PerformanceObserver((l) => {
      for (const e of l.getEntries()) list.push(e.duration)
    })
    obs.observe({ type: 'longtask', buffered: false })
  } catch {
    obs = null
  }
  return {
    take() {
      const r = { sum: list.reduce((a, b) => a + b, 0), max: list.length ? Math.max(...list) : 0 }
      list.length = 0
      return r
    },
    stop() {
      obs?.disconnect()
    },
  }
}

/**
 * 流れの絵（吸引域・FTLE・LIC）の計測（?bench=1&set=flow。文書 4 の B8）。サンプルと同じ式に、広い表示範囲の吸引域と、
 * スライダーを動かし続ける二重井戸（再生中の往復 = 動かしている間の 1 回の更新の時間）、FTLE の両向きを足す
 */
export function flowBenchGroups(groups: { title: string; samples: Sample[] }[]): { title: string; samples: Sample[] }[] {
  const all = groups.flatMap((g) => g.samples)
  const find = (head: string) => all.find((s) => s.label.startsWith(head))
  const well = find('吸引域: 二重井戸')
  const ftle = find('FTLE: ダブルジャイア')
  const lic = find('LIC: 減衰のある振り子')
  const wide = (label: string, rhs: string): Sample => ({
    label,
    flat: true,
    view: { dims: 3, half: 10, xy: [-10, 10, -6, 6] },
    items: [{ latex: rhs, options: { color: '#2d70b3', basin: { time: 30 } } }],
  })
  const samples: Sample[] = []
  if (well) samples.push(well, { ...well, label: '吸引域: 二重井戸（c を再生）', play: 'c' })
  samples.push(wide('吸引域: ダフィング x″ = x − x³ − 0.3 x′（[−10, 10] × [−6, 6]、T = 30）', "x'=y,\\ y'=x-x^3-0.3y"))
  samples.push(wide('吸引域: 振り子 x″ = −sin x − 0.5 x′（[−10, 10] × [−6, 6]、T = 30）', "x'=y,\\ y'=-\\sin x-0.5y"))
  if (ftle) {
    samples.push(ftle)
    const both = ftle.items.map((it) => (it.options?.ftle ? { ...it, options: { ...it.options, ftle: { ...it.options.ftle, dir: 'both' as const } } } : it))
    samples.push({ ...ftle, label: 'FTLE: ダブルジャイア（両向き）', items: both })
  }
  if (lic) samples.push(lic)
  return [{ title: '流れの絵', samples }]
}

export function formatSweep(results: SweepResult[]): string {
  const set = new URLSearchParams(location.search).get('set') ?? 'samples'
  const out: string[] = [`# サンプルの計測（?bench=1&set=${set}）`, '']
  out.push('| グループ | サンプル | 落ち着くまで | 返事 | total 合計 | total 最大 | 登録 最大 | 三角形 | 長いタスク 合計 / 最大 | 回す render 中央値 / 95% | 回す GPU 中央値 | 再生 返事/秒 | 再生 往復 中央値 / 95% | 再生 コマ 中央値 / 95% | 再生 長いタスク | 誤り |')
  out.push('|' + '---|'.repeat(16))
  for (const r of results) {
    const p = r.play
    out.push(
      `| ${r.group} | ${r.label} | ${f1(r.settle)} | ${r.replies} | ${f1(r.totalSum)} | ${f1(r.totalMax)} | ${f1(r.setPlotMax)} | ${r.triangles.toLocaleString()} | ${f1(r.longSum)} / ${f1(r.longMax)} | ${f2(r.orbit?.cpuMedian ?? null)} / ${f2(r.orbit?.cpuP95 ?? null)} | ${f2(r.orbit?.gpuMedian ?? null)} | ${p ? p.perSecond.toFixed(1) : '—'} | ${p ? `${f1(p.roundMedian)} / ${f1(p.roundP95)}` : '—'} | ${p ? `${f1(p.frames.median)} / ${f1(p.frames.p95)}` : '—'} | ${p ? `${f1(p.longSum)} / ${f1(p.longMax)}` : '—'} | ${r.errors.map((e) => e.error).join(' / ').slice(0, 80)} |`,
    )
  }
  out.push('', formatPhases(results))
  out.push('', formatMotion(results))
  return out.join('\n')
}

const pc0 = (v: number) => `${(v * 100).toFixed(0)}%`

/**
 * 動いている間の質（Q10）・カーソルの応答（Q4）・自動の判定の見積もり（Q3）の表。
 * 質を下げうるサンプル（光線の層・脱出時間の図・段階が 2 つ以上）だけを並べ、最後に全体の数をまとめる
 */
export function formatMotion(results: SweepResult[]): string {
  const out: string[] = ['## 動いている間の質（Q10）', '']
  const mode = results.find((r) => r.motion.mode)?.motion.mode ?? '—'
  out.push(`設定: ${mode}。段階 0 = 止まっているときと同じ描き方。光線 = 光線の層の回数を下げたコマ、点 = 脱出時間の図の画素の中の点を 4 → 1 にしたコマ、メッシュ = 大きな式の光線の層をメッシュにしたコマ（再生中）`, '')
  out.push('| サンプル | 光線の層 | 脱出時間の図 | 段階の数 | 回す 段階 0 | 回す 光線 / 粗い版 / 画素密度 / 点 | 回す 最も低い段階 | 回す コマ 中央値 / 95% | 再生 段階 0 / 光線 / メッシュ | 最も低い段階の絵の差 8/255 超・24/255 超・平均 | 今の設定で最も低い段階の絵の差 8/255 超・平均 |')
  out.push('|' + '---|'.repeat(11))
  const shown = results.filter((r) => r.motion.stages > 1 || r.motion.fractals > 0 || (r.orbit?.motion.cut ?? 0) > 0)
  for (const r of shown) {
    const m = r.orbit?.motion
    const pm = r.play?.frames.motion
    const o = r.motion.pic?.observed
    const l = r.motion.pic?.lowest
    out.push(
      `| ${r.label} | ${r.motion.rays} | ${r.motion.fractals} | ${r.motion.stages} | ${m ? pc0(m.stage0) : '—'} | ${m ? `${pc0(m.ray)} / ${pc0(m.lod)} / ${pc0(m.ratio)} / ${pc0(m.fractal)}` : '—'} | ${m ? m.maxLevel : '—'} | ${f1(r.orbit?.median ?? null)} / ${f1(r.orbit?.p95 ?? null)} | ${pm ? `${pc0(pm.stage0)} / ${pc0(pm.ray)} / ${pc0(pm.meshSwap)}` : '—'} | ${o ? `${pct(o.over8)}・${pct(o.over24)}・${o.mean.toFixed(2)}` : '—'} | ${l ? `${pct(l.over8)}・${l.mean.toFixed(2)}` : '—'} |`,
    )
  }
  const cut = results.filter((r) => (r.orbit?.motion.cut ?? 0) > 0)
  out.push('', `サンプル ${results.length} 個のうち、質を下げうるもの ${shown.length} 個（光線の層 ${results.filter((r) => r.motion.rays > 0).length}・脱出時間の図 ${results.filter((r) => r.motion.fractals > 0).length}）、回している間に実際に下げたもの ${cut.length} 個（光線 ${results.filter((r) => (r.orbit?.motion.ray ?? 0) > 0).length}）`)
  // Q4: 三角形の数とカーソルの応答
  const byTri = [...results].sort((a, b) => b.triangles - a.triangles).slice(0, 5)
  out.push('', '## 三角形の多いサンプルとカーソルの応答（Q4）', '', '| サンプル | 三角形 | カーソルの応答 ms（真ん中で 5 回の中央値） | 当たった |', '|---|---|---|---|')
  for (const r of byTri) out.push(`| ${r.label} | ${r.triangles.toLocaleString()} | ${r.pick ? r.pick.ms.toFixed(2) : '—'} | ${r.pick ? (r.pick.hit ? 'はい' : 'いいえ') : '—'} |`)
  const slowPick = [...results].filter((r) => r.pick).sort((a, b) => b.pick!.ms - a.pick!.ms)[0]
  if (slowPick) out.push('', `カーソルの応答の最大: ${slowPick.label}（${slowPick.pick!.ms.toFixed(2)} ms・三角形 ${slowPick.triangles.toLocaleString()}）`)
  // Q3: 2D の自動の判定の見積もり T
  const probes2d = results.flatMap((r) => r.probes.filter((p) => p.kind === '2d' && p.frameMs !== null && p.reason !== '（測り直す）').map((p) => ({ r, p })))
  probes2d.sort((a, b) => b.p.frameMs! - a.p.frameMs!)
  out.push('', '## 2D の画素ごとの見積もり T（Q3。自動の判定で測ったもの、大きい順に 8 つ）', '', '| サンプル | 見積もり T ms | 判定 |', '|---|---|---|')
  for (const { r, p } of probes2d.slice(0, 8)) out.push(`| ${r.label} | ${p.frameMs!.toFixed(1)} | ${p.gpu ? '画素ごと' : 'メッシュ'} |`)
  return out.join('\n')
}

export async function runSampleSweep(host: SweepHost, groups: { title: string; samples: Sample[] }[], show: (text: string) => void): Promise<SweepResult[]> {
  const q = new URLSearchParams(location.search)
  const only = q.get('only')
  // &group=欄|欄: 欄の名前の完全一致のサンプルだけ（only と両方あれば両方に当たるもの。文書 23 の ST0）
  const groupOnly = q.get('group')?.split('|').filter(Boolean) ?? null
  const frames = Math.max(30, Number(q.get('frames')) || 60)
  const playSeconds = Math.max(1, Number(q.get('play')) || 3)
  // &motion=0: 回す測り・Q10 の絵の比べを飛ばす速い型（上の説明）
  const motionOn = q.get('motion') !== '0'
  // ?shots=N: 動いている間の絵の差（Q10）が大きいサンプル N 個の、並べた絵を __benchResults.shots に残す（tools/motion-check が保存する）
  const keepShots = Math.max(0, Number(q.get('shots')) || 0)
  const shots: { label: string; over8: number; mean: number; png: string }[] = []
  // 光線の層のあるサンプルで、今の設定の最も低い段階（遅い端末で下がったとき）の絵の差の大きい keepShots 個（この端末で下がらなくても残す）
  const rayShots: { label: string; over8: number; mean: number; png: string }[] = []
  const keepTop = (list: typeof shots, item: (typeof shots)[number]) => {
    list.push(item)
    list.sort((a, b) => b.over8 - a.over8)
    list.length = Math.min(list.length, keepShots)
  }
  // only は「|」で区切って複数書ける（どれかを名前に含むサンプル）
  // &from=N&to=M: N 番目から M 番目まで（1 から数える。長い一巡を分けて流す・止まった所から続ける）
  const from = Math.max(1, Number(q.get('from')) || 1)
  const to = Number(q.get('to')) || Infinity
  const list = groups
    .flatMap((g) => g.samples.map((s) => ({ group: g.title, s })))
    .filter(({ group, s }) => (!only || only.split('|').some((o) => s.label.includes(o))) && (!groupOnly || groupOnly.includes(group)))
    .slice(from - 1, to)
  const results: SweepResult[] = []
  // 途中の結果（tools/motion-check が、止まったときに書き出す）
  ;(globalThis as { __benchPartial?: SweepResult[] }).__benchPartial = results
  const lt = longTasks()
  for (const [n, { group, s }] of list.entries()) {
    show(`${n + 1} / ${list.length}: ${s.label}\n\n${formatSweep(results)}`)
    const phases: SweepPhases = { clear: 0, settle: 0, play: 0, gpu: 0, orbit: 0, motion: 0, pick: 0 }
    let lapAt = performance.now()
    const lap = (k: keyof SweepPhases) => {
      const now = performance.now()
      phases[k] += now - lapAt
      lapAt = now
    }
    host.stopAll()
    await host.idle()
    const got: { b: PlotBreakdown; at: number }[] = []
    const listen = (_: number, b: PlotBreakdown) => got.push({ b, at: performance.now() })
    breakdownListeners.add(listen)
    lt.take()
    const probeStart = host.viewer.probeLog?.length ?? 0
    lap('clear')
    const t0 = performance.now()
    await host.load(s)
    const playing = host.animating()
    if (!playing) await host.idle()
    else await sleep(1500)
    lap('settle')
    breakdownListeners.delete(listen)
    const long = lt.take()
    const settle = got.length ? Math.max(...got.map((g) => g.at)) - t0 : 0
    const res: SweepResult = {
      group,
      label: s.label,
      settle,
      replies: got.length,
      totalSum: got.reduce((a, g) => a + g.b.total, 0),
      totalMax: got.length ? Math.max(...got.map((g) => g.b.total)) : 0,
      setPlotMax: got.length ? Math.max(...got.map((g) => g.b.setPlot)) : 0,
      triangles: [...lastBreakdown.values()].reduce((a, b) => a + b.triangles, 0),
      longSum: long.sum,
      longMax: long.max,
      orbit: null,
      play: null,
      errors: host.errors(),
      latex: s.items.map((it) => it.latex),
      flat: !!(s.flat || s.coord?.flat || s.slice),
      motion: { mode: '', stages: 0, rays: 0, fractals: 0, pic: null },
      pick: null,
      probes: [],
      phases,
    }
    if (playing) {
      const seen: PlotBreakdown[] = []
      const l2 = (_: number, b: PlotBreakdown) => seen.push(b)
      breakdownListeners.add(l2)
      host.viewer.benchMeasure(null)
      lt.take()
      const p0 = performance.now()
      await sleep(playSeconds * 1000)
      const el = (performance.now() - p0) / 1000
      breakdownListeners.delete(l2)
      const fr = host.viewer.frameStats()
      host.viewer.benchEnd()
      const pl = lt.take()
      const round = seen.map((b) => b.total + b.transfer + b.setPlot)
      res.play = { replies: seen.length, perSecond: seen.length / el, roundMedian: quantile(round, 0.5), roundP95: quantile(round, 0.95), frames: fr, longSum: pl.sum, longMax: pl.max }
      host.stopAll()
      await host.idle()
      lap('play')
    }
    // GPU の層の自動の判定（組み立てと測定）が終わるまで待つ（最大 10 秒。待たないと、光線の層が出る前に回してしまう）
    for (let t = performance.now(); host.viewer.benchGpuPending() > 0 && performance.now() - t < 10_000; ) await sleep(100)
    await frame()
    await frame()
    lap('gpu')
    res.dotPx = host.viewer.benchDotPx()
    // 視点を 1 周回す（止まった形で。動かしている間の描き方は quality が選ぶ）
    const scene = host.viewer.benchMotionScene()
    res.orbit = motionOn ? await measureStage(host.viewer, null, frames) : null
    lap('orbit')
    // 動いている間の質（Q10）: 光線の層・脱出時間の図・段階が 2 つ以上ある場面だけ、止まったときと最も低い段階の絵を比べる
    if (res.orbit) res.motion = { mode: scene.mode, stages: scene.stages.length, rays: scene.rays, fractals: scene.fractals, pic: null }
    if (res.orbit && (scene.stages.length > 1 || scene.fractals > 0)) {
      const canvas = host.viewer.benchViewSize()
      const [w, h] = [Math.round(canvas.w), Math.round(canvas.h)]
      const last = scene.stages.length - 1
      const seen = res.orbit.motion.maxLevel
      const title = keepShots > 0 ? s.label : null
      const lowest = motionCompare(host.viewer, scene.stages[last], last, w, h, title, scene.flat)
      const observed = seen === last ? lowest : res.orbit.motion.cut > 0 ? motionCompare(host.viewer, scene.stages[seen], seen, w, h, title, scene.flat) : null
      res.motion.pic = { observed: observed?.stats ?? null, lowest: lowest.stats }
      // 回している間に実際に下がった絵（差の 8/255 超の割合の大きい順に keepShots 個）
      if (observed?.image && observed.stats.over8 > 0) keepTop(shots, { label: s.label, over8: observed.stats.over8, mean: observed.stats.mean, png: observed.image })
      if (scene.rays > 0 && lowest.image && lowest.stats.over8 > 0) keepTop(rayShots, { label: s.label, over8: lowest.stats.over8, mean: lowest.stats.mean, png: lowest.image })
    }
    lap('motion')
    host.viewer.benchEnd()
    await frame()
    if (motionOn) res.pick = host.viewer.benchPickMs()
    lap('pick')
    res.probes = (host.viewer.probeLog ?? []).slice(probeStart).map((p) => ({ kind: p.kind, frameMs: p.frameMs, gpu: p.gpu, reason: p.reason }))
    results.push(res)
  }
  lt.stop()
  const text = formatSweep(results)
  show(`終わりました（${list.length} 個のサンプル）\n\n${text}`)
  console.log(JSON.stringify({ sweep: results }))
  ;(globalThis as { __benchResults?: unknown }).__benchResults = { sweep: results, text, shots, rayShots }
  return results
}

// ---- 霧の歩幅可変の比べ（?bench=1&set=fog。docs/plan-performance.md の Q7。tools/fog-check/check.cjs が開く） ----
//
// FOG_CASES の 4 つを描き、4 つの向きで、今までの歩き方（決まった歩幅）と歩幅可変の両方について次を測る:
// - 画素ごとのテクスチャの読みの回数と歩数（霧の箱が覆う画素の平均。uProbe）
// - 2 枚の絵の差（霧の箱が覆う画素のうち、RGB のどれかの差が 3/255・6/255 を超える画素の割合）
// - 霧が見えている画素（霧を隠した絵と 6/255 を超えて違う画素）の数。薄い殻が欠けていないかを見る

/** 1 つの向きの結果 */
type FogView = {
  angle: number
  /** 霧の箱が覆う画素の数（今までの歩き方で光線を進めた画素） */
  pixels: number
  /** 読みの回数・歩数の平均（今まで / 歩幅可変） */
  readsOld: number
  readsNew: number
  samplesOld: number
  samplesNew: number
  /** 差が 3/255・6/255 を超える画素の数と、差の最大（0〜255） */
  over3: number
  over6: number
  maxDiff: number
  /** 霧が見えている画素の数（今まで / 歩幅可変） */
  seenOld: number
  seenNew: number
}

type FogResult = { label: string; views: FogView[] }

/** 読みの回数の絵（uProbe）から、光線を進めた画素の印・読みの回数・歩数の合計 */
function probeSums(px: Uint8Array | Uint8ClampedArray) {
  let pixels = 0
  let reads = 0
  let samples = 0
  for (let k = 0; k < px.length; k += 4) {
    if (px[k + 3] < 1) continue
    pixels++
    reads += px[k] + 256 * px[k + 1]
    samples += px[k + 2] + 256 * (px[k + 3] - 1)
  }
  return { pixels, reads, samples }
}

export function formatFog(results: FogResult[], margin: number, normals = true): string {
  const out: string[] = ['# 霧の歩幅可変の比べ（?bench=1&set=fog）', '', `新しい側: 歩幅可変の残し（uAdaptive）${margin}、陰影の法線 ${normals ? '向きのテクスチャ（1 回の読み）' : '値の差分（6 回の読み）'}。今まで = 決まった歩幅・値の差分`, '']
  out.push('読み・歩数は、霧の箱が覆う画素 1 つあたりの平均（今まで → 歩幅可変）。差の割合は、霧の箱が覆う画素に対して。見える画素は霧を隠した絵と 6/255 を超えて違う画素', '')
  out.push('| サンプル | 向き | 画素 | 読み 今まで | 読み 可変 | 読みの比 | 歩数 今まで | 歩数 可変 | 歩数の比 | 差 > 3/255 | 差 > 6/255 | 差の最大 | 見える画素 今まで | 見える画素 可変 | 見える画素の比 |')
  out.push('|' + '---|'.repeat(15))
  const p = (a: number, b: number) => (b > 0 ? `${((100 * a) / b).toFixed(3)}%` : '—')
  const row = (label: string, angle: string, v: Omit<FogView, 'angle'>) =>
    `| ${label} | ${angle} | ${v.pixels.toLocaleString()} | ${v.readsOld.toFixed(1)} | ${v.readsNew.toFixed(1)} | ${(v.readsNew / v.readsOld).toFixed(3)} | ${v.samplesOld.toFixed(1)} | ${v.samplesNew.toFixed(1)} | ${(v.samplesNew / v.samplesOld).toFixed(3)} | ${p(v.over3, v.pixels)} | ${p(v.over6, v.pixels)} | ${v.maxDiff} | ${v.seenOld.toLocaleString()} | ${v.seenNew.toLocaleString()} | ${p(v.seenNew, v.seenOld)} |`
  const ratios: number[] = []
  for (const r of results) {
    for (const v of r.views) out.push(row(r.label, v.angle.toFixed(1), v))
    // サンプルの合計（読み・歩数は画素で重みを付けた平均）
    const sum = (f: (v: FogView) => number) => r.views.reduce((a, v) => a + f(v), 0)
    const px = sum((v) => v.pixels)
    const all = {
      pixels: px,
      readsOld: sum((v) => v.readsOld * v.pixels) / px,
      readsNew: sum((v) => v.readsNew * v.pixels) / px,
      samplesOld: sum((v) => v.samplesOld * v.pixels) / px,
      samplesNew: sum((v) => v.samplesNew * v.pixels) / px,
      over3: sum((v) => v.over3),
      over6: sum((v) => v.over6),
      maxDiff: Math.max(...r.views.map((v) => v.maxDiff)),
      seenOld: sum((v) => v.seenOld),
      seenNew: sum((v) => v.seenNew),
    }
    ratios.push(all.readsNew / all.readsOld)
    out.push(row(`**${r.label}**`, '全部', all))
  }
  if (ratios.length) out.push('', `読みの比の、サンプルの平均: ${(ratios.reduce((a, b) => a + b, 0) / ratios.length).toFixed(3)}`)
  return out.join('\n')
}

export async function runFogCheck(host: BenchHost, show: (text: string) => void): Promise<FogResult[]> {
  const q = new URLSearchParams(location.search)
  const only = q.get('only')
  // 歩幅可変の側の残し（?fogstep=… で変えて比べられる。無ければ標準の FOG_STEP_MARGIN）。今までの側は 0（決まった歩幅）
  const margin = fogStepMargin() || FOG_STEP_MARGIN
  // 新しい側で、陰影の法線を向きのテクスチャから読むか（?fognormal=0 で、歩幅可変だけを比べる）
  const normals = fogNormalsOn()
  const cases = FOG_CASES.filter((c) => !only || c.label.includes(only))
  const viewer = host.viewer
  const results: FogResult[] = []
  for (const [n, c] of cases.entries()) {
    show(`${n + 1} / ${cases.length}: ${c.label} を計算中…\n\n${formatFog(results, margin, normals)}`)
    await host.load(c)
    // 箱のシェーダーのコンパイル（裏で行う）が終わって、霧が見えるまで待つ
    for (let k = 0; k < 600 && !viewer.benchFog('probe', 0, false); k++) await frame()
    const res: FogResult = { label: c.label, views: [] }
    for (const angle of [0.3, 1.9, 3.4, 5.0]) {
      viewer.benchOrbitTo(angle)
      await frame()
      const po = viewer.benchFog('probe', 0, false)
      const pn = viewer.benchFog('probe', margin, normals)
      const io = viewer.benchFog('image', 0, false)
      const inew = viewer.benchFog('image', margin, normals)
      const none = viewer.benchFog('none', 0, false)
      if (!po || !pn || !io || !inew || !none) continue
      const so = probeSums(po.data)
      const sn = probeSums(pn.data)
      let over3 = 0
      let over6 = 0
      let maxDiff = 0
      let seenOld = 0
      let seenNew = 0
      const a = io.data
      const b = inew.data
      const z = none.data
      // 絵は下から上（WebGL）と上から下（canvas）で行の向きが逆。霧の箱が覆う画素は、上下を返して合わせる
      const { w, h } = po
      for (let y = 0; y < h; y++) {
        for (let x = 0; x < w; x++) {
          const k = 4 * (y * w + x)
          const kp = 4 * ((h - 1 - y) * w + x)
          let d = 0
          let so6 = 0
          let sn6 = 0
          for (let ch = 0; ch < 3; ch++) {
            d = Math.max(d, Math.abs(a[k + ch] - b[k + ch]))
            so6 = Math.max(so6, Math.abs(a[k + ch] - z[k + ch]))
            sn6 = Math.max(sn6, Math.abs(b[k + ch] - z[k + ch]))
          }
          if (so6 > 6) seenOld++
          if (sn6 > 6) seenNew++
          if (d > maxDiff) maxDiff = d
          if (po.data[kp + 3] < 1) continue
          if (d > 3) over3++
          if (d > 6) over6++
        }
      }
      res.views.push({
        angle,
        pixels: so.pixels,
        readsOld: so.reads / so.pixels,
        readsNew: sn.reads / sn.pixels,
        samplesOld: so.samples / so.pixels,
        samplesNew: sn.samples / sn.pixels,
        over3,
        over6,
        maxDiff,
        seenOld,
        seenNew,
      })
      show(`${n + 1} / ${cases.length}: ${c.label}・向き ${angle}\n\n${formatFog([...results, res], margin, normals)}`)
    }
    viewer.benchEnd()
    await frame()
    results.push(res)
  }
  const text = formatFog(results, margin, normals)
  show(`終わりました（${cases.length} 個のサンプル）\n\n${text}`)
  console.log(JSON.stringify({ fog: results }))
  ;(globalThis as { __benchResults?: unknown }).__benchResults = { fog: results, text }
  return results
}

// ---- 2D で画面を動かしたときの計測（?bench=1&set=view2d。文書 10 の VW2・VW3） ----
//
// 画面の範囲で計算し直すのは既定（D16。VW3 で入にした）。`?view2d=0` を付けると前の動きなので、測らずに知らせる。
// 決まった 6 式を 1 つずつ 2D で描き、(a) 4 秒かけて横に画面 3 つ分移動、(b) 4 秒かけて 100 倍に拡大、(c) 4 秒かけて 100 倍に縮小する。
// その間のコマの間隔（中央値・95 % の値）、計算の依頼の数（動かしている間・止まった後）、止まってから最後の返事（絵）までの時間を表にする。
// URL の引数: only（式の名前にこの文字を含むものだけ）、seconds（動かす秒数。既定 4）

/** 2D の計測のために画面側が用意する操作 */
export type View2dHost = {
  viewer: Viewer
  /** 今の式を全部消して、2D・表示範囲 ±5 にして、この式だけを描き、計算が全部終わるまで待つ */
  load(latex: string): Promise<void>
  /** 計算が全部終わるまで待つ */
  idle(): Promise<void>
  /** 今までの計算の依頼の数（全部の式の合計） */
  requests(): number
}

export const VIEW2D_CASES: { label: string; latex: string }[] = [
  { label: 'y = sin x', latex: 'y=\\sin x' },
  { label: 'x^2 + y^2 = 4', latex: 'x^2+y^2=4' },
  { label: 'z = sin x cos y', latex: 'z=\\sin x\\cos y' },
  { label: 'y ≤ x^2, x^2 + y^2 ≤ 9', latex: 'y\\le x^2,x^2+y^2\\le9' },
  { label: '(2 cos t, 2 sin t)', latex: '\\left(2\\cos t,2\\sin t\\right)' },
  { label: '(−y, x)', latex: '\\left(-y,x\\right)' },
]

type View2dMotion = 'pan' | 'zoomIn' | 'zoomOut'
type View2dResult = {
  label: string
  motion: View2dMotion
  frames: number
  median: number | null
  p95: number | null
  max: number | null
  /** 動かしている間・止まった後の依頼の数 */
  movingRequests: number
  afterRequests: number
  /** 動かし終えてから最後の返事が届くまで（ms。止まった判定の 150 ms を含む。返事が無ければ null） */
  settle: number | null
}

const MOTION_NAME: Record<View2dMotion, string> = { pan: '横に 3 画面', zoomIn: '100 倍に拡大', zoomOut: '100 倍に縮小' }

export function formatView2d(results: View2dResult[]): string {
  const out: string[] = ['# 2D の画面を動かす計測（?bench=1&set=view2d）', '']
  out.push('| 式 | 動き | コマ数 | 間隔 中央値 | 95 % | 最大 | 依頼 動かしている間 / 止まった後 | 止まってから最後の絵 |')
  out.push('|' + '---|'.repeat(8))
  for (const r of results) {
    out.push(`| ${r.label} | ${MOTION_NAME[r.motion]} | ${r.frames} | ${f1(r.median)} | ${f1(r.p95)} | ${f1(r.max)} | ${r.movingRequests} / ${r.afterRequests} | ${r.settle === null ? '—' : f1(r.settle)} |`)
  }
  return out.join('\n')
}

/** 今の 2D の画面から、seconds 秒かけて動かす（毎コマ setFlatView）。コマの間隔を返す */
async function moveView(viewer: Viewer, motion: View2dMotion, seconds: number): Promise<number[]> {
  const v0 = viewer.flatView()
  if (!v0) return []
  const cx = (v0.x0 + v0.x1) / 2
  const cy = (v0.y0 + v0.y1) / 2
  const w = v0.x1 - v0.x0
  const h = v0.y1 - v0.y0
  const intervals: number[] = []
  const t0 = await frame()
  let prev = t0
  for (;;) {
    const now = await frame()
    intervals.push(now - prev)
    prev = now
    const s = Math.min(1, (now - t0) / (seconds * 1000))
    if (motion === 'pan') viewer.setFlatView({ cx: cx + 3 * w * s, cy, height: h })
    else viewer.setFlatView({ cx, cy, height: h * 100 ** (motion === 'zoomIn' ? -s : s) })
    if (s >= 1) break
  }
  return intervals
}

export async function runView2d(host: View2dHost, show: (text: string) => void): Promise<View2dResult[]> {
  if (!view2dRecompute()) {
    const text = '?view2d=0 では画面の範囲で計算し直しません。?bench=1&set=view2d（view2d=0 を付けずに）で開いてください'
    show(text)
    ;(globalThis as { __benchResults?: unknown }).__benchResults = { view2d: [], text }
    return []
  }
  const q = new URLSearchParams(location.search)
  const only = q.get('only')
  const seconds = Math.max(1, Number(q.get('seconds')) || 4)
  const cases = VIEW2D_CASES.filter((c) => !only || only.split('|').some((o) => c.label.includes(o)))
  const results: View2dResult[] = []
  for (const [n, c] of cases.entries()) {
    for (const motion of ['pan', 'zoomIn', 'zoomOut'] as const) {
      show(`${n + 1} / ${cases.length}: ${c.label}（${MOTION_NAME[motion]}）\n\n${formatView2d(results)}`)
      await host.load(c.latex)
      await sleep(300)
      const replies: number[] = []
      const listen = () => replies.push(performance.now())
      breakdownListeners.add(listen)
      const r0 = host.requests()
      const intervals = await moveView(host.viewer, motion, seconds)
      const stopAt = performance.now()
      const r1 = host.requests()
      // 止まった判定（150 ms）と、その後の細かい計算を待つ
      await sleep(400)
      await host.idle()
      breakdownListeners.delete(listen)
      const after = replies.filter((t) => t >= stopAt)
      results.push({
        label: c.label,
        motion,
        frames: intervals.length,
        median: quantile(intervals, 0.5),
        p95: quantile(intervals, 0.95),
        max: intervals.length ? Math.max(...intervals) : null,
        movingRequests: r1 - r0,
        afterRequests: host.requests() - r1,
        settle: after.length ? Math.max(...after) - stopAt : null,
      })
    }
  }
  const text = formatView2d(results)
  show(`終わりました（${cases.length} 個の式）\n\n${text}`)
  console.log(JSON.stringify({ view2d: results }))
  ;(globalThis as { __benchResults?: unknown }).__benchResults = { view2d: results, text }
  return results
}

// ---- 2D の断面を ▶ で動かしたときの計測（?bench=1&set=slices。文書 10 の SL2・D1） ----
//
// 決まった式を 1 つずつ 2D の切り口（xy 平面・位置 0・表示範囲 ±5）で描き、断面の ▶（往復）で 1 往復（片道 4 秒 × 2）する間の
// コマの間隔（中央値・95 % の値）、計算担当への依頼の数、新しい絵（計算担当の返事）が届いたコマの割合、道（1: 画素ごと、2: 計算担当）を表にする。
// D1: 道 1 は依頼 0 回・95 % の値が 20 ms 以下。道 2 は 9 割のコマで新しい絵。URL の引数: only（式の名前にこの文字を含むものだけ）

/** 断面の計測のために画面側が用意する操作 */
export type SlicesHost = {
  viewer: Viewer
  /** 今の式を全部消して、2D の切り口・xy 平面・位置 0・表示範囲 ±5 にして、この式だけを描き、計算が全部終わるまで待つ */
  load(latex: string, surface?: SlicesSurface): Promise<void>
  /** 計算が全部終わるまで待つ */
  idle(): Promise<void>
  /** 今までの計算の依頼の数（全部の式の合計） */
  requests(): number
  /** 断面の ▶ を始める・止める */
  play(on: boolean): void
  /** 今の断面の位置 */
  position(): number
  /** 描いている式が画素ごとの層で出ているか */
  gpu(): boolean
  /** ためた格子の層（文書 10 の SL5。道 3）を出しているか */
  volume?(): boolean
}

/** 座標面で切る（文書 10 の SL12）: 座標系（用意した球・円柱座標、「曲面を書く…」のトーラス）と、横と奥を入れ替えるか。固定するのは座標 0（r・ρ・a） */
export type SlicesSurface = { coord: 'sphere' | 'cylinder' | 'torus'; swap?: boolean }

export const SLICES_CASES: { label: string; latex: string; surface?: SlicesSurface }[] = [
  { label: '球 x^2+y^2+z^2=4', latex: 'x^2+y^2+z^2=4' },
  { label: '球体 x^2+y^2+z^2≤4', latex: 'x^2+y^2+z^2\\le4' },
  { label: 'z = x^2+y^2（等高線）', latex: 'z=x^2+y^2' },
  { label: 'ジャイロイド', latex: '\\sin x\\cos y+\\sin y\\cos z+\\sin z\\cos x=0' },
  { label: 'トーラス（媒介変数）', latex: '\\left(\\left(2+\\cos v\\right)\\cos u,\\left(2+\\cos v\\right)\\sin u,\\sin v\\right)' },
  { label: 'besselJ(0, r) = 0.3', latex: '\\operatorname{besselJ}\\left(0,\\sqrt{x^2+y^2+z^2}\\right)=0.3' },
  // 3 変数の関数（文書 10 の SL3）: 断面の値の塗り。SL4 から画素ごとの層（道 1）
  { label: '密度 1−(x²+y²+z²)/4', latex: '1-\\frac{x^2+y^2+z^2}{4}' },
  // 3 重積分（SL4）: 図の行（領域の中の値の塗り）が画素ごとの層（道 1）
  { label: '3 重積分 ∭_{r≤2}(1−r²/4)dV', latex: '\\iiint_{x^2+y^2+z^2\\le4}\\left(1-\\frac{x^2+y^2+z^2}{4}\\right)dV' },
  // 重い式（SL5）: GLSL に移せない積分。ためた格子から切る（道 3）
  { label: '重い積分 ∫₀¹cos(t r²)dt', latex: '\\int_0^1\\cos\\left(t\\left(x^2+y^2+z^2\\right)\\right)dt' },
  // ベクトル場（SL8）: 面の中の成分の矢印と垂直な成分の色。計算担当が毎コマ（道 2）
  { label: 'ベクトル場 (−yz, xz, x)', latex: '\\left(-yz,xz,x\\right)' },
  // 座標面で切る（SL12）: 道 1 は座標系の写像と式の GLSL（位置 c は uPos）。道 2 は代入した式を計算担当が毎コマ
  { label: '球 r=c ⇄ ジャイロイド', latex: '\\sin x\\cos y+\\sin y\\cos z+\\sin z\\cos x=0', surface: { coord: 'sphere', swap: true } },
  { label: '球 r=c 密度', latex: '1-\\frac{x^2+y^2+z^2}{4}', surface: { coord: 'sphere' } },
  { label: '円柱 ρ=c z=x', latex: 'z=x', surface: { coord: 'cylinder' } },
  { label: 'トーラス a=c z=0.25', latex: 'z=0.25', surface: { coord: 'torus' } },
  { label: 'トーラス a=c besselJ', latex: '\\operatorname{besselJ}\\left(0,\\sqrt{x^2+y^2+z^2}\\right)=0.3', surface: { coord: 'torus' } },
]

type SlicesResult = {
  label: string
  /** 1: 画素ごと（GPU の式）、2: 計算担当が毎コマ、3: ためた格子から切る（往復のコマの半分以上で格子の層を出した） */
  path: 1 | 2 | 3
  /** 道 3: 動かし始めてから格子の層が出るまで（ms。出なければ null） */
  volumeMs: number | null
  frames: number
  median: number | null
  p95: number | null
  max: number | null
  /** 1 往復の間の依頼の数・止まった後の依頼の数 */
  movingRequests: number
  afterRequests: number
  /** 新しい絵（返事）が届いたコマの割合 */
  freshRatio: number
  /** 1 コマの位置の変化の最大（端で跳ばないか）と、往復の範囲 */
  maxStep: number
  lo: number
  hi: number
}

export function formatSlices(results: SlicesResult[]): string {
  const out: string[] = ['# 2D の断面を ▶ で 1 往復する計測（?bench=1&set=slices）', '']
  out.push('| 式 | 道 | コマ数 | 間隔 中央値 | 95 % | 最大 | 依頼 動かしている間 / 止まった後 | 新しい絵のコマ | 1 コマの位置の変化の最大 | 位置の範囲 | 格子の層が出るまで |')
  out.push('|' + '---|'.repeat(11))
  for (const r of results) {
    out.push(
      `| ${r.label} | ${r.path} | ${r.frames} | ${f1(r.median)} | ${f1(r.p95)} | ${f1(r.max)} | ${r.movingRequests} / ${r.afterRequests} | ${(r.freshRatio * 100).toFixed(0)} % | ${r.maxStep.toFixed(3)} | ${r.lo.toFixed(2)} 〜 ${r.hi.toFixed(2)} | ${r.volumeMs === null ? '—' : `${r.volumeMs.toFixed(0)} ms`} |`,
    )
  }
  return out.join('\n')
}

export async function runSlices(host: SlicesHost, show: (text: string) => void): Promise<SlicesResult[]> {
  const q = new URLSearchParams(location.search)
  const only = q.get('only')
  const cases = SLICES_CASES.filter((c) => !only || only.split('|').some((o) => c.label.includes(o)))
  const results: SlicesResult[] = []
  for (const [n, c] of cases.entries()) {
    show(`${n + 1} / ${cases.length}: ${c.label}\n\n${formatSlices(results)}`)
    await host.load(c.latex, c.surface)
    await sleep(300)
    const gpuPath = host.gpu()
    let volumeFrames = 0
    let volumeMs: number | null = null
    let replies = 0
    const listen = () => replies++
    breakdownListeners.add(listen)
    const r0 = host.requests()
    const intervals: number[] = []
    let fresh = 0
    let maxStep = 0
    let lo = Infinity
    let hi = -Infinity
    let prev = await frame()
    let pos = host.position()
    let seen = replies
    host.play(true)
    const t0 = prev
    while (prev - t0 < 8000) {
      const now = await frame()
      intervals.push(now - prev)
      prev = now
      const p = host.position()
      maxStep = Math.max(maxStep, Math.abs(p - pos))
      pos = p
      lo = Math.min(lo, p)
      hi = Math.max(hi, p)
      if (replies > seen) fresh++
      seen = replies
      if (host.volume?.()) {
        volumeFrames++
        if (volumeMs === null) volumeMs = now - t0
      }
    }
    host.play(false)
    const r1 = host.requests()
    await sleep(400)
    await host.idle()
    breakdownListeners.delete(listen)
    const path: 1 | 2 | 3 = gpuPath ? 1 : volumeFrames * 2 > intervals.length ? 3 : 2
    results.push({
      label: c.label,
      path,
      volumeMs,
      frames: intervals.length,
      median: quantile(intervals, 0.5),
      p95: quantile(intervals, 0.95),
      max: intervals.length ? Math.max(...intervals) : null,
      movingRequests: r1 - r0,
      afterRequests: host.requests() - r1,
      freshRatio: intervals.length ? fresh / intervals.length : 0,
      maxStep,
      lo,
      hi,
    })
  }
  const text = formatSlices(results)
  show(`終わりました（${cases.length} 個の式）\n\n${text}`)
  console.log(JSON.stringify({ slices: results }))
  ;(globalThis as { __benchResults?: unknown }).__benchResults = { slices: results, text }
  return results
}
