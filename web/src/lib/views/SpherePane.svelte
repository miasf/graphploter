<script lang="ts">
  // 法線の写す先の小窓（文書 30 の DF6）: 曲面の行の絵に入っている単位球の線・点・三角形を、本体と同じ向きから見て描く。
  // 本体の視点を回すと一緒に回る（動いたコマだけ描き直す）。座標は元の座標のまま（面の点と、同じ向きの法線が、同じ向きに見える）
  import { onDestroy } from 'svelte'
  import type { Viewer } from '../Viewer'
  import type { PlotItem } from '../types'
  import { paintSphere, type Look, type Pen } from './sphere'
  import { rgbOf } from './sceneColors'

  let {
    item,
    main,
    dark,
    box,
    onClose,
  }: {
    item: PlotItem
    main: Viewer
    dark: boolean
    box: { size: number; left?: number; right?: number; bottom: number }
    onClose: () => void
  } = $props()

  let canvas = $state<HTMLCanvasElement | null>(null)
  let seen = ''

  function draw(look: Look) {
    const g = canvas?.getContext('2d')
    if (!g || !canvas || !item.scene?.surface) return
    const dpr = Math.max(1, window.devicePixelRatio || 1)
    const px = Math.round(box.size * dpr)
    if (canvas.width !== px) canvas.width = canvas.height = px
    // 上の札と重ならないように、球は少し下へ
    const r = box.size / 2 - 14
    g.setTransform(dpr, 0, 0, dpr, 0, 0)
    g.clearRect(0, 0, box.size, box.size)
    g.translate(box.size / 2, box.size / 2 + 8)
    const ink = dark ? '#e8e8e8' : '#222222'
    const shade = g.createRadialGradient(-0.35 * r, -0.35 * r, 0.1 * r, 0, 0, r)
    shade.addColorStop(0, dark ? '#3c4046' : '#ffffff')
    shade.addColorStop(1, dark ? '#24272b' : '#dfe3e8')
    g.beginPath()
    g.arc(0, 0, r, 0, 2 * Math.PI)
    g.fillStyle = shade
    g.fill()
    g.strokeStyle = dark ? '#6b7178' : '#a4abb3'
    g.lineWidth = 1
    g.stroke()
    const path = (p: readonly number[]) => {
      g.beginPath()
      for (let k = 0; k < p.length; k += 2) g.lineTo(r * p[k], -r * p[k + 1])
    }
    const pen: Pen = {
      fill: (p, color, front) => {
        path(p)
        g.closePath()
        g.globalAlpha = front ? 0.75 : 0.25
        g.fillStyle = color
        g.fill()
      },
      line: (p, color, front, width) => {
        path(p)
        g.globalAlpha = front ? 1 : 0.3
        g.strokeStyle = color
        g.lineWidth = width
        g.stroke()
      },
      dot: (x, y, color, front, size, label) => {
        g.globalAlpha = front ? 1 : 0.35
        g.beginPath()
        g.arc(r * x, -r * y, size, 0, 2 * Math.PI)
        g.fillStyle = color
        g.fill()
        if (!label) return
        g.fillStyle = ink
        g.font = '11px sans-serif'
        g.fillText(label, r * x + 4, -r * y - 4)
      },
    }
    paintSphere(item.scene, look, rgbOf(item.color), rgbOf(dark ? '#24272b' : '#ffffff'), pen)
    // 座標の軸の向き
    g.font = 'italic 11px serif'
    g.fillStyle = ink
    ;['x', 'y', 'z'].forEach((name, k) => {
      const [x, y, z] = [look.right[k], look.up[k], look.back[k]]
      g.globalAlpha = z >= -0.05 ? 0.9 : 0.35
      g.fillText(name, r * 1.07 * x - 3, -r * 1.07 * y + 3)
    })
    g.globalAlpha = 1
  }

  // 本体の視点は、動いている間だけ変わる。変わったコマだけ描く
  let raf = 0
  function watch() {
    raf = requestAnimationFrame(watch)
    const look = main.cameraLook()
    const key = [...look.right, ...look.up].map((v) => v.toFixed(4)).join()
    if (key === seen) return
    seen = key
    draw(look)
  }
  $effect(() => {
    void [item.scene, item.color, dark, box.size, canvas]
    draw(main.cameraLook())
  })
  raf = requestAnimationFrame(watch)
  onDestroy(() => cancelAnimationFrame(raf))
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="sphere"
  style:width="{box.size}px"
  style:height="{box.size}px"
  style:right={box.right === undefined ? undefined : `${box.right}px`}
  style:left={box.left === undefined ? undefined : `${box.left}px`}
  style:bottom="{box.bottom}px"
  title="法線の写す先: 面の点の法線を、単位球の中心から引いた先（本体の視点と一緒に回ります）"
  onpointerdown={(e) => e.stopPropagation()}
>
  <canvas bind:this={canvas} aria-label="法線の写す先（単位球）"></canvas>
  <span class="name">法線の写す先</span>
  <button class="close" title="小窓を閉じる（⚙ の「法線の写す先」を切る）" aria-label="法線の写す先の小窓を閉じる" onclick={onClose}>×</button>
</div>

<style>
  .sphere {
    position: absolute;
    z-index: 2;
    box-sizing: border-box;
    border: 1px solid var(--border-strong);
    overflow: hidden;
    background: var(--panel);
  }
  canvas {
    display: block;
    width: 100%;
    height: 100%;
  }
  .name {
    position: absolute;
    left: 5px;
    top: 3px;
    color: var(--text);
    font-size: 11px;
    line-height: 16px;
    pointer-events: none;
  }
  .close {
    position: absolute;
    top: 2px;
    right: 2px;
    width: 20px;
    height: 20px;
    padding: 0;
    border: 1px solid var(--border-strong);
    border-radius: 4px;
    background: var(--panel);
    color: var(--muted);
    font-size: 14px;
    line-height: 16px;
    cursor: pointer;
  }
</style>
