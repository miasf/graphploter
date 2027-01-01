<script lang="ts">
  // 「番号ごとに開く」: 足してしまった番号 k の項を、本体の図に開くボタン（計算エンジンは core/src/views/opened.rs）。
  // 出るかは式の形で決まり、押す前後で同じ所・同じ幅（docs/ui-layout.md）
  import PictureToggle from './PictureToggle.svelte'
  import type { PlotItem } from '../types'
  import { toggled } from './openedRow'
  import type { ViewValue } from './panels'

  let { item, onView }: { item: PlotItem; onView: (patch: Record<string, ViewValue | undefined>) => void } = $props()
  const on = $derived(item.view?.opensum === true)
</script>

<PictureToggle {on} label="番号ごとに開く" title="足す前の、番号ごとの項を図に出します" back="番号ごとの項の図を閉じて、元の図に戻します" onclick={() => onView(toggled(item))} />
