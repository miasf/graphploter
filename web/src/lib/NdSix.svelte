<script lang="ts">
  // 超立方体 [−1,1]⁴ を、6 つの座標平面で同じ角だけ回して並べる札（中身は ndSix.ts）。右上の ▾ の「6 つの向きで比べる」で開く。
  // 左に 6 枚、右に選んだ 1 枚（狭い画面では上に 1 枚、下に 6 つの候補）。札の大きさは開いている間変えず、表は中で流す
  import { untrack } from 'svelte'
  import { bounce, changedEdges, chooseAxes, clusters, EDGES, figure, frameHalf, MAX_HALF, NARROW_SIX, num, pickAt, planeName, sixLens, sixPlanes, turnOf, vertexPoint, viewFrom, type Figure, type Picked } from './ndSix'
  import type { NdLens } from './ndFrame'
  import { observedAxes, type NdView } from './ndView'
  import { coordName, prettyName } from './params'
  import type { Space } from './types'

  interface Props {
    /** 本体の見方（世界の回転のほかは、そのまま使う） */
    lens: NdLens
    /** 本体の透視の基準の半幅 */
    half: number
    view: NdView
    space: Pick<Space, 'axes'>
    /** グラフの所の大きさ */
    width: number
    height: number
    onTurn: (turn: Record<string, number>) => void
    onClose: () => void
  }
  let { lens, half, view, space, width, height, onTurn, onClose }: Props = $props()

  // ---- 軸と見方 ----
  const seen = $derived(observedAxes(space, view.n))
  /** 4 つの欄の選び（5 次元以上） */
  let slots = $state.raw<number[]>([])
  const shownSlots = $derived(slots.length === 4 && slots.every((k) => seen.includes(k)) ? slots : chooseAxes(seen, slots))
  const four = $derived(chooseAxes(seen, shownSlots))
  function setSlot(b: number, k: number) {
    const next = [...shownSlots]
    const other = next.indexOf(k)
    if (other >= 0) next[other] = next[b]
    next[b] = k
    slots = next
  }
  const nameOf = (k: number) => prettyName(coordName(k))
  const planes = $derived(sixPlanes(four))
  /** 世界を回すだけでは変わらない所（枠の大きさなどを求め直さないため、文字で比べる） */
  const key = $derived(JSON.stringify([lens.axes, lens.depth, lens.distance / half, lens.world.length, lens.second && { ...lens.second, distance: lens.second.distance / half }]))
  const own = $derived.by((): NdLens => {
    const [axes, depth, distance, size, second] = JSON.parse(key)
    return { world: Array.from({ length: size }, () => []), axes, depth, distance, ...(second ? { second } : {}) }
  })
  const frame = $derived(frameHalf(own, 1, four))
  /** 画面にも奥行きにも使っていない軸（5 次元以上） */
  const dropped = $derived(four.filter((k) => !own.axes.includes(k) && k !== own.depth && k !== own.second?.depth))

  // ---- 角・選び・視点（6 枚で共通） ----
  let angle = $state(0)
  let current = $state(3)
  let picked = $state.raw<Picked | null>(null)
  let around = $state(-62)
  let above = $state(22)
  const bases = $derived(planes.map((p) => figure(sixLens(own, 1, p, 0), four)))
  const figs = $derived(planes.map((p) => figure(sixLens(own, 1, p, angle), four)))
  const changes = $derived(figs.map((f, k) => changedEdges(f, bases[k])))
  const groups = $derived(figs.map(clusters))

  let playing = $state(false)
  $effect(() => {
    if (!playing) return
    let last = performance.now()
    let dir = untrack(() => (angle >= 90 ? -1 : 1))
    let id = requestAnimationFrame(function step(now: number) {
      // 片道 5 秒
      const moved = (Math.min(100, Math.max(0, now - last)) / 1000) * 18
      last = now
      ;[angle, dir] = bounce(angle, dir, moved)
      id = requestAnimationFrame(step)
    })
    return () => cancelAnimationFrame(id)
  })
  function setAngle(v: number) {
    playing = false
    angle = v
  }
  const stop = () => setAngle(Math.round(angle))
  const target = $derived(turnOf(planes[current], angle))
  const applied = $derived(JSON.stringify(target) === JSON.stringify(view.turn ?? {}))
  function apply() {
    stop()
    onTurn(target)
  }

  // ---- 大きさ ----
  const narrow = $derived(width < NARROW_SIX)
  const cardW = $derived(Math.min(width - 16, 720))
  const cardH = $derived(narrow ? Math.max(200, height - 64) : Math.min(view.n > 4 ? 664 : 624, Math.max(320, height - 156)))
  const inner = $derived(cardW - 18)
  const thumb = $derived(narrow ? Math.floor((inner - 20) / 6) : 112)
  const big = $derived(narrow ? Math.min(inner, Math.max(150, cardH - 250)) : Math.min(302, inner - 3 * thumb - 24))

  const flatten = (size: number) => (p: readonly number[]): [number, number] => {
    const s = (size / 2 - 5) / frame
    const [x, y] = viewFrom(p, around, above)
    return [size / 2 + s * x, size / 2 - s * y]
  }

  // ---- 大きい図: 押すと選ぶ・ドラッグと矢印キーで視点 ----
  let press: { x: number; y: number; moved: boolean } | null = null
  const look = (dx: number, dy: number) => {
    around = (around - dx) % 360
    above = Math.min(90, Math.max(-90, above + dy))
  }
  function down(e: PointerEvent & { currentTarget: HTMLElement }) {
    if (e.button !== 0) return
    e.currentTarget.setPointerCapture(e.pointerId)
    press = { x: e.clientX, y: e.clientY, moved: false }
  }
  function move(e: PointerEvent) {
    if (!press) return
    const [dx, dy] = [e.clientX - press.x, e.clientY - press.y]
    if (!press.moved && Math.hypot(dx, dy) < 5) return
    look(dx / 2, dy / 2)
    press = { x: e.clientX, y: e.clientY, moved: true }
  }
  function up(e: PointerEvent & { currentTarget: HTMLElement }) {
    if (press && !press.moved) {
      const r = e.currentTarget.getBoundingClientRect()
      picked = pickAt(figs[current], flatten(big - 2), e.clientX - r.left - 1, e.clientY - r.top - 1, picked)
    }
    press = null
  }
  function arrows(e: KeyboardEvent) {
    const d = { ArrowLeft: [-5, 0], ArrowRight: [5, 0], ArrowUp: [0, -5], ArrowDown: [0, 5] }[e.key]
    if (!d) return
    e.preventDefault()
    look(d[0], d[1])
  }

  // ---- 表 ----
  const list = (v: readonly number[]) => `(${v.map(num).join(', ')})`
  /** 選んだ 4 本の軸の座標 */
  const vertexText = (c: number) => list(vertexPoint(four, own.world.length, c).filter((_, k) => four.includes(k)))
  const vertexNames = $derived([...four].sort((a, b) => a - b).map(nameOf).join(', '))
  const edgeText = (k: number) => `${vertexText(EDGES[k].a)} 〜 ${vertexText(EDGES[k].b)}`
  /** 向き b の辺の、見えている長さの割合（いちばん短い〜いちばん長い） */
  function span(f: Figure, b: number): string {
    const all = EDGES.flatMap((e, k) => (e.axis === b ? [f.edges[k].ratio] : []))
    const known = all.filter((r) => r !== null)
    if (known.length === 0) return '写せない'
    const [lo, hi] = [num(Math.min(...known)), num(Math.max(...known))]
    return (lo === hi ? lo : `${lo}〜${hi}`) + (known.length < all.length ? '＊' : '')
  }
  const behind = '写せない'
  const lit = (f: number[]) => (picked?.kind === 'vertex' ? f.includes(picked.k) : false)
  const ends = $derived(picked === null ? [] : picked.kind === 'vertex' ? [picked.k] : [EDGES[picked.k].a, EDGES[picked.k].b])
  const cut = $derived(figs.some((f) => f.vertices.some((v) => !v.at)))
  const over = $derived(frame >= MAX_HALF)
</script>

{#snippet drawing(f: Figure, size: number, dots: boolean)}
  {@const at = flatten(size)}
  <svg width={size} height={size} viewBox="0 0 {size} {size}" aria-hidden="true">
    {#each f.edges as e, k (k)}
      {#if e.line}
        {@const p = at(e.line.slice(0, 3))}
        {@const q = at(e.line.slice(3))}
        <line x1={p[0]} y1={p[1]} x2={q[0]} y2={q[1]} class:fourth={EDGES[k].axis === 3} />
      {/if}
    {/each}
    {#if picked?.kind === 'edge' && f.edges[picked.k].line}
      {@const p = at(f.edges[picked.k].line!.slice(0, 3))}
      {@const q = at(f.edges[picked.k].line!.slice(3))}
      <line class="lit" x1={p[0]} y1={p[1]} x2={q[0]} y2={q[1]} />
    {/if}
    {#each dots ? f.vertices : [] as v, k (k)}
      {#if v.at}{@const p = at(v.at)}<circle cx={p[0]} cy={p[1]} r="2.6" />{/if}
    {/each}
    {#each ends as k (k)}
      {@const v = f.vertices[k].at}
      {#if v}{@const p = at(v)}<circle class="lit" cx={p[0]} cy={p[1]} r={dots ? 5 : 3} />{/if}
    {/each}
  </svg>
{/snippet}

{#snippet bigPicture()}
  <button class="big" style:width="{big}px" style:height="{big}px" aria-label="{planeName(planes[current])} の図。押すと頂点か辺を選ぶ。ドラッグか矢印キーで、6 枚の視点を一緒に回す" title="頂点か辺を押すと、6 枚で光る。ドラッグで 6 枚の視点を回す" onpointerdown={down} onpointermove={move} onpointerup={up} onpointercancel={() => (press = null)} onkeydown={arrows}>
    {@render drawing(figs[current], big - 2, true)}
  </button>
{/snippet}

<div class="nd-six" class:narrow style:width="{cardW}px" style:height="{cardH}px" role="group" aria-label="超立方体を 6 つの向きで比べる">
  <div class="head">
    <b>超立方体の 6 つの向き</b>
    <span>{own.distance > 0 ? `透視 D = ${num(own.distance)}${own.second ? `・2 段目 ${num(own.second.distance)}` : ''}` : own.second ? `透視 2 段目 ${num(own.second.distance)}` : '透視なし'}</span>
    <button class="close" aria-label="閉じる" title="閉じる" onclick={onClose}>×</button>
  </div>
  <div class="body">
    {#if view.n > 4}
      <div class="axes">
        <span>使う軸</span>
        {#each shownSlots as s, b (b)}
          <select aria-label="{b + 1} 本目の軸" value={s} onchange={(e) => setSlot(b, Number(e.currentTarget.value))}>
            {#each seen as k (k)}<option value={k}>{nameOf(k)}</option>{/each}
          </select>
        {/each}
      </div>
    {/if}
    <div class="pictures">
      {#if narrow}{@render bigPicture()}{/if}
      <div class="thumbs" role="radiogroup" aria-label="大きく見る向き" style:grid-template-columns="repeat({narrow ? 6 : 3}, {thumb}px)">
        {#each planes as p, k (k)}
          <button role="radio" aria-checked={current === k} class="thumb" class:selected={current === k} aria-label="{planeName(p)} を回した図。長さが変わった辺 {changes[k].changed} 本" title="押すと大きくなる" onclick={() => (current = k)}>
            {@render drawing(figs[k], thumb - 2, false)}
            <b>{planeName(p)}</b><span>{narrow ? '' : '変化 '}{changes[k].changed}/32</span>
          </button>
        {/each}
      </div>
      {#if !narrow}{@render bigPicture()}{/if}
    </div>
    <div class="controls">
      <div class="turn">
        <button class="play" aria-label={playing ? '止める' : '0° と 90° の間を往復する'} title={playing ? '止める' : '0° と 90° の間を往復する'} onclick={() => (playing ? stop() : (playing = true))}>{playing ? '❚❚' : '▶'}</button>
        <input type="range" min="0" max="90" step="1" value={angle} aria-label="6 枚に共通の回転角" oninput={(e) => setAngle(e.currentTarget.valueAsNumber)} />
        <output>{Math.round(angle)}°</output>
      </div>
      <div class="marks">
        {#each [0, 30, 45, 90] as d (d)}<button aria-pressed={angle === d} onclick={() => setAngle(d)}>{d}°</button>{/each}
        <button class="apply" disabled={applied} title="本体の世界の回転を、{planeName(planes[current])} の {Math.round(angle)}° だけに置き換える（元に戻すで戻る）" onclick={apply}>本体をこの向きに</button>
      </div>
    </div>
    <div class="choose">
      <select aria-label="頂点か辺を選ぶ" value={picked ? `${picked.kind}.${picked.k}` : ''} onchange={(e) => { const [kind, k] = e.currentTarget.value.split('.'); picked = kind ? { kind: kind as Picked['kind'], k: Number(k) } : null }}>
        <option value="">全体のまとめ（頂点か辺を押すと、その値）</option>
        <optgroup label="頂点 ({vertexNames})">
          {#each figs[0].vertices as _, k (k)}<option value="vertex.{k}">頂点 {vertexText(k)}</option>{/each}
        </optgroup>
        <optgroup label="辺 ({vertexNames})">
          {#each EDGES as _, k (k)}<option value="edge.{k}">辺 {edgeText(k)}</option>{/each}
        </optgroup>
      </select>
    </div>
    <div class="table">
      <table>
        <thead>
          <tr>
            <th>面</th>
            {#if !picked}
              <th>点の数</th><th>変わった辺</th>{#each four as k (k)}<th>{nameOf(k)} の辺</th>{/each}
            {:else}
              {#if picked.kind === 'edge'}<th>長さ</th>{/if}
              {#each ends as _, i (i)}<th>写した ({own.axes.map(nameOf).join(', ')}){ends.length > 1 ? (i === 0 ? ' 端 1' : ' 端 2') : ''}</th><th>奥行き</th><th>倍率</th>{/each}
              {#if picked.kind === 'vertex'}<th class="text">同じ点に写る頂点</th>{/if}
            {/if}
          </tr>
        </thead>
        <tbody>
          {#each figs as f, k (k)}
            <tr class:selected={current === k}>
              <th>{planeName(planes[k])}</th>
              {#if !picked}
                <td>{groups[k].length}</td>
                <td>{changes[k].changed}{changes[k].unknown > 0 ? `（不明 ${changes[k].unknown}）` : ''}</td>
                {#each four as a, b (a)}<td>{span(f, b)}</td>{/each}
              {:else}
                {#if picked.kind === 'edge'}{@const r = f.edges[picked.k].ratio}<td>{r === null ? behind : num(r)}</td>{/if}
                {#each ends as c, i (i)}
                  {@const v = f.vertices[c]}
                  <td>{v.at ? list(v.at) : behind}</td><td>{num(v.depth)}</td><td>{v.factor === null ? '—' : num(v.factor)}</td>
                {/each}
                {#if picked.kind === 'vertex'}
                  {@const g = groups[k].find(lit) ?? []}
                  <td class="text">{g.length > 1 ? `${g.length} つの頂点が重なっている: ${g.filter((c) => c !== picked!.k).map(vertexText).join('・')} と` : f.vertices[picked.k].at ? 'なし' : '—'}</td>
                {/if}
              {/if}
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
    <p>長さは、写した後の長さ ÷ 元の長さ 2。「変化」（図の下の ◯/32）は、0° のときと長さが違う辺の数。点の数は、16 の頂点が写った点の数（少なければ、重なっている）。数は小数 3 桁に丸めた値。青い線は {nameOf(four[3])} の向きの辺。
      {#if dropped.length > 0}{dropped.map(nameOf).join('・')} は、画面にも奥行きにも使っていない軸なので、回して混ざるまでは落ちて見えません。{/if}
      {#if cut}「写せない」・＊・不明: 透視が強く、視点の後ろか手前すぎる頂点があります。{/if}
      {#if over}透視が強いので、枠の外にはみ出す所があります。{/if}
    </p>
  </div>
</div>

<style>
  .nd-six { position: absolute; left: 8px; bottom: 8px; z-index: 4; display: flex; flex-direction: column; box-sizing: border-box; padding: 0 8px; border: 1px solid var(--border-strong); border-radius: 8px; background: var(--panel); color: var(--text); box-shadow: 0 2px 10px rgb(0 0 0 / 0.16); font-size: 13px }
  .head { flex: none; display: flex; align-items: center; gap: 10px; height: 38px }
  .head span, .axes span { font-size: 12px; color: var(--muted); white-space: nowrap }
  .body { flex: 1; min-height: 0; overflow: hidden auto; scrollbar-width: thin }
  button { padding: 0 10px; border: 1px solid var(--border-strong); border-radius: 6px; background: var(--panel); color: var(--text); font: inherit; white-space: nowrap; cursor: pointer }
  button:hover:not(:disabled) { background: var(--hover) }
  button:disabled { opacity: 0.45; cursor: default }
  button:focus-visible { outline: 2px solid var(--accent); outline-offset: -2px }
  .close { width: 36px; height: 34px; margin-left: auto; padding: 0; border-color: transparent; font-size: 18px }
  select { box-sizing: border-box; height: 30px; border: 1px solid var(--border-strong); border-radius: 6px; background: var(--panel); color: var(--text); font: inherit }
  .axes { display: flex; align-items: center; gap: 6px; height: 34px }
  .pictures { display: flex; align-items: center; justify-content: space-between; gap: 8px }
  .narrow .pictures { flex-direction: column; gap: 4px }
  .thumbs { display: grid; gap: 4px 8px }
  .narrow .thumbs { gap: 4px }
  .thumb { padding: 0 0 4px; line-height: 16px; overflow: hidden }
  .thumb b { margin-right: 6px }
  .thumb span { font-size: 11px; color: var(--muted); font-variant-numeric: tabular-nums }
  .narrow .thumb b, .narrow .thumb span { display: block; margin: 0 }
  .thumb.selected { border-color: var(--accent); box-shadow: inset 0 0 0 1px var(--accent) }
  .big { flex: none; padding: 0; border-color: var(--border); touch-action: none }
  .big:hover:not(:disabled) { background: var(--panel) }
  svg { display: block; overflow: hidden; pointer-events: none }
  line { stroke: currentColor; stroke-opacity: 0.55; stroke-width: 1.2 }
  line.fourth { stroke: var(--accent); stroke-opacity: 1 }
  circle { fill: currentColor }
  line.lit { stroke: #c2186b; stroke-opacity: 1; stroke-width: 3.5 }
  circle.lit { fill: #c2186b }
  .controls { display: flex; gap: 10px; margin-top: 6px }
  .narrow .controls { flex-direction: column; gap: 4px }
  .turn, .marks { display: flex; align-items: center; gap: 6px; height: 34px }
  .turn { flex: 1 }
  .narrow .turn { flex: none }
  .turn button, .marks button { height: 32px }
  .play { width: 40px; padding: 0 }
  .turn input { flex: 1; min-width: 0 }
  .turn output { width: 32px; text-align: right; font-variant-numeric: tabular-nums }
  .marks button:not(.apply) { min-width: 40px; padding: 0 4px }
  .marks button[aria-pressed='true'] { border-color: var(--accent); background: var(--accent); color: var(--on-accent) }
  .narrow .apply { margin-left: auto }
  .choose { margin-top: 6px }
  .choose select { width: 100% }
  .table { overflow-x: auto; scrollbar-width: thin; margin-top: 4px }
  table { border-collapse: collapse; min-width: 100%; font-size: 12px; font-variant-numeric: tabular-nums; white-space: nowrap }
  th, td { height: 20px; padding: 0 6px; text-align: right; font-weight: normal }
  thead th { color: var(--muted); border-bottom: 1px solid var(--border) }
  th:first-child { position: sticky; left: 0; background: var(--panel); text-align: left; font-weight: 600 }
  tr.selected td, tr.selected th { background: var(--hover) }
  .text { text-align: left }
  p { margin: 6px 0 8px; font-size: 12px; line-height: 1.5; color: var(--muted) }
</style>
