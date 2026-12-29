<script lang="ts">
  // 「番号ごとに開く」: 足してしまった番号 k の項を、本体の図に開くボタン（計算エンジンは core/src/views/opened.rs）。
  // 出るかは式の形で決まり、押す前後で同じ所・同じ幅（docs/ui-layout.md）
  import type { PlotItem } from '../types'
  import { toggled } from './openedRow'
  import type { ViewValue } from './panels'

  let { item, onView }: { item: PlotItem; onView: (patch: Record<string, ViewValue | undefined>) => void } = $props()
  const on = $derived(item.view?.opensum === true)
</script>

<div class="open-terms">
  <!-- 押した瞬間に入力欄からフォーカスが外れると配置が動いて押せなくなるので、フォーカスは動かさない -->
  <button type="button" class:on aria-pressed={on} onmousedown={(e) => e.preventDefault()} onclick={() => onView(toggled(item))} title={on ? '番号ごとの項の図を閉じて、元の図に戻します' : '足す前の、番号ごとの項を図に出します'}>{on ? '元の図に戻す' : '番号ごとに開く'}</button>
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
