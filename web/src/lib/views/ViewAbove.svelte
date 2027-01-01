<script lang="ts">
  // 式のすぐ下に出す、機能だけの欄（panels.ts の above）。押すと行の絵の種類が替わり、見せ方の帯・▶・グラフが出入りするので、そのどれよりも上に置く
  // （押したボタンが動かないように。docs/ui-layout.md）。ほかの欄は ViewPanel.svelte
  import { panelsOf, type ViewPanelProps } from './panels'
  import SingularToggle from './SingularToggle.svelte'
  import { zeroView } from './zerosRow'

  let { item, onView, ask, field }: ViewPanelProps = $props()

  const own = $derived(item.param ? [] : panelsOf(item).filter((p) => p.panel && p.above))
  /**
   * 零点の集合の見せ方（実の断面・無限遠など）を選ぶと、計算エンジンは「特異点のまわりを見る」を付けない。消すと、選んだ帯のボタンが上へずれるので、
   * 同じ式の間は出したままにする（押せば、そちらの図に替わる）
   */
  let germ = { latex: '', shown: false }
  const kept = $derived.by(() => {
    const now = own.some((p) => p.feature === 'singular')
    if (now || germ.latex !== item.latex) germ = { latex: item.latex, shown: now }
    return !now && germ.shown && !item.param && zeroView(item.view) !== null
  })
</script>

{#if kept}<SingularToggle {item} {onView} {ask} {field} />{/if}
{#each own as p (p.feature)}
  {@const Panel = p.panel!}
  <Panel {item} {onView} {ask} {field} />
{/each}
