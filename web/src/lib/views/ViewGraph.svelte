<script lang="ts">
  // 式の下の小さなグラフ（文書 25 の Scene.graphs）: 何本かの折れ線・対数の目盛り・今の位置の線と値。高さは決まっていて、
  // 目盛りを切り替えても・▶ で動かしても変わらない（docs/ui-layout.md）。系列の色は図の層の色の番号（tone）と同じ
  import { part, type SceneData, type SceneGraph } from './scene'
  import { cssOf, rgbOf, toneColor } from './sceneColors'
  import { shortNumber } from './sceneGeometry'
  import { bandPath, graphShapes, valueAt } from './graphShapes'

  let {
    scene,
    graph,
    at,
    color,
    log,
    onLog,
  }: {
    scene: SceneData
    graph: SceneGraph
    /** 今の位置（横の値）。線を引かなければ null */
    at: number | null
    /** 行の色 */
    color: string
    /** 横・縦を対数にするか */
    log: [boolean, boolean]
    onLog: (log: [boolean, boolean]) => void
  } = $props()

  const HEIGHT = 72
  let width = $state(0)
  const xs = $derived(part(scene, graph.xs))
  const series = $derived(graph.series.map((s) => part(scene, s.ys)))
  const shapes = $derived(width > 0 && xs.length > 0 ? graphShapes(xs, series, log, width, HEIGHT) : null)
  /** 値の広がりの帯（1 本目と 2 本目の間） */
  const band = $derived(scene.band && shapes && series.length > 1 ? bandPath(shapes, xs, series[0], series[1]) : '')
  const colors = $derived(graph.series.map((_, k) => cssOf(toneColor(k, rgbOf(color)))))
  const atX = $derived(at !== null && shapes ? shapes.px(at) : null)
  const now = $derived(at === null ? [] : series.map((ys) => valueAt(xs, ys, at)))
  /** 縦の範囲に比べて 0 と見なせる値（sin π = −2.4e−16 など、計算の誤差）は 0 と書く */
  const tiny = $derived(shapes?.y && !log[1] ? 1e-9 * Math.max(Math.abs(shapes.y[0]), Math.abs(shapes.y[1])) : 0)
  const readout = $derived(at === null ? '' : `${shortNumber(at, 4)}: ${now.map((v) => (v === null ? '—' : shortNumber(Math.abs(v) < tiny ? 0 : v, 4))).join(' / ')}`)
  /** 対数のボタンを出す向き: 初めから対数か、値が全部正の向き（押しても変わらない） */
  const positive = (l: ArrayLike<number>) => {
    for (let k = 0; k < l.length; k++) if (l[k] <= 0) return false
    return l.length > 0
  }
  const canLog = $derived([graph.log[0] || positive(xs), graph.log[1] || (series.length > 0 && series.every(positive))])
  const toggle = (k: 0 | 1) => onLog(k === 0 ? [!log[0], log[1]] : [log[0], !log[1]])
</script>

<div class="view-graph">
  <div class="head">
    <span class="title">{graph.title}</span>
    {#each graph.series as s, k (k)}
      {#if s.name}<span class="key"><i style:background={colors[k]}></i>{s.name}</span>{/if}
    {/each}
    <span class="logs">
      {#each ['横', '縦'] as name, k (k)}
        <!-- 0 以下の値があって対数にできない間も、場所は残す（スライダーで値の符号が変わると、ボタンの出入りで下の図と行が動いていた） -->
        <button type="button" class="log" class:on={log[k as 0 | 1]} class:away={!canLog[k]} disabled={!canLog[k]} aria-pressed={log[k as 0 | 1]} title={log[k as 0 | 1] ? `${name}を等間隔の目盛りに戻す` : `${name}を対数の目盛りにする`} onclick={() => toggle(k as 0 | 1)}>{name} log</button>
      {/each}
    </span>
  </div>
  <div class="plot" bind:clientWidth={width}>
    <svg {width} height={HEIGHT} role="img" aria-label="{graph.title}のグラフ">
      {#if shapes}
        {#if band}<path class="band" d={band} fill={colors[0]} />{/if}
        {#if shapes.zeroY !== null}<line class="zero" x1="0" x2={width} y1={shapes.zeroY} y2={shapes.zeroY} />{/if}
        {#each shapes.lines as d, k (k)}{#if d}<path class="line" {d} stroke={colors[k]} />{/if}{/each}
        {#if atX !== null}
          <line class="at" x1={atX} x2={atX} y1="0" y2={HEIGHT} />
          {#each now as v, k (k)}
            {@const y = v === null ? null : shapes.py(v)}
            {#if y !== null}<circle class="marker" cx={atX} cy={y} r="3.5" fill={colors[k]} />{/if}
          {/each}
        {/if}
      {/if}
    </svg>
    {#if shapes?.y}
      <span class="range hi">{shortNumber(shapes.y[1], 3)}</span>
      <span class="range lo">{shortNumber(shapes.y[0], 3)}</span>
    {/if}
  </div>
  <div class="foot">
    <span>{shapes?.x ? shortNumber(shapes.x[0], 4) : ''}</span>
    <span class="now">{readout}</span>
    <span>{shapes?.x ? shortNumber(shapes.x[1], 4) : ''}</span>
  </div>
</div>

<style>
  .view-graph {
    margin: 6px 0 0;
  }
  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 2px 10px;
    min-height: 22px;
    font-size: 11px;
    color: var(--muted);
  }
  .key {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
  .key i {
    width: 12px;
    height: 3px;
    border-radius: 2px;
  }
  .logs {
    display: inline-flex;
    gap: 4px;
    margin-left: auto;
  }
  .log {
    padding: 1px 6px;
    border: 1px solid var(--border-strong);
    border-radius: 5px;
    background: var(--bg);
    color: var(--muted);
    font-size: 11px;
    cursor: pointer;
  }
  .log.away {
    visibility: hidden;
  }
  .log.on {
    background: #2d70b3;
    border-color: #2d70b3;
    color: #fff;
  }
  .plot {
    position: relative;
    height: 72px;
    border: 1px solid var(--border-strong);
    border-radius: 4px;
    overflow: hidden;
  }
  svg {
    display: block;
  }
  .zero {
    stroke: var(--border-strong);
    stroke-width: 1;
  }
  .band {
    opacity: 0.18;
  }
  .line {
    fill: none;
    stroke-width: 1.6;
    stroke-linejoin: round;
    stroke-linecap: round;
  }
  .at {
    stroke: var(--muted);
    stroke-width: 1;
    stroke-dasharray: 3 2;
  }
  .marker {
    stroke: var(--bg);
    stroke-width: 1.2;
  }
  .range {
    position: absolute;
    right: 2px;
    padding: 0 2px;
    border-radius: 3px;
    background: color-mix(in srgb, var(--bg) 80%, transparent);
    font-size: 10px;
    line-height: 13px;
    color: var(--muted);
    pointer-events: none;
  }
  .range.hi {
    top: 1px;
  }
  .range.lo {
    bottom: 1px;
  }
  /* 今の値は 1 行に固定（▶ の間に桁が変わっても高さが変わらない） */
  .foot {
    display: grid;
    grid-template-columns: auto 1fr auto;
    gap: 8px;
    height: 16px;
    font: 11px/16px var(--mono);
    color: var(--muted);
  }
  .now {
    overflow: hidden;
    text-align: center;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
