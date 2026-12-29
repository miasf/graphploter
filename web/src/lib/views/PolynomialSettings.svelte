<script lang="ts">
  // 多項式の項と根の ⚙: 項の矢印の点 z（core/src/views/term_arrows.rs）と、根を調べる点 (x, y)（root_shadow.rs）。図の丸い点をつかむと、ここも変わる。
  // 最大の項の線の ⚙ は AmoebasSettings.svelte
  import EditableValue from '../EditableValue.svelte'
  import { polynomialOf, polynomialOn, polynomialToggled } from './polynomialRow'
  import type { ViewPanelProps } from './panels'

  let { item, onView, field }: ViewPanelProps = $props()

  const picture = $derived(polynomialOf(item) === 'root_shadow' ? 'root_shadow' : 'term_arrows')
  const on = $derived(polynomialOn(item, picture))
  const keys = $derived(picture === 'root_shadow' ? (['foldx', 'foldy'] as const) : (['termx', 'termy'] as const))
  const at = $derived(keys.map((k) => Number(item.view?.[k] ?? 1)))
  const names = $derived(picture === 'root_shadow' ? ['根を調べる点の x', '根を調べる点の y'] : ['点 z の実部', '点 z の虚部'])
</script>

<label class="check">
  <input type="checkbox" checked={on} onchange={() => onView(polynomialToggled(item, picture))} />
  {picture === 'root_shadow' ? '根が重なる所と、無限遠へ逃げる所を描く' : '各項の値を矢印でつなぐ'}
</label>
<div class="row" class:off={!on}>
  <span class="name">{picture === 'root_shadow' ? '根を調べる点 (x, y)' : '点 z（実部・虚部）'}</span>
  {#each keys as key, k (key)}
    <EditableValue chars={6} value={Number.isFinite(at[k]) ? at[k] : 1} label={names[k]} disabled={!on} onChange={(v) => onView({ [key]: v })} {...field(`view.${key}`)} />
  {/each}
</div>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
    font-size: 13px;
  }
  .name {
    flex: 0 0 10em;
  }
  .off {
    opacity: 0.5;
  }
</style>
