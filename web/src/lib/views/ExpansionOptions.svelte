<script lang="ts">
  // 乱数の行の ⚙「展開」: 量を有限個の項に分けて、元の式・選んだ 1 項・足した所まで・元との差を、同じ位置の図で切り替える。
  // 鍵（expand・exstage・exn・exaxes）と既定の値は core/src/views/random/expansion.rs と同じ。
  // 展開を選ぶ前も下の欄は同じ所に薄く置く（選んだときに、ほかの欄の位置が動かないように。docs/ui-layout.md）
  import EditableValue from '../EditableValue.svelte'
  import { EXPANSIONS, expansionOf, expansionsFor, STAGES, stageOf, startTerms } from './expansion.ts'
  import type { ViewPanelProps } from './panels'

  let { item, onView, field }: Pick<ViewPanelProps, 'item' | 'onView' | 'field'> = $props()

  const kind = $derived(expansionOf(item))
  const choices = $derived(EXPANSIONS.filter((e) => expansionsFor(item).includes(e.key) || e.key === kind))
  const n = $derived(Math.max(1, Math.round(Number(item.view?.exn ?? startTerms(item)) || 1)))
  const top = $derived(EXPANSIONS.find((e) => e.key === kind)?.most ?? 12)
  const setTerms = (v: number) => onView({ exn: Math.max(1, Math.round(v)) })
</script>

{#if choices.length}
  <div class="line">
    <span class="label">展開</span>
    <select value={kind ?? ''} aria-label="展開のしかた" onchange={(e) => onView({ expand: e.currentTarget.value || undefined, exn: undefined, exaxes: undefined })}>
      <option value="">しない（分布・値の図）</option>
      {#each choices as c (c.key)}
        <option value={c.key}>{c.label}</option>
      {/each}
    </select>
  </div>
  <div class="line" class:off={!kind} inert={!kind}>
    <span class="label">見せる段</span>
    <select value={stageOf(item)} aria-label="展開の見せる段" onchange={(e) => onView({ exstage: e.currentTarget.value === 'sum' ? undefined : e.currentTarget.value })}>
      {#each STAGES as [value, label] (value)}
        <option {value}>{label}</option>
      {/each}
    </select>
  </div>
  <div class="line" class:off={!kind} inert={!kind}>
    <span class="label">項の数（番号）</span>
    <input type="range" min="1" max={Math.max(top, n)} step="1" value={n} aria-label="項の数" oninput={(e) => setTerms(Number(e.currentTarget.value))} />
    <EditableValue chars={4} value={n} label="項の数" onChange={setTerms} {...field('view.exn')} />
  </div>
  {#if choices.some((c) => c.key === 'effects')}
    <div class="line" class:off={kind !== 'effects'} inert={kind !== 'effects'}>
      <span class="label">図の軸（入力の番号）</span>
      <input class="axes" type="text" value={String(item.view?.exaxes ?? '')} placeholder="1, 2" aria-label="図の軸にする入力の番号 2 つ" autocomplete="off" onchange={(e) => onView({ exaxes: e.currentTarget.value.trim() || undefined })} />
    </div>
  {/if}
{/if}

<style>
  .line {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
    /* 長い選び方の字で、⚙ が横にはみ出さないように */
    min-width: 0;
  }
  .label {
    min-width: 9em;
  }
  .line select,
  .line input[type='range'] {
    flex: 1 1 0;
    min-width: 0;
  }
  .off {
    opacity: 0.45;
  }
  .axes {
    width: 6em;
    min-width: 0;
    box-sizing: border-box;
  }
</style>
