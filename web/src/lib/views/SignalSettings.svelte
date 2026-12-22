<script lang="ts">
  // 信号の ⚙ の項目（文書 25 の FV8）: 畳み込みの動く窓・スペクトルの区間、標本の数、窓、時間ごとの色の図
  // 値は item.view に入れる（onView({ 鍵: 値 })。計算エンジンには「鍵=値」の行で届く）。出す行は features.ts が決める
  // 項目は、ほかの項目の値で出し入れしない（押した所の位置が動かないように。docs/ui-layout.md）
  import NumberInput from '../NumberInput.svelte'
  import type { ViewPanelProps } from './panels'

  let { item, onView }: ViewPanelProps = $props()

  const spectrum = $derived(/\\operatorname\{spectrum\}/.test(item.latex))
  const on = (key: string, initial: boolean) => (item.view?.[key] === undefined ? initial : item.view[key] === true || item.view[key] === 'true')
  const put = (key: string, value: boolean, initial: boolean) => onView({ [key]: value === initial ? undefined : value })
  const number = (key: string, initial: number) => Number(item.view?.[key] ?? initial)
  const from = $derived(number('from', -10))
  const to = $derived(number('to', 10))
  /** 1 あたりの標本の数（0 は自動） */
  const rate = $derived(number('rate', 0))
  /** 短い区間の幅（決めていなければ、区間の 1/16） */
  const span = $derived(number('span', (to - from) / 16))

  const WINDOWS = [
    ['hann', 'ハン窓（ふつうはこれ）'],
    ['none', '窓なし（区間にちょうど何周期か入る波・1 回だけの波形）'],
    ['hamming', 'ハミング窓'],
    ['blackman', 'ブラックマン窓（小さい山を隠さない。山は太い）'],
  ] as const
</script>

{#snippet check(key: string, label: string, initial: boolean)}
  <label class="check">
    <input type="checkbox" checked={on(key, initial)} onchange={(e) => put(key, e.currentTarget.checked, initial)} />
    {label}
  </label>
{/snippet}

<div class="signal-settings">
  {#if spectrum}
    <div class="line">
      <span class="label">調べる区間</span>
      <NumberInput value={from} label="区間の左の端" onChange={(v) => onView({ from: v })} />
      <span>〜</span>
      <NumberInput value={to} label="区間の右の端" onChange={(v) => onView({ to: v })} />
    </div>
    <div class="line">
      <span class="label">1 あたりの標本の数（0 は自動）</span>
      <NumberInput value={rate} label="1 あたりの標本の数" onChange={(v) => onView({ rate: v > 0 ? v : undefined })} />
    </div>
    <label class="line">
      <span class="label">窓</span>
      <select value={String(item.view?.window ?? 'hann')} onchange={(e) => onView({ window: e.currentTarget.value === 'hann' ? undefined : e.currentTarget.value })}>
        {#each WINDOWS as [key, label] (key)}
          <option value={key}>{label}</option>
        {/each}
      </select>
    </label>
    {@render check('map', '時間ごとの色の図（横が x、縦が周波数）', false)}
    <div class="line">
      <span class="label">短い区間の幅（色の図だけ）</span>
      <NumberInput value={span} label="短い区間の幅" onChange={(v) => onView({ span: v > 0 ? v : undefined })} />
    </div>
  {:else}
    {@render check('sweep', '動く窓を重ねる（▶ で、裏返した関数が左から右へ動く）', true)}
  {/if}
</div>

<style>
  .signal-settings {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .check {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .line {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }
</style>
