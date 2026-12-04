<script lang="ts">
  // 方向微分の学習表示（文書 2 docs/plan-analysis.md の W2）。曲面 z = f(x, y) を、点 a を通り向き û の縦の平面で切った切り口の曲線の
  // a での傾きが D_û f(a)。θ を回すと傾きが変わる。θ を動かしても計算エンジンには頼まない（標本の補間。directionalLesson.ts）
  import type { DirectionalLessonData, DirectionalReport } from './types'
  import { angleText, atFormula, atSample, initialTheta, lessonFeatures, rightSlopeAt, slopeAt, slopeGraph, wrapAngle } from './directionalLesson'
  import { formatNumber } from './valueText'

  let {
    report,
    data,
    theta,
    flatView = false,
    onTheta,
  }: {
    report?: DirectionalReport
    data?: DirectionalLessonData
    /** 今の向き（無ければ式に書いた向き） */
    theta?: number
    flatView?: boolean
    onTheta: (theta: number) => void
  } = $props()

  const name = $derived(report?.name || 'f')
  const t = $derived(data ? wrapAngle(theta ?? initialTheta(data)) : 0)
  const features = $derived(data ? lessonFeatures(data) : null)
  /** 傾きの大きさの目安（0 に近い値を 0 と書くため） */
  const scale = $derived(data ? Math.max(1, ...Array.from(data.gradient ?? data.slopes).filter(Number.isFinite).map(Math.abs)) : 1)
  const slope = $derived(data ? slopeAt(data, t) : NaN)
  const forward = $derived(data ? rightSlopeAt(data, t) : NaN)
  const backward = $derived(data ? rightSlopeAt(data, t + Math.PI) : NaN)
  /** 傾きの文（丸め誤差ほどの値は 0） */
  const num = (v: number) => (Number.isFinite(v) && Math.abs(v) <= 1e-12 * scale ? '0' : formatNumber(v))

  /** û の成分（4 桁。cos(π/2) の 6 × 10⁻¹⁷ のような丸め誤差は 0） */
  const unit = (v: number) => (Math.abs(v) < 1e-12 ? '0' : formatNumber(v, 4))

  let playing = $state(false)
  $effect(() => {
    if (!playing || !data) return
    let last = performance.now()
    let raf = 0
    const step = (now: number) => {
      // 12 秒で 1 回り
      onTheta(t + ((now - last) / 1000) * (Math.PI / 6))
      last = now
      raf = requestAnimationFrame(step)
    }
    raf = requestAnimationFrame(step)
    return () => cancelAnimationFrame(raf)
  })

  let canvas = $state<HTMLCanvasElement>()
  let width = $state(0)
  $effect(() => {
    if (!canvas) return
    const el = canvas
    const observer = new ResizeObserver(() => (width = el.clientWidth))
    observer.observe(el)
    return () => observer.disconnect()
  })
  $effect(() => {
    if (canvas && width > 0 && data && features) draw(canvas, width, data, t)
  })

  const H = 150
  function draw(el: HTMLCanvasElement, w: number, l: DirectionalLessonData, now: number) {
    const ctx = el.getContext('2d')
    if (!ctx || !features) return
    const dpr = Math.min(2, devicePixelRatio)
    el.width = Math.round(w * dpr)
    el.height = Math.round(H * dpr)
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0)
    const left = 34
    const right = 10
    const top = 10
    const bottom = H - 22
    const both = slopeGraph(l, false)
    const half = l.gradient ? [] : slopeGraph(l, true)
    const ys = [...both, ...half].map((p) => p[1]).filter(Number.isFinite)
    const m = Math.max(1e-9, ...ys.map(Math.abs)) * 1.15
    const xAt = (th: number) => left + (th / (2 * Math.PI)) * (w - left - right)
    const yAt = (v: number) => (top + bottom) / 2 - (Math.max(-m, Math.min(m, v)) / m) * ((bottom - top) / 2)
    const text = getComputedStyle(el).color
    ctx.font = '11px sans-serif'
    // 軸: 傾き 0 の線と、θ = 0, π/2, π, 3π/2, 2π
    ctx.strokeStyle = 'rgba(128, 128, 140, 0.45)'
    ctx.lineWidth = 1
    ctx.beginPath()
    ctx.moveTo(left, yAt(0))
    ctx.lineTo(w - right, yAt(0))
    ctx.stroke()
    ctx.fillStyle = text
    ctx.textAlign = 'center'
    for (const [k, label] of ['0', 'π/2', 'π', '3π/2', '2π'].entries()) {
      const x = xAt((k * Math.PI) / 2)
      ctx.beginPath()
      ctx.moveTo(x, bottom)
      ctx.lineTo(x, bottom + 3)
      ctx.stroke()
      ctx.fillText(label, x, H - 6)
    }
    ctx.textAlign = 'right'
    ctx.fillText(formatNumber(Number((m / 1.15).toPrecision(3))), left - 4, yAt(m / 1.15) + 4)
    ctx.fillText('0', left - 4, yAt(0) + 4)
    // 片側（h → 0⁺）の傾き: 両側が無い所があるときだけ、点線で
    const line = (pts: [number, number][], color: string, dash: number[]) => {
      ctx.strokeStyle = color
      ctx.lineWidth = 2
      ctx.setLineDash(dash)
      ctx.beginPath()
      let on = false
      for (const [th, v] of pts) {
        if (!Number.isFinite(v)) {
          on = false
          continue
        }
        if (on) ctx.lineTo(xAt(th), yAt(v))
        else ctx.moveTo(xAt(th), yAt(v))
        on = true
      }
      ctx.stroke()
      ctx.setLineDash([])
    }
    if (half.some(([, v], k) => Number.isFinite(v) && !Number.isFinite(both[k]?.[1]))) line(half, '#9a7b3c', [4, 3])
    line(both, '#2d70b3', [])
    // 最大・最小・0 の所
    const dot = (th: number, v: number, color: string, filled: boolean) => {
      ctx.beginPath()
      ctx.arc(xAt(th), yAt(v), 3.5, 0, 2 * Math.PI)
      ctx.fillStyle = color
      ctx.strokeStyle = color
      if (filled) ctx.fill()
      else ctx.stroke()
    }
    if (features.max) dot(features.max.theta, features.max.value, '#c0392b', true)
    if (features.min) dot(features.min.theta, features.min.value, '#7f8c8d', true)
    for (const z of features.zeros) dot(z, 0, '#258558', false)
    // 今の θ
    ctx.strokeStyle = text
    ctx.lineWidth = 1
    ctx.setLineDash([2, 2])
    ctx.beginPath()
    ctx.moveTo(xAt(now), top)
    ctx.lineTo(xAt(now), bottom)
    ctx.stroke()
    ctx.setLineDash([])
    const v = Number.isFinite(slopeAt(l, now)) ? slopeAt(l, now) : rightSlopeAt(l, now)
    if (Number.isFinite(v)) dot(now, v, text, true)
  }

  const deg = $derived((t * 180) / Math.PI)
</script>

<section class="lesson" aria-label="方向微分の学習表示">
  <p class="title">向きを回して見る</p>
  {#if report?.dims === 3}
    <p class="hint">図は 2 変数だけです（3 変数の方向微分は値だけ）。</p>
  {:else if !data || !features}
    <p class="hint">
      {report?.twoSided === 'undefined' ? `この点で ${name} が定義されていないので、図は描けません。` : '図の標本がまだありません（計算中か、この点では作れません）。'}
    </p>
  {:else}
    <p class="hint">
      曲面 z = {name}(x, y) を、点 a = ({formatNumber(data.point[0])}, {formatNumber(data.point[1])}) を通り向き û の縦の平面で切ると、切り口は 1 本の曲線になります。
      その曲線の a での傾きが D<sub>û</sub>{name}(a) です{flatView ? '（切り口の平面・曲線・接線は 3D 表示で出ます）' : ''}。
    </p>
    <div class="controls">
      <label class="angle">
        θ
        <input type="range" min="0" max="360" step="0.5" value={deg} aria-label="向きの角 θ（度）" oninput={(e) => onTheta((e.currentTarget.valueAsNumber * Math.PI) / 180)} />
      </label>
      <button type="button" class="play" aria-label={playing ? '止める' : '向きを回し続ける'} aria-pressed={playing} onclick={() => (playing = !playing)}>{playing ? '❚❚' : '▶'}</button>
      <button type="button" onclick={() => onTheta(initialTheta(data))} title="式に書いた向き û に戻す">式の向き</button>
    </div>
    <p class="readout" aria-live="polite">
      θ ≈ {angleText(t)}、û = (cos θ, sin θ) ≈ ({unit(Math.cos(t))}, {unit(Math.sin(t))})<br />
      {#if Number.isFinite(slope)}
        D<sub>û</sub>{name}(a) ≈ <b>{num(slope)}</b>{#if !data.gradient && !atFormula(data, t) && !atSample(data, t)}<span class="note">（5° ごとの標本の間を補間した値）</span>{/if}
      {:else if Number.isFinite(forward) || Number.isFinite(backward)}
        この向きでは両側の方向微分がありません（h → 0⁺ の片側なら ≈ {num(forward)}）。切り口の曲線は a で折れていて、接線は 1 本に決まりません。
        線は片側ずつの傾き（反対の側は θ + π の向きの片側 ≈ {num(backward)}）で描きます。
        {#if !atSample(data, t)}<span class="note">（式の向きでない片側の値は、5° ごとの標本の間を補間した値）</span>{/if}
      {:else}
        この向きの方向微分は求まりません。
      {/if}
    </p>
    <canvas bind:this={canvas} aria-label="向き θ ごとの方向微分のグラフ"></canvas>
    {#if features.exact}
      {#if features.max && features.min}
        <p class="marks">
          <button type="button" class="mark max" onclick={() => onTheta(features.max!.theta)}>いちばん急（勾配の向き）θ ≈ {angleText(features.max.theta)}、傾き ‖∇{name}(a)‖ ≈ {num(features.max.value)}</button>
          {#each features.zeros as z, k (k)}
            <button type="button" class="mark zero" onclick={() => onTheta(z)}>傾き 0（等高線の向き）θ ≈ {angleText(z)}</button>
          {/each}
        </p>
        <p class="hint">
          傾きは ∇{name}(a)·û = A cos θ + B sin θ（∇{name}(a) ≈ ({num(data.gradient![0])}, {num(data.gradient![1])})）で、グラフは正弦波の形です。
          勾配 ∇{name}(a) の向きでいちばん急（値 ‖∇{name}(a)‖）、反対の向きでいちばん下り、それと直角な等高線の向きで 0 になります。
        </p>
      {:else}
        <p class="hint">∇{name}(a) = 0 なので、どの向きでも傾きは 0 です（切り口の曲線はどれも a で水平）。</p>
      {/if}
    {:else}
      <p class="marks">
        {#if features.max}<button type="button" class="mark max" onclick={() => onTheta(features.max!.theta)}>いちばん大きい θ ≈ {angleText(features.max.theta)}、傾き ≈ {num(features.max.value)}{features.maxTies > 0 ? `（ほか ${features.maxTies} 個の向きでも同じ値）` : ''}</button>{/if}
        {#each features.zeros as z, k (k)}
          <button type="button" class="mark zero" onclick={() => onTheta(z)}>傾き 0 θ ≈ {angleText(z)}</button>
        {/each}
      </p>
      <p class="hint">
        {#if report && report.reason !== 'none'}
          この点で {name} は微分可能ではないので、傾きのグラフは A cos θ + B sin θ の形（正弦波）になりません。
          傾きは勾配 ∇{name}·û では求まらず、勾配の向き・等高線の向きの話は使えません。
        {:else}
          傾きは向きごとの定義の極限から描いています（A cos θ + B sin θ の形とは確かめられていません）。
        {/if}
        {#if features.oneSided}どの向きでも両側の方向微分が無いので、グラフは h → 0⁺ の片側の傾きです。{/if}
        印は 5° ごとの標本から求めた目安です。
      </p>
    {/if}
  {/if}
</section>

<style>
  .lesson { margin-top: 6px; font-size: 12px; border-top: 1px solid var(--border, #ddd); padding-top: 4px; }
  .title { font-weight: 600; margin: 3px 0; }
  p { margin: 4px 0; }
  .controls { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 8px; }
  .angle { display: flex; align-items: center; gap: 4px; flex: 1 1 140px; }
  .angle input { flex: 1; min-width: 80px; }
  button {
    font: inherit;
    padding: 1px 7px;
    border: 1px solid var(--border-strong, #bbb);
    border-radius: 4px;
    background: var(--bg, #fff);
    color: var(--text);
    cursor: pointer;
  }
  .play { min-width: 2.2em; }
  .readout b { font-weight: 600; }
  .note { color: var(--muted); }
  canvas { display: block; width: 100%; height: 150px; color: var(--text); }
  .marks { display: flex; flex-wrap: wrap; gap: 4px; }
  .mark { font-size: 11px; text-align: left; }
  .mark.max { border-color: #c0392b; }
  .mark.zero { border-color: #258558; }
  .hint { color: var(--muted); }
</style>
