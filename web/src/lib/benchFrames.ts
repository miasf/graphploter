// 動かしている間の 1 コマの内訳（?bench=1&set=frames。tools/frame-check/check.cjs が開く。docs/perf/frames.md）。
//
// サンプルを 1 つずつ開いて、スライダー・回転・拡大を決まった歩数だけ動かし、1 歩ごとに次を分けて測る:
// - 準備: 画面のスレッドで、依頼を作るまで（値を変えた所から戻るまで）
// - 計算: 計算担当の中の時間（同じ担当の行は足し、担当どうしは並ぶのでいちばん長いもの）
// - 転送: 計算担当が返事を送ってから画面が受け取るまで（いちばん長いもの）
// - 登録: 頂点を描画の側に渡すまで（全部の行の和。画面のスレッドなので並ばない）
// - 描画: render の呼び出しと、測れれば GPU の時間の大きい方
// 合計が 16 ms を超える歩を数える。次の歩は、前の歩の返事が全部届いてから進める（ふだんの画面は、間に合わない歩を飛ばす）。
// 粗さは変えない: 画面がドラッグ中に選ぶ細かさのまま測る。
//
// URL の引数: only・group・from・to（set=samples と同じ）、steps（1 つの操作の歩数。既定 6）、sliders（1 つのサンプルで動かすスライダーの数。既定 3）

import type { Sample } from './samples'
import type { SweepHost } from './bench'
import { breakdownListeners, type PlotBreakdown } from './timings.ts'

/** 1 コマの持ち時間（ms） */
export const FRAME_MS = 16

/** 計算担当の数（plotClient.ts の WORKERS と同じ決まり。行の番号 % 数 が担当） */
const workerCount = () => Math.max(1, Math.min(4, (navigator.hardwareConcurrency || 2) - 1))

export type FramesHost = SweepHost & {
  /** 動かせるスライダー（実数で、最小 < 最大のもの） */
  sliders(): { id: number; name: string; value: number; min: number; max: number }[]
  /** スライダーを掴んだ・離した（掴んでいる間は画面が粗く頼む） */
  grab(on: boolean): void
  setSlider(id: number, value: number): void
  /** 座標の組の回転が要る次元（4 以上）か。3 次元の回転は視点だけを動かす */
  turns(): boolean
  /** 座標の組の回転を deg 度足す */
  turn(deg: number): void
  /** 頼んだ計算が残っているか */
  busy(): boolean
  flat(): boolean
}

/** 1 歩の時間（ms） */
export type Step = { prep: number; compute: number; transfer: number; setPlot: number; draw: number }

/** いちばん重い行 */
type Heavy = { source: string; kind: string; total: number; eval: number; mesh: number; lod: number; copy: number; triangles: number }

export type OpResult = { op: string; steps: number; median: Step; total: number; totalMax: number; over: number; replies: number; timedOut: boolean; heavy: Heavy | null }

export type FramesResult = { group: string; label: string; flat: boolean; settled: boolean; ops: OpResult[] }

const KEYS = ['prep', 'compute', 'transfer', 'setPlot', 'draw'] as const
const median = (xs: number[]) => {
  const s = [...xs].sort((a, b) => a - b)
  return s.length === 0 ? 0 : s[Math.floor(s.length / 2)]
}

/** 1 歩の間に届いた返事を、並ぶ所と並ばない所に分けてまとめる */
export function stepOf(prep: number, draw: number, got: { id: number; b: Pick<PlotBreakdown, 'total' | 'transfer' | 'setPlot'> }[], workers: number): Step {
  const load = new Array<number>(workers).fill(0)
  for (const { id, b } of got) load[((id % workers) + workers) % workers] += b.total
  return {
    prep,
    compute: Math.max(...load),
    transfer: got.reduce((m, g) => Math.max(m, g.b.transfer), 0),
    setPlot: got.reduce((t, g) => t + g.b.setPlot, 0),
    draw,
  }
}

export const stepTotal = (s: Step) => KEYS.reduce((t, k) => t + s[k], 0)

/** 動かす値の並び: 今の値から、余りの大きい方へ、範囲の 1/40 ずつ */
export function slideValues(value: number, min: number, max: number, steps: number): number[] {
  const d = ((max - min) / 40) * (max - value >= value - min ? 1 : -1)
  return Array.from({ length: steps }, (_, k) => Math.min(max, Math.max(min, value + d * (k + 1))))
}

/** 歩の一覧を 1 つの操作の結果に（はじめの 1 歩は、画面が細かさを決める前なので数えない） */
export function summarize(op: string, steps: Step[], replies: number, timedOut: boolean, heavy: Heavy | null): OpResult {
  const used = steps.length > 1 ? steps.slice(1) : steps
  const totals = used.map(stepTotal)
  return {
    op,
    steps: used.length,
    median: Object.fromEntries(KEYS.map((k) => [k, median(used.map((s) => s[k]))])) as Step,
    total: median(totals),
    totalMax: Math.max(0, ...totals),
    over: totals.filter((t) => t > FRAME_MS).length,
    replies,
    timedOut,
    heavy,
  }
}

const f1 = (v: number) => v.toFixed(1)

/** 1 コマを超えた操作を、遅い順の表に */
export function formatFrames(results: FramesResult[]): string {
  const rows = results.flatMap((r) => r.ops.map((o) => ({ r, o }))).sort((a, b) => b.o.total - a.o.total)
  const slow = rows.filter(({ o }) => o.total > FRAME_MS || o.timedOut)
  const out = [
    `サンプル ${results.length} 個・操作 ${rows.length} 個のうち、1 歩の中央値が ${FRAME_MS} ms を超えるもの ${slow.length} 個`,
    '',
    '| サンプル | 操作 | 合計 | 準備 | 計算 | 転送 | 登録 | 描画 | 超えた歩 | いちばん重い行 |',
    '|---|---|---|---|---|---|---|---|---|---|',
  ]
  for (const { r, o } of slow) {
    const row = o.heavy ? `${o.heavy.source.slice(0, 60).replace(/\|/g, '\\|')}（${f1(o.heavy.total)}）` : '—'
    out.push(`| ${r.label} | ${o.op}${o.timedOut ? '（打ち切り）' : ''} | ${f1(o.total)} | ${KEYS.map((k) => f1(o.median[k])).join(' | ')} | ${o.over}/${o.steps} | ${row} |`)
  }
  return out.join('\n')
}

const frame = () => new Promise<number>((r) => requestAnimationFrame(r))

/** 1 つの操作を steps 歩動かして測る。limit ms で返事がそろわなければ、そこで打ち切る */
async function measure(host: FramesHost, op: string, steps: number, move: (k: number) => void, limit = 10_000): Promise<OpResult> {
  const list: Step[] = []
  const workers = workerCount()
  let replies = 0
  let timedOut = false
  let heavy: Heavy | null = null
  for (let k = 0; k < steps && !timedOut; k++) {
    const got: { id: number; b: PlotBreakdown }[] = []
    const listen = (id: number, b: PlotBreakdown) => got.push({ id, b })
    breakdownListeners.add(listen)
    host.viewer.benchMeasure(null)
    const t0 = performance.now()
    move(k)
    const prep = performance.now() - t0
    // 頼みは 0 ms のタイマーで始まる。2 コマ続けて残りが無ければ、この歩は終わり
    let quiet = 0
    while (quiet < 2) {
      await frame()
      quiet = host.busy() ? 0 : quiet + 1
      if (performance.now() - t0 > limit) {
        timedOut = true
        break
      }
    }
    await frame()
    breakdownListeners.delete(listen)
    const fr = host.viewer.frameStats()
    list.push(stepOf(prep, Math.max(fr.cpuMedian ?? 0, fr.gpuMedian ?? 0), got, workers))
    replies += got.length
    for (const { b } of got) {
      if (k > 0 && (!heavy || b.total > heavy.total)) heavy = { source: b.source, kind: b.kind, total: b.total, eval: b.eval, mesh: b.mesh, lod: b.lod, copy: b.copy, triangles: b.triangles }
    }
  }
  return summarize(op, list, replies, timedOut, heavy)
}

/** ホイールの 1 目盛り（拡大）を図の真ん中で */
function wheel(host: FramesHost) {
  const el = (host.viewer as unknown as { renderer: { domElement: HTMLCanvasElement } }).renderer.domElement
  const r = el.getBoundingClientRect()
  el.dispatchEvent(new WheelEvent('wheel', { deltaY: -100, clientX: r.left + r.width / 2, clientY: r.top + r.height / 2, bubbles: true, cancelable: true }))
}

const within = (p: Promise<unknown>, ms: number) => Promise.race([p.then(() => true), new Promise<boolean>((r) => setTimeout(() => r(false), ms))])

export async function runFrames(host: FramesHost, groups: { title: string; samples: Sample[] }[], show: (text: string) => void): Promise<void> {
  const q = new URLSearchParams(location.search)
  const only = q.get('only')?.split('|')
  const group = q.get('group')?.split('|').filter(Boolean)
  const steps = Math.max(2, Number(q.get('steps')) || 6)
  const most = Math.max(0, Number(q.get('sliders') ?? 3))
  const list = groups
    .flatMap((g) => g.samples.map((s) => ({ group: g.title, s })))
    .filter(({ group: g, s }) => (!only || only.some((o) => s.label.includes(o))) && (!group || group.includes(g)))
    .slice(Math.max(1, Number(q.get('from')) || 1) - 1, Number(q.get('to')) || undefined)
  const results: FramesResult[] = []
  const shared = globalThis as { __benchPartial?: unknown; __benchResults?: unknown; __framesAt?: string; __framesCount?: number }
  shared.__benchPartial = results
  shared.__framesCount = list.length
  for (const [n, { group: title, s }] of list.entries()) {
    show(`${n + 1} / ${list.length}: ${s.label}`)
    // tools/frame-check/check.cjs が、頼みの記録にサンプルと操作の印を付けるのに使う
    shared.__framesAt = `${s.label}\u001f開く`
    await host.load(s)
    host.stopAll()
    const settled = await within(host.idle(), 30_000)
    for (let t = performance.now(); host.viewer.benchGpuPending() > 0 && performance.now() - t < 5_000; ) await frame()
    const ops: OpResult[] = []
    const run = async (op: string, move: (k: number) => void, grab: boolean) => {
      shared.__framesAt = `${s.label}\u001f${op}`
      if (grab) host.grab(true)
      ops.push(await measure(host, op, steps, move))
      shared.__framesAt = `${s.label}\u001f止める`
      if (grab) host.grab(false)
      await within(host.idle(), 30_000)
    }
    for (const sl of host.sliders().slice(0, most)) {
      const values = slideValues(sl.value, sl.min, sl.max, steps)
      await run(`スライダー ${sl.name}`, (k) => host.setSlider(sl.id, values[k]), true)
    }
    if (!host.flat()) {
      if (host.turns()) await run('回転（座標の組）', () => host.turn(3), true)
      await run('回転（視点）', (k) => host.viewer.benchOrbitTo((k + 1) / 20), false)
      host.viewer.benchEnd()
    }
    await run('拡大', () => wheel(host), false)
    host.viewer.benchEnd()
    results.push({ group: title, label: s.label, flat: host.flat(), settled, ops })
  }
  const text = formatFrames(results)
  show(`終わりました\n\n${text}`)
  shared.__benchResults = { frames: results, text }
}
