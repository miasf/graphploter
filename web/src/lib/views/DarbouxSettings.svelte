<script lang="ts">
  // 上積分・下積分・全変動・スティルチェス積分の ⚙ の項目（文書 28 の RL4b）: 描く帯・上がり下がりの見せ方・横の軸に取るもの
  // 値は item.view に入れる（onView({ 鍵: 値 })。計算エンジンには「鍵=値」の行で届く）。鍵と値は core/src/views/darboux/draw.rs と同じ。
  // 項目はいつも 3 つとも出し、この行で使えないものは薄くする（式を直しても、項目の位置が動かない。docs/ui-layout.md）
  import type { ViewPanelProps } from './panels'

  let { item, onView }: ViewPanelProps = $props()

  const text = $derived(item.latex.replace(/\s+/g, ''))
  /** 上積分・下積分（\inf_Δ U など） */
  const bands = $derived(/\\(?:overline|underline)\{\\int|\\(?:inf|sup)_\{?\\Delta/.test(text))
  /** 全変動・正の変動・負の変動 */
  const path = $derived(/^(?:y=)?[VPN]_|(?:\||\\lvert)d/.test(text))
  const plane = $derived(!bands && !path && /\\int/.test(text))
  const shown = (key: string) => String(item.view?.[key] ?? '')
</script>

{#snippet choice(key: string, label: string, used: boolean, options: [string, string][])}
  <label class="row" class:off={!used}>
    <span class="name">{label}</span>
    <select value={shown(key)} disabled={!used} onchange={(e) => onView({ [key]: e.currentTarget.value || undefined })}>
      {#each options as [value, name] (value)}
        <option {value}>{name}</option>
      {/each}
    </select>
  </label>
{/snippet}

{@render choice('bands', '和の帯', bands, [['', '上の和と下の和'], ['upper', '上の和だけ'], ['lower', '下の和だけ']])}
{@render choice('path', '変動の絵', path, [['', '上がりと下がりの色分け'], ['curve', 'ここまでの合計の曲線'], ['both', '両方']])}
{@render choice('plane', '横の軸', plane, [['', 'g(x)（塗った面積が値）'], ['x', 'x のまま'], ['column', 'x のまま、跳びは柱（高さ f × 跳び）']])}

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
    font-size: 13px;
  }

  .name {
    flex: 0 0 7em;
  }

  .row select {
    flex: 1 1 0;
    min-width: 0;
  }

  .row.off {
    opacity: 0.5;
  }
</style>
