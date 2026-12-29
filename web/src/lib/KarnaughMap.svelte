<script lang="ts">
  // カルノー図（計画 docs/plan-logic-circuits.md の BL4）。前の変数を横（列）、後ろの変数を縦（行）に置く（4 変数は横 AB・縦 CD）。
  // 2〜4 変数は 1 枚、5・6 変数は先頭の変数の値ごとに 4 変数の図を並べる。
  // 最小積和形の項を色の違う角の丸い四角で囲む（端・四隅をまたぐ囲みは分けて同じ色）。「0 を囲む」で最小和積形の節（¬F の項）を囲む。
  // マスを押すと、最小項の番号と変数の値を出す
  import { keptLook } from './rowLooks.svelte'
  import { bitsLabel, cellMinterm, groupRects, kmapLayout } from './kmap'

  let {
    vars,
    value,
    groups,
    zeros,
  }: {
    /** 変数の LaTeX（先頭がいちばん上の桁） */
    vars: string[]
    /** 最小項 m の値（'1'・'0'・'X'） */
    value: (m: number) => string
    groups: [number, number][]
    zeros: [number, number][]
  } = $props()

  const showZeros = keptLook('logic.zeros', false)
  let picked = $state<number | null>(null)

  /** 図の見出しの名前（LaTeX を短い文字に: p_{1} → p1、\alpha → α） */
  const GREEK: Record<string, string> = { alpha: 'α', beta: 'β', gamma: 'γ', delta: 'δ', theta: 'θ', lambda: 'λ', mu: 'μ', phi: 'φ', psi: 'ψ', omega: 'ω' }
  const plain = (l: string) => l.replace(/\\([A-Za-z]+)/g, (_m, g: string) => GREEK[g] ?? g).replace(/[_{}]/g, '')
  const names = $derived(vars.map(plain))
  const layout = $derived(kmapLayout(vars.length))

  const CELL = 34
  const LEFT = 48
  const TOP = 40
  const COLORS = ['#e4572e', '#2e86de', '#17a589', '#c0392b', '#8e44ad', '#d68910', '#16a085', '#7f8c8d']

  const rects = $derived(
    layout ? (showZeros.value ? zeros : groups).map(([bits, mask], gi) => ({ gi, rects: groupRects(layout, bits, mask) })) : [],
  )
</script>

{#if layout}
  {@const l = layout}
  {@const w = LEFT + l.colOrder.length * CELL + 8}
  {@const h = TOP + l.rowOrder.length * CELL + 8}
  {@const colNames = names.slice(l.mapVars, l.mapVars + l.colVars).join('')}
  {@const rowNames = names.slice(l.mapVars + l.colVars).join('')}
  <div class="kmap">
    <label class="zeros">
      <input type="checkbox" bind:checked={showZeros.value} />
      0 を囲む（最小和積形）
    </label>
    <div class="maps">
      {#each Array.from({ length: l.maps }, (_, k) => k) as map (map)}
        <figure>
          {#if l.mapVars > 0}
            <figcaption>{names.slice(0, l.mapVars).join('')} = {bitsLabel(map, l.mapVars)}</figcaption>
          {/if}
          <svg width={w} height={h} viewBox={`0 0 ${w} ${h}`} role="img" aria-label={`カルノー図 ${names.join(', ')}`}>
            <!-- 角の見出し: 行の変数（左下）と列の変数（右上） -->
            <line x1="4" y1="4" x2={LEFT} y2={TOP} class="rule" />
            <text x="6" y={TOP - 4} class="head">{rowNames}</text>
            <text x={LEFT - 4} y="14" class="head" text-anchor="end">{colNames}</text>
            {#each l.colOrder as cv, c (c)}
              <text x={LEFT + c * CELL + CELL / 2} y={TOP - 8} class="label" text-anchor="middle">{bitsLabel(cv, l.colVars)}</text>
            {/each}
            {#each l.rowOrder as rv, r (r)}
              <text x={LEFT - 8} y={TOP + r * CELL + CELL / 2 + 4} class="label" text-anchor="end">{bitsLabel(rv, l.rowVars)}</text>
              {#each l.colOrder as _cv, c (c)}
                {@const m = cellMinterm(l, map, r, c)}
                {@const v = value(m)}
                <rect
                  x={LEFT + c * CELL}
                  y={TOP + r * CELL}
                  width={CELL}
                  height={CELL}
                  class="cell"
                  class:picked={picked === m}
                  role="button"
                  tabindex="0"
                  aria-label={`m${m}: ${v}`}
                  onclick={() => (picked = picked === m ? null : m)}
                  onkeydown={(e) => {
                    if (e.key === 'Enter' || e.key === ' ') picked = picked === m ? null : m
                  }}
                />
                <text x={LEFT + c * CELL + CELL / 2} y={TOP + r * CELL + CELL / 2 + 5} class="value" class:muted={v !== '1'} text-anchor="middle">{v === 'X' ? '×' : v}</text>
                <text x={LEFT + c * CELL + 3} y={TOP + r * CELL + 9} class="index">{m}</text>
              {/each}
            {/each}
            {#each rects as g (g.gi)}
              {#each g.rects.filter((q) => q.map === map) as q, k (k)}
                {@const inset = 3 + (g.gi % 4) * 2}
                <rect
                  x={LEFT + q.c0 * CELL + inset}
                  y={TOP + q.r0 * CELL + inset}
                  width={(q.c1 - q.c0 + 1) * CELL - 2 * inset}
                  height={(q.r1 - q.r0 + 1) * CELL - 2 * inset}
                  rx="8"
                  class="group"
                  stroke={COLORS[g.gi % COLORS.length]}
                />
              {/each}
            {/each}
          </svg>
        </figure>
      {/each}
    </div>
    {#if picked !== null}
      {@const pm = picked}
      <p class="picked-text">
        m{pm}（{names.map((nm, k) => `${nm}=${(pm >> (names.length - 1 - k)) & 1}`).join(', ')}）: {value(pm) === 'X' ? 'ドントケア' : value(pm)}
      </p>
    {/if}
  </div>
{:else}
  <p class="muted">カルノー図は 2〜6 変数だけです（この式は {vars.length} 変数）</p>
{/if}

<style>
  .kmap {
    display: flex;
    flex-direction: column;
    gap: 0.3rem;
  }
  .zeros {
    display: flex;
    align-items: center;
    gap: 0.25rem;
    color: var(--muted, #777);
  }
  .maps {
    display: flex;
    flex-wrap: wrap;
    gap: 0.6rem;
  }
  figure {
    margin: 0;
  }
  figcaption {
    text-align: center;
    color: var(--muted, #777);
    font-size: 0.8rem;
  }
  svg {
    display: block;
    max-width: 100%;
    height: auto;
    font-size: 12px;
  }
  .rule {
    stroke: var(--border-strong, #999);
  }
  .head {
    fill: var(--text, #222);
    font-style: italic;
  }
  .label {
    fill: var(--muted, #777);
    font-variant-numeric: tabular-nums;
  }
  .cell {
    fill: transparent;
    stroke: var(--border-strong, #999);
    cursor: pointer;
  }
  .cell.picked {
    fill: var(--border, #e6e6e3);
  }
  .value {
    fill: var(--text, #222);
    font-size: 14px;
    pointer-events: none;
  }
  .value.muted {
    fill: var(--muted, #777);
  }
  .index {
    fill: var(--muted, #777);
    font-size: 8px;
    pointer-events: none;
  }
  .group {
    fill: none;
    stroke-width: 2.2;
    pointer-events: none;
  }
  .picked-text,
  .muted {
    margin: 0;
    color: var(--muted, #777);
  }
</style>
