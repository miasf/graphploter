<script lang="ts">
  // 射影と断面の並べ見（ShadowCard.svelte）の小さな 3D の図 1 枚。向き（yaw・pitch）は札の中の全部の図で同じにする。
  // 影は値の色か灰色で薄く、断面は橙で重ねる
  import * as THREE from 'three'
  import { raysHit, type Hit, type P3, type Shape } from './shadowSection'
  import { colormapColor } from './valueColor'

  type Project = (p: P3) => readonly [number, number, number]
  interface Props {
    width: number
    height: number
    /** 図に収める箱（中心と、一番長い辺の半分） */
    center: P3
    half: number
    /** 影（無ければ描かない） */
    shadow: Shape | null
    /** 断面: 面・線・点 */
    section: { shape: Shape | null; segments: [P3, P3][]; points: P3[] } | null
    /** 印を付ける点 */
    mark: P3 | null
    names: readonly [string, string, string]
    yaw: number
    pitch: number
    label: string
    /** 印を付けた点が、今の断面の上に無い（輪だけで描く） */
    hollow?: boolean
    /** 下に出す文（計算中・空など） */
    note?: string
    /** 図が題の値のものでないときの、左上の文 */
    was?: string
    /** 新しい図を計算している間の、前の図（薄く描く） */
    stale?: boolean
    onTurn: (yaw: number, pitch: number) => void
    /** 影の点を押した。project は点 → この図の [横, 縦, 奥行き]、sight は視線の上の、その奥行きの点 */
    onPick?: (hits: Hit[], project: Project, sight: (depth: number) => P3) => void
    /** 断面が中身のある領域か（押した所は、中身の真ん中の点。面なら一番手前の点） */
    filled?: boolean
    /** 断面の点を押した（断面に当たらなければ null） */
    onPickSection?: (point: P3 | null, project: Project) => void
  }
  let { width, height, center, half, shadow, section, mark, hollow = false, filled = false, names, yaw, pitch, label, note = '', was = '', stale = false, onTurn, onPick, onPickSection }: Props = $props()
  let canvas: HTMLCanvasElement
  const dpr = typeof devicePixelRatio === 'number' ? Math.min(2, devicePixelRatio) : 1

  const scale = $derived(Math.min(width, height) / 2 / 1.62)
  /** 点 → 画面の位置（画素）と奥行き（大きいほど手前）。どの向きも同じ縮尺 */
  const place = $derived.by(() => {
    const [c, s, cp, sp] = [Math.cos(yaw), Math.sin(yaw), Math.cos(pitch), Math.sin(pitch)]
    const [w, h, k, m, size] = [width / 2, height / 2, scale, center, half]
    return (p: P3): [number, number, number] => {
      const [x, y, z] = [(p[0] - m[0]) / size, (p[1] - m[1]) / size, (p[2] - m[2]) / size]
      const v = s * x + c * y
      return [w + k * (c * x - s * y), h - k * (v * sp + z * cp), z * sp - v * cp]
    }
  })

  const SECTION = '#e8710a'
  /** 選んだ点。影の図と断面の図で同じ色 */
  const MARK = '#c2186b'
  const tint = new THREE.Color()
  function colors(s: Shape): string[] | null {
    if (!s.hidden || !s.range) return null
    const [lo, hi] = s.range
    return Array.from({ length: 33 }, (_, k) => (colormapColor(k / 32, 'viridis', tint, tint), `#${tint.getHexString()}`)).concat(String(hi - lo || 1), String(lo))
  }

  // すぐ届く図では薄くしない（値を動かすたびに、ちらつくので）
  let faded = $state(false)
  $effect(() => {
    if (!stale) return void (faded = false)
    const timer = setTimeout(() => (faded = true), 150)
    return () => clearTimeout(timer)
  })

  $effect(() => {
    const ctx = canvas.getContext('2d')
    if (!ctx) return
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0)
    ctx.clearRect(0, 0, width, height)
    const style = getComputedStyle(canvas)
    const line = (points: P3[], color: string, w: number) => {
      ctx.beginPath()
      for (const p of points) { const q = place(p); ctx.lineTo(q[0], q[1]) }
      ctx.strokeStyle = color
      ctx.lineWidth = w
      ctx.stroke()
    }
    // 軸（箱の真ん中を通る 3 本）
    ctx.globalAlpha = 0.35
    const ends = [0, 1, 2].map((d) => center.map((c, k) => c + (k === d ? half * 1.25 : 0)) as unknown as P3)
    ends.forEach((e, d) => line([center.map((c, k) => c - (k === d ? half * 1.25 : 0)) as unknown as P3, e], style.color, 1))
    ctx.globalAlpha = 1
    // 影の中の断面が見えるように、断面の上に影を薄く重ねる
    if (section?.shape) paint(ctx, section.shape, faded ? 0.3 : 1, null, SECTION)
    if (shadow) paint(ctx, shadow, faded ? 0.25 : section?.shape ? 0.45 : section ? 0.55 : 0.85, colors(shadow), '#5d7fa8')
    ctx.lineCap = 'round'
    for (const [a, b] of section?.segments ?? []) line([a, b], SECTION, 2.4)
    ctx.fillStyle = SECTION
    for (const p of section?.points ?? []) dot(ctx, place(p), 4)
    if (mark) {
      const q = place(mark)
      ctx.beginPath()
      ctx.arc(q[0], q[1], 5.5, 0, 2 * Math.PI)
      ctx.strokeStyle = '#fff'
      ctx.lineWidth = 5
      ctx.stroke()
      ctx.strokeStyle = MARK
      ctx.lineWidth = 2
      ctx.stroke()
      ctx.fillStyle = MARK
      if (!hollow) dot(ctx, q, 3.2)
    }
    ctx.font = 'italic 12px serif'
    ctx.textAlign = 'center'
    ctx.lineWidth = 3
    ctx.strokeStyle = style.backgroundColor
    ctx.fillStyle = style.color
    ends.forEach((e, d) => {
      const q = place(e)
      ctx.strokeText(names[d], Math.min(width - 8, Math.max(8, q[0])), Math.min(height - 4, Math.max(11, q[1] + 4)))
      ctx.fillText(names[d], Math.min(width - 8, Math.max(8, q[0])), Math.min(height - 4, Math.max(11, q[1] + 4)))
    })
    if (was && (faded || !stale)) {
      ctx.font = '12px system-ui'
      ctx.textAlign = 'left'
      ctx.strokeText(was, 6, 15, width - 12)
      ctx.fillText(was, 6, 15, width - 12)
      ctx.textAlign = 'center'
    }
    if (note) {
      ctx.font = '12px system-ui'
      ctx.strokeText(note, width / 2, height - 8, width - 8)
      ctx.fillText(note, width / 2, height - 8, width - 8)
    }
  })

  function dot(ctx: CanvasRenderingContext2D, q: readonly number[], r: number) {
    ctx.beginPath()
    ctx.arc(q[0], q[1], r, 0, 2 * Math.PI)
    ctx.fill()
  }

  function paint(ctx: CanvasRenderingContext2D, s: Shape, alpha: number, map: string[] | null, plain: string) {
    const n = s.points.length / 3
    const flat = Array.from({ length: n }, (_, k) => place([s.points[3 * k], s.points[3 * k + 1], s.points[3 * k + 2]]))
    if (s.dots) {
      ctx.fillStyle = plain
      for (const q of flat) dot(ctx, q, 4)
      return
    }
    const [span, lo] = map ? [Number(map[33]), Number(map[34])] : [1, 0]
    const tone = (h: number) => map![Math.round(32 * Math.min(1, Math.max(0, (h - lo) / span)))]
    if (s.curve) {
      ctx.lineCap = 'round'
      ctx.lineWidth = 2.4
      for (let k = 0; k + 1 < n; k++) {
        const [a, b] = [flat[k], flat[k + 1]]
        if (!Number.isFinite(a[0] + b[0])) continue
        ctx.strokeStyle = map ? tone(s.hidden![k]) : plain
        ctx.beginPath()
        ctx.moveTo(a[0], a[1])
        ctx.lineTo(b[0], b[1])
        ctx.stroke()
      }
      return
    }
    const T = s.triangles
    const order: { k: number; d: number }[] = []
    for (let k = 0; k + 2 < T.length; k += 3) {
      const d = flat[T[k]][2] + flat[T[k + 1]][2] + flat[T[k + 2]][2]
      if (Number.isFinite(d)) order.push({ k, d })
    }
    order.sort((a, b) => a.d - b.d)
    const base = new THREE.Color(plain)
    ctx.globalAlpha = alpha
    ctx.lineWidth = 0.6
    for (const { k } of order) {
      const [a, b, c] = [flat[T[k]], flat[T[k + 1]], flat[T[k + 2]]]
      // 面の傾き（画面を向いているほど明るい）。形が分かるだけの陰
      const [ux, uy, uz, vx, vy, vz] = [b[0] - a[0], b[1] - a[1], (b[2] - a[2]) * scale, c[0] - a[0], c[1] - a[1], (c[2] - a[2]) * scale]
      const [nx, ny, nz] = [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx]
      const size = Math.hypot(nx, ny, nz)
      const light = size > 0 ? 0.62 + 0.38 * Math.abs((nz * 0.8 - ny * 0.5 + nx * 0.33) / size) : 1
      const color = tint.set(map ? tone((s.hidden![T[k]] + s.hidden![T[k + 1]] + s.hidden![T[k + 2]]) / 3) : base).multiplyScalar(light)
      ctx.fillStyle = ctx.strokeStyle = `#${color.getHexString()}`
      ctx.beginPath()
      ctx.moveTo(a[0], a[1])
      ctx.lineTo(b[0], b[1])
      ctx.lineTo(c[0], c[1])
      ctx.closePath()
      ctx.fill()
      // 半透明では、辺を重ねると網目に見える
      if (alpha >= 0.8) ctx.stroke()
    }
    ctx.globalAlpha = 1
  }

  let from: { x: number; y: number; yaw: number; pitch: number; moved: boolean } | null = null
  const tilt = (p: number) => Math.min(Math.PI / 2, Math.max(-0.3, p))
  function down(e: PointerEvent) {
    if (e.button !== 0 || !e.isPrimary) return
    e.preventDefault()
    e.stopPropagation()
    canvas.setPointerCapture(e.pointerId)
    from = { x: e.clientX, y: e.clientY, yaw, pitch, moved: false }
  }
  function move(e: PointerEvent) {
    if (!from) return
    if (!from.moved && Math.hypot(e.clientX - from.x, e.clientY - from.y) < 5) return
    from.moved = true
    onTurn(from.yaw + (e.clientX - from.x) * 0.011, tilt(from.pitch + (e.clientY - from.y) * 0.009))
  }
  function up(e: PointerEvent) {
    const start = from
    from = null
    if (!start || start.moved) return
    const box = canvas.getBoundingClientRect()
    press(e.clientX - box.left, e.clientY - box.top)
  }
  /** 最後に押した所（キーボードではここから動かす） */
  let spot: [number, number] | null = null
  function press(u: number, v: number) {
    spot = [u, v]
    if (onPick) onPick(shadow ? raysHit(shadow, place, u, v, 14) : [], place, (depth) => onSight(u, v, depth))
    else if (onPickSection && section) onPickSection(onCut(section, u, v), place)
  }
  /** 画面の (u, v) を通る視線の上の、奥行き depth の点（place の逆） */
  function onSight(u: number, v: number, depth: number): P3 {
    const [c, s] = [Math.cos(yaw), Math.sin(yaw)]
    const [x, y] = [(u - width / 2) / scale, (height / 2 - v) / scale]
    // place の [v·sin + z·cos, z·sin − v·cos] を解く
    const d = y * Math.sin(pitch) - depth * Math.cos(pitch)
    return [center[0] + half * (c * x + s * d), center[1] + half * (c * d - s * x), center[2] + half * (y * Math.cos(pitch) + depth * Math.sin(pitch))]
  }
  /** 断面の、押した所の点。面なら一番手前、線と点なら一番近い所 */
  function onCut(s: NonNullable<typeof section>, u: number, v: number): P3 | null {
    if (s.shape) {
      const [a, b] = raysHit(s.shape, place, u, v, 14).map((h) => h.point)
      return a && b && filled ? ([0, 1, 2].map((d) => (a[d] + b[d]) / 2) as unknown as P3) : (a ?? null)
    }
    let best: P3 | null = null
    let near = 14
    const see = (p: P3) => { const q = place(p); const d = Math.hypot(q[0] - u, q[1] - v); if (d < near) [best, near] = [p, d] }
    s.points.forEach(see)
    for (const [a, b] of s.segments) {
      const [p, q] = [place(a), place(b)]
      const [dx, dy] = [q[0] - p[0], q[1] - p[1]]
      const t = Math.min(1, Math.max(0, ((u - p[0]) * dx + (v - p[1]) * dy) / (dx * dx + dy * dy || 1)))
      see([0, 1, 2].map((d) => a[d] + (b[d] - a[d]) * t) as unknown as P3)
    }
    return best
  }
  const picks = $derived(!!onPick || !!onPickSection)
  function key(e: KeyboardEvent) {
    if (picks && (e.key === 'Enter' || e.key === ' ')) {
      e.preventDefault()
      const q = place(center)
      return press(q[0], q[1])
    }
    const d = ({ ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] } as Record<string, [number, number]>)[e.key]
    if (!d) return
    e.preventDefault()
    if (picks && e.shiftKey) {
      const from = mark ? place(mark) : (spot ?? place(center))
      // 印のある点から 8 画素ずつ。きりのよい点に寄って戻らないように、押した所のほうが近ければそこから
      const [u, v] = spot && Math.hypot(spot[0] - from[0], spot[1] - from[1]) < 8 ? spot : from
      return press(Math.min(width - 2, Math.max(2, u + 8 * d[0])), Math.min(height - 2, Math.max(2, v + 8 * d[1])))
    }
    onTurn(yaw + d[0] * 0.1, tilt(pitch + d[1] * 0.1))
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
  aria-label="{label}（ドラッグか矢印キーで回す{picks ? '。Enter で真ん中の点、Shift ＋ 矢印で点を選ぶ' : ''}）"
  {...{ 'aria-description': note || undefined, 'data-was': was || undefined }}
  onpointerdown={down}
  onpointermove={move}
  onpointerup={up}
  onpointercancel={() => (from = null)}
  onkeydown={key}
></canvas>

<style>
  canvas {
    display: block;
    box-sizing: border-box;
    background: var(--bg);
    border-radius: 4px;
    outline: 1px solid var(--border);
    outline-offset: -1px;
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
