<script lang="ts">
  // スライダー 2 つの平面の ⚙（計算エンジンの側は core/src/views/tensor_picture/plane.rs）。
  // 入れる前から全部の項目を出しておく（入れても項目の位置が動かない。docs/ui-layout.md）
  import { prettyName } from '../params'
  import type { ViewPanelProps } from './panels'
  import TensorGridSettings from './TensorGridSettings.svelte'
  import { CELLS_ON, isFamilyRow, isPlaneRow, isSumRow, PLANE_KEYS, PLANE_ON, slidersOf } from './tensorPicture'

  let { item, onView, ask, field }: ViewPanelProps = $props()

  const on = $derived(item.view?.[PLANE_ON] === true)
  const names = $derived(slidersOf(item))
  const sums = $derived(isSumRow(item.latex))
  /** 計算エンジンが選んだ横・縦（図が出ている間） */
  const now = $derived(PLANE_KEYS.map((k) => item.scene?.knobs?.find((b) => b.key === k)?.slider ?? ''))
  /** 片方を選び直したら、もう片方とは違う名前にする（同じ名前なら入れ替え） */
  function choose(k: number, name: string) {
    const other = now[1 - k]
    onView({ [PLANE_KEYS[k]]: name, [PLANE_KEYS[1 - k]]: other === name ? now[k] : other })
  }
</script>

{#if isPlaneRow(item)}
  <label class="check">
    <input type="checkbox" checked={on} onchange={(e) => onView({ [PLANE_ON]: e.currentTarget.checked || undefined })} />
    スライダー 2 つの平面に、成り立つ所を描く
  </label>
  <div class="sliders">
    <span class="label">横と縦</span>
    <span class="axes">
      {#each PLANE_KEYS as key, k (key)}
        <select value={now[k]} disabled={!on || !item.scene} aria-label={k === 0 ? '横にするスライダー' : '縦にするスライダー'} onchange={(e) => choose(k, e.currentTarget.value)}>
          {#if !now[k]}<option value="">—</option>{/if}
          {#each names as n (n)}<option value={n}>{prettyName(n)}</option>{/each}
        </select>
      {/each}
    </span>
  </div>
{/if}
{#if isFamilyRow(item)}
  <label class="check">
    <input type="checkbox" checked={item.view?.[CELLS_ON] === true} onchange={(e) => onView({ [CELLS_ON]: e.currentTarget.checked || undefined })} />
    {sums ? '足している項を並べる（和の内訳）' : '成分の格子にする（断面・足す軸）'}
  </label>
  <!-- 軸の数だけの欄は、スイッチの下に（出入りしても、スイッチは動かない） -->
  <TensorGridSettings {item} {onView} {ask} {field} />
{/if}

<style>
  .axes {
    grid-column: 2 / -1;
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 6px;
  }
</style>
