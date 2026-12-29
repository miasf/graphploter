<script lang="ts">
  // 有限和の展開の、式の下の欄（core/src/views/partial_sums.rs）: 本体に描くものを選ぶ欄 1 つと、係数（か重み）の図。
  // 番号 2 つはマス、1 つは棒。たたくと、その項が選ばれる（exK・exL）。本体の図は計算エンジンが行の文を書き直して描く。
  // 欄・図・読み取りの行の高さは、選び方や値によらず同じ（docs/ui-layout.md）
  import type { ViewPanelProps } from './panels'
  import { shortNumber } from './sceneGeometry'
  import { bars, EXPAND, EXPAND_MODES, latticeCells, layer, PLOT_HEIGHT, type Cell } from './partialSums'

  let { item, onView }: ViewPanelProps = $props()

  const on = $derived(!!item.view?.[EXPAND] && item.visible && !item.error)
  const scene = $derived(item.scene ?? null)
  let width = $state(0)

  const weight = $derived(layer(scene, 'weight'))
  const size = $derived(layer(scene, 'size'))
  const real = $derived(layer(scene, 'real'))
  const phase = $derived(layer(scene, 'phase'))
  const inside = $derived(layer(scene, 'inside'))
  const knob = (key: string) => scene?.knobs?.find((k) => k.key === key)
  const names = $derived(['exK', 'exL'].flatMap((k) => knob(k) ?? []))
  const two = $derived(names.length === 2)
  /** 係数が全部実数なら、棒は符号つき */
  const plain = $derived(!!phase && phase.data.every((v) => !(Math.abs(Math.sin(v)) > 1e-6)))
  const main = $derived(weight ?? (two || !plain ? size : real))
  const picture = $derived.by((): { cells: Cell[]; zero: number } | null => {
    if (!main || width < 40) return null
    return two ? { cells: latticeCells(main.image, main.data, inside?.data ?? null, width), zero: 0 } : bars(main.image, main.data, inside?.data ?? null, width)
  })
  const picked = (c: Cell) => c.k === names[0]?.value && (!two || c.l === names[1]?.value)
  const now = $derived(picture?.cells.find(picked))
  let pointed = $state<Cell | null>(null)

  const minus = (t: string) => t.replace(/-/g, '−')
  const label = (c: Cell) => minus(two ? `(${names[0].name}, ${names[1].name}) = (${c.k}, ${c.l})` : `${names[0]?.name} = ${c.k}`)
  const readout = $derived.by(() => {
    const c = pointed ?? now
    if (!c) return ''
    if (!Number.isFinite(c.value)) return `${label(c)}: ${weight ? 'この番号の制御点はありません' : '係数を決められません'}`
    const turn = phase && !weight && !plain ? phase.data[(c.k - Math.round(phase.image.rect[0] + 0.5)) + phase.image.w * (two ? c.l - Math.round(phase.image.rect[2] + 0.5) : 0)] : NaN
    const angle = Number.isFinite(turn) && c.value !== 0 ? `・偏角 ${Math.round((turn * 180) / Math.PI)}°` : ''
    return minus(`${label(c)}: ${weight ? '重み' : two || !plain ? '|係数|' : '係数'} ${shortNumber(c.share < 1e-9 ? 0 : c.value, 4)}${angle}${c.inside ? '' : '（足していない）'}`)
  })

  function pick(c: Cell) {
    onView({ exK: c.k, exL: two ? c.l : undefined })
  }
  function step(e: KeyboardEvent) {
    const move = { ArrowRight: [1, 0], ArrowLeft: [-1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] }[e.key]
    if (!move || !now || !picture) return
    const next = picture.cells.find((c) => c.k === now.k + move[0] && c.l === now.l + (two ? move[1] : 0))
    if (!next) return
    e.preventDefault()
    pick(next)
  }
  const params = $derived(['exT', 'exU'].flatMap((key) => {
    const k = knob(key)
    return k ? [{ key, name: k.name, value: k.value, min: knob(`${key}0`)?.value ?? 0, max: knob(`${key}1`)?.value ?? 1 }] : []
  }))
</script>

{#if on}
  <div class="expansion">
    <label class="line">
      <span class="name">図</span>
      <select value={String(item.view?.[EXPAND])} aria-label="本体に描くもの" onchange={(e) => onView({ [EXPAND]: e.currentTarget.value })}>
        {#each EXPAND_MODES as [key, name] (key)}
          <option value={key} disabled={!!weight && (key === 'of' || key === 'rest')}>{name}</option>
        {/each}
      </select>
    </label>
    <div class="plot" style:height="{PLOT_HEIGHT}px" bind:clientWidth={width}>
      {#if picture}
        <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
        <svg {width} height={PLOT_HEIGHT} role="application" tabindex="0" aria-label="{weight ? '重み' : '係数'}の図（矢印キーで項を選ぶ）" onkeydown={step} onpointerleave={() => (pointed = null)}>
          {#if !two}<line class="zero" x1="0" x2={width} y1={picture.zero} y2={picture.zero} />{/if}
          {#each picture.cells as c (`${c.k},${c.l}`)}
            {#if two}
              <rect class="cell" class:outside={!c.inside} x={c.x + 0.5} y={c.y + 0.5} width={Math.max(c.w - 1, 0.5)} height={Math.max(c.h - 1, 0.5)} />
              <rect class="fill" class:outside={!c.inside} x={c.x + 0.5} y={c.y + 0.5} width={Math.max(c.w - 1, 0.5)} height={Math.max(c.h - 1, 0.5)} fill-opacity={Number.isFinite(c.share) ? Math.sqrt(c.share) : 0} />
            {:else}
              <rect class="fill" class:outside={!c.inside} x={c.x + c.w * 0.15} y={c.y} width={c.w * 0.7} height={c.h} />
            {/if}
            {#if picked(c)}
              <rect class="picked" x={c.x + 1} y={two ? c.y + 1 : 1} width={Math.max(c.w - 2, 1)} height={two ? Math.max(c.h - 2, 1) : PLOT_HEIGHT - 2} />
            {/if}
            <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
            <rect class="touch" x={c.x} y={two ? c.y : 0} width={c.w} height={two ? c.h : PLOT_HEIGHT} onclick={() => pick(c)} onpointerenter={() => (pointed = c)} />
          {/each}
        </svg>
      {/if}
    </div>
    <div class="readout">{readout}</div>
    {#each params as p (p.key)}
      <label class="line">
        <span class="name">{p.name}</span>
        <input type="range" min={p.min} max={p.max} step={(p.max - p.min) / 100 || 0.01} value={p.value} aria-label="重みを見る点の {p.name}" oninput={(e) => onView({ [p.key]: e.currentTarget.valueAsNumber })} />
        <span class="value">{minus(shortNumber(p.value, 3))}</span>
      </label>
    {/each}
  </div>
{/if}

<style>
  .expansion {
    margin: 6px 0 0;
    font-size: 12px;
  }

  .line {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 30px;
  }

  .name {
    flex: 0 0 2em;
    color: var(--muted);
  }

  .line select,
  .line input {
    flex: 1 1 0;
    min-width: 0;
  }

  .value {
    flex: 0 0 4em;
    font: 11px var(--mono);
    text-align: right;
  }

  .plot {
    margin: 4px 0 0;
    border: 1px solid var(--border-strong);
    border-radius: 4px;
    overflow: hidden;
  }

  svg {
    display: block;
    outline: none;
  }

  svg:focus-visible .picked {
    stroke-width: 3;
  }

  .zero {
    stroke: var(--border-strong);
  }

  .cell {
    fill: none;
    stroke: var(--border-strong);
    stroke-width: 1;
  }

  .cell.outside {
    stroke-dasharray: 2 2;
    opacity: 0.5;
  }

  .fill {
    fill: #2d70b3;
  }

  .fill.outside {
    fill: var(--muted);
    opacity: 0.45;
  }

  .picked {
    fill: none;
    stroke: #c74440;
    stroke-width: 2;
  }

  .touch {
    fill: transparent;
    cursor: pointer;
  }

  .readout {
    height: 20px;
    line-height: 20px;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
    color: var(--muted);
    font-size: 11px;
  }
</style>
