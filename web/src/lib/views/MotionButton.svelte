<script lang="ts">
  // 複素の時間と経路を動かして見る図のボタン 1 つ。どの行に出すかは motionRow.ts。
  // 出るかは式の形で決まり、押す前後で同じ所・同じ幅（docs/ui-layout.md）
  import type { PlotItem } from '../types'
  import { MOTION_NAMES, motionOn, motionToggled, type Motion } from './motionRow'
  import type { ViewValue } from './panels'

  let { item, motion, onView }: { item: PlotItem; motion: Motion; onView: (patch: Record<string, ViewValue | undefined>) => void } = $props()
  const on = $derived(motionOn(item))
</script>

<!-- 押した瞬間に入力欄からフォーカスが外れると配置が動いて押せなくなるので、フォーカスは動かさない -->
<button type="button" class:on aria-pressed={on} onmousedown={(e) => e.preventDefault()} onclick={() => onView(motionToggled(item))} title={on ? '図を閉じて、元の図に戻します' : MOTION_NAMES[motion].title}>{on ? '元の図に戻す' : MOTION_NAMES[motion].on}</button>

<style>
  button {
    min-width: 11em;
    margin: 6px 0 0;
    padding: 4px 10px;
    border: 1px solid #2d70b3;
    border-radius: 999px;
    background: none;
    color: #2d70b3;
    font-size: 13px;
    cursor: pointer;
  }
  .on {
    background: #2d70b3;
    color: #fff;
  }
</style>
