<script lang="ts">
  // 多変数の極限の極座標の図（文書 2 docs/plan-analysis.md の X1。D9）: g(r, θ) = f(a + r cos θ, b + r sin θ) − L の色の図
  // （横 θ、縦は半径の段 r_j = R 2^(−j)。上が大きい円、下が点の近く）と、山の頂上（各段でいちばん L から離れた所）、
  // 円の上の差の最大 M(r) の両対数の線。画面はエンジンの数を描くだけ（2.1）
  import type { MultiLimitRadial } from './types'
  import { formatNumber } from './valueText'

  let { radial }: { radial: MultiLimitRadial } = $props()

  let picture = $state<HTMLCanvasElement>()
  let chart = $state<HTMLCanvasElement>()
  let width = $state(0)
  $effect(() => {
    if (!picture) return
    const el = picture
    const observer = new ResizeObserver(() => (width = el.clientWidth))
    observer.observe(el)
    return () => observer.disconnect()
  })
  $effect(() => {
    if (picture && width > 0) drawPicture(picture, width, radial)
  })
  $effect(() => {
    if (chart && width > 0) drawChart(chart, width, radial)
  })

  /** COLORMAP の diverge（valueColor.ts の DIVERGE_STOPS と同じ: 負が青、0 が灰、正が赤）の 256 色 */
  const STOPS = [
    [0.23, 0.299, 0.754],
    [0.552, 0.69, 0.996],
    [0.865, 0.865, 0.865],
    [0.958, 0.604, 0.482],
    [0.706, 0.016, 0.15],
  ]
  const LUT = Array.from({ length: 256 }, (_, i) => {
    const x = (i / 255) * (STOPS.length - 1)
    const k = Math.min(STOPS.length - 2, Math.floor(x))
    const f = x - k
    return [0, 1, 2].map((c) => Math.round(255 * (STOPS[k][c] + (STOPS[k + 1][c] - STOPS[k][c]) * f)))
  })

  /** 山が格子の 1 目盛り（720 点なら 0.5°、標本ごとの中身の 48 点なら 7.5°）より細く、色の図に写らない段があるか（使えた段で、格子の最大が M(r) の半分より小さい） */
  const thin = $derived.by(() => {
    const g = radial.grid
    if (!g) return false
    for (let j = 0; j < radial.usable; j++) {
      let m = 0
      for (let i = 0; i < radial.angles; i++) {
        const v = Math.abs(g[j * radial.angles + i])
        if (v > m) m = v
      }
      if (m < 0.5 * radial.sup[j]) return true
    }
    return false
  })

  /** 色の幅: 使えた段の M(r) の最大（縮む式は下の段ほど灰色に、縮まない式は色が残る） */
  const scale = $derived.by(() => {
    const used = radial.sup.slice(0, Math.max(1, radial.usable)).filter(Number.isFinite)
    return Math.max(...used, 0) || 1
  })

  const PICTURE_H = 150
  const LEFT = 44
  const RIGHT = 8
  const BOTTOM = 18

  function prepare(el: HTMLCanvasElement, w: number, h: number) {
    const ctx = el.getContext('2d')
    if (!ctx) return null
    const dpr = Math.min(2, devicePixelRatio)
    el.width = Math.round(w * dpr)
    el.height = Math.round(h * dpr)
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0)
    ctx.clearRect(0, 0, w, h)
    ctx.font = '11px sans-serif'
    return ctx
  }

  /** 半径の文（「0.25」「2⁻⁴⁹」のように。2 のべきは上付きで） */
  function radiusText(r: number): string {
    const k = Math.log2(r)
    if (Number.isInteger(k) && k < -6) return `2${String(k).replace('-', '⁻').replace(/\d/g, (d) => '⁰¹²³⁴⁵⁶⁷⁸⁹'[Number(d)])}`
    return formatNumber(r, 3)
  }

  function drawPicture(el: HTMLCanvasElement, w: number, q: MultiLimitRadial) {
    const ctx = prepare(el, w, PICTURE_H)
    if (!ctx) return
    const levels = q.radii.length
    const k = q.angles
    const plotW = w - LEFT - RIGHT
    const plotH = PICTURE_H - BOTTOM - 4
    const text = getComputedStyle(el).color
    // 色の図: 1 段 = 1 行、1 つの角 = 1 列の画像を引き伸ばす
    if (q.grid && levels > 0) {
      const image = new ImageData(k, levels)
      for (let j = 0; j < levels; j++) {
        for (let i = 0; i < k; i++) {
          const v = q.grid[j * k + i]
          const o = 4 * (j * k + i)
          if (!Number.isFinite(v)) {
            image.data[o + 3] = 0
            continue
          }
          const t = Math.round(127.5 + 127.5 * Math.max(-1, Math.min(1, v / scale)))
          const [r, g, b] = LUT[t]
          image.data[o] = r
          image.data[o + 1] = g
          image.data[o + 2] = b
          image.data[o + 3] = 255
        }
      }
      const off = new OffscreenCanvas(k, levels)
      off.getContext('2d')?.putImageData(image, 0, 0)
      ctx.imageSmoothingEnabled = false
      ctx.drawImage(off, LEFT, 4, plotW, plotH)
    }
    const yAt = (j: number) => 4 + (j / levels) * plotH
    const xAt = (theta: number) => LEFT + (theta / (2 * Math.PI)) * plotW
    // 使えない段（丸めの雑音・精度の下限）を薄く覆う
    if (q.usable < levels) {
      ctx.fillStyle = 'rgba(128, 128, 128, 0.55)'
      ctx.fillRect(LEFT, yAt(q.usable), plotW, yAt(levels) - yAt(q.usable))
      ctx.strokeStyle = text
      ctx.setLineDash([4, 3])
      ctx.beginPath()
      ctx.moveTo(LEFT, yAt(q.usable))
      ctx.lineTo(LEFT + plotW, yAt(q.usable))
      ctx.stroke()
      ctx.setLineDash([])
    }
    // 山の頂上（各段でいちばん L から離れた所）
    ctx.fillStyle = '#111'
    ctx.strokeStyle = '#fff'
    ctx.lineWidth = 1
    for (let j = 0; j < levels; j++) {
      const t = q.tops[j]
      if (!Number.isFinite(t)) continue
      ctx.beginPath()
      ctx.arc(Math.min(LEFT + plotW - 2, Math.max(LEFT + 2, xAt(t))), yAt(j + 0.5), 2.2, 0, 2 * Math.PI)
      ctx.fill()
      ctx.stroke()
    }
    // 軸: θ（下）と半径（左）
    ctx.fillStyle = text
    ctx.strokeStyle = 'rgba(128, 128, 140, 0.6)'
    ctx.textAlign = 'center'
    for (const [n, label] of ['0', 'π/2', 'π', '3π/2', '2π'].entries()) {
      const x = xAt((n * Math.PI) / 2)
      ctx.beginPath()
      ctx.moveTo(x, 4 + plotH)
      ctx.lineTo(x, 4 + plotH + 3)
      ctx.stroke()
      ctx.fillText(label, x, PICTURE_H - 4)
    }
    ctx.textAlign = 'right'
    if (levels > 0) {
      ctx.fillText(`r=${radiusText(q.radii[0])}`, LEFT - 3, yAt(0.5) + 4)
      ctx.fillText(radiusText(q.radii[levels - 1]), LEFT - 3, yAt(levels - 0.5) + 4)
    }
  }

  const CHART_H = 110

  function drawChart(el: HTMLCanvasElement, w: number, q: MultiLimitRadial) {
    const ctx = prepare(el, w, CHART_H)
    if (!ctx) return
    const text = getComputedStyle(el).color
    const pts = q.radii.map((r, j) => [Math.log2(r), q.sup[j] > 0 ? Math.log10(q.sup[j]) : NaN, j] as const).filter(([, y]) => Number.isFinite(y))
    if (pts.length === 0) return
    const xs = pts.map((p) => p[0])
    const ys = pts.map((p) => p[1])
    const [x0, x1] = [Math.min(...xs), Math.max(...xs)]
    let [y0, y1] = [Math.min(...ys), Math.max(...ys)]
    if (y1 - y0 < 1) [y0, y1] = [(y0 + y1) / 2 - 0.5, (y0 + y1) / 2 + 0.5]
    const top = 6
    const bottom = CHART_H - 18
    const xAt = (x: number) => LEFT + ((x - x0) / (x1 - x0 || 1)) * (w - LEFT - RIGHT)
    const yAt = (y: number) => bottom - ((y - y0) / (y1 - y0)) * (bottom - top)
    for (const [x, y, j] of pts) {
      ctx.beginPath()
      ctx.arc(xAt(x), yAt(y), j < q.usable ? 2.5 : 1.8, 0, 2 * Math.PI)
      ctx.fillStyle = j < q.usable ? '#2d70b3' : 'rgba(128, 128, 140, 0.7)'
      ctx.fill()
    }
    // 当てはめた線 M(r) ≈ C r^p（使えた段の最後の 10 段。点の上に描く）
    if (q.state === 'shrinks' && Number.isFinite(q.p) && q.usable > 0) {
      const from = Math.max(0, q.usable - 10)
      const line = [from, q.usable - 1].map((j) => [Math.log2(q.radii[j]), Math.log10(q.c) + q.p * Math.log10(q.radii[j])])
      ctx.strokeStyle = '#c0392b'
      ctx.lineWidth = 2
      ctx.setLineDash([5, 3])
      ctx.beginPath()
      ctx.moveTo(xAt(line[0][0]), yAt(line[0][1]))
      ctx.lineTo(xAt(line[1][0]), yAt(line[1][1]))
      ctx.stroke()
      ctx.setLineDash([])
    }
    // 縦の目盛り: 範囲の中の 10 のべき（4 つまで）。無ければ両端の値
    ctx.fillStyle = text
    ctx.strokeStyle = 'rgba(128, 128, 140, 0.6)'
    ctx.lineWidth = 1
    ctx.font = '11px sans-serif'
    ctx.textAlign = 'right'
    const superscript = (n: number) => String(n).replace('-', '⁻').replace(/\d/g, (d) => '⁰¹²³⁴⁵⁶⁷⁸⁹'[Number(d)])
    const lo = Math.ceil(y0)
    const hi = Math.floor(y1)
    if (hi >= lo) {
      const step = Math.max(1, Math.ceil((hi - lo + 1) / 4))
      for (let e = hi; e >= lo; e -= step) {
        ctx.beginPath()
        ctx.moveTo(LEFT - 2, yAt(e))
        ctx.lineTo(LEFT + 2, yAt(e))
        ctx.stroke()
        ctx.fillText(`10${superscript(e)}`, LEFT - 4, yAt(e) + 4)
      }
    } else {
      ctx.fillText(formatNumber(10 ** y1, 2), LEFT - 4, yAt(y1) + 8)
      ctx.fillText(formatNumber(10 ** y0, 2), LEFT - 4, yAt(y0))
    }
    ctx.textAlign = 'center'
    ctx.fillText('log r →（左が点の近く）', (LEFT + w - RIGHT) / 2, CHART_H - 4)
    ctx.textAlign = 'left'
    ctx.fillText('M(r)', LEFT + 4, top + 8)
  }
</script>

<div class="radial">
  <canvas bind:this={picture} class="picture" style:height="{PICTURE_H}px" aria-label="極座標の図 g(r, θ) − L"></canvas>
  <p class="hint">
    横は円の上の向き θ、縦は円の半径（上が大きい円、下ほど点の近く）。色は f − {formatNumber(radial.limit)}（青が負、灰が 0、赤が正）。
    黒い点は、その円でいちばん {formatNumber(radial.limit)} から離れた所（山の頂上）。
    {#if thin}山が図の 1 目盛り（{formatNumber(360 / radial.angles)}°）より細い段では、山が色に写りません（黒い点が、追って見つけた頂上の位置）。{/if}
    {#if radial.usable < radial.radii.length}点線より下は、丸めの雑音か計算の精度の下限なので判定に使いません。{/if}
  </p>
  <canvas bind:this={chart} class="chart" style:height="{CHART_H}px" aria-label="円の上の差の最大 M(r) の両対数のグラフ"></canvas>
  <p class="hint">円の上の差の最大 M(r) = max |f − {formatNumber(radial.limit)}|（両対数。灰色の点は判定に使わない段{#if radial.state === 'shrinks' && Number.isFinite(radial.p)}、赤い点線は当てはめた C r^p{/if}）</p>
</div>

<style>
  .radial {
    display: grid;
    gap: 2px;
    margin: 4px 0;
  }
  canvas {
    width: 100%;
    display: block;
  }
  .hint {
    margin: 0;
    font-size: 11px;
    color: var(--muted);
  }
</style>
