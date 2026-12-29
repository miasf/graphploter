<script lang="ts">
  // 2 つの見方を比べている間の、仕切りと操作の帯（中身は compareView.ts）。グラフの上に重ねるだけで、ほかの欄の位置は動かさない
  import { edgeAt, paneLayout } from './comparePane'
  import { shownWith, swapPair, type CompareView, type CompareWith } from './compareView'
  import type { NamedTurn } from './ndTourSave'
  import type { NdView } from './ndView'
  import type { Space } from './types'

  interface Props {
    compare: CompareView
    view: NdView | undefined
    space: Space
    /** 軸の名前（枠に書くものと同じ） */
    nameOf: (k: number) => string
    /** 左の窓が、遠近感を全部外した見方か */
    parallel: boolean
    /** グラフの見えている所の大きさ */
    width: number
    height: number
    /** 上下に並べるときに空ける高さ（comparePane.ts） */
    spare: [number, number]
    /** 名前を付けて覚えた向き */
    turns: readonly NamedTurn[]
    onChange: (next: CompareView) => void
    /** ［前の回転］を選んだとき */
    onBefore: () => void
    onPicture: () => void
    onClose: () => void
  }
  let { compare, view, space, nameOf, parallel, width, height, spare, turns, onChange, onBefore, onPicture, onClose }: Props = $props()

  const stacked = $derived(height > width)
  const what = $derived(shownWith(compare, view))
  const at = $derived(compare.wipe ? (compare.at ?? 0.5) : edgeAt(paneLayout(width, height, false, 0.5, spare), width, height))
  const pair = $derived(view ? swapPair(compare, space, view) : [0, 1])
  const axes = $derived(view ? Array.from({ length: Math.max(view.n, 1 + Math.max(...space.axes)) }, (_, k) => k).filter((k) => k < view!.n || space.axes.includes(k)) : [])
  /** 選びの値: 覚えた向きは saved:番号 */
  const value = $derived(what === 'saved' ? `saved:${turns.findIndex((t) => t.name === compare.name)}` : what)
  function choose(v: string) {
    const { turn: _t, eye: _e, name: _n, ...rest } = compare
    if (v === 'before') return onBefore()
    if (v.startsWith('saved:')) {
      const t = turns[Number(v.slice(6))]
      if (t) onChange({ ...rest, with: 'saved', turn: { ...t.turn }, name: t.name })
      return
    }
    onChange({ ...rest, with: v as CompareWith })
  }
  function setSwap(side: 0 | 1, k: number) {
    const next: [number, number] = [pair[0], pair[1]]
    if (next[1 - side] === k) next[1 - side] = next[side]
    next[side] = k
    onChange({ ...compare, swap: next })
  }
  function setStyle(wipe: boolean) {
    const { wipe: _w, ...rest } = compare
    onChange(wipe ? { ...rest, wipe: true } : rest)
  }

  let layer: HTMLDivElement | undefined = $state()
  const move = (p: number) => onChange({ ...compare, at: Math.round(Math.min(1, Math.max(0, p)) * 1000) / 1000 })
  function drag(e: PointerEvent & { currentTarget: HTMLElement }) {
    if (!layer || !e.currentTarget.hasPointerCapture(e.pointerId)) return
    const r = layer.getBoundingClientRect()
    move(stacked ? (e.clientY - r.top) / r.height : (e.clientX - r.left) / r.width)
  }
  function keys(e: KeyboardEvent) {
    const step = e.key === 'ArrowLeft' || e.key === 'ArrowUp' ? -0.02 : e.key === 'ArrowRight' || e.key === 'ArrowDown' ? 0.02 : 0
    const to = e.key === 'Home' ? 0 : e.key === 'End' ? 1 : step ? at + step : null
    if (to === null) return
    e.preventDefault()
    move(to)
  }
</script>

<div class="layer" class:stacked bind:this={layer}>
  {#if compare.wipe}
    <div class="edge" style:--at="{at * 100}%">
      <div class="grip" role="slider" tabindex="0" aria-label="2 つの見方の境目" aria-orientation={stacked ? 'vertical' : 'horizontal'} aria-valuemin="0" aria-valuemax="100" aria-valuenow={Math.round(at * 100)}
        onpointerdown={(e) => { e.preventDefault(); e.currentTarget.setPointerCapture(e.pointerId) }} onpointermove={drag} onkeydown={keys}><i></i></div>
    </div>
  {:else}
    <div class="edge" style:--at="{at * 100}%"></div>
  {/if}
  {#if view && what === 'swap'}
    <div class="pair" role="group" aria-label="入れ替える 2 本の軸">
      {#each [0, 1] as const as side (side)}
        {#if side}<span>⇄</span>{/if}
        <select value={pair[side]} onchange={(e) => setSwap(side, Number(e.currentTarget.value))} aria-label="入れ替える軸（{side + 1} 本目）">
          {#each axes as k (k)}<option value={k}>{nameOf(k)}</option>{/each}
        </select>
      {/each}
    </div>
  {/if}
  <div class="compare-bar" role="group" aria-label="見方を比べる">
    <span class="side">{stacked ? '下' : '右'}</span>
    <select {value} onchange={(e) => choose(e.currentTarget.value)} aria-label="{stacked ? '下' : '右'}の図の見方">
      <option value="flat">{parallel ? '遠近感あり' : view ? '遠近感をすべて外す' : '遠近感なし'}</option>
      {#if view}
        <option value="look">{!parallel && view.look === 'lens' ? '透視なし' : '透視あり'}</option>
        <option value="before">前の回転</option>
        <option value="swap">軸の入れ替え</option>
        {#each turns as t, k (k)}<option value="saved:{k}">覚えた向き: {t.name}</option>{/each}
        {#if value === 'saved:-1'}<option value="saved:-1">覚えた向き: {compare.name ?? ''}</option>{/if}
      {/if}
      <option value="top">上から</option>
      <option value="front">正面から</option>
      <option value="side">横から</option>
    </select>
    <div class="two" role="radiogroup" aria-label="並べ方">
      <button role="radio" aria-checked={!compare.wipe} class:selected={!compare.wipe} title="同じ図を 2 枚に並べる" onclick={() => setStyle(false)}>2 枚</button>
      <button role="radio" aria-checked={!!compare.wipe} class:selected={!!compare.wipe} title="1 枚の図を仕切りで分ける。仕切りを動かすと、境目で見方が替わる" onclick={() => setStyle(true)}>仕切り</button>
    </div>
    <button title="今の 2 つの図を 1 枚の画像（PNG）にして保存" onclick={onPicture}>画像</button>
    <button class="close" aria-label="比べるのを終わる" title="比べるのを終わる" onclick={onClose}>×</button>
  </div>
</div>

<style>
  .layer { position: absolute; inset: 0; z-index: 3; pointer-events: none }
  .edge { position: absolute; top: 0; bottom: 0; left: var(--at); width: 2px; margin-left: -1px; background: var(--border-strong) }
  .stacked .edge { top: var(--at); bottom: auto; left: 0; right: 0; width: auto; height: 2px; margin: -1px 0 0 }
  .grip { position: absolute; top: 0; bottom: 0; left: -14px; width: 30px; display: grid; place-items: center; cursor: ew-resize; pointer-events: auto; touch-action: none }
  .stacked .grip { inset: -14px 0 auto; width: auto; height: 30px; cursor: ns-resize }
  .grip i { width: 14px; height: 40px; border: 1px solid var(--border-strong); border-radius: 7px; background: var(--panel); box-shadow: 0 1px 4px rgb(0 0 0 / 0.2) }
  .stacked .grip i { width: 40px; height: 14px }
  .grip:focus-visible { outline: none }
  .grip:focus-visible i { outline: 2px solid var(--ink) }
  .compare-bar { position: absolute; bottom: 10px; left: 50%; transform: translateX(-50%); display: flex; align-items: center; width: min(400px, calc(100% - 16px)); box-sizing: border-box; border: 1px solid var(--border-strong); border-radius: 8px; background: var(--panel); font-size: 13px; pointer-events: auto; overflow: hidden }
  .side { padding: 0 2px 0 10px; color: var(--muted); flex: none }
  button, select { font: inherit; color: var(--text); background: none; border: none; min-height: 36px; cursor: pointer }
  select { background: var(--panel); min-width: 0; padding: 0 4px }
  .compare-bar > select { flex: 1; width: 0; text-overflow: ellipsis }
  /* 選びで出入りする欄は、帯の外（上）に出す: 帯の中の位置が動かない */
  .pair { position: absolute; bottom: 54px; left: 50%; transform: translateX(-50%); display: flex; align-items: center; border: 1px solid var(--border-strong); border-radius: 8px; background: var(--panel); font-size: 13px; color: var(--muted); pointer-events: auto; overflow: hidden }
  .pair select { min-width: 58px; min-height: 34px; padding: 0 6px }
  .pair span { padding: 0 3px }
  .two { display: flex; flex: none; border: solid var(--border); border-width: 0 1px }
  button { padding: 0 9px; flex: none; color: var(--muted); white-space: nowrap }
  button.selected { color: var(--text); font-weight: 600; background: var(--hover) }
  button:hover { background: var(--hover) }
  .close { min-width: 36px; font-size: 16px }
  button:focus-visible, select:focus-visible { outline: 2px solid var(--ink); outline-offset: -2px }
</style>
