<script lang="ts">
  // 世界の向きを巡る・探す・覚える（中身は ndTour.ts）。右上の ▾ の［向きを巡る・探す・覚える］から開く。
  // 動かすのは世界の回転だけ。閉じると巡りは止まる
  import { onDestroy } from 'svelte'
  import { coordName, prettyName } from './params'
  import { observedAxes, type NdView } from './ndView'
  import { between, choose3, ease, matrixOf, sampleRows, searchTurn, seconds, target, turnOf, type Leg, type Matrix, type SearchKind } from './ndTour'
  import type { NamedTurn, TourKind, TourState, Turn } from './ndTourSave'
  import type { NdLens } from './ndFrame'
  import type { Space } from './types'

  interface Props {
    view: NdView
    space: Space
    /** 視点までの距離（0 なら透視なし） */
    distance: number
    /** 2 段目の透視（奥行きは座標の番号） */
    second?: NdLens['second']
    /** 座標の番号 → 範囲（範囲の箱が画面に固定なら無し） */
    ranges?: Record<number, readonly [number, number]>
    /** 描いてある図の点（見ている座標の並び） */
    points: () => Promise<{ rows: number[][][]; missing: number }>
    onView: (change: Partial<NdView>) => void
    /** 動いている間は粗く計算する */
    onMoving: (on: boolean) => void
    onClose: () => void
  }
  let { view, space, distance, second, ranges, points, onView, onMoving, onClose }: Props = $props()

  type Way = TourKind | SearchKind
  const WAYS: { way: Way; label: string }[] = [
    { way: 'axes', label: '軸を順に入れ替える' },
    { way: 'seed', label: '種で決まる道を巡る' },
    { way: 'spread', label: '広がって見える向きを探す' },
    { way: 'clear', label: '重なりの少ない向きを探す' },
  ]
  // svelte-ignore state_referenced_locally
  let way = $state<Way>(view.tour?.kind ?? 'axes')
  // svelte-ignore state_referenced_locally
  let seed = $state(view.tour?.seed ?? 1)
  let playing = $state(false)
  let searching = $state(false)
  let text = $state('')
  let name = $state('')
  const tours = $derived(way === 'axes' || way === 'seed')
  const seen = $derived(observedAxes(space, view.n, view.depth))
  const free = $derived.by(() => {
    for (let k = 1; ; k++) if (!view.turns?.some((t) => t.name === `向き ${k}`)) return `向き ${k}`
  })
  const hint = $derived(
    way === 'axes' ? `${view.n} 本から画面の 3 本を選ぶ ${choose3(view.n).length} 通りを、1 本ずつ入れ替えて 1 周する`
    : way === 'seed' ? '同じ種なら、いつも同じ道。どの向きも同じ出やすさ'
    : way === 'spread' ? '図の点の標本で、像の点の散らばりが一番大きい向き'
    : '元は離れているのに、像では近い点の組が一番少ない向き',
  )

  interface Walk {
    leg: Leg
    secs: number
    /** 時間の割合 0〜1 */
    t: number
    /** 巡りの区間の番号。null なら、決まった向きへ 1 回だけ（着いたら turn そのものにする） */
    at: number | null
    /** 巡りの始めの向きまでの道なら、着く向きの番号 */
    into?: number
    turn?: Turn
  }
  let walk: Walk | null = null
  let frame = 0
  /** 自分で最後に渡した角（ほかで変わったら止める） */
  let mine = ''
  const textOf = (t: Turn | undefined) => JSON.stringify(t ?? {})
  const sameTurn = (a: Matrix, b: Matrix) => a.every((r, i) => r.every((v, j) => Math.abs(v - b[i][j]) < 1e-9))
  const stage = (kind: TourKind, k: number) => target(kind, seed, k, view.n)
  /** 今の巡りの記録。無ければ、今の向きを戻り先にして作る */
  const record = (): TourState => (view.tour ? $state.snapshot(view.tour) : { kind: tours ? (way as TourKind) : 'axes', seed, at: -1, t: 0, home: { ...view.turn } })

  function put(turn: Turn, tour: TourState) {
    mine = textOf(turn)
    onView({ turn, tour })
  }
  function start(w: Walk) {
    walk = w
    mine = textOf(view.turn)
    if (playing) return
    playing = true
    onMoving(true)
    let last = performance.now()
    frame = requestAnimationFrame(function step(now: number) {
      const dt = Math.min(0.1, Math.max(0, (now - last) / 1000))
      last = now
      if (textOf(view.turn) !== mine) return stop()
      advance(dt)
      if (playing) frame = requestAnimationFrame(step)
    })
  }
  function advance(dt: number) {
    if (!walk) return
    const w = walk
    w.t = w.secs > 0 ? Math.min(1, w.t + dt / w.secs) : 1
    const home = record()
    if (w.at === null) {
      const done = w.t >= 1
      put(done && w.turn ? w.turn : turnOf(w.leg.at(ease(w.t)), space, view.n, view.depth), home)
      if (done) stop()
      return
    }
    const kind = way as TourKind
    const turn = turnOf(w.leg.at(ease(w.t)), space, view.n, view.depth)
    put(turn, { kind, seed, at: w.at, t: w.into === undefined ? w.t : 0, home: home.home })
    if (w.t >= 1) leave(w.into ?? w.at + 1)
  }
  /** k 番目の向きから、次の区間へ */
  function leave(k: number) {
    const leg = between(stage(way as TourKind, k), stage(way as TourKind, k + 1))
    walk = { leg, secs: seconds(leg), t: 0, at: k }
    if (way === 'axes') {
      const all = choose3(view.n)
      text = `${((k + 1) % all.length) + 1} / ${all.length}: 画面に ${all[(k + 1) % all.length].map((j) => prettyName(coordName(seen[j]))).join('・')} が出る向きへ`
    } else text = `種 ${seed} の区間 ${k + 1}`
  }
  function stop() {
    cancelAnimationFrame(frame)
    walk = null
    if (!playing) return
    playing = false
    onMoving(false)
  }
  onDestroy(stop)
  // 見る次元・画面の軸が変わったら、道が変わるので止める
  let shape = ''
  $effect(() => {
    const now = `${view.n}:${space.axes}`
    if (shape && shape !== now) stop()
    shape = now
  })

  function play() {
    if (playing) return stop()
    if (!tours) return void search(way as SearchKind)
    const kind = way as TourKind
    const here = matrixOf(space, view)
    const old = view.tour
    const mineToo = !!old && old.kind === kind && (kind === 'axes' || old.seed === seed)
    if (mineToo && old.at >= 0) {
      // 止めた所のままなら、続きから
      const leg = between(stage(kind, old.at), stage(kind, old.at + 1))
      if (sameTurn(leg.at(ease(old.t)), here)) {
        const t = old.t
        leave(old.at)
        return start({ ...walk!, t })
      }
    }
    const k = mineToo ? old.at + 1 : 0
    const leg = between(here, stage(kind, k))
    text = '巡りの始めの向きへ'
    start({ leg, secs: seconds(leg), t: 0, at: k - 1, into: k })
  }
  /** 決まった向きへ、最短の回転で動く */
  function go(to: Matrix, turn: Turn) {
    const leg = between(matrixOf(space, view), to)
    start({ leg, secs: Math.min(3, seconds(leg)), t: 0, at: null, turn })
  }
  const percent = (v: number) => `${+(100 * v).toPrecision(2)}%`
  async function search(kind: SearchKind) {
    if (searching) return
    searching = true
    text = '図の点を集めています…'
    try {
      const [n, before] = [view.n, textOf(view.turn)]
      const got = await points()
      if (view.n !== n || textOf(view.turn) !== before || way !== kind) return void (text = '向きが変わったので、やめました')
      const all = sampleRows(got.rows, 240, (p) => !ranges || p.every((v, k) => !ranges[seen[k]] || (v >= ranges[seen[k]][0] && v <= ranges[seen[k]][1])))
      const rest = got.missing > 0 ? `。点を集められない ${got.missing} 行は入れていない` : ''
      if (all.length < 2) return void (text = `範囲の中に、比べられる点が見つかりません${rest}`)
      // 視点を動かしていれば、視点からの差で比べる（本体と同じ像）
      const best = searchTurn(all.map((p) => p.map((v, k) => v - (view.eye?.[seen[k]] ?? 0))), kind, { start: matrixOf(space, view), distance, seed, ...(second ? { second: { depth: seen.indexOf(second.depth), distance: second.distance } } : {}), ...(view.mix ? { mix: { at: Object.fromEntries(seen.flatMap((k, i) => (view.mix!.at[k] ? [[i, view.mix!.at[k]]] : []))) } } : {}) })
      const score = kind === 'spread' ? `散らばり ${+best.from.spread.toPrecision(3)} → ${+best.spread.toPrecision(3)}` : `重なり ${percent(best.from.overlap)} → ${percent(best.overlap)}`
      text = `${score}（点 ${best.points} 個の標本・${best.tried} 通りの向きの中で一番。全部は調べていない${rest}）`
      go(best.turn, turnOf(best.turn, space, view.n, view.depth))
    } finally {
      searching = false
    }
  }

  function keep() {
    const label = name.trim() || free
    onView({ turns: [...(view.turns ?? []).filter((t) => t.name !== label), { name: label, n: view.n, turn: { ...view.turn } }] })
    name = ''
    text = `「${label}」を覚えました`
  }
  /** その向きが、見ていない座標を回していないか */
  const fits = (t: NamedTurn) => Object.keys(t.turn).every((k) => k.split('.').every((c) => seen.includes(Number(c))))
  function recall(t: NamedTurn) {
    stop()
    text = `「${t.name}」の向きへ`
    go(matrixOf(space, { ...view, turn: t.turn }), { ...t.turn })
  }
  function forget(t: NamedTurn) {
    const rest = (view.turns ?? []).filter((o) => o.name !== t.name)
    onView({ turns: rest.length > 0 ? rest : undefined })
  }
  function back() {
    stop()
    if (!view.tour) return
    onView({ turn: { ...view.tour.home }, tour: undefined })
    text = '元の向きに戻しました'
  }
</script>

<div class="nd-tour" role="group" aria-label="世界の向きを巡る・探す・覚える">
  <div class="line">
    <button class="play" aria-label={playing ? '世界の巡りを止める' : tours ? '世界の向きを巡る' : '向きを探す'} title={playing ? '止める' : tours ? '巡る' : '探す'} disabled={searching} onclick={play}>{playing ? '❚❚' : '▶'}</button>
    <select value={way} aria-label="向きの選び方" onchange={(e) => { stop(); way = e.currentTarget.value as Way; text = '' }}>
      {#each WAYS as w (w.way)}<option value={w.way}>{w.label}</option>{/each}
    </select>
    <button aria-label="閉じる" title="閉じる" onclick={() => { stop(); onClose() }}>×</button>
  </div>
  <p class="text">{text || hint}</p>
  <div class="line">
    <label class:off={way === 'axes'}>種 <input type="number" min="0" max="1000000" step="1" disabled={way === 'axes'} value={seed} onchange={(e) => { stop(); const v = e.currentTarget.valueAsNumber; seed = Number.isFinite(v) ? Math.min(1e6, Math.max(0, Math.round(v))) : 1; e.currentTarget.value = String(seed) }} /></label>
    <button class="wide" disabled={!view.tour} title="巡る・探す・呼び出す前の、世界の回転そのものに戻す" onclick={back}>元の画面に戻す</button>
  </div>
  <form class="line" onsubmit={(e) => { e.preventDefault(); stop(); keep() }}>
    <input class="name" bind:value={name} placeholder={free} aria-label="今の向きの名前" />
    <button class="wide" type="submit" title="今の世界の向きに名前を付けて覚える">覚える</button>
  </form>
  {#if view.turns}
    <ul>
      {#each view.turns as t (t.name)}
        <li>
          <button class="call" disabled={!fits(t)} title={fits(t) ? 'この向きへ' : `${t.n}D で見ると呼び出せる`} onclick={() => recall(t)}><span>{t.name}</span><small>{t.n}D</small></button>
          <button aria-label="「{t.name}」を消す" title="消す" onclick={() => forget(t)}>×</button>
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .nd-tour { position: fixed; top: 144px; right: 12px; z-index: 5; box-sizing: border-box; width: min(290px, calc(100vw - 24px)); max-height: calc(100dvh - 156px); overflow-y: auto; padding: 4px; border: 1px solid var(--border-strong); border-radius: 8px; background: var(--panel); font-size: 13px }
  .line, li { display: flex; align-items: center; gap: 4px }
  button, select, input { font: inherit; color: var(--text) }
  button { min-width: 36px; min-height: 36px; padding: 0 8px; border: none; border-radius: 6px; background: none; cursor: pointer }
  button:hover:not(:disabled) { background: var(--hover) }
  button:disabled { opacity: 0.35; cursor: default }
  .play { font-variant-emoji: text }
  select { flex: 1; min-width: 0; height: 32px; border: 1px solid var(--border); border-radius: 6px; background: var(--panel) }
  .text { box-sizing: border-box; height: 4.3em; margin: 4px 8px; overflow-y: auto; font-size: 12px; line-height: 1.4; color: var(--muted) }
  label { flex: 1; padding-left: 8px }
  .off { opacity: 0.35 }
  input { box-sizing: border-box; width: 78px; height: 30px; padding: 0 6px; border: 1px solid var(--border); border-radius: 6px; background: var(--panel) }
  .name { flex: 1; min-width: 0 }
  ul { margin: 4px 0 0; padding: 4px 0 0; border-top: 1px solid var(--border); list-style: none }
  .call { flex: 1; min-width: 0; display: flex; align-items: center; gap: 8px; text-align: left }
  .call span { flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap }
  small { color: var(--muted) }
  button:focus-visible, select:focus-visible, input:focus-visible { outline: 2px solid var(--ink); outline-offset: -2px }
</style>
