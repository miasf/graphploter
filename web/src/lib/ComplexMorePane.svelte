<script lang="ts">
  // 「ほかの見せ方」（ComplexMore.svelte）の図 1 枚: キャンバスと、つかむ・押す・矢印キー。絵は paint が描く
  interface Props {
    size: number
    label: string
    /** ドラッグで点を動かす図（false なら、回す図） */
    aim?: boolean
    paint: (ctx: CanvasRenderingContext2D, size: number, ink: { text: string; muted: string; back: string }) => void
    /** 動かした量（図の幅を 1 とした） */
    onTurn?: (dx: number, dy: number) => void
    /** 押した所・動かしている所（左下が (−1, −1)、右上が (1, 1)） */
    onAim?: (x: number, y: number) => void
    /** 矢印キー（回す図は onTurn に渡す） */
    onStep?: (dx: number, dy: number, fine: boolean) => void
  }
  let { size, label, aim = false, paint, onTurn, onAim, onStep }: Props = $props()

  let canvas: HTMLCanvasElement
  const dpr = typeof devicePixelRatio === 'number' ? Math.min(2, devicePixelRatio) : 1
  $effect(() => {
    const ctx = canvas.getContext('2d')
    if (!ctx) return
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0)
    ctx.clearRect(0, 0, size, size)
    const style = getComputedStyle(canvas)
    paint(ctx, size, { text: style.color, muted: style.borderTopColor, back: style.backgroundColor })
  })

  let from: { x: number; y: number; far: boolean } | null = null
  const spot = (e: PointerEvent): [number, number] => {
    const b = canvas.getBoundingClientRect()
    const c = (t: number) => Math.min(1, Math.max(-1, t))
    return [c((2 * (e.clientX - b.left)) / b.width - 1), c(1 - (2 * (e.clientY - b.top)) / b.height)]
  }
  function down(e: PointerEvent) {
    if (e.button !== 0 || !e.isPrimary) return
    e.preventDefault()
    canvas.setPointerCapture(e.pointerId)
    from = { x: e.clientX, y: e.clientY, far: false }
    if (aim) onAim?.(...spot(e))
  }
  function move(e: PointerEvent) {
    if (!from) return
    if (aim) return onAim?.(...spot(e))
    const [dx, dy] = [e.clientX - from.x, e.clientY - from.y]
    if (!from.far && Math.hypot(dx, dy) < 5) return
    from = { x: e.clientX, y: e.clientY, far: true }
    onTurn?.(dx / size, dy / size)
  }
  function up(e: PointerEvent) {
    // 回す図は、動かさずに離したら点を置く
    if (from && !from.far && !aim) onAim?.(...spot(e))
    from = null
  }
  function key(e: KeyboardEvent) {
    const d = ({ ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] } as Record<string, [number, number]>)[e.key]
    if (!d) return
    e.preventDefault()
    if (aim) onStep?.(d[0], d[1], e.shiftKey)
    else onTurn?.(d[0] * 0.04, -d[1] * 0.04)
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions, a11y_no_noninteractive_tabindex -->
<canvas
  bind:this={canvas}
  class:aim
  width={Math.round(size * dpr)}
  height={Math.round(size * dpr)}
  style:width="{size}px"
  style:height="{size}px"
  tabindex="0"
  aria-label={label}
  onpointerdown={down}
  onpointermove={move}
  onpointerup={up}
  onpointercancel={() => (from = null)}
  onkeydown={key}
></canvas>

<style>
  canvas {
    box-sizing: border-box;
    display: block;
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: 6px;
    color: var(--text);
    cursor: grab;
    touch-action: none;
  }
  canvas.aim {
    cursor: crosshair;
  }
  canvas:focus-visible {
    outline: 2px solid var(--accent, #2d70b3);
  }
</style>
