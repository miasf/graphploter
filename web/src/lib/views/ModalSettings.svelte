<script lang="ts">
  // 様相 ◇P・□P の定義の集合の行と、平面の部分空間の束の行の ⚙ の項目（文書 32 の BA10）。
  // 値は item.view に入れる（onView({ 鍵: 値 })）。鍵の意味は core/src/views/modal.rs の頭。項目は出し入れせず、使わない間は薄くする（docs/ui-layout.md）
  import OrderSettings from './OrderSettings.svelte'
  import { modalPoints, modalRow } from '../modalView'
  import type { ViewPanelProps } from './panels'

  let props: ViewPanelProps = $props()
  const { item, onView } = $derived(props)

  const row = $derived(modalRow(item))
  const arrows = $derived(item.view?.modal === 'arrows')
  const show = $derived(String(item.view?.modalshow ?? ''))
  const names = $derived(modalPoints(item))
  const chosen = $derived(item.view?.modalat === undefined ? '' : String(item.view.modalat))
</script>

{#if row === 'lattice'}
  <OrderSettings {...props} />
{:else if row === 'set'}
  <div class="sliders">
    <span class="label">絵</span>
    <select value={arrows ? 'arrows' : ''} aria-label="◇・□ の集合の絵" onchange={(e) => onView({ modal: e.currentTarget.value || undefined })}>
      <option value="">数直線の点</option>
      <option value="arrows">関係の矢印の図</option>
    </select>
  </div>
  <div class="sliders" class:off={!arrows}>
    <span class="label">見るもの</span>
    <select value={show} disabled={!arrows} aria-label="矢印の図で見るもの" onchange={(e) => onView({ modalshow: e.currentTarget.value || undefined })}>
      <option value="">入る点と、その理由</option>
      <option value="refl">反射的 ⇔ □P ⊆ P</option>
      <option value="trans">推移的 ⇔ □P ⊆ □□P</option>
      <option value="sym">対称的 ⇔ P ⊆ □◇P</option>
    </select>
  </div>
  <div class="sliders" class:off={!arrows || show !== ''}>
    <span class="label">理由を見る点</span>
    <select value={chosen} disabled={!arrows || show !== ''} aria-label="入る・入らない理由を見る点" onchange={(e) => onView({ modalat: e.currentTarget.value === '' ? undefined : Number(e.currentTarget.value) })}>
      <option value="">なし</option>
      {#each names.slice(0, 256) as name, k (k)}
        <option value={String(k)}>{name}</option>
      {/each}
    </select>
  </div>
  <p class="hint">点は、図をたたいても選べます。□ には、行き先の無い点がいつも入ります。</p>
{/if}

<style>
  .off .label {
    opacity: 0.5;
  }
</style>
