<script lang="ts">
  // 複素数の行の［高さ］の 3D の小窓: 2D 表示のまま、偏角の色を付けた曲面をドラッグで回して見る。
  // 値は計算エンジンに格子の点を渡して聞く。回している間は、値を聞き直さずに投影だけやり直す
  import { untrack } from 'svelte'
  import { argColor, cellsOf, drop4, heightOf, heightRange, hiddenColor, project, turn4, valueScale, type Vec4 } from './complexSurface'
  import type { HeightKind, Point, Turn4 } from './complexRow'
  import { bodyPicture, seenRect, type BodyPose, type Look } from './complexBody'

  interface Props {
    width: number
    height: number
    rect: readonly [number, number, number, number]
    kind: HeightKind
    compress: boolean
    /** グラフ (x, y, u, v) を 4 次元で回す図 */
    turn?: Turn4
    /** 本体と同じ向きで描くときの、本体の向きと視点 */
    body?: BodyPose
    look?: () => Look | undefined
    probe?: Point
    /** 変数の文字・関数の名前 */
    letter: string
    name: string
    turning: boolean
    values: (points: Point[]) => (Point | null)[] | null
    onTurnEnd: () => void
    /** ▶ で 4 次元の角度を進める（度） */
    onAngle: (angle: number) => void
  }
  let { width, height, rect, kind, compress, turn, body, look, probe, letter, name, turning, values, onTurnEnd, onAngle }: Props = $props()

  type Vec = readonly [number, number, number]
  const N = 72
  let yaw = $state(0.7)
  let pitch = $state(0.6)
  let canvas: HTMLCanvasElement

  /** 本体と同じ向きのときの、グラフが本体の範囲に入る z の長方形（文字にして、世界を回しても同じなら計算し直さない）。正方形には切らない */
  const seen = $derived.by(() => {
    if (!body) return ''
    const n = 40
    const spots = Array.from({ length: (n + 1) ** 2 }, (_, k): Point => [rect[0] + ((rect[1] - rect[0]) * (k % (n + 1))) / n, rect[2] + ((rect[3] - rect[2]) * Math.floor(k / (n + 1))) / n])
    const w = values(spots)
    return w ? JSON.stringify(seenRect(body, rect, n, w.map((v, k) => (v ? [spots[k][0], spots[k][1], v[0], v[1]] : null)))) : ''
  })
  const box = $derived.by(() => {
    const r = seen ? (JSON.parse(seen) as typeof rect) : rect
    const [hx, hy] = [(r[1] - r[0]) / 2, (r[3] - r[2]) / 2]
    const half = Math.min(hx, hy)
    return { cx: (r[0] + r[1]) / 2, cy: (r[2] + r[3]) / 2, half, ...(body ? { hx, hy } : { hx: half, hy: half }) }
  })
  const asked = $derived(Array.from({ length: (N + 1) ** 2 }, (_, k): Point => [box.cx + box.hx * ((2 * (k % (N + 1))) / N - 1), box.cy + box.hy * ((2 * Math.floor(k / (N + 1))) / N - 1)]))
  const got = $derived(values(asked))
  /** 本体の座標のままの点（縮めない）と、張ってよい四角 */
  const real = $derived.by(() => {
    if (!got || !body) return null
    const r = body.ranges[2] ?? body.ranges[3] ?? [-1, 1]
    return { points: got.map((w, k): Vec4 | null => (w ? [asked[k][0], asked[k][1], w[0], w[1]] : null)), cells: cellsOf(got, N, 'abs', (r[1] - r[0]) / 2) }
  })
  // 本体の視点が動いたら描き直す
  let eye = $state.raw<Look | undefined>()
  $effect(() => {
    if (!body || !look) return
    let was = ''
    let id = requestAnimationFrame(function step() {
      const now = look()
      const key = JSON.stringify(now)
      if (key !== was) [was, eye] = [key, now]
      id = requestAnimationFrame(step)
    })
    return () => cancelAnimationFrame(id)
  })
  const surface = $derived.by(() => {
    if (!got) return null
    const heights = got.map((w) => (w ? heightOf(w, kind, compress) : NaN))
    const [lo, hi] = heightRange(heights, kind)
    const size = got.flatMap((w) => (w ? [Math.hypot(w[0], w[1])] : [])).sort((a, b) => a - b)
    const cells = cellsOf(got, N, kind, size[Math.floor(size.length * 0.9)] ?? 1).map((c) => ({ at: c.at, color: `rgb(${argColor(c.value).join(',')})` }))
    return { heights, lo, hi, cells }
  })
  // 4 次元の図: z は箱の半分・値は大きさ size を 1 とした (x, y, u, v)。値の大きすぎる点（極のまわり）は描かない
  const four = $derived.by(() => {
    if (!got || !turn) return null
    const size = valueScale(got.map((w) => (w ? Math.hypot(w[0], w[1]) : NaN)))
    const at = got.map((w, k): Vec4 | null => (w && Math.hypot(w[0], w[1]) <= size * (1 + 1e-9) ? [(2 * (k % (N + 1))) / N - 1, (2 * Math.floor(k / (N + 1))) / N - 1, w[0] / size, w[1] / size] : null))
    const cells = cellsOf(got, N, 'abs', size).filter((c) => c.at.every((k) => at[k])).map((c) => ({ at: c.at, color: `rgb(${argColor(c.value).join(',')})` }))
    return { size, at, cells }
  })
  const level = (h: number) => (surface ? (2 * (Math.min(surface.hi, Math.max(surface.lo, h)) - surface.lo)) / (surface.hi - surface.lo) - 1 : -1)
  const probeAt = $derived.by(() => {
    if (!probe || !surface) return null
    const [x, y] = [(probe[0] - box.cx) / box.half, (probe[1] - box.cy) / box.half]
    if (Math.abs(x) > 1 || Math.abs(y) > 1) return null
    const w = values([probe])?.[0]
    return w ? ([x, y, level(heightOf(w, kind, compress))] as const) : null
  })

  const dpr = typeof devicePixelRatio === 'number' ? Math.min(2, devicePixelRatio) : 1
  $effect(() => {
    const ctx = canvas.getContext('2d')
    if (!ctx) return
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0)
    ctx.clearRect(0, 0, width, height)
    const style = getComputedStyle(canvas)
    const text = style.color
    const scale = Math.min(width / 2.1, height / 2.25)
    const at = (p: readonly [number, number, number]) => {
      const [u, v, d] = project(p, yaw, pitch)
      return [width / 2 + scale * u, height / 2 - scale * v, d] as const
    }
    const line = (points: (readonly [number, number, number])[], color: string, w = 1) => {
      ctx.beginPath()
      points.forEach((p) => { const q = at(p); ctx.lineTo(q[0], q[1]) })
      ctx.strokeStyle = color
      ctx.lineWidth = w
      ctx.stroke()
    }
    if (turn && body) {
      if (eye) paintBody(ctx, body, eye, text, style.backgroundColor)
      return
    }
    if (turn) {
      paint4(ctx, turn, text, style.backgroundColor, at, line)
      return
    }
    ctx.globalAlpha = 0.45
    line([[-1, -1, -1], [1, -1, -1], [1, 1, -1], [-1, 1, -1], [-1, -1, -1]], text)
    ctx.globalAlpha = 1
    if (surface) {
      const flat = surface.heights.map((h, k) => (Number.isFinite(h) ? at([(2 * (k % (N + 1))) / N - 1, (2 * Math.floor(k / (N + 1))) / N - 1, level(h)]) : null))
      const order = surface.cells.map((c) => ({ c, d: flat[c.at[0]]![2] + flat[c.at[2]]![2] })).sort((a, b) => a.d - b.d)
      ctx.lineWidth = 0.7
      for (const { c } of order) {
        ctx.beginPath()
        for (const k of c.at) ctx.lineTo(flat[k]![0], flat[k]![1])
        ctx.closePath()
        ctx.fillStyle = ctx.strokeStyle = c.color
        ctx.fill()
        ctx.stroke()
      }
    }
    // 床の手前の辺に、向きの名前と両端の値
    ctx.font = '12px system-ui'
    ctx.textAlign = 'center'
    ctx.lineWidth = 3
    ctx.strokeStyle = style.backgroundColor
    ctx.fillStyle = text
    const near = (a: Vec, b: Vec) => (at(a)[2] >= at(b)[2] ? 1 : -1)
    const write = (p: Vec, name: string) => {
      const q = at(p)
      const x = Math.min(width - 18, Math.max(18, q[0]))
      const y = Math.min(height - 4, q[1] + 6)
      ctx.strokeText(name, x, y)
      ctx.fillText(name, x, y)
    }
    const side = near([0, 1, -1], [0, -1, -1]) * 1.16
    const edge = near([1, 0, -1], [-1, 0, -1]) * 1.16
    const num = (v: number) => String(Number(v.toPrecision(3))).replace('-', '−')
    write([0, side, -1], `Re ${letter}`)
    write([edge, 0, -1], `Im ${letter}`)
    if (width > 220) for (const s of [-0.88, 0.88]) {
      write([s, side, -1], num(box.cx + (s < 0 ? -1 : 1) * box.half))
      write([edge, s, -1], num(box.cy + (s < 0 ? -1 : 1) * box.half))
    }
    if (probeAt) {
      line([[probeAt[0], probeAt[1], -1], probeAt], text, 1.5)
      diamond(ctx, at(probeAt))
    }
  })

  function paintBody(ctx: CanvasRenderingContext2D, b: BodyPose, from: Look, text: string, back: string) {
    const w = probe && values([probe])?.[0]
    const picture = bodyPicture(b, from, {
      width, height, points: real?.points ?? [], cells: real?.cells ?? [], color: (c) => `rgb(${argColor(c.value).join(',')})`,
      ...(probe && w ? { spot: [probe[0], probe[1], w[0], w[1]] as Vec4 } : {}),
    })
    ctx.lineWidth = 0.7
    for (const c of picture.cells) {
      ctx.beginPath()
      for (const p of c.points) ctx.lineTo(p[0], p[1])
      ctx.closePath()
      ctx.fillStyle = ctx.strokeStyle = c.color
      ctx.fill()
      ctx.stroke()
    }
    ctx.font = '12px system-ui'
    ctx.textAlign = 'center'
    const names = [`Re ${letter}`, `Im ${letter}`, `Re ${name}`, `Im ${name}`]
    for (const a of picture.axes) {
      // 奥行きの向きを向いている軸は、図では長さがほとんど無い
      if (!a.shown) continue
      const color = a.k < 2 ? text : '#c74440'
      ctx.globalAlpha = 0.7
      ctx.beginPath()
      ctx.moveTo(a.from[0], a.from[1])
      ctx.lineTo(a.to[0], a.to[1])
      ctx.strokeStyle = color
      ctx.lineWidth = 1.2
      ctx.stroke()
      ctx.globalAlpha = 1
      const [x, y] = [Math.min(width - 32, Math.max(32, a.to[0])), Math.min(height - 4, Math.max(12, a.to[1] + 4))]
      ctx.lineWidth = 3
      ctx.strokeStyle = back
      ctx.fillStyle = color
      ctx.strokeText(`${a.name} = ${names[a.k]}`, x, y)
      ctx.fillText(`${a.name} = ${names[a.k]}`, x, y)
    }
    if (picture.spot) diamond(ctx, picture.spot)
  }

  type Place = (p: Vec) => readonly [number, number, number]
  function paint4(ctx: CanvasRenderingContext2D, t: Turn4, text: string, back: string, at: Place, line: (points: Vec[], color: string, w?: number) => void) {
    // 床と混ぜて回すと箱からはみ出すので、その分だけ小さく（回している間は変えない）
    const fit = (t.plane === 'uv' ? 1 : 0.78) * (t.near ? 0.8 : 1)
    const turned = (p: Vec4) => turn4(p, t.plane, t.angle)
    const flat3 = (p: Vec4) => drop4(p, t.near).map((c) => c * fit) as unknown as Vec
    const place = (p: Vec4) => flat3(turned(p))
    // z の平面の枠（f = 0 の所）と、4 本の軸
    ctx.globalAlpha = 0.45
    line(([[-1, -1], [1, -1], [1, 1], [-1, 1], [-1, -1]] as Point[]).map((p) => place([p[0], p[1], 0, 0])), text)
    ctx.globalAlpha = 1
    if (four) {
      const points = four.at.map((p) => (p ? turned(p) : null))
      const flat = points.map((p) => (p ? at(flat3(p)) : null))
      const order = four.cells.map((c) => ({ c, d: flat[c.at[0]]![2] + flat[c.at[2]]![2] })).sort((a, b) => a.d - b.d)
      ctx.lineWidth = 0.7
      for (const { c } of order) {
        ctx.beginPath()
        for (const k of c.at) ctx.lineTo(flat[k]![0], flat[k]![1])
        ctx.closePath()
        ctx.fillStyle = ctx.strokeStyle = t.hidden ? `rgb(${hiddenColor((points[c.at[0]]![3] + points[c.at[2]]![3]) / 2).join(',')})` : c.color
        ctx.fill()
        ctx.stroke()
      }
    }
    ctx.font = '12px system-ui'
    ctx.textAlign = 'center'
    const names = [`Re ${letter}`, `Im ${letter}`, `Re ${name}`, `Im ${name}`]
    const ends = names.map((_, k) => [0, 1, 2, 3].map((j) => (j === k ? 1.15 : 0)) as unknown as Vec4)
    const zero = at([0, 0, 0])
    const put: Point[] = []
    ends.forEach((e, k) => {
      const q = at(place(e))
      // 隠れた向きを向いている軸は、図では長さがほとんど無い
      const long = Math.hypot(q[0] - zero[0], q[1] - zero[1])
      if (long < 14) return
      ctx.globalAlpha = 0.7
      line([[0, 0, 0], place(e)], k < 2 ? text : '#c74440', 1.2)
      ctx.globalAlpha = 1
      ctx.lineWidth = 3
      ctx.strokeStyle = back
      ctx.fillStyle = k < 2 ? text : '#c74440'
      // 前の名前に重なるときは、その下に書く
      const x = Math.min(width - 18, Math.max(18, q[0]))
      let y = Math.min(height - 4, Math.max(12, q[1] + 4))
      for (const o of put) if (Math.abs(o[0] - x) < 34 && Math.abs(o[1] - y) < 13) y = o[1] + 13
      put.push([x, y])
      ctx.strokeText(names[k], x, y)
      ctx.fillText(names[k], x, y)
    })
    const w = probe && four ? values([probe])?.[0] : null
    if (!probe || !four || !w || Math.hypot(...w) > four.size) return
    const [x, y] = [(probe[0] - box.cx) / box.half, (probe[1] - box.cy) / box.half]
    if (Math.abs(x) > 1 || Math.abs(y) > 1) return
    const p = place([x, y, w[0] / four.size, w[1] / four.size])
    line([place([x, y, 0, 0]), p], text, 1.5)
    diamond(ctx, at(p))
  }
  function diamond(ctx: CanvasRenderingContext2D, q: readonly [number, number, number]) {
    ctx.beginPath()
    ctx.moveTo(q[0], q[1] - 7)
    ctx.lineTo(q[0] + 7, q[1])
    ctx.lineTo(q[0], q[1] + 7)
    ctx.lineTo(q[0] - 7, q[1])
    ctx.closePath()
    ctx.fillStyle = '#fff'
    ctx.fill()
    ctx.strokeStyle = '#222'
    ctx.lineWidth = 2.5
    ctx.stroke()
  }

  // ▶: 縦の軸のまわりに回る（1 周 9 秒）。4 次元の図では、選んだ面の角度が進む（1 周 12 秒）
  $effect(() => {
    if (!turning) return
    let last = performance.now()
    let id = requestAnimationFrame(function step(now: number) {
      const dt = Math.min(0.1, (now - last) / 1000)
      last = now
      untrack(() => {
        if (turn) onAngle((turn.angle + dt * 30) % 360)
        else yaw = (yaw + dt * 0.7) % (2 * Math.PI)
      })
      id = requestAnimationFrame(step)
    })
    return () => cancelAnimationFrame(id)
  })

  let from: { x: number; y: number; yaw: number; pitch: number } | null = null
  const tilt = (p: number) => Math.min(Math.PI / 2, Math.max(0, p))
  function down(e: PointerEvent) {
    if (e.button !== 0 || !e.isPrimary) return
    // 本体と同じ向きの間は、本体を回す
    if (body) return
    e.preventDefault()
    canvas.setPointerCapture(e.pointerId)
    onTurnEnd()
    from = { x: e.clientX, y: e.clientY, yaw, pitch }
  }
  function move(e: PointerEvent) {
    if (!from) return
    yaw = from.yaw + (e.clientX - from.x) * 0.011
    pitch = tilt(from.pitch + (e.clientY - from.y) * 0.009)
  }
  function key(e: KeyboardEvent) {
    const d = ({ ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] } as Record<string, Point>)[e.key]
    if (!d || body) return
    e.preventDefault()
    onTurnEnd()
    yaw += d[0] * 0.1
    pitch = tilt(pitch + d[1] * 0.1)
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions, a11y_no_noninteractive_tabindex -->
<canvas
  bind:this={canvas}
  width={Math.round(width * dpr)}
  height={Math.round(height * dpr)}
  style:width="{width}px"
  style:height="{height}px"
  tabindex="0"
  style:cursor={body ? 'default' : undefined}
  aria-label={body ? '4 次元のグラフの図（本体と同じ向き。本体を回すと一緒に回る）' : turn ? '4 次元のグラフの図（ドラッグか矢印キーで見る向きを変える）' : '高さの 3D の図（ドラッグか矢印キーで回す）'}
  onpointerdown={down}
  onpointermove={move}
  onpointerup={() => (from = null)}
  onpointercancel={() => (from = null)}
  onkeydown={key}
></canvas>

<style>
  canvas {
    display: block;
    margin-top: 6px;
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: 6px;
    color: var(--text);
    cursor: grab;
    touch-action: none;
  }
  canvas:active {
    cursor: grabbing;
  }
  canvas:focus-visible {
    outline: 2px solid var(--accent, #2d70b3);
  }
</style>
