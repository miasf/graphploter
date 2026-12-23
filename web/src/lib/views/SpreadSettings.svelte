<script lang="ts">
  // データの行（数の並び L = [1, 2, 4]・有限集合・数列）の「分布の見せ方」（文書 30 の DF1）。乱数の行は RandomSettings が同じ選択肢を出す。
  // 既定は「分布を描かない」（今までの行の絵のまま）
  import NumberInput from '../NumberInput.svelte'
  import type { ViewPanelProps } from './panels'
  import { isSequenceRow } from './features.ts'
  import SpreadOptions from './SpreadOptions.svelte'
  import { isSpreadShow, SPREAD_SHOWS } from './spreadLanes.ts'

  let { item, onView }: ViewPanelProps = $props()

  const show = $derived(isSpreadShow(item.view?.show) ? String(item.view?.show) : '')
  /** 数列の行（項の数を決める） */
  const sequence = $derived(isSequenceRow(item) || (item.scene?.feature === 'spread' && /^\s*[A-Za-z\\]+_(?:\{?n|\{?k|\{?m)/.test(item.latex)))
</script>

<div class="sliders">
  <span class="label">分布の見せ方</span>
  <select value={show} aria-label="分布の見せ方" onchange={(e) => onView({ show: e.currentTarget.value || undefined })}>
    <option value="">描かない（元の図）</option>
    <option value="bars">棒（ヒストグラム）</option>
    {#each SPREAD_SHOWS as [value, label] (value)}
      <option {value}>{label}</option>
    {/each}
  </select>
</div>
{#if show}
  <SpreadOptions {item} {onView} />
  {#if show === 'bars'}
    <div class="sliders">
      <span class="label">束の幅（0 は自動）</span>
      <NumberInput label="束の幅" value={Number(item.view?.width ?? 0)} onChange={(v) => onView({ width: v > 0 ? v : undefined })} />
    </div>
  {/if}
  {#if sequence}
    <div class="sliders">
      <span class="label">項の数</span>
      <NumberInput label="項の数" value={Number(item.view?.terms ?? 100)} onChange={(v) => onView({ terms: v >= 1 && Math.floor(v) !== 100 ? Math.floor(v) : undefined })} />
    </div>
  {/if}
{/if}
