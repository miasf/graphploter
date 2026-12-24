<script lang="ts">
  // 0・1 の状態の動き（固定点・周期・更新の順番・可逆か）の ⚙ の項目（文書 32 の BA8）: 更新の順番・置き場所・矢印の字・歩数・▶ の始まり。
  // 値は item.view に入れる（onView({ 鍵: 値 })。計算エンジンには「鍵=値」の行で届く。読む側は core/src/views/transitions/draw.rs）。
  // 項目は、ほかの項目の値で出し入れしない（押した所の位置が動かないように。docs/ui-layout.md）
  import EditableValue from '../EditableValue.svelte'
  import type { ViewPanelProps } from './panels'

  let { item, onView, field }: ViewPanelProps = $props()

  const chosen = (key: string) => String(item.view?.[key] ?? '')
  const choose = (key: string, value: string) => onView({ [key]: value || undefined })
  const steps = $derived(Number(item.view?.steps ?? 24) || 24)
  const letters = $derived(item.view?.arrowtext === undefined || String(item.view.arrowtext) === 'true')
</script>

{#snippet select(key: string, label: string, options: [string, string][])}
  <label class="row">
    <span class="name">{label}</span>
    <select value={chosen(key)} onchange={(e) => choose(key, e.currentTarget.value)}>
      {#each options as [value, text] (value)}<option {value}>{text}</option>{/each}
    </select>
  </label>
{/snippet}

{@render select('order', '更新の順番', [['', '全部を同時に'], ['first', '先頭の文字（x）から順に'], ['last', '最後の文字から順に'], ['single', 'どれか 1 つだけ（枝分かれ）']])}
{@render select('layout', '点の置き場所', [['', '自動'], ['cube', '座標（正方形・立方体の頂点）'], ['rings', '周期を輪に']])}
<label class="row">
  <input type="checkbox" checked={letters} onchange={(e) => onView({ arrowtext: e.currentTarget.checked ? undefined : false })} />
  <span>矢印に、入力の値・替えた文字を書く</span>
</label>
<div class="row">
  <span class="name">入力つきの歩数</span>
  <EditableValue chars={6} value={steps} label="入力の決まっている動きの歩数" onChange={(v) => onView({ steps: Math.max(1, Math.round(v)) })} {...field('view.steps')} />
</div>
<div class="row">
  <span class="name">▶ の始まり</span>
  <button type="button" disabled={item.view?.from === undefined} onclick={() => onView({ from: undefined })}>自動に戻す</button>
</div>
<p class="hint">図の点を押すと、▶ はその状態から始まります（初めの値を行で決めていないとき）</p>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
  }

  .name {
    flex: 0 0 8em;
  }

  .row select {
    flex: 1 1 0;
    min-width: 0;
  }
</style>
