<script lang="ts">
  // 2 変数のフーリエ変換・ラドン変換の小窓（文書 30 の DF9）。絵は行の絵の images（core/src/views/plane_transform.rs）、計算は planePane.ts。
  // - 周波数の図: 大きさと位相。通す所の円・輪・帯・点を、図の上でつまんで動かす（⚙ の値に書く → 本体の戻した図が変わる）
  // - 直線の積分の図: 横が角度・縦が距離。点をつまむと、本体の直線が動く
  // 窓の大きさ・文の行の高さは、絵や値によらず同じ（docs/ui-layout.md）
  import type { ViewPanelProps } from './panels'
  import { part, type SceneImage } from './scene'
  import { rgbOf } from './sceneColors'
  import { shortNumber } from './sceneGeometry'
  import { dragged, grabOf, paint, PASSES, passShape, rounded, sinogramPoint, valueAt, type Grab } from './planePane'

  let { item, onView, field }: ViewPanelProps = $props()

  const mode = $derived(item.visible && !item.error ? item.view?.pfMode : undefined)
  const scene = $derived(item.scene ?? null)
  const find = (name: string): SceneImage | undefined => scene?.images?.find((m) => m.name === name)
  const size = $derived(find('size'))
  const phase = $derived(find('phase'))
  const back = $derived(find('back'))
  const gram = $derived(find('radon'))
  const cut = $derived.by(() => {
    const m = find('cut')
    return m && scene ? [...part(scene, m)] : [0, 0]
  })
  const shape = $derived(passShape(item))
  /** 図の端の周波数と、1 マス分 */
  const edge = $derived(size?.rect[1] ?? 1)
  const step = $derived(size ? (2 * edge) / size.w : 0)

  /** canvas に図を塗る（絵が届くたび） */
  function show(canvas: HTMLCanvasElement, get: () => { image?: SceneImage; fade?: SceneImage }) {
    $effect(() => {
      const { image, fade } = get()
      const now = scene
      if (!image || !now) return
      const ctx = canvas.getContext('2d')
      if (!ctx) return
      canvas.width = image.w
      canvas.height = image.h
      const pixels = ctx.createImageData(image.w, image.h)
      paint(now, image, pixels.data, rgbOf(getComputedStyle(canvas).getPropertyValue('--bg').trim() || '#ffffff'), fade)
      ctx.putImageData(pixels, 0, 0)
    })
  }

  /** 押した所の、図の座標 */
  function placeOf(e: PointerEvent, rect: readonly number[]): [number, number] {
    const b = (e.currentTarget as Element).getBoundingClientRect()
    const x = Math.min(1, Math.max(0, (e.clientX - b.left) / b.width))
    const y = Math.min(1, Math.max(0, (e.clientY - b.top) / b.height))
    return [rect[0] + x * (rect[1] - rect[0]), rect[3] - y * (rect[3] - rect[2])]
  }

  // ---- 周波数の図 ----
  let grab = $state<Grab | null>(null)
  let pointed = $state<[number, number] | null>(null)
  /** 欄に式が書いてある値は、つまんでも動かさない（式の値ですぐ戻るため） */
  const bound = (keys: string[]) => keys.some((k) => field(`view.${k}`).expr !== undefined)
  const keysOf = (g: Grab) => (g === 'at' ? ['pfU', 'pfV'] : [g === 'pfR' && shape.kind === 'spot' ? 'pfP' : g])
  function movePass(e: PointerEvent) {
    const [u, v] = placeOf(e, [-edge, edge, -edge, edge])
    pointed = [u, v]
    if (grab) onView(dragged(shape, grab, u, v, step))
  }
  function grabPass(e: PointerEvent) {
    const [u, v] = placeOf(e, [-edge, edge, -edge, edge])
    const g = grabOf(shape, u, v)
    grab = g && !bound(keysOf(g)) ? g : null
    ;(e.currentTarget as Element).setPointerCapture(e.pointerId)
    movePass(e)
  }
  /** 今の形で、欄の式が決めている値 */
  const fixed = $derived({ '': [], low: ['pfR'], high: ['pfR'], ring: ['pfR', 'pfQ'], strip: ['pfA', 'pfW'], spot: ['pfP', 'pfU', 'pfV'] }[shape.kind].some((k) => bound([k])))
  const hint = $derived(
    fixed ? '⚙ の欄に式を書いた値は、その式で決まります（つまんでは動きません）'
    : shape.kind === '' ? '円・輪・帯を選ぶと、通す所が図に出ます'
    : shape.kind === 'spot' ? '図をたたくと、その波だけを通します。縁をつまむと広がります'
    : shape.kind === 'strip' ? '真ん中の線をつまむと向き、縁をつまむと幅が変わります'
    : '縁をつまむと、通す所が変わります',
  )
  const readout = $derived.by(() => {
    if (!pointed || !size || !phase || !scene) return '図の上を指すと、その周波数の大きさと位相が出ます'
    const got = valueAt(scene, size, ...pointed)
    if (!got) return ''
    const turn = valueAt(scene, phase, ...pointed)?.value ?? NaN
    const at = got.at.map((v) => shortNumber(Math.abs(v) < 1e-9 * edge ? 0 : v, 4)).join(', ')
    return `(${at}) … ${got.value < -240 ? '0' : `${got.value.toFixed(1).replace('-', '−')} dB`}${Number.isFinite(turn) ? `・位相 ${Math.round((turn * 180) / Math.PI)}°`.replace('-', '−') : ''}`
  })
  /** 帯の両端の線 */
  const strip = $derived.by(() => {
    const t = (shape.a * Math.PI) / 180
    const [c, s, far] = [Math.cos(t), Math.sin(t), 3 * edge]
    return [-1, 0, 1].map((k) => [-far * c - k * shape.w * s, -(-far * s + k * shape.w * c), far * c - k * shape.w * s, -(far * s + k * shape.w * c)])
  })

  // ---- 直線の積分の図 ----
  const line = $derived.by((): [number, number] => {
    const v = (k: string, initial: number) => Number(item.view?.[k] ?? scene?.keep[k] ?? initial) || 0
    return sinogramPoint(v('pfT', 30), v('pfS', 0))
  })
  const reach = $derived(gram?.rect[3] ?? 1)
  let turning = $state(false)
  function moveLine(e: PointerEvent) {
    if (!turning) return
    const [t, s] = placeOf(e, [0, 180, -reach, reach])
    onView({ pfT: Math.min(179.5, rounded(t, 1)), pfS: rounded(s, reach / 100) })
  }
  /** 足し戻しに使っている角度（▶ のコマ）。多すぎれば線は引かない */
  const used = $derived.by((): number[] => {
    const f = scene?.frames
    if (!f || !item.view?.pfBack || !gram) return []
    const n = part(scene!, f.times)[Math.min(f.times[1] - 1, item.viewFrame ?? f.start)]
    return n <= 36 ? Array.from({ length: n }, (_, k) => (180 * k) / n) : []
  })
</script>

{#snippet picture(image: SceneImage | undefined, label: string, fade?: SceneImage)}
  <canvas use:show={() => ({ image, fade })} aria-label={label}></canvas>
{/snippet}

{#snippet region()}
  <!-- 通す所: 縁の線と、つまむ目印 -->
  {#if shape.kind === 'low' || shape.kind === 'high' || shape.kind === 'ring'}
    <circle class="rim" r={shape.r} />
    {#if shape.kind === 'ring'}<circle class="rim" r={shape.q} />{/if}
  {:else if shape.kind === 'strip'}
    {#each strip as [x1, y1, x2, y2], k (k)}<line class="rim" class:middle={k === 1} {x1} {y1} {x2} {y2} />{/each}
  {:else if shape.kind === 'spot'}
    <circle class="rim" cx={shape.u} cy={-shape.v} r={shape.r} />
    <circle class="rim" cx={-shape.u} cy={shape.v} r={shape.r} />
  {/if}
{/snippet}

{#if mode === 'fourier'}
  <div class="panes">
    {#each [{ image: size, name: '大きさ', fade: undefined }, { image: phase, name: '位相', fade: size }] as p (p.name)}
      <figure>
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div
          class="box"
          class:held={shape.kind !== ''}
          onpointerdown={grabPass}
          onpointermove={movePass}
          onpointerup={() => (grab = null)}
          onpointercancel={() => (grab = null)}
        >
          {@render picture(p.image, `周波数の図（${p.name}）`, p.fade)}
          <svg viewBox="{-edge} {-edge} {2 * edge} {2 * edge}" aria-hidden="true">
            {#if cut[0]}<path class="cut" d="M{-edge} 0h{0.08 * edge}M{edge} 0h{-0.08 * edge}" />{/if}
            {#if cut[1]}<path class="cut" d="M0 {-edge}v{0.08 * edge}M0 {edge}v{-0.08 * edge}" />{/if}
            {@render region()}
          </svg>
        </div>
        <figcaption>{p.name}<small>横 u・縦 v: ±{shortNumber(edge, 3)}</small></figcaption>
      </figure>
    {/each}
    {#if back}
      <figure>
        <div class="box">{@render picture(back, '戻した図')}</div>
        <figcaption>戻した図</figcaption>
      </figure>
    {/if}
  </div>
  <p class="line">{readout}</p>
  <label class="pass">
    <span>通す周波数</span>
    <select value={shape.kind} onchange={(e) => onView({ pfPass: e.currentTarget.value || undefined })}>
      {#each PASSES as [v, name] (v)}<option value={v}>{name}</option>{/each}
    </select>
  </label>
  <p class="line two">
    {hint}{cut[0] || cut[1] ? '。端の赤い印の向きの筋は、範囲で切った跡です' : ''}
  </p>
{:else if mode === 'radon'}
  <div class="panes">
    <figure class="wide">
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div
        class="box held"
        onpointerdown={(e) => {
          turning = !bound(['pfT', 'pfS'])
          e.currentTarget.setPointerCapture(e.pointerId)
          moveLine(e)
        }}
        onpointermove={moveLine}
        onpointerup={() => (turning = false)}
        onpointercancel={() => (turning = false)}
      >
        {@render picture(gram, '角度と距離の図（ラドン変換）')}
        <svg viewBox="0 -100 180 200" preserveAspectRatio="none" aria-hidden="true">
          {#each used as t (t)}<line class="used" x1={t} x2={t} y1="-100" y2="100" />{/each}
          <line class="cross" x1={line[0]} x2={line[0]} y1="-100" y2="100" />
        </svg>
        <i class="dot" style:left="{line[0] / 1.8}%" style:top="{50 - (50 * line[1]) / reach}%"></i>
      </div>
      <figcaption>横は角度 θ（0°〜180°）、縦は距離 s（±{shortNumber(reach, 3)}）<small>点をつまむと、直線が動きます</small></figcaption>
    </figure>
    {#if back}
      <figure>
        <div class="box">{@render picture(back, '足し戻した図')}</div>
        <figcaption>足し戻した図</figcaption>
      </figure>
    {/if}
  </div>
{/if}

<style>
  .panes {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 8px;
    margin-top: 6px;
  }
  figure {
    flex: 1 1 120px;
    max-width: 200px;
    min-width: 0;
    margin: 0;
  }
  figure.wide {
    flex: 1 1 100%;
    max-width: 420px;
  }
  .box {
    position: relative;
    aspect-ratio: 1;
    overflow: hidden;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--bg);
  }
  .wide .box {
    aspect-ratio: 2;
  }
  .held {
    cursor: grab;
    touch-action: none;
  }
  canvas,
  svg {
    position: absolute;
    inset: 0;
    display: block;
    width: 100%;
    height: 100%;
  }
  svg {
    pointer-events: none;
  }
  figcaption {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 0 8px;
    font-size: 12px;
    color: var(--muted);
  }
  small {
    font-size: 11px;
  }
  .rim,
  .cross,
  .used,
  .cut {
    fill: none;
    stroke: #fff;
    stroke-width: 2;
    vector-effect: non-scaling-stroke;
    filter: drop-shadow(0 0 1px #000);
  }
  .middle {
    stroke-dasharray: 5 4;
    stroke-width: 1.5;
  }
  .cut {
    stroke: #ff6b6b;
    stroke-width: 4;
  }
  .cross {
    stroke-width: 1;
    stroke-dasharray: 3 3;
  }
  .used {
    stroke-width: 1;
    opacity: 0.6;
  }
  .dot {
    position: absolute;
    width: 14px;
    height: 14px;
    margin: -7px 0 0 -7px;
    box-sizing: border-box;
    border: 2px solid #fff;
    border-radius: 50%;
    background: #e8590c;
    box-shadow: 0 0 2px #000;
    pointer-events: none;
  }
  .line {
    min-height: 16px;
    margin: 4px 0 0;
    font-size: 12px;
    line-height: 16px;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }
  .two {
    min-height: 32px;
  }
  .pass {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
    font-size: 13px;
  }
  .pass select {
    flex: 1 1 0;
    min-width: 0;
  }
</style>
