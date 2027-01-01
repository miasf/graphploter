<script lang="ts">
  // 複素関数による写像（core/src/views/complex_map.rs）の、式のすぐ下のボタンと見せ方の選び。押す前後・選び直しで同じ所・同じ幅（docs/ui-layout.md）
  import PictureToggle from './PictureToggle.svelte'
  import type { ViewPanelProps } from './panels'
  import { allowed, firstLook, isLook, LOOKS, mapRowKind, MODE, putLook, type MapLook } from './complexMapRow'

  let { item, onView }: ViewPanelProps = $props()

  const on = $derived(isLook(item.view?.[MODE]))
  const kind = $derived(mapRowKind(item))
  const look = $derived(firstLook(item))
</script>

<div class="map">
  <PictureToggle {on} label="写像を見る" title="この関数が、小さな円・領域・市松模様をどう写すかを図に出します" back="写像の図を閉じて、元の図に戻します" onclick={() => onView(putLook(on ? undefined : look, look))} />
  <select class:off={!on} value={look} disabled={!on} aria-label="写像の見せ方" onchange={(e) => onView(putLook(e.currentTarget.value as MapLook, look))}>
    {#each LOOKS as [key, name] (key)}<option value={key} disabled={!allowed(kind, key)}>{name}</option>{/each}
  </select>
</div>

<style>
  .map {
    display: grid;
    grid-template-columns: 8.5em minmax(0, 1fr);
    align-items: center;
    gap: 6px;
  }
  select {
    width: 100%;
    min-width: 0;
    min-height: 28px;
    margin-top: 6px; /* 左のボタンの上の余白と同じ */
  }
  .off {
    opacity: 0.45;
  }
</style>
