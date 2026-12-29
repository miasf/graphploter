<script lang="ts">
  // 射影と断面の札の［2 座標ずつ］の図 1 枚（文書 44 の CN12）: 図形を 2 つの座標の平面につぶして、同じ縮尺で描く。
  // 点を押すと、一番近い頂点を選ぶ（ほかの図でも同じ頂点が光る）
  interface Props {
    size: number
    names: readonly [string, string]
    center: readonly [number, number]
    half: number
    /** 頂点ごとの、横・縦の値（まだなら null） */
    points: Float32Array | null
    triangles: Uint32Array
    /** 頂点を順につなぐ線か（どちらも無ければ点だけ） */
    curve: boolean
    dots: boolean
    mark: readonly [number, number] | null
    note?: string
    label: string
    onPick?: (vertex: number) => void
  }
  let { size, names, center, half, points, triangles, curve, dots, mark, note = '', label, onPick }: Props = $props()
  let canvas: HTMLCanvasElement
  const dpr = typeof devicePixelRatio === 'number' ? Math.min(2, devicePixelRatio) : 1
  const scale = $derived(size / 2 / 1.25 / half)
  const X = (v: number) => size / 2 + (v - center[0]) * scale
  const Y = (v: number) => size / 2 - (v - center[1]) * scale

  $effect(() => {
    const ctx = canvas.getContext('2d')
    if (!ctx) return
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0)
    ctx.clearRect(0, 0, size, size)
    const style = getComputedStyle(canvas)
    // 軸（0 が枠の外なら、端に寄せない）
    ctx.globalAlpha = 0.35
    ctx.strokeStyle = style.color
    ctx.lineWidth = 1
    ctx.beginPath()
    ctx.moveTo(0, Y(0)); ctx.lineTo(size, Y(0)); ctx.moveTo(X(0), 0); ctx.lineTo(X(0), size)
    ctx.stroke()
    ctx.globalAlpha = 1
    if (points) {
      const n = points.length / 2
      const at = (k: number) => [X(points[2 * k]), Y(points[2 * k + 1])] as const
      ctx.lineJoin = ctx.lineCap = 'round'
      if (triangles.length > 0) {
        ctx.fillStyle = ctx.strokeStyle = '#8fb0d6'
        ctx.lineWidth = 0.8
        for (let k = 0; k + 2 < triangles.length; k += 3) {
          const [a, b, c] = [at(triangles[k]), at(triangles[k + 1]), at(triangles[k + 2])]
          if (!Number.isFinite(a[0] + a[1] + b[0] + b[1] + c[0] + c[1])) continue
          ctx.beginPath()
          ctx.moveTo(...a); ctx.lineTo(...b); ctx.lineTo(...c); ctx.closePath()
          ctx.fill()
          ctx.stroke()
        }
      } else if (curve && !dots) {
        ctx.strokeStyle = '#2d70b3'
        ctx.lineWidth = 2
        ctx.beginPath()
        let pen = false
        for (let k = 0; k < n; k++) {
          const p = at(k)
          const ok = Number.isFinite(p[0] + p[1])
          if (ok) { if (pen) ctx.lineTo(...p); else ctx.moveTo(...p) }
          pen = ok
        }
        ctx.stroke()
      } else {
        ctx.fillStyle = '#2d70b3'
        for (let k = 0; k < n; k++) { ctx.beginPath(); ctx.arc(...at(k), 3.5, 0, 2 * Math.PI); ctx.fill() }
      }
    }
    ctx.lineWidth = 3
    ctx.strokeStyle = style.backgroundColor
    ctx.fillStyle = style.color
    const write = (t: string, x: number, y: number, align: CanvasTextAlign, font: string) => {
      ctx.font = font
      ctx.textAlign = align
      ctx.strokeText(t, x, y)
      ctx.fillText(t, x, y)
    }
    write(names[0], size - 4, Math.min(size - 4, Math.max(26, Y(0) - 4)), 'right', 'italic 13px serif')
    write(names[1], Math.min(size - 18, Math.max(4, X(0) + 4)), 13, 'left', 'italic 13px serif')
    if (note) write(note, size / 2, size - 6, 'center', '12px system-ui')
    if (mark) {
      ctx.beginPath()
      ctx.arc(X(mark[0]), Y(mark[1]), 5, 0, 2 * Math.PI)
      ctx.fillStyle = '#e8710a'
      ctx.fill()
      ctx.strokeStyle = '#fff'
      ctx.lineWidth = 2
      ctx.stroke()
    }
  })

  let held = false
  function pick(e: PointerEvent, near: number) {
    if (!points || !onPick) return
    const b = canvas.getBoundingClientRect()
    const [x, y] = [((e.clientX - b.left) / b.width) * size, ((e.clientY - b.top) / b.height) * size]
    let [best, least] = [-1, near]
    for (let k = 0; k < points.length / 2; k++) {
      const d = Math.hypot(X(points[2 * k]) - x, Y(points[2 * k + 1]) - y)
      if (d < least) [best, least] = [k, d]
    }
    if (best >= 0) onPick(best)
  }
  function down(e: PointerEvent) {
    if (e.button !== 0 || !e.isPrimary) return
    e.preventDefault()
    canvas.setPointerCapture(e.pointerId)
    held = true
    pick(e, 24)
  }
</script>

<canvas
  bind:this={canvas}
  class:still={!onPick}
  width={Math.round(size * dpr)}
  height={Math.round(size * dpr)}
  style:width="{size}px"
  style:height="{size}px"
  aria-label={label}
  onpointerdown={down}
  onpointermove={(e) => held && pick(e, Infinity)}
  onpointerup={() => (held = false)}
  onpointercancel={() => (held = false)}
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
    cursor: crosshair;
    touch-action: none;
  }
  canvas.still {
    cursor: default;
  }
</style>
