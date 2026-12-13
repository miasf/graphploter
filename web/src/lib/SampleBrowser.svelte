<script lang="ts">
  import { SAMPLE_GROUPS, type Sample } from './samples'

  let { onAdd }: { onAdd: (sample: Sample) => void } = $props()
  let query = $state('')
  let category = $state('')
  const normalize = (text: string) => text.normalize('NFKC').toLowerCase()
  const groups = $derived.by(() => {
    const terms = normalize(query.trim()).split(/\s+/)
    return SAMPLE_GROUPS
      .filter(group => !category || group.title === category)
      .map(({ title, samples }) => ({
        title,
        samples: query.trim() ? samples.filter(sample => {
          const text = normalize(title + ' ' + sample.label)
          return terms.every(term => text.includes(term))
        }) : samples,
      }))
      .filter(group => group.samples.length)
  })
  const count = $derived(groups.reduce((sum, group) => sum + group.samples.length, 0))
</script>

<details class="samples" open>
  <summary>サンプル<span role="status">{count} 件</span></summary>
  <div class="filters">
    <label>
      <svg aria-hidden="true" viewBox="0 0 20 20">
        <circle cx="8" cy="8" r="5.5" /><path d="m12 12 5 5" />
      </svg>
      <input type="search" bind:value={query} placeholder="サンプルを検索" aria-label="サンプルを検索" />
    </label>
    <select bind:value={category} aria-label="分野で絞り込む">
      <option value="">全分野</option>
      {#each SAMPLE_GROUPS as group}
        <option>{group.title}</option>
      {/each}
    </select>
  </div>
  {#each groups as group (group.title)}
    <section class="sample-group">
      <h2>{group.title}</h2>
      {#each group.samples as sample (sample.label)}
        <button class="chip" onclick={() => onAdd(sample)}>
          <span>{sample.label}</span>
          <svg aria-hidden="true" viewBox="0 0 20 20"><path d="M3 10h14M10 3v14" /></svg>
        </button>
      {/each}
    </section>
  {:else}
    <p>一致するサンプルがありません。</p>
    <button class="reset" onclick={() => { query = ''; category = '' }}>絞り込みを解除</button>
  {/each}
</details>

<style>
  details {
    margin: 12px 16px 24px;
    font-size: 13px;
  }
  summary {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 0;
    font-size: 14px;
    font-weight: 650;
    cursor: pointer;
  }
  summary::-webkit-details-marker { display: none }
  summary::before {
    content: '';
    width: 6px;
    height: 6px;
    border: solid currentColor;
    border-width: 0 1.5px 1.5px 0;
    transform: rotate(-45deg);
    margin: 0 3px;
  }
  details[open] summary::before { transform: translateY(-2px) rotate(45deg) }
  summary span {
    margin-left: auto;
    color: var(--muted);
    font: 12px var(--sans);
    font-variant-numeric: tabular-nums;
  }
  .filters {
    display: grid;
    grid-template-columns: 1fr 34%;
    gap: 8px;
    margin: 4px 0 14px;
  }
  label { position: relative; min-width: 0 }
  label svg { position: absolute; left: 10px; top: 11px; pointer-events: none }
  input, select {
    width: 100%;
    height: 38px;
    padding: 0 8px;
    border-radius: 5px;
    border: 1px solid var(--border-strong);
    color: inherit;
    background: var(--panel);
    font: inherit;
    text-overflow: ellipsis;
  }
  input { padding-left: 32px }
  input::placeholder { color: var(--muted) }
  @media (pointer: coarse) {
    input, select { font-size: 16px }
  }
  svg {
    width: 16px;
    height: 16px;
    flex: none;
    stroke: var(--muted);
    stroke-width: 1.6;
    fill: none;
    stroke-linecap: round;
  }
  h2 {
    font-size: 12px;
    margin: 14px 0 0;
    padding: 6px 8px;
    background: var(--gutter);
    color: var(--ink);
  }
  button {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    width: 100%;
    min-height: 42px;
    padding: 9px 8px;
    background: transparent;
    border: none;
    border-bottom: 1px solid var(--border);
    cursor: pointer;
    text-align: left;
    font: inherit;
    color: inherit;
    overflow-wrap: anywhere;
  }
  button:is(:hover, :focus-visible) {
    background: var(--hover);
    color: var(--ink);
  }
  button:is(:hover, :focus-visible) svg { stroke: currentColor }
  .reset { color: var(--ink); text-decoration: underline }
  :focus-visible { outline: 2px solid var(--ink); outline-offset: -2px }
</style>
