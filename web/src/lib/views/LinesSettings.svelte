<script lang="ts">
  // 数直線の集合の行の ⚙（文書 26 の SN15）: 名前を 2 つ以上使った式 A∪(B∖C) の、A・B・C・途中の計算を 1 段ずつ並べる。
  // 鍵と既定の値は core/src/views/lines/stages.rs（stages）と同じ
  import type { ViewPanelProps } from './panels'
  import { hasStages } from './lineMark'

  let { item, onView }: ViewPanelProps = $props()

  const shown = $derived(hasStages(item.latex))
</script>

{#if shown}
  <label class="line">
    <input type="checkbox" checked={item.view?.stages === true} onchange={(e) => onView({ stages: e.currentTarget.checked || undefined })} />
    段に分けて見せる（名前の集合と途中の計算を、結果の上に 1 段ずつ）
  </label>
{/if}

<style>
  .line {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
  }
</style>
