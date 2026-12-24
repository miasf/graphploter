<script lang="ts">
  // 集合の代数・イデアル・商・準同型・表現の ⚙ の項目（文書 32 の BA6）。値は item.view に入れる（onView({ 鍵: 値 })。読む側は core/src/views/set_algebra/）。
  // 項目は、ほかの項目の値で出し入れしない（使わない間は薄くするだけ。押した所の位置が動かないように。docs/ui-layout.md）
  import { isQuotient, mapElements, setAlgebraRow } from '../setAlgebraView'
  import type { ViewPanelProps } from './panels'

  let { item, onView }: ViewPanelProps = $props()

  const row = $derived(setAlgebraRow(item))
  const elements = $derived(row === 'map' ? mapElements(item) : [])
  const second = $derived(item.view?.next === 'b')
  const single = $derived(item.view?.op === 'not')
</script>

{#if row === 'family'}
  <label class="row">
    <span class="name">見せ方</span>
    <select value={String(item.view?.show ?? '')} aria-label="集まりの見せ方" onchange={(e) => onView({ show: e.currentTarget.value || undefined })}>
      <option value="">集まりどうしの包含の図</option>
      <option value="paint">代数の図に 1 つずつ塗る（▶）</option>
    </select>
  </label>
{:else if row === 'algebra' || (row === null && item.view?.draw !== undefined)}
  <label class="row">
    <span class="name">描くもの</span>
    <select value={String(item.view?.draw ?? '')} aria-label="描く図か演算表" onchange={(e) => onView({ draw: e.currentTarget.value || undefined })}>
      <option value="">{isQuotient(item) ? '類をまとめる図' : '図'}</option>
      <option value="and">∧ の表</option>
      <option value="or">∨ の表</option>
      <option value="not">¬ の表</option>
      <option value="imp">⇒ の表</option>
    </select>
  </label>
{:else if row === 'map'}
  <label class="row">
    <span class="name">比べる演算</span>
    <select value={String(item.view?.op ?? '')} aria-label="両側で比べる演算" onchange={(e) => onView({ op: e.currentTarget.value || undefined })}>
      <option value="">自動（保たない演算があれば、それ）</option>
      <option value="and">∧</option>
      <option value="or">∨</option>
      <option value="not">¬</option>
    </select>
  </label>
  {#each [['a', '1 つ目の元'], ['b', '2 つ目の元']] as [key, name] (key)}
    <label class="row" class:off={key === 'b' && single}>
      <span class="name">{name}</span>
      <select value={String(item.view?.[key] ?? '')} aria-label={name} onchange={(e) => onView({ [key]: e.currentTarget.value === '' ? undefined : Number(e.currentTarget.value) })}>
        <option value="">自動</option>
        {#each elements as text, k (k)}
          <option value={String(k)}>{text}</option>
        {/each}
      </select>
    </label>
  {/each}
  <div class="row">
    <span class="name">たたいた元を</span>
    <span class="buttons">
      <button type="button" class:on={!second} aria-pressed={!second} onclick={() => onView({ next: undefined })}>1 つ目に</button>
      <button type="button" class:on={second} aria-pressed={second} onclick={() => onView({ next: 'b' })}>2 つ目に</button>
    </span>
  </div>
{/if}

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
  }
  .name {
    flex: 0 0 auto;
    min-width: 7em;
  }
  .row select {
    flex: 1 1 0;
    min-width: 0;
  }
  .off {
    opacity: 0.5;
  }
  .buttons {
    display: flex;
    gap: 6px;
  }
  .buttons button {
    min-width: 72px;
    padding: 4px 8px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: none;
    color: inherit;
    font-size: 12px;
    cursor: pointer;
  }
  .buttons button.on {
    border-color: currentColor;
    font-weight: 600;
  }
</style>
