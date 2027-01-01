<script lang="ts">
  // 4 次元以上の行の、隠れた座標の一覧と、影・断面の並べ見（文書 44 の CN9・CN10。中身は shadowSection.ts）。
  // 式の下の「断面 w = 0.6」「影（…）」の行を押すと開く。グラフの左下に重ねるので、式の一覧の位置は動かない
  import { playFromStart } from './playWords'
  import { onDestroy, untrack } from 'svelte'
  import EditableValue from './EditableValue.svelte'
  import PairPane from './PairPane.svelte'
  import ShadowPane from './ShadowPane.svelte'
  import SliceEnds from './SliceEnds.svelte'
  import { cutPair, fullPoints, pairsOf, planesOf, roundCuts, samplingText, setText, solveSetSteps, tupleText, type Batch, type HiddenSet } from './hiddenSets'
  import { coordName, niceStep, pairs, prettyName, rotDims } from './params'
  import { partnerAngle, rateKey, twinPlanes, type Plane } from './rotationPlay'
  import { BLANK_TEXT, blankOf, coordStates, cornersOf, currentNormal, cutShape, evenCuts, normalText, raysHit, shadowRequest, shapeOf, turnTo, unturn, valuesOver, type Hit, type P3, type Shape } from './shadowSection'
  import type { Fiber, Op } from './fiber'
  import { meet } from './shadowConditions'
  import { beyond, isSystem, solveRules, systemSpot, type Rule } from './shadowSystem'
  import { changeText, cutText, fiberAt, fiberParts, findChanges, levelSigns, meshSign, niceBelow, onSection, spotAt, stations, STOP_SECONDS, tidyPoint, valueText, walkOn, WHOLE, within, type Field, type Part, type Spot, type Walk } from './shadowWalk'
  import { savedShadow, type ShadowState } from './shadowState'
  import type { SliceEndsHost } from './sliceRange'
  import type { Domain, PlotRequest, PlotResponse } from './types'

  interface Condition { op: Op | 'ℤ'; plane: (p: readonly number[], u: readonly number[], v: readonly number[], at: [number, number][]) => (number | null)[] | null }
  interface Props {
    index: number
    /** この行の最後の描く依頼（式・定義・スライダーの値・回転） */
    base: PlotRequest
    axes: readonly [number, number, number]
    /** 今の断面の値（座標の番号順） */
    slice: readonly number[]
    ranged: readonly number[]
    range: readonly [number, number]
    /** その範囲を書き換える欄 */
    ends: SliceEndsHost
    /** 点の座標で決まる図形か（等式・不等式でなく） */
    placed: boolean
    color?: string
    /** 媒介変数の数 */
    params: number
    width: number
    height: number
    ask: (req: PlotRequest) => Promise<PlotResponse>
    /** 等式・不等式の「左辺 − 右辺」（> と ≥ は右辺 − 左辺）の、式の座標の平面の上の値と、0 との関係。連ねた行は条件ごと（shadowConditions.ts）。読めない式なら null */
    relation: { ready: boolean; parts: Condition[] } | null
    /** 使っている宣言 (z, w, v) ∈ ℂ³ の文字（2 座標ずつの図の名前） */
    letters: string[] | null
    onSlice: (k: number, v: number) => void
    /** 今の切る向きを、本体の図の回転にする */
    onRotation: (rotation: number[]) => void
    /** 本体の図の回転角（度）・再生中の角の番号・再生の速さの比（rotationPlay.ts）・欄の式で決めている角の番号 */
    rotation: readonly number[]
    playing: readonly number[]
    rates: Readonly<Record<string, number>>
    bound: readonly number[]
    onTurn: (rotation: number[]) => void
    onPlay: (ks: number[]) => void
    onRates: (rates: Record<string, number>) => void
    /** 断面の値を動かしている間は true（本体の図は、その間は粗く計算する） */
    onMoving: (on: boolean) => void
    /** 行と一緒に保存する状態（shadowState.ts）。開いたときに 1 度だけ読む */
    state?: ShadowState
    onState: (state: ShadowState) => void
    onClose: () => void
  }
  let { index, base, axes, slice, ranged, range, ends, placed, color, params, width, height, ask, relation, letters, onSlice, onRotation, rotation, playing, rates, bound, onTurn, onPlay, onRates, onMoving, state: kept, onState, onClose }: Props = $props()

  const num = (v: number) => {
    const s = String(+v.toPrecision(3))
    return (s === '-0' ? '0' : s).replace('-', '−')
  }
  const dims = $derived(base.space.dims)
  /** 隠れた 1 つ目の座標（影ではこの向きにつぶし、断面ではこの値で切る） */
  const h = $derived(Array.from({ length: dims }, (_, k) => k).find((k) => !axes.includes(k)) ?? 3)

  /** 5 次元以上: 見方は選ぶ欄にして、断面の表と 2 座標ずつを足す（hiddenSets.ts） */
  const high = $derived(dims >= 5)
  const hiddenAxes = $derived(Array.from({ length: dims }, (_, k) => k).filter((k) => !axes.includes(k)))
  const nameOf = (k: number) => prettyName(coordName(k))
  /** 射影と断面・断面を並べる・断面の表・2 座標ずつ・回す */
  let view = $state<'cut' | 'many' | 'table' | 'pairs' | 'turn'>('cut')
  const VIEWS = [['cut', '射影と断面'], ['many', '断面を並べる'], ['table', '断面の表'], ['pairs', '2 座標ずつ'], ['turn', '回す']] as const
  const many = $derived(view === 'many')

  // ---- 回す: 2 つの座標平面の同時の回転（本体の図の回転角をそのまま動かす。中身は rotationPlay.ts） ----
  const planes = $derived(pairs(rotDims(dims)).map(([i, j], k): Plane => ({ i, j, k })).filter((p) => p.j < dims))
  /** 選んだ 2 つの面（角の番号。2 つ目が −1 なら、1 つ目だけ） */
  let twins = $state<[number, number]>([0, 0])
  const planeOf = (k: number) => planes.find((p) => p.k === k) ?? planes[0]
  const planeName = (p: Plane) => `${prettyName(coordName(p.i))}${prettyName(coordName(p.j))}`
  const rate = (k: number) => rates[rateKey(planeOf(k).i, planeOf(k).j)] ?? 1
  const ratio = $derived(twins[1] < 0 ? 1 : +(rate(twins[1]) / (rate(twins[0]) || 1)).toPrecision(6))
  const spinning = $derived(playing.length > 0)
  let dragging = $state(false)
  /** 回っている間。図は、届いた中で一番新しいものを出す（今の角の図は、いつも間に合わないので） */
  const live = $derived(view === 'turn' && (spinning || dragging))
  const degrees = (a: number) => `${String(+a.toFixed(1) || 0).replace('-', '−')}°`
  const angles = $derived(twins.filter((k) => k >= 0).map((k) => `${planeName(planeOf(k))} ${degrees(rotation[k] ?? 0)}`).join('・'))
  const locked = $derived(twins.some((k) => bound.includes(k)))
  function show(next: typeof view) {
    halt()
    if (next === 'turn' && view !== 'turn') {
      own = ownCut = null
      twins = twinPlanes(planes, h, rotation, rates)
    }
    if (next === 'table' || next === 'pairs') own = ownCut = null
    view = next
  }
  /** 面と比を決める。1 つ目の面の速さを 1 にそろえ、外した面の比は消す */
  function setTwins(a: number, b: number, r = ratio) {
    const next = { ...rates }
    for (const k of [...twins, a]) if (k >= 0) delete next[rateKey(planeOf(k).i, planeOf(k).j)]
    if (b >= 0) next[rateKey(planeOf(b).i, planeOf(b).j)] = r
    twins = [a, b]
    onRates(next)
    if (spinning) onPlay(twins.filter((k) => k >= 0))
  }
  const chooseFirst = (k: number) => setTwins(k, k === twins[1] ? twins[0] : twins[1])
  const chooseSecond = (k: number) => setTwins(twins[0], k)
  /** つまみを動かしている間の、初めの角と、最後に渡した角（丸めた角に足していくと、比からずれるので） */
  let grab: { from: number[]; last: number[] } | null = null
  function setAngle(deg: number) {
    const [a, b] = twins
    if (!grab || grab.last[a] !== rotation[a] || grab.last[b] !== rotation[b]) grab = { from: [...rotation], last: [] }
    const next = [...rotation]
    next[a] = deg
    if (b >= 0) next[b] = partnerAngle(grab.from[a], deg, grab.from[b], ratio)
    grab.last = next
    onTurn(next)
  }

  // ---- 切る向き n（式の座標）。null なら今の図のまま ----
  let own = $state<number[] | null>(untrack(() => kept?.normal ?? null))
  const current = $derived(currentNormal(base.space.rotation, h, dims))
  const normal = $derived(own?.length === dims && own.some((v) => v !== 0) ? own : current)
  const size = $derived(Math.hypot(...normal))
  const turned = $derived(turnTo(base.space.rotation, normal, h))
  const oblique = $derived(own !== null && turned.rotation.some((v, k) => Math.abs(v - (base.space.rotation[k] ?? 0)) > 1e-12))
  const left = $derived(oblique ? normalText(normal) : prettyName(coordName(h)))

  // ---- 切る値 c = n·p。等式・不等式で今の向きのままなら、本体のスライダーと同じ値 ----
  let ownCut = $state<number | null>(untrack(() => kept?.cut ?? null))
  const linked = $derived(!placed && !oblique)

  // ---- 影でつぶす座標（5 次元以上の等式・不等式で選ぶ。4 次元では h だけ） ----
  let chosen = $state<number[] | null>(untrack(() => kept?.squash ?? null))
  const squash = $derived.by(() => {
    if (!high || placed) return [h]
    const own = hiddenAxes.filter((k) => (chosen ? chosen.includes(k) : hiddenAxes.length <= 3 || k === h))
    const some = own.length > 0 ? own : [h]
    // 斜めに切る間は、切る向き（h の所に来る）は必ずつぶす
    return oblique && !some.includes(h) ? [h, ...some] : some
  })
  /** 影で止めている座標（今の値のまま） */
  const held = $derived(placed ? [] : hiddenAxes.filter((k) => !squash.includes(k)))
  function toggleSquash(k: number) {
    const next = squash.includes(k) ? squash.filter((x) => x !== k) : [...squash, k]
    if (next.length > 0) chosen = next
    picked = null
  }

  // ---- 小さな図の形。同じ依頼は 1 度だけ ----
  type Got = { shape: Shape | null; error?: string; /** 図が無いわけ（計算エンジンが確かめたとき） */ blank?: ReturnType<typeof blankOf>; /** どの値の図か（「w = 0.3」） */ name?: string }
  const cache = new Map<string, Got>()
  const busy = new Set<number>()
  /** 図の番号ごとの、最後に届いたもの */
  const latest = new Map<number, Got>()
  const passed: string[] = []
  let arrived = $state(0)
  /** 断面の値を、値のボタンか ▶ で動かしている間 */
  let moving = $state(false)
  const wanted = new Map<number, { key: string; req: PlotRequest; name?: string }>()
  const keyOf = ({ requestId: _r, itemId: _i, ...rest }: PlotRequest) => JSON.stringify(rest)
  /** 図 1 枚。まだなら頼んで null（前の図は slot ごとに覚えておき、届くまで出す） */
  function shape(req: PlotRequest, slot: number, name?: string): Got | null {
    void arrived
    const key = keyOf(req)
    const known = cache.get(key)
    if (known) return known
    wanted.set(slot, { key, req, name })
    void run(slot)
    return null
  }
  async function run(slot: number) {
    if (busy.has(slot)) return
    busy.add(slot)
    for (let next = wanted.get(slot); next; next = wanted.get(slot)) {
      wanted.delete(slot)
      if (cache.has(next.key)) continue
      const res = await ask(next.req)
      // 動かしている間の断面から先に忘れる（影は作り直すと重い）
      if (moving && slot === 2) passed.push(next.key)
      if (cache.size > 200) for (const k of passed.splice(0, 120)) cache.delete(k)
      if (cache.size > 200) cache.clear()
      const mesh = res.ok ? res.mesh : null
      const made = mesh ? shapeOf(mesh) : null
      const blank = res.ok ? blankOf(res.kind) : null
      const got: Got = made ? { shape: made.points.length > 0 ? made : null, blank } : { shape: null, error: res.ok ? '' : res.error }
      if (next.name) got.name = next.name
      cache.set(next.key, got)
      latest.set(slot, got)
      arrived++
    }
    busy.delete(slot)
  }
  const ask1 = (domain: Domain, value: number | null, slot: number, overs?: ReadonlyMap<number, readonly [number, number]>) =>
    shape({ ...shadowRequest(base, { h, axes, rotation: turned.rotation, cut: value, placed, range, slot, squash: squash.map((k) => ({ k, range: overs?.get(k) ?? range })), fixed: hiddenAxes.flatMap((k) => (k === h ? [] : [[k, slice[k] ?? 0] as const])) }), domain: { ...domain } }, slot, value === null ? undefined : cutName(value * size))
  /** 断面の題 */
  const cutName = (c: number) => `${left} = ${cutText(c)}`

  type Box = { center: P3; half: number }
  function boxOf(s: Shape | null | undefined): Box | null {
    if (!s || s.points.length === 0) return null
    const lo = [Infinity, Infinity, Infinity]
    const hi = [-Infinity, -Infinity, -Infinity]
    for (const j of cornersOf(s)) for (let d = 0; d < 3; d++) { const v = s.points[3 * j + d]; if (Number.isFinite(v)) { lo[d] = Math.min(lo[d], v); hi[d] = Math.max(hi[d], v) } }
    if (!lo.every(Number.isFinite)) return null
    return { center: [0, 1, 2].map((d) => (lo[d] + hi[d]) / 2) as unknown as P3, half: Math.max(...[0, 1, 2].map((d) => hi[d] - lo[d]), 1e-9) / 2 }
  }
  const whole = $derived(base.domain)
  const wholeBox = $derived.by((): Box => ({
    center: [(whole.xmin + whole.xmax) / 2, (whole.ymin + whole.ymax) / 2, (whole.zmin + whole.zmax) / 2],
    half: Math.max(whole.xmax - whole.xmin, whole.ymax - whole.ymin, whole.zmax - whole.zmin) / 2,
  }))
  // 影は、まず表示範囲の全部で、小さければその回りだけでもう 1 度（粗い格子でも形が出るように）
  const rough = $derived(ask1(whole, null, 0))
  const near = $derived.by(() => {
    const b = boxOf(rough?.shape)
    if (placed || !b || b.half > 0.6 * wholeBox.half) return whole
    const r = b.half * 1.2
    return { xmin: b.center[0] - r, xmax: b.center[0] + r, ymin: b.center[1] - r, ymax: b.center[1] + r, zmin: b.center[2] - r, zmax: b.center[2] + r } as Domain
  })
  /** 隠れた座標の、図形のある範囲（等式・不等式）: 横の座標の代わりに隠れた座標を横に置いた影の幅から。まだ分からなければ null */
  function reachOf(k: number, more: readonly number[] = []): [number, number] | null {
    if (placed || !rough?.shape) return null
    const [lo, hi] = range
    const slot = 10 + k
    const others = [...new Set([...squash, ...more])].filter((o) => o !== k)
    const req = shadowRequest(base, { h: axes[0], axes: [k, axes[1], axes[2]], rotation: turned.rotation, cut: null, placed, range, slot, resolution: high ? 16 : undefined,
      squash: [{ k: axes[0], range: [near.xmin, near.xmax] }, ...others.map((o) => ({ k: o, range }))], fixed: hiddenAxes.map((o) => [o, slice[o] ?? 0] as const) })
    const b = shape({ ...req, domain: { ...near, xmin: lo, xmax: hi } }, slot)?.shape
    if (!b) return null
    let [a, z] = [Infinity, -Infinity]
    for (const j of cornersOf(b)) if (Number.isFinite(b.points[3 * j])) [a, z] = [Math.min(a, b.points[3 * j]), Math.max(z, b.points[3 * j])]
    return z > a ? [Math.max(lo, a), Math.min(hi, z)] : null
  }
  const reach = $derived(reachOf(h))
  // 2 度目は、つぶす幅も図形のある所だけにする（同じ枚数で細かく調べられる）
  const padded = (r: readonly [number, number] | null): readonly [number, number] => {
    const pad = (range[1] - range[0]) / 40
    return r ? [Math.max(range[0], r[0] - pad), Math.min(range[1], r[1] + pad)] : range
  }
  const fine = $derived.by(() => {
    if (placed || !reach) return rough
    const overs = new Map<number, readonly [number, number]>()
    for (const k of squash) {
      const r = k === h ? reach : reachOf(k)
      if (!r) return rough
      overs.set(k, padded(r))
    }
    return ask1(near, null, 1, overs)
  })
  // 届くまで、前の影を出したままにする
  let lastShadow: Got | null = null
  const shadow = $derived.by(() => {
    // 回っている間は、1 度の計算で（図形の回りだけ。入れ物が広がれば、次の図はその回り）
    const now = live ? (ask1(around(), null, 0) ?? latest.get(0)) : (fine ?? rough)
    if (now) lastShadow = now
    return now ?? lastShadow
  })
  /** 出しているのは、前の向き・前の式の影 */
  const shadowOld = $derived(!live && !!shadow && !(fine ?? rough))
  // 回す間は、図の縮尺が揺れないように、出た図形を全部含む大きさにする
  let steady: Box | null = null
  function around(): Domain {
    if (placed || !steady || steady.half > 0.6 * wholeBox.half) return whole
    const { center: c, half } = steady
    const r = half * 1.25
    return { xmin: c[0] - r, xmax: c[0] + r, ymin: c[1] - r, ymax: c[1] + r, zmin: c[2] - r, zmax: c[2] + r } as Domain
  }
  const box = $derived.by((): Box => {
    const now = boxOf(shadow?.shape)
    if (view !== 'turn') steady = null
    else if (now && steady) {
      const both = [steady, now]
      const lo = [0, 1, 2].map((d) => Math.min(...both.map((b) => b.center[d] - b.half)))
      const hi = [0, 1, 2].map((d) => Math.max(...both.map((b) => b.center[d] + b.half)))
      const half = Math.max(...[0, 1, 2].map((d) => hi[d] - lo[d])) / 2
      if (half > steady.half * 1.001) steady = { center: [0, 1, 2].map((d) => (lo[d] + hi[d]) / 2) as unknown as P3, half }
    } else steady = now ?? steady
    return steady ?? now ?? wholeBox
  })
  /** 断面の値の範囲（影の図形の値から。等式・不等式は次元の設定のスライダーの範囲） */
  const span = $derived.by((): [number, number] => {
    // 斜めの向きの範囲は粗い影から決めるので、図形の端が入るように少し広げる
    const r = placed ? shadow?.shape?.range : oblique && reach ? padded(reach) : null
    const [lo, hi] = r ?? range
    return [lo * size, hi * size]
  })

  /** 初めの切る値: 0。図形の端か外なら、真ん中 */
  const first = $derived.by(() => {
    const [lo, hi] = span
    return 0 > lo + (hi - lo) * 0.05 && 0 < hi - (hi - lo) * 0.05 ? 0 : +((lo + hi) / 2).toPrecision(3)
  })
  const cut = $derived(linked ? (slice[h] ?? 0) : (ownCut ?? first))
  // 斜めに切る間は、隠れた 1 つ目の座標の代わりに、切る面の左辺を出す
  const states = $derived(
    coordStates({ dims, axes, slice, ranged, placed, color, squashed: high && !oblique ? squash : undefined }).map((s, k) =>
      !oblique ? s : k === h ? { ...s, name: left, ...(placed ? {} : { text: `= ${num(cut)}` }) } : s.state === 'axis' ? { ...s, name: `${s.name}′` } : s))
  /** 切る値のつまみが動かす座標（5 次元以上の等式・不等式では選べる） */
  let cutAxis = $state<number | null>(null)
  const sliding = $derived(high && linked && cutAxis !== null && hiddenAxes.includes(cutAxis) ? cutAxis : h)
  const sliderSpan = $derived(sliding === h ? span : range)
  const sliderValue = $derived(sliding === h ? cut : (slice[sliding] ?? 0))
  const slideTo = (v: number) => {
    halt()
    moveTo(sliding, v)
  }
  const moveTo = (k: number, v: number) => (k === h ? setCut(v) : onSlice(k, v))
  const valueOn = (k: number) => (k === h ? cut : (slice[k] ?? 0))
  const setCut = (v: number) => (linked ? onSlice(h, v) : (ownCut = v))
  type Cut = { shape: Shape | null; segments: [P3, P3][]; points: P3[]; /** どの値の図か */ name?: string }
  const lastCut = new Map<number, Cut>()
  function sectionAt(c: number, slot: number): { cut: Cut | null; note: string } {
    if (placed) {
      const s = shadow?.shape
      if (!s) return { cut: null, note: shadow ? '' : '計算中' }
      if (!s.hidden) return { cut: null, note: 'この図形の断面は出せません' }
      const got = { shape: null, ...cutShape(s, c / size) }
      // 図は点を並べて作った近似なので、ちょうど触れるだけの所を見落とす（平面 x + y + z = w が球に接する w = √3）。空とは言い切らない
      return { cut: got, note: got.segments.length + got.points.length === 0 ? '見つからない' : '' }
    }
    const got = live ? (ask1(around(), c / size, slot) ?? latest.get(slot)) : (ask1(near, c / size, slot) ?? (moving ? latest.get(slot) : null))
    if (!got) return { cut: lastCut.get(slot) ?? null, note: lastCut.has(slot) ? '' : '計算中' }
    const now: Cut = { shape: got.shape, segments: [], points: [], name: got.name }
    lastCut.set(slot, now)
    return { cut: now, note: got.error ? '断面を計算できません' : got.shape?.dots && got.shape.points.length === 3 ? '1 点' : got.shape ? '' : got.blank ? BLANK_TEXT[got.blank] : '見つからない' }
  }
  /** 媒介変数 3 つ以上の図形は、影のメッシュが 2 次元の面の集まりなので、断面は中身の枠になる */
  const solid = $derived(placed && !!shadow?.shape && !shadow.shape.curve && params > 2)
  const COUNT = 8
  /** 図形のある値の範囲 */
  const extent = $derived.by((): [number, number] => (reach ? [reach[0] * size, reach[1] * size] : span))
  const cuts = $derived(evenCuts(extent[0], extent[1], COUNT))
  const single = $derived(many ? null : sectionAt(cut, 2))
  const row = $derived(many ? cuts.map((c, k) => ({ c, ...sectionAt(c, 2 + k) })) : [])

  // ---- 影の 1 点の上にある、隠れた座標の値（CN9） ----
  interface Picked {
    /** 影の点（図形に当たらなければ null） */
    point: P3 | null
    key: string
    /** 隠れた座標 axis の値（axis が無ければ、組の文 head） */
    axis?: number
    parts: Part[]
    /** 今の断面の値がこの中なら、点は断面の上（点の座標で決まる図形は、メッシュからのおよその値） */
    on: (now: number) => boolean
    note: string
    /** 値か、決められない所があったか（等式・不等式） */
    some?: boolean
    /** 隠れた座標が 2 つ以上のときの文 */
    head?: string
    tail?: string
    example?: number[]
    /** 離れた点を見つけたときの、その点（1 つ目が example） */
    examples?: number[][]
    /** 全部の座標（回した後） */
    spot?: number[]
  }
  let picked = $state<Picked | null>(null)
  const empty = { parts: [], on: () => false, note: '' }
  const pickKey = $derived(`${axes}\n${range}\n${high ? `${squash}/${held.map((k) => slice[k])}` : ''}\n${base.source}\n${turned.rotation.join()}\n${JSON.stringify(base.params)}`)
  const over = $derived(picked?.key === pickKey ? picked : null)
  /** 押すとそこで切る、組の例 */
  const spots = $derived(over?.examples ?? (over?.example ? [over.example] : []))
  const same = (a: number, b: number) => Math.abs(a - b) <= (range[1] - range[0]) * 1e-9
  /** 選んだ点が、今の断面の上にあるか */
  const onCut = $derived.by(() => {
    if (!over?.point) return false
    if (over.axis !== undefined) return over.on(valueOn(over.axis))
    if (placed) return !!over.spot && Math.abs(over.spot[h] * size - cut) < (span[1] - span[0]) * 0.01
    return !!over.example?.every((v, k) => same(v, slice[squash[k]] ?? 0))
  })
  /** 保存してあった、選んだ点。開いた直後はスライダーの値などが順に決まるので、利用者が何か押すまでは、変わるたびに調べ直す */
  let wish = $state.raw(untrack(() => kept?.pick))
  $effect(() => {
    void pickKey
    const p = wish
    if (!p || p.source !== base.source || p.axes.join() !== axes.join() || (placed ? !shadowShape || (high && !fullOr) : !relation?.ready)) return
    untrack(() => {
      if (placed) {
        // その点を通る視線を 1 本決めて、押したときと同じに
        const [c, s] = [Math.cos(0.6), Math.sin(0.6)]
        const k = 1 / pixel
        const sight = (q: P3) => { const [x, y, z] = q.map((v, d) => k * (v - p.point[d])); return [c * x - s * y, 0.4 * (s * x + c * y) + 0.9 * z, 0.4 * z - 0.9 * (s * x + c * y)] as const }
        pickPlaced(raysHit(shadowShape!, sight, 0, 0, 14).filter((h) => Math.hypot(...h.point.map((v, d) => v - p.point[d])) <= box.half * 0.06), p.point)
      } else pickFormula(p.point, null, () => {}, true)
    })
  })
  // 調べる範囲を変えたら、選んだ点の上の値を調べ直す（前の範囲の値は出さない）
  $effect(() => {
    void range[0]
    void range[1]
    untrack(() => {
      if (!placed && picked?.point && picked.key !== pickKey) wish = { point: picked.point, source: base.source, axes: [...axes] as [number, number, number] }
    })
  })
  const forget = () => { if (over) wish = undefined }
  // 状態は、動かし終えてから渡す
  $effect(() => {
    if (moving) return
    const point = over?.point ?? wish?.point
    const next: ShadowState = {
      ...(own ? { normal: [...own] } : {}),
      ...(ownCut !== null ? { cut: ownCut } : {}),
      ...(chosen ? { squash: [...chosen] } : {}),
      ...(point ? { pick: { point: [...point] as unknown as P3, source: base.source, axes: [...axes] as [number, number, number] } } : {}),
    }
    untrack(() => { if (JSON.stringify(savedShadow({ ...kept, open: undefined }) ?? {}) !== JSON.stringify(next)) onState(next) })
  })
  /** 計算エンジンの準備を待っている、押した所 */
  let waiting: (() => void) | null = null
  $effect(() => {
    if (!relation?.ready || !waiting) return
    untrack(waiting)
  })
  /** 中身のある領域か（どの条件も不等式） */
  const region = $derived(!!relation && relation.parts.every((c) => c.op !== '='))
  /** 点へ寄せてから解く行か（等式 2 本以上・整数の条件。shadowSystem.ts の isSystem と同じ） */
  const hard = $derived(!!relation && (relation.parts.some((c) => c.op === 'ℤ') || relation.parts.filter((c) => c.op === '=').length > 1))
  /** 端を含まないか（どの条件も） */
  const open = $derived(!!relation && relation.parts.some((c) => c.op !== 'ℤ') && relation.parts.every((c) => c.op === '<' || c.op === 'ℤ'))
  /** 条件の全部を、見えている 3 つの座標と隠れた座標 k の点で。値を聞けない条件があれば null */
  function fieldsOn(k: number): Rule[] | null {
    const all = relation?.parts.map((c) => ({ f: fieldOn(k, c), op: c.op })) ?? []
    return all.length > 0 && all.every((c): c is Rule => c.f !== null) ? all : null
  }
  /** 点 p の上の、条件の全部が成り立つ値。決められなければ null */
  const solveAll = (fields: readonly Rule[], p: readonly number[]): Fiber | null => solveRules(fields, p, range[0], range[1])
  /** 等式・不等式の値を、見えている 3 つの座標と隠れた座標 k の点で（ほかの隠れた座標は今の値） */
  function fieldOn(k: number, r: Condition | undefined = relation?.parts[0]): Field | null {
    if (!relation?.ready || !r) return null
    const at = (p: readonly number[]) => {
      const q = Array.from({ length: turned.matrix.length }, (_, j) => slice[j] ?? 0)
      axes.forEach((a, d) => (q[a] = p[d]))
      q[k] = p[3]
      return unturn(turned.matrix, base.space.center, q).slice(0, dims)
    }
    const f: Field = (p, u, v, ts) => {
      const from = at(p)
      const way = (d: readonly number[]) => at(p.map((c, j) => c + d[j])).map((c, j) => c - from[j])
      return r.plane(from, way(u), way(v), ts)?.map((y) => y ?? NaN) ?? ts.map(() => NaN)
    }
    return r.plane(at([0, 0, 0, 0]), at([1, 0, 0, 0]), at([0, 1, 0, 0]), [[0, 0]]) ? f : null
  }
  /** 影の図が無いわけ。見えている座標で値の変わらない式（w² = 1 など）なら、1 点の上に値があれば、調べた点はすべて含む */
  const shadowBlank = $derived.by(() => {
    if (!shadow || shadow.shape || shadow.blank || placed || squash.length > 1 || !relation?.ready) return shadow?.blank ?? null
    const fields = fieldsOn(squash[0])
    if (!fields) return null
    const { center: c, half } = box
    const flat = fields.every(({ f }) => {
      const rows = [[0, 0, 0], [0.9, -0.35, 0.62], [-0.71, 0.83, -0.27], [0.13, 0.48, -0.94]].map((p) => f([...p.map((v, d) => c[d] + half * v), 0], [0, 0, 0, 1], [0, 0, 0, 0], [-0.83, -0.4, 0, 0.21, 0.67].map((t) => [t * range[1], 0])))
      return rows.every((r) => r.every((y, k) => y === rows[0][k]))
    })
    if (!flat) return null
    const fiber = solveAll(fields, c)
    if (!fiber) return null
    const { points, spans, none } = fiber
    return points.length + spans.length > 0 ? 'likely' : none === 'nowhere' ? 'empty' : null
  })
  const CANNOT = 'この式では調べられません'
  const SEARCH = '隠れた座標の組を探しています'
  const EARLY = '射影を計算中です。表示されてから、もう一度押してください'
  $effect(() => {
    if (shadow) untrack(() => { if (picked?.note === EARLY) picked = null })
  })
  function pick(hits: Hit[], project: (p: P3) => readonly [number, number, number], sight: (depth: number) => P3) {
    halt()
    wish = undefined
    asked = 'point'
    waiting = null
    if (hits.length === 0) {
      // 影がまだ届いていないだけかもしれない
      if (!shadow) return (picked = { ...empty, point: null, key: pickKey, note: EARLY })
      // 図が無くても、影が全体に広がっていることがある（w だけの式・中身が外へ続く不等式）ので、視線の上の 1 点で式に聞く
      if (!placed && relation) pickFormula(sight(0), null, () => pick(hits, project, sight))
      // 影の図が無いときは、空と分かっているのでなければ「重なっていない」とは言わない
      // 等式が 2 本以上なら、押した所の近くに図形の点が無いだけで「調べられません」になる。影の図があれば、当たっていない
      if (picked?.note === CANNOT && shadow.shape && hard) picked = null
      const note = shadow.shape || shadowBlank === 'empty' ? 'ここには重なっていない' : '射影の図が無いので、重なるかどうかは判定できません'
      if (placed || !relation || !(picked?.some || picked?.note)) picked = { ...empty, point: null, key: pickKey, note }
      return
    }
    // 中身のある影は、視線が通る所の真ん中の点。面・線の影は、一番手前の点
    // 三角形の辺の上を通ると、同じ所が 2 度入る
    const layers = hits.filter((t, k) => k === 0 || hits[k - 1].depth - t.depth > 1e-6)
    const deep = !placed && layers.length > 1
    const point = deep ? (layers[0].point.map((v, d) => (v + layers[1].point[d]) / 2) as unknown as P3) : hits[0].point
    if (placed) return pickPlaced(hits, point)
    const again = () => pick(hits, project, sight)
    if (layers.length === 1 && region) {
      // 外へ続く領域の境目を 1 度だけ通る視線: 中身は境目のどちらかの側
      for (const side of [0.5, -0.5]) {
        pickFormula(sight(layers[0].depth + side), null, again, false, side > 0 ? sight(layers[0].depth - side) : undefined)
        if (picked?.some || picked?.note) return
      }
    }
    pickFormula(point, null, again)
    // 等式が 2 本以上の影は面や線で、中身が無い: 真ん中に点が無ければ、一番手前の点
    if (deep && picked?.note === CANNOT && hard) pickFormula(hits[0].point, null, again)
  }
  /** 断面の点を押した: 影の中の同じ点に印を付け、その上の値の全部を出す */
  function pickSection(point: P3 | null, project: (p: P3) => readonly [number, number, number]) {
    halt()
    wish = undefined
    asked = 'point'
    waiting = null
    if (!point) return (picked = { ...empty, point: null, key: pickKey, note: 'ここに断面は無い' })
    if (placed) {
      const at = project(point)
      return pickPlaced(shadowShape ? raysHit(shadowShape, project, at[0], at[1], 14) : [], point, cut)
    }
    pickFormula(point, cut, () => pickSection(point, project))
  }
  /** 点の座標で決まる図形: 影のメッシュから。now は、断面の点を押したときの今の値 */
  function pickPlaced(hits: readonly Hit[], point: P3, now?: number) {
    if (hits[0]?.full) return pickVertex(hits, point)
    const eps = ((shadow?.shape?.range?.[1] ?? 1) - (shadow?.shape?.range?.[0] ?? 0)) * 0.05
    const values = valuesOver(hits, point, box.half * 0.06, eps).map((v) => v * size)
    if (now !== undefined) {
      const k = values.findIndex((v) => Math.abs(v - now) <= eps * size)
      values.splice(k < 0 ? values.length : k, k < 0 ? 0 : 1, now)
      values.sort((a, b) => a - b)
    }
    const parts: Part[] = values.length > 0 ? [`${left} =`, ...values.map((v) => ({ v, text: v === now ? cutText(v) : `約 ${num(v)}` })), `（${values.length} 点${solid ? '・面の所だけ' : ''}）`] : ['ここには重なっていない']
    picked = { ...empty, point, key: pickKey, axis: h, parts, on: (c) => values.some((v) => same(v, c)), note: shadow?.shape?.hidden ? '' : 'この図形では調べられません' }
  }
  /** 等式・不等式: 式の値から。now は、断面の点を押したときの今の値（影の点を押したなら null） */
  /** exact は、前に選んだ点をそのまま調べる（画素の粗さで寄せない）。other は、後から見つからないと分かったときに調べ直す点 */
  function pickFormula(point: P3, now: number | null, again: () => void, exact = false, other?: P3) {
    searchNo++
    const fail = (note: string) => (picked = { ...empty, point, key: pickKey, note })
    if (!relation) return fail(CANNOT)
    if (!relation.ready) {
      waiting = again
      return fail('計算中')
    }
    const single = squash.length === 1
    const k = single ? squash[0] : h
    const unit = k === h ? size : 1
    const fields = fieldsOn(k)
    if (!fields) return fail(CANNOT)
    const [lo, hi] = range
    const at = now === null ? null : valueOn(k) / unit
    if (isSystem(fields)) {
      // 等式が 2 本以上・整数の条件: 全部が成り立つ点へ寄せてから（shadowSystem.ts）
      const s = single ? systemSpot(fields, point, at, lo, hi, pixel, nice, exact) : null
      if (!s) return fail(CANNOT)
      return (picked = { ...told(s, k, unit), key: pickKey })
    }
    const equal = fields.filter((c) => c.op === '=')
    const { f, op } = (equal[0] ?? fields[0]) as { f: Field; op: Op }
    if (!single) return pickSet(exact ? point : at === null || fields.length > 1 ? tidyPoint(point, pixel, nice) : onSection(f, point, at, lo, hi, pixel, nice).point, at !== null, other)
    if (exact) {
      const touch = fields.length === 1 && fiberAt(f, point, '=', lo, hi).points.some((r) => r.order % 2 === 0)
      return (picked = { ...told({ point, rim: touch, fiber: solveAll(fields, point)! }, k, unit), key: pickKey })
    }
    if (fields.length > 1) {
      // 連ねた条件: 等式の上の点か、押した所の近くのきりのよい点で、残りの条件との共通部分
      const s = equal.length === 0 ? null : at === null ? spotAt(f, point, op, lo, hi, pixel, nice) : onSection(f, point, at, lo, hi, pixel, nice)
      const p = s?.point ?? (at === null ? tidyPoint(point, pixel, nice) : point)
      const rest = fields.filter((c) => c.op !== '=')
      const fiber = s ? meet(s.fiber, solveAll(rest, p)!) : solveAll(rest, p)!
      picked = { ...told({ point: p, rim: false, fiber }, k, unit), key: pickKey }
      return
    }
    const s = at === null || op !== '=' ? spotAt(f, point, op, lo, hi, pixel, nice, at === null) : onSection(f, point, at, lo, hi, pixel, nice)
    picked = { ...told(s, k, unit), key: pickKey }
  }
  /** 調べた値 → 札に出す形 */
  function told(s: Spot, k: number, unit: number): Omit<Picked, 'key'> {
    const [lo, hi] = range
    const some = s.fiber.points[0]?.t ?? s.fiber.spans[0]?.from.t
    return { ...empty, point: s.point, axis: k, some: s.fiber.none === null, parts: fiberParts({ ...s, beyond: s.fiber.points.length > 0 && beyond(fieldsOn(k)!, s.point, lo, hi) }, relation!.parts[0].op, k === h ? left : nameOf(k), unit, lo, hi), on: (now) => within(s.fiber, now / unit, hi - lo), spot: some === undefined ? undefined : spotOf(s.point, [some]) }
  }
  /** 見えている点と、つぶした座標の値 → 全部の座標（回した後） */
  function spotOf(point: P3, v: readonly number[]) {
    const q = Array.from({ length: turned.matrix.length }, (_, k) => slice[k] ?? 0)
    axes.forEach((a, d) => (q[a] = point[d]))
    squash.forEach((k, d) => (q[k] = v[d]))
    return q
  }
  /** 探している組の番号。別の点を押す・札を閉じると変わり、古い探索は続きをやめる */
  let searchNo = 0
  /** 隠れた座標を 2 つ以上つぶした影: 組の全体。here なら、例は今の断面の値 */
  function pickSet(point: P3, here: boolean, other?: P3) {
    const mine = ++searchNo
    const key = pickKey
    const formula = (q: number[]) => unturn(turned.matrix, base.space.center, q).slice(0, dims)
    const conditions = relation!.parts
    // 不等式だけなら、差の最大 ≤ 0 の 1 本にする。等式の混ざる行は、組の全体を出せない
    if (conditions.length > 1 && !region) return (picked = { ...empty, point, key: pickKey, note: CANNOT })
    const highest = (p: number[], u: number[], v: number[], at: [number, number][]) => {
      const all = conditions.map((c) => c.plane(p, u, v, at))
      return all.every((ys) => ys !== null) ? at.map((_, m) => all.reduce<number | null>((s, ys) => (s === null || ys[m] === null ? null : Math.max(s, ys[m]!)), -Infinity)) : null
    }
    const batch: Batch = (points) => {
      const out: (number | null)[] = Array(points.length).fill(null)
      for (const g of planesOf(points)) {
        // 平面の上では、式の座標は 1 次式
        const zero = [...g.base]
        zero[g.a] = zero[g.b] = 0
        const p = formula(spotOf(point, zero))
        const [u, v] = [g.a, g.b].map((d) => formula(spotOf(point, zero.map((c, e) => (e === d ? 1 : c)))).map((c, j) => c - p[j]))
        const got = highest(p, u, v, g.members.map((m) => [points[m][g.a], g.a === g.b ? 0 : points[m][g.b]]))
        if (!got) return null
        g.members.forEach((m, k) => (out[m] = got[k]))
      }
      return out
    }
    const terms = (v: number[]) => {
      const y = highest(Array(dims).fill(0), formula(spotOf(point, v)), Array(dims).fill(0), [0, 0.25, 0.5, 0.75, 1].map((c) => [c, 0])) ?? []
      return 4 * (y.map((c) => Math.abs(c ?? 0)).sort((a, b) => a - b)[2] ?? 0)
    }
    const op = conditions.length === 1 ? (conditions[0].op as Op) : open ? '<' : '≤'
    const run = solveSetSteps(batch, squash.map(() => [range[0], range[1]]), op, terms)
    /** 例の点を元の式に入れて、確かめる */
    const holds = (v: number[]) => {
      const y = batch([v])?.[0]
      return typeof y === 'number' && Number.isFinite(y) && (op === '=' ? Math.abs(y) <= 1e-9 * terms(v) : op === '<' ? y < 0 : y <= 1e-12 * terms(v))
    }
    const work = (budget: number) => {
      const end = performance.now() + budget
      for (;;) {
        const r = run.next()
        if (r.done) return finish(r.value)
        if (performance.now() > end) break
      }
      // 座標が多くて長くかかるとき: 画面を止めず、少しずつ続ける
      if (picked?.note !== SEARCH || picked.key !== key) picked = { ...empty, point, key, note: SEARCH }
      setTimeout(() => { if (mine === searchNo && key === pickKey) work(8) })
    }
    const finish = (set: HiddenSet | null) => {
      if (other && set?.kind === 'none' && picked?.note === SEARCH) return pickSet(other, here)
      tellSet(point, here, set && set.example && !here && !holds(set.example) ? null : set)
    }
    work(40)
  }
  /** 組の全体を、札の文に */
  function tellSet(point: P3, here: boolean, set: HiddenSet | null) {
    const conditions = relation!.parts
    // 端を含むものと含まないものが混ざるときは、触れるだけの所を決められない
    if (!set || ((set.kind === 'point' || set.kind === 'points') && !open && conditions.some((c) => c.op === '<'))) return (picked = { ...empty, point, key: pickKey, note: CANNOT })
    if (here) {
      set.example = squash.map((k) => (k === h ? cut / size : (slice[k] ?? 0)))
      if (set.kind === 'none') set.kind = 'point'
      if (set.kind === 'point') set.found = [set.example]
    }
    const text = setText(set, squash.map((k) => (k === h ? left : nameOf(k))))
    picked = { ...empty, point, key: pickKey, some: set.kind !== 'none', head: text.head, tail: text.tail, example: set.example ?? undefined, examples: set.found.length > 1 ? set.found.slice(0, 4) : undefined, spot: set.example ? spotOf(point, set.example) : undefined }
  }
  /** 隠れた座標を 2 つ以上つぶした影の点: ほかの座標を今の値にしたときの、切る値の座標の値（組で決まるので、座標ごとの範囲を掛け合わせない） */
  const beside = $derived.by(() => {
    if (!over?.point || over.head === undefined || placed || oblique || moving || !relation?.ready) return null
    const k = squash.includes(sliding) ? sliding : squash[0]
    const fields = fieldsOn(k)
    if (!fields) return null
    const [lo, hi] = range
    const fiber = solveAll(fields, over.point)
    if (!fiber) return null
    return { k, lead: `${squash.filter((o) => o !== k).map((o) => `${nameOf(o)} = ${cutText(slice[o] ?? 0)}`).join(', ')} なら`, parts: fiberParts({ point: over.point, rim: fields.length === 1 && fiber.points.some((p) => p.order % 2 === 0), fiber }, relation.parts[0].op, nameOf(k), 1, lo, hi) }
  })
  /** 点の座標で決まる図形: 影の点の上にある点の、全部の座標 */
  function pickVertex(hits: readonly Hit[], point: P3) {
    const all: number[][] = []
    for (const t of hits) {
      if (Math.hypot(...t.point.map((v, d) => v - point[d])) > box.half * 0.06) continue
      const own = hiddenAxes.map((k) => t.full![k])
      if (!all.some((o) => Math.hypot(...o.map((v, d) => v - own[d])) < box.half * 0.05)) all.push(own)
    }
    picked = { ...empty, point, key: pickKey, head: `(${hiddenAxes.map(nameOf).join(', ')}) = ${all.slice(0, 6).map(tupleText).join('、')}${all.length > 6 ? ' など' : ''}`, spot: hits[0].full }
  }

  // ---- 全部の座標（5 次元以上の、点の座標で決まる図形）: 座標を 3 つずつ見せた図を頼み、同じ頂点を合わせる ----
  const fullOr = $derived.by((): Float32Array | 'none' | null => {
    const s = shadow?.shape
    if (!placed || !high || !s || live) return null
    const parts = [{ axes, points: s.points } as { axes: readonly number[]; points: Float32Array }]
    for (let k = 0; k < hiddenAxes.length; k += 3) {
      const some = [...hiddenAxes.slice(k, k + 3), ...axes].slice(0, 3) as [number, number, number]
      const slot = 24 + k / 3
      const got = shape({ ...shadowRequest(base, { h, axes: some, rotation: turned.rotation, cut: null, placed, range, slot }), domain: { ...whole } }, slot)
      if (!got?.shape) return null
      parts.push({ axes: some, points: got.shape.points })
    }
    return fullPoints(parts, dims) ?? 'none'
  })
  const full = $derived(fullOr === 'none' ? null : fullOr)
  /** 見せる座標で頂点の数が変わる図形（媒介変数 3 つ以上の立体など）: 図の間で、同じ点を合わせられない */
  const unmatched = $derived(fullOr === 'none')
  const shadowShape = $derived(shadow?.shape && full ? { ...shadow.shape, full: { at: full, dims } } : (shadow?.shape ?? null))

  // ---- 断面の表: 2 つの座標 a（横）・b（縦）の値を 5 つずつ ----
  const CELLS = 5
  let tableAxes = $state<[number, number] | null>(null)
  const pairOn = $derived(tableAxes ?? ([hiddenAxes[0], hiddenAxes[1]] as [number, number]))
  const extentOf = (k: number, more: readonly number[]): readonly [number, number] => {
    if (!placed) return reachOf(k, more) ?? range
    if (!full) return range
    let [a, z] = [Infinity, -Infinity]
    for (let m = k; m < full.length; m += dims) if (Number.isFinite(full[m])) [a, z] = [Math.min(a, full[m]), Math.max(z, full[m])]
    return z > a ? [a, z] : range
  }
  const table = $derived.by(() => {
    if (view !== 'table' || hiddenAxes.length < 2) return null
    const [a, b] = pairOn
    const [xs, ys] = [a, b].map((k) => roundCuts(...extentOf(k, [a, b]), CELLS))
    // 縦は上ほど大きく
    ys.reverse()
    const cells = ys.flatMap((d, j) => xs.map((c, i): { cut: Cut | null; note: string } => {
      if (placed) {
        if (!full || !shadow?.shape || shadow.shape.triangles.length === 0) return { cut: null, note: unmatched ? '—' : '' }
        const points = cutPair(full, dims, shadow.shape.triangles, a, b, c, d, axes)
        return { cut: { shape: null, segments: [], points }, note: points.length > 0 ? '' : '空' }
      }
      const slot = 64 + j * CELLS + i
      const got = shape({ ...shadowRequest(base, { h: a, axes, rotation: turned.rotation, cut: c, placed, range, slot, resolution: 16, fixed: hiddenAxes.flatMap((k) => (k === a ? [] : [[k, k === b ? d : (slice[k] ?? 0)] as const])) }), domain: { ...near } }, slot)
      return { cut: got ? { shape: got.shape, segments: [], points: [] } : null, note: !got ? '…' : got.shape ? '' : got.blank ? { empty: '空', outside: '範囲外', whole: '全部', likely: '全部' }[got.blank] : '？' }
    }))
    return { a, b, xs, ys, cells }
  })
  function setTableAxis(which: 0 | 1, k: number) {
    const [a, b] = pairOn
    tableAxes = which === 0 ? [k, k === b ? a : b] : [k === a ? b : a, k]
  }
  function pressCell(c: number, d: number) {
    const [a, b] = pairOn
    const tidy = (v: number) => +v.toPrecision(6)
    if (placed) { if (a === h) ownCut = tidy(c); else if (b === h) ownCut = tidy(d) }
    else { onSlice(a, tidy(c)); onSlice(b, tidy(d)) }
    show('cut')
  }

  // ---- 2 座標ずつ ----
  const pairs2 = $derived(pairsOf(dims))
  /** 図ごとの、頂点の横・縦の値 */
  const flats = $derived.by(() => {
    if (view !== 'pairs') return []
    return pairs2.map(([i, j], p) => {
      if (placed && !unmatched) {
        const s = shadow?.shape
        const at = full && Float32Array.from({ length: (2 * full.length) / dims }, (_, k) => full[(k >> 1) * dims + (k & 1 ? j : i)])
        return { at, triangles: s?.triangles ?? new Uint32Array(), curve: !!s?.curve, dots: !!s?.dots, note: at ? '' : shadow && !shadow.shape ? '見つからない' : '計算中' }
      }
      // 等式・不等式: 2 つの座標のほかを全部つぶした影（3 つ目の座標は、図の上でつぶす）
      const rangeOf = (k: number): readonly [number, number] => { const d = axes.indexOf(k); return d < 0 ? padded(reachOf(k, hiddenAxes)) : ([[near.xmin, near.xmax], [near.ymin, near.ymax], [near.zmin, near.zmax]] as const)[d] }
      const m = [...axes, ...hiddenAxes].find((k) => k !== i && k !== j)!
      const [x, y, z] = [i, j, m].map(rangeOf)
      const slot = 40 + p
      const req = shadowRequest(base, { h: m, axes: [i, j, m], rotation: turned.rotation, cut: null, placed, range, slot, squash: [...axes, ...hiddenAxes].filter((k) => ![i, j, m].includes(k)).map((k) => ({ k, range: rangeOf(k) })) })
      const got = shape({ ...req, domain: placed ? { ...whole } : { xmin: x[0], xmax: x[1], ymin: y[0], ymax: y[1], zmin: z[0], zmax: z[1] } }, slot)
      const s = got?.shape
      return { at: s ? Float32Array.from({ length: (2 * s.points.length) / 3 }, (_, k) => s.points[(k >> 1) * 3 + (k & 1)]) : null, triangles: s?.triangles ?? new Uint32Array(), curve: false, dots: false, note: !got ? '計算中' : s ? '' : '見つからない' }
    })
  })
  const flatBoxes = $derived.by(() => {
    const each = flats.map((f) => {
      const [lo, hi] = [[Infinity, Infinity], [-Infinity, -Infinity]]
      f.at?.forEach((v, k) => { if (Number.isFinite(v)) { lo[k & 1] = Math.min(lo[k & 1], v); hi[k & 1] = Math.max(hi[k & 1], v) } })
      return lo.every(Number.isFinite) ? { center: [(lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2] as const, half: Math.max(hi[0] - lo[0], hi[1] - lo[1]) / 2 } : null
    })
    // どの図も同じ縮尺
    const half = Math.max(...each.map((b) => b?.half ?? 0)) || 1
    return each.map((b) => ({ center: b?.center ?? ([0, 0] as const), half }))
  })
  function pickFlat(k: number) {
    wish = undefined
    const spot = Array.from(full!.slice(k * dims, k * dims + dims))
    picked = { ...empty, point: axes.map((a) => spot[a]) as unknown as P3, key: pickKey, head: `(${spot.map((_, d) => nameOf(d)).join(', ')}) = ${tupleText(spot)}`, spot }
  }

  /** 選んだ点の座標。図の大きさの 1/1000 ほどまで */
  const at = (p: P3) => tupleText(p.map((v) => +v.toFixed(Math.min(12, Math.max(0, 3 - Math.ceil(Math.log10(box.half)))))))
  const step = $derived(niceStep(sliderSpan[1] - sliderSpan[0], 200))
  /** 影の図の 2 行目: 止めている座標と、標本の段の数（1 つだけつぶす影は、細かく調べるので書かない） */
  const shadowNote = $derived(placed ? '' : [held.map((k) => `${nameOf(k)} = ${num(slice[k] ?? 0)}`).join(', '), squash.length > 1 ? samplingText(squash.length) : ''].filter(Boolean).join('・'))
  const names = $derived(axes.map((k) => (oblique ? `${prettyName(coordName(k))}′` : prettyName(coordName(k)))) as [string, string, string])

  // ---- 断面の値を動かす: 値のボタンを押したらその値へ、▶ なら端から端まで（中身は shadowWalk.ts） ----
  const calmly = () => typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches
  /** 下の 1 行に出すもの: 選んだ点・形の変わる値 */
  let asked = $state<'point' | 'walk'>('point')
  let playing2 = $state(false)
  /** 形の変わる値を探している途中（何枚目か） */
  let scan = $state<{ done: number; all: number } | null>(null)
  let walk = $state.raw<{ key: string; walk: Walk | null } | null>(null)
  /** 形の変わる値が替わる条件（動かす座標の値は入れない） */
  const walkKey = $derived(JSON.stringify([base.source, base.definitions, base.params, turned.rotation, axes, sliding, range, whole, own, placed ? 0 : hiddenAxes.map((k) => (k === sliding || (k === h && !linked) ? 0 : slice[k]))]))
  const known = $derived(walk?.key === walkKey ? walk.walk : null)
  const slideUnit = $derived(sliding === h ? size : 1)
  const stops = $derived((known?.changes ?? []).map((c) => c.t * slideUnit))
  /** 今いる、形の変わる値の番号 */
  const stopAt = $derived(stops.findIndex((s) => Math.abs(s - sliderValue) <= Math.abs(sliderSpan[1] - sliderSpan[0]) * 1e-9))
  let frame = 0
  let timer: ReturnType<typeof setTimeout> | undefined
  let turnNo = 0
  /** ▶ で止めた所（次の ▶ は続きから。ほかの動かし方をしたら、端から） */
  let left2: number | null = null
  function setMoving(on: boolean) {
    if (moving === on) return
    moving = on
    onMoving(on)
  }
  function halt() {
    turnNo++
    searchNo++
    cancelAnimationFrame(frame)
    clearTimeout(timer)
    playing2 = false
    scan = null
    setMoving(false)
  }
  onDestroy(halt)
  /** 「元に戻す」で、行と一緒に保存する状態が変わった */
  export function load(state: ShadowState | undefined) {
    halt()
    if (state?.normal && view !== 'cut' && view !== 'many') view = 'cut'
    own = state?.normal ?? null
    ownCut = state?.cut ?? null
    chosen = state?.squash ?? null
    picked = null
    wish = state?.pick
  }
  // 式・向き・見せる座標が替わったら止める（隠れた座標の値は、動かしている本人なので見ない）
  const figure = $derived(JSON.stringify([base.source, base.definitions, base.params, turned.rotation, axes, own, range]))
  $effect(() => {
    void figure
    untrack(halt)
  })
  /** 座標 k を to へ（いくつか同時も）。動きを減らす設定なら直ちに */
  function glide(moves: readonly { k: number; to: number }[]) {
    halt()
    const from = moves.map((m) => valueOn(m.k))
    if (calmly() || moves.every((m, i) => same(m.to, from[i]))) return moves.forEach((m) => moveTo(m.k, m.to))
    setMoving(true)
    const start = performance.now()
    const step = (now: number) => {
      const s = Math.min(1, Math.max(0, (now - start) / 500))
      const e = s * s * (3 - 2 * s)
      moves.forEach((m, i) => moveTo(m.k, s < 1 ? +(from[i] + (m.to - from[i]) * e).toPrecision(6) : m.to))
      if (s < 1) frame = requestAnimationFrame(step)
      else setMoving(false)
    }
    frame = requestAnimationFrame(step)
  }
  /** 断面を順に調べて、形の変わる値を探す。途中でやめたら false */
  async function lookFor(): Promise<boolean> {
    const mine = turnNo
    const key = walkKey
    const gone = () => mine !== turnNo
    const rest = () => new Promise<void>((done) => setTimeout(done))
    const [from, to] = sliderSpan.map((v) => v / slideUnit)
    // 影のメッシュは、範囲の端が図形の端なので、少し外まで
    const out = placed ? (to - from) * 0.02 : 0
    const [lo, hi] = [from - out, to + out]
    scan = { done: 0, all: 0 }
    // 画面のスレッドの計算エンジンの準備待ち（式の値で詰めるので）
    while (!gone() && relation && !relation.ready) await new Promise((done) => setTimeout(done, 100))
    if (gone()) return false
    const s = placed ? shadow?.shape : null
    const signs = s?.hidden ? levelSigns(s) : null
    const middle = (p: Float32Array): P3 => [0, 1, 2].map((d) => { let sum = 0; for (let k = d; k < p.length; k += 3) sum += p[k]; return sum / (p.length / 3) }) as unknown as P3
    /** 図の無かった値と、表示範囲の外にあるだけか */
    const empties: { t: number; outside: boolean }[] = []
    const one = async (t: number) => {
      if (gone()) return null
      if (placed) {
        await rest()
        return signs && !gone() ? { sign: signs(t) } : null
      }
      const at = (k: number) => (k === sliding ? t : k === h ? cut / size : (slice[k] ?? 0))
      const res = await ask({ ...shadowRequest(base, { h, axes, rotation: turned.rotation, cut: at(h), placed, range, slot: 100, fixed: hiddenAxes.flatMap((k) => (k === h ? [] : [[k, at(k)] as const])) }), domain: { ...near } })
      if (gone() || !res.ok) return null
      const made = shapeOf(res.mesh)
      const p = made.points
      if (p.length === 0) empties.push({ t, outside: blankOf(res.kind) === 'outside' })
      return { sign: p.length === 0 && ['whole', 'likely'].includes(blankOf(res.kind) ?? '') ? WHOLE : meshSign(made, box.half), middle: p.length > 0 ? middle(p) : undefined, dot: made.dots && p.length === 3 ? ([p[0], p[1], p[2]] as const) : undefined }
    }
    const dense = placed ? null : sliding === h ? reach : reachOf(sliding, [sliding])
    const found = solid || (placed && !signs) ? null : await findChanges({ lo, hi, dense: dense ?? [lo, hi], sign: one, field: placed || (relation?.parts.length ?? 0) > 1 ? null : fieldOn(sliding), open, center: [(near.xmin + near.xmax) / 2, (near.ymin + near.ymax) / 2, (near.zmin + near.zmax) / 2], half: (near.xmax - near.xmin) / 2, rest, onProgress: (done, all) => (scan = { done, all }) })
    if (gone()) return false
    scan = null
    // 表示範囲の外へ出ただけの所は、形の変わる値ではない
    if (found) found.changes = found.changes.filter((c) => {
      const side = c.pieces[0] === 0 ? empties.filter((e) => e.t <= c.t) : c.pieces[1] === 0 ? empties.filter((e) => e.t >= c.t) : []
      return !side.reduce<{ t: number; outside: boolean } | null>((s, e) => (!s || Math.abs(e.t - c.t) < Math.abs(s.t - c.t) ? e : s), null)?.outside
    })
    // 影のメッシュの端は、端の値そのものにする
    if (found && placed) for (const c of found.changes) for (const end of [from, to]) if (Math.abs(c.t - end) < (hi - lo) * 0.01) [c.t, c.kind] = [end, 'end']
    walk = { key, walk: found }
    return true
  }
  async function play() {
    if (playing2) {
      left2 = scan ? null : sliderValue
      return halt()
    }
    halt()
    asked = 'walk'
    playing2 = true
    if (walk?.key !== walkKey && !(await lookFor())) return
    const mine = turnNo
    const [lo, hi] = sliderSpan
    const run = { lo, hi, extent: known?.extent ? ([known.extent[0] * slideUnit, known.extent[1] * slideUnit] as const) : null, stops }
    let t = left2 === sliderValue ? left2 : lo
    left2 = null
    setMoving(true)
    moveTo(sliding, t)
    if (calmly()) {
      const list = stations(run)
      const next = list.filter((v) => v > t)
      const step = () => {
        if (mine !== turnNo) return
        const v = next.shift()
        if (v === undefined) return halt()
        moveTo(sliding, v)
        timer = setTimeout(step, 900)
      }
      timer = setTimeout(step, 900)
      return
    }
    let last = performance.now()
    let until = 0
    const step = (now: number) => {
      if (mine !== turnNo) return
      const dt = Math.min(0.1, Math.max(0, (now - Math.max(last, until)) / 1000))
      last = now
      if (dt > 0) {
        const s = walkOn(t, dt, run)
        t = s.t
        moveTo(sliding, s.stop >= 0 || s.end ? t : +t.toPrecision(6))
        if (s.stop >= 0) until = now + STOP_SECONDS * 1000
        if (s.end) return halt()
      }
      frame = requestAnimationFrame(step)
    }
    frame = requestAnimationFrame(step)
  }
  const changeName = (k: number) => (known!.changes[k].sharp ? valueText(stops[k]) : `約 ${num(stops[k])}`)
  /** 図が、まだ今の値のものでないときの、図の値の文。動かしている間は、いつも図の値を書く（出たり消えたりしない） */
  const staleName = (c: Cut | null, value: number) => (c?.name && (moving || c.name !== cutName(value)) ? c.name : '')
  /** 断面の図の下の文 */
  const cutNote = $derived(stopAt >= 0 ? changeText(known!.changes[stopAt], open).replace(/（.*/, '') : single?.note === '空' ? 'この範囲では空' : (single?.note ?? ''))
  /** 断面の図。1 点に縮む値では、計算エンジンの図が空でも（値の丸めで外れる）、詰めた点を描く */
  const cutShown = $derived.by((): Cut | null => {
    const c = stopAt >= 0 ? known!.changes[stopAt] : null
    return c?.kind === 'point' && c.at && !single?.cut?.shape ? { shape: null, segments: [], points: [c.at] } : (single?.cut ?? null)
  })

  /** 今の値のものでない断面の図の、値 */
  const cutOld = $derived(cutShown && cutShown === single?.cut ? staleName(cutShown, cut) : '')

  // ---- 大きさ（ComplexCard と同じ考え） ----
  const narrow = $derived(width < 600 || height < 420)
  let opened = $state(false)
  const mini = $derived(narrow && !opened)
  const coarse = typeof matchMedia === 'function' && matchMedia('(pointer: coarse)').matches
  /** グラフの上のボタンの段（視点・再描画・設定）の高さ。指の画面は 44 px のボタン（touch.css） */
  const topBar = coarse ? 60 : 52
  const barH = coarse ? 44 : 28
  const cardW = $derived(mini ? Math.min(width - 16, 236) : Math.min(width - 16, 470))
  const inner = $derived(cardW - (mini ? 10 : 18))
  const titleH = $derived(high ? 34 : 18)
  const room = $derived(height - 16 - topBar - 4 * (barH + 6) - 90 - titleH)
  const side = $derived(mini ? (inner - 6) / 2 : Math.max(130, Math.min((inner - 8) / 2, room)))
  /** 図の 1 画素の長さと、押した所を寄せるきりのよい刻み */
  const pixel = $derived((box.half * 1.62 * 2) / side)
  const nice = $derived(niceBelow(4.5 * pixel))
  const small = $derived(Math.floor(Math.min((inner - 12) / 4, (side - 22) / 2)))
  const cellSize = $derived(Math.floor(Math.min((inner - 42) / CELLS, (side + titleH - 16) / CELLS) - 2))
  const pairSize = $derived.by(() => {
    const n = pairs2.length
    // 図が大きくなるほうの段の数
    return Math.floor(Math.max(...[1, 2].map((rows) => Math.min((inner - 8) / Math.ceil(n / rows) - 4, (side + titleH) / rows - 4))))
  })
  let yaw = $state(0.6)
  let pitch = $state(0.45)
  const turn = (a: number, b: number) => { yaw = a; pitch = b }
  const setNormal = (k: number, v: number) => {
    const next = normal.map((x) => +x.toPrecision(6))
    next[k] = v
    own = next
  }
</script>

<!-- ［射影と断面］の「範囲」の行のぶん。見方を替えても、札の高さと位置が変わらないように -->
{#snippet spare()}
  <div class="bar" aria-hidden="true"></div>
{/snippet}

<svelte:window onpointerdowncapture={forget} onkeydowncapture={forget} />

<div class="shadow-card" class:mini style:width="{cardW}px" style:max-height="{height - 16 - topBar}px" style:--bar="{barH}px" role="group" aria-label="式 {index} の射影と断面">
  {#if narrow}
    <button type="button" class="size" aria-label={opened ? '小さくする' : '大きくする'} title={opened ? '小さくする' : '大きくする'} onclick={() => (opened = !opened)}>{opened ? '⤡' : '⤢'}</button>
  {/if}
  {#if !mini}
    <div class="bar" class:room={narrow}>
      <span class="which">式 {index}</span>
      {#if high || cardW < 350}
        <select aria-label="見方" value={view} onchange={(e) => show(e.currentTarget.value as typeof view)}>
          {#each VIEWS.filter(([id]) => high || (id !== 'table' && id !== 'pairs')) as [id, name] (id)}<option value={id}>{name}</option>{/each}
        </select>
      {:else}
      <button type="button" aria-pressed={view === 'cut'} onclick={() => show('cut')}>射影と断面</button>
      <button type="button" aria-pressed={many} title="同じ間隔の値で切った断面を並べる" onclick={() => show('many')}>断面を並べる</button>
      <button type="button" aria-pressed={view === 'turn'} title="本体の図を、2 つの座標平面で同時に回す" onclick={() => show('turn')}>回す</button>
      {/if}
      <button type="button" class="close" aria-label="閉じる" title="閉じる" onclick={onClose}>×</button>
    </div>
  {/if}
  <!-- 低い画面（キーボードを開いたスマホ）では、ここだけ縦に送る -->
  <div class="body">
  {#if !mini}
    <!-- 座標ごとの扱い: 見えている（横・奥・縦）・固定した値・色・影でつぶした -->
    <div class="coords" aria-label="座標の一覧">
      {#each states as c, k (c.name)}
        {#if high && !placed && !oblique && c.state !== 'axis'}
          <button type="button" class="coord {c.state}" aria-pressed={squash.includes(k)} title={squash.includes(k) ? '射影で、この座標を消しています。押すと、今の値に固定します' : '射影で、この座標を今の値に固定しています。押すと、射影で消します'} onclick={() => toggleSquash(k)}><i>{c.name}</i> {c.text}</button>
        {:else}<span class="coord {c.state}"><i>{c.name}</i> {c.text}</span>{/if}
      {/each}
    </div>
  {/if}
  {#if view === 'table' && !mini}
    <div class="panes table" style:height="{side + titleH}px">
      {#if table}
        <div class="grid" style:grid-template-columns="38px repeat({CELLS}, {cellSize}px)">
          <i>{nameOf(table.b)}＼{nameOf(table.a)}</i>
          {#each table.xs as c, k (k)}<span>{num(c)}</span>{/each}
          {#each table.ys as d, j (j)}
            <span class="side">{num(d)}</span>
            {#each table.xs as c, i (i)}
              {@const r = table.cells[j * CELLS + i]}
              <button type="button" class="frame" title="{nameOf(table.a)} = {num(c)}, {nameOf(table.b)} = {num(d)} で切る" onclick={() => pressCell(c, d)}>
                <ShadowPane width={cellSize} height={cellSize} center={box.center} half={box.half * (placed ? 1.05 : 0.75)} shadow={null} section={r.cut} mark={null} names={['', '', '']} {yaw} {pitch} label="断面 {nameOf(table.a)} = {num(c)}, {nameOf(table.b)} = {num(d)}" note={r.note} onTurn={turn} />
              </button>
            {/each}
          {/each}
        </div>
      {/if}
    </div>
  {:else if view === 'pairs' && !mini}
    <div class="panes pairs" style:height="{side + titleH}px">
      {#each pairs2 as [i, j], k (k)}
        {@const s = flats[k]}
        {@const b = flatBoxes[k]}
        {#if s}<PairPane size={pairSize} names={[nameOf(i), nameOf(j)]} center={b.center} half={b.half} points={s.at} triangles={s.triangles} curve={s.curve} dots={s.dots} mark={over?.spot ? [over.spot[i], over.spot[j]] : null} note={s.note} label="({nameOf(i)}, {nameOf(j)}) の平面" onPick={placed && full ? pickFlat : undefined} />{/if}
      {/each}
    </div>
  {:else if many && !mini}
    <div class="panes many" style:height="{side + titleH}px">
      {#each row as r, k (k)}
        <button type="button" class="frame" style:width="{small}px" title="この値で切る" onclick={() => { setCut(+r.c.toPrecision(6)); show('cut') }}>
          <ShadowPane width={small} height={small} center={box.center} half={box.half} shadow={null} section={r.cut} mark={null} {names} {yaw} {pitch} label="断面 {left} = {num(r.c)}" note={r.note || (staleName(r.cut, r.c) && '計算中')} stale={staleName(r.cut, r.c) !== ''} onTurn={turn} />
          <span>{num(r.c)}</span>
        </button>
      {/each}
    </div>
  {:else}
    <div class="panes">
      <div>
        <ShadowPane width={side} height={side} center={box.center} half={box.half} shadow={shadowShape} section={cutShown} mark={over?.point ?? null} {names} {yaw} {pitch} hollow={!onCut} label="射影" note={!shadow ? '計算中' : shadow.shape ? '' : shadowBlank ? BLANK_TEXT[shadowBlank] : shadow.error ? '射影を計算できません' : !placed && relation && !relation.ready ? '計算中' : '見つからない'} was={shadowOld ? '計算中。前の射影' : ''} stale={shadowOld} onTurn={turn} onPick={pick} />
        <p class="title" class:two={high}>射影: {view === 'turn' ? angles : high ? `${placed ? hiddenAxes.map(nameOf).join('・') : squash.map((k) => (k === h ? left : nameOf(k))).join('・')} の方向に沿って` : `${left} の方向に沿って`}{#if high && !mini}<br />{shadowNote}{/if}</p>
      </div>
      <div>
        <ShadowPane width={side} height={side} center={box.center} half={box.half} shadow={null} section={cutShown} mark={onCut ? (over?.point ?? null) : null} {names} {yaw} {pitch} label="断面" note={cutNote} was={cutOld && `${moving ? '' : '計算中。'}図は ${cutOld}`} stale={!moving && cutOld !== ''} filled={region} onTurn={turn} onPickSection={pickSection} />
        <p class="title" class:two={high}>断面: {left} = {cutText(cut)}{solid ? '（枠だけ）' : ''}{#if high && !mini}<br />{placed ? 'ほかの座標はつぶす' : hiddenAxes.filter((k) => k !== h).map((k) => `${nameOf(k)} = ${num(slice[k] ?? 0)}`).join(', ')}{/if}</p>
      </div>
    </div>
  {/if}
  <!-- 値の行は図のすぐ下（低い画面でも送らずに見え、Tab でも図の次） -->
  {#if !mini}
    {#snippet said(parts: readonly Part[], k: number)}
      {#each parts as p, i (i)}{#if typeof p === 'string'}<span>{p}</span>{:else}<button type="button" class="value" aria-current={onCut && same(p.v, valueOn(k))} title="断面をこの値へ動かす" onclick={() => glide([{ k, to: p.v }])}>{p.text}</button>{/if}{/each}
    {/snippet}
    <p class="over" role="status">
      {#if asked === 'walk' && view === 'cut'}
        {#if scan}形の変わる値を探しています{scan.all > 0 ? `（${scan.done} / ${scan.all}）` : ''}
        {:else if !known}この図形では、形の変わる値を探せません
        {:else if stops.length === 0}形の変わる値は見つからなかった（無いとは限らない）
        {:else}
          見つかった変わり目:
          {#each stops as s, k (k)}<button type="button" class="value" aria-current={k === stopAt} title="断面をこの値へ動かす" onclick={() => glide([{ k: sliding, to: s }])}>{changeName(k)}</button>{/each}
          {stopAt >= 0 ? changeText(known.changes[stopAt], open) : known.cut ? '多いので、途中まで' : 'ほかにもあるかもしれない'}
        {/if}
      {:else if !over}
        {view === 'pairs' ? '選んだ点の、すべての座標を表示します' : `射影の点を押すと、対応する ${high ? (placed ? hiddenAxes : squash).map((k) => (k === h ? left : nameOf(k))).join('・') : left} の値を表示します`}
      {:else if over.note}
        {over.note}
      {:else if over.head !== undefined}
        {over.head}{#each spots as spot, n (n)}<button type="button" class="value" title="この値で切る" disabled={oblique} onclick={() => { show('cut'); glide(spot.map((v, k) => ({ k: squash[k], to: v }))) }}>{tupleText(spot)}</button>{/each}
        {#if beside}<span>{beside.lead}</span>{@render said(beside.parts, beside.k)}{/if}
        {#if over.tail}<span>{over.tail}</span>{/if}
      {:else}
        <span>{at(over.point!)} の上:</span>
        {@render said(over.parts, over.axis!)}
      {/if}
    </p>
  {/if}
  {#if !mini && view === 'turn'}
    <div class="bar">
      <button type="button" class="play" disabled={locked} aria-label={spinning ? '回転を止める' : '回転を再生する'} title={locked ? '欄の式で決めている角です（⚙ の「回転」）' : spinning ? '止める' : '回し続ける'} onclick={() => onPlay(spinning ? [] : twins.filter((k) => k >= 0))}>{spinning ? '❚❚' : '▶'}</button>
      <input type="range" min="-180" max="180" step="1" value={rotation[twins[0]] ?? 0} disabled={locked} aria-label="1 つ目の面の回転角" oninput={(e) => { dragging = true; setAngle(e.currentTarget.valueAsNumber) }} onchange={() => { dragging = false; grab = null }} />
      <EditableValue value={rotation[twins[0]] ?? 0} suffix="°" chars={6} format={(v) => String(+v.toFixed(1))} label="1 つ目の面の回転角（度）" disabled={locked} onChange={(v) => { setAngle(v); grab = null }} />
    </div>
    <div class="bar twins">
      <span class="lead">面と比</span>
      <select aria-label="1 つ目の面" value={twins[0]} onchange={(e) => chooseFirst(Number(e.currentTarget.value))}>
        {#each planes as p (p.k)}<option value={p.k}>{planeName(p)}</option>{/each}
      </select>
      <span>1 :</span>
      <EditableValue value={ratio} chars={4} label="2 つ目の面の速さの比" disabled={twins[1] < 0} onChange={(r) => setTwins(twins[0], twins[1], r)} />
      <select aria-label="2 つ目の面" value={twins[1]} onchange={(e) => chooseSecond(Number(e.currentTarget.value))}>
        {#each planes as p (p.k)}<option value={p.k} disabled={p.k === twins[0]}>{planeName(p)}</option>{/each}
        <option value={-1}>なし</option>
      </select>
    </div>
    {@render spare()}
  {:else if !mini && view === 'table'}
    <div class="bar">
      <span class="lead">横と縦</span>
      {#each [0, 1] as const as w (w)}
        <select aria-label={w === 0 ? '横の座標' : '縦の座標'} value={pairOn[w]} onchange={(e) => setTableAxis(w, Number(e.currentTarget.value))}>
          {#each hiddenAxes as k (k)}<option value={k}>{nameOf(k)}</option>{/each}
        </select>
      {/each}
    </div>
    <div class="bar note">{unmatched ? '媒介変数 3 つ以上の図形の、断面の表はまだ出せません' : placed ? (shadow?.shape && shadow.shape.triangles.length === 0 ? '曲線と点の集合は、2 つの座標で切ると、ほとんど空です' : '面を 2 つの座標の値で切った点') : '図を押すと、その 2 つの値で本体も切ります'}</div>
    {@render spare()}
  {:else if !mini && view === 'pairs'}
    <div class="bar note">{unmatched ? 'ほかの座標を消した射影。この図形では、点は選べません' : placed ? '点を押すと、すべての図で同じ点を強調します' : 'ほかの座標を消した射影。点は［射影と断面］の射影を押して選びます'}</div>
    <div class="bar note">{letters ? `左から ${letters.join('・')} の平面。` : ''}どの図も同じ縮尺{placed ? '' : `・${samplingText(dims - 3)}`}</div>
    {@render spare()}
  {:else if !mini}
    <div class="bar">
      {#if high && linked}
        <select class="lead" aria-label="切る値の座標" value={sliding} onchange={(e) => (cutAxis = Number(e.currentTarget.value))}>
          {#each hiddenAxes as k (k)}<option value={k}>{nameOf(k)}</option>{/each}
        </select>
      {:else}
        <span class="lead">切る値</span>
      {/if}
      <button type="button" class="play" aria-label={playing2 ? '断面を止める' : '断面を動かす'} title={playFromStart(playing2, '断面の値を最小の端', '最大の端', '形の変わる値で 1 秒ずつ止まる。途中で止めた所からは続き')} onclick={play}>{playing2 ? '❚❚' : '▶'}</button>
      <span class="track">
        <input type="range" min={Math.min(sliderSpan[0], sliderValue)} max={Math.max(sliderSpan[1], sliderValue)} step={moving || stopAt >= 0 ? 'any' : step} value={sliderValue} aria-label="断面の値" oninput={(e) => slideTo(e.currentTarget.valueAsNumber)} />
        {#each stops as s, k (k)}<i class="tick" style:--at={(s - Math.min(sliderSpan[0], sliderValue)) / (Math.max(sliderSpan[1], sliderValue) - Math.min(sliderSpan[0], sliderValue) || 1)}></i>{/each}
      </span>
      <EditableValue value={+sliderValue.toPrecision(6)} chars={6} label="断面の値" onChange={slideTo} />
      <button type="button" class="play" disabled={sliding === h && !linked ? ownCut === null : sliderValue === 0} aria-label="断面の値を初めに戻す" title="{num(sliding === h && !linked ? first : 0)} に戻す" onclick={() => { if (sliding === h && !linked) { halt(); ownCut = null } else slideTo(0) }}>⟲</button>
    </div>
    <div class="bar" title={linked ? '断面の値のスライダーの両端。射影の点に対応する値も、この範囲で調べます' : undefined}>
      <span class="lead">範囲</span>
      <SliceEnds host={ends} shown={linked ? null : span} chars={cardW < 440 ? 6 : 9} />
    </div>
    <div class="bar normal">
      <span class="lead" title="切る面 ax + by + … = c の係数。射影もこの向きに行う">切る向き</span>
      <span class="numbers">
        {#each normal as v, k (k)}<EditableValue value={+v.toPrecision(3)} chars={4} label="切る向きの {coordName(k)} の成分" onChange={(x) => setNormal(k, x)} />{/each}
      </span>
      {#if own}
        <button type="button" disabled={!oblique} title="本体の図も、この向きに回す" onclick={() => { const c = cut / size; onRotation(turned.rotation); own = null; if (placed) ownCut = c; else onSlice(h, c) }}>図へ</button>
        <button type="button" onclick={() => { own = null; ownCut = null }}>戻す</button>
      {:else}
        <button type="button" class="wide" title="すべての座標の係数が等しい向き（1, 1, …, 1）で切る" onclick={() => { own = normal.map(() => 1); ownCut = null }}>斜めに切る</button>
      {/if}
    </div>
  {/if}
  </div>
</div>

<style>
  .shadow-card {
    position: absolute;
    left: 8px;
    bottom: 8px;
    z-index: 3;
    display: flex;
    flex-direction: column;
    box-sizing: border-box;
    padding: 0 8px;
    border: 1px solid var(--border-strong);
    border-radius: 8px;
    background: var(--panel);
    color: var(--text);
    box-shadow: 0 2px 10px rgb(0 0 0 / 0.16);
  }
  .shadow-card.mini {
    padding: 4px;
  }
  .body {
    min-height: 0;
    /* 一番下の欄の下線のぶん */
    padding-bottom: 6px;
    overflow: hidden auto;
    scrollbar-width: thin;
  }
  .mini .body {
    padding-bottom: 0;
  }
  .bar {
    display: flex;
    flex: none;
    align-items: center;
    gap: 6px;
    height: var(--bar);
    margin-top: 6px;
    font-size: 13px;
  }
  .bar.room {
    padding-right: 40px;
  }
  .which,
  .lead {
    flex: none;
    font-size: 12px;
    color: var(--muted);
  }
  .lead {
    width: 50px;
  }
  button {
    height: 100%;
    padding: 0 10px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--panel);
    color: var(--text);
    font-size: 13px;
    white-space: nowrap;
    cursor: pointer;
  }
  button:hover:not(:disabled) {
    background: var(--hover);
  }
  button:disabled {
    opacity: 0.5;
  }
  button[aria-pressed='true'] {
    border-color: var(--accent, #2d70b3);
    background: var(--accent, #2d70b3);
    color: #fff;
  }
  .play {
    flex: none;
    width: 50px;
    padding: 0;
  }
  select {
    box-sizing: border-box;
    height: 100%;
    min-width: 64px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--panel);
    color: var(--text);
    font-size: 14px;
  }
  .close {
    min-width: var(--bar);
    margin-left: auto;
    padding: 0;
    border-color: transparent;
    font-size: 18px;
  }
  .coords {
    display: flex;
    gap: 6px;
    height: 24px;
    margin-top: 4px;
    overflow-x: auto;
    scrollbar-width: none;
    font-size: 12px;
    line-height: 22px;
  }
  .coord {
    flex: none;
    padding: 0 7px;
    border: 1px solid var(--border);
    border-radius: 11px;
    white-space: nowrap;
  }
  button.coord {
    height: 24px;
    font-size: 12px;
    line-height: 20px;
  }
  button.coord[aria-pressed='true'] {
    background: var(--panel);
    color: var(--text);
  }
  select.lead {
    width: 50px;
    min-width: 50px;
    font-size: 13px;
    color: var(--text);
  }
  .coord i {
    font-family: serif;
    font-size: 14px;
  }
  .coord.fixed {
    border-color: #e8710a;
  }
  .coord.shadow,
  .coord.color {
    border-style: dashed;
    border-color: var(--muted);
  }
  .panes {
    display: flex;
    justify-content: space-between;
    gap: 4px;
    margin-top: 6px;
  }
  .mini .panes {
    margin-top: 0;
  }
  .title {
    height: 18px;
    margin: 0;
    overflow: hidden;
    font-size: 12px;
    line-height: 18px;
    text-align: center;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .mini .title {
    height: 15px;
    font-size: 10px;
    line-height: 15px;
  }
  .title.two {
    height: 34px;
    line-height: 17px;
  }
  .mini .title.two {
    height: 15px;
    line-height: 15px;
  }
  .panes.table {
    justify-content: center;
  }
  .grid {
    display: grid;
    align-content: center;
    gap: 2px;
    font-size: 11px;
    line-height: 14px;
    text-align: center;
  }
  .grid i {
    overflow: hidden;
    font-size: 10px;
    white-space: nowrap;
  }
  .grid .side {
    align-self: center;
    text-align: right;
    padding-right: 3px;
  }
  .panes.pairs {
    flex-wrap: wrap;
    justify-content: space-evenly;
    align-content: center;
  }
  .bar.note {
    overflow-x: auto;
    scrollbar-width: none;
    font-size: 12px;
    color: var(--muted);
    white-space: nowrap;
  }
  .panes > div {
    min-width: 0;
  }
  .panes.many {
    flex-wrap: wrap;
    justify-content: space-evenly;
    align-content: space-evenly;
    gap: 0 4px;
  }
  .frame {
    display: block;
    height: auto;
    padding: 0;
    border: 0;
    font-size: 12px;
  }
  .frame :global(canvas) {
    pointer-events: none;
  }
  input[type='range'] {
    flex: 1;
    min-width: 0;
  }
  .numbers {
    display: flex;
    flex: 1;
    gap: 4px;
    min-width: 0;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .over {
    display: flex;
    align-items: center;
    gap: 6px;
    height: var(--bar);
    margin: 4px 0 0;
    overflow-x: auto;
    scrollbar-width: none;
    font-size: 12px;
    color: var(--muted);
    white-space: nowrap;
  }
  .value {
    flex: none;
    height: 24px;
    color: var(--text);
  }
  /* 今の断面の値。図の印と同じ色 */
  .value[aria-current='true'] {
    border-color: #c2186b;
    box-shadow: inset 0 0 0 1px #c2186b;
  }
  .track {
    position: relative;
    display: flex;
    flex: 1;
    align-items: center;
    min-width: 0;
    height: 100%;
  }
  .tick {
    position: absolute;
    /* つまみ（幅 16px）の真ん中が通る所 */
    left: calc(7px + var(--at) * (100% - 16px));
    top: calc(50% - 12px);
    width: 2px;
    height: 6px;
    background: #c2186b;
    pointer-events: none;
  }
  .size {
    position: absolute;
    z-index: 1;
    top: 0;
    right: 0;
    width: 44px;
    height: 44px;
    border: 0;
    background: none;
    font-size: 20px;
    text-shadow: 0 0 3px var(--bg), 0 0 3px var(--bg);
  }
</style>
