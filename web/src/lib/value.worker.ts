// 値の Worker（文書 5 の性能の改善）。積分の図の値・定理の相手側の値・定積分の近似の値・断面積など、画面に数を 1 つ出すための計算を、
// 画面のスレッドの外でする（面積分・3 重積分は 1 回に 0.1〜1 秒かかり、見せ方を切り替えるたびに画面が止まっていた）。
// 描画の Worker とは別にし、形の計算を待たせない。中身は画面の evalExpr.ts の evaluate と同じ（定義を入れてから eval_range）

import init, { definitions, eval_range } from '../wasm-core/graph_core.js'
import { wasmSource } from './wasmLoad'

export interface ValueJob {
  id: number
  /** 計算エンジン用の文字列（latexToText 済み） */
  text: string
  names: string
  values: Float64Array
  defs: string
}
export type ValueReply = { id: number; value: number } | { id: number; error: string }

const ready = init({ module_or_path: wasmSource() })

self.onmessage = async (ev: MessageEvent<ValueJob>) => {
  await ready
  const { id, text, names, values, defs } = ev.data
  let reply: ValueReply
  try {
    if (defs !== '') definitions(defs)
    reply = { id, value: eval_range(text, names, values) }
  } catch (e) {
    reply = { id, error: e instanceof Error ? e.message : String(e) }
  }
  ;(self as unknown as Worker).postMessage(reply)
}
