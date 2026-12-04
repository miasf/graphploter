<script lang="ts">
  // 式の下の小さなグラフ（文書 12 の IV7: 2 重積分の断面積 A(x)）。折れ線（値の無い点で切る）・下の端から今の位置までの塗り・今の位置の縦の線と点。
  // 縦の範囲は値の最小〜最大に 0 を含める。幅は式の欄、高さ 72 px
  import { miniGraphShapes } from './sectionGraph'

  let {
    xs,
    ys,
    at,
    label,
    value = null,
    color = '#5a1e5c',
  }: { xs: number[]; ys: (number | null)[]; at: number; label: string; value?: number | null; color?: string } = $props()

  const HEIGHT = 72
  let width = $state(0)
  const shapes = $derived(width > 0 && xs.length > 1 ? miniGraphShapes(xs, ys, at, width, HEIGHT, 6, value) : null)
  const tick = (v: number) => Number(v.toPrecision(3))
</script>

<div class="mini-graph" bind:clientWidth={width} style:--mini-color={color}>
  <svg width={width} height={HEIGHT} role="img" aria-label={label}>
    {#if shapes}
      <line class="zero" x1="0" x2={width} y1={shapes.zeroY} y2={shapes.zeroY} />
      {#if shapes.fill}<path class="fill" d={shapes.fill} />{/if}
      {#if shapes.line}<path class="line" d={shapes.line} />{/if}
      <line class="at" x1={shapes.atX} x2={shapes.atX} y1="0" y2={HEIGHT} />
      {#if shapes.marker}<circle class="marker" cx={shapes.marker.x} cy={shapes.marker.y} r="3.5" />{/if}
    {/if}
  </svg>
  <span class="label">{label}</span>
  {#if shapes}
    <span class="range hi">{tick(shapes.hi)}</span>
    <span class="range lo">{tick(shapes.lo)}</span>
  {/if}
</div>

<style>
  .mini-graph {
    position: relative;
    width: 100%;
    height: 72px;
    margin: 2px 0;
    border: 1px solid #e2e2e6;
    border-radius: 4px;
    background: #fcfcfd;
    overflow: hidden;
  }
  svg {
    display: block;
  }
  .zero {
    stroke: #b8b8c0;
    stroke-width: 1;
  }
  .fill {
    fill: var(--mini-color);
    fill-opacity: 0.22;
    stroke: none;
  }
  .line {
    fill: none;
    stroke: var(--mini-color);
    stroke-width: 1.6;
    stroke-linejoin: round;
  }
  .at {
    stroke: var(--mini-color);
    stroke-width: 1;
    stroke-dasharray: 3 2;
  }
  .marker {
    fill: var(--mini-color);
    stroke: #fff;
    stroke-width: 1.2;
  }
  .label {
    position: absolute;
    left: 6px;
    top: 3px;
    font-size: 11px;
    color: #55555e;
    pointer-events: none;
  }
  .range {
    position: absolute;
    right: 5px;
    font-size: 10px;
    color: #8a8a94;
    pointer-events: none;
  }
  .range.hi {
    top: 2px;
  }
  .range.lo {
    bottom: 2px;
  }
</style>
