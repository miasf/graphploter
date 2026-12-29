<script lang="ts">
  // 教材の図のボタン 1 つ（上端を動かす・両辺を図で見る・収束する範囲）。どの行に出すかは lessonRow.ts。
  // 出るかは式の形で決まり、押す前後で同じ所・同じ幅（docs/ui-layout.md）
  import type { PlotItem } from '../types'
  import { LESSON_NAMES, lessonOn, lessonToggled, type Lesson } from './lessonRow'
  import type { ViewValue } from './panels'

  let { item, lesson, onView }: { item: PlotItem; lesson: Lesson; onView: (patch: Record<string, ViewValue | undefined>) => void } = $props()
  const on = $derived(lessonOn(item, lesson))
</script>

<div class="lesson">
  <!-- 押した瞬間に入力欄からフォーカスが外れると配置が動いて押せなくなるので、フォーカスは動かさない -->
  <button type="button" class:on aria-pressed={on} onmousedown={(e) => e.preventDefault()} onclick={() => onView(lessonToggled(item, lesson))} title={on ? '図を閉じて、元の図に戻します' : LESSON_NAMES[lesson].title}>{on ? '元の図に戻す' : LESSON_NAMES[lesson].on}</button>
</div>

<style>
  button {
    min-width: 9em;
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
