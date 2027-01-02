// 値の Worker の窓口（文書 5 の性能の改善）。evalExpr.ts の evalValue と同じ形で使える:
// 結果を覚えていればすぐ返し、無ければ Worker に頼んで null を返し、届いたら onReady を呼ぶ（呼ばれた所がもう一度呼べば、覚えた結果が返る）。
// 画面に数を 1 つ出すための重い計算（積分の図の値・定理の相手側・定積分の近似・断面積）に使い、画面のスレッドを止めない

import { latexToText } from './latex'
import type { ParamValue } from './types'
import ValueWorker from './value.worker.ts?worker'
import type { ValueJob, ValueReply } from './value.worker'
import { ValueQueue, type ValueResult } from './valueQueue'
import { DROP_AFTER_MS } from './staleWork'
import { workerName } from './wasmLoad'

/** 1 つの計算がこれより長ければ、Worker を作り直して「時間切れ」にする（計算エンジンの中で止まらないときの最後の手段） */
const HARD_TIMEOUT_MS = 30000

let worker: Worker | null = null
let nextId = 1
/** 頼んだ番号 → key（今の 1 つだけ） */
let current: { id: number; key: string; since: number; timer: ReturnType<typeof setTimeout> } | null = null

const queue = new ValueQueue((key, job) => {
  const id = nextId++
  const timer = setTimeout(() => {
    if (current?.id !== id) return
    current = null
    worker?.terminate()
    worker = null
    queue.fail('計算に時間がかかりすぎたので止めました')
  }, HARD_TIMEOUT_MS)
  current = { id, key, since: performance.now(), timer }
  ensureWorker().postMessage({ id, ...job } satisfies ValueJob)
})

// 同じ枠の新しい依頼が来た: 古い計算が長ければ、捨てて次へ進む（古い式の呼び戻しは、頼む側が世代の番号で捨てる）
queue.replaced = (key) => {
  const cur = current
  if (!cur || cur.key !== key) return
  setTimeout(
    () => {
      if (current !== cur) return
      clearTimeout(cur.timer)
      current = null
      worker?.terminate()
      worker = null
      queue.fail('新しい依頼があるので中止しました')
    },
    Math.max(0, cur.since + DROP_AFTER_MS - performance.now()),
  )
}

function ensureWorker(): Worker {
  if (worker) return worker
  const w = new ValueWorker({ name: workerName('value') })
  let answered = false
  w.onmessage = (ev: MessageEvent<ValueReply>) => {
    answered = true
    const r = ev.data
    if ('error' in r && r.engineStopped && worker === w) {
      w.terminate()
      worker = null
    }
    if (current?.id !== r.id) return
    const { key, timer } = current
    clearTimeout(timer)
    current = null
    if ('error' in r) queue.finish(key, { error: r.error }, !r.transient)
    else queue.finish(key, Number.isFinite(r.value) ? { value: r.value } : { error: '値が有限ではありません' })
  }
  // Worker の中で捕まえられなかった誤り: 作り直し、計算していた依頼を誤りにする
  w.onerror = (e) => {
    console.error('値の計算担当で誤りが起きました。作り直します', e)
    if (worker !== w) return
    w.terminate()
    worker = null
    if (current) clearTimeout(current.timer)
    current = null
    // 一度も返事をしないうちの誤りは、起動できない（新しい版が公開された後の古いページなど。plotClient.ts の startFailure と同じ）
    const detail = e instanceof ErrorEvent && e.message ? `（${e.message}）` : ''
    queue.fail(
      answered
        ? `計算の途中で誤りが起きました${detail}。もう一度計算してください（続くときはアプリの不具合です）`
        : `値の計算担当を起動できませんでした${detail || '（計算担当のファイルを読み込めません）'}。新しい版が公開された後の古いページの可能性があります。ページを読み込み直してください`,
    )
  }
  worker = w
  return w
}

/** 計算中の依頼があるか（画面の台本用。待っている依頼は、計算中のものが終わるとすぐ始まる） */
export const valuesBusy = () => current !== null

/**
 * パラメータを使ってよい式の値を、値の Worker で計算する。結果: 数値 / 誤りの説明 / まだ（null。届いたら onReady を呼ぶ）。
 * slot は依頼の枠（同じ枠の、まだ始まっていない古い依頼は捨てる）。evalExpr.ts の evalValue と同じ結果になる
 */
export function evalValueOff(
  latex: string,
  params: Record<string, ParamValue>,
  onReady: () => void,
  defs = '',
  slot?: string,
): ValueResult | null {
  let text: string
  try {
    text = latexToText(latex).trim()
  } catch (e) {
    return { error: e instanceof Error ? e.message : String(e) }
  }
  if (text === '') return { error: '値を入れてください' }
  if (/^[-+]?(\d+\.?\d*|\.\d+)(e[-+]?\d+)?$/i.test(text)) {
    const v = Number(text)
    return Number.isFinite(v) ? { value: v } : { error: '値が有限ではありません' }
  }
  const names = Object.keys(params).join(',')
  const values = new Float64Array(Object.values(params).flatMap((p) => [p.re, p.im]))
  const key = `${text}\u0000${names}\u0000${Array.from(values).join(',')}\u0000${defs}`
  const hit = queue.cached(key)
  if (hit !== undefined) return hit
  queue.request(key, { text, names, values, defs }, onReady, slot)
  return null
}
