<script lang="ts">
  // 誤差の図（文書 30 の DF5）: 番号・刻みごとの誤差の点（縦は対数）・当てはめた直線・基準の傾き・範囲のつまみ。
  // 点と傾きは計算エンジンの絵（item.scene.errors）のまま描く。つまみを放すと errLo・errHi を書き、計算エンジンが当てはめ直す。
  // 図の高さと、下の操作の行はいつも同じ場所（docs/ui-layout.md）
  import type { ViewPanelProps } from './panels'
  import { cssOf, rgbOf, toneColor } from './sceneColors'
  import { shortNumber } from './sceneGeometry'
  import { errorDots, errorScale, fitSegment, FRAME_HEIGHT, frameOfWidth, guideSegment, nextPoint, snapped } from './convergence'

  let { item, onView }: ViewPanelProps = $props()

  const errors = $derived(item.error ? null : (item.scene?.errors ?? null))
  let width = $state(0)
  const scale = $derived(errors && width > 80 ? errorScale(errors, frameOfWidth(width)) : null)
  const colors = $derived((errors?.curves ?? []).map((_, k) => cssOf(toneColor(k, rgbOf(item.color)))))
  const clip = $derived(`err-clip-${item.id}`)

  /** 引いている間のつまみの位置（横の値） */
  let held = $state<{ side: 0 | 1; range: [number, number] } | null>(null)
  let pressed = false
  // 放した後は、当てはめ直した絵が届くまで、つまみを放した所に置く
  $effect(() => {
    void errors
    if (!pressed) held = null
  })
  const range = $derived(held?.range ?? errors?.range ?? null)
  const grips = $derived(scale && range ? ([scale.px(range[0]), scale.px(range[1])] as const) : null)
  const main = $derived(errors?.curves[0])
  const has = (level: number) => errors?.curves.some((c) => c.levels.includes(level)) ?? false

  function commit(r: [number, number]) {
    onView({ errLo: r[0], errHi: r[1] })
  }
  function grab(e: PointerEvent, side: 0 | 1) {
    if (!range) return
    ;(e.currentTarget as Element).setPointerCapture(e.pointerId)
    e.preventDefault()
    pressed = true
    held = { side, range: [range[0], range[1]] }
  }
  function move(e: PointerEvent) {
    if (!pressed || !held || !scale || !main) return
    const box = (e.currentTarget as SVGElement).ownerSVGElement!.getBoundingClientRect()
    const next: [number, number] = [held.range[0], held.range[1]]
    next[held.side] = snapped(main, scale, e.clientX - box.left, held.side, held.range[held.side === 0 ? 1 : 0])
    held = { side: held.side, range: next }
  }
  function drop() {
    pressed = false
    if (!held) return
    const [a, b] = held.range
    // 動かしていなければ、自動のまま
    if (a !== errors?.range?.[0] || b !== errors?.range?.[1]) commit([a, b])
    else held = null
  }
  function key(e: KeyboardEvent, side: 0 | 1) {
    const dir = e.key === 'ArrowRight' || e.key === 'ArrowUp' ? 1 : e.key === 'ArrowLeft' || e.key === 'ArrowDown' ? -1 : 0
    if (!dir || !range || !main) return
    e.preventDefault()
    const next: [number, number] = [range[0], range[1]]
    next[side] = nextPoint(main, next[side], dir)
    if (next[0] <= next[1]) commit(next)
  }
</script>

{#if errors}
  <div class="errors">
    <div class="head">
      <span>誤差（縦は対数）</span>
      {#each errors.curves as c, k (k)}
        {#if c.name}<span class="key"><i style:background={colors[k]}></i>{c.name}{c.order !== null ? `（p ≈ ${c.order.toFixed(2).replace('-', '−')}）` : ''}</span>{/if}
      {/each}
    </div>
    <div class="plot" style:height="{FRAME_HEIGHT}px" bind:clientWidth={width}>
      {#if scale}
        {@const f = scale.frame}
        <svg {width} height={f.height} role="group" aria-label="誤差の図">
          <clipPath id={clip}><rect x={f.left} y={f.top} width={f.width - f.left - f.right} height={f.height - f.top - f.bottom} /></clipPath>
          {#each scale.yTicks as t (t.at)}
            <line class="grid" x1={f.left} x2={f.width - f.right} y1={t.at} y2={t.at} />
            <text class="tick" x={f.left - 4} y={t.at + 4} text-anchor="end">{t.text}{#if t.power}<tspan class="power" dy="-4">{t.power}</tspan>{/if}</text>
          {/each}
          {#each scale.xTicks as t (t.at)}
            <line class="grid" x1={t.at} x2={t.at} y1={f.top} y2={f.height - f.bottom} />
            <text class="tick" x={t.at} y={f.height - 6} text-anchor="middle">{t.text}{#if t.power}<tspan class="power" dy="-4">{t.power}</tspan>{/if}</text>
          {/each}
          {#if grips && grips[0] !== null && grips[1] !== null}
            <rect class="chosen" x={grips[0]} y={f.top} width={Math.max(0, grips[1] - grips[0])} height={f.height - f.top - f.bottom} />
          {/if}
          <g clip-path="url(#{clip})">
            {#if errors.now !== null && scale.px(errors.now) !== null}
              <line class="now" x1={scale.px(errors.now)} x2={scale.px(errors.now)} y1={f.top} y2={f.height - f.bottom} />
            {/if}
            {#each errors.guides as p (p)}
              {@const g = guideSegment(errors, p, scale)}
              {#if g}
                <line class="guide" x1={g[0]} y1={g[1]} x2={g[2]} y2={g[3]} />
              {/if}
            {/each}
            {#each errors.curves as c, k (k)}
              {#each errorDots(c, scale) as d, j (j)}
                {#if d.level === 1}<circle cx={d.x} cy={d.y} r="3" fill={colors[k]} />
                {:else if d.level === 0}<circle cx={d.x} cy={d.y} r="2.6" fill="none" stroke={colors[k]} stroke-width="1.3" />
                {:else if d.level === 3}<path class="growing" d="M{d.x - 2.5},{d.y - 2.5}l5,5m0,-5l-5,5" />
                {:else}<rect class="floor" x={d.x - 2} y={d.y - 2} width="4" height="4" />{/if}
              {/each}
              {@const l = fitSegment(errors, c, scale)}
              {#if l && !held}<line x1={l[0]} y1={l[1]} x2={l[2]} y2={l[3]} stroke={colors[k]} stroke-width="1.6" />{/if}
            {/each}
          </g>
          {#each errors.guides as p (p)}
            {@const g = guideSegment(errors, p, scale)}
            {#if g}
              <!-- 傾きの数は、線が図に入る所の端に -->
              {@const t = Math.min(0.97, Math.max(0.03, Math.max(...[f.top + 10, f.height - f.bottom - 4].map((y) => (g[3] === g[1] ? 0 : (y - g[1]) / (g[3] - g[1]))).map((v) => Math.min(v, 0.97)))))}
              <text class="slope" x={g[0] + t * (g[2] - g[0])} y={Math.min(f.height - f.bottom - 3, Math.max(f.top + 9, g[1] + t * (g[3] - g[1]) - 3))} text-anchor="middle">{p}</text>
            {/if}
          {/each}
          {#if grips && range}
            {#each [0, 1] as const as side (side)}
              {@const x = grips[side]}
              {#if x !== null}
                <line class="edge" x1={x} x2={x} y1={f.top} y2={f.height - f.bottom} />
                <rect class="grip" x={x - 4} y={f.height - f.bottom - 24} width="8" height="18" rx="3" />
                <rect
                  class="touch"
                  x={side === 0 ? x - 18 : x - 6}
                  y={f.top}
                  width="24"
                  height={f.height - f.top - f.bottom}
                  role="slider"
                  tabindex="0"
                  aria-label="当てはめる範囲の{side === 0 ? '左' : '右'}の端（{errors.across}）"
                  aria-valuenow={range[side]}
                  aria-valuetext="{errors.across} = {shortNumber(range[side], 3)}"
                  onpointerdown={(e) => grab(e, side)}
                  onpointermove={move}
                  onpointerup={drop}
                  onpointercancel={() => {
                    pressed = false
                    held = null
                  }}
                  onkeydown={(e) => key(e, side)}
                />
              {/if}
            {/each}
          {/if}
        </svg>
      {/if}
    </div>
    <div class="foot">
      <span class="now-range">{range ? `${errors.across}: ${shortNumber(range[0], 3)} 〜 ${shortNumber(range[1], 3)}` : errors.across}</span>
      <button type="button" disabled={!errors.own} onclick={() => onView({ errLo: undefined, errHi: undefined })}>範囲を自動に</button>
    </div>
    <div class="legend">
      <span><b class="dot" style:background={colors[0]}></b>当てはめた点</span>
      {#if has(0)}<span><b class="dot ring" style:border-color={colors[0]}></b>使わない点</span>{/if}
      {#if has(2)}<span><b class="dot low"></b>丸めの底</span>{/if}
      {#if has(3)}<span><b class="cross">×</b>細かくしすぎて丸めが増える所</span>{/if}
    </div>
  </div>
{/if}

<style>
  .errors {
    margin: 6px 0 0;
    font-size: 11px;
    color: var(--muted);
  }
  .head,
  .legend {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 2px 10px;
    min-height: 20px;
  }
  .legend span,
  .key {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
  .key i {
    width: 12px;
    height: 3px;
    border-radius: 2px;
  }
  .plot {
    border: 1px solid var(--border-strong);
    border-radius: 4px;
    overflow: hidden;
  }
  svg {
    display: block;
  }
  .grid {
    stroke: var(--border-strong);
    stroke-width: 1;
    opacity: 0.45;
  }
  .tick,
  .slope {
    fill: var(--muted);
    font-size: 10px;
  }
  .power {
    font-size: 9px;
  }
  .guide {
    stroke: var(--muted);
    stroke-width: 1;
    stroke-dasharray: 5 3;
  }
  .now {
    stroke: var(--muted);
    stroke-width: 1;
    stroke-dasharray: 2 3;
  }
  .floor {
    fill: var(--muted);
    opacity: 0.7;
  }
  .growing {
    fill: none;
    stroke: #ae3ec9;
    stroke-width: 1.4;
  }
  .chosen {
    fill: #2d70b3;
    opacity: 0.09;
  }
  .edge {
    stroke: #2d70b3;
    stroke-width: 1;
    opacity: 0.6;
  }
  .grip {
    fill: #2d70b3;
  }
  .touch {
    fill: transparent;
    cursor: ew-resize;
    touch-action: none;
    outline: none;
  }
  .touch:focus-visible {
    stroke: #2d70b3;
    stroke-width: 1.5;
  }
  .foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    min-height: 26px;
  }
  .now-range {
    font: 11px var(--mono);
  }
  .foot button {
    flex: none;
    padding: 2px 8px;
    border: 1px solid var(--border-strong);
    border-radius: 5px;
    background: var(--bg);
    color: #2d70b3;
    font-size: 11px;
    cursor: pointer;
  }
  .foot button:disabled {
    color: var(--muted);
    opacity: 0.5;
    cursor: default;
  }
  .dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
  }
  .ring {
    box-sizing: border-box;
    border: 1.5px solid;
  }
  .low {
    border-radius: 0;
    background: var(--muted);
    opacity: 0.7;
  }
  .cross {
    color: #ae3ec9;
  }
</style>
