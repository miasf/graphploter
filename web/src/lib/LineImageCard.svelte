<script lang="ts">
  // 定義域に描いた線の像の札（行の ⚙「定義域に線を描く」。中身は lineImage.ts・lineImageSource.ts）。
  // 左（縦に長い画面では上）の定義域に線を描くと、その像が、像の側の全部の図に同じ色で出る。
  // グラフの左下に重ねるので、式の一覧の位置は動かない。ボタン・図・説明の行の位置は、線の数や値によらず同じ
  import { onDestroy, untrack } from 'svelte'
  import { axisTicks, axisTickText } from './axisTicks'
  import { clipSegment, imageWindow, nextColor, NotReady, tidy, Tracer, type Lines, type Point, type Stroke, type Values, type Window } from './lineImage'
  import { valueText, type LineMap } from './lineImageSource'

  interface Props {
    index: number
    map: LineMap
    lines: Lines
    /** 定義域の図の範囲 [x0, x1, y0, y1]。equal なら縦横を同じ縮尺に */
    rect: readonly [number, number, number, number]
    equal: boolean
    /** 値の決まる物の全部（式・ほかの行の定義・スライダー）。変わったら像を計算し直す */
    stamp: string
    width: number
    height: number
    /** 点ごとの、全部の成分の値。計算の準備待ちなら null、計算できない式なら誤りの文 */
    values: (points: Point[]) => Values | { error: string } | null
    dark: boolean
    onStrokes: (strokes: Stroke[]) => void
    undo: { past: number; future: number }
    onUndo: (dir: 'undo' | 'redo') => void
    onClose: () => void
  }
  let { index, map, lines, rect, equal, stamp, width, height, values, dark, onStrokes, undo, onUndo, onClose }: Props = $props()

  // ---- 大きさ ----
  const coarse = typeof matchMedia === 'function' && matchMedia('(pointer: coarse)').matches
  const barH = coarse ? 44 : 28
  const GAP = 8
  /** 上に空ける高さ（右上の［視点］［3D］の欄に重ならないように） */
  const TOP = 52
  const cardW = $derived(Math.min(width - 16, 640))
  /** 図に使える幅・高さ（題とボタンの列・説明 2 行の分を除く） */
  const room = $derived([cardW - 18, height - 16 - TOP - 2 * (barH + 6) - 44 - 12] as const)
  const beside = $derived(Math.min((room[0] - GAP) / 2, room[1]))
  const stacked = $derived(Math.min(room[0], (room[1] - GAP) / 2))
  const tall = $derived(Math.min(300, stacked) > Math.min(300, beside))
  const side = $derived(Math.floor(Math.max(110, Math.min(300, Math.max(beside, stacked)))))
  /** 像の図の並べ方。全部で、定義域の図と同じ大きさ */
  const count = $derived(map.frames.length)
  const columns = $derived(count < 3 ? 1 : count < 7 ? 2 : 3)
  const rows = $derived(Math.ceil(count / columns))
  const cell = $derived([Math.floor((side - 4 * (columns - 1)) / columns), Math.floor((side - 4 * (rows - 1)) / rows)] as const)

  const window0 = $derived.by((): Window => {
    const [x0, x1, y0, y1] = rect
    if (!equal) return { x: [x0, x1], y: [y0, y1] }
    const h = Math.max(x1 - x0, y1 - y0) / 2
    const [cx, cy] = [(x0 + x1) / 2, (y0 + y1) / 2]
    return { x: [cx - h, cx + h], y: [cy - h, cy + h] }
  })

  // ---- 像の計算 ----
  interface Job { stamp: string; tracer: Tracer; tracks: Map<string, number> }
  /** 計算の途中のもの。shown は、図に出しているもの（スライダーを動かしている間は、前の像を、次がそろうまで出しておく） */
  let job: Job | null = null
  let shown: Job | null = null
  let frame = 0
  let problem = $state('')
  let told = $state<{ broken: boolean; wild: boolean; busy: boolean }>({ broken: false, wild: false, busy: false })
  /** 今描いている線 */
  let pen: { color: string; p: number[]; id: number } | null = null
  let penKey = 0
  let erasing = $state(false)
  /** 値を言う点（最後に描いた点） */
  let probe = $state.raw<{ p: Point; v: readonly number[] | null } | null>(null)

  const keyOf = (s: Stroke) => s.p.join()
  function track(j: Job, key: string, p: readonly number[]): number {
    let k = j.tracks.get(key)
    if (k === undefined) j.tracks.set(key, (k = j.tracer.add(p)))
    return k
  }
  const keys = $derived(lines.strokes.map(keyOf))
  function start() {
    job = { stamp, tracer: new Tracer(), tracks: new Map() }
    lines.strokes.forEach((s, k) => track(job!, keys[k], s.p))
    if (pen) track(job, `pen ${penKey}`, pen.p)
  }
  /** スライダー・式・線・図の大きさが変わった */
  function changed() {
    // 計算の途中なら、終わってから新しい値で始める（▶ の間も、像が出ないままにならない）
    if (!job || (job.stamp !== stamp && !job.tracer.busy)) start()
    if (job && job.stamp === stamp) lines.strokes.forEach((s, k) => track(job!, keys[k], s.p))
    wake()
  }
  function wake() {
    if (!frame) frame = requestAnimationFrame(tick)
  }
  function tick() {
    frame = 0
    if (!job) start()
    const j = job!
    let more = j.tracer.busy
    try {
      // 1 コマに 8 ms まで。残りは次のコマ（点は間引かない）
      const until = performance.now() + 8
      while (more && performance.now() < until) {
        more = j.tracer.step((points) => {
          const got = values(points)
          if (got && 'error' in got) throw new Error(got.error)
          return got
        }, 128)
      }
      problem = ''
    } catch (e) {
      job = shown = null
      if (!(e instanceof NotReady)) problem = e instanceof Error ? e.message : String(e)
      told = { broken: false, wild: false, busy: e instanceof NotReady }
      return draw()
    }
    // 初めての計算・同じ値での描き足しは、途中でも出す
    if (!more || !shown || shown.stamp === j.stamp) shown = j
    if (!more && j.stamp !== stamp) {
      start()
      more = true
    }
    draw(more)
    if (more) wake()
  }

  // ---- 描く ----
  let domainEl = $state<HTMLCanvasElement>()
  let imageEls = $state<(HTMLCanvasElement | undefined)[]>([])
  const ink = $derived(dark ? { bg: '#1b1c1f', grid: '#2e3035', axis: '#8b8f98', text: '#b6bac2' } : { bg: '#ffffff', grid: '#e6e8ec', axis: '#80858f', text: '#555b66' })

  function paper(el: HTMLCanvasElement, w: number, h: number, win: Window, title: string, across: string, up: string) {
    const ratio = Math.min(3, globalThis.devicePixelRatio || 1)
    if (el.width !== Math.round(w * ratio)) el.width = Math.round(w * ratio)
    if (el.height !== Math.round(h * ratio)) el.height = Math.round(h * ratio)
    const c = el.getContext('2d')!
    c.setTransform(ratio, 0, 0, ratio, 0, 0)
    c.fillStyle = ink.bg
    c.fillRect(0, 0, w, h)
    const X = (x: number) => ((x - win.x[0]) / (win.x[1] - win.x[0])) * w
    const Y = (y: number) => h - ((y - win.y[0]) / (win.y[1] - win.y[0])) * h
    c.lineWidth = 1
    c.font = '10px system-ui, sans-serif'
    const line = (a: number, b: number, p: number, q: number, color: string) => { c.strokeStyle = color; c.beginPath(); c.moveTo(a, b); c.lineTo(p, q); c.stroke() }
    const [tx, ty] = [axisTicks(...win.x), axisTicks(...win.y)]
    for (const v of tx.grid) line(X(v), 0, X(v), h, ink.grid)
    for (const v of ty.grid) line(0, Y(v), w, Y(v), ink.grid)
    if (win.x[0] <= 0 && 0 <= win.x[1]) line(X(0), 0, X(0), h, ink.axis)
    if (win.y[0] <= 0 && 0 <= win.y[1]) line(0, Y(0), w, Y(0), ink.axis)
    // 目盛りの数: 横は下の端、縦は左の端に、重ならない間隔で
    c.fillStyle = ink.text
    const thin = (n: number, long: number, need: number) => Math.max(1, Math.ceil((n * need) / long))
    const pick = (t: typeof tx, every: number) => t.grid.filter((v) => Math.round(v / t.step) % every === 0)
    c.textAlign = 'center'
    for (const v of pick(tx, thin(tx.grid.length, w, 34))) if (X(v) > 26 && X(v) < w - 26) c.fillText(axisTickText(v, tx.step), X(v), h - 3)
    c.textAlign = 'left'
    for (const v of pick(ty, thin(ty.grid.length, h, 18))) if (Y(v) > 30 && Y(v) < h - 14) c.fillText(axisTickText(v, ty.step), 3, Y(v) + 3)
    c.fillText(`${up} ↑`, 3, 24)
    c.textAlign = 'right'
    c.fillText(`${across} →`, w - 3, 12)
    c.textAlign = 'left'
    c.font = '600 11px system-ui, sans-serif'
    c.fillText(title, 3, 12)
    const path = (parts: readonly (readonly (readonly number[])[])[], k: number, color: string) => {
      c.strokeStyle = c.fillStyle = color
      c.lineWidth = 2.2
      c.lineJoin = c.lineCap = 'round'
      c.beginPath()
      for (const part of parts) {
        let last: Point | null = null
        for (let i = 1; i < part.length; i++) {
          const got = clipSegment([part[i - 1][k], part[i - 1][k + 1]], [part[i][k], part[i][k + 1]], win)
          if (!got) { last = null; continue }
          const [a, b] = got
          if (!last || last[0] !== a[0] || last[1] !== a[1]) c.moveTo(X(a[0]), Y(a[1]))
          c.lineTo(X(b[0]), Y(b[1]))
          last = b
        }
      }
      c.stroke()
      for (const part of parts) if (part.length === 1) dot(part[0][k], part[0][k + 1], color, 3)
    }
    const dot = (x: number, y: number, color: string, r = 4.5) => {
      if (x < win.x[0] || x > win.x[1] || y < win.y[0] || y > win.y[1]) return
      c.beginPath()
      c.arc(X(x), Y(y), r, 0, 2 * Math.PI)
      c.fillStyle = color
      c.fill()
      c.strokeStyle = ink.bg
      c.lineWidth = 1.5
      c.stroke()
    }
    return { path, dot }
  }
  const pointsOf = (p: readonly number[]) => Array.from({ length: p.length / 2 }, (_, k) => [p[2 * k], p[2 * k + 1]])
  let windows: Window[] = []

  function draw(busy = false) {
    if (!domainEl) return
    const all: { color: string; key: string; p: readonly number[] }[] = lines.strokes.map((s, k) => ({ color: s.color, key: keys[k], p: s.p }))
    if (pen) all.push({ color: pen.color, key: `pen ${penKey}`, p: pen.p })
    const left = paper(domainEl, side, side, window0, map.domain, ...map.axes)
    for (const s of all) left.path([pointsOf(s.p)], 0, s.color)
    const images = all.flatMap((s) => {
      const k = shown?.tracks.get(s.key)
      return k === undefined ? [] : [{ color: s.color, k, image: shown!.tracer.image(k) }]
    })
    // 範囲は、線の上に等しく並ぶ点の値から決める（極のそばで細かくした点に引かれない）
    const known = images.flatMap((s) => shown!.tracer.even(s.k))
    windows = map.frames.map((_, f) => imageWindow(known, 2 * f, cell[1] / cell[0]))
    map.frames.forEach((f, i) => {
      const el = imageEls[i]
      if (!el) return
      const right = paper(el, cell[0], cell[1], windows[i], f.title, f.across, f.up)
      for (const s of images) right.path(s.image.parts, 2 * i, s.color)
      const last = images.at(-1)
      const v = last && shown!.tracer.last(last.k)
      if (last && v) right.dot(v[2 * i], v[2 * i + 1], last.color)
    })
    const last = all.at(-1)
    if (last && last.p.length > 0) {
      const p = last.p.slice(-2) as Point
      left.dot(...p, last.color)
      const k = shown?.tracks.get(last.key)
      const v = k === undefined ? undefined : shown!.tracer.last(k)
      if (v !== undefined && (probe?.p[0] !== p[0] || probe?.p[1] !== p[1] || probe?.v !== v)) probe = { p, v }
    } else probe = null
    const now = { broken: images.some((s) => s.image.done && s.image.broken), wild: images.some((s) => s.image.wild), busy }
    if (JSON.stringify(now) !== JSON.stringify(told)) told = now
  }

  $effect(() => {
    void [stamp, keys]
    untrack(changed)
  })
  $effect(() => {
    void [side, cell, window0, ink, domainEl, imageEls.length, map]
    untrack(wake)
  })
  onDestroy(() => cancelAnimationFrame(frame))

  // ---- 描く・消す ----
  const placeOf = (e: PointerEvent): Point => {
    const b = domainEl!.getBoundingClientRect()
    const share = (v: number) => Math.min(1, Math.max(0, v))
    const { x, y } = window0
    return [
      tidy(x[0] + (x[1] - x[0]) * share((e.clientX - b.left) / b.width), x[1] - x[0]),
      tidy(y[1] - (y[1] - y[0]) * share((e.clientY - b.top) / b.height), y[1] - y[0]),
    ]
  }
  function add(e: PointerEvent) {
    if (!pen) return
    const [x, y] = placeOf(e)
    const n = pen.p.length
    if (n > 0 && pen.p[n - 2] === x && pen.p[n - 1] === y) return
    pen.p.push(x, y)
    const k = job?.tracks.get(`pen ${penKey}`)
    if (job && k !== undefined) job.tracer.append(k, [x, y])
  }
  /** 押した点に一番近い線（指の太さの中になければ -1） */
  function nearest(e: PointerEvent): number {
    const b = domainEl!.getBoundingClientRect()
    const { x, y } = window0
    const to = (p: readonly number[]) => [((p[0] - x[0]) / (x[1] - x[0])) * b.width, b.height - ((p[1] - y[0]) / (y[1] - y[0])) * b.height]
    const q = [e.clientX - b.left, e.clientY - b.top]
    const far = lines.strokes.map((s) => {
      const list = pointsOf(s.p).map(to)
      return Math.min(...list.map((a, i) => {
        const c = list[i + 1] ?? a
        const d = [c[0] - a[0], c[1] - a[1]]
        const L = d[0] ** 2 + d[1] ** 2
        const t = L > 0 ? Math.min(1, Math.max(0, ((q[0] - a[0]) * d[0] + (q[1] - a[1]) * d[1]) / L)) : 0
        return Math.hypot(q[0] - a[0] - t * d[0], q[1] - a[1] - t * d[1])
      }))
    })
    const best = Math.min(...far)
    return best <= (e.pointerType === 'mouse' ? 10 : 22) ? far.lastIndexOf(best) : -1
  }
  function down(e: PointerEvent) {
    if (e.button !== 0 || pen) return
    e.preventDefault()
    if (erasing) {
      const k = nearest(e)
      if (k >= 0) onStrokes(lines.strokes.filter((_, i) => i !== k))
      return
    }
    domainEl!.setPointerCapture(e.pointerId)
    penKey++
    pen = { color: nextColor(lines.strokes), p: [], id: e.pointerId }
    if (!job) start()
    else track(job, `pen ${penKey}`, [])
    add(e)
    wake()
  }
  function move(e: PointerEvent) {
    if (!pen || e.pointerId !== pen.id) return
    // まとめて届いた途中の点も、全部使う
    const list = e.getCoalescedEvents?.() ?? []
    for (const q of list.length > 0 ? list : [e]) add(q)
    wake()
  }
  function up(e: PointerEvent) {
    if (!pen || e.pointerId !== pen.id) return
    const done: Stroke = { color: pen.color, p: pen.p }
    // 計算した像を、そのまま使う
    for (const j of new Set([job, shown])) {
      const k = j?.tracks.get(`pen ${penKey}`)
      if (j && k !== undefined) j.tracks.set(keyOf(done), k)
    }
    pen = null
    onStrokes([...lines.strokes, done])
  }

  const said = $derived(
    problem ? `この式の値を計算できません: ${problem}`
    : lines.strokes.length === 0 && !probe ? `左の図（${map.domain}）に線を描くと、その像を同じ色で表示します`.replace('左', tall ? '上' : '左')
    : probe ? valueText(map, probe.p, probe.v) : '計算中',
  )
  const note = $derived(
    told.wild ? '値が細かく振動して描ききれない所は、像の線を切っています'
    : told.broken ? '値の無い点・跳びのある点で、像の線を切っています'
    : '',
  )
</script>

<div class="line-card" style:width="{cardW}px" style:max-height="{height - 16 - TOP}px" style:--bar="{barH}px" role="group" aria-label="式 {index} の定義域に描いた線の像">
  <div class="bar">
    <span class="which">式 {index}</span>
    <span class="head">定義域に描いた線の像</span>
    <button type="button" class="close" aria-label="閉じる" title="閉じる（線は残る）" onclick={onClose}>×</button>
  </div>
  <div class="pads" class:tall style:gap="{GAP}px">
    <canvas bind:this={domainEl} class="domain" class:erasing style:width="{side}px" style:height="{side}px" aria-label="{map.domain}（ここに線を描く）"
      onpointerdown={down} onpointermove={move} onpointerup={up} onpointercancel={up}></canvas>
    <div class="images" style:grid-template-columns="repeat({columns}, {cell[0]}px)" style:width="{side}px" style:height="{side}px">
      {#each map.frames as f, k (k)}
        <canvas bind:this={imageEls[k]} style:width="{cell[0]}px" style:height="{cell[1]}px" aria-label="{f.title} の図（{f.across}・{f.up}）"></canvas>
      {/each}
    </div>
  </div>
  <p class="said" class:bad={!!problem} role="status" title={said}>{said}</p>
  <p class="said note">{note}</p>
  <div class="bar tools">
    <button type="button" aria-pressed={!erasing} onclick={() => (erasing = false)}>描く</button>
    <button type="button" aria-pressed={erasing} title="線を押すと、その線を消す" onclick={() => (erasing = true)}>線を消す</button>
    <button type="button" disabled={lines.strokes.length === 0} onclick={() => onStrokes([])}>全部消す</button>
    <span class="space"></span>
    <button type="button" class="icon" aria-label="元に戻す" title="直前の操作を元に戻す（Ctrl+Z）" disabled={!undo.past} onclick={() => onUndo('undo')}>↶</button>
    <button type="button" class="icon" aria-label="やり直す" title="戻した操作をやり直す（Ctrl+Shift+Z）" disabled={!undo.future} onclick={() => onUndo('redo')}>↷</button>
  </div>
</div>

<style>
  .line-card {
    position: absolute;
    left: 8px;
    bottom: 8px;
    z-index: 4;
    box-sizing: border-box;
    overflow: hidden auto;
    padding: 0 8px 8px;
    border: 1px solid var(--border-strong);
    border-radius: 8px;
    background: var(--panel);
    color: var(--text);
    box-shadow: 0 2px 10px rgb(0 0 0 / 0.16);
  }
  .bar {
    display: flex;
    align-items: center;
    gap: 6px;
    height: var(--bar);
    margin-top: 6px;
    font-size: 13px;
  }
  .which {
    flex: none;
    font-size: 12px;
    color: var(--muted);
  }
  .head {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .pads {
    display: flex;
    justify-content: center;
    margin-top: 2px;
  }
  .pads.tall {
    flex-direction: column;
    align-items: center;
  }
  .images {
    display: grid;
    gap: 4px;
    align-content: start;
  }
  canvas {
    display: block;
    border-radius: 3px;
    outline: 1px solid var(--border);
    outline-offset: -1px;
  }
  .domain {
    outline: 1.5px solid var(--border-strong);
    touch-action: none;
    cursor: crosshair;
  }
  .domain.erasing {
    cursor: pointer;
  }
  .said {
    height: 18px;
    margin: 4px 0 0;
    overflow: hidden;
    font-size: 12px;
    line-height: 18px;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
  .note {
    color: var(--muted);
    margin-top: 0;
  }
  .bad {
    color: var(--error, #c0392b);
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
  button:hover:not(:disabled) {
    background: var(--hover);
  }
  button:disabled {
    opacity: 0.4;
    cursor: default;
  }
  button[aria-pressed='true'] {
    border-color: var(--accent, #2d70b3);
    background: var(--accent, #2d70b3);
    color: #fff;
  }
  .space {
    flex: 1;
  }
  .icon {
    padding: 0;
    font-size: 16px;
  }
  .close {
    min-width: var(--bar);
    margin-left: auto;
    padding: 0;
    border-color: transparent;
    font-size: 18px;
  }
</style>
