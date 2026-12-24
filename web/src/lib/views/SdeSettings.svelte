<script lang="ts">
  // 確率微分方程式の ⚙ の項目（文書 36 の RG1）: 種の「引き直す」・何本目か・重ねる道の数・標本の数・刻み・終わりの時刻・帯の割合
  // 値は item.view に入れる（onView({ 鍵: 値 })。計算エンジンには「鍵=値」の行で届く）。鍵と既定の値は core/src/views/sde.rs と同じ。
  // 項目は、ほかの項目の値で出し入れしない（押した所の位置が動かないように。docs/ui-layout.md）
  import NumberInput from '../NumberInput.svelte'
  import type { ViewPanelProps } from './panels'
  import { isEquationRow, isIntegralRow } from './sdeRow.ts'

  let { item, onView }: ViewPanelProps = $props()

  const number = (key: string, fallback: number) => Number(item.view?.[key] ?? fallback)
  const put = (key: string, value: number, fallback: number) => onView({ [key]: value === fallback ? undefined : value })
  /** 1 以上の整数の値を入れる（既定なら消す） */
  const whole = (key: string, value: number, fallback: number) => put(key, Math.max(1, Math.floor(value)), fallback)
  /** 方程式の行（種と刻みを持つ）。X_t² のような過程の式の行には、見せ方だけ */
  const equation = $derived(isEquationRow(item.latex))
  /** 確率積分の行には、何本目の道かだけ */
  const integral = $derived(isIntegralRow(item.latex))
  const FINE = [4, 5, 6, 7, 8, 9, 10, 12, 14]
</script>

<div class="sde">
  {#if equation}
    <div class="line">
      <span class="label">種</span>
      <NumberInput label="乱数の種" value={number('seed', 1)} onChange={(v) => whole('seed', v, 1)} />
      <button type="button" onclick={() => onView({ seed: number('seed', 1) + 1 })}>引き直す</button>
    </div>
    <div class="line">
      <span class="label">時刻の刻み</span>
      <select value={number('fine', 7)} aria-label="時刻の刻み" onchange={(e) => put('fine', Number(e.currentTarget.value), 7)}>
        {#each FINE as d (d)}
          <option value={d}>1/{2 ** d}</option>
        {/each}
      </select>
    </div>
  {/if}
  <div class="line">
    <span class="label">{integral ? '何本目の道か' : '太くする道（何本目か）'}</span>
    <NumberInput label="太くする道" value={number('sample', 1)} onChange={(v) => whole('sample', v, 1)} />
  </div>
  {#if !integral}
  <div class="line">
    <span class="label">重ねる道の数</span>
    <NumberInput label="重ねる道の数" value={number('copies', 20)} onChange={(v) => whole('copies', v, 20)} />
  </div>
  <div class="line">
    <span class="label">平均と帯の標本の数 N</span>
    <NumberInput label="標本の数 N" value={number('n', 1000)} onChange={(v) => whole('n', v, 1000)} />
  </div>
  <div class="line">
    <span class="label">終わりの時刻（0 は自動）</span>
    <NumberInput label="終わりの時刻" value={number('until', 0)} onChange={(v) => onView({ until: v > 0 ? v : undefined })} />
  </div>
  <div class="line">
    <span class="label">帯の割合（%）</span>
    <NumberInput label="帯の下の割合（%）" value={number('bandFrom', 5)} onChange={(v) => put('bandFrom', Math.min(100, Math.max(0, v)), 5)} />
    <span>〜</span>
    <NumberInput label="帯の上の割合（%）" value={number('bandTo', 95)} onChange={(v) => put('bandTo', Math.min(100, Math.max(0, v)), 95)} />
  </div>
  {/if}
</div>

<style>
  .sde {
    display: grid;
    gap: 6px;
  }
  .line {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
    min-height: 32px;
  }
  .label {
    min-width: 11em;
  }
</style>
