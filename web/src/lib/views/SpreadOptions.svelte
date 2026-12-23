<script lang="ts">
  // 分布の見せ方（文書 30 の DF1）の細かい項目: 滑らかにする幅・ひげの決まり・段の高さ・比べる分布。乱数の行（RandomSettings）と
  // データの行（SpreadSettings）が同じものを出す。選んだ見せ方で変わるので、見せ方の選択より下に置く。
  // 鍵と既定の値は core/src/views/spread.rs（band・whisker・fence・tall・versus）と同じ
  import NumberInput from '../NumberInput.svelte'
  import type { ViewPanelProps } from './panels'
  import { inLane, SPREAD_VERSUS } from './spreadLanes.ts'

  let { item, onView }: Pick<ViewPanelProps, 'item' | 'onView'> = $props()

  const view = $derived(item.view ?? {})
  const show = $derived(String(view.show ?? ''))
  const number = (key: string, fallback: number) => Number(view[key] ?? fallback)
  const lane = $derived(inLane(show))
  const smooth = $derived(['smooth', 'violin', 'rain'].includes(show))
  const ends = $derived(view.whisker === 'ends')
</script>

{#if smooth}
  <div class="sliders">
    <span class="label">滑らかにする幅（0 は自動）</span>
    <NumberInput label="滑らかにする幅" value={number('band', 0)} onChange={(v) => onView({ band: v > 0 ? v : undefined })} />
  </div>
{/if}
{#if lane}
  <div class="sliders">
    <span class="label">ひげの先</span>
    <select value={ends ? 'ends' : 'fence'} aria-label="ひげの先" onchange={(e) => onView({ whisker: e.currentTarget.value === 'ends' ? 'ends' : undefined })}>
      <option value="fence">箱の幅の何倍かまで</option>
      <option value="ends">最小から最大まで</option>
    </select>
  </div>
  <div class="sliders">
    <span class="label">段の高さ</span>
    <NumberInput label="段の高さ" value={number('tall', 1)} onChange={(v) => onView({ tall: v > 0 && v !== 1 ? v : undefined })} />
  </div>
  {#if !ends}
    <div class="sliders">
      <span class="label">ひげの長さ（箱の幅の倍）</span>
      <NumberInput label="ひげの長さ" value={number('fence', 1.5)} onChange={(v) => onView({ fence: v >= 0 && v !== 1.5 ? v : undefined })} />
    </div>
  {/if}
{:else if show !== 'above' && show !== 'sorted'}
  <div class="sliders">
    <span class="label">比べる分布</span>
    <select value={String(view.versus ?? '')} aria-label="比べる分布" onchange={(e) => onView({ versus: e.currentTarget.value || undefined })}>
      <option value="">{show === 'qq' ? '自動（宣言した分布か、正規分布）' : 'なし'}</option>
      {#each SPREAD_VERSUS as [value, label] (value)}
        <option {value}>{label}</option>
      {/each}
    </select>
  </div>
{/if}
