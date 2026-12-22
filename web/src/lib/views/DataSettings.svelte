<script lang="ts">
  // データの点の ⚙ の項目（文書 25 の FV2）: 使った点・残差の線・ずれの小さなグラフ・ベジエの制御点を結ぶ線
  // 値は item.view に入れる（onView({ 鍵: 値 })。計算エンジンには「鍵=値」の行で届く）。出す行は features.ts が決める
  // 項目は、ほかの項目の値で出し入れしない（押した所の位置が動かないように。docs/ui-layout.md）。
  // 「点を足す」「表を貼る」は、行の LaTeX を書き換えるので FV0b が出す（中身は pointInput.ts）
  import type { ViewPanelProps } from './panels'

  let { item, onView }: ViewPanelProps = $props()

  const has = (name: string) => item.latex.includes(`\\operatorname{${name}}`)
  const items = $derived([
    ...(['fit', 'interp', 'spline', 'bezier'].some(has) ? ([['points', '使った点']] as const) : []),
    ...(has('fit') ? ([['residual', '点と式のずれを縦の線で見せる'], ['graph', 'ずれの小さなグラフ']] as const) : []),
    ...(has('bezier') ? ([['polygon', '制御点を結ぶ線']] as const) : []),
  ])
  /** どの項目も、既定は入り（既定と同じ値は消す） */
  const on = (key: string) => item.view?.[key] !== false && item.view?.[key] !== 'false'
</script>

{#if items.length > 0}
  <div class="data-settings">
    {#each items as [key, label] (key)}
      <label class="check">
        <input type="checkbox" checked={on(key)} onchange={(e) => onView({ [key]: e.currentTarget.checked ? undefined : false })} />
        {label}
      </label>
    {/each}
  </div>
{/if}

<style>
  .data-settings {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .check {
    display: flex;
    align-items: center;
    gap: 6px;
  }
</style>
