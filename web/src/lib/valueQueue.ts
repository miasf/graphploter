// 値の Worker（value.worker.ts）に頼む順番と、覚えた結果（文書 5 の性能の改善）。Worker に依存しない部分だけで、テストから使う。
// - 同じ式・同じパラメータの値・同じ定義（key）は 1 回だけ計算し、結果を覚える（CACHE_SIZE 個まで。古いものから捨てる）
// - 依頼は 1 つずつ。同じ枠（slot。「この式の積分の図の値」など）の、まだ始まっていない古い依頼は、新しい依頼で置き換える
//   （▶ でパラメータが変わり続けても、Worker に古い値の計算がたまらない）。置き換えた依頼の呼び戻しは、新しい依頼が終わったときに呼ぶ
// - 結果が届いたら、その key を頼んだ所の呼び戻し（onReady）を呼ぶ。呼び戻しは同じ計算をもう一度頼み、覚えた結果を受け取る

export type ValueResult = { value: number } | { error: string }

export interface ValueQueueJob {
  text: string
  names: string
  values: Float64Array
  defs: string
}

export const CACHE_SIZE = 1000

export class ValueQueue {
  private cache = new Map<string, ValueResult>()
  /** 待っている・計算している key → 頼んだ中身と呼び戻し */
  private waiting = new Map<string, { job: ValueQueueJob; callbacks: Set<() => void> }>()
  /** まだ始まっていない key（頼んだ順） */
  private order: string[] = []
  /** 枠 → その枠の、まだ始まっていない key */
  private slots = new Map<string, string>()
  /** 計算している key（無ければ null） */
  running: string | null = null

  /** Worker に 1 つ頼む（終わったら finish を呼ぶこと） */
  private post: (key: string, job: ValueQueueJob) => void

  constructor(post: (key: string, job: ValueQueueJob) => void) {
    this.post = post
  }

  /** 覚えた結果（無ければ undefined。使った結果は新しい側へ） */
  cached(key: string): ValueResult | undefined {
    const r = this.cache.get(key)
    if (r !== undefined) {
      this.cache.delete(key)
      this.cache.set(key, r)
    }
    return r
  }

  /** 計算を頼む（もう頼んでいれば呼び戻しを足すだけ） */
  request(key: string, job: ValueQueueJob, onReady: () => void, slot?: string) {
    const w = this.waiting.get(key)
    if (w) {
      w.callbacks.add(onReady)
      return
    }
    const callbacks = new Set([onReady])
    if (slot !== undefined) {
      const old = this.slots.get(slot)
      const k = old === undefined ? -1 : this.order.indexOf(old)
      if (old !== undefined && k >= 0) {
        // まだ始まっていない古い依頼を捨て、その呼び戻しを新しい依頼に引き継ぐ
        this.order.splice(k, 1)
        for (const f of this.waiting.get(old)?.callbacks ?? []) callbacks.add(f)
        this.waiting.delete(old)
      }
      this.slots.set(slot, key)
    }
    this.waiting.set(key, { job, callbacks })
    this.order.push(key)
    this.pump()
  }

  /** Worker の返事（または誤り）。覚えて、次の依頼を始め、呼び戻しを呼ぶ */
  finish(key: string, result: ValueResult) {
    if (this.running !== key) return
    this.running = null
    this.cache.set(key, result)
    if (this.cache.size > CACHE_SIZE) this.cache.delete(this.cache.keys().next().value!)
    const w = this.waiting.get(key)
    this.waiting.delete(key)
    this.pump()
    for (const f of w?.callbacks ?? []) f()
  }

  /** 計算している依頼を捨てる（Worker を作り直したとき）。呼び戻しは誤りの結果で呼ぶ */
  fail(error: string) {
    if (this.running !== null) this.finish(this.running, { error })
  }

  private pump() {
    if (this.running !== null || this.order.length === 0) return
    const key = this.order.shift()!
    for (const [s, k] of this.slots) if (k === key) this.slots.delete(s)
    this.running = key
    this.post(key, this.waiting.get(key)!.job)
  }
}
