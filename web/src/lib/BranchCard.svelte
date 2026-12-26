<script lang="ts">
  // 複素数の行の、枝を続けた値の札（complexBranch.ts。文書 44 の CN7）。ComplexCard の上に積むので、出入りしてもほかの札のボタンは動かない。
  // 高さは、値・理由の文の長さによらず同じ
  import { untrack } from 'svelte'
  import { circlePoint, type BranchLines } from './complexBranch'
  import { complexText, type Point } from './complexRow'

  interface Props {
    index: number
    width: number
    /** 縦も横も狭い画面: 値と回数だけ */
    small: boolean
    lines: BranchLines
    probe: Point
    /** 枝分かれの起きる点（▶ で回る中心の選び） */
    around: readonly Point[]
    /** 続けられなくなった・動かした道が無い */
    stopped: boolean
    moved: boolean
    /** 枝を追えない関数（主値だけ） */
    none: boolean
    span: number
    onMove: (p: Point) => void
    onReset: () => void
  }
  let { index, width, small, lines, probe, around, stopped, moved, none, span, onMove, onReset }: Props = $props()

  const text = $derived(small ? lines.short : lines)
  const centers = $derived<Point[]>([[0, 0], ...around.filter((p) => p[0] !== 0 || p[1] !== 0).slice(0, 12)])
  let chosen = $state(0)
  const center = $derived(centers[Math.min(chosen, centers.length - 1)])
  const stuck = $derived(stopped || Math.hypot(probe[0] - center[0], probe[1] - center[1]) < 1e-9 * span)

  // ▶: 中心のまわりをちょうど 1 周して止まる（もう 1 度押せば 2 周目）
  let playing = $state(false)
  $effect(() => {
    if (!playing) return
    const [from, o] = untrack(() => [probe, center] as const)
    let at = from
    let turn = 0
    let last = performance.now()
    let id = requestAnimationFrame(function step(now: number) {
      // ほかの操作（点をつかむ・置き直す）が入った・続けられなくなったら止める
      if (untrack(() => stopped || probe[0] !== at[0] || probe[1] !== at[1])) return void (playing = false)
      turn = Math.min(1, turn + Math.min(0.03, (now - last) / 5000))
      last = now
      at = circlePoint(o, from, turn, untrack(() => span))
      untrack(() => onMove(at))
      if (turn >= 1) playing = false
      else id = requestAnimationFrame(step)
    })
    return () => cancelAnimationFrame(id)
  })
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="branch-card" class:small style:width="{width}px" onpointerdown={(e) => e.stopPropagation()} onmousedown={(e) => { if (!(e.target as Element).closest('select')) e.preventDefault() }}>
  {#if none}
    <div class="line note two" title={lines.note}>{lines.note}</div>
  {:else}
    <div class="line going" class:stopped title={lines.going} aria-live="polite">{text.going}</div>
    <div class="line" title={lines.main}>{text.main}</div>
    <div class="line note two" class:stopped title={lines.note}>{text.note}</div>
    {#if !small}<div class="line note" title={lines.sheet}>{lines.sheet}</div>{/if}
    <div class="bar">
      {#if !small}<span class="which">式 {index}</span>{/if}
      <button type="button" class="play" disabled={stuck && !playing} aria-label={playing ? '止める' : '点を 1 周させる'} title={playing ? '止める' : '中心のまわりを左回りに 1 周する'} onclick={() => (playing = !playing)}>{playing ? '❚❚' : '▶'}</button>
      {#if !small}
        <select aria-label="回る中心" title="回る中心" value={Math.min(chosen, centers.length - 1)} onchange={(e) => { playing = false; chosen = Number(e.currentTarget.value) }}>
          {#each centers as c, k (k)}<option value={k}>中心 {complexText(c)}</option>{/each}
        </select>
      {/if}
      <button type="button" class="reset" disabled={!moved && !stopped} title="今の点から、主値で始め直す" onclick={() => { playing = false; onReset() }}>{small ? '主値に戻す' : '枝を主値に戻す'}</button>
    </div>
  {/if}
</div>

<style>
  .branch-card {
    box-sizing: border-box;
    padding: 4px 8px 6px;
    border: 1px solid var(--border-strong);
    border-radius: 8px;
    background: var(--panel);
    color: var(--text);
    box-shadow: 0 2px 10px rgb(0 0 0 / 0.16);
    font-size: 13px;
    touch-action: none;
  }
  .line {
    height: 19px;
    overflow: hidden;
    line-height: 19px;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
  .going {
    color: #7b2cbf;
    font-weight: 600;
  }
  .note {
    font-size: 12px;
    color: var(--muted);
  }
  .note.two {
    height: 34px;
    line-height: 17px;
    white-space: normal;
  }
  .stopped {
    color: #b3261e;
  }
  .bar {
    display: flex;
    align-items: center;
    gap: 4px;
    height: 28px;
    margin-top: 4px;
  }
  .which {
    flex: none;
    padding-right: 4px;
    font-size: 12px;
    color: var(--muted);
  }
  button {
    flex: none;
    min-width: 44px;
    height: 100%;
    padding: 0 10px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--panel);
    color: var(--text);
    font-size: 13px;
    white-space: nowrap;
    cursor: pointer;
  }
  button:hover:not(:disabled) {
    background: var(--hover);
  }
  button:disabled {
    opacity: 0.45;
    cursor: default;
  }
  .play {
    padding: 0;
  }
  select {
    flex: 1 1 auto;
    min-width: 0;
    height: 100%;
  }
  .small {
    padding: 2px 6px 4px;
    font-size: 12px;
  }
  /* 狭い窓: 札の高さは、上のボタンに届かないだけに */
  .small .line {
    height: 17px;
    line-height: 17px;
  }
  .small .note.two {
    height: 28px;
    font-size: 11px;
    line-height: 14px;
  }
  .small .reset {
    flex: 1 1 auto;
    padding: 0 4px;
  }
  @media (pointer: coarse) {
    .bar {
      height: 44px;
    }
  }
  :global(:root[data-theme='dark']) .going {
    color: #c89bf0;
  }
  :global(:root[data-theme='dark']) .stopped {
    color: #ff8a80;
  }
</style>
