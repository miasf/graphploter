<script lang="ts">
  // 展開の図を開く・閉じるボタン（core/src/views/histories.rs の button）。図・注の長さが変わっても動かないように、注の下（ViewNotes）でなく
  // 式のすぐ下に出す。誤りの文の行では、ほかのボタンと同じく誤りの文の下（ViewNotes）に残す
  import type { PlotItem } from '../types'
  import type { ViewPanelProps } from './panels'
  import { expansionToggle } from './histories'

  let { item, onView }: { item: PlotItem; onView: ViewPanelProps['onView'] } = $props()
  const action = $derived(item.param || item.error ? null : expansionToggle(item.scene))
</script>

{#if action}
  <p class="toggle">
    <button type="button" onmousedown={(e) => e.preventDefault()} onclick={() => onView({ [action.set[0]]: action.set[1] === 'true' ? true : undefined })}>{action.label}</button>
  </p>
{/if}

<style>
  .toggle {
    margin: 4px 0 0;
  }
  /* どちらの文でも同じ幅（続けて押せるように） */
  button {
    min-width: 12em;
    padding: 4px 10px;
    border: 1px solid #2d70b3;
    border-radius: 999px;
    background: none;
    color: #2d70b3;
    font-size: 13px;
    cursor: pointer;
  }
</style>
