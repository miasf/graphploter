<script lang="ts">
  // 行列と流れの展開の、行の下の欄: 「展開」のボタン・選ぶ欄 1 つ・項の番号の棒。計算エンジンの側は core/src/views/expansion.rs（鍵の意味もそこの頭）
  // ボタンを押す前も、選ぶ欄と棒は同じ場所に薄く出しておく（押しても、番号を動かしても、どの欄も動かない。docs/ui-layout.md）
  import type { ViewPanelProps } from './panels'
  import { drawTree, expansionKind, FLOW_SHOWS, SHOWS, showsExpansion } from './expansionRows'

  let { item, onView }: ViewPanelProps = $props()

  const kind = $derived(expansionKind(item))
  const on = $derived(item.view?.exp === true)
  /** 項の番号と名前（計算エンジンが知らせる。届くまでは前のもの） */
  let terms = $state<{ name: string; value: number }[]>([])
  $effect(() => {
    const now = item.scene?.feature === 'expansion' ? item.scene.knobs?.filter((k) => k.key === 'exterm') : undefined
    if (now?.length) terms = now.map((k) => ({ name: k.name, value: k.value }))
  })
  const lowest = $derived(terms[0]?.value ?? (kind === 'symmetric' ? 0 : 1))
  const highest = $derived(terms[terms.length - 1]?.value ?? (kind === 'flow' ? 3 : kind === 'symmetric' ? 2 : kind === 'tree' ? 8 : 6))
  const usual = $derived(kind === 'flow' ? 1 : kind === 'symmetric' ? highest : 2)
  const k = $derived(Math.min(highest, Math.max(lowest, Number(item.view?.exk ?? usual))))
  const show = $derived(String(item.view?.exshow ?? 'sum'))
  const chosen = $derived(kind === 'flow' && show === 'term' ? `term${k}` : show)
  const name = $derived(terms.find((t) => t.value === k)?.name ?? '')
  const tree = $derived(kind === 'tree' ? drawTree(name || "f'f") : null)
  const STEP = 13

  function choose(v: string) {
    const flow = kind === 'flow' ? FLOW_SHOWS.find((f) => f[0] === v) : undefined
    onView(flow ? { ...flow[2] } : { exshow: v === 'sum' ? undefined : v })
  }
</script>

{#if kind && showsExpansion(item)}
  <div class="expansion" class:off={!on}>
    <button type="button" class:on aria-pressed={on} onclick={() => onView({ exp: on ? undefined : true })}>展開</button>
    <select value={chosen} disabled={!on} aria-label="図に出すもの" onchange={(e) => choose(e.currentTarget.value)}>
      {#if kind === 'flow'}
        {#each FLOW_SHOWS as [v, label] (v)}<option value={v}>{label}</option>{/each}
        <option value="sum">足した所まで</option>
        <option value="rest">元との差</option>
      {:else}
        {#each SHOWS as [v, label] (v)}<option value={v}>{label}</option>{/each}
      {/if}
    </select>
    <input
      type="range"
      min={lowest}
      max={highest}
      step="1"
      value={k}
      disabled={!on}
      aria-label="項の番号（{lowest} から {highest}）"
      oninput={(e) => onView({ exk: e.currentTarget.valueAsNumber })}
    />
    <span class="k">{k}</span>
    <span class="name" title={name}>{on ? name : ''}</span>
    {#if kind === 'tree'}
      <!-- 高さは、点 4 つの木がいちばん高いときに合わせて、いつも同じ -->
      <svg class="tree" viewBox="0 0 {4 * STEP + 12} {3 * STEP + 12}" role="img" aria-label={on ? `根を下にした木 ${name}` : undefined}>
        {#if on && tree}
          {@const s = Math.min(STEP, (4 * STEP) / Math.max(1, tree.width), (3 * STEP) / Math.max(1, tree.height))}
          {@const left = (4 * STEP - tree.width * s) / 2 + 6}
          {#each tree.edges as [a, b], j (j)}
            <line x1={left + tree.nodes[a].x * s} y1={3 * STEP + 6 - tree.nodes[a].y * s} x2={left + tree.nodes[b].x * s} y2={3 * STEP + 6 - tree.nodes[b].y * s} />
          {/each}
          {#each tree.nodes as p, j (j)}<circle class:root={j === 0} cx={left + p.x * s} cy={3 * STEP + 6 - p.y * s} r="3" />{/each}
        {/if}
      </svg>
    {/if}
  </div>
{/if}

<style>
  .expansion {
    display: grid;
    grid-template-columns: auto minmax(0, 10em) minmax(3em, 1fr) 1.6em;
    align-items: center;
    gap: 4px 6px;
    margin-top: 4px;
    position: relative;
  }
  .off select,
  .off input,
  .off .k {
    opacity: 0.45;
  }
  button {
    min-height: 28px;
    padding: 2px 10px;
    border: 1px solid #2d70b3;
    border-radius: 999px;
    background: none;
    color: #2d70b3;
    font-size: 13px;
    cursor: pointer;
  }
  button.on {
    background: #2d70b3;
    color: #fff;
  }
  select,
  input {
    width: 100%;
    min-width: 0;
  }
  .k {
    font: 12px var(--mono);
    color: var(--muted);
    text-align: right;
  }
  .name {
    grid-column: 1 / -1;
    min-height: 1.4em;
    overflow: hidden;
    font-size: 12px;
    line-height: 1.4;
    color: var(--muted);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .tree {
    grid-column: 1 / -1;
    width: 64px;
    height: 51px;
  }
  .tree line {
    stroke: currentColor;
    stroke-width: 1.5;
  }
  .tree circle {
    fill: currentColor;
  }
  .tree .root {
    fill: #c74440;
  }
</style>
