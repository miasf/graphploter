<script lang="ts">
  // 数の集合だけの行（文書 26 の SN5a）の ⚙ の項目: ℚ の分母の上限・閉包を重ねるか。詰まる集合 ℤ+√2ℤ の係数の上限・有理数の像の分母の上限も
  // （文書 27 の NQ5）。ほかの集合には項目が無い
  // 鍵と既定の値は core/src/views/numbers.rs（q・closure）と同じ
  import NumberInput from '../NumberInput.svelte'
  import type { ViewPanelProps } from './panels'

  let { item, onView }: ViewPanelProps = $props()

  const view = $derived(item.view ?? {})
  const kind = $derived(item.kind ?? '')
  /** 係数の上限を持つ集合（ℤ+√2ℤ・ℤ+iℤ+√2ℤ） */
  const spread = $derived(!/ℚ/.test(kind) && /稠密|判定できません|格子ではありません/.test(kind))
  const rational = $derived(/ℚ/.test(kind) || spread)
  const image = $derived(/の像（|の像$/.test(kind))
</script>

{#if rational}
  <div class="numbers">
    <div class="line">
      <span class="label">{spread ? '係数の大きさ' : '分母'}の上限（0 は自動）</span>
      <NumberInput label={spread ? '係数の大きさの上限' : '有理数の分母の上限'} value={Number(view.q ?? 0)} onChange={(v) => onView({ q: v >= 1 ? Math.floor(v) : undefined })} />
    </div>
    <label class="line">
      <input type="checkbox" checked={view.closure !== false} onchange={(e) => onView({ closure: e.currentTarget.checked ? undefined : false })} />
      {image ? '実数で動かした図' : spread ? '閉包（点が詰まっていく先）' : '閉包（有理数が詰まっていく先）'}を薄く重ねる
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
