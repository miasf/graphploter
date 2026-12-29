<script lang="ts">
  // 有限和の展開を 1 項ずつ見る ⚙（core/src/views/partial_sums.rs）: 入り切り・元の式・足す範囲の形・対の項。
  // どれを描くか・どの項かは、式の下の欄（PartialSumsPanel.svelte）で選ぶ。入り切りのスイッチはいちばん上で、項目はその下に出る（docs/ui-layout.md）
  import { latexToText } from '../latex.ts'
  import type { ViewPanelProps } from './panels'
  import { EXPAND, EXPAND_SHAPES } from './partialSums'

  let { item, onView }: ViewPanelProps = $props()

  const on = $derived(!!item.view?.[EXPAND])
  const knob = (key: string) => item.scene?.knobs?.find((k) => k.key === key)
  const shaped = $derived(knob('exShape') !== undefined)
  const paired = $derived(knob('exPair') !== undefined)
  const points = $derived(item.scene?.images?.some((m) => m.name === 'weight') ?? false)
  let wrong = $state('')

  /** 元の式: 書いた LaTeX と、計算エンジンの文の両方を覚える */
  function setOrigin(input: HTMLInputElement) {
    const latex = input.value.trim()
    wrong = ''
    if (!latex) return onView({ exOf: undefined, exOfTex: undefined })
    try {
      onView({ exOf: latexToText(latex).trim(), exOfTex: latex })
    } catch (e) {
      wrong = e instanceof Error ? e.message : String(e)
    }
  }
</script>

<label class="check">
  <input type="checkbox" checked={on} onchange={(e) => onView({ [EXPAND]: e.currentTarget.checked ? 'sum' : undefined })} />
  展開として見る（1 項ずつ・元の式との差）
</label>
{#if on}
  <label class="row" class:off={points}>
    <span class="name">元の式</span>
    <input
      type="text"
      autocapitalize="off"
      disabled={points}
      value={String(item.view?.exOfTex ?? item.view?.exOf ?? '')}
      placeholder="自動（係数の積分の中の関数）"
      title={wrong || '比べる元の式: 関数の名前 f か、式（LaTeX の文でもよい）'}
      aria-invalid={wrong !== ''}
      onchange={(e) => setOrigin(e.currentTarget)}
    />
  </label>
  <label class="row" class:off={!shaped}>
    <span class="name">足す範囲</span>
    <select value={shaped ? String(item.view?.exShape ?? '') : ''} disabled={!shaped} onchange={(e) => onView({ exShape: e.currentTarget.value || undefined })}>
      {#each EXPAND_SHAPES as [key, name] (key)}
        <option value={key}>{shaped || key ? name : '行に書いたとおり'}</option>
      {/each}
    </select>
  </label>
  <label class="check" class:off={!paired}>
    <input type="checkbox" checked={item.view?.exPair !== 'one'} disabled={!paired} onchange={(e) => onView({ exPair: e.currentTarget.checked ? undefined : 'one' })} />
    1 項を見るとき、対の −k の項と足す（実数の波になる）
  </label>
  <p class="hint">
    {#if points}
      式の下の棒・マスは、選んだ点での重みです。押すと、その制御点が影響する範囲（重みが 0 でない範囲）が太い線で出ます
    {:else}
      ここで足しているのは有限個の項です。項を増やしたときに元の式へ近づくか（無限級数の収束）は別の問題で、跳びのある所では、項を増やしても行き過ぎの高さが残ることがあります
    {/if}
  </p>
{/if}

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
    font-size: 13px;
  }

  .name {
    flex: 0 0 5em;
  }

  .row input,
  .row select {
    flex: 1 1 0;
    min-width: 0;
  }

  .row input[aria-invalid='true'] {
    outline: 1px solid #c74440;
  }

  .hint {
    margin: 4px 0 0;
    font-size: 12px;
    opacity: 0.75;
  }

  .off {
    opacity: 0.5;
  }
</style>
