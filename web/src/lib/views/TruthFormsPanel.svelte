<script lang="ts">
  // 0・1 の関数の 4 つの展開の、行の下の欄: 入り切りのボタン・図の値を選ぶ欄 1 つ・項の番号の棒・展開と変数。計算エンジンの側は core/src/views/truth_forms.rs
  // ボタンを押す前も、ほかの欄は同じ場所に薄く出しておく（押しても、番号を動かしても、どの欄も動かない。docs/ui-layout.md）
  import type { ViewPanelProps } from './panels'
  import { hasTruthForms, pickCell, TRUTH_FORMS, TRUTH_SHOWS, TRUTH_SIDES, truthState, type TruthState } from './truthForms'

  let { item, onView }: ViewPanelProps = $props()

  const on = $derived(item.view?.tf === true)
  /** 計算し直している間は、前の名前のまま */
  let last = $state<TruthState | null>(null)
  $effect(() => {
    const now = truthState(item)
    if (now) last = now
  })
  const rows = $derived(last?.rows ?? 4)
  const picked = $derived(Number(item.view?.tfpick ?? Number.NaN))
  const form = $derived(Number.isInteger(picked) ? picked % 4 : (last?.form ?? 1))
  const term = $derived(Math.min(rows - 1, Number.isInteger(picked) ? Math.floor(picked / 4) : (last?.term ?? rows - 1)))
  const name = $derived(last && form === last.form ? (last.names[term] ?? '') : '')
  const variable = $derived(Number(item.view?.tfvar ?? 0))
</script>

{#if hasTruthForms(item)}
  <div class="forms" class:off={!on}>
    <button type="button" class:on aria-pressed={on} onclick={() => onView({ tf: on ? undefined : true })}>4 つの展開</button>
    <select value={String(item.view?.tfshow ?? 'sum')} disabled={!on} aria-label="図に出す値" onchange={(e) => onView({ tfshow: e.currentTarget.value === 'sum' ? undefined : e.currentTarget.value })}>
      {#each TRUTH_SHOWS as [v, label] (v)}<option value={v}>{label}</option>{/each}
    </select>
    <select value={String(form)} disabled={!on} aria-label="展開のしかた" onchange={(e) => onView(pickCell(Number(e.currentTarget.value), term))}>
      {#each TRUTH_FORMS as label, k (k)}<option value={String(k)}>{label}</option>{/each}
    </select>
    <span class="line">
      <input type="range" min="1" max={rows} step="1" value={term + 1} disabled={!on} aria-label="項の番号（1 から {rows}）" oninput={(e) => onView(pickCell(form, e.currentTarget.valueAsNumber - 1))} />
      <span class="k">{term + 1}</span>
    </span>
    <select value={String(variable)} disabled={!on} aria-label="割る・微分する・止める変数" onchange={(e) => onView({ tfvar: Number(e.currentTarget.value) || undefined })}>
      {#each last?.variables ?? ['x'] as v, k (k)}<option value={String(k)}>変数 {v}</option>{/each}
    </select>
    <select value={String(item.view?.tfside ?? '')} disabled={!on} aria-label="その変数で見るもの" onchange={(e) => onView({ tfside: e.currentTarget.value || undefined })}>
      {#each TRUTH_SIDES as [v, label] (v)}<option value={v}>{label}</option>{/each}
    </select>
    <span class="name" title={name}>{on && name ? `選んだ項 ${name}` : ''}</span>
  </div>
{/if}

<style>
  .forms {
    display: grid;
    grid-template-columns: 7.5em minmax(0, 1fr);
    align-items: center;
    gap: 4px 6px;
    margin-top: 4px;
  }
  .off select,
  .off .line {
    opacity: 0.45;
  }
  button {
    min-height: 28px;
    padding: 2px 8px;
    border: 1px solid #2d70b3;
    border-radius: 999px;
    background: none;
    color: #2d70b3;
    font-size: 13px;
    white-space: nowrap;
    cursor: pointer;
  }
  button.on {
    background: #2d70b3;
    color: #fff;
  }
  select {
    width: 100%;
    min-width: 0;
    min-height: 28px;
  }
  .line {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 2.6em;
    align-items: center;
    gap: 6px;
  }
  .line input {
    width: 100%;
    min-width: 0;
  }
  .k {
    font: 12px var(--mono);
    color: var(--muted);
    text-align: right;
  }
  .name {
    grid-column: 1 / -1;
    height: 1.4em;
    overflow: hidden;
    font-size: 12px;
    line-height: 1.4;
    color: var(--muted);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
