// 値の Worker（value.worker.ts）に頼む順番と、覚えた結果（文書 5 の性能の改善）。Worker に依存しない部分だけで、テストから使う。
// - 同じ式・同じパラメータの値・同じ定義（key）は 1 回だけ計算し、結果を覚える（CACHE_SIZE 個まで。古いものから捨てる）
// - 依頼は 1 つずつ。同じ枠（slot。「この式の積分の図の値」など）の、まだ始まっていない古い依頼は、新しい依頼で置き換える
//   （▶ でパラメータが変わり続けても、Worker に古い値の計算がたまらない）。置き換えた依頼の呼び戻しは、新しい依頼が終わったときに呼ぶ。
//   呼び戻しは頼んだときの式を閉じ込めているので、頼む側は世代の番号（Generations）で古い呼び戻しを捨てること
//   （捨てないと、古い式で頼み直し、後から古い値で上書きして残る）
// - 計算中の依頼と同じ枠に、式か定義の違う依頼が来たら replaced を呼ぶ（窓口が、長い計算を捨てて、新しい依頼をすぐ始められるように。staleWork.ts）。
//   値だけが違う依頼（▶）では呼ばない（捨て続けると、いつまでも値が出ない）
// - 計算の失敗（時間切れ・Worker の誤り・計算エンジンの読み込みの失敗）は覚えない。呼び戻しが受け取れるよう、少しの間だけ返す
// - 結果が届いたら、その key を頼んだ所の呼び戻し（onReady）を呼ぶ。呼び戻しは同じ計算をもう一度頼み、覚えた結果を受け取る

export type ValueResult = { value: number } | { error: string }

export interface ValueQueueJob {
  text: string
  names: string
  values: Float64Array
  defs: string
}

export const CACHE_SIZE = 1000
/** 覚えない失敗を返す間（呼び戻しが requestAnimationFrame・setTimeout の後でも受け取れるように） */
export const FAILURE_MS = 5000

/**
 * 頼む側（式ごと）の世代の番号。頼み直すたびに next で進め、呼び戻しの頭で current でなければ捨てる
 * （古い式・古い進み具合を閉じ込めた呼び戻しが、後から古い値で上書きしないように）
 */
export class Generations<K> {
  private gens = new Map<K, number>()
  next(id: K): number {
    const g = (this.gens.get(id) ?? 0) + 1
    this.gens.set(id, g)
    return g
  }
  current(id: K, g: number): boolean {
    return this.gens.get(id) === g
  }
}

export class ValueQueue {
  private cache = new Map<string, ValueResult>()
  /** 覚えない失敗（key → 結果と、返すのをやめる時刻） */
  private failures = new Map<string, { result: ValueResult; until: number }>()
  /** 待っている・計算している key → 頼んだ中身と呼び戻し */
  private waiting = new Map<string, { job: ValueQueueJob; callbacks: Set<() => void> }>()
  /** まだ始まっていない key（頼んだ順） */
  private order: string[] = []
  /** 枠 → その枠の、まだ始まっていない key */
  private slots = new Map<string, string>()
  /** 計算している key（無ければ null） */
  running: string | null = null
  /** 計算している依頼の枠 */
  private runningSlot: string | undefined
  /** 計算している依頼と同じ枠に、式か定義の違う依頼が来た（計算している key を渡す） */
  replaced: (key: string) => void = () => {}

  /** Worker に 1 つ頼む（終わったら finish を呼ぶこと） */
  private post: (key: string, job: ValueQueueJob) => void

  /** 今の時刻（テストで差し替える） */
  private now: () => number

  constructor(post: (key: string, job: ValueQueueJob) => void, now: () => number = () => performance.now()) {
    this.post = post
    this.now = now
  }

  /** 覚えた結果（無ければ undefined。使った結果は新しい側へ） */
  cached(key: string): ValueResult | undefined {
    const r = this.cache.get(key)
    if (r !== undefined) {
      this.cache.delete(key)
      this.cache.set(key, r)
      return r
    }
    const f = this.failures.get(key)
    if (f === undefined) return undefined
    if (this.now() < f.until) return f.result
    this.failures.delete(key)
    return undefined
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
    if (this.running !== null && slot !== undefined && this.runningSlot === slot) {
      const old = this.waiting.get(this.running)?.job
      if (old && (old.text !== job.text || old.defs !== job.defs)) this.replaced(this.running)
    }
    this.pump()
  }

  /**
   * Worker の返事（または誤り）。覚えて、次の依頼を始め、呼び戻しを呼ぶ。
   * remember が false（式のせいでない失敗）なら覚えず、FAILURE_MS の間だけ返す（その後に頼めば計算し直す）
   */
  finish(key: string, result: ValueResult, remember = true) {
    if (this.running !== key) return
    this.running = null
    if (remember) {
      this.failures.delete(key)
      this.cache.set(key, result)
      if (this.cache.size > CACHE_SIZE) this.cache.delete(this.cache.keys().next().value!)
    } else {
      for (const [k, f] of this.failures) if (this.now() >= f.until) this.failures.delete(k)
      this.failures.set(key, { result, until: this.now() + FAILURE_MS })
    }
    const w = this.waiting.get(key)
    this.waiting.delete(key)
    this.pump()
    for (const f of w?.callbacks ?? []) f()
  }

  /** 計算している依頼を捨てる（Worker を作り直したとき）。呼び戻しは誤りの結果で呼ぶ（覚えない） */
  fail(error: string) {
    if (this.running !== null) this.finish(this.running, { error }, false)
  }

  private pump() {
    if (this.running !== null || this.order.length === 0) return
    const key = this.order.shift()!
    this.runningSlot = undefined
    for (const [s, k] of this.slots) {
      if (k !== key) continue
      this.slots.delete(s)
      this.runningSlot = s
    }
    this.running = key
    this.post(key, this.waiting.get(key)!.job)
  }
}
