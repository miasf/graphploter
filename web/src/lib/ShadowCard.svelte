<script lang="ts">
  // 4 次元以上の行の、隠れた座標の一覧と、影・断面の並べ見（文書 44 の CN9・CN10。中身は shadowSection.ts）。
  // 式の下の「断面 w = 0.6」「影（…）」の行を押すと開く。グラフの左下に重ねるので、式の一覧の位置は動かない
  import { untrack } from 'svelte'
  import EditableValue from './EditableValue.svelte'
  import ShadowPane from './ShadowPane.svelte'
  import { coordName, niceStep, pairs, prettyName, rotDims } from './params'
  import { partnerAngle, rateKey, twinPlanes, type Plane } from './rotationPlay'
  import { coordStates, currentNormal, cutShape, distinct, evenCuts, normalText, shadowRequest, shapeOf, solveOver, turnTo, unturn, valuesOver, type Hit, type P3, type Shape } from './shadowSection'
  import type { Domain, PlotRequest, PlotResponse } from './types'

  interface Props {
    index: number
    /** この行の最後の描く依頼（式・定義・スライダーの値・回転） */
    base: PlotRequest
    axes: readonly [number, number, number]
    /** 今の断面の値（座標の番号順） */
    slice: readonly number[]
    ranged: readonly number[]
    range: readonly [number, number]
    /** 点の座標で決まる図形か（等式・不等式でなく） */
    placed: boolean
    color?: string
    /** 媒介変数の数 */
    params: number
    width: number
    height: number
    ask: (req: PlotRequest) => Promise<PlotResponse>
    /** 等式・不等式の「左辺 − 右辺」（不等式は、成り立つ所が負）を、式の座標の点で。読めない式なら null */
    relation: { equation: boolean; ready: boolean; value: (p: readonly number[]) => number } | null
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
    onClose: () => void
  }
  let { index, base, axes, slice, ranged, range, placed, color, params, width, height, ask, relation, onSlice, onRotation, rotation, playing, rates, bound, onTurn, onPlay, onRates, onClose }: Props = $props()

  const num = (v: number) => {
    const s = String(+v.toPrecision(3))
    return (s === '-0' ? '0' : s).replace('-', '−')
  }
  const dims = $derived(base.space.dims)
  /** 隠れた 1 つ目の座標（影ではこの向きにつぶし、断面ではこの値で切る） */
  const h = $derived(Array.from({ length: dims }, (_, k) => k).find((k) => !axes.includes(k)) ?? 3)

  /** 影と断面・断面を並べる・回す */
  let view = $state<'cut' | 'many' | 'turn'>('cut')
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
  const degrees = (a: number) => `${num(+a.toFixed(1))}°`
  const angles = $derived(twins.filter((k) => k >= 0).map((k) => `${planeName(planeOf(k))} ${degrees(rotation[k] ?? 0)}`).join('・'))
  const locked = $derived(twins.some((k) => bound.includes(k)))
  function show(next: typeof view) {
    if (next === 'turn' && view !== 'turn') {
      own = ownCut = null
      twins = twinPlanes(planes, h, rotation, rates)
    }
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
  let own = $state<number[] | null>(null)
  const current = $derived(currentNormal(base.space.rotation, h, dims))
  const normal = $derived(own?.length === dims && own.some((v) => v !== 0) ? own : current)
  const size = $derived(Math.hypot(...normal))
  const turned = $derived(turnTo(base.space.rotation, normal, h))
  const oblique = $derived(own !== null && turned.rotation.some((v, k) => Math.abs(v - (base.space.rotation[k] ?? 0)) > 1e-12))
  const left = $derived(oblique ? normalText(normal) : prettyName(coordName(h)))

  // ---- 切る値 c = n·p。等式・不等式で今の向きのままなら、本体のスライダーと同じ値 ----
  let ownCut = $state<number | null>(null)
  const linked = $derived(!placed && !oblique)

  // ---- 小さな図の形。同じ依頼は 1 度だけ ----
  type Got = { shape: Shape | null; error?: string }
  const cache = new Map<string, Got>()
  const busy = new Set<number>()
  /** 図の番号ごとの、最後に届いたもの */
  const latest = new Map<number, Got>()
  let arrived = $state(0)
  const wanted = new Map<number, { key: string; req: PlotRequest }>()
  const keyOf = ({ requestId: _r, itemId: _i, ...rest }: PlotRequest) => JSON.stringify(rest)
  /** 図 1 枚。まだなら頼んで null（前の図は slot ごとに覚えておき、届くまで出す） */
  function shape(req: PlotRequest, slot: number): Got | null {
    void arrived
    const key = keyOf(req)
    const known = cache.get(key)
    if (known) return known
    wanted.set(slot, { key, req })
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
      if (cache.size > 60) cache.clear()
      const mesh = res.ok ? res.mesh : null
      const got = mesh ? { shape: mesh.positions.length > 0 ? shapeOf(mesh) : null } : { shape: null, error: res.ok ? '' : res.error }
      cache.set(next.key, got)
      latest.set(slot, got)
      arrived++
    }
    busy.delete(slot)
  }
  const ask1 = (domain: Domain, value: number | null, slot: number, over = range) =>
    shape({ ...shadowRequest(base, { h, axes, rotation: turned.rotation, cut: value, placed, range: over, slot }), domain: { ...domain } }, slot)

  type Box = { center: P3; half: number }
  function boxOf(s: Shape | null | undefined): Box | null {
    if (!s || s.points.length === 0) return null
    const lo = [Infinity, Infinity, Infinity]
    const hi = [-Infinity, -Infinity, -Infinity]
    s.points.forEach((v, k) => { if (Number.isFinite(v)) { lo[k % 3] = Math.min(lo[k % 3], v); hi[k % 3] = Math.max(hi[k % 3], v) } })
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
  const reach = $derived.by((): [number, number] | null => {
    if (placed || !rough?.shape) return null
    const [lo, hi] = range
    const req = shadowRequest(base, { h: axes[0], axes: [h, axes[1], axes[2]], rotation: turned.rotation, cut: null, placed, range: [near.xmin, near.xmax], slot: 10 })
    const b = shape({ ...req, domain: { ...near, xmin: lo, xmax: hi } }, 10)?.shape
    if (!b) return null
    let [a, z] = [Infinity, -Infinity]
    for (let k = 0; k < b.points.length; k += 3) if (Number.isFinite(b.points[k])) [a, z] = [Math.min(a, b.points[k]), Math.max(z, b.points[k])]
    return z > a ? [Math.max(lo, a), Math.min(hi, z)] : null
  })
  // 2 度目は、つぶす幅も図形のある所だけにする（同じ枚数で細かく調べられる）
  const fine = $derived.by(() => {
    if (placed || !reach) return rough
    const pad = (range[1] - range[0]) / 40
    return ask1(near, null, 1, [Math.max(range[0], reach[0] - pad), Math.min(range[1], reach[1] + pad)])
  })
  // 届くまで、前の影を出したままにする
  let lastShadow: Got | null = null
  const shadow = $derived.by(() => {
    // 回っている間は、1 度の計算で（図形の回りだけ。入れ物が広がれば、次の図はその回り）
    const now = live ? (ask1(around(), null, 0) ?? latest.get(0)) : (fine ?? rough)
    if (now) lastShadow = now
    return now ?? lastShadow
  })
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
    const r = placed ? shadow?.shape?.range : oblique ? reach : null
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
    coordStates({ dims, axes, slice, ranged, placed, color }).map((s, k) =>
      !oblique ? s : k === h ? { ...s, name: left, ...(placed ? {} : { text: `= ${num(cut)}` }) } : s.state === 'axis' ? { ...s, name: `${s.name}′` } : s))
  const setCut = (v: number) => (linked ? onSlice(h, v) : (ownCut = v))
  type Cut = { shape: Shape | null; segments: [P3, P3][]; points: P3[] }
  const lastCut = new Map<number, Cut>()
  function sectionAt(c: number, slot: number): { cut: Cut | null; note: string } {
    if (placed) {
      const s = shadow?.shape
      if (!s) return { cut: null, note: shadow ? '' : '計算中' }
      if (!s.hidden) return { cut: null, note: 'この図形の断面は出せません' }
      const got = { shape: null, ...cutShape(s, c / size) }
      return { cut: got, note: got.segments.length + got.points.length === 0 ? '空' : '' }
    }
    const got = live ? (ask1(around(), c / size, slot) ?? latest.get(slot)) : ask1(near, c / size, slot)
    if (!got) return { cut: lastCut.get(slot) ?? null, note: lastCut.has(slot) ? '' : '計算中' }
    const now = { shape: got.shape, segments: [], points: [] }
    lastCut.set(slot, now)
    return { cut: now, note: got.error ? '断面を計算できません' : got.shape ? '' : '見つからない' }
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
  let picked = $state<{ point: P3; key: string; values: number[]; spans: [number, number][]; note: string } | null>(null)
  const pickKey = $derived(`${base.source}\n${turned.rotation.join()}\n${JSON.stringify(base.params)}`)
  const over = $derived(picked?.key === pickKey ? picked : null)
  /** 計算エンジンの準備を待っている、押した所 */
  let waiting: Hit[] | null = null
  $effect(() => {
    if (!relation?.ready || !waiting) return
    const hits = waiting
    untrack(() => pick(hits))
  })
  function pick(hits: Hit[]) {
    waiting = null
    if (hits.length === 0) return (picked = null)
    // 中身のある影は、視線が通る所の真ん中の点。面・線の影は、一番手前の点
    const deep = !placed && hits.length > 1
    const point = deep ? (hits[0].point.map((v, d) => (v + hits[1].point[d]) / 2) as unknown as P3) : hits[0].point
    if (placed) {
      const eps = ((shadow?.shape?.range?.[1] ?? 1) - (shadow?.shape?.range?.[0] ?? 0)) * 0.05
      return (picked = { point, key: pickKey, values: valuesOver(hits, point, box.half * 0.06, eps).map((v) => v * size), spans: [], note: shadow?.shape?.hidden ? '' : 'この図形では調べられません' })
    }
    if (!relation) return (picked = { point, key: pickKey, values: [], spans: [], note: 'この式では調べられません' })
    if (!relation.ready) {
      waiting = hits
      return (picked = { point, key: pickKey, values: [], spans: [], note: '計算中' })
    }
    const { center } = base.space
    const at = (v: number) => {
      const q = Array.from({ length: turned.matrix.length }, (_, k) => slice[k] ?? 0)
      axes.forEach((a, d) => (q[a] = point[d]))
      q[h] = v
      return relation!.value(unturn(turned.matrix, center, q).slice(0, dims))
    }
    const got = solveOver(at, range[0], range[1])
    picked = {
      point,
      key: pickKey,
      values: relation.equation ? distinct(got.roots, (range[1] - range[0]) * 1e-4).map((v) => v * size) : [],
      spans: relation.equation ? [] : got.inside.map(([a, b]) => [a * size, b * size]),
      note: '',
    }
  }

  const step = $derived(niceStep(span[1] - span[0], 200))
  const names = $derived(axes.map((k) => (oblique ? `${prettyName(coordName(k))}′` : prettyName(coordName(k)))) as [string, string, string])

  // ---- 大きさ（ComplexCard と同じ考え） ----
  const narrow = $derived(width < 600 || height < 420)
  let opened = $state(false)
  const mini = $derived(narrow && !opened)
  const coarse = typeof matchMedia === 'function' && matchMedia('(pointer: coarse)').matches
  const barH = coarse ? 44 : 28
  const cardW = $derived(mini ? Math.min(width - 16, 236) : Math.min(width - 16, 470))
  const inner = $derived(cardW - (mini ? 10 : 18))
  const room = $derived(height - 16 - 52 - 3 * (barH + 6) - 74)
  const side = $derived(mini ? (inner - 6) / 2 : Math.max(130, Math.min((inner - 8) / 2, room)))
  const small = $derived(Math.floor(Math.min((inner - 12) / 4, (side - 22) / 2)))
  let yaw = $state(0.6)
  let pitch = $state(0.45)
  const turn = (a: number, b: number) => { yaw = a; pitch = b }
  const setNormal = (k: number, v: number) => {
    const next = normal.map((x) => +x.toPrecision(6))
    next[k] = v
    own = next
  }
</script>

<div class="shadow-card" class:mini style:width="{cardW}px" style:max-height="{height - 16 - 52}px" style:--bar="{barH}px" role="group" aria-label="式 {index} の影と断面">
  {#if narrow}
    <button type="button" class="size" aria-label={opened ? '小さくする' : '大きくする'} title={opened ? '小さくする' : '大きくする'} onclick={() => (opened = !opened)}>{opened ? '⤡' : '⤢'}</button>
  {/if}
  {#if !mini}
    <div class="bar" class:room={narrow}>
      <span class="which">式 {index}</span>
      <button type="button" aria-pressed={view === 'cut'} onclick={() => show('cut')}>影と断面</button>
      <button type="button" aria-pressed={many} title="同じ間隔の値で切った断面を並べる" onclick={() => show('many')}>断面を並べる</button>
      <button type="button" aria-pressed={view === 'turn'} title="本体の図を、2 つの座標平面で同時に回す" onclick={() => show('turn')}>回す</button>
      <button type="button" class="close" aria-label="閉じる" title="閉じる" onclick={onClose}>×</button>
    </div>
  {/if}
  <!-- 低い画面（キーボードを開いたスマホ）では、ここだけ縦に送る -->
  <div class="body">
  {#if !mini}
    <!-- 座標ごとの扱い: 見えている（横・奥・縦）・固定した値・色・影でつぶした -->
    <div class="coords" aria-label="座標の一覧">
      {#each states as c (c.name)}<span class="coord {c.state}"><i>{c.name}</i> {c.text}</span>{/each}
    </div>
  {/if}
  {#if many && !mini}
    <div class="panes many" style:height="{side + 18}px">
      {#each row as r, k (k)}
        <button type="button" class="frame" style:width="{small}px" title="この値で切る" onclick={() => { setCut(+r.c.toPrecision(6)); show('cut') }}>
          <ShadowPane width={small} height={small} center={box.center} half={box.half} shadow={null} section={r.cut} mark={null} {names} {yaw} {pitch} label="断面 {left} = {num(r.c)}" note={r.note} onTurn={turn} />
          <span>{num(r.c)}</span>
        </button>
      {/each}
    </div>
  {:else}
    <div class="panes">
      <div>
        <ShadowPane width={side} height={side} center={box.center} half={box.half} shadow={shadow?.shape ?? null} section={single?.cut ?? null} mark={over?.point ?? null} {names} {yaw} {pitch} label="影" note={!shadow ? '計算中' : shadow.error ? '影を計算できません' : shadow.shape ? '' : '見つからない'} onTurn={turn} onPick={pick} />
        <p class="title">影: {view === 'turn' ? angles : `${left} の向きにつぶす`}</p>
      </div>
      <div>
        <ShadowPane width={side} height={side} center={box.center} half={box.half} shadow={null} section={single?.cut ?? null} mark={null} {names} {yaw} {pitch} label="断面" note={single?.note ?? ''} onTurn={turn} />
        <p class="title">断面: {left} = {num(cut)}{solid ? '（枠だけ）' : ''}</p>
      </div>
    </div>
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
  {:else if !mini}
    <div class="bar">
      <span class="lead">切る値</span>
      <input type="range" min={Math.min(span[0], cut)} max={Math.max(span[1], cut)} {step} value={cut} aria-label="断面の値" oninput={(e) => setCut(e.currentTarget.valueAsNumber)} />
      <EditableValue value={+cut.toPrecision(6)} chars={6} label="断面の値" onChange={setCut} />
    </div>
    <div class="bar normal">
      <span class="lead" title="切る面 ax + by + … = c の係数。影もこの向きにつぶす">切る向き</span>
      <span class="numbers">
        {#each normal as v, k (k)}<EditableValue value={+v.toPrecision(3)} chars={4} label="切る向きの {coordName(k)} の成分" onChange={(x) => setNormal(k, x)} />{/each}
      </span>
      {#if own}
        <button type="button" disabled={!oblique} title="本体の図も、この向きに回す" onclick={() => { const c = cut / size; onRotation(turned.rotation); own = null; if (placed) ownCut = c; else onSlice(h, c) }}>図へ</button>
        <button type="button" onclick={() => { own = null; ownCut = null }}>戻す</button>
      {:else}
        <button type="button" class="wide" title="全部の座標を同じだけ使う向き（1, 1, …, 1）で切る" onclick={() => { own = normal.map(() => 1); ownCut = null }}>斜めに切る</button>
      {/if}
    </div>
  {/if}
  {#if !mini}
    <p class="over" role="status">
      {#if !over}
        影の点を押すと、その上にある {left} の値を出します
      {:else if over.note}
        {over.note}
      {:else if over.values.length + over.spans.length === 0}
        この点の上: 見つからない
      {:else}
        この点の上{solid ? '（面の所だけ）' : ''}: {left} =
        {#each over.values as v, k (k)}<button type="button" class="value" title="この値で切る" onclick={() => setCut(+v.toPrecision(8))}>{num(v)}</button>{/each}
        {#each over.spans as s, k (k)}<span>{k > 0 ? '、' : ''}{num(s[0])} 〜 {num(s[1])}</span>{/each}
      {/if}
    </p>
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
    padding: 0 8px 4px;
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
    overflow-y: auto;
    scrollbar-width: thin;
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
    height: 24px;
    color: var(--text);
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
