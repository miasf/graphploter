<script lang="ts">
  // 多出力の行 `(S, C)` の「詳しく」の欄（計画 docs/plan-logic-circuits.md の BL6）。
  // 出力ごとの最小積和形と、1 段目の AND ゲートを共有した AND–OR の回路図、Verilog の assign 文
  import { convertLatexToMarkup } from 'mathlive'
  import type { MultiReport } from './types'
  import { keptLook } from './rowLooks.svelte'
  import CircuitDiagram from './CircuitDiagram.svelte'
  import { multiDiagram, verilogAssign } from './circuit'

  let { report }: { report: MultiReport } = $props()

  const circuit = keptLook('outputs.circuit', true)
  let copied = $state(false)
  const markup = (latex: string) => (latex ? convertLatexToMarkup(latex) : '')
  const plain = (l: string) => l.replace(/\\([A-Za-z]+)/g, '$1').replace(/[_{}]/g, '')
  const names = $derived(report.vars.map(plain))
  const diagram = $derived(multiDiagram(report.vars.length, report.outputs.map((o) => ({ name: plain(o.name), groups: o.groups }))))
  const verilog = $derived(report.outputs.map((o) => verilogAssign(o.name, report.vars, o.groups)).join('\n'))
  async function copy() {
    try {
      await navigator.clipboard.writeText(verilog)
      copied = true
      setTimeout(() => (copied = false), 1500)
    } catch {
      copied = false
    }
  }
</script>

<div class="multi-panel">
  <label class="notation">
    <input type="checkbox" bind:checked={circuit.value} />
    回路の記法（+・上線）
  </label>
  <dl>
    {#each report.outputs as o (o.raw)}
      <dt>{@html markup(o.name)}</dt>
      <dd>{@html markup(circuit.value ? o.circuit : o.logic)}</dd>
    {/each}
  </dl>
  <CircuitDiagram {diagram} {names} />
  <div class="verilog">
    <pre>{verilog}</pre>
    <button type="button" class="small" onclick={copy}>{copied ? 'コピーしました' : 'Verilog をコピー'}</button>
  </div>
</div>

<style>
  .multi-panel {
    margin: 0.2rem 0 0.4rem;
    padding: 0.4rem 0.5rem;
    border: 1px solid var(--border, #ccc);
    border-radius: 6px;
    font-size: 0.85rem;
    background: var(--panel, #fff);
  }
  .notation {
    display: flex;
    align-items: center;
    gap: 0.25rem;
    color: var(--muted, #777);
  }
  dl {
    display: grid;
    grid-template-columns: max-content minmax(0, 1fr);
    gap: 0.25rem 0.6rem;
    margin: 0.3rem 0;
    align-items: baseline;
  }
  dd {
    margin: 0;
    overflow-x: auto;
  }
  .verilog {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.4rem;
    margin-top: 0.3rem;
  }
  pre {
    margin: 0;
    font-size: 0.8rem;
    white-space: pre-wrap;
    word-break: break-all;
  }
  .small {
    font: inherit;
    font-size: 0.75rem;
    padding: 0 0.4rem;
    cursor: pointer;
  }
</style>
