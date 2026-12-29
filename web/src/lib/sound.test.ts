// sound.ts（音で聞く。文書 25 の FV9）のテスト。実行: npm test -- sound
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { existsSync, readFileSync } from 'node:fs'
import { latexToText } from './latex.ts'
import {
  type Ask, fingerprint, getVolume, HIGH, LOW, Outline, type Plan, planOf, Playing, playSound, RATE, Reader, render, setAudioFactory, SLOW, setVolume,
  type SoundSettings, soundSettings, type SoundState, speedKey, Stats, stopSound,
} from './sound.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const ok = (name: string, cond: boolean, note: unknown = '') => check(`${name} ${note}`, cond, true)

const wave = (more: Partial<SoundSettings> = {}): SoundSettings => ({ kind: 'function', mode: 'wave', from: 0, seconds: 2, speed: 1, ...more })
const notes = (more: Partial<SoundSettings> = {}): SoundSettings => ({ kind: 'sequence', mode: 'pitch', seconds: 2, speed: 8, ...more })

/** JS の関数を、計算エンジンの代わりにする（頼みの文も残す） */
function askOf(f: (x: number) => number) {
  const asked: string[] = []
  const ask: Ask = async (_, args) => {
    asked.push(args)
    const [a, b, n] = args.split(',').map(Number)
    const step = n > 1 ? (b - a) / (n - 1) : 0
    return { head: {}, data: Float32Array.from({ length: n }, (_, k) => f(a + step * k)) }
  }
  return { ask, asked }
}
/** 番号 first〜last の項を返す数列 */
function askSeq(f: (k: number) => number, first = 0, last = Infinity): Ask {
  return async (_, args) => {
    const [a, b, n] = args.split(',').map(Number)
    const out: number[] = []
    let k = Math.max(a, first)
    for (; k <= Math.min(b, last) && out.length < n; k++) out.push(f(k))
    return { head: { from: Math.max(a, first), to: k - 1 }, data: Float32Array.from(out) }
  }
}
/** 音の列の全部 */
async function sound(ask: Ask, s: SoundSettings): Promise<{ y: Float32Array; plan: Plan; lengths: number[] }> {
  const reader = new Reader(ask, s)
  const stats = new Stats()
  for await (const d of reader.read()) stats.push(d)
  stats.end()
  const plan = planOf(stats, reader)
  const parts: Float32Array[] = []
  for await (const b of render(reader, plan)) parts.push(b)
  const y = new Float32Array(parts.reduce((n, p) => n + p.length, 0))
  let at = 0
  for (const p of parts) {
    y.set(p, at)
    at += p.length
  }
  return { y, plan, lengths: parts.map((p) => p.length) }
}
const failure = async (p: Promise<unknown>) => p.then(() => '', (e: Error) => e.message)
const peak = (y: Float32Array) => y.reduce((m, v) => Math.max(m, Math.abs(v)), 0)
/** となりの点との差の最大（はねの大きさ） */
function biggestStep(y: Float32Array, from = 0, to = y.length) {
  let m = 0
  for (let i = Math.max(1, from); i < to; i++) m = Math.max(m, Math.abs(y[i] - y[i - 1]))
  return m
}
/** 決まり: 有限・大きさ 1 以下・両端が 0・始めと終わりの 1 ms は小さい */
function safe(name: string, y: Float32Array) {
  ok(`${name}: 有限`, y.every(Number.isFinite))
  ok(`${name}: 大きさ 1 以下`, peak(y) <= 1, peak(y))
  check(`${name}: 両端`, [Math.abs(y[0]), Math.abs(y[y.length - 1])], [0, 0])
  const edge = (i: number) => Math.max(Math.abs(y[i]), Math.abs(y[y.length - 1 - i]))
  if (y.length > 2000) ok(`${name}: 両端の 1 ms`, Array.from({ length: 44 }, (_, i) => edge(i)).every((v) => v < 0.04))
}
/** 平均を 0 と見たときの、上向きに横切る回数 */
const crossings = (y: Float32Array, from = 0, to = y.length) => {
  let n = 0
  for (let i = from + 1; i < to; i++) if (y[i - 1] < 0 && y[i] >= 0) n++
  return n
}

// 1. 設定を読む
check('関数の既定', soundSettings(undefined, 'function'), { kind: 'function', mode: 'wave', from: 0, seconds: 2, speed: 1 })
check('数列の既定', soundSettings({}, 'sequence'), { kind: 'sequence', mode: 'pitch', seconds: 2, speed: 8 })
check('数列を波として', soundSettings({ soundMode: 'wave', soundTerms: 3 }, 'sequence').speed, 8000)
check('設定の値', soundSettings({ soundMode: 'pitch', soundFrom: -3, soundSeconds: 5, soundSpeed: '0.5' }, 'function'), { kind: 'function', mode: 'pitch', from: -3, seconds: 5, speed: 0.5 })
check('壊れた値は既定', soundSettings({ soundMode: 'x', soundFrom: 'a', soundSeconds: '', soundSpeed: true }, 'function'), soundSettings({}, 'function'))
check('速さの鍵', [speedKey('function', 'pitch'), speedKey('sequence', 'pitch'), speedKey('sequence', 'wave')], ['soundSpeed', 'soundTerms', 'soundTermsWave'])

// 2. 441 Hz の波: 零点の間隔がちょうど 50 点（44,100 ÷ 882）
{
  const { ask, asked } = askOf((x) => Math.sin(2 * Math.PI * 441 * x))
  const { y, plan, lengths } = await sound(ask, wave())
  check('2 秒の点の数', [y.length, plan.samples, lengths], [88200, 88200, [44100, 44100]])
  // 出し入れの 10 ms の外で見る（450〜87,750 点の (87750 − 450)/50 + 1 個）
  const zeros = [...y.keys()].filter((i) => i >= 445 && i <= 87755 && Math.abs(y[i]) < 1e-6)
  check('零点の間隔', [zeros.length, zeros[0], zeros.every((z, k) => k === 0 || z - zeros[k - 1] === 50)], [1747, 450, true])
  safe('441 Hz', y)
  ok('大きさを 1 にそろえる', peak(y) > 0.9999)
  check('気づき', plan.notes, [])
  // 覚えた分は頼み直さない。区切りのつなぎ目も、もとの波のまま
  check('頼みの数', asked.length, 2)
  ok('つなぎ目', [43000, 44099, 44100, 44101, 60000].every((i) => Math.abs(y[i] - Math.sin((2 * Math.PI * i) / 100)) < 1e-4))
}

// 3. 大きさをそろえる: 小さい波・大きい波・ずれた波は同じ音になる
for (const [name, f] of [
  ['小さい波', (x: number) => 1e-3 * Math.sin(2 * Math.PI * 441 * x)],
  ['大きい波', (x: number) => 1e6 * Math.sin(2 * Math.PI * 441 * x)],
  ['ずれた波', (x: number) => 5 + 2 * Math.sin(2 * Math.PI * 441 * x)],
] as const) {
  const { y } = await sound(askOf(f).ask, wave())
  safe(name, y)
  ok(`${name}は同じ音`, [1025, 30012, 70061].every((i) => Math.abs(y[i] - Math.sin((2 * Math.PI * i) / 100)) < 1e-3), y[1025])
}

// 4. うなり: 441 と 444 の和は、1 秒に 3 回消える（和 = 2 sin(2π442.5x) cos(2π1.5x) なので x = 1/6, 1/2, 5/6）
{
  const { y } = await sound(askOf((x) => Math.sin(2 * Math.PI * 441 * x) + Math.sin(2 * Math.PI * 444 * x)).ask, wave())
  safe('うなり', y)
  const loud = Array.from({ length: 200 }, (_, k) => peak(y.subarray(k * 441, (k + 1) * 441)))
  let dips = 0
  for (let k = 0; k < 200; k++) if (loud[k] < 0.1 && (k === 0 || loud[k - 1] >= 0.1)) dips++
  // 2 秒に 6 回と、終わりの滑らかな消え方のほかは小さくならない
  check('うなりの数', dips, 6)
  check('消える所', [1 / 6, 1 / 2, 5 / 6].map((t) => loud[Math.floor(t * 100)] < 0.1), [true, true, true])
}

// 5. 危ない列: 無限大・跳び・値の無い所・巨大な値
{
  const tan = await sound(askOf((x) => Math.tan(Math.PI * 441 * x)).ask, wave())
  safe('tan', tan.y)
  ok('tan は聞こえる大きさ', Math.sqrt(tan.y.reduce((s, v) => s + v * v, 0) / tan.y.length) > 0.05)
  ok('tan の知らせ', tan.plan.notes.some((n) => n.includes('切りつめ')), tan.plan.notes)
  // 1/(x − 1): 1 で無限大。ちょうど無限大の点があっても、有限で、1 を超えない
  const pole = await sound(askOf((x) => 1 / (x - 1)).ask, wave())
  safe('1/(x − 1)', pole.y)
  const inf = await sound(askOf((x) => (Math.round(x * 44100) % 1000 === 7 ? Infinity : Math.sin(2 * Math.PI * 441 * x))).ask, wave())
  safe('無限大の混ざる波', inf.y)
  ok('無限大の横の波は元の大きさ', peak(inf.y.subarray(20010, 20500)) > 0.99)
  const saw = await sound(askOf((x) => 220 * x - Math.floor(220 * x)).ask, wave())
  safe('のこぎり波', saw.y)
  ok('のこぎり波は 0 を真ん中に', Math.abs(saw.y.reduce((s, v) => s + v, 0) / saw.y.length) < 0.01)
  const huge = await sound(askOf((x) => 1e37 * Math.sin(2 * Math.PI * 441 * x)).ask, wave())
  safe('巨大な値', huge.y)
  // 0.5〜1 秒に値が無い波: 値が無くなる所と戻る所で、もとの波の 1 点の差（2π/100）より大きくはねない
  const gap = await sound(askOf((x) => (x > 0.5025 && x < 1 ? NaN : Math.cos(2 * Math.PI * 441 * x))).ask, wave())
  safe('値の無い所', gap.y)
  ok('値の無い所ではねない', biggestStep(gap.y) < 0.075, biggestStep(gap.y))
  ok('値の無い所は無音', peak(gap.y.subarray(23000, 44000)) === 0)
  ok('戻る', peak(gap.y.subarray(45000, 46000)) > 0.99)
  check('値の無い所の知らせ', gap.plan.notes, ['値の無い所は、音も無くなります'])
  // 1 点だけの抜けは、音がほとんど変わらない
  const hole = await sound(askOf((x) => (Math.round(x * 44100) === 30000 ? NaN : Math.sin(2 * Math.PI * 441 * x))).ask, wave())
  ok('1 点の抜け', biggestStep(hole.y) < 0.13 && peak(hole.y.subarray(29990, 30100)) > 0.98)
  // 0 の中に 1 点だけの刻み音
  const click = await sound(askOf((x) => (Math.round(x * 44100) % 4410 === 2205 ? 3 : 0)).ask, wave())
  safe('刻み音', click.y)
  ok('刻み音は切りつめない', click.y[2205 + 4410] > 0.99 && Math.abs(click.y[3000]) < 0.01, click.y[6615])
  // 乱れた列に「切りつめた」と言わない
  let r = 0.3
  const noise = await sound(async (_, a) => ({ head: {}, data: Float32Array.from({ length: Number(a.split(',')[2]) }, () => (r = 3.99 * r * (1 - r))) }), wave())
  safe('乱れた列', noise.y)
  check('乱れた列の知らせ', noise.plan.notes, [])
}

// 6. 音にならないとき・聞こえないとき: 理由の文
check('値が無い', await failure(sound(askOf(() => NaN).ask, wave())), 'この範囲には実数の値が無いので、音にできません。始まりの x か長さを変えてください')
check('一定', await failure(sound(askOf(() => 3).ask, wave())), '値が一定なので、波になりません（音は値の揺れです）')
check('丸めの揺れだけ', await failure(sound(askOf((x) => 3 + 1e-9 * Math.sin(1e4 * x)).ask, wave())), '値が一定なので、波になりません（音は値の揺れです）')
check('長さ 0', await failure(sound(askOf(Math.sin).ask, wave({ seconds: 0 }))), '長さ（秒）は、0 より大きい数にしてください')
check('速さが負', await failure(sound(askOf(Math.sin).ask, wave({ speed: -1 }))), '1 秒に進む数は、0 より大きい数にしてください')
for (const [name, f, want] of [
  ['x²', (x: number) => x * x, '（今はほとんど揺れません。'],
  ['5 Hz', (x: number) => Math.sin(2 * Math.PI * 5 * x), '（今は1 秒に 5 回ほどの揺れです。'],
] as const) {
  const { y, plan } = await sound(askOf(f).ask, wave())
  safe(name, y)
  ok(`${name} は聞こえない知らせ`, plan.notes.length === 1 && plan.notes[0].startsWith(SLOW) && plan.notes[0].includes(want), plan.notes)
}
check('25 Hz は知らせない', (await sound(askOf((x) => Math.sin(2 * Math.PI * 25 * x)).ask, wave())).plan.notes, [])

// 7. 高さとして: 値の一番小さい所が 220 Hz、大きい所が 880 Hz。間は音程の比
{
  const { y, plan } = await sound(askOf((x) => (x < 1 ? 0 : 1)).ask, wave({ mode: 'pitch' }))
  safe('高さ', y)
  check('低い音と高い音（0.5 秒の揺れの数）', [crossings(y, 4460, 4460 + 22050), crossings(y, 50000, 50000 + 22050)], [LOW / 2, HIGH / 2])
  check('高さの知らせ', plan.notes, ['低い音（220 Hz）が 0、高い音（880 Hz）が 1 です'])
  // 高さが跳んでも、波はつながっている（880 Hz の 1 点の差は 2π·880/44100 = 0.125）
  ok('高さの跳びではねない', biggestStep(y) < 0.126, biggestStep(y))
  const flat = await sound(askOf(() => 7).ask, wave({ mode: 'pitch' }))
  check('一定の高さ', [crossings(flat.y, 4410, 4410 + 44100), flat.plan.notes], [440, ['値が一定なので、同じ高さの音です（440 Hz）']])
  // −3〜−1 の真ん中 −2 は、比で真ん中の 440 Hz
  const mid = await sound(askOf((x) => (x < 0.5 ? -3 : x < 1 ? -1 : -2)).ask, wave({ mode: 'pitch' }))
  check('比で真ん中', crossings(mid.y, 50000, 50000 + 22050), 220)
  const part = await sound(askOf((x) => (x > 0.5 && x < 1 ? NaN : x === 0 ? Infinity : x)).ask, wave({ mode: 'pitch' }))
  safe('値の無い所のある高さ', part.y)
  ok('高さでも、値の無い所ははねない', biggestStep(part.y) < 0.126 && peak(part.y.subarray(23000, 44000)) === 0, biggestStep(part.y))
}

// 8. 数列: 1 秒に 8 項。項ごとに区切る。初めの番号・途中で終わる数列
{
  const { y, plan, lengths } = await sound(askSeq((k) => k % 2, 1), notes())
  safe('数列', y)
  check('数列の長さ', [y.length, lengths, plan.lo, plan.hi], [88200, [44100, 44100], 0, 1])
  const len = 44100 / 8
  // 1 番（値 1）が 880 Hz、2 番（値 0）が 220 Hz: 0.1 秒の揺れの数
  const count = (j: number) => crossings(y, Math.round(j * len) + 500, Math.round(j * len) + 500 + 4410)
  ok('項の高さ', Math.abs(count(0) - 88) <= 1 && Math.abs(count(1) - 22) <= 1 && Math.abs(count(14) - 88) <= 1, [count(0), count(1)])
  ok('項の境目は静か', [1, 2, 15].every((j) => peak(y.subarray(Math.round(j * len) - 8, Math.round(j * len) + 8)) < 0.01))
  ok('数列ではねない', biggestStep(y) < 0.14, biggestStep(y))
  const short = await sound(askSeq((k) => k, 0, 5), notes())
  check('途中で終わる', short.y.length, Math.round((6 * 44100) / 8))
  safe('途中で終わる', short.y)
  check('項が無い', await failure(sound(askSeq((k) => k, 0, 5), notes({ from: 9 }))), 'この範囲には実数の値が無いので、音にできません。始まりの番号か長さを変えてください')
  // 初めの番号がずっと先・波として（1 項が 1 点。頼みは 1,000 項ずつ）
  const far = await sound(askSeq((k) => Math.sin((2 * Math.PI * k) / 100), 300), notes({ mode: 'wave', speed: 44100, seconds: 4400 / 44100 }))
  check('波として', [far.y.length, far.y.slice(1000, 3000).every((v, i) => Math.abs(v - Math.sin((2 * Math.PI * (300 + 1000 + i)) / 100)) < 1e-3)], [4400, true])
  // 1 秒に 100 項（1 項 10 ms）は、区切らずにつなげる
  const fast = await sound(askSeq((k) => k % 3), notes({ speed: 100 }))
  safe('速い数列', fast.y)
  ok('速い数列はつながる', Array.from({ length: 100 }, (_, k) => peak(fast.y.subarray(10000 + k * 200, 10200 + k * 200))).every((v) => v > 0.9))
  // 1 秒に 100,000 項（1 点より細かい）でも壊れない
  safe('細かすぎる数列', (await sound(askSeq((k) => Math.sin(k / 50)), notes({ mode: 'wave', speed: 100000, seconds: 0.2 }))).y)
}

// 9. 短い音・長い音
for (const seconds of [0.00001, 0.0001, 0.005, 0.02]) {
  const { y } = await sound(askOf((x) => Math.cos(2 * Math.PI * 5000 * x) + x).ask, wave({ seconds }))
  safe(`${seconds} 秒`, y)
}
{
  const { ask, asked } = askOf((x) => Math.sin(2 * Math.PI * 441 * x))
  const reader = new Reader(ask, wave({ seconds: 1000 }))
  let n = 0
  for await (const d of reader.read()) n += d.length
  // 2 回目: 覚えた 10 分は頼み直さず、残りの 400 秒だけ
  const first = asked.length
  let again = 0
  for await (const d of reader.read()) again += d.length
  check('1000 秒', [n, again, first, asked.length - first], [44100000, 44100000, 1000, 400])
}

// 10. 波の形: 列の数・値の無い列
{
  const o = new Outline(8, 4)
  o.push(Float32Array.from([0, 1, 2, 3]))
  o.push(Float32Array.from([NaN, NaN, -1, 1]))
  check('波の形', o.scaled(-1, 3), [[-0.5, 0], [0.5, 1], null, [-1, 0]])
  const few = new Outline(2, 4)
  few.push(Float32Array.from([1, 2]))
  check('点が列より少ない', few.columns, [[1, 1], [1, 1], [2, 2], [2, 2]])
}

// 11. 鳴らす。音の部品の代わりを使い、時刻は 1 ms ごとに進む本物の時計
type Event = ['set' | 'line' | 'target', number, number]
class Param {
  value = 1
  events: Event[] = []
  setValueAtTime(v: number, t: number) {
    this.events.push(['set', v, t])
  }
  linearRampToValueAtTime(v: number, t: number) {
    this.events.push(['line', v, t])
  }
  setTargetAtTime(v: number, t: number) {
    this.events.push(['target', v, t])
  }
  cancelScheduledValues(t: number) {
    this.events = this.events.filter((e) => e[2] < t)
  }
}
interface Source {
  at: number
  stop: number
  data: Float32Array
}
let made = 0
class Fake {
  state = 'suspended'
  allowed: boolean
  t0 = 0
  gains: Param[] = []
  sources: Source[] = []
  destination = {}
  constructor(allowed = true) {
    made++
    this.allowed = allowed
  }
  get currentTime() {
    return this.state === 'running' ? (Date.now() - this.t0) / 1000 : 0
  }
  resume() {
    if (this.allowed) {
      if (this.state !== 'running') this.t0 = Date.now()
      this.state = 'running'
    }
    return this.allowed ? Promise.resolve() : new Promise<void>(() => {})
  }
  suspend() {
    this.state = 'suspended'
    return Promise.resolve()
  }
  createGain() {
    const gain = new Param()
    this.gains.push(gain)
    return { gain, connect() {}, disconnect() {} }
  }
  createBuffer(_: number, n: number) {
    const data = new Float32Array(n)
    return { data, copyToChannel: (d: Float32Array) => data.set(d) }
  }
  createBufferSource() {
    const s: Source = { at: NaN, stop: Infinity, data: new Float32Array(0) }
    this.sources.push(s)
    return {
      set buffer(b: { data: Float32Array }) {
        s.data = b.data
      },
      connect() {},
      disconnect() {},
      start: (at: number) => (s.at = at),
      stop: (at: number) => (s.stop = Math.min(s.stop, at)),
    }
  }
}
let fake = new Fake()
made = 0
const install = (allowed = true) => setAudioFactory(() => (fake = new Fake(allowed)) as unknown as AudioContext)
const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms))
async function until(cond: () => boolean, ms = 8000) {
  for (let t = 0; t < ms && !cond(); t += 10) await sleep(10)
  return cond()
}
const sine = askOf((x) => Math.sin(2 * Math.PI * 441 * x)).ask
const start = (ask: Ask, s: SoundSettings) => {
  const states: SoundState[] = []
  const p: Playing = playSound(ask, s, (x) => states.push(x))
  return { p, states, last: () => states[states.length - 1] }
}

install()
check('押すまで作らない', made, 0)
{
  const a = start(sine, wave({ seconds: 0.2 }))
  // 押した手の中で（待たずに）作る
  check('押したら 1 つ', made, 1)
  ok('鳴り終わる', await until(() => a.last().phase === 'stopped'))
  check('知らせの順', [...new Set(a.states.map((s) => s.phase))], ['computing', 'playing', 'stopped'])
  check('予約した音', [fake.sources.length, fake.sources[0].data.length], [1, 8820])
  ok('初めの音量は小さい', fake.gains[0].value <= 0.1 && fake.gains[0].value > 0, fake.gains[0].value)
  await sleep(150)
  check('鳴り終わると休む', fake.state, 'suspended')
}
{
  // 長い音: 先を少しだけ予約する。区切りはすき間なく並び、続きのある所には消える形が無い
  const a = start(sine, wave({ seconds: 30 }))
  ok('鳴る', await until(() => a.last().phase === 'playing'))
  check('2 回目も同じ部品', made, 1)
  const sources = fake.sources.slice(1)
  await sleep(50)
  const now = fake.sources.slice(1)
  ok('先まで予約し過ぎない', now.length >= 3 && now.length <= 5, now.length)
  ok('すき間が無い', now.every((s, k) => k === 0 || Math.abs(s.at - now[k - 1].at - 1) < 1e-9))
  const end = now[now.length - 1].at + 1
  const edge = fake.gains[3].events
  check('消えるのは、予約した最後だけ', edge.filter((e) => e[1] === 0).map((e) => [e[0], Math.abs(e[2] - end) < 1e-9]), [['line', true]])
  ok('位置', a.p.position() > 0 && a.p.position() < 0.5, a.p.position())
  // 別の行を鳴らすと、前は止まる
  const b = start(sine, wave({ seconds: 30 }))
  check('前は止まる', [a.last().phase, a.p.stopped], ['stopped', true])
  ok('前の音は全部止める', fake.sources.slice(1, 1 + now.length).every((s) => s.stop < Infinity) && sources.length > 0)
  ok('消してから止める', fake.gains[2].events.some((e) => e[0] === 'target' && e[1] === 0))
  await until(() => b.last().phase === 'playing')
  await sleep(150)
  check('次が鳴っていれば休まない', fake.state, 'running')
  setVolume(5)
  check('音量は 1 まで', getVolume(), 1)
  setVolume(0.5)
  setVolume(NaN)
  check('音量', [getVolume(), fake.gains[4].events[fake.gains[4].events.length - 1].slice(0, 2)], [0.5, ['target', 0.25]])
  stopSound()
  check('止める', b.last().phase, 'stopped')
  const count = fake.sources.length
  await sleep(300)
  check('止めた後は足さない', [fake.sources.length, b.states.filter((s) => s.phase === 'stopped').length], [count, 1])
}
{
  // 計算が遅いとき（10 分より先は計算し直すので、鳴らしている間に遅れることがある）: 静かになってから、出し直す
  install()
  const p = new Playing(() => {})
  void p.open()
  const block = (n: number) => new Float32Array(n)
  async function* late() {
    yield block(4410)
    await sleep(300)
    yield block(4410)
  }
  await (p as unknown as { feed: (b: AsyncGenerator<Float32Array>) => Promise<void> }).feed(late())
  const [a, b] = fake.sources
  ok('遅れたら後ろへ', b.at > a.at + 0.1 + 0.1, b.at - a.at)
  const e = fake.gains[1].events
  ok('遅れる前に消えている', e.some((x) => x[0] === 'line' && x[1] === 0 && Math.abs(x[2] - (a.at + 0.1)) < 1e-9), e)
  ok('続きは 0 から', e.some((x) => x[0] === 'set' && x[1] === 0 && x[2] === b.at), e)
  ok('位置は音に合う', Math.abs(p.position() - 0.2) < 0.1, p.position())
  p.stop()
}
{
  // 計算の途中で止める
  install()
  let asks = 0
  const slow: Ask = async (w, a) => {
    asks++
    await sleep(20)
    return sine(w, a)
  }
  const a = start(slow, wave({ seconds: 100 }))
  await sleep(100)
  a.p.stop()
  const at = asks
  await sleep(150)
  check('計算も止まる', [a.last().phase, asks - at <= 1, fake.sources.length], ['stopped', true, 0])
}
{
  // 音が使えない環境
  setAudioFactory(() => {
    throw new Error('このブラウザは Web Audio に対応していません')
  })
  const a = start(sine, wave())
  check('音を出せません', a.last(), { phase: 'failed', message: '音を出せません（このブラウザは Web Audio に対応していません）' })
  // 部品はあるが、ブラウザが音を許さない
  install(false)
  const b = start(sine, wave())
  await until(() => b.last().phase === 'failed')
  check('止められている', b.last(), { phase: 'failed', message: '音を出せません（ブラウザが音を止めています）。もう一度押してください' })
  // 計算エンジンの誤りの文を伝える
  install()
  const c = start(async () => { throw new Error('この行は 1 変数の関数ではないので、値の列にできません') }, wave())
  await until(() => c.last().phase === 'failed')
  check('計算の誤り', c.last(), { phase: 'failed', message: '音にできません: この行は 1 変数の関数ではないので、値の列にできません' })
}

// 12. 本物の計算エンジンで。WASM を作っていなければ飛ばす（CI は先に作る）
const wasm = new URL('../wasm-core/graph_core_bg.wasm', import.meta.url)
if (!existsSync(wasm)) console.log('sound: WASM が無いので、計算エンジンとのつなぎは飛ばした（npm run wasm -- --fast）')
else {
  const api = await import('../wasm-core/graph_core.js')
  await api.default({ module_or_path: readFileSync(wasm) })
  /** 図の行（LaTeX）の最後の行を鳴らす。Worker と同じ手順 */
  const engine = (rows: string[], params: Record<string, number> = {}): Ask => async (what, args) => {
    const lines = rows.map((r) => latexToText(r))
    api.definitions(lines.join('\n'))
    api.view_settings('')
    const r = api.view_ask(what, args, lines[lines.length - 1], Object.keys(params).join(','), new Float64Array(Object.values(params).flatMap((v) => [v, 0])))
    const out = { head: JSON.parse(r.head()), data: r.take_data() }
    r.free()
    return out
  }
  const run = (rows: string[], s: SoundSettings, params?: Record<string, number>) => sound(engine(rows, params), s)

  const a441 = await run([String.raw`y=\sin\left(2\pi\cdot441x\right)`], wave())
  const zeros = [...a441.y.keys()].filter((i) => i >= 445 && i <= 87755 && Math.abs(a441.y[i]) < 1e-6)
  check('計算エンジンの 441 Hz', [zeros.length, zeros[0], zeros.every((z, k) => k === 0 || z - zeros[k - 1] === 50)], [1747, 450, true])
  const beat = await run([String.raw`y=\sin(2\pi\cdot441x)+\sin(2\pi\cdot444x)`], wave())
  safe('計算エンジンのうなり', beat.y)
  check('うなりの消える所', [1 / 6, 1 / 2, 5 / 6, 1.5].map((t) => peak(beat.y.subarray(t * 44100 - 200, t * 44100 + 200)) < 0.05), [true, true, true, true])
  const chord = await run([String.raw`y=\sin(2\pi\cdot264x)+\sin(2\pi\cdot330x)+\sin(2\pi\cdot396x)`], wave())
  safe('和音', chord.y)
  // 264 : 330 : 396 = 4 : 5 : 6 なので、1/66 秒ごとに同じ形
  // 66 × 11 = 726 なので、11 周期がちょうど 7,350 点
  ok('和音はくり返す', [20000, 20033, 30001].every((i) => Math.abs(chord.y[i] - chord.y[i + 7350]) < 1e-3) && peak(chord.y) > 0.9999)
  const saw = await run([String.raw`y=220x-\left\lfloor220x\right\rfloor`], wave())
  safe('計算エンジンののこぎり波', saw.y)
  check('のこぎり波の知らせ', saw.plan.notes, [])
  // スライダー k の値で高さが変わる
  const tone = (k: number) => run(['f(x)=\\sin(2\\pi kx)'], wave(), { k })
  check('スライダー', [crossings((await tone(300)).y, 4430, 48530), crossings((await tone(600)).y, 4430, 48530)], [300, 600])
  const s300 = await fingerprint(engine(['f(x)=\\sin(2\\pi kx)'], { k: 300 }), wave())
  ok('変わったことが分かる', s300 !== (await fingerprint(engine(['f(x)=\\sin(2\\pi kx)'], { k: 301 }), wave())))
  check('変わらなければ同じ', s300, await fingerprint(engine(['f(x)=\\sin(2\\pi kx)'], { k: 300 }), wave()))
  // ほかの行の関数を使う
  const used = await run(['g(x)=e^{-3x}', String.raw`y=g(x)\sin(2\pi\cdot440x)`], wave())
  safe('減る音', used.y)
  ok('減る', peak(used.y.subarray(0, 4410)) > 0.7 && peak(used.y.subarray(70000)) < 0.01)
  // 値の無い所: √ の中が負・0 で割る
  const root = await run([String.raw`y=\sqrt{\sin(2\pi\cdot300x)}`], wave())
  safe('半分だけ値のある波', root.y)
  check('値の無い所の知らせ', root.plan.notes, ['値の無い所は、音も無くなります'])
  const log = await run([String.raw`y=\ln(x-5)`], wave()).catch((e) => e.message)
  check('値が無い式', log, 'この範囲には実数の値が無いので、音にできません。始まりの x か長さを変えてください')
  safe('1/x', (await run([String.raw`y=\frac{1}{x}`], wave())).y)
  safe('tan の行', (await run([String.raw`y=\tan(1000x)`], wave())).y)
  safe('場合分け', (await run([String.raw`y=\begin{cases}\sin(3000x)&x<1\\3\sin(2000x)&x\ge1\end{cases}`], wave())).y)
  safe('Σ', (await run([String.raw`y=\sum_{k=1}^{10}\frac{\sin(2\pi\cdot220kx)}{k}`], wave())).y)
  // 数列: 漸化式・一般項・フィボナッチ
  const logistic = [String.raw`x_{n+1}=rx_n(1-x_n)`]
  const two = await run(logistic, notes(), { r: 3.2, x1: 0.2 })
  safe('ロジスティック写像', two.y)
  ok('2 つの高さを行き来', two.y.length === 88200 && two.plan.lo > 0.19 && two.plan.hi < 0.85, [two.plan.lo, two.plan.hi])
  safe('乱れた列を波として', (await run(logistic, notes({ mode: 'wave', speed: 44100, seconds: 0.2 }), { r: 3.99, x1: 0.2 })).y)
  // 漸化式を、値が初項の丸めに左右されて決められない所（10,000 項の先）まで頼むと、そこまでを鳴らして知らせる
  const cut = await run(logistic, notes({ mode: 'wave', speed: 8000 }), { r: 3.99, x1: 0.2 })
  safe('途中までの漸化式', cut.y)
  ok('途中までの長さ', cut.y.length > 44100 && cut.y.length < 1.4 * 44100, cut.y.length)
  ok('途中までの知らせ', /^初めの (9|10),\d{3} 項までです（x_\d+ は、初項の丸め/.test(cut.plan.notes[0]), cut.plan.notes)
  const square = await run([String.raw`a_n=n^2`], notes({ from: 1, seconds: 1 }))
  check('一般項', [square.plan.lo, square.plan.hi, square.y.length], [1, 64, 44100])
  // 2,000 項より長い数列も、途中で切れない
  const long = await run([String.raw`a_n=\sin(\frac{2\pi n}{100})`], notes({ mode: 'wave', speed: 44100, seconds: 4400 / 44100, from: 0 }))
  ok('4,400 項', long.y.length === 4400 && Math.abs(long.y[3025] - 1) < 1e-3, [long.y.length, long.y[3025]])
}

if (failures > 0) {
  console.log(`sound: ${failures} 件の失敗`)
  // @ts-expect-error node の process
  process.exit(1)
}
console.log('sound: すべて通った')
// @ts-expect-error node の process（代わりの部品の時計が残っていても終わる）
process.exit(0)
