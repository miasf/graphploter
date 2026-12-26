<script lang="ts">
  // 多変数関数の定義の行の、式のすぐ下の帯（multiRow.ts）: 見方のボタン、今見ている物の文、値と残りの引数のスライダー。
  // 高さは型だけで決まり、見方を替えても・外しても変わらない（docs/ui-layout.md）
  import type { Snippet } from 'svelte'
  import { multiChoices, multiText, type MultiChoice, type MultiRow, type MultiSource } from './multiRow'

  interface Props {
    source: MultiSource
    row: MultiRow | undefined
    /** 成分ごとの、決めていない値の代わりとスライダーの範囲 */
    levels: { c: number; lo: number; hi: number }[]
    /** (x, y) の範囲の欄が、もう下に出ているか */
    ranged?: boolean
    /** 残りの引数のスライダーの範囲 */
    range: readonly [number, number]
    /** 曲線の色にした、隠れた座標の名前（4 次元以上の表示のとき） */
    hidden?: string
    onChoose: (choice: MultiChoice | null) => void
    onLevel: (part: number, v: number) => void
    onAt: (k: number, v: number) => void
    /** 値の色の帯（霧・3 断面のとき。値のスライダーと同じ場所に出す） */
    children?: Snippet
  }
  let { source, row, levels, ranged = false, range, hidden, onChoose, onLevel, onAt, children }: Props = $props()

  const choices = $derived(multiChoices(source))
  const on = (c: MultiChoice) => !!row && row.view === c.view && ((c.view !== 'level' && c.view !== 'path') || source.outs === 1 || row.part === c.part)
  /** 値のスライダーの行（場所は、その型で一番多い見方の分だけいつも取る） */
  const rows = $derived(source.args.length === 2 ? 0 : source.outs === 2 ? 2 : 1)
  const parts = $derived(!row ? [] : row.view === 'level' ? [source.outs === 1 ? 0 : row.part] : row.view === 'curve' ? [0, 1] : [])
  const fixed = $derived(source.args.slice(3))
  const num = (v: number) => (v === 0 || (Math.abs(v) >= 0.01 && Math.abs(v) < 1e4) ? String(Number(v.toPrecision(3))) : v.toExponential(1)).replace('-', '−')
  const step = (lo: number, hi: number) => 10 ** Math.floor(Math.log10((hi - lo) / 100))
</script>

{#snippet slider(name: string, value: number, lo: number, hi: number, set: (v: number) => void)}
  {@const unit = step(Math.min(lo, value), Math.max(hi, value))}
  {@const from = Math.floor(Math.min(lo, value) / unit) * unit}
  {@const to = Math.ceil(Math.max(hi, value) / unit) * unit}
  <span class="name">{name} =</span>
  <input type="range" min={from} max={to} step={unit} {value} aria-label="{name} の値" oninput={(e) => set(Number(e.currentTarget.valueAsNumber.toPrecision(12)))} />
  <span class="value">{num(value)}</span>
{/snippet}

<div class="multi-strip" role="group" aria-label="多変数関数の見方">
  <div class="buttons">
    {#each choices as c (c.view + c.part)}
      <button type="button" aria-pressed={on(c)} title={on(c) ? 'もう 1 回で外す' : c.title} onmousedown={(e) => e.preventDefault()} onclick={() => onChoose(on(c) ? null : c)}>{c.label}</button>
    {/each}
  </div>
  <div class="read">{multiText(source, row, hidden)}</div>
  {#each { length: rows } as _, k (k)}
    <div class="line" class:tall={source.outs === 1 || source.args.length === 1}>
      {#if row && (row.view === 'fog' || row.view === 'slices' || row.view === 'path')}
        <div class="bar">{@render children?.()}</div>
      {:else if k < parts.length && levels[parts[k]]}
        {@const p = parts[k]}
        {@render slider(source.outs === 1 ? 'c' : `c${'₁₂₃₄₅₆₇₈₉'[p]}`, row!.c[p] ?? levels[p].c, levels[p].lo, levels[p].hi, (v) => onLevel(p, v))}
      {/if}
    </div>
  {/each}
  <!-- 曲線の範囲の欄 1 行・曲面の範囲の欄 2 行の場所（欄が出るまで・曲面でないとき） -->
  {#if source.args.length < 3 && !ranged}<div class="ranges" class:one={source.args.length === 1}></div>{/if}
  {#each fixed as a, k (a)}
    <div class="line" class:off={!row || row.view === 'off'}>{@render slider(a, row?.at[k] ?? 1, range[0], range[1], (v) => onAt(k, v))}</div>
  {/each}
</div>

<style>
  .multi-strip {
    margin-top: 4px;
  }
  .buttons {
    display: flex;
    gap: 4px;
    height: 28px;
    overflow-x: auto;
    scrollbar-width: none;
  }
  button {
    flex: 1 0 auto;
    max-width: 88px;
    height: 100%;
    padding: 0 8px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--panel);
    color: var(--text);
    font-size: 13px;
    white-space: nowrap;
    cursor: pointer;
  }
  button:hover {
    background: var(--hover);
  }
  button[aria-pressed='true'] {
    border-color: var(--accent, #2d70b3);
    background: var(--accent, #2d70b3);
    color: #fff;
  }
  .read {
    height: 20px;
    margin-top: 2px;
    overflow: hidden;
    font-size: 12px;
    line-height: 20px;
    color: var(--muted);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .line {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 26px;
    font-size: 13px;
  }
  .line.tall {
    height: 34px;
  }
  .bar {
    flex: 1;
    min-width: 0;
  }
  .bar :global(.color-scale) {
    margin: 0;
  }
  .ranges {
    height: 86px;
  }
  .ranges.one {
    height: 43px;
  }
  .line.off {
    opacity: 0.5;
  }
  .name {
    flex: 0 0 auto;
    min-width: 30px;
  }
  input {
    flex: 1;
    min-width: 0;
  }
  .value {
    flex: 0 0 56px;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  @media (pointer: coarse) {
    .buttons,
    .line {
      height: 44px;
    }
  }
</style>
