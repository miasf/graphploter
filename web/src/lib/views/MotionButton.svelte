<script lang="ts">
  // 複素の時間と経路を動かして見る図のボタン 1 つ。どの行に出すかは motionRow.ts。
  // 出るかは式の形で決まり、押す前後で同じ所・同じ幅（docs/ui-layout.md）
  import PictureToggle from './PictureToggle.svelte'
  import type { PlotItem } from '../types'
  import { MOTION_NAMES, motionOn, motionToggled, type Motion } from './motionRow'
  import type { ViewValue } from './panels'

  let { item, motion, onView }: { item: PlotItem; motion: Motion; onView: (patch: Record<string, ViewValue | undefined>) => void } = $props()
  const on = $derived(motionOn(item))
</script>

<PictureToggle {on} label={MOTION_NAMES[motion].on} title={MOTION_NAMES[motion].title} onclick={() => onView(motionToggled(item))} />
