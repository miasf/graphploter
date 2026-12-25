<script lang="ts">
  // 複素数の関数の行（complexRow.ts）の［高さ］［写像］［断面］の札。グラフの左下に重ねるので、式の一覧の位置は動かない。
  // 値は計算エンジンに点を渡して聞く（values）。ここでは線のつなぎ方と絵だけを決める
  import { untrack } from 'svelte'
  import {
    arrowsAlong, complexText, fitHeight, fitWindow, niceUp, roundTo, sectionPoint, sectionRange, sectionShare, traceCurve,
    type ComplexRow, type ComplexSource, type HeightKind, type MapShape, type Point, type SectionLine, type Traced, type Window,
  } from './complexRow'

  interface Props {
    /** 式の番号 */
    index: number
    row: ComplexRow
    source: ComplexSource
    /** 見えている範囲 [x0, x1, y0, y1] */
    rect: readonly [number, number, number, number]
    flat: boolean
    /** グラフの見えている大きさ */
    width: number
    height: number
    /** 点ごとの値（極などは null）。計算の準備待ち・誤りなら null */
    values: (points: Point[]) => (Point | null)[] | null
    onHeight: (kind: HeightKind) => void
    onCompress: (on: boolean) => void
    onProbe: (p: Point) => void
    onMap: (patch: Partial<ComplexRow['map']>) => void
    onSection: (patch: Partial<ComplexRow['section']>) => void
    on3d: () => void
  }
  let { index, row, source, rect, flat, width, height, values, onHeight, onCompress, onProbe, onMap, onSection, on3d }: Props = $props()

  const v = $derived(source.variable === 'zeta' ? 'ζ' : source.variable)
  const f = $derived(source.name ?? 'f')
  const HEIGHTS: { kind: HeightKind; label: string }[] = [
    { kind: 'abs', label: '|f|' },
    { kind: 're', label: 'Re f' },
    { kind: 'im', label: 'Im f' },
    { kind: 'arg', label: 'arg f' },
  ]
  const SHAPES: { shape: MapShape; label: string }[] = [
    { shape: 'grid', label: '格子' },
    { shape: 'circle', label: '円' },
    { shape: 'segment', label: '線分' },
  ]
  const LINES: { line: SectionLine; label: string }[] = [
    { line: 'real', label: '実軸' },
    { line: 'imag', label: '虚軸' },
    { line: 'free', label: '引いた線' },
  ]

  // ---- 大きさ（グラフの見えている所に収める。低い画面では図を小さくし、ボタンは押せる高さのまま） ----
  const cardW = $derived(Math.min(width - 16, 560))
  const inner = $derived(cardW - 18)
  const coarse = typeof matchMedia === 'function' && matchMedia('(pointer: coarse)').matches
  const barH = coarse ? 44 : 28
  /** 図に使える高さ（上の「視点・再描画・設定」のボタン 52 px と、札のボタン・目盛り・凡例の分を除く） */
  const room = $derived(height - 16 - 52 - 2 * (barH + 6) - 50)
  const side = $derived(Math.max(90, Math.min((inner - 8) / 2, room, 270)))
  const chartH = $derived(Math.max(80, Math.min(190, room)))

  // ---- ▶（写像: 移行・半径・点、断面: 点） ----
  let playing = $state(false)
  $effect(() => {
    if (!playing) return
    let last = performance.now()
    let id = requestAnimationFrame(function step(now: number) {
      const dt = Math.min(0.1, (now - last) / 1000) / 5
      last = now
      untrack(() => {
        const next = share + dt
        setShare(Math.min(1, next))
        if (next >= 1) playing = false
      })
      if (playing) id = requestAnimationFrame(step)
    })
    return () => cancelAnimationFrame(id)
  })
  function play() {
    if (!playing && share >= 1) setShare(0)
    playing = !playing
  }
  // 見方・図形を替えたら止める
  $effect(() => {
    void row.view
    void row.map.shape
    void row.section.line
    untrack(() => (playing = false))
  })

  // ---- 写像 ----
  /** 左の平面: 見えている範囲の真ん中の正方形 */
  const left = $derived.by((): Window => {
    const half = Math.min(rect[1] - rect[0], rect[3] - rect[2]) / 2
    return { center: [(rect[0] + rect[1]) / 2, (rect[2] + rect[3]) / 2], half: [half, half] }
  })
  const LINES_EACH = 11
  const on = $derived(row.view === 'map')
  /** 左の平面の線（s ∈ [0, 1] ↦ z）。格子は横 11 本・縦 11 本 */
  const curves = $derived.by((): { tone: number; at: (s: number) => Point }[] => {
    if (!on) return []
    const { shape, center, r, p, q } = row.map
    if (shape === 'circle') return [{ tone: 0, at: (s) => [center[0] + r * Math.cos(2 * Math.PI * s), center[1] + r * Math.sin(2 * Math.PI * s)] }]
    if (shape === 'segment') return [{ tone: 0, at: (s) => [p[0] + (q[0] - p[0]) * s, p[1] + (q[1] - p[1]) * s] }]
    const [[cx, cy], [h]] = [left.center, left.half]
    return Array.from({ length: LINES_EACH }, (_, k) => (2 * k) / (LINES_EACH - 1) - 1).flatMap((u) => [
      { tone: 0, at: (s: number): Point => [cx + h * (2 * s - 1), cy + h * u] },
      { tone: 1, at: (s: number): Point => [cx + h * u, cy + h * (2 * s - 1)] },
    ])
  })
  /** 右の平面の枠: 線の上の値の多くが入る広さ */
  const right = $derived.by((): Window | null => {
    if (!on) return null
    const n = row.map.shape === 'grid' ? 16 : 96
    const got = values(curves.flatMap((c) => Array.from({ length: n + 1 }, (_, k) => c.at(k / n))))
    return got && fitWindow(got)
  })
  const images = $derived.by((): { tone: number; at: (s: number) => Point; line: Traced }[] | null => {
    const win = right
    if (!win) return null
    const out = []
    for (const c of curves) {
      const line = traceCurve((ss) => values(ss.map(c.at)), win, row.map.shape === 'grid' ? 32 : 128)
      if (!line) return null
      out.push({ ...c, line })
    }
    return out
  })
  /** 格子の移行 (1 − s) z + s f(z) */
  const moved = $derived(row.map.shape === 'grid' ? row.map.s : 1)
  const place = (z: Point, w: readonly number[]): Point => (moved >= 1 ? [w[0], w[1]] : [z[0] + moved * (w[0] - z[0]), z[1] + moved * (w[1] - z[1])])
  const one = (p: Point): Point | null => values([p])?.[0] ?? null
  const probeTo = $derived(row.probe && on ? one(row.probe) : null)
  const dot = $derived(on && row.map.shape !== 'grid' && curves[0] ? curves[0].at(row.map.shape === 'segment' ? row.map.s : 0) : null)
  const dotTo = $derived(dot && one(dot))

  const px = (win: Window, p: readonly number[], w: number, h = w): Point => [((p[0] - win.center[0]) / win.half[0] + 1) * (w / 2), (1 - (p[1] - win.center[1]) / win.half[1]) * (h / 2)]
  /** SVG の線（枠の遠い外は、桁があふれないように寄せる） */
  function path(points: readonly (readonly number[])[], win: Window, w: number, h = w): string {
    const lim = (t: number) => Math.min(20 * w, Math.max(-20 * w, t)).toFixed(1)
    return points.map((p, k) => { const q = px(win, p, w, h); return `${k ? 'L' : 'M'}${lim(q[0])} ${lim(q[1])}` }).join('')
  }
  const shares = Array.from({ length: 65 }, (_, k) => k / 64)
  const ARROWS = [0.125, 0.375, 0.625, 0.875]
  /** 見えている所の矢印 */
  function arrows(line: readonly number[][], win: Window): string {
    return arrowsAlong(line.map((p) => px(win, p, side)), ARROWS)
      .filter(({ at: [x, y] }) => x > 4 && y > 4 && x < side - 4 && y < side - 4)
      .map(({ at: [x, y], dir: [a, b] }) => `M${x + 6 * a} ${y + 6 * b}L${x - 5 * a - 5 * b} ${y - 5 * b + 5 * a}L${x - 5 * a + 5 * b} ${y - 5 * b - 5 * a}Z`)
      .join('')
  }
  const diamond = ([x, y]: Point, r = 7) => `M${x} ${y - r}L${x + r} ${y}L${x} ${y + r}L${x - r} ${y}Z`

  /** 枠の目盛り: 真ん中と端の半分 */
  const tick = (t: number) => String(Number(t.toPrecision(4))).replace('-', '−')

  // 左の平面でつかむ: 円の中心・縁（半径）、線分の両端、押した点のうち一番近いもの
  let grab: 'center' | 'rim' | 'p' | 'q' | 'probe' | null = null
  function leftPoint(e: PointerEvent): Point {
    const b = (e.currentTarget as Element).getBoundingClientRect()
    const u = Math.min(1, Math.max(0, (e.clientX - b.left) / b.width))
    const w = Math.min(1, Math.max(0, (e.clientY - b.top) / b.height))
    const span = 2 * left.half[0]
    return [roundTo(left.center[0] + left.half[0] * (2 * u - 1), span), roundTo(left.center[1] + left.half[1] * (1 - 2 * w), span)]
  }
  function leftDown(e: PointerEvent) {
    if (e.button !== 0) return
    e.preventDefault()
    ;(e.currentTarget as Element).setPointerCapture(e.pointerId)
    playing = false
    const at = leftPoint(e)
    const far = (p: Point) => Math.hypot(p[0] - at[0], p[1] - at[1])
    const m = row.map
    const near: [NonNullable<typeof grab>, number][] =
      m.shape === 'circle' ? [['center', far(m.center)], ['rim', Math.abs(far(m.center) - m.r)]] : m.shape === 'segment' ? [['p', far(m.p)], ['q', far(m.q)]] : []
    // 図形の近くでなければ、押した点を動かす
    const best = near.sort((a, b) => a[1] - b[1])[0]
    grab = best && (best[1] / left.half[0]) * (side / 2) < (e.pointerType === 'touch' ? 24 : 14) ? best[0] : 'probe'
    leftMove(e)
  }
  function leftMove(e: PointerEvent) {
    if (!grab) return
    const at = leftPoint(e)
    if (grab === 'probe') onProbe(at)
    else if (grab === 'rim') onMap({ r: roundTo(Math.hypot(at[0] - row.map.center[0], at[1] - row.map.center[1]), 2 * left.half[0]) })
    else onMap({ [grab]: at })
  }

  // ---- 断面 ----
  const chart = $derived.by(() => {
    if (row.view !== 'section') return null
    const sec = row.section
    const sample = (ss: number[]) => values(ss.map((s) => sectionPoint(sec, rect, s)))?.map((w) => w && [w[0], w[1], Math.hypot(w[0], w[1])]) ?? null
    const rough = sample(Array.from({ length: 129 }, (_, k) => k / 128))
    if (!rough) return null
    const [lo, hi] = fitHeight(rough.flatMap((w) => w ?? []))
    const win: Window = { center: [(lo + hi) / 2, (lo + hi) / 2], half: [(hi - lo) / 2, (hi - lo) / 2] }
    const line = traceCurve(sample, win, 192)
    return line && { lo, hi, line }
  })
  const range = $derived(sectionRange(row.section, rect))
  const KINDS = [
    { k: 0, label: 'Re f', color: '#c74440', dash: '' },
    { k: 1, label: 'Im f', color: '#2d70b3', dash: '7 4' },
    { k: 2, label: '|f|', color: '#388c46', dash: '2 3' },
  ]
  const PAD = 34
  const chartW = $derived(inner - PAD - 6)
  const chartY = (t: number) => (chart ? ((chart.hi - t) / (chart.hi - chart.lo)) * chartH : 0)
  const chartPath = (k: number) =>
    chart!.line.parts.map((p) => p.map((q, i) => `${i ? 'L' : 'M'}${(q.s * chartW).toFixed(1)} ${Math.min(20 * chartH, Math.max(-20 * chartH, chartY(q.at[k]))).toFixed(1)}`).join('')).join('')
  /** 横の目盛り（1・2・5 の刻み） */
  const marksOn = (lo: number, hi: number, n: number) => {
    const step = niceUp((hi - lo) / n)
    const out: number[] = []
    for (let t = Math.ceil(lo / step - 1e-9); t * step <= hi + 1e-9 * step && out.length < 20; t++) out.push(Number((t * step).toPrecision(12)))
    return out
  }
  /** 押した点が断面の線の上にあれば、その位置 */
  const cursor = $derived.by(() => {
    if (row.view !== 'section' || !row.probe) return null
    const s = sectionShare(row.section, rect, row.probe)
    const p = sectionPoint(row.section, rect, s)
    const near = Math.hypot(p[0] - row.probe[0], p[1] - row.probe[1]) <= 2e-3 * Math.hypot(rect[1] - rect[0], rect[3] - rect[2])
    return near ? s : null
  })
  const cursorTo = $derived(cursor === null || !row.probe ? null : one(row.probe))
  let dragging = false
  function chartMove(e: PointerEvent) {
    if (!dragging) return
    const b = (e.currentTarget as Element).getBoundingClientRect()
    putCursor((e.clientX - b.left - PAD) / chartW)
  }
  function putCursor(s: number) {
    const p = sectionPoint(row.section, rect, Math.min(1, Math.max(0, s)))
    const span = rect[1] - rect[0]
    onProbe([roundTo(p[0], span), roundTo(p[1], span)])
  }

  // ---- スライダー（▶ が動かすもの） ----
  const share = $derived(row.view === 'section' ? (cursor ?? 0) : row.map.shape === 'circle' ? Math.min(1, row.map.r / left.half[0]) : row.map.s)
  function setShare(s: number) {
    if (row.view === 'section') putCursor(s)
    else if (row.map.shape === 'circle') onMap({ r: roundTo(s * left.half[0], 2 * left.half[0]) })
    else onMap({ s })
  }
  const shareText = $derived(
    row.view === 'section'
      ? cursor === null ? '—' : complexText(row.probe!)
      : row.map.shape === 'circle' ? `r = ${tick(row.map.r)}` : row.map.shape === 'segment' ? (dot ? complexText(dot) : '') : row.map.s.toFixed(2),
  )
  const shareName = $derived(row.view === 'section' ? '点の位置' : row.map.shape === 'circle' ? '円の半径' : row.map.shape === 'segment' ? '線分の上の点' : '格子から像への移行')
</script>

{#snippet axes(win: Window)}
  {@const [x0, y0] = px(win, [0, 0], side)}
  {#if y0 >= 0 && y0 <= side}<line class="axis" x1="0" x2={side} y1={y0} y2={y0} />{/if}
  {#if x0 >= 0 && x0 <= side}<line class="axis" y1="0" y2={side} x1={x0} x2={x0} />{/if}
{/snippet}
{#snippet labels(win: Window, name: string)}
  <text class="tick" x="3" y={side - 4}>{tick(win.center[0] - win.half[0])}</text>
  <text class="tick" x={side - 3} y={side - 4} text-anchor="end">{tick(win.center[0] + win.half[0])}</text>
  <text class="tick" x={side - 3} y="12" text-anchor="end">{tick(win.center[1] + win.half[1])}i</text>
  <text class="name" x="5" y="15">{name}</text>
{/snippet}

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="complex-card" style:width={row.view === 'height' ? undefined : `${cardW}px`} style:max-width="{width - 16}px" style:--bar="{barH}px"
  onpointerdown={(e) => e.stopPropagation()} onmousedown={(e) => e.preventDefault()}>
  <div class="bar">
    <span class="which">式 {index}</span>
    {#if row.view === 'height'}
      {#each HEIGHTS as h (h.kind)}
        <button type="button" aria-pressed={row.height === h.kind} onclick={() => onHeight(h.kind)}>{h.label}</button>
      {/each}
    {:else if row.view === 'map'}
      {#each SHAPES as s (s.shape)}
        <button type="button" aria-pressed={row.map.shape === s.shape} onclick={() => onMap({ shape: s.shape })}>{s.label}</button>
      {/each}
    {:else}
      {#each LINES as l (l.line)}
        <button type="button" aria-pressed={row.section.line === l.line} onclick={() => onSection({ line: l.line })}>{l.label}</button>
      {/each}
    {/if}
  </div>
  {#if row.view === 'height'}
    <div class="bar">
      {#if flat}
        <span class="note">高さは 3D で見えます</span>
        <button type="button" onclick={on3d}>3D 表示にする</button>
      {:else}
        <label class:off={row.height !== 'abs'}>
          <input type="checkbox" disabled={row.height !== 'abs'} checked={!!row.compress} onchange={(e) => onCompress(e.currentTarget.checked)} />
          圧縮して見る
        </label>
        <span class="note">{row.height !== 'abs' ? '（|f| の高さだけ）' : row.compress ? '高さ 1・2・3 の所が |f| = 1.7・6.4・19' : '極の近くが高すぎるとき'}</span>
      {/if}
    </div>
  {:else}
    {#if row.view === 'map'}
      <div class="planes" style:height="{side}px">
        <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
        <svg class="grab" width={side} height={side} role="img" aria-label="{v} の平面" onpointerdown={leftDown} onpointermove={leftMove} onpointerup={() => (grab = null)} onpointercancel={() => (grab = null)}>
          {@render axes(left)}
          {#each curves as c, k (k)}
            {@const pts = shares.map(c.at)}
            <path class="line tone{c.tone}" class:thick={row.map.shape !== 'grid'} d={path(pts, left, side)} />
            {#if row.map.shape !== 'grid'}<path class="arrow" d={arrows(pts, left)} />{/if}
          {/each}
          {@render labels(left, `${v} 平面`)}
          {#if row.map.shape === 'circle'}<circle class="end" cx={px(left, row.map.center, side)[0]} cy={px(left, row.map.center, side)[1]} r="4" />{/if}
          {#if row.map.shape === 'segment'}
            {#each [row.map.p, row.map.q] as e, k (k)}<circle class="end" cx={px(left, e, side)[0]} cy={px(left, e, side)[1]} r="5" />{/each}
          {/if}
          {#if dot}<circle class="dot" cx={px(left, dot, side)[0]} cy={px(left, dot, side)[1]} r="5" />{/if}
          {#if row.probe}<path class="probe" d={diamond(px(left, row.probe, side))} />{/if}
        </svg>
        <svg width={side} height={side} role="img" aria-label="{f}({v}) の平面">
          {#if right && images}
            {@render axes(right)}
            {#each images as c, k (k)}
              {#each c.line.parts as part, j (j)}
                {@const pts = part.map((q) => place(c.at(q.s), q.at))}
                <path class="line tone{c.tone}" class:thick={row.map.shape !== 'grid'} d={path(pts, right, side)} />
                {#if row.map.shape !== 'grid'}<path class="arrow" d={arrows(pts, right)} />{/if}
              {/each}
            {/each}
            {@render labels(right, moved < 1 ? '移行の途中' : `${f}(${v}) 平面`)}
            {#if dotTo}<circle class="dot" cx={px(right, dotTo, side)[0]} cy={px(right, dotTo, side)[1]} r="5" />{/if}
            {#if row.probe && probeTo}<path class="probe" d={diamond(px(right, place(row.probe, probeTo), side))} />{/if}
          {:else}
            <text class="tick" x={side / 2} y={side / 2} text-anchor="middle">計算できません</text>
          {/if}
        </svg>
      </div>
    {:else}
      <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
      <svg class="grab chart" width={inner} height={chartH + 18} role="img" aria-label="断面のグラフ"
        onpointerdown={(e) => { if (e.button !== 0) return; e.preventDefault(); e.currentTarget.setPointerCapture(e.pointerId); playing = false; dragging = true; chartMove(e) }}
        onpointermove={chartMove} onpointerup={() => (dragging = false)} onpointercancel={() => (dragging = false)}>
        {#if chart}
          <svg x={PAD} y="0" width={chartW} height={chartH}>
            {#each marksOn(chart.lo, chart.hi, 5) as t (t)}<line class="rule" class:axis={t === 0} x1="0" x2={chartW} y1={chartY(t)} y2={chartY(t)} />{/each}
            {#each marksOn(range[0], range[1], 6) as t (t)}
              {@const x = ((t - range[0]) / (range[1] - range[0])) * chartW}
              <line class="rule" class:axis={t === 0} x1={x} x2={x} y1="0" y2={chartH} />
            {/each}
            {#each KINDS as c (c.k)}<path d={chartPath(c.k)} fill="none" stroke={c.color} stroke-width="2.2" stroke-dasharray={c.dash} />{/each}
            {#if cursor !== null}
              <line class="cursor" x1={cursor * chartW} x2={cursor * chartW} y1="0" y2={chartH} />
              {#if cursorTo}
                {#each KINDS as c (c.k)}<circle cx={cursor * chartW} cy={chartY([...cursorTo, Math.hypot(...cursorTo)][c.k])} r="4.5" fill={c.color} stroke="var(--panel)" stroke-width="1.5" />{/each}
              {/if}
            {/if}
          </svg>
          {#each marksOn(chart.lo, chart.hi, 5) as t (t)}
            {#if chartY(t) > 5 && chartY(t) < chartH - 2}<text class="tick" x={PAD - 4} y={chartY(t) + 4} text-anchor="end">{tick(t)}</text>{/if}
          {/each}
          {#each marksOn(range[0], range[1], 6) as t (t)}
            {@const x = PAD + ((t - range[0]) / (range[1] - range[0])) * chartW}
            {#if x < inner - 60}<text class="tick" {x} y={chartH + 13} text-anchor="middle">{tick(t)}</text>{/if}
          {/each}
          <text class="tick" x={inner - 4} y={chartH + 13} text-anchor="end">{row.section.line === 'real' ? `Re ${v}` : row.section.line === 'imag' ? `Im ${v}` : '長さ'}</text>
        {:else}
          <text class="tick" x={inner / 2} y={chartH / 2} text-anchor="middle">計算できません</text>
        {/if}
      </svg>
      <div class="legend">
        {#each KINDS as c (c.k)}<span><svg width="24" height="8"><line x1="0" x2="24" y1="4" y2="4" stroke={c.color} stroke-width="2.5" stroke-dasharray={c.dash} /></svg>{c.label}</span>{/each}
        {#if row.section.line === 'free'}<span class="note">図のひし形 2 つで線を動かせます</span>{/if}
      </div>
    {/if}
    <div class="bar">
      <button type="button" class="play" aria-label={playing ? '止める' : `${shareName}を再生する`} title={playing ? '止める' : shareName} onclick={play}>{playing ? '❚❚' : '▶'}</button>
      <input type="range" min="0" max="1" step="0.002" value={share} aria-label={shareName} title={shareName} oninput={(e) => { playing = false; setShare(e.currentTarget.valueAsNumber) }} />
      <span class="value">{shareText}</span>
    </div>
  {/if}
</div>

<style>
  .complex-card {
    position: absolute;
    left: 8px;
    bottom: 8px;
    z-index: 3;
    box-sizing: border-box;
    padding: 0 8px 6px;
    border: 1px solid var(--border-strong);
    border-radius: 8px;
    background: var(--panel);
    color: var(--text);
    box-shadow: 0 2px 10px rgb(0 0 0 / 0.16);
    touch-action: none;
  }
  .bar {
    display: flex;
    align-items: center;
    gap: 4px;
    height: var(--bar);
    margin-top: 6px;
    font-size: 13px;
  }
  .which {
    flex: none;
    padding-right: 4px;
    font-size: 12px;
    color: var(--muted);
  }
  button {
    flex: 0 1 auto;
    min-width: 44px;
    height: 100%;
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
  label {
    display: flex;
    align-items: center;
    gap: 4px;
    height: 100%;
    white-space: nowrap;
  }
  label.off {
    opacity: 0.5;
  }
  .note {
    font-size: 12px;
    color: var(--muted);
  }
  .planes {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    margin-top: 6px;
  }
  .planes svg {
    border-radius: 4px;
    background: var(--bg);
    outline: 1px solid var(--border);
  }
  .grab {
    cursor: crosshair;
    touch-action: none;
  }
  .chart {
    display: block;
    margin-top: 6px;
  }
  .axis {
    stroke: var(--muted);
    stroke-width: 1;
  }
  .rule:not(.axis) {
    stroke: var(--border);
  }
  .cursor {
    stroke: var(--text);
    stroke-dasharray: 3 3;
  }
  .tick {
    fill: var(--muted);
    font-size: 11px;
    paint-order: stroke;
    stroke: var(--bg);
    stroke-width: 3px;
  }
  .chart .tick {
    stroke: none;
  }
  .name {
    fill: var(--text);
    font: italic 13px serif;
    paint-order: stroke;
    stroke: var(--bg);
    stroke-width: 3px;
  }
  .line {
    fill: none;
    stroke-width: 1.2;
  }
  .line.thick {
    stroke-width: 2.4;
  }
  .tone0 {
    stroke: #2d70b3;
  }
  .tone1 {
    stroke: #c74440;
  }
  .arrow {
    fill: #2d70b3;
  }
  .end {
    fill: var(--bg);
    stroke: #2d70b3;
    stroke-width: 2;
  }
  .dot {
    fill: #fa7e19;
    stroke: #fff;
    stroke-width: 1.5;
  }
  .probe {
    fill: #fff;
    stroke: #222;
    stroke-width: 2.5;
  }
  .legend {
    display: flex;
    gap: 12px;
    height: 18px;
    font-size: 12px;
    white-space: nowrap;
    overflow: hidden;
  }
  .legend span:not(.note) {
    display: flex;
    align-items: center;
    gap: 4px;
  }
  .play {
    padding: 0;
    flex: none;
    width: 44px;
  }
  input[type='range'] {
    flex: 1;
    min-width: 0;
    height: 100%;
  }
  .value {
    flex: 0 0 96px;
    overflow: hidden;
    text-align: right;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
</style>
