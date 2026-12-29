<script lang="ts">
  // 式のすぐ下に出す、機能だけの欄（panels.ts の above）。押すと行の絵の種類が替わり、見せ方の帯・▶・グラフが出入りするので、そのどれよりも上に置く
  // （押したボタンが動かないように。docs/ui-layout.md）。ほかの欄は ViewPanel.svelte
  import { panelsOf, type ViewPanelProps } from './panels'

  let { item, onView, ask, field }: ViewPanelProps = $props()

  const own = $derived(item.param ? [] : panelsOf(item).filter((p) => p.panel && p.above))
</script>

{#each own as p (p.feature)}
  {@const Panel = p.panel!}
  <Panel {item} {onView} {ask} {field} />
{/each}
