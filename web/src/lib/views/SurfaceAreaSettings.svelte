<script lang="ts">
  // 曲面の面積を、座標面ごとの寄与に分けて塗る ⚙。計算は core/src/areas/surface.rs（鍵の意味もそこ）
  // 選ぶ欄は、塗っていないときも薄く出しておく（入れても、下の項目の位置が動かない。docs/ui-layout.md）
  import { areaKeys } from './surfaceArea'
  import type { ViewPanelProps } from './panels'

  let { item, onView }: Pick<ViewPanelProps, 'item' | 'onView'> = $props()

  const on = $derived(item.view?.areapaint === true)
  const keys = $derived(areaKeys(item))
  const picked = $derived(Math.min(Math.max(0, Number(item.view?.areapick ?? 0)), Math.max(0, keys.length - 1)))
</script>

<label class="check">
  <input type="checkbox" checked={on} onchange={(e) => onView({ areapaint: e.currentTarget.checked || undefined, areab: undefined })} />
  面積を座標面ごとの寄与に分けて塗る（棒を足すと面積）
</label>
<div class="sliders" class:off={!on}>
  <span class="label">色にする座標面</span>
  <select value={String(picked)} disabled={!on} aria-label="色にする座標面" onchange={(e) => onView({ areapick: Number(e.currentTarget.value) })}>
    {#each keys.length > 0 ? keys : ['—'] as name, k (k)}
      <option value={String(k)}>{name}</option>
    {/each}
  </select>
</div>

<style>
  .check {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 13px;
  }
  .sliders {
    display: grid;
    grid-template-columns: auto 1fr;
    align-items: center;
    gap: 6px 8px;
  }
  .label {
    font-size: 13px;
  }
  .sliders select {
    min-width: 0;
  }
  .off .label {
    opacity: 0.5;
  }
</style>
