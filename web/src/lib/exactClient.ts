// 厳密値の Worker の窓口（計画 docs/plan-exact-core.md の EX5）。
// - Worker は 1 つ。依頼は 1 つずつ。同じ行の新しい依頼が来たら、まだ始まっていない古い依頼は捨てる（null で返す）
// - 計算中の行の新しい依頼が来たら、古い計算の答えは使わないので、始めてから DROP_AFTER_MS で Worker を作り直して、すぐ次へ進む（staleWork.ts）
// - 8 秒で終わらなければ Worker を作り直し、その依頼は「時間切れ」にする（エンジンの中の予算で止まらないときの最後の手段）
// - 結果を覚える（同じ式・同じ定義・同じスライダーの値なら計算し直さない。200 個まで）

import ExactWorker from './exact.worker.ts?worker'
import type { ExactJob, ExactReply, ExactState, FsmReport, LogicReport, MultiReport, TruthTable } from './types'
import { DROP_AFTER_MS } from './staleWork'
import { workerName } from './wasmLoad'

/** エンジンの中の仕事の量の上限（ふつうの PC の WASM で約 2 秒。計画の D7。0 ならエンジンの既定） */
const BUDGET = 0
const HARD_TIMEOUT_MS = 8000
const CACHE_SIZE = 200

interface Pending {
  itemId: number
  key: string
  job: ExactJob
  resolve: (s: ExactState | null) => void
}

let worker: Worker | null = null
let nextId = 1
let running: (Pending & { id: number; since: number; timer: ReturnType<typeof setTimeout>; drop?: ReturnType<typeof setTimeout> }) | null = null
const queue: Pending[] = []
const cache = new Map<string, ExactState>()

function ensureWorker(): Worker {
  if (!worker) {
    worker = new ExactWorker({ name: workerName('exact') })
    const w = worker
    w.onmessage = (ev: MessageEvent<ExactReply>) => {
      if (ev.data.engineStopped && worker === w) {
        w.terminate()
        worker = null
      }
      finish(ev.data)
    }
  }
  return worker
}

/** 順序回路の行の JSON（`{"fsm": true, …}`）を読む。順序回路でなければ undefined */
export function parseFsm(json: string): FsmReport | undefined {
  try {
    const o = JSON.parse(json) as { fsm?: boolean } & FsmReport
    return o.fsm ? { original: o.original, minimized: o.minimized, classes: o.classes, designs: o.designs } : undefined
  } catch {
    return undefined
  }
}

/** 多出力の行の JSON（`{"multi": true, …}`）を読む。多出力でなければ undefined */
export function parseMulti(json: string): MultiReport | undefined {
  try {
    const o = JSON.parse(json) as { multi?: boolean; vars: string[]; outputs: MultiReport['outputs'] }
    return o.multi ? { vars: o.vars, outputs: o.outputs } : undefined
  } catch {
    return undefined
  }
}

/** 「詳しく」の欄の JSON（`ExactResult::logic`）を読む。壊れていれば undefined */
export function parseLogic(json: string): LogicReport | undefined {
  try {
    const o = JSON.parse(json) as { circuit: boolean; name: string | null; table: string; forms: LogicReport['forms']; groups?: [number, number][]; zeros?: [number, number][]; props?: LogicReport['props']; derivs?: LogicReport['derivs']; shannon?: LogicReport['shannon']; hazards1?: [number, number][]; hazards0?: [number, number][]; hazardFree?: LogicReport['hazardFree'] }
    return { circuit: o.circuit, name: o.name, table: parseTruth(o.table), forms: o.forms, groups: o.groups ?? [], zeros: o.zeros ?? [], props: o.props ?? [], derivs: o.derivs ?? [], shannon: o.shannon ?? [], hazards1: o.hazards1 ?? [], hazards0: o.hazards0 ?? [], hazardFree: o.hazardFree ?? null }
  } catch {
    return undefined
  }
}

/** 真理値表の文字列（`Truth::encode`）を読む */
export function parseTruth(text: string): TruthTable {
  const [first, ...rows] = text.split('\n')
  const circuit = first.startsWith('!')
  const head = circuit ? first.slice(1) : first
  return { vars: head.split('\t'), rows: rows.map((r) => [...r]), circuit }
}

function toState(r: ExactReply): ExactState {
  const approx: [number, number] = r.approx.length === 2 ? [r.approx[0], r.approx[1]] : [NaN, NaN]
  switch (r.status) {
    case 1:
      // 命題論理の式（文書 8 の DM3）・論理回路の記法（文書 9 の BL1）: 最小の形と真理値表。「行に追加」は出さない。
      // 「F = …」の行（equation）は前に「=」を付けない
      if (r.logic) {
        const multi = parseMulti(r.logic)
        const fsm = parseFsm(r.logic)
        const extra = fsm ? { fsm } : multi ? { multi } : { logic: parseLogic(r.logic) }
        return { kind: 'found', latex: r.latex, inputLatex: '', engine: r.engine, approx: [NaN, NaN], digits: '', addable: false, equation: r.equation || undefined, ...extra }
      }
      // 方程式の行の解は「x = …」をそのまま出す（前に「=」を付けない・近似値は出さない）。
      // 「行に追加」は出さないが、常微分方程式の解（addRow）だけは解の行（y = C_1e^{x^2}。C_1 はスライダーになる）を足せる（文書 8 の OD0・D7）
      if (r.equation) {
        const addable = !!r.addRow && r.inputLatex !== ''
        return { kind: 'found', latex: r.latex, inputLatex: addable ? r.inputLatex : '', engine: r.engine, approx: [NaN, NaN], digits: '', addable, equation: true, ...(r.odePlot ? { odePlot: r.odePlot } : {}) }
      }
      // 極形式（決めたこと 8）と示した理由（決めたこと 12）。極形式が厳密値と同じ形（e^{\frac{\pi}{4}i}）なら出さない
      const extra = { ...(r.polar && r.polar !== r.latex ? { polar: r.polar } : {}), ...(r.notes ? { notes: r.notes.split('\n').filter((s) => s !== '') } : {}) }
      return { kind: 'found', ...extra, latex: r.latex, inputLatex: r.inputLatex, engine: r.engine, approx, digits: r.digits, addable: /[a-z]/.test(r.engine.replace(/\b(pi|eulergamma|catalan|sqrt|surd|cbrt|ln|log|sin|cos|tan|arcsin|arccos|arctan|sinh|cosh|tanh|exp|gamma|zeta|digamma|abs|e|i)\b/g, '')) }
    case 2:
      return { kind: 'guess', latex: r.latex, inputLatex: r.inputLatex, engine: r.engine, approx, digits: r.digits }
    case 3:
      return { kind: 'notExist', reason: r.reason }
    default:
      return r.digits ? { kind: 'notFound', reason: r.reason, digits: r.digits, approx } : { kind: 'notFound', reason: r.reason }
  }
}

function finish(r: ExactReply) {
  if (!running || running.id !== r.id) return
  const cur = running
  clearTimeout(cur.timer)
  clearTimeout(cur.drop)
  running = null
  const state = toState(r)
  remember(cur.key, state)
  // 走っている間に同じ行の新しい依頼が来ていたら、この結果は古い
  cur.resolve(queue.some((q) => q.itemId === cur.itemId) ? null : state)
  pump()
}

function remember(key: string, state: ExactState) {
  cache.delete(key)
  cache.set(key, state)
  while (cache.size > CACHE_SIZE) cache.delete(cache.keys().next().value as string)
}

function pump() {
  if (running || queue.length === 0) return
  const p = queue.shift()!
  const id = nextId++
  const timer = setTimeout(() => {
    // 止まらない: Worker ごと作り直す
    worker?.terminate()
    worker = null
    finish({ id, status: 0, latex: '', inputLatex: '', engine: '', approx: [], digits: '', reason: '時間切れ', work: 0 })
  }, HARD_TIMEOUT_MS)
  running = { ...p, id, since: performance.now(), timer }
  ensureWorker().postMessage({ id, job: p.job, budget: BUDGET })
}

/** 今の計算と同じ行の、新しい依頼が来た: 今の計算を捨てる（答えも覚えない） */
function dropRunning() {
  const cur = running
  if (!cur) return
  clearTimeout(cur.drop)
  cur.drop = setTimeout(
    () => {
      if (running !== cur) return
      clearTimeout(cur.timer)
      worker?.terminate()
      worker = null
      running = null
      cur.resolve(null)
      pump()
    },
    Math.max(0, cur.since + DROP_AFTER_MS - performance.now()),
  )
}

/** 計算中・待っている依頼があるか（画面の台本用） */
export const exactBusy = () => running !== null || queue.length > 0

/** 行の厳密値を頼む。同じ行の新しい依頼で置き換えられたら null */
export function requestExact(itemId: number, job: ExactJob): Promise<ExactState | null> {
  const key = JSON.stringify([job.source, job.defs, job.names, job.values, job.written])
  const hit = cache.get(key)
  if (hit) return Promise.resolve(hit)
  // まだ始まっていない同じ行の依頼は捨てる
  for (let k = queue.length - 1; k >= 0; k--) {
    if (queue[k].itemId === itemId) {
      queue[k].resolve(null)
      queue.splice(k, 1)
    }
  }
  return new Promise((resolve) => {
    queue.push({ itemId, key, job, resolve })
    if (running?.itemId === itemId) dropRunning()
    pump()
  })
}
