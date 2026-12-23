<script lang="ts">
  // 3 つの断面（文書 30 の DF12）の小窓 1 つ: 平面 1 枚の切り口を、専用の Viewer（2D）に描く。上に十字を重ね、引くと位置を知らせる。
  // 計算と塗りは 1 枚の断面（文書 10 の SL2・SL4・SL5）と同じ道:
  //   1. 画素ごとに描ける式は、位置を動かしても uniform を変えるだけ（頼まない）
  //   2. 重い値の塗りは、ためた格子（volumes。3 つの小窓で 1 つを分け合う）から切る
  //   3. ほかの式は、動かしている間は粗く頼む
  // どれも、止まったら細かく頼んで正確な 1 枚にする。小窓を出していない平面は、部品ごと無いので何も計算しない
  import { onDestroy, onMount, untrack } from 'svelte'
  import { Viewer } from '../Viewer'
  import type { Domain, PlotItem, PlotRequest } from '../types'
  import { Budget, BUDGET_MS } from '../budget'
  import { releasePlot, requestSlicePane } from '../plotClient'
  import { cycle, cycleDomain, type FlatPlane } from '../flatSlice'
  import type { Rect } from '../flatView'
  import type { SliceVolumeData } from '../sliceVolume'
  import { crossPlanes, fromPixel, gridStamp, inPlane, keyMove, movedInPlane, PLANE_COLORS, sliceId, sliceKey, sliceRequest, sliceSizes, toPixel, type P3 } from '../tripleSlices'

  let {
    plane,
    rows,
    at,
    box,
    names,
    side,
    dark,
    params,
    sizes,
    thorough,
    rev,
    base,
    volumes,
    onMove,
    onHeavy,
  }: {
    plane: FlatPlane
    rows: PlotItem[]
    at: P3
    /** 設定の箱（表示中の座標の順） */
    box: Domain
    /** 座標の名前（横, 奥, 縦） */
    names: readonly [string, string, string]
    side: number
    dark: boolean
    /** スライダーの値（画素ごとの層の uniform） */
    params: Record<string, number>
    /** 設定の細かさ */
    sizes: { res: number; ires: number }
    thorough: boolean
    /** 行の本体の頼みが変わるたびに増える数 */
    rev: number
    /** 行の最後の頼み（1 枚の断面に直す前。無ければまだ） */
    base: (item: PlotItem) => PlotRequest | null
    /** 行ごとの、ためた格子（鍵は、作ったときの頼みの鍵） */
    volumes: ReadonlyMap<number, { key: string; data: SliceVolumeData }>
    onMove: (at: P3) => void
    /** 画素ごとに描けない、重い値の塗りの行（格子をためてほしい） */
    onHeavy: (item: PlotItem) => void
  } = $props()

  /** 止まったとみなすまでの時間（ms） */
  const REST_MS = 140

  let el = $state<HTMLDivElement | null>(null)
  let viewer = $state.raw<Viewer | null>(null)
  let failed = $state('')
  /** 小窓に映っている範囲 */
  let rect = $state.raw<Rect | null>(null)
  /** 行ごとの描けない理由（1 行目だけ出す） */
  let errors = $state<Record<number, string>>({})

  /** 行ごとの、最後に描いたもの・頼んでいるもの */
  type Drawn = { key: string; pos: number; fine: boolean; busy: boolean; again: boolean; paint: boolean; style: string }
  const drawn = new Map<number, Drawn>()
  /** 行ごとの、Viewer に置いたためた格子 */
  const placedVolume = new Map<number, SliceVolumeData>()
  const budget = new Budget()
  let moving = false
  let timer: ReturnType<typeof setTimeout> | undefined

  const own = $derived(inPlane(at, plane))
  const flatBox = $derived(cycleDomain(box, plane))
  const axisNames = $derived(cycle(names as [string, string, string], plane))
  const cross = $derived(rect ? toPixel(rect, side, side, own.u, own.v) : null)
  const lines = $derived(crossPlanes(plane))

  onMount(() => {
    try {
      const v = new Viewer(el!, () => false, { pane: true, nameTop: () => 24 })
      v.onViewRect = (r) => {
        if (viewer !== v) return
        rect = r
        v.setFlatCompute(r)
        changed()
      }
      v.onContextRestored = () => {
        drawn.clear()
        placedVolume.clear()
        changed()
      }
      v.setDark(dark)
      v.setAxisNames([...axisNames])
      v.setDomain(flatBox, true)
      v.setFlat(true)
      v.setPerspective(0)
      v.resetCamera()
      viewer = v
      rect = v.flatView()
      v.setFlatCompute(rect)
    } catch (e) {
      failed = `小窓を作れません（${e instanceof Error ? e.message : String(e)}）`
      el?.replaceChildren()
    }
  })
  onDestroy(() => {
    clearTimeout(timer)
    const v = viewer
    viewer = null
    for (const id of drawn.keys()) releasePlot(sliceId(id, plane))
    v?.dispose()
  })

  $effect(() => viewer?.setDark(dark))
  $effect(() => viewer?.setGpuParams(params))
  // 平面・設定の箱が変わった: 視点を合わせ直す（描いてある前の平面の絵は消す）
  let shownPlane = untrack(() => plane)
  $effect(() => {
    const v = viewer
    if (!v) return
    const [d, n, p] = [flatBox, axisNames, plane]
    untrack(() => {
      if (p !== shownPlane) {
        for (const id of [...drawn.keys()]) forget(v, id, shownPlane)
        shownPlane = p
      }
      v.setAxisNames([...n])
      v.setSliceVolumePlane(p)
      v.setDomain(d, true)
      rect = v.flatView()
      v.setFlatCompute(rect)
    })
  })
  // 小窓の大きさが変わった: キャンバスが変わった後に、箱が全部入る視点に戻す
  $effect(() => {
    void side
    const v = viewer
    if (!v) return
    const t = setTimeout(() => viewer === v && v.resetCamera(), 60)
    return () => clearTimeout(t)
  })

  // 位置: 画素ごとの層・格子の層は、同じコマで動く
  $effect(() => {
    const [v, depth] = [viewer, own.depth]
    if (!v) return
    v.setFlatPos(depth, depth)
    untrack(changed)
  })
  // 行・計算の入力・範囲が変わった
  $effect(() => {
    void [rev, rows.map((r) => `${r.id}:${r.usedParams}`).join(), rect, side, sizes.res, sizes.ires, thorough]
    untrack(changed)
  })
  // 行の見た目（計算し直さない）
  const styleOf = (r: PlotItem) =>
    JSON.stringify([r.color, r.visible, r.opacity, r.lineWidth, r.grid, r.hidden, r.paintRange, r.bands, r.valueColor, r.heightColor, r.render])
  $effect(() => {
    const now = rows.map((r) => [r, styleOf(r)] as const)
    untrack(() => {
      for (const [r, s] of now) {
        const d = drawn.get(r.id)
        if (!d || d.style === s || d.key === '') continue
        d.style = s
        viewer?.setStyle(r.id, r)
      }
    })
  })
  // 格子が届いた
  $effect(() => {
    void volumes
    untrack(() => rows.forEach(showVolume))
  })

  /** 何かが動いた: 動かしている間の描き方にし、止まったら細かく頼む */
  function changed() {
    if (!viewer) return
    moving = true
    clearTimeout(timer)
    timer = setTimeout(() => {
      moving = false
      all()
    }, REST_MS)
    all()
  }

  /** 行の絵・ためた格子・計算担当が覚えた形を捨てる（of は描いたときの平面） */
  function forget(v: Viewer, id: number, of: FlatPlane) {
    v.setSliceVolume(id, null)
    v.removePlot(id)
    placedVolume.delete(id)
    releasePlot(sliceId(id, of))
    drawn.delete(id)
    delete errors[id]
  }

  function all() {
    const v = viewer
    if (!v) return
    const shown = new Set(rows.map((r) => r.id))
    for (const id of [...drawn.keys()]) {
      if (shown.has(id)) continue
      forget(v, id, plane)
    }
    for (const r of rows) void refresh(r)
  }

  /** 行の今の頼み（動かしている間は、測った時間から粗くする） */
  function requestOf(row: PlotItem): PlotRequest | null {
    const b = base(row)
    if (!b || !rect) return null
    const full = sliceSizes(sizes.res, sizes.ires, side)
    const scale = moving ? budget.scaleFor(row.id, full) : 1
    const down = (n: number, min: number) => Math.min(n, Math.max(min, Math.round(n * scale)))
    return sliceRequest(b, { plane, at, box, rect, sizes: { res: down(full.res, 20), ires: down(full.ires, 16) }, moving, thorough })
  }

  /** 行の今の式の、ためた格子（平面・映っている範囲によらない） */
  const volumeOf = (row: PlotItem) => {
    const vol = volumes.get(row.id)
    const b = vol && base(row)
    return b && vol.key === gridStamp(b, box, row.usedParams) ? vol : undefined
  }
  /** 位置を動かしている間、頼まずに描ける行か（画素ごとの層・ためた格子） */
  const follows = (row: PlotItem, d: Drawn, key: string) => d.key === key && (viewer!.gpuShown(row.id) || (d.paint && volumeOf(row) !== undefined))

  function showVolume(row: PlotItem) {
    const v = viewer
    const d = drawn.get(row.id)
    if (!v || !d || !d.paint) return
    const vol = volumeOf(row)
    if (vol && vol.data !== placedVolume.get(row.id)) {
      v.setSliceVolume(row.id, vol.data, vol.key)
      placedVolume.set(row.id, vol.data)
    } else if (!vol && placedVolume.delete(row.id)) v.setSliceVolume(row.id, null)
    v.showSliceVolume(row.id, !!vol && !(d.fine && d.pos === own.depth))
  }

  async function refresh(row: PlotItem) {
    const v = viewer
    const req = requestOf(row)
    if (!v || !req) return
    const key = sliceKey(req, row.usedParams)
    const pos = req.flatPos ?? 0
    let d = drawn.get(row.id)
    if (!d) drawn.set(row.id, (d = { key: '', pos: NaN, fine: false, busy: false, again: false, paint: false, style: '' }))
    showVolume(row)
    if (d.key === key && d.pos === pos && (d.fine || moving)) return
    if (moving && follows(row, d, key)) return
    if (d.busy) {
      d.again = true
      return
    }
    d.busy = true
    const style = styleOf(row)
    const fine = !moving
    const now = plane
    const res = await requestSlicePane(req)
    d.busy = false
    if (viewer !== v || drawn.get(row.id) !== d || plane !== now) return
    if (res.ok) {
      budget.record(row.id, res.ms, { res: req.resolution, ires: req.implicitResolution }, res.cost, res.reprojected)
      v.setGpuSlice(row.id, req.space.slice, -1)
      v.setPlot(row.id, res.mesh, row)
      Object.assign(d, { key, pos, fine, style, paint: res.mesh.valuePaint === true })
      delete errors[row.id]
      const est = budget.estimate(row.id, { res: req.resolution, ires: req.implicitResolution })
      if (d.paint && fine && est !== null && est > BUDGET_MS && !v.hasGpu2d(row.id)) onHeavy(row)
      showVolume(row)
    } else {
      v.removePlot(row.id)
      Object.assign(d, { key, pos, fine, style, paint: false })
      errors[row.id] = res.error.replace(/（\d+文字目）/g, '')
    }
    if (d.again) {
      d.again = false
      void refresh(row)
    }
  }

  // ---- 十字を引く ----
  let held = $state(false)
  let pad = $state<HTMLDivElement | null>(null)
  function toPointer(e: PointerEvent) {
    if (!rect || !pad) return
    const r = pad.getBoundingClientRect()
    const [u, v] = fromPixel(rect, r.width, r.height, e.clientX - r.left, e.clientY - r.top)
    onMove(movedInPlane(at, plane, u, v))
  }
  function down(e: PointerEvent) {
    if (e.button !== 0) return
    e.preventDefault()
    pad?.focus({ preventScroll: true })
    pad?.setPointerCapture(e.pointerId)
    held = true
    toPointer(e)
  }
  function key(e: KeyboardEvent) {
    const d = keyMove(e.key, e.shiftKey, box, plane)
    if (!d) return
    e.preventDefault()
    e.stopPropagation()
    onMove(movedInPlane(at, plane, own.u + d[0], own.v + d[1]))
  }

  const message = $derived(failed || (rows.map((r) => errors[r.id]).find((e) => e) ?? ''))
</script>

<div class="pane" style:width="{side}px" style:height="{side}px" style:border-color={PLANE_COLORS[plane]}>
  <div class="canvas" bind:this={el}></div>
  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
  <!-- 十字: 縦線・横線は、それが表すもう 1 枚の平面の色 -->
  <div
    class="pad"
    class:held
    bind:this={pad}
    role="application"
    tabindex="0"
    aria-label="{axisNames[0]}{axisNames[1]} の切り口。引くか矢印キーで十字を動かす"
    onpointerdown={down}
    onpointermove={(e) => held && toPointer(e)}
    onpointerup={() => (held = false)}
    onpointercancel={() => (held = false)}
    onkeydown={key}
  >
    {#if cross}
      <svg width={side} height={side} aria-hidden="true">
        <line x1={cross[0]} x2={cross[0]} y1="0" y2={side} stroke={PLANE_COLORS[lines.vertical]} />
        <line x1="0" x2={side} y1={cross[1]} y2={cross[1]} stroke={PLANE_COLORS[lines.horizontal]} />
        <circle cx={cross[0]} cy={cross[1]} r="4" />
      </svg>
    {/if}
  </div>
  {#if message}<p class="problem">{message}</p>{/if}
</div>

<style>
  .pane {
    position: relative;
    box-sizing: border-box;
    border: 1px solid;
    overflow: hidden;
    flex: none;
  }
  .canvas,
  .pad {
    position: absolute;
    inset: 0;
  }
  .pad {
    cursor: crosshair;
    touch-action: none;
    z-index: 2;
  }
  .pad:focus-visible {
    outline: 2px solid #2d70b3;
    outline-offset: -2px;
  }
  svg {
    position: absolute;
    inset: 0;
    pointer-events: none;
  }
  line {
    stroke-width: 1.5;
    opacity: 0.85;
  }
  circle {
    fill: #fff;
    stroke: #222;
    stroke-width: 1.5;
  }
  .problem {
    position: absolute;
    left: 4px;
    right: 4px;
    bottom: 4px;
    margin: 0;
    padding: 2px 4px;
    z-index: 3;
    font-size: 11px;
    line-height: 14px;
    color: var(--text);
    background: color-mix(in srgb, var(--panel) 85%, transparent);
    pointer-events: none;
  }
</style>
