<script lang="ts">
  // 多変数の極限の行の、式のすぐ下のボタンと、経路ごとの値の表（教材の図 ef2）。
  // 値は item.view の paths・panel.paths（⚙「自分の経路」と同じ所。approachPaths.ts）、ε と δ は nbhd・nbeps（⚙「ε と δ」と同じ所）なので、
  // 保存・共有・元に戻すは ⚙ の値と同じ道に乗る。計算と絵は core/src/views/approach.rs・neighborhood/plane.rs
  // ボタンは位置を変えない（表は、その下に出入りする。docs/ui-layout.md）
  import { convertLatexToMarkup } from 'mathlive'
  import MathInput from '../MathInput.svelte'
  import { latexToText } from '../latex.ts'
  import type { MultiLimitResult, PlotItem } from '../types'
  import { hasSlope, pathNotes, pathsOf, putPaths, usualPaths } from './approachPaths'
  import { EPS_MAX, EPS_MIN, epsOf, slideOf } from './neighborhoodRow'
  import { cssOf, rgbOf, toneColor } from './sceneColors'

  let { item, result, onView, onSlope }: {
    item: PlotItem
    result: MultiLimitResult
    onView: (patch: Record<string, number | string | boolean | undefined>) => void
    /** 傾きのスライダーと、その直線を足す */
    onSlope: () => void
  } = $props()

  const paths = $derived(pathsOf(item.view))
  const told = $derived(pathNotes(item.scene?.notes ?? [], paths.length))
  const shown = $derived(paths.length > 0)
  let unread = $state<number[]>([])
  /** 図の線と同じ色: 読めた経路の順に 1 番から */
  const colors = $derived.by(() => {
    let tone = 0
    return told.values.map((v) => (v && v.drawn ? cssOf(toneColor(++tone, rgbOf(item.color))) : ''))
  })

  function put(next: string[]) {
    const { patch, unread: bad } = putPaths(next, latexToText)
    unread = bad
    onView(patch)
  }

  const plane = $derived(result.vars.length === 2)
  const disc = $derived(item.view?.nbhd === true)
  const eps = $derived.by(() => {
    const v = Number(item.view?.nbeps ?? 0.5)
    return Number.isFinite(v) && v > 0 ? v : 0.5
  })
  /** ⚙ の欄に式（スライダーの名前）を書いてあれば、棒では動かさない */
  const bound = $derived(item.fieldExprs?.['view.nbeps'] !== undefined)

  /** 注を、地の文と数式に分ける */
  const pieces = (text: string) => text.split('$').map((t, k) => ({ text: t, markup: k % 2 === 1 ? convertLatexToMarkup(t, { defaultMode: 'inline-math' }) : '' })).filter((p) => p.text !== '')
  // 押した瞬間に入力欄からフォーカスが外れると配置が動いて押せなくなるので、フォーカスは動かさない
  const stay = (e: MouseEvent) => e.preventDefault()
</script>

{#snippet math(text: string)}{#each pieces(text) as p, k (k)}{#if p.markup}<span role="math" aria-label={p.text}>{@html p.markup}</span>{:else}{p.text}{/if}{/each}{/snippet}

<div class="buttons">
  <button type="button" aria-pressed={shown} title="いくつかの経路に沿った極限の値を並べ、図に経路を描きます" onmousedown={stay} onclick={() => put(shown ? [] : usualPaths(result))}>経路ごとの値</button>
  {#if plane}
    <button type="button" aria-pressed={disc} title="値が L ± ε に入る円板の半径 δ を求めて描きます" onmousedown={stay} onclick={() => onView({ nbhd: disc ? undefined : true })}>ε と δ の円板</button>
  {/if}
</div>
{#if disc && plane}
  <div class="eps">
    <span>ε</span>
    <input type="range" min="0" max="1" step="0.002" value={slideOf(eps)} disabled={bound} title={bound ? '⚙ の欄に式を書いています' : undefined}
      aria-label="ε（{EPS_MIN} から {EPS_MAX} まで）" oninput={(e) => onView({ nbeps: epsOf(e.currentTarget.valueAsNumber) })} />
    <output>{Number(eps.toPrecision(3))}</output>
  </div>
{/if}
{#if shown}
  <div class="paths">
    <div class="buttons more">
      <button type="button" onmousedown={stay} onclick={() => put([...paths, ''])}>＋ 経路</button>
      {#if plane}
        <button type="button" disabled={hasSlope(paths, item.usedParams)} title="傾きのスライダーを足し、その直線に沿った値を並べます" onmousedown={stay} onclick={onSlope}>＋ 傾きが動く直線</button>
      {/if}
    </div>
    {#each paths as latex, k (k)}
      <div class="path" class:unread={unread.includes(k)}>
        <i class="key" style:--key={colors[k] || null} class:none={!colors[k]} aria-hidden="true"></i>
        <span class="number">{k + 1}</span>
        <MathInput small value={latex} placeholder={plane ? '(t,t^2)' : '(t,t^2,0)'} label="経路 {k + 1} の式" onInput={(v) => v !== latex && put(paths.map((p, j) => (j === k ? v : p)))} />
        <span class="value">{#if unread.includes(k)}式がまだ読めません{:else if told.values[k]}{@render math(told.values[k].text)}{/if}</span>
        <button type="button" class="drop" aria-label="経路 {k + 1} を消す" title="この経路を消す" onclick={() => put(paths.filter((_, j) => j !== k))}>×</button>
      </div>
    {/each}
    {#if told.verdict}<p class="verdict" aria-live="polite">{@render math(told.verdict)}</p>{/if}
  </div>
{/if}

<style>
  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin: 4px 0;
  }
  button {
    min-height: 32px;
    padding: 4px 12px;
    border: 1px solid var(--border-strong);
    border-radius: 999px;
    background: none;
    color: inherit;
    font-size: 13px;
    cursor: pointer;
  }
  button[aria-pressed='true'] {
    border-color: var(--accent);
    color: var(--accent);
    font-weight: 600;
  }
  button:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .eps {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) 3.5em;
    align-items: center;
    gap: 8px;
    min-height: 32px;
    font-size: 13px;
  }
  output {
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  .path {
    display: grid;
    grid-template-columns: 14px 1em minmax(6em, 1fr) minmax(0, 1fr) minmax(32px, max-content);
    align-items: center;
    gap: 6px;
    min-height: 40px;
    font-size: 13px;
  }
  .path.unread {
    opacity: 0.7;
  }
  .key {
    border-top: 3px solid var(--key, transparent);
  }
  .key.none {
    border-top-color: transparent;
  }
  .number {
    color: var(--muted);
  }
  .value {
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .drop {
    padding: 0;
    border: none;
  }
  .verdict {
    margin: 4px 0;
    font-size: 12px;
    font-weight: 600;
    overflow-wrap: anywhere;
  }
</style>
