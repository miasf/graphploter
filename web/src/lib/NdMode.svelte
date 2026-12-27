<script lang="ts">
  // どの空間から見るか（計画 ND の NV2。中身は ndView.ts）: 2D / 3D の切り替えの右の ▾ と、4D 以上のときの［座標を保つ｜透視］
  import { coordName, prettyName } from './params'
  import { MAX_VIEW_DIMS, modeOf, observedAxes, planesOf, type NdView } from './ndView'
  import { axisName, DENSE_AXES, isMany, type ManyAxes } from './manyAxes'
  import ManyAxesBar from './ManyAxesBar.svelte'
  import type { Space } from './types'

  interface Props {
    flat: boolean
    view: NdView | undefined
    space: Space
    /** 2: 2D・3: 3D・4〜: その次元の空間から見る */
    onDims: (n: number) => void
    onLook: (look: NdView['look']) => void
    /** 範囲の箱: 無しなら世界と一緒に回る、screen なら画面に固定 */
    onRange: (range: NdView['range']) => void
    /** 世界全体の回転（座標の組 '0.3' → 度） */
    onTurn: (turn: Record<string, number>) => void
    /** 全部の軸を同じ長さに見せる */
    onEqual: () => void
    /** 軸が多いとき（manyAxes.ts）の項目と、断面の値 */
    onMany: (change: Partial<ManyAxes>) => void
    onSliceAt: (k: number, v: number) => void
    /** 隠れた座標の範囲の半幅 */
    half: number
  }
  let { flat, view, space, onDims, onLook, onRange, onTurn, onEqual, onMany, onSliceAt, half }: Props = $props()

  let open = $state(false)
  let root = $state<HTMLElement>()
  let button = $state<HTMLButtonElement>()
  const mode = $derived(modeOf(flat, view))
  /** n 次元の欄の数（4・5 と、式が使う次元より先） */
  const more = $derived(view && view.n > 5 ? view.n : Math.max(6, space.dims))
  const names = (n: number) => n > DENSE_AXES ? `${axisName(0)}・${axisName(1)}・…・${axisName(n - 1)}` : observedAxes(space, n).map((k) => prettyName(coordName(k))).join('・')
  const items = $derived([
    { n: 2, id: '2d', label: '2D', note: '平面。切り口か、真上からの投影' },
    { n: 3, id: '3d', label: '3D', note: '横・奥・縦の 3 つの座標' },
    { n: 4, id: '4d', label: '4D', note: names(4) },
    { n: 5, id: '5d', label: '5D', note: names(5) },
    { n: more, id: 'nd', label: `${more}D`, note: names(more) },
  ])
  /** 世界を回す面（初めは、画面の横と奥行き） */
  let chosen = $state('0.3')
  const planes = $derived(view && !isMany(view) ? planesOf(space, view.n).map(([i, j]) => ({ key: `${i}.${j}`, name: prettyName(coordName(i)) + prettyName(coordName(j)) })) : [])
  const plane = $derived(planes.some((p) => p.key === chosen) ? chosen : (planes[2]?.key ?? ''))
  const angle = $derived(view?.turn?.[plane] ?? 0)
  const turned = $derived(!!view?.turn)
  function choose(n: number) {
    onDims(n)
    open = false
    button?.focus()
  }
  function keys(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      e.stopPropagation()
      open = false
      button?.focus()
      return
    }
    const step = e.key === 'ArrowDown' ? 1 : e.key === 'ArrowUp' ? -1 : 0
    if (!step) return
    e.preventDefault()
    const all = [...(root?.querySelectorAll<HTMLButtonElement>('[role="menuitemradio"]') ?? [])]
    all[(all.indexOf(document.activeElement as HTMLButtonElement) + step + all.length) % all.length]?.focus()
  }
</script>

<svelte:window onpointerdown={(e) => { if (open && root && !root.contains(e.target as Node)) open = false }} />

<div class="nd-menu" bind:this={root}>
  <button class="arrow" bind:this={button} aria-haspopup="menu" aria-expanded={open} aria-label="見る空間の次元を選ぶ（今は {mode === 'nd' ? `${view?.n}D` : mode.toUpperCase()}）" title="見る空間の次元" onclick={() => (open = !open)}>▾</button>
  {#if open}
    <div class="menu" role="menu" tabindex="-1" aria-label="見る空間の次元" onkeydown={keys}>
      {#each items as it (it.id)}
        <div class="line" class:selected={mode === it.id}>
          <button class="item" role="menuitemradio" aria-checked={mode === it.id} onclick={() => choose(it.n)}><b>{it.label}</b><span>{it.note}</span></button>
          {#if it.id === 'nd'}
            <button class="step" aria-label="次元を減らす" disabled={more <= 6} onclick={() => onDims(more - 1)}>−</button>
            <input class="count" type="number" min="6" max={MAX_VIEW_DIMS} value={more} aria-label="次元の数（{MAX_VIEW_DIMS} まで）" onchange={(e) => { const v = e.currentTarget.valueAsNumber; const n = Number.isFinite(v) ? Math.min(MAX_VIEW_DIMS, Math.max(6, Math.round(v))) : more; e.currentTarget.value = String(n); onDims(n) }} />
            <button class="step" aria-label="次元を増やす" disabled={more >= MAX_VIEW_DIMS} onclick={() => onDims(more + 1)}>＋</button>
          {/if}
        </div>
      {/each}
      {#if view && !flat}
        <div class="range" role="group" aria-label="範囲の箱">
          <span>範囲の箱</span>
          <button role="menuitemradio" aria-checked={!view.range} class:selected={!view.range} title="{view.n} 次元の箱。世界を回すと、箱も一緒に回る" onclick={() => onRange(undefined)}>世界と一緒に回す</button>
          <button role="menuitemradio" aria-checked={view.range === 'screen'} class:selected={view.range === 'screen'} title="3D と同じ直方体のまま。世界を回すと、中に見える所が変わる" onclick={() => onRange('screen')}>画面に固定</button>
        </div>
      {/if}
      <p>見方だけが変わります。式・回転・断面の値は、そのまま残ります</p>
    </div>
  {/if}
</div>
{#if view && !flat}
  <div class="nd-look">
    <span class="now" title="見ている座標: {names(view.n)}">{view.n}D</span>
    <div role="radiogroup" aria-label="隠れた座標の扱い">
      <button role="radio" aria-checked={view.look === 'keep'} class:selected={view.look === 'keep'} title="隠れた座標を落とすだけ。画面の 3 つの座標の値は、元の点のまま" onclick={() => onLook('keep')}>座標を保つ</button>
      <button role="radio" aria-checked={view.look === 'lens'} class:selected={view.look === 'lens'} title="隠れた座標の向きに視点を置く。視点に近い点ほど大きく見える（式の点は動かない）" onclick={() => onLook('lens')}>透視</button>
    </div>
  </div>
  {#if isMany(view)}
    <ManyAxesBar {view} {space} {half} {onTurn} {onEqual} {onMany} {onSliceAt} />
  {:else}
  <div class="nd-look nd-turn" title="世界全体を回す。全部のグラフと、軸・格子・外枠が一緒に回る">
    <select bind:value={() => plane, (v) => (chosen = v)} aria-label="世界を回す面">
      {#each planes as p (p.key)}<option value={p.key}>{p.name}{view.turn?.[p.key] ? ' ●' : ''}</option>{/each}
    </select>
    <input type="range" min="-180" max="180" step="1" value={angle} aria-label="世界の回転角" oninput={(e) => onTurn({ ...view.turn, [plane]: e.currentTarget.valueAsNumber })} />
    <output>{Math.round(angle)}°</output>
    <button class="tool" title="見ている {view.n} 本の軸を、画面の中で同じ長さに見せる" onclick={onEqual}>等長</button>
    <button class="tool" title="世界の回転を戻す" aria-label="世界の回転を戻す" disabled={!turned} onclick={() => onTurn({})}>⟲</button>
  </div>
  {/if}
{/if}

<style>
  .nd-menu { position: fixed; top: 12px; right: 12px; z-index: 6 }
  button { font: inherit; color: var(--text); background: none; border: none; cursor: pointer }
  .arrow { width: 28px; height: 36px; padding: 0; border: 1px solid var(--border-strong); border-left: none; border-radius: 0 6px 6px 0; background: var(--panel); box-shadow: 0 2px 5px rgb(0 0 0 / 0.06) }
  .arrow:hover, .item:hover, .step:hover:not(:disabled), .selected { background: var(--hover) }
  .menu { position: absolute; top: 42px; right: 0; width: min(290px, calc(100vw - 24px)); padding: 4px; border: 1px solid var(--border-strong); border-radius: 8px; background: var(--panel); box-shadow: 0 6px 28px rgb(0 0 0 / 0.2) }
  .line { display: flex; border-radius: 6px }
  .item { flex: 1; min-width: 0; display: flex; align-items: baseline; gap: 10px; min-height: 40px; padding: 8px; text-align: left }
  .item b { width: 30px; flex: none; font-size: 13px }
  .item span { font-size: 12px; color: var(--muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap }
  .range { display: flex; flex-wrap: wrap; align-items: center; margin-top: 4px; padding: 6px 4px 2px; border-top: 1px solid var(--border); font-size: 12px }
  .range span { width: 100%; padding: 0 4px 4px; color: var(--muted) }
  .range button { flex: 1; min-height: 34px; border-radius: 6px; color: var(--muted) }
  .range button.selected { color: var(--text); font-weight: 600 }
  .step { width: 36px; flex: none }
  .count { width: 52px; flex: none; margin: 4px 0; padding: 0 4px; font: inherit; font-size: 13px; color: var(--text); background: var(--panel); border: 1px solid var(--border); border-radius: 6px }
  .step:disabled { opacity: 0.35; cursor: default }
  p { margin: 4px 8px 6px; font-size: 12px; color: var(--muted) }
  .nd-look { position: fixed; top: 56px; right: 12px; z-index: 5; display: flex; align-items: center; border: 1px solid var(--border-strong); border-radius: 8px; overflow: hidden; background: var(--panel); font-size: 13px; font-weight: 600 }
  .nd-look .now { padding: 0 10px; border-right: 1px solid var(--border) }
  .nd-look [role='radio'] { padding: 8px 12px; color: var(--muted); font-weight: 600 }
  .nd-look [role='radio'].selected { color: var(--text) }
  .nd-turn { top: 100px; gap: 6px; padding: 0 4px; height: 36px }
  .nd-turn select { font: inherit; color: var(--text); background: var(--panel); border: none; height: 30px }
  .nd-turn input { width: 104px }
  .nd-turn output { width: 40px; text-align: right; font-variant-numeric: tabular-nums }
  .tool { height: 32px; min-width: 32px; padding: 0 6px }
  .tool:disabled { opacity: 0.35; cursor: default }
  button:focus-visible { outline: 2px solid var(--ink); outline-offset: -2px }
</style>
