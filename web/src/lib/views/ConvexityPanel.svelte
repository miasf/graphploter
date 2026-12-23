<script lang="ts">
  // 極集合の小窓（文書 30 の DF10。⚙「極集合を並べる」の「式の下の小窓に」）: もう 1 つの平面に、極集合と、図の点 a に対応する直線 a·y = 1 を描く。
  // 絵は計算エンジンに頼む（core/src/views/convexity.rs の answer）。行が計算し直されるたびに聞き直し、届くまでは前の絵のまま。
  // 窓の大きさは絵によらず同じ（docs/ui-layout.md）
  import { untrack } from 'svelte'
  import type { ViewPanelProps } from './panels'
  import type { SceneData, SceneHead } from './scene'
  import { cssOf, rgbOf, toneColor } from './sceneColors'
  import { shortNumber } from './sceneGeometry'
  import { fanPath, linePath } from './dualPane'

  let { item, ask }: ViewPanelProps = $props()

  const SIZE = 180
  const open = $derived(item.view?.polar === 'pane' && item.visible && !item.error)
  let scene = $state.raw<SceneData | null>(null)
  let asked = 0
  $effect(() => {
    // 行の絵が届くたび（スライダー・点 a を動かした）
    void item.scene
    if (!open) return
    const mine = ++asked
    untrack(async () => {
      try {
        const { head, data } = await ask('convexity', 'dual')
        if (mine === asked) scene = { ...(head as unknown as SceneHead), data }
      } catch {
        if (mine === asked) scene = null
      }
    })
  })
  const half = $derived(Number(scene?.keep.half ?? 1) || 1)
  const pane = $derived({ half, size: SIZE })
  const set = $derived(cssOf(toneColor(3, rgbOf(item.color))))
  const fill = $derived(scene?.fills[0] ? fanPath(scene, scene.fills[0], pane) : '')
  const rim = $derived(scene?.lines[0] ? linePath(scene, scene.lines[0], pane) : '')
  const dual = $derived(scene?.lines[1] ? linePath(scene, scene.lines[1], pane) : '')
</script>

{#if open}
  <figure>
    <svg viewBox="0 0 {SIZE} {SIZE}" width={SIZE} height={SIZE} role="img" aria-label="極集合と、点 a に対応する直線">
      <line class="axis" x1="0" x2={SIZE} y1={SIZE / 2} y2={SIZE / 2} />
      <line class="axis" y1="0" y2={SIZE} x1={SIZE / 2} x2={SIZE / 2} />
      {#if fill}<path d={fill} fill={set} fill-opacity="0.25" />{/if}
      {#if rim}<path d={rim} fill="none" stroke={set} stroke-width="2" />{/if}
      {#if dual}<path class="dual" d={dual} />{/if}
      <circle cx={SIZE / 2} cy={SIZE / 2} r="2.5" class="origin" />
    </svg>
    <figcaption>
      <span>極集合の平面（横も縦も ±{shortNumber(half, 3)}）</span>
      <span><i></i>点 a に対応する直線 a·y = 1</span>
    </figcaption>
  </figure>
{/if}

<style>
  figure {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: 6px 10px;
    margin: 6px 0 0;
  }
  svg {
    flex: none;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--bg);
  }
  figcaption {
    display: flex;
    flex-direction: column;
    gap: 4px;
    flex: 1 1 120px;
    min-width: 0;
    font-size: 12px;
    color: var(--muted);
  }
  .axis {
    stroke: var(--border-strong);
    stroke-width: 1;
  }
  .dual {
    fill: none;
    stroke: #e8590c;
    stroke-width: 2;
  }
  .origin {
    fill: var(--muted);
  }
  i {
    display: inline-block;
    width: 14px;
    margin-right: 5px;
    border-top: 2px solid #e8590c;
    vertical-align: middle;
  }
</style>
