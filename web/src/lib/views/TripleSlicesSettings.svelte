<script lang="ts">
  // 3 つの断面の ⚙（文書 30 の DF12）。値は画面だけの鍵（../tripleSlices.ts）なので、行の本体の図は計算し直さない。
  // 入れる前も位置の欄を薄く出しておく（入れても、項目の位置が動かない。docs/ui-layout.md）
  import EditableValue from '../EditableValue.svelte'
  import { TRIPLE_AT, TRIPLE_ON } from '../tripleSlices'
  import type { ViewPanelProps } from './panels'

  let { item, onView, field }: ViewPanelProps = $props()

  const on = $derived(item.view?.[TRIPLE_ON] === true)
  const LABELS = ['横の座標（x）', '奥の座標（y）', '縦の座標（z）']
  const value = (key: string) => {
    const v = item.view?.[key]
    return typeof v === 'number' && Number.isFinite(v) ? Number(v.toPrecision(6)) : 0
  }
</script>

<label class="check">
  <input type="checkbox" checked={on} onchange={(e) => onView({ [TRIPLE_ON]: e.currentTarget.checked || undefined })} />
  3 つの断面（xy・yz・zx の切り口を小窓に並べる）
</label>
<div class="at">
  <span class="label">十字の点（横・奥・縦）</span>
  {#each TRIPLE_AT as key, k (key)}
    <EditableValue chars={5} value={value(key)} label="十字の点の{LABELS[k]}" disabled={!on} onChange={(v) => onView({ [key]: v })} {...field(`view.${key}`)} />
  {/each}
</div>
<p class="hint">数か、a のような式で書けます（スライダーに付いて動きます）。小窓の十字を引いても動きます。ほかの行でも入れると、同じ小窓に重なります。</p>

<style>
  .at {
    display: grid;
    grid-template-columns: auto repeat(3, 1fr);
    align-items: center;
    gap: 6px;
  }
</style>
