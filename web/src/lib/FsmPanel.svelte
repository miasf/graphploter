<script lang="ts">
  // 順序回路の「詳しく」の欄（計画 docs/plan-logic-circuits.md の SQ0・SQ1）。
  // タブ: 状態遷移表（元・最小化した後）／状態図／設計（状態割り当てとフリップフロップの入力方程式・出力方程式）
  import { convertLatexToMarkup } from 'mathlive'
  import type { FsmReport, FsmTable } from './types'
  import { keptLook } from './rowLooks.svelte'
  import StateDiagram from './StateDiagram.svelte'

  let { report }: { report: FsmReport } = $props()

  const tab = keptLook<'table' | 'diagram' | 'design'>('fsm.tab', 'table')
  /** 最小化した後の機械を見せるか */
  const minimized = keptLook('fsm.minimized', true)
  const ff = keptLook('fsm.flipflop', 'D')
  const gray = keptLook('fsm.gray', false)
  const fsm = $derived<FsmTable>(minimized.value ? report.minimized : report.original)
  const design = $derived(report.designs.find((d) => d.ff === ff.value && d.gray === gray.value))
  const markup = (l: string) => (l ? convertLatexToMarkup(l) : '')
  const noInput = $derived(fsm.inputs.length === 1 && fsm.inputs[0] === '')
  const bitsText = (code: number, bits: number) => code.toString(2).padStart(bits, '0')
</script>

<div class="fsm-panel">
  <div class="bar">
    <div class="tabs" role="tablist" aria-label="順序回路の詳しい情報">
      <button role="tab" class="tab" class:selected={tab.value === 'table'} aria-selected={tab.value === 'table'} onclick={() => (tab.value = 'table')}>状態遷移表</button>
      <button role="tab" class="tab" class:selected={tab.value === 'diagram'} aria-selected={tab.value === 'diagram'} onclick={() => (tab.value = 'diagram')}>状態図</button>
      <button role="tab" class="tab" class:selected={tab.value === 'design'} aria-selected={tab.value === 'design'} onclick={() => (tab.value = 'design')}>設計</button>
    </div>
    {#if tab.value !== 'design'}
      <label class="check"><input type="checkbox" bind:checked={minimized.value} />最小化した後</label>
    {/if}
  </div>
  {#if tab.value === 'table'}
    <table class="grid">
      <thead>
        <tr>
          <th scope="col">状態</th>
          {#each fsm.inputs as x, i (i)}<th scope="col">{noInput ? '次' : `x = ${x}`}</th>{/each}
          {#if fsm.moore && !noInput}<th scope="col">z</th>{/if}
        </tr>
      </thead>
      <tbody>
        {#each fsm.states as _s, k (k)}
          <tr>
            <th scope="row">{@html markup(fsm.latex[k])}</th>
            {#each fsm.next[k] as t, i (i)}
              <td>{@html markup(fsm.latex[t])}{#if !fsm.moore}<span class="out">/{fsm.out[k][i]}</span>{/if}</td>
            {/each}
            {#if fsm.moore && !noInput}<td>{fsm.out[k][0]}</td>{/if}
          </tr>
        {/each}
      </tbody>
    </table>
    {#if minimized.value}
      <p class="muted">
        同値な組: {report.classes.map((g) => `{${g.map((s) => report.original.states[s]).join(', ')}}`).join('、')}（最初の状態は太い円）
      </p>
    {/if}
  {:else if tab.value === 'diagram'}
    <StateDiagram {fsm} />
  {:else}
    <div class="bar">
      <select bind:value={ff.value} aria-label="フリップフロップ">
        <option value="D">D フリップフロップ</option>
        <option value="T">T フリップフロップ</option>
        <option value="JK">JK フリップフロップ</option>
        <option value="SR">SR フリップフロップ</option>
      </select>
      <select
        value={gray.value ? 'gray' : 'binary'}
        aria-label="状態割り当て"
        onchange={(e) => (gray.value = e.currentTarget.value === 'gray')}
      >
        <option value="binary">2 進の順に割り当て</option>
        <option value="gray">グレイ符号の順に割り当て</option>
      </select>
    </div>
    {#if design}
      <table class="grid">
        <thead><tr><th scope="col">状態</th><th scope="col">符号 {@html markup(design.vars.slice(0, design.bits).join(''))}</th></tr></thead>
        <tbody>
          {#each report.minimized.states as _s, k (k)}
            <tr><th scope="row">{@html markup(report.minimized.latex[k])}</th><td>{bitsText(design.codes[k], design.bits)}</td></tr>
          {/each}
        </tbody>
      </table>
      <h4>入力方程式（使わない符号はドントケア）</h4>
      <dl class="eqs">
        {#each design.eqs as [name, latex] (name)}
          <dt>{@html markup(name)}</dt>
          <dd>{@html markup(`= ${latex}`)}</dd>
        {/each}
      </dl>
      {#if design.outs.length}
        <h4>出力方程式</h4>
        <dl class="eqs">
          {#each design.outs as [name, latex] (name)}
            <dt>{@html markup(name)}</dt>
            <dd>{@html markup(`= ${latex}`)}</dd>
          {/each}
        </dl>
      {/if}
    {:else}
      <p class="muted">この組み合わせでは設計できませんでした（状態と入力の桁が多すぎます）</p>
    {/if}
  {/if}
</div>

<style>
  .fsm-panel {
    margin: 0.2rem 0 0.4rem;
    padding: 0.4rem 0.5rem;
    border: 1px solid var(--border, #ccc);
    border-radius: 6px;
    font-size: 0.85rem;
    background: var(--panel, #fff);
  }
  .bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 0.4rem;
    margin-bottom: 0.3rem;
  }
  .tabs {
    display: flex;
    gap: 0.2rem;
  }
  .tab {
    font: inherit;
    padding: 0.1rem 0.6rem;
    border: 1px solid var(--border, #ccc);
    border-radius: 4px;
    background: transparent;
    color: inherit;
    cursor: pointer;
  }
  .tab.selected {
    border-color: var(--border-strong, #999);
    font-weight: 600;
  }
  .check {
    display: flex;
    align-items: center;
    gap: 0.25rem;
    color: var(--muted, #777);
  }
  .grid {
    border-collapse: collapse;
    margin: 0.2rem 0;
  }
  .grid th,
  .grid td {
    border: 1px solid var(--border, #ccc);
    padding: 0.1rem 0.5rem;
    text-align: center;
    font-weight: normal;
  }
  .out {
    color: var(--muted, #777);
  }
  h4 {
    margin: 0.5rem 0 0.2rem;
    font-size: 0.8rem;
    font-weight: 600;
    color: var(--muted, #777);
  }
  .eqs {
    display: grid;
    grid-template-columns: max-content minmax(0, 1fr);
    gap: 0.2rem 0.4rem;
    margin: 0;
    align-items: baseline;
  }
  .eqs dd {
    margin: 0;
    overflow-x: auto;
  }
  .muted {
    margin: 0.2rem 0 0;
    color: var(--muted, #777);
  }
</style>
