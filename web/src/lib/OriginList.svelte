<script lang="ts">
  // 4 次元以上の空間から見た図の、押した点に重なっている元の点の一覧（中身は ndFiber.ts）。押した点の札の中に入る。
  // 点を押すと、その点を通る断面へ移る。同じ画面の点に写る点どうしなので、札と印の場所は動かない
  import type { Told } from './ndFiber'
  import NdStages from './NdStages.svelte'
  import type { StageLine } from './ndStages'

  interface Props {
    /** null は計算中 */
    told: Told | null
    /** 今の断面の上にある点の番号（無ければ −1） */
    now: number
    /** 断面へ移れる図形か */
    movable: boolean
    /** 断面へ移った後か（元の断面へ戻れる） */
    moved: boolean
    onGo: (k: number) => void
    onBack: () => void
    /** 元の点 p が画面に写るまでの、段ごとの像と倍率（ndStages.ts） */
    stages: (p: readonly number[]) => StageLine[]
    /** 札に入れる */
    place: (el: HTMLElement) => void
  }
  let { told, now, movable, moved, onGo, onBack, stages, place }: Props = $props()
  /** 段ごとの像を見せている点（一覧が替われば、1 つ目） */
  let chosen = $state.raw<{ told: Told | null; k: number }>({ told: null, k: 0 })
  const shown = $derived(chosen.told === told ? chosen.k : Math.max(0, now))
</script>

<div class="origins" role="group" aria-label="重なっている元の点" {@attach place}>
  {#if !told}
    <p>重なっている元の点を探しています</p>
  {:else}
    <p>{told.head}</p>
    {#if told.items.length > 0}
      <ul>
        {#each told.items as it, k (k)}
          <li>
            {#if movable}
              <button aria-pressed={now === k} title="この点を通る断面へ移る" onclick={() => onGo(k)}>{it.label}</button>
            {:else}
              <b>{it.label}</b>
            {/if}
            <span>{it.detail}</span>
          </li>
        {/each}
      </ul>
    {/if}
    <small>{told.note}</small>
    {#if movable && told.items.length > 0}
      <button class="back" disabled={!moved} onclick={onBack}>元の断面へ戻る</button>
    {/if}
    {#if told.items[shown]}<NdStages lines={stages(told.items[shown].p)} labels={told.items.map((i) => i.label)} now={shown} onChoose={(k) => (chosen = { told, k })} />{/if}
  {/if}
</div>

<style>
  .origins { width: min(300px, calc(100vw - 40px)); margin-top: 4px; padding-top: 4px; border-top: 1px solid var(--border); font: 12px/1.45 system-ui, sans-serif; white-space: normal; pointer-events: auto }
  p { margin: 0 0 4px; font-weight: 600 }
  ul { max-height: 168px; margin: 0; padding: 0; overflow-y: auto; list-style: none }
  li { display: flex; flex-wrap: wrap; align-items: center; gap: 2px 8px; min-height: 34px }
  li span { color: var(--muted); font-variant-numeric: tabular-nums }
  button { min-height: 32px; padding: 0 10px; border: 1px solid var(--border-strong); border-radius: 6px; background: var(--panel); color: var(--text); font: inherit; cursor: pointer }
  button:hover:not(:disabled) { background: var(--hover) }
  button[aria-pressed='true'] { border-color: var(--ink); box-shadow: inset 0 0 0 1px var(--ink) }
  button:disabled { opacity: 0.4; cursor: default }
  button:focus-visible { outline: 2px solid var(--ink); outline-offset: 1px }
  small { display: block; margin-top: 4px; color: var(--muted); font-size: 11px }
  .back { margin-top: 4px }
</style>
