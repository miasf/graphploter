// 値の Worker（文書 5 の性能の改善）。積分の図の値・定理の相手側の値・定積分の近似の値・断面積など、画面に数を 1 つ出すための計算を、
// 画面のスレッドの外でする（面積分・3 重積分は 1 回に 0.1〜1 秒かかり、見せ方を切り替えるたびに画面が止まっていた）。
// 描画の Worker とは別にし、形の計算を待たせない。中身は画面の evalExpr.ts の evaluate と同じ（定義を入れてから eval_range）

import init, { definitions, eval_range, stack_mark } from '../wasm-core/graph_core.js'
import { EngineAlive, STOPPED } from './engineAlive'
import { engineFromPage } from './engineInWorker'

export interface ValueJob {
  id: number
  /** 計算エンジン用の文字列（latexToText 済み） */
  text: string
  names: string
  values: Float64Array
  defs: string
}
/** transient: 式のせいでない失敗（計算エンジンの読み込みの失敗）。窓口は覚えない */
export type ValueReply = { id: number; value: number } | { id: number; error: string; transient?: boolean; engineStopped?: boolean }

const alive = new EngineAlive(stack_mark)
// 読み込みに失敗したら、依頼ごとに誤りの返事を送る（捕まえないと返事が来ず、窓口が依頼ごとに時間切れまで待つ）
const ready: Promise<string | null> = init({ module_or_path: engineFromPage() }).then(
  () => (alive.started(), null),
  (e: unknown) => `計算エンジンを読み込めませんでした（${e instanceof Error ? e.message : String(e)}）`,
)

self.onmessage = async (ev: MessageEvent<ValueJob>) => {
  const { id, text, names, values, defs } = ev.data
  const failed = await ready
  if (failed !== null) {
    ;(self as unknown as Worker).postMessage({ id, error: failed, transient: true } satisfies ValueReply)
    return
  }
  let reply: ValueReply
  try {
    if (defs !== '') definitions(defs)
    reply = { id, value: eval_range(text, names, values) }
  } catch (e) {
    reply = { id, error: e instanceof Error ? e.message : String(e) }
  }
  // 途中で止まった計算エンジンで、次の値を計算しない（窓口が作り直す）
  if (alive.stopped()) reply = { id, error: STOPPED, engineStopped: true }
  ;(self as unknown as Worker).postMessage(reply)
}
