// 音で聞く（文書 25 の FV9）: 標本の列（views/panels.ts の ask('samples', '始まり,終わり,個数')）を Web Audio で鳴らす。
// 部品は views/SoundBar.svelte。AudioContext は、押すまで作らない。
//
// 流れ: 点の列を区切って読む（Reader）→ 1 回目は大きさ・平均・高さの幅を測る（Stats）→ 2 回目に音の列にして（render）、少しずつ先まで予約する（play）。
// 長さに上限は無い。初めの CACHE 点より先は覚えず、2 回目に計算し直すので、長くても記憶は増えない。
//
// 耳の守り（docs/plan-field-features.md の 2.8）: 列の大きさは 1 を超えない・始めと終わりと値の無い所の前後は 10 ms で滑らかに・
// 初めの音量は小さい・計算が間に合わないときは、はねずに静かになってから待つ・音は同時に 1 つだけ

/** 1 秒の点の数 */
export const RATE = 44100
/** 滑らかに出し入れする長さ（10 ms） */
export const FADE = 441
/** 1 度に音にする長さ（1 秒） */
const BLOCK = RATE
/** 高さとして聞くときの、値を計算する間隔（点）。間は直線でつなぐ */
const GLIDE = 50
/** 数列の 1 度の頼みの項の数（計算エンジンは 1 度に 2,000 項まで） */
const TERMS = 1000
/** 1 回目に計算した点を覚えておく数（10 分ぶん。これより先は 2 回目に計算し直す） */
const CACHE = 600 * RATE
/** 先まで予約しておく長さ（秒） */
const AHEAD = 3
/** 高さとして聞くときの、いちばん低い音・高い音（Hz。2 オクターブ） */
export const LOW = 220
export const HIGH = 880

export type SoundKind = 'function' | 'sequence'
/** 波として（値がそのまま波の形）・高さとして（値を音の高さに） */
export type SoundMode = 'wave' | 'pitch'

export interface SoundSettings {
  kind: SoundKind
  mode: SoundMode
  /** 始まりの x・番号（数列は、無ければ初めの項から） */
  from?: number
  /** 長さ（秒） */
  seconds: number
  /** 1 秒に進む x・項の数 */
  speed: number
}

/** 数だけの頼み（views/panels.ts の ask） */
export type Ask = (what: string, args: string) => Promise<{ head: Record<string, unknown>; data: Float32Array }>

/** 利用者に見せる理由の文を持つ誤り */
export class SoundError extends Error {}

type View = Record<string, number | string | boolean> | undefined

/** 進む速さを入れる ⚙ の鍵（関数の x・高さとして聞く数列・波として聞く数列で、ちょうどよい速さが違うので分ける） */
export function speedKey(kind: SoundKind, mode: SoundMode): string {
  return kind === 'function' ? 'soundSpeed' : mode === 'pitch' ? 'soundTerms' : 'soundTermsWave'
}

/** 進む速さの既定: x は 1 秒に 1、数列は 1 秒に 8 項（高さ）・8,000 項（波。漸化式は 10,000 項より先が決まらないことがあるので、1 秒は聞こえる速さ） */
export function defaultSpeed(kind: SoundKind, mode: SoundMode): number {
  return kind === 'function' ? 1 : mode === 'pitch' ? 8 : 8000
}

/** 行の ⚙ の値（item.view）から、音の設定を読む。関数は波、数列は高さが既定 */
export function soundSettings(view: View, kind: SoundKind): SoundSettings {
  const num = (key: string) => {
    const v = view?.[key]
    const n = typeof v === 'string' && v.trim() === '' ? NaN : Number(v ?? NaN)
    return typeof v === 'boolean' || !Number.isFinite(n) ? undefined : n
  }
  const mode = view?.soundMode === 'wave' || view?.soundMode === 'pitch' ? view.soundMode : kind === 'function' ? 'wave' : 'pitch'
  const from = num('soundFrom') ?? (kind === 'function' ? 0 : undefined)
  return { kind, mode, ...(from === undefined ? {} : { from }), seconds: num('soundSeconds') ?? 2, speed: num(speedKey(kind, mode)) ?? defaultSpeed(kind, mode) }
}

// ---------------------------------------------------------------------------
// 点の列を読む
// ---------------------------------------------------------------------------

/** 点 1 つが受け持つ音の点の数 */
function perPoint(s: SoundSettings): number {
  if (s.kind === 'sequence') return RATE / s.speed
  return s.mode === 'wave' ? 1 : GLIDE
}

/** 点の列を、区切って順に読む。2 回目からは、覚えた分は計算し直さない */
export class Reader {
  private ask: Ask
  readonly settings: SoundSettings
  /** 点の数。数列が途中で終わると減る */
  total: number
  /** 読んだ区切り（頼みの文と、覚えた中身） */
  private blocks: { args: string; data: Float32Array | null }[] = []
  private known = 0
  /** 数列が途中までになった理由（計算エンジンの誤りの文） */
  cut = ''
  private complete = false
  /** 初めの点の x・初めの項の番号 */
  first: number

  constructor(ask: Ask, settings: SoundSettings) {
    const { seconds, speed, from } = settings
    if (!(Number.isFinite(seconds) && seconds > 0)) throw new SoundError('長さ（秒）は、0 より大きい数にしてください')
    if (!(Number.isFinite(speed) && speed > 0)) throw new SoundError('1 秒に進む数は、0 より大きい数にしてください')
    if (from !== undefined && !Number.isFinite(from)) throw new SoundError('始まりは、有限の数にしてください')
    this.ask = ask
    this.settings = settings
    this.first = from ?? 0
    this.total = Math.max(2, Math.ceil((seconds * RATE) / perPoint(settings) - 1e-9))
    if (settings.kind === 'sequence') this.total = Math.max(1, Math.ceil(seconds * speed - 1e-9))
  }

  /** k 番目の点の x（関数） */
  private x(k: number): number {
    const { from = 0, speed } = this.settings
    return from + (speed * k * perPoint(this.settings)) / RATE
  }

  private get(args: string) {
    return this.ask('samples', args)
  }

  /** 数列の番号 next からの n 項 */
  private async terms(next: number, n: number): Promise<{ args: string; data: Float32Array; to: number }> {
    // 番号が飛ぶ数列・初めの番号が先の数列では、範囲に項が無いことがある。そのときだけ範囲を広げる
    for (let width = Math.max(n, 16); ; width = TERMS) {
      const args = `${next},${next + width - 1},${n}`
      try {
        const { data, head } = await this.get(args)
        if (data.length > 0 || width >= TERMS) return { args, data, to: Number(head.to) }
      } catch (e) {
        if (width >= TERMS) throw e
      }
    }
  }

  async *read(): AsyncGenerator<Float32Array> {
    for (const b of this.blocks) yield b.data ?? (await this.get(b.args)).data
    if (this.complete) return
    let next = this.settings.from === undefined ? 0 : Math.ceil(this.settings.from)
    while (this.known < this.total) {
      const n = Math.min(this.settings.kind === 'sequence' ? TERMS : BLOCK, this.total - this.known)
      const k = this.known
      let args = `${this.x(k)},${this.x(k + n - 1)},${n}`
      let data: Float32Array
      if (this.settings.kind === 'sequence') {
        const r = await this.terms(next, n).catch((e: unknown) => {
          // 漸化式は、計算エンジンが進める項の数に限りがある。そこまでを鳴らす
          if (k === 0) throw e
          this.cut = e instanceof Error ? e.message : String(e)
          return null
        })
        if (!r) break
        // 項の終わり（途中で定義が終わる数列）
        if (r.data.length === 0) break
        ;({ args, data } = r)
        next = r.to + 1
        if (k === 0) this.first = next - data.length
      } else data = (await this.get(args)).data
      this.known += data.length
      this.blocks.push({ args, data: this.known <= CACHE ? data : null })
      yield data
    }
    this.total = this.known
    this.complete = true
  }
}

/** 列の初めの方と全体に散らした点の値の文。鳴らしている間に式・スライダーの値が変わったかを、これが同じかで見る */
export async function fingerprint(ask: Ask, s: SoundSettings): Promise<string> {
  const from = s.from ?? 0
  const args = s.kind === 'sequence' ? `${Math.ceil(from)},${Math.ceil(from) + 31},32` : `${from},${from + s.speed * s.seconds * 0.987654321},33`
  try {
    return (await ask('samples', args)).data.join(',')
  } catch (e) {
    return String(e)
  }
}

// ---------------------------------------------------------------------------
// 大きさを測る
// ---------------------------------------------------------------------------

/** 列の大きさ・平均・揺れの速さ。区切って渡してよい */
export class Stats {
  /** 値のある点の数 */
  count = 0
  /** 大きさの上端・下端（とび抜けた点を除く） */
  private lo = Infinity
  private hi = -Infinity
  /** とび抜けた点も入れた上端・下端 */
  private allLo = Infinity
  private allHi = -Infinity
  private sum = 0
  private kept = 0
  private infinite = false
  /** 値の無い点の数 */
  gaps = 0
  /** 上りと下りが入れ替わった回数 */
  turns = 0
  private last = NaN
  private way = 0
  /** まだ周りがそろわない点（前後 5 点を見る） */
  private tail: Float32Array = new Float32Array(0)
  private seen = 0

  push(data: Float32Array) {
    const joined = new Float32Array(this.tail.length + data.length)
    joined.set(this.tail)
    joined.set(data, this.tail.length)
    this.scan(joined, this.seen, joined.length - 5)
    // 次の区切りのために、最後の 10 点（見た 5 点と、まだの 5 点）を残す
    const keep = Math.min(10, joined.length)
    this.seen = Math.min(5, Math.max(this.seen, joined.length - 5) - (joined.length - keep))
    this.tail = joined.slice(joined.length - keep)
  }

  end() {
    this.scan(this.tail, this.seen, this.tail.length)
    this.tail = new Float32Array(0)
    this.seen = 0
  }

  private scan(v: Float32Array, from: number, to: number) {
    for (let i = from; i < to; i++) {
      const x = v[i]
      if (Number.isNaN(x)) {
        this.gaps++
        continue
      }
      if (!Number.isFinite(x)) {
        this.infinite = true
        continue
      }
      this.count++
      if (x < this.allLo) this.allLo = x
      if (x > this.allHi) this.allHi = x
      const way = Math.sign(x - this.last) || 0
      if (way !== 0) {
        if (this.way !== 0 && way !== this.way) this.turns++
        this.way = way
      }
      this.last = x
      // とび抜けた点（1/x のような、限りなく大きくなる所）: 3〜5 点となりの 4 倍を超える点。大きさを決めるのに使うと、ほかの音が聞こえなくなる
      const a = Math.abs(x)
      if (x > this.hi || x < this.lo) {
        let near = -1
        for (const d of [-5, -4, -3, 3, 4, 5]) {
          const y = v[i + d]
          if (y !== undefined && !Number.isNaN(y)) near = Math.max(near, Math.min(Math.abs(y), 3.4e38))
        }
        if (near >= 0 && a > 4 * near) continue
      }
      if (x < this.lo) this.lo = x
      if (x > this.hi) this.hi = x
      this.sum += x
      this.kept++
    }
  }

  /** 平均（波の真ん中）・大きさ（真ん中からの一番遠い所）・値の幅 */
  level(): { mean: number; size: number; lo: number; hi: number; clipped: boolean } {
    let { lo, hi } = this
    let mean = this.kept > 0 ? this.sum / this.kept : 0
    // 残った点が動かないとき（0 の中に 1 点だけの刻み音など）と、とび抜け方が小さいとき（乱れた列など）は、すべての点を入れる
    if (this.allHi - this.allLo <= 1.5 * (hi - lo) || (!(hi > lo) && this.allHi > this.allLo)) {
      lo = this.allLo
      hi = this.allHi
      mean = Math.min(hi, Math.max(lo, mean))
    }
    if (!(hi >= lo)) return { mean: 0, size: 0, lo: 0, hi: 0, clipped: false }
    return { mean, size: Math.max(hi - mean, mean - lo), lo, hi, clipped: this.infinite || this.allHi > hi || this.allLo < lo }
  }
}

/** 1 回目に分かったこと */
export interface Plan {
  mean: number
  size: number
  lo: number
  hi: number
  /** 音の点の数 */
  samples: number
  /** 気づいたこと（日本語） */
  notes: string[]
}

/** 1 秒にこれより少ない揺れは、波としては聞こえない */
const FEW = 20
/** 遅すぎて聞こえないときの知らせの頭（欄にも出す） */
export const SLOW = '揺れが遅く、波では聞こえません。'

/** 測った結果から、鳴らし方を決める。音にできなければ SoundError */
export function planOf(stats: Stats, reader: Reader): Plan {
  const { settings: s, total: points, cut } = reader
  const { mean, size, lo, hi, clipped } = stats.level()
  const start = s.kind === 'function' ? '始まりの x ' : '始まりの番号'
  if (stats.count === 0) throw new SoundError(`この範囲には実数の値が無いので、音にできません。${start}か長さを変えてください`)
  // 丸めの誤差だけの揺れは、一定とみなす
  const flat = !(size > 1e-6 * Math.max(Math.abs(lo), Math.abs(hi)))
  if (flat && s.mode === 'wave') throw new SoundError('値が一定なので、波になりません（音は値の揺れです）')
  const samples = s.kind === 'function' ? Math.min(points * perPoint(s), Math.max(2, Math.round(s.seconds * RATE))) : Math.max(1, Math.round(points * perPoint(s)))
  const notes: string[] = cut ? [`初めの ${points.toLocaleString('en-US')} 項までです（${cut}）`] : []
  const slow = (stats.turns / 2 / samples) * RATE
  if (s.mode === 'wave' && slow < FEW) {
    // 欄には初めの 30 字ほどしか出ないので、することを先に書く
    const how = s.kind === 'function' ? '「高さとして」にするか、1 秒に進む x を増やしてください' : '「高さとして」にしてください'
    const often = slow < 0.5 ? 'ほとんど揺れません' : `1 秒に ${Math.round(slow)} 回ほどの揺れです`
    notes.push(`${SLOW}${how}（今は${often}。聞こえるのは 1 秒に 20 回から）`)
  }
  if (clipped) notes.push('限りなく大きくなる所は、切りつめて鳴らします')
  if (stats.gaps > 0) notes.push('値の無い所は、音も無くなります')
  if (s.mode === 'pitch') notes.push(flat ? '値が一定なので、同じ高さの音です（440 Hz）' : `低い音（${LOW} Hz）が ${short(lo)}、高い音（${HIGH} Hz）が ${short(hi)} です`)
  return { mean, size: flat ? 0 : size, lo, hi, samples, notes }
}

const short = (v: number) => String(Number(v.toPrecision(4))).replace('-', '−')

// ---------------------------------------------------------------------------
// 音の列にする
// ---------------------------------------------------------------------------

/** 0〜1 を滑らかに（両端で傾き 0） */
const smooth = (e: number) => e * e * (3 - 2 * e)

/** 点の列を、大きさ 1 までの音の列にして、1 秒ずつ返す */
export async function* render(reader: Reader, plan: Plan): AsyncGenerator<Float32Array<ArrayBuffer>> {
  const s = reader.settings
  const per = perPoint(s)
  const N = plan.samples
  // 短い音は、出し入れも短く
  const ends = Math.max(1, Math.min(FADE, Math.floor((N - 1) / 2)))
  const pitch = s.mode === 'pitch'
  // 高さとして聞く数列は、1 項ごとに短く区切る（同じ高さが続いても数えられる）。1 項が 20 ms より短ければつなげる
  const gap = pitch && s.kind === 'sequence' && per >= 2 * FADE ? Math.min(FADE, per / 4) : 0
  const span = plan.hi - plan.lo

  let out = new Float32Array(Math.min(BLOCK, N))
  let filled = 0
  let i = 0
  let env = 0
  let held = 0
  let phase = 0
  let step = 0
  const full: Float32Array<ArrayBuffer>[] = []

  /** 値 v の高さの、1 点に進む角 */
  const angle = (v: number) => {
    const u = plan.size > 0 ? Math.min(1, Math.max(0, (v - plan.lo) / span)) : 0.5
    return (2 * Math.PI * LOW * (HIGH / LOW) ** u) / RATE
  }
  /** 点 j の受け持ち（値 a。次の点の値 b） */
  const segment = (j: number, a: number, b: number) => {
    const from = Math.round(j * per)
    const to = Math.min(N, Math.round((j + 1) * per))
    // 1 点より細かい数列（1 秒に 44,100 項より多い）は、飛ばす項がある
    const has = !Number.isNaN(a)
    const next = Number.isNaN(b) || s.kind === 'sequence' ? a : b
    if (has && pitch && s.kind === 'sequence') step = angle(a)
    for (; i < to; i++) {
      let y: number
      if (pitch) {
        if (has && s.kind === 'function') step = angle(Number.isFinite(next - a) ? a + ((next - a) * (i - from)) / per : a)
        phase += step
        if (phase > 2 * Math.PI) phase -= 2 * Math.PI
        y = Math.sin(phase)
      } else {
        if (has) held = Math.max(-1, Math.min(1, (a - plan.mean) / plan.size))
        y = held
      }
      // 値の無い所では 10 ms で消え、戻ると 10 ms で出る。1 点だけの抜けでは、ほとんど変わらない
      env = has ? Math.min(1, env + 1 / FADE) : Math.max(0, env - 1 / FADE)
      let g = smooth(env)
      if (gap > 0) g *= smooth(Math.min(1, (i - from) / gap, (to - 1 - i) / gap))
      const end = Math.min(i, N - 1 - i)
      if (end < ends) g *= smooth(end / ends)
      out[filled++] = y * g
      if (filled === out.length) {
        full.push(out)
        out = new Float32Array(Math.min(BLOCK, N - i - 1))
        filled = 0
      }
    }
  }

  let j = 0
  let prev = NaN
  for await (const data of reader.read()) {
    for (let k = 0; k < data.length; k++) {
      if (j > 0) segment(j - 1, prev, data[k])
      prev = data[k]
      j++
    }
    while (full.length > 0) yield full.shift()!
  }
  if (j > 0) segment(j - 1, prev, NaN)
  while (full.length > 0) yield full.shift()!
}

// ---------------------------------------------------------------------------
// 絵（欄の小さな波の形）
// ---------------------------------------------------------------------------

/** 欄に出す波の形: 列ごとの下端・上端（−1〜1）。値の無い列は null */
export class Outline {
  readonly columns: ([number, number] | null)[]
  private total: number
  private k = 0

  constructor(total: number, columns = 120) {
    this.total = total
    this.columns = Array.from({ length: columns }, () => null)
  }

  push(data: Float32Array) {
    const n = this.columns.length
    // 点が列より少なければ、1 点が何列かを受け持つ
    for (let i = 0; i < data.length; i++, this.k++) {
      const v = data[i]
      if (Number.isNaN(v)) continue
      const from = Math.floor((this.k * n) / this.total)
      const to = Math.max(from + 1, Math.floor(((this.k + 1) * n) / this.total))
      for (let c = from; c < to && c < n; c++) {
        const at = this.columns[c]
        if (!at) this.columns[c] = [v, v]
        else {
          if (v < at[0]) at[0] = v
          if (v > at[1]) at[1] = v
        }
      }
    }
  }

  /** 下端 lo・上端 hi を −1・1 にした形 */
  scaled(lo: number, hi: number): ([number, number] | null)[] {
    const mid = (lo + hi) / 2
    const half = (hi - lo) / 2
    const f = (v: number) => (half > 0 ? Math.max(-1, Math.min(1, (v - mid) / half)) : 0)
    return this.columns.map((c) => c && [f(c[0]), f(c[1])])
  }
}

// ---------------------------------------------------------------------------
// 鳴らす
// ---------------------------------------------------------------------------

export type SoundState =
  | { phase: 'computing'; done: number }
  | { phase: 'playing'; seconds: number; outline: ([number, number] | null)[]; notes: string[] }
  | { phase: 'stopped' }
  | { phase: 'failed'; message: string }

let makeContext: () => AudioContext = () => {
  const g = globalThis as unknown as { AudioContext?: typeof AudioContext; webkitAudioContext?: typeof AudioContext }
  const Context = g.AudioContext ?? g.webkitAudioContext
  if (!Context) throw new Error('このブラウザは Web Audio に対応していません')
  try {
    // 1 秒ずつのつなぎ目で変換の雑音が出ないように、列と同じ細かさで開く
    return new Context({ sampleRate: RATE })
  } catch {
    return new Context()
  }
}

/** 音の部品を作る関数を差し替える（テスト用） */
export function setAudioFactory(f: () => AudioContext) {
  makeContext = f
  context = null
}

let context: AudioContext | null = null
/** 音量（0〜1）。初めは小さい。保存しない（人から受け取った図が、いきなり大きな音で鳴らないように） */
let volume = 0.3
let playing: Playing | null = null
let watching = false

/** 耳に合わせた大きさ（音量の 2 乗）。0.3 で 0.09（およそ −21 dB） */
const gainOf = (v: number) => v * v

export const getVolume = () => volume
export function setVolume(v: number) {
  volume = Number.isFinite(v) ? Math.max(0, Math.min(1, v)) : volume
  playing?.volumeChanged()
}

/** 鳴っている音を止める */
export function stopSound() {
  playing?.stop()
}

/** ほかのタブへ移った・ページを離れたときに止める */
function watchPage() {
  if (watching || typeof document === 'undefined') return
  watching = true
  document.addEventListener('visibilitychange', () => {
    if (document.visibilityState === 'hidden') stopSound()
  })
  window.addEventListener('pagehide', stopSound)
}

const wait = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms))

/** 鳴らしている音 1 つ */
export class Playing {
  private over = false
  private master: GainNode | null = null
  private edge: GainNode | null = null
  private sources = new Set<AudioBufferSourceNode>()
  /** 音の初めの時刻（計算が間に合わずに待った分も足す） */
  private startedAt = NaN
  private ctx: AudioContext | null = null
  private report: (s: SoundState) => void
  /** 音の初めの x・項の番号（図の上の、鳴っている所の線に使う） */
  begin = 0

  constructor(report: (s: SoundState) => void) {
    this.report = report
  }

  get stopped() {
    return this.over
  }

  /** 今鳴っている所（秒）。まだ鳴っていなければ 0 */
  position(): number {
    return this.ctx && Number.isFinite(this.startedAt) ? Math.max(0, this.ctx.currentTime - this.startedAt) : 0
  }

  volumeChanged() {
    if (this.ctx && this.master && !this.over) this.master.gain.setTargetAtTime(gainOf(volume), this.ctx.currentTime, 0.02)
  }

  /** 止める（10 ms で滑らかに消す） */
  stop() {
    this.finish({ phase: 'stopped' })
  }

  fail(message: string) {
    this.finish({ phase: 'failed', message })
  }

  private finish(state: SoundState) {
    if (this.over) return
    this.over = true
    if (playing === this) playing = null
    const { ctx, master, edge } = this
    if (ctx && master && this.sources.size > 0) {
      const now = ctx.currentTime
      master.gain.cancelScheduledValues(now)
      master.gain.setTargetAtTime(0, now, 0.003)
      for (const s of this.sources) s.stop(now + 0.03)
    }
    setTimeout(() => {
      edge?.disconnect()
      master?.disconnect()
      // 鳴らしていない間は、音の部品を休ませる（電池）
      if (!playing && ctx && ctx.state === 'running') ctx.suspend().catch(() => {})
    }, 100)
    this.report(state)
  }

  /** 押した手の中で呼ぶ（音の部品を開くのは、ここまで待てない。スマホは押した時しか許さない） */
  open() {
    context ??= makeContext()
    this.ctx = context
    return context.state === 'running' ? Promise.resolve() : context.resume()
  }

  async run(ask: Ask, settings: SoundSettings, opened: Promise<void>) {
    try {
      const reader = new Reader(ask, settings)
      const stats = new Stats()
      const outline = new Outline(reader.total)
      const points = reader.total
      let read = 0
      for await (const data of reader.read()) {
        if (this.over) return
        stats.push(data)
        outline.push(data)
        read += data.length
        this.report({ phase: 'computing', done: Math.min(1, read / points) })
      }
      stats.end()
      const plan = planOf(stats, reader)
      this.begin = reader.first
      await Promise.race([opened, wait(3000)])
      if (this.over) return
      if (this.ctx!.state !== 'running') throw new SoundError('音を出せません（ブラウザが音を止めています）。もう一度押してください')
      const lo = settings.mode === 'pitch' ? plan.lo : plan.mean - plan.size
      const hi = settings.mode === 'pitch' ? plan.hi : plan.mean + plan.size
      const seconds = plan.samples / RATE
      this.report({ phase: 'playing', seconds, outline: outline.scaled(lo, hi), notes: plan.notes })
      await this.feed(render(reader, plan))
      if (!this.over) this.finish({ phase: 'stopped' })
    } catch (e) {
      if (this.over) return
      const why = e instanceof Error ? e.message : String(e)
      this.finish({ phase: 'failed', message: e instanceof SoundError ? why : e instanceof RangeError ? '長すぎて、記憶が足りません。長さ（秒）を短くしてください' : `音にできません: ${why}` })
    }
  }

  /** 音の列を、少し先まで予約しながら渡す。予約した最後の所には、いつも消える形を付けておく（続きが届いたら外す）。計算が遅れても、はねない */
  private async feed(blocks: AsyncGenerator<Float32Array<ArrayBuffer>>) {
    const ctx = this.ctx!
    this.master = ctx.createGain()
    this.master.gain.value = gainOf(volume)
    this.master.connect(ctx.destination)
    this.edge = ctx.createGain()
    this.edge.connect(this.master)
    const edge = this.edge.gain
    const fade = FADE / RATE
    let end = NaN
    let first = true
    for await (const block of blocks) {
      if (this.over) return
      const length = block.length / RATE
      const buffer = ctx.createBuffer(1, block.length, RATE)
      buffer.copyToChannel(block, 0)
      const source = ctx.createBufferSource()
      source.buffer = buffer
      source.connect(this.edge)
      let at = end
      const now = ctx.currentTime
      if (first) {
        at = now + 0.05
        this.startedAt = at
        first = false
      } else if (at - fade > now + 0.02) {
        // 間に合った: 前の終わりの、消える形を外す
        edge.cancelScheduledValues(at - fade - 0.001)
        edge.setValueAtTime(1, at - fade - 0.001)
      } else {
        // 間に合わなかった: 静かになってから、続きを出し直す
        at = Math.max(now, end) + 0.05
        this.startedAt += at - end
        edge.setValueAtTime(0, at)
        edge.linearRampToValueAtTime(1, at + Math.min(fade, length / 2))
      }
      end = at + length
      edge.setValueAtTime(1, Math.max(at + Math.min(fade, length / 2), end - fade))
      edge.linearRampToValueAtTime(0, end)
      this.sources.add(source)
      source.onended = () => {
        this.sources.delete(source)
        source.disconnect()
      }
      source.start(at)
      while (!this.over && end - ctx.currentTime > AHEAD) await wait(100)
      if (this.over) return
    }
    while (!this.over && ctx.currentTime < end) await wait(Math.max(10, Math.min(100, (end - ctx.currentTime) * 1000)))
  }
}

/** 鳴らす。前の音は止まる。押した手の中で呼ぶ。変わったことは report に届く */
export function playSound(ask: Ask, settings: SoundSettings, report: (s: SoundState) => void): Playing {
  stopSound()
  watchPage()
  const p = new Playing(report)
  playing = p
  let opened: Promise<void>
  try {
    opened = p.open()
    opened.catch(() => {})
  } catch (e) {
    p.fail(`音を出せません（${e instanceof Error ? e.message : String(e)}）`)
    return p
  }
  report({ phase: 'computing', done: 0 })
  void p.run(ask, settings, opened)
  return p
}
