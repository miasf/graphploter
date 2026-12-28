<script lang="ts">
  // 外積の図の ⚙ の項目（文書 40 の EA5）。計算エンジンの側は core/src/views/exterior.rs（鍵の意味もそこ）
  // 見せ方で使わない項目も薄く出しておく（見せ方を選んでも、項目の位置が動かない。docs/ui-layout.md）
  import EditableValue from '../EditableValue.svelte'
  import { EXTERIOR_PICTURES, EXTERIOR_PLACE, exteriorChoices, exteriorShadows, exteriorShow, showPatch } from './exteriorPictures.ts'
  import type { ViewPanelProps } from './panels'

  let { item, onView, field }: ViewPanelProps = $props()

  const choices = $derived(exteriorChoices(item))
  const show = $derived(exteriorShow(item))
  const wall = $derived(Number(item.view?.extwall ?? 0))
  const shadows = $derived(exteriorShadows(item))
  const picked = $derived(Math.min(Math.max(0, Number(item.view?.extpick ?? 0)), Math.max(0, shadows.length - 1)))
  const one = $derived(String(item.view?.extone ?? 3))
  const placed = $derived(EXTERIOR_PLACE.some((k) => item.view?.[k] !== undefined) && show !== 'none')
</script>

{#if choices.length > 1}
  <div class="sliders">
    <span class="label">見せ方</span>
    <select value={show} aria-label="外積の見せ方" onchange={(e) => onView(showPatch(e.currentTarget.value, choices[0]))}>
      {#each choices as c (c)}
        <option value={c}>{EXTERIOR_PICTURES[c]}</option>
      {/each}
    </select>
  </div>
  {#if choices.includes('shadows')}
    <div class="sliders" class:off={show !== 'shadows'}>
      <span class="label">壁までの距離</span>
      <span class="value"><EditableValue chars={5} value={wall} label="壁までの距離" onChange={(v) => show === 'shadows' && v > 0 && onView({ extwall: v })} {...field('view.extwall')} /></span>
    </div>
  {/if}
  {#if choices.includes('world')}
    <div class="sliders" class:off={show !== 'world'}>
      <span class="label">影を落とす座標面</span>
      <select value={String(picked)} disabled={show !== 'world'} aria-label="影を落とす座標面" onchange={(e) => onView({ extpick: Number(e.currentTarget.value) })}>
        {#each shadows.length > 0 ? shadows : ['—'] as name, k (k)}
          <option value={String(k)}>{name}</option>
        {/each}
      </select>
    </div>
  {/if}
  {#if choices.includes('solid')}
    <div class="sliders" class:off={show !== 'solid'}>
      <span class="label">高さを見る 1 本</span>
      <select value={one} disabled={show !== 'solid'} aria-label="残りの 2 本の平面からの高さを見る 1 本" onchange={(e) => onView({ extone: e.currentTarget.value === '3' ? undefined : Number(e.currentTarget.value) })}>
        <option value="1">1 本目</option>
        <option value="2">2 本目</option>
        <option value="3">3 本目</option>
      </select>
    </div>
  {/if}
  <div class="sliders">
    <button type="button" class="again" disabled={!placed} onclick={() => onView(Object.fromEntries(EXTERIOR_PLACE.map((k) => [k, undefined])))}>図の置き場所を、今の表示範囲に合わせ直す</button>
  </div>
  <p class="hint">図の丸い点は、つかんで動かせます（数で書いた成分か、スライダーの成分）。升や影は、たたくと選べます</p>
{/if}

<style>
  .off .label {
    opacity: 0.5;
  }
  .again {
    font: inherit;
    font-size: 12px;
    padding: 4px 8px;
    border: 1px solid var(--border, #ccc);
    border-radius: 6px;
    background: transparent;
    color: inherit;
    cursor: pointer;
  }
  .again:disabled {
    opacity: 0.5;
    cursor: default;
  }
</style>
