<script lang="ts">
  // 数 2 つの組だけの行 (0, 1)・A = (0, 1) の「点｜区間」の選択（文書 26 の D5）。選ぶ前も後もいつも同じ所・同じ大きさで出す（docs/ui-layout.md）。
  // 選んだ値は行に保存する（view.read = 'interval'・'point'）。選んでいなければ、ほかの行での使われ方で決まる（'used' = 区間、無ければ点。文書 33 の TI1）
  import type { PlotItem } from '../types'
  import type { ViewPanelProps } from './panels'
  import { readAsInterval, readsAsPair } from './lineMark'

  let { item, onView }: { item: PlotItem; onView: ViewPanelProps['onView'] } = $props()

  // 位相空間の行 (X, T) は、2 つの集合の組（文書 42 の ST6）
  const shown = $derived(item.scene?.feature !== 'finite_topology' && readsAsPair(item.latex))
  const interval = $derived(readAsInterval(item.view))
  const choices = [
    [false, '点', '平面の点 (a, b)'],
    [true, '区間', '数直線の開区間 (a, b)（端は入らない）'],
  ] as const
</script>

{#if shown}
  <div class="pair" role="radiogroup" aria-label="かっこの読み方">
    {#each choices as [value, label, title] (label)}
      <!-- 入力欄からフォーカスを動かさない（「スライダーを追加」のボタンと同じ） -->
      <button
        type="button"
        role="radio"
        aria-checked={interval === value}
        class:on={interval === value}
        {title}
        onmousedown={(e) => e.preventDefault()}
        onclick={() => onView({ read: value ? 'interval' : 'point' })}>{label}</button
      >
    {/each}
  </div>
{/if}

<style>
  .pair {
    display: inline-flex;
    margin-top: 6px;
    border: 1px solid #2d70b3;
    border-radius: 999px;
    overflow: hidden;
  }
  button {
    /* 選んでも幅が変わらないように、文字の太さは変えない */
    min-width: 52px;
    padding: 4px 12px;
    border: 0;
    background: none;
    color: #2d70b3;
    font-size: 13px;
    cursor: pointer;
  }
  button.on {
    background: #2d70b3;
    color: #fff;
  }
  button:focus-visible {
    outline: 2px solid #2d70b3;
    outline-offset: -4px;
  }
</style>
