<script lang="ts">
  // 束のハッセ図・補元・含意・演算の組から作れる関数の ⚙ の項目（文書 32 の BA5）。代数の行の ⚙（AlgebraSettings）も、ハッセ図のときに使う。
  // 値は item.view に入れる。鍵の意味は core/src/views/order.rs の頭。項目は出し入れせず、使わない間は薄くする（docs/ui-layout.md）
  import EditableValue from '../EditableValue.svelte'
  import { orderElements, orderRow } from '../orderView'
  import type { ViewPanelProps } from './panels'

  let { item, onView, field }: ViewPanelProps = $props()

  const row = $derived(orderRow(item))
  const names = $derived(orderElements(item))
  const show = $derived(String(item.view?.ordershow ?? ''))
  const pairs = $derived(show === 'path' || show === 'imp')
  const triples = $derived(show === 'dist' || show === 'mod')
  const no = $derived(Number(item.view?.orderno ?? 1))
  const chosen = (key: string) => (item.view?.[key] === undefined ? '' : String(item.view[key]))
</script>

{#if row === 'gen'}
  <div class="sliders">
    <span class="label">変数の数</span>
    <select value={String(item.view?.genvars ?? 2)} aria-label="作る関数の変数の数" onchange={(e) => onView({ genvars: e.currentTarget.value === '2' ? undefined : Number(e.currentTarget.value) })}>
      <option value="1">1（関数は 4 個）</option>
      <option value="2">2（関数は 16 個）</option>
      <option value="3">3（関数は 256 個）</option>
    </select>
  </div>
{:else if row === 'hasse'}
  <div class="sliders">
    <span class="label">見るもの</span>
    <select value={show} aria-label="ハッセ図で見るもの" onchange={(e) => onView({ ordershow: e.currentTarget.value || undefined })}>
      <option value="">全体（原子・補元・法則）</option>
      <option value="path">a ∧ b と a ∨ b への道</option>
      <option value="imp">a ⇒ b の候補と、最大の元</option>
      <option value="comp">a の補元</option>
      <option value="neg">a から ¬¬a への矢印</option>
      <option value="dist">分配の法則の反例</option>
      <option value="mod">モジュラーの法則の反例</option>
    </select>
  </div>
  {#each [{ key: 'ordera', name: 'a', on: pairs || show === 'comp' }, { key: 'orderb', name: 'b', on: pairs }] as side (side.key)}
    <div class="sliders" class:off={!side.on}>
      <span class="label">元 {side.name}</span>
      <select value={chosen(side.key)} disabled={!side.on} aria-label={`図で選ぶ元 ${side.name}`} onchange={(e) => onView({ [side.key]: e.currentTarget.value === '' ? undefined : Number(e.currentTarget.value) })}>
        <option value="">自動</option>
        {#each names.slice(0, 256) as name, k (k)}
          <option value={String(k)}>{name}</option>
        {/each}
      </select>
    </div>
  {/each}
  <div class="sliders" class:off={!triples}>
    <span class="label">反例の番号</span>
    <span class="value"><EditableValue chars={5} value={no} label="何番目の反例か（1 から）" onChange={(v) => triples && v >= 1 && onView({ orderno: Math.round(v) === 1 ? undefined : Math.round(v) })} {...field('view.orderno')} /></span>
  </div>
  <p class="hint">元は、図の点をたたいても選べます。a と b のどちらに入れるかは、式の下のボタンで切り替えます。</p>
{/if}

<style>
  .off .label {
    opacity: 0.5;
  }
</style>
