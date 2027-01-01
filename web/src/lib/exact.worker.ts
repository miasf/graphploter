// 厳密値の Worker（計画 docs/plan-exact-core.md の EX5）。描画の Worker とは別に、同じ WASM を読み込んで厳密値だけを計算する。
// 描画を止めないように別にしてある。止まらない計算は、窓口（exactClient.ts）がこの Worker ごと作り直して止める

import init, { exact_eval, stack_mark } from '../wasm-core/graph_core.js'
import { EngineAlive, STOPPED } from './engineAlive'
import type { ExactJob, ExactReply } from './types'
import { engineFromPage } from './engineInWorker'

const alive = new EngineAlive(stack_mark)
const ready = init({ module_or_path: engineFromPage() }).then(() => alive.started())

self.onmessage = async (ev: MessageEvent<{ id: number; job: ExactJob; budget: number }>) => {
  await ready
  const { id, job, budget } = ev.data
  let reply: ExactReply
  try {
    const r = exact_eval(job.source, job.defs, job.names.join(','), new Float64Array(job.values), job.written, budget)
    reply = {
      id,
      status: r.status(),
      latex: r.latex(),
      inputLatex: r.input_latex(),
      engine: r.engine(),
      approx: Array.from(r.approx()),
      digits: r.digits(),
      reason: r.reason(),
      work: r.work(),
      equation: r.equation(),
      addRow: r.add_row(),
      odePlot: r.ode_plot(),
      logic: r.logic(),
      polar: r.polar(),
      notes: r.notes(),
    }
    r.free()
  } catch (e) {
    reply = { id, status: 0, latex: '', inputLatex: '', engine: '', approx: [], digits: '', reason: e instanceof Error ? e.message : String(e), work: 0 }
  }
  // 途中で止まった計算エンジンで、次の行を計算しない（窓口が作り直す）
  if (alive.stopped()) reply = { ...reply, status: 0, reason: STOPPED, engineStopped: true }
  ;(self as unknown as Worker).postMessage(reply)
}
