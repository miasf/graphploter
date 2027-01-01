<script lang="ts">
  // 展開の図を開く・閉じるボタン（core/src/views/histories.rs の button）。図・注の長さが変わっても動かないように、注の下（ViewNotes）でなく
  // 式のすぐ下に出す。誤りの文の行では、ほかのボタンと同じく誤りの文の下（ViewNotes）に残す
  import PictureToggle from './PictureToggle.svelte'
  import type { PlotItem } from '../types'
  import type { ViewPanelProps } from './panels'
  import { expansionToggle } from './histories'

  let { item, onView }: { item: PlotItem; onView: ViewPanelProps['onView'] } = $props()
  const action = $derived(item.param || item.error ? null : expansionToggle(item.scene))
  const open = $derived(action?.set[1] === 'false')
  // 計算エンジンは、開いている間は文を「元の図に戻す」にする。閉じていたときの文を覚えて、押しても文を変えない（開いたまま読み込んだ行は「展開の図」）
  let closed = $state('展開の図')
  $effect(() => {
    if (action && !open) closed = action.label
  })
</script>

{#if action}
  <PictureToggle on={open} label={open ? closed : action.label} title="行の図を、展開の図に替えます" onclick={() => onView({ [action.set[0]]: open ? undefined : true })} />
{/if}
