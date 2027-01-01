<script lang="ts">
  // 教材の図のボタン 1 つ（上端を動かす・両辺を図で見る・収束する範囲）。どの行に出すかは lessonRow.ts。
  // 出るかは式の形で決まり、押す前後で同じ所・同じ幅（docs/ui-layout.md）
  import PictureToggle from './PictureToggle.svelte'
  import type { PlotItem } from '../types'
  import { LESSON_NAMES, lessonOn, lessonToggled, sumsOverlaid, sumsToggled, type Lesson } from './lessonRow'
  import type { ViewValue } from './panels'

  let { item, lesson, onView }: { item: PlotItem; lesson: Lesson; onView: (patch: Record<string, ViewValue | undefined>) => void } = $props()
  const on = $derived(lessonOn(item, lesson))
  const overlaid = $derived(sumsOverlaid(item))
</script>

<div class="lesson">
  <PictureToggle {on} label={LESSON_NAMES[lesson].on} title={LESSON_NAMES[lesson].title} onclick={() => onView(lessonToggled(item, lesson))} />
  {#if lesson === 'disc' && on && item.view?.psband === true}
    <!-- 1 つ目のボタンの横。重ねると ▶ の棒が下に出るので、棒より上に置く（押した所が動かない） -->
    <PictureToggle on={overlaid} label="部分和を重ねる" title="はじめの N 項の和を重ねて、番号を動かして見比べます" back="重ねた部分和を消します" onclick={() => onView(sumsToggled(item))} />
  {/if}
</div>

<style>
  .lesson {
    display: flex;
    flex-wrap: wrap;
    gap: 0 8px;
  }
</style>
