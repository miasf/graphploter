<script lang="ts">
  // 「特異点のまわりを見る」のボタン（core/src/views/singular/around.rs）。押すと図・注の長さが変わるので、注の下（ViewNotes）でなく、
  // 式のすぐ下に出す（押したボタンが動かないように。docs/ui-layout.md）
  import PictureToggle from './PictureToggle.svelte'
  import type { ViewPanelProps } from './panels'
  import { GERM, germOn } from './germRow.ts'
  import { ZEROS } from './zerosRow.ts'

  let { item, onView }: ViewPanelProps = $props()
  const on = $derived(germOn(item.view))
</script>

<PictureToggle {on} label="特異点のまわりを見る" title="特異点の近くだけの形（絡み目・消滅サイクル・ブローアップなど）の図に替えます。見せ方は ⚙ で選べます" onclick={() => onView(on ? { [GERM]: undefined } : { [GERM]: true, [ZEROS]: undefined })} />
