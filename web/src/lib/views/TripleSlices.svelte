<script lang="ts">
  // 3 つの断面（文書 30 の DF12）の枠: 題・ボタン・小窓（SlicePane）・点の座標と値、本体の図の 3 枚の面と印。
  // ⚙「3 つの断面」を入れた見えている行があるときだけ App が置く。グラフの上に重ねるので、ほかの欄の位置は変わらない。
  // 狭い画面では 1 枚ずつ（xy・yz・zx の切り替え）。置き場・大きさ・切り替えは行の ⚙ の値（panel.…）なので、保存・共有に入る
  import { onDestroy, untrack } from 'svelte'
  import type { Viewer } from '../Viewer'
  import type { Domain, PlotItem, PlotRequest } from '../types'
  import { askView, requestSliceVolume, whenIdle } from '../plotClient'
  import { planeName, type FlatPlane } from '../flatSlice'
  import { nextVolumeStage, volumeBoxOk, volumeRequest, type SliceVolumeData } from '../sliceVolume'
  import {
    changedCross, crossScene, crossText, draggedPlace, flatCross, gridStamp, HEAD_PX, LINE_PX, TOUCH_HEAD_PX, PLANE_COLORS, planeScene, readingArgs, readingText, snapCross,
    TRIPLE_BIG, TRIPLE_PLANES, TRIPLE_SIZE, TRIPLE_SIZES, tripleBig, tripleLayout, tripleSize, type P3, type Reading,
  } from '../tripleSlices'
  import SlicePane from './SlicePane.svelte'

  let {
    rows,
    main,
    mainPlane,
    box,
    names,
    dark,
    narrow,
    params,
    sizes,
    thorough,
    rev,
    base,
    onCross,
    onView,
    onClose,
  }: {
    /** 断面を出す行（上から順に重ねる） */
    rows: PlotItem[]
    main: Viewer
    /** 本体の表示: 3D なら null、2D なら平面（傾けた面・座標面なら undefined で、印を出さない） */
    mainPlane: FlatPlane | null | undefined
    box: Domain
    names: readonly [string, string, string]
    dark: boolean
    narrow: boolean
    params: Record<string, number>
    sizes: { res: number; ires: number }
    thorough: boolean
    rev: number
    base: (item: PlotItem) => PlotRequest | null
    /** 十字を at に（全部の行へ書く。スライダーに結んだ座標はスライダーを動かす） */
    onCross: (at: P3) => void
    /** 枠の置き場・大きさ・切り替えを書く（全部の行へ） */
    onView: (patch: Record<string, number | string | undefined>) => void
    onClose: () => void
  } = $props()

  let w = $state(0)
  let h = $state(0)

  /** 十字の点。動いた行の点に、ほかの行をそろえる */
  let last: P3 | null = null
  const at = $derived(changedCross(rows, box, last))
  $effect(() => {
    const now = at
    void rows.map((r) => r.view)
    untrack(() => {
      last = now
      onCross(now)
    })
  })

  // 枠を引いて動かしている間は、手元の値で描く（離したときに書く）
  let dragged = $state<Record<string, number> | null>(null)
  const view = $derived({ ...rows[0]?.view, ...dragged })
  const touch = typeof matchMedia === 'function' && matchMedia('(pointer: coarse)').matches
  const layout = $derived(tripleLayout(w, h, narrow, view, rows.length, touch))
  const big = $derived(tripleBig(view))
  const size = $derived(tripleSize(view))
  let grab: { x: number; y: number; left: number; top: number } | null = null
  function grabDown(e: PointerEvent) {
    if (e.button !== 0 || (e.target as HTMLElement).closest('button')) return
    e.preventDefault()
    ;(e.currentTarget as HTMLElement).setPointerCapture(e.pointerId)
    grab = { x: e.clientX, y: e.clientY, left: layout.left, top: layout.top }
  }
  function grabMove(e: PointerEvent) {
    if (grab) dragged = draggedPlace(grab, e.clientX - grab.x, e.clientY - grab.y, layout.free)
  }
  function grabUp() {
    if (dragged) onView(dragged)
    grab = null
    dragged = null
  }

  const move = (p: P3) => onCross(snapCross(p, box))

  // ---- ためた格子（文書 10 の SL5）: 行ごとに 1 つを、3 つの小窓で分け合う ----
  let volumes = $state.raw<ReadonlyMap<number, { key: string; data: SliceVolumeData }>>(new Map())
  const building = new Map<number, string>()
  let gone = false
  async function build(item: PlotItem) {
    const b = base(item)
    if (!b || !volumeBoxOk(box)) return
    const key = gridStamp(b, box, item.usedParams)
    if (building.get(item.id) === key) return
    building.set(item.id, key)
    const stale = () => gone || building.get(item.id) !== key || !rows.some((r) => r.id === item.id)
    const area = { ...box }
    const req = volumeRequest(b, area, b.space.axes as P3, b.space.perspective)
    let ms64: number | undefined
    for (let n = nextVolumeStage(0, false); n !== null; ) {
      await whenIdle()
      if (stale()) return
      const res = await requestSliceVolume(req, n, stale)
      if (stale() || !res.ok) return
      if (n === 64) ms64 = res.ms
      volumes = new Map(volumes).set(item.id, { key, data: { n, channels: res.channels, data: res.data, box: area } })
      n = nextVolumeStage(n, false, ms64)
    }
  }
  $effect(() => {
    const ids = new Set(rows.map((r) => r.id))
    untrack(() => {
      if (![...volumes.keys()].some((id) => !ids.has(id))) return
      volumes = new Map([...volumes].filter(([id]) => ids.has(id)))
      for (const id of [...building.keys()]) if (!ids.has(id)) building.delete(id)
    })
  })

  // ---- 点の値: 行ごとに 1 つずつ頼む（返事を待つ間に動いたら、最後の点だけ） ----
  let values = $state<Record<number, string>>({})
  const asking = new Set<number>()
  const wanted = new Map<number, string>()
  async function read(item: PlotItem) {
    const b = base(item)
    // 座標系を選んだ式の点は、図の座標がその座標系の値でないので読まない
    if (!b || b.coord) return void (values[item.id] = b ? '座標系の行の値は出せません' : '')
    const args = readingArgs(at, b.space)
    const key = JSON.stringify([args, b.source, b.params, b.definitions, b.view])
    if (wanted.get(item.id) === key) return
    wanted.set(item.id, key)
    if (asking.has(item.id)) return
    asking.add(item.id)
    let text: string
    try {
      text = readingText((await askView(b, 'slicepoint', args)).head as unknown as Reading)
    } catch (e) {
      text = e instanceof Error ? e.message : String(e)
    }
    asking.delete(item.id)
    if (gone) return
    values[item.id] = text
    if (wanted.get(item.id) !== key && rows.some((r) => r.id === item.id)) {
      wanted.delete(item.id)
      void read(item)
    }
  }
  $effect(() => {
    void [at, rev, rows.map((r) => r.id).join()]
    untrack(() => rows.forEach((r) => void read(r)))
  })

  // ---- 本体の図の印 ----
  /** 行の図・写した先の絵の番号と重ならない番号（imagePane.ts の IMAGE_ID） */
  const MARK_ID = 2 ** 29 - 16
  const FACE = 0.16
  /** 本体の面が値の色で塗ってある（［3 断面］）なら、枠だけを描く */
  const painted = $derived(rows.some((r) => r.volumeLook === 'slices'))
  $effect(() => {
    const [m, p, b, plane] = [main, at, box, mainPlane]
    for (const k of TRIPLE_PLANES) m.setOverlay(MARK_ID + k, plane === null ? planeScene(p, b, k) : null, { color: PLANE_COLORS[k], lineWidth: 2.5, opacity: painted ? 0 : FACE })
    m.setOverlay(MARK_ID + 3, plane === null ? crossScene(p, b) : plane === undefined ? null : flatCross(p, b, plane), { color: dark ? '#e0e0e0' : '#333333', lineWidth: 1.5, opacity: 1 })
  })
  onDestroy(() => {
    gone = true
    for (let k = 0; k < 4; k++) main.setOverlay(MARK_ID + k, null)
  })

  const nameOf = (p: FlatPlane) => planeName(names as [string, string, string], p)
  const nextSize = () => onView({ [TRIPLE_SIZE]: ({ s: 'm', m: 'l', l: undefined } as const)[size] })
</script>

<div class="room" bind:clientWidth={w} bind:clientHeight={h}>
  {#if w > 0 && h > 0}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
      class="triple"
      style:left="{layout.left}px"
      style:top="{layout.top}px"
      style:width="{layout.w}px"
      style:height="{layout.h}px"
      onpointerdown={(e) => e.stopPropagation()}
      onwheel={(e) => e.stopPropagation()}
    >
      <div class="head" style:height="{touch ? TOUCH_HEAD_PX : HEAD_PX}px" title="ここを引くと枠が動きます" onpointerdown={grabDown} onpointermove={grabMove} onpointerup={grabUp} onpointercancel={grabUp}>
        {#each layout.planes.length === 1 ? TRIPLE_PLANES : layout.planes as p (p)}
          {@const one = layout.planes.length === 1}
          <button
            class="tab"
            class:on={one && layout.planes[0] === p}
            style:--plane={PLANE_COLORS[p]}
            aria-pressed={one && layout.planes[0] === p}
            title={one ? `${nameOf(p)} の切り口を見る` : `${nameOf(p)} の切り口だけを大きく見る`}
            onclick={() => onView({ [TRIPLE_BIG]: p })}>{nameOf(p)}</button
          >
        {/each}
        {#if !narrow}
          <button class="tab" class:on={big === null} aria-pressed={big === null} title="3 つの切り口を並べる" onclick={() => onView({ [TRIPLE_BIG]: undefined })}>並べる</button>
        {/if}
        <span class="grip" aria-hidden="true">⠿</span>
        <button class="tool" title="小窓の大きさ（小 → 中 → 大）" aria-label="小窓の大きさを変える（今は{['小', '中', '大'][TRIPLE_SIZES.indexOf(size)]}）" onclick={nextSize}>{['小', '中', '大'][TRIPLE_SIZES.indexOf(size)]}</button>
        <button class="tool" title="3 つの断面を閉じる（⚙ の「3 つの断面」を切る）" aria-label="3 つの断面を閉じる" onclick={onClose}>×</button>
      </div>
      <div class="panes">
        {#each narrow || layout.planes.length === 1 ? [{ key: 'one', p: layout.planes[0] }] : layout.planes.map((p) => ({ key: String(p), p })) as s (s.key)}
          <SlicePane plane={s.p} {rows} {at} {box} {names} side={layout.side} {dark} {params} {sizes} {thorough} {rev} {base} {volumes} onMove={move} onHeavy={(it) => void build(it)} />
        {/each}
      </div>
      <div class="lines" aria-live="off">
        <div class="line" style:height="{LINE_PX}px">{crossText(at, names)}</div>
        {#each rows as r (r.id)}
          <div class="line" style:height="{LINE_PX}px"><span class="dot" style:background={r.color}></span>{values[r.id] ?? ''}</div>
        {/each}
      </div>
    </div>
  {/if}
</div>

<style>
  /* グラフの見えている所。操作はグラフに通し、枠だけが受ける */
  .room {
    position: absolute;
    inset: 0;
    z-index: 2;
    pointer-events: none;
    overflow: hidden;
  }
  .triple {
    position: absolute;
    box-sizing: border-box;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--panel);
    color: var(--text);
    pointer-events: auto;
    overflow: hidden;
  }
  .head {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 0 3px;
    cursor: move;
    touch-action: none;
    box-sizing: border-box;
  }
  .grip {
    flex: 1;
    text-align: center;
    color: var(--muted);
    font-size: 12px;
    overflow: hidden;
  }
  .tab,
  .tool {
    height: 22px;
    min-width: 24px;
    padding: 0 6px;
    border: 1px solid var(--border-strong);
    border-radius: 4px;
    background: var(--panel);
    color: var(--text);
    font-size: 12px;
    line-height: 18px;
    cursor: pointer;
    flex: none;
  }
  .tab {
    border-bottom: 3px solid var(--plane, var(--border-strong));
  }
  .tab.on {
    font-weight: 700;
    background: color-mix(in srgb, var(--plane, var(--border-strong)) 20%, var(--panel));
  }
  .panes {
    display: flex;
    justify-content: center;
    gap: 4px;
    padding: 0 3px;
  }
  .lines {
    padding: 2px 6px 0;
    font: 12px var(--mono);
  }
  .line {
    line-height: 18px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .dot {
    display: inline-block;
    width: 8px;
    height: 8px;
    margin-right: 5px;
    border-radius: 50%;
  }
</style>
