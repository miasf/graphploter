<script lang="ts">
  // 選んだ元（代表点）の ⚙ の項目（文書 28 の 2.3・2.3a）: 選び方・割合 θ・乱数の引き直し・最大最小にする関数・動かした所を戻す
  // 値は item.view に入れる（onView({ 鍵: 値 })。計算エンジンには「鍵=値」の行で届く）。鍵と既定の値は core/src/views/choice.rs と同じ。
  // 使えない項目は消さずに薄くする（選び方を変えても、ほかの項目の位置が動かない。docs/ui-layout.md）
  import EditableValue from '../EditableValue.svelte'
  import { definedElsewhere, isRuleAction } from './choiceRule'
  import type { ViewPanelProps } from './panels'

  let { item, onView, field }: ViewPanelProps = $props()

  /** 選ぶ行か（ほかは、番号で並べた行・任意の範囲の行なので項目が無い） */
  const chooses = $derived(/\\in(?![A-Za-z])/.test(item.latex))
  const pick = $derived(String(item.view?.pick ?? '') === 'hand' ? '' : String(item.view?.pick ?? ''))
  /** 平面・空間の集合（「真ん中」のボタンが無い） */
  const plane = $derived(!!item.scene && !definedElsewhere(item.scene.actions.filter(isRuleAction)) && !item.scene.actions.some((a) => a.label === '真ん中'))
  const share = $derived(Math.min(1, Math.max(0, Number(item.view?.share ?? 0.5)) || 0))
  const setShare = (v: number) => onView({ share: Math.min(1, Math.max(0, v)) })
  const best = $derived(pick === 'max' || pick === 'min')
  /** つかんで動かした所の鍵 */
  const moved = $derived(Object.keys(item.view ?? {}).filter((k) => /^(?:at|raw|px|py|pz)(?:\.-?\d+)?$/.test(k)))
</script>

{#if chooses}
  <label class="row">
    <span class="name">選び方</span>
    <select value={pick} onchange={(e) => onView({ pick: e.currentTarget.value || undefined })}>
      <option value="">手で動かす（図の点をつかむ）</option>
      <option value="own">自分で決める（別の行に式を書く）</option>
      <option value="left">左端</option>
      <option value="middle" disabled={plane}>真ん中</option>
      <option value="right">右端</option>
      <option value="share" disabled={plane}>割合 θ</option>
      <option value="random">乱数</option>
      <option value="max">関数が最大の所</option>
      <option value="min">関数が最小の所</option>
      <option value="rational" disabled={plane}>有理数から</option>
      <option value="irrational" disabled={plane}>無理数から</option>
      <option value="any">任意（すべての選び方をまとめて）</option>
    </select>
  </label>
  <div class="row" class:off={pick !== 'share'}>
    <span class="name">割合 θ</span>
    <input
      type="range"
      min="0"
      max="1"
      step="0.01"
      value={share}
      disabled={pick !== 'share' || field('view.share').expr !== undefined}
      aria-label="割合 θ（0 は左端、1 は右端）"
      oninput={(e) => setShare(e.currentTarget.valueAsNumber)}
    />
    <span class="value"><EditableValue chars={5} value={share} label="割合 θ" onChange={setShare} {...field('view.share')} /></span>
  </div>
  <div class="row" class:off={pick !== 'random'}>
    <span class="name">乱数の種 {Number(item.view?.seed ?? 1)}</span>
    <button type="button" disabled={pick !== 'random'} onclick={() => onView({ seed: Number(item.view?.seed ?? 1) + 1 })}>引き直す</button>
  </div>
  <label class="row" class:off={!best}>
    <span class="name">最大・最小の関数</span>
    <input
      type="text"
      value={String(item.view?.by ?? '')}
      placeholder="f か x^2-x"
      disabled={!best}
      autocapitalize="off"
      autocomplete="off"
      spellcheck="false"
      onchange={(e) => onView({ by: e.currentTarget.value.trim() || undefined })}
    />
  </label>
  <div class="row" class:off={moved.length === 0}>
    <span class="name">動かした所</span>
    <button type="button" disabled={moved.length === 0} onclick={() => onView(Object.fromEntries(moved.map((k) => [k, undefined])))}>初めの所に戻す</button>
  </div>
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
    flex: 0 0 8.5em;
  }

  .row select,
  .row input {
    flex: 1 1 0;
    min-width: 0;
  }

  .value {
    flex: 0 0 auto;
  }

  .off {
    opacity: 0.5;
  }
</style>
