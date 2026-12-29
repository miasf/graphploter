<script lang="ts">
  // 複素関数による写像（core/src/views/complex_map.rs）の ⚙。使わない項目は、消さずに薄くする（項目の位置が動かない。docs/ui-layout.md）
  import EditableValue from '../EditableValue.svelte'
  import type { ViewPanelProps } from './panels'
  import { allowed, firstLook, isLook, LOOKS, mapRowKind, MODE, NUMBERS, numberOf, putLook, type MapLook } from './complexMapRow'

  let { item, onView, field }: ViewPanelProps = $props()

  const now = $derived(isLook(item.view?.[MODE]) ? (item.view[MODE] as MapLook) : undefined)
  const kind = $derived(mapRowKind(item))
  /** 計算し直している間は、前の既定の値のまま */
  let last = $state<Record<string, number>>({})
  $effect(() => {
    for (const { key } of NUMBERS) {
      const v = numberOf(item, key)
      if (v !== null && last[key] !== v) last[key] = v
    }
  })
</script>

<label class="row">
  <span class="name">写像の見せ方</span>
  <select value={now ?? ''} onchange={(e) => onView(putLook((e.currentTarget.value || undefined) as MapLook | undefined, firstLook(item)))}>
    <option value="">元の図</option>
    {#each LOOKS as [key, name] (key)}<option value={key} disabled={!allowed(kind, key)}>{name}</option>{/each}
  </select>
</label>
{#each NUMBERS as n (n.key)}
  <div class="row" class:off={now !== n.look}>
    <span class="name">{n.name}</span>
    <EditableValue chars={7} value={numberOf(item, n.key) ?? last[n.key] ?? 0} label={n.name} disabled={now !== n.look} onChange={(v) => (!n.positive || v > 0) && onView({ [n.key]: v })} {...field(`view.${n.key}`)} />
  </div>
{/each}
<p class="hint">z₀ と w は、図の点をつかんでも動く。欄にスライダーの名前を書くと、▶ で動かせる</p>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
    font-size: 13px;
  }
  .name {
    flex: 0 0 11em;
  }
  .row select {
    flex: 1 1 0;
    min-width: 0;
  }
  .off {
    opacity: 0.5;
  }
  .hint {
    margin: 4px 0 0;
    font-size: 12px;
    opacity: 0.75;
  }
</style>
