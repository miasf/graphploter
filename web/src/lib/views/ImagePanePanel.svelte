<script lang="ts">
  // 写した先の小窓の、式の下の欄（文書 25 の FV14b）: カーソルの点・面積の倍率・回った回数と偏角のグラフ。
  // 文が届く前・変わったときも、行の高さは変えない（下の式が動かないように。docs/ui-layout.md）
  import ViewGraph from './ViewGraph.svelte'
  import { holdHeight } from '../holdHeight'
  import { CHECK_NOTES, IMAGE_AREA, IMAGE_CHECK, IMAGE_CURVE, IMAGE_ON } from '../imagePane'
  import { cssOf, rgbOf, roleColor } from './sceneColors'
  import type { ViewPanelProps } from './panels'

  let { item }: ViewPanelProps = $props()

  const info = $derived(item.image)
  const graph = $derived(info?.scene?.graphs[0])
  const checking = $derived(item.view?.[IMAGE_CHECK] === 'sheets' || item.view?.[IMAGE_CHECK] === 'bends')
  /** 検査の絵の凡例（小窓の絵は灰色の行として描くので、色もそれに合わせる） */
  const keys = $derived.by(() => {
    const s = info?.checks
    if (!s) return []
    const css = (l: (typeof s.lines)[number]) => (l.values ? '' : cssOf(roleColor(l.role, l.tone, rgbOf('#888888'), [0.97, 0.97, 0.96])))
    return [...s.fills.map((l) => ({ l, dot: true })), ...s.lines.map((l) => ({ l, dot: false })), ...s.points.map((l) => ({ l, dot: true }))].filter((k) => k.l.name).map((k) => ({ name: k.l.name, css: css(k.l), dot: k.dot }))
  })
  const counting = $derived(item.view?.[IMAGE_CURVE] !== 'off' && (info?.curves?.length ?? 0) > 0)
</script>

{#if item.view?.[IMAGE_ON] === true && item.visible}
  <p class="line two">{info?.problem ?? info?.cursor ?? '図の上を指すと、その点の像を小窓に表示します'}</p>
  {#if item.view?.[IMAGE_AREA] === true}<p class="line two">{info?.area ?? ''}</p>{/if}
  {#if checking}
    <!-- 説明は、いつも同じ数の行。数が変わっても、下の式が動かない -->
    <div>
      <p class="line two" use:holdHeight={item.latex}>{info?.bend ?? '図の上を指すと、その点の F_z と F_z̄ が出ます'}</p>
      {#each Array(CHECK_NOTES) as _, k (k)}
        <p class="line two" use:holdHeight={item.latex}>{info?.checksProblem ? (k === 0 ? info.checksProblem : '') : (info?.checks?.notes[k] ?? '')}</p>
      {/each}
      <p class="line two" use:holdHeight={item.latex} aria-label="像の検査の凡例">
        {#each keys as k (k.name)}<span class="key"><i class:dot={k.dot} class:ramp={!k.css} style:background={k.css || null}></i>{k.name}</span>{/each}
      </p>
    </div>
  {/if}
  {#if counting}
    <p class="line two">{info?.turns ?? ''}</p>
    <div class="graph">
      {#if graph && info?.scene}<ViewGraph scene={info.scene} {graph} at={null} color={item.color} log={[false, false]} onLog={() => {}} />{/if}
    </div>
  {/if}
{/if}

<style>
  .line {
    margin: 4px 0 0;
    font-size: 12px;
    line-height: 16px;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }
  .two {
    min-height: 32px;
  }
  .key {
    display: inline-flex;
    align-items: center;
    margin-right: 8px;
    white-space: nowrap;
  }
  .key i {
    width: 14px;
    height: 3px;
    margin-right: 4px;
    border-radius: 2px;
  }
  .key i.dot {
    width: 9px;
    height: 9px;
  }
  .key i.ramp {
    background: linear-gradient(90deg, #440154, #21918c, #fde725);
  }
  .graph {
    min-height: 100px;
  }
</style>
