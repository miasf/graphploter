<script lang="ts">
  // 論理式の行の「詳しく」の欄（計画 docs/plan-logic-circuits.md の BL2）。
  // タブ: 標準形（主加法・主乗法・最小積和・最小和積・NAND・NOR・双対。各形に「行に追加」）／カルノー図（BL4）／真理値表。
  // 記法（論理記号 ∧∨¬ と、回路の記法 + ・上線）を切り替えられる（D2。最初は行の記法）
  import { convertLatexToMarkup } from 'mathlive'
  import type { LogicReport } from './types'
  import { keptLook } from './rowLooks.svelte'
  import KarnaughMap from './KarnaughMap.svelte'
  import CircuitDiagram from './CircuitDiagram.svelte'
  import { toDiagram, twoLevel, verilogAssign, type TwoLevel } from './circuit'

  let { report, onAddRow }: { report: LogicReport; onAddRow?: (latex: string, opts: { boolean: boolean }) => void } = $props()

  const tab = keptLook<'forms' | 'props' | 'kmap' | 'circuit' | 'table'>('logic.tab', 'forms')
  /** 回路図の種類（BL5） */
  const kind = keptLook<TwoLevel>('logic.kind', 'and-or')
  let copied = $state(false)
  const plainNames = $derived(report.table.vars.map((v) => v.replace(/\\([A-Za-z]+)/g, '$1').replace(/[_{}]/g, '')))
  const net = $derived(twoLevel(report.table.vars.length, kind.value, report.groups, report.zeros))
  const verilog = $derived(verilogAssign(report.name ?? 'F', report.table.vars, report.groups))
  /** 組の対の説明（どの変数が変わるとき） */
  function pairText([a, b]: [number, number]): string {
    const n = plainNames.length
    const k = plainNames.findIndex((_, j) => ((a ^ b) >> (n - 1 - j)) & 1)
    return `m${a} と m${b}（${plainNames[k]} が変わるとき）`
  }
  async function copyVerilog() {
    try {
      await navigator.clipboard.writeText(verilog)
      copied = true
      setTimeout(() => (copied = false), 1500)
    } catch {
      copied = false
    }
  }
  /** 回路の記法で見せるか（最初は行の記法） */
  const notation = keptLook<boolean | undefined>('logic.circuit', undefined)
  const circuit = $derived(notation.value ?? report.circuit)

  const markup = (latex: string) => (latex ? convertLatexToMarkup(latex) : '')
  const headers = $derived(report.table.vars.map((v) => markup(v)))
  const valueHeader = $derived(markup(report.name ?? 'F'))
  /** 最小項 m の値（'1'・'0'・'X'）。論理記号の表は T の行が先なので、行 r は最小項 2^n − 1 − r */
  function valueOf(m: number): string {
    const n = report.table.vars.length
    const row = report.table.rows[report.table.circuit ? m : (1 << n) - 1 - m]
    const v = row?.[row.length - 1]
    return v === 'T' || v === '1' ? '1' : v === 'X' ? 'X' : '0'
  }
</script>

<div class="logic-panel">
  <div class="bar">
    <div class="tabs" role="tablist" aria-label="論理式の詳しい情報">
      <button role="tab" class="tab" class:selected={tab.value === 'forms'} aria-selected={tab.value === 'forms'} onclick={() => (tab.value = 'forms')}>標準形</button>
      <button role="tab" class="tab" class:selected={tab.value === 'props'} aria-selected={tab.value === 'props'} onclick={() => (tab.value = 'props')}>性質・微分</button>
      <button role="tab" class="tab" class:selected={tab.value === 'kmap'} aria-selected={tab.value === 'kmap'} onclick={() => (tab.value = 'kmap')}>カルノー図</button>
      <button role="tab" class="tab" class:selected={tab.value === 'circuit'} aria-selected={tab.value === 'circuit'} onclick={() => (tab.value = 'circuit')}>回路</button>
      <button role="tab" class="tab" class:selected={tab.value === 'table'} aria-selected={tab.value === 'table'} onclick={() => (tab.value = 'table')}>真理値表</button>
    </div>
    {#if tab.value === 'forms' || tab.value === 'props' || tab.value === 'circuit'}
      <label class="notation">
        <input
          type="checkbox"
          checked={circuit}
          onchange={(e) => (notation.value = e.currentTarget.checked)}
        />
        回路の記法（+・上線）
      </label>
    {/if}
  </div>
  {#if tab.value === 'forms'}
    {#if report.forms.length === 0}
      <p class="muted">形の一覧を作れませんでした（時間切れ）</p>
    {:else}
      <dl class="forms">
        {#each report.forms as f (f.name)}
          {@const text = circuit ? f.circuit : f.logic}
          <dt>{f.name}</dt>
          <dd>
            {#if f.note}<span class="note">{@html markup(f.note)}</span>{/if}
            {#if text[0]}
              <span class="math">{@html markup(text[0])}</span>
              {#if onAddRow}
                <button type="button" class="small" onclick={() => onAddRow?.(text[0], { boolean: circuit })}>行に追加</button>
              {/if}
            {:else}
              <span class="muted">（項が多いので番号だけ）</span>
            {/if}
          </dd>
        {/each}
      </dl>
    {/if}
  {:else if tab.value === 'props'}
    <ul class="props">
      {#each report.props as [name, ok, detail] (name)}
        <li>
          <span class="prop-name">{name}</span>
          {#if name !== '真の組の数'}<span class:yes={ok} class:no={!ok}>{ok ? 'はい' : 'いいえ'}</span>{/if}
          <span class="note">{detail}</span>
        </li>
      {/each}
    </ul>
    <h4>ブール微分 ∂F/∂x = F|ₓ₌₁ ⊕ F|ₓ₌₀</h4>
    <dl class="forms">
      {#each report.derivs as [v, logic, circ] (v)}
        <dt>{@html markup(`\\frac{\\partial ${report.name ?? 'F'}}{\\partial ${v}}`)}</dt>
        <dd><span class="math">{@html markup(circuit ? circ : logic)}</span></dd>
      {/each}
    </dl>
    <h4>シャノン展開 F = x̄·F|ₓ₌₀ + x·F|ₓ₌₁</h4>
    <dl class="forms">
      {#each report.shannon as [v, logic, circ] (v)}
        <dt>{@html markup(v)} で</dt>
        <dd><span class="math">{@html markup(circuit ? circ : logic)}</span></dd>
      {/each}
    </dl>
  {:else if tab.value === 'circuit'}
    <div class="circuit-bar">
      <select bind:value={kind.value} aria-label="回路の種類">
        <option value="and-or">AND–OR（最小積和形）</option>
        <option value="or-and">OR–AND（最小和積形）</option>
        <option value="nand">NAND だけ（2 段）</option>
        <option value="nor">NOR だけ（2 段）</option>
      </select>
    </div>
    <CircuitDiagram diagram={toDiagram(net, report.name ?? 'F')} names={plainNames} />
    <div class="verilog">
      <code>{verilog}</code>
      <button type="button" class="small" onclick={copyVerilog}>{copied ? 'コピーしました' : 'Verilog をコピー'}</button>
    </div>
    <h4>静的ハザード</h4>
    {#if report.hazards1.length === 0 && report.hazards0.length === 0}
      <p class="muted">最小積和形・最小和積形のどちらにも静的ハザードはありません</p>
    {:else}
      <ul class="props">
        {#each report.hazards1 as h (h.join())}<li>積和形の静的 1 ハザード: {pairText(h)}</li>{/each}
        {#each report.hazards0 as h (h.join())}<li>和積形の静的 0 ハザード: {pairText(h)}</li>{/each}
      </ul>
      {#if report.hazardFree}
        {@const hf = report.hazardFree}
        <p>
          ハザードの無い積和形（コンセンサス項を足したもの）: <span class="math">{@html markup(circuit ? hf[1] : hf[0])}</span>
          {#if onAddRow}<button type="button" class="small" onclick={() => onAddRow?.(circuit ? hf[1] : hf[0], { boolean: circuit })}>行に追加</button>{/if}
        </p>
      {/if}
    {/if}
  {:else if tab.value === 'kmap'}
    <KarnaughMap vars={report.table.vars} value={valueOf} groups={report.groups} zeros={report.zeros} />
  {:else}
    <div class="truth-wrap">
      <table class="truth">
        <thead>
          <tr>
            {#if report.table.circuit}<th scope="col" class="num">番号</th>{/if}
            {#each headers as h, k (k)}<th scope="col">{@html h}</th>{/each}
            <th scope="col" class="value">{@html valueHeader}</th>
          </tr>
        </thead>
        <tbody>
          {#each report.table.rows as row, r (r)}
            <tr>
              {#if report.table.circuit}<td class="num">{r}</td>{/if}
              {#each row as v, k (k)}<td class:value={k === row.length - 1} class:f={v === 'F' || v === '0' || v === 'X'}>{v === 'X' ? '×' : v}</td>{/each}
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</div>

<style>
  .logic-panel {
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
  .notation {
    display: flex;
    align-items: center;
    gap: 0.25rem;
    color: var(--muted, #777);
  }
  .forms {
    display: grid;
    grid-template-columns: max-content minmax(0, 1fr);
    gap: 0.25rem 0.6rem;
    margin: 0;
    align-items: baseline;
  }
  .forms dt {
    color: var(--muted, #777);
    white-space: nowrap;
  }
  .forms dd {
    margin: 0;
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0.4rem;
    min-width: 0;
  }
  .math {
    font-size: 1rem;
    max-width: 100%;
    overflow-x: auto;
  }
  .note {
    color: var(--muted, #777);
  }
  .muted {
    color: var(--muted, #777);
  }
  .props {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 0.15rem;
  }
  .props li {
    display: flex;
    flex-wrap: wrap;
    gap: 0 0.5rem;
    align-items: baseline;
  }
  .prop-name {
    min-width: 7.5em;
  }
  .circuit-bar {
    margin-bottom: 0.3rem;
  }
  .verilog {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.4rem;
    margin-top: 0.3rem;
  }
  .verilog code {
    font-size: 0.8rem;
    word-break: break-all;
  }
  h4 {
    margin: 0.5rem 0 0.2rem;
    font-size: 0.8rem;
    font-weight: 600;
    color: var(--muted, #777);
  }
  .yes {
    font-weight: 600;
  }
  .no {
    color: var(--muted, #777);
  }
  .small {
    font: inherit;
    font-size: 0.75rem;
    padding: 0 0.4rem;
    cursor: pointer;
  }
  .truth-wrap {
    max-height: 18rem;
    overflow: auto;
  }
  .truth {
    border-collapse: collapse;
    font-variant-numeric: tabular-nums;
    margin-left: auto;
  }
  .truth th,
  .truth td {
    border: 1px solid var(--border, #ccc);
    padding: 0.1rem 0.45rem;
    text-align: center;
  }
  .truth th {
    position: sticky;
    top: 0;
    background: var(--panel, #fff);
    font-weight: normal;
  }
  .truth .value {
    border-left-width: 2px;
  }
  .truth .num {
    color: var(--muted, #777);
    border-right-width: 2px;
  }
  .truth td.f {
    color: var(--muted, #777);
  }
  @media (max-width: 480px) {
    .forms {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
