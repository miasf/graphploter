<script lang="ts">
  // 押した視線の上の値のグラフの札（奥行きの読み方。sight.ts）: 横 = 深さ（実の長さ）、縦 = 値。グラフをつまむと、本体の図のその位置に印と 3 枚の断面。
  // 値は、描く用の格子でなく、式をその視線の上で計算し直したもの（core/src/views/ray_depth.rs）。視線は空間に止まっているので、視点を回しても変わらない。
  // グラフの上に重ねる札なので、式の一覧の位置は動かない。札の高さも、値が無いとき・計算中でも同じ
  import { onDestroy, untrack } from 'svelte'
  import EditableValue from '../EditableValue.svelte'
  import type { Viewer } from '../Viewer'
  import type { Domain, PlotRequest } from '../types'
  import { askView } from '../plotClient'
  import { ballOf, chartOf, pointAt, rayArgs, rayNote, rayScene, readings, short, snapDepth, spanIn, ticks, type P3, type Profile, type Ray } from '../sight'

  interface Props {
    /** 何行目の式か */
    index: number
    color: string
    /** 図の行（3 重積分の行では、その図の行）の id と、w = f の値の図か */
    plot: number
    hidden: boolean
    ray: Ray
    /** つまんだ深さ（まだなら undefined） */
    at: number | undefined
    main: Viewer
    box: Domain
    /** 切り口の設定が変わるたびに変わる値 */
    cut: unknown
    /** 行の最後の頼み（無ければまだ） */
    base: () => PlotRequest | null
    /** 本体の頼みが変わった回数 */
    rev: number
    dark: boolean
    width: number
    height: number
    /** 左下がほかの札で埋まっているか（上に出す） */
    raised: boolean
    /** 断面の小窓が開いているか（つまんだ点へ、その十字を動かす。面は小窓の側が描く） */
    crossing: boolean
    onCross: (at: P3) => void
    onAt: (depth: number) => void
    onClose: () => void
  }
  let { index, color, plot, hidden, ray, at, main, box, cut, base, rev, dark, width, height, raised, crossing, onCross, onAt, onClose }: Props = $props()

  const room = $derived(2 * ballOf(box).radius)
  const span = $derived.by(() => {
    void cut
    return spanIn(ray, box, main.keptHalf())
  })

  // ---- 計算: 頼みは 1 つずつ。待つ間に動いたら、最後のものだけ ----
  let got = $state.raw<{ p: Profile & { here: number | null }; data: Float32Array; start: number } | null>(null)
  let problem = $state('')
  let [asking, gone] = [false, false]
  let wanted: string | null = null
  let done: string | null = null
  async function read() {
    const b = base()
    if (!b || !span) return
    if (b.coord) {
      problem = '座標系を選んだ行の視線は、読めません'
      return
    }
    const from: [number, number] = [...span]
    const args = rayArgs(ray, at === undefined ? from : [...from, at], b, hidden)
    wanted = JSON.stringify([args, b.source, b.params, b.definitions, b.view])
    if (asking || wanted === done) return
    asking = true
    done = wanted
    try {
      const a = await askView(b, 'raydepth', args)
      if (gone) return
      got = { p: a.head as unknown as Profile & { here: number | null }, data: a.data, start: from[0] }
      problem = ''
    } catch (e) {
      if (gone) return
      problem = e instanceof Error ? e.message : String(e)
    } finally {
      asking = false
    }
    if (wanted !== done) void read()
  }
  $effect(() => {
    void [ray, span, at, rev, hidden]
    untrack(() => void read())
  })

  const why = $derived(span ? problem : '視線が、今の表示範囲の箱を通りません')
  const p = $derived(why ? null : (got?.p ?? null))
  /** 印の深さ: つまんだ所。まだなら、一番大きい値の所 */
  const mark = $derived(at ?? (p?.max ? (p.max.at[0][0] + p.max.at[0][1]) / 2 : undefined))
  const here = $derived(!p ? '' : at === undefined ? (p.max ? short(p.max.value, 6) : '—') : p.here === null ? 'なし' : short(p.here, 6))
  const rows = $derived(p ? readings(p) : null)

  // ---- 本体の図の印 ----
  const MARK_ID = 2 ** 29 - 24
  $effect(() => {
    const [r, s, m] = [ray, span, mark]
    main.setOverlay(MARK_ID, s && rayScene(r, s, m ?? null), { color: dark ? '#ffffff' : '#111111', lineWidth: 2.5, opacity: 1 })
  })
  let sheeted: number | null = null
  $effect(() => {
    const point = at !== undefined && span ? pointAt(ray, at) : null
    const [id, small] = [plot, crossing]
    untrack(() => {
      if (sheeted !== null && sheeted !== id) main.setSheets(sheeted, null)
      sheeted = id
      main.setSheets(id, small ? null : point)
      if (small && point) onCross(point)
    })
  })
  onDestroy(() => {
    gone = true
    main.setOverlay(MARK_ID, null)
    if (sheeted !== null) main.setSheets(sheeted, null)
  })

  // ---- グラフ ----
  const narrow = $derived(width < 600 || height < 420)
  const cardW = $derived(Math.min(width - 16, narrow ? 300 : 400))
  const LEFT = 8
  const chartW = $derived(cardW - 2 - 2 * LEFT)
  const chartH = $derived(narrow ? 62 : 104)
  const chart = $derived(chartOf(p ? got!.data : [], got?.start ?? 0, room, chartW, chartH))
  const x = (s: number) => (s / room) * chartW
  const y = (v: number) => ((chart.hi - v) / (chart.hi - chart.lo)) * chartH
  const marks = $derived(ticks(room))
  let dragging = $state(false)
  function pull(e: PointerEvent) {
    if (!dragging || !span) return
    const b = (e.currentTarget as Element).getBoundingClientRect()
    onAt(snapDepth(((e.clientX - b.left) / b.width) * room, span))
  }
  function key(e: KeyboardEvent) {
    const step = ({ ArrowLeft: -1, ArrowRight: 1 } as Record<string, number>)[e.key]
    if (!step || !span) return
    e.preventDefault()
    onAt(snapDepth((mark ?? (span[0] + span[1]) / 2) + ((step * room) / 100) * (e.shiftKey ? 5 : 1), span))
  }
</script>

<div class="sight-card" class:raised style:width="{cardW}px" role="group" aria-label="式 {index} の、押した視線の上の値">
  <div class="bar">
    <span class="which" style:border-color={color}>式 {index}</span>
    <span class="head">押した視線の上の値</span>
    <button type="button" class="close" aria-label="閉じる" title="閉じる（印と断面も消す）" onclick={onClose}>×</button>
  </div>
  <svg
    width={chartW}
    height={chartH + 16}
    role="slider"
    tabindex="0"
    aria-label="深さ（つまむと、図のその位置に断面が出る）"
    aria-valuemin={span?.[0] ?? 0}
    aria-valuemax={span?.[1] ?? room}
    aria-valuenow={mark ?? 0}
    onpointerdown={(e) => { if (e.button !== 0) return; e.preventDefault(); e.currentTarget.focus(); e.currentTarget.setPointerCapture(e.pointerId); dragging = true; pull(e) }}
    onpointermove={pull}
    onpointerup={() => (dragging = false)}
    onpointercancel={() => (dragging = false)}
    onkeydown={key}
  >
    {#if span}
      <!-- 視線が箱の中にある間。その外は数えない -->
      <rect class="inside" x={x(span[0])} width={Math.max(0, x(span[1]) - x(span[0]))} y="0" height={chartH} />
    {/if}
    {#each marks as m (m)}
      <line class="tick" x1={x(m)} x2={x(m)} y1={chartH} y2={chartH + 4} />
      <text class="num" x={Math.min(chartW - 3 * short(m, 3).length, Math.max(3 * short(m, 3).length, x(m)))} y={chartH + 14} text-anchor="middle">{short(m, 3)}</text>
    {/each}
    {#if p}
      <path class="up" d={chart.areas.up} fill={color} />
      <path class="down" d={chart.areas.down} />
      <line class="zero" x1="0" x2={chartW} y1={y(0)} y2={y(0)} />
      <path class="line" d={chart.line} stroke={color} />
      {#each p.max?.at ?? [] as [a, b] (a)}
        {#if b > a}<line class="top" x1={x(a)} x2={x(b)} y1={y(p.max!.value / p.unit)} y2={y(p.max!.value / p.unit)} />{:else}<circle class="top" cx={x(a)} cy={y(p.max!.value / p.unit)} r="3" />{/if}
      {/each}
      {#if mark !== undefined}<line class="cursor" class:held={at !== undefined} x1={x(mark)} x2={x(mark)} y1="0" y2={chartH} />{/if}
    {:else}
      <text class="why" x={chartW / 2} y={chartH / 2 + 4} text-anchor="middle">{why || '計算中'}</text>
    {/if}
  </svg>
  <div class="bar now">
    <EditableValue prefix="深さ = " value={mark === undefined ? 0 : Number(mark.toPrecision(5))} chars={7} label="つまむ深さ" disabled={!span} onChange={(v) => span && onAt(Math.min(span[1], Math.max(span[0], v)))} />
    <span class="here">値 {here}</span>
  </div>
  <dl>
    {#each rows ?? readings({ what: 'value', total: null, error: 0, trouble: '', max: null, unbounded: false, plus: null, minus: null, pieces: [], sure: true, unit: 1 }) as r (r.name)}
      <dt title={r.title}>{r.name}</dt>
      <dd title="{r.text}。{r.title}">{rows ? r.text : '—'}</dd>
    {/each}
  </dl>
  <p class="note">{p ? rayNote(p) : ''}</p>
</div>

<style>
  .sight-card {
    position: absolute;
    left: 8px;
    bottom: 8px;
    z-index: 3;
    box-sizing: border-box;
    padding: 0 8px 4px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--panel);
    color: var(--text);
    font-size: 12px;
    font-variant-numeric: tabular-nums;
  }
  .raised {
    bottom: auto;
    top: 8px;
  }
  .bar {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 28px;
  }
  .which {
    padding-left: 6px;
    border-left: 4px solid;
    white-space: nowrap;
  }
  .head {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .close {
    width: 24px;
    height: 24px;
    padding: 0;
    border: 1px solid var(--border-strong);
    border-radius: 4px;
    background: var(--panel);
    color: var(--text);
    cursor: pointer;
  }
  @media (pointer: coarse) {
    .close {
      width: 40px;
      height: 28px;
    }
  }
  svg {
    display: block;
    touch-action: none;
    cursor: ew-resize;
  }
  .inside {
    fill: color-mix(in srgb, var(--text) 5%, transparent);
  }
  .up {
    opacity: 0.25;
  }
  .down {
    fill: #2d70b3;
    opacity: 0.25;
  }
  .line {
    fill: none;
    stroke-width: 1.8;
    stroke-linejoin: round;
  }
  .zero,
  .tick {
    stroke: var(--muted);
    stroke-width: 1;
  }
  .num,
  .why {
    fill: var(--muted);
    font-size: 11px;
  }
  circle.top {
    fill: var(--text);
  }
  line.top {
    stroke: var(--text);
    stroke-width: 3;
  }
  .cursor {
    stroke: var(--text);
    stroke-width: 1.5;
    stroke-dasharray: 3 3;
  }
  .cursor.held {
    stroke-dasharray: none;
  }
  .here {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 0 10px;
    margin: 0;
    line-height: 18px;
  }
  dt {
    color: var(--muted);
    white-space: nowrap;
  }
  dd {
    margin: 0;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .note {
    margin: 0;
    height: 17px;
    line-height: 17px;
    color: var(--muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
