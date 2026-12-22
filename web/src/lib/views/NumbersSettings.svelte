<script lang="ts">
  // 数の集合だけの行（文書 26 の SN5a）の ⚙ の項目: ℚ の分母の上限・閉包を重ねるか。ほかの集合には項目が無い
  // 鍵と既定の値は core/src/views/numbers.rs（q・closure）と同じ
  import NumberInput from '../NumberInput.svelte'
  import type { ViewPanelProps } from './panels'

  let { item, onView }: ViewPanelProps = $props()

  const view = $derived(item.view ?? {})
  const rational = $derived(/ℚ/.test(item.kind ?? ''))
</script>

{#if rational}
  <div class="numbers">
    <div class="line">
      <span class="label">分母の上限（0 は自動）</span>
      <NumberInput label="有理数の分母の上限" value={Number(view.q ?? 0)} onChange={(v) => onView({ q: v >= 1 ? Math.floor(v) : undefined })} />
    </div>
    <label class="line">
      <input type="checkbox" checked={view.closure !== false} onchange={(e) => onView({ closure: e.currentTarget.checked ? undefined : false })} />
      閉包（有理数が詰まっていく先）を薄く重ねる
    </label>
  </div>
{/if}

<style>
  .numbers {
    display: grid;
    gap: 6px;
  }
  .line {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
  }
  .label {
    min-width: 9em;
  }
</style>
