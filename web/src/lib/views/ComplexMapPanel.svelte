<script lang="ts">
  // 複素関数の写し方（core/src/views/complex_map.rs）の、式のすぐ下のボタンと見せ方の選び。押す前後・選び直しで同じ所・同じ幅（docs/ui-layout.md）
  import type { ViewPanelProps } from './panels'
  import { allowed, firstLook, isLook, LOOKS, mapRowKind, MODE, putLook, type MapLook } from './complexMapRow'

  let { item, onView }: ViewPanelProps = $props()

  const on = $derived(isLook(item.view?.[MODE]))
  const kind = $derived(mapRowKind(item))
  const look = $derived(firstLook(item))
</script>

<div class="map">
  <!-- 押した瞬間に入力欄からフォーカスが外れると配置が動いて押せなくなるので、フォーカスは動かさない -->
  <button type="button" class:on aria-pressed={on} onmousedown={(e) => e.preventDefault()} onclick={() => onView(putLook(on ? undefined : look, look))}
    title={on ? '写し方の図を閉じて、元の図に戻します' : 'この関数が、小さな円・領域・市松模様をどう写すかを図に出します'}>写し方を見る</button>
  <select class:off={!on} value={look} disabled={!on} aria-label="写し方の見せ方" onchange={(e) => onView(putLook(e.currentTarget.value as MapLook, look))}>
    {#each LOOKS as [key, name] (key)}<option value={key} disabled={!allowed(kind, key)}>{name}</option>{/each}
  </select>
</div>

<style>
  .map {
    display: grid;
    grid-template-columns: 8.5em minmax(0, 1fr);
    align-items: center;
    gap: 6px;
    margin-top: 6px;
  }
  button {
    min-height: 28px;
    padding: 2px 8px;
    border: 1px solid #2d70b3;
    border-radius: 999px;
    background: none;
    color: #2d70b3;
    font-size: 13px;
    white-space: nowrap;
    cursor: pointer;
  }
  button.on {
    background: #2d70b3;
    color: #fff;
  }
  select {
    width: 100%;
    min-width: 0;
    min-height: 28px;
  }
  .off {
    opacity: 0.45;
  }
</style>
