<script lang="ts">
  // 漸化式の項に付いた ∀n∈ℕ・∃n∈ℕ・有界・極限の行の ⚙（文書 33 の「漸化式の ∀n と、ちょうど 0 の積分」）: 調べる番号の数。
  // 鍵と既定の値は core/src/orbit.rs（KEY・STEPS）と同じ
  import NumberInput from '../NumberInput.svelte'
  import type { ViewPanelProps } from './panels'

  let { item, onView }: ViewPanelProps = $props()

  const INITIAL = 100
  const terms = $derived(Number(item.view?.terms ?? INITIAL))
  const put = (v: number) => {
    const n = Math.max(1, Math.round(v))
    onView({ terms: n === INITIAL ? undefined : n })
  }
</script>

<div class="line">
  <span class="label">調べる番号の数</span>
  <NumberInput value={terms} label="調べる番号の数" onChange={put} />
</div>
<p class="hint">終わりの無い番号（∀n∈ℕ など）を何個まで調べるか。増やすと境目の近くが正しくなり、計算は長くなります</p>

<style>
  .line {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
  }
</style>
