<script lang="ts">
  // 格子の辺のビットの ⚙ の項目（文書 32 の BA11）。鍵の意味は core/src/views/edge_bits.rs の表。情報の量の行には項目が無い
  import EditableValue from '../EditableValue.svelte'
  import type { ViewPanelProps } from './panels'

  let { item, onView, field }: ViewPanelProps = $props()

  const grid = $derived(item.scene?.points.some((l) => l.pick === 'ebflipv~') ?? false)
  const size = (key: string) => {
    const v = Math.round(Number(item.view?.[key] ?? 4))
    return Number.isFinite(v) && v >= 1 ? v : 4
  }
  // 大きさを変えると頂点と辺の番号が変わるので、反転と、1 周する長方形は始めに戻す
  const cleared = { ebflipv: undefined, ebflipe: undefined, ebx0: undefined, eby0: undefined, ebx1: undefined, eby1: undefined }
  const flipped = $derived(item.view?.ebflipv !== undefined || item.view?.ebflipe !== undefined)
  const walked = $derived(['ebx0', 'eby0', 'ebx1', 'eby1'].some((k) => item.view?.[k] !== undefined))
</script>

{#if grid}
  {#each [['ebw', '横の四角の数'], ['ebh', '縦の四角の数']] as [key, label] (key)}
    <div class="size">
      <span class="label">{label}</span>
      <span class="value"><EditableValue chars={5} value={size(key)} {label} onChange={(v) => v >= 1 && onView({ ...cleared, [key]: Math.round(v) })} {...field(`view.${key}`)} /></span>
    </div>
  {/each}
  <div class="buttons">
    <button type="button" disabled={!flipped} onclick={() => onView({ ebflipv: undefined, ebflipe: undefined })}>反転を全部戻す</button>
    <button type="button" disabled={!walked} onclick={() => onView({ ebx0: undefined, eby0: undefined, ebx1: undefined, eby1: undefined })}>1 周する道を外の周りに戻す</button>
  </div>
  <p class="hint">図の頂点・辺をたたくと反転します。左下と右上のつまみで、1 周する長方形を変えられます。大きさを変えると、反転は消えます。</p>
{/if}

<style>
  .size {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: center;
    gap: 8px;
    min-height: 28px;
  }
  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  button {
    min-width: 44px;
    padding: 4px 8px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: none;
    color: inherit;
    font-size: 12px;
    cursor: pointer;
  }
  button:disabled {
    opacity: 0.45;
    cursor: default;
  }
</style>
