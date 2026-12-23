<script lang="ts">
  // 写した先の小窓の、式の下の欄（文書 25 の FV14b）: カーソルの点・面積の倍率・回った回数と偏角のグラフ。
  // 文が届く前・変わったときも、行の高さは変えない（下の式が動かないように。docs/ui-layout.md）
  import ViewGraph from './ViewGraph.svelte'
  import { IMAGE_AREA, IMAGE_CURVE, IMAGE_ON } from '../imagePane'
  import type { ViewPanelProps } from './panels'

  let { item }: ViewPanelProps = $props()

  const info = $derived(item.image)
  const graph = $derived(info?.scene?.graphs[0])
  const counting = $derived(item.view?.[IMAGE_CURVE] !== 'off' && (info?.curves?.length ?? 0) > 0)
</script>

{#if item.view?.[IMAGE_ON] === true && item.visible}
  <p class="line two">{info?.problem ?? info?.cursor ?? '図の上を指すと、その点の行き先が小窓に出ます'}</p>
  {#if item.view?.[IMAGE_AREA] === true}<p class="line two">{info?.area ?? ''}</p>{/if}
  {#if counting}
    <p class="line two">{info?.turns ?? ''}</p>
    <div class="graph">
      {#if graph && info?.scene}<ViewGraph scene={info.scene} {graph} at={null} color={item.color} log={[false, false]} onLog={() => {}} />{/if}
    </div>
  {/if}
{/if}

<style>
  .line {
    margin: 4px 0 0;
    font-size: 12px;
    line-height: 16px;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }
  .two {
    min-height: 32px;
  }
  .graph {
    min-height: 100px;
  }
</style>
