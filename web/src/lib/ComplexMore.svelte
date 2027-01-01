<script lang="ts">
  // 複素数の行の「ほかの見せ方」の札（文書 44 の CN4e。中身は complexMore.ts）: ［写像］などの札の「ほか」を押すと、札がこれに替わる。
  //   - 偏角と大きさ: 等偏角線・等絶対値線（値の平面の、放射線と同心円の逆像）と、値の平面を並べる
  //   - 実部と虚部: Re f と Im f を、同じ向き・同じ縮尺で並べる
  //   - リーマン球: ∞ を足した平面を球で。左が z、右が値
  // どれも同じ大きさなので、替えても札の中の位置は動かない
  import { untrack } from 'svelte'
  import Pane from './ComplexMorePane.svelte'
  import { ABS_RATIOS, apart, ARG_COUNTS, argLines, atInfinity, blendAt, contour, fromSphere, gridPoint, refine, singularPoints, sphereDirections, toSphere, type ComplexMore, type MoreKind, type P3, type Segment, type Square, type Values } from './complexMore'
  import { complexText, niceUp, roundTo, traceCurve, type ComplexSource, type Point } from './complexRow'
  import { argColor, cellsOf, heightRange, hiddenColor, project } from './complexSurface'

  interface Props {
    index: number
    more: ComplexMore
    source: ComplexSource
    /** 見えている範囲 [x0, x1, y0, y1] */
    rect: readonly [number, number, number, number]
    probe?: Point
    width: number
    height: number
    values: Values
    onMore: (more: ComplexMore | undefined) => void
    onProbe: (p: Point) => void
  }
  let { index, more, source, rect, probe, width, height, values, onMore, onProbe }: Props = $props()

  const v = $derived(source.variable === 'zeta' ? 'ζ' : source.variable)
  const f = $derived(source.name ?? 'f')
  const KINDS: { kind: MoreKind; label: string; title: string }[] = [
    { kind: 'lines', label: '偏角と大きさ', title: '偏角が等しい線と、絶対値が等しい線' },
    { kind: 'pair', label: '実部と虚部', title: '実部と虚部を、同じ縮尺で並べる' },
    { kind: 'sphere', label: 'リーマン球', title: '∞ を足した平面を、球で見る' },
  ]
  const num = (t: number) => String(Number(t.toPrecision(3))).replace('-', '−')
  type Ink = { text: string; muted: string; back: string }
  type Ctx = CanvasRenderingContext2D

  // ---- 大きさ（ShadowCard と同じ考え） ----
  const narrow = $derived(width < 600 || height < 420)
  let opened = $state(false)
  const mini = $derived(narrow && !opened)
  const coarse = typeof matchMedia === 'function' && matchMedia('(pointer: coarse)').matches
  /** グラフの上のボタンの段（視点・再描画・設定）の高さ。指の画面は 44 px のボタン（touch.css） */
  const topBar = coarse ? 60 : 52
  const barH = coarse ? 44 : 28
  const cardW = $derived(mini ? Math.min(width - 16, 236) : Math.min(width - 16, 560))
  const inner = $derived(cardW - (mini ? 10 : 18))
  const side = $derived(mini ? (inner - 6) / 2 : Math.max(110, Math.min((inner - 8) / 2, height - 16 - topBar - 2 * (barH + 6) - 46, 270)))

  // ---- 値の格子（見えている範囲の真ん中の正方形） ----
  const square = $derived.by((): Square => ({
    center: [(rect[0] + rect[1]) / 2, (rect[2] + rect[3]) / 2],
    half: Math.min(rect[1] - rect[0], rect[3] - rect[2]) / 2,
  }))
  const N = $derived(more.kind === 'lines' ? 96 : 64)
  const got = $derived.by(() => (more.kind === 'sphere' ? null : values(Array.from({ length: (N + 1) ** 2 }, (_, k) => gridPoint(square, N, k)))))
  const valueAt = $derived(probe ? (values([probe])?.[0] ?? null) : null)

  // ---- 絵の部品 ----
  const css = (c: readonly number[], a = 1) => `rgb(${c.join(',')},${a})`
  function write(ctx: Ctx, text: string, x: number, y: number, ink: Ink, align: CanvasTextAlign = 'left', font = '11px system-ui') {
    ctx.font = font
    ctx.textAlign = align
    ctx.lineWidth = 3
    ctx.strokeStyle = ink.back
    ctx.fillStyle = ink.text
    ctx.strokeText(text, x, y)
    ctx.fillText(text, x, y)
  }
  /** 平面の枠: 両端の目盛りと名前 */
  function frame(ctx: Ctx, size: number, { center, half }: Square, name: string, ink: Ink) {
    write(ctx, num(center[0] - half), 4, size - 5, ink)
    write(ctx, num(center[0] + half), size - 4, size - 5, ink, 'right')
    if (!mini) write(ctx, `${num(center[1] + half)}i`, size - 4, 13, ink, 'right')
    write(ctx, name, 5, 15, ink, 'left', 'italic 13px serif')
  }
  function diamond(ctx: Ctx, x: number, y: number) {
    ctx.beginPath()
    for (const [a, b] of [[0, -7], [7, 0], [0, 7], [-7, 0]]) ctx.lineTo(x + a, y + b)
    ctx.closePath()
    ctx.fillStyle = '#fff'
    ctx.fill()
    ctx.strokeStyle = '#222'
    ctx.lineWidth = 2.5
    ctx.stroke()
  }
  const px = ({ center, half }: Square, p: Point, size: number): Point => [((p[0] - center[0]) / half + 1) * (size / 2), (1 - (p[1] - center[1]) / half) * (size / 2)]
  function strokeSegments(ctx: Ctx, segments: readonly Segment[], n: number, size: number, color: string, w: number) {
    ctx.beginPath()
    for (const [a, b, c, d] of segments) {
      ctx.moveTo((a / n) * size, (1 - b / n) * size)
      ctx.lineTo((c / n) * size, (1 - d / n) * size)
    }
    ctx.strokeStyle = color
    ctx.lineWidth = w
    ctx.stroke()
  }
  /** 小さな絵を、なめらかに引き伸ばして敷く */
  function spread(ctx: Ctx, img: ImageData, size: number) {
    const part = new OffscreenCanvas(img.width, img.height)
    part.getContext('2d')!.putImageData(img, 0, 0)
    ctx.imageSmoothingQuality = 'high'
    ctx.drawImage(part, 0, 0, size, size)
  }
  function fillCells(ctx: Ctx, n: number, size: number, color: (k: number) => readonly number[] | null) {
    const img = new ImageData(n, n)
    for (let j = 0; j < n; j++) for (let i = 0; i < n; i++) {
      const c = color(j * (n + 1) + i)
      if (c) img.data.set([c[0], c[1], c[2], 255], 4 * ((n - 1 - j) * n + i))
    }
    spread(ctx, img, size)
  }
  /** 線の色: 明るさの縞の無い、偏角だけの色（少し暗く） */
  const hue = (a: number) => argColor([1.98 * Math.cos(a), 1.98 * Math.sin(a)]).map((c) => Math.round(c * 0.8))
  const mean = (a: Point | null, b: Point | null): Point | null => (a && b ? [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2] : (a ?? b))

  // ---- 偏角と大きさ ----
  /** 引く偏角と、大きさの指数 k（|f| = 比^k） */
  const angles = $derived(Array.from({ length: more.arg }, (_, k) => (2 * Math.PI * k) / more.arg))
  const lines = $derived.by(() => {
    if (more.kind !== 'lines' || !got) return null
    const rays = angles.map((a) => argLines(got, N, a))
    const rings: { k: number; at: Segment[] }[] = []
    if (more.abs > 0) {
      const base = Math.log(more.abs)
      const size = got.map((w) => (w ? Math.log(Math.hypot(...w)) / base : NaN))
      const ok = size.filter(Number.isFinite).sort((a, b) => a - b)
      // 零点・極のすぐそばの、つぶれて見えない輪は引かない
      const lo = Math.max(-40, Math.ceil(ok[Math.floor(ok.length * 0.0005)] ?? 0))
      const hi = Math.min(40, Math.floor(ok[Math.ceil((ok.length - 1) * 0.9995)] ?? 0))
      for (let k = lo; k <= hi; k++) rings.push({ k, at: contour(N, (m) => size[m], k, (a, b) => apart(got[a], got[b])) })
    }
    const cell = (2 * square.half) / N
    const marks = singularPoints(got, N).slice(0, 60).map((s) => ({ ...s, at: refine(values, gridPoint(square, N, s.k), s, cell) }))
    return { rays, rings, marks }
  })
  /** 値の平面の枠: 値の多くが入る大きさ */
  const image = $derived.by((): Square => {
    const size = (got ?? []).flatMap((w) => (w ? [Math.hypot(...w)] : [])).sort((a, b) => a - b)
    return { center: [0, 0], half: niceUp(size[Math.floor(size.length * 0.75)] ?? 1) }
  })
  function paintLines(ctx: Ctx, size: number, ink: Ink) {
    if (!got || !lines) return write(ctx, '値を待っています', size / 2, size / 2, ink, 'center')
    ctx.globalAlpha = 0.3
    fillCells(ctx, N, size, (k) => { const w = mean(got[k], got[k + N + 2]); return w && argColor(w) })
    ctx.globalAlpha = 1
    for (const r of lines.rings) strokeSegments(ctx, r.at, N, size, ink.text, r.k === 0 ? 2.4 : 0.8)
    lines.rays.forEach((r, k) => strokeSegments(ctx, r, N, size, css(hue(angles[k])), 1.8))
    for (const m of lines.marks) {
      const [x, y] = px(square, m.at, size)
      ctx.beginPath()
      if (m.zero) ctx.arc(x, y, 4, 0, 2 * Math.PI)
      else for (const s of [1, -1]) { ctx.moveTo(x - 4.5, y - 4.5 * s); ctx.lineTo(x + 4.5, y + 4.5 * s) }
      ctx.lineWidth = 5
      ctx.strokeStyle = ink.back
      ctx.stroke()
      if (m.zero) { ctx.fillStyle = ink.back; ctx.fill() }
      ctx.lineWidth = 2
      ctx.strokeStyle = ink.text
      ctx.stroke()
      if (m.order > 1 && !mini) write(ctx, String(m.order), x + 7, y - 4, ink)
    }
    frame(ctx, size, square, `${v} 平面`, ink)
    if (probe) diamond(ctx, ...px(square, probe, size))
  }
  function paintPolar(ctx: Ctx, size: number, ink: Ink) {
    if (!got) return
    const n = 60
    ctx.globalAlpha = 0.3
    fillCells(ctx, n, size, (k) => argColor(gridPoint({ center: [image.half / n, image.half / n], half: image.half }, n, k)))
    ctx.globalAlpha = 1
    const o = size / 2
    if (more.abs > 0) {
      const base = Math.log(more.abs)
      const [lo, hi] = [Math.ceil(Math.log((image.half * 5) / size) / base), Math.floor(Math.log(image.half * Math.SQRT2) / base)]
      for (let k = lo; k <= hi; k++) {
        ctx.beginPath()
        ctx.arc(o, o, (more.abs ** k / image.half) * o, 0, 2 * Math.PI)
        ctx.lineWidth = k === 0 ? 2.4 : 0.8
        ctx.strokeStyle = ink.text
        ctx.stroke()
      }
    }
    for (const a of angles) {
      ctx.beginPath()
      ctx.moveTo(o, o)
      ctx.lineTo(o + size * Math.cos(a), o - size * Math.sin(a))
      ctx.lineWidth = 1.8
      ctx.strokeStyle = css(hue(a))
      ctx.stroke()
    }
    frame(ctx, size, image, `${f}(${v}) 平面`, ink)
    if (valueAt) {
      const [x, y] = px(image, valueAt, size)
      if (x > 0 && y > 0 && x < size && y < size) diamond(ctx, x, y)
    }
  }

  // ---- 実部と虚部 ----
  let yaw = $state(0.7)
  let pitch = $state(0.6)
  const pair = $derived.by(() => {
    if (more.kind !== 'pair' || !got) return null
    const both = got.flatMap((w) => (w ? [w[0], w[1]] : []))
    const [lo, hi] = heightRange(both, 're')
    // 0 を真ん中に、きりのよい高さまで
    const top = niceUp(Math.max(-lo, hi))
    const typical = got.flatMap((w) => (w ? [Math.hypot(...w)] : [])).sort((a, b) => a - b)[Math.floor(both.length * 0.45)] ?? 1
    return { top, cells: cellsOf(got, N, 're', typical), step: top / 5 }
  })
  function paintPart(ctx: Ctx, size: number, ink: Ink, part: 0 | 1) {
    if (!got || !pair) return write(ctx, '値を待っています', size / 2, size / 2, ink, 'center')
    const { top, cells, step } = pair
    const name = part === 0 ? `Re ${f}` : `Im ${f}`
    if (more.flat) {
      fillCells(ctx, N, size, (k) => { const w = mean(got[k], got[k + N + 2]); return w && hiddenColor(w[part] / top) })
      // 自分の等高線（0 は太く）と、相手の等高線（薄く）
      const cut = (a: number, b: number) => apart(got[a], got[b]) && Math.hypot(got[a]![0] - got[b]![0], got[a]![1] - got[b]![1]) > 0.3 * top
      for (const [p, alpha] of [[1 - part, 0.25], [part, 0.9]] as const) {
        ctx.globalAlpha = alpha
        for (let k = -8; k <= 8; k++) strokeSegments(ctx, contour(N, (m) => got[m]?.[p] ?? NaN, k * step, cut), N, size, ink.text, k === 0 && p === part ? 2.4 : 0.8)
      }
      ctx.globalAlpha = 1
      frame(ctx, size, square, name, ink)
      if (probe) diamond(ctx, ...px(square, probe, size))
      return
    }
    const scale = size / 2.2
    const at = (p: P3) => { const [x, y, d] = project(p, yaw, pitch); return [size / 2 + scale * x, size / 2 - scale * y, d] as const }
    const clamp = (h: number) => Math.min(1, Math.max(-1, h / top))
    const place = (z: Point, h: number): P3 => [(z[0] - square.center[0]) / square.half, (z[1] - square.center[1]) / square.half, h]
    const flat = got.map((w, k) => (w ? at(place(gridPoint(square, N, k), clamp(w[part]))) : null))
    const outline = (h: number, alpha: number) => {
      ctx.globalAlpha = alpha
      ctx.beginPath()
      for (const [a, b] of [[-1, -1], [1, -1], [1, 1], [-1, 1], [-1, -1]]) { const q = at([a, b, h]); ctx.lineTo(q[0], q[1]) }
      ctx.strokeStyle = ink.text
      ctx.lineWidth = 1
      ctx.stroke()
      ctx.globalAlpha = 1
    }
    outline(-1, 0.45)
    const order = cells.map((c) => ({ c, d: flat[c.at[0]]![2] + flat[c.at[2]]![2] })).sort((a, b) => a.d - b.d)
    ctx.lineWidth = 0.7
    for (const { c } of order) {
      ctx.beginPath()
      for (const k of c.at) ctx.lineTo(flat[k]![0], flat[k]![1])
      ctx.closePath()
      ctx.fillStyle = ctx.strokeStyle = css(hiddenColor(c.value[part] / top))
      ctx.fill()
      ctx.stroke()
    }
    // 高さ 0 の枠
    outline(0, 0.25)
    const front = (a: P3, b: P3) => (at(a)[2] >= at(b)[2] ? 1.16 : -1.16)
    const mark = (p: P3, text: string) => { const q = at(p); write(ctx, text, Math.min(size - 18, Math.max(18, q[0])), Math.min(size - 4, q[1] + 6), ink, 'center') }
    mark([0, front([0, 1, -1], [0, -1, -1]), -1], `Re ${v}`)
    mark([front([1, 0, -1], [-1, 0, -1]), 0, -1], `Im ${v}`)
    write(ctx, name, 5, 15, ink, 'left', 'italic 13px serif')
    if (probe && valueAt) {
      const p = place(probe, clamp(valueAt[part]))
      if (Math.abs(p[0]) <= 1 && Math.abs(p[1]) <= 1) diamond(ctx, at(p)[0], at(p)[1])
    }
  }

  // ---- リーマン球 ----
  const directions = sphereDirections()
  const onSphere = $derived.by(() => (more.kind === 'sphere' ? (values(directions)?.map((w) => w && toSphere(w)) ?? null) : null))
  /** 値の無い点がほとんど無ければ、∞ での値も見積もる */
  const infinity = $derived(more.kind === 'sphere' ? atInfinity(values) : null)
  /** 実軸・虚軸・単位円（s ∈ [0, 1] ↦ 球の点）と、その像 */
  const CURVES: { label: string; color: string; at: (s: number) => P3 }[] = [
    { label: '実軸', color: '#c2281f', at: (s) => [Math.sin(2 * Math.PI * s), 0, -Math.cos(2 * Math.PI * s)] },
    { label: '虚軸', color: '#1d5fae', at: (s) => [0, Math.sin(2 * Math.PI * s), -Math.cos(2 * Math.PI * s)] },
    { label: '単位円', color: '#1d7a2f', at: (s) => [Math.cos(2 * Math.PI * s), Math.sin(2 * Math.PI * s), 0] },
  ]
  const shares = Array.from({ length: 121 }, (_, k) => k / 120)
  const images = $derived.by(() =>
    more.kind !== 'sphere' ? [] : CURVES.map((c) =>
      // ∞ をちょうど通る点は、値を聞けない（そこだけ線が切れないように、少しずらす）
      traceCurve((ss) => values(ss.map((s) => fromSphere(c.at(Math.abs(s - 0.5) < 1e-6 ? 0.5 + 1e-6 : s))))?.map((w) => w && toSphere(w)) ?? null, { center: [0, 0], half: [1, 1] }, 240)?.parts.map((p) => p.map((q) => q.at as P3)) ?? []))
  let lon = $state(-0.9)
  let lat = $state(0.35)
  /** 球の点 → 画面（右・上・手前） */
  const face = $derived.by(() => {
    const [c, s, ct, st] = [Math.cos(lon), Math.sin(lon), Math.cos(lat), Math.sin(lat)]
    // 手前の向き: 経度 lon・緯度 lat
    const rows: [P3, P3, P3] = [[-s, c, 0], [-st * c, -st * s, ct], [ct * c, ct * s, st]]
    return {
      to: (p: P3): P3 => rows.map((r) => r[0] * p[0] + r[1] * p[1] + r[2] * p[2]) as P3,
      back: (q: P3): P3 => [0, 1, 2].map((d) => rows[0][d] * q[0] + rows[1][d] * q[1] + rows[2][d] * q[2]) as P3,
    }
  })
  const RADIUS = 0.86
  function paintSphere(ctx: Ctx, size: number, ink: Ink, input: boolean) {
    if (!onSphere) return write(ctx, '値を待っています', size / 2, size / 2, ink, 'center')
    const o = size / 2
    const r = o * RADIUS
    // 色: 1 点ずつ、球の点の値の偏角（値の球は、その点そのもの）
    const n = Math.round(Math.min(size * 1.25, 260))
    const img = new ImageData(n, n)
    for (let j = 0; j < n; j++) for (let i = 0; i < n; i++) {
      const [x, y] = [((2 * (i + 0.5)) / n - 1) / RADIUS, (1 - (2 * (j + 0.5)) / n) / RADIUS]
      const d = x * x + y * y
      if (d >= 1) continue
      const p = face.back([x, y, Math.sqrt(1 - d)])
      const w = input ? blendAt(onSphere, p) : p
      const c = w ? argColor(w[2] > 1 - 1e-12 ? [1e6, 0] : fromSphere(w)) : [150, 150, 150]
      const k = 4 * (j * n + i)
      // 線と文字が読めるように薄くし、端を少し暗くして丸く見せる
      const shade = 0.82 + 0.18 * Math.sqrt(1 - d)
      for (let m = 0; m < 3; m++) img.data[k + m] = (255 - (255 - c[m]) * 0.62) * shade
      img.data[k + 3] = 255 * Math.min(1, ((1 - Math.sqrt(d)) * n * RADIUS) / 2)
    }
    spread(ctx, img, size)
    // 線: 手前だけ
    CURVES.forEach((c, k) => {
      const parts = input ? [shares.map(c.at)] : images[k]
      for (const [color, w] of [['rgb(255,255,255,0.75)', 4.5], [c.color, 2]] as const) {
        ctx.beginPath()
        for (const line of parts) {
          let pen = false
          for (const p of line) {
            const q = face.to(p)
            if (q[2] > 0) { if (pen) ctx.lineTo(o + r * q[0], o - r * q[1]); else ctx.moveTo(o + r * q[0], o - r * q[1]) }
            pen = q[2] > 0
          }
        }
        ctx.lineWidth = w
        ctx.lineJoin = 'round'
        ctx.strokeStyle = color
        ctx.stroke()
      }
    })
    const spots: [P3, string][] = [[[0, 0, -1], '0'], [[0, 0, 1], '∞'], [[1, 0, 0], '1'], [[-1, 0, 0], '−1'], [[0, 1, 0], 'i'], [[0, -1, 0], '−i']]
    for (const [p, text] of spots) {
      const q = face.to(p)
      if (q[2] < 0.02) continue
      ctx.beginPath()
      ctx.arc(o + r * q[0], o - r * q[1], 2.6, 0, 2 * Math.PI)
      ctx.fillStyle = '#111'
      ctx.fill()
      write(ctx, text, o + r * q[0] + 5, o - r * q[1] - 5, { ...ink, text: '#111', back: '#fff' }, 'left', '600 13px system-ui')
    }
    write(ctx, input ? v : `${f}(${v})`, 5, 15, ink, 'left', 'italic 13px serif')
    const at = input ? probe : valueAt
    if (at) {
      const q = face.to(toSphere(at))
      // 裏側にあるときは、薄く
      ctx.globalAlpha = q[2] > 0 ? 1 : 0.35
      diamond(ctx, o + r * q[0], o - r * q[1])
      ctx.globalAlpha = 1
    }
  }

  // ---- 操作 ----
  let turning = $state(false)
  const turnable = $derived(more.kind === 'sphere' || (more.kind === 'pair' && !more.flat))
  $effect(() => {
    void more.kind
    void more.flat
    untrack(() => (turning = false))
  })
  $effect(() => {
    if (!turning) return
    let last = performance.now()
    let id = requestAnimationFrame(function step(now: number) {
      const dt = Math.min(0.1, (now - last) / 1000)
      last = now
      untrack(() => {
        if (more.kind === 'sphere') lon = (lon - dt * 0.6) % (2 * Math.PI)
        else yaw = (yaw + dt * 0.7) % (2 * Math.PI)
      })
      id = requestAnimationFrame(step)
    })
    return () => cancelAnimationFrame(id)
  })
  const clampLat = (t: number, lo: number) => Math.min(Math.PI / 2, Math.max(lo, t))
  function turn(dx: number, dy: number) {
    turning = false
    if (more.kind === 'sphere') {
      lon -= dx * 2.6
      lat = clampLat(lat + dy * 2.6, -Math.PI / 2)
    } else {
      yaw += dx * 2.8
      pitch = clampLat(pitch + dy * 2.4, 0)
    }
  }
  const put = (p: Point) => onProbe([roundTo(p[0], 2 * square.half), roundTo(p[1], 2 * square.half)])
  const aimPlane = (x: number, y: number) => put([square.center[0] + square.half * x, square.center[1] + square.half * y])
  function stepPlane(dx: number, dy: number, fine: boolean) {
    const z = probe ?? square.center
    const s = square.half / (fine ? 200 : 20)
    put([z[0] + dx * s, z[1] + dy * s])
  }
  function aimSphere(x: number, y: number) {
    const [a, b] = [x / RADIUS, y / RADIUS]
    const d = a * a + b * b
    if (d >= 1) return
    const z = fromSphere(face.back([a, b, Math.sqrt(1 - d)]))
    // ∞ のすぐそばは、点を置けない
    if (Math.hypot(...z) < 1e4) onProbe(z.map((t) => roundTo(t, Math.max(1, Math.hypot(...z)))) as Point)
  }

  // ---- 文 ----
  const list = (zero: boolean) => (lines?.marks ?? []).filter((m) => m.zero === zero).map((m) => `${complexText(m.at.map((t) => roundTo(t, square.half / 50)) as Point)}${m.order > 1 ? `（${m.order} 位）` : ''}`).join(', ')
  const note = $derived.by(() => {
    if (more.kind === 'lines') {
      if (!lines) return ''
      return `○ 零点: ${list(true) || '見えている所に無し'}　× 極: ${list(false) || '見えている所に無し'}`
    }
    if (more.kind === 'pair') return pair ? (more.flat ? `線は ${num(pair.step)} ごと（太い線が 0、薄い線はもう片方）` : `高さはどちらも −${num(pair.top)} 〜 ${num(pair.top)}（青が負、橙が正）`) : ''
    return `${v} → ∞ のとき ${f}(${v}) ${infinity === 'infinity' ? '→ ∞' : infinity ? `→ ${complexText(infinity.map((t) => +t.toPrecision(3)) as Point)}` : 'の像は、1 つに決まりません'}`
  })
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="complex-more" class:mini style:width="{cardW}px" style:max-height="{height - 16 - topBar}px" style:--bar="{barH}px" role="group" aria-label="式 {index} のほかの見せ方"
  onpointerdown={(e) => e.stopPropagation()}>
  {#if narrow}
    <button type="button" class="size" aria-label={opened ? '小さくする' : '大きくする'} title={opened ? '小さくする' : '大きくする'} onclick={() => (opened = !opened)}>{opened ? '⤡' : '⤢'}</button>
  {/if}
  {#if !mini}
    <div class="bar" class:room={narrow}>
      {#if !narrow}<span class="which">式 {index}</span>{/if}
      {#each KINDS as k (k.kind)}
        <button type="button" aria-pressed={more.kind === k.kind} title={k.title} onclick={() => onMore({ ...more, kind: k.kind })}>{k.label}</button>
      {/each}
      <button type="button" class="close" aria-label="もとの札に戻る" title="もとの札に戻る" onclick={() => onMore(undefined)}>×</button>
    </div>
  {/if}
  <!-- 低い画面（キーボードを開いたスマホ）では、ここだけ縦に送る -->
  <div class="body">
    <div class="panes">
      {#if more.kind === 'lines'}
        <Pane size={side} aim label="{v} の平面の、等偏角線と等絶対値線（矢印キーで点を動かす）" paint={paintLines} onAim={aimPlane} onStep={stepPlane} />
        <Pane size={side} label="{f}({v}) の平面の、放射線と同心円" paint={paintPolar} />
      {:else if more.kind === 'pair'}
        {#each [0, 1] as const as k (k)}
          <Pane size={side} aim={!!more.flat} label="{k === 0 ? '実部' : '虚部'}の図（{more.flat ? '矢印キーで点を動かす' : 'ドラッグか矢印キーで回す'}）" paint={(c, s, ink) => paintPart(c, s, ink, k)} onTurn={turn} onAim={more.flat ? aimPlane : undefined} onStep={stepPlane} />
        {/each}
      {:else}
        <Pane size={side} label="{v} の球（ドラッグか矢印キーで回す・押すと点を置く）" paint={(c, s, ink) => paintSphere(c, s, ink, true)} onTurn={turn} onAim={aimSphere} />
        <Pane size={side} label="{f}({v}) の球（ドラッグか矢印キーで回す）" paint={(c, s, ink) => paintSphere(c, s, ink, false)} onTurn={turn} />
      {/if}
    </div>
    {#if !mini}
      <div class="bar">
        {#if more.kind === 'lines'}
          <select aria-label="等偏角線" value={more.arg} onchange={(e) => onMore({ ...more, arg: Number(e.currentTarget.value) })}>
            {#each ARG_COUNTS as n (n)}<option value={n}>偏角の線: {n ? `${360 / n}° ごと` : 'なし'}</option>{/each}
          </select>
          <select aria-label="等絶対値線" value={more.abs} onchange={(e) => onMore({ ...more, abs: Number(e.currentTarget.value) })}>
            {#each ABS_RATIOS as r (r)}<option value={r}>大きさの線: {r ? `${r} 倍ごと` : 'なし'}</option>{/each}
          </select>
          {#if !narrow}<span class="note">太い線が |{f}| = 1</span>{/if}
        {:else if more.kind === 'pair'}
          <button type="button" class="play" disabled={!turnable} aria-label={turning ? '止める' : '回す'} title={turning ? '止める' : '回す'} onclick={() => (turning = !turning)}>{turning ? '❚❚' : '▶'}</button>
          <button type="button" aria-pressed={!more.flat} onclick={() => onMore({ ...more, flat: undefined })}>立体</button>
          <button type="button" aria-pressed={!!more.flat} onclick={() => onMore({ ...more, flat: true })}>等高線</button>
        {:else}
          <button type="button" class="play" aria-label={turning ? '止める' : '回す'} title={turning ? '止める' : '回す'} onclick={() => (turning = !turning)}>{turning ? '❚❚' : '▶'}</button>
          {#each CURVES as c (c.label)}<span class="key"><i style:background={c.color}></i>{c.label}</span>{/each}
          {#if !narrow}<span class="note">右は、その像</span>{/if}
        {/if}
      </div>
      <p class="note line" title={note}>{note}</p>
    {/if}
  </div>
</div>

<style>
  .complex-more {
    position: relative;
    z-index: 3;
    display: flex;
    flex-direction: column;
    box-sizing: border-box;
    padding: 0 8px 4px;
    border: 1px solid var(--border-strong);
    border-radius: 8px;
    background: var(--panel);
    color: var(--text);
    box-shadow: 0 2px 10px rgb(0 0 0 / 0.16);
  }
  .complex-more.mini {
    padding: 4px;
  }
  .body {
    min-height: 0;
    overflow-y: auto;
    scrollbar-width: thin;
  }
  .bar {
    display: flex;
    flex: none;
    align-items: center;
    gap: 4px;
    height: var(--bar);
    margin-top: 6px;
    font-size: 13px;
  }
  .bar.room {
    padding-right: 40px;
  }
  .which {
    flex: none;
    padding-right: 4px;
    font-size: 12px;
    color: var(--muted);
  }
  button {
    height: 100%;
    padding: 0 9px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--panel);
    color: var(--text);
    font-size: 13px;
    white-space: nowrap;
    cursor: pointer;
  }
  .room button {
    padding: 0 6px;
  }
  button:hover:not(:disabled) {
    background: var(--hover);
  }
  button:disabled {
    opacity: 0.5;
  }
  button[aria-pressed='true'] {
    border-color: var(--accent, #2d70b3);
    background: var(--accent, #2d70b3);
    color: #fff;
  }
  button.play {
    flex: none;
    width: 44px;
    padding: 0;
  }
  button.close {
    min-width: 36px;
    margin-left: auto;
    padding: 0;
    border-color: transparent;
    font-size: 18px;
  }
  select {
    min-width: 0;
    height: 100%;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--panel);
    color: var(--text);
    font-size: 13px;
  }
  .panes {
    display: flex;
    justify-content: space-between;
    gap: 6px;
    margin-top: 6px;
  }
  .mini .panes {
    margin-top: 0;
  }
  .note {
    font-size: 12px;
    color: var(--muted);
    white-space: nowrap;
  }
  .line {
    height: 20px;
    margin: 4px 0 0;
    overflow-x: auto;
    scrollbar-width: none;
    line-height: 20px;
  }
  .key {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 0 4px;
    font-size: 12px;
    white-space: nowrap;
  }
  .key i {
    width: 18px;
    height: 3px;
    border-radius: 2px;
  }
  .size {
    position: absolute;
    z-index: 1;
    top: 0;
    right: 0;
    width: 44px;
    height: 44px;
    padding: 0;
    border: 0;
    background: none;
    font-size: 20px;
    text-shadow: 0 0 3px var(--bg), 0 0 3px var(--bg);
  }
</style>
