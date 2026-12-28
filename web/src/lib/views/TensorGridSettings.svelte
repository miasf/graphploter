<script lang="ts">
  // 成分の格子の ⚙: 軸ごとの役（縦・横・固定・足す）と、固定した番号・足す軸の重み（計算エンジンの側は core/src/views/tensor_picture/grid.rs）。
  // 軸 1 つに 2 段で、役を替えても項目の数と位置は変わらない（使わない欄は薄くする。docs/ui-layout.md）
  import EditableValue from '../EditableValue.svelte'
  import type { ViewPanelProps } from './panels'
  import { axesOf, chooseRole, ROLE_NAMES, type AxisRole } from './tensorPicture'

  let { item, onView, field }: ViewPanelProps = $props()

  const axes = $derived(axesOf(item))
</script>

{#each axes as a, k (k)}
  {@const key = `view.tat${k + 1}`}
  <div class="axis">
    <span class="label">軸 {k + 1}（1〜{a.size}）</span>
    <select value={a.role} aria-label="{k + 1} 番目の軸の役" onchange={(e) => onView(chooseRole(axes, k, e.currentTarget.value as AxisRole))}>
      {#each Object.entries(ROLE_NAMES) as [role, name] (role)}<option value={role}>{name}</option>{/each}
    </select>
    {#if a.role === 'sum'}
      <span class="label">重み</span>
      <input
        type="text"
        value={String(item.view?.[`tw${k + 1}`] ?? '')}
        placeholder="1 ずつ（例: 1, −1, 2）"
        aria-label="{k + 1} 番目の軸の重み"
        onchange={(e) => onView({ [`tw${k + 1}`]: e.currentTarget.value.replaceAll('−', '-').trim() || undefined })}
      />
      <span></span>
    {:else}
      <span class="label">番号</span>
      <input
        type="range"
        min="1"
        max={a.size}
        step="1"
        value={a.role === 'fix' ? a.index : 1}
        disabled={a.role !== 'fix' || field(key).expr !== undefined}
        aria-label="{k + 1} 番目の軸の番号"
        oninput={(e) => onView({ [`tat${k + 1}`]: e.currentTarget.valueAsNumber })}
      />
      <span class="value" class:off={a.role !== 'fix'}><EditableValue chars={3} value={a.role === 'fix' ? a.index : 1} label="{k + 1} 番目の軸の番号" onChange={(v) => onView({ [`tat${k + 1}`]: v })} {...field(key)} /></span>
    {/if}
  </div>
{/each}

<style>
  .axis {
    display: grid;
    grid-template-columns: 92px 1fr 44px;
    align-items: center;
    gap: 4px 8px;
    grid-template-rows: 26px 26px;
    height: 58px;
  }
  .axis select {
    grid-column: 2 / -1;
    min-width: 0;
  }
  .axis input[type='text'] {
    width: 100%;
    min-width: 0;
    height: 24px;
    box-sizing: border-box;
  }
  .off {
    opacity: 0.4;
    pointer-events: none;
  }
</style>
