<script lang="ts">
  // 0・1 の関数の 4 つの展開の ⚙（core/src/views/truth_forms.rs）。図の値・項・変数は、式の下の欄（TruthFormsPanel.svelte）で選ぶ
  import type { ViewPanelProps } from './panels'

  let { item, onView }: ViewPanelProps = $props()

  const on = $derived(item.view?.tf === true)
</script>

<label class="check">
  <input type="checkbox" checked={on} onchange={(e) => onView({ tf: e.currentTarget.checked || undefined })} />
  4 つの展開を並べる（割る・⊕・実数・波）
</label>
<div class="sliders">
  <span class="label">波の展開</span>
  <select value={String(item.view?.tfwave ?? '')} disabled={!on} aria-label="波の展開で、関数の値をどう見るか" onchange={(e) => onView({ tfwave: e.currentTarget.value || undefined })}>
    <option value="">値を (−1)^f（+1・−1）と見る</option>
    <option value="01">値を 0・1 のまま見る</option>
  </select>
</div>
