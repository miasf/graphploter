<script lang="ts">
  // 「特異点のまわりを見る」のボタン（core/src/views/singular/around.rs）。押すと図・注の長さが変わるので、注の下（ViewNotes）でなく、
  // 式のすぐ下に出す（押したボタンが動かないように。docs/ui-layout.md）
  import type { ViewPanelProps } from './panels'
  import { GERM, germOn } from './germRow.ts'

  let { item, onView }: ViewPanelProps = $props()
  const on = $derived(germOn(item.view))
</script>

<p class="toggle">
  <button type="button" aria-pressed={on} onmousedown={(e) => e.preventDefault()} onclick={() => onView({ [GERM]: on ? undefined : true })}>{on ? '特異点のまわりをしまう' : '特異点のまわりを見る'}</button>
</p>

<style>
  .toggle {
    margin: 4px 0 0;
  }
  /* どちらの文でも同じ幅（続けて押せるように） */
  button {
    min-width: 14em;
    padding: 4px 10px;
    border: 1px solid #2d70b3;
    border-radius: 999px;
    background: none;
    color: #2d70b3;
    font-size: 13px;
    cursor: pointer;
  }
</style>
