<script lang="ts">
  // 断面の積分のグラフ A(c)（文書 10 の SL6・D6）: 横 c（断面を動かす範囲 = 設定の箱）、縦 A(c)（0 を含む範囲）。
  // 今の位置に縦線と点、その横に A(c) の値。右上に ∫A(c) dc。押す・なぞると、断面がその位置へ動く。
  // 位置を動かしても計算し直さない（今の位置の値は、届いた点の補間多項式から毎コマ読む）
  import { formatNumber } from './valueText'
  import { cAtX, SLICE_GRAPH_HEIGHT, SLICE_STAGES, sliceAreaAt, sliceCurve, slicePath, yOf, type SliceAreaData } from './sliceArea'

  interface Props {
    /** 届いた A(c)（まだなら null） */
    data: SliceAreaData | null
    /** 届いた点の数（最後の段なら 65） */
    stage: number
    /** 計算できなかった理由 */
    error?: string
    /** 断面を動かす範囲（設定の箱の、平面に垂直な座標の範囲） */
    range: [number, number]
    /** 今の断面の位置 */
    pos: number
    /** 平面に垂直な座標の名前（表示用） */
    name: string
    /** 何の積分か（「断面積」「断面の積分」） */
    what: string
    color: string
    onPos: (c: number) => void
  }
  let { data, stage, error, range, pos, name, what, color, onPos }: Props = $props()

  let width = $state(0)
  const H = SLICE_GRAPH_HEIGHT
  // 届いた点と範囲は derived で受け直す（親は位置が変わるたびに新しい組を渡すので、そのままでは断面の ▶ の間に毎コマ線を補間し直していた。
  // 同じ点・同じ両端なら作り直さない。SL11）
  const points = $derived(data)
  const lo = $derived(range[0])
  const hi = $derived(range[1])
  const curve = $derived(points ? sliceCurve(points, [lo, hi]) : null)
  const path = $derived(curve && width > 0 ? slicePath(curve.points, [lo, hi], curve.yRange, width, H) : '')
  /** 今の位置の値（補間多項式から。計算し直さない） */
  const here = $derived(data ? sliceAreaAt(data, pos) : NaN)
  const inRange = $derived(pos >= range[0] && pos <= range[1])
  const px = $derived(width * ((pos - range[0]) / (range[1] - range[0])))
  const show = (v: number) => formatNumber(v, 4)
  const last = SLICE_STAGES[SLICE_STAGES.length - 1]

  let dragging = false
  function at(e: PointerEvent) {
    const el = e.currentTarget as HTMLElement
    const r = el.getBoundingClientRect()
    onPos(cAtX(e.clientX - r.left, range, r.width))
  }
  function down(e: PointerEvent) {
    if (e.button !== 0) return
    dragging = true
    ;(e.currentTarget as HTMLElement).setPointerCapture(e.pointerId)
    at(e)
  }
  function move(e: PointerEvent) {
    if (dragging) at(e)
  }
  function up() {
    dragging = false
  }
  function key(e: KeyboardEvent) {
    const step = (range[1] - range[0]) / 100
    if (e.key === 'ArrowRight' || e.key === 'ArrowUp') onPos(Math.min(range[1], pos + step))
    else if (e.key === 'ArrowLeft' || e.key === 'ArrowDown') onPos(Math.max(range[0], pos - step))
    else return
    e.preventDefault()
  }
</script>

<div class="slice-graph" style:--graph-color={color}>
  <div class="head">
    <span class="title">{what} A({name})</span>
    {#if data}
      {#if data.totalKind === 'volume'}
        <span class="total" title="範囲の中の 3 重積分（体積要素 |det DT| を掛けたもの）。{name} が長さではないので、A({name}) を {name} で積分しても体積になりません">
          ∭ f dV {data.approximate || stage < last ? '≈' : '='} {Number.isFinite(data.total) ? show(data.total) : '計算できません'}
        </span>
      {:else}
        <span class="total" title="A({name}) を {name} で積分した値（補間多項式の積分。クレンショウ・カーティス）。立体を薄い板の重ね合わせとして見た 3 重積分（カヴァリエリ）">
          ∫A d{name} {data.approximate || stage < last ? '≈' : '='} {Number.isFinite(data.total) ? show(data.total) : '計算できません'}
        </span>
      {/if}
    {/if}
  </div>
  {#if error}
    <p class="error">{error}</p>
  {:else}
    <div
      class="plot"
      bind:clientWidth={width}
      style:height="{H}px"
      role="slider"
      tabindex="0"
      aria-label="断面の位置 {name}（断面の積分のグラフ）"
      aria-valuemin={range[0]}
      aria-valuemax={range[1]}
      aria-valuenow={pos}
      title="押す・なぞると、断面がその位置へ動く"
      onpointerdown={down}
      onpointermove={move}
      onpointerup={up}
      onpointercancel={up}
      onkeydown={key}
    >
      {#if width > 0}
        <svg {width} height={H} aria-hidden="true">
          {#if curve}
            <line class="zero" x1="0" x2={width} y1={yOf(0, curve.yRange, H)} y2={yOf(0, curve.yRange, H)} />
            <path class="curve" d={path} />
            {#if inRange}
              <line class="now" x1={px} x2={px} y1="0" y2={H} />
              {#if Number.isFinite(here)}
                <circle class="dot" cx={px} cy={yOf(here, curve.yRange, H)} r="3.5" />
              {/if}
            {/if}
          {/if}
        </svg>
      {/if}
      {#if !data}
        <span class="wait">計算中…</span>
      {/if}
    </div>
    <div class="foot">
      <span>{show(range[0])}</span>
      {#if data && inRange}
        <span class="value">A({name} = {show(pos)}) = {Number.isFinite(here) ? show(here) : '計算できません'}</span>
      {:else if data}
        <span class="value">断面が範囲の外です</span>
      {/if}
      <span>{show(range[1])}</span>
    </div>
    {#if data?.totalKind === 'volume'}
      <p class="hint">{name} が長さではないので、A({name}) を積分しても体積になりません（右上は 3 重積分）</p>
    {:else if data?.totalKind}
      <p class="hint">A は曲面の上の本当の面積で積分した値です（2D の図の見た目の広さとは違います）</p>
    {/if}
    {#if data && stage < last}
      <p class="hint">細かくしています（{stage} / {last} 点）</p>
    {:else if data?.approximate}
      <p class="hint">誤差の見積もりが目標に届いていない点があります（端で発散する・激しく振動するなど）</p>
    {/if}
  {/if}
</div>

<style>
  .slice-graph {
    margin: 6px 0 2px;
    font-size: 12px;
    color: #444;
  }
  .head {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    margin-bottom: 2px;
  }
  .title {
    color: #666;
  }
  .total {
    font-variant-numeric: tabular-nums;
  }
  .plot {
    position: relative;
    width: 100%;
    background: #fafafa;
    border: 1px solid #e3e3e3;
    border-radius: 4px;
    cursor: crosshair;
    touch-action: none;
    overflow: hidden;
  }
  .plot:focus-visible {
    outline: 2px solid #2d70b3;
  }
  svg {
    display: block;
  }
  .zero {
    stroke: #bbb;
    stroke-width: 1;
  }
  .curve {
    fill: none;
    stroke: var(--graph-color, #2d70b3);
    stroke-width: 2;
    stroke-linejoin: round;
  }
  .now {
    stroke: #555;
    stroke-width: 1;
    stroke-dasharray: 3 2;
  }
  .dot {
    fill: var(--graph-color, #2d70b3);
    stroke: white;
    stroke-width: 1.5;
  }
  .wait {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    color: #999;
  }
  .foot {
    display: flex;
    justify-content: space-between;
    gap: 6px;
    color: #888;
    font-variant-numeric: tabular-nums;
  }
  .foot .value {
    color: #333;
  }
  .hint {
    margin: 2px 0 0;
    color: #888;
  }
  .error {
    margin: 2px 0 0;
    color: #c74440;
  }
</style>
