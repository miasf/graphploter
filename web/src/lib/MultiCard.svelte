<script lang="ts">
  // 多変数関数の定義の行の、1 点での値とヤコビ行列、曲線の成分ごとのグラフの札（文書 44 の CN11。中身は multiPoint.ts）。
  // 帯の「今見ている物の文」か、図の点を押すと開く。グラフの左下に重ねるので、式の一覧の位置は動かない
  import { convertLatexToMarkup } from 'mathlive'
  import { traceCurve, type Traced } from './complexRow'
  import EditableValue from './EditableValue.svelte'
  import { chartAsk, detAsk, fitAll, jacobianAsk, matrixLatex, numberText, plainName, symbolicAsk, valueAsk } from './multiPoint'
  import type { MultiRow, MultiSource, MultiView } from './multiRow'

  interface Props {
    index: number
    source: MultiSource
    row: MultiRow
    /** 押した点（4 つ目からの引数は row.at） */
    point: readonly number[]
    /** 曲線の t の範囲 */
    range: readonly [number, number]
    /** ほかの行の定義（計算エンジンの文） */
    defs: string
    width: number
    height: number
    /** 式の値。計算の準備待ちなら null、値の無い所は NaN */
    values: (asks: readonly string[]) => number[] | null
    /** 平面の写像の、点 (t, 0) の値の 1 つ目 */
    chart: (ask: string, ts: readonly number[]) => (number | null)[] | null
    /** 式の計算（LaTeX。出なければ null） */
    symbolic: (asks: readonly string[]) => Promise<(string | null)[]>
    onPoint: (p: number[]) => void
    onAt: (k: number, v: number) => void
    /** |F| の図にする・やめる */
    onNorm: (view: MultiView | null) => void
    onClose: () => void
  }
  let { index, source, row, point, range, defs, width, height, values, chart, symbolic, onPoint, onAt, onNorm, onClose }: Props = $props()

  const curve = $derived(source.args.length === 1)
  const f = $derived(plainName(source))
  const at = $derived([...point, ...source.args.slice(3).map((_, k) => row.at[k] ?? 1)])
  const got = $derived(values(valueAsk(source, at)))
  const norm = $derived(got && source.outs > 1 ? Math.hypot(...got) : null)
  const sub = (k: number) => [...String(k + 1)].map((c) => '₀₁₂₃₄₅₆₇₈₉'[Number(c)]).join('')
  const nameOf = (k: number) => (source.outs === 1 ? f : k < source.outs ? `${f}${/\d$/.test(f) ? ` の成分 ${k + 1}` : sub(k)}` : `|${f}|`)
  const argName = (a: string) => a.replace(/_?(\d+)$/, (_, d: string) => [...d].map((c) => '₀₁₂₃₄₅₆₇₈₉'[Number(c)]).join(''))
  const setArg = (k: number, v: number) => (k < 3 ? onPoint(point.map((p, i) => (i === k ? v : p))) : onAt(k - 3, v))

  // ---- ヤコビ行列 ----
  let formula = $state(false)
  const title = $derived(curve ? `速度 ${f}′` : source.outs === 1 ? `勾配 ∇${f}` : `ヤコビ行列 J`)
  const numeric = $derived.by(() => {
    if (formula) return null
    const asks = jacobianAsk(source, at)
    const flat = values(asks.flat())
    return flat && asks.map((r, i) => r.map((_, j) => numberText(flat[i * r.length + j])))
  })
  const det = $derived.by(() => {
    const ask = detAsk(source, at)
    return ask && !formula ? (values([ask])?.[0] ?? null) : null
  })
  let written = $state<{ key: string; rows: (string | null)[][] } | null>(null)
  const plan = $derived(symbolicAsk(source))
  const key = $derived(`${source.def}\n${defs}`)
  $effect(() => {
    if (!formula || !plan || written?.key === key) return
    const [now, { sources, back }] = [key, plan]
    void symbolic(sources.flat()).then((all) => {
      if (now !== key) return
      const n = sources[0].length
      written = { key: now, rows: sources.map((_, i) => all.slice(i * n, (i + 1) * n).map((l) => (l === null ? null : back(l)))) }
    })
  })
  const rows = $derived(formula ? (written?.key === key ? written.rows.map((r) => r.map((l) => l ?? '\\text{—}')) : null) : numeric)
  const missing = $derived(formula && written?.key === key && written.rows.some((r) => r.includes(null)))
  const markup = $derived(rows && convertLatexToMarkup(matrixLatex(rows), { defaultMode: 'inline-math' }))
  const note = $derived(
    formula ? (!plan ? 'この文字の組では、式で出せません' : !rows ? '計算中' : missing ? '— は式で出せない成分' : '') : !rows ? '計算中' : det !== null ? `det J = ${numberText(det)}` : '',
  )

  // ---- 曲線の成分ごとのグラフ ----
  const asks = $derived(curve ? chartAsk(source, defs) : [])
  const graphs = $derived(
    asks.map((ask) => {
      const sample = (ss: number[]) => chart(ask, ss.map((s) => range[0] + (range[1] - range[0]) * s))?.map((v) => (v === null ? null : [v])) ?? null
      const rough = sample(Array.from({ length: 65 }, (_, k) => k / 64))
      if (!rough) return null
      const [lo, hi] = fitAll(rough.flatMap((v) => v ?? []))
      const line: Traced | null = traceCurve(sample, { center: [(lo + hi) / 2, (lo + hi) / 2], half: [(hi - lo) / 2, (hi - lo) / 2] }, 128)
      return line && { lo, hi, line }
    }),
  )
  const share = $derived(Math.min(1, Math.max(0, (point[0] - range[0]) / (range[1] - range[0] || 1))))
  const span = $derived(range[1] - range[0])
  /** 幅の 1/1000 ほどの桁に丸める */
  const round = (t: number) => { const u = 10 ** Math.floor(Math.log10((span || 1) / 400)); return Number((Math.round(t / u) * u).toPrecision(12)) }
  let dragging = false
  function move(e: PointerEvent) {
    if (!dragging) return
    const b = (e.currentTarget as Element).getBoundingClientRect()
    onPoint([round(range[0] + span * Math.min(1, Math.max(0, (e.clientX - b.left) / b.width)))])
  }

  // ---- 大きさ（ShadowCard と同じ考え） ----
  const narrow = $derived(width < 600 || height < 420)
  let opened = $state(false)
  const mini = $derived(narrow && !opened)
  const coarse = typeof matchMedia === 'function' && matchMedia('(pointer: coarse)').matches
  /** グラフの上のボタンの段（視点・再描画・設定）の高さ。指の画面は 44 px のボタン（touch.css） */
  const topBar = coarse ? 60 : 52
  const barH = coarse ? 44 : 28
  const cardW = $derived(mini ? Math.min(width - 16, curve ? 236 : 200) : Math.min(width - 16, 470))
  const inner = $derived(cardW - (mini ? 8 : 18))
  const columns = $derived(mini ? 2 : 3)
  const chartW = $derived(Math.floor((inner - 6 * (columns - 1)) / columns))
  const chartH = $derived(mini ? 30 : 48)
  const y = (g: { lo: number; hi: number }, v: number) => ((g.hi - v) / (g.hi - g.lo)) * chartH
  const path = (g: { lo: number; hi: number; line: Traced }) =>
    g.line.parts.map((p) => p.map((q, i) => `${i ? 'L' : 'M'}${(q.s * chartW).toFixed(1)} ${Math.min(9 * chartH, Math.max(-9 * chartH, y(g, q.at[0]))).toFixed(1)}`).join('')).join('')
  const boxH = $derived(Math.min(118, source.outs * 23 + 12))
</script>

{#snippet charts()}
  <div class="charts" style:grid-template-columns="repeat({columns}, {chartW}px)">
    {#each graphs as g, k (k)}
      {@const v = k < source.outs ? got?.[k] : (norm ?? undefined)}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div class="chart" onpointerdown={(e) => { if (e.button !== 0) return; e.preventDefault(); e.currentTarget.setPointerCapture(e.pointerId); dragging = true; move(e) }}
        onpointermove={move} onpointerup={() => (dragging = false)} onpointercancel={() => (dragging = false)}>
        <span class="tag">{nameOf(k)} = {v === undefined ? '…' : numberText(v)}</span>
        <svg width={chartW} height={chartH} role="img" aria-label="{nameOf(k)} のグラフ">
          {#if g}
            {#if g.lo < 0 && g.hi > 0}<line class="zero" x1="0" x2={chartW} y1={y(g, 0)} y2={y(g, 0)} />{/if}
            <path class:size={k === source.outs} d={path(g)} />
            <line class="cursor" x1={share * chartW} x2={share * chartW} y1="0" y2={chartH} />
            {#if v !== undefined && Number.isFinite(v)}<circle cx={share * chartW} cy={y(g, v)} r="3.5" />{/if}
          {:else}
            <text x={chartW / 2} y={chartH / 2 + 4} text-anchor="middle">この成分は描けません</text>
          {/if}
        </svg>
      </div>
    {/each}
  </div>
{/snippet}

<div class="multi-card" class:mini style:width="{cardW}px" style:max-height="{height - 16 - topBar}px" style:--bar="{barH}px" role="group" aria-label="式 {index} の点の値">
  {#if narrow}
    <button type="button" class="size" aria-label={opened ? '小さくする' : '大きくする'} title={opened ? '小さくする' : '大きくする'} onclick={() => (opened = !opened)}>{opened ? '⤡' : '⤢'}</button>
  {/if}
  {#if !mini}
    <div class="bar" class:room={narrow}>
      <span class="which">式 {index}</span>
      <span class="head">{curve ? `${f} の成分ごとのグラフ` : `${f} の、点での値`}</span>
      <button type="button" class="close" aria-label="閉じる" title="閉じる" onclick={onClose}>×</button>
    </div>
  {/if}
  <div class="body">
    {#if mini}
      <p class="small">{f}({at.map(numberText).join(', ')}){curve ? '' : ' ='}</p>
      {#if curve}{@render charts()}{:else}
        <p class="small wrap">{got ? got.map((v, k) => (source.outs === 1 ? numberText(v) : `${nameOf(k)} = ${numberText(v)}`)).join('、') : '…'}{norm !== null ? `、|${f}| = ${numberText(norm)}` : ''}</p>
      {/if}
    {:else}
      {#if curve}
        {@render charts()}
        <div class="bar">
          <span class="lead">{argName(source.args[0])}</span>
          <input type="range" min={range[0]} max={range[1]} step={span / 500 || 1} value={point[0]} aria-label="{argName(source.args[0])} の値" oninput={(e) => onPoint([round(e.currentTarget.valueAsNumber)])} />
          <EditableValue value={+point[0].toPrecision(6)} chars={6} label="{argName(source.args[0])} の値" onChange={(v) => onPoint([v])} />
        </div>
      {:else}
        <div class="bar scroll">
          {#each source.args as a, k (k)}
            <EditableValue prefix="{argName(a)} = " value={+(at[k] ?? 0).toPrecision(5)} chars={7} label="{argName(a)} の値" onChange={(v) => setArg(k, v)} />
          {/each}
        </div>
        <div class="bar scroll values" role="status">
          {#if got}
            {#each got as v, k (k)}<span class="value"><i>{nameOf(k)}</i> = {numberText(v)}</span>{/each}
            {#if norm !== null}<span class="value norm"><i>|{f}|</i> = {numberText(norm)}</span>{/if}
          {:else}計算中{/if}
        </div>
      {/if}
      <div class="bar">
        <span class="head">{title}</span>
        <button type="button" aria-pressed={!formula} onclick={() => (formula = false)}>数</button>
        <button type="button" aria-pressed={formula} title="文字のままの偏微分" onclick={() => (formula = true)}>式</button>
        <span class="note">{note}</span>
      </div>
      <div class="matrix" style:height="{boxH}px">{#if markup}<div class="inside">{@html markup}</div>{/if}</div>
      {#if !curve && source.outs > 1}
        <div class="bar">
          <span class="head">|{f}| を図に</span>
          {#each (source.args.length === 2 ? [['surface', '高さ']] : [['level', '等値面'], ['shells', '透かし'], ['cut', '切り欠き'], ['fog', '霧']]) as [view, label] (view)}
            {@const on = !!row.norm && row.view === view}
            <button type="button" aria-pressed={on} title={on ? 'もう 1 回で前の図に戻す' : `大きさ |${f}| の${label}`} onclick={() => onNorm(on ? null : (view as MultiView))}>{label}</button>
          {/each}
        </div>
      {/if}
    {/if}
  </div>
</div>

<style>
  .multi-card {
    position: absolute;
    left: 8px;
    bottom: 8px;
    z-index: 3;
    display: flex;
    flex-direction: column;
    box-sizing: border-box;
    padding: 0 8px 8px;
    border: 1px solid var(--border-strong);
    border-radius: 8px;
    background: var(--panel);
    color: var(--text);
    box-shadow: 0 2px 10px rgb(0 0 0 / 0.16);
  }
  .multi-card.mini {
    padding: 4px;
  }
  .body {
    min-height: 0;
    overflow: hidden auto;
    scrollbar-width: thin;
  }
  .bar {
    display: flex;
    flex: none;
    align-items: center;
    gap: 6px;
    height: var(--bar);
    margin-top: 6px;
    font-size: 13px;
  }
  .bar.room {
    padding-right: 40px;
  }
  .bar.scroll {
    gap: 14px;
    overflow-x: auto;
    scrollbar-width: none;
    white-space: nowrap;
  }
  .which,
  .note {
    font-size: 12px;
    color: var(--muted);
  }
  .which,
  .head {
    flex: none;
  }
  .note {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  button {
    height: 100%;
    min-width: 44px;
    padding: 0 10px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--panel);
    color: var(--text);
    font-size: 13px;
    white-space: nowrap;
    cursor: pointer;
  }
  button:hover {
    background: var(--hover);
  }
  button[aria-pressed='true'] {
    border-color: var(--accent, #2d70b3);
    background: var(--accent, #2d70b3);
    color: #fff;
  }
  .close {
    min-width: var(--bar);
    margin-left: auto;
    padding: 0;
    border-color: transparent;
    font-size: 18px;
  }
  .value {
    flex: none;
    font-variant-numeric: tabular-nums;
  }
  .value i {
    font-family: serif;
    font-size: 15px;
  }
  .norm {
    padding: 1px 8px;
    border: 1px solid var(--border);
    border-radius: 11px;
  }
  .matrix {
    overflow: auto;
    margin-top: 4px;
    border: 1px solid var(--border);
    border-radius: 4px;
    background: var(--bg);
  }
  .inside {
    display: flex;
    align-items: center;
    width: max-content;
    min-width: 100%;
    min-height: 100%;
    box-sizing: border-box;
    padding: 4px 10px;
  }
  .charts {
    display: grid;
    gap: 4px 6px;
    margin-top: 6px;
  }
  .chart {
    cursor: ew-resize;
    touch-action: none;
  }
  .tag {
    display: block;
    height: 16px;
    overflow: hidden;
    font-size: 12px;
    line-height: 16px;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .mini .tag {
    font-size: 11px;
  }
  .chart svg {
    display: block;
    border-radius: 3px;
    background: var(--bg);
    outline: 1px solid var(--border);
    outline-offset: -1px;
  }
  .chart path {
    fill: none;
    stroke: #2d70b3;
    stroke-width: 1.8;
  }
  .chart path.size {
    stroke: #388c46;
  }
  .chart circle {
    fill: #e8710a;
    stroke: #fff;
  }
  .chart text {
    fill: var(--muted);
    font-size: 11px;
  }
  .zero {
    stroke: var(--border-strong);
  }
  .cursor {
    stroke: var(--text);
    stroke-dasharray: 3 3;
  }
  .lead {
    min-width: 16px;
    font: italic 15px serif;
  }
  input[type='range'] {
    flex: 1;
    min-width: 0;
  }
  .small {
    height: 18px;
    margin: 0;
    padding-right: 36px;
    overflow: hidden;
    font-size: 12px;
    line-height: 18px;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
  .small.wrap {
    height: auto;
    min-height: 36px;
    white-space: normal;
  }
  .size {
    position: absolute;
    z-index: 1;
    top: 0;
    right: 0;
    width: 44px;
    height: 44px;
    border: 0;
    background: none;
    font-size: 20px;
    text-shadow: 0 0 3px var(--bg), 0 0 3px var(--bg);
  }
</style>
